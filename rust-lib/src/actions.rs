//! Business operations. Each is a single semantic operation that owns its
//! locking: operations that call into libchat take the client lock ([`module`])
//! for the call; the read methods and the recording of results take the display
//! lock ([`with_display`]). A mutation takes the client lock then the display
//! lock — never the reverse — so the two can't deadlock.
//!
//! All `services.publish(...)` event emissions happen strictly AFTER releasing
//! any held mutex.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use account_log::{
    AccountEntry, AccountLog, AccountLogDraft, AccountLogError, Ed25519SigningKey, EntryData,
};
use components::{CachedAuth, HttpAuthClient};
use logos_account::{
    Account, AccountError, AccountProvider, AccountPublisher, AccountResolver, ChatRead, ChatWrite,
    Ed25519VerifyingKey, ProfileRead, ProfileWrite,
};
use logos_generic_chat::{
    ChatClientBuilder, ClientError, ContactRegistry, DebugData, GroupMetadata, Installation,
    PendingInstallation, RegistryPublishMode, SqliteStore, StorageConfig,
};
use message_store::Direction;

use crate::delivery::{DeliveryClientHandle, SdkDelivery, SdkPublisher, SendOutcomes, Subscribes};
use crate::display_name::DisplayNameError;
use crate::generated::chat_module_types::chat as t;
use crate::inbound::BootstrapCmd;
use crate::logos_module::{
    bounded_text_or_empty, bounded_text_truncate, config_contact_registry_url, map_delivery_state,
    state_dir,
};
use crate::module::{
    module, now_ms, short_label, with_display, with_display_mut, Client, DeliveryState,
    DeliveryStateKind, Display, ModuleState, LIBCHAT_PERSISTENCE_ENABLED,
};
use crate::names::Names;
use crate::persistence::{self, display_message, ChatSession, ConversationKind};

/// The devnet registry: DirectV1 publishes this installation's key package there
/// and fetches a peer's, and every account's log lives there too. Used unless
/// `LOGOS_CHAT_CONTACT_REGISTRY_URL` or `chat.configuration.contact_registry_url`
/// names another one.
const DEFAULT_REGISTRY_URL: &str = "https://devnet.chat-kc.logos.co";

/// Environment variable overriding [`DEFAULT_REGISTRY_URL`] and config, read at `init`.
const REGISTRY_URL_ENV: &str = "LOGOS_CHAT_CONTACT_REGISTRY_URL";

/// How long a held account log confirms a peer's signer before re-fetching,
/// and so how long a revoked signer can still pass.
const AUTH_CACHE_TTL: Duration = Duration::from_secs(30 * 60);

