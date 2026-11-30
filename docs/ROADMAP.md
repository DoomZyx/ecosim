# Roadmap et critères d'acceptation

## Phase 0 — Vérification technique

- Choisir une version Godot 4.x précise.
- Vérifier la compatibilité godot-rust.
- Auditer les générateurs candidats et leurs licences.
- Créer le dépôt et les conventions de contribution.

**Acceptation :** note de décision technique avec versions, licences et risques.

## Phase 1 — Contrat de monde

- Créer le workspace Rust minimal.
- Définir le schéma versionné.
- Charger et valider un exemple JSON.
- Ajouter tests de validation.

**Acceptation :** `cargo test` passe ; le CLI peut valider un monde valide et rejeter un monde invalide avec un message explicite.

## Phase 2 — Génération Godot

- Créer un projet Godot 2D isométrique.
- Générer un terrain de test et quelques routes.
- Ajouter quartiers, parcelles et bâtiments.
- Exporter le format neutre.

**Acceptation :** génération reproductible avec seed et JSON conforme au schéma.

## Phase 3 — Édition hybride

- Ajouter placement/déplacement/suppression d'éléments.
- Stocker les overrides séparément.
- Sauvegarder/recharger les modifications.
- Valider les conflits.

**Acceptation :** les modifications survivent à la sauvegarde et ne sont pas effacées par une nouvelle génération.

## Phase 4 — Simulation Rust

- Charger la définition du monde.
- Créer 10 habitants.
- Ajouter besoins, routines et déplacements simples.
- Émettre des événements.

**Acceptation :** simulation headless et test de reproductibilité.

## Phase 5 — GDExtension et visualisation

- Ajouter l'adaptateur Rust/Godot.
- Afficher les bâtiments et habitants.
- Ajouter inspecteur et journal.
- Contrôler le temps.

**Acceptation :** Godot peut afficher et inspecter l'état produit par Rust sans dupliquer la logique.

## Phase 6 — Démonstration

- Étendre la population vers 30–50 habitants.
- Ajouter mémoire et relations simples.
- Ajouter sauvegarde et rechargement du monde simulé.
- Profilage avant toute optimisation.

**Acceptation :** démonstration locale stable et documentée.
