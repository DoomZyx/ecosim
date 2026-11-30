# Architecture générale

## 1. Règle de séparation

Rust détient l'état et les règles de simulation. Godot est un outil périphérique :
- génération et édition visuelle du monde ;
- rendu isométrique ;
- contrôles utilisateur ;
- inspection et visualisation des événements.

Le moteur Rust doit pouvoir charger un monde JSON et le simuler sans lancer Godot.

## 2. Vue logique

```text
Godot Editor / World Generator
        |
        | export WorldDefinition JSON
        v
World Definition + Manual Overrides
        |
        v
Rust World Loader + Validator
        |
        v
Ecosim Simulation Engine
        |
        +---- State snapshots ----> Godot Renderer / Inspector
        |
        +---- Event stream -------> Godot Event Log
        |
        +---- Save data ----------> Persistence
```

## 3. Workspace Rust proposé

```text
crates/
  ecosim-core/        # types partagés, IDs, temps, monde, événements
  ecosim-simulation/  # scheduler, systèmes, RNG, orchestration
  ecosim-cli/         # exécution headless et outils de diagnostic
  ecosim-godot/       # adaptateur GDExtension, ajouté après le contrat stable
```

Crates futures, à créer seulement quand elles sont justifiées :
`ecosim-individuals`, `ecosim-memory`, `ecosim-social`, `ecosim-economy`, `ecosim-population`, `ecosim-storage`.

## 4. Principes de données

- `WorldDefinition` décrit la géographie et l'urbanisme initial.
- `WorldState` contient l'état mutable de la simulation.
- `WorldSnapshot` est une projection en lecture destinée à l'interface.
- `WorldEvent` décrit un fait ou changement observé dans la simulation.
- `WorldCommand` exprime une demande d'action (pause, changement de vitesse, commande utilisateur).
- Les patches d'édition manuelle sont séparés de la sortie brute du générateur.

## 5. Déterminisme

- Seed explicite.
- RNG injecté dans les systèmes.
- Ordre stable des entités et événements.
- Pas de dépendance au temps système pour la simulation.
- Éviter les itérations sur des HashMap si leur ordre peut affecter le résultat.
- Ajouter un test de reproductibilité : même scénario + même seed => même état final et même séquence d'événements.

Le déterminisme bit-à-bit entre architectures ou versions n'est pas promis au premier prototype ; documenter les limites et versionner les règles si nécessaire.

## 6. Échelle de temps

Utiliser des ticks discrets. La durée réelle d'un tick doit être configurée/documentée. Godot peut demander d'avancer N ticks. La vitesse d'affichage ne doit pas modifier la logique de simulation.

## 7. GDExtension

La crate `ecosim-godot` expose une surface d'API réduite. Ne pas exposer les structures internes Rust directement. Convertir vers des types Godot ou des snapshots sérialisables.

API cible indicative :
- `create_world_from_json(json: String) -> bool`
- `advance_ticks(ticks: i64) -> bool`
- `get_world_snapshot() -> Dictionary`
- `get_entity_details(entity_id: i64) -> Dictionary`
- `get_events_since(event_id: i64) -> Array`
- `save_world(path: String) -> bool`
- `load_world(path: String) -> bool`

Ne pas implémenter une méthode avant que son contrat et les types du moteur existent réellement.

## 8. Threading

Commencer en synchrone sur le thread principal, avec des lots de ticks. Godot API reste appelée depuis le thread principal. Un worker Rust pourra être envisagé après profilage ; communication par messages et snapshots immuables.