/// Failure modes for the steady-state methods (post-`initialize`).
#[derive(Debug, thiserror::Error)]
pub(crate) enum CoreError {
    #[error("module not initialised")]
    NotInit,
    #[error("conversation not found")]
    NotFound,
    #[error("{0}")]
    Internal(String),
    #[error(transparent)]
    Client(#[from] ClientError),
    #[error("conversation is from a previous session and kept for its history only")]
    HistoryOnly,
    #[error("chat.db: {0}")]
    Store(#[from] rusqlite::Error),
    #[error(transparent)]
    DisplayName(#[from] DisplayNameError),
    #[error("publishing the account's log failed: {0}")]
    Account(#[from] AccountError),
}

/// Failure modes for [`initialize`].
#[derive(Debug, thiserror::Error)]
pub(crate) enum InitError {
    #[error("host did not assign a state directory; start the host with a session or state dir")]
    NoPersistencePath,
    #[error("{0}")]
    Internal(String),
    #[error("{0}")]
    #[allow(dead_code)]
    Delivery(String),
}

/// Character cap for a conversation-list preview. Mirrored on the UI so live and
/// rehydrated previews agree.
const PREVIEW_MAX_CHARS: usize = 160;

// ── Lifecycle ────────────────────────────────────────────────────────────────

pub(crate) fn initialize() -> Result<ModuleState, InitError> {
    let persistence_path = state_dir().ok_or(InitError::NoPersistencePath)?;
    fs::create_dir_all(&persistence_path)
        .map_err(|e| InitError::Internal(format!("cannot create state directory: {e}")))?;

    // Static key derived from the persistence path, for `identity.db` and
    // `chat.db`. Not secret; satisfies SQLCipher's keying requirement.
    let key = format!("rust-chat-{}", persistence_path.replace('/', "_"));

    let storage = if LIBCHAT_PERSISTENCE_ENABLED {
        let db_path = format!("{persistence_path}/identity.db");
        SqliteStore::new(StorageConfig::Encrypted {
            path: db_path,
            key: key.clone(),
        })
        .map_err(|e| InitError::Internal(format!("open store failed: {e}")))?
    } else {
        SqliteStore::in_memory()
    };

    let (inbound_tx, inbound_rx) = crossbeam_channel::unbounded();
    let (subscribe_tx, subscribe_rx) = crossbeam_channel::unbounded();
    let (reports_tx, reports_rx) = crossbeam_channel::unbounded();
    let (bootstrap_tx, bootstrap_rx) = crossbeam_channel::unbounded();

    let delivery_handle = DeliveryClientHandle::default();
    let subscribes = Subscribes::new(delivery_handle.clone());
    let outcomes = SendOutcomes::default();

    let chat_db = persistence::open(&PathBuf::from(format!("{persistence_path}/chat.db")), &key)
        .map_err(|e| InitError::Internal(format!("open chat.db failed: {e}")))?;
    let registry_url = resolve_registry_url(
        env_override(REGISTRY_URL_ENV),
        config_contact_registry_url(),
    );
    tracing::info!("contact registry: {registry_url}");
    let auth = HttpAuthClient::new(&registry_url);
    let start = start_installation(&chat_db, auth.clone())?;
    let transport = SdkDelivery::new(
        inbound_rx,
        reports_rx,
        SdkPublisher::new(
            subscribe_tx,
            subscribes.clone(),
            delivery_handle.clone(),
            outcomes.clone(),
            reports_tx.clone(),
        ),
    );
    // Submit over the registry's HTTP API, which acknowledges each bundle.
    let registry = ContactRegistry::new(
        transport.publisher(),
        &registry_url,
        RegistryPublishMode::Http,
    );
    let (client, events) = ChatClientBuilder::new(start.installation)
        .transport(transport)
        .registration(registry)
        .auth(CachedAuth::new(auth, AUTH_CACHE_TTL))
        .storage(storage)
        .build()
        .map_err(|e| InitError::Internal(format!("client build failed: {e}")))?;

    let address = client.addr().to_string();

    let mut state = persistence::load_state(&chat_db)
        .map_err(|e| InitError::Internal(format!("read chat.db failed: {e}")))?;
    let live = client
        .list_all_conversations()
        .map_err(|e| InitError::Internal(format!("list_all_conversations failed: {e}")))?;
    for session in state.chats.values_mut() {
        session.history_only = !live.contains(&session.chat_id);
        if !session.history_only {
            let protocol = client
                .convo_type(&session.chat_id)
                .map_err(|e| InitError::Internal(format!("reading {}: {e}", session.chat_id)))?;
            session.protocol = Some(protocol.to_owned());
        }
    }

    let stop = Arc::new(AtomicBool::new(false));
    let inbound_thread = crate::inbound::spawn_bridge(
        stop.clone(),
        bootstrap_rx,
        inbound_tx,
        subscribe_rx,
        subscribes.clone(),
        delivery_handle.clone(),
        outcomes,
        reports_tx,
    );
    let event_thread = crate::inbound::spawn_events(events, subscribes.clone());
    let (name_reads, names_thread) = crate::names::spawn(HttpAuthClient::new(&registry_url));

    // Seed the display state read by the getters.
    with_display_mut(|d| {
        d.state = state;
        d.chat_db = Some(chat_db);
        d.delivery_state = DeliveryState::initialising();
        d.address = address;
        d.own_name = start.name;
        d.names = Names::new(name_reads);
    });

    Ok(ModuleState {
        client,
        account: start.account,
        delivery_handle,
        bootstrap_tx,
        inbound_stop: stop,
        inbound_thread: Some(inbound_thread),
        event_thread: Some(event_thread),
        subscribes,
        names_thread: Some(names_thread),
    })
}

/// What a launch runs as.
struct Start<P> {
    account: Account<P>,
    installation: Installation,
    name: String,
}

fn start_installation<P>(chat_db: &rusqlite::Connection, provider: P) -> Result<Start<P>, InitError>
where
    P: AccountProvider + AccountPublisher + Clone,
{
    let seed = persistence::account_seed(chat_db)
        .map_err(|e| InitError::Internal(format!("read account from chat.db failed: {e}")))?;
    let signing_key = match seed {
        Some(seed) => Ed25519SigningKey::from_seed(&seed),
        None => {
            let signing_key = Ed25519SigningKey::generate();
            persistence::save_account_seed(chat_db, &signing_key.seed())
                .map_err(|e| InitError::Internal(format!("keep account in chat.db failed: {e}")))?;
            signing_key
        }
    };
    let mut account = Account::from_signing_key(signing_key, provider.clone());
    let addr = account.addr();

    let mut resolver = AccountResolver::new(provider);
    let (earlier, name) = match resolver.resolve(&addr) {
        Ok(Some(log)) => (
            chat_signer_entries(log.as_ref())
                .map_err(|e| InitError::Internal(format!("read account log failed: {e}")))?,
            log.display_name().unwrap_or_default().to_owned(),
        ),
        Ok(None) => (Vec::new(), String::new()),
        Err(e) => return Err(InitError::Internal(format!("read account log failed: {e}"))),
    };

    let pending = PendingInstallation::generate();
    let key = Ed25519VerifyingKey::from_canonical_slice(&pending.endorsement_request())
        .map_err(|e| InitError::Internal(format!("read installation key failed: {e}")))?;
    earlier
        .iter()
        .fold(account.update(), |update, &index| update.revoke(index))
        .endorse_chat_signer(&key)
        .publish()
        .map_err(|e| InitError::Internal(format!("publish account failed: {e}")))?;
    Ok(Start {
        installation: pending.complete(addr),
        account,
        name,
    })
}

fn chat_signer_entries(log: &AccountLog) -> Result<Vec<u32>, AccountLogError> {
    let signers: Vec<[u8; 32]> = log.chat_signers().iter().map(|k| k.to_bytes()).collect();
    Ok(AccountLogDraft::from_log(log)?
        .live_entries()
        .into_iter()
        .filter_map(|live| match live.entry {
            AccountEntry::Add {
                data: EntryData::Ed25519Key(key),
                ..
            } if signers.contains(key) => Some(live.index),
            _ => None,
        })
        .collect())
}

fn env_override(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

/// Resolves the contact registry URL: environment override > config > devnet default.
fn resolve_registry_url(env_url: Option<String>, config_url: Option<String>) -> String {
    env_url
        .filter(|v| !v.trim().is_empty())
        .or_else(|| config_url.filter(|v| !v.trim().is_empty()))
        .unwrap_or_else(|| DEFAULT_REGISTRY_URL.to_owned())
}

/// Trigger asynchronous connection and bootstrap against `delivery_module` on
/// the bridge worker thread.
pub(crate) fn start_delivery_bootstrap(preset: &str) {
    tracing::info!("init: connecting to logosd-managed delivery_module (preset={preset})");
    if let Err(e) = with_state(|ms| {
        let _ = ms.bootstrap_tx.send(BootstrapCmd::Connect);
    }) {
        tracing::error!("start_delivery_bootstrap: {e}");
    }
}

/// Whether to retry delivery bootstrap: true once for a bootstrap that failed
/// before the node started, moving `delivery_state` back to `Initialising`.
pub(crate) fn claim_delivery_retry() -> bool {
    let (claimed, event) = with_display_mut(|d| {
        if d.delivery_state.state != DeliveryStateKind::Error || d.delivery_state.started {
            return (false, None);
        }
        let ev = set_delivery_state_locked(d, DeliveryStateKind::Initialising, "");
        (true, ev)
    });
    emit_delivery_state_if_changed(event);
    claimed
}

/// Consumes `ms`: signals the bridge worker to stop, clears in-flight delivery
/// calls, joins the bridge (which unsubscribes and closes its `RouteSet`),
/// drops the client, joins the event and display-name workers, and resets display.
pub(crate) fn shutdown(mut ms: ModuleState) {
    ms.inbound_stop.store(true, Ordering::SeqCst);
    let _ = ms.bootstrap_tx.send(BootstrapCmd::Stop);
    ms.delivery_handle.clear();
    if let Some(handle) = ms.inbound_thread.take() {
        let _ = handle.join();
    }
    drop(ms.client);
    ms.subscribes.close();
    if let Some(handle) = ms.event_thread.take() {
        let _ = handle.join();
    }
    with_display_mut(|d| *d = Display::default());
    if let Some(handle) = ms.names_thread.take() {
        let _ = handle.join();
    }
}

fn with_client<R>(f: impl FnOnce(&mut Client) -> R) -> Result<R, CoreError> {
    with_state(|ms| f(&mut ms.client))
}

fn with_state<R>(f: impl FnOnce(&mut ModuleState) -> R) -> Result<R, CoreError> {
    match module().with_state_mut(f) {
        Ok(Some(r)) => Ok(r),
        Ok(None) => Err(CoreError::NotInit),
        Err(_) => Err(CoreError::Internal("module lock poisoned".into())),
    }
}

fn persist_chat(d: &Display, chat_id: &str) -> Result<(), CoreError> {
    let chat_db = d.chat_db.as_ref().ok_or(CoreError::NotInit)?;
    let session = d.state.chats.get(chat_id).ok_or(CoreError::NotFound)?;
    persistence::save_chat(chat_db, session)?;
    Ok(())
}

fn non_empty(s: &str) -> Option<String> {
    if s.is_empty() {
        None
    } else {
        Some(s.to_string())
    }
}

fn chat_message(
    convo_id: &str,
    direction: Direction,
    timestamp_ms: u64,
    content: &[u8],
) -> message_store::Message {
    message_store::Message {
        chat_id: convo_id.to_owned(),
        convo_id: convo_id.to_owned(),
        direction,
        sender_account: None,
        sender_installation: None,
        message_id: None,
        timestamp_ms: timestamp_ms as i64,
        content: content.to_vec(),
    }
}

fn record_message(
    d: &mut Display,
    message: message_store::Message,
    chat_changed: bool,
) -> Result<(), CoreError> {
    let Some(session) = d.state.chats.get_mut(&message.chat_id) else {
        return Ok(());
    };
    let chat_db = d.chat_db.as_mut().ok_or(CoreError::NotInit)?;
    let recorded =
        persistence::record_message(chat_db, chat_changed.then_some(&*session), &message);
    session.messages.push(display_message(message, false));
    recorded?;
    Ok(())
}

fn check_live(convo_id: &str) -> Result<(), CoreError> {
    match with_display(|d| d.state.chats.get(convo_id).map(|s| s.history_only)) {
        None => Err(CoreError::NotFound),
        Some(true) => Err(CoreError::HistoryOnly),
        Some(false) => Ok(()),
    }
}

fn protocol(convo_id: &str) -> Option<String> {
    match with_client(|client| client.convo_type(convo_id)) {
        Ok(Ok(protocol)) => Some(protocol.to_owned()),
        Ok(Err(e)) => {
            tracing::warn!("reading the protocol of {convo_id} failed: {e}");
            None
        }
        Err(e) => {
            tracing::warn!("reading the protocol of {convo_id}: {e}");
            None
        }
    }
}

// ── Identity ─────────────────────────────────────────────────────────────────

pub(crate) fn get_address() -> String {
    with_display(|d| d.address.clone())
}

pub(crate) fn display_name(address: &str) -> String {
    with_display_mut(|d| {
        if address == d.address {
            d.own_name.clone()
        } else {
            d.names.get(address)
        }
    })
}

pub(crate) fn set_display_name(name: &str) -> Result<(), CoreError> {
    let name = crate::display_name::validate(name)?;
    let published = with_state(|ms| -> Result<bool, CoreError> {
        if with_display(|d| d.own_name == name) {
            return Ok(false);
        }
        ms.account.update().set_display_name(name).publish()?;
        with_display_mut(|d| d.own_name = name.to_owned());
        Ok(true)
    })??;
    if published {
        tracing::info!("published a new display name");
        let (address, held) = with_display(|d| (d.address.clone(), d.own_name.clone()));
        crate::emit_display_name_changed(&address, &held);
    }
    Ok(())
}

// ── Conversations ────────────────────────────────────────────────────────────

pub(crate) fn create_conversation(peer_address: &str) -> Result<String, CoreError> {
    let chat_id = with_client(|client| client.create_direct_conversation(peer_address))??;

    tracing::info!("created direct conversation {chat_id}");
    let peer_label = short_label(&chat_id).to_owned();
    let protocol = protocol(&chat_id);
    with_display_mut(|d| {
        d.state.chats.insert(
            chat_id.clone(),
            ChatSession {
                chat_id: chat_id.clone(),
                nickname: None,
                kind: ConversationKind::Direct,
                name: None,
                description: None,
                protocol,
                peer: Some(peer_address.to_owned()),
                messages: Vec::new(),
                older_messages: 0,
                history_only: false,
            },
        );
        persist_chat(d, &chat_id)
    })?;
    crate::emit_conversation_created(
        &chat_id,
        true,
        &peer_label,
        ConversationKind::Direct.as_str(),
        "",
        "",
    );

    Ok(chat_id)
}

pub(crate) fn create_group_conversation(name: &str, desc: &str) -> Result<String, CoreError> {
    let chat_id = with_client(|client| {
        client.create_group_conversation(&[], GroupMetadata::new(name, desc))
    })??;

    tracing::info!("created group conversation {chat_id}");

    let label = short_label(&chat_id).to_owned();
    let protocol = protocol(&chat_id);
    with_display_mut(|d| {
        d.state.chats.insert(
            chat_id.clone(),
            ChatSession {
                chat_id: chat_id.clone(),
                nickname: None,
                kind: ConversationKind::Group,
                name: non_empty(name),
                description: non_empty(desc),
                protocol,
                peer: None,
                messages: Vec::new(),
                older_messages: 0,
                history_only: false,
            },
        );
        persist_chat(d, &chat_id)
    })?;
    crate::emit_conversation_created(
        &chat_id,
        true,
        &label,
        ConversationKind::Group.as_str(),
        name,
        desc,
    );

    Ok(chat_id)
}

pub(crate) fn add_group_members(convo_id: &str, peer_addresses: &[&str]) -> Result<(), CoreError> {
    check_live(convo_id)?;

    with_client(|client| client.add_group_participants(convo_id, peer_addresses))??;
    crate::emit_conversation_updated(convo_id);
    Ok(())
}

pub(crate) fn list_group_members(convo_id: &str) -> Vec<t::GroupMember> {
    if check_live(convo_id).is_err() {
        return Vec::new();
    }
    let roster = with_client(|client| {
        Ok::<_, ClientError>((client.members(convo_id)?, client.pending_members(convo_id)?))
    });
    match roster {
        Ok(Ok((committed, invited))) => committed
            .into_iter()
            .map(|member| (member, false))
            .chain(invited.into_iter().map(|member| (member, true)))
            .filter_map(|(member, pending)| {
                let address = bounded_text_truncate::<1, 256>(&member.account.to_string())?;
                Some(t::GroupMember { address, pending })
            })
            .collect(),
        Ok(Err(e)) => {
            tracing::warn!("list_group_members failed: {e}");
            Vec::new()
        }
        Err(e) => {
            tracing::warn!("list_group_members: {e}");
            Vec::new()
        }
    }
}

pub(crate) fn get_debug_data(convo_id: &str) -> Result<DebugData, CoreError> {
    check_live(convo_id)?;
    let data = with_client(|client| {
        let mut data = client.debug_data(convo_id)?;
        if data.contains_key("members") {
            let accounts: Vec<(String, String)> = client
                .members(convo_id)?
                .into_iter()
                .map(|member| (member.signer_key.to_string(), member.account.to_string()))
                .collect();
            name_accounts(&mut data, &accounts);
        }
        Ok::<_, ClientError>(data)
    })??;
    Ok(data)
}

fn name_accounts(data: &mut DebugData, accounts: &[(String, String)]) {
    let Some(serde_json::Value::Array(members)) = data.get_mut("members") else {
        return;
    };
    for member in members.iter_mut().filter_map(|m| m.as_object_mut()) {
        let signer = member.get("signer").and_then(|s| s.as_str());
        if let Some((_, account)) = accounts
            .iter()
            .find(|(key, _)| Some(key.as_str()) == signer)
        {
            member.insert("account".to_owned(), account.clone().into());
        }
    }
}

pub(crate) fn list_conversations() -> Vec<t::Conversation> {
    with_display(|d| {
        d.state
            .chats
            .values()
            .filter_map(|s| {
                let convo_id = bounded_text_truncate::<1, 256>(&s.chat_id)?;
                let kind = bounded_text_truncate::<1, 32>(s.kind.as_str())?;
                let preview_str: Option<String> = s
                    .messages
                    .last()
                    .map(|m| m.content.chars().take(PREVIEW_MAX_CHARS).collect());
                Some(t::Conversation {
                    convo_id,
                    nickname: s.nickname.as_deref().map(bounded_text_or_empty::<256>),
                    total_messages: (s.older_messages + s.messages.len()) as u64,
                    last_activity_ms: s.messages.last().map_or(0, |m| m.timestamp_ms),
                    kind,
                    protocol: s
                        .protocol
                        .as_deref()
                        .and_then(bounded_text_truncate::<1, 64>),
                    peer: s
                        .peer
                        .as_deref()
                        .and_then(bounded_text_truncate::<1, 256>),
                    name: s.name.as_deref().map(bounded_text_or_empty::<256>),
                    description: s.description.as_deref().map(bounded_text_or_empty::<1024>),
                    preview: preview_str.as_deref().map(bounded_text_or_empty::<640>),
                    history_only: s.history_only,
                })
            })
            .collect()
    })
}

pub(crate) fn get_messages(convo_id: &str) -> Vec<t::Message> {
    with_display(|d| {
        d.state
            .chats
            .get(convo_id)
            .map(|s| s.messages.as_slice())
            .unwrap_or(&[])
            .iter()
            .map(|m| t::Message {
                from_self: m.from_self,
                content: bounded_text_or_empty::<65536>(&m.content),
                timestamp_ms: m.timestamp_ms,
                sender: m
                    .sender
                    .as_deref()
                    .and_then(bounded_text_truncate::<1, 256>),
                message_id: m
                    .message_id
                    .as_deref()
                    .and_then(bounded_text_truncate::<1, 256>),
                delivered: m.delivered,
            })
            .collect()
    })
}

pub(crate) fn send_message(convo_id: &str, content: &str) -> Result<(), CoreError> {
    check_live(convo_id)?;

    let message_id = with_client(|client| client.send_message(convo_id, content.as_bytes()))??;

    tracing::info!("sent {} bytes to {convo_id}", content.len());

    let ts = now_ms();
    let message = message_store::Message {
        message_id: Some(message_id.clone()),
        ..chat_message(convo_id, Direction::Sent, ts, content.as_bytes())
    };
    with_display_mut(|d| record_message(d, message, false))?;
    crate::emit_message_sent(convo_id, content, ts, &message_id);
    Ok(())
}

pub(crate) fn set_conversation_nickname(convo_id: &str, nickname: &str) -> Result<(), CoreError> {
    with_display_mut(|d| {
        let session = d.state.chats.get_mut(convo_id).ok_or(CoreError::NotFound)?;
        session.nickname = if nickname.is_empty() {
            None
        } else {
            Some(nickname.to_string())
        };
        persist_chat(d, convo_id)
    })?;
    crate::emit_conversation_updated(convo_id);
    Ok(())
}

pub(crate) fn delete_conversation(convo_id: &str) -> Result<(), CoreError> {
    with_display_mut(|d| {
        if !d.state.chats.contains_key(convo_id) {
            return Err(CoreError::NotFound);
        }
        let chat_db = d.chat_db.as_mut().ok_or(CoreError::NotInit)?;
        persistence::delete_chat(chat_db, convo_id)?;
        d.state.chats.remove(convo_id);
        d.state.deleted.insert(convo_id.to_owned());
        Ok(())
    })?;
    crate::emit_conversation_deleted(convo_id);
    Ok(())
}

// ── Status ───────────────────────────────────────────────────────────────────

pub(crate) fn status() -> t::StatusResponse {
    with_display(|d| t::StatusResponse {
        total_conversations: d.state.chats.len() as u64,
        delivery_state: map_delivery_state(d.delivery_state.state),
        detail: bounded_text_or_empty::<1024>(&d.delivery_state.detail),
        delivery_adopted: d.delivery_state.adopted,
    })
}

// ── Inbound-side helpers (called by inbound.rs worker) ───────────────────────

struct PendingDeliveryStateEvent {
    state: DeliveryStateKind,
    detail: String,
    adopted: bool,
}

fn emit_delivery_state_if_changed(ev: Option<PendingDeliveryStateEvent>) {
    if let Some(ev) = ev {
        crate::emit_delivery_state_changed(ev.state, &ev.detail, ev.adopted);
    }
}

/// Update `d.delivery_state` while the display lock is held, returning the
/// event payload to publish AFTER the lock is dropped.
fn set_delivery_state_locked(
    d: &mut Display,
    state: DeliveryStateKind,
    detail: &str,
) -> Option<PendingDeliveryStateEvent> {
    if d.delivery_state.state == state && d.delivery_state.detail == detail {
        return None;
    }
    d.delivery_state.state = state;
    d.delivery_state.detail = detail.to_owned();
    match (state, detail) {
        (DeliveryStateKind::Error, _) => tracing::error!("delivery failed: {detail}"),
        (_, "") => tracing::info!("delivery is {}", state.as_str()),
        _ => tracing::info!("delivery is {}: {detail}", state.as_str()),
    }
    Some(PendingDeliveryStateEvent {
        state,
        detail: detail.to_owned(),
        adopted: d.delivery_state.adopted,
    })
}

pub(crate) fn update_delivery_state(state: DeliveryStateKind, detail: &str) {
    let ev = with_display_mut(|d| set_delivery_state_locked(d, state, detail));
    emit_delivery_state_if_changed(ev);
}

pub(crate) fn record_delivery_starting(adopted: bool) {
    let ev = with_display_mut(|d| {
        d.delivery_state.adopted = adopted;
        d.delivery_state.starting = true;
        set_delivery_state_locked(d, DeliveryStateKind::Initialising, "")
    });
    emit_delivery_state_if_changed(ev);
}

pub(crate) fn record_delivery_running(initial_state: DeliveryStateKind) {
    let ev = with_display_mut(|d| {
        d.delivery_state.starting = false;
        d.delivery_state.started = true;
        d.delivery_state.adopted = true;
        set_delivery_state_locked(d, initial_state, "")
    });
    emit_delivery_state_if_changed(ev);
}

pub(crate) fn record_delivery_error(detail: &str) {
    let ev = with_display_mut(|d| {
        d.delivery_state.starting = false;
        set_delivery_state_locked(d, DeliveryStateKind::Error, detail)
    });
    emit_delivery_state_if_changed(ev);
}

pub(crate) fn record_delivery_node_stopped() {
    let ev = with_display_mut(|d| {
        d.delivery_state.starting = false;
        d.delivery_state.started = false;
        set_delivery_state_locked(d, DeliveryStateKind::Stopped, "")
    });
    emit_delivery_state_if_changed(ev);
}

enum PendingConvoStartedEvent {
    Updated(String),
    Created {
        convo_id: String,
        peer_label: String,
        kind: &'static str,
        name: String,
        desc: String,
    },
}

pub(crate) fn record_conversation_started(convo_id: &str, kind: ConversationKind) {
    let (name, description) = if kind == ConversationKind::Group {
        match with_client(|client| client.group_metadata(convo_id)) {
            Ok(Ok(meta)) => (non_empty(&meta.name), non_empty(&meta.desc)),
            Ok(Err(e)) => {
                tracing::warn!("group_metadata failed: {e}");
                (None, None)
            }
            Err(e) => {
                tracing::warn!("group_metadata: {e}");
                (None, None)
            }
        }
    } else {
        (None, None)
    };
    let protocol = protocol(convo_id);

    let pending = with_display_mut(|d| {
        if d.state.deleted.contains(convo_id) {
            return None;
        }
        if let Some(session) = d.state.chats.get_mut(convo_id) {
            if std::mem::take(&mut session.history_only) {
                session.protocol = protocol;
                if let Err(e) = persist_chat(d, convo_id) {
                    tracing::error!("saving a conversation failed after an invite back: {e}");
                }
                return Some(PendingConvoStartedEvent::Updated(convo_id.to_owned()));
            }
            return None;
        }
        d.state.chats.insert(
            convo_id.to_owned(),
            ChatSession {
                chat_id: convo_id.to_owned(),
                nickname: None,
                kind,
                name: name.clone(),
                description: description.clone(),
                protocol,
                peer: None,
                messages: Vec::new(),
                older_messages: 0,
                history_only: false,
            },
        );
        if let Err(e) = persist_chat(d, convo_id) {
            tracing::error!("saving a conversation failed after it started: {e}");
        }
        Some(PendingConvoStartedEvent::Created {
            convo_id: convo_id.to_owned(),
            peer_label: short_label(convo_id).to_owned(),
            kind: kind.as_str(),
            name: name.unwrap_or_default(),
            desc: description.unwrap_or_default(),
        })
    });

    match pending {
        Some(PendingConvoStartedEvent::Updated(id)) => {
            crate::emit_conversation_updated(&id);
        }
        Some(PendingConvoStartedEvent::Created {
            convo_id,
            peer_label,
            kind,
            name,
            desc,
        }) => {
            crate::emit_conversation_created(&convo_id, false, &peer_label, kind, &name, &desc);
        }
        None => {}
    }
}

pub(crate) fn record_message_received(
    convo_id: &str,
    content: &[u8],
    account: &str,
    installation: &str,
) {
    let pending = with_display_mut(|d| {
        if d.state.deleted.contains(convo_id) {
            return None;
        }
        tracing::info!(
            "received {} bytes in {convo_id} from {}",
            content.len(),
            short_label(account)
        );
        let ts = now_ms();
        let mut chat_changed = !d.state.chats.contains_key(convo_id);
        let session = d
            .state
            .chats
            .entry(convo_id.to_owned())
            .or_insert_with(|| ChatSession {
                chat_id: convo_id.to_owned(),
                nickname: None,
                kind: ConversationKind::default(),
                name: None,
                description: None,
                protocol: None,
                peer: None,
                messages: Vec::new(),
                older_messages: 0,
                history_only: false,
            });
        let peer_learned = session.kind == ConversationKind::Direct && session.peer.is_none();
        if peer_learned {
            session.peer = Some(account.to_owned());
            chat_changed = true;
        }
        let message = message_store::Message {
            sender_account: Some(account.to_owned()),
            sender_installation: Some(installation.to_owned()),
            ..chat_message(convo_id, Direction::Received, ts, content)
        };
        if let Err(e) = record_message(d, message, chat_changed) {
            tracing::error!("recording an inbound message failed: {e}");
        }
        Some((
            String::from_utf8_lossy(content).into_owned(),
            ts,
            peer_learned,
        ))
    });

    if let Some((text, ts, peer_learned)) = pending {
        crate::emit_message_received(convo_id, &text, ts, account);
        if peer_learned {
            crate::emit_conversation_updated(convo_id);
        }
    }
}

pub(crate) fn record_members_changed(convo_id: &str) {
    let should_emit = with_display(|d| {
        !d.state.deleted.contains(convo_id) && d.state.chats.contains_key(convo_id)
    });
    if should_emit {
        crate::emit_members_changed(convo_id);
    }
}

pub(crate) fn record_message_delivered(convo_id: &str, message_id: &str) {
    let should_emit = with_display_mut(|d| {
        !d.state.deleted.contains(convo_id) && mark_delivered(d, convo_id, message_id)
    });
    if should_emit {
        crate::emit_message_delivered(convo_id, message_id);
    }
}

fn mark_delivered(d: &mut Display, convo_id: &str, message_id: &str) -> bool {
    let stored = match d.chat_db.as_ref() {
        Some(chat_db) => persistence::mark_delivered(chat_db, convo_id, message_id)
            .inspect_err(|e| tracing::error!("marking a message delivered failed: {e}"))
            .unwrap_or(false),
        None => false,
    };
    let shown = d
        .state
        .chats
        .get_mut(convo_id)
        .and_then(|s| {
            s.messages
                .iter_mut()
                .find(|m| m.message_id.as_deref() == Some(message_id))
        })
        .is_some_and(|m| !std::mem::replace(&mut m.delivered, true));
    stored || shown
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::Mutex;

    use account_log::{AccountAddr, SignedAccountLog};

    use super::*;

    const KEY: &str = "rust-chat-test";

    #[test]
    fn registry_url_precedence_env_over_config_over_default() {
        assert_eq!(resolve_registry_url(None, None), DEFAULT_REGISTRY_URL);
        assert_eq!(
            resolve_registry_url(None, Some("https://cfg.example.org".into())),
            "https://cfg.example.org"
        );
        assert_eq!(
            resolve_registry_url(
                Some("https://env.example.org".into()),
                Some("https://cfg.example.org".into())
            ),
            "https://env.example.org"
        );
    }

    #[derive(Clone, Default)]
    struct Registry(Arc<Mutex<HashMap<AccountAddr, SignedAccountLog>>>);

    impl AccountProvider for Registry {
        type Error = String;
        fn fetch(&self, addr: &AccountAddr) -> Result<Option<SignedAccountLog>, String> {
            Ok(self.0.lock().unwrap().get(addr).cloned())
        }
    }

    impl AccountPublisher for Registry {
        type Error = String;
        fn publish(&mut self, addr: &AccountAddr, log: &SignedAccountLog) -> Result<(), String> {
            log.verify(addr).map_err(|e| e.to_string())?;
            self.0.lock().unwrap().insert(addr.clone(), log.clone());
            Ok(())
        }
    }

    #[derive(Clone)]
    struct Unreachable;

    impl AccountProvider for Unreachable {
        type Error = String;
        fn fetch(&self, _: &AccountAddr) -> Result<Option<SignedAccountLog>, String> {
            Err("unreachable".into())
        }
    }

    impl AccountPublisher for Unreachable {
        type Error = String;
        fn publish(&mut self, _: &AccountAddr, _: &SignedAccountLog) -> Result<(), String> {
            Err("unreachable".into())
        }
    }

    fn chat_signers(
        registry: &Registry,
        addr: &AccountAddr,
    ) -> (Vec<Ed25519VerifyingKey>, Vec<Ed25519VerifyingKey>) {
        let log = registry.fetch(addr).unwrap().unwrap().verify(addr).unwrap();
        (log.chat_signers(), log.revoked_chat_signers())
    }

    #[test]
    fn a_restart_keeps_the_account_and_replaces_its_installation() {
        let dir = tempfile::tempdir().unwrap();
        let chat_db = persistence::open(&dir.path().join("chat.db"), KEY).unwrap();
        let registry = Registry::default();

        let mut first = start_installation(&chat_db, registry.clone()).unwrap();
        let addr = first.account.addr();
        first
            .account
            .update()
            .set_display_name("Saro")
            .publish()
            .unwrap();
        let (endorsed, revoked) = chat_signers(&registry, &addr);
        assert_eq!((endorsed.len(), revoked.len()), (1, 0));

        let second = start_installation(&chat_db, registry.clone()).unwrap();

        assert_eq!(second.account.addr(), addr);
        assert_eq!(second.installation.account(), &addr);
        assert_eq!(second.name, "Saro");
        let (now_endorsed, now_revoked) = chat_signers(&registry, &addr);
        assert_eq!(now_revoked, endorsed);
        assert_eq!(now_endorsed.len(), 1);
        assert_ne!(now_endorsed, endorsed);

        start_installation(&chat_db, registry.clone()).unwrap();
        let (last_endorsed, last_revoked) = chat_signers(&registry, &addr);
        assert_eq!(last_revoked, [endorsed, now_endorsed].concat());
        assert_eq!(last_endorsed.len(), 1);
        assert!(!last_revoked.contains(&last_endorsed[0]));
    }

    #[test]
    fn a_launch_that_cannot_publish_keeps_the_account_it_made() {
        let dir = tempfile::tempdir().unwrap();
        let chat_db = persistence::open(&dir.path().join("chat.db"), KEY).unwrap();

        assert!(start_installation(&chat_db, Unreachable).is_err());
        let seed = persistence::account_seed(&chat_db).unwrap().expect("kept");

        let start = start_installation(&chat_db, Registry::default()).unwrap();
        let kept = AccountAddr::from(&Ed25519SigningKey::from_seed(&seed).verifying_key());
        assert_eq!(start.account.addr(), kept);
    }

    fn direct_chat(chat_id: &str) -> ChatSession {
        ChatSession {
            chat_id: chat_id.into(),
            nickname: None,
            kind: ConversationKind::Direct,
            name: None,
            description: None,
            protocol: None,
            peer: None,
            messages: Vec::new(),
            older_messages: 0,
            history_only: false,
        }
    }

    #[test]
    fn recorded_messages_read_back_after_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("chat.db");
        let mut d = Display {
            chat_db: Some(persistence::open(&path, KEY).unwrap()),
            ..Display::default()
        };
        d.state
            .chats
            .insert("convo-1".into(), direct_chat("convo-1"));
        record_message(
            &mut d,
            chat_message("convo-1", Direction::Sent, 1, b"hi raya"),
            true,
        )
        .unwrap();
        let received = message_store::Message {
            sender_account: Some("raya-account".into()),
            sender_installation: Some("raya-device".into()),
            ..chat_message("convo-1", Direction::Received, 2, b"hi saro")
        };
        record_message(&mut d, received, false).unwrap();
        drop(d);

        let state = persistence::load_state(&persistence::open(&path, KEY).unwrap()).unwrap();

        let read_back: Vec<_> = state.chats["convo-1"]
            .messages
            .iter()
            .map(|m| {
                (
                    m.from_self,
                    m.content.as_str(),
                    m.timestamp_ms,
                    m.sender.as_deref(),
                )
            })
            .collect();
        assert_eq!(
            read_back,
            [
                (true, "hi raya", 1, None),
                (false, "hi saro", 2, Some("raya-account")),
            ]
        );
    }

    #[test]
    fn a_sent_message_is_marked_delivered_once_and_after_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("chat.db");
        let mut d = Display {
            chat_db: Some(persistence::open(&path, KEY).unwrap()),
            ..Display::default()
        };
        d.state
            .chats
            .insert("convo-1".into(), direct_chat("convo-1"));
        let sent = message_store::Message {
            message_id: Some("msg-1".into()),
            ..chat_message("convo-1", Direction::Sent, 1, b"hi raya")
        };
        record_message(&mut d, sent, true).unwrap();

        assert!(!mark_delivered(&mut d, "convo-1", "a-commit"));
        assert!(mark_delivered(&mut d, "convo-1", "msg-1"));
        assert!(!mark_delivered(&mut d, "convo-1", "msg-1"));
        assert!(d.state.chats["convo-1"].messages[0].delivered);
        drop(d);

        let state = persistence::load_state(&persistence::open(&path, KEY).unwrap()).unwrap();
        let message = &state.chats["convo-1"].messages[0];
        assert_eq!(message.message_id.as_deref(), Some("msg-1"));
        assert!(message.delivered);
    }

    #[test]
    fn debug_data_names_the_account_of_each_known_signer() {
        let mut data: DebugData = serde_json::from_str(
            r#"{"epoch": 4, "members": [{"signer": "aa", "sync": "synced"}, {"signer": "bb", "sync": "unconfirmed"}]}"#,
        )
        .unwrap();
        name_accounts(&mut data, &[("aa".into(), "raya".into())]);
        assert_eq!(
            serde_json::Value::Object(data),
            serde_json::json!({"epoch": 4, "members": [
                {"signer": "aa", "sync": "synced", "account": "raya"},
                {"signer": "bb", "sync": "unconfirmed"},
            ]})
        );
    }

    #[test]
    fn a_history_only_group_invited_back_is_live() {
        const CONVO: &str = "history-only-group";
        with_display_mut(|d| {
            d.state.chats.insert(
                CONVO.into(),
                ChatSession {
                    kind: ConversationKind::Group,
                    history_only: true,
                    ..direct_chat(CONVO)
                },
            )
        });

        record_conversation_started(CONVO, ConversationKind::Group);

        assert_eq!(
            with_display(|d| d.state.chats.get(CONVO).map(|s| s.history_only)),
            Some(false)
        );
    }

    #[test]
    fn a_direct_conversation_reports_the_peer_its_first_message_came_from() {
        const CONVO: &str = "incoming-direct";
        with_display_mut(|d| d.state.chats.insert(CONVO.into(), direct_chat(CONVO)));

        record_message_received(CONVO, b"hi saro", "raya-account", "raya-device");

        let peer = list_conversations()
            .into_iter()
            .find(|c| c.convo_id.as_str() == CONVO)
            .and_then(|c| c.peer)
            .map(|p| p.into_string());
        assert_eq!(peer.as_deref(), Some("raya-account"));
    }

    static DELIVERY_TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn only_a_delivery_that_never_started_is_retried() {
        let _guard = DELIVERY_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        with_display_mut(|d| {
            d.delivery_state = DeliveryState::initialising();
            let _ = set_delivery_state_locked(d, DeliveryStateKind::Error, "route failed");
        });

        assert!(claim_delivery_retry());
        assert_eq!(
            with_display(|d| d.delivery_state.state),
            DeliveryStateKind::Initialising
        );
        assert!(
            !claim_delivery_retry(),
            "a retry in flight is not claimed twice"
        );

        with_display_mut(|d| {
            d.delivery_state.started = true;
            let _ = set_delivery_state_locked(d, DeliveryStateKind::Error, "connection lost");
        });
        assert!(
            !claim_delivery_retry(),
            "a started node reconnects on its own"
        );
    }

    #[test]
    fn delivery_running_and_stopped_transitions_update_status() {
        let _guard = DELIVERY_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        record_delivery_starting(true);
        assert_eq!(status().delivery_state, t::DeliveryState::Initialising);
        assert!(status().delivery_adopted);

        record_delivery_running(DeliveryStateKind::Offline);
        assert_eq!(status().delivery_state, t::DeliveryState::Offline);
        assert!(with_display(|d| d.delivery_state.started));

        update_delivery_state(DeliveryStateKind::Online, "");
        assert_eq!(status().delivery_state, t::DeliveryState::Online);

        record_delivery_node_stopped();
        assert_eq!(status().delivery_state, t::DeliveryState::Stopped);
        assert!(!with_display(|d| d.delivery_state.started));
    }
}
