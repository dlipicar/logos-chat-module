//! `Transport` impl bridging the client's delivery boundary to `delivery_module`
//! v1 over `logos-sdk-rust`.
//!
//! `publish` forwards each outbound envelope to `delivery_module.send` with a
//! unique 16-byte correlation token; `subscribe` sends the core's interest in a
//! delivery address to `delivery_module.subscribe`, queued until the delivery
//! node is `Running` (see `inbound.rs`); `inbound` hands the client the channel
//! fed from `delivery.message_received_event`; and `delivery_reports` hands it
//! the channel fed from `delivery.message_propagated_event`,
//! `delivery.message_sent_event`, and `delivery.message_error_event`.
//!
//! `fetch_messages` is a no-op returning `Ok(())` because `delivery_module` v1
//! does not expose a `store_query` method (recovered history arrives via
//! `message_received_event` with `source: History`).

use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use crossbeam_channel::{Receiver, Sender};
use logos_generic_chat::{
    AddressedEnvelope, DeliveryInfo, DeliveryMsgId, DeliveryReport, DeliveryService,
    InboundPayload, PublishReceipt, PublishedId, Transport,
};
use logos_sdk::consumer::PreparedCall;
use logos_sdk::typed::{BoundedBytes, BoundedText};

use crate::generated::delivery_module_client::Client as DeliveryClient;
use crate::generated::delivery_module_types::delivery as dt;

/// The single home for chat's content-topic scheme. Both the outbound topic
/// ([`content_topic_for`]) and the inbound prefix filter (`inbound.rs`) derive
/// from it, so the wire scheme lives in exactly one place.
pub(crate) const TOPIC_PREFIX: &str = "/logos-chat/1/";

pub(crate) fn content_topic_for(delivery_address: &str) -> String {
    format!("{TOPIC_PREFIX}{delivery_address}/proto")
}

/// The delivery id of the payload `delivery_module`'s 0x-hex `message_hash`
/// names: the hash's bytes, as libchat's own delivery adapter reads it, so the
/// ids agree across clients.
pub(crate) fn delivery_info(message_hash: &str) -> Option<DeliveryInfo> {
    let bytes = message_hash
        .strip_prefix("0x")
        .and_then(|hex| hex::decode(hex).ok());
    if bytes.is_none() {
        tracing::warn!("delivery_module reported an unreadable message hash: {message_hash}");
    }
    bytes.map(|bytes| DeliveryInfo {
        delivery_msg_id: DeliveryMsgId::from(bytes),
    })
}

/// Formats a `delivery.failure` for logs.
pub(crate) fn format_delivery_failure(f: &dt::Failure) -> String {
    match &f.detail {
        Some(detail) => format!("{:?}: {}", f.code, detail.as_str()),
        None => format!("{:?}", f.code),
    }
}

/// Generates a per-process 64-bit seed used as the high half of 16-byte
/// `delivery.correlation` tokens so concurrent modules/restarts never collide.
fn process_correlation_seed() -> u64 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let pid = u64::from(std::process::id());
    // SplitMix64 finalizer to spread low entropy across all 64 bits.
    let mut z = nanos ^ pid.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Builds a unique 16-byte correlation token from a process seed and sequence
/// number.
pub(crate) fn make_correlation_token(seed: u64, seq: u64) -> [u8; 16] {
    let mut out = [0u8; 16];
    out[..8].copy_from_slice(&seed.to_be_bytes());
    out[8..].copy_from_slice(&seq.to_be_bytes());
    out
}

// ── Shared delivery client handle + PreparedCall tracking ───────────────────

struct DeliveryClientInner {
    client: Mutex<Option<DeliveryClient>>,
    in_flight: Mutex<HashMap<u64, Arc<PreparedCall>>>,
    next_call_id: AtomicU64,
}

/// Thread-safe handle to the active `delivery_module` consumer client plus all
/// in-flight `PreparedCall` handles (kept alive until completion or shutdown so
/// dropping never cancels an in-flight call).
#[derive(Clone)]
pub(crate) struct DeliveryClientHandle(Arc<DeliveryClientInner>);

impl Default for DeliveryClientHandle {
    fn default() -> Self {
        Self(Arc::new(DeliveryClientInner {
            client: Mutex::new(None),
            in_flight: Mutex::new(HashMap::new()),
            next_call_id: AtomicU64::new(1),
        }))
    }
}

