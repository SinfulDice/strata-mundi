# PROGRESS — Strata Mundi

## État

- **Version en cours** : v0.4 — Créatures, commencée le 23/12/2026 avec l'accord de l'utilisateur. Fichier : `docs/versions/v0.4.md`.
- **Dernière version terminée** : v0.3 — Survie. Détail, mesures et façon de tester : `docs/versions/v0.3.md`. Le tag `v0.3.0` reste à envoyer par l'utilisateur, sur le commit `24c2db9` (la session cloud reçoit une erreur 403).
- v0.2.1, v0.2 et v0.1 terminées : détail dans `docs/versions/`.
- **Dernière session** : 27/12/2026.

### Jalons de la v0.4

- [x] J1 — Modèles et animation
  - [x] J1a — Format des modèles et des animations en pack, textures générées, pose calculée dans `core` (sans GPU)
  - [x] J1b — Rendu instancié, élimination hors champ, niveaux de détail, interpolation, captures
  - [x] J1c — Corrections de la revue (D162)
- [x] J2 — Modèle du joueur
  - [x] J2a — Modèle du joueur, vues 1re et 3e personne (F5), bras et objet tenu
  - [x] J2b — Armure, sac à dos, cape et accessoires visibles
  - [x] J2c — Skins : PNG documenté, éditeur simple en jeu
  - [x] J2d — Cosmétiques : emplacements d'apparence, teintures d'équipement, chapeaux et vêtements
  - [x] J2e — Corrections de la revue de J2d (D165 à D168)
- [x] J3 — Physique et pathfinding
  - [x] J3a — Mobs dans l'ECS : physique partagée avec le joueur, déplacements terrestre, nageur et volant, envoi au client, sauvegarde
  - [x] J3a-bis — Corrections de la revue de J3a : flottaison, sortie des murs, sauvegarde (D169)
  - [x] J3b — Pathfinding A* : threads de travail, budget par tick, cache, niveaux de détail d'IA (D170 à D172)
- [x] J4 — IA comportementale
  - [x] J4a — Architecture décrite en pack, perception (vue, ouïe, mémoire), errer, suivre, fuir, chasser, attaquer
  - [x] J4b — Troupeau et meute, dormir, chercher abri, manger, outil de debug (F3 + I) ; corrections de la revue de J4a (D173 à D180)
