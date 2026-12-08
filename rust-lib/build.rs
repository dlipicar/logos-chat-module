use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();

    // Link canonical export list / version script so the cdylib exports only
    // `logos_chat_module_MODULE_*` and `logos_chat_module_CALL_*`.
    if target_os == "macos" || target_os == "ios" {
        let exports = manifest_dir.join("src/generated/chat_module.exports");
        println!("cargo:rerun-if-changed={}", exports.display());
        println!(
            "cargo:rustc-cdylib-link-arg=-Wl,-exported_symbols_list,{}",
            exports.display()
        );
    } else if target_os == "linux" || target_os == "android" {
        let map = manifest_dir.join("src/generated/chat_module.map");
        println!("cargo:rerun-if-changed={}", map.display());
        println!(
            "cargo:rustc-cdylib-link-arg=-Wl,--version-script={}",
            map.display()
        );
        println!("cargo:rustc-cdylib-link-arg=-Wl,-z,defs");
    }

    // `chat_module.cddl` defines a contract method named `chat.init`, whose bare
    // name (`init`) collides with `logos-sdk-gen`'s lifecycle method `Provider::init`
    // in `chat_module_provider.rs`. Disambiguate ONLY the lifecycle method name to
    // `module_init` into `$OUT_DIR/chat_module_provider.rs` so the committed
    // `src/generated/chat_module_provider.rs` remains byte-for-byte identical to
    // `logos-sdk-gen render` output.
    let provider_src = manifest_dir.join("src/generated/chat_module_provider.rs");
    println!("cargo:rerun-if-changed={}", provider_src.display());
    let raw = fs::read_to_string(&provider_src)
        .expect("read src/generated/chat_module_provider.rs");

    let mut rewritten = raw
        .replace(
            "fn init(init: sdk__::provider::ModuleInit,",
            "fn module_init(init: sdk__::provider::ModuleInit,",
        )
        .replace(
            "fn init(init: sdk__::async_provider::ConfinedModuleInit,",
            "fn module_init(init: sdk__::async_provider::ConfinedModuleInit,",
        )
        .replace("M::init(init, cfg__)", "M::module_init(init, cfg__)");

    // Strip the inner `#![allow(...)]` attribute line because `include!` inside
    // `mod chat_module_provider { ... }` does not accept inner attributes; the
    // enclosing module carries `#[allow(unsafe_code, warnings)]`.
    rewritten = rewritten
        .lines()
        .filter(|line| !line.starts_with("#![allow("))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    fs::write(out_dir.join("chat_module_provider.rs"), rewritten)
        .expect("write $OUT_DIR/chat_module_provider.rs");
}
