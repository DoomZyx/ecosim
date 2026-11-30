# World Generation — Hybrid Modern Town

## 1. Objectif

Créer un monde isométrique moderne, d'abord à petite échelle, avec une génération procédurale reproductible puis une édition manuelle.

Le générateur n'est pas le moteur de simulation. Il produit une proposition de géographie et d'urbanisme.

## 2. Approche hybride

Pipeline :
1. Entrées : seed, dimensions, profil urbain, paramètres de densité.
2. Génération : terrain, zones, réseau routier, blocs, parcelles, bâtiments.
3. Rendu de prévisualisation dans Godot.
4. Édition manuelle : ajouter, déplacer, supprimer ou modifier les éléments.
5. Validation : topologie routière, limites, chevauchements, accès et références.
6. Export versionné `WorldDefinition`.
7. Import/validation côté Rust.

Les modifications manuelles sont stockées comme patches séparés. Une nouvelle génération ne doit pas les effacer silencieusement.

## 3. Profil initial recommandé

Valeurs de départ proposées, modifiables :
- dimensions : 64 × 64 cases ;
- densité : équilibrée ;
- quartiers : résidentiel, centre commercial, services, parc ;
- bâtiments : maisons, petits immeubles, épicerie, café, mairie/administration, école, clinique, atelier ;
- réseau : routes principales et secondaires, trottoirs/chemins piétons simplifiés ;
- terrain : herbe, asphalte, eau, arbres, zones constructibles.

Ces paramètres sont des valeurs de prototype, pas des contraintes définitives.

## 4. Générateur tiers

Un projet de génération isométrique existant peut servir de base graphique ou de source d'algorithmes, mais son intégration est conditionnelle. Avant toute copie ou dépendance :
- vérifier le dépôt source réel ;
- lire la licence exacte et les obligations d'attribution ;
- vérifier la version Godot ciblée ;
- vérifier si le code est maintenu et si les assets ont une licence distincte ;
- isoler le code tiers derrière une interface `WorldGenerator`;
- conserver une voie de remplacement par un générateur interne.

Ne pas supposer qu'un générateur de terrain sait produire une ville fonctionnelle. Le besoin Ecosim comprend quartiers, parcelles, bâtiments et réseau de circulation.

## 5. Interface d'adaptation

Concept :
```gdscript
class_name WorldGenerator
extends RefCounted

func generate(config: Dictionary) -> Dictionary:
    # Retourne une définition de monde conforme au schéma.
    return {}

func apply_overrides(world: Dictionary, overrides: Array) -> Dictionary:
    return world
```

La génération doit être seedée. Si une dépendance tierce n'offre pas de reproductibilité, l'adaptateur doit documenter cette limite.

## 6. Éditeur manuel minimal

Premières opérations :
- sélectionner un élément ;
- placer un bâtiment sur une parcelle valide ;
- déplacer ou supprimer un bâtiment ;
- ajouter/supprimer une route ;
- changer le type d'une parcelle ;
- annuler/rétablir les modifications ;
- exporter et recharger le monde.

Ne pas construire immédiatement un éditeur de ville complet. Commencer par un outil interne simple.

## 7. Coordonnées

La grille logique est cartésienne : `(x, y)`. Les coordonnées isométriques sont uniquement une transformation de rendu.

Pour des tuiles de largeur `W` et hauteur `H` :
```text
screen_x = (x - y) * W / 2
screen_y = (x + y) * H / 2
```

Les positions et connexions de simulation ne doivent jamais être stockées en coordonnées écran.
