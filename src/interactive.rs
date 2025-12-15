use std::io::{self, Write};
use colored::Colorize;
use crate::manager::TaskManager;
use crate::commands::{print_help, execute_command};

pub fn interactive_mode(manager: &mut TaskManager) {
    println!("{}", "Tasklist ".bold().cyan());
    print_help();

    loop {
        print!("{}", "$ ".bold().green());
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            break;
        }

        let input = input.trim();
        if input.is_empty() {
            continue;
        }

        let args: Vec<&str> = input.split_whitespace().collect();
        if !execute_command(manager, args) {
            println!("{}", "Au revoir !".yellow());
            break;
        }
    }
}