impl fmt::Debug for DeliveryClientHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DeliveryClientHandle").finish()
    }
}

impl DeliveryClientHandle {
    pub(crate) fn set_client(&self, client: DeliveryClient) {
        *self.0.client.lock().unwrap_or_else(|e| e.into_inner()) = Some(client);
    }

    pub(crate) fn get_client(&self) -> Option<DeliveryClient> {
        self.0
            .client
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// Detaches the client and releases all in-flight prepared calls (outside
    /// any lock).
    pub(crate) fn clear(&self) {
        let old_client = self
            .0
            .client
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take();
        let calls: Vec<Arc<PreparedCall>> = {
            let mut g = self.0.in_flight.lock().unwrap_or_else(|e| e.into_inner());
            g.drain().map(|(_, c)| c).collect()
        };
        drop(calls);
        drop(old_client);
    }

    fn alloc_call_id(&self) -> u64 {
        self.0.next_call_id.fetch_add(1, Ordering::Relaxed)
    }

    fn finish_call(&self, call_id: u64) {
        let removed = self
            .0
            .in_flight
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&call_id);
        // Drop outside the mutex so Case-1 handoff never runs while holding it.
        drop(removed);
    }

    fn submit_tracked(&self, call_id: u64, prepared: PreparedCall) {
        let call = Arc::new(prepared);
        {
            let mut g = self.0.in_flight.lock().unwrap_or_else(|e| e.into_inner());
            g.insert(call_id, Arc::clone(&call));
        }
        call.submit();
    }
}

// ── Send correlation & outcome matching ──────────────────────────────────────

/// Maximum unclaimed late-arriving request_id outcomes kept when correlation
/// bytes were evicted by `delivery_module`.
const UNCLAIMED_OUTCOMES: usize = 2 * 50;

#[derive(Debug, Clone)]
enum SendOutcome {
    Delivered(String),
    Failed(String),
}

impl SendOutcome {
    fn report(self, receipt: PublishReceipt) -> DeliveryReport {
        let delivery_info = match self {
            SendOutcome::Delivered(message_hash) => delivery_info(&message_hash),
            SendOutcome::Failed(reason) => {
                tracing::warn!("delivery_module failed a send: {reason}");
                None
            }
        };
        DeliveryReport {
            receipt,
            delivery_info,
        }
    }
}

#[derive(Default)]
struct SendOutcomesInner {
    /// Active sends keyed by their 16-byte correlation token.
    by_corr: HashMap<[u8; 16], PublishReceipt>,
    /// Secondary index: `request_id` -> correlation token (for events whose
    /// correlation bytes were evicted by `delivery_module`).
    req_to_corr: HashMap<String, [u8; 16]>,
    /// Reverse index for cleanup when settled by correlation.
    corr_to_req: HashMap<[u8; 16], String>,
    /// Unclaimed outcomes keyed by `request_id` when correlation is empty and
    /// the event arrived before `send`'s `request_id` response.
    unclaimed_by_req: VecDeque<(String, SendOutcome)>,
}

/// Correlates `delivery_module` send responses and send events
/// (`message_propagated_event`, `message_sent_event`, `message_error_event`)
/// back to libchat `PublishReceipt`s using 16-byte correlation tokens (with
/// `request_id` fallback).
#[derive(Clone, Default)]
pub(crate) struct SendOutcomes(Arc<Mutex<SendOutcomesInner>>);

impl fmt::Debug for SendOutcomes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SendOutcomes").finish()
    }
}

impl SendOutcomes {
    /// Register a send BEFORE submitting `delivery.send`, so even an event
    /// that races ahead of `send`'s response correlates immediately.
    pub(crate) fn register(&self, corr: [u8; 16], receipt: PublishReceipt) {
        let mut g = self.0.lock().unwrap_or_else(|e| e.into_inner());
        g.by_corr.insert(corr, receipt);
    }

    /// Record the `request_id` returned by `delivery.send`. If an empty-
    /// correlation outcome for that `request_id` already arrived, settles it.
    pub(crate) fn record_request_id(
        &self,
        corr: [u8; 16],
        request_id: String,
    ) -> Option<DeliveryReport> {
        let mut g = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if !g.by_corr.contains_key(&corr) {
            // Already settled via correlation before send response arrived.
            return None;
        }
        if let Some(pos) = g
            .unclaimed_by_req
            .iter()
            .position(|(rid, _)| *rid == request_id)
        {
            let (_, outcome) = g.unclaimed_by_req.remove(pos)?;
            let receipt = g.by_corr.remove(&corr)?;
            return Some(outcome.report(receipt));
        }
        g.req_to_corr.insert(request_id.clone(), corr);
        g.corr_to_req.insert(corr, request_id);
        None
    }

