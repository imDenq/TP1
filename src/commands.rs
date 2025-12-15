use colored::Colorize;
use crate::manager::TaskManager;

pub fn print_help() {
    println!(
        "{}",
        "╔════════════════════════════════════════════════════════════════╗"
            .bright_black()
    );
    println!(
        "{}",
        "║           Gestionnaire de tâches CLI - Mode d'emploi           ║"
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
    println!(
        "  {} {}",
        "exit".green().bold(),
        "Quitter le mode interactif"
    );
    println!();
}

pub fn execute_command(manager: &mut TaskManager, args: Vec<&str>) -> bool {
    if args.is_empty() {
        return true;
    }

    let command = args[0];

    match command {
        "add" => {
            if args.len() < 2 {
                eprintln!("{}", "Erreur : 'add' nécessite un titre.".red());
                return true;
            }

            let title = args[1].to_string();
            let due_date = if args.len() > 2 {
                Some(args[2].to_string())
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
                return true;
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
            if args.len() < 2 {
                eprintln!("{}", "Erreur : 'done' nécessite un ID.".red());
                return true;
            }

            let id = match args[1].parse::<u32>() {
                Ok(id) => id,
                Err(_) => {
                    eprintln!("{}", "Erreur : l'ID doit être un nombre.".red());
                    return true;
                }
            };

            if manager.mark_done(id) {
                if let Err(e) = manager.save() {
                    eprintln!("{}", format!("Erreur lors de la sauvegarde : {}", e).red());
                    return true;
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
            if args.len() < 2 {
                eprintln!("{}", "Erreur : 'remove' nécessite un ID.".red());
                return true;
            }

            let id = match args[1].parse::<u32>() {
                Ok(id) => id,
                Err(_) => {
                    eprintln!("{}", "Erreur : l'ID doit être un nombre.".red());
                    return true;
                }
            };

            if manager.remove_task(id) {
                if let Err(e) = manager.save() {
                    eprintln!("{}", format!("Erreur lors de la sauvegarde : {}", e).red());
                    return true;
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
            if args.len() < 2 {
                eprintln!("{}", "Erreur : 'export-csv' nécessite un nom de fichier.".red());
                return true;
            }

            match manager.export_csv(args[1]) {
                Ok(_) => {
                    println!(
                        "{}",
                        format!("✓ Tâches exportées en CSV : {}", args[1]).green()
                    );
                }
                Err(e) => {
                    eprintln!("{}", format!("Erreur lors de l'export : {}", e).red());
                }
            }
        }

        "export-md" => {
            if args.len() < 2 {
                eprintln!("{}", "Erreur : 'export-md' nécessite un nom de fichier.".red());
                return true;
            }

            match manager.export_markdown(args[1]) {
                Ok(_) => {
                    println!(
                        "{}",
                        format!("✓ Tâches exportées en Markdown : {}", args[1]).green()
                    );
                }
                Err(e) => {
                    eprintln!("{}", format!("Erreur lors de l'export : {}", e).red());
                }
            }
        }

        "help" => {
            print_help();
            return true;
        }

        "exit" => {
            return false;
        }

        _ => {
            eprintln!(
                "{}",
                format!("Erreur : commande inconnue '{}'. Tapez 'help' pour l'aide.", command)
                    .red()
            );
        }
    }

    true
}
