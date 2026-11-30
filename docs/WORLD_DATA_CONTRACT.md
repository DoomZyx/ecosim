# World Data Contract

Le fichier `schemas/world-definition.schema.json` est le contrat de départ. Il doit être versionné et validé par Rust comme par Godot.

## 1. Identifiants

Les identifiants sont stables et uniques dans un monde. Ne pas utiliser l'index d'un tableau comme identité. Le prototype peut utiliser des entiers non signés sérialisés en nombres JSON, avec validation des doublons.

## 2. Types d'éléments

- `districts` : quartiers et zones fonctionnelles.
- `parcels` : parcelles constructibles ou espaces réservés.
- `buildings` : bâtiments avec type, position, capacité et parcelle éventuelle.
- `roads` : segments ou cellules de réseau routier.
- `terrain` : données de surface ou références de tuiles, si nécessaire.

## 3. Topologie

La première version peut utiliser une grille de cellules et des segments de route simples. Prévoir une représentation de graphe pour les déplacements futurs. Ne pas confondre rendu des routes et réseau navigable.

## 4. Validation minimale

- version de schéma supportée ;
- dimensions positives et limites de taille raisonnables ;
- coordonnées dans les limites ;
- identifiants uniques ;
- types connus ;
- capacités positives ou nulles selon le type ;
- références de quartiers/parcelles existantes ;
- bâtiments non superposés, sauf exception explicite ;
- routes connectées si le générateur revendique un réseau connecté.

## 5. Évolution

Toute modification incompatible du format incrémente `schema_version`. Prévoir des tests de fixtures JSON et des messages d'erreur compréhensibles.