    /// Settle a send that `delivery.send` refused immediately (or failed at the
    /// transport layer).
    pub(crate) fn fail_send(&self, corr: [u8; 16], reason: &str) -> Option<DeliveryReport> {
        let mut g = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let receipt = g.by_corr.remove(&corr)?;
        if let Some(rid) = g.corr_to_req.remove(&corr) {
            g.req_to_corr.remove(&rid);
        }
        tracing::error!("delivery_module.send failed: {reason}");
        Some(DeliveryReport {
            receipt,
            delivery_info: None,
        })
    }

    /// Handle `delivery.message_propagated_event` or `delivery.message_sent_event`.
    pub(crate) fn delivered(
        &self,
        correlation: &[u8],
        request_id: &str,
        message_hash: &str,
    ) -> Option<DeliveryReport> {
        self.settle_event(
            correlation,
            request_id,
            SendOutcome::Delivered(message_hash.to_owned()),
        )
    }

    /// Handle `delivery.message_error_event`.
    pub(crate) fn failed(
        &self,
        correlation: &[u8],
        request_id: &str,
        reason: String,
    ) -> Option<DeliveryReport> {
        self.settle_event(correlation, request_id, SendOutcome::Failed(reason))
    }

    fn settle_event(
        &self,
        correlation: &[u8],
        request_id: &str,
        outcome: SendOutcome,
    ) -> Option<DeliveryReport> {
        let mut g = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Ok(corr) = <[u8; 16]>::try_from(correlation) {
            if let Some(receipt) = g.by_corr.remove(&corr) {
                if let Some(rid) = g.corr_to_req.remove(&corr) {
                    g.req_to_corr.remove(&rid);
                }
                return Some(outcome.report(receipt));
            }
            // Non-empty correlation did not match any pending send of ours
            // (either another consumer's send or already settled).
            return None;
        }
        // Empty (or non-16-byte) correlation: try request_id fallback.
        if !request_id.is_empty() {
            if let Some(corr) = g.req_to_corr.remove(request_id) {
                g.corr_to_req.remove(&corr);
                if let Some(receipt) = g.by_corr.remove(&corr) {
                    return Some(outcome.report(receipt));
                }
            } else if correlation.is_empty() {
                if g.unclaimed_by_req.len() == UNCLAIMED_OUTCOMES {
                    g.unclaimed_by_req.pop_front();
                }
                g.unclaimed_by_req
                    .push_back((request_id.to_owned(), outcome));
            }
        }
        None
    }
}

// ── Transport & Publisher ────────────────────────────────────────────────────

/// Carries each direction of the client's delivery boundary: the outbound
/// [`SdkPublisher`], plus the inbound payload stream and the delivery reports
/// the client's worker drains.
#[derive(Debug)]
pub(crate) struct SdkDelivery {
    inbound_rx: Option<Receiver<InboundPayload>>,
    reports_rx: Option<Receiver<DeliveryReport>>,
    publisher: SdkPublisher,
}

impl SdkDelivery {
    pub(crate) fn new(
        inbound_rx: Receiver<InboundPayload>,
        reports_rx: Receiver<DeliveryReport>,
        publisher: SdkPublisher,
    ) -> Self {
        Self {
            inbound_rx: Some(inbound_rx),
            reports_rx: Some(reports_rx),
            publisher,
        }
    }

    pub(crate) fn publisher(&self) -> SdkPublisher {
        self.publisher.clone()
    }
}

impl DeliveryService for SdkDelivery {
    type Error = String;

    fn publish(&mut self, envelope: AddressedEnvelope) -> Result<PublishedId, String> {
        self.publisher.publish(envelope)
    }

    fn subscribe(&mut self, delivery_address: &str) -> Result<(), String> {
        self.publisher.subscribe(delivery_address)
    }

    fn fetch_messages(
        &mut self,
        delivery_address: &str,
        delivery_msg_ids: &[DeliveryMsgId],
    ) -> Result<(), String> {
        self.publisher
            .fetch_messages(delivery_address, delivery_msg_ids)
    }
}

impl Transport for SdkDelivery {
    fn inbound(&mut self) -> Receiver<InboundPayload> {
        self.inbound_rx
            .take()
            .expect("SdkDelivery::inbound called more than once")
    }

