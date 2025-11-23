# Refactorisation avec Clap - Guide Pratique

Ce document montre comment améliorer le CLI avec `clap`, une crate populaire pour le parsing d'arguments en Rust.

## Pourquoi Clap ?

Actuellement, nous utilisons du parsing manuel :
```rust
let command = &args[1];
match command.as_str() {
    "add" => { /* vérifier args.len() > 2 */ }
    "done" => { /* parser l'ID manuellement */ }
}
```

**Problèmes :**
- Code répétitif pour vérifier les arguments
- Messages d'erreur non cohérents
- Pas de `--help` automatique
- Pas de validation intégrée

**Solution : Clap**
- Définir les commandes une seule fois
- Validation automatique
- `--help` généré automatiquement
- Messages d'erreur cohérents

## Exemple : Refactorisation avec Clap

### Structure avec Clap

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "Todo")]
#[command(about = "Gestionnaire de tâches CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Ajouter une tâche
    Add {
        /// Titre de la tâche
        #[arg(value_name = "TITRE")]
        titre: String,

        /// Date d'échéance optionnelle (YYYY-MM-DD)
        #[arg(value_name = "DATE")]
        due_date: Option<String>,
    },

    /// Afficher toutes les tâches
    List,

    /// Marquer une tâche comme terminée
    Done {
        /// ID de la tâche
        #[arg(value_name = "ID")]
        id: u32,
    },

    /// Supprimer une tâche
    Remove {
        /// ID de la tâche
        #[arg(value_name = "ID")]
        id: u32,
    },

    /// Exporter les tâches
    Export {
        /// Format d'export (csv ou md)
        #[arg(value_name = "FORMAT")]
        format: String,

        /// Nom du fichier
        #[arg(value_name = "FICHIER")]
        filename: String,
    },
}

fn main() {
    let cli = Cli::parse();

    let mut manager = match TaskManager::new("tasks.json") {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Erreur : {}", e);
            return;
        }
    };

    match cli.command {
        Commands::Add { titre, due_date } => {
            let id = if let Some(date) = due_date {
                manager.add_task_with_due_date(titre.clone(), date)
            } else {
                manager.add_task(titre.clone())
            };

            if let Err(e) = manager.save() {
                eprintln!("Erreur lors de la sauvegarde : {}", e);
                return;
            }

            println!("✓ Tâche #{} ajoutée : {}", id, titre);
        }

        Commands::List => {
            manager.list_tasks();
        }

        Commands::Done { id } => {
            if manager.mark_done(id) {
                if let Err(e) = manager.save() {
                    eprintln!("Erreur lors de la sauvegarde : {}", e);
                    return;
                }
                println!("✓ Tâche #{} marquée comme terminée", id);
            } else {
                eprintln!("Erreur : tâche #{} introuvable.", id);
            }
        }

        Commands::Remove { id } => {
            if manager.remove_task(id) {
                if let Err(e) = manager.save() {
                    eprintln!("Erreur lors de la sauvegarde : {}", e);
                    return;
                }
                println!("✓ Tâche #{} supprimée", id);
            } else {
                eprintln!("Erreur : tâche #{} introuvable.", id);
            }
        }

        Commands::Export { format, filename } => {
            let result = match format.as_str() {
                "csv" => manager.export_csv(&filename),
                "md" => manager.export_markdown(&filename),
                _ => {
                    eprintln!("Format inconnu. Utilisez 'csv' ou 'md'.");
                    return;
                }
            };

            match result {
                Ok(_) => println!("✓ Export réussi : {}", filename),
                Err(e) => eprintln!("Erreur : {}", e),
            }
        }
    }
}
```

## Avantages de Cette Refactorisation

### Avant (parsing manuel)
```bash
$ cargo run -- add
Erreur : 'add' nécessite un titre.

$ cargo run -- add "Ma tâche"
✓ Tâche #1 ajoutée
```

### Après (avec Clap)
```bash
$ cargo run -- add
error: the following required arguments were not provided:
  <TITRE>

