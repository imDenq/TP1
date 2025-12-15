use serde::{Deserialize, Serialize};
use chrono::Local;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub done: bool,
    pub created_at: String,
    pub due_date: Option<String>,
}

impl Task {
    pub fn new(id: u32, title: String) -> Self {
        Task {
            id,
            title,
            done: false,
            created_at: Local::now().format("%Y-%m-%d %H:%M").to_string(),
            due_date: None,
        }
    }

    pub fn with_due_date(mut self, due_date: String) -> Self {
        self.due_date = Some(due_date);
        self
    }
}
