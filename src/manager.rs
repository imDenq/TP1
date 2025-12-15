use std::fs;
use std::io::{self, Write};
use colored::Colorize;
use crate::task::Task;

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

    pub fn list_tasks(&self) {
        if self.tasks.is_empty() {
            println!("{}", "Aucune tâche. Commencez en ajoutant une !".italic());
            return;
        }

        println!("\n{}", "=== Vos tâches ===".bold().cyan());
        for task in &self.tasks {
            let status = if task.done {
                "[✓]".green()
            } else {
                "[ ]".yellow()
            };

            let due_info = match &task.due_date {
                Some(date) => format!(" (échéance: {})", date).dimmed().to_string(),
                None => String::new(),
            };

            println!(
                "{} {} - {}{}",
                status,
                task.id.to_string().bright_black(),
                task.title,
                due_info
            );
        }
        println!();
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

    pub fn export_csv(&self, file_path: &str) -> io::Result<()> {
        let mut file = fs::File::create(file_path)?;
        writeln!(file, "ID,Titre,Fait,Créé le,Échéance")?;

        for task in &self.tasks {
            let done_str = if task.done { "Oui" } else { "Non" };
            let due = task.due_date.as_deref().unwrap_or("");
            writeln!(
                file,
                "{},{},{},{},{}",
                task.id, task.title, done_str, task.created_at, due
            )?;
        }
        Ok(())
    }

    pub fn export_markdown(&self, file_path: &str) -> io::Result<()> {
        let mut file = fs::File::create(file_path)?;
        writeln!(file, "# Mes tâches\n")?;

        for task in &self.tasks {
            let checkbox = if task.done { "[x]" } else { "[ ]" };
            let due_info = match &task.due_date {
                Some(date) => format!(" (échéance: {})", date),
                None => String::new(),
            };

            writeln!(file, "{} {} {}{}", checkbox, task.id, task.title, due_info)?;
        }
        Ok(())
    }
}
