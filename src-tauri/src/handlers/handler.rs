use crate::services::methods;
use crate::services::entity::{ ToDoEntity };

#[tauri::command]
pub fn save_todo(status: String) -> Result<ToDoEntity, String> {
    match methods::save_todo(status) {
        Ok(todo) => Ok(todo),
        Err(e) => Err(format!("Failed to add todo: {}", e)),
    }
}

#[tauri::command]
pub fn get_todo_list() -> Result<Vec<ToDoEntity>, String> {
    match methods::get_todo_list() {
        Ok(todos) => Ok(todos),
        Err(e) => Err(format!("Failed to get todo list: {}", e)),
    }
}

#[tauri::command]
pub fn edit_todo_list(id: i64, desc: Option<String>, status: Option<String>) -> Result<(), String> {
    match methods::edit_todo_list(id, desc, status) {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to edit todo: {}", e)),
    }
}

#[tauri::command]
pub fn delete_todo(id: i64) -> Result<(), String> {
    match methods::delete_todo(id) {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to delete todo: {}", e)),
    }
}
