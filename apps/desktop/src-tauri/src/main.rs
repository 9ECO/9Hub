// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    hub_store::adopt_legacy_env();
    ninehub_desktop_lib::run()
}
