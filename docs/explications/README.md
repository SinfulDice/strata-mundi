# Explications — le manuel du projet

Ce dossier explique **comment marche Strata Mundi**, pour quelqu'un qui découvre Rust et la programmation de jeux. Chaque fichier suit le même plan : *À quoi ça sert*, *Comment ça marche*, *Où c'est dans le code*, puis une partie repliée *Côté Rust* pour les notions du langage.

## Ordre de lecture conseillé

1. Ce sommaire et la carte des crates ci-dessous.
2. [Boucle de jeu](boucle-de-jeu.md) : ticks à 20 par seconde, rendu découplé.
3. [Client et serveur](client-serveur.md) : qui décide de quoi, les messages.
4. [Rendu avec wgpu](rendu-wgpu.md) : de la scène à l'image.
5. [Entrées](entrees.md) : clavier, souris, manette, actions.
6. [Mesures et captures](bench-et-captures.md) : `--screenshot`, `--bench-scene`.
7. [Chunks et maillage](chunks-et-maillage.md) : stockage des blocs, faces visibles, fusion, occlusion.
8. [Génération du monde](generation-du-monde.md) : climat, relief, biomes, grottes, arbres.
   - [Relief](relief.md) : courbes du climat, densité 3D, falaises, plateaux, rivières, carte `--map`.
   - [Grottes](grottes.md) : spaghetti, nouilles, cavernes, ravins, aquifères, lave, toits sous les mers.
   - [Biomes et végétation](biomes-et-vegetation.md) : les 18 biomes, plantes en croix, touffes, formes d'arbres, strates des badlands.
   - [Types de monde](types-de-monde.md) : éditeur de génération, carte calculée en fond, codes partageables.
