use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
use chrono::Local;

// ============================================================================
// Lib.rs : Code réutilisable et testable
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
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

pub struct TaskManager {
    pub tasks: Vec<Task>,
    pub file_path: String,
}

impl TaskManager {
    pub fn new(file_path: &str) -> io::Result<Self> {
        let tasks = match fs::read_to_string(file_path) {
            Ok(content) => {
                match serde_json::from_str(&content) {
                    Ok(tasks) => tasks,
                    Err(_) => Vec::new(),
                }
            }
            Err(_) => Vec::new(),
        };

        Ok(TaskManager {
            tasks,
            file_path: file_path.to_string(),
        })
    }

    pub fn new_empty(file_path: &str) -> Self {
        TaskManager {
            tasks: Vec::new(),
            file_path: file_path.to_string(),
        }
    }

    pub fn save(&self) -> io::Result<()> {
        let json = serde_json::to_string_pretty(&self.tasks)?;
        let mut file = fs::File::create(&self.file_path)?;
        file.write_all(json.as_bytes())?;
        Ok(())
    }

    pub fn add_task(&mut self, title: String) -> u32 {
        let new_id = self.tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        let task = Task::new(new_id, title);
        self.tasks.push(task);
        new_id
    }

    pub fn add_task_with_due_date(&mut self, title: String, due_date: String) -> u32 {
        let new_id = self.tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        let task = Task::new(new_id, title).with_due_date(due_date);
        self.tasks.push(task);
        new_id
    }

    pub fn mark_done(&mut self, id: u32) -> bool {
        if let Some(task) = self.tasks.iter_mut().find(|t| t.id == id) {
            task.done = true;
            true
        } else {
            false
        }
    }

    pub fn remove_task(&mut self, id: u32) -> bool {
        let initial_len = self.tasks.len();
        self.tasks.retain(|t| t.id != id);
        self.tasks.len() < initial_len
    }

    pub fn get_task(&self, id: u32) -> Option<&Task> {
        self.tasks.iter().find(|t| t.id == id)
    }

    pub fn count_tasks(&self) -> usize {
        self.tasks.len()
    }

    pub fn count_done(&self) -> usize {
        self.tasks.iter().filter(|t| t.done).count()
    }
}

// ============================================================================
// TESTS UNITAIRES
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_task_creation() {
        let task = Task::new(1, "Faire les courses".to_string());
        assert_eq!(task.id, 1);
        assert_eq!(task.title, "Faire les courses");
        assert_eq!(task.done, false);
        assert_eq!(task.due_date, None);
    }

    #[test]
    fn test_task_with_due_date() {
        let task = Task::new(1, "Étudier Rust".to_string())
            .with_due_date("2025-12-15".to_string());
        assert_eq!(task.due_date, Some("2025-12-15".to_string()));
    }

    #[test]
    fn test_add_task() {
        let mut manager = TaskManager::new_empty("test.json");
        let id = manager.add_task("Tâche 1".to_string());
        assert_eq!(id, 1);
        assert_eq!(manager.count_tasks(), 1);
    }

    #[test]
    fn test_add_multiple_tasks() {
        let mut manager = TaskManager::new_empty("test.json");
        let id1 = manager.add_task("Tâche 1".to_string());
        let id2 = manager.add_task("Tâche 2".to_string());
        assert_eq!(id1, 1);
        assert_eq!(id2, 2);
        assert_eq!(manager.count_tasks(), 2);
    }

    #[test]
    fn test_mark_done() {
        let mut manager = TaskManager::new_empty("test.json");
        manager.add_task("Tâche".to_string());
        assert!(manager.mark_done(1));
        assert_eq!(manager.get_task(1).unwrap().done, true);
    }

    #[test]
    fn test_mark_done_nonexistent() {
        let mut manager = TaskManager::new_empty("test.json");
        assert!(!manager.mark_done(999));
    }

    #[test]
    fn test_remove_task() {
        let mut manager = TaskManager::new_empty("test.json");
        manager.add_task("Tâche 1".to_string());
        manager.add_task("Tâche 2".to_string());
        assert!(manager.remove_task(1));
        assert_eq!(manager.count_tasks(), 1);
        assert_eq!(manager.get_task(1), None);
    }

    #[test]
    fn test_remove_nonexistent() {
        let mut manager = TaskManager::new_empty("test.json");
        assert!(!manager.remove_task(999));
    }

    #[test]
    fn test_count_done() {
        let mut manager = TaskManager::new_empty("test.json");
        manager.add_task("Tâche 1".to_string());
        manager.add_task("Tâche 2".to_string());
        manager.add_task("Tâche 3".to_string());
        manager.mark_done(1);
        manager.mark_done(3);
        assert_eq!(manager.count_done(), 2);
    }

    #[test]
    fn test_get_task() {
        let mut manager = TaskManager::new_empty("test.json");
        manager.add_task("Étudier".to_string());
        let task = manager.get_task(1);
        assert!(task.is_some());
        assert_eq!(task.unwrap().title, "Étudier");
    }

    #[test]
    fn test_add_with_due_date() {
        let mut manager = TaskManager::new_empty("test.json");
        let id = manager.add_task_with_due_date("Réviser".to_string(), "2025-12-20".to_string());
        let task = manager.get_task(id).unwrap();
        assert_eq!(task.due_date, Some("2025-12-20".to_string()));
    }

    #[test]
    fn test_empty_manager() {
        let manager = TaskManager::new_empty("test.json");
        assert_eq!(manager.count_tasks(), 0);
        assert_eq!(manager.count_done(), 0);
    }
}
