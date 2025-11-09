// Thin binary entrypoint; delegates to the library run()
fn main() {
    // Keep all application wiring in the lib to match Tauri's expectations
    model_switch_lib::run();
}
