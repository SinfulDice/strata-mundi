# Combat, mort, lit, tombe et statistiques

## À quoi ça sert

Le jalon 10 de la v0.3 rend la survie risquée : on **frappe** (avec un temps de recharge façon Minecraft 1.9), on peut **mourir** (on perd ses affaires, ou elles vont dans une **tombe**, ou on les garde : option de monde), on revient à son **lit** et le jeu **compte** tout ce qu'on fait. Les créatures arrivent en v0.4 : pour l'instant on s'entraîne sur un **mannequin**.

## Comment ça marche

```mermaid
graph TD
    C[Clic gauche sur une entité] -->|WorldAction::Attack| S[Serveur : portée, ligne de vue]
    S --> K[Charge depuis le dernier coup, arme tenue]
    K --> D[Game::hurt : armure, résistances, invulnérabilité]
    D --> M[Mannequin : total, recul, ne meurt pas]
    D -->|Struck| HUD[Nom, dégâts, total au-dessus du viseur]
    H[Toute source de dégâts] --> D2[Game::hurt du joueur] --> Z{Vie à 0 ?}
    Z -->|oui| DIE[die : lâcher, tombe ou garder ; XP ; message ; stats]
    DIE -->|Died| E[Écran de mort]
    E -->|Respawn| R[respawn : lit ou point d'apparition, jauges pleines]
```

- **Un coup** : le client vise l'entité la plus proche sur le rayon du regard (comme pour un bateau) et envoie `Attack`. Le serveur décide : la cible doit avoir de la vie, être à portée (3,5 blocs, plus une marge) et **visible** (aucun bloc solide entre les yeux et elle : un lancer de rayon). La **charge** vaut le temps écoulé depuis le dernier coup divisé par le temps de recharge de l'arme (20 ticks ÷ vitesse d'attaque). Les dégâts valent `dégâts × (0,2 + 0,8 × charge²)`, ×1,5 si le coup est **critique** (charge ≥ 0,9 et joueur en train de tomber). Les fonctions pures sont dans `core::survival::combat` (testées sans jeu).
- **Ce que coûte un coup** : de l'endurance et un peu de faim (`Exertion::attacks`), une usure de l'arme (deux pour un outil qui n'est pas une arme). Les coups reçus usent l'**armure** portée (`Game::wear_armor`) : une utilisation par tranche de 4 points de dégâts, au moins une.
- **Le mannequin** est une entité de pack (`entities/training_dummy.ron`, champ `dummy`) posée par son objet comme un bateau. Il a une `Health` dans l'ECS, donc `Game::hurt` fonctionne sur lui comme sur n'importe quel corps ; sa vie ne descend jamais sous 1 et revient au complet après 5 secondes de calme. Il tombe et glisse comme un objet au sol (`step_item`) quand on le repousse.
- **La mort** remplace l'évanouissement provisoire du jalon 8. `Game::die` ferme l'écran ouvert (le curseur et la grille reviennent dans l'inventaire), puis selon l'option : **lâcher** (toutes les cases tombent autour du corps, l'XP aussi, avec un délai de ramassage), **tombe** (tout part dans une pierre tombale) ou **garder**. Le joueur reste « mort » (`Game::dead`) : ses entrées sont comptées mais vides, ses clics refusés, jusqu'au message `Respawn`. Une sauvegarde faite sur l'écran de mort le garde mort à la réouverture.
- **Les messages de mort** : chaque type de dégâts (`damage_types/*.ron`) dit combien de variantes il a (`death_messages: 3`) ; le serveur en tire une au hasard et envoie la clé de traduction (`death-strata-fall-2`), le client la traduit. Une cause sans messages prend les génériques (`death-generic-n`). Un test vérifie que toutes les clés existent en fr, en et lol.
- **Le lit** est fait de deux blocs « orientés » (`beds/red_bed.ron` relie le pied et la tête). Un clic droit enregistre le point de réapparition ; la nuit, sans danger proche (toute créature vivante à moins de 8 blocs : les mobs de la v0.4 seront pris en compte sans rien changer), le joueur se couche ; après 100 ticks, `Game::take_morning` dit au serveur d'avancer l'heure jusqu'au matin. Une moitié cassée emporte l'autre (`settle_beds`), et un lit disparu ou sans place autour renvoie au point d'apparition du monde avec un message.
- **La tombe** est un bloc incassable (dureté −1) et ininflammable avec une entité de bloc : ses cases sont rangées **au même indice** que l'inventaire (47 cases, puis les extras), plus le propriétaire et l'XP dans les données. Elle se pose sur la case libre la plus proche, en remontant hors de la lave, de l'eau ou du vide. Le clic droit du propriétaire remet chaque pile à sa case si elle est libre, ailleurs sinon, et au sol en dernier recours.
- **Les statistiques** (`core::stats`) sont deux tables : une valeur par statistique (`strata:jumps`) et une par statistique et par bloc ou objet (`strata:mined` → `strata:stone`). Les distances sont en centimètres, le temps en ticks, les dégâts en dixièmes de point : que des entiers, faciles à sauvegarder. Le pack liste celles qu'on affiche (`statistics/`), le serveur compte, le client demande (`AskStatistics`) et affiche par onglets.

## Comment le tester en jeu

1. Créez un monde en survie (« À la mort » : essayez les trois valeurs). Fabriquez un mannequin (tissu, laine, bâton), posez-le, frappez-le avec une épée : son nom et les dégâts s'affichent, et la petite barre sous le viseur montre la recharge.
2. Sautez et frappez en retombant : « coup critique ! ».
3. Fabriquez un lit (laine et planches), clic droit dessus la nuit : l'écran s'assombrit et le jour se lève.
4. Sautez d'une falaise : écran de mort, message drôle, coordonnées de vos affaires (ou de la tombe). Réapparaissez près du lit.
5. Menu pause → Statistiques.

<details><summary>Côté Rust</summary>

- **`Option<Option<T>>`** : `Game::bed_head` renvoie `None` (pas de place pour la tête : on refuse), `Some(None)` (ce n'est pas un lit : rien à faire de plus) ou `Some(Some(tête))`. Ça évite un type d'énumération pour trois cas simples.
- **`std::mem::replace`** : la tombe prend tout l'inventaire d'un coup en le remplaçant par un inventaire vide (`mem::replace(&mut inventory.slots, Container::new(..))`) : aucune copie, donc aucun risque de dupliquer un objet.
- **`#[serde(default)]`** : les nouveaux champs des sauvegardes (lit, mort en cours, statistiques, options de monde) prennent leur valeur par défaut dans les mondes plus anciens, qui s'ouvrent donc sans migration.
- **`saturating_add`** : les compteurs de statistiques s'arrêtent à la valeur maximale au lieu de déborder (un débordement ferait planter en debug).

</details>
