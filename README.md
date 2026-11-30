# Ecosim — Gemini Development Starter

Ce dossier est le point de départ documentaire du projet **Ecosim** et de son laboratoire visuel **Ecosim Lab**.

## Vision

Ecosim est un moteur indépendant de simulation de société émergente. Il simule des individus et leurs interactions dans un monde persistant. Le joueur ou l'observateur n'est pas le centre de l'univers : les habitants continuent à vivre, travailler, entretenir des relations et prendre des décisions même en l'absence du joueur.

**Aucun LLM, aucune API d'IA distante et aucun service hébergé ne sont requis.** Les comportements reposent sur des systèmes algorithmiques déterministes, des règles, des scores et des probabilités contrôlées.

Ecosim Lab est un laboratoire Godot 2D isométrique permettant de générer, éditer, visualiser et inspecter un monde simulé.

## Décisions confirmées

- Moteur de simulation : Rust.
- Laboratoire visuel : Godot 4.x, 2D isométrique.
- Intégration Rust/Godot : GDExtension via godot-rust.
- Génération du monde : hybride (procédurale puis édition manuelle).
- Univers initial : moderne / contemporain.
- Visualisation : vue de simulation + vue technique.
- Exécution locale, priorité CPU et compatibilité avec une machine sans GPU dédié.
- Simulation déterministe et reproductible à seed/configuration identiques.
- Le moteur Rust est la source de vérité ; Godot est un outil de génération, d'édition et de visualisation.

## Décisions encore provisoires

- Taille de la première carte : 64 × 64 cases est la recommandation de départ, pas encore une décision irrévocable.
- Densité urbaine : équilibrée est la recommandation de départ.
- Population initiale : commencer avec 10 habitants pour valider la simulation ; monter ensuite vers 30–50 pour la démonstration urbaine.
- Générateur tiers : aucun dépôt ne doit être intégré avant vérification de sa licence, de son état, de sa compatibilité Godot et de la possibilité de réutiliser son code. Prévoir une interface d'adaptation afin de pouvoir le remplacer.

## Ordre de lecture pour Gemini

1. `docs/PRODUCT_BRIEF.md`
2. `docs/ARCHITECTURE.md`
3. `docs/WORLD_GENERATION.md`
4. `docs/WORLD_DATA_CONTRACT.md`
5. `docs/GODOT_LAB.md`
6. `docs/RUST_ENGINE_MVP.md`
7. `docs/ROADMAP.md`
8. `GEMINI.md`

## Règle de travail

Ne pas essayer de construire tout le produit en une seule passe. Commencer par inspecter le dépôt, proposer un plan de modifications, puis livrer une tranche verticale compilable et testée. Lire `GEMINI.md` avant toute modification.
