# Gestionnaire de Tâches CLI - Concepts Rust Expliqués

Ce projet couvre les concepts fondamentaux de Rust de manière progressive. Voici comment ils sont utilisés :

## Phase 1 : Fondamentaux du CLI

### Parsing d'arguments
```rust
let args: Vec<String> = std::env::args().collect();
```
- Collecte tous les arguments de la ligne de commande
- Les convertit en `Vec<String>` pour faciliter le traitement

### Gestion en mémoire
```rust
if args.len() < 2 {
    print_help();
    return;
}
```
- Vérification simple du nombre d'arguments
- Pas de persistance au démarrage (sera ajoutée en Phase 2)

### Ownership & Borrowing
```rust
let command = &args[1];  // Emprunt immutable
match command.as_str() {
    "add" => { ... }
}
```
- `&args[1]` : emprunte la valeur sans prendre possession
- `.as_str()` : emprunte une référence à la chaîne

---

## Phase 2 : Structures et Persistance

### Struct Task
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Task {
    id: u32,
    title: String,
    done: bool,
    created_at: String,
    due_date: Option<String>,
}
```

**Concepts utilisés :**
- **Ownership** : Chaque `Task` possède ses données (titre, date)
- **Option<T>** : Gère les cas où une date d'échéance peut ne pas exister
- **Traits dérivés** :
  - `Debug` : permet l'affichage avec `{:?}`
  - `Clone` : permet la copie profonde
  - `Serialize/Deserialize` : pour JSON

### Méthode Builder Pattern
```rust
impl Task {
    fn new(id: u32, title: String) -> Self {
        Task { /* ... */ }
    }

    fn with_due_date(mut self, due_date: String) -> Self {
        self.due_date = Some(due_date);
        self
    }
}

// Utilisation
let task = Task::new(1, "Étudier".to_string())
    .with_due_date("2025-12-15".to_string());
```

**Pattern utilisé :**
- `mut self` : prend possession et peut modifier l'objet
- Retourne `self` pour permettre le chaînage

### Gestion d'Erreurs avec Result
```rust
fn save(&self) -> io::Result<()> {
    let json = serde_json::to_string_pretty(&self.tasks)?;
    let mut file = fs::File::create(&self.file_path)?;
    file.write_all(json.as_bytes())?;
    Ok(())
}
```

**Concepts :**
- `io::Result<()>` : retourne soit `Ok(())` soit une `Err`
- `?` opérateur : raccourci pour la propagation d'erreur
  - Si une opération échoue, la fonction retourne l'erreur immédiatement

### Persistance JSON
```rust
let tasks = match fs::read_to_string(file_path) {
    Ok(content) => {
        match serde_json::from_str(&content) {
            Ok(tasks) => tasks,
            Err(_) => Vec::new(),
        }
    }
    Err(_) => Vec::new(),
};
```

**Concepts :**
- Imbrication de `match` pour gérer plusieurs cas d'erreur
- Fallback gracieux (retourne un Vec vide si le fichier n'existe pas)

---

## Phase 3 : Robustesse et Ergonomie

### Gestion avancée de Result
```rust
let id = match args[2].parse::<u32>() {
    Ok(id) => id,
    Err(_) => {
        eprintln!("Erreur : l'ID doit être un nombre.");
        return;
    }
};
```

**Concepts :**
- `parse::<T>()` : conversion de type avec Result
- Gestion explicite des erreurs avant utilisation

### Emprunt mutable
```rust
fn mark_done(&mut self, id: u32) -> bool {
    if let Some(task) = self.tasks.iter_mut().find(|t| t.id == id) {
        task.done = true;
        true
    } else {
        false
    }
}
```

**Concepts :**
- `&mut self` : emprunte le gestionnaire de manière mutable
- `iter_mut()` : itérateur mutable pour modifier les tâches
- `if let Some(...)` : déstructuration de Option

### Pattern Matching puissant
```rust
match command.as_str() {
    "add" => { /* ... */ }
    "list" => { /* ... */ }
    "done" => { /* ... */ }
    _ => { eprintln!("Commande inconnue"); }
}
```

**Concepts :**
- Pattern matching exhaustif
- `_` : cas par défaut (fourre-tout)

---

## Phase 4 : Fonctions Avancées

### Dates avec Chrono
```rust
use chrono::Local;

