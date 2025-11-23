# Gestionnaire de Tâches CLI en Rust

Un gestionnaire de tâches complet en ligne de commande, implémentant les concepts fondamentaux de Rust à travers 4 phases de développement progressif.

## Fonctionnalités

✅ **Ajouter** des tâches avec titre optionnel et date d'échéance
✅ **Afficher** toutes les tâches avec statut et dates
✅ **Marquer** des tâches comme terminées
✅ **Supprimer** des tâches
✅ **Exporter** en CSV et Markdown
✅ **Persistance** automatique en JSON
✅ **Interface** colorée et ergonomique
✅ **Tests** complets avec 12 tests unitaires

## Installation et Utilisation

### Prérequis
- Rust 1.70+ (installer depuis https://rustup.rs/)

### Compiler
```bash
cd TP1
cargo build --release
```

### Exécuter

Afficher l'aide :
```bash
cargo run -- help
```

Ajouter une tâche :
```bash
cargo run -- add "Faire les courses"
cargo run -- add "Étudier Rust" 2025-12-15
```

Afficher les tâches :
```bash
cargo run -- list
```

Marquer comme terminée :
```bash
cargo run -- done 1
```

Supprimer une tâche :
```bash
cargo run -- remove 2
```

Exporter :
```bash
cargo run -- export-csv tasks.csv
cargo run -- export-md tasks.md
```

## Phases du Projet

### 📍 Phase 1 : Fondamentaux CLI
- Parsing manuel des arguments avec `std::env::args()`
- Gestion en mémoire via `Vec<String>`
- Commandes basiques : add, list, done, remove

### 📍 Phase 2 : Structures et Persistance
- `struct Task` avec dérivés serde
- Sauvegarde JSON avec `serde_json`
- `TaskManager` pour la gestion centralisée
- Option<String> pour les dates optionnelles

### 📍 Phase 3 : Robustesse
- Gestion d'erreurs avec `Result<T, E>`
- Patterns de match exhaustifs
- Emprunt mutable (`&mut self`)
- Tests unitaires (12 tests)

### 📍 Phase 4 : Avancé
- Dates avec `chrono` (création automatique)
- Colorisation avec `colored`
- Export CSV et Markdown
- API publique dans `lib.rs`

## Architecture

```rust
// lib.rs - Code réutilisable
pub struct Task { ... }
pub struct TaskManager { ... }

// main.rs - Interface CLI
fn main() {
    let mut manager = TaskManager::new("tasks.json")?;
    match command.as_str() {
        "add" => { ... }
        "list" => { ... }
        ...
    }
}
```

## Concepts Rust Abordés

| Concept | Localisation | Explication |
|---------|--------------|-------------|
| **Ownership** | `Task`, `TaskManager` | Chaque struct possède ses données |
| **Borrowing** | `&self`, `&mut self` | Emprunt immutable/mutable |
| **Result<T>** | Gestion d'erreurs | Propagation avec `?` |
| **Option<T>** | `due_date` | Valeur optionnelle |
| **Pattern Matching** | `match`, `if let` | Déstructuration |
| **Traits** | Dérivés (Serialize, etc.) | Interfaces et polymorphisme |
| **Iterators** | `iter()`, `iter_mut()` | Parcours de collections |
| **Modules** | `lib.rs`, `main.rs` | Organisation du code |

## Tests

Exécuter tous les tests :
```bash
cargo test
```

Résultat :
```
running 12 tests
test tests::test_add_task ... ok
test tests::test_add_multiple_tasks ... ok
test tests::test_mark_done ... ok
test tests::test_remove_task ... ok
...
test result: ok. 12 passed; 0 failed
```

## Format des Données

### JSON (tasks.json)
```json
[
  {
    "id": 1,
    "title": "Faire les courses",
    "done": true,
    "created_at": "2025-11-23 16:12",
    "due_date": null
  },
  {
    "id": 2,
    "title": "Étudier Rust",
    "done": false,
    "created_at": "2025-11-23 16:12",
    "due_date": "2025-12-15"
  }
]
```

### CSV (export)
```
ID,Titre,Fait,Créé le,Échéance
1,Faire les courses,Oui,2025-11-23 16:12,
2,Étudier Rust,Non,2025-11-23 16:12,2025-12-15
```

### Markdown (export)
```markdown
# Mes tâches

[x] 1 Faire les courses
[ ] 2 Étudier Rust (échéance: 2025-12-15)
```

## Fichiers du Projet

```
TP1/
├── Cargo.toml          # Dépendances
├── README.md           # Ce fichier
├── CONCEPTS.md         # Explication détaillée des concepts
├── src/
│   ├── main.rs         # CLI et logique principale
│   └── lib.rs          # Code réutilisable et tests
├── tasks.json          # Données (créé au 1er lancement)
├── tasks.csv           # Export (créé après export-csv)
└── tasks.md            # Export (créé après export-md)
```

## Dépendances

```toml
[dependencies]
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
chrono = { version = "0.4", features = ["serde"] }
clap = { version = "4.4", features = ["derive"] }
colored = "2.1"
```

## Améliorations Futures

- Utiliser `clap` pour un argument parsing plus avancé
- Validation des formats de date
- Système de catégories
- Base de données SQLite
- Interface TUI (Terminal User Interface)
- Recherche et filtrage
- Synchronisation cloud

## Concepts Clés à Comprendre

### Ownership
```rust
let s = String::from("hello");
let s2 = s;  // s est "mové" vers s2
// s n'est plus utilisable
```

### Borrowing
```rust
let s = String::from("hello");
let s2 = &s;  // emprunt immutable
let s3 = &mut s;  // emprunt mutable (nécessite mut)
```

### Error Handling
```rust
fn save(&self) -> io::Result<()> {
    let file = fs::File::create("tasks.json")?;
    // ? = if let Err(e) { return Err(e); }
    Ok(())
}
```

### Option
```rust
let due_date: Option<String> = Some("2025-12-15".to_string());
if let Some(date) = due_date {
    println!("Échéance: {}", date);
}
```

## Commandes Utiles

```bash
# Build de production
cargo build --release

# Exécutable créé
./target/release/TP1

# Documentation
cargo doc --open

# Format du code
cargo fmt

# Lint
cargo clippy

# Vérifier avant build
cargo check
```

## Points d'Apprentissage

Ce projet enseigne :

1. **Syntaxe Rust** : les structures, les enums, le pattern matching
2. **Gestion mémoire** : ownership, borrowing, lifetimes
3. **Gestion d'erreurs** : Result, Option, propagation d'erreur
4. **I/O et fichiers** : lecture/écriture, sérialisation
5. **Crates externes** : comment utiliser les dépendances
6. **Tests** : structure et exécution
7. **Modules** : organisation du code (lib.rs, main.rs)
8. **CLI** : parsing d'arguments et interface utilisateur

## License

Libre d'utilisation à des fins éducatives.

---

Pour plus de détails sur les concepts Rust, consultez [CONCEPTS.md](CONCEPTS.md).
