//! Background workers bridging `delivery_module` v1 and the libchat client.
//!
//! Two workers run alongside the client's own inbound worker:
//! * The bridge ([`run_bridge`]) owns the `logos_sdk::consumer::RouteSet` and
//!   event subscriptions to `delivery_module`. On [`BootstrapCmd::Connect`] it
//!   opens a route to `delivery_module`, subscribes to its events
//!   (`message_received_event`, `message_propagated_event`,
//!   `message_sent_event`, `message_error_event`, `node_state_changed_event`,
//!   `connection_status_changed_event`), ensures the node is running, checks
//!   connectivity, and drains queued topic subscriptions. On
//!   [`BootstrapCmd::Stop`] it unsubscribes and closes the `RouteSet` cleanly.
//! * The event consumer ([`run_events`]) drains the client's `Event` stream and
//!   records each observation in the display history, publishing the matching
//!   contract events (outside any mutex).

use std::collections::{HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crossbeam_channel::{select, Receiver, Sender};
use logos_generic_chat::{ConversationClass, DeliveryReport, Event, InboundPayload};
use logos_sdk::consumer::{RouteSet, Subscription};
use logos_sdk::failure::ErrorCode;

use crate::actions::{
    record_conversation_started, record_delivery_error, record_delivery_node_stopped,
    record_delivery_running, record_delivery_starting, record_members_changed,
    record_message_delivered, record_message_received, update_delivery_state,
};
use crate::delivery::{
    delivery_info, format_delivery_failure, DeliveryClientHandle, SendOutcomes, Subscribes,
    TOPIC_PREFIX,
};
use crate::generated::delivery_module_client::Client as DeliveryClient;
use crate::generated::delivery_module_types::delivery as dt;
use crate::logos_module;
use crate::module::{with_display, DeliveryStateKind};
use crate::persistence::ConversationKind;

const POLL_INTERVAL: Duration = Duration::from_millis(50);

/// Control commands sent to the bridge worker.
pub(crate) enum BootstrapCmd {
    /// Open (or re-open) the route to `delivery_module` and synchronize its
    /// lifecycle & connectivity state.
    Connect,
    /// Unsubscribe, close the route set, and exit the bridge thread.
    Stop,
}

enum DeliveryEvent {
    MessageReceived(dt::MessageReceivedEvent),
    MessagePropagated(dt::MessagePropagatedEvent),
    MessageSent(dt::MessageSentEvent),
    MessageError(dt::MessageErrorEvent),
    NodeStateChanged(dt::NodeStateChangedEvent),
    ConnectionStatusChanged(dt::ConnectionStatusChangedEvent),
    RouteEnded(ErrorCode),
}

pub(crate) fn spawn_bridge(
    stop: Arc<AtomicBool>,
    bootstrap_rx: Receiver<BootstrapCmd>,
    inbound_tx: Sender<InboundPayload>,
    subscribe_rx: Receiver<String>,
    subscribes: Subscribes,
    delivery_handle: DeliveryClientHandle,
    outcomes: SendOutcomes,
    reports_tx: Sender<DeliveryReport>,
) -> JoinHandle<()> {
    thread::Builder::new()
        .name("rust-chat-bridge".into())
        .spawn(move || {
            run_bridge(
                stop,
                bootstrap_rx,
                inbound_tx,
                subscribe_rx,
                subscribes,
                delivery_handle,
                outcomes,
                reports_tx,
            )
        })
        .expect("failed to spawn bridge thread")
}

pub(crate) fn spawn_events(events: Receiver<Event>, subscribes: Subscribes) -> JoinHandle<()> {
    thread::Builder::new()
        .name("rust-chat-events".into())
        .spawn(move || run_events(events, subscribes))
        .expect("failed to spawn events thread")
}

struct ActiveDelivery {
    route_set: RouteSet,
    client: DeliveryClient,
    subs: Vec<Subscription>,
}

impl ActiveDelivery {
    fn teardown(mut self, delivery_handle: &DeliveryClientHandle) {
        delivery_handle.clear();
        for sub in self.subs.drain(..) {
            let _ = sub.unsubscribe();
        }
        self.route_set.close();
    }
}

#[allow(clippy::too_many_arguments)]
fn run_bridge(
    stop: Arc<AtomicBool>,
    bootstrap_rx: Receiver<BootstrapCmd>,
    inbound_tx: Sender<InboundPayload>,
    subscribe_rx: Receiver<String>,
    subscribes: Subscribes,
    delivery_handle: DeliveryClientHandle,
    outcomes: SendOutcomes,
    reports_tx: Sender<DeliveryReport>,
) {
    let (event_tx, event_rx) = crossbeam_channel::unbounded::<DeliveryEvent>();
    let mut active: Option<ActiveDelivery> = None;
    let mut seen = SeenMessages::default();

    let report = |maybe: Option<DeliveryReport>| {
        if let Some(r) = maybe {
            let _ = reports_tx.send(r);
        }
    };

    while !stop.load(Ordering::SeqCst) {
        select! {
            recv(bootstrap_rx) -> cmd => match cmd {
                Ok(BootstrapCmd::Connect) => {
                    if let Some(old) = active.take() {
                        old.teardown(&delivery_handle);
                    }
                    match connect_delivery(&event_tx, &delivery_handle) {
                        Ok(conn) => {
                            let client = conn.client.clone();
                            active = Some(conn);
                            sync_delivery_node(&client, &subscribe_rx, &subscribes);
                        }
                        Err(detail) => {
                            record_delivery_error(&detail);
                        }
                    }
                }
                Ok(BootstrapCmd::Stop) | Err(_) => break,
            },
            recv(event_rx) -> evt => match evt {
                Ok(DeliveryEvent::MessageReceived(msg)) => {
                    forward_message(msg, &inbound_tx, &mut seen);
                }
                Ok(DeliveryEvent::MessagePropagated(ev)) => {
                    report(outcomes.delivered(
                        ev.correlation.0.as_bytes(),
                        ev.request_id.0.as_str(),
                        ev.message_hash.0.as_str(),
                    ));
                }
                Ok(DeliveryEvent::MessageSent(ev)) => {
                    report(outcomes.delivered(
                        ev.correlation.0.as_bytes(),
                        ev.request_id.0.as_str(),
                        ev.message_hash.0.as_str(),
                    ));
                }
                Ok(DeliveryEvent::MessageError(ev)) => {
                    let detail = match &ev.detail {
                        Some(d) => format!("{:?}: {}", ev.reason, d.as_str()),
                        None => format!("{:?}", ev.reason),
                    };
                    report(outcomes.failed(
                        ev.correlation.0.as_bytes(),
                        ev.request_id.0.as_str(),
                        detail,
                    ));
                }
                Ok(DeliveryEvent::NodeStateChanged(ev)) => {
                    let client = active.as_ref().map(|a| a.client.clone());
                    handle_node_state_changed(
                        ev,
                        client.as_ref(),
                        &subscribe_rx,
                        &subscribes,
                    );
                }
                Ok(DeliveryEvent::ConnectionStatusChanged(ev)) => {
                    handle_connection_status(&ev.status);
                }
                Ok(DeliveryEvent::RouteEnded(code)) => {
                    tracing::warn!("delivery_module route ended ({code:?})");
                    if let Some(old) = active.take() {
                        old.teardown(&delivery_handle);
                    }
                    record_delivery_error(&format!("delivery_module route ended ({code:?})"));
                }
                Err(_) => break,
            },
            default(POLL_INTERVAL) => {}
        }

        forward_subscriptions(&subscribe_rx, &subscribes);
    }

    if let Some(old) = active.take() {
        old.teardown(&delivery_handle);
    }
}

fn connect_delivery(
    event_tx: &Sender<DeliveryEvent>,
    delivery_handle: &DeliveryClientHandle,
) -> Result<ActiveDelivery, String> {
    let services = logos_module::current_services()
        .ok_or_else(|| "chat_module has no active runtime services".to_owned())?;
    let route_set = RouteSet::new(services)
        .map_err(|e| format!("create RouteSet failed: {}", logos_module::format_sdk_failure(&e)))?;

    let tx_end = event_tx.clone();
    let (client, _route) = match logos_module::open_delivery_route(
        &route_set,
        Some(Box::new(move |code| {
            let _ = tx_end.send(DeliveryEvent::RouteEnded(code));
        })),
    ) {
        Ok(pair) => pair,
        Err(e) => {
            route_set.close();
            return Err(format!(
                "open route to delivery_module failed: {}",
                logos_module::format_sdk_failure(&e)
            ));
        }
    };

    let subs = match subscribe_all(&client, event_tx) {
        Ok(subs) => subs,
        Err(e) => {
            route_set.close();
            return Err(e);
        }
    };

    delivery_handle.set_client(client.clone());
    Ok(ActiveDelivery {
        route_set,
        client,
        subs,
    })
}

fn subscribe_all(
    client: &DeliveryClient,
    event_tx: &Sender<DeliveryEvent>,
) -> Result<Vec<Subscription>, String> {
    let mut subs = Vec::with_capacity(6);

    let tx = event_tx.clone();
    subs.push(
        client
            .subscribe_message_received_event(
                move |ev| {
                    let _ = tx.send(DeliveryEvent::MessageReceived(ev));
                },
                None,
            )
            .map_err(|e| {
                format!(
                    "subscribe(message_received_event) failed: {}",
                    logos_module::format_sdk_failure(&e)
                )
            })?,
    );

    let tx = event_tx.clone();
    subs.push(
        client
            .subscribe_message_propagated_event(
                move |ev| {
                    let _ = tx.send(DeliveryEvent::MessagePropagated(ev));
                },
                None,
            )
            .map_err(|e| {
                format!(
                    "subscribe(message_propagated_event) failed: {}",
                    logos_module::format_sdk_failure(&e)
                )
            })?,
    );

    let tx = event_tx.clone();
    subs.push(
        client
            .subscribe_message_sent_event(
                move |ev| {
                    let _ = tx.send(DeliveryEvent::MessageSent(ev));
                },
                None,
            )
            .map_err(|e| {
                format!(
                    "subscribe(message_sent_event) failed: {}",
                    logos_module::format_sdk_failure(&e)
                )
            })?,
    );

    let tx = event_tx.clone();
    subs.push(
        client
            .subscribe_message_error_event(
                move |ev| {
                    let _ = tx.send(DeliveryEvent::MessageError(ev));
                },
                None,
            )
            .map_err(|e| {
                format!(
                    "subscribe(message_error_event) failed: {}",
                    logos_module::format_sdk_failure(&e)
                )
            })?,
    );

    let tx = event_tx.clone();
    subs.push(
        client
            .subscribe_node_state_changed_event(
                move |ev| {
                    let _ = tx.send(DeliveryEvent::NodeStateChanged(ev));
                },
                None,
            )
            .map_err(|e| {
                format!(
                    "subscribe(node_state_changed_event) failed: {}",
                    logos_module::format_sdk_failure(&e)
                )
            })?,
    );

    let tx = event_tx.clone();
    match client.subscribe_connection_status_changed_event(
        move |ev| {
            let _ = tx.send(DeliveryEvent::ConnectionStatusChanged(ev));
        },
        None,
    ) {
        Ok(sub) => subs.push(sub),
        Err(e) => {
            tracing::error!(
                "subscribe(connection_status_changed_event) failed: {}",
                logos_module::format_sdk_failure(&e)
            );
        }
    }

    Ok(subs)
}

/// Checks `delivery_module.node_state()`, calls `delivery_module.start()` if
/// `Stopped` or `Failed`, queries `connection_status()` once `Running`, and
/// drains queued topic subscriptions.
fn sync_delivery_node(
    client: &DeliveryClient,
    subscribe_rx: &Receiver<String>,
    subscribes: &Subscribes,
) {
    // logosd manages the shared delivery_module instance.
    record_delivery_starting(true);

    match client.node_state(&dt::NodeStateRequest {}) {
        Ok(dt::NodeStateResponse::MapState(st)) => match st.state {
            dt::NodeStatus::Running => {
                let initial = query_initial_connectivity(client);
                record_delivery_running(initial);
                forward_subscriptions(subscribe_rx, subscribes);
            }
            dt::NodeStatus::Starting => {
                tracing::info!("delivery_module is starting; waiting for node_state_changed_event");
            }
            dt::NodeStatus::Stopped | dt::NodeStatus::Failed => {
                tracing::info!(
                    "delivery_module is {:?}; invoking delivery.start()",
                    st.state
                );
                match client.start(&dt::StartRequest {}) {
                    Ok(dt::StartResponse::MapState(started)) => match started.state {
                        dt::NodeStatus::Running => {
                            let initial = query_initial_connectivity(client);
                            record_delivery_running(initial);
                            forward_subscriptions(subscribe_rx, subscribes);
                        }
                        dt::NodeStatus::Starting => {
                            tracing::info!(
                                "delivery_module.start returned starting; waiting for running"
                            );
                        }
                        other => {
                            record_delivery_error(&format!(
                                "delivery_module.start returned unexpected state {other:?}"
                            ));
                        }
                    },
                    Ok(dt::StartResponse::MapFailure(f)) => {
                        record_delivery_error(&format!(
                            "delivery_module.start failed: {}",
                            format_delivery_failure(&f.failure)
                        ));
                    }
                    Err(e) => {
                        record_delivery_error(&format!(
                            "delivery_module.start error: {}",
                            logos_module::format_sdk_failure(&e)
                        ));
                    }
                }
            }
            dt::NodeStatus::Stopping => {
                record_delivery_error("delivery_module is stopping");
            }
        },
        Ok(dt::NodeStateResponse::MapFailure(f)) => {
            record_delivery_error(&format!(
                "delivery_module.node_state failed: {}",
                format_delivery_failure(&f.failure)
            ));
        }
        Err(e) => {
            record_delivery_error(&format!(
                "delivery_module.node_state error: {}",
                logos_module::format_sdk_failure(&e)
            ));
        }
    }
}

fn query_initial_connectivity(client: &DeliveryClient) -> DeliveryStateKind {
    match client.connection_status(&dt::ConnectionStatusRequest {}) {
        Ok(dt::ConnectionStatusResponse::MapStatus(s)) => map_connectivity_status(&s.status),
        Ok(dt::ConnectionStatusResponse::MapFailure(f)) => {
            tracing::warn!(
                "delivery_module.connection_status failed: {}",
                format_delivery_failure(&f.failure)
            );
            DeliveryStateKind::Online
        }
        Err(e) => {
            tracing::warn!(
                "delivery_module.connection_status error: {}",
                logos_module::format_sdk_failure(&e)
            );
            DeliveryStateKind::Online
        }
    }
}

fn handle_node_state_changed(
    ev: dt::NodeStateChangedEvent,
    client: Option<&DeliveryClient>,
    subscribe_rx: &Receiver<String>,
    subscribes: &Subscribes,
) {
    match ev.state {
        dt::NodeStatus::Running => {
            let initial = client
                .map(query_initial_connectivity)
                .unwrap_or(DeliveryStateKind::Online);
            record_delivery_running(initial);
            forward_subscriptions(subscribe_rx, subscribes);
        }
        dt::NodeStatus::Starting => {
            record_delivery_starting(true);
        }
        dt::NodeStatus::Failed => {
            let detail = match &ev.reason {
                Some(r) => format!("delivery_module failed: {}", r.as_str()),
                None => "delivery_module failed".to_owned(),
            };
            record_delivery_error(&detail);
        }
        dt::NodeStatus::Stopped | dt::NodeStatus::Stopping => {
            record_delivery_node_stopped();
        }
    }
}

fn handle_connection_status(status: &dt::ConnectivityStatus) {
    let next = with_display(|d| connection_transition(d.delivery_state.started, status));
    if let Some(next) = next {
        update_delivery_state(next, "");
    }
}

/// Maps `delivery.connectivity_status` to `chat.delivery_state`.
pub(crate) fn map_connectivity_status(status: &dt::ConnectivityStatus) -> DeliveryStateKind {
    match status {
        dt::ConnectivityStatus::Connected | dt::ConnectivityStatus::PartiallyConnected => {
            DeliveryStateKind::Online
        }
        dt::ConnectivityStatus::Disconnected => DeliveryStateKind::Offline,
    }
}

/// Connectivity events are ignored until `delivery_module` has reported
/// `Running`; once running they drive `Online` / `Offline`.
pub(crate) fn connection_transition(
    started: bool,
    status: &dt::ConnectivityStatus,
) -> Option<DeliveryStateKind> {
    if !started {
        return None;
    }
    Some(map_connectivity_status(status))
}

/// Filter `delivery.message_received_event` to chat topics and forward unseen
/// payloads to the libchat client's inbound channel.
fn forward_message(
    msg: dt::MessageReceivedEvent,
    inbound_tx: &Sender<InboundPayload>,
    seen: &mut SeenMessages,
) {
    if !msg.content_topic.0.as_str().starts_with(TOPIC_PREFIX) {
        return;
    }
    let hash = msg.message_hash.0.as_str();
    if !hash.is_empty() && !seen.first_sighting(hash) {
        tracing::debug!("inbound: dropped a repeat of {hash} ({:?})", msg.source);
        return;
    }
    let _ = inbound_tx.send(InboundPayload {
        data: msg.payload.into_vec(),
        delivery_info: delivery_info(hash),
    });
}

const SEEN_CAPACITY: usize = 10_000;

/// Recently forwarded message hashes. `delivery_module` can re-deliver a
/// message across live and Store history catch-up.
#[derive(Default)]
struct SeenMessages {
    hashes: HashSet<String>,
    order: VecDeque<String>,
}

impl SeenMessages {
    fn first_sighting(&mut self, hash: &str) -> bool {
        if self.hashes.contains(hash) {
            return false;
        }
        if self.order.len() == SEEN_CAPACITY {
            if let Some(oldest) = self.order.pop_front() {
                self.hashes.remove(&oldest);
            }
        }
        self.hashes.insert(hash.to_owned());
        self.order.push_back(hash.to_owned());
        true
    }
}

/// Forward queued topic subscriptions once `delivery_module` is running.
fn forward_subscriptions(subscribe_rx: &Receiver<String>, subscribes: &Subscribes) {
    if !with_display(|d| d.delivery_state.started) {
        return;
    }
    while let Ok(topic) = subscribe_rx.try_recv() {
        subscribes.send(&topic);
    }
}

/// Drain the client's event stream until the client is dropped.
fn run_events(events: Receiver<Event>, subscribes: Subscribes) {
    for event in events {
        match event {
            Event::ConversationStarted { convo_id, class } => {
                subscribes.wait_answered();
                record_conversation_started(&convo_id, kind_for_class(class));
            }
            Event::MessageReceived {
                convo_id,
                content,
                sender,
                ..
            } => {
                record_message_received(
                    &convo_id,
                    &content,
                    &sender.account().to_string(),
                    &sender.signer().to_string(),
                );
            }
            Event::ConversationMembersChanged { convo_id } => {
                record_members_changed(&convo_id);
            }
            Event::MessageDelivered {
                convo_id,
                message_id,
            } => {
                record_message_delivered(&convo_id, &message_id);
            }
            Event::InboundError { message } => {
                tracing::warn!("inbound error: {message}");
            }
            _ => {}
        }
    }
}

fn kind_for_class(class: ConversationClass) -> ConversationKind {
    match class {
        ConversationClass::Dm => ConversationKind::Direct,
        ConversationClass::Group => ConversationKind::Group,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use logos_generic_chat::{DeliveryInfo, DeliveryMsgId};
    use logos_sdk::typed::{BoundedBytes, BoundedText};

    fn info(bytes: &[u8]) -> DeliveryInfo {
        DeliveryInfo {
            delivery_msg_id: DeliveryMsgId::from(bytes.to_vec()),
        }
    }

    fn received_event(
        hash: &str,
        topic: &str,
        payload: &[u8],
        source: dt::MessageSource,
    ) -> dt::MessageReceivedEvent {
        dt::MessageReceivedEvent {
            content_topic: dt::ContentTopic(BoundedText::new(topic).unwrap()),
            message_hash: dt::MessageHash(BoundedText::new(hash).unwrap()),
            payload: BoundedBytes::new(payload.to_vec()).unwrap(),
            source,
            timestamp_ns: 42_000_000,
        }
    }

    #[test]
    fn forwards_chat_topic_message_and_ignores_other_topics() {
        let (tx, rx) = crossbeam_channel::unbounded();
        let mut seen = SeenMessages::default();

        forward_message(
            received_event("0x0a0b", "/other-app/1/x/proto", b"ignore", dt::MessageSource::Live),
            &tx,
            &mut seen,
        );
        assert!(rx.try_recv().is_err());

        forward_message(
            received_event(
                "0x0a0b",
                "/logos-chat/1/alice/proto",
                b"chat invite",
                dt::MessageSource::Live,
            ),
            &tx,
            &mut seen,
        );

        let inbound = rx.try_recv().unwrap();
        assert_eq!(inbound.data, b"chat invite");
        assert_eq!(inbound.delivery_info, Some(info(&[0x0a, 0x0b])));
    }

    #[test]
    fn history_and_live_copies_of_same_hash_forward_once() {
        let (tx, rx) = crossbeam_channel::unbounded();
        let mut seen = SeenMessages::default();

        forward_message(
            received_event("0x0a0b", "/logos-chat/1/alice/proto", b"hi", dt::MessageSource::History),
            &tx,
            &mut seen,
        );
        forward_message(
            received_event("0x0a0b", "/logos-chat/1/alice/proto", b"hi", dt::MessageSource::Live),
            &tx,
            &mut seen,
        );

        let inbound = rx.try_recv().unwrap();
        assert_eq!(inbound.data, b"hi");
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn a_message_is_forwarded_once() {
        let mut seen = SeenMessages::default();

        assert!(seen.first_sighting("0xa"));
        assert!(seen.first_sighting("0xb"));
        assert!(!seen.first_sighting("0xa"));
    }

    #[test]
    fn the_oldest_hash_is_forgotten_at_capacity() {
        let mut seen = SeenMessages::default();
        for i in 0..SEEN_CAPACITY {
            assert!(seen.first_sighting(&i.to_string()));
        }

        assert!(seen.first_sighting("one more"));
        assert!(seen.first_sighting("0"));
        assert!(!seen.first_sighting(&(SEEN_CAPACITY - 1).to_string()));
    }

    #[test]
    fn connectivity_status_maps_each_cddl_variant() {
        assert_eq!(
            map_connectivity_status(&dt::ConnectivityStatus::Connected),
            DeliveryStateKind::Online
        );
        assert_eq!(
            map_connectivity_status(&dt::ConnectivityStatus::PartiallyConnected),
            DeliveryStateKind::Online
        );
        assert_eq!(
            map_connectivity_status(&dt::ConnectivityStatus::Disconnected),
            DeliveryStateKind::Offline
        );
    }

    #[test]
    fn connectivity_ignored_until_started() {
        assert_eq!(
            connection_transition(false, &dt::ConnectivityStatus::Connected),
            None
        );
        assert_eq!(
            connection_transition(false, &dt::ConnectivityStatus::Disconnected),
            None
        );
    }

    #[test]
    fn connectivity_drives_state_once_started() {
        assert_eq!(
            connection_transition(true, &dt::ConnectivityStatus::Disconnected),
            Some(DeliveryStateKind::Offline)
        );
        assert_eq!(
            connection_transition(true, &dt::ConnectivityStatus::Connected),
            Some(DeliveryStateKind::Online)
        );
        assert_eq!(
            connection_transition(true, &dt::ConnectivityStatus::PartiallyConnected),
            Some(DeliveryStateKind::Online)
        );
    }

    #[test]
    fn class_maps_to_contract_kind() {
        assert_eq!(
            kind_for_class(ConversationClass::Dm),
            ConversationKind::Direct
        );
        assert_eq!(
            kind_for_class(ConversationClass::Group),
            ConversationKind::Group
        );
    }
}