    fn delivery_reports(&mut self) -> Receiver<DeliveryReport> {
        self.reports_rx
            .take()
            .expect("SdkDelivery::delivery_reports called more than once")
    }
}

/// The outbound half of the delivery boundary. Clonable, so a consumer that only
/// publishes holds its own handle without a second claim on the inbound stream.
#[derive(Clone, Debug)]
pub(crate) struct SdkPublisher {
    subscribe_tx: Sender<String>,
    subscribes: Subscribes,
    delivery: DeliveryClientHandle,
    outcomes: SendOutcomes,
    reports_tx: Sender<DeliveryReport>,
    corr_seed: u64,
    sends: Arc<AtomicU64>,
}

impl SdkPublisher {
    pub(crate) fn new(
        subscribe_tx: Sender<String>,
        subscribes: Subscribes,
        delivery: DeliveryClientHandle,
        outcomes: SendOutcomes,
        reports_tx: Sender<DeliveryReport>,
    ) -> Self {
        Self {
            subscribe_tx,
            subscribes,
            delivery,
            outcomes,
            reports_tx,
            corr_seed: process_correlation_seed(),
            sends: Arc::default(),
        }
    }
}

/// The subscriptions sent to `delivery_module` that it has not answered yet.
/// The event consumer lists a conversation the core reports started only once
/// this is empty (`inbound::run_events`), so the conversation's topic is live
/// by then.
#[derive(Clone, Debug)]
pub(crate) struct Subscribes {
    state: Arc<(Mutex<SubscribesState>, Condvar)>,
    delivery: DeliveryClientHandle,
}

impl Default for Subscribes {
    fn default() -> Self {
        Self::new(DeliveryClientHandle::default())
    }
}

#[derive(Debug, Default)]
struct SubscribesState {
    unanswered: usize,
    closed: bool,
}

impl Subscribes {
    pub(crate) fn new(delivery: DeliveryClientHandle) -> Self {
        Self {
            state: Arc::new((Mutex::new(SubscribesState::default()), Condvar::new())),
            delivery,
        }
    }

    /// Subscribes `topic` with `delivery_module`, counted until it answers.
    pub(crate) fn send(&self, topic: &str) {
        let Ok(content_topic) = BoundedText::<1, 512>::new(topic).map(dt::ContentTopic) else {
            tracing::error!("delivery_module.subscribe: invalid content topic {topic:?}");
            return;
        };
        let Some(client) = self.delivery.get_client() else {
            tracing::warn!("delivery_module.subscribe({topic}): no active delivery client");
            return;
        };

        self.sent();
        let subscribes = self.clone();
        let handle = self.delivery.clone();
        let call_id = handle.alloc_call_id();
        let topic_owned = topic.to_owned();
        let req = dt::SubscribeRequest { content_topic };

        match client.prepare_subscribe(&req, None, move |res| {
            match res {
                Ok(dt::SubscribeResponse::Map(_)) => {}
                Ok(dt::SubscribeResponse::MapFailure(f)) => {
                    tracing::error!(
                        "delivery_module.subscribe({topic_owned}) failed: {}",
                        format_delivery_failure(&f.failure)
                    );
                }
                Err(e) => {
                    tracing::error!(
                        "delivery_module.subscribe({topic_owned}) error: {}",
                        crate::logos_module::format_sdk_failure(&e)
                    );
                }
            }
            subscribes.answered();
            handle.finish_call(call_id);
        }) {
            Ok(prepared) => self.delivery.submit_tracked(call_id, prepared),
            Err(e) => {
                tracing::error!(
                    "delivery_module.subscribe({topic}) prepare failed: {}",
                    crate::logos_module::format_sdk_failure(&e)
                );
                self.answered();
            }
        }
    }

    /// Returns once `delivery_module` has answered every subscription sent so
    /// far, or once [`Self::close`] is called.
    pub(crate) fn wait_answered(&self) {
        let (state, changed) = &*self.state;
        let state = state.lock().unwrap_or_else(|e| e.into_inner());
        let _state = changed
            .wait_while(state, |s| s.unanswered > 0 && !s.closed)
            .unwrap_or_else(|e| e.into_inner());
    }

    /// Ends every wait for good. Shutdown calls it before joining the event
    /// consumer.
    pub(crate) fn close(&self) {
        self.update(|s| s.closed = true);
    }

