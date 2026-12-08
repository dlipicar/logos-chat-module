// chat_module_types.rs: the Rust types, codec and schema of the chat_module description,
// rendered by logos-sdk-gen from description format version 1. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

/// The pins the description was described under.
#[rustfmt::skip]
pub static CONTEXT: ::logos_sdk::schema::Context = ::logos_sdk::schema::Context { spec_revision: "6cac8335af8cea0e5d4e2f9ccb2e584c5b27a7c2", commitment_model: "logos.commitment-model.2026-10", hash_profile: "logos.hash-profile.2026-08.choice-index", hash_suite: "logos.hash-suite.blake3-256", common_root: [0xfc, 0x3a, 0x35, 0x58, 0x91, 0x2d, 0x47, 0x4c, 0xdb, 0x37, 0xfb, 0xc4, 0xfe, 0xdd, 0x5b, 0x11, 0xdd, 0x78, 0x5d, 0x69, 0xe9, 0xc0, 0x33, 0xc7, 0xf9, 0xdc, 0x07, 0x7a, 0xc4, 0x90, 0x40, 0xca], c_mapping_revision: 4 };

/// The module chat_module's exported symbols, by kind, in order (INTERFACE §2.4, §2.6).
#[rustfmt::skip]
pub const EXPORTS: &[(&str, &str)] = &[("name", "logos_chat_module_MODULE_name"), ("init", "logos_chat_module_MODULE_init"), ("destroy", "logos_chat_module_MODULE_destroy"), ("call_surface", "logos_chat_module_MODULE_call_surface"), ("free", "logos_chat_module_MODULE_free"), ("dispatch", "logos_chat_module_MODULE_dispatch"), ("call", "logos_chat_module_CALL_chat_Add_group_members"), ("call", "logos_chat_module_CALL_chat_Create_conversation"), ("call", "logos_chat_module_CALL_chat_Create_group_conversation"), ("call", "logos_chat_module_CALL_chat_Delete_conversation"), ("call", "logos_chat_module_CALL_chat_Get_address"), ("call", "logos_chat_module_CALL_chat_Get_debug_data"), ("call", "logos_chat_module_CALL_chat_Get_display_name"), ("call", "logos_chat_module_CALL_chat_Get_log_path"), ("call", "logos_chat_module_CALL_chat_Get_messages"), ("call", "logos_chat_module_CALL_chat_Health"), ("call", "logos_chat_module_CALL_chat_Init"), ("call", "logos_chat_module_CALL_chat_List_conversations"), ("call", "logos_chat_module_CALL_chat_List_group_members"), ("call", "logos_chat_module_CALL_chat_Send_message"), ("call", "logos_chat_module_CALL_chat_Set_conversation_nickname"), ("call", "logos_chat_module_CALL_chat_Set_display_name"), ("call", "logos_chat_module_CALL_chat_Shutdown"), ("call", "logos_chat_module_CALL_chat_Status")];

