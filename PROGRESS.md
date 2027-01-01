# PROGRESS — Strata Mundi

## État

- **Version en cours** : v0.4 — Créatures, commencée le 23/12/2026 avec l'accord de l'utilisateur. Fichier : `docs/versions/v0.4.md`.
- **Dernière version terminée** : v0.3 — Survie. Détail, mesures et façon de tester : `docs/versions/v0.3.md`. Le tag `v0.3.0` reste à envoyer par l'utilisateur, sur le commit `24c2db9` (la session cloud reçoit une erreur 403).
- v0.2.1, v0.2 et v0.1 terminées : détail dans `docs/versions/`.
- **Dernière session** : 01/01/2027.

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
- [x] J5 — Apparition
  - [x] J5a — Règles d'apparition en pack, groupes, limites par catégorie, disparition au loin, option « monstres », réglage du nombre de créatures (D181 à D184)
  - [x] J5b — Nuits plus dangereuses : obscurité loin des lumières (réglable), monstres plus nombreux loin des lumières et des constructions, équilibrage, captures (D188 à D190)
  - [x] J5c — Corrections des revues de J4b et J5
    - Revue de J4b : les 8 points sont corrigés (D185).
    - Revue de J5a : les 11 points sont corrigés (D187).
    - Revue de J5b : les 14 points sont corrigés (D190 refaite, D196 à D198).
  - [x] J5d — Corrections de la revue de J5c : les 3 points importants et les mineurs sont corrigés (D204)
  - [x] J5e — Corrections de la revue de J5d : les 8 points sont corrigés (D210)
  - [x] J5f — Corrections de la revue de J5e : une seule chance par vague pour toutes les pièces bâties, et un refuge rencontré compte comme le tour de la catégorie ; un animal sauvage ne fuit plus qui tient sa laisse
- [x] J6 — Animaux
  - [x] J6a — Socle de l'élevage : butin en pack, nourrir, reproduction, petits qui grandissent, peur transmise au troupeau, herbe qui repousse ; vache complète, mouton (laine, couleurs), cochon
  - [x] J6b — Poule (œufs), lapin, loup sauvage en meute et apprivoisement, poissons
  - [x] J6c — Laisse et enclos ; montures génériques, chevaux (apprivoisement, selle, sacoches, statistiques héritées, armure)
    - [x] Laisse et enclos (D206)
    - [x] Montures génériques décrites en pack (D207)
    - [x] Cheval : modèle, apprivoisement, selle, sacoches, armure, statistiques héritées, saut chargé, apparition (D209)
    - [x] Revue de J6c (corrections en J6d)
  - [x] J6d — Corrections des revues de J6
    - Revue de J6a : les 10 points sont corrigés (D199).
    - Revue de J6b : les 7 points sont corrigés (D205).
    - Revue de J6c : les 11 points sont corrigés (D206, D207, D209).
