#![allow(unsafe_code, warnings)]

#[path = "chat_module_types.rs"]
pub(crate) mod chat_module_types;

pub(crate) mod chat_module_provider {
    include!(concat!(env!("OUT_DIR"), "/chat_module_provider.rs"));
}

#[path = "chat_module_module.rs"]
mod chat_module_module;

#[path = "delivery_module_types.rs"]
pub(crate) mod delivery_module_types;

#[path = "delivery_module_client.rs"]
pub(crate) mod delivery_module_client;

/// Bridges exported C ABI symbols (`logos_chat_module_MODULE_*` and
/// `logos_chat_module_CALL_*`) to `logos-sdk`'s shared-mode provider runtime.
pub(crate) type Hooks = ::logos_sdk::provider::SharedHooks<
    chat_module_provider::Runtime<crate::logos_module::ChatAdapter>,
>;