    fn sent(&self) {
        self.update(|s| s.unanswered += 1);
    }

    fn answered(&self) {
        self.update(|s| s.unanswered = s.unanswered.saturating_sub(1));
    }

    fn update(&self, change: impl FnOnce(&mut SubscribesState)) {
        let (state, changed) = &*self.state;
        change(&mut state.lock().unwrap_or_else(|e| e.into_inner()));
        changed.notify_all();
    }
}

impl DeliveryService for SdkPublisher {
    type Error = String;

    fn publish(&mut self, envelope: AddressedEnvelope) -> Result<PublishedId, String> {
        let topic = content_topic_for(&envelope.delivery_address);
        let content_topic = BoundedText::<1, 512>::new(&topic)
            .map(dt::ContentTopic)
            .map_err(|_| format!("invalid content topic: {topic}"))?;
        let payload = BoundedBytes::<0, 1048576>::new(envelope.data)
            .map_err(|_| "payload exceeds 1 MiB delivery_module limit".to_owned())?;

        let seq = self.sends.fetch_add(1, Ordering::Relaxed);
        let corr = make_correlation_token(self.corr_seed, seq);
        let receipt = PublishReceipt::from(corr.to_vec());

        let Some(client) = self.delivery.get_client() else {
            tracing::warn!("delivery_module.send: no active delivery route yet");
            let _ = self.reports_tx.send(DeliveryReport {
                receipt: receipt.clone(),
                delivery_info: None,
            });
            return Ok(PublishedId::Pending(receipt));
        };

        let correlation = BoundedBytes::<0, 32>::new(corr.to_vec())
            .map(dt::Correlation)
            .expect("16 bytes fits 0..=32");
        let req = dt::SendRequest {
            content_topic,
            payload,
            correlation: Some(correlation),
            ephemeral: None,
        };

        // Register BEFORE submitting so events racing ahead of send's response
        // still correlate cleanly.
        self.outcomes.register(corr, receipt.clone());

        let outcomes = self.outcomes.clone();
        let reports_tx = self.reports_tx.clone();
        let handle = self.delivery.clone();
        let call_id = handle.alloc_call_id();

        match client.prepare_send(&req, None, move |res| {
            let report = match res {
                Ok(dt::SendResponse::MapRequestId(ok)) => {
                    outcomes.record_request_id(corr, ok.request_id.0.into_string())
                }
                Ok(dt::SendResponse::MapFailure(f)) => {
                    outcomes.fail_send(corr, &format_delivery_failure(&f.failure))
                }
                Err(e) => outcomes.fail_send(corr, &crate::logos_module::format_sdk_failure(&e)),
            };
            if let Some(report) = report {
                let _ = reports_tx.send(report);
            }
            handle.finish_call(call_id);
        }) {
            Ok(prepared) => self.delivery.submit_tracked(call_id, prepared),
            Err(e) => {
                if let Some(report) =
                    self.outcomes
                        .fail_send(corr, &crate::logos_module::format_sdk_failure(&e))
                {
                    let _ = self.reports_tx.send(report);
                }
            }
        }

        Ok(PublishedId::Pending(receipt))
    }

    fn subscribe(&mut self, delivery_address: &str) -> Result<(), String> {
        let topic = content_topic_for(delivery_address);
        // Queue subscriptions until delivery_module reports Running; the bridge
        // drains `subscribe_rx` as soon as the node is running.
        if !crate::module::with_display(|d| d.delivery_state.started) {
            return self.subscribe_tx.send(topic).map_err(|e| e.to_string());
        }
        self.subscribes.send(&topic);
        Ok(())
    }

