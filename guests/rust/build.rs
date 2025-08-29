use std::env::var;

fn main() {
    let family = var("CARGO_CFG_TARGET_FAMILY").unwrap();
    if family != "wasm" {
        panic!("This plugin is only supported on WASM targets\nPlease build again using --target wasm32-wasip2");
    }
}
