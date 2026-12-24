# PROGRESS — Strata Mundi

## État

- **Version en cours** : v0.4 — Créatures, commencée le 23/12/2026 avec l'accord de l'utilisateur. Fichier : `docs/versions/v0.4.md`.
- **Dernière version terminée** : v0.3 — Survie. Détail, mesures et façon de tester : `docs/versions/v0.3.md`. Le tag `v0.3.0` reste à envoyer par l'utilisateur, sur le commit `24c2db9` (la session cloud reçoit une erreur 403).
- v0.2.1, v0.2 et v0.1 terminées : détail dans `docs/versions/`.
- **Dernière session** : 24/12/2026.

### Jalons de la v0.4

- [x] J1 — Modèles et animation
  - [x] J1a — Format des modèles et des animations en pack, textures générées, pose calculée dans `core` (sans GPU)
  - [x] J1b — Rendu instancié, élimination hors champ, niveaux de détail, interpolation, captures
  - [x] J1c — Corrections de la revue (D162)
- [ ] J2 — Modèle du joueur
  - [x] J2a — Modèle du joueur, vues 1re et 3e personne (F5), bras et objet tenu
  - [x] J2b — Armure, sac à dos, cape et accessoires visibles
  - [ ] J2c — Skins : PNG documenté, éditeur simple en jeu
  - [ ] J2d — Cosmétiques : emplacements d'apparence, teintures d'équipement, chapeaux et vêtements
- [ ] J3 — Physique et pathfinding
- [ ] J4 — IA comportementale
- [ ] J5 — Apparition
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
- **J2c, skins** : places de la peau dans `docs/guide-textures.md`. `CreaturePipeline::set_custom_skin` écrit la peau choisie dans sa place réservée ; à rappeler après chaque `load`, qui l'oublie. `show_body` et `show_hands` prennent `rig.skin` : y mettre `frame.custom_skin` quand il existe. Couleurs : rampes `player_*`. L'aperçu de l'éditeur peut venir de `avatar::portrait` (sans carte graphique) : il prend `rig.skin`, lui ajouter une peau choisie, et la compter dans `Screens::portrait` (ce qui décide de le redessiner).
- **J2d, cosmétiques** (D163) : remplir `SeenItem` (`item` = l'apparence choisie, `tint` = la teinture) dans `ClientInventory::seen_worn` ; tout le reste suit (corps, manches, mobs), sauf `rig::draw`, qui ignore encore la teinte. Vêtements et chapeaux : fichiers `worn_looks/`, sans code. Le portrait ne montre pas les objets en main ; coiffe déjà peinte dans la couche du dessus de la tête.
- **À essayer en jeu (J2a, J2b)** : le ressenti (vitesse de la caméra, balancement, coups, cape) n'a été vu que sur des images fixes.
- **Monstres en armure (J8)** : modèles `over: "strata:zombie"` ajoutés aux objets par `worn_looks/` (peau par modèle avec `skins`), puis `content.worn_looks.over(pièces, modèle)` et `ClientEntities::dress`. Le corps au sol ne monte que pour le joueur (`Avatar::lowest`).
- **Mobs (J3 et suivants)** : envoyer `EntitySpawned`, `EntityMoved`, `EntityLooked`, `EntityActed` (`Die`, puis `EntityRemoved`). `Puppet` ne sait pas encore si une créature est en l'air ou au repos (`Posing::stance`) : il faudra un message. Petits : `ClientEntities::resize` ; il manque l'échelle dans le protocole et une boîte de visée à la même taille. Grosse tête : modèle séparé (D162).
- **Combat** : les mobs ont une `Health` et un `Body` dans l'ECS ; `Game::danger_near` (lit) les voit déjà. Leurs coups utilisent le type `strata:attack` et `Game::hurt`. `attack_entity` ne vise que les mannequins (`target_box`) : y ajouter la boîte des mobs. L'effet `strata:bleeding` est prêt. L'usure de l'arme compte déjà comme une utilisation (`wear_held`).
- **À la mort d'un mob** : expérience par `Game::spawn_xp`, statistique `strata:mob_kills`, et `progress(Event::Defeated(kind))` (aucun appelant aujourd'hui).
- **Options à remontrer** : `monsters` et `discover_bestiary` (`GAME_RULES`, `FIELDS`, `world_options.ron`). Les spectateurs doivent être invisibles pour les mobs.
- **Journal et progrès** : remplir `JournalSection::Bestiary` ; nouveaux onglets par fichiers `advancement_tabs/`.
- **Blocs** : les mobs respectent portes et barrières (`barrier()` = 1,5 bloc).
- **Butin** : peaux et tonte remplacent les recettes provisoires du cuir (tannerie) et de la laine (métier à tisser, `strata:wool`).

### Plus tard

- **v0.5** : météo et saisons = contributions de température dans `Surroundings::extra`.
- **v0.7** : la carte du camp (`hint` de `start_camp.ron`) peut viser le premier village ; nouveaux repères = entrées de `Game::landmarks` et couleur `landmark_<nom>` dans le thème ; onglet Quêtes dans `JournalSection::ALL` et `journal.ron`.
- **v0.9** : la magie paie par `pay_xp(XpCost::Points | Levels)` ; remontrer `discover_spells` ; onglet Sorts.
- **v0.10** : remontrer `away_death` (`WorldMeta::away_death`).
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
| 100 panneaux : rien ne change / tout change | 7,8 µs / 0,41 ms |
