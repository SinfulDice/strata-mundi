## Principe

Le mode de jeu décide des règles. Il se choisit à la création du monde (écran « Nouveau monde ») et chaque joueur a ensuite le sien, que `/gamemode` change. La liste des mondes montre le mode de départ de chaque monde.

## Survie

Les jauges (vie, faim, soif, endurance, température) comptent, les blocs posés sont pris dans l'inventaire, casser prend du temps et demande parfois le bon outil, un bloc cassé laisse son objet au sol.

## Créatif

- **tous les blocs** sont dans l'inventaire créatif, sans jamais s'épuiser ;
- on **casse instantanément**, même le socle ;
- on **vole** d'un double appui sur saut ;
- **aucun dégât**, les jauges ne baissent pas ;
- **tout le savoir** est connu (recettes, statistiques…).

## Aventure

Les règles de la survie, mais on **ne casse et ne pose que les blocs autorisés** par la carte (le jeu de base n'en autorise aucun : chaque carte dit ce qu'on peut casser ou poser). Seaux et briquet ne servent pas. Coffres, lits et établis restent utilisables. C'est le mode des cartes créées par d'autres joueurs.

## Spectateur

On **vole à travers les blocs**, on ne subit rien, on ne touche à rien (ni casse, ni pose, ni ramassage, ni inventaire) et l'écran ne garde que les sous-titres et les messages. Il ne se choisit pas à la création : `/gamemode spectator`, ou la fin d'un monde hardcore.

## Options du monde

À la création, la page **Plus d'options…** règle chaque point : faim, soif, endurance, température, dégâts de chute, vitesse de la faim et de la soif, monstres, fluides, jour et nuit, feu, objets usés, mobilité de l'équipement, aimants de rangement, durée des objets au sol, affaires à la mort hors de Terra, et ce qui est **à découvrir** ou **tout connu** (recettes, statistiques, sorts, bestiaire, histoire). En jeu, `/gamerule` lit et change ces options.

## Commandes autorisées

Une option de la création : interdites par défaut en survie, autorisées en créatif. Quand une commande de triche a servi, le monde porte une petite **invite dorée** dans la liste des mondes ; les progrès comptent quand même.

## Hardcore

Une seule vie (survie seulement). À la mort, on peut seulement **regarder le monde en spectateur** ou quitter : le monde est terminé. Un **cœur rouge** marque un monde hardcore dans la liste, un **cœur gris** un monde hardcore terminé.

## Découverte en jeu

L'écran « Nouveau monde » montre chaque option, la liste des mondes leurs marques, et `/help gamemode`, `/help gamerule` décrivent les commandes.
