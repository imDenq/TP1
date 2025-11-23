use std::fs;
use std::io::{self, Write};
use serde::{Deserialize, Serialize};
use chrono::Local;
use colored::Colorize;

// ============================================================================
// PHASE 2 & 3 : Struct Task et gestion des données
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Task {
    id: u32,
    title: String,
    done: bool,
    created_at: String,
    due_date: Option<String>,
}

impl Task {
    fn new(id: u32, title: String) -> Self {
        Task {
            id,
            title,
            done: false,
            created_at: Local::now().format("%Y-%m-%d %H:%M").to_string(),
            due_date: None,
        }
    }

    fn with_due_date(mut self, due_date: String) -> Self {
        self.due_date = Some(due_date);
        self
    }
}

// ============================================================================
// Gestionnaire de tâches avec persistance JSON
// ============================================================================

struct TaskManager {
    tasks: Vec<Task>,
    file_path: String,
}

impl TaskManager {
    fn new(file_path: &str) -> io::Result<Self> {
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

    fn save(&self) -> io::Result<()> {
        let json = serde_json::to_string_pretty(&self.tasks)?;
        let mut file = fs::File::create(&self.file_path)?;
        file.write_all(json.as_bytes())?;
        Ok(())
    }

    fn add_task(&mut self, title: String) -> u32 {
        let new_id = self.tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        let task = Task::new(new_id, title);
        self.tasks.push(task);
        new_id
    }

    fn add_task_with_due_date(&mut self, title: String, due_date: String) -> u32 {
        let new_id = self.tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        let task = Task::new(new_id, title).with_due_date(due_date);
        self.tasks.push(task);
        new_id
    }

    fn list_tasks(&self) {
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

    fn mark_done(&mut self, id: u32) -> bool {
        if let Some(task) = self.tasks.iter_mut().find(|t| t.id == id) {
            task.done = true;
            true
        } else {
            false
        }
    }

    fn remove_task(&mut self, id: u32) -> bool {
        let initial_len = self.tasks.len();
        self.tasks.retain(|t| t.id != id);
        self.tasks.len() < initial_len
    }

    fn export_csv(&self, file_path: &str) -> io::Result<()> {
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

    fn export_markdown(&self, file_path: &str) -> io::Result<()> {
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

// ============================================================================
// PHASE 1 : Parsing et affichage des commandes
// ============================================================================

fn print_help() {
    println!(
        "{}",
        "╔════════════════════════════════════════════════════════════════╗"
            .bright_black()
    );
    println!(
        "{}",
        "║           Gestionnaire de tâches CLI - Mode d'emploi          ║"
            .bright_black()
    );
    println!(
        "{}",
        "╚════════════════════════════════════════════════════════════════╝"
            .bright_black()
    );

    println!("\n{}", "Commandes disponibles :".bold().cyan());
    println!(
        "  {} {}",
        "add <titre>".green().bold(),
        "Ajouter une tâche"
    );
    println!(
        "  {} {}",
        "add <titre> <date>".green().bold(),
        "Ajouter une tâche avec date (YYYY-MM-DD)"
    );
    println!(
        "  {} {}",
        "list".green().bold(),
        "Afficher toutes les tâches"
    );
    println!(
        "  {} {}",
        "done <id>".green().bold(),
        "Marquer une tâche comme terminée"
    );
    println!(
        "  {} {}",
        "remove <id>".green().bold(),
        "Supprimer une tâche"
    );
    println!(
        "  {} {}",
        "export-csv <fichier>".green().bold(),
        "Exporter en CSV"
    );
    println!(
        "  {} {}",
        "export-md <fichier>".green().bold(),
        "Exporter en Markdown"
    );
    println!(
        "  {} {}",
        "help".green().bold(),
        "Afficher ce message"
    );
    println!();
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let mut manager = match TaskManager::new("tasks.json") {
        Ok(m) => m,
        Err(_) => {
            eprintln!("{}", "Erreur : impossible de charger les tâches.".red());
            return;
        }
    };

    // Pas d'arguments : afficher l'aide
    if args.len() < 2 {
        print_help();
        return;
    }

    let command = &args[1];

    match command.as_str() {
        "add" => {
            if args.len() < 3 {
                eprintln!("{}", "Erreur : 'add' nécessite un titre.".red());
                return;
            }

            let title = args[2].clone();
            let due_date = if args.len() > 3 {
                Some(args[3].clone())
            } else {
                None
            };

            let id = if let Some(date) = due_date {
                manager.add_task_with_due_date(title.clone(), date)
            } else {
                manager.add_task(title.clone())
            };

            if let Err(e) = manager.save() {
                eprintln!("{}", format!("Erreur lors de la sauvegarde : {}", e).red());
                return;
            }

            println!(
                "{}",
                format!("✓ Tâche #{} ajoutée : {}", id, title).green()
            );
        }

        "list" => {
            manager.list_tasks();
        }

        "done" => {
            if args.len() < 3 {
                eprintln!(
                    "{}",
                    "Erreur : 'done' nécessite un ID.".red()
                );
                return;
            }

            let id = match args[2].parse::<u32>() {
                Ok(id) => id,
                Err(_) => {
                    eprintln!(
                        "{}",
                        "Erreur : l'ID doit être un nombre.".red()
                    );
                    return;
                }
            };

            if manager.mark_done(id) {
                if let Err(e) = manager.save() {
                    eprintln!("{}", format!("Erreur lors de la sauvegarde : {}", e).red());
                    return;
                }
                println!("{}", format!("✓ Tâche #{} marquée comme terminée", id).green());
            } else {
                eprintln!(
                    "{}",
                    format!("Erreur : tâche #{} introuvable.", id).red()
                );
            }
        }

        "remove" => {
            if args.len() < 3 {
                eprintln!(
                    "{}",
                    "Erreur : 'remove' nécessite un ID.".red()
                );
                return;
            }

            let id = match args[2].parse::<u32>() {
                Ok(id) => id,
                Err(_) => {
                    eprintln!(
                        "{}",
                        "Erreur : l'ID doit être un nombre.".red()
                    );
                    return;
                }
            };

            if manager.remove_task(id) {
                if let Err(e) = manager.save() {
                    eprintln!("{}", format!("Erreur lors de la sauvegarde : {}", e).red());
                    return;
                }
                println!("{}", format!("✓ Tâche #{} supprimée", id).green());
            } else {
                eprintln!(
                    "{}",
                    format!("Erreur : tâche #{} introuvable.", id).red()
                );
            }
        }

        "export-csv" => {
            if args.len() < 3 {
                eprintln!(
                    "{}",
                    "Erreur : 'export-csv' nécessite un nom de fichier.".red()
                );
                return;
            }

            match manager.export_csv(&args[2]) {
                Ok(_) => {
                    println!(
                        "{}",
                        format!("✓ Tâches exportées en CSV : {}", args[2]).green()
                    );
                }
                Err(e) => {
                    eprintln!("{}", format!("Erreur lors de l'export : {}", e).red());
                }
            }
        }

        "export-md" => {
            if args.len() < 3 {
                eprintln!(
                    "{}",
                    "Erreur : 'export-md' nécessite un nom de fichier.".red()
                );
                return;
            }

            match manager.export_markdown(&args[2]) {
                Ok(_) => {
                    println!(
                        "{}",
                        format!("✓ Tâches exportées en Markdown : {}", args[2]).green()
                    );
                }
                Err(e) => {
                    eprintln!("{}", format!("Erreur lors de l'export : {}", e).red());
                }
            }
        }

        "help" => {
            print_help();
        }

        _ => {
            eprintln!(
                "{}",
                format!("Erreur : commande inconnue '{}'. Tapez 'help' pour l'aide.", command)
                    .red()
            );
        }
    }
}
