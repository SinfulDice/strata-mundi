# Rapport d'équilibrage

Fichier généré : ne pas le modifier à la main. Les tableaux complets sont dans les fichiers `.csv` de ce dossier ; le mode d'emploi est dans `docs/explications/outils-equilibrage.md`.

Empreinte des packs : `105b207222713ca3`. Si elle change, relancer `cargo run --release -p balance -- export`.

## En bref

- Palier `iron`, cible 1 h : équipement complet en **0,86 h**, dans la cible ; première pioche en **0,17 h**, **HORS CIBLE : trop court**.
- Palier `diamond`, cible 5 h : équipement complet en **2,83 h**, **HORS CIBLE : trop court** ; première pioche en **1,18 h**, **HORS CIBLE : trop court**.
- `equilibrage.md` ne dit pas si un palier est atteint à la première pioche ou à l'équipement complet. Cet outil retient l'**équipement complet** ; le verdict dépend de ce choix, que l'utilisateur peut trancher autrement.
- **À revoir** : l'ensemble `diamond` dépasse de 4 points de protection le maximum compté (80 % des dégâts) : son bonus d'ensemble et le renfort ne servent à rien.
- **25 objets** n'ont aucune source en survie (liste en fin de rapport).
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
| tout l'équipement (iron) | 1 | 17,8 | 0,4 | 1,4 | 20,6 | 27 `strata:iron_ore` | 4,54 |
| première pioche (diamond) | 0 | 4,7 | 4,7 | 0,1 | 9,5 | 3 `strata:diamond_ore` | 0,54 |
| tout l'équipement (diamond) | 0,4 | 46,7 | 1,2 | 1,1 | 49,5 | 30 `strata:diamond_ore` | 5,45 |

### Si les hypothèses changent (heures de jeu)

| Cas | Pioche en fer | Équipé en fer | Pioche en diamant | Équipé en diamant |
| --- | --- | --- | --- | --- |
| Joueur moyen | 0,17 | 0,86 | 1,18 | 2,83 |
| Seulement des tunnels | 0,23 | 1,41 | 1,9 | 5,27 |
| Seulement des grottes | 0,15 | 0,63 | 0,9 | 1,97 |
| Joueur efficace (1,5 s par seconde utile) | 0,13 | 0,64 | 0,88 | 2,12 |
| Joueur flâneur (3 s par seconde utile) | 0,26 | 1,29 | 1,76 | 4,24 |

## Combat

Coups chargés à fond, sans critique, contre un joueur de 20 points de vie portant les plates du palier (bonus d'ensemble compris) : coups, secondes, part de l'épée usée. `equilibrage.md` ne fixe pas encore de cible chiffrée : à lire comme une comparaison entre paliers. Le poing frappe plus vite que l'invulnérabilité qui suit un coup : un coup sur deux ne fait rien.

| Arme | Armure | Coups | Secondes | Épée usée | Plastron usé |
| --- | --- | --- | --- | --- | --- |
| poing | sans armure | 39 | 9,5 | 0 % | 0 % |
| poing | plates `gold` | 101 | 25 | 0 % | 45,54 % |
| poing | plates `iron` | 143 | 35,5 | 0 % | 30 % |
| poing | plates `diamond` | 199 | 49,5 | 0 % | 18,94 % |
| épée `wood` | sans armure | 5 | 2,6 | 8,47 % | 0 % |
| épée `wood` | plates `gold` | 13 | 7,8 | 22,03 % | 11,61 % |
| épée `wood` | plates `iron` | 18 | 11,05 | 30,51 % | 7,5 % |
| épée `wood` | plates `diamond` | 26 | 16,25 | 44,07 % | 4,92 % |
| épée `stone` | sans armure | 4 | 1,95 | 3,05 % | 0 % |
| épée `stone` | plates `gold` | 10 | 5,85 | 7,63 % | 8,93 % |
| épée `stone` | plates `iron` | 15 | 9,1 | 11,45 % | 6,25 % |
| épée `stone` | plates `diamond` | 21 | 13 | 16,03 % | 3,98 % |
| épée `gold` | sans armure | 4 | 1,95 | 8,33 % | 0 % |
| épée `gold` | plates `gold` | 10 | 5,85 | 20,83 % | 8,93 % |
| épée `gold` | plates `iron` | 15 | 9,1 | 31,25 % | 6,25 % |
| épée `gold` | plates `diamond` | 21 | 13 | 43,75 % | 3,98 % |
| épée `iron` | sans armure | 4 | 1,95 | 1,6 % | 0 % |
| épée `iron` | plates `gold` | 9 | 5,2 | 3,6 % | 8,04 % |
| épée `iron` | plates `iron` | 12 | 7,15 | 4,8 % | 5 % |
| épée `iron` | plates `diamond` | 17 | 10,4 | 6,8 % | 3,22 % |
| épée `diamond` | sans armure | 3 | 1,3 | 0,19 % | 0 % |
| épée `diamond` | plates `gold` | 8 | 4,55 | 0,51 % | 7,14 % |
| épée `diamond` | plates `iron` | 11 | 6,5 | 0,7 % | 4,58 % |
| épée `diamond` | plates `diamond` | 15 | 9,1 | 0,96 % | 2,84 % |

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
| gold | 139 | 127 | 45 | 60 | 113 |
| iron | 121 | 110 | 39 | 52 | 98 |
| diamond | 129 | 117 | 41 | 55 | 104 |

Aucune machine n'existe encore : la cible de la voie mécanique se mesurera avec elles.

## Objets sans source en survie

Ni trouvés dans le monde, ni fabriqués, ni dans le camp de départ :

- `strata:bedrock` (Socle)
- `strata:brown_mushroom_block` (Bloc de champignon brun)
- `strata:coal_ore` (Minerai de charbon)
- `strata:deep_coal_ore` (Minerai de charbon profond)
- `strata:deep_diamond_ore` (Minerai de diamant profond)
- `strata:diamond_ore` (Minerai de diamant)
- `strata:farmland` (Terre labourée)
- `strata:glowstone` (Pierre lumineuse)
- `strata:grass_block` (Bloc d'herbe)
- `strata:ice` (Glace)
- `strata:lantern` (Lanterne)
- `strata:mycelium` (Mycélium)
- `strata:podzol` (Podzol)
- `strata:portal` (Portail d'essai)
- `strata:red_mushroom_block` (Bloc de champignon rouge)
- `strata:snowy_grass_block` (Bloc d'herbe enneigé)
- `strata:bucket` (Seau)
- `strata:flint_and_steel` (Briquet)
- `strata:fuel_module` (Module d'économie)
- `strata:lava_bucket` (Seau de lave)
- `strata:moon_note` (Note à la lune)
- `strata:recipe_page_utilities` (Page de recettes : cordages)
- `strata:recipe_page_writing` (Page de recettes : écriture)
- `strata:tank_upgrade` (Amélioration de réservoir)
- `strata:water_bucket` (Seau d'eau)