#[rustfmt::skip]
pub mod chat {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddGroupMembersRequest {
    pub convo_id: sdk__::typed::BoundedText<1, 256>,
    pub peer_addresses: ::std::vec::Vec<sdk__::typed::BoundedText<1, 256>>,
}
impl sdk__::typed::Encode for AddGroupMembersRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "convo_id"); sdk__::cbor::write_text(s__, (&self.convo_id).as_str()); sdk__::cbor::write_text(s__, "peer_addresses"); { let l1__ = &self.peer_addresses; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::cbor::write_text(s__, (x1__).as_str()); } }  } }
impl sdk__::typed::FromValid for AddGroupMembersRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { convo_id: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("convo_id")?).as_str()?).ok()?, peer_addresses: { let xs1__ = (v__.get("peer_addresses")?).as_array()?; let mut o1__: ::std::vec::Vec<sdk__::typed::BoundedText<1, 256>> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<sdk__::typed::BoundedText<1, 256>>::new((x1__).as_str()?).ok()?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for AddGroupMembersRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.convo_id); { let l1__ = &mut self.peer_addresses; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for AddGroupMembersRequest { fn schema() -> &'static sdk__::schema::Node { &S__AddGroupMembersRequest } }
pub static S__AddGroupMembersRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__4);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AddGroupMembersResponse {
    Map(AddGroupMembersResponse_Map),
    MapFailure(AddGroupMembersResponse_MapFailure),
}
impl sdk__::typed::Encode for AddGroupMembersResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Map(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for AddGroupMembersResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__AddGroupMembersResponse, v__)? { 0 => ::core::option::Option::Some(Self::Map(<AddGroupMembersResponse_Map as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<AddGroupMembersResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for AddGroupMembersResponse { fn wipe(&mut self) { match self { Self::Map(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for AddGroupMembersResponse { fn schema() -> &'static sdk__::schema::Node { &S__AddGroupMembersResponse } }
pub static S__AddGroupMembersResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__5, &P__9);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddGroupMembersResponse_Map {
}
impl sdk__::typed::Encode for AddGroupMembersResponse_Map { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for AddGroupMembersResponse_Map { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for AddGroupMembersResponse_Map { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for AddGroupMembersResponse_Map { fn schema() -> &'static sdk__::schema::Node { &S__AddGroupMembersResponse_Map } }
static S__AddGroupMembersResponse_Map: sdk__::schema::Node = sdk__::schema::Node::Map(&F__10);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddGroupMembersResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for AddGroupMembersResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for AddGroupMembersResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for AddGroupMembersResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for AddGroupMembersResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__AddGroupMembersResponse_MapFailure } }
static S__AddGroupMembersResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__11);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conversation {
    pub convo_id: sdk__::typed::BoundedText<1, 256>,
    pub description: ::core::option::Option<sdk__::typed::BoundedText<0, 1024>>,
    pub history_only: bool,
    pub kind: sdk__::typed::BoundedText<1, 32>,
    pub last_activity_ms: u64,
    pub name: ::core::option::Option<sdk__::typed::BoundedText<0, 256>>,
    pub nickname: ::core::option::Option<sdk__::typed::BoundedText<0, 256>>,
    pub peer: ::core::option::Option<sdk__::typed::BoundedText<1, 256>>,
    pub preview: ::core::option::Option<sdk__::typed::BoundedText<0, 640>>,
    pub protocol: ::core::option::Option<sdk__::typed::BoundedText<1, 64>>,
    pub total_messages: u64,
}
impl sdk__::typed::Encode for Conversation { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize + usize::from(self.description.is_some()) + usize::from(self.name.is_some()) + usize::from(self.nickname.is_some()) + usize::from(self.peer.is_some()) + usize::from(self.preview.is_some()) + usize::from(self.protocol.is_some())); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, (&self.kind).as_str()); if let ::core::option::Option::Some(x1__) = &self.name { sdk__::cbor::write_text(s__, "name"); sdk__::cbor::write_text(s__, (x1__).as_str()); } if let ::core::option::Option::Some(x1__) = &self.peer { sdk__::cbor::write_text(s__, "peer"); sdk__::cbor::write_text(s__, (x1__).as_str()); } if let ::core::option::Option::Some(x1__) = &self.preview { sdk__::cbor::write_text(s__, "preview"); sdk__::cbor::write_text(s__, (x1__).as_str()); } sdk__::cbor::write_text(s__, "convo_id"); sdk__::cbor::write_text(s__, (&self.convo_id).as_str()); if let ::core::option::Option::Some(x1__) = &self.nickname { sdk__::cbor::write_text(s__, "nickname"); sdk__::cbor::write_text(s__, (x1__).as_str()); } if let ::core::option::Option::Some(x1__) = &self.protocol { sdk__::cbor::write_text(s__, "protocol"); sdk__::cbor::write_text(s__, (x1__).as_str()); } if let ::core::option::Option::Some(x1__) = &self.description { sdk__::cbor::write_text(s__, "description"); sdk__::cbor::write_text(s__, (x1__).as_str()); } sdk__::cbor::write_text(s__, "history_only"); sdk__::cbor::write_bool(s__, *(&self.history_only)); sdk__::cbor::write_text(s__, "total_messages"); sdk__::cbor::write_uint(s__, *(&self.total_messages)); sdk__::cbor::write_text(s__, "last_activity_ms"); sdk__::cbor::write_uint(s__, *(&self.last_activity_ms));  } }
impl sdk__::typed::FromValid for Conversation { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { convo_id: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("convo_id")?).as_str()?).ok()?, description: match v__.get("description") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<0, 1024>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, history_only: (v__.get("history_only")?).as_bool()?, kind: <sdk__::typed::BoundedText<1, 32>>::new((v__.get("kind")?).as_str()?).ok()?, last_activity_ms: (v__.get("last_activity_ms")?).as_u64()?, name: match v__.get("name") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<0, 256>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, nickname: match v__.get("nickname") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<0, 256>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, peer: match v__.get("peer") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<1, 256>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, preview: match v__.get("preview") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<0, 640>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, protocol: match v__.get("protocol") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<1, 64>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, total_messages: (v__.get("total_messages")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for Conversation { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.convo_id); if let ::core::option::Option::Some(x1__) = &mut self.description { sdk__::wipe::Wipe::wipe(x1__); } self.description = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.history_only); sdk__::wipe::Wipe::wipe(&mut self.kind); sdk__::wipe::Wipe::wipe(&mut self.last_activity_ms); if let ::core::option::Option::Some(x1__) = &mut self.name { sdk__::wipe::Wipe::wipe(x1__); } self.name = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.nickname { sdk__::wipe::Wipe::wipe(x1__); } self.nickname = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.peer { sdk__::wipe::Wipe::wipe(x1__); } self.peer = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.preview { sdk__::wipe::Wipe::wipe(x1__); } self.preview = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.protocol { sdk__::wipe::Wipe::wipe(x1__); } self.protocol = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.total_messages); } }
impl sdk__::typed::Typed for Conversation { fn schema() -> &'static sdk__::schema::Node { &S__Conversation } }
pub static S__Conversation: sdk__::schema::Node = sdk__::schema::Node::Map(&F__20);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConversationCreatedEvent {
    pub convo_id: sdk__::typed::BoundedText<1, 256>,
    pub desc: sdk__::typed::BoundedText<0, 1024>,
    pub is_outgoing: bool,
    pub kind: sdk__::typed::BoundedText<1, 32>,
    pub name: sdk__::typed::BoundedText<0, 256>,
    pub peer_label: sdk__::typed::BoundedText<0, 256>,
}
impl sdk__::typed::Encode for ConversationCreatedEvent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 6usize); sdk__::cbor::write_text(s__, "desc"); sdk__::cbor::write_text(s__, (&self.desc).as_str()); sdk__::cbor::write_text(s__, "kind"); sdk__::cbor::write_text(s__, (&self.kind).as_str()); sdk__::cbor::write_text(s__, "name"); sdk__::cbor::write_text(s__, (&self.name).as_str()); sdk__::cbor::write_text(s__, "convo_id"); sdk__::cbor::write_text(s__, (&self.convo_id).as_str()); sdk__::cbor::write_text(s__, "peer_label"); sdk__::cbor::write_text(s__, (&self.peer_label).as_str()); sdk__::cbor::write_text(s__, "is_outgoing"); sdk__::cbor::write_bool(s__, *(&self.is_outgoing));  } }
impl sdk__::typed::FromValid for ConversationCreatedEvent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { convo_id: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("convo_id")?).as_str()?).ok()?, desc: <sdk__::typed::BoundedText<0, 1024>>::new((v__.get("desc")?).as_str()?).ok()?, is_outgoing: (v__.get("is_outgoing")?).as_bool()?, kind: <sdk__::typed::BoundedText<1, 32>>::new((v__.get("kind")?).as_str()?).ok()?, name: <sdk__::typed::BoundedText<0, 256>>::new((v__.get("name")?).as_str()?).ok()?, peer_label: <sdk__::typed::BoundedText<0, 256>>::new((v__.get("peer_label")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for ConversationCreatedEvent { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.convo_id); sdk__::wipe::Wipe::wipe(&mut self.desc); sdk__::wipe::Wipe::wipe(&mut self.is_outgoing); sdk__::wipe::Wipe::wipe(&mut self.kind); sdk__::wipe::Wipe::wipe(&mut self.name); sdk__::wipe::Wipe::wipe(&mut self.peer_label); } }
impl sdk__::typed::Typed for ConversationCreatedEvent { fn schema() -> &'static sdk__::schema::Node { &S__ConversationCreatedEvent } }
impl sdk__::provider::Event for ConversationCreatedEvent { const EVENT_ID: &'static ::core::ffi::CStr = c"chat.conversation_created_event"; }
pub static S__ConversationCreatedEvent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__26);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConversationDeletedEvent {
    pub convo_id: sdk__::typed::BoundedText<1, 256>,
}
impl sdk__::typed::Encode for ConversationDeletedEvent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "convo_id"); sdk__::cbor::write_text(s__, (&self.convo_id).as_str());  } }
impl sdk__::typed::FromValid for ConversationDeletedEvent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { convo_id: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("convo_id")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for ConversationDeletedEvent { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.convo_id); } }
impl sdk__::typed::Typed for ConversationDeletedEvent { fn schema() -> &'static sdk__::schema::Node { &S__ConversationDeletedEvent } }
impl sdk__::provider::Event for ConversationDeletedEvent { const EVENT_ID: &'static ::core::ffi::CStr = c"chat.conversation_deleted_event"; }
pub static S__ConversationDeletedEvent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__28);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConversationUpdatedEvent {
    pub convo_id: sdk__::typed::BoundedText<1, 256>,
}
impl sdk__::typed::Encode for ConversationUpdatedEvent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "convo_id"); sdk__::cbor::write_text(s__, (&self.convo_id).as_str());  } }
impl sdk__::typed::FromValid for ConversationUpdatedEvent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { convo_id: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("convo_id")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for ConversationUpdatedEvent { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.convo_id); } }
impl sdk__::typed::Typed for ConversationUpdatedEvent { fn schema() -> &'static sdk__::schema::Node { &S__ConversationUpdatedEvent } }
impl sdk__::provider::Event for ConversationUpdatedEvent { const EVENT_ID: &'static ::core::ffi::CStr = c"chat.conversation_updated_event"; }
pub static S__ConversationUpdatedEvent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__30);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateConversationRequest {
    pub peer_address: sdk__::typed::BoundedText<1, 256>,
}
impl sdk__::typed::Encode for CreateConversationRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "peer_address"); sdk__::cbor::write_text(s__, (&self.peer_address).as_str());  } }
impl sdk__::typed::FromValid for CreateConversationRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { peer_address: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("peer_address")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for CreateConversationRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.peer_address); } }
impl sdk__::typed::Typed for CreateConversationRequest { fn schema() -> &'static sdk__::schema::Node { &S__CreateConversationRequest } }
pub static S__CreateConversationRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__32);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CreateConversationResponse {
    MapFailure(CreateConversationResponse_MapFailure),
    MapConvoId(CreateConversationResponse_MapConvoId),
}
impl sdk__::typed::Encode for CreateConversationResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapConvoId(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for CreateConversationResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__CreateConversationResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapFailure(<CreateConversationResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapConvoId(<CreateConversationResponse_MapConvoId as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for CreateConversationResponse { fn wipe(&mut self) { match self { Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapConvoId(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for CreateConversationResponse { fn schema() -> &'static sdk__::schema::Node { &S__CreateConversationResponse } }
pub static S__CreateConversationResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__33, &P__37);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateConversationResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for CreateConversationResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for CreateConversationResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for CreateConversationResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for CreateConversationResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__CreateConversationResponse_MapFailure } }
static S__CreateConversationResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__38);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateConversationResponse_MapConvoId {
    pub convo_id: sdk__::typed::BoundedText<1, 256>,
}
impl sdk__::typed::Encode for CreateConversationResponse_MapConvoId { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "convo_id"); sdk__::cbor::write_text(s__, (&self.convo_id).as_str());  } }
impl sdk__::typed::FromValid for CreateConversationResponse_MapConvoId { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { convo_id: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("convo_id")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for CreateConversationResponse_MapConvoId { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.convo_id); } }
impl sdk__::typed::Typed for CreateConversationResponse_MapConvoId { fn schema() -> &'static sdk__::schema::Node { &S__CreateConversationResponse_MapConvoId } }
static S__CreateConversationResponse_MapConvoId: sdk__::schema::Node = sdk__::schema::Node::Map(&F__40);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateGroupConversationRequest {
    pub desc: sdk__::typed::BoundedText<0, 1024>,
    pub name: sdk__::typed::BoundedText<0, 256>,
}
impl sdk__::typed::Encode for CreateGroupConversationRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "desc"); sdk__::cbor::write_text(s__, (&self.desc).as_str()); sdk__::cbor::write_text(s__, "name"); sdk__::cbor::write_text(s__, (&self.name).as_str());  } }
impl sdk__::typed::FromValid for CreateGroupConversationRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { desc: <sdk__::typed::BoundedText<0, 1024>>::new((v__.get("desc")?).as_str()?).ok()?, name: <sdk__::typed::BoundedText<0, 256>>::new((v__.get("name")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for CreateGroupConversationRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.desc); sdk__::wipe::Wipe::wipe(&mut self.name); } }
impl sdk__::typed::Typed for CreateGroupConversationRequest { fn schema() -> &'static sdk__::schema::Node { &S__CreateGroupConversationRequest } }
pub static S__CreateGroupConversationRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__43);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CreateGroupConversationResponse {
    MapFailure(CreateGroupConversationResponse_MapFailure),
    MapConvoId(CreateGroupConversationResponse_MapConvoId),
}
impl sdk__::typed::Encode for CreateGroupConversationResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapConvoId(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for CreateGroupConversationResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__CreateGroupConversationResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapFailure(<CreateGroupConversationResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapConvoId(<CreateGroupConversationResponse_MapConvoId as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for CreateGroupConversationResponse { fn wipe(&mut self) { match self { Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapConvoId(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for CreateGroupConversationResponse { fn schema() -> &'static sdk__::schema::Node { &S__CreateGroupConversationResponse } }
pub static S__CreateGroupConversationResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__44, &P__48);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateGroupConversationResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for CreateGroupConversationResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for CreateGroupConversationResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for CreateGroupConversationResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for CreateGroupConversationResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__CreateGroupConversationResponse_MapFailure } }
static S__CreateGroupConversationResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__49);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CreateGroupConversationResponse_MapConvoId {
    pub convo_id: sdk__::typed::BoundedText<1, 256>,
}
impl sdk__::typed::Encode for CreateGroupConversationResponse_MapConvoId { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "convo_id"); sdk__::cbor::write_text(s__, (&self.convo_id).as_str());  } }
impl sdk__::typed::FromValid for CreateGroupConversationResponse_MapConvoId { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { convo_id: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("convo_id")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for CreateGroupConversationResponse_MapConvoId { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.convo_id); } }
impl sdk__::typed::Typed for CreateGroupConversationResponse_MapConvoId { fn schema() -> &'static sdk__::schema::Node { &S__CreateGroupConversationResponse_MapConvoId } }
static S__CreateGroupConversationResponse_MapConvoId: sdk__::schema::Node = sdk__::schema::Node::Map(&F__51);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeleteConversationRequest {
    pub convo_id: sdk__::typed::BoundedText<1, 256>,
}
impl sdk__::typed::Encode for DeleteConversationRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "convo_id"); sdk__::cbor::write_text(s__, (&self.convo_id).as_str());  } }
impl sdk__::typed::FromValid for DeleteConversationRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { convo_id: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("convo_id")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for DeleteConversationRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.convo_id); } }
impl sdk__::typed::Typed for DeleteConversationRequest { fn schema() -> &'static sdk__::schema::Node { &S__DeleteConversationRequest } }
pub static S__DeleteConversationRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__53);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeleteConversationResponse {
    Map(DeleteConversationResponse_Map),
    MapFailure(DeleteConversationResponse_MapFailure),
}
impl sdk__::typed::Encode for DeleteConversationResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Map(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for DeleteConversationResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__DeleteConversationResponse, v__)? { 0 => ::core::option::Option::Some(Self::Map(<DeleteConversationResponse_Map as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<DeleteConversationResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for DeleteConversationResponse { fn wipe(&mut self) { match self { Self::Map(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for DeleteConversationResponse { fn schema() -> &'static sdk__::schema::Node { &S__DeleteConversationResponse } }
pub static S__DeleteConversationResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__54, &P__58);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeleteConversationResponse_Map {
}
impl sdk__::typed::Encode for DeleteConversationResponse_Map { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for DeleteConversationResponse_Map { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for DeleteConversationResponse_Map { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for DeleteConversationResponse_Map { fn schema() -> &'static sdk__::schema::Node { &S__DeleteConversationResponse_Map } }
static S__DeleteConversationResponse_Map: sdk__::schema::Node = sdk__::schema::Node::Map(&F__59);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeleteConversationResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for DeleteConversationResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for DeleteConversationResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for DeleteConversationResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for DeleteConversationResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__DeleteConversationResponse_MapFailure } }
static S__DeleteConversationResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__60);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeliveryState {
    Error,
    Online,
    Offline,
    Stopped,
    Initialising,
}
impl sdk__::typed::Encode for DeliveryState { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Error => { sdk__::cbor::write_text(s__, "error"); } Self::Online => { sdk__::cbor::write_text(s__, "online"); } Self::Offline => { sdk__::cbor::write_text(s__, "offline"); } Self::Stopped => { sdk__::cbor::write_text(s__, "stopped"); } Self::Initialising => { sdk__::cbor::write_text(s__, "initialising"); } } } }
impl sdk__::typed::FromValid for DeliveryState { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__DeliveryState, v__)? { 0 => ::core::option::Option::Some(Self::Error), 1 => ::core::option::Option::Some(Self::Online), 2 => ::core::option::Option::Some(Self::Offline), 3 => ::core::option::Option::Some(Self::Stopped), 4 => ::core::option::Option::Some(Self::Initialising), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for DeliveryState { fn wipe(&mut self) { match self { Self::Error => {} Self::Online => {} Self::Offline => {} Self::Stopped => {} Self::Initialising => {} }} }
impl sdk__::typed::Typed for DeliveryState { fn schema() -> &'static sdk__::schema::Node { &S__DeliveryState } }
pub static S__DeliveryState: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__66, &P__73);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeliveryStateChangedEvent {
    pub delivery_adopted: bool,
    pub delivery_state: DeliveryState,
    pub detail: sdk__::typed::BoundedText<0, 1024>,
}
impl sdk__::typed::Encode for DeliveryStateChangedEvent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 3usize); sdk__::cbor::write_text(s__, "detail"); sdk__::cbor::write_text(s__, (&self.detail).as_str()); sdk__::cbor::write_text(s__, "delivery_state"); sdk__::typed::Encode::encode(&self.delivery_state, s__); sdk__::cbor::write_text(s__, "delivery_adopted"); sdk__::cbor::write_bool(s__, *(&self.delivery_adopted));  } }
impl sdk__::typed::FromValid for DeliveryStateChangedEvent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { delivery_adopted: (v__.get("delivery_adopted")?).as_bool()?, delivery_state: <DeliveryState as sdk__::typed::FromValid>::from_valid(v__.get("delivery_state")?)?, detail: <sdk__::typed::BoundedText<0, 1024>>::new((v__.get("detail")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for DeliveryStateChangedEvent { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.delivery_adopted); sdk__::wipe::Wipe::wipe(&mut self.delivery_state); sdk__::wipe::Wipe::wipe(&mut self.detail); } }
impl sdk__::typed::Typed for DeliveryStateChangedEvent { fn schema() -> &'static sdk__::schema::Node { &S__DeliveryStateChangedEvent } }
impl sdk__::provider::Event for DeliveryStateChangedEvent { const EVENT_ID: &'static ::core::ffi::CStr = c"chat.delivery_state_changed_event"; }
pub static S__DeliveryStateChangedEvent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__75);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisplayNameChangedEvent {
    pub address: sdk__::typed::BoundedText<1, 256>,
    pub display_name: sdk__::typed::BoundedText<0, 256>,
}
impl sdk__::typed::Encode for DisplayNameChangedEvent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "address"); sdk__::cbor::write_text(s__, (&self.address).as_str()); sdk__::cbor::write_text(s__, "display_name"); sdk__::cbor::write_text(s__, (&self.display_name).as_str());  } }
impl sdk__::typed::FromValid for DisplayNameChangedEvent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { address: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("address")?).as_str()?).ok()?, display_name: <sdk__::typed::BoundedText<0, 256>>::new((v__.get("display_name")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for DisplayNameChangedEvent { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.address); sdk__::wipe::Wipe::wipe(&mut self.display_name); } }
impl sdk__::typed::Typed for DisplayNameChangedEvent { fn schema() -> &'static sdk__::schema::Node { &S__DisplayNameChangedEvent } }
impl sdk__::provider::Event for DisplayNameChangedEvent { const EVENT_ID: &'static ::core::ffi::CStr = c"chat.display_name_changed_event"; }
pub static S__DisplayNameChangedEvent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__78);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub code: FailureCode,
    pub detail: ::core::option::Option<sdk__::typed::BoundedText<1, 1024>>,
}
impl sdk__::typed::Encode for Failure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.detail.is_some())); sdk__::cbor::write_text(s__, "code"); sdk__::typed::Encode::encode(&self.code, s__); if let ::core::option::Option::Some(x1__) = &self.detail { sdk__::cbor::write_text(s__, "detail"); sdk__::cbor::write_text(s__, (x1__).as_str()); }  } }
impl sdk__::typed::FromValid for Failure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { code: <FailureCode as sdk__::typed::FromValid>::from_valid(v__.get("code")?)?, detail: match v__.get("detail") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<1, 1024>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for Failure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.code); if let ::core::option::Option::Some(x1__) = &mut self.detail { sdk__::wipe::Wipe::wipe(x1__); } self.detail = ::core::option::Option::None; } }
impl sdk__::typed::Typed for Failure { fn schema() -> &'static sdk__::schema::Node { &S__Failure } }
pub static S__Failure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__80);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FailureCode {
    Internal,
    NotFound,
    HistoryOnly,
    AccountError,
    DeliveryError,
    NotInitialised,
    InvalidArgument,
}
impl sdk__::typed::Encode for FailureCode { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Internal => { sdk__::cbor::write_text(s__, "internal"); } Self::NotFound => { sdk__::cbor::write_text(s__, "not-found"); } Self::HistoryOnly => { sdk__::cbor::write_text(s__, "history-only"); } Self::AccountError => { sdk__::cbor::write_text(s__, "account-error"); } Self::DeliveryError => { sdk__::cbor::write_text(s__, "delivery-error"); } Self::NotInitialised => { sdk__::cbor::write_text(s__, "not-initialised"); } Self::InvalidArgument => { sdk__::cbor::write_text(s__, "invalid-argument"); } } } }
impl sdk__::typed::FromValid for FailureCode { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__FailureCode, v__)? { 0 => ::core::option::Option::Some(Self::Internal), 1 => ::core::option::Option::Some(Self::NotFound), 2 => ::core::option::Option::Some(Self::HistoryOnly), 3 => ::core::option::Option::Some(Self::AccountError), 4 => ::core::option::Option::Some(Self::DeliveryError), 5 => ::core::option::Option::Some(Self::NotInitialised), 6 => ::core::option::Option::Some(Self::InvalidArgument), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for FailureCode { fn wipe(&mut self) { match self { Self::Internal => {} Self::NotFound => {} Self::HistoryOnly => {} Self::AccountError => {} Self::DeliveryError => {} Self::NotInitialised => {} Self::InvalidArgument => {} }} }
impl sdk__::typed::Typed for FailureCode { fn schema() -> &'static sdk__::schema::Node { &S__FailureCode } }
pub static S__FailureCode: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__88, &P__97);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetAddressRequest {
}
impl sdk__::typed::Encode for GetAddressRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for GetAddressRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for GetAddressRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for GetAddressRequest { fn schema() -> &'static sdk__::schema::Node { &S__GetAddressRequest } }
pub static S__GetAddressRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__98);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetAddressResponse {
    pub address: sdk__::typed::BoundedText<0, 256>,
}
impl sdk__::typed::Encode for GetAddressResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "address"); sdk__::cbor::write_text(s__, (&self.address).as_str());  } }
impl sdk__::typed::FromValid for GetAddressResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { address: <sdk__::typed::BoundedText<0, 256>>::new((v__.get("address")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for GetAddressResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.address); } }
impl sdk__::typed::Typed for GetAddressResponse { fn schema() -> &'static sdk__::schema::Node { &S__GetAddressResponse } }
pub static S__GetAddressResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__100);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetDebugDataRequest {
    pub convo_id: sdk__::typed::BoundedText<1, 256>,
}
impl sdk__::typed::Encode for GetDebugDataRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "convo_id"); sdk__::cbor::write_text(s__, (&self.convo_id).as_str());  } }
impl sdk__::typed::FromValid for GetDebugDataRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { convo_id: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("convo_id")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for GetDebugDataRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.convo_id); } }
impl sdk__::typed::Typed for GetDebugDataRequest { fn schema() -> &'static sdk__::schema::Node { &S__GetDebugDataRequest } }
pub static S__GetDebugDataRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__102);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GetDebugDataResponse {
    MapJson(GetDebugDataResponse_MapJson),
    MapFailure(GetDebugDataResponse_MapFailure),
}
impl sdk__::typed::Encode for GetDebugDataResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::MapJson(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for GetDebugDataResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__GetDebugDataResponse, v__)? { 0 => ::core::option::Option::Some(Self::MapJson(<GetDebugDataResponse_MapJson as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<GetDebugDataResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for GetDebugDataResponse { fn wipe(&mut self) { match self { Self::MapJson(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for GetDebugDataResponse { fn schema() -> &'static sdk__::schema::Node { &S__GetDebugDataResponse } }
pub static S__GetDebugDataResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__103, &P__107);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetDebugDataResponse_MapJson {
    pub json: sdk__::typed::BoundedText<0, 262144>,
}
impl sdk__::typed::Encode for GetDebugDataResponse_MapJson { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "json"); sdk__::cbor::write_text(s__, (&self.json).as_str());  } }
impl sdk__::typed::FromValid for GetDebugDataResponse_MapJson { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { json: <sdk__::typed::BoundedText<0, 262144>>::new((v__.get("json")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for GetDebugDataResponse_MapJson { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.json); } }
impl sdk__::typed::Typed for GetDebugDataResponse_MapJson { fn schema() -> &'static sdk__::schema::Node { &S__GetDebugDataResponse_MapJson } }
static S__GetDebugDataResponse_MapJson: sdk__::schema::Node = sdk__::schema::Node::Map(&F__109);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetDebugDataResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for GetDebugDataResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for GetDebugDataResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for GetDebugDataResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for GetDebugDataResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__GetDebugDataResponse_MapFailure } }
static S__GetDebugDataResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__110);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetDisplayNameRequest {
    pub address: sdk__::typed::BoundedText<0, 256>,
}
impl sdk__::typed::Encode for GetDisplayNameRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "address"); sdk__::cbor::write_text(s__, (&self.address).as_str());  } }
impl sdk__::typed::FromValid for GetDisplayNameRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { address: <sdk__::typed::BoundedText<0, 256>>::new((v__.get("address")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for GetDisplayNameRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.address); } }
impl sdk__::typed::Typed for GetDisplayNameRequest { fn schema() -> &'static sdk__::schema::Node { &S__GetDisplayNameRequest } }
pub static S__GetDisplayNameRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__112);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetDisplayNameResponse {
    pub display_name: sdk__::typed::BoundedText<0, 256>,
}
impl sdk__::typed::Encode for GetDisplayNameResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "display_name"); sdk__::cbor::write_text(s__, (&self.display_name).as_str());  } }
impl sdk__::typed::FromValid for GetDisplayNameResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { display_name: <sdk__::typed::BoundedText<0, 256>>::new((v__.get("display_name")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for GetDisplayNameResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.display_name); } }
impl sdk__::typed::Typed for GetDisplayNameResponse { fn schema() -> &'static sdk__::schema::Node { &S__GetDisplayNameResponse } }
pub static S__GetDisplayNameResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__114);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetLogPathRequest {
}
impl sdk__::typed::Encode for GetLogPathRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for GetLogPathRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for GetLogPathRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for GetLogPathRequest { fn schema() -> &'static sdk__::schema::Node { &S__GetLogPathRequest } }
pub static S__GetLogPathRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__115);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetLogPathResponse {
    pub log_path: sdk__::typed::BoundedText<0, 4096>,
}
impl sdk__::typed::Encode for GetLogPathResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "log_path"); sdk__::cbor::write_text(s__, (&self.log_path).as_str());  } }
impl sdk__::typed::FromValid for GetLogPathResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { log_path: <sdk__::typed::BoundedText<0, 4096>>::new((v__.get("log_path")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for GetLogPathResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.log_path); } }
impl sdk__::typed::Typed for GetLogPathResponse { fn schema() -> &'static sdk__::schema::Node { &S__GetLogPathResponse } }
pub static S__GetLogPathResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__117);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetMessagesRequest {
    pub convo_id: sdk__::typed::BoundedText<1, 256>,
}
impl sdk__::typed::Encode for GetMessagesRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "convo_id"); sdk__::cbor::write_text(s__, (&self.convo_id).as_str());  } }
impl sdk__::typed::FromValid for GetMessagesRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { convo_id: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("convo_id")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for GetMessagesRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.convo_id); } }
impl sdk__::typed::Typed for GetMessagesRequest { fn schema() -> &'static sdk__::schema::Node { &S__GetMessagesRequest } }
pub static S__GetMessagesRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__119);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetMessagesResponse {
    pub messages: ::std::vec::Vec<Message>,
}
impl sdk__::typed::Encode for GetMessagesResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "messages"); { let l1__ = &self.messages; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for GetMessagesResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { messages: { let xs1__ = (v__.get("messages")?).as_array()?; let mut o1__: ::std::vec::Vec<Message> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Message as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for GetMessagesResponse { fn wipe(&mut self) { { let l1__ = &mut self.messages; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for GetMessagesResponse { fn schema() -> &'static sdk__::schema::Node { &S__GetMessagesResponse } }
pub static S__GetMessagesResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__121);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupMember {
    pub address: sdk__::typed::BoundedText<1, 256>,
    pub pending: bool,
}
impl sdk__::typed::Encode for GroupMember { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "address"); sdk__::cbor::write_text(s__, (&self.address).as_str()); sdk__::cbor::write_text(s__, "pending"); sdk__::cbor::write_bool(s__, *(&self.pending));  } }
impl sdk__::typed::FromValid for GroupMember { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { address: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("address")?).as_str()?).ok()?, pending: (v__.get("pending")?).as_bool()?, }) } }
impl sdk__::wipe::Wipe for GroupMember { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.address); sdk__::wipe::Wipe::wipe(&mut self.pending); } }
impl sdk__::typed::Typed for GroupMember { fn schema() -> &'static sdk__::schema::Node { &S__GroupMember } }
pub static S__GroupMember: sdk__::schema::Node = sdk__::schema::Node::Map(&F__123);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HealthRequest {
}
impl sdk__::typed::Encode for HealthRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for HealthRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for HealthRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for HealthRequest { fn schema() -> &'static sdk__::schema::Node { &S__HealthRequest } }
pub static S__HealthRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__124);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HealthResponse {
    pub healthy: bool,
}
impl sdk__::typed::Encode for HealthResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "healthy"); sdk__::cbor::write_bool(s__, *(&self.healthy));  } }
impl sdk__::typed::FromValid for HealthResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { healthy: (v__.get("healthy")?).as_bool()?, }) } }
impl sdk__::wipe::Wipe for HealthResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.healthy); } }
impl sdk__::typed::Typed for HealthResponse { fn schema() -> &'static sdk__::schema::Node { &S__HealthResponse } }
pub static S__HealthResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__125);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InitRequest {
    pub delivery_preset: ::core::option::Option<sdk__::typed::BoundedText<0, 128>>,
    pub log_level: ::core::option::Option<sdk__::typed::BoundedText<0, 32>>,
}
impl sdk__::typed::Encode for InitRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize + usize::from(self.delivery_preset.is_some()) + usize::from(self.log_level.is_some())); if let ::core::option::Option::Some(x1__) = &self.log_level { sdk__::cbor::write_text(s__, "log_level"); sdk__::cbor::write_text(s__, (x1__).as_str()); } if let ::core::option::Option::Some(x1__) = &self.delivery_preset { sdk__::cbor::write_text(s__, "delivery_preset"); sdk__::cbor::write_text(s__, (x1__).as_str()); }  } }
impl sdk__::typed::FromValid for InitRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { delivery_preset: match v__.get("delivery_preset") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<0, 128>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, log_level: match v__.get("log_level") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<0, 32>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for InitRequest { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.delivery_preset { sdk__::wipe::Wipe::wipe(x1__); } self.delivery_preset = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.log_level { sdk__::wipe::Wipe::wipe(x1__); } self.log_level = ::core::option::Option::None; } }
impl sdk__::typed::Typed for InitRequest { fn schema() -> &'static sdk__::schema::Node { &S__InitRequest } }
pub static S__InitRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__128);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InitResponse {
    Map(InitResponse_Map),
    MapFailure(InitResponse_MapFailure),
}
impl sdk__::typed::Encode for InitResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Map(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for InitResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__InitResponse, v__)? { 0 => ::core::option::Option::Some(Self::Map(<InitResponse_Map as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<InitResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for InitResponse { fn wipe(&mut self) { match self { Self::Map(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for InitResponse { fn schema() -> &'static sdk__::schema::Node { &S__InitResponse } }
pub static S__InitResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__129, &P__133);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InitResponse_Map {
}
impl sdk__::typed::Encode for InitResponse_Map { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for InitResponse_Map { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for InitResponse_Map { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for InitResponse_Map { fn schema() -> &'static sdk__::schema::Node { &S__InitResponse_Map } }
static S__InitResponse_Map: sdk__::schema::Node = sdk__::schema::Node::Map(&F__134);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InitResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for InitResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for InitResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for InitResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for InitResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__InitResponse_MapFailure } }
static S__InitResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__135);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListConversationsRequest {
}
impl sdk__::typed::Encode for ListConversationsRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for ListConversationsRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for ListConversationsRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for ListConversationsRequest { fn schema() -> &'static sdk__::schema::Node { &S__ListConversationsRequest } }
pub static S__ListConversationsRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__136);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListConversationsResponse {
    pub conversations: ::std::vec::Vec<Conversation>,
}
impl sdk__::typed::Encode for ListConversationsResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "conversations"); { let l1__ = &self.conversations; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for ListConversationsResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { conversations: { let xs1__ = (v__.get("conversations")?).as_array()?; let mut o1__: ::std::vec::Vec<Conversation> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Conversation as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for ListConversationsResponse { fn wipe(&mut self) { { let l1__ = &mut self.conversations; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for ListConversationsResponse { fn schema() -> &'static sdk__::schema::Node { &S__ListConversationsResponse } }
pub static S__ListConversationsResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__138);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListGroupMembersRequest {
    pub convo_id: sdk__::typed::BoundedText<1, 256>,
}
impl sdk__::typed::Encode for ListGroupMembersRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "convo_id"); sdk__::cbor::write_text(s__, (&self.convo_id).as_str());  } }
impl sdk__::typed::FromValid for ListGroupMembersRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { convo_id: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("convo_id")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for ListGroupMembersRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.convo_id); } }
impl sdk__::typed::Typed for ListGroupMembersRequest { fn schema() -> &'static sdk__::schema::Node { &S__ListGroupMembersRequest } }
pub static S__ListGroupMembersRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__140);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListGroupMembersResponse {
    pub members: ::std::vec::Vec<GroupMember>,
}
impl sdk__::typed::Encode for ListGroupMembersResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "members"); { let l1__ = &self.members; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } }  } }
impl sdk__::typed::FromValid for ListGroupMembersResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { members: { let xs1__ = (v__.get("members")?).as_array()?; let mut o1__: ::std::vec::Vec<GroupMember> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<GroupMember as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, }) } }
impl sdk__::wipe::Wipe for ListGroupMembersResponse { fn wipe(&mut self) { { let l1__ = &mut self.members; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } } }
impl sdk__::typed::Typed for ListGroupMembersResponse { fn schema() -> &'static sdk__::schema::Node { &S__ListGroupMembersResponse } }
pub static S__ListGroupMembersResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__142);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MembersChangedEvent {
    pub convo_id: sdk__::typed::BoundedText<1, 256>,
}
impl sdk__::typed::Encode for MembersChangedEvent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "convo_id"); sdk__::cbor::write_text(s__, (&self.convo_id).as_str());  } }
impl sdk__::typed::FromValid for MembersChangedEvent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { convo_id: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("convo_id")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for MembersChangedEvent { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.convo_id); } }
impl sdk__::typed::Typed for MembersChangedEvent { fn schema() -> &'static sdk__::schema::Node { &S__MembersChangedEvent } }
impl sdk__::provider::Event for MembersChangedEvent { const EVENT_ID: &'static ::core::ffi::CStr = c"chat.members_changed_event"; }
pub static S__MembersChangedEvent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__144);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub content: sdk__::typed::BoundedText<0, 65536>,
    pub delivered: bool,
    pub from_self: bool,
    pub message_id: ::core::option::Option<sdk__::typed::BoundedText<1, 256>>,
    pub sender: ::core::option::Option<sdk__::typed::BoundedText<1, 256>>,
    pub timestamp_ms: u64,
}
impl sdk__::typed::Encode for Message { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize + usize::from(self.message_id.is_some()) + usize::from(self.sender.is_some())); if let ::core::option::Option::Some(x1__) = &self.sender { sdk__::cbor::write_text(s__, "sender"); sdk__::cbor::write_text(s__, (x1__).as_str()); } sdk__::cbor::write_text(s__, "content"); sdk__::cbor::write_text(s__, (&self.content).as_str()); sdk__::cbor::write_text(s__, "delivered"); sdk__::cbor::write_bool(s__, *(&self.delivered)); sdk__::cbor::write_text(s__, "from_self"); sdk__::cbor::write_bool(s__, *(&self.from_self)); if let ::core::option::Option::Some(x1__) = &self.message_id { sdk__::cbor::write_text(s__, "message_id"); sdk__::cbor::write_text(s__, (x1__).as_str()); } sdk__::cbor::write_text(s__, "timestamp_ms"); sdk__::cbor::write_uint(s__, *(&self.timestamp_ms));  } }
impl sdk__::typed::FromValid for Message { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { content: <sdk__::typed::BoundedText<0, 65536>>::new((v__.get("content")?).as_str()?).ok()?, delivered: (v__.get("delivered")?).as_bool()?, from_self: (v__.get("from_self")?).as_bool()?, message_id: match v__.get("message_id") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<1, 256>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, sender: match v__.get("sender") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<1, 256>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, timestamp_ms: (v__.get("timestamp_ms")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for Message { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.content); sdk__::wipe::Wipe::wipe(&mut self.delivered); sdk__::wipe::Wipe::wipe(&mut self.from_self); if let ::core::option::Option::Some(x1__) = &mut self.message_id { sdk__::wipe::Wipe::wipe(x1__); } self.message_id = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.sender { sdk__::wipe::Wipe::wipe(x1__); } self.sender = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.timestamp_ms); } }
impl sdk__::typed::Typed for Message { fn schema() -> &'static sdk__::schema::Node { &S__Message } }
pub static S__Message: sdk__::schema::Node = sdk__::schema::Node::Map(&F__148);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageDeliveredEvent {
    pub convo_id: sdk__::typed::BoundedText<1, 256>,
    pub message_id: sdk__::typed::BoundedText<1, 256>,
}
impl sdk__::typed::Encode for MessageDeliveredEvent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "convo_id"); sdk__::cbor::write_text(s__, (&self.convo_id).as_str()); sdk__::cbor::write_text(s__, "message_id"); sdk__::cbor::write_text(s__, (&self.message_id).as_str());  } }
impl sdk__::typed::FromValid for MessageDeliveredEvent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { convo_id: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("convo_id")?).as_str()?).ok()?, message_id: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("message_id")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for MessageDeliveredEvent { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.convo_id); sdk__::wipe::Wipe::wipe(&mut self.message_id); } }
impl sdk__::typed::Typed for MessageDeliveredEvent { fn schema() -> &'static sdk__::schema::Node { &S__MessageDeliveredEvent } }
impl sdk__::provider::Event for MessageDeliveredEvent { const EVENT_ID: &'static ::core::ffi::CStr = c"chat.message_delivered_event"; }
pub static S__MessageDeliveredEvent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__151);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageReceivedEvent {
    pub content: sdk__::typed::BoundedText<0, 65536>,
    pub convo_id: sdk__::typed::BoundedText<1, 256>,
    pub sender: sdk__::typed::BoundedText<0, 256>,
    pub timestamp_ms: u64,
}
impl sdk__::typed::Encode for MessageReceivedEvent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "sender"); sdk__::cbor::write_text(s__, (&self.sender).as_str()); sdk__::cbor::write_text(s__, "content"); sdk__::cbor::write_text(s__, (&self.content).as_str()); sdk__::cbor::write_text(s__, "convo_id"); sdk__::cbor::write_text(s__, (&self.convo_id).as_str()); sdk__::cbor::write_text(s__, "timestamp_ms"); sdk__::cbor::write_uint(s__, *(&self.timestamp_ms));  } }
impl sdk__::typed::FromValid for MessageReceivedEvent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { content: <sdk__::typed::BoundedText<0, 65536>>::new((v__.get("content")?).as_str()?).ok()?, convo_id: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("convo_id")?).as_str()?).ok()?, sender: <sdk__::typed::BoundedText<0, 256>>::new((v__.get("sender")?).as_str()?).ok()?, timestamp_ms: (v__.get("timestamp_ms")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for MessageReceivedEvent { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.content); sdk__::wipe::Wipe::wipe(&mut self.convo_id); sdk__::wipe::Wipe::wipe(&mut self.sender); sdk__::wipe::Wipe::wipe(&mut self.timestamp_ms); } }
impl sdk__::typed::Typed for MessageReceivedEvent { fn schema() -> &'static sdk__::schema::Node { &S__MessageReceivedEvent } }
impl sdk__::provider::Event for MessageReceivedEvent { const EVENT_ID: &'static ::core::ffi::CStr = c"chat.message_received_event"; }
pub static S__MessageReceivedEvent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__155);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageSentEvent {
    pub content: sdk__::typed::BoundedText<0, 65536>,
    pub convo_id: sdk__::typed::BoundedText<1, 256>,
    pub message_id: sdk__::typed::BoundedText<0, 256>,
    pub timestamp_ms: u64,
}
impl sdk__::typed::Encode for MessageSentEvent { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "content"); sdk__::cbor::write_text(s__, (&self.content).as_str()); sdk__::cbor::write_text(s__, "convo_id"); sdk__::cbor::write_text(s__, (&self.convo_id).as_str()); sdk__::cbor::write_text(s__, "message_id"); sdk__::cbor::write_text(s__, (&self.message_id).as_str()); sdk__::cbor::write_text(s__, "timestamp_ms"); sdk__::cbor::write_uint(s__, *(&self.timestamp_ms));  } }
impl sdk__::typed::FromValid for MessageSentEvent { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { content: <sdk__::typed::BoundedText<0, 65536>>::new((v__.get("content")?).as_str()?).ok()?, convo_id: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("convo_id")?).as_str()?).ok()?, message_id: <sdk__::typed::BoundedText<0, 256>>::new((v__.get("message_id")?).as_str()?).ok()?, timestamp_ms: (v__.get("timestamp_ms")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for MessageSentEvent { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.content); sdk__::wipe::Wipe::wipe(&mut self.convo_id); sdk__::wipe::Wipe::wipe(&mut self.message_id); sdk__::wipe::Wipe::wipe(&mut self.timestamp_ms); } }
impl sdk__::typed::Typed for MessageSentEvent { fn schema() -> &'static sdk__::schema::Node { &S__MessageSentEvent } }
impl sdk__::provider::Event for MessageSentEvent { const EVENT_ID: &'static ::core::ffi::CStr = c"chat.message_sent_event"; }
pub static S__MessageSentEvent: sdk__::schema::Node = sdk__::schema::Node::Map(&F__159);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SendMessageRequest {
    pub content: sdk__::typed::BoundedText<1, 65536>,
    pub convo_id: sdk__::typed::BoundedText<1, 256>,
}
impl sdk__::typed::Encode for SendMessageRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "content"); sdk__::cbor::write_text(s__, (&self.content).as_str()); sdk__::cbor::write_text(s__, "convo_id"); sdk__::cbor::write_text(s__, (&self.convo_id).as_str());  } }
impl sdk__::typed::FromValid for SendMessageRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { content: <sdk__::typed::BoundedText<1, 65536>>::new((v__.get("content")?).as_str()?).ok()?, convo_id: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("convo_id")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for SendMessageRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.content); sdk__::wipe::Wipe::wipe(&mut self.convo_id); } }
impl sdk__::typed::Typed for SendMessageRequest { fn schema() -> &'static sdk__::schema::Node { &S__SendMessageRequest } }
pub static S__SendMessageRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__162);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SendMessageResponse {
    Map(SendMessageResponse_Map),
    MapFailure(SendMessageResponse_MapFailure),
}
impl sdk__::typed::Encode for SendMessageResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Map(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for SendMessageResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__SendMessageResponse, v__)? { 0 => ::core::option::Option::Some(Self::Map(<SendMessageResponse_Map as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<SendMessageResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for SendMessageResponse { fn wipe(&mut self) { match self { Self::Map(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for SendMessageResponse { fn schema() -> &'static sdk__::schema::Node { &S__SendMessageResponse } }
pub static S__SendMessageResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__163, &P__167);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SendMessageResponse_Map {
}
impl sdk__::typed::Encode for SendMessageResponse_Map { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for SendMessageResponse_Map { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for SendMessageResponse_Map { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for SendMessageResponse_Map { fn schema() -> &'static sdk__::schema::Node { &S__SendMessageResponse_Map } }
static S__SendMessageResponse_Map: sdk__::schema::Node = sdk__::schema::Node::Map(&F__168);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SendMessageResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for SendMessageResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for SendMessageResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for SendMessageResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for SendMessageResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__SendMessageResponse_MapFailure } }
static S__SendMessageResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__169);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetConversationNicknameRequest {
    pub convo_id: sdk__::typed::BoundedText<1, 256>,
    pub nickname: sdk__::typed::BoundedText<0, 256>,
}
impl sdk__::typed::Encode for SetConversationNicknameRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "convo_id"); sdk__::cbor::write_text(s__, (&self.convo_id).as_str()); sdk__::cbor::write_text(s__, "nickname"); sdk__::cbor::write_text(s__, (&self.nickname).as_str());  } }
impl sdk__::typed::FromValid for SetConversationNicknameRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { convo_id: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("convo_id")?).as_str()?).ok()?, nickname: <sdk__::typed::BoundedText<0, 256>>::new((v__.get("nickname")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for SetConversationNicknameRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.convo_id); sdk__::wipe::Wipe::wipe(&mut self.nickname); } }
impl sdk__::typed::Typed for SetConversationNicknameRequest { fn schema() -> &'static sdk__::schema::Node { &S__SetConversationNicknameRequest } }
pub static S__SetConversationNicknameRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__172);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SetConversationNicknameResponse {
    Map(SetConversationNicknameResponse_Map),
    MapFailure(SetConversationNicknameResponse_MapFailure),
}
impl sdk__::typed::Encode for SetConversationNicknameResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Map(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for SetConversationNicknameResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__SetConversationNicknameResponse, v__)? { 0 => ::core::option::Option::Some(Self::Map(<SetConversationNicknameResponse_Map as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<SetConversationNicknameResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for SetConversationNicknameResponse { fn wipe(&mut self) { match self { Self::Map(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for SetConversationNicknameResponse { fn schema() -> &'static sdk__::schema::Node { &S__SetConversationNicknameResponse } }
pub static S__SetConversationNicknameResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__173, &P__177);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetConversationNicknameResponse_Map {
}
impl sdk__::typed::Encode for SetConversationNicknameResponse_Map { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for SetConversationNicknameResponse_Map { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for SetConversationNicknameResponse_Map { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for SetConversationNicknameResponse_Map { fn schema() -> &'static sdk__::schema::Node { &S__SetConversationNicknameResponse_Map } }
static S__SetConversationNicknameResponse_Map: sdk__::schema::Node = sdk__::schema::Node::Map(&F__178);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetConversationNicknameResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for SetConversationNicknameResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for SetConversationNicknameResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for SetConversationNicknameResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for SetConversationNicknameResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__SetConversationNicknameResponse_MapFailure } }
static S__SetConversationNicknameResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__179);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetDisplayNameRequest {
    pub display_name: sdk__::typed::BoundedText<0, 256>,
}
impl sdk__::typed::Encode for SetDisplayNameRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "display_name"); sdk__::cbor::write_text(s__, (&self.display_name).as_str());  } }
impl sdk__::typed::FromValid for SetDisplayNameRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { display_name: <sdk__::typed::BoundedText<0, 256>>::new((v__.get("display_name")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for SetDisplayNameRequest { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.display_name); } }
impl sdk__::typed::Typed for SetDisplayNameRequest { fn schema() -> &'static sdk__::schema::Node { &S__SetDisplayNameRequest } }
pub static S__SetDisplayNameRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__181);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SetDisplayNameResponse {
    Map(SetDisplayNameResponse_Map),
    MapFailure(SetDisplayNameResponse_MapFailure),
}
impl sdk__::typed::Encode for SetDisplayNameResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Map(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for SetDisplayNameResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__SetDisplayNameResponse, v__)? { 0 => ::core::option::Option::Some(Self::Map(<SetDisplayNameResponse_Map as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<SetDisplayNameResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for SetDisplayNameResponse { fn wipe(&mut self) { match self { Self::Map(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for SetDisplayNameResponse { fn schema() -> &'static sdk__::schema::Node { &S__SetDisplayNameResponse } }
pub static S__SetDisplayNameResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__182, &P__186);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetDisplayNameResponse_Map {
}
impl sdk__::typed::Encode for SetDisplayNameResponse_Map { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for SetDisplayNameResponse_Map { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for SetDisplayNameResponse_Map { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for SetDisplayNameResponse_Map { fn schema() -> &'static sdk__::schema::Node { &S__SetDisplayNameResponse_Map } }
static S__SetDisplayNameResponse_Map: sdk__::schema::Node = sdk__::schema::Node::Map(&F__187);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetDisplayNameResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for SetDisplayNameResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for SetDisplayNameResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for SetDisplayNameResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for SetDisplayNameResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__SetDisplayNameResponse_MapFailure } }
static S__SetDisplayNameResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__188);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShutdownRequest {
}
impl sdk__::typed::Encode for ShutdownRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for ShutdownRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for ShutdownRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for ShutdownRequest { fn schema() -> &'static sdk__::schema::Node { &S__ShutdownRequest } }
pub static S__ShutdownRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__189);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShutdownResponse {
    Map(ShutdownResponse_Map),
    MapFailure(ShutdownResponse_MapFailure),
}
impl sdk__::typed::Encode for ShutdownResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Map(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::MapFailure(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for ShutdownResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__ShutdownResponse, v__)? { 0 => ::core::option::Option::Some(Self::Map(<ShutdownResponse_Map as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::MapFailure(<ShutdownResponse_MapFailure as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for ShutdownResponse { fn wipe(&mut self) { match self { Self::Map(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::MapFailure(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for ShutdownResponse { fn schema() -> &'static sdk__::schema::Node { &S__ShutdownResponse } }
pub static S__ShutdownResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__190, &P__194);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShutdownResponse_Map {
}
impl sdk__::typed::Encode for ShutdownResponse_Map { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for ShutdownResponse_Map { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for ShutdownResponse_Map { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for ShutdownResponse_Map { fn schema() -> &'static sdk__::schema::Node { &S__ShutdownResponse_Map } }
static S__ShutdownResponse_Map: sdk__::schema::Node = sdk__::schema::Node::Map(&F__195);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShutdownResponse_MapFailure {
    pub failure: Failure,
}
impl sdk__::typed::Encode for ShutdownResponse_MapFailure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for ShutdownResponse_MapFailure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for ShutdownResponse_MapFailure { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for ShutdownResponse_MapFailure { fn schema() -> &'static sdk__::schema::Node { &S__ShutdownResponse_MapFailure } }
static S__ShutdownResponse_MapFailure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__196);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusRequest {
}
impl sdk__::typed::Encode for StatusRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for StatusRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for StatusRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for StatusRequest { fn schema() -> &'static sdk__::schema::Node { &S__StatusRequest } }
pub static S__StatusRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__197);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusResponse {
    pub delivery_adopted: bool,
    pub delivery_state: DeliveryState,
    pub detail: sdk__::typed::BoundedText<0, 1024>,
    pub total_conversations: u64,
}
impl sdk__::typed::Encode for StatusResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 4usize); sdk__::cbor::write_text(s__, "detail"); sdk__::cbor::write_text(s__, (&self.detail).as_str()); sdk__::cbor::write_text(s__, "delivery_state"); sdk__::typed::Encode::encode(&self.delivery_state, s__); sdk__::cbor::write_text(s__, "delivery_adopted"); sdk__::cbor::write_bool(s__, *(&self.delivery_adopted)); sdk__::cbor::write_text(s__, "total_conversations"); sdk__::cbor::write_uint(s__, *(&self.total_conversations));  } }
impl sdk__::typed::FromValid for StatusResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { delivery_adopted: (v__.get("delivery_adopted")?).as_bool()?, delivery_state: <DeliveryState as sdk__::typed::FromValid>::from_valid(v__.get("delivery_state")?)?, detail: <sdk__::typed::BoundedText<0, 1024>>::new((v__.get("detail")?).as_str()?).ok()?, total_conversations: (v__.get("total_conversations")?).as_u64()?, }) } }
impl sdk__::wipe::Wipe for StatusResponse { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.delivery_adopted); sdk__::wipe::Wipe::wipe(&mut self.delivery_state); sdk__::wipe::Wipe::wipe(&mut self.detail); sdk__::wipe::Wipe::wipe(&mut self.total_conversations); } }
impl sdk__::typed::Typed for StatusResponse { fn schema() -> &'static sdk__::schema::Node { &S__StatusResponse } }
pub static S__StatusResponse: sdk__::schema::Node = sdk__::schema::Node::Map(&F__199);
static N__1: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__2: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__3: sdk__::schema::Node = sdk__::schema::Node::List(&N__2);
static F__4: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "convo_id", optional: false, node: &N__1 }, sdk__::schema::Field { name: "peer_addresses", optional: false, node: &N__3 }];
static I__5: [&sdk__::schema::Node; 2] = [&S__AddGroupMembersResponse_Map, &S__AddGroupMembersResponse_MapFailure];
static P__6: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__7: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__8: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__6) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__7) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__9: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__8);
static F__10: [sdk__::schema::Field; 0] = [];
static F__11: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static N__12: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__13: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 1024 });
static N__14: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 32 });
static N__15: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 256 });
static N__16: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 256 });
static N__17: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__18: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 640 });
static N__19: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 64 });
static F__20: [sdk__::schema::Field; 11] = [sdk__::schema::Field { name: "convo_id", optional: false, node: &N__12 }, sdk__::schema::Field { name: "description", optional: true, node: &N__13 }, sdk__::schema::Field { name: "history_only", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "kind", optional: false, node: &N__14 }, sdk__::schema::Field { name: "last_activity_ms", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "name", optional: true, node: &N__15 }, sdk__::schema::Field { name: "nickname", optional: true, node: &N__16 }, sdk__::schema::Field { name: "peer", optional: true, node: &N__17 }, sdk__::schema::Field { name: "preview", optional: true, node: &N__18 }, sdk__::schema::Field { name: "protocol", optional: true, node: &N__19 }, sdk__::schema::Field { name: "total_messages", optional: false, node: &sdk__::schema::UINT64 }];
static N__21: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__22: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 1024 });
static N__23: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 32 });
static N__24: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 256 });
static N__25: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 256 });
static F__26: [sdk__::schema::Field; 6] = [sdk__::schema::Field { name: "convo_id", optional: false, node: &N__21 }, sdk__::schema::Field { name: "desc", optional: false, node: &N__22 }, sdk__::schema::Field { name: "is_outgoing", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "kind", optional: false, node: &N__23 }, sdk__::schema::Field { name: "name", optional: false, node: &N__24 }, sdk__::schema::Field { name: "peer_label", optional: false, node: &N__25 }];
static N__27: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static F__28: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "convo_id", optional: false, node: &N__27 }];
static N__29: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static F__30: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "convo_id", optional: false, node: &N__29 }];
static N__31: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static F__32: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "peer_address", optional: false, node: &N__31 }];
static I__33: [&sdk__::schema::Node; 2] = [&S__CreateConversationResponse_MapFailure, &S__CreateConversationResponse_MapConvoId];
static P__34: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__35: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__36: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__34) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__35) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__37: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "convo_id", &B__36);
static F__38: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static N__39: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static F__40: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "convo_id", optional: false, node: &N__39 }];
static N__41: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 1024 });
static N__42: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 256 });
static F__43: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "desc", optional: false, node: &N__41 }, sdk__::schema::Field { name: "name", optional: false, node: &N__42 }];
static I__44: [&sdk__::schema::Node; 2] = [&S__CreateGroupConversationResponse_MapFailure, &S__CreateGroupConversationResponse_MapConvoId];
static P__45: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__46: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__47: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__45) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__46) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__48: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "convo_id", &B__47);
static F__49: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static N__50: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static F__51: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "convo_id", optional: false, node: &N__50 }];
static N__52: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static F__53: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "convo_id", optional: false, node: &N__52 }];
static I__54: [&sdk__::schema::Node; 2] = [&S__DeleteConversationResponse_Map, &S__DeleteConversationResponse_MapFailure];
static P__55: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__56: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__57: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__55) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__56) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__58: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__57);
static F__59: [sdk__::schema::Field; 0] = [];
static F__60: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static N__61: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("error"));
static N__62: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("online"));
static N__63: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("offline"));
static N__64: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("stopped"));
static N__65: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("initialising"));
static I__66: [&sdk__::schema::Node; 5] = [&N__61, &N__62, &N__63, &N__64, &N__65];
static P__67: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__68: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__69: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__70: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__71: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static B__72: [sdk__::schema::Branch; 7] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("error")), next: ::core::option::Option::Some(&P__67) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("online")), next: ::core::option::Option::Some(&P__68) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("offline")), next: ::core::option::Option::Some(&P__69) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("stopped")), next: ::core::option::Option::Some(&P__70) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("initialising")), next: ::core::option::Option::Some(&P__71) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__73: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__72);
static N__74: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 1024 });
static F__75: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "delivery_adopted", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "delivery_state", optional: false, node: &S__DeliveryState }, sdk__::schema::Field { name: "detail", optional: false, node: &N__74 }];
static N__76: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__77: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 256 });
static F__78: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "address", optional: false, node: &N__76 }, sdk__::schema::Field { name: "display_name", optional: false, node: &N__77 }];
static N__79: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 1024 });
static F__80: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "code", optional: false, node: &S__FailureCode }, sdk__::schema::Field { name: "detail", optional: true, node: &N__79 }];
static N__81: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("internal"));
static N__82: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("not-found"));
static N__83: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("history-only"));
static N__84: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("account-error"));
static N__85: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("delivery-error"));
static N__86: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("not-initialised"));
static N__87: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("invalid-argument"));
static I__88: [&sdk__::schema::Node; 7] = [&N__81, &N__82, &N__83, &N__84, &N__85, &N__86, &N__87];
static P__89: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__90: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__91: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__92: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__93: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static P__94: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(5);
static P__95: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(6);
static B__96: [sdk__::schema::Branch; 9] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("internal")), next: ::core::option::Option::Some(&P__89) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("not-found")), next: ::core::option::Option::Some(&P__90) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("history-only")), next: ::core::option::Option::Some(&P__91) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("account-error")), next: ::core::option::Option::Some(&P__92) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("delivery-error")), next: ::core::option::Option::Some(&P__93) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("not-initialised")), next: ::core::option::Option::Some(&P__94) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("invalid-argument")), next: ::core::option::Option::Some(&P__95) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__97: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__96);
static F__98: [sdk__::schema::Field; 0] = [];
static N__99: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 256 });
static F__100: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "address", optional: false, node: &N__99 }];
static N__101: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static F__102: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "convo_id", optional: false, node: &N__101 }];
static I__103: [&sdk__::schema::Node; 2] = [&S__GetDebugDataResponse_MapJson, &S__GetDebugDataResponse_MapFailure];
static P__104: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__105: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__106: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__104) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__105) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__107: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__106);
static N__108: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 262144 });
static F__109: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "json", optional: false, node: &N__108 }];
static F__110: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static N__111: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 256 });
static F__112: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "address", optional: false, node: &N__111 }];
static N__113: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 256 });
static F__114: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "display_name", optional: false, node: &N__113 }];
static F__115: [sdk__::schema::Field; 0] = [];
static N__116: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 4096 });
static F__117: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "log_path", optional: false, node: &N__116 }];
static N__118: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static F__119: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "convo_id", optional: false, node: &N__118 }];
static N__120: sdk__::schema::Node = sdk__::schema::Node::List(&S__Message);
static F__121: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "messages", optional: false, node: &N__120 }];
static N__122: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static F__123: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "address", optional: false, node: &N__122 }, sdk__::schema::Field { name: "pending", optional: false, node: &sdk__::schema::BOOL }];
static F__124: [sdk__::schema::Field; 0] = [];
static F__125: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "healthy", optional: false, node: &sdk__::schema::BOOL }];
static N__126: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 128 });
static N__127: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 32 });
static F__128: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "delivery_preset", optional: true, node: &N__126 }, sdk__::schema::Field { name: "log_level", optional: true, node: &N__127 }];
static I__129: [&sdk__::schema::Node; 2] = [&S__InitResponse_Map, &S__InitResponse_MapFailure];
static P__130: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__131: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__132: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__130) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__131) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__133: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__132);
static F__134: [sdk__::schema::Field; 0] = [];
static F__135: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static F__136: [sdk__::schema::Field; 0] = [];
static N__137: sdk__::schema::Node = sdk__::schema::Node::List(&S__Conversation);
static F__138: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "conversations", optional: false, node: &N__137 }];
static N__139: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static F__140: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "convo_id", optional: false, node: &N__139 }];
static N__141: sdk__::schema::Node = sdk__::schema::Node::List(&S__GroupMember);
static F__142: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "members", optional: false, node: &N__141 }];
static N__143: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static F__144: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "convo_id", optional: false, node: &N__143 }];
static N__145: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 65536 });
static N__146: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__147: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static F__148: [sdk__::schema::Field; 6] = [sdk__::schema::Field { name: "content", optional: false, node: &N__145 }, sdk__::schema::Field { name: "delivered", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "from_self", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "message_id", optional: true, node: &N__146 }, sdk__::schema::Field { name: "sender", optional: true, node: &N__147 }, sdk__::schema::Field { name: "timestamp_ms", optional: false, node: &sdk__::schema::UINT64 }];
static N__149: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__150: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static F__151: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "convo_id", optional: false, node: &N__149 }, sdk__::schema::Field { name: "message_id", optional: false, node: &N__150 }];
static N__152: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 65536 });
static N__153: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__154: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 256 });
static F__155: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "content", optional: false, node: &N__152 }, sdk__::schema::Field { name: "convo_id", optional: false, node: &N__153 }, sdk__::schema::Field { name: "sender", optional: false, node: &N__154 }, sdk__::schema::Field { name: "timestamp_ms", optional: false, node: &sdk__::schema::UINT64 }];
static N__156: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 65536 });
static N__157: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__158: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 256 });
static F__159: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "content", optional: false, node: &N__156 }, sdk__::schema::Field { name: "convo_id", optional: false, node: &N__157 }, sdk__::schema::Field { name: "message_id", optional: false, node: &N__158 }, sdk__::schema::Field { name: "timestamp_ms", optional: false, node: &sdk__::schema::UINT64 }];
static N__160: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 65536 });
static N__161: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static F__162: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "content", optional: false, node: &N__160 }, sdk__::schema::Field { name: "convo_id", optional: false, node: &N__161 }];
static I__163: [&sdk__::schema::Node; 2] = [&S__SendMessageResponse_Map, &S__SendMessageResponse_MapFailure];
static P__164: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__165: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__166: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__164) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__165) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__167: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__166);
static F__168: [sdk__::schema::Field; 0] = [];
static F__169: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static N__170: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__171: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 256 });
static F__172: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "convo_id", optional: false, node: &N__170 }, sdk__::schema::Field { name: "nickname", optional: false, node: &N__171 }];
static I__173: [&sdk__::schema::Node; 2] = [&S__SetConversationNicknameResponse_Map, &S__SetConversationNicknameResponse_MapFailure];
static P__174: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__175: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__176: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__174) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__175) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__177: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__176);
static F__178: [sdk__::schema::Field; 0] = [];
static F__179: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static N__180: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 256 });
static F__181: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "display_name", optional: false, node: &N__180 }];
static I__182: [&sdk__::schema::Node; 2] = [&S__SetDisplayNameResponse_Map, &S__SetDisplayNameResponse_MapFailure];
static P__183: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__184: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__185: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__183) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__184) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__186: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__185);
static F__187: [sdk__::schema::Field; 0] = [];
static F__188: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static F__189: [sdk__::schema::Field; 0] = [];
static I__190: [&sdk__::schema::Node; 2] = [&S__ShutdownResponse_Map, &S__ShutdownResponse_MapFailure];
static P__191: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__192: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__193: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__191) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__192) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__194: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__193);
static F__195: [sdk__::schema::Field; 0] = [];
static F__196: [sdk__::schema::Field; 1] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }];
static F__197: [sdk__::schema::Field; 0] = [];
static N__198: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 1024 });
static F__199: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "delivery_adopted", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "delivery_state", optional: false, node: &S__DeliveryState }, sdk__::schema::Field { name: "detail", optional: false, node: &N__198 }, sdk__::schema::Field { name: "total_conversations", optional: false, node: &sdk__::schema::UINT64 }];
}
/// The module's configuration types and commitment roots (CONFIG §2, §6).
#[rustfmt::skip]
pub mod configuration {
pub static ROOTS: ::logos_sdk::provider::ConfigurationRoots = ::logos_sdk::provider::ConfigurationRoots { schema_root: [0xe9, 0x96, 0x78, 0x62, 0x59, 0xe7, 0x33, 0x24, 0x30, 0xdb, 0x13, 0x14, 0x28, 0x3b, 0x65, 0xae, 0x44, 0x15, 0xf8, 0x68, 0x4d, 0xbb, 0x49, 0x86, 0x46, 0x8a, 0x16, 0x36, 0xc3, 0xa3, 0xf6, 0x17], subtree_root: [0xed, 0x2d, 0xa7, 0xa1, 0x72, 0x0f, 0x87, 0xfe, 0x7d, 0x2a, 0x86, 0x14, 0x5a, 0x46, 0x19, 0x81, 0xb1, 0x7d, 0xca, 0x6b, 0xfe, 0xd5, 0xc3, 0x75, 0x84, 0x3d, 0xb8, 0x22, 0xfc, 0xa1, 0x2b, 0xec] };
#[rustfmt::skip]
pub mod chat {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Configuration {
    pub auto_init: ::core::option::Option<bool>,
    pub contact_registry_url: ::core::option::Option<sdk__::typed::BoundedText<1, 512>>,
    pub delivery_preset: ::core::option::Option<sdk__::typed::BoundedText<1, 128>>,
    pub log_level: ::core::option::Option<sdk__::typed::BoundedText<1, 32>>,
}
impl sdk__::typed::Encode for Configuration { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize + usize::from(self.auto_init.is_some()) + usize::from(self.contact_registry_url.is_some()) + usize::from(self.delivery_preset.is_some()) + usize::from(self.log_level.is_some())); if let ::core::option::Option::Some(x1__) = &self.auto_init { sdk__::cbor::write_text(s__, "auto_init"); sdk__::cbor::write_bool(s__, *(x1__)); } if let ::core::option::Option::Some(x1__) = &self.log_level { sdk__::cbor::write_text(s__, "log_level"); sdk__::cbor::write_text(s__, (x1__).as_str()); } if let ::core::option::Option::Some(x1__) = &self.delivery_preset { sdk__::cbor::write_text(s__, "delivery_preset"); sdk__::cbor::write_text(s__, (x1__).as_str()); } if let ::core::option::Option::Some(x1__) = &self.contact_registry_url { sdk__::cbor::write_text(s__, "contact_registry_url"); sdk__::cbor::write_text(s__, (x1__).as_str()); }  } }
impl sdk__::typed::FromValid for Configuration { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { auto_init: match v__.get("auto_init") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_bool()?), ::core::option::Option::None => ::core::option::Option::None }, contact_registry_url: match v__.get("contact_registry_url") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<1, 512>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, delivery_preset: match v__.get("delivery_preset") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<1, 128>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, log_level: match v__.get("log_level") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<1, 32>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for Configuration { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.auto_init { sdk__::wipe::Wipe::wipe(x1__); } self.auto_init = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.contact_registry_url { sdk__::wipe::Wipe::wipe(x1__); } self.contact_registry_url = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.delivery_preset { sdk__::wipe::Wipe::wipe(x1__); } self.delivery_preset = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.log_level { sdk__::wipe::Wipe::wipe(x1__); } self.log_level = ::core::option::Option::None; } }
impl sdk__::typed::Typed for Configuration { fn schema() -> &'static sdk__::schema::Node { &S__Configuration } }
pub static S__Configuration: sdk__::schema::Node = sdk__::schema::Node::Map(&F__4);
static N__1: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 512 });
static N__2: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 128 });
static N__3: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 32 });
static F__4: [sdk__::schema::Field; 4] = [sdk__::schema::Field { name: "auto_init", optional: true, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "contact_registry_url", optional: true, node: &N__1 }, sdk__::schema::Field { name: "delivery_preset", optional: true, node: &N__2 }, sdk__::schema::Field { name: "log_level", optional: true, node: &N__3 }];
}
}
/// The C mirror of chat_module_types.h: its declarations, laid out as the C compiler lays them out.
#[rustfmt::skip]
pub mod C {
use ::logos_sdk as sdk__;
pub type logos_tstr_size_0_1024_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_0_128_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_0_256_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_0_262144_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_0_32_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_0_4096_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_0_640_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_0_65536_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_1024_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_256_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_32_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_64_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_65536_t = *const ::std::ffi::c_char;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Add_group_members_response_AR_Map_t {
    pub _empty: u8,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Conversation_t {
    pub convo_id: logos_tstr_size_1_256_t,
    pub has_description: bool,
    pub description: logos_tstr_size_0_1024_t,
    pub history_only: bool,
    pub kind: logos_tstr_size_1_32_t,
    pub last_activity_ms: u64,
    pub has_name: bool,
    pub name: logos_tstr_size_0_256_t,
    pub has_nickname: bool,
    pub nickname: logos_tstr_size_0_256_t,
    pub has_peer: bool,
    pub peer: logos_tstr_size_1_256_t,
    pub has_preview: bool,
    pub preview: logos_tstr_size_0_640_t,
    pub has_protocol: bool,
    pub protocol: logos_tstr_size_1_64_t,
    pub total_messages: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Conversation_created_event_t {
    pub convo_id: logos_tstr_size_1_256_t,
    pub desc: logos_tstr_size_0_1024_t,
    pub is_outgoing: bool,
    pub kind: logos_tstr_size_1_32_t,
    pub name: logos_tstr_size_0_256_t,
    pub peer_label: logos_tstr_size_0_256_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Conversation_deleted_event_t {
    pub convo_id: logos_tstr_size_1_256_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Conversation_updated_event_t {
    pub convo_id: logos_tstr_size_1_256_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Create_conversation_response_AR_Map_convo_id_t {
    pub convo_id: logos_tstr_size_1_256_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Create_group_conversation_response_AR_Map_convo_id_t {
    pub convo_id: logos_tstr_size_1_256_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Delete_conversation_response_AR_Map_t {
    pub _empty: u8,
}
pub type logos_chat_Delivery_state_KIND_t = u32;
pub const LOGOS_ARM_chat_Delivery_state_CASE_Error: logos_chat_Delivery_state_KIND_t = 0;
pub const LOGOS_ARM_chat_Delivery_state_CASE_Initialising: logos_chat_Delivery_state_KIND_t = 1;
pub const LOGOS_ARM_chat_Delivery_state_CASE_Offline: logos_chat_Delivery_state_KIND_t = 2;
pub const LOGOS_ARM_chat_Delivery_state_CASE_Online: logos_chat_Delivery_state_KIND_t = 3;
pub const LOGOS_ARM_chat_Delivery_state_CASE_Stopped: logos_chat_Delivery_state_KIND_t = 4;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Delivery_state_t {
    pub kind: logos_chat_Delivery_state_KIND_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Display_name_changed_event_t {
    pub address: logos_tstr_size_1_256_t,
    pub display_name: logos_tstr_size_0_256_t,
}
pub type logos_chat_Failure_code_KIND_t = u32;
pub const LOGOS_ARM_chat_Failure_code_CASE_Account_error: logos_chat_Failure_code_KIND_t = 0;
pub const LOGOS_ARM_chat_Failure_code_CASE_Delivery_error: logos_chat_Failure_code_KIND_t = 1;
pub const LOGOS_ARM_chat_Failure_code_CASE_History_only: logos_chat_Failure_code_KIND_t = 2;
pub const LOGOS_ARM_chat_Failure_code_CASE_Internal: logos_chat_Failure_code_KIND_t = 3;
pub const LOGOS_ARM_chat_Failure_code_CASE_Invalid_argument: logos_chat_Failure_code_KIND_t = 4;
pub const LOGOS_ARM_chat_Failure_code_CASE_Not_found: logos_chat_Failure_code_KIND_t = 5;
pub const LOGOS_ARM_chat_Failure_code_CASE_Not_initialised: logos_chat_Failure_code_KIND_t = 6;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Failure_code_t {
    pub kind: logos_chat_Failure_code_KIND_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Get_debug_data_response_AR_Map_json_t {
    pub json: logos_tstr_size_0_262144_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Group_member_t {
    pub address: logos_tstr_size_1_256_t,
    pub pending: bool,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Init_response_AR_Map_t {
    pub _empty: u8,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Members_changed_event_t {
    pub convo_id: logos_tstr_size_1_256_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Message_t {
    pub content: logos_tstr_size_0_65536_t,
    pub delivered: bool,
    pub from_self: bool,
    pub has_message_id: bool,
    pub message_id: logos_tstr_size_1_256_t,
    pub has_sender: bool,
    pub sender: logos_tstr_size_1_256_t,
    pub timestamp_ms: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Message_delivered_event_t {
    pub convo_id: logos_tstr_size_1_256_t,
    pub message_id: logos_tstr_size_1_256_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Message_received_event_t {
    pub content: logos_tstr_size_0_65536_t,
    pub convo_id: logos_tstr_size_1_256_t,
    pub sender: logos_tstr_size_0_256_t,
    pub timestamp_ms: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Message_sent_event_t {
    pub content: logos_tstr_size_0_65536_t,
    pub convo_id: logos_tstr_size_1_256_t,
    pub message_id: logos_tstr_size_0_256_t,
    pub timestamp_ms: u64,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Send_message_response_AR_Map_t {
    pub _empty: u8,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Set_conversation_nickname_response_AR_Map_t {
    pub _empty: u8,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Set_display_name_response_AR_Map_t {
    pub _empty: u8,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Shutdown_response_AR_Map_t {
    pub _empty: u8,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Delivery_state_changed_event_t {
    pub delivery_adopted: bool,
    pub delivery_state: logos_chat_Delivery_state_t,
    pub detail: logos_tstr_size_0_1024_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Failure_t {
    pub code: logos_chat_Failure_code_t,
    pub has_detail: bool,
    pub detail: logos_tstr_size_1_1024_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Add_group_members_response_AR_Map_failure_t {
    pub failure: logos_chat_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Create_conversation_response_AR_Map_failure_t {
    pub failure: logos_chat_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Create_group_conversation_response_AR_Map_failure_t {
    pub failure: logos_chat_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Delete_conversation_response_AR_Map_failure_t {
    pub failure: logos_chat_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Get_debug_data_response_AR_Map_failure_t {
    pub failure: logos_chat_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Init_response_AR_Map_failure_t {
    pub failure: logos_chat_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Send_message_response_AR_Map_failure_t {
    pub failure: logos_chat_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Set_conversation_nickname_response_AR_Map_failure_t {
    pub failure: logos_chat_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Set_display_name_response_AR_Map_failure_t {
    pub failure: logos_chat_Failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Shutdown_response_AR_Map_failure_t {
    pub failure: logos_chat_Failure_t,
}
pub type logos_chat_Add_group_members_response_KIND_t = u32;
pub const LOGOS_ARM_chat_Add_group_members_response_CASE_Map: logos_chat_Add_group_members_response_KIND_t = 0;
pub const LOGOS_ARM_chat_Add_group_members_response_CASE_Map_failure: logos_chat_Add_group_members_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_chat_Add_group_members_response_t_value {
    pub arm_Map: logos_chat_Add_group_members_response_AR_Map_t,
    pub arm_Map_failure: logos_chat_Add_group_members_response_AR_Map_failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Add_group_members_response_t {
    pub kind: logos_chat_Add_group_members_response_KIND_t,
    pub value: logos_chat_Add_group_members_response_t_value,
}
pub type logos_chat_Create_conversation_response_KIND_t = u32;
pub const LOGOS_ARM_chat_Create_conversation_response_CASE_Map_convo_id: logos_chat_Create_conversation_response_KIND_t = 0;
pub const LOGOS_ARM_chat_Create_conversation_response_CASE_Map_failure: logos_chat_Create_conversation_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_chat_Create_conversation_response_t_value {
    pub arm_Map_convo_id: logos_chat_Create_conversation_response_AR_Map_convo_id_t,
    pub arm_Map_failure: logos_chat_Create_conversation_response_AR_Map_failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Create_conversation_response_t {
    pub kind: logos_chat_Create_conversation_response_KIND_t,
    pub value: logos_chat_Create_conversation_response_t_value,
}
pub type logos_chat_Create_group_conversation_response_KIND_t = u32;
pub const LOGOS_ARM_chat_Create_group_conversation_response_CASE_Map_convo_id: logos_chat_Create_group_conversation_response_KIND_t = 0;
pub const LOGOS_ARM_chat_Create_group_conversation_response_CASE_Map_failure: logos_chat_Create_group_conversation_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_chat_Create_group_conversation_response_t_value {
    pub arm_Map_convo_id: logos_chat_Create_group_conversation_response_AR_Map_convo_id_t,
    pub arm_Map_failure: logos_chat_Create_group_conversation_response_AR_Map_failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Create_group_conversation_response_t {
    pub kind: logos_chat_Create_group_conversation_response_KIND_t,
    pub value: logos_chat_Create_group_conversation_response_t_value,
}
pub type logos_chat_Delete_conversation_response_KIND_t = u32;
pub const LOGOS_ARM_chat_Delete_conversation_response_CASE_Map: logos_chat_Delete_conversation_response_KIND_t = 0;
pub const LOGOS_ARM_chat_Delete_conversation_response_CASE_Map_failure: logos_chat_Delete_conversation_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_chat_Delete_conversation_response_t_value {
    pub arm_Map: logos_chat_Delete_conversation_response_AR_Map_t,
    pub arm_Map_failure: logos_chat_Delete_conversation_response_AR_Map_failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Delete_conversation_response_t {
    pub kind: logos_chat_Delete_conversation_response_KIND_t,
    pub value: logos_chat_Delete_conversation_response_t_value,
}
pub type logos_chat_Get_debug_data_response_KIND_t = u32;
pub const LOGOS_ARM_chat_Get_debug_data_response_CASE_Map_failure: logos_chat_Get_debug_data_response_KIND_t = 0;
pub const LOGOS_ARM_chat_Get_debug_data_response_CASE_Map_json: logos_chat_Get_debug_data_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_chat_Get_debug_data_response_t_value {
    pub arm_Map_failure: logos_chat_Get_debug_data_response_AR_Map_failure_t,
    pub arm_Map_json: logos_chat_Get_debug_data_response_AR_Map_json_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Get_debug_data_response_t {
    pub kind: logos_chat_Get_debug_data_response_KIND_t,
    pub value: logos_chat_Get_debug_data_response_t_value,
}
pub type logos_chat_Init_response_KIND_t = u32;
pub const LOGOS_ARM_chat_Init_response_CASE_Map: logos_chat_Init_response_KIND_t = 0;
pub const LOGOS_ARM_chat_Init_response_CASE_Map_failure: logos_chat_Init_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_chat_Init_response_t_value {
    pub arm_Map: logos_chat_Init_response_AR_Map_t,
    pub arm_Map_failure: logos_chat_Init_response_AR_Map_failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Init_response_t {
    pub kind: logos_chat_Init_response_KIND_t,
    pub value: logos_chat_Init_response_t_value,
}
pub type logos_chat_Send_message_response_KIND_t = u32;
pub const LOGOS_ARM_chat_Send_message_response_CASE_Map: logos_chat_Send_message_response_KIND_t = 0;
pub const LOGOS_ARM_chat_Send_message_response_CASE_Map_failure: logos_chat_Send_message_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_chat_Send_message_response_t_value {
    pub arm_Map: logos_chat_Send_message_response_AR_Map_t,
    pub arm_Map_failure: logos_chat_Send_message_response_AR_Map_failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Send_message_response_t {
    pub kind: logos_chat_Send_message_response_KIND_t,
    pub value: logos_chat_Send_message_response_t_value,
}
pub type logos_chat_Set_conversation_nickname_response_KIND_t = u32;
pub const LOGOS_ARM_chat_Set_conversation_nickname_response_CASE_Map: logos_chat_Set_conversation_nickname_response_KIND_t = 0;
pub const LOGOS_ARM_chat_Set_conversation_nickname_response_CASE_Map_failure: logos_chat_Set_conversation_nickname_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_chat_Set_conversation_nickname_response_t_value {
    pub arm_Map: logos_chat_Set_conversation_nickname_response_AR_Map_t,
    pub arm_Map_failure: logos_chat_Set_conversation_nickname_response_AR_Map_failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Set_conversation_nickname_response_t {
    pub kind: logos_chat_Set_conversation_nickname_response_KIND_t,
    pub value: logos_chat_Set_conversation_nickname_response_t_value,
}
pub type logos_chat_Set_display_name_response_KIND_t = u32;
pub const LOGOS_ARM_chat_Set_display_name_response_CASE_Map: logos_chat_Set_display_name_response_KIND_t = 0;
pub const LOGOS_ARM_chat_Set_display_name_response_CASE_Map_failure: logos_chat_Set_display_name_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_chat_Set_display_name_response_t_value {
    pub arm_Map: logos_chat_Set_display_name_response_AR_Map_t,
    pub arm_Map_failure: logos_chat_Set_display_name_response_AR_Map_failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Set_display_name_response_t {
    pub kind: logos_chat_Set_display_name_response_KIND_t,
    pub value: logos_chat_Set_display_name_response_t_value,
}
pub type logos_chat_Shutdown_response_KIND_t = u32;
pub const LOGOS_ARM_chat_Shutdown_response_CASE_Map: logos_chat_Shutdown_response_KIND_t = 0;
pub const LOGOS_ARM_chat_Shutdown_response_CASE_Map_failure: logos_chat_Shutdown_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_chat_Shutdown_response_t_value {
    pub arm_Map: logos_chat_Shutdown_response_AR_Map_t,
    pub arm_Map_failure: logos_chat_Shutdown_response_AR_Map_failure_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_chat_Shutdown_response_t {
    pub kind: logos_chat_Shutdown_response_KIND_t,
    pub value: logos_chat_Shutdown_response_t_value,
}
pub type logos_chat_Add_group_members_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_tstr_size_1_256_t, *const logos_tstr_size_1_256_t, usize, *mut logos_chat_Add_group_members_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_chat_Create_conversation_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_tstr_size_1_256_t, *mut logos_chat_Create_conversation_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_chat_Create_group_conversation_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_tstr_size_0_1024_t, logos_tstr_size_0_256_t, *mut logos_chat_Create_group_conversation_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_chat_Delete_conversation_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_tstr_size_1_256_t, *mut logos_chat_Delete_conversation_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_chat_Get_address_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_tstr_size_0_256_t) -> sdk__::abi::c::logos_result_t;
pub type logos_chat_Get_debug_data_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_tstr_size_1_256_t, *mut logos_chat_Get_debug_data_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_chat_Get_display_name_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_tstr_size_0_256_t, *mut logos_tstr_size_0_256_t) -> sdk__::abi::c::logos_result_t;
pub type logos_chat_Get_log_path_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_tstr_size_0_4096_t) -> sdk__::abi::c::logos_result_t;
pub type logos_chat_Get_messages_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_tstr_size_1_256_t, *mut *mut logos_chat_Message_t, *mut usize) -> sdk__::abi::c::logos_result_t;
pub type logos_chat_Health_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut bool) -> sdk__::abi::c::logos_result_t;
pub type logos_chat_Init_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, bool, logos_tstr_size_0_128_t, bool, logos_tstr_size_0_32_t, *mut logos_chat_Init_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_chat_List_conversations_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut *mut logos_chat_Conversation_t, *mut usize) -> sdk__::abi::c::logos_result_t;
pub type logos_chat_List_group_members_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_tstr_size_1_256_t, *mut *mut logos_chat_Group_member_t, *mut usize) -> sdk__::abi::c::logos_result_t;
pub type logos_chat_Send_message_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_tstr_size_1_65536_t, logos_tstr_size_1_256_t, *mut logos_chat_Send_message_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_chat_Set_conversation_nickname_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_tstr_size_1_256_t, logos_tstr_size_0_256_t, *mut logos_chat_Set_conversation_nickname_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_chat_Set_display_name_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, logos_tstr_size_0_256_t, *mut logos_chat_Set_display_name_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_chat_Shutdown_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_chat_Shutdown_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_chat_Status_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut bool, *mut logos_chat_Delivery_state_t, *mut logos_tstr_size_0_1024_t, *mut u64) -> sdk__::abi::c::logos_result_t;
}