- [x] J7 — Familiers combattants
  - [x] J7a — Socle : rôles décrits en pack, ordres (suivre, attendre, attaquer ma cible, défendre, en retrait), roue d'ordres clavier et manette, limite d'actifs, rangement (sifflet ou niche), compagnon perdu, mort du compagnon ; loup et chien
  - [x] J7b — Espèces : chat sauvage (attaquant), perroquet (soigneur), tortue géante (protecteur), furet et luciole géante (utilitaires)
    - [x] Clic sur le museau
    - [x] Chat sauvage
    - [x] Perroquet
    - [x] Tortue géante
    - [x] Furet
    - [x] Luciole géante
    - [x] Équipe de trois mesurée, coût par tick, valeurs réglées
    - [x] Explications, décisions, wiki, captures
  - [x] J7c — Équipement de familier : armure, collier, harnais, emplacements d'amélioration
  - [x] J7d — Corrections des revues de J7
    - Revue de J7a (lignes de 9b0ecef) :
      - [x] 1. (bloquant) Laisse dupliquée quand un familier attaché est rangé ou battu, et harnais par le même chemin (`companions/away.rs`)
      - [x] 2. « Attaquer » ne finit pas sur une cible visible mais inaccessible (`companions/orders.rs`)
      - [x] 3. Apprivoiser un petit : ni message, ni statistique, ni recette du sifflet (`companions/orders.rs`)
      - [x] 4. À la manette, recentrer la souris ferait perdre le focus dans les menus : à vérifier (`client/src/session/mod.rs`)
      - [x] 5. `hold_mind` ne lâche pas l'objet porté (`minds/mod.rs`)
      - [x] 6. Un butin inaccessible bloque les autres (`minds/aid.rs`)
      - [x] 7. Limite de familiers absente de l'écran de création (`client/src/screens/creation/mod.rs`)
      - [x] 8. Liste des familiers coupée à 16 (`companions/view.rs`)
      - [x] 9. Fichiers de plus de 400 lignes : `client/src/gameplay.rs`, `core/src/mind/brick.rs`, `client/src/session/mod.rs`
    - Revue de J7b (lignes de cadf759), les douze points confirmés, un test par point (D225) :
      - [x] 1. (important) Plusieurs perroquets se relaient, soin presque continu : repos par cible et par effet, partagé par tous les soigneurs ; test à 1 puis 3 perroquets sur 30 s ; wiki et `familiers.md` (`minds/aid.rs`, `parrot.ron`)
      - [x] 2. (important) Un perroquet assis ou petit soigne son maître hors limite : refuser `Bless` à un familier non actif ; tests assis et petit (`minds/whom.rs`)
      - [x] 3. (important) Trois tortues provoquent sans interruption : délai d'insensibilité par ennemi, quel que soit le provocateur (`minds/aid.rs`, `giant_tortoise.ron`)
      - [x] 4. (important) Le furet reprend sans fin un objet qu'il ne peut livrer (maître perché) : l'ajouter à `beyond` (`minds/aid.rs`)
      - [x] 5. (important) Un chat à qui on a dit d'attendre bondit : pas de `Pounce` sous `Stay` (`wildcat.ron`, `companions/foes.rs`)
      - [x] 6. Tortue jugée bloquée à tort à côté d'un loup : noter dans `land_blow` le tick du dernier coup du familier (`companions/orders.rs`)
      - [x] 7. Une cible qui va et vient derrière une vitre entretient l'ordre : durée maximale sans coup porté (`companions/orders.rs`)
      - [x] 8. `truncate` jette l'entrée la plus récente de `beyond` : retirer la plus ancienne (`minds/aid.rs`)
      - [x] 9. « 3 (normal) » en dur dans `ui-new-world-companion-limit` : valeur du pack en variable (3 langues)
      - [x] 10. `has_room_for` ignore les sacs, que `pick_up_stack` remplit d'abord (`minds/aid.rs`)
      - [x] 11. `order_mob` efface les pensées sans `drop_load` (`minds/mod.rs`)
      - [x] 12. Tests manquants : inventaire qui se remplit pendant le transport, sauvegarde pendant le transport
      - [x] Mesure `--example team` refaite après les points 1 à 3
