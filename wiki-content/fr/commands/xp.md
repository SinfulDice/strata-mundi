## Description

`/xp` donne, retire ou fixe l'expérience du joueur, en points ou en niveaux.

## Syntaxe

`/xp add <n> [levels|points]`, `/xp set <n> [levels|points]`, `/xp query`
- `add` ajoute `n` (un nombre négatif retire) ; `set` fixe la valeur.
- `levels` compte en niveaux, `points` (ou rien) en points.
- `query` (ou rien) : affiche le niveau et les points.

## Exemples

- `/xp add 30 levels` : de quoi essayer toutes les améliorations de l'enclume.
- `/xp set 0` : repartir de zéro.

## Comportement

Exécutée par le serveur, là où les commandes de triche sont permises. Ajouter des niveaux garde la part déjà remplie de la barre.

## Découverte en jeu

`/help xp` rappelle la syntaxe ; Tab complète `add`, `set`, `query`, puis `levels` et `points`.
