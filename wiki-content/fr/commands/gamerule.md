## Description

`/gamerule` lit ou change les **règles du monde** choisies à sa création : faim, soif, endurance, température, dégâts de chute, vitesse de la faim et de la soif, sort des affaires à la mort, hardcore (lecture seule : il se choisit à la création), aimants de rangement, durée de vie des objets au sol, savoir à découvrir (recettes, statistiques, notes), mobilité de l'équipement, objets usés, cycle jour/nuit, fluides, feu, apparition des créatures, monstres, danger loin de tout, portes cassées par les monstres, effet des explosions et effet des créatures sur les blocs.

## Syntaxe

- `/gamerule` : liste toutes les règles et leur valeur.
- `/gamerule <règle>` : affiche la valeur d'une règle.
- `/gamerule <règle> <valeur>` : la change.

Les règles oui/non prennent `true` ou `false` (`on` et `off` marchent aussi). `on_death` prend `drop`, `tomb` ou `keep` ; `durability` prend `break` ou `keep` ; `needs_rate` un pourcentage de 10 à 1000 ; `item_lifetime` un nombre de secondes (0 : pour toujours) ou `default` (la durée normale).

## Exemples

- `/gamerule on_death keep` : on garde tout à la mort.
- `/gamerule hunger false` : plus de faim.
- `/gamerule item_lifetime 0` : les objets au sol ne disparaissent plus.
- `/gamerule monsters false` : plus aucun monstre n'apparaît ni n'attaque en premier ; ceux déjà là restent.
- `/gamerule wild_danger 0` : autant de monstres partout, même loin des maisons (100 : normal, 200 au plus).
- `/gamerule creature_spawning false` : plus aucune créature n'apparaît d'elle-même.
- `/gamerule creatures_change_blocks false` : les animaux broutent sans abîmer l'herbe.
- `/gamerule monsters_break_doors never` : les zombies ne cassent jamais les portes (`hard` : si `wild_danger` dépasse 100 ; `always` : toujours).
- `/gamerule explosions_break_blocks false` : les explosions blessent, mais ne cassent plus rien. Celles des créatures demandent aussi `creatures_change_blocks`.
- `/gamerule companion_limit 5` : cinq compagnons à la fois (0 à 8, ou `default`).
- `/gamerule companion_death die` : un compagnon battu meurt (`rest` : il se repose).
- `/gamerule discover_recipes false` : toutes les recettes sont connues.

## Comportement

Exécutée par le serveur, seulement si les commandes sont autorisées dans ce monde. Le changement est enregistré avec le monde et s'applique aussitôt. Utiliser une commande de triche marque le monde (petite icône dans la liste des mondes), sans rien bloquer.

## Découverte en jeu

`/help gamerule` rappelle la syntaxe ; Tab complète le nom des règles, puis leurs valeurs.
