# Rust Engine — MVP

## 1. Objectif du premier moteur

Prouver que le monde est simulable sans Godot et que le modèle de données est stable.

## 2. Crates initiales

- `ecosim-core` : `EntityId`, `SimTime`, `WorldDefinition`, `WorldState`, `WorldEvent`, erreurs.
- `ecosim-simulation` : moteur, scheduler, RNG seedé et systèmes.
- `ecosim-cli` : chargement du monde, validation, lancement et résumé.
- `ecosim-godot` : à ajouter seulement après stabilisation des API de lecture.

## 3. Premiers systèmes

Commencer modestement :
- population initiale ;
- besoins : faim, énergie, social, sécurité ;
- activités : dormir, travailler, manger, socialiser, se reposer ;
- horaires/routines simples ;
- déplacement sur une grille navigable simplifiée ;
- rencontres et événements.

Mémoire avancée, relations multidimensionnelles et économie détaillée viennent après la tranche verticale initiale.

## 4. Identifiants et temps

Exemple de types :
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntityId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SimTime(pub u64);
```

Éviter l'overflow silencieux du temps et des IDs. Utiliser des erreurs explicites si nécessaire.

## 5. Décisions explicables

Une décision peut conserver :
- options considérées ;
- score calculé par option ;
- contraintes éliminatoires ;
- action retenue ;
- raisons principales.

Ne pas stocker seulement une chaîne de texte générée côté interface. Les traces doivent provenir du moteur.

## 6. CLI

Commandes de départ possibles :
```bash
cargo run -p ecosim-cli -- validate scenarios/modern-town/world.json
cargo run -p ecosim-cli -- simulate scenarios/modern-town/world.json --days 1 --seed 42
```

Le CLI doit afficher un résumé et un extrait des événements, pas un rendu graphique.
