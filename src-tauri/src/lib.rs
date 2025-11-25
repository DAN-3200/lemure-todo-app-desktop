mod handlers;
mod services;

use handlers::handler::{delete_todo,edit_todo_list,get_todo_list,save_todo};
use services::methods::create_todo_table;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    create_todo_table().expect("failed to create todo table");
    
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            save_todo,
            get_todo_list,
            edit_todo_list,
            delete_todo
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
