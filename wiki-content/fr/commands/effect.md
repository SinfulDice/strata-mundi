## Description

`/effect` donne ou retire un effet ou une malédiction : pratique pour essayer un pack ou un combat.

## Syntaxe

- `/effect give <me|near> <effet> [secondes] [force]` : 30 secondes et force 1 si rien n'est précisé.
- `/effect clear <me|near> [effet]` : retire cet effet, ou tous.

`me` : vous. `near` : la créature la plus proche, à 16 blocs au plus.

## Exemples

- `/effect give me haste 60`
- `/effect give near poison 10 2`
- `/effect clear me`

## Comportement

Exécutée par le serveur, là où les commandes de triche sont permises. Les règles du jeu valent aussi ici : refus si l'espèce est insensible, si un effet plus fort et plus long est déjà là, pour un effet nuisible en mode créatif, ou pour une malédiction sur une créature.

## Découverte en jeu

`/help effect` rappelle la syntaxe ; Tab complète les effets, y compris ceux des packs.