- [ ] J5 — Apparition
  - [x] J5a — Règles d'apparition en pack, groupes, limites par catégorie, disparition au loin, option « monstres », réglage du nombre de créatures (D181 à D184)
  - [ ] J5b — Nuits plus dangereuses : obscurité loin des lumières (réglable), monstres plus nombreux loin des lumières et des constructions, équilibrage, captures
  - [ ] J5c — Corrections des revues de J4b et J5
    - Revue de J4b, aucun point bloquant (lignes du commit 629e893) ; le point 4, sorties Criterion suivies par Git, est corrigé :
    - 1. `Gather` (`minds/herd.rs:71-87`, `cow.ron:11`) repart sans pause après un trajet `Partial` ou `Blocked` : la vache reste contre la clôture sans dormir ni brouter. `is_there` (`trip.rs:209`) mesure à plat, `makes_sense` (`bricks.rs:39-42`) en 3D : immobile en pente. Pause dans la brique, mesure à plat des deux côtés, test avec deux groupes séparés par un mur la nuit.
    - 2. `Surround` (`herd.rs:146-165`) oscille avec `hunt` si la place est murée : retenir l'échec quelques secondes, test en couloir.
    - 3. Recherche d'abri (`shelter.rs:105-128`, `minds/mod.rs:79-89`) : zombie immobile 5 à 25 s, budget toujours servi aux mêmes. Faire tourner la priorité, flâner pendant la recherche, test avec 100 zombies. Mesure du J5a (30 s après le lever du jour, trois mondes) : immobilité la plus longue, médiane de 8 à 14 s le jour contre 9 à 12 s la nuit ; tick entier de 0,03 à 0,05 ms.
    - 5. `LOYALTY` (`whom.rs:108`, `minds/mod.rs:212`) jamais appliquée au déplacement (`moves` retiré avant `perform`) : passer `doing.plan.whom` à `quarry`.
    - 6. Comptage des semblables synchronisé (`herd.rs:46-49`) : décaler selon l'index.
    - 7. Recherche de refuge sans budget global par tick (`flight.rs:102-159`).
    - 8. `persistence_tests.rs` : 486 lignes, factoriser `NewWorld`.
    - Revue de J5a, aucun point bloquant (lignes du commit fea5a2a), à corriger :
    - J5a-1. `spawning/settle.rs:26,37` : `is_changed` n'est pas revérifié au moment de peupler ; une terre bâtie peut l'être si l'option est rallumée.
    - J5a-2. `settle.rs:66-71,134`, `place.rs:91,174` : une colonne en attente sans fin (tirage identique) vide le budget et peut bloquer les vagues.
    - J5a-3. `spawning/mod.rs:160-167` : les animaux réduisent la place des monstres (`most - all`) ; garantir une part à chaque catégorie.
    - Mineurs : `place.rs:71-78` (compagnon en vue → `NotNow`) ; `place.rs:189-197` (protéger aussi le lit) ; `settle.rs:27` (file sans borne quand l'option est coupée) ; `save/mobs.rs:271-273` contredit D182 ; `core/src/spawning/load.rs:50-72` (refuser `settles` > 0 avec `vanishes`) ; déterminisme surestimé dans `apparition.md` ; test manquant d'un monstre regardé qui reste (`vanish.rs:59`) ; `spawn_tests.rs` 411 lignes.
- [ ] J6 — Animaux
- [ ] J7 — Familiers combattants
- [ ] J8 — Monstres
- [ ] J9 — Têtes de mobs
- [ ] J10 — Bestiaire du journal
- [ ] J11 — Types de dégâts et effets
- [ ] J12 — Combat
- [ ] J13 — Clôture

## À trancher par l'utilisateur

La liste numérotée complète est dans le rapport de la v0.3 (« Choix à trancher par l'utilisateur »). Sans réponse, la v0.4 garde les valeurs actuelles. Les choix qui orientent la suite :

- **Palier « atteint »** : équipement complet (retenu pour l'instant) ou première pioche ? Les estimations sont dans la cible dans le premier cas, trop courtes dans le second (D152, D156).
- **Notes du camp** : emplacement et texte de la « Note à la lune » ; noms et symboles des deux notes (serpent autour d'une feuille, œil fermé sous un croissant de lune).
- **Eau de mer au seau** : versée loin de la mer, elle devient douce (D157). À garder ou non.
- **Progrès derrière la note du camp** : sans camp, la note, le repas au feu, la nuit sous abri et le lit ne peuvent pas s'accomplir. Leurs recettes s'apprennent autrement (D157). Les rattacher à un autre progrès ?
- **Essais** : ressenti des poids d'armure, FPS sur PC (`perf-reports/`), Direct3D 12 (D103).

## Blocages

Aucun.

## Reports

- **v0.4** : saignement donné par des armes ; protection à 3 % par point à revoir face aux monstres (D155).
- **v0.10 (Infernum)** : source de la pierre lumineuse (D154).
- **Sans version fixée** : blocs gorgés d'eau (drapeau à côté des blocs : écoulement, seaux, nage, lumière, sauvegarde, rendu ; voir la revue du J16a sous D133) ; porte et trappe en fer (D134) ; lits colorés ; motifs d'une bannière lâchée au sol ou en main, dos des bannières ; nourriture dessinée sur le feu de camp ; tente et sac de couchage en 3D ; lumière tenue qui traverse les murs (D116) ; écran d'attente au chargement.
- **À vérifier sur une vraie machine** : DX12 (D103) ; 634 couches de textures (il en faut 2 048 disponibles).
- **Release** : le Flatpak (runtime 25.08) n'a pas été essayé ; il est facultatif et ne bloque plus la publication. La v0.2.1 a un tag mais pas de release, pour cette raison.

## Notes pour les versions suivantes

### v0.4 — Créatures

- **Modèles articulés (J1, D158, D159, D162)** : format dans `strata_core::rig`, dessin dans `strata_client::creatures` et `render/creature_pipeline.rs`. Mode d'emploi : `docs/explications/modeles-et-animation.md`.
- **Têtes de mobs (J9)** (D167) : un objet `equip: Some(Head)` sans `armor`, un fichier `worn_looks/` dont le modèle est `over: "strata:player"`, et une entrée `dyeing/` s'il se teint ; pas de code. L'emplacement d'apparence de la tête l'accepte déjà. `clothes_tests.rs` vérifie toute la catégorie `strata:clothes`.
- **Teinture, reste à faire** (D166) : l'objet en main et l'objet au sol ne montrent pas leur couleur (leurs messages ne portent que l'`ItemId`).
- **À essayer en jeu (J2)** : le ressenti (vitesse de la caméra, balancement, coups, cape), le panneau Tenue et le métier à bannières à la manette n'ont été vus que sur des images fixes et par des tests.
- **Monstres en armure (J8)** : modèles `over: "strata:zombie"` ajoutés aux objets par `worn_looks/` (peau par modèle avec `skins`), puis `content.worn_looks.over(pièces, modèle)` et `ClientEntities::dress`. Le corps au sol ne monte que pour le joueur (`Avatar::lowest`).
- **Créatures (J3a, D169)** : espèce = champ `mob` de `entities/` (`MobDef`) ; mode d'emploi dans `docs/explications/creatures.md`. `/summon <espèce> [x y z]` pour essayer. Tests : `mob_tests::field()` donne un terrain, un poisson et une chauve-souris d'essai.
- **Chemins (J3b, D170 à D172)** : mode d'emploi dans `docs/explications/pathfinding.md`. `Game::mob_go(entity, Aim::{Place, Entity, Away}, courir)`, à redemander à chaque pensée sans coût ; `mob_travel(entity) -> Travel` ; `mob_stop(entity)`. Tant qu'un voyage existe, il écrit `heading`, `run`, `rise` et `jump` ; `look` et `rest` restent à l'IA. Pour bouger à la main : `mob_stop`, puis `ecs.intents`. Tests : `paths.inline = true` (déjà dans `mob_tests::field()`).
- **Comportement (J4a, D173 à D176)** : mode d'emploi dans `docs/explications/comportement-des-creatures.md`. Esprits en pack (`minds/`, `mind_changes/`, `perception.ron`), code dans `core::mind` et `game/minds/`. Tests : `mob_tests::field()` éteint les esprits (`Game::thinking`), `mind_tests::minded()` les allume avec un joueur en survie, `give_mind` donne un esprit à une espèce. `/goto` met l'esprit de côté jusqu'à `/goto stop`.
- **Groupes et besoins (J4b, D177 à D180)** : briques `Gather`, `Spread`, `Surround`, `Sleep`, `Shelter`, `Eat`, code dans `game/minds/{herd,sleep,shelter,graze}.rs`. **F3 + I** en jeu montre comportement, vie, cible, chemin et sens : le premier réflexe quand une créature agit bizarrement. Tests : `mind_group_tests.rs` (meute d'essai), `mind_needs_tests.rs`.
- **Apparition (J5a, D181 à D184)** : mode d'emploi dans `docs/explications/apparition.md`. Règles et catégories en pack, code dans `core::spawning` et `game/spawning/`. Tests : `spawn_tests::land()` (terrain plat, nuit, monstres cherchés à chaque tick), `spawn_land_tests.rs` ; `population.still = true` coupe tout (déjà dans `mob_tests::field()`). `cargo bench -p strata-server --bench spawns` mesure le coût et affiche le nombre de créatures sur trois mondes. Mesuré en cloud : 2,1 µs par tick en moyenne la nuit, 109 µs pour un tick avec recherche, 5,1 µs quand tout le monde est là.
- **Captures d'apparition (J5a)** : `screenshots/spawn-*`, prises dans une vraie partie (Xvfb, `--bench-scene` avec une scène temporaire, graine 7). Celles en ultra ont une distance de vue de 6 au lieu de 16 : à 16, la scène ne démarrait pas après 6 minutes de rendu logiciel, la caméra restant sous le monde. À vérifier sur un PC, où les créatures comptent désormais dans les mesures de `--bench-scene`.
- **Pour J5b** : `Game::suits` (`game/spawning/place.rs`) est la seule porte de toute apparition : y ajouter l'éloignement des lumières et des constructions. La lumière y est déjà connue (`glimpse`, 10 pas de portée, 8 par tick). `ColumnLoader::is_changed` dit si une colonne a été modifiée, sans dire par qui (le camp et un seau d'eau comptent). `room_for` et `every` règlent le nombre. Sur trois mondes, la nuit atteint 35 à 40 monstres en 4 minutes, dont 22 à 27 dehors.
- **Pour J6** : un animal = une règle `creature_spawns/` dans `strata:animals` (limite 50, sous 8 il en revient). À trois mondes, 3 à 18 vaches au départ : revoir `settles` (3 %) quand il y aura plus d'espèces. Le loup : catégorie sans `monsters`, avec ou sans `vanishes`. `habitat: Water` est prêt pour les poissons.
- **Pour J6** : le loup chasse avec `Surround` et `rally` ; le mouton reprend `Gather`, `Spread`, `Sleep` et `Eat` de la vache. Laine et faim : se brancher sur `bites_tick` (`game/minds/graze.rs`), où un repas se termine, même option coupée. À faire : l'herbe broutée ne repousse pas (aucun mécanisme n'existe), la nourriture au sol n'est pas mangée, une peur (voir un loup) ne se transmet pas au troupeau, seul un coup le fait.
- **Pour J7** : suivre son maître et le défendre demandent un nouveau `Who`. Écrire `strata:owner` dans `Mob::data` (`strata:name` pour un nom, `strata:persistent` sinon) : `Mob::is_kept` l'empêche de disparaître et le sort des limites.
- **Pour J8** : `Shoot` et `KeepAway` font un archer, `game/projectiles.rs` porte aussi l'arc du joueur (`Game::launch`). Les flèches touchent les mannequins et ont leur texture, mais ne se ramassent pas. Le zombie cherche l'ombre le jour (`shade`) sans brûler au soleil. Un monstre du matin à moins de 24 blocs du joueur ne disparaît pas ; plus loin et hors de vue, `misplaced` l'emporte en 30 s.
- **Petits, apprivoisement (J6, J7)** : `Game::resize_mob` change boîte, yeux et modèle (grandir attend la place, `Mob::growing`) ; `Mob::age` compte les ticks vécus chargés ; `Mob::data` (clé → valeur) est déjà sauvegardé tel quel. Grosse tête : modèle séparé (D162).
- **Combat** : `attack_entity`, le recul et l'invulnérabilité marchent sur les créatures. Le lit refuse près d'une espèce `hostile`. Leurs coups à elles : type `strata:attack` et `Game::hurt`. L'effet `strata:bleeding` est prêt. L'usure de l'arme compte déjà comme une utilisation (`wear_held`).
- **Butin (J6, J8)** : à ajouter dans `mob_dies` (`game/mobs/life.rs`), qui donne déjà l'expérience, la statistique `strata:mob_kills` et l'événement `Defeated`.
- **Option à remontrer** : `discover_bestiary` (`GAME_RULES`, `FIELDS`, `world_options.ron`).
- **Journal et progrès** : remplir `JournalSection::Bestiary` ; nouveaux onglets par fichiers `advancement_tabs/`.
- **Butin** : peaux et tonte remplacent les recettes provisoires du cuir (tannerie) et de la laine (métier à tisser, `strata:wool`).

### Plus tard

- **v0.5** : météo et saisons = contributions de température dans `Surroundings::extra`.
- **v0.7** : la carte du camp (`hint` de `start_camp.ron`) peut viser le premier village ; nouveaux repères = entrées de `Game::landmarks` et couleur `landmark_<nom>` dans le thème ; onglet Quêtes dans `JournalSection::ALL` et `journal.ron`.
- **v0.9** : la magie paie par `pay_xp(XpCost::Points | Levels)` ; remontrer `discover_spells` ; onglet Sorts.
- **v0.10** : remontrer `away_death` (`WorldMeta::away_death`).
- **v1.0** : messages des créatures lointaines à espacer (bande passante, sans importance en solo).
- **v1.0** : camp rangé au niveau du monde (dette multijoueur, D124).

### Pièges connus

- Chaque bloc ajouté décale l'empreinte de référence du test d'incendie (identifiants numériques) : vérifier que le nombre de blocs brûlés ne change pas.
- Après un changement de recette, d'outil, d'armure ou de génération : relancer `cargo run --release -p balance -- export` (un test le rappelle).
- Une forme de bloc non pleine = une variante de `Shape`, `Form` et `Placement` ; une menuiserie par essence se déclare dans `block_forms/` et `block_families/wood.ron`. Les noms générés demandent `.of` et `.gender` par matériau.
- Les pages du wiki écrites à la main vieillissent : à chaque clôture, chercher « pour l'instant » et « pas encore » dans `wiki-content/`.

## Environnement

- Session cloud : Ubuntu 24.04, 4 cœurs, 15 Go de RAM, sans GPU ; Vulkan logiciel (lavapipe). Mettre `CARGO_INCREMENTAL=0` : le disque est limité.
- Fenêtre et `--bench-scene` sous **Xvfb**. Les clics y arrivent ; le clic droit et les touches n'arrivent pas toujours au jeu. Pour une vraie fenêtre de 800 × 480 : `xdotool windowsize` (la fenêtre ignore `--size`).
- La vitesse de la machine varie du simple au double dans la même heure : comparer deux versions en alternant leurs bancs, et regarder aussi ceux de la CI.
- Machine de l'utilisateur : portable Linux Mint 22.3, i5-1235U, Iris Xe, 16 Go. Console DS pas encore construite.

## Mesures

Dernière valeur de chaque opération ; l'historique est dans les rapports de version.

| Date | Machine | Profil | FPS moyen / 1 % low | Mémoire | Source |
|---|---|---|---|---|---|
| — | PC utilisateur (v0.3) | ultra et DS | **à mesurer** | à mesurer | — |
| 14/11/2026 | PC utilisateur (v0.2.1) | ultra | 82,7 / 37,7 | 311 Mio | `perf-reports/2026-11-14-sinfuldice-njx0pu-ultra-flyover.md` |
| 14/11/2026 | PC utilisateur, 4 cœurs (v0.2.1) | DS | 512,2 / 180,7 (pas une mesure du N100) | 193 Mio | `perf-reports/2026-11-14-sinfuldice-njx0pu-ds-flyover.md` |
| 23/12/2026 | Cloud (v0.3) | DS | sans valeur | 286 Mio (processus : 317) | `perf-reports/2026-12-23-cloud-ds-flyover.md` |

Lancement en cloud : 0,7 s (cible < 5 s). Chargement en profil DS : ≈ 9,8 s (cible < 10 s).

Bancs CPU du 23/12/2026 (cloud, `cargo bench --workspace --bench '*'`, passe la plus calme) :

| Opération | Temps |
|---|---|
| Génération d'une colonne (plaine / montagne / caverne / gisement) | 1,81 / 2,12 / 1,81 / 1,41 ms |
| Carte des biomes d'une colonne | 0,18 ms |
| Lumière d'une colonne / torche posée puis cassée | 1,15 / 0,46 ms (colonne : +12 % depuis la v0.2.1) |
| Maillage : surface / damier / eau / frontière / escaliers et murets | 0,25 / 1,80 / 0,32 / 0,26 / 8,0 ms |
| Teintes d'une colonne / voisinage | 7,9 / 39 µs |
| Grand écoulement | 6,65 ms (+11 % depuis la v0.2.1 en mesures alternées) |
| Incendie de plaine, 40 ticks | 32,2 ms |
| Particules, une image à 2 000 | 0,42 ms (+20 % depuis la v0.2.1 en mesures alternées) |
| Mixage audio, avancé / stéréo | 0,43 ms / 11 µs |
| Intégrité structurelle : bloc dans la pierre / mine qui s'effondre / aperçu | 61 µs / 1,1 ms / 7,8 µs |
| Recherche de chaleur : grotte froide / pièce chauffée | 98 ns / 3,9 µs |
| 100 créatures : de près / au loin / au loin réduit / hors champ | 0,12 / 0,04 / 0,02 / 0,005 ms |
| 100 joueurs de près : nus / en plates, ceinture et cape | 0,079 / 0,120 ms (24/12/2026) |
| Un tick de créatures en marche : 100 / 300 | 0,15 / 0,47 ms, contre 0,28 / 0,87 ms avant J3b (dont physique : 0,11 / 0,35) (24/12/2026) |
| Avec une pause entre les ticks, en marche → en suivant un chemin : 100 / 300 | 0,25 → 0,33 / 0,69 → 0,84 ms (24/12/2026) |
| Créatures au repos : 100 / 300 | 0,015 / 0,047 ms (24/12/2026) |
| Chemin : court / long / impossible / volant impossible | 0,07 / 3,9 / 4,4 / 8,9 ms, hors du tick (instantané : 2,3 µs) (24/12/2026) |
| Un tick de créatures qui pensent : 100 / 300 | 0,16 / 0,37 ms, contre 0,18 / 0,44 ms à J4a en mesures alternées (27/12/2026) |
| En troupeaux de vaches, le jour : 100 / 300 ; endormies : 100 / 300 | 0,17 / 0,47 ; 0,08 / 0,21 ms (27/12/2026) |
| Lumière sur quelqu'un : plaine de jour / de nuit / près d'une torche / grotte | 0,6 / 28 / 7 / 26 µs, contre 0,6 / 83 / 17 / 74 (27/12/2026) |
| 100 panneaux : rien ne change / tout change | 7,8 µs / 0,41 ms |
