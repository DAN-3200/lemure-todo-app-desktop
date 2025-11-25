use crate::services::entity::{ToDoEntity, ToDoStatus};
use chrono::{DateTime, Utc};
use once_cell::sync::Lazy;
use r2d2::Pool;
use r2d2_sqlite::SqliteConnectionManager;
use rusqlite::Result;
use dirs::data_dir;
use std::path::PathBuf;

static DB: Lazy<Pool<SqliteConnectionManager>> = Lazy::new(|| {
    // pasta de dados do usuário
    let mut path: PathBuf = data_dir().expect("failed to get data dir"); // pega patha de dados do usuário %appdata% no windows
    path.push("db-lemure");          // cria subpasta do app
    std::fs::create_dir_all(&path).unwrap();
    path.push("database.db");      // nome do banco

    // cria o manager com caminho absoluto
    let manager = SqliteConnectionManager::file(&path);
    Pool::new(manager).expect("pool error")
});

// ------------------------------------------------------------------------------------------------------------------------

pub fn create_todo_table() -> Result<()> {
    let conn = DB.get().expect("failed to get connection");

    conn.execute(
        "
        CREATE TABLE IF NOT EXISTS todo (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            desc TEXT NOT NULL,
            status TEXT NOT NULL,
            created_at INTEGER NOT NULL
        );
        ",
        [],
    )?;

    Ok(())
}

pub fn save_todo(status: String) -> Result<ToDoEntity> {
    let conn = DB.get().expect("failed to get db connection");
    print!("Status received: {}", status);

    let created_at = Utc::now().to_rfc3339();

    conn.execute(
        "INSERT INTO todo (desc, status, created_at) VALUES (?1, ?2, ?3)",
        &["", &status, &created_at],
    )?;

    let last_id = conn.last_insert_rowid();

    let todo = ToDoEntity {
        id: last_id as i32,
        desc: "".to_string(),
        status: match status.as_str() {
            "pendente" => ToDoStatus::Pendente,
            "concluida" => ToDoStatus::Concluida,
            "deletada" => ToDoStatus::Deletada,
            _ => ToDoStatus::Pendente,
        },
        created_at: created_at.parse::<DateTime<Utc>>().unwrap(),
    };

    Ok(todo)
}

pub fn get_todo_list() -> Result<Vec<ToDoEntity>> {
    let conn = DB.get().expect("failed to get db connection");
    let mut stmt = conn.prepare("SELECT id, desc, status, created_at FROM todo")?;
    let todo_iter = stmt.query_map([], |row| {
        Ok(ToDoEntity {
            id: row.get(0)?,
            desc: row.get(1)?,
            status: match row.get::<_, String>(2)?.as_str() {
                "pendente" => ToDoStatus::Pendente,
                "concluida" => ToDoStatus::Concluida,
                "deletada" => ToDoStatus::Deletada,
                _ => ToDoStatus::Pendente,
            },
            created_at: DateTime::parse_from_rfc3339(&row.get::<_, String>(3)?)
                .unwrap()
                .with_timezone(&Utc),
        })
    })?;

    let mut todos = Vec::new();
    for todo in todo_iter {
        todos.push(todo?);
    }

    Ok(todos)
}

pub fn edit_todo_list(id: i64, new_desc: Option<String>, status: Option<String>) -> Result<()> {
    let conn = DB.get().expect("failed to get db connection");

 
    let mut query = String::from("UPDATE todo SET ");
    let mut params_vec: Vec<&dyn rusqlite::ToSql> = Vec::new();

    // Adiciona campos dinamicamente
    if !new_desc.is_none() {
        query.push_str("desc = ?, ");
        params_vec.push(&new_desc);
    }

    if !status.is_none() {
        query.push_str("status = ?, ");
        params_vec.push(&status);
    }

    // Remove a última vírgula e espaço
    query.truncate(query.len() - 2);

    query.push_str(" WHERE id = ?");
    params_vec.push(&id);

    conn.execute(&query, params_vec.as_slice())?;

    Ok(())
}

pub fn delete_todo(id: i64) -> Result<()> {
    let conn = DB.get().expect("failed to get db connection");

    conn.execute(
        "DELETE FROM todo WHERE id = ?1",
        &[&id.to_string()],
    )?;

    Ok(())
}
