#[allow(dead_code, unused_imports)]
mod plugin;

use plugin::export;
use plugin::rustforge::plugin::host::print;

#[allow(dead_code)]
struct PluginGuest;
export!(PluginGuest);

impl plugin::Guest for PluginGuest {
    fn initialize() {
        print("Plugin initialized");
    }

    fn destroy() {
        print("Plugin destroyed");
    }
}
