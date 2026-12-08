// chat_module_client.rs: typed consumer client for module chat_module, rendered by logos-sdk-gen
// from description format version 1. A sibling of chat_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::chat_module_types as t__;
use ::logos_sdk as sdk__;

/// Typed consumer client over a materialized [`sdk__::consumer::Route`].
#[derive(Clone, Debug)]
pub struct Client {
    route: sdk__::consumer::Route,
}

#[rustfmt::skip]
impl Client {
    /// Wraps a materialized route.
    pub fn new(route: sdk__::consumer::Route) -> Self { Self { route } }

    /// Borrows the underlying route handle.
    pub fn route(&self) -> &sdk__::consumer::Route { &self.route }

    /// Blocking call to `add_group_members` (`chat.add_group_members`).
    pub fn add_group_members(&self, request: &t__::chat::AddGroupMembersRequest) -> ::core::result::Result<t__::chat::AddGroupMembersResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::chat::AddGroupMembersRequest, t__::chat::AddGroupMembersResponse>("add_group_members", request, false, false)
    }

    /// Asynchronous future call to `add_group_members` (`chat.add_group_members`).
    pub fn add_group_members_async(&self, request: &t__::chat::AddGroupMembersRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::chat::AddGroupMembersResponse> {
        self.route.call_async_typed::<t__::chat::AddGroupMembersRequest, t__::chat::AddGroupMembersResponse>("add_group_members", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `add_group_members` (`chat.add_group_members`).
    pub fn prepare_add_group_members(&self, request: &t__::chat::AddGroupMembersRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::chat::AddGroupMembersResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::chat::AddGroupMembersRequest, t__::chat::AddGroupMembersResponse>("add_group_members", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `create_conversation` (`chat.create_conversation`).
    pub fn create_conversation(&self, request: &t__::chat::CreateConversationRequest) -> ::core::result::Result<t__::chat::CreateConversationResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::chat::CreateConversationRequest, t__::chat::CreateConversationResponse>("create_conversation", request, false, false)
    }

    /// Asynchronous future call to `create_conversation` (`chat.create_conversation`).
    pub fn create_conversation_async(&self, request: &t__::chat::CreateConversationRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::chat::CreateConversationResponse> {
        self.route.call_async_typed::<t__::chat::CreateConversationRequest, t__::chat::CreateConversationResponse>("create_conversation", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `create_conversation` (`chat.create_conversation`).
    pub fn prepare_create_conversation(&self, request: &t__::chat::CreateConversationRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::chat::CreateConversationResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::chat::CreateConversationRequest, t__::chat::CreateConversationResponse>("create_conversation", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `create_group_conversation` (`chat.create_group_conversation`).
    pub fn create_group_conversation(&self, request: &t__::chat::CreateGroupConversationRequest) -> ::core::result::Result<t__::chat::CreateGroupConversationResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::chat::CreateGroupConversationRequest, t__::chat::CreateGroupConversationResponse>("create_group_conversation", request, false, false)
    }

    /// Asynchronous future call to `create_group_conversation` (`chat.create_group_conversation`).
    pub fn create_group_conversation_async(&self, request: &t__::chat::CreateGroupConversationRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::chat::CreateGroupConversationResponse> {
        self.route.call_async_typed::<t__::chat::CreateGroupConversationRequest, t__::chat::CreateGroupConversationResponse>("create_group_conversation", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `create_group_conversation` (`chat.create_group_conversation`).
    pub fn prepare_create_group_conversation(&self, request: &t__::chat::CreateGroupConversationRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::chat::CreateGroupConversationResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::chat::CreateGroupConversationRequest, t__::chat::CreateGroupConversationResponse>("create_group_conversation", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `delete_conversation` (`chat.delete_conversation`).
    pub fn delete_conversation(&self, request: &t__::chat::DeleteConversationRequest) -> ::core::result::Result<t__::chat::DeleteConversationResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::chat::DeleteConversationRequest, t__::chat::DeleteConversationResponse>("delete_conversation", request, false, false)
    }

    /// Asynchronous future call to `delete_conversation` (`chat.delete_conversation`).
    pub fn delete_conversation_async(&self, request: &t__::chat::DeleteConversationRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::chat::DeleteConversationResponse> {
        self.route.call_async_typed::<t__::chat::DeleteConversationRequest, t__::chat::DeleteConversationResponse>("delete_conversation", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `delete_conversation` (`chat.delete_conversation`).
    pub fn prepare_delete_conversation(&self, request: &t__::chat::DeleteConversationRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::chat::DeleteConversationResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::chat::DeleteConversationRequest, t__::chat::DeleteConversationResponse>("delete_conversation", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_address` (`chat.get_address`).
    pub fn get_address(&self, request: &t__::chat::GetAddressRequest) -> ::core::result::Result<t__::chat::GetAddressResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::chat::GetAddressRequest, t__::chat::GetAddressResponse>("get_address", request, false, false)
    }

    /// Asynchronous future call to `get_address` (`chat.get_address`).
    pub fn get_address_async(&self, request: &t__::chat::GetAddressRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::chat::GetAddressResponse> {
        self.route.call_async_typed::<t__::chat::GetAddressRequest, t__::chat::GetAddressResponse>("get_address", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_address` (`chat.get_address`).
    pub fn prepare_get_address(&self, request: &t__::chat::GetAddressRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::chat::GetAddressResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::chat::GetAddressRequest, t__::chat::GetAddressResponse>("get_address", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_debug_data` (`chat.get_debug_data`).
    pub fn get_debug_data(&self, request: &t__::chat::GetDebugDataRequest) -> ::core::result::Result<t__::chat::GetDebugDataResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::chat::GetDebugDataRequest, t__::chat::GetDebugDataResponse>("get_debug_data", request, false, false)
    }

    /// Asynchronous future call to `get_debug_data` (`chat.get_debug_data`).
    pub fn get_debug_data_async(&self, request: &t__::chat::GetDebugDataRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::chat::GetDebugDataResponse> {
        self.route.call_async_typed::<t__::chat::GetDebugDataRequest, t__::chat::GetDebugDataResponse>("get_debug_data", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_debug_data` (`chat.get_debug_data`).
    pub fn prepare_get_debug_data(&self, request: &t__::chat::GetDebugDataRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::chat::GetDebugDataResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::chat::GetDebugDataRequest, t__::chat::GetDebugDataResponse>("get_debug_data", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_display_name` (`chat.get_display_name`).
    pub fn get_display_name(&self, request: &t__::chat::GetDisplayNameRequest) -> ::core::result::Result<t__::chat::GetDisplayNameResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::chat::GetDisplayNameRequest, t__::chat::GetDisplayNameResponse>("get_display_name", request, false, false)
    }

    /// Asynchronous future call to `get_display_name` (`chat.get_display_name`).
    pub fn get_display_name_async(&self, request: &t__::chat::GetDisplayNameRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::chat::GetDisplayNameResponse> {
        self.route.call_async_typed::<t__::chat::GetDisplayNameRequest, t__::chat::GetDisplayNameResponse>("get_display_name", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_display_name` (`chat.get_display_name`).
    pub fn prepare_get_display_name(&self, request: &t__::chat::GetDisplayNameRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::chat::GetDisplayNameResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::chat::GetDisplayNameRequest, t__::chat::GetDisplayNameResponse>("get_display_name", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_log_path` (`chat.get_log_path`).
    pub fn get_log_path(&self, request: &t__::chat::GetLogPathRequest) -> ::core::result::Result<t__::chat::GetLogPathResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::chat::GetLogPathRequest, t__::chat::GetLogPathResponse>("get_log_path", request, false, false)
    }

    /// Asynchronous future call to `get_log_path` (`chat.get_log_path`).
    pub fn get_log_path_async(&self, request: &t__::chat::GetLogPathRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::chat::GetLogPathResponse> {
        self.route.call_async_typed::<t__::chat::GetLogPathRequest, t__::chat::GetLogPathResponse>("get_log_path", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_log_path` (`chat.get_log_path`).
    pub fn prepare_get_log_path(&self, request: &t__::chat::GetLogPathRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::chat::GetLogPathResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::chat::GetLogPathRequest, t__::chat::GetLogPathResponse>("get_log_path", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `get_messages` (`chat.get_messages`).
    pub fn get_messages(&self, request: &t__::chat::GetMessagesRequest) -> ::core::result::Result<t__::chat::GetMessagesResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::chat::GetMessagesRequest, t__::chat::GetMessagesResponse>("get_messages", request, false, false)
    }

    /// Asynchronous future call to `get_messages` (`chat.get_messages`).
    pub fn get_messages_async(&self, request: &t__::chat::GetMessagesRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::chat::GetMessagesResponse> {
        self.route.call_async_typed::<t__::chat::GetMessagesRequest, t__::chat::GetMessagesResponse>("get_messages", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `get_messages` (`chat.get_messages`).
    pub fn prepare_get_messages(&self, request: &t__::chat::GetMessagesRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::chat::GetMessagesResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::chat::GetMessagesRequest, t__::chat::GetMessagesResponse>("get_messages", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `health` (`chat.health`).
    pub fn health(&self, request: &t__::chat::HealthRequest) -> ::core::result::Result<t__::chat::HealthResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::chat::HealthRequest, t__::chat::HealthResponse>("health", request, false, false)
    }

    /// Asynchronous future call to `health` (`chat.health`).
    pub fn health_async(&self, request: &t__::chat::HealthRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::chat::HealthResponse> {
        self.route.call_async_typed::<t__::chat::HealthRequest, t__::chat::HealthResponse>("health", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `health` (`chat.health`).
    pub fn prepare_health(&self, request: &t__::chat::HealthRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::chat::HealthResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::chat::HealthRequest, t__::chat::HealthResponse>("health", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `init` (`chat.init`).
    pub fn init(&self, request: &t__::chat::InitRequest) -> ::core::result::Result<t__::chat::InitResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::chat::InitRequest, t__::chat::InitResponse>("init", request, false, false)
    }

    /// Asynchronous future call to `init` (`chat.init`).
    pub fn init_async(&self, request: &t__::chat::InitRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::chat::InitResponse> {
        self.route.call_async_typed::<t__::chat::InitRequest, t__::chat::InitResponse>("init", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `init` (`chat.init`).
    pub fn prepare_init(&self, request: &t__::chat::InitRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::chat::InitResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::chat::InitRequest, t__::chat::InitResponse>("init", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `list_conversations` (`chat.list_conversations`).
    pub fn list_conversations(&self, request: &t__::chat::ListConversationsRequest) -> ::core::result::Result<t__::chat::ListConversationsResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::chat::ListConversationsRequest, t__::chat::ListConversationsResponse>("list_conversations", request, false, false)
    }

    /// Asynchronous future call to `list_conversations` (`chat.list_conversations`).
    pub fn list_conversations_async(&self, request: &t__::chat::ListConversationsRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::chat::ListConversationsResponse> {
        self.route.call_async_typed::<t__::chat::ListConversationsRequest, t__::chat::ListConversationsResponse>("list_conversations", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `list_conversations` (`chat.list_conversations`).
    pub fn prepare_list_conversations(&self, request: &t__::chat::ListConversationsRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::chat::ListConversationsResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::chat::ListConversationsRequest, t__::chat::ListConversationsResponse>("list_conversations", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `list_group_members` (`chat.list_group_members`).
    pub fn list_group_members(&self, request: &t__::chat::ListGroupMembersRequest) -> ::core::result::Result<t__::chat::ListGroupMembersResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::chat::ListGroupMembersRequest, t__::chat::ListGroupMembersResponse>("list_group_members", request, false, false)
    }

    /// Asynchronous future call to `list_group_members` (`chat.list_group_members`).
    pub fn list_group_members_async(&self, request: &t__::chat::ListGroupMembersRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::chat::ListGroupMembersResponse> {
        self.route.call_async_typed::<t__::chat::ListGroupMembersRequest, t__::chat::ListGroupMembersResponse>("list_group_members", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `list_group_members` (`chat.list_group_members`).
    pub fn prepare_list_group_members(&self, request: &t__::chat::ListGroupMembersRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::chat::ListGroupMembersResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::chat::ListGroupMembersRequest, t__::chat::ListGroupMembersResponse>("list_group_members", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `send_message` (`chat.send_message`).
    pub fn send_message(&self, request: &t__::chat::SendMessageRequest) -> ::core::result::Result<t__::chat::SendMessageResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::chat::SendMessageRequest, t__::chat::SendMessageResponse>("send_message", request, false, false)
    }

    /// Asynchronous future call to `send_message` (`chat.send_message`).
    pub fn send_message_async(&self, request: &t__::chat::SendMessageRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::chat::SendMessageResponse> {
        self.route.call_async_typed::<t__::chat::SendMessageRequest, t__::chat::SendMessageResponse>("send_message", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `send_message` (`chat.send_message`).
    pub fn prepare_send_message(&self, request: &t__::chat::SendMessageRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::chat::SendMessageResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::chat::SendMessageRequest, t__::chat::SendMessageResponse>("send_message", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `set_conversation_nickname` (`chat.set_conversation_nickname`).
    pub fn set_conversation_nickname(&self, request: &t__::chat::SetConversationNicknameRequest) -> ::core::result::Result<t__::chat::SetConversationNicknameResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::chat::SetConversationNicknameRequest, t__::chat::SetConversationNicknameResponse>("set_conversation_nickname", request, false, false)
    }

    /// Asynchronous future call to `set_conversation_nickname` (`chat.set_conversation_nickname`).
    pub fn set_conversation_nickname_async(&self, request: &t__::chat::SetConversationNicknameRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::chat::SetConversationNicknameResponse> {
        self.route.call_async_typed::<t__::chat::SetConversationNicknameRequest, t__::chat::SetConversationNicknameResponse>("set_conversation_nickname", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `set_conversation_nickname` (`chat.set_conversation_nickname`).
    pub fn prepare_set_conversation_nickname(&self, request: &t__::chat::SetConversationNicknameRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::chat::SetConversationNicknameResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::chat::SetConversationNicknameRequest, t__::chat::SetConversationNicknameResponse>("set_conversation_nickname", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `set_display_name` (`chat.set_display_name`).
    pub fn set_display_name(&self, request: &t__::chat::SetDisplayNameRequest) -> ::core::result::Result<t__::chat::SetDisplayNameResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::chat::SetDisplayNameRequest, t__::chat::SetDisplayNameResponse>("set_display_name", request, false, false)
    }

    /// Asynchronous future call to `set_display_name` (`chat.set_display_name`).
    pub fn set_display_name_async(&self, request: &t__::chat::SetDisplayNameRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::chat::SetDisplayNameResponse> {
        self.route.call_async_typed::<t__::chat::SetDisplayNameRequest, t__::chat::SetDisplayNameResponse>("set_display_name", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `set_display_name` (`chat.set_display_name`).
    pub fn prepare_set_display_name(&self, request: &t__::chat::SetDisplayNameRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::chat::SetDisplayNameResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::chat::SetDisplayNameRequest, t__::chat::SetDisplayNameResponse>("set_display_name", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `shutdown` (`chat.shutdown`).
    pub fn shutdown(&self, request: &t__::chat::ShutdownRequest) -> ::core::result::Result<t__::chat::ShutdownResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::chat::ShutdownRequest, t__::chat::ShutdownResponse>("shutdown", request, false, false)
    }

    /// Asynchronous future call to `shutdown` (`chat.shutdown`).
    pub fn shutdown_async(&self, request: &t__::chat::ShutdownRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::chat::ShutdownResponse> {
        self.route.call_async_typed::<t__::chat::ShutdownRequest, t__::chat::ShutdownResponse>("shutdown", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `shutdown` (`chat.shutdown`).
    pub fn prepare_shutdown(&self, request: &t__::chat::ShutdownRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::chat::ShutdownResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::chat::ShutdownRequest, t__::chat::ShutdownResponse>("shutdown", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `status` (`chat.status`).
    pub fn status(&self, request: &t__::chat::StatusRequest) -> ::core::result::Result<t__::chat::StatusResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::chat::StatusRequest, t__::chat::StatusResponse>("status", request, false, false)
    }

    /// Asynchronous future call to `status` (`chat.status`).
    pub fn status_async(&self, request: &t__::chat::StatusRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::chat::StatusResponse> {
        self.route.call_async_typed::<t__::chat::StatusRequest, t__::chat::StatusResponse>("status", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `status` (`chat.status`).
    pub fn prepare_status(&self, request: &t__::chat::StatusRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::chat::StatusResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::chat::StatusRequest, t__::chat::StatusResponse>("status", request, timeout_ms, false, false, on_done)
    }

    /// Subscribes to event `chat.conversation_created_event` (G339 1024 delivery bound).
    pub fn subscribe_conversation_created_event(&self, on_event: impl ::core::ops::Fn(t__::chat::ConversationCreatedEvent) + Send + Sync + 'static, on_end: ::core::option::Option<sdk__::consumer::SubscriptionEndCallback>) -> ::core::result::Result<sdk__::consumer::Subscription, sdk__::failure::Failure> {
        self.route.subscribe::<t__::chat::ConversationCreatedEvent>(on_event, on_end)
    }

    /// Subscribes to event `chat.conversation_deleted_event` (G339 1024 delivery bound).
    pub fn subscribe_conversation_deleted_event(&self, on_event: impl ::core::ops::Fn(t__::chat::ConversationDeletedEvent) + Send + Sync + 'static, on_end: ::core::option::Option<sdk__::consumer::SubscriptionEndCallback>) -> ::core::result::Result<sdk__::consumer::Subscription, sdk__::failure::Failure> {
        self.route.subscribe::<t__::chat::ConversationDeletedEvent>(on_event, on_end)
    }

    /// Subscribes to event `chat.conversation_updated_event` (G339 1024 delivery bound).
    pub fn subscribe_conversation_updated_event(&self, on_event: impl ::core::ops::Fn(t__::chat::ConversationUpdatedEvent) + Send + Sync + 'static, on_end: ::core::option::Option<sdk__::consumer::SubscriptionEndCallback>) -> ::core::result::Result<sdk__::consumer::Subscription, sdk__::failure::Failure> {
        self.route.subscribe::<t__::chat::ConversationUpdatedEvent>(on_event, on_end)
    }

    /// Subscribes to event `chat.delivery_state_changed_event` (G339 1024 delivery bound).
    pub fn subscribe_delivery_state_changed_event(&self, on_event: impl ::core::ops::Fn(t__::chat::DeliveryStateChangedEvent) + Send + Sync + 'static, on_end: ::core::option::Option<sdk__::consumer::SubscriptionEndCallback>) -> ::core::result::Result<sdk__::consumer::Subscription, sdk__::failure::Failure> {
        self.route.subscribe::<t__::chat::DeliveryStateChangedEvent>(on_event, on_end)
    }

    /// Subscribes to event `chat.display_name_changed_event` (G339 1024 delivery bound).
    pub fn subscribe_display_name_changed_event(&self, on_event: impl ::core::ops::Fn(t__::chat::DisplayNameChangedEvent) + Send + Sync + 'static, on_end: ::core::option::Option<sdk__::consumer::SubscriptionEndCallback>) -> ::core::result::Result<sdk__::consumer::Subscription, sdk__::failure::Failure> {
        self.route.subscribe::<t__::chat::DisplayNameChangedEvent>(on_event, on_end)
    }

    /// Subscribes to event `chat.members_changed_event` (G339 1024 delivery bound).
    pub fn subscribe_members_changed_event(&self, on_event: impl ::core::ops::Fn(t__::chat::MembersChangedEvent) + Send + Sync + 'static, on_end: ::core::option::Option<sdk__::consumer::SubscriptionEndCallback>) -> ::core::result::Result<sdk__::consumer::Subscription, sdk__::failure::Failure> {
        self.route.subscribe::<t__::chat::MembersChangedEvent>(on_event, on_end)
    }

    /// Subscribes to event `chat.message_delivered_event` (G339 1024 delivery bound).
    pub fn subscribe_message_delivered_event(&self, on_event: impl ::core::ops::Fn(t__::chat::MessageDeliveredEvent) + Send + Sync + 'static, on_end: ::core::option::Option<sdk__::consumer::SubscriptionEndCallback>) -> ::core::result::Result<sdk__::consumer::Subscription, sdk__::failure::Failure> {
        self.route.subscribe::<t__::chat::MessageDeliveredEvent>(on_event, on_end)
    }

    /// Subscribes to event `chat.message_received_event` (G339 1024 delivery bound).
    pub fn subscribe_message_received_event(&self, on_event: impl ::core::ops::Fn(t__::chat::MessageReceivedEvent) + Send + Sync + 'static, on_end: ::core::option::Option<sdk__::consumer::SubscriptionEndCallback>) -> ::core::result::Result<sdk__::consumer::Subscription, sdk__::failure::Failure> {
        self.route.subscribe::<t__::chat::MessageReceivedEvent>(on_event, on_end)
    }

    /// Subscribes to event `chat.message_sent_event` (G339 1024 delivery bound).
    pub fn subscribe_message_sent_event(&self, on_event: impl ::core::ops::Fn(t__::chat::MessageSentEvent) + Send + Sync + 'static, on_end: ::core::option::Option<sdk__::consumer::SubscriptionEndCallback>) -> ::core::result::Result<sdk__::consumer::Subscription, sdk__::failure::Failure> {
        self.route.subscribe::<t__::chat::MessageSentEvent>(on_event, on_end)
    }

}