USAGE:
    TP1 add <TITRE> [DATE]

For more information try --help

$ cargo run -- --help
Gestionnaire de tâches CLI

USAGE:
    TP1 <COMMAND>

COMMANDS:
  add       Ajouter une tâche
  list      Afficher toutes les tâches
  done      Marquer une tâche comme terminée
  remove    Supprimer une tâche
  export    Exporter les tâches
  help      Print this message or the help of a given subcommand(s)
```

## Concepts Avancés avec Clap

### 1. Validation personnalisée
```rust
#[derive(Parser)]
struct Cli {
    #[arg(value_parser = clap::value_parser!(u32).range(1..))]
    id: u32,  // Assure que l'ID est > 0
}
```

### 2. Conflicting arguments
```rust
#[derive(Parser)]
struct Cli {
    #[arg(short, long, conflicts_with = "remove")]
    done: bool,

    #[arg(short, long, conflicts_with = "done")]
    remove: bool,
}
```

### 3. Default values
```rust
#[derive(Parser)]
struct Cli {
    #[arg(long, default_value = "tasks.json")]
    file: String,
}
```

### 4. Environment variables
```rust
#[derive(Parser)]
struct Cli {
    #[arg(env = "TASKS_FILE")]
    file: String,
}
```

## Étapes pour Refactoriser

1. **Identifier la structure CLI** : Commandes et sous-commandes
2. **Définir les enums** : Commands et Subcommands
3. **Annoter avec derive macros** : #[derive(Parser)]
4. **Ajouter la documentation** : utilisée pour --help
5. **Tester la validation** : Clap gère les erreurs
6. **Supprimer le code de validation manuel**

## Comparaison : Avant vs Après

| Aspect | Avant | Après |
|--------|-------|-------|
| **Lignes de parsing** | 80+ | 20+ |
| **Validation** | Manuelle | Automatique |
| **Messages d'erreur** | Personnalisés | Standardisés |
| **Documentation** | Manuelle | Générée |
| **Sous-commandes** | Peu ergonomiques | Natives |
| **Valeurs par défaut** | Non supportées | Oui |

## Migration Progressive

Vous pouvez refactoriser progressivement :

1. Garder `main()` actuelle pour la logique métier
2. Ajouter clap pour le parsing
3. Adapter le matching des commandes
4. Tester chaque étape

## Code Complet (main_clap.rs)

À ajouter en tant que variant expérimental. Vous garderiez :
- `src/lib.rs` inchangé
- `src/main.rs` original
- `src/main_clap.rs` nouveau (refactorisé)

Pour tester :
```bash
# Compilation
rustc --edition 2021 src/main_clap.rs -L target/debug/deps

# Ou créer un binary alternatif dans Cargo.toml
[[bin]]
name = "todo-clap"
path = "src/main_clap.rs"
```

## Points d'Apprentissage

Cette refactorisation enseigne :

1. **Derive Macros** : Comment fonctionnent les macros `#[derive]`
2. **Enum Pattern** : Décomposer les CLI en énums
3. **Proc Macros** : Clap utilise les macros procédurales
4. **Builder Pattern** : Clap construit les structures
5. **Error Handling** : Clap gère les erreurs de parsing

## Quand Utiliser Clap ?

**Utiliser Clap si :**
- CLI avec plusieurs sous-commandes
- Besoin de validation automatique
- Vouloir une interface cohérente
- Besoin de --help automatique

**Parsing manuel si :**
- CLI très simple (1-2 commandes)
- Besoin de contrôle maximal
- Projet d'apprentissage pour les fondamentaux

## Ressources

- Documentation Clap : https://docs.rs/clap/
- Exemples : https://github.com/clap-rs/clap/tree/master/examples
- Guide complet : https://docs.rs/clap/latest/clap/_tutorial/

---

**Note :** Le projet actuel utilise le parsing manuel pour enseigner les fondamentaux de Rust. Clap serait une amélioration naturelle pour la production.
