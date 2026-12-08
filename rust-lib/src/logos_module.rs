//! Native Logos Core Rust SDK (`logos-sdk`) integration for `chat_module`.
//!
//! Implements `chat_module_provider::Provider` over `SharedHooks`, holds the
//! instance `ModuleInit` (`Services`, `state_dir`) and decoded
//! `chat.configuration`, opens consumer routes to `delivery_module`, and
//! publishes typed contract events without holding any mutex.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use logos_sdk::common::logos::SchemaCommitment;
use logos_sdk::consumer::{Route, RouteSet};
use logos_sdk::failure::{ErrorCode, Failure};
use logos_sdk::provider::{ModuleInit, Services};
use logos_sdk::runtime_control::logos::runtime_control::{
    EstablishRouteRequest, EstablishRouteResponse, ProviderRequirementCardinality, RouteAccess,
    RouteState,
};
use logos_sdk::typed::BoundedText;

use crate::actions::{self, CoreError, InitError};
use crate::generated::chat_module_provider::Provider;
use crate::generated::chat_module_types::chat as t;
use crate::generated::chat_module_types::configuration::chat::Configuration;
use crate::generated::delivery_module_client::Client as DeliveryClient;
use crate::logging;
use crate::module::{module, DeliveryStateKind, InstallOutcome};
use crate::panic_hook;

/// `delivery_module` v1 primary contract root (32 bytes, Blake3-256).
pub(crate) const DELIVERY_CONTRACT_ROOT: [u8; 32] = [
    0x6d, 0x61, 0x59, 0x8a, 0x06, 0x75, 0x1a, 0x79, 0x88, 0x89, 0xb8, 0x86, 0xa8, 0x1f, 0x63,
    0x38, 0x17, 0x20, 0xe5, 0xee, 0x57, 0xa2, 0xb9, 0xa9, 0xa9, 0x97, 0x21, 0x2e, 0x3b, 0x49,
    0xb8, 0x9e,
];

/// Canonical `logos.schema_response` CBOR for `delivery_module` v1 (including
/// its implemented `lcn_metrics_source` interface schema).
const DELIVERY_SCHEMA_CBOR: &[u8] = include_bytes!("generated/delivery_module_schema.cbor");

/// Per-instance runtime context captured from `_MODULE_init`.
#[derive(Clone, Debug)]
pub(crate) struct RuntimeContext {
    instance_id: u64,
    pub(crate) services: Services,
    pub(crate) state_dir: Option<String>,
    pub(crate) contact_registry_url: Option<String>,
}

static NEXT_INSTANCE_ID: AtomicU64 = AtomicU64::new(1);
static LIVE_INSTANCES: AtomicUsize = AtomicUsize::new(0);
static RUNTIME_CTX: Mutex<Option<RuntimeContext>> = Mutex::new(None);
static NEXT_ROUTE_KEY: AtomicU64 = AtomicU64::new(1);

