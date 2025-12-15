mod task;
mod manager;
mod commands;
mod interactive;

use manager::TaskManager;
use commands::execute_command;
use interactive::interactive_mode;
use colored::Colorize;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let mut manager = match TaskManager::new("tasks.json") {
        Ok(m) => m,
        Err(_) => {
            eprintln!("{}", "Erreur : impossible de charger les tâches.".red());
            return;
        }
    };

    // Pas d'arguments : mode interactif
    if args.len() < 2 {
        interactive_mode(&mut manager);
        return;
    }

    // Mode CLI : traiter les arguments
    let cli_args: Vec<&str> = args.iter().skip(1).map(|s| s.as_str()).collect();
    execute_command(&mut manager, cli_args);
}
