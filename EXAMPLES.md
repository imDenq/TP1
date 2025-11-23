# Exemples d'Utilisation - Gestionnaire de Tâches

## Scénario 1 : Organiser ma semaine

```bash
# Afficher l'aide
$ cargo run -- help
╔════════════════════════════════════════════════════════════════╗
║           Gestionnaire de tâches CLI - Mode d'emploi          ║
╚════════════════════════════════════════════════════════════════╝

Commandes disponibles :
  add <titre> Ajouter une tâche
  add <titre> <date> Ajouter une tâche avec date (YYYY-MM-DD)
  list Afficher toutes les tâches
  done <id> Marquer une tâche comme terminée
  remove <id> Supprimer une tâche
  export-csv <fichier> Exporter en CSV
  export-md <fichier> Exporter en Markdown
  help Afficher ce message

# Ajouter des tâches pour la semaine
$ cargo run -- add "Faire les courses"
✓ Tâche #1 ajoutée : Faire les courses

$ cargo run -- add "Réviser pour l'examen" 2025-12-15
✓ Tâche #2 ajoutée : Réviser pour l'examen

$ cargo run -- add "Nettoyer le bureau"
✓ Tâche #3 ajoutée : Nettoyer le bureau

$ cargo run -- add "Appeler le plombier" 2025-12-18
✓ Tâche #4 ajoutée : Appeler le plombier

# Voir toutes les tâches
$ cargo run -- list

=== Vos tâches ===
[ ] 1 - Faire les courses
[ ] 2 - Réviser pour l'examen (échéance: 2025-12-15)
[ ] 3 - Nettoyer le bureau
[ ] 4 - Appeler le plombier (échéance: 2025-12-18)
```

## Scénario 2 : Progresser dans les tâches

```bash
# Faire les courses
$ cargo run -- done 1
✓ Tâche #1 marquée comme terminée

# Nettoyer le bureau aussi
$ cargo run -- done 3
✓ Tâche #3 marquée comme terminée

# Vérifier l'avancement
$ cargo run -- list

=== Vos tâches ===
[✓] 1 - Faire les courses
[ ] 2 - Réviser pour l'examen (échéance: 2025-12-15)
[✓] 3 - Nettoyer le bureau
[ ] 4 - Appeler le plombier (échéance: 2025-12-18)
```

## Scénario 3 : Changer d'avis

```bash
# On décide de repousser l'appel au plombier
$ cargo run -- remove 4
✓ Tâche #4 supprimée

# Ajouter un rappel pour plus tard
$ cargo run -- add "Relancer le plombier" 2025-12-25
✓ Tâche #5 ajoutée : Relancer le plombier

# Vérifier
$ cargo run -- list

=== Vos tâches ===
[✓] 1 - Faire les courses
[ ] 2 - Réviser pour l'examen (échéance: 2025-12-15)
[✓] 3 - Nettoyer le bureau
[ ] 5 - Relancer le plombier (échéance: 2025-12-25)
```

## Scénario 4 : Exporter pour une présentation

```bash
# Exporter en CSV pour ouvrir dans Excel
$ cargo run -- export-csv weekly_tasks.csv
✓ Tâches exportées en CSV : weekly_tasks.csv

# Contenu du fichier :
# ID,Titre,Fait,Créé le,Échéance
# 1,Faire les courses,Oui,2025-11-23 16:12,
# 2,Réviser pour l'examen,Non,2025-11-23 16:12,2025-12-15
# 3,Nettoyer le bureau,Oui,2025-11-23 16:12,
# 5,Relancer le plombier,Non,2025-11-23 16:12,2025-12-25
```

## Scénario 5 : Partager un rapport

```bash
# Exporter en Markdown pour un wiki ou GitHub
$ cargo run -- export-md weekly_report.md
✓ Tâches exportées en Markdown : weekly_report.md

# Contenu du fichier :
# # Mes tâches
#
# [x] 1 Faire les courses
# [ ] 2 Réviser pour l'examen (échéance: 2025-12-15)
# [x] 3 Nettoyer le bureau
# [ ] 5 Relancer le plombier (échéance: 2025-12-25)
```

## Scénario 6 : Projet de développement

```bash
# Créer les tâches d'un projet
$ cargo run -- add "Créer la structure du projet" 2025-11-24
✓ Tâche #6 ajoutée : Créer la structure du projet

$ cargo run -- add "Implémenter l'API" 2025-11-27
✓ Tâche #7 ajoutée : Implémenter l'API

$ cargo run -- add "Écrire les tests" 2025-11-28
✓ Tâche #8 ajoutée : Écrire les tests

$ cargo run -- add "Déployer en production" 2025-12-01
✓ Tâche #9 ajoutée : Déployer en production

# Le jour suivant - accomplir la première étape
$ cargo run -- done 6
✓ Tâche #6 marquée comme terminée

# Voir la progression
$ cargo run -- list

=== Vos tâches ===
[✓] 1 - Faire les courses
[ ] 2 - Réviser pour l'examen (échéance: 2025-12-15)
[✓] 3 - Nettoyer le bureau
[ ] 5 - Relancer le plombier (échéance: 2025-12-25)
[✓] 6 - Créer la structure du projet
[ ] 7 - Implémenter l'API (échéance: 2025-11-27)
[ ] 8 - Écrire les tests (échéance: 2025-11-28)
[ ] 9 - Déployer en production (échéance: 2025-12-01)
```