pub(crate) fn current_context() -> Option<RuntimeContext> {
    RUNTIME_CTX
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

pub(crate) fn state_dir() -> Option<String> {
    current_context()
        .and_then(|ctx| ctx.state_dir)
        .filter(|p| !p.is_empty())
}

pub(crate) fn current_services() -> Option<Services> {
    current_context().map(|ctx| ctx.services)
}

pub(crate) fn config_contact_registry_url() -> Option<String> {
    current_context().and_then(|ctx| ctx.contact_registry_url)
}

/// Generate a per-process unique `request_key` for `establish_route` so closed
/// routes are never replayed across module restarts.
pub(crate) fn unique_route_request_key() -> BoundedText<1, 128> {
    let pid = std::process::id();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = NEXT_ROUTE_KEY.fetch_add(1, Ordering::Relaxed);
    let key = format!("chat-delivery-{pid}-{nanos:x}-{seq}");
    bounded_text_truncate::<1, 128>(&key).expect("non-empty route request_key")
}

/// Establish and materialize a single route to `delivery_module` on `route_set`.
pub(crate) fn open_delivery_route(
    route_set: &RouteSet,
    on_route_end: Option<Box<dyn Fn(ErrorCode) + Send + Sync + 'static>>,
) -> Result<(DeliveryClient, Route), Failure> {
    let req = EstablishRouteRequest {
        access: RouteAccess {
            methods: None,
            publish_events: None,
            subscribe_events: None,
        },
        cardinality: ProviderRequirementCardinality::Single,
        contract: SchemaCommitment {
            schema_root: DELIVERY_CONTRACT_ROOT,
        },
        provider: None,
        request_key: unique_route_request_key(),
    };
    let resp: EstablishRouteResponse = route_set.call_rc_typed("establish_route", &req)?;
    if !resp.continuations.is_empty() || resp.routes.len() != 1 {
        return Err(Failure::module(format!(
            "establish_route returned {} routes and {} continuations for delivery_module",
            resp.routes.len(),
            resp.continuations.len()
        )));
    }
    let rec = &resp.routes[0];
    if rec.state != RouteState::Ready {
        return Err(Failure::module(format!(
            "delivery_module route {} is not ready ({:?})",
            rec.route.0.as_str(),
            rec.state
        )));
    }
    let route = route_set.materialize(
        rec.route.0.as_str(),
        DELIVERY_CONTRACT_ROOT,
        DELIVERY_SCHEMA_CBOR,
        on_route_end,
    )?;
    let client = DeliveryClient::new(route.clone());
    Ok((client, route))
}

// ── BoundedText & CDDL conversion helpers ────────────────────────────────────

/// Truncates `s` on a UTF-8 char boundary to at most `MAX` bytes.
pub(crate) fn truncate_utf8(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// Formats a `logos_sdk::failure::Failure` for logs and error strings.
pub(crate) fn format_sdk_failure(f: &Failure) -> String {
    match f.message() {
        Some(msg) if !msg.is_empty() => format!("{:?}: {msg}", f.code()),
        _ => format!("{:?}", f.code()),
    }
}

/// Converts `s` into `BoundedText<MIN, MAX>`, truncating to `MAX` bytes on a
/// UTF-8 char boundary. Returns `None` if `s.len() < MIN`.
pub(crate) fn bounded_text_truncate<const MIN: u64, const MAX: u64>(
    s: &str,
) -> Option<BoundedText<MIN, MAX>> {
    let clipped = truncate_utf8(s, MAX as usize);
    if (clipped.len() as u64) < MIN {
        return None;
    }
    BoundedText::<MIN, MAX>::new(clipped).ok()
}

/// Converts `s` into `BoundedText<0, MAX>` (never fails since empty fits).
pub(crate) fn bounded_text_or_empty<const MAX: u64>(s: &str) -> BoundedText<0, MAX> {
    bounded_text_truncate::<0, MAX>(s)
        .unwrap_or_else(|| BoundedText::<0, MAX>::new("").expect("empty fits min=0"))
}

pub(crate) fn map_delivery_state(state: DeliveryStateKind) -> t::DeliveryState {
    match state {
        DeliveryStateKind::Initialising => t::DeliveryState::Initialising,
        DeliveryStateKind::Online => t::DeliveryState::Online,
        DeliveryStateKind::Offline => t::DeliveryState::Offline,
        DeliveryStateKind::Error => t::DeliveryState::Error,
        DeliveryStateKind::Stopped => t::DeliveryState::Stopped,
    }
}

pub(crate) fn failure_of(code: t::FailureCode, detail: &str) -> t::Failure {
    t::Failure {
        code,
        detail: bounded_text_truncate::<1, 1024>(detail),
    }
}

pub(crate) fn core_error_to_failure(err: &CoreError) -> t::Failure {
    let code = match err {
        CoreError::NotInit => t::FailureCode::NotInitialised,
        CoreError::NotFound => t::FailureCode::NotFound,
        CoreError::HistoryOnly => t::FailureCode::HistoryOnly,
        CoreError::DisplayName(_) => t::FailureCode::InvalidArgument,
        CoreError::Account(_) => t::FailureCode::AccountError,
        CoreError::Client(_) | CoreError::Store(_) | CoreError::Internal(_) => {
            t::FailureCode::Internal
        }
    };
    failure_of(code, &err.to_string())
}

pub(crate) fn init_error_to_failure(err: &InitError) -> t::Failure {
    let code = match err {
        InitError::Delivery(_) => t::FailureCode::DeliveryError,
        InitError::NoPersistencePath | InitError::Internal(_) => t::FailureCode::Internal,
    };
    failure_of(code, &err.to_string())
}

// ── Event publishers (NEVER called while holding any Mutex) ──────────────────

fn publish_event<E: logos_sdk::provider::Event>(event: &E, name: &str) {
    let Some(services) = current_services() else {
        return;
    };
    if let Err(err) = services.publish(event) {
        tracing::debug!("event {name} not published: {}", format_sdk_failure(&err));
    }
}

pub(crate) fn emit_message_received(convo_id: &str, content: &str, timestamp_ms: u64, sender: &str) {
    let Some(convo_id) = bounded_text_truncate::<1, 256>(convo_id) else {
        return;
    };
    let ev = t::MessageReceivedEvent {
        convo_id,
        content: bounded_text_or_empty::<65536>(content),
        timestamp_ms,
        sender: bounded_text_or_empty::<256>(sender),
    };
    publish_event(&ev, "chat.message_received_event");
}

pub(crate) fn emit_message_sent(convo_id: &str, content: &str, timestamp_ms: u64, message_id: &str) {
    let Some(convo_id) = bounded_text_truncate::<1, 256>(convo_id) else {
        return;
    };
    let ev = t::MessageSentEvent {
        convo_id,
        content: bounded_text_or_empty::<65536>(content),
        timestamp_ms,
        message_id: bounded_text_or_empty::<256>(message_id),
    };
    publish_event(&ev, "chat.message_sent_event");
}

pub(crate) fn emit_message_delivered(convo_id: &str, message_id: &str) {
    let (Some(convo_id), Some(message_id)) = (
        bounded_text_truncate::<1, 256>(convo_id),
        bounded_text_truncate::<1, 256>(message_id),
    ) else {
        return;
    };
    let ev = t::MessageDeliveredEvent {
        convo_id,
        message_id,
    };
    publish_event(&ev, "chat.message_delivered_event");
}

pub(crate) fn emit_conversation_created(
    convo_id: &str,
    is_outgoing: bool,
    peer_label: &str,
    kind: &str,
    name: &str,
    desc: &str,
) {
    let (Some(convo_id), Some(kind)) = (
        bounded_text_truncate::<1, 256>(convo_id),
        bounded_text_truncate::<1, 32>(kind),
    ) else {
        return;
    };
    let ev = t::ConversationCreatedEvent {
        convo_id,
        is_outgoing,
        peer_label: bounded_text_or_empty::<256>(peer_label),
        kind,
        name: bounded_text_or_empty::<256>(name),
        desc: bounded_text_or_empty::<1024>(desc),
    };
    publish_event(&ev, "chat.conversation_created_event");
}

pub(crate) fn emit_conversation_updated(convo_id: &str) {
    let Some(convo_id) = bounded_text_truncate::<1, 256>(convo_id) else {
        return;
    };
    let ev = t::ConversationUpdatedEvent { convo_id };
    publish_event(&ev, "chat.conversation_updated_event");
}

pub(crate) fn emit_members_changed(convo_id: &str) {
    let Some(convo_id) = bounded_text_truncate::<1, 256>(convo_id) else {
        return;
    };
    let ev = t::MembersChangedEvent { convo_id };
    publish_event(&ev, "chat.members_changed_event");
}

pub(crate) fn emit_conversation_deleted(convo_id: &str) {
    let Some(convo_id) = bounded_text_truncate::<1, 256>(convo_id) else {
        return;
    };
    let ev = t::ConversationDeletedEvent { convo_id };
    publish_event(&ev, "chat.conversation_deleted_event");
}

pub(crate) fn emit_delivery_state_changed(
    state: DeliveryStateKind,
    detail: &str,
    delivery_adopted: bool,
) {
    let ev = t::DeliveryStateChangedEvent {
        delivery_state: map_delivery_state(state),
        detail: bounded_text_or_empty::<1024>(detail),
        delivery_adopted,
    };
    publish_event(&ev, "chat.delivery_state_changed_event");
}

pub(crate) fn emit_display_name_changed(address: &str, display_name: &str) {
    let Some(address) = bounded_text_truncate::<1, 256>(address) else {
        return;
    };
    let ev = t::DisplayNameChangedEvent {
        address,
        display_name: bounded_text_or_empty::<256>(display_name),
    };
    publish_event(&ev, "chat.display_name_changed_event");
}

// ── Shared-mode Provider adapter ─────────────────────────────────────────────

const ERR_LOCK_POISONED: &str = "internal error: module lock poisoned";

/// Native `logos-sdk` shared-mode provider for `chat_module`.
pub(crate) struct ChatAdapter {
    instance_id: u64,
    default_preset: Option<String>,
    default_log_level: Option<String>,
}

impl ChatAdapter {
    fn run_init(
        &self,
        delivery_preset: Option<&str>,
        log_level: Option<&str>,
    ) -> Result<(), t::Failure> {
        panic_hook::install_once();

        let effective_log_level = log_level
            .filter(|s| !s.is_empty())
            .or(self.default_log_level.as_deref())
            .unwrap_or_default();
        logging::install_once(effective_log_level);

        let preset = delivery_preset
            .filter(|s| !s.is_empty())
            .or(self.default_preset.as_deref())
            .unwrap_or("logos.test");

        match module().install_with(actions::initialize) {
            Err(_) => Err(failure_of(t::FailureCode::Internal, ERR_LOCK_POISONED)),
            Ok(Ok(InstallOutcome::Installed)) => {
                tracing::info!("init: state installed, bootstrapping delivery ({preset})");
                actions::start_delivery_bootstrap(preset);
                Ok(())
            }
            Ok(Ok(InstallOutcome::AlreadyInstalled)) => {
                if actions::claim_delivery_retry() {
                    tracing::info!("init: delivery never started, bootstrapping it again");
                    actions::start_delivery_bootstrap(preset);
                } else {
                    tracing::warn!(
                        "init: already initialised; any new arguments are ignored, \
                         call shutdown() first to reconfigure"
                    );
                }
                Ok(())
            }
            Ok(Err(e)) => {
                tracing::error!("init: {e}");
                Err(init_error_to_failure(&e))
            }
        }
    }
}

impl Provider for ChatAdapter {
    fn module_init(init: ModuleInit, config: Configuration) -> Result<Self, Failure> {
        let instance_id = NEXT_INSTANCE_ID.fetch_add(1, Ordering::Relaxed);
        let delivery_preset = config.delivery_preset.map(|s| s.into_string());
        let contact_registry_url = config.contact_registry_url.map(|s| s.into_string());
        let log_level = config.log_level.map(|s| s.into_string());
        let auto_init = config.auto_init.unwrap_or(false);

        let ctx = RuntimeContext {
            instance_id,
            services: init.services,
            state_dir: init.state_dir,
            contact_registry_url,
        };

        LIVE_INSTANCES.fetch_add(1, Ordering::SeqCst);
        *RUNTIME_CTX.lock().unwrap_or_else(|e| e.into_inner()) = Some(ctx);

        let adapter = ChatAdapter {
            instance_id,
            default_preset: delivery_preset,
            default_log_level: log_level,
        };

        if auto_init {
            if let Err(f) = adapter.run_init(None, None) {
                tracing::error!(
                    "auto_init failed ({:?}): {}",
                    f.code,
                    f.detail.as_ref().map(|d| d.as_str()).unwrap_or("")
                );
            }
        }

        Ok(adapter)
    }

    fn destroy(self) {
        let remaining = LIVE_INSTANCES.fetch_sub(1, Ordering::SeqCst).saturating_sub(1);
        let is_owner = {
            let mut guard = RUNTIME_CTX.lock().unwrap_or_else(|e| e.into_inner());
            let matches = guard
                .as_ref()
                .is_some_and(|ctx| ctx.instance_id == self.instance_id);
            if matches || remaining == 0 {
                *guard = None;
                true
            } else {
                false
            }
        };
        if is_owner {
            if let Ok(Some(ms)) = module().take() {
                actions::shutdown(ms);
            }
        }
    }

    fn init(&self, request: t::InitRequest) -> Result<t::InitResponse, Failure> {
        let preset = request.delivery_preset.as_ref().map(|s| s.as_str());
        let log_level = request.log_level.as_ref().map(|s| s.as_str());
        match self.run_init(preset, log_level) {
            Ok(()) => Ok(t::InitResponse::Map(t::InitResponse_Map {})),
            Err(failure) => Ok(t::InitResponse::MapFailure(t::InitResponse_MapFailure {
                failure,
            })),
        }
    }

    fn shutdown(&self, _request: t::ShutdownRequest) -> Result<t::ShutdownResponse, Failure> {
        let taken = match module().take() {
            Ok(ms) => ms,
            Err(_) => {
                return Ok(t::ShutdownResponse::MapFailure(
                    t::ShutdownResponse_MapFailure {
                        failure: failure_of(t::FailureCode::Internal, ERR_LOCK_POISONED),
                    },
                ));
            }
        };
        if let Some(ms) = taken {
            actions::shutdown(ms);
        }
        Ok(t::ShutdownResponse::Map(t::ShutdownResponse_Map {}))
    }

    fn get_log_path(&self, _request: t::GetLogPathRequest) -> Result<t::GetLogPathResponse, Failure> {
        Ok(t::GetLogPathResponse {
            log_path: bounded_text_or_empty::<4096>(&logging::log_path()),
        })
    }

    fn health(&self, _request: t::HealthRequest) -> Result<t::HealthResponse, Failure> {
        Ok(t::HealthResponse { healthy: true })
    }

    fn get_address(&self, _request: t::GetAddressRequest) -> Result<t::GetAddressResponse, Failure> {
        Ok(t::GetAddressResponse {
            address: bounded_text_or_empty::<256>(&actions::get_address()),
        })
    }

    fn get_display_name(
        &self,
        request: t::GetDisplayNameRequest,
    ) -> Result<t::GetDisplayNameResponse, Failure> {
        let name = actions::display_name(request.address.as_str());
        Ok(t::GetDisplayNameResponse {
            display_name: bounded_text_or_empty::<256>(&name),
        })
    }

    fn set_display_name(
        &self,
        request: t::SetDisplayNameRequest,
    ) -> Result<t::SetDisplayNameResponse, Failure> {
        match actions::set_display_name(request.display_name.as_str()) {
            Ok(()) => Ok(t::SetDisplayNameResponse::Map(
                t::SetDisplayNameResponse_Map {},
            )),
            Err(e) => Ok(t::SetDisplayNameResponse::MapFailure(
                t::SetDisplayNameResponse_MapFailure {
                    failure: core_error_to_failure(&e),
                },
            )),
        }
    }

    fn create_conversation(
        &self,
        request: t::CreateConversationRequest,
    ) -> Result<t::CreateConversationResponse, Failure> {
        match actions::create_conversation(request.peer_address.as_str()) {
            Ok(convo_id) => match bounded_text_truncate::<1, 256>(&convo_id) {
                Some(convo_id) => Ok(t::CreateConversationResponse::MapConvoId(
                    t::CreateConversationResponse_MapConvoId { convo_id },
                )),
                None => Ok(t::CreateConversationResponse::MapFailure(
                    t::CreateConversationResponse_MapFailure {
                        failure: failure_of(t::FailureCode::Internal, "empty conversation id"),
                    },
                )),
            },
            Err(e) => Ok(t::CreateConversationResponse::MapFailure(
                t::CreateConversationResponse_MapFailure {
                    failure: core_error_to_failure(&e),
                },
            )),
        }
    }

    fn create_group_conversation(
        &self,
        request: t::CreateGroupConversationRequest,
    ) -> Result<t::CreateGroupConversationResponse, Failure> {
        match actions::create_group_conversation(request.name.as_str(), request.desc.as_str()) {
            Ok(convo_id) => match bounded_text_truncate::<1, 256>(&convo_id) {
                Some(convo_id) => Ok(t::CreateGroupConversationResponse::MapConvoId(
                    t::CreateGroupConversationResponse_MapConvoId { convo_id },
                )),
                None => Ok(t::CreateGroupConversationResponse::MapFailure(
                    t::CreateGroupConversationResponse_MapFailure {
                        failure: failure_of(t::FailureCode::Internal, "empty conversation id"),
                    },
                )),
            },
            Err(e) => Ok(t::CreateGroupConversationResponse::MapFailure(
                t::CreateGroupConversationResponse_MapFailure {
                    failure: core_error_to_failure(&e),
                },
            )),
        }
    }

    fn add_group_members(
        &self,
        request: t::AddGroupMembersRequest,
    ) -> Result<t::AddGroupMembersResponse, Failure> {
        let peers: Vec<&str> = request.peer_addresses.iter().map(|p| p.as_str()).collect();
        match actions::add_group_members(request.convo_id.as_str(), &peers) {
            Ok(()) => Ok(t::AddGroupMembersResponse::Map(
                t::AddGroupMembersResponse_Map {},
            )),
            Err(e) => Ok(t::AddGroupMembersResponse::MapFailure(
                t::AddGroupMembersResponse_MapFailure {
                    failure: core_error_to_failure(&e),
                },
            )),
        }
    }

    fn list_conversations(
        &self,
        _request: t::ListConversationsRequest,
    ) -> Result<t::ListConversationsResponse, Failure> {
        Ok(t::ListConversationsResponse {
            conversations: actions::list_conversations(),
        })
    }

    fn get_messages(
        &self,
        request: t::GetMessagesRequest,
    ) -> Result<t::GetMessagesResponse, Failure> {
        Ok(t::GetMessagesResponse {
            messages: actions::get_messages(request.convo_id.as_str()),
        })
    }

    fn list_group_members(
        &self,
        request: t::ListGroupMembersRequest,
    ) -> Result<t::ListGroupMembersResponse, Failure> {
        Ok(t::ListGroupMembersResponse {
            members: actions::list_group_members(request.convo_id.as_str()),
        })
    }

    fn get_debug_data(
        &self,
        request: t::GetDebugDataRequest,
    ) -> Result<t::GetDebugDataResponse, Failure> {
        match actions::get_debug_data(request.convo_id.as_str()) {
            Ok(map) => {
                let json_str = serde_json::Value::Object(map).to_string();
                Ok(t::GetDebugDataResponse::MapJson(
                    t::GetDebugDataResponse_MapJson {
                        json: bounded_text_or_empty::<262144>(&json_str),
                    },
                ))
            }
            Err(e) => Ok(t::GetDebugDataResponse::MapFailure(
                t::GetDebugDataResponse_MapFailure {
                    failure: core_error_to_failure(&e),
                },
            )),
        }
    }

    fn send_message(
        &self,
        request: t::SendMessageRequest,
    ) -> Result<t::SendMessageResponse, Failure> {
        match actions::send_message(request.convo_id.as_str(), request.content.as_str()) {
            Ok(()) => Ok(t::SendMessageResponse::Map(t::SendMessageResponse_Map {})),
            Err(e) => Ok(t::SendMessageResponse::MapFailure(
                t::SendMessageResponse_MapFailure {
                    failure: core_error_to_failure(&e),
                },
            )),
        }
    }

    fn set_conversation_nickname(
        &self,
        request: t::SetConversationNicknameRequest,
    ) -> Result<t::SetConversationNicknameResponse, Failure> {
        match actions::set_conversation_nickname(
            request.convo_id.as_str(),
            request.nickname.as_str(),
        ) {
            Ok(()) => Ok(t::SetConversationNicknameResponse::Map(
                t::SetConversationNicknameResponse_Map {},
            )),
            Err(e) => Ok(t::SetConversationNicknameResponse::MapFailure(
                t::SetConversationNicknameResponse_MapFailure {
                    failure: core_error_to_failure(&e),
                },
            )),
        }
    }

    fn delete_conversation(
        &self,
        request: t::DeleteConversationRequest,
    ) -> Result<t::DeleteConversationResponse, Failure> {
        match actions::delete_conversation(request.convo_id.as_str()) {
            Ok(()) => Ok(t::DeleteConversationResponse::Map(
                t::DeleteConversationResponse_Map {},
            )),
            Err(e) => Ok(t::DeleteConversationResponse::MapFailure(
                t::DeleteConversationResponse_MapFailure {
                    failure: core_error_to_failure(&e),
                },
            )),
        }
    }

    fn status(&self, _request: t::StatusRequest) -> Result<t::StatusResponse, Failure> {
        Ok(actions::status())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::display_name::DisplayNameError;

    #[test]
    fn delivery_state_maps_all_variants() {
        assert_eq!(
            map_delivery_state(DeliveryStateKind::Initialising),
            t::DeliveryState::Initialising
        );
        assert_eq!(
            map_delivery_state(DeliveryStateKind::Online),
            t::DeliveryState::Online
        );
        assert_eq!(
            map_delivery_state(DeliveryStateKind::Offline),
            t::DeliveryState::Offline
        );
        assert_eq!(
            map_delivery_state(DeliveryStateKind::Error),
            t::DeliveryState::Error
        );
        assert_eq!(
            map_delivery_state(DeliveryStateKind::Stopped),
            t::DeliveryState::Stopped
        );
    }

    #[test]
    fn core_errors_map_to_expected_cddl_failure_codes() {
        assert_eq!(
            core_error_to_failure(&CoreError::NotInit).code,
            t::FailureCode::NotInitialised
        );
        assert_eq!(
            core_error_to_failure(&CoreError::NotFound).code,
            t::FailureCode::NotFound
        );
        assert_eq!(
            core_error_to_failure(&CoreError::HistoryOnly).code,
            t::FailureCode::HistoryOnly
        );
        assert_eq!(
            core_error_to_failure(&CoreError::DisplayName(DisplayNameError::Empty)).code,
            t::FailureCode::InvalidArgument
        );
        assert_eq!(
            core_error_to_failure(&CoreError::Internal("boom".into())).code,
            t::FailureCode::Internal
        );
        assert_eq!(
            init_error_to_failure(&InitError::Delivery("down".into())).code,
            t::FailureCode::DeliveryError
        );
    }

    #[test]
    fn bounded_text_truncates_on_utf8_boundaries() {
        // Each 'é' is 2 bytes in UTF-8; 5 bytes fits at most 2 chars (4 bytes).
        let clipped = bounded_text_truncate::<1, 5>("ééé").unwrap();
        assert_eq!(clipped.as_str(), "éé");
        assert!(bounded_text_truncate::<1, 5>("").is_none());
        assert_eq!(bounded_text_or_empty::<5>("").as_str(), "");
    }

    #[test]
    fn unique_route_keys_are_distinct() {
        let a = unique_route_request_key();
        let b = unique_route_request_key();
        assert_ne!(a.as_str(), b.as_str());
        assert!(a.as_str().starts_with("chat-delivery-"));
    }

    #[test]
    fn delivery_contract_schema_cbor_is_valid() {
        assert!(!DELIVERY_SCHEMA_CBOR.is_empty());
        assert_eq!(DELIVERY_CONTRACT_ROOT.len(), 32);
    }
}
