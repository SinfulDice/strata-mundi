# PROGRESS — Strata Mundi

## État

- **Version en cours** : v0.3 — Survie. Détail : `docs/versions/v0.3.md`.
- **Jalon en cours** : 11 — Options de monde et modes
  - [x] J1 Objets et inventaire (piles, durabilité, métadonnées, 27+9+4+1, glisser-déposer, tri, verrouillage, dépôt rapide, recherche, objets lâchés, coffres, tonneaux)
  - [x] J2 Récolte (temps de casse, fissures, tables de butin, outil requis)
  - [x] J3 Craft (2×2, établi, recettes en pack, livre de recettes, fours/fumoir/haut fourneau, tailleur de pierre, fours améliorables)
    - [x] J3a grille/recettes/livre (recettes et tags en pack, 2×2 et établi 3×3 côté serveur, Maj-clic, restes, recettes apprises et expérimentation, option « recettes à découvrir », journal avec livre de recettes)
    - [x] J3b fours, tailleur, fours améliorables (combustibles, cuisson et taille en pack, façade orientée et allumée, fours actifs seulement, kits sur place, modules, écrans, sauvegarde)
  - [x] J4 Outils, armes, armures (tiers, poids, outils spécialisés, marteau de mineur, durabilité, améliorations génériques, réparation)
    - [x] J4a tiers, outils, armes, armures, outils spécialisés, durabilité (tiers et poids d'armure en pack, pioche/hache/pelle/houe/épée par tier, cisailles, faucille, burin, outil multi-usage, armures légère/intermédiaire/lourde, protection dans l'inventaire, option « objets usés » ; armure portée non dessinée faute de modèle de joueur en 3e personne, D076)
    - Note pour J13 : les statistiques des infobulles (dégâts, protection, emplacements) passent toutes par `Content::stats_known` (toujours vrai) : y brancher le savoir.
    - [x] J4b marteau de mineur, améliorations génériques, enclume, réparation (améliorations en pack par briques, calcul unique des statistiques, non-cumul, enclume et son écran, réparation par matériau ou objet identique, marteaux à zone 3×1 → 5×5, contour et choix de zone ; XP affichée mais offerte jusqu'au J9 : `Game::can_pay_xp`/`pay_xp`, D082 ; pas d'usure d'enclume)
  - [x] J5 Accessoires et sets
    - [x] J5a emplacements d'accessoires (46 cases, migration), stats portées uniques (armure + accessoires + sets, non-cumul), sets en pack, mobilité (double saut, esquive, escalade) partagée serveur/client, option de monde, joaillier (établi générique `Bench`, `bench_recipes/`), accessoires et bottes, laine provisoire, wiki
    - [x] J5b captures (inventaire, infobulle d'ensemble fr/en/lol, joaillier, DS), docs (accessoires-et-sets.md, D086-D089, équilibrage), wiki
    - Note pour J6 : forge, tannerie, métier à tisser = établis `Bench` (D089) ; y déplacer les bottes de mobilité (armurier). Note pour J8 : lire `WornStat::MaxHealth`, `Breath`, `Insulation` dans `worn_stats`. Note pour J13 : recettes d'établi toutes connues.
  - [x] J6 Stations de travail spécialisées (forge avec charbon en ingrédient, tannerie, métier à tisser sur l'établi générique ; armures, anneaux, écailles, bottes de mobilité, cuir, tissu, laine, cape déplacés à leur station ; écran propre par établi : `benches/` (disposition, couleur), bandes, aide, liste qui défile ; page wiki « Stations de travail » ; D091-D092)
    - Note pour J7 : convertir d'abord les modules de four en améliorations (D085). Note pour v0.4 : cuir et laine provisoires déjà à la tannerie et au métier, remplacer les ingrédients par peaux et laine de mouton.
  - [x] J7 Rangement (sac à dos, bourses, coffres et tonneaux améliorables)
    - [x] J7a convergence des modules de four en améliorations (un seul système, migration des sauvegardes), coffres et tonneaux par tier en pack (bois 27, fer 45, or 63, diamant 81 ; 0 à 3 emplacements), kits sur place (coffre double : deux kits), tri, filtre, compression (pépites, blocs), destruction, aimant (option de monde), écran qui défile et panneau d'améliorations à la manette, textures par tier, wiki « Rangement », D093-D096
    - [x] J7b sac à dos (case du dos, contenu dans l'objet, touche B / croix haut et clic droit, posé comme un bloc sans jamais perdre son contenu, tiers cuir → diamant par kit sur le sac posé, ramassage, nourrissage préparé, établi intégré, réservoir, pas de sac dans un sac), bourses et sacoches par tag, sauvegarde par nom des piles portées, wiki, D097-D098
    - Note pour J8 : brancher la brique `Feed` (`Upkeep::feed` d'un sac porté) sur la faim. Note pour J10 : à la mort, un sac tombe entier (contenu dans l'objet) ; la tombe le garde tel quel.
    - Note pour J11 : l'option de monde « Aimants » (`WorldMeta::storage_magnets`) doit devenir modifiable par `/gamerule`.
  - [x] J8 Jauges de survie (vie, faim, soif, température, endurance, dégâts, soins, HUD)
    - [x] J8a vie, faim/saturation, soif (bouteilles, gourde, eau salée à purifier, boire accroupi à la source), endurance (armure lourde), souffle, dégâts (chute, noyade, lave, feu, suffocation, faim, soif, saignement) avec armure, résistances et invulnérabilité, effets non cumulables, nourriture et soins en pack, manger en maintenant le clic, nourrissage du sac, HUD (barres déplaçables, éclair et secousse réglables), options de monde, sauvegarde, évanouissement provisoire au lieu de la mort (D099-D101)
    - [x] J8b température (contributions nommées en pack : biome jour/nuit, nuit, altitude, eau et humidité, source de chaleur la plus forte, abri, vêtements, dimension, contributions en plus ; lissage ; zones froid/chaud puis gel/coup de chaleur avec résistances ; échelle du HUD, ligne, conseil, bords givrés ou chauds réglables ; option de monde ; sauvegarde ; feu de camp ; wiki « Température », D102)
    - Note pour J14 : feu de camp prêt (chaleur, lumière) ; la cuisson sur le feu de camp reste à faire. Note pour v0.5 : météo et saisons = contributions dans `Surroundings::extra`.
    - Note pour J10 : remplacer `Game::faint` par la mort ; attaques = `Exertion::attacks` et `Game::hurt` ; usure de l'armure sous les coups ; effet `strata:bleeding` prêt pour les armes. Note pour J9 : barre `experience` déjà dans le HUD (jauge optionnelle, `Bars::gauge`). Note : la jauge de progression du clic droit n'a pas pu être capturée sous Xvfb (le clic droit simulé n'arrive pas au jeu) ; testée côté serveur.
  - [x] J9 Expérience (points et niveaux, courbe en pack `experience.ron`, orbes en pack : attirance, ramassage, fusion par grille, durée de vie, limite ; minerais par tables de butin, four au retrait des résultats et four cassé ; enclume payée en niveaux avec prix coloré et refus, gratuite en créatif ; barre et niveau au HUD ; `/xp` ; sons ; sauvegarde ; wiki « Expérience » ; D104)
    - Note pour J10 : la mort lâche `Experience::death_drop` (7 par niveau, 100 au plus, `experience.ron`) en orbes avec `Game::spawn_xp`, puis remet les points à zéro (`set_experience`). Note pour v0.4 : les mobs donnent leur XP par `spawn_xp`. Note pour v0.9 : la magie paie par `pay_xp(XpCost::Points | Levels)`. Le refus d'enclume n'est écrit que dans la note rouge de l'écran et la console (les `Feedback` ne s'affichent qu'en console).
  - [x] J10 Combat simple et mort (lit, tombe, messages, statistiques) : coups chargés façon 1.9 (portée et ligne de vue vérifiées par le serveur, critiques en tombant, recul, endurance, usure de l'arme et de l'armure, indicateur de recharge réglable), mannequin d'entraînement (entité de pack, dégâts affichés, ne meurt pas) ; mort façon Minecraft (écran de mort, toutes les cases et l'XP lâchées, réapparition), option « À la mort : tout lâcher / tombe / tout garder » et hardcore à la création du monde ; messages de mort humoristiques par cause (3 variantes, fr/en/lol) ; lit (deux blocs en pack `beds/`, point de réapparition, nuit sautée avec fondu, danger proche, lit cassé ou obstrué) ; tombe protégée (cases rendues aux mêmes indices, propriétaire, XP, remonte hors de la lave et du vide) ; statistiques en pack (`statistics/`, sauvegardées, écran depuis le menu pause, le journal et la mort) ; wiki (combat, mort, statistiques, lit, tombe) ; D105-D107
    - Note pour J11 : `/gamerule` doit piloter `WorldMeta::on_death` (`Game::set_death_items`) et `hardcore` (`Game::set_hardcore`) ; le reste du hardcore (monde verrouillé après la mort, icône) est à faire. Note pour v0.4 : les mobs ont une `Health` et un `Body` dans l'ECS : `Game::danger_near` (lit) les voit déjà ; leurs coups utilisent le type `strata:attack` ; compter `strata:mob_kills` ; `attack_entity` vise aujourd'hui les seuls mannequins (`target_box`) : y ajouter la boîte des mobs ; l'effet `strata:bleeding` reste à donner par certaines armes.
  - [ ] J11 Options de monde et modes (intégrité structurelle, gamemode, gamerule, spectateur, aventure, commandes autorisées)
    - [ ] J11a création du monde (mode, commandes autorisées, page « Plus d'options »), découverte à la carte, `/gamemode` (4 modes, par joueur), `/gamerule` (registre de règles), monde marqué, créatif/spectateur/aventure (tags `strata:adventure_*`), hardcore verrouillé, icônes de la liste des mondes
    - [ ] J11b intégrité structurelle
  - [ ] J12 Orientation et utilitaires
  - [ ] J13 Savoir et journal
  - [ ] J14 Camp de départ
  - [ ] J15 Arbre de progrès
  - [ ] J16 Construction et décoration (familles de blocs, ≥ 200 blocs)
  - [ ] J17 Outils d'équilibrage (crate `balance`)
  - [ ] J18 Clôture

## Défauts signalés

- [x] **Minage sous les pieds** (signalé le 18/11/2026, toujours présent après la v0.2.1) : quand le joueur casse le bloc sur lequel il se tient, il a l'impression d'être téléporté sur le bloc du dessous au lieu de tomber. Cause : le serveur cassait le bloc avant d'appliquer les entrées envoyées avant le clic, et le client rejouait ces entrées sur le monde prédit ; la correction vers le bas s'appliquait d'un coup. Correction (D090) : clics exécutés après les entrées qui les précèdent, rejeu sur le terrain d'avant le clic, petites corrections lissées. Tests `input_order_tests` (serveur, créatif et survie) et `player.rs`.

## Tâches intercalées

- [x] **Windows en un exe** (fait le 30/11/2026, D103, `docs/explications/distribution.md` ; DX12 non testé sur machine réelle) (demandée le 24/11/2026, à faire juste après J8, orchestrée comme un jalon) : assets (packs, textures, traductions, ui) intégrés au binaire, dossier `packs/` à côté de l'exe prioritaire s'il existe (mods) ; CRT statique sur Windows (`+crt-static` dans `.cargo/config.toml`) ; backend DX12 de wgpu en repli si Vulkan absent ; la CI attache un `strata-windows.exe` portable à chaque release (le .msi reste en option) ; README : téléchargement, double-clic, avertissement SmartScreen ; décision dans `docs/decisions.md`.
