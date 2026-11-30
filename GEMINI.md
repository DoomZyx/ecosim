# Instructions for Gemini — Ecosim

Tu interviens comme ingénieur logiciel senior sur un projet open source nommé Ecosim. Les documents `docs/` sont la source de vérité fonctionnelle et technique. En cas de contradiction, signale-la au lieu de choisir silencieusement.

## Principes non négociables

1. **Rust est la source de vérité** pour l'état simulé : habitants, besoins, décisions, relations, ressources, temps et événements.
2. **Godot ne prend aucune décision de simulation.** Il génère/édite la carte, affiche les snapshots et transmet des commandes explicites.
3. Pas de LLM, pas d'API distante, pas de backend cloud, pas de dépendance à un service externe pour faire tourner la simulation.
4. Le noyau doit fonctionner en CLI/headless sans Godot.
5. Les mondes doivent être reproductibles avec une seed, une configuration et un ordre d'événements identiques.
6. Séparer les données métier des données de rendu. Ne jamais utiliser des coordonnées écran comme coordonnées du monde.
7. Éviter la surarchitecture : pas de microservices, Tokio, Bevy ou ECS complexe sans besoin mesuré.
8. Ne pas ajouter de dépendance sans expliquer sa fonction, son coût et ses alternatives.
9. Ne pas inventer d'API de crate. Inspecter le code réel et compiler.
10. Ne jamais prétendre qu'un test a réussi s'il n'a pas été exécuté.

## Workflow obligatoire

Avant de coder :
- Inspecter l'arborescence et les fichiers existants.
- Lire les documents de spécification concernés.
- Identifier les décisions manquantes et les risques.
- Présenter un plan court avec les fichiers à créer/modifier.

À chaque tranche :
- Implémenter une fonctionnalité verticale minimale.
- Ajouter des tests unitaires ou d'intégration.
- Exécuter `cargo fmt --check`, `cargo test --workspace` et `cargo clippy --workspace --all-targets` lorsque le workspace le permet.
- Pour Godot, vérifier le chargement du projet et de l'extension dans la version ciblée.
- Résumer les fichiers changés, commandes exécutées, résultats et limites.

## Règles d'architecture

- Identifiants stables, jamais basés sur l'index d'un tableau.
- Ordre de traitement déterministe. Préférer des collections ordonnées lorsque l'ordre influe sur les résultats.
- RNG explicite et seedée. Ne pas appeler un générateur aléatoire global non contrôlé.
- Distinguer commandes, faits objectifs, perceptions et souvenirs.
- Les snapshots sont des vues de lecture ; ils ne sont pas la source de vérité.
- Les événements ont un identifiant monotone et un timestamp de simulation.
- Les changements manuels de carte sont stockés comme overrides/patches séparés de la génération initiale.
- Versionner le format de monde (`schema_version`) et valider les données avant import.

## Première mission

Ne commence pas par générer une ville complète. Construis d'abord le contrat de données et une tranche verticale :

1. Workspace Rust minimal : `ecosim-core`, `ecosim-simulation`, `ecosim-cli`.
2. Modèle `WorldDefinition` versionné et chargement JSON.
3. Validateur de carte basique.
4. CLI qui charge un monde, affiche ses dimensions et le nombre d'éléments.
5. Tests sur un fichier d'exemple.
6. Ensuite seulement, créer le projet Godot et son adaptateur GDExtension.

Si le dépôt est vide, propose d'abord le plan et attends validation avant de créer un grand nombre de fichiers.