let created_at = Local::now().format("%Y-%m-%d %H:%M").to_string();
```

**Concepts :**
- Gestion des dates native en Rust
- Format personnalisé des dates

### Colorisation avec Colored
```rust
use colored::Colorize;

println!("{}", "Succès !".green());
println!("{}", "Erreur !".red());
```

**Concepts :**
- Ajout de styles au texte via traits
- Amélioration de l'UX sans complexité

### Export CSV et Markdown
```rust
fn export_csv(&self, file_path: &str) -> io::Result<()> {
    let mut file = fs::File::create(file_path)?;
    writeln!(file, "ID,Titre,Fait,Créé le,Échéance")?;

    for task in &self.tasks {
        writeln!(file, "{},{},{}", task.id, task.title, task.done)?;
    }
    Ok(())
}
```

**Concepts :**
- Itération sur les références (`&self.tasks`)
- `writeln!` pour écrire dans un fichier
- `?` pour la propagation d'erreur

---

## Tests Unitaires

### Structure des tests
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_task() {
        let mut manager = TaskManager::new_empty("test.json");
        let id = manager.add_task("Tâche".to_string());
        assert_eq!(id, 1);
    }
}
```

**Concepts :**
- `#[cfg(test)]` : module compilé uniquement en mode test
- `#[test]` : marque une fonction comme test
- `assert_eq!` : assertion d'égalité
- Isolation des tests (chacun crée son propre manager)

### Exécution
```bash
cargo test
```

---

## Crates Utilisées

| Crate | Usage | Concept |
|-------|-------|---------|
| `serde` | Sérialisation de données | Traits et dérivés |
| `serde_json` | Persistence JSON | Format de données |
| `chrono` | Gestion des dates | Crates externes |
| `colored` | Texte coloré | Traits (Colorize) |
| `clap` | (optionnel) Parsing CLI avancé | À explorer |

---

## Concepts Clés à Retenir

### 1. Ownership (Propriété)
- Une valeur a un seul propriétaire à la fois
- Le transfert de propriété s'appelle "move"
- Les emprunts (`&T`, `&mut T`) permettent l'accès sans propriété

### 2. Borrowing (Emprunt)
- `&T` : emprunt immutable (plusieurs possibles)
- `&mut T` : emprunt mutable (un seul possible)

### 3. Lifetimes
- Gérées automatiquement pour les emprunts simples
- `'a` : durée de vie explicite quand nécessaire

### 4. Error Handling
- `Result<T, E>` : succès ou erreur
- `Option<T>` : présence ou absence de valeur
- `?` : propagation d'erreur

### 5. Pattern Matching
- `match` : très puissant pour les énums et options
- `if let` : raccourci pour patterns simples

### 6. Traits
- Contrats que les types implémentent
- Dérivables : `Debug`, `Clone`, `Serialize`, etc.
- Utiles pour la généricité et l'abstraction

---

## Commandes Utiles

```bash
# Compiler le projet
cargo build

# Compiler et exécuter
cargo run -- <commande>

# Lancer les tests
cargo test

# Afficher la documentation
cargo doc --open

# Vérifier le code sans compiler
cargo check

# Formatter le code
cargo fmt
```

---

## Structure du Projet

```
TP1/
├── Cargo.toml          # Dépendances et métadonnées
├── src/
│   ├── main.rs         # Logique CLI et point d'entrée
│   └── lib.rs          # Code réutilisable et tests
└── tasks.json          # Persistence (créé à la première exécution)
```

---

## Améliorations Futures

- [ ] Utiliser `clap` pour un CLI plus robuste
- [ ] Ajouter une validation de format de date
- [ ] Implémenter un système de catégories
- [ ] Ajouter une base de données (SQLite)
- [ ] Créer un interface interactive (TUI)
