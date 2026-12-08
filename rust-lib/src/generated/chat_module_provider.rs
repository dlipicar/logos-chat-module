// chat_module_provider.rs: the shared-mode provider trait, C converters and runtime
// bridge of module chat_module, rendered by logos-sdk-gen from description format version 1.
// A sibling of chat_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::chat_module_types as t__;
use ::logos_sdk as sdk__;

/// The shared-mode provider trait for this module (INTERFACE §2.6, §2.8).
#[rustfmt::skip]
pub trait Provider: Send + Sync + 'static {
    /// Initializes a module instance with its checked configuration.
    fn init(init: sdk__::provider::ModuleInit, config: t__::configuration::chat::Configuration) -> ::core::result::Result<Self, sdk__::failure::Failure> where Self: Sized;
    /// Optional teardown hook run during `_MODULE_destroy`.
    fn destroy(self) where Self: Sized {}
    /// Handles `add_group_members` (`chat.add_group_members`).
    fn add_group_members(&self, request: t__::chat::AddGroupMembersRequest) -> ::core::result::Result<t__::chat::AddGroupMembersResponse, sdk__::failure::Failure>;
    /// Handles `create_conversation` (`chat.create_conversation`).
    fn create_conversation(&self, request: t__::chat::CreateConversationRequest) -> ::core::result::Result<t__::chat::CreateConversationResponse, sdk__::failure::Failure>;
    /// Handles `create_group_conversation` (`chat.create_group_conversation`).
    fn create_group_conversation(&self, request: t__::chat::CreateGroupConversationRequest) -> ::core::result::Result<t__::chat::CreateGroupConversationResponse, sdk__::failure::Failure>;
    /// Handles `delete_conversation` (`chat.delete_conversation`).
    fn delete_conversation(&self, request: t__::chat::DeleteConversationRequest) -> ::core::result::Result<t__::chat::DeleteConversationResponse, sdk__::failure::Failure>;
    /// Handles `get_address` (`chat.get_address`).
    fn get_address(&self, request: t__::chat::GetAddressRequest) -> ::core::result::Result<t__::chat::GetAddressResponse, sdk__::failure::Failure>;
    /// Handles `get_debug_data` (`chat.get_debug_data`).
    fn get_debug_data(&self, request: t__::chat::GetDebugDataRequest) -> ::core::result::Result<t__::chat::GetDebugDataResponse, sdk__::failure::Failure>;
    /// Handles `get_display_name` (`chat.get_display_name`).
    fn get_display_name(&self, request: t__::chat::GetDisplayNameRequest) -> ::core::result::Result<t__::chat::GetDisplayNameResponse, sdk__::failure::Failure>;
    /// Handles `get_log_path` (`chat.get_log_path`).
    fn get_log_path(&self, request: t__::chat::GetLogPathRequest) -> ::core::result::Result<t__::chat::GetLogPathResponse, sdk__::failure::Failure>;
    /// Handles `get_messages` (`chat.get_messages`).
    fn get_messages(&self, request: t__::chat::GetMessagesRequest) -> ::core::result::Result<t__::chat::GetMessagesResponse, sdk__::failure::Failure>;
    /// Handles `health` (`chat.health`).
    fn health(&self, request: t__::chat::HealthRequest) -> ::core::result::Result<t__::chat::HealthResponse, sdk__::failure::Failure>;
    /// Handles `init` (`chat.init`).
    fn init(&self, request: t__::chat::InitRequest) -> ::core::result::Result<t__::chat::InitResponse, sdk__::failure::Failure>;
    /// Handles `list_conversations` (`chat.list_conversations`).
    fn list_conversations(&self, request: t__::chat::ListConversationsRequest) -> ::core::result::Result<t__::chat::ListConversationsResponse, sdk__::failure::Failure>;
    /// Handles `list_group_members` (`chat.list_group_members`).
    fn list_group_members(&self, request: t__::chat::ListGroupMembersRequest) -> ::core::result::Result<t__::chat::ListGroupMembersResponse, sdk__::failure::Failure>;
    /// Handles `send_message` (`chat.send_message`).
    fn send_message(&self, request: t__::chat::SendMessageRequest) -> ::core::result::Result<t__::chat::SendMessageResponse, sdk__::failure::Failure>;
    /// Handles `set_conversation_nickname` (`chat.set_conversation_nickname`).
    fn set_conversation_nickname(&self, request: t__::chat::SetConversationNicknameRequest) -> ::core::result::Result<t__::chat::SetConversationNicknameResponse, sdk__::failure::Failure>;
    /// Handles `set_display_name` (`chat.set_display_name`).
    fn set_display_name(&self, request: t__::chat::SetDisplayNameRequest) -> ::core::result::Result<t__::chat::SetDisplayNameResponse, sdk__::failure::Failure>;
    /// Handles `shutdown` (`chat.shutdown`).
    fn shutdown(&self, request: t__::chat::ShutdownRequest) -> ::core::result::Result<t__::chat::ShutdownResponse, sdk__::failure::Failure>;
    /// Handles `status` (`chat.status`).
    fn status(&self, request: t__::chat::StatusRequest) -> ::core::result::Result<t__::chat::StatusResponse, sdk__::failure::Failure>;
}

