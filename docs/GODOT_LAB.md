# Ecosim Lab — Godot 2D Isometric

## 1. Rôle

Godot fournit :
- visualisation isométrique ;
- génération et édition hybride de la carte ;
- sélection d'entités ;
- interface de contrôle ;
- inspecteur et journal d'événements.

Il ne calcule pas les besoins, décisions, relations, mémoire ou économie des habitants.

## 2. Version et rendu

Cibler Godot 4.x. Choisir et figer une version mineure exacte au début du projet, puis vérifier la compatibilité de godot-rust avec cette version.

Pour le premier prototype, utiliser le renderer le plus compatible avec la machine cible. Le rendu 2D doit rester léger : TileMapLayer, sprites 2D, peu d'effets, pas de 3D obligatoire.

## 3. Structure de scènes suggérée

```text
Main (Control)
  MainLayout (HBoxContainer)
    WorldViewport (SubViewportContainer)
      SubViewport
        Village (Node2D)
          Ground (TileMapLayer)
          Roads (TileMapLayer ou Node2D)
          Buildings (Node2D)
          Citizens (Node2D)
          DebugOverlay (Node2D)
    Sidebar (VBoxContainer)
      Inspector
      EventLog
      DebugPanel
  SimulationToolbar
```

Scènes réutilisables :
- `citizen.tscn`
- `building.tscn`
- `district_overlay.tscn`
- `inspector.tscn`
- `event_log.tscn`
- `world_generator_panel.tscn`

## 4. Scripts suggérés

- `app_controller.gd` : orchestration UI et appels pont.
- `world_view.gd` : crée/met à jour les représentations.
- `iso_coordinates.gd` : conversion grille-écran et inverse.
- `citizen_view.gd` : sprite, animation, sélection.
- `building_view.gd` : rendu du bâtiment.
- `camera_controller.gd` : pan/zoom.
- `world_generator_controller.gd` : paramètres et lancement génération.
- `world_editor.gd` : outils d'édition.
- `world_validator.gd` : validation visuelle complémentaire.
- `event_log_view.gd` : affichage incrémental des événements.

## 5. Deux modes visuels

Mode simulation :
- terrain, routes, bâtiments, personnages ;
- activités et déplacements ;
- vitesse, pause et horloge.

Mode technique :
- grille et coordonnées ;
- identifiants ;
- destination et chemin des PNJ ;
- zones de perception éventuelles ;
- liens sociaux sélectionnables ;
- inspecteur des besoins et décisions ;
- événements avec timestamp et source.

## 6. Performance

Ne pas actualiser tous les nœuds à chaque frame. Appliquer les changements lorsqu'un nouveau snapshot arrive. Interpoler visuellement les déplacements entre positions logiques. La simulation peut avancer par lots de ticks.
