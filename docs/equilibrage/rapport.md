# Rapport d'équilibrage

Fichier généré : ne pas le modifier à la main. Les tableaux complets sont dans les fichiers `.csv` de ce dossier ; le mode d'emploi est dans `docs/explications/outils-equilibrage.md`.

Empreinte des packs : `7d2b39f3d093d73d`. Si elle change, relancer `cargo run --release -p balance -- export`.

## En bref

- Palier `iron`, cible 1 h : équipement complet en **0,92 h**, dans la cible ; première pioche en **0,17 h**, **HORS CIBLE : trop court**.
- Palier `diamond`, cible 5 h : équipement complet en **4,28 h**, dans la cible ; première pioche en **1,36 h**, **HORS CIBLE : trop court**.
- `equilibrage.md` ne dit pas si un palier est atteint à la première pioche ou à l'équipement complet. Cet outil retient l'**équipement complet** ; le verdict dépend de ce choix, que l'utilisateur peut trancher autrement.
- **56 objets** n'ont aucune source en survie (liste en fin de rapport).
- Monstres, boss et sorts n'existent pas encore (v0.4, v0.6, v0.9) : ni tableau ni simulation. La cible « voie mécanique 1,5 fois plus longue que la magie » ne se mesure pas non plus avant ces versions.

## Du premier arbre au diamant

### Hypothèses

Fixées avant de voir les résultats ; pour atteindre une cible, on change les packs, jamais ces lignes. Un joueur moyen :

- marche à 4,3 blocs/s ;
- 0,25 s pour viser le bloc suivant ;
- 2 s par fabrication ;
- attend devant le four 25 % du temps de cuisson ;
- en surface, voit une bande de 16 blocs de large ;
- en grotte, découvre 3 blocs de sol par seconde (torches, détours, culs-de-sac) ;
- sous terre, passe 50 % du temps en tunnel (2 × 1), le reste en grotte ;
- creuse un escalier jusqu'aux minerais, le prolonge pour descendre plus bas, et y fait 2 allers-retours par palier ;
- joue 2 s pour 1 s de travail utile (nuits, repas, construction, rangement, hésitations) ;
- ne se sert ni du coffre du camp de départ, ni des grands gisements exprès ;
- a « atteint » un palier quand il porte pioche, hache, pelle, épée et armure de plates de ce matériau.

Les minerais viennent de **2592 colonnes** générées dans plusieurs mondes (`minerais.csv`), les temps de casse et les coûts des packs. Une estimation est « hors cible » à plus de 1,5 fois ou moins de 1/1,5 de la cible.

### Étapes (minutes de travail utile)

| Étape | Récolte | Minage | Escaliers | Fabrication | Total | Minerais | Pioches usées |
| --- | --- | --- | --- | --- | --- | --- | --- |
| établi, pioche en bois | 0,2 | 0 | 0 | 0,2 | 0,3 |  | 0 |
| outils en pierre, four | 0,5 | 0 | 0 | 0,3 | 0,8 |  | 0 |
| première pioche (iron) | 0,1 | 2 | 1,8 | 0,2 | 4,1 | 3 `strata:iron_ore` | 0,52 |
| tout l'équipement (iron) | 1 | 19,5 | 0,4 | 1,5 | 22,3 | 29 `strata:iron_ore` | 4,96 |
| première pioche (diamond) | 0 | 8,4 | 4,7 | 0,2 | 13,3 | 3 `strata:diamond_ore` | 0,97 |
| tout l'équipement (diamond) | 0,6 | 84,1 | 1,2 | 1,6 | 87,5 | 30 `strata:diamond_ore` | 9,74 |

### Si les hypothèses changent (heures de jeu)

| Cas | Pioche en fer | Équipé en fer | Pioche en diamant | Équipé en diamant |
| --- | --- | --- | --- | --- |
| Joueur moyen | 0,17 | 0,92 | 1,36 | 4,28 |
| Seulement des tunnels | 0,23 | 1,52 | 2,29 | 8,44 |
| Seulement des grottes | 0,15 | 0,67 | 1,02 | 2,9 |
| Joueur efficace (1,5 s par seconde utile) | 0,13 | 0,69 | 1,02 | 3,21 |
| Joueur flâneur (3 s par seconde utile) | 0,26 | 1,38 | 2,04 | 6,41 |