- [x] J8 — Monstres
  - [x] J8a — Arc et flèches du joueur, munitions, flèches ramassables ; squelette archer ; soleil (brûler ou fuir selon l'espèce) ; zombie qui casse les portes en difficile
      - [x] Arc et flèches du joueur (D226)
      - [x] Squelette archer (D227)
      - [x] Soleil et casque (D228)
      - [x] Zombie aux portes, option de monde (D229)
      - [x] Butin et XP des deux espèces, mesures `nights` et `team`
  - [x] J8b — Araignée, monstre explosif original, rôdeur des grottes, monstre volant de grotte
      - [x] Araignée (D231)
      - [x] Monstre explosif et brique d'explosion (D232)
      - [x] Rôdeur des grottes, bruit des objets jetés (D233)
      - [x] Monstre volant de grotte (D234)
      - [x] Mesures (`nights`, coût par tick), captures, documentation
  - [x] J8c — Butin, XP et équilibrage des nuits avec tous les monstres ; gain de l'équipement des familiers attaquants
      - [x] Butin des six espèces et mort au soleil (D237)
      - [x] Simulations : passage tronqué, chemins dans le tick, arc, grotte, duels (D238)
      - [x] Parts d'apparition, nuits et grottes par équipement, cibles (D241)
      - [x] Gain de l'équipement des attaquants, « Crocs et griffes » (D240)
      - `mobs/life.rs:135-141` donne le butin même sans coup du joueur : les zombies brûlés chaque matin laissent du butin gratuit. À trancher sans casser les fermes à monstres mécaniques (la voie « automatiser » doit rester équivalente à la magie).
      - Mesurer l'équipement des attaquants par un duel : un familier seul contre des zombies par vagues de 1, 2 puis 3 jusqu'à sa défaite, 200 graines au moins, les mêmes nu, fer et diamant ; relever zombies tués, temps et vie perdue par zombie, écart par graine avec intervalle à 95 %, et armure, collier et crocs séparément. Nuits en contrôle seulement.
      - « Crocs et griffes » 1 et 2 presque sans effet : piste +15/+25/+35 %, à juger avec cette mesure.
  - [x] J8d — Corrections des revues de J7c, J7d et J8
    Revue de J7c et J7d (lignes à a892b53, constats lus dans le code : confirmer chacun, un test par point).
      - [x] 1. `assets/ui/inventory.ron:47-54` : familier ou cheval sans sacoches, zone vide avec Rechercher, Trier, Ranger. Groupe `gear_side` (@title, `chest_upgrades`, @mount_sheet) si `mount.is_some() && upgrades_at == 0`, en masquant `chest_side` et `storage_side`. Refaire la capture DS
      - [x] 2. `minds/fight.rs:149-156` : noter le coup (`note_landed`) avant le retour sur `dealt <= 0` ; dans `stall_tests.rs`, faire vraiment frapper le loup
      - [x] 3. `mobs/tack.rs:118-124,170-174`, `keeping.rs:117` : `wears` vidé ou réordonné par un pack ; au réveil, replacer selon `place` et rendre les pièces sans place
      - [x] 4. `bag_world.rs:27-44` (appelé par `minds/aid.rs:220`) : `has_room_for` ne clone que si un sac accepte l'objet ; borner les objets examinés
      - [x] 5. `mobs/reports.rs:90` : envoyer `glow(base) - base`
      - [x] 6. `minds/aid.rs:110-115,160-162` : repos = max(rest, durée allongée par l'équipement)
      - [x] 7. `companions/orders.rs:140-149` : redonner Attaquer sur la même cible efface l'entrée `stalled`
      - [x] 8. `mobs/gear.rs:97-103` : renvoyer la fiche quand un « ? » est découvert, écran ouvert
      - [x] 9. `damage.rs:52` : les statistiques des pièces s'apprennent aussi avec le temps porté
      - [x] 10. `companions/view.rs:70` : garder la vie max dans `Away` au lieu de relire l'équipement des absents
      - [x] 11. `lang/*/companion_gear.ftl:47` : <key:Use> et <key:Sneak> au lieu de « clic droit », si les astuces les acceptent
      - [x] 12. `game.rs` à 404 lignes ; `pick_up_stack` recopie `bag_world()`
      - [x] 13. À vérifier : un maître qui saute ou grimpe pendant une livraison du furet peut-il faire lâcher l'objet 30 s ? Non s'il saute ; oui s'il grimpait, corrigé (D230)
    Revue de J8a (lignes à 3b05a09, constats lus dans le code : tous confirmés, un test par point sauf le 8 (D235)).
      - [x] 1. `mobs/travel.rs:100-106`, `trip.rs:203-214` : option coupée ou danger qui redescend pendant l'attaque d'une porte, le zombie l'OUVRE. `mob_opens` seulement si le marcheur a `doors`, sinon abandonner la route ; test dans `batter_tests.rs`
      - [x] 2. `content/bow.rs:138-141` : étiquette `ammo` inconnue acceptée ; `PackError`, vérifier aussi `draw_sound` et `shot_sound`
      - [x] 3. `bag/ammo.rs:26,58` : `find_ammo` choisit une bourse que `take_ammo` refuse (`cut` non vide) ; la sauter
      - [x] 4. `projectiles.rs:141-148,170-173` : bloc support recalculé par arrondi près d'une arête ; garder `hit.block`
      - [x] 5. `projectiles.rs:256` : recul indépendant de la tension ; le multiplier par la puissance
      - [x] 6. `minds/bricks.rs:38-41` : squelette derrière une vitre figé (supposé) ; `KeepAway` si `nothing_stops` ou cible sous `least`
      - [x] 7. `minds/fight.rs:124-126` : tester `next_blow` avant les rayons de `nothing_stops`
      - [x] 8. `rules/mod.rs` à 403 lignes
    Revue de J8b (lignes à d10ced2, constats lus dans le code : confirmés sauf l'araignée, un test par correction sauf le 6 (D239)).
      - [x] A. `spawning/mod.rs:313` : les espèces de grotte tirées en surface perdaient le tour des autres. Confirmé, corrigé (D236)
      - [x] B. `spawning/roof.rs:56` : une cabane en rondins ou une arche passait pour une grotte. Confirmé, corrigé (D236)
      - [x] 1. `falls.rs:22` : une lanterne dont le support cède dans une explosion ne rend rien ; utiliser `mining.blown`
      - [x] 2. `explosion.rs:110-128` : porte rendue deux fois selon l'ordre de casse (puissance 5, centre 7,57 ; 65,05) ; retirer les deux moitiés ensemble, tester plusieurs centres
      - [x] 3. `minds/chase.rs:43-46` : le signe `Hear` part sans bruit nouveau ; garder le tick du dernier bruit signalé
      - [x] 4. `drops.rs:128-139` : les objets restaurés refont du bruit au chargement
      - [x] 5. `explosion.rs:24` : `SHAKEN` fixe à 6 alors que la puissance va à 12
      - [x] 6. `core/src/blast.rs:57-109` : mémoriser `resists` par cellule, benchmark aux puissances 3 et 12
      - [x] 7. `explosion.rs:44` : respecter `adventure.may_break` en mode aventure, et le noter
      - [x] 8. `minds/roost.rs:69-79` : refuser une place de plafond déjà occupée (elle y perdait jusqu'à 15 s, sans superposition)
      - [x] Vérifié : l'araignée monte bien une corde ou une échelle sans mur ; une espèce sortie de sa grotte s'en va désormais, loin et hors de vue
  - [x] J8e — Corrections de la revue de J8c (après J9 ; lignes à 9252f29, tous confirmés sauf la fin du 12 ; un test par correction de code (D247))
      - [x] 1. `spawning/mod.rs:268` : `share_here` fait `.min(1.0)`, donc `wild_danger` à 200 % ne relève pas le plafond de monstres (24) ; seule la période des vagues change, et `luck` est neutralisé (`wave.rs:60`, `place.rs:244`). Retirer ce plafonnement en restant sous « Créatures au plus » (DS comprise), tester la population à 100 et 200 %, remesurer `nights` et `farms`
      - [x] 2. `loot_tables/zombie.ron:5` : la règle du butin au soleil n'est dite nulle part en jeu. Indice de journal à la première mort au soleil (fr/en/lol), à ajouter aux critères de J10 dans `docs/versions/v0.4.md`
      - [x] 3. `docs/regles/equilibrage.md:782-794` : des lignes qui rejouent les mêmes 48 mondes sont additionnées (96, 192) ; donner chaque ligne sur 48 ou jouer d'autres graines
      - [x] 4. `examples/farms.rs:26-32`, `census.rs`, `team.rs:40-43` : un monde manquant peut encore passer sans erreur ; utiliser `series` partout. `nights.rs:117` : afficher les mondes sans grotte
      - [x] 5. `mobs/sun.rs:78-92`, `spawning/roof.rs:75-78` : accepter aussi coffres, fours et établis comme sol bâti ; dire dans le wiki que les blocs naturels posés ne comptent pas
      - [x] 6. `mobs/sun.rs:45` : une bande de planches au pied des murs suffit à garder le butin ; l'assumer et l'écrire dans D237
      - [x] 7. `mobs/sun.rs:58-76`, `minds/fight.rs:204-207` : brûlure d'un autre feu comptée comme soleil ; morsure d'un familier non comptée ; garder le dernier sol touché pour un zombie en l'air
      - [x] 8. `companion_fangs.ron:6-8` : contre 20 PV, un niveau sur deux n'enlève aucun coup ; revoir les paliers ou le dire dans D240
      - [x] 9. `minds/roost.rs:120-127` : tester aussi `plan.place` des autres
      - [x] 10. `spawn_bench/night.rs:76-81` : monstres venus pendant l'invulnérabilité retirés en grotte mais pas ailleurs ; chance du joueur simulé identique dans tous les mondes
      - [x] 11. `game.rs` à 403 lignes ; commentaire mal coupé dans `vanish.rs:19-21` ; `docs/explications/apparition.md:57` périmé (2,6 et 1,3 par minute)
      - [x] 12. D241 : la baisse des fermes vient de la taille moyenne des groupes (2 → 1,53), calcul cohérent avec la mesure ; le rendement en butin reste proche. Remplacer « cause probable »
- [x] J9 — Têtes de mobs (D242 à D246)
  - [x] Cœur : règles en pack, têtes générées depuis les modèles, blocs, noms, hache
  - [x] Serveur : butin, pose, détection, collection, progrès
  - [x] Client : têtes posées et portées, réglage, journal
  - [x] Traductions, wiki, skill, captures, documentation
- [ ] J11 — Types de dégâts et effets (**à faire AVANT J10**, qui en dépend)
  - [x] J11a — Types de dégâts (physique et huit éléments) en pack, résistances et faiblesses de chaque espèce, bonus dans l'environnement naturel
  - [x] J11b — Effets de statut génériques en pack, sans cumul : classiques, contrôle, positifs ; affichage
  - [x] J11c — Malédictions et leur levée, sources en jeu, nuits remesurées
  - [ ] J11d — Corrections des revues de J9, J8e et J11
    - Revue de J9 et J8e (lignes à 3d136b2, constats lus dans le code : confirmer chacun, un test par correction de code) :
      - [x] 1. (important) `minds/fight.rs:204-208`, `mobs/heads.rs:42` : une flèche ne remet pas `beheading` à 0 ; blesser à la hache puis achever à l'arc donne 12 %. Lier bonus et coup mortel ; test « hache puis flèche »
      - [x] 2. (important) `spawning/quota.rs:25-33`, `settle.rs:96-101` : à `wild_danger` 200 % en DS, les monstres au-delà de leur part mettent à 0 celle des animaux. **En partie faux (D251), testé.** Réserver d'abord la part non remplie des autres ; test ; remesurer le nombre de monstres (17 et 11 annoncés)
      - [x] 3. (important) `advancements/{first_head,masquerade,gallery,all_heads}.ron:5`, `core/advancement/load.rs:146` : retirer l'espèce de l'icône supprime la branche et la recette de la hache. Icône de repli avec avertissement, test
      - [x] 4. (important, **avant les remesures de nuits de J11c**) `spawn_bench/lodging.rs:26,57-66`, `night.rs:76` : `clear_around` ne retire que les monstres à moins de 24 blocs. Les retirer tous ; remesurer aussi la référence sans J11 ; corriger D247 et `equilibrage.md`
      - [x] 5. `client/world/heads.rs:117`, `core/heads/make.rs:40-45,100` : tête sans modèle = bloc solide invisible. Cube à texture manquante et erreur de pack
      - [x] 6. `avatar/portrait.rs:13-15,81-86` : oreilles du lapin (et cheval ?) coupées. Cadrer sur la hauteur réelle ; têtes ajoutées au test ; refaire les captures
      - [x] 7. serveur `mobs/heads.rs:69` : une tête ramassée dans un sac n'entre pas dans la collection ; partir de `held_items()`
      - [x] 8. `advancements.rs:44` via `modes.rs:37` : têtes prises en créatif comptées au retour en survie. Assumé : corriger la phrase de D246
      - [x] 9. `knowledge.rs:160` : tête en main gauche comptée comme portée. L'exclure
      - [x] 10. (**dès J11b**) `minds/perceive.rs:267-270` : déguisement et invisibilité sont le même effet, seul le plus fort compte ; s'accroupir se multiplie. En poursuite, le déguisement ne fait pas perdre une cible déjà repérée. À écrire dans D245
      - [x] 11. `client/world/heads.rs:66-72,111-130`, `world.rs:203` : têtes relues et triées à chaque image. Modèle et orientation en cache, filtre par colonne proche, oubli seulement si un des blocs est une tête. Mesurer avant et après (criterion, mur de têtes)
      - [x] 12. `core/spawning/refuge.rs:80-83` : un four allumé ne compte peut-être plus comme sol bâti. Vérifier, tester
    - Revue de J11 (lignes à 865dba2, constats lus dans le code : confirmer chacun, un test par correction de code ; après J10, sauf le 2, fait dans J10) :
      - [ ] 1. (important) `weary.ron:2`, `bed.rs:75`, `save/mod.rs:226` : cycle du jour arrêté = lit refusé, « Lassitude » impossible à lever. Garder la nuit de sommeil et autoriser le lit à lever la malédiction quand le cycle est arrêté ; test « chaque malédiction est levable avec `day_cycle: false` »
      - [ ] 2. (important, **dans J10**) `combat.rs:152`, `projectiles.rs:256` : frapper à la torche ne révèle rien. Appeler `learn_nature` quand la pulsation d'un effet blesse une créature marquée par un coup récent du joueur (`struck`) ; test par un vrai coup de torche. Chaque force et faiblesse déclarée doit être révélable en jeu en v0.4, ou par un carnet abandonné
      - [ ] 3. (important) `core/survival/effects.rs:231-247` : `absorb` additionne deux boucliers. N'absorber qu'avec l'effet en vigueur et décompter aussi ceux en attente ; test fort et court puis faible et long
      - [ ] 4. (important) `mounts.rs:87-95`, `systems/steed.rs` : ralentissement, gel et hâte sans effet sur une monture montée. Appliquer l'allure et l'envoyer au client pour la prédiction
      - [ ] 5. `vitals.rs:80` : effets figés en créatif ; les faire vieillir
      - [ ] 6. client `gameplay.rs:286` et `equipment.rs:34` : bornes de vitesse différentes ; une seule, dans `movement_speed`
      - [ ] 7. `minds/fight.rs:193-197`, `mobs/burst.rs:128` : effet donné à un mort ; refuser dans `give_effect` si la vie est à 0
      - [ ] 8. `minds/perceive.rs` `makes_out` : « Spores collantes » sans effet sur la vue en pleine lumière ; multiplier aussi la limite
      - [ ] 9. `afraid.ron:2`, `actions.rs:167` : un joueur apeuré peut tirer à l'arc ; traiter la mise en tension d'une arme comme `Strike`
      - [ ] 10. `core/survival/status_load.rs:74-85` : malédiction de pack sans remède valide ou à liste vide : signaler et l'écarter
      - [ ] 11. client `entities/signs.rs` : file de 64 partagée entre particules d'effets et sons ; séparer, rien si le budget de particules est nul
      - [ ] 12. `fight.rs:194`, `burst.rs:125` : cloner l'`Arc`, pas `Nature`
      - [ ] 13. `core/physics/body.rs` : 411 lignes ; sortir `MovementSettings`
- [ ] J10 — Bestiaire du journal (après J11 : il affiche les faiblesses)
  - [ ] J10a — Pages d'espèce et gestes de découverte en données (`bestiary.ron`, `core/src/bestiary/`), progrès gardés par joueur
  - [ ] J10b — Serveur : rencontre à vue, gestes comptés, `/know all`, créatif, message au client
  - [ ] J10c — Carnets abandonnés trouvables dans le monde
  - [ ] J10d — Journal : liste, portrait, page, indices, annonce réglable, manette et 800×480
  - [ ] J10e — Défauts d'interface vus sur les captures de J11 (touches, feuille d'effets, tutoiement)
  - [ ] J10f — Documentation, wiki, captures, export d'équilibrage
- [ ] J12 — Combat
- [ ] J13 — Clôture
  - CI « bench » rouge : `light_generated_column` +13,9 %, `particles_frame_2000` +13,7 %, contre un seuil de 10 % : corriger ou justifier.

## À trancher par l'utilisateur

La liste numérotée complète est dans le rapport de la v0.3 (« Choix à trancher par l'utilisateur »). Sans réponse, la v0.4 garde les valeurs actuelles. Les choix qui orientent la suite :

- **Familiers (J7a)** : un compagnon battu se repose 10 minutes et revient ; il ne meurt que si l'option de monde le dit (D213). Trois actifs au plus (D212). Un sifflet, sans niche. Chiens errants dans la nature en attendant les villages (D215). D'accord ?
- **Refuges et fermes à monstres** (D196) : des murs sans lumière ni meuble ne protègent presque pas, pour qu'on puisse bâtir une ferme à monstres. Une maison noire et vide n'est donc pas un abri contre leur apparition, elle les attire même un peu (D204). D'accord ?
- **Nuits (J8c, D237, D240, D241)** : cibles de survie proposées, bonnes ? Un zombie que le soleil tue dans la nature ne laisse rien, d'accord ? Une équipe variée garde un joueur immobile en vie deux nuits sur trois : trop ? `wild_danger` à 200 % amène maintenant moitié plus de monstres : assez ? Trois lignes de nuits dépassent leur cible depuis J8e : revoir les cibles, ou durcir ? Chauve-souris presque inoffensive : la renforcer ?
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
- **Têtes (acquis de J9, D242 à D246)** : toute espèce en reçoit une seule, sans fichier ; boss et dieux : régler `head: Some((chance: …))`. Rune ou module de décapitation : un fichier `upgrades/` avec la statistique `strata:beheading`. Onglet du journal à part du bestiaire (J10). Détail : `docs/explications/tetes-de-creatures.md`.
- **À trancher (J9)** : 2 % et +10 points, bon rythme ? Une tête par robe (cheval, chien) ? Têtes interdites aux compagnons, d'accord ?
- **Vêtements et chapeaux** (D167) : un objet `equip: Some(Head)` sans `armor`, un fichier `worn_looks/` dont le modèle est `over: "strata:player"`, et une entrée `dyeing/` s'il se teint ; pas de code. `clothes_tests.rs` vérifie toute la catégorie `strata:clothes`.
- **Teinture, reste à faire** (D166) : l'objet en main et l'objet au sol ne montrent pas leur couleur (leurs messages ne portent que l'`ItemId`).
- **À essayer en jeu (J2)** : le ressenti (vitesse de la caméra, balancement, coups, cape), le panneau Tenue et le métier à bannières à la manette n'ont été vus que sur des images fixes et par des tests.
- **Monstres en armure (J8)** : modèles `over: "strata:zombie"` ajoutés aux objets par `worn_looks/` (peau par modèle avec `skins`), puis `content.worn_looks.over(pièces, modèle)` et `ClientEntities::dress`. Le corps au sol ne monte que pour le joueur (`Avatar::lowest`).
- **Créatures (J3a, D169)** : espèce = champ `mob` de `entities/` (`MobDef`) ; mode d'emploi dans `docs/explications/creatures.md`. `/summon <espèce> [x y z]` pour essayer. Tests : `mob_tests::field()` donne un terrain, un poisson et une chauve-souris d'essai.
- **Chemins (J3b, D170 à D172)** : mode d'emploi dans `docs/explications/pathfinding.md`. `Game::mob_go(entity, Aim::{Place, Entity, Away}, courir)`, à redemander à chaque pensée sans coût ; `mob_travel(entity) -> Travel` ; `mob_stop(entity)`. Tant qu'un voyage existe, il écrit `heading`, `run`, `rise` et `jump` ; `look` et `rest` restent à l'IA. Pour bouger à la main : `mob_stop`, puis `ecs.intents`. Tests : `paths.inline = true` (déjà dans `mob_tests::field()`).
- **Comportement (J4a, D173 à D176)** : mode d'emploi dans `docs/explications/comportement-des-creatures.md`. Esprits en pack (`minds/`, `mind_changes/`, `perception.ron`), code dans `core::mind` et `game/minds/`. Tests : `mob_tests::field()` éteint les esprits (`Game::thinking`), `mind_tests::minded()` les allume avec un joueur en survie, `give_mind` donne un esprit à une espèce. `/goto` met l'esprit de côté jusqu'à `/goto stop`.
- **Groupes et besoins (J4b, D177 à D180)** : briques `Gather`, `Spread`, `Surround`, `Sleep`, `Shelter`, `Eat`, code dans `game/minds/{herd,sleep,shelter,graze}.rs`. **F3 + I** en jeu montre comportement, vie, cible, chemin et sens : le premier réflexe quand une créature agit bizarrement. Tests : `mind_group_tests.rs` (meute d'essai), `mind_needs_tests.rs`.
- **Apparition (J5a, D181 à D184)** : mode d'emploi dans `docs/explications/apparition.md`. Règles et catégories en pack, code dans `core::spawning` et `game/spawning/`. Tests : `spawn_tests::land()` (terrain plat, nuit, monstres cherchés à chaque tick), `spawn_land_tests.rs` ; `population.still = true` coupe tout (déjà dans `mob_tests::field()`). `cargo bench -p strata-server --bench spawns` mesure le coût et affiche le nombre de créatures sur trois mondes. Mesuré en cloud depuis J5e : 1,9 µs par tick en moyenne la nuit, 138 µs pour un tick avec recherche, 4,2 µs quand tout le monde est là. `--example farms [mondes] [minutes]` mesure une ferme à monstres parmi de vraies grottes.
- **Captures d'apparition (J5a)** : `screenshots/spawn-*`, prises dans une vraie partie (Xvfb, `--bench-scene` avec une scène temporaire, graine 7). Celles en ultra ont une distance de vue de 6 au lieu de 16. À 16, la scène démarre aussi, mais après 6 à 9 minutes de rendu logiciel : aucun blocage, 6 800 sections maillées une à une. La caméra d'attente était sous le monde, donc en profil DS le sol n'était pas maillé avant le début de la mesure : corrigé (D186), les rapports DS d'avant et d'après ne se comparent pas au début de la scène. Les créatures comptent désormais dans les mesures de `--bench-scene`.
- **Nuits dangereuses (J5b, D188 à D190)** : refuges dans `game/spawning/homes.rs` et `refuge.ron`, obscurité dans `sky/dark_night.rs`. `cargo run --release -p strata-server --example nights [nuits] [limite,secondes,créatures,part]…` simule des nuits et compare des réglages sur les mêmes mondes (20 s par ligne de 48 nuits) : à relancer dès que les monstres, les armes ou l'armure changent (J8, J11). À juger en jeu par l'utilisateur : obscurité sur un vrai écran, danger ressenti. Une nouvelle catégorie de blocs de construction s'ajoute à `refuge.ron`.
- **Faune (J6b, D200 à D203)** : poule, lapin, loup, truite, sardine. Faim dans `game/minds/prey.rs`, maître et adversaire dans `game/mobs/pets.rs`. Tests : `mobs/{wild,pet}_tests.rs`. `cargo run --release -p strata-server --example census [jours] [vue] [créatures] [satiété]` compte les espèces jour après jour : à relancer après chaque espèce. La version release embarque les packs : recompiler `strata-app` avant une capture.
- **Reporté de J6a** : onglet de progrès « Créatures » (J13) ; créatures vaincues non comptées dans les statistiques ; un petit ne grandit pas dans une colonne déchargée.
- **Laisse, montures, cheval (J6c, D206 à D209)** : modes d'emploi dans `docs/explications/{elevage,montures}.md`. Laisse dans `game/mobs/leash.rs`, monter et descendre dans `game/mounts.rs`, harnais et charge dans `game/mobs/tack.rs`, robes et dons dans `game/mobs/strain.rs`. Toute fin de chevauchée passe par `leave_mount`, toute disparition d'une créature par `remove_mob`. Captures : `--scene horses`, `--scene riding --pose riding`, `--slots-menu mount --lay …`. Pour la v0.8 et la v0.9 : `mount` ne connaît que la marche et la nage, le vol reste à ajouter dans `step_ride`. **`mount` exige `mob`** : pour un véhicule mécanique (v0.8), séparer d'abord la conduite de la créature (D207). Un poulain ne porte pas de harnais.
- **Familiers (J7a, D211 à D215)** : mode d'emploi dans `docs/explications/familiers.md`. Serveur dans `game/companions/`, aides dans `game/minds/aid.rs`, roue dans `client/src/screens/orders.rs`. Captures : `--scene companions`, avec `--slots-menu companions` ou `orders`.
- **Espèces de familiers (J7b, D216 à D222)** : cinq de plus, testées avec leur vrai esprit dans `companions/species_tests.rs`. Briques nouvelles : `Pounce`, `Comrade`, `aloft` ; `noticed` dans l'espèce. Captures : `--scene companion_species` et `firefly_night --time 18000`. Équipes : `--example team [mondes] [armure]` ; coût par tick compris. Reporté : repérer les pièges, avec les pièges.
- **À trancher par l'utilisateur (J7c)** : l'équipement aide nettement soigneur et protecteur, sans gain mesurable pour les attaquants (`docs/regles/equilibrage.md`) ; le harnais ne se voit pas ; noms des pièces et améliorations à relire.
- **Entraide (J7d)** : une aide qu'une créature donne à d'autres doit fixer `rest` (`Bless`, `Taunt`), sinon plusieurs se relaient.
- **À trancher par l'utilisateur (J7b)** : la force de l'équipe (joueur immobile encore en vie 16 nuits sur 24 avec loup, perroquet et tortue, remesuré en J7d) ; le chat absent des forêts tempérées ; rien à ramasser sur ces espèces, sauf une plume de perroquet ; aucun nom propre créé.
- **Équipement de familier (J7c, D223, D224)** : pièces dans `harnesses/`, places dans `companion.wears`, effets réunis dans `core/src/companion_gear.rs` (`GearBonus`), appliqués par `refit` (`game/mobs/gear.rs`). Pour J8 : un nouveau boss ou une nouvelle créature n'a rien à faire ; toute valeur d'une créature qu'une pièce peut améliorer passe par `Game::geared`. Captures : `--scene companion_gear`, `--slots-menu mount --lay strata:iron_companion_armor,…`. Mesure : `--example team [mondes] [armure] [équipement 0 à 2]`.
- **Pour J8b (acquis de J8a)** : le signe `Draw` montre un geste avant le tir, `Shot.lead` règle l'anticipation, le poids de `KeepAway` doit dépasser nettement celui du tir (75 contre 60). `burns: true` dans `mob` fait brûler au soleil, `Shelter` fait fuir ; `helmets` est dans `creature_spawns/`. `batters` dans `path` casse les portes (`mobs/batter.rs`), selon `monsters_break_doors`. Les flèches d'un monstre blessent aussi les autres monstres, qui se vengent. Les monstres simulés de `--example nights` sont reconnus par `hostile` : une nouvelle espèce y entre seule. Dans les tests, `world_with` éteint `burns`. Scène de capture : `--scene monsters`. Nuits et équipes mesurées : `docs/regles/equilibrage.md`.
- **Pour J9 à J12 (acquis de J8c et J8d, D236 à D241)** : cibles et mesures des nuits dans `docs/regles/equilibrage.md` ; refaire `nights 96 wild sword bow` après tout changement de dégâts, d'armure ou d'effets (J11, J12) et comparer aux intervalles, pas aux chiffres seuls. Ne pas comparer aux mesures d'avant J11 (D247) ; compter 2 à 5 minutes par ligne. `duels` mesure l'équipement des familiers, `nights cave` les grottes. J9 : un butin de tête doit dire s'il tombe au soleil (`Scorched`). J10 : le bestiaire doit dire que le soleil seul ne laisse rien sur un sol naturel, et que tout piège bâti donne le butin. Toute explosion (boss, poudre) passe par `Game::explode` ; en aventure elle ne casse que ce que la carte permet.
- **Pour J10 et J12 (acquis de J11, D248 à D251)** : faiblesses révélées dans `Insight { species, about }` (`progress`), prêtes pour le bestiaire ; nature d'une espèce dans son champ `nature`. Tout effet passe par `Game::give_effect` (`game/vitals/effects.rs`) ; une arme en donne avec `weapon_effects/`. Sans source : gel, enraciné, peur, sommeil, hâte, bouclier, invisibilité. Essai : `/effect`. Captures : `--scene effects`, `--slots-menu inventory --bear strata:poison=12,strata:weary`.
- **Briques de J8b à réutiliser** : `Game::explode` et `Blast` (poudre, boss) ; `Swell` ; `Swoop` et `Roost` (volants) ; bruit `clatter` (leurre) ; signe `Hear`. Scènes : `spiders`, `puffballs`, `prowlers`, `bats`.
- **Pour J8** : `Shoot` et `KeepAway` font un archer, `game/projectiles.rs` porte aussi l'arc du joueur (`Game::launch`). Un monstre du matin à moins de 24 blocs du joueur ne disparaît pas ; plus loin et hors de vue, `misplaced` l'emporte en 30 s.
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