    fn fetch_messages(
        &mut self,
        delivery_address: &str,
        delivery_msg_ids: &[DeliveryMsgId],
    ) -> Result<(), String> {
        // delivery_module v1 does not expose a store_query method; recovered
        // history arrives via `delivery.message_received_event` (`source: History`).
        tracing::debug!(
            "fetch_messages({delivery_address}, {} ids): history arrives via delivery_module message_received_event",
            delivery_msg_ids.len()
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn wait_ends(subscribes: &Subscribes, within: Duration) -> bool {
        let (done_tx, done_rx) = std::sync::mpsc::channel();
        let waiting = subscribes.clone();
        std::thread::spawn(move || {
            waiting.wait_answered();
            let _ = done_tx.send(());
        });
        done_rx.recv_timeout(within).is_ok()
    }

    fn receipt(n: u8) -> PublishReceipt {
        PublishReceipt::from(vec![n])
    }

    fn info(bytes: &[u8]) -> DeliveryInfo {
        DeliveryInfo {
            delivery_msg_id: DeliveryMsgId::from(bytes.to_vec()),
        }
    }

    fn names(report: Option<DeliveryReport>) -> Option<(PublishReceipt, Option<DeliveryInfo>)> {
        report.map(|r| (r.receipt, r.delivery_info))
    }

    #[test]
    fn a_wait_ends_once_every_subscribe_is_answered() {
        let subscribes = Subscribes::default();
        subscribes.sent();
        subscribes.sent();
        subscribes.answered();
        assert!(!wait_ends(&subscribes, Duration::from_millis(100)));
        subscribes.answered();
        assert!(wait_ends(&subscribes, Duration::from_secs(5)));
    }

    #[test]
    fn close_ends_a_wait_on_an_unanswered_subscribe() {
        let subscribes = Subscribes::default();
        subscribes.sent();
        subscribes.close();
        assert!(wait_ends(&subscribes, Duration::from_secs(5)));
    }

    #[test]
    fn a_message_hash_names_its_bytes() {
        assert_eq!(
            delivery_info("0x0a0bff"),
            Some(DeliveryInfo {
                delivery_msg_id: DeliveryMsgId::from(vec![0x0a, 0x0b, 0xff]),
            })
        );
    }

    #[test]
    fn an_unreadable_message_hash_names_nothing() {
        assert_eq!(delivery_info("0a0bff"), None);
        assert_eq!(delivery_info("0xzz"), None);
    }

    #[test]
    fn correlation_token_is_16_bytes_and_unique() {
        let a = make_correlation_token(0x1122_3344_5566_7788, 1);
        let b = make_correlation_token(0x1122_3344_5566_7788, 2);
        assert_eq!(a.len(), 16);
        assert_ne!(a, b);
    }

    #[test]
    fn propagated_send_correlates_by_token_and_ignores_late_error() {
        let outcomes = SendOutcomes::default();
        let corr = make_correlation_token(1, 1);
        outcomes.register(corr, receipt(1));

        assert_eq!(
            names(outcomes.delivered(&corr, "req-1", "0x0a")),
            Some((receipt(1), Some(info(&[0x0a]))))
        );
        // Late message_sent_event or message_error_event after propagation is a no-op.
        assert!(outcomes.delivered(&corr, "req-1", "0x0a").is_none());
        assert!(outcomes
            .failed(&corr, "req-1", "expired".into())
            .is_none());
    }

    #[test]
    fn failed_send_event_reports_no_delivery_id() {
        let outcomes = SendOutcomes::default();
        let corr = make_correlation_token(1, 2);
        outcomes.register(corr, receipt(2));

        assert_eq!(
            names(outcomes.failed(&corr, "req-2", "no-peers".into())),
            Some((receipt(2), None))
        );
        assert!(outcomes.delivered(&corr, "req-2", "0x0b").is_none());
    }

    #[test]
    fn another_consumers_correlation_reports_nothing() {
        let outcomes = SendOutcomes::default();
        let mine = make_correlation_token(1, 1);
        let other = make_correlation_token(2, 1);
        outcomes.register(mine, receipt(1));

        assert!(outcomes.delivered(&other, "req-other", "0x0b").is_none());
        assert!(outcomes.failed(&other, "req-other", "no-peers".into()).is_none());
    }

    #[test]
    fn empty_correlation_falls_back_to_request_id() {
        let outcomes = SendOutcomes::default();
        let corr = make_correlation_token(1, 3);
        outcomes.register(corr, receipt(3));

        // Event arrives before send's request_id response with empty correlation.
        assert!(outcomes.delivered(&[], "req-3", "0x0c").is_none());
        assert_eq!(
            names(outcomes.record_request_id(corr, "req-3".into())),
            Some((receipt(3), Some(info(&[0x0c]))))
        );
    }

    #[test]
    fn immediate_send_failure_settles_receipt() {
        let outcomes = SendOutcomes::default();
        let corr = make_correlation_token(1, 4);
        outcomes.register(corr, receipt(4));

        assert_eq!(
            names(outcomes.fail_send(corr, "NotStarted")),
            Some((receipt(4), None))
        );
        assert!(outcomes.delivered(&corr, "req-4", "0x0d").is_none());
    }
}
