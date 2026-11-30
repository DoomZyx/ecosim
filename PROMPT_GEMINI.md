# Prompt de démarrage pour Gemini

Tu vas travailler sur le projet Ecosim. Commence par lire intégralement `GEMINI.md`, puis les documents listés dans son ordre de lecture.

Ta première tâche n'est pas de coder tout Ecosim. Fais un audit du dépôt actuel et des spécifications, puis propose une première tranche verticale de développement.

Objectif de la première tranche :
1. Créer ou vérifier le workspace Cargo minimal (`ecosim-core`, `ecosim-simulation`, `ecosim-cli`).
2. Implémenter les types et le chargement du `WorldDefinition` version 1.
3. Valider le fichier `scenarios/modern-town/world.json` avec des erreurs explicites.
4. Ajouter des tests unitaires couvrant au minimum les dimensions, les identifiants dupliqués, les coordonnées hors limites et les références de quartiers/parcelles.
5. Ajouter une commande CLI `validate` qui affiche un résumé du monde.

Contraintes :
- Ne commence pas encore l'intégration GDExtension.
- Ne choisis pas ni n'intègres un générateur tiers sans audit de licence, de compatibilité Godot et de qualité du code.
- Ne fais pas de génération urbaine complète à cette étape.
- N'ajoute pas de dépendances inutiles.
- Respecte les contrats documentés et signale toute ambiguïté.
- Avant de modifier des fichiers, donne un plan concis des fichiers concernés.
- Après implémentation, exécute les tests et indique exactement les commandes et résultats obtenus.

Commence par résumer les décisions confirmées, les décisions provisoires et les risques techniques. Ensuite, propose le plan de la tranche 1 sans coder avant validation.
