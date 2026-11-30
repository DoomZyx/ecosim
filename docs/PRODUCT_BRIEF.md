# Product Brief — Ecosim

## 1. Vision produit

Ecosim est un moteur générique de simulation de société émergente destiné aux développeurs de jeux, de simulations et d'expériences interactives. Il ne s'agit pas d'un jeu commercial autonome : Ecosim fournit une simulation réutilisable et indépendante du moteur de rendu.

La démonstration initiale est une petite ville moderne où des habitants autonomes poursuivent leur vie sans dépendre de la présence du joueur.

## 2. Expérience cible

L'utilisateur peut :
- générer un monde moderne de manière procédurale ;
- modifier manuellement le résultat ;
- lancer une simulation ;
- observer les habitants se déplacer, travailler, se nourrir, se reposer et interagir ;
- sélectionner un individu et comprendre son état ;
- consulter les événements récents ;
- accélérer, ralentir et mettre en pause le temps ;
- sauvegarder et recharger le monde.

## 3. Principes de simulation

- Émergence issue d'interactions et de règles, pas d'aléatoire arbitraire.
- Déterminisme reproductible pour le débogage.
- Individus persistants : identité, besoins, emploi, domicile, relations et souvenirs.
- Perception imparfaite : un individu ne connaît pas automatiquement les faits qui se produisent hors de sa perception.
- Simulation multi-échelle à terme : individus détaillés à proximité, abstraction statistique à distance, sans perdre leur identité ni leur histoire.
- Explicabilité : les décisions importantes doivent laisser une trace des facteurs qui ont influencé le choix.

## 4. Périmètre du premier prototype

Le premier prototype technique ne simule pas encore une société complète. Il prouve la chaîne de bout en bout :
- chargement d'une définition de monde ;
- validation de la grille, des parcelles, routes et bâtiments ;
- génération ou édition de la carte dans Godot ;
- import du monde dans Rust ;
- création d'une petite population ;
- simulation basique de besoins et routines ;
- affichage isométrique ;
- inspection d'un habitant et journal d'événements.

Commencer par 10 habitants. L'objectif de 30–50 habitants est une étape de démonstration ultérieure, pas une exigence de performance garantie.

## 5. Hors périmètre initial

- LLM ou agents conversationnels génératifs.
- Multijoueur et réseau.
- Économie macroéconomique complexe.
- Politique, élections et institutions avancées.
- Trafic routier réaliste et simulation de véhicules.
- Génération d'une mégapole.
- Optimisation prématurée pour des milliers d'individus.
