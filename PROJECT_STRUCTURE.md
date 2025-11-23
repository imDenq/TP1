# Structure du Projet - Gestionnaire de Tâches CLI

## Vue d'ensemble

```
TP1/
├── Cargo.toml              # Dépendances et métadonnées
├── Cargo.lock              # Versions verrouillées
├── README.md               # Guide d'utilisation
├── CONCEPTS.md             # Explication détaillée des concepts Rust
├── EXAMPLES.md             # Scénarios d'utilisation
├── REFACTORING.md          # Guide pour utiliser Clap
├── TEST_RESULTS.md         # Résultats des tests validés
├── PROJECT_STRUCTURE.md    # Ce fichier
├── src/
│   ├── main.rs            # Point d'entrée et CLI
│   └── lib.rs             # Code réutilisable et tests
├── tasks.json             # Données persistantes (créé au 1er lancement)
├── demo.csv               # Export CSV (créé au test)
├── demo.md                # Export Markdown (créé au test)
├── .gitignore             # Fichiers ignorés par Git
├── .idea/                 # Configuration IntelliJ/Rust Rover
├── target/                # Binaires compilés (généré)
│   ├── debug/
│   ├── release/
│   └── ...
└── .git/                  # Historique Git
```

---

## Fichiers de Code Source

### 1. `src/main.rs` (~400 lignes)

**Responsabilité:** Interface CLI et logique métier

**Structure:**
```rust
// Imports et use statements
use std::fs;
use std::io::{self, Write};
use serde::{Deserialize, Serialize};
use chrono::Local;
use colored::Colorize;

// Task struct (redéfinie depuis lib.rs pour demo)
struct Task { ... }

// TaskManager struct
struct TaskManager { ... }

// TaskManager impl
impl TaskManager {
    fn new(...) -> io::Result<Self> { ... }
    fn save(...) -> io::Result<()> { ... }
    fn add_task(...) -> u32 { ... }
    fn add_task_with_due_date(...) -> u32 { ... }
    fn list_tasks(...) { ... }
    fn mark_done(...) -> bool { ... }
    fn remove_task(...) -> bool { ... }
    fn export_csv(...) -> io::Result<()> { ... }
    fn export_markdown(...) -> io::Result<()> { ... }
}

// Fonction helper
fn print_help() { ... }

// Point d'entrée
fn main() { ... }
```

**Points clés:**
- Parsing manuel des arguments
- Gestion des 6 commandes principales
- Sortie colorée
- Gestion d'erreurs avec Result
- Persistance JSON

---

### 2. `src/lib.rs` (~150 lignes)

**Responsabilité:** Code réutilisable et tests unitaires

**Structure:**
```rust
// Imports
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
use chrono::Local;

// Struct Task (public)
pub struct Task { ... }

impl Task {
    pub fn new(...) -> Self { ... }
    pub fn with_due_date(...) -> Self { ... }
}

// Struct TaskManager (public)
pub struct TaskManager { ... }

impl TaskManager {
    pub fn new(...) -> io::Result<Self> { ... }
    pub fn new_empty(...) -> Self { ... }
    pub fn save(...) -> io::Result<()> { ... }
    pub fn add_task(...) -> u32 { ... }
    pub fn add_task_with_due_date(...) -> u32 { ... }
    pub fn mark_done(...) -> bool { ... }
    pub fn remove_task(...) -> bool { ... }
    pub fn get_task(...) -> Option<&Task> { ... }
    pub fn count_tasks(...) -> usize { ... }
    pub fn count_done(...) -> usize { ... }
}

// Tests unitaires
#[cfg(test)]
mod tests {
    // 12 tests complets
}
```

**Points clés:**
- API publique pour la réutilisation
- Constructeur `new_empty` pour les tests
- Tests isolés dans `#[cfg(test)]`
- Méthodes utilitaires (get, count)

---

## Fichiers de Configuration

### `Cargo.toml`

```toml
[package]
name = "TP1"
version = "0.1.0"
edition = "2021"

[dependencies]
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
chrono = { version = "0.4", features = ["serde"] }
clap = { version = "4.4", features = ["derive"] }
colored = "2.1"
```

**Crates utilisées:**
- `serde` : Sérialisation/déserialisation
- `serde_json` : Support JSON
- `chrono` : Gestion des dates
- `clap` : Parsing d'arguments (optionnel, avec derive)
- `colored` : Texte coloré

