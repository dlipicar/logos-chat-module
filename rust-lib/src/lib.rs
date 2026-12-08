//! chat_module — a native Logos Core Rust SDK (`logos-sdk-rust`) cdylib module.
//!
//! Wraps `logos-generic-chat` (`libchat`) for the end-to-end encrypted chat
//! protocol and reaches the network via `delivery_module` over Logos Core routes.
//! The C ABI (`logos_chat_module_MODULE_*`, `logos_chat_module_CALL_*`) is
//! generated from `contracts/chat_module.cddl` and wired via
//! `logos_sdk::provider::SharedHooks`.
//!
//! Thread safety. State is split across two independent locks (see [`module`]):
//! the client lock guards the libchat `ChatClient` (held across crypto); the
//! display lock guards the conversation history, so read methods never wait on
//! slow client work. `services.publish(...)` is NEVER invoked while any mutex
//! is held.
//!
//! Security. `chat.db`, which `init` opens for the chat list and its messages,
//! is keyed from the host-assigned state directory: obfuscated, not protected.
//! Passphrase UX is planned.

#![deny(unsafe_code)]

#[allow(unsafe_code)]
mod generated;

mod actions;
mod delivery;
mod display_name;
mod inbound;
mod logging;
mod logos_module;
mod module;
mod names;
mod panic_hook;
mod persistence;

pub(crate) use logos_module::{
    emit_conversation_created, emit_conversation_deleted, emit_conversation_updated,
    emit_delivery_state_changed, emit_display_name_changed, emit_members_changed,
    emit_message_delivered, emit_message_received, emit_message_sent,
};