/// The confined-mode provider trait for this module (G335, INTERFACE §2.9.2).
/// The module type need not be `Send` or `Sync`: it is created, invoked, destroyed,
/// and dropped exclusively on its confined module thread.
#[rustfmt::skip]
pub trait ConfinedProvider: ::core::marker::Sized + 'static {
    /// Initializes a confined module instance on its module thread with its checked configuration.
    fn init(init: sdk__::async_provider::ConfinedModuleInit, config: t__::configuration::chat::Configuration) -> ::core::result::Result<Self, sdk__::failure::Failure>;
    /// Optional teardown hook run on the module thread during destroy step 2 (Fable S6).
    fn destroy(&self) {}
    /// Handles `add_group_members` (`chat.add_group_members`) asynchronously on the confined module thread.
    fn add_group_members(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::chat::AddGroupMembersRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::chat::AddGroupMembersResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `create_conversation` (`chat.create_conversation`) asynchronously on the confined module thread.
    fn create_conversation(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::chat::CreateConversationRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::chat::CreateConversationResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `create_group_conversation` (`chat.create_group_conversation`) asynchronously on the confined module thread.
    fn create_group_conversation(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::chat::CreateGroupConversationRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::chat::CreateGroupConversationResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `delete_conversation` (`chat.delete_conversation`) asynchronously on the confined module thread.
    fn delete_conversation(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::chat::DeleteConversationRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::chat::DeleteConversationResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `get_address` (`chat.get_address`) asynchronously on the confined module thread.
    fn get_address(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::chat::GetAddressRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::chat::GetAddressResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `get_debug_data` (`chat.get_debug_data`) asynchronously on the confined module thread.
    fn get_debug_data(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::chat::GetDebugDataRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::chat::GetDebugDataResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `get_display_name` (`chat.get_display_name`) asynchronously on the confined module thread.
    fn get_display_name(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::chat::GetDisplayNameRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::chat::GetDisplayNameResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `get_log_path` (`chat.get_log_path`) asynchronously on the confined module thread.
    fn get_log_path(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::chat::GetLogPathRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::chat::GetLogPathResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `get_messages` (`chat.get_messages`) asynchronously on the confined module thread.
    fn get_messages(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::chat::GetMessagesRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::chat::GetMessagesResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `health` (`chat.health`) asynchronously on the confined module thread.
    fn health(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::chat::HealthRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::chat::HealthResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `init` (`chat.init`) asynchronously on the confined module thread.
    fn init(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::chat::InitRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::chat::InitResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `list_conversations` (`chat.list_conversations`) asynchronously on the confined module thread.
    fn list_conversations(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::chat::ListConversationsRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::chat::ListConversationsResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `list_group_members` (`chat.list_group_members`) asynchronously on the confined module thread.
    fn list_group_members(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::chat::ListGroupMembersRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::chat::ListGroupMembersResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `send_message` (`chat.send_message`) asynchronously on the confined module thread.
    fn send_message(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::chat::SendMessageRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::chat::SendMessageResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `set_conversation_nickname` (`chat.set_conversation_nickname`) asynchronously on the confined module thread.
    fn set_conversation_nickname(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::chat::SetConversationNicknameRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::chat::SetConversationNicknameResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `set_display_name` (`chat.set_display_name`) asynchronously on the confined module thread.
    fn set_display_name(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::chat::SetDisplayNameRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::chat::SetDisplayNameResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `shutdown` (`chat.shutdown`) asynchronously on the confined module thread.
    fn shutdown(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::chat::ShutdownRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::chat::ShutdownResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `status` (`chat.status`) asynchronously on the confined module thread.
    fn status(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::chat::StatusRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::chat::StatusResponse, sdk__::failure::Failure>> + 'static>>;
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Add_group_members_response_AR_Map_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::std::vec::Vec::new())))
}
#[rustfmt::skip]
unsafe fn c_out_logos_chat_Add_group_members_response_AR_Map_t<'v>(_a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Conversation_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Conversation_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("convo_id"), unsafe { sdk__::arena::in_text(s__.convo_id)? })); f__.pc = 1; }
        1 => { if !s__.has_description { f__.pc = 2; continue; } f__.entries.push((sdk__::cbor::Value::text("description"), unsafe { sdk__::arena::in_text(s__.description)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("history_only"), sdk__::cbor::Value::Bool(s__.history_only))); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("last_activity_ms"), sdk__::cbor::Value::Uint(s__.last_activity_ms))); f__.pc = 5; }
        5 => { if !s__.has_name { f__.pc = 6; continue; } f__.entries.push((sdk__::cbor::Value::text("name"), unsafe { sdk__::arena::in_text(s__.name)? })); f__.pc = 6; }
        6 => { if !s__.has_nickname { f__.pc = 7; continue; } f__.entries.push((sdk__::cbor::Value::text("nickname"), unsafe { sdk__::arena::in_text(s__.nickname)? })); f__.pc = 7; }
        7 => { if !s__.has_peer { f__.pc = 8; continue; } f__.entries.push((sdk__::cbor::Value::text("peer"), unsafe { sdk__::arena::in_text(s__.peer)? })); f__.pc = 8; }
        8 => { if !s__.has_preview { f__.pc = 9; continue; } f__.entries.push((sdk__::cbor::Value::text("preview"), unsafe { sdk__::arena::in_text(s__.preview)? })); f__.pc = 9; }
        9 => { if !s__.has_protocol { f__.pc = 10; continue; } f__.entries.push((sdk__::cbor::Value::text("protocol"), unsafe { sdk__::arena::in_text(s__.protocol)? })); f__.pc = 10; }
        10 => { f__.entries.push((sdk__::cbor::Value::text("total_messages"), sdk__::cbor::Value::Uint(s__.total_messages))); f__.pc = 11; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Conversation_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Conversation_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("convo_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.convo_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let ::core::option::Option::Some(fv__) = f__.v.get("description") else { d__.has_description = false; f__.pc = 2; continue; }; d__.has_description = true; d__.description = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("history_only").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.history_only = sdk__::convert::out_bool(fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("last_activity_ms").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.last_activity_ms = sdk__::convert::out_u64(fv__)?; f__.pc = 5; }
        5 => { let ::core::option::Option::Some(fv__) = f__.v.get("name") else { d__.has_name = false; f__.pc = 6; continue; }; d__.has_name = true; d__.name = sdk__::convert::out_text(a__, fv__)?; f__.pc = 6; }
        6 => { let ::core::option::Option::Some(fv__) = f__.v.get("nickname") else { d__.has_nickname = false; f__.pc = 7; continue; }; d__.has_nickname = true; d__.nickname = sdk__::convert::out_text(a__, fv__)?; f__.pc = 7; }
        7 => { let ::core::option::Option::Some(fv__) = f__.v.get("peer") else { d__.has_peer = false; f__.pc = 8; continue; }; d__.has_peer = true; d__.peer = sdk__::convert::out_text(a__, fv__)?; f__.pc = 8; }
        8 => { let ::core::option::Option::Some(fv__) = f__.v.get("preview") else { d__.has_preview = false; f__.pc = 9; continue; }; d__.has_preview = true; d__.preview = sdk__::convert::out_text(a__, fv__)?; f__.pc = 9; }
        9 => { let ::core::option::Option::Some(fv__) = f__.v.get("protocol") else { d__.has_protocol = false; f__.pc = 10; continue; }; d__.has_protocol = true; d__.protocol = sdk__::convert::out_text(a__, fv__)?; f__.pc = 10; }
        10 => { let fv__ = f__.v.get("total_messages").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.total_messages = sdk__::convert::out_u64(fv__)?; f__.pc = 11; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Conversation_created_event_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Conversation_created_event_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("convo_id"), unsafe { sdk__::arena::in_text(s__.convo_id)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("desc"), unsafe { sdk__::arena::in_text(s__.desc)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("is_outgoing"), sdk__::cbor::Value::Bool(s__.is_outgoing))); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("kind"), unsafe { sdk__::arena::in_text(s__.kind)? })); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("name"), unsafe { sdk__::arena::in_text(s__.name)? })); f__.pc = 5; }
        5 => { f__.entries.push((sdk__::cbor::Value::text("peer_label"), unsafe { sdk__::arena::in_text(s__.peer_label)? })); f__.pc = 6; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Conversation_created_event_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Conversation_created_event_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("convo_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.convo_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("desc").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.desc = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("is_outgoing").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.is_outgoing = sdk__::convert::out_bool(fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.kind = sdk__::convert::out_text(a__, fv__)?; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("name").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.name = sdk__::convert::out_text(a__, fv__)?; f__.pc = 5; }
        5 => { let fv__ = f__.v.get("peer_label").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.peer_label = sdk__::convert::out_text(a__, fv__)?; f__.pc = 6; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Conversation_deleted_event_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Conversation_deleted_event_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("convo_id"), unsafe { sdk__::arena::in_text(s__.convo_id)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Conversation_deleted_event_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Conversation_deleted_event_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("convo_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.convo_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Conversation_updated_event_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Conversation_updated_event_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("convo_id"), unsafe { sdk__::arena::in_text(s__.convo_id)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Conversation_updated_event_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Conversation_updated_event_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("convo_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.convo_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Create_conversation_response_AR_Map_convo_id_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Create_conversation_response_AR_Map_convo_id_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("convo_id"), unsafe { sdk__::arena::in_text(s__.convo_id)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Create_conversation_response_AR_Map_convo_id_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Create_conversation_response_AR_Map_convo_id_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("convo_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.convo_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Create_group_conversation_response_AR_Map_convo_id_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Create_group_conversation_response_AR_Map_convo_id_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("convo_id"), unsafe { sdk__::arena::in_text(s__.convo_id)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Create_group_conversation_response_AR_Map_convo_id_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Create_group_conversation_response_AR_Map_convo_id_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("convo_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.convo_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Delete_conversation_response_AR_Map_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::std::vec::Vec::new())))
}
#[rustfmt::skip]
unsafe fn c_out_logos_chat_Delete_conversation_response_AR_Map_t<'v>(_a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Delivery_state_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Delivery_state_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("error"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("initialising"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("offline"))),
        3 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("online"))),
        4 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("stopped"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_chat_Delivery_state_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Delivery_state_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Delivery_state_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::chat::DeliveryState as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        4 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        2 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        1 => { d__.kind = 3; ::core::result::Result::Ok(::core::option::Option::None) }
        3 => { d__.kind = 4; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Display_name_changed_event_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Display_name_changed_event_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("address"), unsafe { sdk__::arena::in_text(s__.address)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("display_name"), unsafe { sdk__::arena::in_text(s__.display_name)? })); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Display_name_changed_event_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Display_name_changed_event_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("address").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.address = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("display_name").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.display_name = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Failure_code_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Failure_code_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("account-error"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("delivery-error"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("history-only"))),
        3 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("internal"))),
        4 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("invalid-argument"))),
        5 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("not-found"))),
        6 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("not-initialised"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_chat_Failure_code_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Failure_code_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Failure_code_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::chat::FailureCode as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        3 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        4 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        2 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 3; ::core::result::Result::Ok(::core::option::Option::None) }
        6 => { d__.kind = 4; ::core::result::Result::Ok(::core::option::Option::None) }
        1 => { d__.kind = 5; ::core::result::Result::Ok(::core::option::Option::None) }
        5 => { d__.kind = 6; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Get_debug_data_response_AR_Map_json_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Get_debug_data_response_AR_Map_json_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("json"), unsafe { sdk__::arena::in_text(s__.json)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Get_debug_data_response_AR_Map_json_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Get_debug_data_response_AR_Map_json_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("json").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.json = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Group_member_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Group_member_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("address"), unsafe { sdk__::arena::in_text(s__.address)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("pending"), sdk__::cbor::Value::Bool(s__.pending))); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Group_member_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Group_member_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("address").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.address = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("pending").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.pending = sdk__::convert::out_bool(fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Init_response_AR_Map_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::std::vec::Vec::new())))
}
#[rustfmt::skip]
unsafe fn c_out_logos_chat_Init_response_AR_Map_t<'v>(_a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Members_changed_event_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Members_changed_event_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("convo_id"), unsafe { sdk__::arena::in_text(s__.convo_id)? })); f__.pc = 1; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Members_changed_event_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Members_changed_event_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("convo_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.convo_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Message_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Message_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("content"), unsafe { sdk__::arena::in_text(s__.content)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("delivered"), sdk__::cbor::Value::Bool(s__.delivered))); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("from_self"), sdk__::cbor::Value::Bool(s__.from_self))); f__.pc = 3; }
        3 => { if !s__.has_message_id { f__.pc = 4; continue; } f__.entries.push((sdk__::cbor::Value::text("message_id"), unsafe { sdk__::arena::in_text(s__.message_id)? })); f__.pc = 4; }
        4 => { if !s__.has_sender { f__.pc = 5; continue; } f__.entries.push((sdk__::cbor::Value::text("sender"), unsafe { sdk__::arena::in_text(s__.sender)? })); f__.pc = 5; }
        5 => { f__.entries.push((sdk__::cbor::Value::text("timestamp_ms"), sdk__::cbor::Value::Uint(s__.timestamp_ms))); f__.pc = 6; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Message_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Message_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("content").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.content = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("delivered").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.delivered = sdk__::convert::out_bool(fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("from_self").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.from_self = sdk__::convert::out_bool(fv__)?; f__.pc = 3; }
        3 => { let ::core::option::Option::Some(fv__) = f__.v.get("message_id") else { d__.has_message_id = false; f__.pc = 4; continue; }; d__.has_message_id = true; d__.message_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 4; }
        4 => { let ::core::option::Option::Some(fv__) = f__.v.get("sender") else { d__.has_sender = false; f__.pc = 5; continue; }; d__.has_sender = true; d__.sender = sdk__::convert::out_text(a__, fv__)?; f__.pc = 5; }
        5 => { let fv__ = f__.v.get("timestamp_ms").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.timestamp_ms = sdk__::convert::out_u64(fv__)?; f__.pc = 6; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Message_delivered_event_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Message_delivered_event_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("convo_id"), unsafe { sdk__::arena::in_text(s__.convo_id)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("message_id"), unsafe { sdk__::arena::in_text(s__.message_id)? })); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Message_delivered_event_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Message_delivered_event_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("convo_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.convo_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("message_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.message_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Message_received_event_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Message_received_event_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("content"), unsafe { sdk__::arena::in_text(s__.content)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("convo_id"), unsafe { sdk__::arena::in_text(s__.convo_id)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("sender"), unsafe { sdk__::arena::in_text(s__.sender)? })); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("timestamp_ms"), sdk__::cbor::Value::Uint(s__.timestamp_ms))); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Message_received_event_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Message_received_event_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("content").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.content = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("convo_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.convo_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("sender").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.sender = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("timestamp_ms").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.timestamp_ms = sdk__::convert::out_u64(fv__)?; f__.pc = 4; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Message_sent_event_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Message_sent_event_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("content"), unsafe { sdk__::arena::in_text(s__.content)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("convo_id"), unsafe { sdk__::arena::in_text(s__.convo_id)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("message_id"), unsafe { sdk__::arena::in_text(s__.message_id)? })); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("timestamp_ms"), sdk__::cbor::Value::Uint(s__.timestamp_ms))); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Message_sent_event_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Message_sent_event_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("content").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.content = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("convo_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.convo_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("message_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.message_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("timestamp_ms").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.timestamp_ms = sdk__::convert::out_u64(fv__)?; f__.pc = 4; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Send_message_response_AR_Map_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::std::vec::Vec::new())))
}
#[rustfmt::skip]
unsafe fn c_out_logos_chat_Send_message_response_AR_Map_t<'v>(_a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Set_conversation_nickname_response_AR_Map_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::std::vec::Vec::new())))
}
#[rustfmt::skip]
unsafe fn c_out_logos_chat_Set_conversation_nickname_response_AR_Map_t<'v>(_a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Set_display_name_response_AR_Map_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::std::vec::Vec::new())))
}
#[rustfmt::skip]
unsafe fn c_out_logos_chat_Set_display_name_response_AR_Map_t<'v>(_a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Shutdown_response_AR_Map_t(f__: &mut sdk__::convert::InFrame, _inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::std::vec::Vec::new())))
}
#[rustfmt::skip]
unsafe fn c_out_logos_chat_Shutdown_response_AR_Map_t<'v>(_a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    ::core::result::Result::Ok(::core::option::Option::None)
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Delivery_state_changed_event_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Delivery_state_changed_event_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("delivery_adopted"), sdk__::cbor::Value::Bool(s__.delivery_adopted))); f__.pc = 1; }
        1 => { f__.pc = 2; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Delivery_state_t, (&raw const s__.delivery_state).cast(), f__.depth + 1))); }
        2 => { f__.entries.push((sdk__::cbor::Value::text("delivery_state"), inc__.take().unwrap())); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("detail"), unsafe { sdk__::arena::in_text(s__.detail)? })); f__.pc = 4; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Delivery_state_changed_event_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Delivery_state_changed_event_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("delivery_adopted").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.delivery_adopted = sdk__::convert::out_bool(fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("delivery_state").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 2; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Delivery_state_t, fv__, (&raw mut d__.delivery_state).cast(), f__.depth + 1))); }
        2 => { let fv__ = f__.v.get("detail").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.detail = sdk__::convert::out_text(a__, fv__)?; f__.pc = 3; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Failure_code_t, (&raw const s__.code).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("code"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { if !s__.has_detail { f__.pc = 3; continue; } f__.entries.push((sdk__::cbor::Value::text("detail"), unsafe { sdk__::arena::in_text(s__.detail)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("code").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Failure_code_t, fv__, (&raw mut d__.code).cast(), f__.depth + 1))); }
        1 => { let ::core::option::Option::Some(fv__) = f__.v.get("detail") else { d__.has_detail = false; f__.pc = 2; continue; }; d__.has_detail = true; d__.detail = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Add_group_members_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Add_group_members_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Add_group_members_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Add_group_members_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Create_conversation_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Create_conversation_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Create_conversation_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Create_conversation_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Create_group_conversation_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Create_group_conversation_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Create_group_conversation_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Create_group_conversation_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Delete_conversation_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Delete_conversation_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Delete_conversation_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Delete_conversation_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Get_debug_data_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Get_debug_data_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Get_debug_data_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Get_debug_data_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Init_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Init_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Init_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Init_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Send_message_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Send_message_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Send_message_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Send_message_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Set_conversation_nickname_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Set_conversation_nickname_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Set_conversation_nickname_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Set_conversation_nickname_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Set_display_name_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Set_display_name_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Set_display_name_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Set_display_name_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Shutdown_response_AR_Map_failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Shutdown_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Shutdown_response_AR_Map_failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Shutdown_response_AR_Map_failure_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Add_group_members_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Add_group_members_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Add_group_members_response_AR_Map_t, (unsafe { &raw const s__.value.arm_Map }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Add_group_members_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_chat_Add_group_members_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Add_group_members_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Add_group_members_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::chat::AddGroupMembersResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Add_group_members_response_AR_Map_t, f__.v, (unsafe { &raw mut d__.value.arm_Map }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Add_group_members_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Create_conversation_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Create_conversation_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Create_conversation_response_AR_Map_convo_id_t, (unsafe { &raw const s__.value.arm_Map_convo_id }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Create_conversation_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_chat_Create_conversation_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Create_conversation_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Create_conversation_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::chat::CreateConversationResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Create_conversation_response_AR_Map_convo_id_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_convo_id }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Create_conversation_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Create_group_conversation_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Create_group_conversation_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Create_group_conversation_response_AR_Map_convo_id_t, (unsafe { &raw const s__.value.arm_Map_convo_id }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Create_group_conversation_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_chat_Create_group_conversation_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Create_group_conversation_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Create_group_conversation_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::chat::CreateGroupConversationResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Create_group_conversation_response_AR_Map_convo_id_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_convo_id }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Create_group_conversation_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Delete_conversation_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Delete_conversation_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Delete_conversation_response_AR_Map_t, (unsafe { &raw const s__.value.arm_Map }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Delete_conversation_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_chat_Delete_conversation_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Delete_conversation_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Delete_conversation_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::chat::DeleteConversationResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Delete_conversation_response_AR_Map_t, f__.v, (unsafe { &raw mut d__.value.arm_Map }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Delete_conversation_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Get_debug_data_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Get_debug_data_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Get_debug_data_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Get_debug_data_response_AR_Map_json_t, (unsafe { &raw const s__.value.arm_Map_json }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_chat_Get_debug_data_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Get_debug_data_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Get_debug_data_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::chat::GetDebugDataResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        1 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Get_debug_data_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Get_debug_data_response_AR_Map_json_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_json }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Init_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Init_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Init_response_AR_Map_t, (unsafe { &raw const s__.value.arm_Map }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Init_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_chat_Init_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Init_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Init_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::chat::InitResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Init_response_AR_Map_t, f__.v, (unsafe { &raw mut d__.value.arm_Map }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Init_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Send_message_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Send_message_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Send_message_response_AR_Map_t, (unsafe { &raw const s__.value.arm_Map }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Send_message_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_chat_Send_message_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Send_message_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Send_message_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::chat::SendMessageResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Send_message_response_AR_Map_t, f__.v, (unsafe { &raw mut d__.value.arm_Map }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Send_message_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Set_conversation_nickname_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Set_conversation_nickname_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Set_conversation_nickname_response_AR_Map_t, (unsafe { &raw const s__.value.arm_Map }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Set_conversation_nickname_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_chat_Set_conversation_nickname_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Set_conversation_nickname_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Set_conversation_nickname_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::chat::SetConversationNicknameResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Set_conversation_nickname_response_AR_Map_t, f__.v, (unsafe { &raw mut d__.value.arm_Map }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Set_conversation_nickname_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Set_display_name_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Set_display_name_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Set_display_name_response_AR_Map_t, (unsafe { &raw const s__.value.arm_Map }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Set_display_name_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_chat_Set_display_name_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Set_display_name_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Set_display_name_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::chat::SetDisplayNameResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Set_display_name_response_AR_Map_t, f__.v, (unsafe { &raw mut d__.value.arm_Map }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Set_display_name_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_chat_Shutdown_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_chat_Shutdown_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Shutdown_response_AR_Map_t, (unsafe { &raw const s__.value.arm_Map }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_chat_Shutdown_response_AR_Map_failure_t, (unsafe { &raw const s__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_chat_Shutdown_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_chat_Shutdown_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_chat_Shutdown_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::chat::ShutdownResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Shutdown_response_AR_Map_t, f__.v, (unsafe { &raw mut d__.value.arm_Map }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_chat_Shutdown_response_AR_Map_failure_t, f__.v, (unsafe { &raw mut d__.value.arm_Map_failure }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

/// Shared-mode runtime bridge for `logos_sdk::provider::SharedHooks<Runtime<M>>`.
#[derive(Debug)]
pub struct Runtime<M>(::core::marker::PhantomData<fn() -> M>);

#[rustfmt::skip]
impl<M: Provider> sdk__::provider::SharedRuntime for Runtime<M> {
    const DECLARES_EVENTS: bool = true;
    const CONFIG_ROOTS: ::core::option::Option<sdk__::provider::ConfigurationRoots> = ::core::option::Option::Some(t__::configuration::ROOTS);
    type Instance = M;

    fn create(mut init: sdk__::provider::ModuleInit) -> ::core::result::Result<M, sdk__::failure::Failure> {
        let raw__ = init.configuration.as_deref().ok_or_else(|| sdk__::failure::Failure::new(sdk__::failure::ErrorCode::InvalidParams, "the module declares a configuration"))?;
        let (cfg__, rev__) = sdk__::provider::check_configuration_input::<t__::configuration::chat::Configuration>(raw__, &t__::configuration::ROOTS)?;
        init.configuration_revision = ::core::option::Option::Some(rev__);
        M::init(init, cfg__)
    }

    fn destroy(instance: M) { M::destroy(instance); }

    fn dispatch(instance: &M, bare: &str, params: &[u8]) -> ::core::result::Result<::std::vec::Vec<u8>, sdk__::failure::Failure> {
        match bare {
            "add_group_members" => {
                let req__ = sdk__::provider::decode_request::<t__::chat::AddGroupMembersRequest>(params, false)?;
                let resp__ = instance.add_group_members(req__)?;
                sdk__::provider::encode_checked_response::<t__::chat::AddGroupMembersResponse>(&resp__, false)
            }
            "create_conversation" => {
                let req__ = sdk__::provider::decode_request::<t__::chat::CreateConversationRequest>(params, false)?;
                let resp__ = instance.create_conversation(req__)?;
                sdk__::provider::encode_checked_response::<t__::chat::CreateConversationResponse>(&resp__, false)
            }
            "create_group_conversation" => {
                let req__ = sdk__::provider::decode_request::<t__::chat::CreateGroupConversationRequest>(params, false)?;
                let resp__ = instance.create_group_conversation(req__)?;
                sdk__::provider::encode_checked_response::<t__::chat::CreateGroupConversationResponse>(&resp__, false)
            }
            "delete_conversation" => {
                let req__ = sdk__::provider::decode_request::<t__::chat::DeleteConversationRequest>(params, false)?;
                let resp__ = instance.delete_conversation(req__)?;
                sdk__::provider::encode_checked_response::<t__::chat::DeleteConversationResponse>(&resp__, false)
            }
            "get_address" => {
                let req__ = sdk__::provider::decode_request::<t__::chat::GetAddressRequest>(params, false)?;
                let resp__ = instance.get_address(req__)?;
                sdk__::provider::encode_checked_response::<t__::chat::GetAddressResponse>(&resp__, false)
            }
            "get_debug_data" => {
                let req__ = sdk__::provider::decode_request::<t__::chat::GetDebugDataRequest>(params, false)?;
                let resp__ = instance.get_debug_data(req__)?;
                sdk__::provider::encode_checked_response::<t__::chat::GetDebugDataResponse>(&resp__, false)
            }
            "get_display_name" => {
                let req__ = sdk__::provider::decode_request::<t__::chat::GetDisplayNameRequest>(params, false)?;
                let resp__ = instance.get_display_name(req__)?;
                sdk__::provider::encode_checked_response::<t__::chat::GetDisplayNameResponse>(&resp__, false)
            }
            "get_log_path" => {
                let req__ = sdk__::provider::decode_request::<t__::chat::GetLogPathRequest>(params, false)?;
                let resp__ = instance.get_log_path(req__)?;
                sdk__::provider::encode_checked_response::<t__::chat::GetLogPathResponse>(&resp__, false)
            }
            "get_messages" => {
                let req__ = sdk__::provider::decode_request::<t__::chat::GetMessagesRequest>(params, false)?;
                let resp__ = instance.get_messages(req__)?;
                sdk__::provider::encode_checked_response::<t__::chat::GetMessagesResponse>(&resp__, false)
            }
            "health" => {
                let req__ = sdk__::provider::decode_request::<t__::chat::HealthRequest>(params, false)?;
                let resp__ = instance.health(req__)?;
                sdk__::provider::encode_checked_response::<t__::chat::HealthResponse>(&resp__, false)
            }
            "init" => {
                let req__ = sdk__::provider::decode_request::<t__::chat::InitRequest>(params, false)?;
                let resp__ = instance.init(req__)?;
                sdk__::provider::encode_checked_response::<t__::chat::InitResponse>(&resp__, false)
            }
            "list_conversations" => {
                let req__ = sdk__::provider::decode_request::<t__::chat::ListConversationsRequest>(params, false)?;
                let resp__ = instance.list_conversations(req__)?;
                sdk__::provider::encode_checked_response::<t__::chat::ListConversationsResponse>(&resp__, false)
            }
            "list_group_members" => {
                let req__ = sdk__::provider::decode_request::<t__::chat::ListGroupMembersRequest>(params, false)?;
                let resp__ = instance.list_group_members(req__)?;
                sdk__::provider::encode_checked_response::<t__::chat::ListGroupMembersResponse>(&resp__, false)
            }
            "send_message" => {
                let req__ = sdk__::provider::decode_request::<t__::chat::SendMessageRequest>(params, false)?;
                let resp__ = instance.send_message(req__)?;
                sdk__::provider::encode_checked_response::<t__::chat::SendMessageResponse>(&resp__, false)
            }
            "set_conversation_nickname" => {
                let req__ = sdk__::provider::decode_request::<t__::chat::SetConversationNicknameRequest>(params, false)?;
                let resp__ = instance.set_conversation_nickname(req__)?;
                sdk__::provider::encode_checked_response::<t__::chat::SetConversationNicknameResponse>(&resp__, false)
            }
            "set_display_name" => {
                let req__ = sdk__::provider::decode_request::<t__::chat::SetDisplayNameRequest>(params, false)?;
                let resp__ = instance.set_display_name(req__)?;
                sdk__::provider::encode_checked_response::<t__::chat::SetDisplayNameResponse>(&resp__, false)
            }
            "shutdown" => {
                let req__ = sdk__::provider::decode_request::<t__::chat::ShutdownRequest>(params, false)?;
                let resp__ = instance.shutdown(req__)?;
                sdk__::provider::encode_checked_response::<t__::chat::ShutdownResponse>(&resp__, false)
            }
            "status" => {
                let req__ = sdk__::provider::decode_request::<t__::chat::StatusRequest>(params, false)?;
                let resp__ = instance.status(req__)?;
                sdk__::provider::encode_checked_response::<t__::chat::StatusResponse>(&resp__, false)
            }
            _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {bare}"))),
        }
    }

    unsafe fn call(instance: &M, method: usize, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> sdk__::abi::LogosResult {
        match method {
            0 => {
                let out_3__: *mut t__::C::logos_chat_Add_group_members_response_t = unsafe { *params[3].cast::<*mut t__::C::logos_chat_Add_group_members_response_t>() };
                if out_3__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let val__: t__::C::logos_tstr_size_1_256_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_1_256_t>() }; entries__.entry("convo_id", unsafe { sdk__::arena::in_text(val__)? });
                    let lp__: *const t__::C::logos_tstr_size_1_256_t = unsafe { *params[1].cast::<*const t__::C::logos_tstr_size_1_256_t>() }; let lc__: usize = unsafe { *params[2].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let el__ = unsafe { *lp__.add(i__) }; xs__.push(unsafe { sdk__::arena::in_text(el__)? }); } entries__.entry("peer_addresses", xs__.finish());
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::AddGroupMembersRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.add_group_members(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::AddGroupMembersResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: t__::C::logos_chat_Add_group_members_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Add_group_members_response_t, &resp_val__, (&raw mut loc_3__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_3__ = loc_3__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            1 => {
                let out_1__: *mut t__::C::logos_chat_Create_conversation_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_chat_Create_conversation_response_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_tstr_size_1_256_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_1_256_t>() }; entries__.entry("peer_address", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::CreateConversationRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.create_conversation(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::CreateConversationResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_chat_Create_conversation_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Create_conversation_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            2 => {
                let out_2__: *mut t__::C::logos_chat_Create_group_conversation_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_chat_Create_group_conversation_response_t>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let val__: t__::C::logos_tstr_size_0_1024_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_0_1024_t>() }; entries__.entry("desc", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_tstr_size_0_256_t = unsafe { *params[1].cast::<t__::C::logos_tstr_size_0_256_t>() }; entries__.entry("name", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::CreateGroupConversationRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.create_group_conversation(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::CreateGroupConversationResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_chat_Create_group_conversation_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Create_group_conversation_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_2__ = loc_2__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            3 => {
                let out_1__: *mut t__::C::logos_chat_Delete_conversation_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_chat_Delete_conversation_response_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_tstr_size_1_256_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_1_256_t>() }; entries__.entry("convo_id", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::DeleteConversationRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.delete_conversation(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::DeleteConversationResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_chat_Delete_conversation_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Delete_conversation_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            4 => {
                let out_0__: *mut t__::C::logos_tstr_size_0_256_t = unsafe { *params[0].cast::<*mut t__::C::logos_tstr_size_0_256_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::GetAddressRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.get_address(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::GetAddressResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_tstr_size_0_256_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("address").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_0__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            5 => {
                let out_1__: *mut t__::C::logos_chat_Get_debug_data_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_chat_Get_debug_data_response_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_tstr_size_1_256_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_1_256_t>() }; entries__.entry("convo_id", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::GetDebugDataRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.get_debug_data(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::GetDebugDataResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_chat_Get_debug_data_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Get_debug_data_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            6 => {
                let out_1__: *mut t__::C::logos_tstr_size_0_256_t = unsafe { *params[1].cast::<*mut t__::C::logos_tstr_size_0_256_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_tstr_size_0_256_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_0_256_t>() }; entries__.entry("address", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::GetDisplayNameRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.get_display_name(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::GetDisplayNameResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_tstr_size_0_256_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("display_name").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_1__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            7 => {
                let out_0__: *mut t__::C::logos_tstr_size_0_4096_t = unsafe { *params[0].cast::<*mut t__::C::logos_tstr_size_0_4096_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::GetLogPathRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.get_log_path(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::GetLogPathResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_tstr_size_0_4096_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("log_path").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_0__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            8 => {
                let out_1__: *mut *mut t__::C::logos_chat_Message_t = unsafe { *params[1].cast::<*mut *mut t__::C::logos_chat_Message_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_2__: *mut usize = unsafe { *params[2].cast::<*mut usize>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_tstr_size_1_256_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_1_256_t>() }; entries__.entry("convo_id", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::GetMessagesRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.get_messages(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::GetMessagesResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: *mut t__::C::logos_chat_Message_t = unsafe { ::core::mem::zeroed() };
                let mut loc_2__: usize = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("messages").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_chat_Message_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Message_t, x__, buf__.add(i__).cast(), 2))? }; } loc_1__ = buf__; loc_2__ = xs__.len();
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; } unsafe { *out_2__ = loc_2__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            9 => {
                let out_0__: *mut bool = unsafe { *params[0].cast::<*mut bool>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::HealthRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.health(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::HealthResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: bool = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("healthy").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_0__ = sdk__::convert::out_bool(fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            10 => {
                let out_4__: *mut t__::C::logos_chat_Init_response_t = unsafe { *params[4].cast::<*mut t__::C::logos_chat_Init_response_t>() };
                if out_4__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: t__::C::logos_tstr_size_0_128_t = unsafe { *params[1].cast::<t__::C::logos_tstr_size_0_128_t>() }; entries__.entry("delivery_preset", unsafe { sdk__::arena::in_text(val__)? }); }
                    let pres__ = unsafe { *params[2].cast::<bool>() }; if pres__ { let val__: t__::C::logos_tstr_size_0_32_t = unsafe { *params[3].cast::<t__::C::logos_tstr_size_0_32_t>() }; entries__.entry("log_level", unsafe { sdk__::arena::in_text(val__)? }); }
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::InitRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.init(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::InitResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_4__: t__::C::logos_chat_Init_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Init_response_t, &resp_val__, (&raw mut loc_4__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_4__ = loc_4__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            11 => {
                let out_0__: *mut *mut t__::C::logos_chat_Conversation_t = unsafe { *params[0].cast::<*mut *mut t__::C::logos_chat_Conversation_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_1__: *mut usize = unsafe { *params[1].cast::<*mut usize>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::ListConversationsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.list_conversations(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::ListConversationsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: *mut t__::C::logos_chat_Conversation_t = unsafe { ::core::mem::zeroed() };
                let mut loc_1__: usize = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("conversations").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_chat_Conversation_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Conversation_t, x__, buf__.add(i__).cast(), 2))? }; } loc_0__ = buf__; loc_1__ = xs__.len();
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; } unsafe { *out_1__ = loc_1__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            12 => {
                let out_1__: *mut *mut t__::C::logos_chat_Group_member_t = unsafe { *params[1].cast::<*mut *mut t__::C::logos_chat_Group_member_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_2__: *mut usize = unsafe { *params[2].cast::<*mut usize>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_tstr_size_1_256_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_1_256_t>() }; entries__.entry("convo_id", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::ListGroupMembersRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.list_group_members(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::ListGroupMembersResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: *mut t__::C::logos_chat_Group_member_t = unsafe { ::core::mem::zeroed() };
                let mut loc_2__: usize = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("members").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_chat_Group_member_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Group_member_t, x__, buf__.add(i__).cast(), 2))? }; } loc_1__ = buf__; loc_2__ = xs__.len();
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; } unsafe { *out_2__ = loc_2__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            13 => {
                let out_2__: *mut t__::C::logos_chat_Send_message_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_chat_Send_message_response_t>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let val__: t__::C::logos_tstr_size_1_65536_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_1_65536_t>() }; entries__.entry("content", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_tstr_size_1_256_t = unsafe { *params[1].cast::<t__::C::logos_tstr_size_1_256_t>() }; entries__.entry("convo_id", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::SendMessageRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.send_message(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::SendMessageResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_chat_Send_message_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Send_message_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_2__ = loc_2__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            14 => {
                let out_2__: *mut t__::C::logos_chat_Set_conversation_nickname_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_chat_Set_conversation_nickname_response_t>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let val__: t__::C::logos_tstr_size_1_256_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_1_256_t>() }; entries__.entry("convo_id", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_tstr_size_0_256_t = unsafe { *params[1].cast::<t__::C::logos_tstr_size_0_256_t>() }; entries__.entry("nickname", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::SetConversationNicknameRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.set_conversation_nickname(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::SetConversationNicknameResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_chat_Set_conversation_nickname_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Set_conversation_nickname_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_2__ = loc_2__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            15 => {
                let out_1__: *mut t__::C::logos_chat_Set_display_name_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_chat_Set_display_name_response_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_tstr_size_0_256_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_0_256_t>() }; entries__.entry("display_name", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::SetDisplayNameRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.set_display_name(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::SetDisplayNameResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_chat_Set_display_name_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Set_display_name_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_1__ = loc_1__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            16 => {
                let out_0__: *mut t__::C::logos_chat_Shutdown_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_chat_Shutdown_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::ShutdownRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.shutdown(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::ShutdownResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_chat_Shutdown_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Shutdown_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            17 => {
                let out_0__: *mut bool = unsafe { *params[0].cast::<*mut bool>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_1__: *mut t__::C::logos_chat_Delivery_state_t = unsafe { *params[1].cast::<*mut t__::C::logos_chat_Delivery_state_t>() };
                if out_1__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_2__: *mut t__::C::logos_tstr_size_0_1024_t = unsafe { *params[2].cast::<*mut t__::C::logos_tstr_size_0_1024_t>() };
                if out_2__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let out_3__: *mut u64 = unsafe { *params[3].cast::<*mut u64>() };
                if out_3__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::StatusRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.status(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::StatusResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_1__: t__::C::logos_chat_Delivery_state_t = unsafe { ::core::mem::zeroed() };
                let mut loc_2__: t__::C::logos_tstr_size_0_1024_t = unsafe { ::core::mem::zeroed() };
                let mut loc_3__: u64 = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("delivery_adopted").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_0__ = sdk__::convert::out_bool(fv__)?;
                    }
                    { let fv__ = resp_val__.get("delivery_state").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Delivery_state_t, fv__, (&raw mut loc_1__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("detail").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_2__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    { let fv__ = resp_val__.get("total_conversations").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_3__ = sdk__::convert::out_u64(fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; } unsafe { *out_1__ = loc_1__; } unsafe { *out_2__ = loc_2__; } unsafe { *out_3__ = loc_3__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            _ => sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "unknown typed method index"),
        }
    }
}

/// Confined-mode runtime bridge for `logos_sdk::async_provider::ConfinedHooks<ConfinedRuntime<M>>`.
pub struct ConfinedRuntime<M>(::std::rc::Rc<M>);

#[rustfmt::skip]
impl<M: ConfinedProvider> sdk__::async_provider::ConfinedRuntime for ConfinedRuntime<M> {
    const HAS_EVENTS: bool = true;
    const CONFIG_ROOTS: ::core::option::Option<sdk__::provider::ConfigurationRoots> = ::core::option::Option::Some(t__::configuration::ROOTS);
    const CONFIG_LIVE: bool = false;

    fn init(mut init: sdk__::async_provider::ConfinedModuleInit) -> ::core::result::Result<Self, sdk__::failure::Failure> {
        let raw__ = init.configuration.as_deref().ok_or_else(|| sdk__::failure::Failure::new(sdk__::failure::ErrorCode::InvalidParams, "the module declares a configuration"))?;
        let (cfg__, rev__) = sdk__::provider::check_configuration_input::<t__::configuration::chat::Configuration>(raw__, &t__::configuration::ROOTS)?;
        init.configuration_revision = ::core::option::Option::Some(rev__);
        M::init(init, cfg__).map(|m__| ConfinedRuntime(::std::rc::Rc::new(m__)))
    }

    fn destroy(&self) { self.0.destroy(); }

    fn dispatch_async(self: ::std::rc::Rc<Self>, method: ::std::string::String, params: ::std::vec::Vec<u8>, inv: sdk__::async_provider::Invocation) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<(::std::vec::Vec<u8>, bool), sdk__::failure::Failure>> + 'static>> {
        ::std::boxed::Box::pin(async move {
            match method.as_str() {
                "add_group_members" => {
                    let req__ = sdk__::provider::decode_request::<t__::chat::AddGroupMembersRequest>(&params, false)?;
                    let resp__ = M::add_group_members(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::chat::AddGroupMembersResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "create_conversation" => {
                    let req__ = sdk__::provider::decode_request::<t__::chat::CreateConversationRequest>(&params, false)?;
                    let resp__ = M::create_conversation(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::chat::CreateConversationResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "create_group_conversation" => {
                    let req__ = sdk__::provider::decode_request::<t__::chat::CreateGroupConversationRequest>(&params, false)?;
                    let resp__ = M::create_group_conversation(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::chat::CreateGroupConversationResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "delete_conversation" => {
                    let req__ = sdk__::provider::decode_request::<t__::chat::DeleteConversationRequest>(&params, false)?;
                    let resp__ = M::delete_conversation(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::chat::DeleteConversationResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "get_address" => {
                    let req__ = sdk__::provider::decode_request::<t__::chat::GetAddressRequest>(&params, false)?;
                    let resp__ = M::get_address(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::chat::GetAddressResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "get_debug_data" => {
                    let req__ = sdk__::provider::decode_request::<t__::chat::GetDebugDataRequest>(&params, false)?;
                    let resp__ = M::get_debug_data(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::chat::GetDebugDataResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "get_display_name" => {
                    let req__ = sdk__::provider::decode_request::<t__::chat::GetDisplayNameRequest>(&params, false)?;
                    let resp__ = M::get_display_name(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::chat::GetDisplayNameResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "get_log_path" => {
                    let req__ = sdk__::provider::decode_request::<t__::chat::GetLogPathRequest>(&params, false)?;
                    let resp__ = M::get_log_path(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::chat::GetLogPathResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "get_messages" => {
                    let req__ = sdk__::provider::decode_request::<t__::chat::GetMessagesRequest>(&params, false)?;
                    let resp__ = M::get_messages(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::chat::GetMessagesResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "health" => {
                    let req__ = sdk__::provider::decode_request::<t__::chat::HealthRequest>(&params, false)?;
                    let resp__ = M::health(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::chat::HealthResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "init" => {
                    let req__ = sdk__::provider::decode_request::<t__::chat::InitRequest>(&params, false)?;
                    let resp__ = M::init(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::chat::InitResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "list_conversations" => {
                    let req__ = sdk__::provider::decode_request::<t__::chat::ListConversationsRequest>(&params, false)?;
                    let resp__ = M::list_conversations(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::chat::ListConversationsResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "list_group_members" => {
                    let req__ = sdk__::provider::decode_request::<t__::chat::ListGroupMembersRequest>(&params, false)?;
                    let resp__ = M::list_group_members(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::chat::ListGroupMembersResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "send_message" => {
                    let req__ = sdk__::provider::decode_request::<t__::chat::SendMessageRequest>(&params, false)?;
                    let resp__ = M::send_message(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::chat::SendMessageResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "set_conversation_nickname" => {
                    let req__ = sdk__::provider::decode_request::<t__::chat::SetConversationNicknameRequest>(&params, false)?;
                    let resp__ = M::set_conversation_nickname(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::chat::SetConversationNicknameResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "set_display_name" => {
                    let req__ = sdk__::provider::decode_request::<t__::chat::SetDisplayNameRequest>(&params, false)?;
                    let resp__ = M::set_display_name(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::chat::SetDisplayNameResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "shutdown" => {
                    let req__ = sdk__::provider::decode_request::<t__::chat::ShutdownRequest>(&params, false)?;
                    let resp__ = M::shutdown(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::chat::ShutdownResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "status" => {
                    let req__ = sdk__::provider::decode_request::<t__::chat::StatusRequest>(&params, false)?;
                    let resp__ = M::status(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::chat::StatusResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {method}"))),
            }
        })
    }

    unsafe fn call_typed(self: ::std::rc::Rc<Self>, method: usize, inv: sdk__::async_provider::Invocation, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = sdk__::abi::LogosResult> + 'static>> {
        match method {
            0 => {
                let out_3__: *mut t__::C::logos_chat_Add_group_members_response_t = unsafe { *params[3].cast::<*mut t__::C::logos_chat_Add_group_members_response_t>() };
                if out_3__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let val__: t__::C::logos_tstr_size_1_256_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_1_256_t>() }; entries__.entry("convo_id", unsafe { sdk__::arena::in_text(val__)? });
                    let lp__: *const t__::C::logos_tstr_size_1_256_t = unsafe { *params[1].cast::<*const t__::C::logos_tstr_size_1_256_t>() }; let lc__: usize = unsafe { *params[2].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = sdk__::convert::PartialArray::new(n__); for i__ in 0..n__ { let el__ = unsafe { *lp__.add(i__) }; xs__.push(unsafe { sdk__::arena::in_text(el__)? }); } entries__.entry("peer_addresses", xs__.finish());
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::AddGroupMembersRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_3_addr__ = out_3__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::add_group_members(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::AddGroupMembersResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_3__: t__::C::logos_chat_Add_group_members_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Add_group_members_response_t, &resp_val__, (&raw mut loc_3__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_3_addr__ as *mut t__::C::logos_chat_Add_group_members_response_t) = loc_3__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            1 => {
                let out_1__: *mut t__::C::logos_chat_Create_conversation_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_chat_Create_conversation_response_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_tstr_size_1_256_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_1_256_t>() }; entries__.entry("peer_address", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::CreateConversationRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::create_conversation(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::CreateConversationResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_chat_Create_conversation_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Create_conversation_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_chat_Create_conversation_response_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            2 => {
                let out_2__: *mut t__::C::logos_chat_Create_group_conversation_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_chat_Create_group_conversation_response_t>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let val__: t__::C::logos_tstr_size_0_1024_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_0_1024_t>() }; entries__.entry("desc", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_tstr_size_0_256_t = unsafe { *params[1].cast::<t__::C::logos_tstr_size_0_256_t>() }; entries__.entry("name", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::CreateGroupConversationRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_2_addr__ = out_2__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::create_group_conversation(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::CreateGroupConversationResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_chat_Create_group_conversation_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Create_group_conversation_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_2_addr__ as *mut t__::C::logos_chat_Create_group_conversation_response_t) = loc_2__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            3 => {
                let out_1__: *mut t__::C::logos_chat_Delete_conversation_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_chat_Delete_conversation_response_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_tstr_size_1_256_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_1_256_t>() }; entries__.entry("convo_id", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::DeleteConversationRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::delete_conversation(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::DeleteConversationResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_chat_Delete_conversation_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Delete_conversation_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_chat_Delete_conversation_response_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            4 => {
                let out_0__: *mut t__::C::logos_tstr_size_0_256_t = unsafe { *params[0].cast::<*mut t__::C::logos_tstr_size_0_256_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::GetAddressRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::get_address(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::GetAddressResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_tstr_size_0_256_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("address").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_0__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_tstr_size_0_256_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            5 => {
                let out_1__: *mut t__::C::logos_chat_Get_debug_data_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_chat_Get_debug_data_response_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_tstr_size_1_256_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_1_256_t>() }; entries__.entry("convo_id", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::GetDebugDataRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::get_debug_data(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::GetDebugDataResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_chat_Get_debug_data_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Get_debug_data_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_chat_Get_debug_data_response_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            6 => {
                let out_1__: *mut t__::C::logos_tstr_size_0_256_t = unsafe { *params[1].cast::<*mut t__::C::logos_tstr_size_0_256_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_tstr_size_0_256_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_0_256_t>() }; entries__.entry("address", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::GetDisplayNameRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::get_display_name(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::GetDisplayNameResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_tstr_size_0_256_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("display_name").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_1__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_tstr_size_0_256_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            7 => {
                let out_0__: *mut t__::C::logos_tstr_size_0_4096_t = unsafe { *params[0].cast::<*mut t__::C::logos_tstr_size_0_4096_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::GetLogPathRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::get_log_path(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::GetLogPathResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_tstr_size_0_4096_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("log_path").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_0__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_tstr_size_0_4096_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            8 => {
                let out_1__: *mut *mut t__::C::logos_chat_Message_t = unsafe { *params[1].cast::<*mut *mut t__::C::logos_chat_Message_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_2__: *mut usize = unsafe { *params[2].cast::<*mut usize>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_tstr_size_1_256_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_1_256_t>() }; entries__.entry("convo_id", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::GetMessagesRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let out_2_addr__ = out_2__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::get_messages(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::GetMessagesResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: *mut t__::C::logos_chat_Message_t = unsafe { ::core::mem::zeroed() };
                let mut loc_2__: usize = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("messages").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_chat_Message_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Message_t, x__, buf__.add(i__).cast(), 2))? }; } loc_1__ = buf__; loc_2__ = xs__.len();
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut *mut t__::C::logos_chat_Message_t) = loc_1__; } unsafe { *(out_2_addr__ as *mut usize) = loc_2__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            9 => {
                let out_0__: *mut bool = unsafe { *params[0].cast::<*mut bool>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::HealthRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::health(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::HealthResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: bool = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("healthy").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_0__ = sdk__::convert::out_bool(fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut bool) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            10 => {
                let out_4__: *mut t__::C::logos_chat_Init_response_t = unsafe { *params[4].cast::<*mut t__::C::logos_chat_Init_response_t>() };
                if out_4__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: t__::C::logos_tstr_size_0_128_t = unsafe { *params[1].cast::<t__::C::logos_tstr_size_0_128_t>() }; entries__.entry("delivery_preset", unsafe { sdk__::arena::in_text(val__)? }); }
                    let pres__ = unsafe { *params[2].cast::<bool>() }; if pres__ { let val__: t__::C::logos_tstr_size_0_32_t = unsafe { *params[3].cast::<t__::C::logos_tstr_size_0_32_t>() }; entries__.entry("log_level", unsafe { sdk__::arena::in_text(val__)? }); }
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::InitRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_4_addr__ = out_4__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::init(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::InitResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_4__: t__::C::logos_chat_Init_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Init_response_t, &resp_val__, (&raw mut loc_4__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_4_addr__ as *mut t__::C::logos_chat_Init_response_t) = loc_4__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            11 => {
                let out_0__: *mut *mut t__::C::logos_chat_Conversation_t = unsafe { *params[0].cast::<*mut *mut t__::C::logos_chat_Conversation_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_1__: *mut usize = unsafe { *params[1].cast::<*mut usize>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::ListConversationsRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::list_conversations(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::ListConversationsResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: *mut t__::C::logos_chat_Conversation_t = unsafe { ::core::mem::zeroed() };
                let mut loc_1__: usize = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("conversations").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_chat_Conversation_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Conversation_t, x__, buf__.add(i__).cast(), 2))? }; } loc_0__ = buf__; loc_1__ = xs__.len();
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut *mut t__::C::logos_chat_Conversation_t) = loc_0__; } unsafe { *(out_1_addr__ as *mut usize) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            12 => {
                let out_1__: *mut *mut t__::C::logos_chat_Group_member_t = unsafe { *params[1].cast::<*mut *mut t__::C::logos_chat_Group_member_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_2__: *mut usize = unsafe { *params[2].cast::<*mut usize>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_tstr_size_1_256_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_1_256_t>() }; entries__.entry("convo_id", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::ListGroupMembersRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let out_2_addr__ = out_2__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::list_group_members(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::ListGroupMembersResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: *mut t__::C::logos_chat_Group_member_t = unsafe { ::core::mem::zeroed() };
                let mut loc_2__: usize = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("members").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_chat_Group_member_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Group_member_t, x__, buf__.add(i__).cast(), 2))? }; } loc_1__ = buf__; loc_2__ = xs__.len();
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut *mut t__::C::logos_chat_Group_member_t) = loc_1__; } unsafe { *(out_2_addr__ as *mut usize) = loc_2__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            13 => {
                let out_2__: *mut t__::C::logos_chat_Send_message_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_chat_Send_message_response_t>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let val__: t__::C::logos_tstr_size_1_65536_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_1_65536_t>() }; entries__.entry("content", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_tstr_size_1_256_t = unsafe { *params[1].cast::<t__::C::logos_tstr_size_1_256_t>() }; entries__.entry("convo_id", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::SendMessageRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_2_addr__ = out_2__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::send_message(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::SendMessageResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_chat_Send_message_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Send_message_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_2_addr__ as *mut t__::C::logos_chat_Send_message_response_t) = loc_2__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            14 => {
                let out_2__: *mut t__::C::logos_chat_Set_conversation_nickname_response_t = unsafe { *params[2].cast::<*mut t__::C::logos_chat_Set_conversation_nickname_response_t>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(2);
                    let val__: t__::C::logos_tstr_size_1_256_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_1_256_t>() }; entries__.entry("convo_id", unsafe { sdk__::arena::in_text(val__)? });
                    let val__: t__::C::logos_tstr_size_0_256_t = unsafe { *params[1].cast::<t__::C::logos_tstr_size_0_256_t>() }; entries__.entry("nickname", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::SetConversationNicknameRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_2_addr__ = out_2__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::set_conversation_nickname(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::SetConversationNicknameResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_2__: t__::C::logos_chat_Set_conversation_nickname_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Set_conversation_nickname_response_t, &resp_val__, (&raw mut loc_2__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_2_addr__ as *mut t__::C::logos_chat_Set_conversation_nickname_response_t) = loc_2__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            15 => {
                let out_1__: *mut t__::C::logos_chat_Set_display_name_response_t = unsafe { *params[1].cast::<*mut t__::C::logos_chat_Set_display_name_response_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = sdk__::convert::PartialMap::new(1);
                    let val__: t__::C::logos_tstr_size_0_256_t = unsafe { *params[0].cast::<t__::C::logos_tstr_size_0_256_t>() }; entries__.entry("display_name", unsafe { sdk__::arena::in_text(val__)? });
                    ::core::result::Result::Ok(entries__.finish())
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::SetDisplayNameRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_1_addr__ = out_1__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::set_display_name(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::SetDisplayNameResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_1__: t__::C::logos_chat_Set_display_name_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Set_display_name_response_t, &resp_val__, (&raw mut loc_1__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_1_addr__ as *mut t__::C::logos_chat_Set_display_name_response_t) = loc_1__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            16 => {
                let out_0__: *mut t__::C::logos_chat_Shutdown_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_chat_Shutdown_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::ShutdownRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::shutdown(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::ShutdownResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_chat_Shutdown_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Shutdown_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_chat_Shutdown_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            17 => {
                let out_0__: *mut bool = unsafe { *params[0].cast::<*mut bool>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_1__: *mut t__::C::logos_chat_Delivery_state_t = unsafe { *params[1].cast::<*mut t__::C::logos_chat_Delivery_state_t>() };
                if out_1__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_2__: *mut t__::C::logos_tstr_size_0_1024_t = unsafe { *params[2].cast::<*mut t__::C::logos_tstr_size_0_1024_t>() };
                if out_2__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let out_3__: *mut u64 = unsafe { *params[3].cast::<*mut u64>() };
                if out_3__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::chat::StatusRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let out_1_addr__ = out_1__ as usize;
                let out_2_addr__ = out_2__ as usize;
                let out_3_addr__ = out_3__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                let live__ = inv.clone();
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::status(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::chat::StatusResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: bool = unsafe { ::core::mem::zeroed() };
                let mut loc_1__: t__::C::logos_chat_Delivery_state_t = unsafe { ::core::mem::zeroed() };
                let mut loc_2__: t__::C::logos_tstr_size_0_1024_t = unsafe { ::core::mem::zeroed() };
                let mut loc_3__: u64 = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    { let fv__ = resp_val__.get("delivery_adopted").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_0__ = sdk__::convert::out_bool(fv__)?;
                    }
                    { let fv__ = resp_val__.get("delivery_state").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_chat_Delivery_state_t, fv__, (&raw mut loc_1__).cast(), 1))? };
                    }
                    { let fv__ = resp_val__.get("detail").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_2__ = sdk__::convert::out_text(a__, fv__)?;
                    }
                    { let fv__ = resp_val__.get("total_conversations").ok_or_else(|| ::std::string::String::from("missing response field"))?;
                        loc_3__ = sdk__::convert::out_u64(fv__)?;
                    }
                    ::core::result::Result::Ok(())
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                if let ::core::result::Result::Err(f__) = live__.check_instance() { return sdk__::diag::failure_result(&f__); }
                unsafe { *(out_0_addr__ as *mut bool) = loc_0__; } unsafe { *(out_1_addr__ as *mut t__::C::logos_chat_Delivery_state_t) = loc_1__; } unsafe { *(out_2_addr__ as *mut t__::C::logos_tstr_size_0_1024_t) = loc_2__; } unsafe { *(out_3_addr__ as *mut u64) = loc_3__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            _ => ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "unknown typed method index") }),
        }
    }
}