## Scénario 7 : Gestion d'erreurs gracieuses

```bash
# Essayer de marquer une tâche inexistante
$ cargo run -- done 999
Erreur : tâche #999 introuvable.

# Essayer de supprimer une tâche inexistante
$ cargo run -- remove 500
Erreur : tâche #500 introuvable.

# Essayer d'ajouter sans titre
$ cargo run -- add
Erreur : 'add' nécessite un titre.

# Essayer une commande inexistante
$ cargo run -- invalid-command
Erreur : commande inconnue 'invalid-command'. Tapez 'help' pour l'aide.

# Essayer de marquer sans ID
$ cargo run -- done
Erreur : 'done' nécessite un ID.

# Essayer de marquer avec un ID invalide
$ cargo run -- done abc
Erreur : l'ID doit être un nombre.
```

## Fichiers Générés

### tasks.json (Persistence)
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
    "title": "Réviser pour l'examen",
    "done": false,
    "created_at": "2025-11-23 16:12",
    "due_date": "2025-12-15"
  },
  ...
]
```

### weekly_tasks.csv
```
ID,Titre,Fait,Créé le,Échéance
1,Faire les courses,Oui,2025-11-23 16:12,
2,Réviser pour l'examen,Non,2025-11-23 16:12,2025-12-15
3,Nettoyer le bureau,Oui,2025-11-23 16:12,
5,Relancer le plombier,Non,2025-11-23 16:12,2025-12-25
```

### weekly_report.md
```markdown
# Mes tâches

[x] 1 Faire les courses
[ ] 2 Réviser pour l'examen (échéance: 2025-12-15)
[x] 3 Nettoyer le bureau
[ ] 5 Relancer le plombier (échéance: 2025-12-25)
```

## Cas d'Usage en Contexte

### Pour un étudiant :
```bash
cargo run -- add "Projet de Rust" 2025-12-10
cargo run -- add "Examen d'algo" 2025-12-05
cargo run -- add "Lire le chapitre 5" 2025-11-25
cargo run -- list
cargo run -- done 3  # Lire le chapitre 5
cargo run -- export-md my_studies.md
```

### Pour un freelance :
```bash
cargo run -- add "Facturer le client X"
cargo run -- add "Livrer le logo v3" 2025-11-24
cargo run -- add "Réunion avec Y" 2025-11-25
cargo run -- add "Corriger les commentaires CSS" 2025-11-26
cargo run -- done 1  # Facturer
cargo run -- export-csv invoicing.csv
```

### Pour un projet personnel :
```bash
cargo run -- add "Apprendre Rust - Ownership"
cargo run -- add "Apprendre Rust - Borrowing" 2025-12-01
cargo run -- add "Faire un projet CLI" 2025-12-10
cargo run -- done 1
cargo run -- list
```

## Conseils d'Utilisation

1. **Utiliser des titres clairs** : "Faire les courses" ✓ vs "Courses" ✗
2. **Ajouter des dates** : Pour les tâches avec deadline
3. **Vérifier régulièrement** : `cargo run -- list`
4. **Exporter avant un réunion** : Format CSV ou Markdown
5. **Nettoyer régulièrement** : `cargo run -- remove <id>` pour les anciennes tâches

## Scripts Bash pour l'Automatisation

### Créer un alias
```bash
# Dans ~/.bashrc ou ~/.zshrc
alias todo='cd /path/to/TP1 && cargo run --'

# Utilisation
todo add "Ma tâche"
todo list
todo done 1
```

### Fonction pour plus de commodité
```bash
todo() {
    cd /path/to/TP1
    cargo run --quiet -- "$@"
    cd -
}

# Utilisation
todo add "Étudier Rust"
todo list
todo done 1
```

### Script de nettoyage
```bash
#!/bin/bash
# cleanup_tasks.sh
cd /path/to/TP1

# Créer une sauvegarde
cp tasks.json tasks.json.backup

# Exporter avant suppression
cargo run -- export-csv archive_$(date +%Y%m%d).csv

# Afficher les tâches en attente
echo "Tâches encore à faire:"
cargo run -- list
```

## Performance

Sur une machine moderne (2025) :
- Ajouter une tâche : ~0.1-0.2s (temps de build inclus)
- Lister les tâches : ~0.1s
- Export CSV : ~0.1s
- Avec 100 tâches : temps identique

Note : Le temps est dominé par le build de Rust. Une version compilée (release) serait < 10ms.

## Limitations Actuelles

- Pas de recherche/filtrage
- Pas de priorités
- Pas de catégories
- Pas de sous-tâches
- Pas de synchronisation cloud

Ces fonctionnalités pourraient être ajoutées en Phase 5 !

---

Pour plus d'informations, consultez [README.md](README.md) et [CONCEPTS.md](CONCEPTS.md).