## Combat

Coups chargés à fond, sans critique, contre un joueur de 20 points de vie portant les plates du palier (bonus d'ensemble compris) : coups, secondes, part de l'épée usée. `equilibrage.md` ne fixe pas encore de cible chiffrée : à lire comme une comparaison entre paliers. Le poing frappe plus vite que l'invulnérabilité qui suit un coup : un coup sur deux ne fait rien.

| Arme | Armure | Coups | Secondes | Épée usée | Plastron usé |
| --- | --- | --- | --- | --- | --- |
| poing | sans armure | 39 | 9,5 | 0 % | 0 % |
| poing | plates `gold` | 73 | 18 | 0 % | 33,04 % |
| poing | plates `iron` | 87 | 21,5 | 0 % | 18,33 % |
| poing | plates `diamond` | 117 | 29 | 0 % | 11,17 % |
| épée `wood` | sans armure | 5 | 2,6 | 8,47 % | 0 % |
| épée `wood` | plates `gold` | 10 | 5,85 | 16,95 % | 8,93 % |
| épée `wood` | plates `iron` | 11 | 6,5 | 18,64 % | 4,58 % |
| épée `wood` | plates `diamond` | 15 | 9,1 | 25,42 % | 2,84 % |
| épée `stone` | sans armure | 4 | 1,95 | 3,05 % | 0 % |
| épée `stone` | plates `gold` | 8 | 4,55 | 6,11 % | 7,14 % |
| épée `stone` | plates `iron` | 9 | 5,2 | 6,87 % | 3,75 % |
| épée `stone` | plates `diamond` | 12 | 7,15 | 9,16 % | 2,27 % |
| épée `gold` | sans armure | 4 | 1,95 | 8,33 % | 0 % |
| épée `gold` | plates `gold` | 8 | 4,55 | 16,67 % | 7,14 % |
| épée `gold` | plates `iron` | 9 | 5,2 | 18,75 % | 3,75 % |
| épée `gold` | plates `diamond` | 12 | 7,15 | 25 % | 2,27 % |
| épée `iron` | sans armure | 3 | 2,5 | 1,2 % | 0 % |
| épée `iron` | plates `gold` | 5 | 5 | 2 % | 8,93 % |
| épée `iron` | plates `iron` | 5 | 5 | 2 % | 4,17 % |
| épée `iron` | plates `diamond` | 7 | 7,5 | 2,8 % | 2,65 % |
| épée `diamond` | sans armure | 3 | 1,3 | 0,19 % | 0 % |
| épée `diamond` | plates `gold` | 6 | 3,25 | 0,38 % | 5,36 % |
| épée `diamond` | plates `iron` | 7 | 3,9 | 0,45 % | 2,92 % |
| épée `diamond` | plates `diamond` | 9 | 5,2 | 0,58 % | 1,7 % |

## Production

### Fours

Sans module, une cuisson ordinaire de 10 s :

| Four | Cuissons par heure | Cuissons par charbon | Une pile de 64 (min) |
| --- | --- | --- | --- |
| `strata:blast_furnace` | 720 | 8 | 5,33 |
| `strata:diamond_blast_furnace` | 2400 | 16 | 1,6 |
| `strata:diamond_furnace` | 1200 | 16 | 3,2 |
| `strata:diamond_smoker` | 2400 | 16 | 1,6 |
| `strata:furnace` | 360 | 8 | 10,67 |
| `strata:gold_blast_furnace` | 1440 | 12 | 2,67 |
| `strata:gold_furnace` | 720 | 12 | 5,33 |
| `strata:gold_smoker` | 1440 | 12 | 2,67 |
| `strata:iron_blast_furnace` | 900 | 10 | 4,27 |
| `strata:iron_furnace` | 450 | 10 | 8,53 |
| `strata:iron_smoker` | 900 | 10 | 4,27 |
| `strata:smoker` | 720 | 8 | 5,33 |

### Minage

Blocs de minerai par heure de travail utile, tunnels et grottes mêlés, avec la pioche de chaque palier (vide : palier trop faible) :

| Pioche | strata:coal_ore | strata:copper_ore | strata:diamond_ore | strata:gold_ore | strata:iron_ore |
| --- | --- | --- | --- | --- | --- |
| wood | 104 |  |  |  |  |
| stone | 110 | 98 |  |  | 89 |
| gold | 139 | 127 | 25 | 60 | 113 |
| iron | 121 | 110 | 21 | 52 | 98 |
| diamond | 129 | 117 | 23 | 55 | 104 |

Aucune machine n'existe encore : la cible de la voie mécanique se mesurera avec elles.

## Objets sans source en survie

Ni trouvés dans le monde, ni fabriqués, ni dans le camp de départ :

- `strata:bedrock` (Socle)
- `strata:brown_mushroom_block` (Bloc de champignon brun)
- `strata:cave_prowler_head` (Tête de rôdeur des grottes)
- `strata:chicken_head` (Tête de poule)
- `strata:coal_ore` (Minerai de charbon)
- `strata:cow_head` (Tête de vache)
- `strata:deep_coal_ore` (Minerai de charbon profond)
- `strata:deep_diamond_ore` (Minerai de diamant profond)
- `strata:diamond_ore` (Minerai de diamant)
- `strata:dog_head` (Tête de chien)
- `strata:farmland` (Terre labourée)
- `strata:ferret_head` (Tête de furet)
- `strata:giant_bat_head` (Tête de chauve-souris géante)
- `strata:giant_firefly_head` (Tête de luciole géante)
- `strata:giant_tortoise_head` (Tête de tortue géante)
- `strata:glowstone` (Pierre lumineuse)
- `strata:grass_block` (Bloc d'herbe)
- `strata:horse_head` (Tête de cheval)
- `strata:ice` (Glace)
- `strata:mycelium` (Mycélium)
- `strata:parrot_head` (Tête de perroquet)
- `strata:pig_head` (Tête de cochon)
- `strata:podzol` (Podzol)
- `strata:portal` (Portail d'essai)
- `strata:puffball_head` (Tête de vesse-de-loup marcheuse)
- `strata:rabbit_head` (Tête de lapin)
- `strata:red_mushroom_block` (Bloc de champignon rouge)
- `strata:sardine_head` (Tête de sardine)
- `strata:sheep_head` (Tête de mouton)
- `strata:skeleton_head` (Tête de squelette)
- `strata:snowy_grass_block` (Bloc d'herbe enneigé)
- `strata:spider_head` (Tête d'araignée)
- `strata:trout_head` (Tête de truite)
- `strata:wildcat_head` (Tête de chat sauvage)
- `strata:wolf_head` (Tête de loup)
- `strata:zombie_head` (Tête de zombie)
- `strata:arrow` (Flèche)
- `strata:beef` (Bœuf cru)
- `strata:chicken` (Poulet cru)
- `strata:cooked_beef` (Bœuf grillé)
- `strata:cooked_chicken` (Poulet rôti)
- `strata:cooked_mutton` (Mouton grillé)
- `strata:cooked_porkchop` (Côtelette de porc grillée)
- `strata:cooked_rabbit` (Lapin rôti)
- `strata:cooked_sardine` (Sardine grillée)
- `strata:cooked_trout` (Truite grillée)
- `strata:egg` (Œuf)
- `strata:feather` (Plume)
- `strata:fried_egg` (Œuf au plat)
- `strata:milk_bucket` (Seau de lait)
- `strata:mutton` (Mouton cru)
- `strata:porkchop` (Côtelette de porc crue)
- `strata:rabbit` (Lapin cru)
- `strata:rabbit_hide` (Peau de lapin)
- `strata:sardine` (Sardine crue)
- `strata:trout` (Truite crue)