### `Cargo.lock`

Versions exactes des dépendances (généré automatiquement)

---

## Fichiers de Documentation

### `README.md` (~200 lignes)
- Vue d'ensemble du projet
- Installation et utilisation
- Description des 4 phases
- Architecture
- Concepts Rust abordés
- Commandes utiles

### `CONCEPTS.md` (~300 lignes)
- Explications détaillées des concepts Rust
- Exemples de code avec annotations
- Structure des tests
- Crates utilisées
- Améliorations futures

### `EXAMPLES.md` (~400 lignes)
- Scénarios d'utilisation réalistes
- Fichiers générés
- Cas d'usage spécifiques
- Scripts d'automatisation
- Limitations actuelles

### `REFACTORING.md` (~300 lignes)
- Guide pour utiliser Clap
- Comparaison avant/après
- Concepts avancés de Clap
- Étapes de migration
- Quand utiliser Clap

### `TEST_RESULTS.md` (~350 lignes)
- Résultats des 8 suites de tests
- Vérifications fonctionnelles
- Vérifications de concepts Rust
- Performance
- Conclusion

### `PROJECT_STRUCTURE.md` (ce fichier)
- Aperçu de la structure
- Description de chaque fichier
- Organisation du code
- Guide de lecture

---

## Fichiers de Données

### `tasks.json`
```json
[
  {
    "id": 1,
    "title": "Tâche 1",
    "done": false,
    "created_at": "2025-11-23 16:15",
    "due_date": null
  },
  ...
]
```

**Généré par:** `cargo run -- add "..."`
**Format:** JSON
**Usage:** Persistance des tâches

### `demo.csv`
```csv
ID,Titre,Fait,Créé le,Échéance
1,Tâche 1,Non,2025-11-23 16:15,
...
```

**Généré par:** `cargo run -- export-csv demo.csv`
**Format:** CSV
**Usage:** Export pour tableurs

### `demo.md`
```markdown
# Mes tâches

[ ] 1 Tâche 1
...
```

**Généré par:** `cargo run -- export-md demo.md`
**Format:** Markdown
**Usage:** Export pour wikis/docs

---

## Flux de Développement

### 1. Compilation
```bash
cargo build          # Debug
cargo build --release # Optimisé
cargo check          # Sans compiler
```

### 2. Exécution
```bash
cargo run -- <args>
cargo run --quiet -- <args>  # Sans warnings
```

### 3. Tests
```bash
cargo test           # Tous les tests
cargo test --lib    # Tests lib.rs
cargo test main --   # Tests main.rs
```

### 4. Qualité
```bash
cargo clippy        # Linter
cargo fmt           # Formatter
cargo doc --open    # Documentation
```

---

## Organisation du Code

### Par Responsabilité

| Fichier | Responsabilité |
|---------|-----------------|
| `main.rs` | CLI, parsing, logique métier |
| `lib.rs` | Structures réutilisables, tests |
| `Cargo.toml` | Dépendances, métadonnées |

### Par Couche

```
CLI (main.rs)
    ↓
TaskManager (lib.rs)
    ↓
Fichiers (tasks.json)
```

### Par Concept Rust

| Concept | Localisation |
|---------|--------------|
| **Structs** | Task, TaskManager |
| **Traits** | Serialize, Deserialize, Clone, Debug |
| **Enums** | Option<String> |
| **Result** | Gestion d'erreurs I/O |
| **Pattern Matching** | match command |
| **Borrowing** | &self, &mut self |
| **Ownership** | Vec<Task> |

---

## Dépendances du Projet

```
TP1
├── serde 1.0
│   └── Serialization framework
├── serde_json 1.0
│   └── JSON support
├── chrono 0.4
│   └── DateTime handling
├── clap 4.4
│   └── CLI parsing (derive)
└── colored 2.1
    └── Terminal colors
```

Taille totale : ~2.5 MB (debug) / ~1.2 MB (release)

---

## Points d'Entrée du Projet

### Pour les Débutants
1. Lire `README.md` pour l'aperçu
2. Essayer les commandes basiques
3. Lire `CONCEPTS.md` pour comprendre le code
4. Explorer `src/main.rs` et `src/lib.rs`

### Pour les Revenus
1. Consulter `CONCEPTS.md` pour les concepts avancés
2. Examiner les tests dans `src/lib.rs`
3. Consulter `REFACTORING.md` pour les améliorations
4. Essayer les modifications

