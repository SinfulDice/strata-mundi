## Description

`/summon` fait apparaître une créature : pratique pour essayer un combat, un enclos ou une ferme.

## Syntaxe

`/summon <créature> [x y z]` : l'identifiant d'une espèce, puis l'endroit. Sans endroit, elle apparaît à vos pieds. `~` reprend votre position, `~4` quatre blocs plus loin.

## Exemples

- `/summon cow`
- `/summon zombie ~5 ~ ~`

## Comportement

Exécutée par le serveur, là où les commandes de triche sont permises. Une créature placée dans une zone qui n'est pas encore chargée y attend votre venue. La commande est refusée hors des limites du monde, ou quand trop de créatures sont déjà là.

## Découverte en jeu

`/help summon` rappelle la syntaxe ; Tab complète les espèces, y compris celles des packs.