9. [Monde infini](monde-infini.md) : chargement autour du joueur, frustum.
10. [Packs, registres et traductions](packs.md) : d'où vient tout le contenu. Pour les textures, voir aussi le [guide des textures](../guide-textures.md).
11. [ECS](ecs.md) : entités et composants du serveur.
12. [Joueur et interaction](joueur-et-interaction.md) : physique partagée, prédiction, casser et poser.
13. [Interface](interface.md) : écrans décrits en fichiers, police, navigation à la manette.
14. [Menus et écran titre](menus.md) : liste des mondes, pause, options, éditeur de HUD, clavier à l'écran.
15. [Sauvegarde](sauvegarde.md) : régions, écriture sûre, copies de sécurité.
16. [Installation sur le DS](installation-ds.md) : dépendances système, fermeture du clapet.
17. [Réglages](reglages.md) : fichier unique, préréglages, application à chaud, accessibilité, packs de ressources.
18. [Console, débogage et cinématiques](console-et-debug.md) : commandes, F3, F6, rapports de plantage, mises à jour, caméra scriptée.
19. [Le wiki](wiki.md) : génération depuis les packs, textes, images, publication.
20. [Fluides](fluides.md) : eau et lave qui coulent, file de blocs actifs, nage, seau.
21. [Bateaux et entités](bateaux-et-entites.md) : types d'entité en pack, physique du bateau, modèles en boîtes.
    - [Créatures : vie et mouvement](creatures.md) : espèces en pack, physique partagée, foule, mort, sauvegarde par colonne.
    - [Trouver son chemin](pathfinding.md) : A*, coûts par espèce, recherches hors du tick, suivi, créatures au loin.
    - [Comportement des créatures](comportement-des-creatures.md) : envies pesées, vue, ouïe, mémoire, relations, coups et projectiles.
    - [Apparition des créatures](apparition.md) : troupeaux des terres nouvelles, monstres du noir, limites, disparition.
    - [Élevage](elevage.md) : nourrir, faire naître, grandir, tondre, traire, butin, herbe qui repousse.
    - [Familiers](familiers.md) : ordres, limite, rangement, retour, rôles et leurs briques.
    - [Têtes de créatures](tetes-de-creatures.md) : tête tirée du modèle, pose, port, collection.
    - [Montures](montures.md) : monter, conduire, descendre, prédiction, format en pack.
    - [Modèles articulés et animation](modeles-et-animation.md) : os, cubes, peaux, mélange des mouvements.
    - [Le joueur à l'écran](joueur-a-l-ecran.md) : vues F5, caméra qui évite les murs, bras, objets tenus.
22. [Lumière](lumiere.md) : ciel et blocs 0-15, propagation, thread dédié, lissage par sommet, shader.
23. [Jour, nuit et ciel](jour-nuit-et-ciel.md) : cycle du soleil, lune, étoiles, nuages, heure envoyée au client.
24. [Feu](feu.md) : âge, propagation, options `/fire`, briquet.
25. [Textures vivantes](textures-vivantes.md) : animations dans le shader, variantes et raccords au maillage.
26. [Atmosphère](atmosphere.md) : couleurs de biome, mélange au maillage, brouillard teinté, nuit.
27. [Particules](particules.md) : éclats, gouttes, bulles ; pool borné, un seul dessin.

28. [Audio](audio.md) : sons et musique synthétisés, mixeur, son 3D, réverbération, occlusion, cache, threads. Format des packs : [guide des sons](../guide-sons.md).
29. [Inventaire, coffres et objets au sol](inventaire.md) : piles, clics décidés par le serveur, entités de bloc, tri, dépôt rapide, objets lâchés.
30. [Récolte](recolte.md) : temps de casse selon dureté et outil, casse vérifiée par le serveur, fissures, tables de butin.
31. [Craft](craft.md) : recettes et tags en pack, grilles 2×2 et 3×3 décidées par le serveur, recettes apprises, livre de recettes.
32. [Fours et tailleur de pierre](fours.md) : cuisson et combustibles en pack, façade orientée et allumée, fours actifs, fours améliorables sur place (kits, modules), tailleur de pierre.
33. [Outils, armes et armures](outils-et-armures.md) : tiers et poids d'armure en pack, outils spécialisés (houe, burin, faucille, multi-usage), protection, ralentissement de l'armure lourde, durabilité selon l'option de monde.
34. [Améliorations, enclume et marteau de mineur](ameliorations.md) : améliorations en pack par briques d'effets, calcul unique des statistiques, non-cumul, enclume (améliorer, réparer), marteau à zone.
35. [Accessoires, ensembles, mobilité et joaillier](accessoires-et-sets.md) : cinq cases d'accessoires, calcul unique de ce qui est porté, non-cumul, bonus d'ensemble en pack, double saut, esquive, escalade, établi à liste de recettes.
36. [Stations de travail](stations.md) : une station par matériau, forge (charbon), tannerie, métier à tisser et joaillier sur un même établi à liste, écran propre à chaque établi (disposition et couleur en pack), liste qui défile.
37. [Rangement](rangement.md) : coffres, tonneaux et fours améliorables avec un seul système d'améliorations (objets posés dans les cases d'un bloc), tiers et kits sur place, coffre double, tri, filtre, compression, destruction, aimant, écran qui défile.
38. [Jauges de survie](jauges.md) : vie, faim et saturation, soif et eau salée, endurance, souffle, dégâts et résistances, effets non cumulables, manger en maintenant le clic, HUD.
39. [Température](temperature.md) : température ressentie par contributions nommées (biome, nuit, altitude, eau, chaleur, abri, vêtements), lissage, zones, gel et coup de chaleur, échelle du HUD, givre sur les bords, feu de camp.
40. [Distribution](distribution.md) : le jeu en un seul exe sous Windows, fichiers intégrés, système de fichiers virtuel, dossier `packs/` pour les mods, Direct3D 12 en repli.
41. [Expérience](experience.md) : points et niveaux (courbe en pack), orbes (attirance, fusion, limite), minerais et fours, enclume payée en niveaux, barre du HUD, `/xp`.
42. [Combat, mort, lit, tombe et statistiques](combat-et-mort.md) : coups chargés, critiques, recul, mannequin, usure ; mort façon Minecraft, messages de mort, lit et nuit sautée, tombe protégée, garder l'inventaire, hardcore, statistiques.
43. [Modes de jeu, options du monde et commandes](modes-et-commandes.md) : survie, créatif, aventure (blocs marqués en pack), spectateur ; écran de création et « Plus d'options » ; `/gamemode`, `/gamerule` et son registre ; commandes autorisées, monde marqué ; hardcore verrouillé ; savoir à découvrir.
44. [Intégrité structurelle](integrite-structurelle.md) : portée en surplomb par bloc (pack), distance à l'appui, examen borné autour des changements, chute comme du sable, aperçu sous le viseur, option de monde.
45. [Orientation et utilitaires](orientation-et-utilitaires.md) : bande de cap et repères, boussole, horloge, coordonnées ; corde et échelle pliante, lumière tenue (shader), tente et sac de couchage, livres écrits, signés et copiés.
46. [Savoir et journal](savoir-et-journal.md) : statistiques découvertes par l'usage, pages de recettes, table d'étude, sections du journal.
47. [Camp de départ](camp-de-depart.md) : camp posé près du point d'apparition, coffre, tente de réapparition, notes signées et onglet Notes, carte vers un gisement, cuisson sur le feu de camp.
48. [Arbre de progrès](arbre-de-progres.md) : progrès en pack (onglets, parents, conditions génériques, récompenses), évaluation par événements, écran en arbre, annonces, sauvegarde par joueur.
49. [Familles de blocs](familles-de-blocs.md) : un matériau en pack, toutes ses formes générées.
50. [Menuiserie et meubles](menuiserie-et-meubles.md) : portes, panneaux écrits, chaises, étagères et pots.
51. [Couleurs, tableaux et bannières](couleurs-et-art.md) : teintures, blocs en seize couleurs, tableaux et motifs.
52. [Outils d'équilibrage](outils-equilibrage.md) : crate `balance`, tableaux CSV, rapport, estimation de progression, mondes de test.
53. [Équilibrage de départ](equilibrage.md) : cibles de durée, temps estimés jusqu'au fer et au diamant, valeurs de départ, protection à 3 % par point, ce qui reste à valider.
54. [Tir à l'arc](tir-a-l-arc.md) : bander, lâcher ou abaisser ; munitions de la bourse ; flèches plantées, reprises et sauvegardées.

Les autres systèmes (chunks, génération, packs, sauvegarde, interface, réglages…) ont leur fichier dès qu'ils apparaissent.

## Carte des crates

Le code est découpé en **crates** (des bibliothèques Rust indépendantes) qui ne se voient pas toutes entre elles. C'est volontaire : le compilateur garantit par exemple que le serveur ne touche jamais au rendu.

```mermaid
graph TD
    app[app : le binaire strata] --> client
    app --> server
    client --> protocol
    server --> protocol
    server --> worldgen
    client --> core
    server --> core
    worldgen --> core
    protocol --> core
```

| Crate | Rôle | Dépend de |
|---|---|---|
| `core` | Types purs du jeu : coordonnées, blocs, chunks, registres, packs, physique (joueur, nage, bateau) , mises à jour de blocs (fluides, feu), textures à images multiples, moteur de lumière et cycle jour/nuit (`sky`), carte des biomes d'une colonne, teintes et définitions de particules, synthèse des sons et composition de la musique (`audio`). Aucune fenêtre ni carte graphique : testable partout. | — |
| `worldgen` | Fabrique le terrain à partir d'une graine (seed) : climat, relief, biomes, grottes, arbres, plantes, carte vue du ciel. Même graine = même monde. | `core` |
| `protocol` | Les messages échangés entre client et serveur. | `core` |
| `server` | Le « maître du jeu » : simule le monde 20 fois par seconde, décide de tout, sauvegarde. | `core`, `worldgen`, `protocol` |
| `client` | Ce que voit et touche le joueur : affichage (dont ciel, nuages, teintes de biome et particules), son (mixeur, 3D, musique), clavier, manette, menus. Il ne modifie jamais le monde lui-même, il **demande** au serveur. | `core`, `protocol` |
| `app` | Le programme qu'on lance : il démarre un serveur et un client dans le même processus. | tous |
| `balance` | Outil à part : calcule les coûts, simule combats et progression, écrit les mondes de test. | `core`, `worldgen`, `protocol`, `server` |

## Outils du projet

- `cargo fmt --all` : met le code en forme.
- `cargo clippy --all-targets -- -D warnings` : le « correcteur » qui signale le code suspect.
- `cargo test --workspace` : lance les tests.
- `cargo bench --workspace` : mesure la vitesse des opérations clés.

<details><summary>Côté Rust</summary>

- **Crate** : une unité de compilation (une bibliothèque ou un programme). Un **workspace** regroupe plusieurs crates qui partagent un dossier `target/` et un fichier `Cargo.lock` (les versions exactes des dépendances).
- **`Cargo.toml`** : la fiche d'identité d'une crate (nom, dépendances). Celui de la racine déclare les dépendances communes une seule fois (`[workspace.dependencies]`) ; chaque crate écrit alors `serde.workspace = true`.
- **Feature** : une option de compilation. `cargo run --features profiling` ajoute le code de profilage Tracy, absent sinon.
- **`Result` et `?`** : une fonction qui peut échouer renvoie `Result<Valeur, Erreur>` ; le `?` remonte l'erreur à l'appelant au lieu de planter. C'est pourquoi `unwrap()` (qui plante si erreur) est interdit hors des tests.

</details>