### Pour les Tests
1. Voir `TEST_RESULTS.md` pour les résultats
2. Lancer `cargo test` pour exécuter
3. Consulter `EXAMPLES.md` pour les scénarios

---

## Modules et Imports

### main.rs

```rust
use std::fs;                    // File system
use std::io::{self, Write};     // I/O
use serde::{Deserialize, Serialize};  // Serialization
use chrono::Local;              // DateTime
use colored::Colorize;          // Terminal colors
```

### lib.rs

```rust
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
use chrono::Local;
```

---

## Taille du Projet

```
src/main.rs     : ~400 lignes
src/lib.rs      : ~150 lignes
Total code      : ~550 lignes

README.md       : ~200 lignes
CONCEPTS.md     : ~300 lignes
EXAMPLES.md     : ~400 lignes
REFACTORING.md  : ~300 lignes
TEST_RESULTS.md : ~350 lignes
Total docs      : ~1550 lignes
```

**Ratio Documentation:Code = 2.8:1**

Très bien documenté pour l'apprentissage !

---

## Structure des Tests

```
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_xxx() { ... }
}

Running: cargo test
Result: 12 passed, 0 failed
Coverage:
  - Task creation
  - Task management
  - Error handling
  - Edge cases
```

---

## Variables d'Environnement

Aucune variable d'environnement requise actuellement.

Les améliorations futures pourraient ajouter :
- `TASKS_FILE` : Chemin du fichier de données
- `RUST_LOG` : Niveau de log

---

## Configuration Git

### .gitignore

```
/target/
Cargo.lock
.idea/
*.rs.bk
```

### Commits importants

```
Initial commit: Hello World
Phase 1: CLI parsing
Phase 2: Task structures
Phase 3: Error handling
Phase 4: Advanced features
Documentation: Concepts and examples
```

---

## Performance et Optimisations

### Debug Build
- Compilation rapide (~2-3s)
- Exécution plus lente (~0.1s par commande)
- Utile pour le développement

### Release Build
```bash
cargo build --release
./target/release/TP1 add "Tâche"
# Exécution < 10ms (sans compilation)
```

### Optimisations Possibles
- Utiliser HashMap au lieu de Vec pour O(1) lookup
- Lazy-loading du fichier JSON
- Caching des résultats
- Parallel processing

---

## Architecture du Projet

```
Input (CLI Args)
    ↓
Parsing (std::env::args)
    ↓
Command Matching
    ↓
TaskManager Operations
    ↓
File I/O (JSON)
    ↓
Output (Colorized)
```

---

## Points Clés d'Apprentissage par Fichier

### main.rs - Apprendre
- Comment structurer un CLI
- Parsing manuel d'arguments
- Gestion d'erreurs en cascade
- Pattern matching avancé
- Colorisation de la sortie

### lib.rs - Apprendre
- Comment créer une API réutilisable
- Structure des tests en Rust
- Builder pattern (with_due_date)
- Assertions unitaires
- Isolation des tests

### Cargo.toml - Apprendre
- Déclaration des dépendances
- Features optionnelles
- Métadonnées du projet

---

## Checklist de Compréhension

- [ ] J'ai lu README.md
- [ ] J'ai exécuté les commandes basiques
- [ ] J'ai compris les concepts dans CONCEPTS.md
- [ ] J'ai examiné le code dans main.rs
- [ ] J'ai examiné les tests dans lib.rs
- [ ] J'ai lancé cargo test
- [ ] J'ai consulté les exemples dans EXAMPLES.md
- [ ] Je comprends le flux de données
- [ ] Je pourrais ajouter une nouvelle commande
- [ ] Je pourrais refactoriser avec Clap

---

## Prochaines Étapes

### Court Terme
1. Exécuter toutes les commandes
2. Étudier le code ligne par ligne
3. Modifier les messages (pour personn)
4. Ajouter une nouvelle commande simple

### Moyen Terme
1. Refactoriser avec Clap
2. Ajouter des priorités
3. Implémenter des catégories
4. Ajouter une recherche

### Long Terme
1. Ajouter une base de données
2. Créer une interface graphique
3. Synchronisation cloud
4. Tests d'intégration

---

**Généré le:** 2025-11-23
**Pour:** Projet d'apprentissage Rust
**Niveau:** Débutant à Intermédiaire
