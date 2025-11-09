// Tauri v2 library entrypoint. 保持最小实现，分层代码放在子模块。

// 按上下文（同级）导出模块：配置（设计时）与执行（运行时）。
pub mod config;
pub mod exec;

// 示例命令，仅用于验证调用链；实际业务走上下文模块。
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

