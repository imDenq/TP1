# Démarrage Rapide - 5 Minutes

## Installation (1 min)

### Prérequis
- Rust 1.70+ : https://rustup.rs/

### Compiler
```bash
cd TP1
cargo build
```

---

## Utilisation Basique (2 min)

### Commande 1 : Ajouter une tâche
```bash
cargo run -- add "Ma première tâche"
```
Résultat :
```
✓ Tâche #1 ajoutée : Ma première tâche
```

### Commande 2 : Lister les tâches
```bash
cargo run -- list
```
Résultat :
```
=== Vos tâches ===
[ ] 1 - Ma première tâche
```

### Commande 3 : Marquer comme fait
```bash
cargo run -- done 1
```
Résultat :
```
✓ Tâche #1 marquée comme terminée
```

### Commande 4 : Vérifier l'update
```bash
cargo run -- list
```
Résultat :
```
=== Vos tâches ===
[✓] 1 - Ma première tâche
```

---

## Toutes les Commandes (1 min)

```bash
# Aide
cargo run -- help

# Ajouter
cargo run -- add "Titre"                    # Sans date
cargo run -- add "Titre" 2025-12-25        # Avec date

# Afficher
cargo run -- list

# Marquer comme fait
cargo run -- done 1

# Supprimer
cargo run -- remove 1

# Exporter
cargo run -- export-csv tasks.csv
cargo run -- export-md tasks.md
```

---

## Cas d'Utilisation Rapide (2 min)

### Scénario : Organiser ma journée

```bash
# 1. Ajouter des tâches
cargo run -- add "Petit déjeuner"
cargo run -- add "Coder le projet" 2025-11-24
cargo run -- add "Faire du sport"

# 2. Vérifier la liste
cargo run -- list

# 3. Faire du sport
cargo run -- done 3

# 4. Vérifier la progression
cargo run -- list

# 5. Exporter pour plus tard
cargo run -- export-md ma_journee.md
```

---

## Test (30 sec)

```bash
# Lancer tous les tests
cargo test

# Résultat attendu
running 12 tests
test result: ok. 12 passed; 0 failed
```

---

## Fichiers Créés

Après les commandes ci-dessus, vous aurez :

```
tasks.json           # Vos données (sauvegarde auto)
ma_journee.md        # Export Markdown
```

Ouvrez `ma_journee.md` pour voir le résultat !

---

## Commandes Bonus

### Mode silencieux (sans warnings)
```bash
cargo run --quiet -- list
```

### Mode rapide (version compilée)
```bash
cargo build --release
./target/release/TP1 list
```

### Nettoyer
```bash
rm tasks.json        # Supprimer les tâches
rm tasks.json.backup # Nettoyer les backups
```

---

## Prochains Pas

### Pour Comprendre le Code
1. Ouvrez `src/main.rs`
2. Cherchez la fonction `main()`
3. Suivez le `match command.as_str()`
4. Lire `CONCEPTS.md` pour les explications

### Pour Modifier
1. Ajoutez une nouvelle commande dans `main()`
2. Ajoutez une méthode dans `TaskManager`
3. Testez avec `cargo run`

### Pour Apprendre
1. Lire [README.md](README.md)
2. Lire [CONCEPTS.md](CONCEPTS.md)
3. Examiner les tests dans `src/lib.rs`
4. Lire [EXAMPLES.md](EXAMPLES.md)

---

## FAQ Rapide

**Q: Où sont mes tâches?**
R: Dans `tasks.json` au même niveau que `Cargo.toml`

**Q: Comment supprimer une tâche?**
R: `cargo run -- remove 1` (remplacez 1 par l'ID)

**Q: Comment ajouter une date?**
R: `cargo run -- add "Titre" 2025-12-25` (format YYYY-MM-DD)

**Q: Comment exporter?**
R: `cargo run -- export-csv file.csv` ou `export-md file.md`

**Q: Pourquoi ça prend longtemps?**
R: C'est la compilation Rust. La version release est plus rapide.

**Q: Où est l'exécutable?**
R: `target/debug/TP1.exe` (ou `target/release/TP1` après build --release)

---

## Dépannage

### Erreur: "Erreur : impossible de charger les tâches"
→ Vérifiez que `tasks.json` est valide ou supprimez-le

### Erreur: "commande inconnue"
→ Tapez `cargo run -- help` pour voir les commandes valides

### Warning: "crate `TP1` should have a snake case name"
→ Normal, peut être ignoré (esthétique mineure)

### Compilation lente
→ Utilisez `cargo run --quiet` pour moins d'output
→ Utilisez `cargo build --release` pour une version plus rapide

---

## Résumé Commandes

| But | Commande |
|-----|----------|
| Ajouter | `cargo run -- add "Texte"` |
| Lister | `cargo run -- list` |
| Terminer | `cargo run -- done 1` |
| Supprimer | `cargo run -- remove 1` |
| Export CSV | `cargo run -- export-csv f.csv` |
| Export MD | `cargo run -- export-md f.md` |
| Aide | `cargo run -- help` |
| Tests | `cargo test` |

---

## Prochaine Étape

👉 **Lancez une commande maintenant !**

```bash
cargo run -- add "Mon premier TODO"
cargo run -- list
```

Félicitations ! Vous avez un gestionnaire de tâches CLI entièrement fonctionnel en Rust ! 🎉

---

Pour plus d'informations :
- [README.md](README.md) - Guide complet
- [CONCEPTS.md](CONCEPTS.md) - Concepts Rust
- [EXAMPLES.md](EXAMPLES.md) - Cas d'usage
- [PROJECT_STRUCTURE.md](PROJECT_STRUCTURE.md) - Architecture
