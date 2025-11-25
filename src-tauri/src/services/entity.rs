use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub enum ToDoStatus {
    Pendente,
    Concluida,
    Deletada,
}

// exatamente igual a interface TodoEntity no frontend
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToDoEntity {
    pub id: i32,
    pub desc: String,
    pub status: ToDoStatus,
    pub created_at: DateTime<Utc>,
}
