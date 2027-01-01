# Décisions techniques

Une entrée courte par décision : contexte, choix, alternatives écartées. Les plus récentes en bas.

## D001 — Workspace et noms des crates (v0.1, jalon 0)

- **Contexte** : architecture en crates imposée par `CLAUDE.md`.
- **Choix** : un workspace Cargo (`resolver = "3"`, édition 2024) dont les crates se nomment `strata-<dossier>` (`strata-core`…) pour éviter les collisions avec des crates existantes (`core` est réservé par Rust). Le binaire du jeu s'appelle `strata`. Dépendances et lints déclarés une seule fois dans le `Cargo.toml` racine.
- **Alternatives écartées** : un seul crate avec modules (compilation plus lente, frontières client/serveur non garanties par le compilateur).

## D002 — Toolchain fixée (v0.1, jalon 0)

- **Choix** : `rust-toolchain.toml` épingle **Rust 1.97.0** (dernière stable au 23/10/2026). Mise à jour volontaire, dans un commit dédié.
- **Alternative écartée** : `channel = "stable"` (la CI changerait de compilateur sans prévenir).

## D003 — Lints de sécurité (v0.1, jalon 0)

- **Choix** : `unsafe_code = "deny"` et `clippy::unwrap_used`/`expect_used` en avertissement (donc bloquants avec `-D warnings`), autorisés dans les tests (`clippy.toml`). Un `unsafe` exigera une entrée ici et un `#[allow]` local.

## D004 — Formats de fichiers (v0.1, jalon 0)

- **Choix** : **TOML** (`toml` 1.x) pour ce que l'humain édite (options, touches), **RON** (`ron` 0.12) pour le contenu des packs, **postcard + zstd** pour les sauvegardes (bincode prévu à l'origine, abandonné : D026), **Fluent** pour les traductions. Tout passe par `serde`.

## D005 — Ligne de commande : `clap` (v0.1, jalon 0)

- **Contexte** : le binaire aura beaucoup d'options (`--screenshot`, `--seed`, `--pos`, `--look`, `--bench-scene`, `--preset`, `--texture-sheet`, `--render-icons`…).
- **Choix** : `clap` 4 (dérivation), crate de référence très maintenue ; aide générée automatiquement.
- **Alternative écartée** : analyse manuelle de `std::env::args` (beaucoup de code répétitif, messages d'erreur pauvres).

## D006 — Logs et profilage (v0.1, jalon 0)

- **Choix** : `tracing` + `tracing-subscriber` (filtre `RUST_LOG`, `info` par défaut, sortie sur stderr). Feature Cargo `profiling` qui ajoute `tracing-tracy` 0.12 : les spans `tracing` deviennent des zones Tracy, sans code spécifique. Tracy n'est jamais compilé dans les builds normaux.
- **Note** : `tracing-tracy` 0.12 embarque le client Tracy ; utiliser la version du profileur indiquée dans la documentation de `tracy-client` correspondante.

## D007 — CI, benchmarks et release (v0.1, jalon 0)

- **CI** (`ci.yml`) : fmt, puis clippy + tests + build release sur Ubuntu 24.04 et Windows.
- **Benchmarks** (`bench.yml`, séparé pour ne pas rendre la CI principale rouge à cause du bruit des machines partagées) : `criterion` sur le dernier tag `v*` (baseline `release`), puis sur `main` ; `scripts/bench-compare.sh` échoue si une moyenne ralentit de plus de 10 %.
- **Release** (`release.yml`, sur tag `v*`) : Linux compilé sur Ubuntu 22.04 (glibc plus ancienne, binaire plus portable) → `.tar.gz` et AppImage (`appimagetool`) ; Flatpak (`flatpak-builder`, runtime freedesktop 25.08, facultatif : son échec ne bloque plus la publication depuis la v0.3) à partir du même binaire ; Windows → `.zip` et `.msi` (`cargo-wix`, WiX 3). Puis publication de la release et régénération de la branche orpheline `wiki` (force-push d'un seul commit).
- **Identifiant d'application** : `io.github.sinfuldice.StrataMundi`.

## D008 — Fenêtre, rendu et maths : `winit`, `wgpu` (Vulkan seul), `glam` (v0.1, jalon 1)

- **Choix** : `winit` 0.30 (fenêtre, clavier, souris ; référence de l'écosystème), `wgpu` 30 compilé **uniquement avec la feature `vulkan`** (plus `wgsl`), `glam` 0.34 (module `camera` pour les matrices). `pollster` pour attendre les quelques appels `async` d'initialisation, `bytemuck` pour envoyer les sommets sans `unsafe`.
- **Alternatives écartées** : backends GL/DX12/Metal (plusieurs chemins à tester), `nalgebra` (plus lourd), `cgmath` (peu maintenu).

## D009 — Rendu relatif à la caméra, reverse-Z, immediates (v0.1, jalon 1)

- **Caméra** en `f64` ; chaque maillage est dessiné avec son origine relative à la caméra, envoyée en **immediates** (ex-*push constants*, 16 octets par draw, feature `IMMEDIATES` requise : tous les GPU Vulkan la supportent). Pas de tremblement à 10 millions de blocs.
- **Reverse-Z + plan lointain infini** (`Depth32Float`, test `Greater`, effacement à 0) : précision de profondeur quasi uniforme, pas de z-fighting lointain.
- **Convention** : lacet 0 = nord (−Z), 90 = est (+X) ; tangage positif vers le haut ; Y vers le haut, repère main droite.
- **Alternative écartée** : décalage dans le uniform de caméra (une écriture de buffer par objet, inutilisable avec plusieurs objets dans une même passe).

## D010 — Manettes : `gilrs` (v0.1, jalon 1)

- **Choix** : `gilrs` 0.11 (Linux evdev, Windows XInput/WGI), boutons nommés par position (South/East…) donc indépendants de la marque. Facultatif : sans manette ou sans droits, le jeu tourne au clavier.
- **Couche d'actions** maison (`Action`, `Bindings`, `InputState`) : clavier en **codes physiques** (`KeyCode`), plusieurs liaisons par action, zone morte radiale de 15 %, dernier périphérique mémorisé pour les invites, tactile déjà prévu comme périphérique.

## D011 — Boucle de jeu et transport local (v0.1, jalon 1)

- **Serveur** sur son propre thread, horloge à pas fixe (`TickClock`, 20 TPS, rattrapage plafonné à 10 ticks). **Client** sur le thread principal (exigé par `winit`), rendu aussi vite que permis (VSync par défaut).
- **Transport solo** : canaux `std::sync::mpsc` typés (`ClientMessage`/`ServerMessage`, tous `Serialize`). `crossbeam-channel` n'est pas nécessaire tant qu'il n'y a qu'un producteur par sens.

## D012 — Captures et bench (v0.1, jalon 1)

- **Captures** : rendu hors écran (`Rgba8UnormSrgb`) puis relecture et encodage avec la crate `png` (légère, pure Rust ; `image` serait bien plus lourd).
- **Bench** : scènes en RON (`assets/bench-scenes/`), horodatage GPU par requêtes de timestamps lues en différé (4 emplacements tournants), mémoire et description de la machine via `sysinfo` 0.39 (multi-plateforme, maintenu), date via `chrono` (sans fuseau horaire embarqué). Rapport `perf-reports/<date>-<machine>-<profil>-<scène>.md`.
- **Headless** : en cloud, Mesa **lavapipe** suffit pour `--screenshot` ; la fenêtre et le bench se testent sous **Xvfb** (`xvfb-run`). Sous X11, `winit` charge `libxkbcommon-x11.so.0` à l'exécution (paquet `libxkbcommon-x11-0`).

## D013 — Format des packs (v0.1, jalon 2)

- **Choix** : un fichier RON par entrée (`blocks/<nom>.ron`), le nom du fichier donne l'identifiant ; un sous-dossier portant un namespace sert à **remplacer** l'entrée d'un autre pack ; `remove.ron` retire des entrées. Ordre de chargement : `priority` puis namespace. Erreurs collectées avec fichier, ligne et colonne ; jamais de plantage.
- **Remplacement complet** (pas de fusion champ par champ) : plus simple à comprendre, et les champs par défaut gardent les fichiers courts. Une fusion partielle pourra s'ajouter en v1.1 si le modding le demande.
- **Air** : intégré au moteur (`strata:air`, `BlockId` 0), non définissable par un pack.
- **Numéros de registre** attribués dans l'ordre alphabétique des identifiants, valables seulement en mémoire ; les sauvegardes stockeront les identifiants texte.

## D014 — Textures : palette globale + recettes (v0.1, jalon 2)

- **Choix** : toutes les couleurs viennent de **rampes nommées** d'une palette globale (`palette.ron`, fusionnée entre packs). Les textures sont des **recettes** RON (`Material`, `Overlay`, `Ore`, `Sprite`, `Recolor`) ou des PNG (16/32/64 px, agrandis au plus grand format présent, plus proche voisin). Un style complet = une palette ; c'est ainsi que sont produites les planches d'essai.
- **Bruit** maison (hachage entier + bruit de valeur périodique) : textures qui se répètent sans couture, identiques sur toutes les plateformes, sans dépendance.
- **Alternatives écartées** : PNG dessinés à la main uniquement (contraire à « généré par code ») ; couleurs écrites dans chaque recette (impossible de restyler le jeu d'un coup).

## D015 — Traductions : `fluent-bundle` (v0.1, jalon 2)

- **Choix** : `fluent-bundle` 0.16 (version `concurrent`, partageable entre threads) + `fluent-syntax` (liste des clés d'un fichier) + `unic-langid`. Le LOLcat utilise les règles de grammaire anglaises. Isolation Unicode désactivée (les marques invisibles s'afficheraient en carrés dans une police bitmap).
- **Clés** dérivées des identifiants : `block-strata-stone`, `item-…`, `category-…`.

## D016 — PNG dans `core` (v0.1, jalon 2)

- **Choix** : la crate `png` (déjà utilisée par le client) est aussi utilisée par `core` pour lire les textures des packs : `core` reste sans GPU et testable partout.

## D017 — Style des textures : « classique » (v0.1, jalon 2)

- **Contexte** : trois planches d'essai (classique, chaleureux, pastel) produites avec `--texture-sheet` sur le même échantillon (`docs/maquettes/`).
- **Choix de l'utilisateur (23/10/2026)** : style **1, classique** — tons naturels proches de Minecraft, contrastes moyens. Sa palette est celle de `assets/packs/strata/palette.ron`.
- Les deux autres palettes restent dans `docs/maquettes/styles/` comme exemples de packs de ressources.

## D018 — Sections à palette et maillage (v0.1, jalon 3)

- **Stockage** : palette par section + indices empaquetés dans des `u64` (0/1/2/4/8/16 bits, jamais à cheval sur deux mots, plus simple et aussi rapide). Section vide = aucun indice alloué. Colonnes de 32 sections.
- **Maillage** : face culling + fusion gloutonne + AO par sommet (4 niveaux, fusion seulement entre faces de même AO), diagonale choisie selon l'AO. Opaque/découpé et translucide séparés ; translucide trié par section, sans écriture de profondeur.
- **Sommet de 8 octets** (position 5+5+5 bits, face, AO, répétition UV, couche) décodé dans le shader ; origine de section en immediates. Alternatives écartées : sommets `f32` (28 octets), texture atlas (bavures aux bords, pas de répétition).
- **Threads** : `crossbeam-channel` 0.5 (file bornée multi-consommateurs, très maintenue) ; versions par section pour jeter les résultats obsolètes ; budget d'envoi GPU de 4 ms par image.
- **Benchmarks** : `criterion` sur une section de surface et sur le pire cas (damier).
- **Limites connues** : le translucide est trié par section, pas à l'intérieur d'une section (artefacts possibles entre deux surfaces d'eau d'une même section, à revoir avec les fluides en v0.2). Les sections enfouies (une seule sorte de bloc opaque, entourées de sections identiques) ne sont pas maillées. AO désactivée = coins tous éclairés, ce qui permet aussi plus de fusions.

## D019 — Génération : `fastnoise-lite`, climat à 4 cartes (v0.1, jalon 5)

- **Bruit** : `fastnoise-lite` 1.1 (portage officiel de FastNoiseLite, MIT, sans dépendance lourde) avec la feature `f64` pour la précision loin de l'origine. Alternative écartée : `noise` (plus lent, API plus lourde).
- **Modèle** : 4 cartes (température, humidité, continentalité, érosion) façon Minecraft 1.18. La hauteur ne dépend pas du biome (transitions sans falaise) ; biome = plus proche voisin dans l'espace climatique (continentalité pondérée ×3 pour garder les océans entiers), frontière légèrement bruitée. Montagnes = érosion faible × bruit en crêtes.
- **Contenu en packs** : `dimensions/`, `biomes/`, `features/` (arbres, piliers, minerais). `remove.ron` accepte ces catégories.
- **Déterminisme** : générateurs pseudo-aléatoires par colonne (SplitMix64 initialisé par graine + position + usage) ; les éléments de surface sont placés depuis les 9 colonnes voisines, dans un ordre absolu, pour ne pas dépendre de l'ordre de génération. Testé.
- **Grottes** : bruit 3D double sur grille 4×4×4 interpolée.

## D020 — Chargement du monde (v0.1, jalon 4)

- **Serveur** : disque de colonnes autour du joueur, priorité distance × orientation, file de génération bornée (4 travaux par thread), envoi limité à 48 colonnes/tick, déchargement avec 2 colonnes d'hystérésis. Les colonnes voyagent en `ServerMessage::Column(Box<Column>)` (structures `serde`).
- **Client** : maillage d'une colonne quand ses 8 voisines sont présentes (jamais de remaillage pour une voisine arrivée plus tard) ; frustum culling (plans latéraux + proche) ; le bench commence quand ~80 % du disque est chargé et maillé.
- **Distance verticale** : relevée (DS 4 sections, ultra 12) après essais, une valeur plus faible coupait les reliefs vus d'en haut.

## D021 — ECS maison (v0.1, jalon 6)

- **Choix** : entités à génération + un `Storage<T>` (sparse set) par composant + systèmes en fonctions libres, dans `server::ecs` (~200 lignes, tests compris).
- **Alternatives écartées** : `bevy_ecs` (lourd, API changeante, ordonnanceur inutile à 20 TPS), `hecs` (bien, mais le besoin v0.1 est un seul joueur ; on garde la main sur la sérialisation des sauvegardes). À réévaluer avec les mobs (v0.4) si les requêtes multi-composants deviennent nombreuses.

## D022 — Physique partagée, prédiction et réconciliation (v0.1, jalon 6)

- **Choix** : la physique du joueur (`core::physics::step`) est déterministe, à pas fixe (50 ms), et ne lit le monde qu'à travers une fonction « solide ? ». Client et serveur exécutent le même code.
- Le client applique chaque entrée tout de suite, l'envoie numérotée (`Input { sequence }`), puis repart de l'état officiel (`PlayerState`) en rejouant les entrées non confirmées. Rendu interpolé entre les deux derniers pas.
- **Anti-triche minimal** : entrées appliquées au rythme de l'horloge (réserve de rattrapage de 3), file bornée à 40, entrées non finies ignorées, chute automatique après 0,5 s sans entrée ; casser/poser : position validée avant tout calcul, portée (6 blocs serveur, 5 client), 10 actions/s au plus ; téléportation réservée au créatif. Solidité du monde (dessous, bordure, colonnes absentes) partagée : `physics::solid_at`.
- **Alternative écartée** : le client envoie sa position (jalons 1-5) — incompatible avec un serveur autoritaire.

## D023 — Interface maison déclarative (v0.1, jalon 6)

- **Choix** : écrans en RON (`assets/ui/`), nœuds ancrés + décalage en pixels d'interface, échelle entière automatique, comportement dans des `ScreenModel` Rust. Un seul atlas GPU (police, icônes, pixel blanc), un seul appel de dessin.
- **Police** : bitmap décrite en RON dans le pack (glyphes en `#`/`.`, accents composés automatiquement), donc remplaçable par pack de ressources. **Icônes** isométriques calculées sur CPU depuis les textures.
- **Alternatives écartées** : `egui`/`iced` (style difficile à rendre pixel art, navigation manette incomplète, dépendances lourdes) ; police TTF (`fontdue`) gardée pour la police d'accessibilité du jalon 8.
- Format interne jusqu'à la v1.1 (mods).

## D024 — Blocs orientés par variantes générées (v0.1, jalon 6)

- **Choix** : `placement: Axis` dans le pack ; au chargement, trois blocs du registre (`x`, debout, `z`) se partagent nom et objet, faces permutées. Le serveur choisit la variante d'après la face cliquée ; le mailleur tourne d'un quart la texture des faces longues (aucun octet de plus par sommet).
- **Alternative écartée** : états de bloc (propriétés par bloc stockées dans les chunks) — plus général mais coûteux en mémoire et en complexité ; les variantes « aplaties » sont ce que fait Minecraft depuis 1.13 et suffisent aux escaliers et dalles à venir.

## D025 — Fenêtre verticale glissante (v0.1, jalon 6)

- **Constat** : avec une distance verticale de 4 sections (DS), un joueur à 230 de haut ne voyait plus rien.
- **Choix** : la fenêtre verticale est centrée sur `min(section de la caméra, plus haute section non vide de la colonne)`. Sous terre rien ne change ; vu du ciel, chaque colonne garde ses sections de surface.

## D026 — Format des sauvegardes : `postcard` + `zstd` (v0.1, jalon 7)

- **Contexte** : `technique.md` prévoyait `bincode`, mais `bincode` 3.0 est publié comme crate abandonnée (plus maintenue) ; la règle « crate maintenue » l'emporte.
- **Choix** : `postcard` 1.1 (serde, format binaire compact et stable, très maintenu) pour les colonnes ; `zstd` 0.14 (niveau 3) colonne par colonne ; RON lisible pour `world.ron` et `player.ron`.
- **Régions** de 32×32 colonnes : un fichier `r.<x>.<z>.region` (en-tête `SMRG` + postcard) ne contient **que les colonnes modifiées**, compressées une à une ; les autres sont régénérées depuis la graine. Les blocs sont stockés par **identifiant texte** (palette par colonne), donc un monde survit à l'ajout ou au retrait de packs (bloc disparu → air).
- **Écriture atomique** (fichier temporaire, `fsync`, renommage, `fsync` du dossier) ; région illisible mise de côté en `.damaged` au lieu d'être écrasée ; colonnes relues validées (`Column::remapped`), jamais de panique sur un fichier abîmé.
- **Versions** : `FORMAT_VERSION` dans `world.ron` ; autre version → statut « trop ancien / trop récent » dans la liste, pas d'ouverture. Pas de migration en 0.x (règle du projet), donc pas encore de « copie avant migration » : elle viendra avec la première migration (v1.0). Les copies tournantes (3 par défaut) sont faites à chaque ouverture d'un monde.
- **Dossiers** : `dirs` 7 (emplacements standard Linux/Windows), surchargeable par `--data-dir`.

## D027 — Menus : pile de menus, modèles et lanceur (v0.1, jalon 7)

- **Pile** de menus (`Menu`), chaque menu = une disposition RON + un modèle Rust ; les modèles ne font qu'émettre des **effets** (ouvrir, fermer, action) que `Screens` et la session appliquent. Les actions qui touchent aux mondes passent par le trait **`Launcher`** fourni par `app` : le client ne lit ni n'écrit aucun fichier de sauvegarde.
- **Étapes** de la session : écran titre (panorama généré hors serveur, graine fixe) ou monde en cours (connexion + fil du serveur, rejoint en quittant pour que tout soit écrit avant de revenir à la liste).
- **Captures des mondes** : rendu hors écran 96×54 au format de la fenêtre, envoyé au serveur dans `Save { icon }` ; affichées depuis des emplacements réservés de l'atlas d'interface (mis à jour par `write_texture`).
- **Options d'interface** dans `config/interface.toml` (langue, échelle, pause dans tous les menus, disposition du HUD) ; le fichier de réglages complet du jalon 8 les reprendra.
- **Boutons de manette** nommés comme sur la New 3DS (A droite, B bas) ; les invites suivent le dernier périphérique et, au clavier, la lettre réellement imprimée (apprise à la frappe).

## D028 — Veille du DS : `zbus` (v0.1, jalon 7)

- **Choix** : `zbus` 5 (D-Bus en Rust pur, très maintenu, API bloquante), Linux uniquement (`cfg(target_os = "linux")`), sur un fil dédié : verrou de retardement logind + signal `PrepareForSleep`. Sans logind, simple message dans le journal.
- **Alternatives écartées** : lancer `dbus-monitor`/`gdbus` (fragile, dépend d'outils absents d'un Linux minimal), `dbus` (lie `libdbus` en C).

## D029 — Fichier de réglages unique (v0.1, jalon 8)

- **Choix** : `config/settings.toml` remplace `interface.toml` ; quatre sections (`graphics`, `interface`, `controls`, `game`) et un `preset` (absent = « personnalisé »). Toute valeur manquante ou invalide reprend sa valeur par défaut, le reste du fichier est gardé. Les touches sont écrites par action (`MoveForward = [{ Key = "KeyW" }, …]`) pour rester modifiables à la main.
- **Application à chaud** : l'écran d'options modifie une copie ; chaque image, la session la compare à la copie en vigueur et ne refait que ce qui a changé (re-maillage, échantillonneur, VSync…).
- **Passe finale** (`render/post.rs`) uniquement si l'échelle de rendu ≠ 100 % ou si un filtre daltonien est actif : coût nul sinon. Filtres : méthode « daltonize » de Fidaner, Lin et Ozguven (simulation LMS, puis report de l’écart vers des couleurs distinguables).
- **Option `--preset`** : appliquée au lancement sans être écrite, sauf si le joueur modifie ensuite un réglage.

## D030 — Mises à jour et plantages : `ureq` et `open` (v0.1, jalon 8)

- **Vérification de mise à jour** : `ureq` 3 (client HTTP bloquant, petit, maintenu, rustls) sur un fil à part, une requête à l'API GitHub des releases, délai 8 s, certificats du système (`platform-verifier`). Désactivable ; rien n'est envoyé hormis la requête elle-même.
- **Rapports de plantage** : crochet de panique qui écrit `crash-reports/crash-<date>.txt` (version, système, message, pile d'appels, 60 dernières lignes du journal gardées en mémoire). Au lancement suivant, l'écran titre propose « Signaler ce plantage » : `open` 5 ouvre le navigateur sur une issue GitHub pré-remplie (adresse limitée à ~6 000 caractères). Jamais d'envoi automatique.
- **Alternatives écartées** : `reqwest` (tire `tokio`), `webbrowser` (équivalent, moins utilisé).

## D031 — Police lisible : `fontdue` (v0.1, jalon 8)

- **Choix** : `fontdue` 0.9 (rastériseur TrueType en Rust pur, sans dépendance C, très rapide) ; la police (DejaVu Sans, licence libre propre) est rastérisée au chargement dans le même atlas que la police pixel, à la **densité de l'écran** (échelle d'interface ×1 à ×3, moins si l'atlas de 512 px ne suffit pas). Le dessin du texte accepte des positions fractionnaires en pixels d'interface.
- **Alternatives écartées** : `ab_glyph` (équivalent, un peu plus lent), `cosmic-text` (mise en page complète, beaucoup plus lourd, inutile pour du texte d'interface court).

## D032 — Console : commandes exécutées par le serveur, réponses traduisibles (v0.1, jalon 8)

- **Choix** : la ligne tapée part telle quelle (`ClientMessage::Command`) ; le serveur l'analyse et répond par `Feedback { key, args, error }` (clé Fluent + arguments), jamais par du texte. La table des commandes (`protocol::commands`) est partagée pour l'aide et la complétion côté client. `/help` et `/cinematic` restent côté client (rien à décider pour le monde).
- **Heure du monde** : `day_time` dans `world.ron` (`#[serde(default)]`, compatible avec les mondes existants), journée de 24 000 ticks (20 min) ; le ciel la suivra en v0.2.
- **Alternative écartée** : analyser côté client et envoyer des messages typés par commande — chaque nouvelle commande toucherait le protocole, et le serveur doit de toute façon tout revérifier.

## D033 — Cinématiques en packs (v0.1, jalon 8)

- **Choix** : `cinematics/<nom>.ron` (points clés temps/position relative/angles, sous-titre optionnel en clé de traduction, `skippable`, `letterbox`), trajectoire Catmull-Rom, angles par le plus court chemin, validés au chargement (au moins deux points, temps croissants, valeurs finies). Lecture côté client, joueur immobile pendant le plan.
- **Plus tard** : déclenchement par le serveur (boss, découvertes) avec un message dédié ; le format ne changera pas.

## D034 — Wiki : `wikigen`, `pulldown-cmark`, `serde_json` (v0.1, jalon 9)

- **Choix** : binaire `wikigen` qui charge les packs comme le jeu et écrit un site statique par langue ; gabarits inclus dans le binaire (`include_str!`), aucun moteur de gabarits. `pulldown-cmark` 0.13 (Markdown → HTML, référence de l'écosystème, sans dépendance lourde) pour les textes ; `serde_json` pour l'index de recherche, servi en `.js` (`window.SEARCH_INDEX = …`) pour fonctionner depuis `file://`.
- **Données jamais recopiées** : infobox, lieux de génération, commandes, touches et réglages viennent des packs ou des tables du jeu (`strata_client::catalog`, `protocol::commands`).
- **Images** : PNG plutôt que WebP (pas d'encodeur WebP sans dépendance C) ; icônes calculées sur le processeur, vues de biomes rendues par le jeu (lavapipe en CI).
- **Alternatives écartées** : `tera`/`askama` (moteurs de gabarits, inutiles pour une dizaine de gabarits), générateurs de sites (mdBook, Zola : ne savent pas lire les packs).

## D035 — Thème de l'interface : Pierre (v0.1, clôture)

- **Choix de l'utilisateur** sur trois maquettes (Pierre, Bois chaleureux, Parchemin) : **Pierre**, gris neutre et accent doré, qui laisse la place au monde. Les deux autres restent dans `docs/maquettes/themes/` ; un pack de ressources peut remplacer `assets/ui/theme.ron`.


## D036 — Relief par densité 3D et courbes de climat (v0.2, jalon 1)

- **Choix** : comme Caves & Cliffs, la hauteur « plate » vient de **courbes** (`Spline`, points lissés) de la continentalité, de l'érosion et des « pics et vallées » (bruit de bizarrerie replié) ; les courbes sont dans le pack (`dimensions/terra.ron`, bloc `relief`), seule la façon de les combiner est dans le code. Un bloc est plein si `hauteur − y + surplomb × bruit3D > 0` : l'amplitude du surplomb dépend de l'érosion (falaises, arches et surplombs en montagne, rien en plaine ni dans les rivières).
- **Grille alignée sur le monde** : le bruit 3D est échantillonné tous les 4 blocs (8 en hauteur) sur une grille globale puis interpolé ; la hauteur de surface d'un point quelconque se recalcule donc **exactement** (`Generator::surface_height`), ce qui garde les arbres des colonnes voisines posés sur le vrai sol.
- **Plateaux** : bande d'érosion relevée et découpée en terrasses (falaises de plateau, mesas). **Pentes raides** (≥ 3 blocs entre voisins) en roche nue (`steep` réglable par biome).
- **Rivières** : ligne zéro d'un bruit dédié, lit sous la mer (eau au niveau de la mer), berges lissées, estompées en altitude (vallées sèches). Biome `river` choisi seulement sur le lit (`river: true`) ; les biomes peuvent exiger une plage de hauteur (`min_height`, `max_height`).
- **Packs** : l'extension RON `implicit_some` est activée pour tous les fichiers de pack (`steep: "strata:stone"` au lieu de `Some(...)`).
- **Alternative écartée** : densité 3D complète sur toute la hauteur (comme Minecraft) — 10 à 20 fois plus de bruit 3D à calculer, alors que seule une bande autour de la surface en a besoin.

## D037 — Grottes : tunnels, nouilles, cavernes, ravins, aquifères et lave (v0.2, jalon 2)

- **Choix** : grottes creusées après le relief (module `worldgen/caves/`), comme Caves & Cliffs : **spaghetti** (deux bruits 3D proches de zéro), **nouilles** (même idée, plus fines, sous `noodle_top`, une moitié de l'espace via un bruit d'activation), **cavernes « fromage »** (un bruit au-dessus d'un seuil qui baisse avec la profondeur, rien au-dessus de y ≈ 180) avec **piliers** là où un bruit étiré verticalement monte, **ravins** en V (ligne zéro d'un bruit 2D sous un masque rare ; certains s'ouvrent en surface, d'autres restent entre y ≈ 0 et 80). Bruits 3D sur une grille alignée sur le monde (pas de 4) interpolée ; `at_point` redonne la même valeur pour un seul bloc (les arbres des colonnes voisines ne poussent pas au-dessus d'une entrée de grotte).
- **Toits** : sur terre ferme (les 9 voisins au moins 3 blocs au-dessus de la mer), tunnels et ravins montent jusqu'à la surface (entrées) ; ailleurs, 9 blocs sous le plus bas voisin ; cavernes toujours 12 blocs sous le plus bas voisin. Jamais de socle, d'eau, de glace ni de lave creusés : aucune grotte n'ouvre une mer ou une rivière (test sur côtes et rivières).
- **Aquifères** : cellules de `aquifer_cell` (64) blocs dans un espace déformé par bruit (frontières sinueuses), une part (`aquifers`) a un niveau d'eau plat tiré entre `aquifer_top − aquifer_depth` et `aquifer_top` (borné à mer − 4) ; un mur de roche de 2 blocs de chaque côté des frontières, seulement entre les deux niveaux (depuis le fond si une cellule est sèche), empêche l'eau de pendre. **Lave** dans tout ce qui est creusé sous `lava_level` (10). Les fluides restent statiques jusqu'au jalon 5.
- **Réglages** : bloc `caves: (...)` du pack (remplace `caves: bool`, absent = pas de grottes), `enabled` pour couper, `density` multiplie toutes les largeurs et ramène le seuil des cavernes vers 1 (0 = aucune grotte), seuil final borné à 0,15 minimum ; profondeurs des ravins et hauteur des cavernes aussi dans le pack ; valeurs bornées au chargement. Le départ du joueur évite les entrées de grottes (bloc plein dessous, rien de creusé sur 4 blocs autour).
- **Coût** : 1,8 ms par colonne au banc (`generate_column`), 2,9 ms en montagne, 1,4 ms sur une caverne.
- **Ravins revus (v0.2.1, jalon 1)** : l'ancien masque autorisait des ravins sur près de la moitié du monde, larges, en V aux parois en escalier couvertes d'herbe (« rigole verte » en forêt). Désormais façon canyons de Minecraft : le monde est découpé en carrés de `ravine_spacing` blocs (pack, 320), chacun avec **un** ravin légèrement courbé (longueur 25 à 45 % du carré, extrémités effilées et moins profondes), étroit (`ravines` devient une **demi-largeur en blocs**, 3,5, ×0,75 à ×1,25), parois quasi verticales (rétrécissement en puissance 4 vers le fond, à 30 %) avec de petites corniches par couche ; 35 % restent cachés sous terre. Environ 0,6 % de la surface au-dessus d'un ravin (test : entre 0,05 et 2 % sur 4 graines). Les colonnes à moins de 1,5 bloc d'un ravin ouvert (et dedans) perdent leur sol (surface et sous-sol du biome → roche raide du biome ou pierre) ; aucun bloc d'arbre ou de pilier (tronc, feuilles) à moins de 4 blocs du bord le plus large d'un ravin ouvert (marge de la racine = 4 + rayon réel de la couronne), départ du joueur aussi ; un ravin caché ne masque jamais un ravin ouvert (tous les ravins proches sont testés). **Rupture** : `ravines` change d'unité (0,03 de bruit → 3,5 blocs) ; un pack qui garde une valeur < 1 reçoit un avertissement au chargement. Les ravins proches sont trouvés une fois par colonne (`Ravines::around`, élargi de la portée des arbres voisins) et partagés entre creusement, parois et arbres : bancs inchangés (mesurés avant/après sur la même machine). Le ravin ne se voit pas sur `--map` (hauteurs sans grottes). Alternative écartée : garder la ligne zéro d'un bruit sous un masque plus sélectif (lignes infinies, fréquence difficile à borner).
- **Alternative écartée** : grottes « vers » de l'ancien Minecraft (marcheurs aléatoires) — dépendent des colonnes voisines et de l'ordre de génération, plus coûteuses à garder déterministes.

## D038 — Cuivre et grands gisements de minerai (v0.2, jalon 3)

- **Choix** : cuivre (`copper_ore`, `deep_copper_ore`) en petits filons comme les autres minerais (ajouté en fin de liste `ores` pour ne pas décaler les sels des minerais existants). **Grands gisements** : nouveau type de feature `Deposit` (module `worldgen/deposits/`), listé dans `deposits` de `terra.ron` (liste vide = aucun gisement). Le monde est découpé en cellules de `cell` (256) blocs ; un hachage (graine, cellule, feature) décide si la cellule a une veine (`chance` 0,4), son centre (hauteur entre `min_y` et `max_y`), sa longueur (40-80), son épaisseur (6-10), son cap et une inclinaison de ±14°. Forme : lentille autour d'un segment (rayon 30 % aux bouts, 100 % au milieu) gonflée de ±35 % par un bruit 3D ; chaque bloc de pierre/roche profonde dedans devient minerai (`ore_share` 35 %, tirage par bloc) ou roche de remplissage. Fer : **roche ferrugineuse** (rouille) ; cuivre : **roche vert-de-gris**. Variantes profondes du minerai dans la roche profonde ; `deep_filler` optionnel.
- **Signes** : au-dessus de l'empreinte horizontale de la veine (quelle que soit sa profondeur), `sign_share` (5 %) des blocs de surface listés dans `sign_on`, à l'air libre (jamais sous l'eau), deviennent le bloc `sign` (ici la roche de remplissage) : traînée discrète de taches colorées.
- **Ordre** : relief → grottes → petits filons → gisements → arbres ; les gisements ne remplacent que pierre et roche profonde (test avec/sans gisements). Déterminisme : chaque colonne relit les cellules qui peuvent l'atteindre, sans état partagé.
- **Bornes au chargement** : longueur 8-128, épaisseur 2-24, cellule 64-4096, parts 0-1 (signes ≤ 0,5), hauteurs dans le monde. Variante `Deposit { ... }` en struct (l'extension RON `unwrap_variant_newtypes` casse `Some((...))` des packs existants).
- **Coût** : banc `generate_deposit_column` (colonne au centre d'une veine) 2,8 ms, autant que la même colonne sans gisement (le relief y est coûteux) : filtre horizontal par bloc de surface, hauteurs restreintes autour du segment, bruit 3D seulement près du bord. Plaine 1,9 ms, caverne 1,5 ms ; montagne 3,0-3,3 ms selon la charge de la machine (chemin inchangé, le banc varie de ±10 % ici).
- **Stabilité** : les sels d'une veine (cellule, minerai, signes) viennent d'un hachage FNV-1a de l'identifiant de la feature, pas de son rang : ajouter ou retirer d'autres features ne déplace aucun gisement. Un gisement qui nomme un bloc inconnu est rejeté (erreur de pack), jamais de veine d'air.
- **Arbres sur les signes** : les arbres passent après les signes et testent le bloc de surface d'origine ; un arbre peut donc pousser sur un signe, ce qui reste discret et est accepté.
- **Alternative écartée** : gisements comme gros filons aléatoires par colonne — limités à la colonne (ou à ses voisines), ils ne peuvent pas atteindre 80 blocs ni laisser des signes cohérents en surface.

## D039 — Végétation en croix et touffes de plantes (v0.2, jalon 4)

- **Rendu** : nouveau `RenderKind::Cross` : deux plans diagonaux (texture de la face nord), émis par `mesher/cross.rs` dans le maillage opaque/découpé (rejet alpha du shader existant). Chaque plan est émis **deux fois** (un quad par sens) plutôt que de créer un pipeline sans culling : un seul pipeline, coût de 8 sommets de 8 octets par plante. Valeur de face `6` (`CROSS_FACE`) dans `PackedVertex` : éclairage plat 0,9 dans `block.wgsl` ; AO plein pour l'instant (structure simple, prête au lissage du jalon 6). Une croix ne cache aucune face et n'est jamais cachée (passe gloutonne ignorée pour elle).
- **Interaction** : `solid: false` (pas de collision, on pose un bloc dedans comme dans l'air). Le raycast prend une **boîte de visée** par bloc (`Block::hit_box` : cube plein pour les solides, `HitBox::PLANT` 0,125-0,875 × 0-0,8125 pour les croix, rien pour air et liquides) ; test de dalles seulement pour les boîtes réduites. Icône d'inventaire et du wiki : sprite plat (texture agrandie) au lieu du cube isométrique.
- **Génération** : feature `Plants { blocks: [(id, poids)], on, radius, count }` (patch de `count` plantes dans un carré de `radius`), placée après les arbres. 8 centres de touffe tentés par colonne (`per_column` = touffes par colonne, ≤ 8) depuis la colonne et ses 8 voisines (touffes à cheval sur les bords) ; chaque plante va au-dessus du plus haut bloc solide de la colonne seulement si ce bloc est dans `on` et qu'il y a de l'air au-dessus (jamais sous l'eau, jamais sur une feuille). Sels : hachage FNV-1a de l'identifiant de la feature + numéro de tentative (pas son rang, cf. D038). Bornes : rayon ≤ 8, 64 plantes par touffe, poids nuls ignorés.
- **Contenu** : herbes hautes, fougère, buisson mort, buisson, 5 fleurs (coquelicot, pissenlit, bleuet, pâquerette, lavande), champignons rouge et brun ; sprites 16×16 pixel art sur la palette (nouvelles rampes), onglet créatif `strata:plants`. Herbes et fougères en verts de la rampe `grass` (teinte par biome au jalon 9). Biomes : plaines (herbes, fleurs, buissons), forêt (herbes, fougères, champignons, buissons), désert (buissons morts), toundra (fougères rares), montagnes (herbes rares).
- **Coût** : génération plaine 1,9 ms (inchangé), montagne 3,3 ms, caverne 1,6 ms, gisement 3,1 ms (machine chargée, ±10 %) ; maillage d'une section de surface 0,17 ms (banc sans plantes).
- **Alternatives écartées** : pipeline séparé sans culling (deuxième pipeline et passe pour peu de chose) ; plantes posées par la boucle des arbres (une seule feature par tentative : les touffes auraient pris la place des arbres).
- **Après relecture** : deux champs de bloc en pack, `replaceable` (poser en visant le bloc le remplace : toutes les croix) et `rooted` (besoin d'un bloc solide dessous : toutes les croix sauf la liane). Le serveur pose dans la case d'un bloc remplaçable visé, refuse une plante enracinée sans sol, et quand un bloc cesse d'être solide (cassé ou remplacé) retire la plante enracinée juste au-dessus ; `break_block`/`place_block` renvoient la liste des changements diffusés. Pas de mise à jour générale des voisins (viendra avec les fluides). **Réglage graphique `vegetation`** (complète / réduite / désactivée) : réduite garde une plante sur 3, choisie par hachage de la position monde (stable d'un remaillage à l'autre) ; désactivée saute la passe ; la passe est aussi sautée quand la palette de la section n'a aucune croix. Préréglages : très bas = désactivée, DS = réduite, autres = complète ; changement à chaud = remaillage (`MeshOptions` regroupe AO et végétation). Maillage d'une section de surface : 0,14 ms (banc sans plantes).

## D040 — Nouveaux arbres : formes de tronc et de couronne en pack (v0.2, jalon 4)

- **Choix** : la feature `Tree` gagne `trunk` (`Straight` par défaut, `Thick` 2×2, `Leaning(lean: (min, max))` : droit puis penché d'un bloc par niveau vers l'une des 8 directions) et `vines` (bloc optionnel) ; nouvelles couronnes `Blob(radius, height)` (ellipsoïde autour du haut du tronc, coquille éclaircie au hasard), `Flat(radius)` (deux disques à bord déchiqueté, acacia) et `Cap(radius, skirt)` (chapeau plat si `skirt` = 0, dôme dont les bords descendent de `skirt` blocs sinon). Module `worldgen/trees.rs` : `Tree::parts(variant)` calcule l'arbre entier comme une liste pure de pièces (feuilles, puis bûches qui remplacent les feuilles, puis lianes), à partir d'un `Rng` initialisé par la variante tirée à la tentative ; chaque colonne n'écrit que sa part (`Writer`), donc les arbres restent entiers à cheval sur les bords quel que soit l'ordre.
- **Bornes au chargement** : toute la portée horizontale (couronne + penchant + 1 pour un tronc 2×2) ≤ `MAX_CROWN` (8) ; tronc ≤ 32, hauteur de `Blob` ≤ 8, `skirt` ≤ 4, lianes de 1 à 4 blocs.
- **Lianes** : bloc `vine` en croix (non solide), sous ~30 % des feuilles les plus basses du bord de la couronne ; elles descendent dans une seule colonne de blocs et s'arrêtent au premier bloc non vide (jamais dans le sol ni une grotte). Les feuilles d'un arbre remplacent les lianes du même type d'arbre voisin (sinon une liane plus haute trouait la couronne).
- **Contenu** : bouleau (`Blob(2, 3)`, tronc 6-9, quelques-uns dans la forêt : 1,5 tentative par colonne contre 5,5 de chênes), jungle (tronc 2×2 de 15-28, `Blob(6, 3)`, lianes) et buisson de jungle (tronc d'un bloc, petite boule de feuilles), acacia (`Leaning(2-3)`, `Flat(4)`), chêne des marais (bûche/feuilles de chêne, `Blob(4, 2)`, lianes), champignons géants rouge (`Cap(2, 3)`) et brun (`Cap(3, 0)`) sur pied `mushroom_stem`. Blocs : bûches (`placement: Axis`), feuilles et planches de bouleau, jungle, acacia ; blocs de chapeau rouge (taches via une recette `Ore` sur une base rouge) et brun ; nouvelles rampes de palette. Jungle, acacia, marais et champignons ne sont placés qu'à la sous-tâche suivante (nouveaux biomes).
- **Coût** : génération 1,56 ms (plaine), 2,37-2,55 ms (montagne), 1,14-1,18 ms (caverne), 2,3-2,7 ms (gisement) : pas de hausse mesurable. Le chêne garde sa forme mais ses coins sont tirés par le nouveau `Rng` (arbres d'un monde existant légèrement différents dans les colonnes pas encore générées).
- **Alternative écartée** : un type de feature par essence (code dédié à chaque arbre) — la combinaison tronc × couronne en pack couvre les cinq essences et laisse les packs en créer d'autres.

## D041 — 18 biomes : placement climatique, marais affaissés et strates des badlands (v0.2, jalon 4)

- **Placement** : on garde le plus proche voisin dans l'espace climat (D036). Mesuré sur 3 graines : température et humidité quasi uniformes dans [-0,7 ; 0,7], continentalité et érosion dans [-1 ; 1] après étirement. Les biomes de terre ferme sont rangés sur une grille température × humidité à érosion 0,2 : toundra (-0,5 ; -0,2), taïga (-0,35 ; 0,35), forêt de bouleaux (-0,15 ; 0,15), plaines (0,05 ; -0,25), prairie fleurie (0,2 ; 0,05), forêt (0,15 ; 0,35), savane (0,4 ; -0,2), désert (0,6 ; -0,5), jungle (0,5 ; 0,4) : voisins climatiques = voisins sur la carte, transitions douces. Départ possible : plaines, forêt, forêt de bouleaux, prairie fleurie.
- **Conditions de hauteur** plutôt que nouveaux axes : plage = continentalité côtière (-0,3) et `max_height: 121` (seulement les côtes basses) ; océan profond = continentalité -0,85 et `max_height: 100` ; pics enneigés = climat des montagnes et `min_height: 230`, montagnes `max_height: 230` (partage net par l'altitude) ; badlands = chaud, sec, érosion 0,55 (bande des plateaux) et `min_height: 145` (seulement les plateaux surélevés, sinon désert ou savane).
- **Champignons** : site hors de portée (humidité 1,1, érosion 1,0) : choisis seulement là où l'humidité et l'érosion sont toutes deux extrêmes, ~0,4 % du monde, en taches isolées souvent près des marais.
- **Marais** : nouvelle courbe `wetlands` du relief (`terra.ron`) : là où humidité (0,42-0,56) et érosion (> 0,72) sont fortes, le terrain est rabattu vers `mer + level` (0,8) avec des bosses de ±3 blocs (bruit de détail), jamais relevé. Résultat : mares peu profondes, vasières de boue (fond `underwater` des blocs à mer + 1 ou moins) et îlots d'herbe. Biome `swamp` à humidité 0,45, érosion 0,8, `max_height: 124`.
- **Strates** : champ `bands: (blocks, depth, waviness)` des biomes : bloc `blocks[(y + décalage) mod n]` (répéter un bloc = couche plus épaisse), décalage = bruit 2D lisse (1/48, sel 40) × `waviness` (2 par défaut, ≤ 16). Appliqué sous le sol (`subsurface_depth`) jusqu'à `depth` (≤ 64) blocs sous la surface, et **en surface sur toute pente** (`Ground::sloped` : un voisin plus haut ou plus bas), le bloc de surface (sable rouge) ne restant que sur les replats : chaque marche de terrasse montre ses couleurs. Jamais sous l'eau.
- **Blocs** : `red_sand`, `terracotta` et 4 couleurs (`white`, `orange`, `yellow`, `red`), `mud`, `mycelium`, `podzol` (textures procédurales, rampes de palette). Features : `on` élargi (cactus et buissons morts sur sable rouge, sapins et fougères sur podzol, champignons sur mycélium, chêne des marais sur boue) ; signes des gisements sur les nouveaux sols.
- **Proportions** (graine 42, 160 000 points) : océans 30 % (dont profond 11 %), montagnes 15 % + pics 4 %, plaines 6 %, toundra 6 %, taïga 5 %, badlands 4 %, forêts 3 % chacune, plage ~2 % émergée, marais 2 %, désert 1,5 %, champignons 0,4 %.
- **Coût** : génération 1,61 ms (plaine), 2,49 ms (montagne), 1,25 ms (caverne), 2,49 ms (gisement) : inchangé.
- **Alternatives écartées** : un axe climatique de plus pour les biomes rares (bruit et réglages en plus pour un seul biome) ; marais par simple `max_height` (trop rares : la terre plate humide est rarement au niveau de la mer).
- **Après relecture (19 biomes)** : `warm_mountains` (climat des montagnes mais chaud et sec : température 0,35, humidité -0,2, érosion -0,55, `max_height: 230`) avec acacias, herbes et buissons sur l'herbe, sable rouge au-dessus de 165, pierre au-dessus de 200 : plus de sapins collés aux badlands sur la carte de la graine 42. Pics enneigés : `steep: snow_block` (la neige couvre les pentes raides, la pierre ne reste que sur les parois). Marais : `level` des `wetlands` à -0,5 (plus d'eau) et nouveau champ de biome `shore_height` (défaut 1 : sol `underwater` jusqu'à mer + 1) mis à -1 pour le marais (boue seulement sous l'eau, îlots herbeux) ; arbres autorisés sur un sol au niveau de la mer (`height < sea_level` au lieu de `<=`, cohérent avec les plantes), sinon les îlots plats du marais restaient nus. Génération : 1,61 ms (plaine), 2,51 ms (montagne), 1,25 ms (caverne), 2,58 ms (gisement) : inchangé.
- **v0.2.1** : biomes plus grands et bandes de chaleur (plus de désert contre la neige), montagnes chaudes jusqu'au sommet : voir D058.

## D042 — Fluides : variantes de bloc, file de blocs actifs et mises à jour de voisinage (v0.2, jalon 5)

- **Variantes plutôt qu'état de bloc** : champ `fluid: (tick_rate, spread, slope_search, renewable, hardens)` d'un bloc du pack ; au chargement, la source génère `<nom>__1` … `<nom>__<spread>` (écoulement, 1 = le plus plein) et `<nom>__falling` (chute), sans objet ni catégorie, nommés comme la source (`Block::family`). `Block::fluid: Option<FluidState { source, level: Source | Flowing(n) | Falling }>`, `Content::fluids` (par source) donne le bloc de chaque niveau. Même principe que les bûches orientées (v0.1, jalon 6) : la palette par section et la sauvegarde par identifiant texte n'ont pas changé. Eau : 5 ticks, 7 blocs, recherche de pente 4, renouvelable ; lave : 30 ticks, 3 blocs, recherche 2, `hardens: (touching: water, source: obsidian, flowing: stone)`.
- **Simulation dans `core`** (`core::updates`, testable sans serveur) derrière un trait `BlockAccess` (bloc, écriture, limites) : le serveur l'implémente sur les colonnes chargées bornées par la bordure (`loader::Bounded`). **File de blocs actifs** `BTreeMap<(tick, ordre), pos>` + table des positions planifiées (la plus proche planification gagne) : aucun balayage, ordre déterministe. Règles proches de Minecraft : niveau voulu d'après les voisins (au-dessus du même liquide = chute ; sinon 1 + le plus plein des 4 côtés ; au-delà de `spread` = assèchement) ; chute prioritaire ; sinon étalement d'un niveau vers les côtés qui mènent au trou le plus proche (BFS limité à `slope_search`), tous les côtés ouverts si aucun ; une chute qui tombe dans son propre liquide ne s'étale pas ; deux sources voisines sur un sol (ou une source) créent une source (`renewable`) ; lave touchant l'eau (dessus ou côtés) → obsidienne (source) ou pierre, lave qui tombe sur l'eau → pierre. Les liquides emportent air et plantes (`replaceable`, `rooted`, `hanging`).
- **Mises à jour de voisinage générales** : `BlockUpdates::set_block` écrit, puis les 6 voisins réagissent (liquides planifiés à `tick_rate`, plantes enracinées sans sol et blocs suspendus — nouveau champ `hanging`, la liane — sans plafond solide ou identique retirés, en cascade) ; tous les changements partent au client comme avant. Remplace le retrait spécial de D039 ; la pose d'une plante vérifie son support (sol ou plafond).
- **Eau générée inerte** : rien n'est planifié au chargement ; un liquide ne bouge que si un voisin change. **Colonnes non chargées** : un liquide qui a besoin d'un voisin non chargé se replanifie 20 ticks plus tard ; une entrée dont la colonne a été déchargée est oubliée (l'écoulement reprend au prochain dérangement — limite acceptée : les ticks planifiés ne sont pas sauvegardés).
- **Réglage** : option de monde `fluids: (flow, updates_per_tick)` dans `world.ron` (défaut `true`, 2048) ; `flow: false` vide la file et fige les liquides ; le budget reporte le reste au tick suivant (résultat différent mais déterministe à budget égal). Choix « Fluides » à la création du monde (`NewWorld::fluids`) et commande `/fluids on|off|query|<budget>` (créatif, budget 1 à 65 536, enregistré dans `world.ron`).
- **Sans allocation par mise à jour** : `Step::Flow` porte au plus 4 cibles dans un tableau ; la recherche de pente marque les cases vues dans un tableau fixe (2 × 8 + 1)² centré sur le départ et sa file est un tableau de même taille (chaque case n'y entre qu'une fois) ; le tampon de propagation de `set_block` est réutilisé ; plus de copie de l'`Arc` des règles (le pas est calculé dans un emprunt séparé).
- **Coût** : banc criterion `fluids/large_flow_settles` (lac qui se déverse par une brèche de 32 blocs dans une fosse, jusqu'à stabilisation) : 5,9 ms au total (cloud) ; mesure initiale : ~2 000 changements en ~500 ticks, **pire tick 0,36 ms**.
- **Choix de la direction (v0.2.1, jalon 3)** : comme Minecraft, les distances au trou sont calculées pour **tous les côtés traversables**, y compris ceux déjà mouillés ; seuls les côtés à la distance minimale qui peuvent recevoir le niveau sont remplis. Avant, un côté déjà rempli sortait de la comparaison : une fois le chemin vers le trou plein, l'eau se rabattait sur les autres côtés et s'élargissait en descendant. Paramètres par liquide dans le pack (`tick_rate` = vitesse, `spread` = portée, `slope_search` = rayon de recherche, compté depuis le côté voisin : trous vus jusqu'à 5 blocs de l'eau, comme Minecraft) : eau 5, 7, 4 ; lave inchangée. Une modification de scène hors des remplissages est une erreur de pack. Banc `fluids/large_flow_settles` : 5,57 → 6,05 ms (moins d'eau déplacée mais une recherche de pente de plus par côté mouillé) ; le test `a_large_flow_settles` attend désormais plus de 400 changements au lieu de 1 000 (l'ancien compte venait de l'élargissement). Les scènes de capture gagnent `edits` (passés par `BlockUpdates`) et `ticks` ; scène `breach` (lac percé au-dessus d'un escalier).
- **Alternatives écartées** : état de bloc séparé (stockage parallèle aux palettes, format de sauvegarde à changer) ; balayage périodique des colonnes (coût proportionnel au monde chargé) ; simulation dans le serveur seul (tests lourds avec génération).

## D043 — Rendu des liquides, nage partagée et seau créatif (v0.2, jalon 5)

- **Surface inclinée** : hauteur d'une case en seizièmes, commune au mailleur et à la physique (`content::surface_sixteenths`) : source 14, écoulement `14 − ⌈12 n / 7⌉` (12 → 2), chute 16. Hauteur d'un coin = moyenne des cases de la **même famille** autour (jusqu'à 4), pleine si l'une a le même liquide au-dessus (cascades continues). Un liquide ne dessine jamais une face partagée avec sa famille ; un liquide surmonté de lui-même est plein. Faces inclinées jamais fusionnées (`single`), surfaces plates (océans) toujours fusionnées. Pas d'AO sur les liquides.
- **Liquide opaque (lave)** : cache la face du dessus du bloc en dessous, et les faces de côté seulement quand il est plein ; sinon on verrait le vide au-dessus d'une surface basse. Le dessus d'un liquide reste dessiné sous un bloc opaque quand il est abaissé.
- **Sommet** toujours de 8 octets ; second mot : `layer:16 drop:4 animation:2 libre:2 lumière:8` (les 8 bits de lumière ciel/bloc sont réservés au jalon 6). `drop` abaisse le sommet en seizièmes ; sur les côtés, `v` est décalé d'autant pour garder l'échelle de la texture.
- **Animation** : temps en uniforme (`effects.x`, bouclé à 3 600 s) ; dessus : défilement lent + ondulation dans le fragment ; côtés : défilement vers le bas. Vitesse par code (`Ripple` eau, `Ooze` lave lente, `Still`) choisie dans le pack (`fluid.view.animation`). Réglage graphique `liquid_animation` (coupé en très bas) : force 0 en uniforme, aucun remaillage. Passe translucide **sans élimination des faces arrière** : la surface reste visible depuis dessous.
- **Vue immergée** : œil sous la surface d'un liquide (client) → brouillard sur la distance 3D, de la couleur du liquide (`fluid.view.fog_color`, `fog_distance` : eau 12 blocs, lave 2,5), commençant à −0,5 × distance derrière la caméra pour teinter aussi le proche, fond de la même couleur. Indépendant du réglage brouillard (information de jeu, coût nul).
- **Nage** (`core::physics::swim`, même code client et serveur via un trait `Terrain` : solidité + liquide par case ; une simple fonction de solidité reste un `Terrain` sans liquide) : immergé si la boîte touche une case dont la surface est au-dessus des pieds ; le liquide le plus épais l'emporte. Paramètres du pack `fluid.motion: (speed, drag, gravity)` : eau 0,5 × marche, 0,8, 0,15 (on coule à ~1 m/s, on remonte à ~2,2 m/s saut maintenu) ; lave 0,25, 0,5, 0,25. Contre une berge dont le dessus est libre 0,6 bloc plus haut : poussée de 6 m/s (Minecraft). Le vol créatif ignore les liquides.
- **Seau** : objets `bucket` (`action: TakeFluid`), `water_bucket` et `lava_bucket` (`PlaceFluid(source)`) dans la nouvelle catégorie `strata:tools`. Message `UseItem { item, against, face }` ; le serveur vérifie que l'objet est dans la barre, la portée, la cadence, puis pose la source (même cible que la pose d'un bloc) ou retire une source visée, par `BlockUpdates::set_block` (l'écoulement suit). Côté client, seul le seau vide vise les sources (boîte pleine). En créatif le seau ne change pas. Le serveur exige l'objet dans **la case choisie** (pas seulement dans la barre) et refuse le seau hors créatif (aucun retour au joueur : `UseItem` n'a pas de réponse) tant que la survie (v0.3) ne lui donne pas de contenu.
- **Captures** : option `--scene <nom>` (diorama `assets/scenes/<nom>.ron`, sans `--seed`) ; scène `fluids` (cascade, écoulement, lave, étang).
- **Coût** : banc `mesh_section_flowing_water` (terrain inondé à tous les niveaux) ~0,23 ms. Le terrain sans liquide coûte ~+6 % d'instructions (callgrind) et +10 à 15 % de temps mesuré ici : les sections dont la palette n'a aucun liquide sautent les tests de liquide (`mesh_faces::<false>`), la clé de fusion est passée de 14 à 6 octets. À surveiller par l'alerte des bancs.
- **Alternatives écartées** : passe séparée pour les liquides (comme les plantes) — les faces de liquide doivent participer au masquage des voisins, et les océans plats se fusionnent mieux dans la passe gloutonne ; sommet de 12 octets (mémoire GPU +50 % pour 6 bits).

## D044 — Bateaux : entités génériques, physique partagée, rendu de modèles en boîtes (v0.2, jalon 5)

- **Types d'entité en pack** : `entities/<nom>.ron` (`Entity(model, texture, size: (largeur, hauteur), boat: Some(Boat(...)))`) et `models/<nom>.ron` (boîtes en seizièmes autour de l'origine, avant vers −Z), registre `EntityTypeId` dans `Content`, retirables par `remove.ron`. Cinq bateaux (chêne, sapin, bouleau, jungle, acacia) partagent le modèle `strata:boat` et prennent la texture de leurs planches. Objets bateau : `action: PlaceEntity(<entité>)`, catégorie `strata:transport`, sprites (chêne dessiné, autres en `Recolor`).
- **Physique** (`core::physics::boat`, sans GPU) : boîte carrée alignée sur les axes (1,375 × 0,5625, indépendante du cap, comme Minecraft), collisions par sous-pas et axe. Flottaison : surface la plus haute sous l'empreinte (cases de liquide remontées jusqu'à 32), vitesse verticale amortie vers `surface − draft` ; ne coule jamais, remonte s'il est immergé. Horizontal façon Minecraft : `v = v × élan + poussée` ; élan `water_momentum` (0,9) sur l'eau et en l'air, **glissance du bloc** dessous au sol (`slipperiness` de bloc, 0,6 par défaut, glace 0,98) : ~8 m/s sur l'eau, 2 m/s à terre, jusqu'à 40 m/s (plafond) sur la glace. Trait `Terrain` : méthode `slipperiness` par défaut.
- **ECS serveur** : composants `boats` (type, corps, commandes du pilote, pilote, dernier état envoyé) et `mounts` (joueur → bateau). Le système des joueurs fait piloter le bateau par les entrées d'un joueur assis (`wish[1]` avance/recule, `wish[0]` tourne) et ne bouge plus son corps ; une **nouvelle** pression d'accroupi demande la descente (tenir accroupi en montant n'éjecte pas). Système des bateaux : un pas par tick, le cavalier est posé au siège (`seat`). Descente : rive libre et portante à côté (côtés, puis arrière, avant ; au niveau de l'eau ou un bloc plus haut), sinon sur le bateau. Monter : clic droit sur un bateau libre à portée (point le plus proche de la boîte) ; retirer : clic gauche en créatif. 512 bateaux au plus. **Veille** : un bateau sans pilote immobile pendant 20 ticks (à flot stable ou posé) n'est plus simulé ; il se réveille quand un bloc à moins d'un bloc de sa boîte change (joueur ou écoulement) ou quand on y monte (pas encore de collisions entre entités pour le « heurter »).
- **Protocole** (version 3) : `NetEntity(u64)` = index | génération << 32 (jamais réutilisé ; un identifiant forgé ne trouve rien), `EntitySpawned(EntityState)`, `EntityMoved` (seulement si position ou cap a changé), `EntityRemoved`, `Mounted(Option<NetEntity>)` ; intentions `InteractEntity`, `AttackEntity`, pose par `UseItem`. Toutes les entités sont envoyées à l'arrivée (pas encore de filtrage par distance : à revoir avec les créatures).
- **Client** : pas de prédiction du bateau (latence d'un tick en solo, acceptable pour un bateau) ; `ClientEntities` interpole position et cap (chemin le plus court) entre les deux dernières poses sur un tick. Le joueur assis ne prédit plus son corps (pas de rejeu) ; ses yeux suivent la pose interpolée du bateau + siège, la vue reste libre. Visée : rayon contre les boîtes des entités, retenue si plus proche que le bloc visé ; le bateau monté est ignoré. HUD : rappel « <Accroupi> : descendre du bateau » (élément `mount`, déplaçable).
- **Rendu des modèles** : `ModelLibrary` (quads de boîtes, UV en blocs, ombrage par face comme les blocs) ; chaque image, les modèles visibles (sphère englobante contre le frustum) sont placés relativement à la caméra sur le CPU et dessinés en **un seul appel** (`model.wgsl`, mêmes groupes caméra/textures que les blocs, brouillard identique), après les blocs opaques et avant l'eau. Coût négligeable (252 sommets par bateau).
- **Sauvegarde** : `entities/<espace>/<dimension>.ron` (`Entities(boats: [Boat(kind, position, yaw)])`, identifiants texte) ; absent = aucun bateau (mondes existants compatibles, format inchangé) ; `player.ron` gagne `boat: Option<index>` (`#[serde(default)]`) pour se rasseoir au chargement.
- **Alternatives écartées** : prédiction client du bateau (rejeu de deux corps, réconciliation compliquée, gain faible en solo) ; boîte de collision tournée (OBB) ; maillage GPU par type avec matrice par instance (plus de code de pipeline pour une poignée d'entités).

## D045 — Lumière : donnée dérivée, moteur pur dans `core`, calcul client sur un thread dédié (v0.2, jalon 6)

- **Répartition** : la lumière se déduit des blocs, elle n'est ni sauvegardée ni envoyée par le réseau. Moteur pur `core::light` (testable sans GPU) ; le **client** la calcule pour le rendu (il n'écrit toujours pas dans le monde : la lumière n'est pas un état du monde) ; le serveur réutilisera le même moteur en v0.4 (apparition des monstres selon la lumière), via le trait `BlockSource`. Calcul côté serveur puis envoi écarté : 4 Kio par section mixte à transmettre et à garder en double, pour une donnée que le client sait reconstruire.
- **Règles** (façon Minecraft, lumière blanche 0-15) : la lumière du ciel 15 **descend sans perte** dans les blocs d'opacité 0 (`15 − opacité` vers le bas depuis 15), sinon chaque pas coûte `1 + opacité` du bloc atteint ; la lumière des blocs part de `light_emission` (pack, 0-15) avec la même perte. Le haut du monde (y = 511) est source du ciel. Opacités du pack : feuilles 1, eau et glace 2, verre, plantes, torche et lanterne 0, lave et blocs pleins 15. Émissions : torche 14, lanterne, pierre lumineuse et lave 15.
- **Stockage** : un octet par bloc (ciel en 4 bits hauts, bloc en 4 bits bas), `SectionLight::Uniform` (aucune allocation : ciel ouvert au-dessus du terrain, roche noire dessous) ou `Mixed(Arc<[u8; 4096]>)` partagé avec les copies envoyées au rendu (copie à l'écriture). Recompactage en uniforme après le calcul initial.
- **Calcul initial d'une colonne** : sections au-dessus du plus haut bloc = ciel 15 sans calcul ; puits de ciel verticaux jusqu'au premier bloc qui atténue ; lampes ; puis flood fill semé **seulement** là où la lumière peut encore bouger (bords des puits plus bas à côté, premier bloc atténuant, lampes, échange des faces partagées avec les colonnes voisines déjà éclairées, dans les deux sens, en sautant les sections uniformes identiques). Le résultat ne dépend pas de l'ordre d'arrivée des colonnes (testé).
- **Mise à jour incrémentale** : à chaque bloc changé (avec l'ancien bloc ; un canal sauté si opacité et émission sont inchangées), retrait puis ajout en deux files comme Minecraft : le retrait éteint tout voisin dont la lumière a pu venir de la case (`niveau ≤ atténuation`), met en file d'ajout le bord plus lumineux et les sources rencontrées ; l'ajout relit la valeur courante à chaque sortie de file. La lumière ne se propage que dans les colonnes éclairées, à travers leurs frontières. Sections signalées : celles dont la lumière **ou la bordure d'un bloc** a changé (pour le remaillage lissé). Tests : poser puis casser une torche = toutes les valeurs identiques (aussi à cheval sur deux colonnes), 120 modifications aléatoires = recalcul complet.
- **Client** : thread `lighting` dédié (et non les threads de maillage : la propagation est séquentielle sur une carte partagée). Il reçoit les colonnes en `Arc<Column>` **partagées** avec `ClientWorld` (copie seulement quand un bloc change, au plus une fois par colonne et par image : les changements de l'image sont regroupés) et éclaire une colonne quand ses 8 voisines sont là, comme le maillage. Il renvoie les sections changées ; `ClientWorld` les garde (ciel ouvert là où rien n'est arrivé) ; le travail de maillage emporte les 27 `SectionLight` autour de la section (copies d'`Arc`) et le thread de maillage en tire la lumière par case (`Neighborhood::resolve_light`), rien n'est recopié sur le thread de rendu. Les sections touchées sont remaillées. **Lots bornés** (16 travaux ou 4 ms) : un résultat partiel part après chaque lot ; les changements de blocs et les retraits passent avant les colonnes à éclairer, sans réordonner les travaux d'une même colonne (un changement pour une colonne en attente est fusionné dans son insertion). Une colonne renvoyée par le serveur alors qu'elle est éclairée est recalculée (`remove_column` puis éclairage). Arrêt : drapeau `AtomicBool` vérifié avant chaque travail (fermer un monde n'attend pas la file). Thread mort : signalé une fois (`error`), le monde passe en éclairage plat et `is_idle` ne bloque plus les bancs.
- **Hachage** : `ColumnMap` (hachage multiplicatif façon `FxHasher`, sans crate) pour les cartes par colonne du moteur : le hachage par défaut représentait plus de la moitié du coût de propagation.
- **Coût** (cloud) : 1,2 ms par colonne générée (voisines éclairées), 0,65 ms pour poser puis casser une torche en plein air ; après la relecture (curseur de blocs qui garde la dernière colonne dans `spread`/`unspread`, colonnes lues une fois par face dans l'échange des bords) : 1,04 ms et 0,60 ms. Le thread `lighting` compte dans les threads de travail : un thread de maillage de moins s'il y en a au moins deux.
- **Réglage « Éclairage »** (`graphics.lighting`) : complet ou **plat** (aucun thread ni calcul, colonnes marquées éclairées en ciel ouvert dès leur arrivée, captures comprises) ; appliqué à chaud (passage au complet : lumière effacée puis recalculée, anciens maillages gardés en attendant). Complet dans tous les préréglages, très bas compris : le plat éclaire grottes et nuit, ce qui change le jeu plus qu'un réglage de qualité.
- **Limite connue** : une colonne déchargée laisse chez ses voisines la lumière qu'elle leur donnait, jusqu'à leur propre déchargement (bord de la distance de vue, invisible en pratique).
- **Alternatives écartées** : stockage séparé ciel/bloc (deux tableaux de 2 Kio, deux accès) ; propagation sur les threads de maillage par travaux indépendants (frontières de colonnes à recoller) ; copie complète des blocs dans le thread (mémoire doublée).

## D046 — Rendu de la lumière : lissage par sommet, courbe en uniforme, maillage après la lumière (v0.2, jalon 6)

- **Sommet** (toujours 8 octets) : second mot `layer:16 drop:4 animation:2 libre:2 bloc:4 ciel:4` (l'octet `PackedLight` tel quel). Ciel et bloc restent séparés pour que la nuit (jalon 7) ne baisse que le ciel.
- **Lissage** (`mesher/shading.rs`, façon Minecraft) : chaque coin moyenne, canal par canal (arrondi au plus proche), la cellule devant la face et les trois cellules du côté de la face autour du coin ; les cellules opaques sont ignorées, et la cellule de coin aussi quand les deux côtés sont opaques (la lumière ne passe pas en diagonale). Les 3 × 3 cellules autour de la cellule de devant sont lues une fois (opacité + lumière) et partagées par l'AO et la lumière ; si toutes les cellules claires ont la lumière de devant (air libre, roche), aucun calcul. Réglage `smooth_lighting` (coupé en très bas) : sans lui, la face prend la lumière de la cellule de devant. Liquides : même lissage, sans AO. Plantes et torches (croix) : lumière de leur propre cellule.
- **Fusion gloutonne** : la clé de fusion porte la lumière des 4 coins (12 octets au lieu de 6) ; deux faces de lumières différentes ne fusionnent pas. La diagonale du quad est choisie sur l'AO puis la lumière.
- **Shader** (`light.wgsl`, ajouté à `block.wgsl` et `model.wgsl`) : niveau = `max(ciel × facteur, bloc)` ; courbe de Minecraft `l / (4 − 3l)` tirée vers `1 − (1 − x)⁴` par le réglage **luminosité** (0-100 %, 50 par défaut, identique dans tous les préréglages et sans effet sur « personnalisé ») ; plancher d'ambiance 0,2 (rien n'est jamais tout noir) ; résultat en valeur d'affichage converti en linéaire (`^2,2`, les cibles sont sRGB) ; plein jour = couleurs inchangées. Teinte chaude `(1, 0,8, 0,56)` là où la lumière des blocs dépasse celle du ciel. Uniforme caméra : `light = (facteur du ciel, luminosité, plancher)` ; `Renderer::sky_light` (1 pour l'instant) servira à la nuit sans remailler.
- **Ordonnancement** : une section n'est maillée qu'une fois **sa colonne et ses 8 voisines éclairées** (la bordure lissée lit la lumière des voisines) ; le thread de lumière renvoie à chaque lot les colonnes éclairées pour la première fois (`LightResult::lit`) et les sections signalées par le moteur ; une colonne qui devient « éclairée avec ses voisines » est maillée en entier, sinon seules les sections signalées (lumière ou bordure changée) sont remaillées. Plus de double maillage au chargement ; la bordure de chargement perd un anneau de colonnes maillées (il faut 5 × 5 colonnes chargées). Un changement de bloc remaille tout de suite les sections voisines (réactivité) avec une **lumière provisoire** de la case changée (`ClientWorld::guess_light` : le maximum de ses voisines éclairées atténué, et sa propre émission, sans jamais assombrir), la lumière exacte suit quelques millisecondes après. `is_settled` (bancs) attend aussi que le thread de lumière soit à jour (`LightWorker::is_idle`, compte des travaux envoyés).
- **Captures** : `render_image` éclaire tout le monde chargé avant de mailler (`ClientWorld::compute_light`, résultat indépendant de l'ordre). Scène `light` (grotte fermée éclairée par une torche à cheval sur deux colonnes, tunnel sans lumière, prairie) ; `caves-42` refaite (grotte sans lumière : sombre). `ravine-42` non refaite (paramètres de capture perdus ; ravin au jour, peu changé).
- **Modèles** (bateaux) : lumière de la cellule à 0,5 bloc au-dessus de leur position (au-dessus de l'eau), attribut par sommet, même courbe.
- **Torches et végétation** : une croix qui émet de la lumière n'est jamais retirée par le réglage végétation (réduite ou coupée).
- **Coût** (cloud, même machine, avant → après) : section de surface 0,21 → 0,21 ms, damier (pire cas) 0,97 → 1,44 ms (+49 % : toutes les faces isolées, lumière variable), eau qui coule 0,24 → 0,31 ms. Banc lu avec lumière réelle (`with_light`). Réglage « éclairage lissé » pour réduire.
- **Alternatives écartées** : remailler à chaque arrivée de lumière (double maillage) ; sommet de 12 octets ; lumière par face seulement (paliers visibles) ; une texture de lumière 3D échantillonnée par le shader (mémoire GPU et mise à jour par section).

## D047 — Jour, nuit et ciel : cycle dans `core`, heure du serveur interpolée, ciel en passe plein écran (v0.2, jalon 7)

- **Cycle** (`core::sky::DayCycle`, pur et testé) : `day` de `dimensions/<nom>.ron` (`length` 24 000 ticks = 20 min, `day_share` 0,5 — paramètre que les saisons moduleront en v0.5 —, `twilight` 0,06 du cycle par lever/coucher, `night_light` 0,2), tout borné (1 min à 10 h, part du jour 5-95 %, crépuscule ≤ la plus courte des deux parts). Le temps 0 est le premier lever. **Facteur du ciel** = `night_light + (1 − night_light) × smoothstep` d'une marge signée continue (distance au lever ou au coucher le plus proche, positive le jour) : continu sur tout le cycle, quelle que soit la part du jour (testé tick par tick, dans `[night_light, 1]`). Soleil : un demi-tour pendant le jour, un demi-tour pendant la nuit, quel que soit leur rapport ; lever à l'est (+X), chemin penché vers le sud (`path_tilt`). **Lune** : 8 phases, une par jour (nuit comprise), 0 = pleine.
- **Heure du monde** : `world.ron.day_time` compte désormais les ticks **depuis le premier lever** (sans modulo : les jours se comptent pour les phases) ; anciens mondes compatibles (valeur < 24 000). Option de monde `day_cycle` (création : bouton « Cycle jour/nuit » ; commande `/daycycle on|off|query`), `#[serde(default = true)]`. L'heure avance à chaque tick joué (donc gelée en pause). `/time set` avance jusqu'au **prochain** moment demandé (jamais de retour en arrière, les phases continuent), `day`/`night` juste après le lever/coucher (moitié du crépuscule), `noon`, `midnight` ou ticks ; `/time add` ajoute (saturé) ; la réponse donne l'heure du jour, la durée et le numéro du jour.
- **Protocole** (version 4) : `ServerMessage::DayTime { time, cycle }` à l'arrivée, tous les 20 ticks (`DAY_TIME_PERIOD`) et après chaque commande ; `NewWorld.day_cycle`.
- **Client** : `DayClock` avance au rythme de 20 ticks/s entre les messages, rattrape l'écart en accélérant (au plus ×2) ou en ralentissant (jusqu'à l'arrêt) : **jamais de recul** ; il ne dépasse pas le dernier message de plus de 1,5 période, donc s'arrête tout seul quand le serveur s'arrête (pause) ; un écart de plus de 200 ticks (`/time`) est rejoint d'un coup. Écran titre : terrain au moment `day` (lumière pleine, lueur du matin).
- **Ciel** (`skies/<dimension>.ron`, chargé depuis les packs **et** les packs de ressources) : dégradés zénith/horizon de jour, de nuit et de crépuscule, textures `sun`/`moon` (sprites 16 × 16 du pack, rampes `sun` et `moon` de la palette), tailles, inclinaison du chemin, étoiles (densité, éclat, scintillement), bornés. Sans fichier : bleu uni, sans astres. `SkyFrame` (client, pur) mélange en linéaire nuit → jour selon la lumière du jour, tire le zénith vers le crépuscule et calcule la lueur. **Passe plein écran** (`sky.wgsl`, un triangle) dessinée en premier dans la passe du monde, sans profondeur, avec les groupes caméra/textures des blocs : direction de vue par l'inverse de la vue-projection relative à la caméra ; lueur orangée près de l'horizon côté soleil ; étoiles procédurales (cellules d'un cube tournant avec le chemin du soleil, ~2 pixels, hachage entier, scintillement par sinus) qui s'effacent près de l'horizon et au jour (`(1 − jour)²`) ; soleil et lune lus texel par texel (`textureLoad`, pixel art net), droits à l'écran ; phase de la lune ombrée par texel (terminateur elliptique). Pas de ciel avec les yeux dans un liquide (son brouillard le cache). Le **brouillard** et la couleur d'effacement prennent l'horizon du moment (un peu de lueur au crépuscule). Facteur du ciel dans l'uniforme existant : la nuit tombe **sans remailler**.
- **Réglage** `stars` (graphismes, coupé en « très bas », coût presque nul). Captures : `--time <tick>` (midi par défaut ; aussi l'heure de départ d'un monde temporaire `--seed`).
- **Relecture** : la lune change de phase **à midi** (sous l'horizon ; testé : jamais tant qu'elle est au-dessus de −0,12). Le serveur envoie son cycle borné (`DayState { time, flows, cycle }`) dans `Welcome` (protocole 5) : le client n'utilise plus ses propres packs pour le cycle (seules les captures hors ligne le lisent localement) et a l'heure avant la première image du monde ; `/time` relit le cycle de la dimension du joueur. Le ciel est dessiné **après les opaques**, sur le plan lointain (`GreaterEqual` en reverse-Z, sans écriture) : seuls les pixels vides sont calculés. Les étoiles scintillent sur un temps enroulé sur 2π avec des vitesses entières (pas de saut). L'horloge du client s'arrête en pause.
- **Alternatives écartées** : heure dans chaque `Tick` (message par tick plus lourd sans besoin) ; sphère de ciel maillée (plus de géométrie, même rendu) ; 8 textures de phases (le pack n'a qu'une lune à dessiner) ; lumière de la nuit par remaillage (coût de tout le monde chargé à chaque palier).

## D048 — Nuages : grille d'instances façonnée dans le shader, motif périodique, deux passes (v0.2, jalon 7)

- **Pack** : `clouds` (optionnel) de `skies/<dimension>.ron` : hauteur du dessous (Terra : 300, au-dessus des collines, sous les grands pics), épaisseur (4), taille de cellule (12), **couverture** 0-1 (0,45 ; la météo de la v0.5 la modulera), opacité, vitesse (blocs/s) et direction (degrés), couleurs jour / crépuscule / nuit. Tout borné (`core::sky::Clouds`, testé). Sans `clouds` : pas de nuages.
- **Dérive déterministe** : décalage = vitesse × temps du monde (ticks, interpolé) ; même heure, même ciel (captures `--time`, rechargement). Le temps gelé en pause gèle les nuages.
- **Sans maillage** : une instance par cellule d'une grille qui suit la caméra (portée = 2 × distance du brouillard, bornée à 256-512 blocs) ; le vertex shader tire la couverture d'un bruit de valeur à deux échelles (nœuds tous les 16 et 4 cellules) évalué **par cellule** (carrés pixel art) et réduit à rien les cellules vides et les faces latérales collées à une cellule nuageuse. Le motif se répète toutes les 256 cellules : la position de la caméra dans le motif est calculée en `f64` puis ramenée à une période, donc précise et sans tremblement partout dans le monde. Aucun travail CPU par image hormis un uniforme de 64 octets.
- **Réglage `clouds`** : désactivés / **simples** (une face plate par cellule : 6 sommets) / **complets** (boîtes à dessus, dessous et côtés ombrés : 36 sommets). Préréglages : très bas désactivés, bas et DS simples, moyen à ultra complets. Application à chaud (lu dans `RenderOptions` à chaque image). Volume choisi plutôt que deux couches : silhouette « à la Minecraft », même coût de géométrie à peu près, et un seul motif à régler.
- **Deux passes en mode complet** (profondeur seule, puis couleur en `Equal`, position `@invariant`) : les nuages translucides ne s'empilent pas (une seule surface par pixel), et le relief qui dépasse les cache correctement. En mode simple, une seule passe (couleur + écriture de profondeur) : une couche plate ne se recouvre pas. Dessinés après les blocs opaques, avant l'eau. Couleur : nuit → jour selon la lumière du jour, puis vers la teinte du crépuscule ; fondus vers la couleur du brouillard au-delà de 45 % de la portée, transparents au bord.
- **Coût connu** : la couverture (`cloudy()`, deux bruits de valeur) est recalculée par sommet, et jusqu'à 5 fois en mode complet (cellule + 4 voisines) ; négligeable aujourd'hui, à mettre en texture (une valeur par cellule) si une mesure le montre.
- **Alternatives écartées** : maillage CPU remaillé par la dérive (coût par image) ; lancer de rayons plein écran (coûteux en pixels sur le DS, profondeur plus délicate) ; deux couches plates (moins lisible en volume).

## D049 — Feu : règle des mises à jour planifiées, âge hors du monde, hasard haché (v0.2, jalon 8)

- **Pack** : champ `flammability: (catch, burn)` d'un bloc (échelle de Minecraft : `catch` = facilité avec laquelle l'air voisin s'enflamme, `burn` = facilité avec laquelle le bloc lui-même prend et se consume). Bûches (5, 5), planches (5, 20), feuilles (30, 60), herbes, fougères, buissons, fleurs (60, 100), liane (15, 100). Le bloc `strata:fire` porte `fire: (tick_rate: 30, max_age: 15)` : sans objet, sans collision, remplaçable, lumière 15, rendu en croix (texture fixe ; l'animation vient avec les textures animées). Un liquide `puts_out_fire: true` (l'eau) l'éteint.
- **Simulation** (`core::updates::fire`) dans la même file de blocs actifs que les liquides, avec le **même budget par tick** (`fluids.updates_per_tick`), où **un pas de feu compte pour trois** (`FIRE_UPDATE_COST` : banc `fire/prairie_fire_40_ticks`, 6 988 pas de feu en 35,8 ms soit ~5,1 µs le pas, contre 3 478 pas de liquide en 6,3 ms soit ~1,8 µs pour `fluids/large_flow_settles` ; la boîte d'air de 53 cases lue à chaque pas domine). Au budget par défaut (2 048), un incendie ne prend donc pas plus de ~3,5 ms par tick ; `fluids.flow: false` ne fige plus que les liquides (les entrées de liquide sont oubliées au moment où elles sortent de la file). Règles proches de Minecraft : pas tous les 30 + 0-9 ticks ; l'âge croît de 0 ou 1 ; le feu tient sur un bloc solide ou contre un bloc inflammable, jamais contre un liquide qui l'éteint ni sous la pluie ; sans combustible voisin, il meurt au-delà de l'âge 3 ; à l'âge maximal, 1 chance sur 4 de mourir sauf s'il brûle sur un combustible encore destructible ; chaque voisin inflammable prend avec `burn / 300` (côtés) ou `/ 250` (dessus, dessous) et devient air ou parfois une nouvelle flamme ; l'air de la boîte 3 × 6 × 3 (jusqu'à 4 au-dessus) qui touche un bloc inflammable s'allume avec `(catch + 54) / (âge + 30)` sur 100 (plus rare en hauteur). Un feu à son âge maximal **ne se propage plus** : les âges ne font que croître le long d'une chaîne de feux, donc tout incendie s'éteint (test : forêt de 9 × 9 brûlée puis éteinte, aucun bloc actif). Voisinage : un feu qui perd son support ou touche de l'eau s'éteint aussitôt (même mécanisme que les plantes sans sol).
- **Âge hors du monde** : table `position → âge` dans `BlockUpdates` (pas de variantes de bloc comme les liquides : 16 variantes pour une donnée éphémère, sans intérêt pour la sauvegarde). Retirée quand le bloc change ou que son entrée sort de la file sans feu. Comme les ticks planifiés (D042), ni l'âge ni le pas prévu ne sont sauvegardés ; mais **au chargement d'une colonne** (générée ou lue), `BlockUpdates::wake_fires` replanifie ses feux à l'âge 0 (seules les sections dont la palette contient un feu sont parcourues) : un feu rechargé ne reste jamais figé (test serveur).
- **Hasard déterministe** : splitmix64 amorcé par un hachage de (graine du monde mêlée à la dimension par FNV-1a, position, tick, sel) ; deux sels distincts pour le délai du pas et pour les chances du pas, qui sinon tiraient les mêmes nombres. Même ordre de file → même incendie. Tests : deux exécutions identiques à budget égal (2048 et 2) ; incendie de forêt figé sur une valeur de référence (nombre de changements et empreinte) ; autre graine ou autre dimension → autre incendie.
- **Valeurs dans le pack** : toutes les constantes du feu (délai, écart, âges, chances, zone d'allumage 3 × 6 × 3) sont des champs de `FireDef` (défauts de Minecraft, bornes dans `clamped()`, zone limitée à 7 × 7 × 12), écrits en entier dans `blocks/fire.ron` et reportés dans `docs/regles/equilibrage.md`.
- **Options de monde** : `fire: (spread, destroy)` dans `world.ron` (défaut `true`, `true`), boutons « Feu » et « Brûle » à la création (`NewWorld::fire_spread`, `fire_destroy` ; protocole version 6), commande `/fire spread|destroy on|off`, `/fire query`. `spread: false` : aucun nouveau feu (le voisin qui prend est seulement consumé) ; `destroy: false` : rien n'est consumé, le feu meurt tout de même à l'âge maximal.
- **Pluie (v0.5)** : point d'entrée `BlockAccess::rains_on(pos)` (faux par défaut), déjà consulté pour l'existence et l'allumage d'un feu ; testé avec un monde où il pleut partout.
- **Briquet** : objet `flint_and_steel`, `action: Ignite("strata:fire")`, catégorie Outils, créatif seulement (comme les seaux) ; le serveur vise la même case qu'une pose de bloc, exige de l'air ou une plante, et que le feu puisse y tenir.
- **Hors périmètre** : dégâts au joueur (pas de vie avant la v0.3). **Lave qui allume** les blocs inflammables proches : non fait, la lave immobile n'est jamais planifiée ; à faire avec les ticks aléatoires (croissance des plantes, v0.3+).

## D050 — Textures vivantes : images supplémentaires après les premières, animation et variantes dans le shader, raccords au maillage (v0.2, jalon 8)

- **Format** (`core::texture::multi`, guide : `docs/guide-textures.md`) : trois recettes de plus. `Animated(frames, frame_time)` ; `Random(variants, weights)` ; `Connected(base, connect: Edges | Vertical, border)`. Les images viennent de `Frames` : `List`, `Reseed` (même recette, autre graine ; l'image 0 garde la graine d'origine, donc les minerais posés sur la pierre ne changent pas), `Scroll`, `Sway`. PNG : bande verticale d'images carrées = animation ; une bande qui remplace une texture animée hérite de son `frame_time`. Bornes : 64 images, `frame_time` 1-255, poids 1-64, bordure ≤ 4. Pas d'imbrication (une base nommée fournit sa première image).
- **Couches** : `TextureLibrary.images` garde **une couche par texture nommée** (son `TextureId` ne change pas : blocs, icônes, wiki, ciel inchangés) ; les autres images vont dans `extra`, après toutes les premières (`layers()`, `image_layer(texture, i)`). `layouts[TextureId]` dit comment les utiliser. Raison : pas d'identifiants synthétiques pour les images, et le reste du moteur continue d'adresser une texture par sa couche.
- **Animation dans le shader** : tampon de stockage (groupe 1, liaison 2, étage vertex) d'un `u32` par couche, `première_extra:16 images:8 frame_time:8` ; le shader choisit `(ticks / frame_time) % images` (miroir CPU : `TextureLayout::frame_at`, testé). Aucun remaillage ni envoi par image. Le format de sommet ne change pas (couche 16 bits, `animation:2` reste le code de défilement des liquides de D043) : on **garde le défilement** de l'eau et de la lave (il montre le sens du courant) et on y ajoute l'ondulation par images (`Sway`).
- **Variantes aléatoires dans le shader de fragments** (relecture du jalon) : choisies au maillage, elles entraient dans la clé de face et cassaient la fusion gloutonne. Le mailleur garde maintenant la couche de base ; le fragment retrouve son bloc (`floor(position locale interpolée − normale × 0,5)` + origine de la section, entière, passée en *immediates* avec le décalage caméra : 32 octets au lieu de 16) et tire la variante par `position_hash` (même code qu'en Rust) et une table de stockage (groupe 1, liaison 3, étage fragment) : par couche, la couche de la deuxième image et `début:24 images:8` vers les **cumuls précalculés** des poids. Miroir CPU testé contre `TextureLayout::random_index` sur toutes les textures aléatoires du jeu ; captures identiques à l'ancienne version à 12 pixels près. Les plans de plantes ne prennent pas de variante (comme avant). **Sommets** d'une section de surface vallonnée en pierre à 3 variantes (test `random_variants_add_no_vertex_to_a_surface_section`) : lumière lissée 2 012 → 1 816 (= sans variantes), lumière plate 1 732 → 1 164 (−33 %). `random_index` reste le miroir CPU (tests), pas un chemin chaud.
- **Raccords au maillage** (`client::mesher::variants`) : la couche choisie remplace celle du bloc dans la clé de face (un raccord dépend des voisins, pas seulement de la position). `MeshBlock.varied` (textures connectées seulement) évite tout coût aux autres blocs. Raccord `Edges` : côtés pris dans le repère de texture de la face (`right`, `down`), voisin identique dont la face n'est pas cachée par un bloc identique ; `Vertical` : faces de côté seulement. Les blocs couchés (bûches) ne sont pas raccordés (repère tourné).
- **Hachage de position** : `content::position_hash` (multiplications et mélanges 32 bits, recopié dans `block.wgsl`), coordonnées du monde : même variante quelle que soit la section ou la machine.
- **Réglages** : `liquid_animation` devient `animated_textures` « Textures animées » (alias serde pour les anciens fichiers ; coupé en très bas, coût nul : uniforme ; le shader ne lit plus la table d'animation quand il est coupé) ; nouveau `texture_variants` « Variantes de textures » : variantes aléatoires par l'uniforme `effects.w` (coût nul), raccords au maillage (remaille) ; coupé en très bas.
- **Formats refusés** : `Frames::List` qui cite une texture de plusieurs images est une erreur de pack (elle ajoutait silencieusement toutes ses images).
- **Limite de couches** : la carte demande maintenant `max_texture_array_layers` de l'adaptateur (Vulkan garantit 256, 2 048 en général) ; le jeu de base doit tenir dans 256 (test).
- **Coût** (banc de maillage avec herbe, terre, pierre à 3 variantes, VM partagée, avant le passage au shader) : surface 0,28 ms, damier 2,05 ms ; sans variantes : 0,30 ms et 1,90 ms. Depuis, les variantes ne coûtent plus de faces ; le shader fait au plus 64 tours de boucle par pixel des seules couches aléatoires (3 en pratique).
- **Portail d'essai** `strata:portal` : translucide, sans collision, lumière 11, animé ; décoratif (vrais portails en v0.10). `Block::hit_box` vise désormais tout cube non liquide, même sans collision, pour pouvoir le casser. **Bibliothèque** `strata:bookshelf` : planches dessus et dessous, côtés connectés verticalement, inflammable.


## D051 — Atmosphère : biomes envoyés avec les colonnes, teintes au maillage, brouillard du biome (v0.2, jalon 9)

- **Biomes côté client** : le serveur envoie avec chaque colonne sa carte des biomes 16 × 16 (`core::chunk::BiomeMap`, `BiomeId` = rang du biome dans la liste triée par identifiant de `WorldgenContent::biomes`) dans `ServerMessage::Column { column, biomes }`, et la liste des biomes (`BiomeInfo`) dans `Welcome` (protocole 7). Le client ne fait que l'afficher (F3 : « Biome : … »). 16 × 16 plutôt que 4 × 4 : les frontières suivent exactement celles du terrain généré (herbe, sable) ; 256 octets par colonne sur le fil (postcard, entiers variables).
- **Sauvegarde : recalculée depuis la graine**, jamais stockée. Les biomes sont une fonction pure de la graine et de la position (rien ne les modifie en v0.2), et un rang numérique stocké deviendrait faux dès qu'un pack ajoute un biome. Le calcul (`Generator::biome_map`, 218 µs par colonne, banc `biome_map_column`) est fait par les **threads de génération** (`Job::Biomes`), pas par le tick : une colonne lue d'une région n'est envoyée qu'avec ses biomes (test `saved_columns_come_back_with_their_generated_biomes`). Si les biomes deviennent modifiables (v1.x), on stockera une palette d'identifiants texte par colonne.
- **Teintes** (`core::content::tint`) : chaque biome porte `colors: (grass, foliage, water, fog)`, des **facteurs** par canal en espace d'affichage (1 = couleur peinte, bornés à 0-2, transmis en `Tint` 8 bits où 128 = ×1) ; un bloc porte `tint: (kind: Grass|Foliage|Water, faces: All|TopFringe)`. Herbe (`TopFringe` : dessus teinté, côtés teintés seulement sur la frange, dessous jamais), herbes hautes, fougères, buissons (`Grass`) ; feuilles de chêne, de jungle, d'acacia, lianes (`Foliage`) ; eau (`Water`). Bouleau et sapin gardent leur couleur propre. **Facteurs plutôt que textures neutres** : les plaines (facteur 1) restent exactement comme avant, les icônes, le wiki et la planche de textures gardent leurs couleurs sans teinte par défaut à appliquer, et les rampes gardent leurs nuances (une texture grise teintée perd la variation de teinte de la rampe). Limite : un facteur ne peut pas changer une couleur au-delà de ×2 par canal (largement assez pour savane, marais, taïga).
- **Frange des côtés** : une recette `Overlay` marque les pixels de sa base restés visibles avec l'alpha `UNTINTED_ALPHA` (254), invisible ailleurs (icônes, wiki, test d'alpha à 0,5) ; sur une face masquée, le shader teinte selon `clamp(a × 255 − 254, 0, 1)`, que les mipmaps mélangent proprement. Un pack de ressources en PNG fait de même (guide des textures). Rejeté : un second quad de frange (z-fighting, faces en plus), une couche de masque par texture.
- **Mélange au maillage** : `ColumnTints` (client) calcule par colonne, pour chaque sorte, la couleur de chacun des 17 × 17 coins : moyenne des 2r × 2r blocs qui touchent le coin (tables de sommes, 8,4 µs par colonne à r = 3, mise en cache par colonne et par rayon, partagée par ses sections via `Arc`). Un coin ne dépend que de sa position dans le monde : **aucune cassure** aux frontières de colonnes (test sur deux colonnes maillées). Rayon 0 : une couleur par bloc (frontières nettes). Le rayon est borné à 8 (les 8 colonnes voisines suffisent). Réglage `biome_blend` « Mélange des biomes » : très bas 0, bas et DS 1, moyen 2, haut 3, ultra 4 ; changer la valeur remaille.
- **Fusion gloutonne** : la clé de face (12 → 16 octets) porte la couleur quand les 4 coins sont égaux ; sinon la face est seule (quad 1 × 1, couleurs par coin). Loin des frontières tout fusionne comme avant (test).
- **Sommet 8 → 12 octets** : troisième mot `r:8 g:8 b:8 masqué:1`. Mesure (captures, tout le monde chargé) : graine 42, préréglage haut, 6,78 M sommets : sommets 54 → 81 Mo, avec les indices 95 → 122 Mo (+29 %) ; DS, 1,88 M sommets : 26 → 34 Mo (+7,5 Mo, très loin des 2 Go). Rejeté : palette de couleurs par section adressée par des bits volés à la couche (2 bits libres seulement, table par section à gérer) ; texture de couleurs autour de la caméra lue par le shader (pas calculé au maillage, mise à jour à chaque déplacement).
- **Coût de maillage** (VM partagée) : section de surface avec herbe teintée 0,265 ms, la même à cheval sur une frontière 0,28 ms, damier 2,11 ms, eau qui coule 0,38 ms.
- **Distance demandée et brouillard** (relecture) : une section n'est maillée qu'avec ses 5 × 5 colonnes chargées et éclairées (D046), donc les deux derniers anneaux du disque chargé ne sont jamais dessinés (`world::UNDRAWN_RING` = 2). Le client demande au serveur `distance de rendu + 2` colonnes (`world::requested_view_distance`, borne du protocole portée à 40) : la distance affichée dans les options est celle qui est dessinée. Le brouillard se termine à `(distance dessinée − 2) × 16` blocs (`JAGGED_EDGE` : le disque dessiné est crénelé en diagonale et la caméra peut être n'importe où dans sa colonne) ; un test reconstruit le disque du serveur (`protocol::in_view_disc`, partagé avec le chargeur) et les règles d'éclairage et de maillage du client, et vérifie que le brouillard est complet avant la première colonne non dessinée vue de plusieurs points de la colonne de la caméra (distances 2 à 32). Mesure DS (`--bench-scene flyover --preset ds`, xvfb, cloud) : pic RSS 218 → 234 Mio, démarrage jusqu'au monde chargé ~7,7 → ~12,3 s (disque de 8 au lieu de 6, ~1,8 × plus de colonnes) ; très loin des 2 Go, gardé. Début du brouillard à 60 % de la fin (inchangé).
- **Plus tard (v1.0)** : biomes envoyés en palette par colonne (moins d'octets quand une colonne n'a qu'un ou deux biomes), avec le protocole multijoueur.
- **Teinte du brouillard** : `colors.fog` multiplie l'horizon du ciel (donc l'heure : nuit sombre, lueur au crépuscule) ; moyenne linéaire des biomes chargés à ±24 blocs de la caméra (pas de 8), suivie en douceur (`sky::BiomeFog`, ~1,5 s pour les deux tiers du chemin ; captures : sans lissage). L'horizon **du ciel** prend la même teinte que le brouillard (`SkyFrame::with_fog_tint`) : le terrain noyé et le ciel derrière lui restent d'une seule couleur, ainsi que la couleur d'effacement et le fondu des nuages.
- **Nuit** (remplace les valeurs de D046/D047) : `night_light` 0,2 → 0,1 (`terra.ron` et défaut), plancher d'ambiance 0,2 → 0,15, et le relèvement de la courbe par le réglage de luminosité croît comme le **carré** du réglage (50 % → un quart du relèvement, 100 % inchangé). Herbe de nuit loin des feux (`fire-night`) −25 %, terrain au clair de lune nettement plus sombre mais lisible ; plein jour inchangé.
- **Nuit, réglage final** (clôture v0.2, remplace la ligne précédente pour `night_light`) : 0,1 rendait falaises et terrain illisibles au clair de lune (captures `cliff-night-42`, `sky-night`). `night_light` **0,4** (`terra.ron` et défaut), plancher d'ambiance 0,15 et relèvement au carré gardés : au réglage par défaut (50 %), valeur perçue ≈ 0,43 la nuit contre 1 le jour et 0,15 au fond d'une grotte (≈ 6,5 × plus sombre que le jour en linéaire). La lumière du ciel prend la nuit une teinte froide `MOON_LIGHT` (0,78 ; 0,88 ; 1,15) proportionnelle à `(1 − facteur du ciel) × ciel × (1 − chaleur)` : rien sous terre ni près d'une torche, dont la lumière chaude ressort d'autant mieux. Relief et silhouettes lisibles, pas le détail fin.
- **Brouillard sous terre** (clôture v0.2) : le brouillard prenait la couleur du ciel partout ; dans une caverne, au-delà de la distance dessinée (DS : ~64 blocs), on voyait des taches bleu-blanc. Sa couleur, celle de l'horizon et du zénith (le ciel vu au-delà du monde dessiné) suivent maintenant la **lumière du ciel aux yeux** : ouverture = (niveau / 15)², 0 → `cave_fog` du ciel (`skies/terra.ron`, `#0c0c12`, défaut identique si absent), 1 → ciel inchangé ; lueur du crépuscule, étoiles et nuages s'effacent avec elle, soleil, lune et lumière du monde intacts (`SkyFrame::under_ground`). Lissée comme la teinte de biome (`sky::CaveFog`, même constante de 1,5 s ; captures : sans lissage). Au carré pour qu'une entrée de grotte assombrisse déjà un peu. Rien ne change en surface (ouverture 1, captures identiques à l'octet) ni sous l'eau ou dans la lave (le brouillard du liquide remplace celui du ciel).

## D052 — Particules : système client à pool borné, définitions en pack, un seul appel de dessin (v0.2, jalon 9)

- **Côté client uniquement** (`client::particles`) : le serveur n'en sait rien et aucune donnée de monde n'est créée ; le client les déduit de ce qu'il reçoit déjà. Une casse est un `BlockChanged` où l'ancien bloc (pas un liquide) laisse place à de l'air, un bloc remplaçable ou un liquide (`ParticleTable::breaking`) : casse par le joueur, feu, plante emportée par l'eau. Poser un bloc, un liquide qui se retire ou un bloc identique ne donne rien. En multijoueur (v1.0), chacun verra les casses des autres sans message de plus.
- **Pack** : `particles/<nom>.ron` (`core::content::ParticleDef` : `texture` absente = un morceau 4 × 4 pixels de la texture du bloc émetteur, `color`, `lifetime`, `size`, `gravity` (négative : monte), `speed`, `drag`, `hang` (goutte qui grossit avant de tomber), `collides`, `glows`, `in_liquid`, `burst`, `chance`, `impact` (particules lancées à l'atterrissage ou en tombant dans un liquide)). Les blocs portent `particles: (breaking, drip, ambient)`. Aucun identifiant de particule n'est connu du moteur : une particule se **déclare défaut** avec `default_for: Some(Breaking)` (une par sorte ; le pack de plus haute priorité gagne, deux dans un même pack sont une erreur de pack) ; un bloc sans `breaking` prend ce défaut (aucun si aucun pack n'en déclare), `breaking: None` le retire (feu, liquides), `breaking: Some("…")` en choisit un autre. `drip` : goutte sous le bloc plein situé sous ce bloc (eau, lave, y compris en écoulement) ; `ambient` : particule dans le bloc au-dessus d'un bloc plein (bulles d'eau). Les particules sont chargées avec les packs de ressources (apparence), `remove.ron` accepte `particles`.
- **Teinte** : les éclats d'un bloc teinté prennent la couleur du biome de sa colonne (non mélangée, suffisant pour des morceaux de quelques pixels) quand la face tirée au hasard est teinte (dessus seulement pour `TopFringe`).
- **Pool borné alloué une fois** (`Pool`, `Vec::with_capacity`) : plein, il refuse les nouvelles particules au lieu de grandir ; retrait par échange avec la dernière (`swap_remove`) ; les instances GPU sont réécrites chaque image dans un `Vec` gardé d'une image à l'autre, le tampon GPU ne grandit qu'en doublant jusqu'à la capacité. Aucune allocation par image après le démarrage (tests). Taille selon le réglage : complètes 4 096, réduites 1 024 (rafales ÷ 4, échantillonnage ÷ 3), désactivées 0 (rien n'est calculé ni dessiné). Changer de réglage ne réalloue que si la taille change.
- **Physique** : point au bas du carré, gravité, frottement de l'air (`drag^dt`), arrêt axe par axe sur les blocs `solid` (sous-pas de 0,4 bloc au plus, pas de traversée), frottement au sol. Rejeté : boîte de collision par particule (inutile à cette taille), physique partagée du joueur (trop chère pour des milliers de points).
- **Émetteurs autour de la caméra** : un budget de cellules tirées au hasard par seconde (2 400 complètes, 800 réduites, 96 au plus par image, report fractionnaire d'une image à l'autre) dans ±12 blocs à l'horizontale et ±8 à la verticale ; chaque cellule coûte 2 à 4 lectures de blocs. Indépendant de la fréquence d'images.
- **Rendu** (`render::particle_pipeline`, `particle.wgsl`) : un carré face à la caméra par instance (bande de 4 sommets, vecteurs droite/haut en immédiats), un seul `draw` instancié dans la passe opaque après les modèles et avant le ciel ; texture du tableau des blocs, transparence par seuil (pas de tri), lumière de la cellule du bas de la particule (ciel × facteur du ciel et blocs, courbe partagée `light.wgsl` ; `glows` = lumière de bloc pleine) et brouillard comme les blocs. Les particules rapetissent dans le dernier quart de leur vie.
- **Captures** : `--break x,y,z` casse un bloc juste avant la capture, `--particles <secondes>` simule les particules (pas de 1/60 s) ; scène `particles` (surplomb sous un bassin d'eau et de lave, tas de blocs) ; captures `particles-break-*` et `particles-drips-*`.
- **Coût** (VM partagée, `particles/frame_2000`) : déplacer 2 000 particules et écrire leurs instances, 0,41 ms par image (~0,2 µs la particule, surtout des lectures de blocs dans la table de colonnes) ; le profil DS (réduites) en a au plus 1 024. Piste si besoin : mettre en cache la colonne de la dernière lecture.


## D053 — Audio : `rodio` pour la sortie, mixeur maison, sons synthétisés depuis des recettes du pack (v0.2, jalon 10)

- **Crate de lecture : `rodio` 0.23** (RustAudio, maintenue, MIT/Apache-2.0), sans ses fonctions par défaut : `playback` (sortie via `cpal` → ALSA sous Linux, WASAPI sous Windows) et `vorbis` (décodage Ogg Vorbis via `symphonia`, pur Rust). Préférée à `kira` : API plus petite et stable, et le jeu n'utilise de `rodio` que deux choses (ouvrir la sortie, décoder un `.ogg`) ; le mixage, la spatialisation et les volumes sont faits par le jeu, donc testables sans périphérique. Dépendance système : `libasound2` (déjà dans `install-linux-deps.sh`, la CI et `installation-ds.md`).
- **Sans périphérique** (cloud, CI, DS sans carte) : `DeviceSinkBuilder::open_default_sink` échoue → une ligne `info` « no audio device: playing without sound », aucun son n'est rendu ni mixé ; les sous-titres et tout le reste fonctionnent. ALSA écrit quelques lignes sur la sortie d'erreur à cet essai (bibliothèque C, non filtrable).
- **Mixeur** (`client::audio::mixer`, pur) : une seule source `rodio` stéréo infinie demande au mixeur des blocs de 512 trames (~12 ms) et reçoit les commandes du jeu (jouer, fonds, musique, étouffement) par un canal borné entre deux blocs ; aucun verrou dans le fil audio. `Output::send` renvoie `false` si la file est pleine : l'appelant ne retient rien et redemande (fond, fondu, morceau) à l'image suivante. Les **contrôles** (auditeur, volumes, salle de réverbération, audio spatial) ne passent pas par la file : valeurs atomiques écrasées par le jeu (« dernier gagnant »), lues avant chaque bloc et appliquées seulement si elles changent. **Rien n'est libéré dans le fil audio** : tampons, blocs de musique et flux lâchés partent dans une poubelle bornée (1 024 places) que le fil principal vide à chaque image, et les blocs de musique joués reviennent au fil `music-read` (canal de recyclage borné) pour être remplis de nouveau ; tampon du départ de réverbération préalloué. Au plus **16 sons démarrés par image**, le même son à moins de 4 blocs d'un autre de la même image étant fondu avec lui (`/fill`, grosse casse). Gains par voix recalculés à chaque bloc et rampés (pas de clic quand l'auditeur tourne) ; lecture à vitesse variable par interpolation linéaire (hauteur, conversion 44,1 kHz → fréquence du périphérique). **32 voix** au plus : une nouvelle remplace la plus faible si elle est plus forte, sinon elle est ignorée.
- **Spatialisation** : gain en 1/distance (plein jusqu'à 1 bloc), fondu à zéro sur le dernier quart de la portée (`range` de la recette, 16 blocs par défaut) ; panoramique à puissance constante selon le côté (oreilles tournées par le lacet de la caméra, pas par le tangage), recentré à moins d'un bloc ; ×0,8 derrière (repère avant/arrière). Réverbération et occlusion : sous-tâche suivante.
- **Synthèse dans `core::audio`** (et non une crate dédiée) : les recettes sont du contenu de pack chargé avec le reste (`Content::sounds`), pur et déterministe, sans dépendance nouvelle ; `wikigen`/`balance` pourront les lire. Quatre couches (bruit coloré filtré avec enveloppe et rafales, grains, modes résonants, bulles), filtres biquad RBJ, générateur SplitMix64. Tampons mono 44,1 kHz normalisés à la crête `volume` (≤ 1), fin adoucie (5 ms), silence final retiré. Recettes **bornées au chargement** (durée ≤ 10 s, 16 variantes, 512 grains, 16 couches, fréquences 20 Hz–0,45 × 44,1 kHz…) avec une erreur de pack par valeur corrigée.
- **Variations** : chaque variante a sa graine (hachage FNV de l'identifiant ⊕ rang) ; une lecture tire une variante (jamais la précédente) et une vitesse dans `pitch`. Variantes rendues sur un fil `sound-bank` (synthèse et décodage `.ogg` hors du fil principal) puis gardées. *v0.2.1, jalon 6* : avec une carte son, **toutes les variantes de tous les sons sont demandées au chargement** (`SoundBank::prepare_all`), des plus courtes aux plus longues (pas et casses prêts en quelques millisecondes, fonds en dernier) ; le démarrage n'attend pas. Avant, une variante n'était fabriquée qu'à sa première demande et ce son-là n'était pas joué : les casses manquaient les premières minutes. Un son ponctuel demandé avant que son tampon soit prêt passe **une fois** dans une **file prioritaire** du fil (avant les tampons d'avance ; fait deux fois au pire, le premier gardé), attend (au plus 16, avec la variante tirée) et **démarre dès qu'il est prêt s'il a attendu moins de 100 ms** (`MAX_LATE`), sinon il est abandonné (il ne collerait plus à ce qu'on voit) ; un fond n'est jamais pressé (long à fabriquer, il retarderait les sons ponctuels). Si le fil ne peut pas être créé, l'échec est retenu et rien n'est fabriqué d'avance (jamais tout le pack sur le fil principal), seulement chaque variante à sa demande ; le sous-titre, lui, s'affiche tout de suite. Mesuré : tout le pack `strata` en ~0,3 s sur un cœur (release, cloud ; ~1,3 s en debug), **20,4 Mo** en f32 (dont ~16 Mo de fonds et de rafales de vent, qui de toute façon étaient fabriqués à la première ambiance) ; journal `info` « every sound made » avec durée et Mo. Compromis DS : 20 Mo sur 2 Go et quelques dixièmes de seconde d'un cœur en tâche de fond, acceptés plutôt qu'un son perdu ; sans carte son, rien n'est fabriqué (fabrication à la demande comme avant, pour les tests et captures).
- **Matériaux** (`sound_sets/*.ron`) référencés par le champ `sound` des blocs (existant depuis la v0.1) ; matériau inconnu = erreur de pack. Feuilles séparées de l'herbe (`strata:leaves`), eau, lave et feu ont le leur.
- **Déclenchement côté client** depuis ce qu'il reçoit déjà : changements de blocs (casse si le nouveau bloc cède la place — air, plante, liquide — et l'ancien n'est pas un liquide ; pose dans le cas inverse ; l'eau qui coule est muette), corps prédit du joueur (un pas tous les 1,6 bloc au sol selon le bloc sous les pieds, une brassée tous les 2,2 blocs dans un liquide, plouf en y entrant à plus de 2 blocs/s ; rien en vol ni en bateau, téléportation ignorée), blocs bruyants tirés au sort autour de l'auditeur (300 par seconde, ±12 blocs à l'horizontale, ±8 en hauteur, 4 sons au plus par seconde). *v0.2.1, jalon 6* : seul le **dessus** d'une masse sonne (un bloc sous un bloc au même son ambiant est muet) et le son part de 0,6 bloc au-dessus du centre, dans la case du dessus : la lave ne s'étouffe plus elle-même (avant, une bulle tirée au fond d'un lac était étouffée par la lave au-dessus, d'où une lave inaudible). Lave : `ambient_chance` 0,04 → 0,3, volume 0,45 → 0,7, portée 16 → 24 blocs (couvre tout le cube tiré) ; au bord d'un lac de 12 × 12, environ une bulle par seconde (testé : 15 à 120 en 30 s, toutes à portée, sous-titrées). Le vent est prêt (recette `wind`, catégorie ambiance) pour les ambiances de la sous-tâche suivante.
- **Volumes** (`settings.sound`, onglet **Son**) : général × catégorie, courbe quadratique ; appliqués à chaud ; hors des préréglages. *v0.2.1, jalon 6* : le curseur de la catégorie ambiance s'appelle **« Ambiances »** (fr/en/lol, clé `option-ambient-volume` inchangée) : c'est le curseur dédié aux ambiances de fond demandé par la version. Il existait déjà sous le nom « Ambiance » mais son rôle n'était pas clair ; plutôt qu'un quatrième curseur redondant, son nom et son aide disent maintenant ce qu'il couvre (fonds et sons ponctuels des ambiances de biomes et de grottes : vent, rafales, feuillage, vagues, insectes, gouttes) et ce qu'il ne couvre pas (sons des blocs : lave, feu, eau, sous « Blocs »). Testé : chaque son d'une ambiance est de catégorie ambiance, la lave de catégorie blocs.
- **Sous-titres** : clé de traduction dans la recette, ligne rafraîchie si le même son revient, 3 s après le dernier, 6 lignes au plus, direction ← → ↑ ↓ (glyphes ajoutés à la police pixel) par un message Fluent par direction ; widget `Log` du HUD (`subtitles`, déplaçable dans l'éditeur). Les pas et brassées du joueur ne sont pas sous-titrés.
- **Remplacement `.ogg`** : `sounds/<nom>.ogg` du pack le plus haut remplace la recette (sauf si un pack plus haut redonne une recette) ; décodé à la première demande (fil `sound-bank`), mélangé en mono, converti à 44,1 kHz, 60 s au plus ; illisible → avertissement et recette.
- **Outil** : `strata --render-sounds <dossier>` écrit toutes les variantes en WAV (guide : `docs/guide-sons.md`).

## D054 — Ambiances, réverbération du lieu, étouffement derrière les murs, réglage « Audio spatial » (v0.2, jalon 10)

- **Ambiances en pack** (`ambiences/<nom>.ron`, chargées dans `core::audio` avec les sons) : biomes nommés par identifiant (rapprochés côté client des `BiomeInfo` envoyés par le serveur, le client n'ayant pas le registre des biomes) ou `underground: true` ; **fonds en boucle** (`beds`) et **sons ponctuels** (`events`, sous-titrés, placés au hasard autour de l'auditeur, donc spatialisés et étouffés). 8 ambiances dans `strata` (plaines, forêt, jungle, marais, montagnes, mer, désert, sous terre), 6 fonds et 3 sons ponctuels nouveaux (`drip`, `frog`, `sand_gust` ; `wind` sert de rafale). *v0.2.1, jalon 6* : vent nettement plus doux et plus rare (il lassait) : recette du fond `ambient_wind` 0,5 → 0,3, rafale `wind` 0,4 → 0,22 ; fonds plaines 0,5 → 0,35, montagnes 0,7 → 0,45, forêt 0,25 → 0,18, gain d'altitude max 1,4/1,6 → 1,2/1,3 ; rafales toutes les 60 à 150 s en plaine (avant 25 à 60), 35 à 90 s en montagne (avant 12 à 30). Le fond le plus fort passe de 0,56 à 0,18 de crête (−10 dB). Testé (fond ≤ 0,2, rafale ≤ 0,25, une rafale toutes les 30 s au plus souvent). Pas d'oiseaux : un cri synthétisé risque de ne pas être convaincant (repli CC0 à proposer si besoin).
- **Boucles** : `looped: true` dans une recette ; la dernière seconde (au plus un quart) est fondue à puissance constante dans le début, sans coupure de fin ni silence retiré ; une seule variante. Recettes de fond de 8 à 10 s (~3 Mo en f32 pour les 6), rendues sur le fil `sound-bank` avec les autres sons au chargement (D053, v0.2.1) ; le fond est redemandé à chaque image tant qu'il n'est pas prêt.
- **Choix** : 25 échantillons de biome (pas de 8 blocs, ±16) → part de chaque ambiance (la mer s'entend de la plage, transitions spatiales douces) ; facteur souterrain = (peu de ciel à la tête : 12 → 6) × (sol plein au-dessus : 2 → 8 blocs) ; mis à jour 4 fois par seconde. Gains des fonds = volume × part × moment (lumière du jour) × altitude ; **fondu** côté jeu à 1/3 par seconde au plus, et rampe par bloc dans le mixeur (aucun saut). Le jeu ne démarre pas plus de 12 fonds (`MAX_BEDS`, un fond de plus attend qu'un autre soit lâché) ; le mixeur a 24 places (les fonds lâchés finissent leur bloc), centrés, en boucle, catégorie de leur recette (ambiance).
- **Densité acoustique** : champ `density` (0 à 1) du matériau (`sound_sets/*.ron`) ; sans lui, déduite du rendu (opaque plein 1 ; opaque non plein et translucide 0,6 ; liquide 0,4 ; découpé 0,2 ; croix et air 0).
- **Espace** : 26 rayons (faces, arêtes, coins) de 48 blocs au plus, 260 par seconde quelle que soit la fréquence d'images (jeu complet ~10 fois par seconde, report fractionnaire) ; plein air si ciel 15 à la tête ou ≥ 40 % des rayons montants/horizontaux s'échappent sous un ciel ≥ 8 ; sinon portée moyenne ≥ 9 → grande caverne, sinon petite grotte (sous terre) ou intérieur. Envoyé au mixeur seulement quand il change.
- **Réverbération maison façon Freeverb** (Jezar, domaine public), sans dépendance : 8 peignes amortis en parallèle + 4 passe-tout en série par oreille (décalage stéréo 23 échantillons), délais mis à l'échelle de la fréquence du périphérique ; rétroaction ≤ 0,92 et amortissement → queue toujours décroissante (testé : 6 s après une impulsion, −60 dB ; bruit plein pot sans emballement). Réglages par lieu **dans le pack** (`spaces/outdoors|interior|small_cave|large_cavern.ron` : rétroaction ≤ 0,97, amortissement, mouillé ; bornés au chargement ; un lieu absent ne résonne pas) — `strata` : plein air sec ; intérieur 0,76/0,18 ; petite grotte 0,84/0,30 ; grande caverne 0,92/0,42 en rétroaction/mouillé — envoyés au mixeur comme salle (`Command::Room`) et glissés de 15 % par bloc ; couper l'audio spatial efface la queue. Seules les voix positionnées y sont envoyées (pas les fonds). Non calculée quand le mouillé est nul (plein air) : lignes vidées avant de resonner.
- **Étouffement** : segment son → oreille échantillonné tous les demi-blocs (64 points, 32 blocs au plus), cellules distinctes, sans celles du son et de l'oreille ; étouffement = 1 − e^(−0,8 × densités cumulées). Mixeur : passe-bas à un pôle de 20 kHz à 350 Hz (géométrique) et −75 % de volume au maximum, rampés par bloc ; contourné exactement à 0. Calculé au départ du son, puis 10 fois par seconde pour les sons en cours (identifiant de voix donné par le jeu, `Command::Muffle`).
- **Réglage « Audio spatial »** (`settings.sound.spatial` : `advanced` / `simple`, onglet Son, fr/en/lol). Le seul réglage de son touché par les **préréglages** : stéréo simple pour **DS** et **très bas**, avancé pour les autres ; le changer à la main fait passer en « personnalisé » comme un réglage graphique. En stéréo simple, ni rayons ni étouffement côté jeu, ni réverbération ni filtre côté mixeur (sortie identique à un mixeur sans lieu, testé).
- **Coût** (banc `audio`, 32 voix dont la moitié étouffées + 4 fonds, bloc de 512 trames ≈ 11,6 ms, cloud) : **155 µs avancé, 87 µs stéréo simple**, soit ~1,3 % et ~0,75 % d'un cœur.

## D055 — Musique procédurale : thèmes en pack, rendu par blocs en arrière-plan, cache WAV, rare et calme (v0.2, jalon 10)

- **Thèmes en pack** (`music/<nom>.ron`, chargés dans `core::audio` avec les sons, `Sounds::themes`) : dimensions où on l'entend, écran titre, tonique MIDI, mode (7 modes, 2 pentatoniques ou `Custom`), tempo, nombre de morceaux, durée, densité, silences, degrés des accords, motifs (degrés + durées en temps), piano, nappe, réverbération, volume ; valeurs **bornées au chargement** (durée ≤ 240 s, 16 morceaux, 16 motifs de 16 notes…) avec une erreur de pack par valeur corrigée. Le thème est rattaché aux dimensions par le thème lui-même (pas de champ dans `dimensions/*.ron`) : aucun changement du protocole, le client connaît déjà sa dimension. Thème de Terra : ré lydien, 66 bpm, 5 morceaux de 75 à 170 s.
- **Composition pure et déterministe** (`compose(def, graine, Mood)`) : phrases de 1 à 3 motifs variés (rétrograde, renversement, augmentation, décalage d'un degré, 12 % de notes respirées) sur un accord tiré parmi `chords`, note grave et accord de nappe au hasard ; après chaque phrase, fin de la résonance + 2,5 s de queue + silence tiré (× 1,5 − densité). Rien ne sonne après la fin ; graine = FNV de l'identifiant ⊕ numéro du morceau. Mesuré sur les 5 morceaux de Terra : **47 à 68 % de silence** (fenêtres de 100 ms sous −46 dB).
- **Synthèse sans `sin`** : chaque partiel est un phaseur tournant en `f64` (deux multiplications-additions par échantillon, décroissance incluse dans la rotation). Piano : 8 harmoniques étirées (inharmonicité 0,0004), décroissance d'autant plus rapide que l'harmonique est haute, notes graves plus longues, deuxième corde désaccordée pour les deux premières, bruit de marteau filtré 30 ms, étouffoir 0,6 s. Nappe : 3 harmoniques × 2 désaccords, passe-bas, tremolo lent. Réverbération Schroeder mono (4 peignes amortis, 2 passe-tout) propre au rendu, limiteur doux (linéaire jusqu'à 0,7, jamais 1), fondu final 1,5 s.
- **Rendu par blocs** (`PieceRenderer::fill`, 4 096 échantillons) écrit directement en WAV 16 bits mono 44,1 kHz : jamais le morceau entier en mémoire (quelques centaines de Ko). Le rendu par blocs et le rendu complet sont identiques (testé).
- **Cache** : `<données>/cache/music/<ns>-<thème>-<humeur>-<n>-a<ALGORITHM>-<empreinte>.wav`, l'empreinte étant un FNV de chaque champ du thème, un par un (`fingerprint.rs`, pas l'affichage `Debug`) : changer l'algorithme (`ALGORITHM`) ou une valeur du thème donne un autre fichier ; les fichiers des thèmes connus qui ne correspondent plus à rien (et les `.part` de plus de 15 min, un autre jeu pouvant écrire les récents) sont effacés au démarrage du fil de rendu et à chaque rechargement des packs. Écriture dans un `.part` propre au processus et au rendu (`<nom>.<pid>-<n>.part`), `fsync` puis renommage. **WAV non compressé** plutôt qu'Ogg/zstd : aucune dépendance d'encodage, lecture en flux triviale, ~88 Ko/s (8 à 15 Mo par morceau, ~50 Mo pour Terra) : c'est du disque, pas de la RAM.
- **Mesures** (cloud, release) : rendu d'un morceau de 90 à 167 s en **0,14 à 0,32 s** ; outil `--render-music` (morceau entier en mémoire + image) à 74 Mo de RSS au plus. En jeu : un seul fil `music-render` pour toute la session, démarré à la première demande et gardé au rechargement des packs (génération incrémentée : les demandes et résultats d'avant sont ignorés), un morceau à la fois (priorité normale : pas d'API standard pour la baisser), pendant le silence qui précède (jamais au chargement ni sur le fil principal) ; lecture par un fil `music-read` qui envoie des blocs de 0,5 s au mixeur (4 d'avance, canal borné) ; le mixeur ne bloque jamais (bloc en retard = silence).
- **Planification** (`MusicSchedule`, pur) : écran titre 2 à 5 s puis un morceau ; dans un monde, première attente = 10 % de l'attente normale, puis **fréquence de la musique** (`settings.sound.music_frequency` : rare 10–20 min, normale 5–10, souvent 2–5 ; hors préréglages). Le compte à rebours s'arrête en pause (le morceau en cours continue, comme Minecraft) ; un changement de titre ↔ monde fait un fondu de sortie et recommence l'attente ; un changement de dimension laisse finir le morceau. Un `Start` refusé (file pleine) est redemandé à l'image suivante ; un flux lâché n'importe où (y compris une commande perdue) lève son drapeau de fin (`Drop` de `MusicFeed`) et relance l'attente. Fondu d'entrée/sortie 3 s dans le mixeur (catégorie musique, centré, sans réverbération du lieu).
- **Désactivation** : volume de la musique (ou général) à 0, ou pas de périphérique : ni rendu, ni lecture, ni fichier (testé). Pas de valeur « jamais » dans la fréquence : le volume suffit et reste un seul geste.
- **Musique adaptative préparée** : `Mood` (seulement `Calm`) fait partie de la composition et du nom de fichier ; la v0.4 ajoutera une intensité de combat sous forme de couches rendues sur la même partition (fichiers parallèles mixés en phase), sans changer le cache ni le mixeur au-delà d'un flux de plus.
- **Remplacement par `.ogg`** : `music/<thème>/*.ogg` (ou `music/<ns>/<thème>/`) dans un pack ; le dossier du pack le plus haut remplace les morceaux composés du thème (un fichier tiré au hasard, jamais deux fois de suite) ; décodé en flux par `rodio`, mélangé en mono, converti à 44,1 kHz par blocs avec position et dernier échantillon reportés d'un bloc à l'autre (identique à la conversion d'un seul tenant, testé). Un dossier sans thème `.ron` est une erreur de pack.
- **Outil** : `strata --render-music <dossier>` écrit chaque morceau en WAV et une image (forme d'onde, fond rouge sombre sur les silences ; spectrogramme par demi-ton par Goertzel) pour vérifier silences et notes sans écouter.
- *v0.2.1, jalon 6* : un chemin de cache **vide** (jeu sans carte son, tests) coupe la musique : aucun fil de rendu, rien n'est jamais écrit dans le dossier courant (des tests en avaient laissé dans `crates/client/`).

## D056 — Types de monde en pack, réglages de génération appliqués par-dessus le pack, codes `S1-` (v0.2, jalon 11)

- **Réglages** (`core::generation::WorldgenSettings`, sérialisable, partagé par `NewWorld` et `world.ron` avec `#[serde(default)]` : un ancien monde est « normal », sans réglage) : type de monde (identifiant), taille des biomes, densité des grottes, fréquence des minerais (filons et gisements) et densité des structures (lue à partir de la v0.6) **en pourcentages entiers** (aller-retour exact, égalité stricte), niveau de la mer optionnel (aucun = celui de la dimension), biome et couches optionnels (aucun = ceux du type). Tout est borné par `bounded()` : tailles 25–400 %, densités 0–400 %, mer 48–240, 64 couches au plus avec 64 blocs libres au-dessus.
- **Types dans le pack** (`world_types/*.ron` : `order`, `relief`, `biome`, `flat`) ; le code n'a que des mécanismes génériques : multiplicateurs des courbes `peaks`/`hills` et de l'amplitude des surplombs, hauteur maximale, taille des continents, **remappage de la continentalité** (courbe appliquée au bruit, que voient le relief **et** le choix des biomes : l'archipel garde des côtes, plages et plaines sur ses îles au lieu de montagnes), biome forcé, couches plates. `strata` : normal, plat (socle, 2 pierre, 2 terre, herbe ; plaines ; sans grottes ni arbres), amplifié (pics × 2,1, collines × 1,8, surplombs × 1,5, hauteur ≤ 478), biome unique (plaines par défaut), archipel (continents × 0,45 et continentalité abaissée : surtout de l’océan, testé entre 60 et 95 % sur trois graines).
- **Application** : `WorldgenContent::with_settings` clone le contenu et le modifie avant `Generator::new` ; `Generator::with_settings` prend un raccourci pour les réglages par défaut (le monde du pack, à l'octet près, testé aussi sans le raccourci). Nouveaux champs génériques de `relief` dans le pack : `continentalness`, `continent_scale`, `max_height` (borné pour que le plus haut surplomb reste ≤ 511). Les grottes sont résolues de nouveau depuis leur définition (densité du pack × réglage ; densité nulle = pas de grottes du tout, plus rapide). Monde plat : mer à 0 (tout est terre ferme), échantillon constant, biome forcé, arbres et plantes seulement si `features`.
- **Point de départ toujours valide** : biome accueillant près de l'eau, sinon sans eau, sinon **n'importe quelle terre ferme** (biome unique hostile, îles), monde plat : premier emplacement libre sur la couche du dessus.
- **Codes** : `S<version>-` + base32 de Crockford (sans lettres ambiguës ; casse, espaces et tirets ignorés ; O→0, I/L→1) de `postcard` d'une structure `CodeV1` figée (identifiants du pack `strata` sans espace de noms) + somme de contrôle FNV de 16 bits. Code par défaut : 29 caractères. Code abîmé = `CodeError::Malformed`, version plus récente = `CodeError::FutureVersion`, avec messages Fluent (`world-code-*`) ; types, biomes et blocs inconnus = `SettingsError` (`world-settings-*`). Jamais de panique. `postcard` ajouté à `core` (déjà utilisé par le serveur).
- **Outils** : `strata --seed <n> --world-code <code> --map|--screenshot` ; cartes témoins dans `docs/maquettes/types-de-monde/`.

## D057 — Éditeur de génération : deux pages d'un menu, carte en fond annulable, presse-papiers `arboard` (v0.2, jalon 11)

- **Écran** : « Nouveau monde » et l'éditeur sont deux **pages** du même menu (`CreateForm.page`), pour partager le formulaire sans communication entre menus ; Échap/B sur l'éditeur revient à la page principale (nouvelle méthode `ScreenModel::back`). Écran `world_generation.ron` en 316 × 218 (tient dans 320 × 220) avec onglets ; nouveaux nœuds d'interface `Group` (enfants dessinés si `ScreenModel::shown`) et `Image` (place dans l'atlas donnée par `ScreenModel::image`). Type au curseur (gauche/droite, clic à la position) sur les deux pages ; bloc des couches choisi par un curseur sur la liste des blocs posables (+ blocs des couches des types, ex. socle), plus robuste en largeur qu'une seconde liste. Les champs de texte longs affichent leur fin.
- **Modèle pur** (`GenerationEditor`) : bornes de `core`, crans de 25 % et 4 blocs, épaisseur 1–64, au moins une couche, `FlatSettings::bounded` après chaque changement ; une valeur égale à celle du type (mer, biome, couches) est rangée « par défaut ». Un code est vérifié contre les types, biomes et blocs connus avant d'être appliqué (sinon rien ne change, message traduit).
- **Carte** : le client ne dépend pas de `worldgen` ; le lanceur fournit `GenerationCatalog` et une `MapSource` (`app/src/maps.rs`, centre (0, 0), fils = « fils de génération du monde »). Fil de fond unique par formulaire (`Preview`) : demandes numérotées, seule la plus récente des demandes en attente est prise, annulation vérifiée à chaque ligne, réponses dépassées ignorées. `map::render_with` répartit les lignes entre fils (`std::thread::scope`), identique à la carte séquentielle (testé). Image copiée dans une place réservée de l'atlas (96 × 96 au-dessus des captures de mondes), recopiée après reconstruction de l'atlas. Réglage graphique **Aperçu de la carte** : détaillé 96² à 20 blocs/pixel, grossier 48² à 40 blocs/pixel (bas, très bas, DS), désactivé.
- **Graine vide** : une graine aléatoire est tirée à l'ouverture du formulaire et utilisée pour la carte **et** la création, pour que le monde créé soit celui montré.
- **Presse-papiers** : `arboard` 3.7 sans fonctionnalités par défaut (pas d'images ; sous Linux seulement `x11rb`, déjà présent par `winit`), maintenu par 1Password ; `winit` n'offre pas de presse-papiers. Ouvert au premier usage et gardé (sous X11, le texte copié vit avec lui). Sous Wayland pur, il passe par XWayland (la fonctionnalité `wayland-data-control` reste possible plus tard). Sans presse-papiers, le code reste lisible et se tape (clavier à l'écran à la manette).
- **Relecture** : les réglages d'un `NewWorld` (entrée non fiable) sont vérifiés **avant** de créer le dossier, et ceux d'un monde à l'ouverture : un type, biome ou bloc disparu des packs donne `LaunchError::Settings` avec le message `world-settings-*` (avis à retour à la ligne), plus « indisponible ». Les réglages enregistrés perdent biome et couches que leur type n'utilise pas (`WorldgenContent::used_settings`, aussi appliqué aux codes). Une seule structure d'erreur côté client (`GenerationError` : message Fluent + `id`). Épaisseur d'une couche bornée à 1–64 dans `core` (`LAYER_THICKNESS`, partagée par l'éditeur) ; codes de plus de 4 096 caractères refusés avant décodage (`MAX_CODE_LENGTH`, 64 longues couches restent en dessous). Carte : annulée en quittant l'éditeur et à la destruction du `Preview` ; une panique du générateur devient une erreur affichée (`ui-gen-preview-failed`) au lieu d'un « calcul » sans fin ; un fil impossible à démarrer n'est pas réessayé. Copier/Coller affichent « copié » ou « presse-papiers indisponible ». Libellés : champ `wrap` (largeur) pour le retour à la ligne, le code s'affiche sur quatre lignes (Copier donne tout).
- **Grottes** : une densité 0 **du pack** garde l'ancien comportement (aquifères et lave, pas de cavités) ; seul le curseur à 0 % retire les grottes entièrement. **Test « golden »** (`worldgen/tests/golden.rs`) : empreinte FNV de trois colonnes et du point de départ de la graine 42 avec les réglages par défaut, identique à celle d'avant les types de monde (vérifiée sur d5f5865).

## D058 — Biomes plus grands, bandes de chaleur en pack, chaînes plus larges (v0.2.1, jalon 2)

- **Constat** (carte de la graine 42, v0.2.0) : petites îles portant presque tous les biomes en taches ; badlands contre neige, jungle contre toundra. Le plus proche voisin de D041 pèse la continentalité (× 3) et l'érosion autant que la température : deux points proches dans le monde pouvaient sauter d'un bout à l'autre de l'axe des températures.
- **Taille** : les tailles des cartes de climat passent dans le pack (`climate_sizes` du `terrain`, défauts = anciennes valeurs codées 900/800/1 100/700) ; Terra : température 2 200, humidité 2 000, continentalité 2 400, érosion 1 400 blocs (× 2 à 2,5). `biome_scale` (1) reste le multiplicateur du curseur « Taille des biomes » (D056), appliqué par-dessus. Archipel : `continent_scale` 0,45 → 0,3 pour garder des îles de toutes tailles avec les continents plus grands (test 60-95 % de mer vert).
- **Règle de voisinage** : `heat_bands` (températures seuils, Terra `[-0.38, -0.13, 0.13, 0.38]`, 5 bandes réparties ~18/20/24/20/18 % d'après les quantiles mesurés) et champ de biome `heat: (première, dernière bande)` (absent = partout : océans, plage, rivière, champignons). Une colonne ne choisit que parmi les biomes autorisés dans la bande de `température + jitter`, puis le plus proche voisin comme avant ; repli : autorisés sans condition de hauteur, puis tous. `Biome::may_touch` : contact permis si les plages de bandes sont à au plus 1 d'écart. **Garantie** : la température varie de quelques millièmes par bloc (bruit à 2 200 blocs, jitter ±0,025 à 6 blocs), bien moins que la largeur d'une bande (≥ 0,25) : deux colonnes voisines sont dans la même bande ou deux bandes consécutives, donc deux biomes écartés de 2 bandes ou plus ne se touchent jamais. Le code ne nomme aucun biome.
- **Répartition** : toundra (0), taïga (0-1), pics enneigés (0-2), montagnes (0-2), forêt de bouleaux (1-2), plaines et forêt (1-3), prairie fleurie (2), marais (2-3), savane et jungle (3), montagnes chaudes (3-4), désert et badlands (4). Désert/badlands ne touchent ni toundra, ni taïga, ni pics ; jungle ne touche ni toundra ni taïga. Les **montagnes chaudes** sont « chaudes » (bande 3-4), pas « brûlantes » : elles peuvent border des pics de la bande 2 le long d'une chaîne qui traverse deux bandes voisines (comme une vraie chaîne, versant froid enneigé) ; elles montent désormais jusqu'au sommet (plus de `max_height: 230`, sinon une savane prenait les cimes des bandes chaudes).
- **Alternatives écartées** : liste de paires de biomes incompatibles (ne dit pas quoi mettre à la place, et la frontière restait possible au pixel près) ; poids de température plus fort dans la distance (réduit sans garantir) ; nouveaux biomes de transition (hors périmètre, v0.5).
- **Pentes** (12 fenêtres de 96² blocs de montagne par graine, 42/7/99) : 80 % des pas ≤ 1 bloc ; sur les pentes ordinaires (≤ 1 bloc par bloc en moyenne sur 8), 4 % de marches de 2+ (0,7 % sans surplombs) ; les marches de 2+ sont sur les flancs > 45°. Pas de mur d'escalier généralisé : relief gardé, seule `weirdness_scale` passe de 650 à 1 000 (chaînes plus larges avec les grands biomes ; + 5 points de terrain atteignable en sautant). Baisser les surplombs à mi-érosion a été essayé : gain nul, écarté.
- **Corrections révélées par le nouveau monde** : une bûche remplace les feuilles de **tout** arbre (un bouleau s'arrêtait dans la couronne d'un chêne : tronc sans feuilles), test des bordures élargi aux feuilles de tout arbre ; signes des gisements posés **après** les arbres (un tronc poussait sur la pierre ferreuse).
- **Tests** : `biome_borders.rs` (aucun contact interdit sur 1 536² points tous les 4 blocs, graines 42, 7, 99, présence de biomes des deux bandes extrêmes, ordre de calcul indifférent ; la règle du pack sépare désert/badlands de la neige ; bandes ordonnées). Empreinte « golden » mise à jour (changement voulu du monde).
- **Après relecture** : erreur de pack si une bande n'a aucun biome terrestre (hors rivière, `heat` déclaré) ou si un biome nomme une bande inexistante ; le repli sans conditions de hauteur garde la condition de lit de rivière ; feuilles de tous les arbres calculées au chargement ; test supplémentaire avec `biome_scale` 0,25 (graine 42, pas de 2 blocs) ; largeur minimale des bandes rappelée dans `terra.ron`.
- **Coût** (bancs, colonnes de référence déplacées par le nouveau monde) : plaine 1,81 ms, montagne 2,19 ms, caverne 1,91 ms, gisement 1,44 ms ; carte des biomes d'une colonne 0,19 ms (0,18 avant : filtre de bande négligeable).

## D059 — Clics de bloc numérotés, mis en file sur le serveur et prédits par le client (v0.2.1, jalon 4)

- **Constat confirmé** : le serveur ne faisait qu'une action toutes les 2 ticks (`ACTION_TICKS`) et **jetait en silence** un clic arrivé plus tôt (deux clics rapprochés ne posaient qu'un bloc) ; le client n'affichait le bloc qu'à la réponse.
- **Protocole** (version 8) : `BreakBlock`, `PlaceBlock` et `UseItem` deviennent `ClientMessage::Action { id: ActionId, action: WorldAction }` (`Break`, `Place`, `Use`, et `Interact`/`Attack` qui remplacent `InteractEntity`/`AttackEntity` : les clics sur bateau partagent la file), numérotés à partir de 1 par client. Le serveur répond toujours `ServerMessage::ActionDone(id)`, **dans l'ordre des numéros**, après les `BlockChanged` du clic ; un clic **refusé** (rien n'a changé) renvoie d'abord l'état réel de la case visée et de sa voisine du côté de la face, **seulement si leur colonne est dans le disque de vue du joueur** (`in_view_disc`, pas de fuite d'information en multijoueur). `Welcome` porte le mode de jeu, `ServerMessage::Mode` ses changements (`/gamemode`).
- **Serveur** (`game/actions.rs`) : la limite de 10 actions par seconde reste ; un clic trop tôt (ou derrière d'autres en attente) va dans une file par joueur (`PlayerControl.actions`), d'entrées `Queued::Run` (au plus `MAX_PENDING_ACTIONS` = 8, constante de `protocol`) puis `Queued::Refuse` (jusqu'à 16 entrées en tout) : les refus attendent leur tour pour garder l'ordre des réponses mais ne consomment pas la limite ; à chaque tick, la tête de file répond tant que c'est un refus ou que la limite permet un `Run`. Au-delà de 16 entrées (client qui ignore la constante), réponse immédiate hors ordre. Toutes les validations (portée, case libre, support, dureté, objet tenu) sont faites au moment de l'exécution. La boîte de messages du jeu (`take_messages`, ex-`take_entity_messages`) porte aussi les réponses, envoyées après les changements de blocs.
- **Client** (`prediction.rs`, `WorldView::predict/receive_block/acknowledge`) : casser et poser sont prédits avec les règles du serveur (dureté hors créatif, case visée, plante remplaçable, variante orientée, support via `UpdateRules`, pas dans le corps du joueur ; portée laissée au serveur) ; seau, briquet et bateau ne le sont pas. Le bloc prédit est affiché tout de suite (remaillage, lumière provisoire D046) avec son et particules (D052, D053). Le client ne prédit pas plus de `MAX_PENDING_ACTIONS` clics sans réponse (au-delà, le serveur les refuserait) : ces clics attendent la réponse du serveur, affichée normalement. Une case prédite garde son bloc jusqu'à la réponse (égalité de numéro, l'ordre étant garanti) du **dernier** clic qui l'a prédite ; les `BlockChanged` qui la touchent entre-temps sont seulement retenus (dernier état connu du serveur). À la réponse, la case prend cet état, **sans effet** (pas de double son à la confirmation, rien au refus) ; ainsi une prédiction écrasée par une mise à jour plus récente ne revient pas. Un `BlockChanged` qui ne change rien (état réel après un refus) ne joue rien. Le mode créatif vient du serveur, plus de `can_fly`. Une colonne reçue ou oubliée efface ses prédictions. Pas de réglage : coût négligeable (une table par clic en vol).
- **Alternatives écartées** : réduire `ACTION_TICKS` à 1 (déplace le problème au double-clic dans le même tick) ; prédiction sans accusé, corrigée par le seul `BlockChanged` (un refus ne se verrait jamais, et une réponse en retard ferait clignoter le bloc) ; un accusé par case plutôt que par clic (plusieurs clics sur la même case se mêlaient).
- **Tests** : serveur (`game/actions/tests.rs`) : deux clics rapprochés posent deux blocs, refus = état réel puis réponse, clic en file encore validé, file pleine = réponse immédiate et ordre gardé ; client (`prediction/tests.rs`) : prédiction affichée puis confirmée sans double son, refus défait sans effet, casse prédite avec une seule gerbe et un seul son, changement serveur plus récent gagnant, changements non prédits affichés à part, règles de prédiction de casse et de pose.

## D060 — Torches au mur, lanternes au plafond : placement `Attached` (v0.2.1, jalon 5)

- **Pack** : `placement: Attached(floor: true, wall: false, ceiling: false, ceiling_texture: None)` (variante de structure de `Placement`, défauts entre parenthèses). Au chargement (`content/attached.rs`), une variante par côté permis : la première dans l'ordre sol, nord, sud, est, ouest, plafond garde l'identifiant et le seul objet ; les autres s'appellent `<nom>__north|south|east|west|ceiling` (côté du **support**), sans objet, nommées comme la famille (`Block::family`). `Block.attachment: Option<Attachment { support, variants }>`. `rooted`/`hanging` sont ignorés pour ces variantes ; `rooted` et `hanging` ensemble sont refusés.
- **Soutien unifié** : `Block::support()` rend le côté qui doit rester solide (`Support { side, chains }` : sol pour `rooted`, haut avec chaîne pour les lianes, côté d'attache sinon). `UpdateRules::is_supported(bloc, voisin)` prend une fonction des six voisins ; `UpdateRules::placed_variant(bloc, face cliquée, voisin)` choisit la variante (axe des bûches, côté d'attache) **et** vérifie le soutien, pour le serveur comme pour la prédiction (D059) : plus de `BlockRules::placed_against`. Si le côté visé n'existe pas ou ne tient pas (torche visant un plafond, plante remplacée), essai dans l'ordre sol, murs, plafond, façon Minecraft ; aucun : pose refusée. Un côté essayé dont le bloc n'est pas chargé arrête la recherche (`None`, comme les autres règles de soutien) : pas de variante devinée. `ceiling_texture` sans `ceiling: true` est une erreur de pack. `HitBox` et `Support` vivent dans `content/hit_box.rs`. Les variantes accrochées sont « ouvertes » à l'eau, comme les plantes.
- **Rendu** : pas de forme de bloc « modèle » (boîtes décrites dans le pack) : trop large pour ce jalon et inutile tant que seules la torche et la lanterne en ont besoin ; à reprendre pour les modèles de la v0.3+ si besoin. La torche murale reste une croix, soulevée de 3/16 et **cisaillée** vers son mur (pied 7/16, haut 2/16), ce qui la fait pencher d'environ 17°. Le sommet de 12 octets ne change pas : les 7 bits libres du mot de teinte portent le mur (indice de `Face`, 3 bits) et le décalage (seizièmes, 4 bits) ; la surélévation passe par l'abaissement des liquides (`drop`, position un bloc plus haut ; y peut valoir 17). La lanterne suspendue est une croix droite à texture `lantern_hanging` (chaînette, lanterne remontée). Boîtes de visée dédiées (`HitBox::HANGING`, torche murale tournée selon le mur).
- **Alternatives écartées** : quad incliné calculé sur le CPU (impossible avec des positions entières sans élargir le sommet, coût mémoire en profil DS) ; un drapeau « mur » par bloc lu par le shader (aurait figé la géométrie dans le shader sans la tester côté CPU).
- **Tests** : `core/tests/packs.rs` (variantes et objet unique), `updates/support_tests.rs` (variante par face, repli, refus sans soutien, chute de la torche murale, de la lanterne suspendue et posée), `server/game/tests.rs` (pose sur sol, 4 murs, plafond ; torche emportée par son mur), `client/prediction/tests.rs` (même table côté client), `mesher/cross_tests.rs` (aucun plan manquant, sens du penchant pour les 4 murs, lanterne suspendue). Captures `torches-cave`, `torches-wall` (scène `torches`), planche `docs/maquettes/v0.2.1/planche-torches.png`.

## D061 — Curseurs à la souris et appui maintenu (v0.2.1, jalon 7)

- **Géométrie partagée** : `ui/pointer.rs` décrit où tombe le pointeur (`track_fraction`, `row_zones`, `row_part`, `wheel_adjusts`) ; le dessin des lignes d'options et la gestion des clics s'en servent tous deux, pour ne jamais diverger. Le centre du bouton (6 px, `SLIDER_KNOB`) suit le pointeur : premier et dernier crans atteignables, clic au-delà borné. La zone cliquable d'une jauge va jusqu'au bout de la ligne (marge comprise) ; la valeur est mesurée sur la barre dessinée.
- **Modèle** : `ScreenModel::adjust(id, index, step, fraction)` inchangé ; `fraction` porte la position du pointeur (clic ou glisser, `step` = 0). Options : `options/ranges.rs` (`range_slot`) regroupe les réglages à bornes ; pas et position passent par lui, puis par la même règle « préréglage personnalisé » qu'avant (`after_change`). `OptionRow.arrows` dit si la ligne se dessine entre ‹ › (triangles de pixels, pas de glyphe de police).
- **Molette** : sur la valeur d'une ligne ou un curseur, elle change la valeur ; ailleurs (nom du réglage), elle fait défiler la liste, pour garder le défilement des options à la souris.
- **Appui maintenu** : `ui::HoldRepeat` (délai 0,4 s, puis 0,15 s × 0,85 à chaque répétition, plancher 0,03 s ; une image figée compte au plus 0,1 s), enveloppé par `screens::pointer::ValueRepeat`, mis à jour seulement dans `handle_menu` et remis à zéro quand le focus change (le nouvel élément attend tout le délai ; seul un appui neuf agit tout de suite). La répétition ne vaut que pour les curseurs et les jauges ; bascules, langue, préréglage, packs : un cran par appui. Sur un élément réglable, ← → ne déplacent jamais le focus. Éditeur de HUD : un `HoldRepeat` par axe. Le stick gauche compte comme une flèche au-delà de 0,5. Réglages écrits quand ni le bouton de la souris ni une flèche ne sont tenus. Un glisser sur une ligne d'options s'arrête si la liste défile (la ligne changerait de réglage). `Screens::handle` reçoit la durée de l'image. Couleur `gauge` ajoutée au thème.
- **Alternatives écartées** : une cible de clic par flèche ou par jauge (aurait ajouté des éléments au focus et changé la navigation) ; répétition par les événements de répétition du clavier du système (absente pour la manette et d'un rythme non réglable).
- **Tests** : `ui/pointer.rs` (bords, crans, zones, molette), `ui/repeat.rs` (délai, accélération, arrêt au relâchement, image figée), `options/values/tests.rs` (clic = cran le plus proche, bornes, glisser, préréglage), `creation/editor_tests.rs` (bords des curseurs du monde), `screens/pointer_tests.rs` (vrai écran d'options dessiné : clic au milieu d'une jauge = 50, glisser au-delà = 100, flèches et molette d'une bascule, répétition sur jauge seulement, délai repris au changement de focus). Capture `screenshots/v0.2.1-options-sliders.png` (Xvfb, après clic, glisser, flèche et molette).

## D062 — Piles, inventaire et clics décidés par le serveur (v0.3, jalon 1)

- **Piles** (`core/inventory`) : `ItemStack { item, count, durability: Option<u16>, data: ItemData }`. `ItemData` est une table `Identifier → DataValue` (`Int`, `Text`, `Id`, `List`) : améliorations, pièces de bâton, enchantements futurs s'y rangent sous des clés à espace de noms sans toucher au moteur ; sérialisable en RON (sauvegarde) et postcard (réseau). Deux piles ne fusionnent que si tout sauf le nombre est égal. Pack : `ItemDef.durability` (usages ; un objet qui s'use a toujours `max_stack` = 1) et `ItemDef.equip` (`Head`, `Chest`, `Legs`, `Feet`) pour les cases d'armure ; le briquet a 64 usages. `ItemRules` (taille de pile, durabilité, case d'équipement) est implémenté par le registre d'objets et par `BlockRules`.
- **Inventaire** : `PlayerInventory` = 41 cases (`HOTBAR` 0-8, `MAIN` 9-35, `ARMOR` 36-39, `OFFHAND` 40), verrous par case, case en main, pile tenue sous le pointeur (`cursor`). La barre rapide **est** la première ligne de l'inventaire : `HotbarState` et `ClientMessage::Hotbar` disparaissent (protocole 9). Toutes les règles de clic sont des fonctions pures (`Window::click` sur l'inventaire et le conteneur ouvert) : prise, pose, échange, moitié, un seul, Maj-clic, double clic (piles partielles d'abord, cases verrouillées ignorées), échange avec 1-9, jeter ; une armure ne va que dans sa case.
- **Messages** : le client envoie `ClientMessage::Inventory(InventoryRequest)` (clic sur une case, choix de la case en main, tri, verrou, dépôt rapide, pose créative, jeter, fermeture) ; le serveur applique et renvoie `ServerMessage::Inventory` (état complet, au plus un par lot de messages grâce à un drapeau). La case en main est choisie côté client (immédiat) et seulement annoncée. Le créatif garde son écran (tous les objets) et passe par `CreativeSet` (validé : créatif, pile valide, case qui l'accepte).
- **Survie** : `GameMode::Survival` existe (choix par `/gamemode survival` en attendant le jalon 11) : pas de vol, la pose exige le bloc en main et le consomme, un bloc cassé laisse son objet (le butin vient au jalon 2), seau rempli/vidé, briquet usé, bateau consommé. La pose est validée dans tous les modes (`block_item(bloc)` = objet en main). Option de monde `commands` : à la création, permise en créatif seulement ; un monde plus ancien décide une fois d'après son mode (`WorldMeta::commands_allowed`) ; le jalon 11 l'exposera à la création.
- **Sauvegarde** : `player.ron` gagne `inventory: Some(Inventory(slots, locked, selected))`, piles par identifiant (`SavedStack`) ; un monde d'avant la v0.3 n'a que `hotbar` et récupère un objet par case (test). La pile tenue est sauvegardée (`cursor`) et rendue au chargement ; en quittant, elle revient d'abord dans l'inventaire (`Game::release_cursor`). Au chargement, `PlayerInventory::sanitize` remet tout en règle pour les packs du moment (piles inconnues ou vides retirées, surplus découpé, armure mal placée déplacée, reste jeté au sol) ; idem `Container::normalize` pour les coffres, et un coffre dont le pack réduit les lignes jette les cases coupées. Pas de changement de `FORMAT_VERSION`.
- **Tests** : `core/inventory/tests.rs` (fusion, séparation, limites, chaque clic, armure, tri, verrou, dépôt, remise en règle, sérialisation), `server/game/inventory_tests.rs`, `conservation_tests.rs` (aucun objet créé ni perdu sur une suite de clics avec coffre double et fermeture), `persistence_tests.rs` (pile tenue, coffre double), `protocol/messages.rs`. Client : `ClientInventory` (ex-`Hotbar`).

## D063 — Entités de bloc (coffres, tonneaux) à part des blocs (v0.3, jalon 1)

- **Stockage** : les régions ne gardent que des identifiants de bloc (palettes compactes, D026) ; les données riches vivent dans `Game::block_entities`, une table `BlockPos → BlockEntity { container, data }` par dimension, écrite dans `block_entities/<espace>/<dimension>.ron` à chaque sauvegarde (vides omis, ordre stable). `data` (même table extensible que les objets) accueillera fours et machines. Une entité naît vide au premier clic droit (bloc posé ou généré) et suit les lignes du pack (`slots` redimensionné).
- **Pourquoi pas dans les régions** : les colonnes non modifiées ne sont pas écrites, et mélanger blocs et données aurait alourdi chaque section ; un fichier par dimension est simple et suffit tant que les conteneurs se comptent en milliers (27 piles chacun). **Limite connue** : toutes les entités de la dimension restent en mémoire ; quand les machines (v0.8) les multiplieront, elles passeront par région, chargées avec leurs colonnes.
- **Cohérence** : après chaque changement de bloc (casse, feu, liquides), `settle_block_entities` retire l'entité d'une position qui n'est plus un conteneur et jette son contenu au centre du bloc ; l'écran ouvert se ferme (`ContainerClosed`) si un de ses blocs disparaît ou s'éloigne.
- **Pack** : `container: Some(Container(rows: 3, joins: true))` (1 à 6 lignes de 9). Coffre (`joins`), tonneau (jamais joint, inflammable). Pas d'orientation horizontale (aucun placement « face au joueur » encore) : le loquet est sur les quatre côtés ; à revoir avec les familles de blocs (jalon 16).
- **Coffre double** : deux coffres du même bloc se joignent si chacun est le **premier** voisin joignable de l'autre (ordre ouest, est, nord, sud) : dans une rangée de trois, deux se joignent et le troisième reste seul. Chaque moitié garde ses 27 cases ; l'écran les montre bout à bout (ordre x puis z) ; casser une moitié ne jette que la sienne.
- **Confort** : tri par type (catégorie puis ordre du pack) ou par nom (dans la langue envoyée par le client, `Content::item_name`) ; les cases verrouillées gardent leur place et sont exclues du regroupement et du dépôt. Dépôt rapide : piles non verrouillées du sac (pas la barre) vers les conteneurs à 8 blocs des yeux qui contiennent déjà l'objet. Recherche : filtre côté client qui assombrit les cases du conteneur qui ne correspondent pas.
- **Tests** : partenaire en rangée de trois, clic dans la seconde moitié, casse = contenu au sol, dépôt rapide, sauvegarde des coffres.

## D064 — Objets au sol (v0.3, jalon 1)

- **Entité de pack** `strata:item` avec `dropped_item: Some(DroppedItem(lifetime: 300, pickup_delay: 40, pickup_radius: 1.5, merge_radius: 0.75, merge_period: 10, max_count: 1024))` : durée de vie en secondes (0 = jamais), délai avant de reprendre un objet lancé, rayons, période de fusion, plafond par dimension. La gamerule viendra au jalon 11.
- **Serveur** : composant ECS `DroppedItem { stack, body: ItemBody, age, pickup_delay }`. Physique partagée `core::physics::step_item` (gravité, frottement, flotte dans les liquides, sort d'un bloc qui l'enferme). Les objets d'une colonne non chargée attendent. Fusion des objets identiques proches tous les `merge_period` ticks, par grille de cellules larges de `merge_radius` (seules les 27 cellules voisines sont comparées ; les plus vieux absorbent), ramassage par distance à la boîte du joueur, `max_count` objets au plus (le plus vieux part). `EntityState.item` dit au client quoi dessiner. Sauvegardés dans `entities/…` (`items`, avec leur âge).
- **Client** : `ModelKind::Item` ; un petit cube aux faces du bloc (4/16) ou une image fine de l'objet, qui tourne et flotte ; non visables ; réglage graphique « objets au sol visibles » (`item_distance`, 4 à 64 blocs ; 16 en DS, 48 en ultra). Touche **Jeter** (Q, avec Sprint : toute la pile).
- **Tests** : `physics/item.rs`, ramassage et trop loin, délai après un lancer, fusion, expiration, sauvegarde.

## D065 — Écran d'inventaire de survie et entrées sur les cases (v0.3, jalon 1)

- **Écran** `assets/ui/inventory.ron`, un seul pour l'inventaire et les conteneurs (groupes `player_side` / `chest_side`), widget `SlotGrid` (toutes les cases cliquables, nombres, usure, verrou, voile de recherche via `ScreenModel::marks`), pile tenue dessinée sous le pointeur (ou à côté du focus à la manette, `ScreenModel::carried`). Hauteur 238 : tient en 720p à l'échelle 3.
- **Souris** : gauche prend/pose (appui sur une case, relâché sur une autre = glisser-déposer), droit moitié/un, Maj + clic transfert, double clic (< 0,3 s) regroupe, clic hors fenêtre jette, molette (clic) verrouille, 1-9 échange, Q jette. **Manette** : A, X (moitié), Y (transfert ; Y ne ferme donc plus cet écran, B ferme), R3 (regrouper), L3 (jeter), L1 (verrou), croix pour le focus. Nouvelles actions `Drop` (remappable), `MenuSecondary`, `MenuTransfer`, `MenuGather`, `MenuDrop`, `MenuLock` (fixes, comme les autres actions de menu).
- **Synchronisation** : l'écran du conteneur s'ouvre sur `ContainerOpened`, se ferme sur `ContainerClosed` ; fermer un écran d'inventaire envoie `Close` (la pile tenue revient, sinon tombe). Clic droit sur un conteneur l'ouvre (`WorldAction::UseBlock`, dans la file des clics de D059) ; accroupi, on pose contre lui.

## D066 — Casse en survie comptée par le serveur (v0.3, jalon 2)

- **Temps** (`core/content/tool.rs`) : formule de Minecraft. `Block::break_ticks(outil)` = dureté × 30 / vitesse ticks si l'outil convient (ou si aucun n'est requis), × 100 sans l'outil requis ; moins d'un tick = instantané ; dureté négative = incassable. `Block::harvests(outil)` : vrai sauf si le bloc exige un outil (`required`) que la main n'a pas, ou de niveau trop bas.
- **Pack** : bloc `tool: Some(BlockTool(kind: "strata:pickaxe", level: 1, required: true))` ; objet `tool: Some(Tool(kinds: [...], level, speed))` (plusieurs types pour l'outil multi-usage du jalon 4 ; vitesse bornée 0,01-1 000). Types d'outil = simples identifiants (pas de registre), nom traduit `tool-<espace>-<nom>` exigé pour chaque type cité (blocs, objets, tables). Niveaux : 0 bois, 1 pierre, 2 fer, 3 diamant ; place laissée aux tiers suivants. Valeurs de tous les blocs existants dans `equilibrage.md`.
- **Protocole** (version 10) : `WorldAction::StartBreak { pos }` et `StopBreak` rejoignent la file des clics de D059 (même numérotation, ordre gardé) mais **n'attendent pas la limite de cadence** (ils ne changent aucun bloc). Le client envoie `Break` quand son propre compte est fini ; un bloc instantané se casse sans `StartBreak`.
- **Serveur autoritaire** (`game/mining.rs`) : `PlayerControl.mining = Mining { pos, block, item, started, needed, stage }`. Le serveur **casse lui-même** le bloc au tick où le temps est atteint (`mining_tick` → `finish_break`) : un client en retard ou un `Break` perdu n'empêchent rien. Le `Break` du client ne sert qu'à sa prédiction quand il est en avance ; il est accepté avec une marge `max(2 ticks, 10 % du temps)` (`long_enough`), sinon refusé sans remettre la casse à zéro. Un `StartBreak` répété sur la même case, le même bloc et le même objet ne relance pas le compte. Chaque tick, la casse s'arrête en créatif, si le bloc ou l'objet en main change ou si la case sort de portée. Le butin est découpé en piles de la taille maximale de l'objet.
- **Client** (`mining.rs`, `interaction.rs`) : en survie, maintenir Attaquer (souris ou manette, même action) compte le temps localement ; changer de case, de bloc ou d'objet relance, lâcher envoie `StopBreak`. Après une casse, 0,25 s de pause (comme les 5 ticks de Minecraft). La casse finale est prédite (D059). Ouvrir un écran ou un menu, une cinématique, une capture scriptée ou la perte du focus annulent la casse (`StopBreak`).
- **Usure** : un outil qui casse un bloc non instantané perd 1 de durabilité (`wear_held`), prêt pour le jalon 4.
- **Alternatives écartées** : le serveur casse seul quand son compte est fini (la casse arriverait une latence après ce que voit le joueur, et deux sources de vérité pour le moment exact) ; laisser le client décider (triche triviale) ; un registre `tool_kinds/` (rien à y décrire pour l'instant, un nom traduit suffit).
- **Tests** : `tool.rs` (temps à la main, bon et mauvais outil, niveau, outil facultatif, multi-outil, bornes, étapes), `server/game/mining_tests.rs` (casse trop rapide refusée, sans début refusée, instantanée, créatif, changement d'objet ou de bloc, pierre à la main sans butin, pioche rapide qui s'use, niveau trop bas, herbe → terre, une annonce par étape puis effacée, `StartBreak` hors cadence mais dans l'ordre, client en retard : le serveur casse, sortie de portée et passage en créatif, `StopBreak` efface les fissures, cadence des `Break`, butin de 20 seaux → 16 + 4), `client/mining_tests.rs`.

## D067 — Fissures dessinées par le client, annoncées par le serveur (v0.3, jalon 2)

- **Message** `ServerMessage::Cracking { breaker: NetEntity, pos, progress: Option<u8> }` : l'avancement de 0 à 255, envoyé quand l'étape du serveur change, `None` à l'arrêt ou à la casse. Chaque client le traduit en ses propres étapes (`crack_stage`) : un pack de ressources peut en changer le nombre sans désaccord avec le serveur. En solo il décrit la propre casse du joueur ; il est fait pour que chacun voie la casse des autres en multijoueur. Le client garde une entrée par casseur et dessine, par case, l'étape la plus avancée entre la sienne (comptée localement, sans attendre le réseau) et celles annoncées ; jamais sur de l'air.
- **Étapes en pack** : `cracks.ron` à la racine d'un pack, `Cracks(stages: ["strata:crack_0", …])` (32 au plus ; le dernier pack qui l'a gagne). Aucun nom de texture ni nombre d'étapes dans le code ; `CrackDraw` porte directement la couche de texture.
- **Textures** `strata:crack_0` à `crack_9` du pack de base : motif procédural `Cracks(stage, stages, seed)` (`core/texture/cracks.rs`), des branches qui partent de points de plus en plus éloignés du centre et grandissent ensemble ; chaque étape montre une part croissante des **mêmes** pixels (graine commune), donc les fissures s'allongent au lieu de sauter. Rampe `crack` de la palette (noir translucide). Un PNG du pack les remplace.
- **Rendu** (`render/overlays/` : contour et fissures regroupés, `crack.wgsl`) : une boîte par casse, la boîte de visée du bloc (les plantes ont la leur) agrandie de 0,003, texture de l'étape sur les six faces, mélange alpha, sans écriture de profondeur, après les blocs opaques ; au plus 32 casses dessinées (`MAX_CRACKS`). Coût négligeable (36 sommets par casse) : pas de réglage dédié.
- **Retour des coups** : toutes les 0,2 s de casse, un éclat (particule de casse du bloc, soumise au réglage des particules) et le son de pas du bloc, sans sous-titre (`ParticleSystem::block_hit`, `Audio::block_hit`).
- **Captures** : option `--crack x,y,z,étape` (répétable, étape d'après `cracks.ron`), scène `assets/scenes/mining.ron`, entrée `cracks` de `docs/screenshots.ron`.
- **Alternatives écartées** : fissures mêlées au maillage des sections (un remaillage à chaque étape) ; mélange multiplicatif façon Minecraft (textures grises à 50 % peu lisibles en pack et plus difficiles à remplacer).

## D068 — Tables de butin en pack (v0.3, jalon 2)

- **Format** `loot_tables/<nom>.ron` : `LootTable(pools: [Pool(rolls, conditions, entries)])` ; entrées `Item(item, weight, count: (min, max), conditions)`, `Itself(...)` (l'objet du bloc cassé) et `Nothing(weight)` ; conditions `Tool(type)`, `Not(condition)`, `Chance(p)` ; le toucher de soie et les enchantements s'ajouteront comme nouvelles conditions. Bornes : 16 tirages, 1 024 objets par entrée. Catégorie `loot_tables` retirable par `remove.ron`.
- **Bloc** : `loot: Some("strata:table")` ; sans champ, le bloc donne lui-même (`LootTable::itself`). Une table peut servir à plusieurs blocs grâce à `Itself` (feuilles, lianes et hautes herbes partagent `shears_only`). Sans l'outil requis, rien n'est tiré.
- **Contenu de base** : herbe, herbe enneigée, podzol, mycélium → terre (`dirt_from_grass`) ; feuilles, liane, hautes herbes, fougère, buisson mort → seulement aux cisailles ; verre, glace → rien ; blocs de champignon → 0 à 2 champignons (4 chances sur 5 de rien). La pierre et les minerais donnent encore leur propre bloc : la pierre taillée, les minerais bruts et les pousses viendront avec les recettes et la croissance des arbres (jalons 3-4), pour ne pas inventer d'objets sans usage.
- **Hasard reproductible** : `strata_core::rng::Rng` (SplitMix64, sorti de `audio` pour servir à tous) semé par la graine du monde, la dimension, la position et le tick.
- **Erreurs** : chaque fichier de bloc qui cite une table inconnue est signalé, avec son chemin.
- **Wiki et infobulle** : chaque page de bloc donne dureté, outil requis ou outil le plus rapide, temps à mains nues et butin (avec « avec cisailles » quand une condition le demande) ; l'infobulle des objets ajoute « Outil requis : … » ou « Plus rapide avec : … », et pour un outil ses types, niveau et vitesse. Les infobulles acceptent désormais plusieurs lignes ; elles sont calculées une fois au chargement pour chaque objet et chaque langue (`Content::tooltips`). Les nombres décimaux suivent la langue (`Translations::decimal`, clé `decimal-separator` : « 7,50 s » avec espace insécable en français). Seules les conditions `Tool` positives donnent « avec cisailles » (un `Not(Tool)` n'est pas affiché). Page de mécanique « Récolte » (et la page « Inventaire » du jalon 1, oubliée dans la liste des mécaniques).
- **Tests** : `content/loot_tests.rs` (défaut, poids, quantités, conditions d'outil, conditions et tirages de réserve, même graine = même butin, objets possibles), `core/tests/packs.rs` (tables du pack de base, infobulles).

## D069 — Recettes et tags d'objets en pack (v0.3, jalon 3)

- **Recettes** `recipes/<nom>.ron` : `Shaped(pattern: ["PP", "PP"], key: {'P': Tag("strata:planks")}, result: Result(item, count), starting)` ou `Shapeless(ingredients: [...], result, starting)`. Un ingrédient est `Item(id)` ou `Tag(id)`. Le motif est **rogné** au chargement (lignes et colonnes vides retirées) : il se trouve n'importe où dans la grille, et aussi **en miroir gauche-droite** (jamais à l'envers). Bornes : grille 3×3, 1 à 9 ingrédients, résultat 1 à 64. Catégories `recipes` et `tags` retirables par `remove.ron`.
- **Tags** `tags/<nom>.ron` : `Tag(items: [...], replace: false)`. Contrairement aux autres entrées, un tag d'un pack plus prioritaire **s'ajoute** au tag existant (un pack qui ajoute un bois ne liste que ses planches) ; `replace: true` repart de zéro. Chaque tag a un nom traduit (`tag-strata-planks` = « n'importe quelles planches ») pour le livre et le wiki.
- **Restes** : champ `remainder` de l'**objet** (le seau d'eau laisse un seau), comme Minecraft : la règle vaut pour toutes les recettes sans être répétée. Le reste prend la case vidée, sinon va dans l'inventaire (ou au sol).
- **Validation** : objet, tag ou symbole de motif inconnu, tag vide, motif trop grand → erreur avec le chemin du fichier, recette ignorée.
- **Indexation** (`crafting::Recipes`) : chaque objet accepté pointe vers les recettes qui l'utilisent ; la recherche ne teste que la plus courte de ces listes parmi les objets posés (une recette absente d'une liste ne peut pas convenir). Sans forme : appariement par retour arrière (9 cases au plus). Quand plusieurs recettes conviennent, la première (ordre des identifiants) gagne.
- **Alternatives écartées** : reste décrit par recette (plus souple mais répété partout) ; tags qui se remplacent comme les autres entrées (chaque pack devrait recopier la liste de base).

## D070 — Grilles de craft côté serveur et établi (v0.3, jalon 3)

- **Grille** : composant ECS `crafts: CraftWindow { grid: CraftGrid, station }` pour chaque joueur : 2×2 dans l'inventaire (toujours là), remplacée par 3×3 quand un **poste de travail** s'ouvre. Champ de bloc `station: Some(Crafting(3))` (`StationDef`, prêt pour les fours du jalon 3b) ; le client envoie `UseBlock` comme pour un coffre.
- **Clics** : nouvelles zones `Area::Craft` (cases de la grille, mêmes règles que les autres cases) et `Area::CraftResult`, traitée à part par `crafting::take_result` : clic = un craft vers la pile tenue (si elle accepte le résultat entier), Maj-clic = autant que possible tant que le résultat **entier** tient dans l'inventaire (place comptée avant chaque craft, sans copie de l'inventaire), 576 au plus ; seuls les **restes** (seau vide) qui ne tiennent ni dans la grille ni dans l'inventaire tombent au sol.
- **Sauvegarde** : le contenu de la grille est enregistré avec l'inventaire (`craft` de `SavedInventory`) et rendu à l'inventaire au chargement, comme la pile tenue.
- **Fermeture** : `Window::close` rend la pile tenue **et** la grille à l'inventaire (le surplus tombe au sol) ; l'établi redevient la grille 2×2. Établi cassé ou hors de portée : même chose (`check_station`).
- **Messages** : `ServerMessage::Crafting(CraftingView { side, grid, result, hint, station })`, envoyé seulement quand la grille change ; le client affiche le résultat calculé par le serveur.
- **Contenu** : objets `stick`, `coal` ; blocs `crafting_table`, `cobblestone` ; la pierre donne de la pierre taillée et les minerais de charbon du charbon (tables de butin) ; recettes planches (×5 essences), bâtons, établi, coffre, tonneau, torches, grès, boue (le seau d'eau rend un seau), bateaux (×5).

## D071 — Recettes apprises et livre de recettes (v0.3, jalon 3)

- **Savoir** : composant `recipes: BTreeSet<RecipeId>` par joueur, sauvegardé **par identifiant** dans `player.ron` (`recipes: [...]`, les recettes disparues des packs sont ignorées). Les recettes `starting: true` sont ajoutées à chaque chargement (un pack peut en ajouter). Ensemble de départ : planches, bâtons, établi, torches, coffre (four au jalon 3b, outils au jalon 4).
- **Expérimentation** : une combinaison valide inconnue fonctionne quand même et s'apprend au premier craft (`RecipeLearned`, message discret sous la grille), sans pénalité. **Indice** : quand la grille ne fait rien mais que tous ses objets trouvent une place dans une recette inconnue qui tient dans la grille et qu'il en manque, « Ces objets semblent aller ensemble… ».
- **Recettes de packs absents** : gardées par nom (`unknown_recipes`) et réécrites, pour revenir avec leur pack.
- **Option de monde** `discover_recipes` (écran de création, `world.ron`, défaut : à découvrir) ; « toutes connues » et le créatif rendent tout connu (`Recipes { all: true }`), sans effacer ce qui a été appris ; pendant ce temps, rien n'est appris (repasser en « à découvrir » rend exactement le savoir d'avant).
- **Livre** : section « Recettes » de l'écran **Journal** (`journal.ron`, un onglet par section ; touche J et bouton Select par défaut, réassignables (Select n'affiche donc plus les infos de débogage à la manette, F3 reste) ; bouton « Journal » des écrans d'inventaire et d'établi, accessible à la manette). Seules les recettes apprises y figurent ; recherche par nom ; filtre « réalisables maintenant » (inventaire + grille, calcul du client, liste gardée en cache et recalculée seulement quand la recherche, le filtre, la langue, les objets disponibles ou le savoir changent) ; textes composés par Fluent (`ui-journal-ingredient`, `ui-journal-result`, `ui-journal-separator`) ; « Demande un établi » seulement quand la grille ouverte est trop petite ; la recette choisie est dessinée dans une grille 3×3. Ouvert depuis une grille, un second clic sur la recette (ou « Placer ») demande `InventoryRequest::FillRecipe { recipe, all }` ; « Placer tout » remplit autant de fois que possible. Le serveur vérifie que la recette est connue et tient dans la grille, rend d'abord la grille à l'inventaire, choisit pour un tag l'objet le plus abondant, et ne change rien s'il manque un ingrédient.
- **Alternatives écartées** : un livre séparé du journal (le jalon 13 réunit tout) ; remplir au premier clic (impossible de seulement consulter une recette depuis la grille).
- **Tests** : `core/crafting/tests.rs` (forme n'importe où, tags, miroir, sans forme, indice, clic, Maj-clic, inventaire plein, restes, pile tenue incompatible, plan, remplissage, refus), `server/game/crafting_tests.rs` (craft 2×2 et conservation, fermeture, expérimentation et apprentissage, options, livre, établi 3×3 et établi cassé), `server/persistence_tests.rs` (sauvegarde des recettes), `client/screens/journal_tests.rs`, `client/crafting.rs`.

## D072 — Fours, combustibles et recettes de cuisson en pack (v0.3, jalon 3b)

- **Pack** : `fuels/<nom>.ron` `Fuel(ingredient: Item | Tag, burn_time, reference: false)` (ticks dans un four en pierre ; un objet nommé seul l'emporte sur son tag ; `reference: true` désigne le combustible dans lequel écrans et wiki comptent les cuissons, le charbon) ; `cooking/<nom>.ron` `Cooking(ingredient, result, time: 200, experience, kind)` ; `stonecutting/<nom>.ron` `Cutting(ingredient, result)` ; `furnace_tiers/<nom>.ron` `FurnaceTier(cook_time, fuel_value, upgrade_slots)` (pourcentages). Champ de bloc `furnace: Some(Furnace(family, tier, kinds: [], speed: 100))` : `kinds` vide = tout (four), `["strata:food"]` (fumoir), `["strata:ore"]` (haut fourneau) ; `speed: 200` fait cuire deux fois plus vite **et** brûler le combustible deux fois plus vite (même nombre de cuissons par combustible). Catégories retirables par `remove.ron`. Recettes de cuisson et de taille : toujours utilisables, non apprises (le savoir viendra au jalon 13).
- **Calcul** (`core::cooking::FurnaceStats`) : temps d'une cuisson = temps de la recette × `cook_time` du tier × modules / vitesse de la station ; durée d'un combustible = sa durée × le même facteur × `fuel_value` × modules. Le nombre de cuissons par charbon ne dépend donc que du tier et des modules (8, 10, 12, 16, `equilibrage.md`).
- **Pas** (`core::cooking::step`, pur et testé) : le feu ne s'allume que s'il y a une recette pour l'entrée **et** de la place pour le résultat entier ; il cuit tant qu'il brûle ; sortie pleine ou autre objet → arrêt et progression à zéro ; un combustible épuisé alors qu'il reste du travail est remplacé **dans le même tick** (le four ne clignote pas entre deux charbons) ; feu éteint en pleine cuisson → la progression redescend de 2 par tick ; un seau de lave laisse son seau. XP de cuisson cumulée dans l'état du four (`experience`, plafond 10 000), **une fois par cuisson** (la double sortie ne la double pas), distribuée au jalon 9 ; perdue si le four est cassé. Temps d'une cuisson par défaut : `cooking::DEFAULT_COOK_TIME` (200), seule source pour le serveur, l'écran et le wiki.
- **Serveur** : `BlockEntity.furnace: Option<FurnaceState>` (feu restant, total, progression, XP), sauvegardé dans `block_entities/` (`furnace`, défaut absent). Seuls les fours **actifs** (`Game::furnaces`, `BTreeMap` position → vitesse en cache, recalculée quand le four est réveillé) sont avancés à chaque tick ; un clic dans l'écran, l'ouverture, le chargement d'une sauvegarde ou un kit les réveillent ; un four éteint et refroidi sort de l'ensemble. **Rattrapage** : aucun ; un four dont la colonne est déchargée sort de la liste et attend (`waiting_furnaces`, par colonne, comme Minecraft) ; il est réveillé quand sa colonne revient. Le contenu d'une entité de bloc tombe au sol si le bloc devient un autre genre d'entité (coffre ↔ four).
- **Bogue corrigé** : `settle_block_entities` retirait l'entité de bloc à **chaque** changement de bloc à sa position (le `remove` du tuple était toujours évalué) ; sans effet pour les coffres, fatal pour un four qui s'allume.
- **Contenu** : lingots de fer, cuivre, or, diamant (les minerais de diamant donnent désormais un diamant), charbon de bois (tag `strata:coals` pour les torches), tags de minerais, `logs`, `sands` ; fontes minerai → lingot, sable → verre, pierre taillée → pierre, bûche → charbon de bois. Pas d'aliment avant le jalon 8 : le fumoir n'a encore aucune recette.

## D073 — Blocs orientés, allumés, et écrans de four et de tailleur (v0.3, jalon 3b)

- **Placement** `Facing(lit: Some(Lit(front, light_emission)))` : le pack décrit le bloc face au nord ; le moteur crée `nom`, `nom__south`, `__east`, `__west`, puis `nom__lit`, `__lit_south`… (`content::Facing`, un seul objet, nom de la famille). À la pose, la façade regarde le joueur (lacet arrondi au quart de tour). Le serveur bascule la variante allumée quand le feu prend ou s'éteint (`set_block`, la lumière émise suit par le moteur de lumière existant) ; l'écran ouvert suit le bloc (allumé, amélioré).
- **Fenêtre** : le four s'ouvre comme un coffre (`OpenWindow`, zone `Area::Open`), avec une **politique de cases** (`inventory::SlotPolicy`, `cooking::FurnaceSlots`) : entrée = tout, combustible = combustibles, sortie = rien, améliorations = modules absents des autres cases. Maj-clic route l'objet (à cuire → entrée, sinon combustible → combustible, module → case libre) ; tri et dépôt rapide ignorent les fours. `ServerMessage::Furnace(FurnaceView)` (feu, progression, durée, secondes par cuisson et cuissons par combustible de référence) est joint à l'ouverture, puis envoyé seulement quand le four **quitte sa course** : serveur et client avancent la vue d'un tick avec la même fonction (`FurnaceView::advanced`), le client entre deux messages (`client::furnace::FurnaceClock`). Écran : flamme et flèche par un nouveau nœud d'interface `Gauge` (vertical ou horizontal).
- **Tailleur de pierre** : `StationDef::Stonecutter`, une grille 1×1 (même mécanique que l'établi : le bloc posé revient à l'inventaire à la fermeture) ; la liste des variantes est un `ItemGrid` (choix en surbrillance), `InventoryRequest::ChooseCut(index)` ; le choix s'efface quand l'objet posé change ; Maj-clic sur le résultat taille toute la pile (64 au plus). Le livre de recettes ne remplit pas le tailleur.
- **Contenu** : tailleur, briques de pierre, pierre polie, grès taillé (recettes 2×2 et au tailleur) ; catégorie « Ateliers ».

## D074 — Fours améliorables : tiers, kits et modules (v0.3, jalon 3b)

- **Tiers** (pierre, fer, or, diamant) : un bloc par station et par tier (`iron_furnace`, `gold_smoker`…), textures par recoloration de la rampe de pierre. Les tiers supérieurs (Ignium…) n'auront qu'à ajouter un fichier de tier, des blocs et un kit.
- **Kit** (`kit: Some(Kit(from, to))` d'un objet) : clic droit sur un four du tier `from` → le bloc de la **même famille** au tier `to`, même façade, même état allumé ; contenu, combustible, cuisson en cours et XP conservés (l'entité de bloc reste, seules ses cases d'amélioration s'ajoutent). Un tier à la fois ; mauvais kit → message, rien ne change. Le même kit sert au four, au fumoir et au haut fourneau. Les coffres améliorables du jalon 7 reprendront ce mécanisme.
- **Modules** (`module: Some(Furnace(cook_time, fuel_value, output))`, objets non empilables) : vitesse (75 % du temps, 80 % des cuissons par combustible), économie (150 % des cuissons), double sortie (×2 résultats, 125 % du temps, 50 % des cuissons). **Deux modules identiques ne s'additionnent pas** (refusés dans une seconde case, et ignorés au calcul), comme les effets de potion. Interprétation de « double sortie » : chaque cuisson donne deux résultats, au prix du combustible ; la sortie doit avoir la place pour les deux.
- **Coûts** : fabrication directe = 8 lingots (ou 4 diamants + 4 verres) autour du modèle du tier précédent ; kit = 5 lingots + 1 (galets / lingot de fer) ou 3 diamants + 3 verres : moins cher, et sans perdre le four.
- **Tests** : `core/cooking/tests.rs` (8 cuissons par charbon, tier plus rapide et plus économe, station rapide, rien ne brûle sans recette, sortie pleine, refroidissement, seau de lave, modules non cumulables et double sortie, Maj-clic, cases, types, tailleur), `server/game/furnace_tests.rs` (orientation, allumage, fin du feu, four inactif, kit sur place, vitesses par tier, four cassé = tout au sol, tailleur), `server/persistence_tests.rs` (four en cours sauvegardé et réveillé au chargement), `content/facing.rs`.

## D075 — Tiers de matériau en pack et résolution des objets (v0.3, jalon 4a)

- **Tiers** (`tiers/<nom>.ron`, `Tier(level, speed, durability, damage, enchantability, upgrade_slots)`) : bois, pierre, fer, or, diamant. Ignium, Nihilium et Siderium n'auront qu'à ajouter un fichier (niveaux 4, 5, 6) et leurs objets. Valeurs de Minecraft, sauf l'**or** : niveau 2 (comme le fer) au lieu de 0, pour qu'un palier atteint après le fer serve, en restant très rapide (×12) et fragile (48 utilisations) ; il a plus d'emplacements d'amélioration (2).
- **Résolution** : un objet nomme `tier` ; `tool: Some(Tool(kinds, level?, speed?, sweep))` est un `ToolSpec` dont les trous sont remplis par le tier (`Gear::resolve`) pour donner le `ToolDef` utilisé partout ; la durabilité vient du tier pour les outils et armes qui n'en donnent pas ; `weapon` reçoit les dégâts du tier. Raison : changer un tier change tous ses objets ; un objet peut toujours surcharger (multi-outil : 150 utilisations).
- **Emplacements d'amélioration** : une **liste typée** de familles (`upgrade_slots/<nom>.ron`, `UpgradeSlot(max_per_item)`) : « artisanal » (`strata:craft`) maintenant ; modules (v0.8), runes et pièces de bâton (v0.9) seront d'autres familles, sans changer le moteur. Le tier donne la liste (`upgrade_slots: ["strata:craft"]`), un objet peut donner la sienne (`upgrade_slots: Some([...])`, prioritaire : cuir et tissu en ont une, les uniques nommés en auront). Familles inconnues et dépassements signalés. Le jalon 4b (enclume) les remplira via `ItemStack::data`. Enchantabilité gardée pour plus tard.
- **Durabilité des armures par tier** : `armor_durability` d'un tier × part de la pièce (11 / 16 / 15 / 13, Minecraft) quand l'objet n'en donne pas (plates) ; une armure sans durabilité ni tier qui la donne est une erreur de pack.
- **Statistiques connues** : toutes les lignes de statistiques des infobulles passent par `Content::stats_known(item)`, vrai pour l'instant ; le savoir (jalon 13) répondra là.
- **Épées** : `weapon: Some(Weapon(damage, attack_speed))` (4 + dégâts du tier, 1,6 coup/s), affichés et au wiki ; pas de composant outil (aucun bloc « toile » pour l'instant).

## D076 — Armures : protection, poids et fardeau (v0.3, jalon 4a)

- `armor: Some(Armor(protection, weight))` sur les objets portés ; `armor_weights/` (léger, intermédiaire, lourd) donne par pièce des parts de vitesse, d'endurance et de mana. `worn_burden` additionne (plafond 90 %), `worn_protection` additionne la protection des pièces **non cassées**.
- **Vitesse** : `MovementSettings::speed` (sérialisé, 1 par défaut) multiplie marche, course et accroupi, pas le vol. Le serveur le règle à chaque tick depuis l'inventaire ; le client le recalcule de sa copie d'inventaire avant de prédire. Raison : pas de message de plus, et la prédiction reste exacte (les deux utilisent la même fonction de `core`).
- **Matériaux** : cuir et tissu (léger), mailles de fer et d'or, écailles de diamant (intermédiaire), plates de fer, d'or et de diamant (lourd). Les mailles demandent des anneaux (1 lingot → 2), les écailles des écailles de diamant (1 diamant → 2) : l'intermédiaire coûte la moitié de la lourde.
- **Rendu porté** : pas de modèle de joueur en troisième personne pour l'instant ; l'armure ne se voit que dans l'inventaire (à reprendre avec le modèle du joueur).

## D077 — Outils spécialisés : blocs travaillés et coupe en zone (v0.3, jalon 4a)

- **`worked`** d'un bloc : `{type d'outil: Worked(into, open_above)}` ; un objet `action: Some(Work)` utilisé (clic droit) change le bloc visé, et s'use. Houe : terre et herbe → terre labourée (dessus à l'air libre). Burin : briques de pierre → sculptées → ouvragées → briques (cycle de trois). Générique : d'autres variantes ou outils s'ajoutent en pack.
- **`sweep`** d'un outil : casser un bloc **instantané** dont l'outil est d'un de ses types casse aussi ses semblables à `sweep` blocs autour (±1 en hauteur), pour une utilisation. Les plantes ont maintenant `tool: faucille` (non requis). Survie seulement.
- **Multi-outil** : un seul `ToolDef` à plusieurs types (déjà géré) ; au niveau du fer, 150 utilisations.
- **Terre labourée** : bloc plein (pas de hauteur 15/16 ni de retour à la terre sans eau : avec les cultures en v0.5).

## D078 — Durabilité selon l'option de monde (v0.3, jalon 4a)

- `DurabilityMode { Break, KeepBroken }` dans `NewWorld` et `world.ron` (`durability`, défaut `Break`), bouton « Objets usés » à la création ; gamerule au jalon 11.
- `wear_slot` applique l'usure ; en `KeepBroken`, la pile reste à 0 (`is_broken`). Un objet cassé en main vaut une main nue côté serveur (`held_item`) et client (`selected`), ne protège plus, garde son poids ; il est voilé dans les cases. La barre d'usure apparaît aussi dans la barre rapide du HUD ; l'infobulle d'une pile donne « Utilisations : n / max ».

## D079 — Couches de texture : budget et repli (v0.3, jalon 4a)

- Les ~70 nouveaux objets portent le jeu de base à 320 couches. Le test de `core` garde le jeu de base sous **1 024** couches, la moitié des 2 048 de tous les pilotes de bureau (Mesa ANV pour la DS, lavapipe, RADV, NVIDIA, AMD, Metal) : l'autre moitié reste aux packs ajoutés.
- **Repli non fatal** : une carte qui a moins de couches que les packs n'en demandent reçoit les premières seulement (avertissement dans le journal) ; WGSL ramène l'indice de couche dans l'intervalle, donc des images fausses plutôt qu'un jeu qui ne démarre pas. `GpuError::TooManyTextures` disparaît. Si une telle cible devient réelle, les images des seuls objets plats iront dans un atlas séparé.
- **Réglage « Taille max des textures »** (`max_texture_size` : illimitée, 16, 32, 64, 128, 256) : les images plus grandes sont divisées par deux au chargement du tableau, jusqu'à tenir. Préréglages : DS 32, très bas et bas 64, les autres illimités. Changer le réglage reconstruit le tableau.
- **Budget mémoire** : test client du préréglage DS : 2 048 couches d'un pack en 512 pixels tiennent dans 16 Mio, le jeu de base dans 2 Mio (`TextureFiltering::array_bytes`).

## D080 — Matériaux provisoires : fibres, tissu, cuir (v0.3, jalon 4a)

- Hautes herbes et fougères sans cisailles : une chance sur quatre de **fibre végétale** (`loot_tables/grass_fiber.ron`). 3 fibres → 1 **tissu** (sans forme).
- **Cuir provisoire** : 2 fibres + 1 boue → 1 cuir, recette marquée provisoire, à retirer en v0.4 quand les animaux donneront des peaux. Le tissu passera au métier à tisser au jalon 6.

## D081 — Améliorations génériques en pack (v0.3, jalon 4b)

- **Format** : `upgrades/<nom>.ron` `Upgrade(slot, applies_to: [tags d'objets], levels: [Level(effects, xp, material, count)], requires, excludes)` ; `applies_to` nomme des **tags** du pack (`strata:tools`, `strata:weapons`, `strata:armour`), vide = tout objet ayant un emplacement de la famille. Un niveau **remplace** le précédent. Briques : **`Stat(stat, op: Add | Percent, value)`** sur une **stat nommée en pack** (`item_stats/<nom>.ron` `ItemStat(min, max)`, bornes des valeurs) ; le moteur applique `strata:damage`, `mining_speed`, `durability`, `protection`, `weight` ; les autres stats déclarées s'accumulent dans `ItemStats::extra` pour les systèmes à venir. L'`enum` ne garde que les comportements : `Area(l, h)` (marteau). Une amélioration n'occupe qu'un emplacement de sa famille, quel que soit son niveau. Matériau : un objet ou un tag, dans **la** case de matériau ; une pile usée ou à métadonnées n'est jamais consommée comme matériau. Stats, tags, `requires` et `excludes` inconnus : erreurs de pack.
- **Stockage** : `ItemStack::data`, clés `strata:upgrades` (liste `[Id, Int]`), `strata:repairs`, `strata:area`. Aucune migration : la sauvegarde existante des métadonnées suffit ; une amélioration inconnue (pack retiré) est ignorée au calcul.
- **Calcul unique** : `upgrade::stack_stats` (base + tier résolus au chargement, puis améliorations) sert au temps de casse (serveur et client), à la protection et au poids portés, aux utilisations max (barre d'usure et infobulle) et aux zones du marteau. `MiningRules` prend désormais un `Option<&ToolDef>` (l'outil amélioré) au lieu d'un `ItemId`.
- **Non-cumul** : pour chaque sorte de brique (même stat et même opération, ou zone), seule la plus forte (en valeur absolue) des améliorations installées compte (`Effect::same_kind`) ; les additions s'appliquent avant les pourcentages, comme les effets de potion (principe). Renfort et allègement s'excluent (choix de contenu : plus de métal contre moins de poids).
- **Extensibilité** : modules (v0.8), runes et pièces de bâton (v0.9) seront d'autres familles `upgrade_slots/` et d'autres fichiers `upgrades/`, avec de nouvelles briques si besoin (une variante d'`Effect` et une ligne d'`apply`).

## D082 — Enclume : améliorer et réparer (v0.3, jalon 4b)

- **Station** `StationDef::Anvil` : grille de deux cases (`CraftGrid::anvil`), même mécanique que l'établi et le tailleur (cases au joueur, rendues à la fermeture ou si l'enclume disparaît, sauvegardées avec l'inventaire). Le choix (`InventoryRequest::ChooseUpgrade(Option<u16>)`, index dans `Upgrades::list`, trié par identifiant) s'efface quand l'objet posé change ; `None` = réparer. Le client calcule la liste avec les mêmes packs ; le serveur valide et calcule le résultat (`CraftingView::result`, `cost` = XP).
- **Réparation** (`anvil.ron`) : une unité du matériau (`repair` du tier, ou de l'objet pour cuir et tissu) rend 25 % des utilisations (arrondi au-dessus), autant d'unités que nécessaire ; deux objets identiques : utilisations additionnées + 12 % d'un neuf, **le second sans amélioration** (pour ne jamais en détruire par mégarde), le premier garde les siennes. XP = 1 + nombre de réparations précédentes, 10 au plus. Un objet cassé gardé se répare.
- **Renfort** : le gain d'utilisations max est ajouté tout de suite aux utilisations restantes.
- **XP** : coûts dans les données et affichés ; `Game::can_pay_xp` (toujours vrai) et `Game::pay_xp` (rien) sont le point d'accroche du jalon 9. **Mis à jour au jalon 9 (D104)** : les coûts sont des **niveaux**, réellement payés ; sans assez de niveaux, le clic sur le résultat est refusé avec un message ; gratuit en créatif.
- **Usure de l'enclume** : non faite (option non retenue en v0.3) ; l'enclume ne s'use pas.
- **Interface** : cases objet et matériau, liste des améliorations montrées par l'icône de leur matériau (infobulle : niveau, effets, coût, blocage), bouton « Réparer », résultat, note (prêt / matériau manquant / ne répare pas). Utilisable à la manette comme les autres grilles.

## D083 — Marteau de mineur (v0.3, jalon 4b)

- **Objets** : marteaux en pierre, fer, or, diamant ; outil de type pioche à 60 % de la vitesse du tier et deux fois ses utilisations, emplacements `["strata:area", + artisanaux du tier]` (famille `strata:area`, une par objet). Tête élargie (`upgrades/hammer_area.ron`) : 3×1, 5×1, 3×3, 3×5, 5×5, de plus en plus chère ; toutes les zones débloquées restent au choix (1×1 compris).
- **Zone** : calculée par le serveur depuis la **face** visée, désormais dans `WorldAction::StartBreak { pos, face }`, et le lacet du joueur. Mur : largeur en travers, hauteur verticale, centrée sur le bloc visé ; sol ou plafond : largeur en travers du regard, « hauteur » devant (axe cardinal le plus proche). Fonction pure partagée `upgrade::swing_cells` (serveur, client, tests).
- **Règles** : la zone ne s'applique que si le bloc visé est un bloc du type de l'outil qu'il récolte ; seuls ces blocs partent ; temps de casse = le plus long de la zone (bloc le plus dur, comme les mods connus) ; une utilisation par bloc, arrêt si le marteau casse ; butins regroupés en un tas par objet au bloc visé (comme la faucille). Un `Break` direct (bloc instantané, sans `StartBreak`) ne casse que ce bloc.
- **Choix** : action « Zone du marteau » (R, clic du stick droit, remappable) → `InventoryRequest::ChooseArea(index)` ; l'index est rangé dans la pile (`strata:area`). Le clic du stick droit ne sert plus à s'accroupir (B le fait toujours). Le HUD affiche la zone au-dessus de la barre rapide ; le client prédit le temps et dessine le contour de la zone (boîte englobante) à la place de celui du bloc.

## D084 — Infobulles et wiki des améliorations (v0.3, jalon 4b)

- L'infobulle d'une pile améliorée ajoute une ligne par amélioration (« Aiguisage 2 : +20 % de dégâts… »), les valeurs obtenues (« Avec ses améliorations : … ») et la zone choisie d'un marteau ; « Utilisations : n / max » tient compte du renfort.
- Wiki : page mécanique « Améliorations et enclume » avec le tableau généré depuis les packs ; page « Outils, armes et armures » (oubliée de la liste des mécaniques au jalon 4a) ajoutée ; page de l'enclume.
- Le condensé épinglé du test de feu de forêt change (nouveau bloc, mêmes 863 changements).

## D085 — Revue du jalon 4b : robustesse, extensibilité, performances (v0.3)

- **Enclume** : le résultat est calculé **dans** la fenêtre au moment du clic (après `check_station`, et seulement si la fenêtre est toujours une enclume) : plus de résultat calculé sur une enclume disparue ou hors de portée. Le budget d'XP (`Game::xp_budget`, illimité avant le jalon 9) est passé au calcul.
- **Face du coup** : le serveur refuse un `StartBreak` dont la face n'est pas vue (les yeux du côté de la face, la case devant elle non solide).
- **Fin d'une casse de zone** : zone = la plus petite entre celle du début et celle choisie maintenant ; seuls les blocs dont le temps propre est atteint partent (un bloc plus dur posé depuis reste). Pas d'usure pour un bloc instantané de la zone ; l'outil est calculé une fois pour toute la zone.
- **Cache des statistiques** (`upgrade::StatsCache`) : statistiques de la main et des pièces portées, refaites seulement quand l'objet ou ses métadonnées changent (l'usure n'y touche pas), côté serveur (poids à chaque tick, outil en main) et client (protection, prédiction, marteau). `max_durability` ne regarde que les briques d'utilisations (et rien sans métadonnées). Le contour du marteau calcule ses coins sans lister les cases (`area_bounds`).
- **Écran** : liste des améliorations défilante par rangées (molette, boutons « < » « > » quand elle déborde) ; aide courte, détail dans l'infobulle des cases vides ; infobulles d'améliorations limitées aux briques qui s'appliquent à l'objet, et aux objets dont les statistiques sont connues (`stats_known`). Code des listes de stations dans `screens/station_lists.rs`.
- **Convergence avec les modules de four** : `ModuleDef` (jalon 3b) reste à part pour l'instant (des pourcentages de temps, de combustible et de sortie d'un **bloc**, rangés dans des cases de l'entité de bloc). Avant le jalon 7 (améliorations des coffres et du sac partagées), les modules deviendront des améliorations de la famille du bloc avec des briques `Stat` sur des stats de station (`strata:cook_time`, `strata:fuel_value`, `strata:output`) : même non-cumul, mêmes textes ; seul le support (pile d'objet ou entité de bloc) diffère. À faire au début du jalon 7.

## D086 — Emplacements d'accessoires (v0.3, jalon 5)

- L'inventaire du joueur passe de 41 à **46 cases** : `ACCESSORIES = 41..46` (deux anneaux, une amulette, une ceinture, une cape, ordre de `EquipSlot::ACCESSORIES`). `EquipSlot` gagne `Ring`, `Amulet`, `Belt`, `Cloak` ; `EquipSlot::ARMOR` remplace `ALL`. Les bottes spéciales restent `Feet`.
- **Migration** : une sauvegarde à 41 cases est complétée par `PlayerInventory::normalize` (cases vides) ; `sanitize` sort d'une case d'accessoire ce qui n'y va pas. Pas de numéro de version de format nécessaire.
- Écran : rangée de cinq cases sous les boutons (le panneau doit rester ≤ 240 unités de haut pour l'échelle 3 en 720p) ; la case vide dit ce qu'elle attend dans son infobulle ; l'étiquette « Main secondaire » passe sous la case. Maj-clic envoie une pièce dans la première case portée libre qui l'accepte.

## D087 — Un seul calcul de ce qui est porté, non-cumul, ensembles (v0.3, jalon 5)

- `worn::worn_stats(pièces, objets, règles)` (gardé avec la mobilité qui en découle dans `WornCache`, par joueur côté serveur et dans `ClientInventory`, et refait seulement quand une case portée change : objet, données ou état cassé) : protection et poids des pièces (améliorations comprises, via le cache `StatsCache` côté serveur et client), puis **briques** portées : `worn` de chaque objet, statistiques « extra » de ses améliorations (lues comme des ajouts), bonus d'ensemble atteints. `gear::worn_protection` et `worn_burden` disparaissent.
- **Non-cumul** : `upgrade::strongest_bricks` garde une brique par sorte (même stat, même opération), la plus forte, quelle que soit sa source : deux anneaux identiques comptent une fois, deux pièces qui donnent la même stat ne s'additionnent pas. Une pièce cassée ne donne ni protection, ni briques, ni pièce d'ensemble (son poids compte toujours).
- **Ensembles** (`sets/<nom>.ron`) : liste de pièces (chaque objet différent compte une fois), bonus par nombre de pièces ; le plus grand atteint compte seul (il répète ce qu'il garde des précédents), comme les niveaux d'amélioration. Huit ensembles artisanaux par matériau et poids. Les ensembles de boss viendront dans les mêmes fichiers.
- Nouvelles stats (`item_stats/`) : `max_health`, `breath`, `insulation` (lues au jalon 8), `potion_slots` (potions), `air_jumps`, `dash`, `climb` (mobilité). Elles attendent dans `WornStats::values` ; `WornStat` nomme celles que le moteur lit.
- Infobulle : ligne « Porté : … », puis pour chaque ensemble « x/4 pièces portées » et ses bonus, l'actif marqué. Wiki : lignes « Porté » et « Ensembles » de l'infoboîte, page mécanique « Accessoires, sets et mobilité » avec le tableau des ensembles et de la mobilité.

## D088 — Mobilité par l'équipement (v0.3, jalon 5)

- Dans la physique partagée (`physics::abilities`) : `MovementSettings::mobility` (calculée à chaque tick par le serveur depuis `worn_stats`, et par le client depuis sa copie de l'inventaire avec les mêmes packs) ; l'état (sauts en l'air utilisés, saut tenu, esquive en cours, recharge) vit dans `Body::abilities`, renvoyé par le serveur dans `PlayerState`, donc la prédiction rejoue juste.
- **Double saut** : nouvelle pression de Sauter en l'air ; rendu **seulement au sol** (grimper ne le rend pas), plafonné par `max_air_jumps` de `mobility.ron`. Une esquive s'arrête dans l'eau ou en vol. **Esquive** : `MoveInput::dash` (une pression, gardée jusqu'au tick suivant comme le double appui du vol), vitesse fixe pendant quelques ticks dans la direction voulue (devant soi à l'arrêt), puis recharge. **Escalade** : avancer contre un mur fait monter, accroupi on reste accroché. Ni dans l'eau ni en vol.
- Valeurs dans `mobility.ron` (racine du pack, le dernier gagne). Option de monde « Mobilité par l'équipement » (`WorldMeta::gear_mobility`, vrai par défaut, transmise au client dans `MovementSettings::gear_mobility`).
- Touche « Esquive » : F, et **bas de la croix** à la manette (bouton dédié ; la croix vers le bas ne fait plus reculer, le stick gauche le fait), remappable. `Welcome` met `body` et `movement` en `Box` (taille du message).

## D089 — Le joaillier, premier établi générique (v0.3, jalon 5)

- `StationDef::Bench(id)` (plus `Copy`) : quatre cases, une liste de recettes `bench_recipes/<nom>.ron` (`BenchRecipe(bench, ingredients: [(Item(..), n)…], result)`), dans l'ordre des identifiants. Choisir une recette (`InventoryRequest::ChooseCut`, partagé avec le tailleur de pierre) pose ses ingrédients depuis l'inventaire (`fill_bench`, rien ne change s'il manque quelque chose) ; on peut aussi les poser à la main dans n'importe quelle case ; le choix reste quand les cases changent. Le résultat se prend comme au craft (Maj-clic : autant que possible).
- Le jalon 6 fera forge, tannerie et métier à tisser avec le même établi (un bloc, un identifiant, des recettes) ; il pourra donner un nombre de cases par établi.
- Les ingrédients à objet nommé prennent leur case avant les tags ; un reste (seau…) reste dans la case vidée ou va à l'inventaire, comme au craft ; une quantité plus grande qu'une pile de l'objet est une erreur de pack. `crafting::can_lay` est la seule vérification « peut poser » (serveur pour `fill_bench`, client pour l'infobulle).
- Les recettes d'établi sont toutes connues pour l'instant : le jalon 13 branchera le savoir (comme `stats_known`).
- Les bottes de mobilité se font au joaillier en attendant l'armurier (jalon 6). La **laine** vient provisoirement de 4 fibres végétales, comme le cuir, jusqu'aux moutons (v0.4).


## D090 — Clics ordonnés avec les entrées, rejeu sur le terrain d'avant le clic (v0.3, correctif)

- Défaut : casser le bloc sous ses pieds « téléportait » le joueur un bloc plus bas. Le serveur cassait le bloc **à l'arrivée du clic**, alors que des entrées envoyées avant lui attendaient encore dans sa file : il faisait tomber le joueur plus tôt que le client. Le client, lui, rejouait ses entrées non confirmées **sur le monde prédit** (bloc déjà cassé), même celles d'avant le clic. Les deux écarts donnaient une correction vers le bas, appliquée d'un coup.
- Serveur : un clic retient la dernière entrée reçue avant lui (`Queued::after_input`) et ne passe qu'une fois cette entrée appliquée ; le tick s'arrête juste après elle pour que le clic passe avant l'entrée suivante, comme chez le client. Sans entrée en attente, rien ne change (clic immédiat).
- Client : chaque case prédite retient la dernière entrée envoyée avant le clic ; au rejeu, une entrée antérieure voit le bloc du serveur (`BlockPredictions::block_before`). Vaut pour la casse (créatif et survie) comme pour la pose (pilier sous soi).
- Une petite correction (< 2 blocs) ne saute plus à l'écran : l'écart s'efface en ~0,1 s ; au-delà, c'est une téléportation, appliquée d'un coup.

## D091 — Stations spécialisées : forge, tannerie, métier à tisser (v0.3, jalon 6)

- **Une station par matériau** : la forge fait les anneaux et écailles, toutes les armures de métal et de diamant (mailles, plates, écailles) et les bottes de mobilité (l'« armurier » de D089) ; la tannerie le cuir et l'armure de cuir ; le métier à tisser le tissu, la laine, les vêtements de tissu et la cape de laine (quittent le joaillier, qui garde anneaux, amulette, ceintures). Leurs anciennes recettes de grille sont supprimées : aucune armure ne se fait plus à l'établi. Les outils et armes restent à l'établi (coûts de Minecraft), l'amélioration et la réparation à l'enclume, la fonte aux fours.
- Mêmes établis génériques que le joaillier (`Bench`, `bench_recipes/`), mêmes quantités que les formes de Minecraft (casque 5, plastron 8, jambières 7, bottes 4).
- **Lingots à la forge** : 4 minerais (tag du métal, fer, or, cuivre) + 1 charbon → 5 lingots, instantané ; le four donne 1 lingot par minerai en 10 s et 8 cuissons par charbon. Avantage modéré (+25 %, sans attente) payé en charbon (1 pour 5 lingots) et en travail manuel : le four reste la voie automatisable.
- **Charbon de la forge** : une pièce de métal (anneaux compris) prend un `Tag("strata:coals")` comme ingrédient ; pas de jauge de chaleur ni d'entité de bloc. Anneaux : 2 lingots + 1 charbon → 4 (au lieu de 1 → 2) pour que le charbon reste léger ; écailles de diamant : 1 diamant → 2, sans charbon (taille).
- **Recettes des stations** à l'établi : forge (3 lingots de fer, four, 5 galets ; à apprendre), tannerie (4 bâtons, 1 boue, 3 planches) et métier à tisser (3 bâtons, 3 fibres, 3 planches) **connues au départ**, comme les premières armures.
- Cuir (2 fibres + 1 boue) et laine (4 fibres) **restent provisoires** jusqu'aux animaux (v0.4), mais déjà à leur station : il suffira de changer les ingrédients pour des peaux.
- **Anciens mondes** : une recette sauvegardée inconnue qui porte le nom d'une recette d'établi (les armures, anneaux, cuir, tissu… gardent leur identifiant) donne une fois le bloc de cet établi et apprend sa recette (`Game::adopt_moved_recipes`, au chargement) ; elle quitte alors la liste des recettes inconnues, donc le cadeau ne revient pas. Les autres restent gardées pour leur pack.
- Infobulle « Fabriqué à : <station> » (`gear-made-at`) sur tout objet d'établi ; les recettes d'établi sont toutes connues, le jalon 13 y branchera le savoir.

## D092 — Un écran par établi : dispositions et couleur en pack (v0.3, jalon 6)

- `benches/<nom>.ron` : `Bench(layout, accent)` (`crafting::BenchStyle`, gardé dans `Benches::style`, `plain` et couleurs du thème sans fichier ; catégorie ajoutée à `remove.ron` ; un fichier qui ne nomme l'établi d'aucun bloc est une erreur). `layout: Option<String>` nomme un groupe `bench_layout_<layout>` de `assets/ui/inventory.ron` (format interne jusqu'à la v1.1) : le client le vérifie au chargement (`UiAssets::check_bench_layouts`) et, s'il manque, l'établi prend `plain` avec une erreur de pack. Ainsi une disposition nouvelle ne demande qu'un groupe dans l'écran, pas de code. Les identifiants des éléments sont les mêmes dans toutes les dispositions ; un test vérifie que chacune (celles du pack et celles de l'écran) a cases, liste 5×3, résultat, boutons de défilement et aide.
- Nouvel élément d'interface `Band` (bande biseautée de la couleur donnée par le modèle, `ScreenModel::color`) : bandeau de titre et surface de travail aux couleurs de l'établi.
- Aide propre : traduction `bench-<espace>-<nom>` suivie de la phrase commune `ui-bench-choose` si elle existe, sinon `ui-bench-help` ; « Ingrédients manquants » quand le choix ne peut pas se faire.
- **Liste qui défile** par rangées (5 × 3 visibles ; boutons « < » « > » et molette, comme l'enclume) : la forge a 32 recettes. Les indices restent ceux du serveur.
- `SlotsModel::furnace_info` passe dans `station_lists.rs` (taille de `slots.rs`). Wiki : page mécanique « Stations de travail » (tableau de toutes les stations, fours compris, icônes de ce que fait chaque établi), pages des trois blocs ; « Fabriqué à un atelier » remplace « Au joaillier ».

## D093 — Un seul système d'améliorations : modules de four convertis (v0.3, jalon 7)

- **Deux supports, un moteur** : une amélioration (`upgrades/`) est soit appliquée à un objet à l'enclume (métadonnées de la pile, D081), soit **un objet posé dans une case d'amélioration d'un bloc** (champ d'objet `upgrade: Some("strata:…")`, niveau 1, objet non empilable). `LevelDef.material` devient facultatif : une amélioration sans matériau n'est jamais proposée à l'enclume. `Upgrades::fits_slot` (famille, `applies_to` par tags sur l'objet du bloc, pas deux fois la même, `requires`/`excludes`) et `Upgrades::slotted_effects` (briques, la plus forte de chaque sorte) servent aux fours, aux coffres et au futur sac à dos.
- **Modules de four** : `ModuleDef` disparaît ; vitesse, économie et double sortie sont `upgrades/furnace_{speed,economy,output}.ron` (famille `strata:furnace`, tag `strata:furnaces`), briques `Stat` sur trois stats de pack `strata:cook_time`, `strata:fuel_value` (en %, depuis 100) et `strata:output` (depuis 1), lues par `FurnaceStats::new`. `FurnaceTier` gagne `upgrade_family`. Les objets gardent leurs identifiants (`strata:speed_module`…).
- **Non-cumul affiné** (revue J7a) : seules les briques qui **augmentent** une stat (valeur positive) ont une sorte : de deux gains de même stat et même opération, seul le plus fort compte. Les briques qui la **baissent** (coûts, ou poids allégé) **s'additionnent toujours**. Vitesse + double sortie : temps 75 % × 125 %, cuissons par combustible 80 % × 50 % = 40 % (comme au jalon 3b). Sans effet sur les améliorations d'objets existantes (une seule brique négative, l'allègement, qui ne se pose qu'une fois).
- **Cases d'amélioration à part** : `BlockEntity.upgrades` (sauvegardé dans `block_entities/`, champ `upgrades`, défaut vide). La fenêtre montre les cases du bloc bout à bout puis les améliorations (`OpenedContainer.upgrades_at`, protocole 12). **Migration** : un four sauvegardé avec ses modules après sa sortie (`slots` > 3, `upgrades` vide) les retrouve dans ses cases d'amélioration au chargement ; aucun changement de `FORMAT_VERSION`.

## D094 — Coffres et tonneaux par tier, kits sur place, coffre double (v0.3, jalon 7)

- **Pack** : `storage_tiers/<nom>.ron` `StorageTier(rows, upgrade_slots, upgrade_family)` (1 à 16 rangées, 8 cases au plus) ; champ de bloc `container: Some(Container(joins, upgradable: Some(Upgradable(family, tier))))`, les rangées viennent alors du tier. Valeurs d'`equilibrage.md` : bois 27 / 0, fer 45 / 1, or 63 / 2, diamant 81 / 3. Le coffre et le tonneau existants deviennent le tier bois (aucune migration : mêmes 27 cases). Textures des tiers par recoloration du cadre et du loquet (bordure de fer, d'or, de diamant).
- **Kits** : `Kit(on: Storage | Furnace, from, to)` (défaut `Furnace`) ; `BlockRules::upgraded_by` trouve le bloc de la même famille au tier visé. Contenu et améliorations gardés, cases agrandies (un pack qui réduit un tier jette le surplus au sol).
- **Coffre double** : ses deux moitiés montent **ensemble**, avec **deux kits** (un par bloc) ; sinon message et rien ne change. Un kit qui **séparerait une paire** (un coffre voisin du tier visé prendrait une moitié, ou un coffre double voisin perdrait la sienne) est refusé (`would_part_a_pair`, la jonction est recalculée sur le monde « après » sans le modifier). Dépôt rapide, aimant, compression et tri d'un coffre double travaillent sur ses deux moitiés ensemble (`halves_at`, `with_storage`). Deux coffres de tiers différents ne se joignent pas, donc un coffre double a toujours un seul tier. Ses améliorations sont celles des **deux moitiés**, qui comptent pour tout le coffre (fenêtre : cases A, cases B, améliorations A, améliorations B) ; casser une moitié jette ses cases et ses améliorations.
- **Contenu ajouté** : coffres et tonneaux de fer, d'or, de diamant ; kits de rangement ; pépites de fer, d'or, de cuivre ; blocs de fer, d'or, de cuivre, de diamant (et leurs recettes dans les deux sens).

## D095 — Améliorations de rangement : tri, filtre, compression, destruction, aimant (v0.3, jalon 7)

- **Briques** de comportement dans `Effect` : `Sort`, `Filter`, `Compress`, `Void`, `Magnet(radius, period)` (rayon borné à 16) ; textes `upgrade-effect-*`. Lues ensemble par `storage::Upkeep`.
- **Quand** : la **destruction** ne prend que ce qui **entre de soi-même** (Maj-clic depuis l'inventaire, dépôt rapide, aimant), au moment où ça entre, et jamais ce qui était déjà rangé (ni à la pose d'un filtre, ni à la fermeture, ni ce qu'on déplace ou pose à la main) : `destroy_entered` compare le rangement avant et après, par objet, et ne retire que la hausse ; la compression suit chaque entrée, clics compris ; **tri** à la fermeture de l'écran et après une entrée automatique, jamais écran ouvert (les piles ne sautent pas sous le pointeur). Compression par recettes en pack `compression/<nom>.ron` `Compression(from, to, count: 9)`, en chaîne (pépites → lingots → blocs), seulement des piles sans usure ni métadonnées, et seulement s'il y a la place.
- **Filtre** : neuf cases et un mode rangés dans les métadonnées de l'objet d'amélioration (`strata:filter`, `strata:filter_deny`). Le filtre d'une amélioration de **filtre** régit Maj-clic, dépôt rapide et aimant (à la main, tout se pose) ; celui de **destruction** désigne ce qui est détruit. **Un filtre vide ne fait rien** (tout entre, rien n'est détruit) : impossible de perdre des objets par mégarde. `InventoryRequest::SetFilter { slot, cell, item }` (sans case : changer de mode), validé par le serveur.
- **Deux filtres** (coffre double) : un objet n'entre que si **tous** les filtres le laissent passer ; il est détruit si **un** filtre de destruction le désigne.
- **Aimant** : seuls les rangements qui en ont un sont listés (`Game::magnets`, refait quand leurs cases d'amélioration changent, au chargement, à la casse) ; chacun travaille à sa période, décalée par sa position (`(tick + hash(pos))` multiple de la période) pour ne pas tous tomber sur le même tick, colonne chargée ; les objets au sol sont rangés une fois par tick utile dans des cases de 8 blocs, et chaque aimant ne regarde que les cases qu'il touche ; une seule ouverture du rangement par aimant et par passage ; et respecte le délai de ramassage d'un objet lancé. **Option de monde « Aimants »** (`WorldMeta::storage_magnets`, défaut oui, bouton de l'écran de création).
- **Automatisation** (entonnoir, tapis, v0.8) : d'autres briques et d'autres fichiers sur la même famille `strata:storage`, que partagera le sac à dos (J7b).

## D096 — Écran d'un grand rangement : défilement et panneau d'améliorations (v0.3, jalon 7)

- La grille du coffre montre **cinq** rangées, puis une étiquette « Inventaire » qui la sépare des cases du joueur ; au-delà, elle **défile** (molette sur la grille, boutons « Haut » / « Bas », et à la manette **tout seul** quand le focus sort de la grille par le haut ou le bas : `ScreenModel::scroll_position`). Position de défilement et filtre choisi remis à zéro à chaque ouverture et bornés au rangement montré. Hauteur de l'écran inchangée (720p et DS).
- **Panneau à droite** de la fenêtre (`window_upgrades`), affiché pour un rangement avec des cases d'amélioration ou plus de six rangées : cases d'amélioration (4 × 2), puis le filtre de l'amélioration choisie (bouton « Filtre suivant » s'il y en a plusieurs) : neuf cases (`SlotGrid`, donc cliquables vides et atteignables à la manette), mode en un mot (« Accepte » / « Refuse », détail dans l'infobulle), aide courte. Les panneaux `window…` comptent dans la fenêtre : y cliquer ne jette pas l'objet tenu.
- L'infobulle d'un objet d'amélioration dit ce qu'il fait une fois posé (`upgrade-item-line`) ; wiki : page mécanique « Rangement » (tableau des tiers généré), pages des nouveaux blocs, tableau des améliorations (l'objet tient lieu de matériau).
- **Revue** : modules de four comptés une fois par amélioration (deux exemplaires d'un même module ne s'additionnent jamais) ; cycles de compression refusés au chargement (`a → b → a`) ; l'écran d'un four ouvert reçoit toujours ses cases d'amélioration avec son contenu.
- **Tests** : `core/storage/tests.rs` (tiers et dispositions, filtre, destruction de ce qui entre seulement, deux filtres, compression en chaîne et sans place, tri seulement fermé, cases d'amélioration et Maj-clic filtré), `server/game/storage_tests.rs` (kit sur un coffre double avec contenu et améliorations gardés, mauvais kit, une seule fois la même amélioration, tri à la fermeture, filtre, compression, destruction, aimant et option de monde, casse = améliorations au sol), `server/game/storage_rule_tests.rs` (destruction sans toucher au stock, four ouvert qui cuit, filtre d'une moitié pour le dépôt rapide, kit qui séparerait une paire), `server/persistence_storage_tests.rs` (migration des modules de four, y compris depuis un vrai fichier RON ancien sans `upgrades`, coffre amélioré avec filtre rechargé), `core/storage/load.rs` (cycles), `core/cooking/tests.rs` (modules en briques). Captures `screenshots/v0.3-strongroom-{ultra,ds}.png`, `v0.3-storage-upgrades-ui.png` (et `-en`, `-lol`, `-ds`), `v0.3-storage-filter-tip-lol-ui.png`, `v0.3-storage-scrolled-ui.png`.

## D097 — Sacs à dos : contenu dans l'objet, case du dos, posés comme un bloc (v0.3, jalon 7)

- **Contenu dans les données de l'objet** : `DataValue::Stacks` (nouvelle variante) range les cases (`strata:bag_storage`), les améliorations (`strata:bag_upgrades`) et le réservoir (`strata:tank` = seau plein + nombre) ; un sac vide n'a aucune donnée. Le contenu suit donc l'objet partout (inventaire, coffre, sol, mort au J10) : **aucune copie possible**, rien à synchroniser. Écarté : un registre de sacs par identifiant unique côté serveur (copie d'objet en créatif = deux sacs partageant un contenu, nettoyage des contenus orphelins). Sauvegarde : `SavedData`/`SavedValue` (même écriture RON que `ItemData`, anciens mondes lus tels quels) enregistre les piles portées **par identifiant**, comme les autres piles. Réseau : postcard, protocole 13.
- **Case du dos** : emplacement dédié `BACK` = 46 (`PLAYER_SLOTS` = 47, `EquipSlot::Back`), à côté de la main secondaire ; un ancien inventaire de 46 cases la reçoit vide. Écartée : la case cape (on perdrait cape ou sac). Maj-clic y porte un sac. Le sac marche aussi dans la barre rapide, l'inventaire et la main secondaire (ramassage, bourses, aimant).
- **Ouvrir** : touche `Backpack` (B, croix haut à la manette, qui ne servait qu'à avancer) pour le sac porté ; clic droit en main ; `InventoryRequest::OpenBag(case)`. La fenêtre (`OpenWindow.carried`, `bag`) relit le contenu de l'objet à chaque clic et l'y réécrit ; pendant le clic, le contenu est **retiré** de l'objet (jamais deux exemplaires). La case du sac ouvert est **épinglée** : clic, échange par touche, jet, pose créative refusés ; tri et dépôt rapide la traitent comme verrouillée.
- **Posé** : accroupi + clic droit ; un bloc conteneur sans objet (`placed_<tier>_backpack`, famille `strata:backpack`) reçoit le contenu dans son entité, marquée `strata:bag` (l'objet à rendre). Le sac quitte la main **même en créatif** (déplacé, pas copié). Casse, feu, liquide, remplacement : l'entité redevient l'objet sac avec tout son contenu (`bag_taken_up`), jamais éparpillé ; le bloc n'est pas inflammable ; pas d'explosions avant la v0.4 (le même chemin s'appliquera). Rendu : cube aux textures de sac (pas de modèle plus petit sans formes de blocs) ; **non visible sur le joueur** faute de modèle à la 3e personne (D076).
- **Tiers** : `storage_tiers/backpack_*` (cuir 27/1, fer 45/2, or 63/3, diamant 81/4) via le bloc posé (`Bag(placed)`) ; un kit `Kit(on: Storage, from: "strata:backpack_leather", …)` sur le sac **posé** le monte en gardant tout (la marque suit le nouveau tier). Aucune recette ne consomme un sac (son contenu serait perdu).
- **Pas de sac dans un sac** : `Bags::admits` refuse tout sac (sac à dos ou bourse) dans un sac, à la main, au Maj-clic, au dépôt rapide, au ramassage et à l'aimant d'un sac posé ; `CreativeSet` refuse une pile qui en contient un. Imbrication interdite plutôt que limitée : rien à compter, aucune récursion.

## D098 — Améliorations de sac, bourses et sacoches (v0.3, jalon 7)

- **Même système** que les coffres : famille `strata:storage`, tag `strata:backpacks` ajouté à tri, filtre, compression, destruction, aimant. Nouvelles briques : `Pickup` (ramassage d'abord dans le sac, à travers son filtre ; destruction et compression s'appliquent), `Feed` (lue dans `Upkeep::feed`, **branchée au J8** avec la faim), `Crafting` (grille 3×3 sans station prêtée à l'écran du sac tant qu'il est ouvert, rendue à la fermeture ou au retrait de l'amélioration), `Tank(buckets)` (borné à 64 ; un seau plein tenu s'y vide, un seau vide s'y remplit, `InventoryRequest::Tank`, `ServerMessage::Tank` ; un seul liquide à la fois ; retirer l'amélioration garde le liquide, inaccessible jusqu'à son retour).
- **Aimant d'un sac** : attire vers le joueur (ramassage normal) ; seul le plus fort compte ; option de monde « Aimants ». Coût : une lecture des améliorations des seuls sacs portés par tick, rien sans sac.
- **Bourses et sacoches** : `Bag(slots: 9, accepts: Some(tag))`, sans amélioration ; au ramassage elles passent **avant** les sacs et l'inventaire (`pick_into_bags`). Tags `strata:seeds` (fleurs, champignons en attendant les graines), `strata:ores`, `strata:ammo` et `strata:potions` (vides jusqu'aux armes à distance et à l'alchimie, documenté dans l'infobulle).
- **Écran** : titre = nom du sac, grille qui défile comme un coffre, panneau d'améliorations à droite, panneau gauche (`window_bag`) avec la grille 3×3 et le réservoir (jauge, contenu, bouton « Seau tenu »). Infobulles : cases et emplacements, ce que prend une bourse, comment ouvrir/poser, ce que le sac contient.
- **Tests** : `core/bag/tests.rs` (dispositions, Maj-clic vers le dos, contenu écrit/relu, bourse, réservoir), `server/game/bag_tests.rs` (contenu dans l'objet, aucun sac dans un sac y compris en créatif, sac ouvert épinglé, poser/casser sans copie en survie et créatif, jet et « mort », bourses, ramassage filtré, aimant et option, kit sur sac posé, établi intégré, réservoir), `server/persistence_bag_tests.rs` (porté avec filtre et réservoir, posé, bourse dans un coffre ; piles portées écrites par nom), `protocol/messages_tests.rs`. Captures `screenshots/v0.3-backpacks-{ultra,ds}.png`, `v0.3-backpack-ui.png`, `v0.3-backpack-lol-ui.png`, `v0.3-backpack-worn-ui.png`.
- **Revue J7b** : un sac ouvert lit ses améliorations **avant** que son contenu ne quitte l'objet pour le clic (sinon filtre et destruction ne voyaient rien) ; un sac non vide au sol n'expire jamais et n'est jamais évincé par la limite d'objets au sol ; l'aimant des sacs est gardé en cache jusqu'au prochain changement d'inventaire, la période testée d'abord, les objets cherchés par cases (`DropCells`) ; le ramassage ne lit que les améliorations d'un sac tant qu'il n'est pas sûr d'y entrer ; `ServerMessage::Inventory` n'envoie qu'un **résumé** de chaque sac (`strata:bag_summary` : objets, améliorations), le contenu complet arrivant par l'écran du sac ; données des entités de bloc enregistrées en `SavedData` ; pose créative validée en profondeur (piles valides, pas de sac, tag, améliorations seulement en emplacement) ; une ancienne configuration de touches donne la croix haut au sac à dos si aucune action de jeu ne l'utilise. Le vrai test de mort avec un sac viendra au J10.

## D099 — Jauges de survie : composants ECS, règles en pack (v0.3, jalon 8a)

- **Composants** : `Health` (générique, réutilisable par les mobs v0.4 : points, maximum, invulnérabilité brève, suivi de chute), `Needs` (joueur : faim, saturation, épuisement, soif, endurance, souffle), `StatusEffects` ; trois `Storage` de l'ECS serveur (`healths`, `needs`, `effects`). Logique pure dans `core::survival`, testée sans serveur ; le serveur l'orchestre (`game/vitals.rs`).
- **Règles en pack** : `survival.ron` (valeurs façon Minecraft : 4 d'épuisement = 1 point, régénération à 18 de faim, faim et soif ne tuent jamais seules, plancher 1 PV), `damage_types/`, `status_effects/`, `consumables/<objet>.ron`, `fills/<objet>.ron`, `contacts/<bloc>.ron` (lave, feu ; toute la famille du bloc). Ces dossiers indexés par identifiant d'objet/bloc évitent d'ajouter des champs à `Item`. Un genre de dégâts inconnu d'un pack vaut des dégâts simples (sans armure, avec secousse).
- **Effort** compté pendant le mouvement partagé (`systems::track_effort` : sprint réel, sauts dont sauts en l'air, nage, esquive) et à la casse ; la soif prend 75 % de l'épuisement et baisse aussi avec le temps. **Soigner coûte de la faim mais pas de soif** (la soif n'a pas de saturation pour l'absorber ; constaté en jeu).
- **Endurance** : sprint, sauts, esquive (attaques au J10) ; à bout de souffle (`winded`), plus de sprint jusqu'à 25. **Armure lourde** : le maximum baisse de `Burden::stamina` (2,5 % / 5 % par pièce). Le sprint autorisé (`MovementSettings::can_sprint`, faim > 6 et pas à bout de souffle) est appliqué par la physique partagée ; le client l'apprend avec les jauges (petit écart possible à la limite, corrigé par la réconciliation).
- **Chute** : hauteur depuis le dernier point où l'on tombait à moins de 3 blocs/s (sommet d'un saut, escalade) ; annulée dans un liquide, en vol, en bateau. 1 PV par bloc au-delà de 3.
- **Options de monde** `WorldMeta::survival` (`SurvivalOptions` : faim, soif, endurance, vitesse 25-200 %), écran de création. **Créatif** : rien ne baisse, aucun dégât, barres masquées.
- **Pas encore de mort** : à 0 PV, évanouissement (`Game::faint`) → point d'apparition du monde, jauges pleines, inventaire gardé, `ServerMessage::Fainted`. Remplacé au J10.
- **Sauvegarde** : `PlayerData::vitals` (`SavedVitals`), bornée au chargement ; anciens mondes : jauges pleines.

## D100 — Dégâts, résistances et effets non cumulables (v0.3, jalon 8a)

- `Game::hurt(genre, montant)` : armure (`DamageType::armor`, 3 % par point depuis D155 (4 % au départ), 80 % au plus) puis résistance en % (`DamageType::resistance` = une stat ; valeur portée ou donnée par un effet, **la plus forte**), puis invulnérabilité de 10 ticks (un coup plus fort ne passe que pour la différence ; effets dans le temps, faim, soif et feu la traversent). `ServerMessage::Hurt` : éclair rouge (thème `hurt`), son, secousse de la vue (dessin seulement, la visée n'est pas touchée) ; réglages Interface « Secousse » (0-100 %, coupée par « Réduire les effets caméra ») et « Éclair rouge ».
- **Effets** (`StatusEffects`) : un effet n'est jamais présent deux fois ; redonné, le plus fort reste (à force égale, le plus long). Soin et dégâts périodiques, stats données (prêtes pour potions et sorts), fin dans l'eau (brûlure). Saignement : effet générique prêt pour les armes (J10). Usure de l'armure sous les coups : avec le combat (J10).

## D101 — Manger, boire, soigner ; eau salée ; nourrissage du sac (v0.3, jalon 8a)

- **Maintenir le clic droit** : `WorldAction::StartUse { item, slot }` / `StopUse` ; le serveur compte la durée (`Consumable::ticks`) et recommence tant que le bouton reste appuyé et que l'objet aide encore (rien n'est avalé repus ; soins et eau salée toujours). Le client montre une jauge sous le viseur et joue le son périodiquement. Reste en main : bol, bouteille vide ; gourde à 4 gorgées comptées dans les métadonnées (`strata:sips`).
- **Eau** : bouteille en verre et gourde en cuir se remplissent sur une source (`WorldAction::Fill`). **Salée** si le biome de la source est listé dans `survival.ron` (océans, plages) : boire donne soif ; purification par cuisson (fumoir ou four). **Boire à la source** : oui, accroupi main vide (`WorldAction::Drink`), une gorgée (+2, ou −1 en eau salée) — accroupi pour ne pas boire en voulant poser un bloc.
- **Nourriture** : baies (buissons sans faucille, 1/2), pommes (feuilles de chêne sans cisailles, 1/20), pomme cuite et champignon grillé (fumoir/four), bol et ragoût de champignons (soin à mi-force 10 s). Pain : avec les cultures ; viandes : avec les mobs (v0.4). Bandage (soin 6 PV / 6 s) et trousse de soin (14 PV / 7 s) arrêtent le saignement.
- **Nourrissage du sac** (`Upkeep::feed`) : toutes les secondes, un aliment d'un sac porté est mangé s'il ne serait pas gâché (sa valeur ≤ faim manquante) ; ni plats à bol, ni écran ouvert.
- **HUD** (`assets/ui/hud.ron`, tout déplaçable dans l'éditeur) : vie, endurance, mana (masquée ; option « Barre de mana vide ») en haut à gauche ; faim et soif au-dessus de la barre d'objets, souffle et emplacement **température** (J8b) au-dessus ; emplacement **expérience** (J9) juste au-dessus de la barre. Jauge `optional` (cachée sans valeur, visible dans l'éditeur), couleurs par barre dans `theme.ron`. Infobulles : ce que donne chaque aliment, boisson, soin ; où remplir.
- **Tests** : `core/survival/tests.rs`, `server/game/vitals_tests.rs` (faim/régénération, endurance et armure lourde, chute et armure, noyade, lave, feu, suffocation, faim et soif, invulnérabilité, résistance par effet, évanouissement, manger et bol, bandage et non-cumul, bouteilles et purification, gourde et boire à la source, créatif, options), `server/game/bag_upkeep_tests.rs` (nourrissage ; `bag_tests.rs` scindé), `server/persistence_vitals_tests.rs`, `protocol/messages_tests.rs`, `client/screens/hud.rs`. Captures `screenshots/v0.3-vitals-{ultra,ds}.png`, `v0.3-vitals-inventory-ui.png`.
- **Revue J8a** : contacts à leur rythme (`Contact::every`, 10 ticks par défaut : lave 4 PV / 0,5 s, feu 1 PV / 0,5 s), seule la brûlure (genre `strata:burning`) traverse l'invulnérabilité ; genres moteur (chute, faim, soif, noyade, suffocation, brûlure) exigés dès qu'un pack définit des genres de dégâts ; réduction en fonction libre `survival::take_hit` (armure, résistance portée ou d'effet — la plus forte —, invulnérabilité) et `Game::hurt(entité, …)`, jauges et effets parcourus par entité vivante (prêts pour les mobs) ; jauge et sons d'usage pilotés par l'état du serveur (`VitalsView::using`, ticks restants par pas de 5) ; endurance envoyée par pas de 5 ; point d'apparition calculé une fois et gardé dans `WorldMeta::spawn` (anciens mondes : à la prochaine ouverture) ; évanouissement : écrans fermés, effort et chute oubliés ; soins consommés seulement si blessé ou atteint d'un effet qu'ils arrêtent ; gorgées refusées sur un objet empilable ; en créatif, remplir donne l'objet rempli sans user la bouteille ; boire à la source seulement main vraiment vide ; `Exertion::attacks` retiré jusqu'au combat (J10) ; `game/player.rs`, `vitals_view.rs`, `vitals_save.rs`, `consume_tests.rs`, `options/lists.rs` séparés pour la taille des modules.

## D102 — Température par contributions nommées (v0.3, jalon 8b)

- **Modèle** : température ressentie en °C = somme de contributions nommées (`Contribution { name, degrees }`) : `biome` (jour), `night` ((nuit − jour) × (1 − lumière du jour, `DayCycle::daylight`)), `dimension`, `altitude`, `shelter`, `water`, `heat`, contributions en plus (`Surroundings::extra`), puis `clothing`. Calcul pur dans `core::survival::temperature`, sans monde : le serveur remplit `Surroundings` ; tout corps (joueur, mobs plus tard) a un composant `BodyTemperature` (ECS `temperatures`). Point d'extension documenté pour la météo, les saisons (v0.5), les dimensions extrêmes (`dimensions` de `temperature.ron`, v0.10), les sorts et potions (stats d'effets).
- **Biomes** : table `biomes` (jour, nuit) dans `temperature.ron` plutôt qu'une conversion de la valeur de climat de la génération : lisible, réglable par biome (désert brûlant le jour, froid la nuit), et le serveur ne connaît que l'identifiant du biome (`Game::biomes`). Un test vérifie que chaque biome du pack a sa ligne ; biome inconnu : `default_biome`.
- **Sources de chaleur** (`heat_sources/`) : liste de blocs ou tag d'objets (`strata:furnaces`), force et portée (≤ 8), `lit` pour les variantes allumées seulement ; **seule la plus forte compte** (non-cumul, et pas d'abus de torches). Recherche dans un cube de la plus grande portée du pack (13³ blocs avec la lave), une fois par seconde.
- **Vêtements** : chaque point de `strata:insulation` (froid) ou `strata:heat_insulation` (chaud) rapproche de 3 °C du confort (milieu de la zone agréable) **sans le dépasser** ; la laine au chaud ajoute la moitié de sa chaleur (on l'enlève au désert). Valeur portée ou donnée par un effet : la plus forte (`survival::resistance`).
- **Lissage** : exponentiel par le temps (constante 20 s), première mesure prise telle quelle (`felt: None`) ; humidité 0 → 1 dans l'eau, séchage en 60 s (×3 près d'une source de chaleur).
- **Effets** : `Strain` par zone (vitesse, épuisement de faim et de soif par tick, reprise d'endurance) passé à `NeedsContext::strain` et à `MovementSettings::speed` (serveur ; le client prédit avec `VitalsView::slowness`) ; dégâts `strata:freezing` (résistance `strata:cold_resistance`, nouvelle stat) et `strata:overheating` (résistance au feu) toutes les 4 s, sans plancher (on peut s'évanouir).
- **Réglages** : option de monde `SurvivalOptions::temperature` (création du monde, bouton « Température ») ; rien n'est calculé si elle est coupée ni en créatif. Option Interface « Givre et chaleur sur les bords ». Sauvegarde : `SavedVitals::temperature` (température et humidité, bornées au chargement). Protocole 15 (`VitalsView::temperature`, `slowness`).
- **HUD** : `Gauge` gagne `segments` (échelle colorée par tronçons du thème + repère) dans un module `ui/widgets/gauge.rs` (sorti de `controls.rs`) ; un tronçon par zone (1/6, 1/6, 2/6, 1/6, 1/6) ; ligne « Froid 3 °C » loin du confort ou mouillé ; conseil traduit pendant 8 s quand la zone empire (en haut de l'écran, retour à la ligne) ; bords givrés ou chauds qui apparaissent en 1,5 s (thème `frost`, `heat`).
- **Feu de camp** : bloc croisé, lumière 15, chaleur +14 sur 6 blocs, contact 1 PV / 0,5 s sans brûlure ; recette 3 bûches + 3 bâtons + charbon (à découvrir). Cuisson simple sur le feu de camp : reportée (camp de départ, J14, ou plus tard).
- **Alternatives écartées** : température par la valeur de climat de la génération (pas lisible ni réglable) ; somme des sources de chaleur (torches empilées) ; effets du froid et du chaud par effets de statut (aurait mélangé une jauge continue et des effets à durée) ; calcul à chaque tick (inutile, coûteux).
- **Tests** : `core/survival/temperature/tests.rs` (biome et biome inconnu, tous les biomes du pack, nuit et abri, altitude, eau et séchage, sources de chaleur et four allumé seulement, vêtements vers le confort et laine au chaud, contributions en plus et dimension, lissage, zones et dégâts, échelle, sauvegarde bornée, règles cassées), `server/game/temperature_tests.rs` (biome et nuit, lissage, froid : vitesse, faim, gel ; chaud : soif, endurance ; feu et lave ; eau et séchage ; cape de laine ; résistance au gel par effet ; option coupée et créatif ; sauvegarde), `persistence_vitals_tests.rs`, `protocol/messages_tests.rs`, `client/screens/hud.rs`. Captures `screenshots/v0.3-temperature-{cold,hot}-{ultra,ds}.png`.
- **Revue J8b** :
  - **Coût de la chaleur** : `temperature::strongest_heat` (core, pur) parcourt les colonnes chargées par section et **saute toute section dont la palette ne contient aucune source** ; résultat gardé par corps (`HeatCache`, ECS `heat_caches`) tant qu'il reste dans la même case et qu'aucun bloc ne change à portée + 1 (`Game::forget_heat`, appelé avec les changements du tick ; tout oublié quand des colonnes arrivent). Banc criterion `temperature/heat_near_cold_cave` **93 ns** (grotte de pierre, tout sauté) et `heat_near_warm_room` **3,9 µs** (torches, four allumé, bassin de lave derrière un mur), une mesure par seconde et par corps (cloud).
  - **Mesure décalée** : chaque corps est mesuré quand `(tick + index de l'entité) % sample_every == 0` (pas toutes les entités au même tick).
  - **Murs** : la source retenue est vérifiée par un rayon (pas de ¼ de bloc) ; un bloc solide entre elle et le corps ne laisse passer que `walls` (0,25) de sa chaleur. Seule la source retenue est vérifiée (une autre source à découvert, plus faible, n'est pas recherchée : coût borné).
  - **Hystérésis** : `zones.margin` (0,5 °C) ; `TemperatureRules::zone_from(précédente, ressentie)` : on ne quitte une zone qu'à `margin` au-delà de ses bornes. La zone est gardée dans `BodyTemperature` (non sauvegardée) et envoyée au client (`TemperatureView::zone`), qui n'en recalcule pas.
  - **Vitesse** : une seule fonction `Game::movement_speed` (armure lourde × froid) pour le mouvement du serveur et `VitalsView::speed` (prédiction du client ; sans message, le client prend la charge de l'armure).
  - **Contributions** : noms constants (`PartName::Engine("biome")`… ou `PartName::Named(&id)` pour `extra`), `Surroundings` emprunte biome, dimension et contributions en plus ; `temperature::target` additionne sans rien allouer (serveur), `contributions` liste les parts. `BodyTemperature::target` retiré.
  - **Vêtements négatifs** (malédiction future) : appliqués tels quels, ils éloignent du confort (même sans effet qui donne la stat).
  - **Affichage** : degrés entiers (pas de « −0 °C ») ; force des bords (`edges_straining` 0,45, `edges_harmful` 1) et durée du conseil (8 s) dans `theme.ron` (`temperature`) ; « Réduire les effets caméra » divise les bords par deux ; clés Fluent pour les degrés, bornes et chaleur du wiki ; erreurs de `temperature.ron` avec le vrai chemin du pack.
  - **Feu de camp éteint** : `strata:unlit_campfire` (ni chaleur, ni lumière, ni contact ; rend un feu de camp). Une **pelle** l'éteint par `worked` (les pelles ont maintenant l'action `Work`) ; le **briquet** le rallume : une entrée `worked` peut nommer le feu qu'un objet allume (`"strata:fire"`), vérifié au chargement (`MiningRules::lit`). L'eau ne l'éteint pas (le feu de camp n'est pas remplaçable par un liquide) : à revoir avec la cuisson (J14).

## D103 — Windows en un exe : fichiers du jeu intégrés, CRT statique, repli Direct3D 12 (tâche intercalée v0.3)

- **Système de fichiers virtuel** (`core::vfs`) : un montage nommé (`vfs::mount("assets", …)`) empile des couches, la première gagnant ; un fichier d'une couche haute cache le même fichier plus bas, les dossiers sont fusionnés. Ses fichiers ont des chemins virtuels sous `<assets>` ; tout autre chemin est lu sur le disque tel quel, donc tests, bancs, wikigen et packs de ressources (dossier de données) ne changent pas. Tout le code qui lit des fichiers de jeu passe par `vfs::{read, read_to_string, open, is_file, is_dir, read_dir}` (packs, traductions, polices, PNG, musique et enregistrements, scènes, scènes de banc).
- **Ordre** : `packs/` à côté de l'exécutable (mods, monté sur `packs/`, prioritaire, **surcharge fichier par fichier** : `packs/strata/blocks/stone.ron` remplace un seul fichier du pack de base, `packs/monmod/` ajoute un pack), puis `assets/` sur le disque s'il est trouvé, **sinon** les fichiers intégrés. Sans fichiers intégrés (debug par défaut, `--no-default-features`) : `assets/` à côté de l'exe, dans le dossier courant ou à la racine du dépôt (debug) ; `cargo run` et le rechargement à chaud lisent le disque. Avec fichiers intégrés, le dossier courant est ignoré et `assets/` à côté de l'exe n'est pris que s'il contient `version.txt` égal à `CARGO_PKG_VERSION` (sinon avertissement et fichiers intégrés) : un vieux dossier laissé par une ancienne installation ne masque pas les fichiers d'un exe plus récent. Fichiers et dossiers cachés (`.git`…) ignorés, `..` refusé dans toutes les couches. Un dossier `assets/` remplace les fichiers intégrés au lieu de s'y ajouter, pour qu'un fichier supprimé en développement ne revienne pas du binaire. Les mods sont relus à chaque rechargement des ressources.
- **Intégration** : `build.rs` maison dans `crates/app` (table triée `EmbeddedFile { path, bytes: include_bytes!(…) }`) plutôt que `include_dir` ou `rust-embed` : 60 lignes, aucune crate de plus, recherche dichotomique dans la table, et `rust-embed` lit le disque en debug (deux comportements à tester). Seul le binaire `strata` porte les fichiers (core, wikigen et tests ne grossissent pas). Fonction `embedded-assets` (par défaut) pour la désactiver ; en profil debug, rien n'est intégré sauf avec `STRATA_EMBED_ASSETS=1` (compilation rapide ; `scripts/verify.sh` et la CI le posent pour que les tests de l'intégré tournent, sous `cfg(embedded_assets)` posé par `build.rs`). Liens symboliques non suivis.
- **Taille et mémoire** : ~5,5 Mo de plus dans l'exécutable (1 180 fichiers RON, FTL, une police). Données statiques en lecture seule, mappées avec le binaire : `vfs::read` les **emprunte** (`Cow::Borrowed`), le RON est analysé sans copie, la musique est lue en flux (`AssetReader`, curseur sur la mémoire). Seule copie : le texte Fluent (`FluentResource` veut un `String`), transitoire. Aucun effet notable sur les 2 Go du DS.
- **CRT statique** : `.cargo/config.toml`, `+crt-static` pour `x86_64-pc-windows-msvc` : pas de redistribuable Visual C++ à installer. La variable `RUSTFLAGS` remplace ces drapeaux : le job Windows de `ci.yml` remet `+crt-static` dans la sienne ; le workflow de release ne la définit pas.
- **Direct3D 12 en repli** : fonctionnalité `dx12` de wgpu sur Windows seulement. `Gpu::open` (`render/backend.rs`) essaie chaque API de bout en bout (instance, surface, adaptateur compatible, appareil) : `WGPU_BACKEND` s'il est posé, sinon le réglage « API graphique » (Auto, Vulkan, Direct3D 12 ; lu au lancement, gardé par les préréglages) ou `--backend`. Auto = Vulkan puis DX12 sous Windows ; un appareil qui ne tourne que sur le processeur (Vulkan logiciel) est gardé en réserve et un DX12 matériel lui est préféré. Linux inchangé (Vulkan seul ; DX12 n'y est pas proposé). Ce qu'on utilise passe en DX12 : immédiats 32 octets (DX12 : 128), tableaux de textures (2 048 couches), horodatages facultatifs. Shaders traduits en HLSL par naga, compilés par DXC s'il est présent, sinon FXC (fourni par Windows, plus lent au premier lancement) ; pas de `static-dxc` (+20 Mo). **Non testé sur une vraie machine** : à vérifier par l'utilisateur avec `--backend dx12`.
- **Distribution** : `release.yml` publie `strata-windows.exe` (copie renommée de `strata.exe`, faite juste après la compilation) et le `.zip` (bloquant) ; le `.msi` (installation de cargo-wix comprise) est en `continue-on-error` avec un avertissement `::warning::` s'il manque. Les paquets (`.zip`, `.tar.gz`, AppImage, Flatpak, `.msi`) ne copient plus `assets/` : les fichiers sont dans l'exécutable. La CI compile et teste déjà sous `windows-latest` (job `check`) : pas de job de plus. Ici, `cargo clippy --target x86_64-pc-windows-gnu` passe (avec `gcc-mingw-w64` pour `ring`) ; la cible MSVC ne se vérifie pas sans le SDK Windows.
- **Alternatives écartées** : un dossier `assets/` à décompresser (pas « un exe ») ; archive zip intégrée (décompression, copies) ; tout fusionner disque + intégré (fichiers fantômes) ; instance Vulkan + DX12 ensemble (wgpu choisit l'adaptateur sans préférence de backend).
- **Tests** : `core/vfs/tests.rs` (intégré emprunté et listé, disque et intégré identiques, mods qui surchargent un fichier et ajoutent un pack, chemins ordinaires et montage inconnu, `..` et fichiers cachés refusés sur la couche mods et sur un montage complet), `app/paths_tests.rs` (sous `cfg(embedded_assets)` : tous les fichiers d'`assets/` intégrés et triés, pack de base complet chargé depuis l'intégré comme depuis le disque, `packs/` qui surcharge `pack.ron` de l'intégré ; toujours : `packs/` avant le disque, dossier disque qui remplace l'intégré, `version.txt`), `client/render/backend.rs` (ordre des API, `WGPU_BACKEND`).

## D104 — Expérience : points, niveaux, orbes, sources et enclume (v0.3, jalon 9)

- **Composant** `core::experience::Experience { points }` (ECS `Ecs::experiences`, réutilisable par d'autres corps) : seuls les **points totaux** sont stockés et sauvegardés (`PlayerData::experience`, défaut 0) ; niveau et remplissage de la barre s'en déduisent par la courbe. Ajouter des niveaux (commande, paiement) garde la part de barre déjà remplie, comme Minecraft.
- **Courbe en pack** (`experience.ron`, dernier pack qui l'a) : paliers `(from, base, per_level)`, passer de L à L+1 coûte `base + per_level × L` (au moins 1) ; valeurs de Minecraft (7 + 2L, puis 5L − 38 dès 16, 9L − 158 dès 31). Sommes par séries arithmétiques par palier, niveau par recherche dichotomique ; niveau maximal (10 000) réduit au chargement si le total dépasse `u32`. Le même fichier donne les valeurs d'orbes et ce que lâche la mort (7 par niveau, 100 au plus : `Experience::death_drop`, branché au jalon 10).
- **API unique, par entité** (`server/game/experience.rs`) : `Game::experience(entity)`, `set_experience(entity, …)`, `grant_xp(entity, points)` (directement), `can_pay_xp(entity, XpCost)` / `pay_xp(entity, XpCost)` (`#[must_use]`, rien n'est pris en cas d'échec) avec `XpCost::Levels | Points` ; `Game::spawn_xp(points, position)` et `spawn_xp_after(points, position, délai)` (en orbes ; sans entité d'orbe dans les packs, les points vont directement au joueur) ; la magie (v0.9) et les mobs (v0.4) passeront par là. **Créatif** : tout coût est payé sans rien prendre ; la barre est cachée (comme les jauges).
- **Coûts d'enclume = niveaux** (et non points), comme Minecraft : le champ `xp` des améliorations et de `anvil.ron` garde son nom. Le serveur vérifie avant de prendre le résultat ; refus → `Feedback` `feedback-anvil-too-expensive`, rien n'est pris. La note de l'écran affiche le prix en vert (`<c:good>`) ou en rouge (`<c:bad>`, avec les niveaux du joueur) : nouvelles encres du balisage `ui::rich` et couleurs `good`/`bad` du thème. Le client connaît son niveau par `VitalsView::experience` (`ExperienceView { level, progress, points }`, remplissage de 0 à 1).
- **Orbes** : entité de pack `entities/xp_orb.ron` (`xp_orb: Some(XpOrb(lifetime, attract_radius, attract_speed, pickup_radius, merge_radius, merge_period, max_count))`), stockage ECS `Ecs::orbs` (`XpOrb { points, body, age }`). Délai de ramassage par orbe (`pickup_delay`, pour ce que lâchera la mort) ; une orbe n'est attirée et prise que par un joueur **vivant**, et seulement si sa colonne est chargée. Physique des objets au sol (`step_item`), attirance façon Minecraft (`vitesse × (1 − d/rayon)²` vers les yeux, 8 blocs), ramassage au contact (0,5 bloc de la boîte du joueur), fusion par grille (cellules de `merge_radius`, voisines seulement, toutes les 20 ticks, la plus vieille absorbe), durée de vie 5 min. **Limite** `max_count` (256) : au-delà, les points rejoignent l'orbe la plus proche (aucun point perdu) ; les points d'un don sont découpés en orbes de valeurs Minecraft (1, 3, 7, 17… 2 477), 16 orbes au plus. Sauvegarde avec les entités de la dimension (`EntitiesData::orbs`). Côté client, coût réglable par la distance d'affichage des objets au sol (`item_distance`), qui s'applique aussi aux orbes.
- **Rendu** : petit cube texturé (`textures/xp_orb.ron`, rampe `experience`), qui tourne et flotte comme un objet au sol et **scintille** : la lumière de bloc du sommet oscille entre 10 et 15 (`ClientEntities::spawn_glowing`, choisi par le client si le type d'entité a `xp_orb`). Pas de nouveau pipeline (sprite face caméra écarté : le cube suffit à cette taille).
- **Sons** : `sounds/xp_pickup.ron` (tintement, hauteur variable) quand les points montent, `sounds/level_up.ron` à chaque niveau gagné ; joués par le client en comparant deux `VitalsView` (aucun message de plus).
- **Sources** : tables de butin `experience: Some(Experience(points: (min, max), conditions: []))` (charbon 0-2, diamant 3-7 ; fer, cuivre et or rien : leur XP vient du four), tirées seulement si le bloc est **récolté** (bon outil), pas en créatif, aussi pour chaque bloc d'une zone de marteau ; les `conditions` (celles du butin) accueilleront `Not(SilkTouch)`. **Fours** : l'XP stockée (D072) revient au joueur quand il **retire des résultats** de la sortie : les points entiers de sa part au prorata, la fraction restant dans le four ; vider la sortie donne le reste, arrondi (aucune XP créée en retirant un à un) ; un four **cassé** lâche son XP en orbes (D072 disait « perdue » : changé, comme Minecraft).
- **HUD** : jauge `experience` (déjà placée au J8 au-dessus de la barre d'objets) remplie par `ExperienceView::progress`, et étiquette `level` contre son bord gauche (`hud-level`), cachée au niveau 0 : texte double taille dans une boîte, couleur dédiée `bars.level` du thème (plus claire que la barre et que les prix), bord droit fixe quel que soit le nombre de chiffres (nouveaux champs de `Label` : `origin`, le point du texte posé sur l'ancre, et `color`, une couleur nommée du thème). Double taille dans tous les profils (pas de taille par profil dans les écrans RON), lisible en DS ; les deux sont éditables dans l'éditeur de HUD (valeurs d'exemple 70 %, niveau 7).
- **Commande** `/xp add|set <n> [levels|points]`, `/xp query` (triche : seulement là où les commandes sont permises) ; `add` accepte un négatif.
- **Tests** : courbe (valeurs de Minecraft, forme fermée au niveau 40), gains, pertes, plafonds, paiements et refus, découpage en orbes, fractions, mort (`core/experience/tests.rs`) ; tirage d'XP des tables (`loot_tests.rs`) ; minerai de diamant → orbes attirées puis ramassées, mauvais outil et créatif sans orbe, attraction selon la distance, fusion, expiration, limite, délai, joueur mort, repli sans entité d'orbe, four (part puis reste, 64 résultats retirés un à un sans XP créée, Maj-clic, double sortie : XP par cuisson), four cassé, enclume payante, refus avec message et prise ratée sans paiement, créatif gratuit (`server/game/experience_tests.rs`, `experience_furnace_tests.rs`) ; sauvegarde des points et des orbes (`persistence_vitals_tests.rs`) ; commande (`commands_tests.rs`) ; HUD, note d'enclume colorée, encres, scintillement (client). Captures `screenshots/v0.3-experience-orbs-{ultra,ds}.png` (scène `experience`), `v0.3-experience-hud-{ultra,ds}.png`, `v0.3-experience-anvil-ui.png` et `v0.3-experience-anvil-short-ui.png` (Xvfb).
- **Refus d'enclume** : le message `Feedback` ne s'affiche que dans la console (comme ceux des kits) ; l'écran le dit déjà en rouge (« 2 niveaux, vous en avez 1 »).

## D105 — Combat : coups chargés, critiques, recul, mannequin (v0.3, jalon 10)

- **Modèle Minecraft 1.9** : charge = ticks depuis le dernier coup ÷ (20 ÷ vitesse d'attaque) ; dégâts = `dégâts × (min_share + (1 − min_share) × charge²)`, ×`critical` si charge ≥ `critical_charge` et le joueur tombe (ni au sol, ni en vol). Fonctions pures `core::survival::combat` ; valeurs en pack (section `combat` de `survival.ron`, défauts si absente).
- **Validation serveur** : cible vivante (`Health`), portée yeux → boîte ≤ `reach` + 0,5, ligne de vue par lancer de rayon (blocs solides comme cubes pleins). Même file que les autres clics (`WorldAction::Attack`, limite d'actions). Le client garde la visée existante (rayon entités, les orbes ne bloquent plus la visée).
- **Arme** : stats de la pile tenue améliorations comprises (`held_stats`) ; sinon poing (`fist_damage`, `fist_speed`). Usure `weapon_wear` (1), `tool_wear` (2) pour un objet usable qui n'est pas une arme. Coût : `Exertion::attacks` → endurance `combat.stamina` et épuisement `combat.exhaustion`.
- **Armure usée sous les coups** : dégâts de types `armor: true` sur un joueur protégé → chaque pièce d'armure portée perd `max(1, ⌊dégâts ÷ wear_per_damage⌋)` utilisations (`armor.wear_per_damage`, 4).
- **Recul** : horizontal + vertical × charge × (1 − résistance) ; appliqué aux mannequins (seules cibles pour l'instant).
- **Mannequin** : entité de pack `dummy: Some(Dummy(health, heal_after, knockback_resistance))`, ECS `Ecs::dummies` + `healths` ; posé par `ItemAction::PlaceEntity` comme un bateau (tourné vers le joueur) ; physique d'objet au sol ; vie jamais sous 1, entière après `heal_after` ticks sans coup ; accroupi + coup (ou créatif) le démonte (l'objet revient en survie). Sauvegardé avec les entités (`Entities::dummies`). Le HUD affiche son nom, le dernier coup et le total (message `Struck`). La boucle des jauges ne traite plus que les corps avec `needs` (joueurs) : les mannequins ont leur propre tick.
- **Indicateur de recharge** : jauge `attack` sous le viseur, calculée côté client avec la même fonction `charge` ; réglage `controls.attack_indicator`.
- **Écarté** : dégâts des outils comme armes (Minecraft) — ici un outil sans `weapon` frappe comme un poing (les armes restent l'équipement du combat) ; saignement des armes (effet prêt, à brancher avec les armes qui le donneront).

## D106 — Mort, messages, lit, tombe, hardcore (v0.3, jalon 10)

- **Mort** (remplace `Game::faint`) : à 0 PV en survie, `Game::die` ferme la fenêtre (curseur et grille reviennent dans l'inventaire), descend du bateau, réveille, puis applique l'option de monde `WorldMeta::on_death` (`DeathItems::Drop | Tomb | Keep`, défaut `Drop`) ; message `Died(DeathView)` (clé du message, cause, score = points d'XP, position, sort des affaires, tombe, hardcore). Le joueur reste mort (`Game::dead`) : entrées vidées mais numérotées (la prédiction du client continue), clics refusés, requêtes d'inventaire ignorées, jauges figées ; `ClientMessage::Respawn` le ramène au lit ou au point d'apparition, jauges pleines. Une mort en cours est sauvegardée (`PlayerData::death`).
- **Lâcher** : toutes les cases (47, armure, accessoires, dos avec le sac entier), le curseur et la grille tombent autour du corps (vitesses aléatoires, délai de ramassage du pack) ; XP = `Experience::death_drop` en orbes avec délai, points remis à 0. Corps tombé dans le vide : affaires au niveau 1.
- **Garder** : rien ne bouge, l'XP reste (comme `keepInventory`). Le `/gamerule` viendra au J11 ; l'option est déjà à la création du monde.
- **Vide** : sous `void_below` (−32), dégâts `strata:void` (`void_damage` par tick, ignore l'invulnérabilité).
- **Messages** : `death_messages` (nombre de variantes) dans chaque `damage_types/*.ron`, génériques dans `survival.ron` ; clé `death-<espace>-<nom>-<n>` tirée au hasard par le serveur (`Rng` de la graine et du tick) ; affichés sur l'écran de mort et dans la console. Type `strata:attack` ajouté (coups, mobs plus tard). Humour léger, aucun nom propre.
- **Faim + soif ensemble** ne tuent plus (correctif) : le plancher de chacune est calculé sur la vie qui reste après l'autre.
- **Lit** : dossier de pack `beds/` (`Bed(foot, head)`, deux blocs `placement: Facing()`), `Content::beds` (moitiés par `BlockId`). Pose : la tête derrière le pied, refus si elle n'a pas la place ; une moitié qui disparaît (quelle qu'en soit la cause) emporte l'autre sans butin (`settle_beds`), la tête a une table qui rend le lit. Clic droit (`UseBlock`) : point de réapparition (`Game::bed`, sauvegardé), puis sommeil si `daylight ≤ sleep.max_daylight` et aucune créature vivante (ni joueur ni mannequin) à moins de `danger_radius` ; après `sleep.ticks`, `take_morning` → le serveur avance `day_time` au prochain `Moment::Day` (`DayCycle::next`). Un coup reçu ou un mouvement réveille ; message `Sleeping(bool)` (fondu au noir, couleur `theme.sleep`). Réapparition : à côté du lit ou dessus si la place existe ; lit absent ou obstrué → point d'apparition + message `bed-missing`, lit oublié ; lit dans une colonne non chargée → sur le lit.
- **Tombe** : bloc de pack nommé par `survival.ron` (`gravestone`), dureté −1, non inflammable, non remplaçable ; entité de bloc dont les cases gardent les **indices de l'inventaire** (47 + extras), propriétaire `strata:owner` (`"local"` ; le multijoueur v1.0 y mettra l'identifiant du joueur) et XP `strata:experience` (le `death_drop`). Case : la plus proche en montant (colonne puis anneaux de rayon 1 et 2), libre et sans liquide. Pas de place → on lâche. Le clic droit du propriétaire rend chaque pile à sa case si libre et acceptée, sinon dans l'inventaire, sinon au sol ; la tombe disparaît. Créatif : cassable (affaires au sol).
- **Hardcore** : option de monde (survie seulement) ; pas de réapparition, l'écran de mort ouvre les statistiques. Le reste du mode (monde verrouillé, etc.) au J11.
- **Messages** : `Notice(Feedback)` pour les lignes au-dessus de la barre d'objets (lit, tombe), aussi copiées dans la console.

## D107 — Statistiques (v0.3, jalon 10)

- `core::stats::Statistics` : `general` (valeur par statistique) et `per_kind` (par statistique puis par bloc ou objet), entiers (cm, ticks, dixièmes de PV), `saturating_add`. Sauvegardées dans `PlayerData::statistics` (défaut vide).
- Dossier de pack `statistics/` : `Statistic(unit: Count | Distance | Time | Health, per: Some(Block | Item), order)` : ce qu'affiche l'écran et dans quel ordre ; le moteur compte ses statistiques (`strata:*`) même si un pack ne les liste pas.
- Comptées : temps de jeu, morts, coups, dégâts infligés et subis, sauts, distances (à pied, en courant, accroupi, à la nage, en chute, en vol, en bateau, d'après le déplacement du tick et l'effort), nuits dormies, blocs minés et posés (par famille de bloc), objets fabriqués (par objet). `mob_kills` est listée, comptée en v0.4.
- Le client demande (`AskStatistics`) à l'ouverture de l'écran (menu pause, dernier onglet du journal, écran de mort) ; trois onglets (général, blocs, objets), liste défilante.
- **Tests** : `core/stats.rs`, `core/survival/combat.rs`, `core/sky/cycle.rs` (matin suivant) ; `server/game/{combat,death,bed,tomb,stats}_tests.rs`, `persistence_death_tests.rs` ; traductions (`translation_tests.rs` : messages de mort, statistiques) ; protocole. Captures `screenshots/v0.3-combat-{ultra,ds}.png` (scène `combat`), `v0.3-combat-dummy-*`, `v0.3-death-screen-*`, `v0.3-statistics-*`, `v0.3-pause-statistics-*` (Xvfb, ultra en français, DS en anglais).
- **Revue du J10** : un joueur mort ne ramasse rien (objets, orbes, aimant de sac), même rechargé sur l'écran de mort ; le lit garde sa dimension (`PlayerData::respawn_bed`), est oublié dès qu'une moitié disparaît, et un lit hors du monde chargé est vérifié à l'arrivée de sa colonne (le joueur attend dessus, puis va à côté ou au point d'apparition avec `bed-missing`) ; utiliser un lit est limité comme les autres clics et toute autre action réveille ; pas de tombe sans rien à garder (`death-nothing`), tombe cherchée autour à la même hauteur puis ±1 avant de monter, cassée en créatif elle rend son XP, accroupi on pose contre elle ; pas de critique dans un liquide ; un coup sans dégâts ne repousse ni n'use ; changer d'emplacement relance la recharge côté serveur et le client se recale sur `Struck` ; les distances ne comptent plus pendant la mort.

## D108 — Modes de jeu par joueur : survie, créatif, aventure, spectateur (v0.3, jalon 11a)

- `GameMode` gagne `Adventure` et `Spectator` ; ce qu'un mode permet est dit par des méthodes (`can_fly`, `invulnerable`, `is_creative`, `interacts`), plus de comparaisons `== Creative` éparpillées. Créatif et spectateur ne subissent rien et leurs jauges restent figées ; seul le créatif a les blocs sans compter, la casse immédiate et tout le savoir.
- **Par joueur** : `PlayerData::mode` (absent : le mode du monde). `WorldMeta::mode` devient le mode des nouveaux joueurs ; `/gamemode` ne le change plus. La liste des mondes montre ce mode par défaut.
- **Spectateur** : `MovementSettings::no_clip` dans la physique partagée (toujours en vol, aucun bloc solide), refus de tout clic (`Game::mode_allows`) et de toute requête d'inventaire, pas de ramassage (objets, orbes, aimant de sac), HUD réduit aux sous-titres et messages (`ScreenModel::hidden`, nouveau, pour masquer un élément de n'importe quel genre sans le mettre dans un groupe, ce qui casserait les positions de l'éditeur de HUD). « Invisible » : rien ne le cible encore (mobs en v0.4, joueurs en v1.0) ; le mode suffira à l'exclure.
- **Aventure** : deux tags d'objets de pack, `strata:adventure_breakable` et `strata:adventure_placeable` (additifs entre packs), lus par `core::content::AdventureRights` (bloc → son objet) côté serveur (`BlockRules::adventure`) et côté client (pas de prédiction ni de fissures à tort). Seaux et briquet refusés. Le marteau ne casse dans sa zone que les blocs permis. Les blocs utilisables (coffres, lits, établis) restent utilisables.
- Écarté : un dossier de pack dédié (`adventure.ron`) — les tags existent déjà, se cumulent entre packs et se documentent dans le wiki.

## D109 — `/gamerule` : registre de règles en deux tables (v0.3, jalon 11a)

- `protocol::gamerules::GAME_RULES` : nom et genre de valeurs (`Flag`, `Choice`, `Number { min, max, word }`), partagé avec le client pour la complétion et la validation du texte. `server::gamerules::FIELDS` : nom → `fn(&mut WorldMeta) -> &mut dyn RuleValue`. Un test vérifie que chaque règle a son champ. Pas de grand `match` : chaque type d'option implémente `RuleValue` (afficher, relire).
- Après une écriture, `gamerules::apply` repasse **toutes** les options au jeu (même fonction qu'à l'ouverture du monde) : pas d'oubli possible d'un réglage à reporter.
- Règles : faim, soif, endurance, température, chutes, vitesse des besoins, à la mort, à la mort hors de Terra, hardcore, monstres, aimants, durée des objets au sol (`default` = celle du pack, 0 = toujours), les cinq savoirs, mobilité, objets usés, cycle jour/nuit, fluides, feu. Noms en anglais `snake_case` (ce qu'on tape), valeurs `true`/`false` (`on`/`off` acceptés).
- La liste s'affiche trois règles par ligne : le journal de la console coupe désormais une réponse sur ses retours à la ligne.

## D110 — Options du monde à la création : page « Plus d'options » (v0.3, jalon 11a)

- La page principale garde ce qui se décide d'abord (nom, graine, bordure, mode, commandes, hardcore, à la mort, type de monde, génération) ; les 22 autres options passent sur une page « Plus d'options » en trois blocs (Survie, Monde, Savoir), qui tient dans 320 × 220.
- Mode par défaut à la création : **survie** (c'était créatif tant que la survie n'existait pas). Le bouton fait survie → créatif → aventure ; le spectateur ne se choisit pas à la création. Changer de mode remet « commandes » à sa valeur conseillée (autorisées en créatif seulement) et coupe le hardcore hors survie.
- Nouvelles options sauvegardées, défauts pour les anciens mondes : `fall_damage` (dans `SurvivalOptions`), `monsters` (actif en v0.4), `away_death` (`AwayDeath::Drop | Tomb`, actif en v0.10), `item_lifetime` (`Option<u32>` secondes), `discovery` (`Discovery { stats, spells, bestiary, lore }` ; les recettes gardent leur champ `discover_recipes` pour ne pas perdre le choix des mondes existants).
- Savoir : le serveur envoie ce qui reste à découvrir (`ServerMessage::Discovery`, tout connu en créatif) ; le client le garde dans `Gameplay::discovery`. Le jalon 13 branchera `Content::stats_known` dessus (`Discovery::stats_known`).

## D111 — Commandes autorisées, monde marqué, console à la manette (v0.3, jalon 11a)

- L'option « commandes » existait (`WorldMeta::commands`) ; elle est maintenant à l'écran de création. Une commande de triche **réussie** met `WorldMeta::commands_used` ; une commande refusée ou une simple lecture non triche (`/seed`, `/help`) ne marque pas. La liste des mondes dessine des icônes en pixels (`Badge` de `ListRow`) : cœur rouge (hardcore), cœur gris (hardcore terminé), invite dorée `>_` (commandes utilisées). Rien n'est bloqué.
- Manette : bouton « Commandes » du menu pause ; la console ouvre le clavier à l'écran (« OK » le ferme, A envoie, X le rouvre, B ferme). Le clavier passe avant la console dans la gestion des entrées.

## D112 — Hardcore verrouillé (v0.3, jalon 11a)

- À la mort en hardcore, l'écran propose « Regarder (spectateur) » : `ClientMessage::Respawn` → `Game::lock` (spectateur sur place, jauges pleines) ; `WorldMeta::locked` est écrit à la sauvegarde ; à la réouverture le joueur est spectateur, `/gamemode` répond `command-world-locked`. Les statistiques s'ouvrent toujours à la mort ; quitter reste possible. Si l'on quitte sur l'écran de mort, il revient à la réouverture (comme avant).

## D113 — Intégrité structurelle : portée par bloc, examen borné autour des changements (v0.3, jalon 11b)

- **Pack** : champ `overhang: Some(n)` des blocs (0 à 16, `MAX_OVERHANG`). Sans champ, le bloc est **fixe** (ne tombe jamais, porte ce qui s'appuie sur lui) : feuilles, glace, neige, roche-mère, champignons géants, conteneurs et établis restent fixes ; refus d'une portée sur un bloc non solide ou à contenu. Valeurs de base : sable et gravier 0, boue 1, terre 2, verre 2, grès 3, bois 4, pavés et terre cuite 5, pierre et minerais 6, briques de pierre 7, obsidienne 8, cuivre 9, diamant 10, fer 12 (tableau dans `equilibrage.md`). Écarté : une table séparée par matériau (`structure.ron`), en attendant les familles de blocs du J16 qui hériteront du champ.
- **Modèle** : distance 0 sur une colonne jusqu'au sol, un bloc fixe ou le bas du monde (colonne de plus de 64 blocs : tenue) ; reposer sur un bloc ne coûte rien ; à côté ou pendu dessous coûte 1. Tombe ce qui dépasse sa portée **avec du vide dessous** ; un bloc trop loin mais posé reste et ne porte plus. Pas de poids.
- **Coût** : uniquement autour des blocs dont la nature change (pose, casse, feu, chute), jamais au chargement ; la recherche s'arrête aux blocs posés sur une colonne au sol ; au plus `cells_per_tick` (8 192) blocs par tick, au-delà tenu (prudence plutôt qu'effondrement à tort). Effondrement couche par couche, un tick par couche. Mesures dans `docs/explications/integrite-structurelle.md`.
- **Chute** instantanée jusqu'au premier bloc solide (traverse air, plantes, liquides) ; pas d'entité de chute ni d'animation pour l'instant ; au-dessus d'une colonne non chargée, rien ne bouge.
- **Option de monde** `WorldMeta::structure` (`enabled`, `cells_per_tick`), activée à la création, **désactivée pour les mondes créés avant** (défaut serde `older_world`) pour ne pas effondrer leurs constructions ; règle `/gamerule structural_integrity`. Page « Plus d'options » : les deux boutons du feu deviennent un seul bouton à quatre états (se propage et détruit / se propage / détruit / contenu) pour faire place à l'option.
- **Aperçu** : `ServerMessage::StructuralIntegrity(bool)` ; le client calcule `structure::reach` sur son monde pour le placement prédit ; réglage « Portée des blocs » (`ControlSettings::reach_preview`). Le wiki de chaque bloc montre sa portée.
- **Tests** : `core/structure/tests.rs` (N tient, N+1 tombe, pilier cassé, option coupée, sable, blocs fixes, terrain généré intact, mine trop large, déterminisme, aperçu, chute à travers plantes) ; `server/game/structure_tests.rs` ; `gamerule_tests.rs` ; `persistence_modes_tests.rs` (sauvegarde, anciens mondes) ; `hud_reach.rs`. Benchmark `core/benches/structure.rs`. Le test de référence de l'incendie tourne sans intégrité (il épingle le feu seul). Captures `screenshots/v0.3-structure-{reach,would-fall,rests,overhang,collapsed}-{ultra,ds}.png` et `v0.3-world-options-{ultra,ds}.png` (Xvfb, ultra en français, DS en anglais).


- **Revue du J11** : en aventure, houe, burin (`ItemAction::Work`) et trousses d'amélioration ne changent un bloc que s'il est cassable et que leur résultat est posable (serveur et client). Le tag `strata:adventure_placeable` est vide dans le pack de base : chaque carte autorise elle-même. Hardcore = survie **sans** commandes de triche (les deux s'excluent à la création, `create` l'impose) ; `/gamerule hardcore` est en **lecture seule** (`RuleSpec::read_only`). Le monde hardcore est verrouillé **dès la mort** et sauvegardé aussitôt (`Game::take_save_due`), avant même « Regarder ». Seules les écritures marquent le monde (une lecture de `/gamerule`, `/time query`, `/xp`… non). Passer en spectateur lâche tout comme la mort (sommeil, usage, entrées en attente). `Teleport` vaut pour les modes qui volent. `gameplay/modes.rs` et `console/completion.rs` extraits (modules < 400 lignes).
- **Revue du J11b** : les blocs solides sans portée ne sont plus des appuis absolus mais **rigides** (ne bougent jamais, contenu en place ; transmettent l'appui comme une portée de 16 seulement s'ils sont soutenus ; sans appui, ils restent et ne portent plus) — sinon un établi contre un pilier gardait des poutres en l'air. Seules les **ancres** portent tout : champ de pack `anchor: true` (roche-mère, portail non écrasable), le bas du monde et les colonnes non chargées ; le haut du monde et la bordure ne portent rien. Le budget par tick ne tient plus la frontière pour acquise : l'examen continue aux ticks suivants (recommencé si un changement le touche) et rien ne tombe avant qu'il soit complet (résultat indépendant du budget, testé sur terrain généré) ; chaque colonne n'est lue qu'une fois par examen et chaque lecture compte ; budget d'au moins 64. Les blocs ouverts écrasés et ceux qui perdent leur appui (torches, plantes, y compris lors d'une casse ordinaire) laissent leur objet ; une chute s'arrête au-dessus d'une ancre non solide ; ce qui occupait la case d'arrivée est remonté dessus. Aperçu mis en cache (case, bloc, révision du monde client), état « tiendra sans rien porter », bordure respectée ; le drapeau est envoyé à l'arrivée du joueur. Portée > 16 : avertissement de pack.
- **Rayon d'examen (après revue)** : un coup de pioche dans une grotte naturelle immense effondrait des milliers de blocs (plus de 11 000 sur le terrain de test). L'examen s'arrête désormais à un **rayon** autour du changement d'origine (16 blocs par défaut, distance de Tchebychev, `StructureSettings::radius`, `/gamerule structural_radius` de 4 à 64) : au-delà, les blocs comptent comme tenus. Les changements d'un effondrement gardent l'origine du premier (`Integrity::cascade_from`), donc le rayon ne se déplace pas au fil des couches. Une salle de mine jusqu'à ~30 de large et toute construction normale s'effondrent comme avant ; une grotte géante ne cède qu'autour du coup. Le rayon est envoyé au client avec le drapeau (`StructuralIntegrity(Option<u16>)`) pour que l'aperçu calcule pareil.


## D114 — Cordes et échelles pliantes : un comportement de bloc générique (v0.3, jalon 12)

- Champ de bloc `unrolls: Some(Unroll(upward, length))` : `length: None` = corde (une longueur par objet tant que la pile dure, vers le bas) ; `length: Some(n)` = échelle pliante (un objet déplie `n` longueurs vers le haut). Champ `climbable` séparé (une échelle fixe du J16 pourra grimper sans se déployer).
- **Appui** : `Support::walls` en plus de la face d'appui : une longueur tient par le bloc au-dessus (corde) ou en dessous (échelle), par sa propre sorte, ou par un mur solide sur le côté. Écarté : des variantes murales façon torche (une corde n'a pas de face « avant »).
- **Pas de duplication** : casser retire les longueurs au-delà depuis le bout (aucune ne se détache seule en lâchant son objet), la corde rend une corde par longueur, l'échelle un seul objet pour sa colonne ; deux échelles ne se touchent jamais (la pose et le dépliage s'arrêtent avant), barreaux à butin `nothing` (voir « Revue du J12 » en D118). Corde déroulée au plus 512 longueurs.
- **Grimper** dans la physique partagée : 2,4 blocs/s en montée (saut ou avancer), tenue accroupi, glissade à 2 blocs/s (sous le seuil de chute de 3 blocs/s, donc sans dégâts).
- **Échelle portable choisie** : échelle pliante de 4 blocs (un objet, posée et reprise d'un coup), plutôt qu'une échelle à poser barreau par barreau (prévue au J16 avec les échelles fixes).

## D115 — Tente et sac de couchage : `sleeping_spot` (v0.3, jalon 12)

- Champ de bloc `sleeping_spot: Some(SleepingSpot(pack_up))` : on y dort avec les règles du lit (`try_sleep` partagé : nuit, danger, créatif) sans toucher au point de réapparition ; `pack_up: true` (sac) : le bloc revient dans l'inventaire au matin (ou au sol). Un lieu de sommeil cassé réveille le dormeur.
- **Dessin** : plans croisés comme les plantes (`render: Cross`), faute de modèles de blocs ; essayé en cube découpé, illisible (boîte creuse). À reprendre quand les blocs auront des modèles.
- Le camp de départ du J14 posera une tente : il devra lui donner le rôle de premier point de réapparition à part (la tente seule ne le fait pas).

## D116 — Lumière tenue dans le shader (v0.3, jalon 12)

- Une lanterne ou une torche en main ou main secondaire (`held_light` du bloc ou de l'objet ; lanterne 14, torche 12) éclaire par un **uniforme** (`CameraUniform::held` : position relative à la caméra et niveau) : `max(lumière du bloc, (niveau − distance) / 15)` par pixel, pour les blocs, modèles et particules. Aucun remaillage, aucun coût CPU ; la lumière traverse les murs (compromis accepté contre une propagation à chaque pas qui reconstruirait les sections).
- Réglage graphique `held_light` : complète, réduite (−5 niveaux : Bas, DS), désactivée (Très bas). Option `--hold <objet>` pour les captures.

## D117 — Repères, bande de cap, boussole, horloge, coordonnées (v0.3, jalon 12)

- `ServerMessage::Landmarks(Vec<Landmark { kind, position }>)` envoyé quand il change (recalculé quand le lit, le point d'apparition ou la dimension change) : `strata:spawn` et `strata:bed` ; d'autres sortes (balises, quêtes) s'ajouteront sans message nouveau. Couleur par sorte dans le thème (`landmark_<nom>`).
- Nouveau nœud d'interface `Heading` (bande, points cardinaux traduits, traits, losanges), marques calculées par des fonctions pures (`client/heading.rs`). Bande de 160 pixels d'interface (tient à côté des barres et des coordonnées en 800 × 480). Réglages d'interface `heading_strip` (activé) et `show_coordinates` (désactivé).
- **Boussole** : cible gardée dans l'objet (`strata:compass_target`), changée par un clic droit dans le vide (`InventoryRequest::TurnCompass`, vérifié par le serveur) ; défaut : point d'apparition. Choisie plutôt qu'un réglage global : deux boussoles peuvent viser deux lieux. **Horloge** : jour et heure (lever à 6 h). Les deux s'affichent tenus dans l'une ou l'autre main.

## D118 — Livres écrits, signés, copiés (v0.3, jalon 12)

- Contenu dans les données de la pile (`core::book::Book` : pages, titre, auteur, génération), borné par le serveur (50 pages × 256 caractères, 14 lignes, titre et auteur de 32). `InventoryRequest::WriteBook { slot, pages, sign }` ; signer exige un titre non vide et change l'objet en son livre signé (`book: Some(Writable("strata:written_book"))`), ensuite en lecture seule.
- **Copie** par recette ordinaire avec `Result(copy: true)` : l'objet du résultat présent dans la grille y reste, son livre passe au résultat avec une génération de plus ; une copie de copie (génération 2) ne se copie plus.
- **Auteur** : nom du joueur fixé par le serveur (voir « Revue du J12 ») ; à remplacer par le compte en v1.0.
- Écran `book.ron` : page sur papier, ligne d'écriture (clavier ou clavier à l'écran), Signer/Terminé, Fermer en lecture ; les pages partent à la fermeture. Nouveau champ `color` des `Band` (couleur nommée du thème).
- **Découverte** : aucune des recettes du jalon n'est connue d'emblée (le J13 garde sa liste de départ) ; toutes s'apprennent par expérimentation.
- **Tests** : `core/book_tests.rs`, `server/game/book_tests.rs` (écrire, signer, lecture seule, bornes, copie et original gardé, copie de copie refusée), `server/persistence_utility_tests.rs` (livres, boussole, cordes et échelles sauvegardées), `client/screens/book_tests.rs`. Captures `screenshots/v0.3-{rope-ravine,tent,lantern-held,lantern-night,heading-hud,book-write,book-read}-{ultra,ds}.png` (ultra en français, DS en anglais ; HUD et livre sous Xvfb).

- **Revue du J12** :
  - Échelle en deux blocs (pied avec l'objet, barreaux `nothing` qui ne tiennent que sur la longueur dessous) : la seule garde « deux échelles ne se touchent pas » laissait le marteau, le feu et l'appui perdu dupliquer ou perdre l'objet.
  - Auteur fixé par le serveur à partir du réglage « Nom du joueur » (`ClientMessage::PlayerName`) au lieu de `USER` envoyé dans la requête ; `WriteBook.sign` ne porte que le titre ; une pile de deux livres ne s'écrit pas ; pages bornées au décodage.
  - Repères recalculés seulement quand le lit, le point d'apparition ou la dimension change ; point d'apparition rattaché à sa dimension (`spawn_dimension` dans la méta du monde, les anciens mondes prennent celle où ils s'ouvrent).
  - Cibles de boussole dans `protocol::COMPASS_TARGETS` ; message `compass-turned` envoyé par le serveur.
  - Lumière tenue : un fichier de réglages antérieur prend la valeur de son préréglage (DS → réduite).

## D119 — Statistiques découvertes par l'usage (v0.3, jalon 13)

- **Savoir par joueur** : composant ECS `studies: Studies { studied, uses }` côté serveur. Un objet est compris après `uses_to_learn` utilisations (`knowledge.ron` : 20 par défaut ; `item_uses` par objet, 10 pour l'épée et la houe en bois), quand son bonus d'ensemble est atteint (toutes les pièces portées de l'ensemble), ou à la table d'étude. Une utilisation : ce qui use l'objet en main (`wear_held` : coup, bloc miné, houe…), un coup reçu par chaque pièce d'armure (`wear_armor`), une minute portée (`worn_ticks_per_use`) pour armures et accessoires.
- **Réseau** : les compteurs ne quittent pas le serveur ; `ServerMessage::Studied(Vec<ItemId>)` (liste complète, petite) à l'arrivée et à chaque déblocage, avec un `Notice` (« Tu comprends mieux : … », argument `names` = clés de traduction, une par ligne).
- **Infobulles** : `item_tooltip(objet, langue, connu)` ; le cache garde les deux versions (avec et sans chiffres). Sans chiffres : ligne `knowledge-hidden-stats` si l'objet en a. Les bonus d'ensemble et les améliorations suivent le même booléen. Client : `Gameplay::knowledge: ItemKnowledge { studied, all }`, `all = !discovery.stats` (le serveur envoie déjà `Discovery::ALL_KNOWN` en créatif).
- **Options** : `discover_stats` existant (D110) ; rien n'est compté quand tout est connu. Créatif : tout connu.
- **Sauvegarde** : `PlayerData::studies` (`SavedStudies` par identifiant, défaut vide pour les anciens mondes : leurs objets se découvrent) ; objets de packs absents gardés et réécrits (`Game::unknown_studies`).
- **Recettes de départ** : le champ `starting` (D069) reste la liste surchargeable ; s'y ajoute la **table d'étude**, porte d'entrée du savoir (sans elle, l'analyse demanderait d'abord une expérimentation). Les recettes d'établi spécialisé (`bench_recipes/`) restent toutes connues : leur écran les liste comme un catalogue.
- Écarté : compter côté client (triche, et deux vérités) ; envoyer le compteur à chaque coup ; une option séparée pour l'usage.

## D120 — Table d'étude : détruit seulement les objets rares (v0.3, jalon 13)

- Bloc `strata:study_table` (`station: Some(Study)`, grille d'une case, jamais de résultat de craft). Le serveur calcule `StudyView { recipes, stats, consumed }` (recettes inconnues qui fabriquent l'objet, statistiques inconnues, destruction) montré avant de cliquer ; `InventoryRequest::Study` apprend le tout. Statistique `strata:items_studied`.
- **Règle** : un objet commun reste intact ; un objet du tag désigné par `consumed_by_study` (`strata:rare` : objets en diamant, plus tard les uniques nommés) est détruit. Simple à lire (l'écran l'annonce : « Objet rare : l'étude le détruira ») et équilibré : l'usage révèle aussi les chiffres sans rien détruire, seule la recette d'un objet rare a un prix. Sans rien de nouveau à apprendre, rien n'est détruit.
- Écarté : toujours détruire (punit l'exploration) ; jamais détruire (un objet rare trouvé donnerait sa recette gratuitement) ; un coût en XP (deux monnaies pour une même action).

## D121 — Journal : sections présentes et à venir (v0.3, jalon 13)

- Onglets : Recettes, Objets (étudiés, infobulle complète de l'objet choisi), Bestiaire (visible, « à venir » : l'option de monde existe déjà et la v0.4 le remplit), Lieux (repères du joueur et distance au sol, sans coordonnées pour ne pas contourner l'option « Coordonnées »), Statistiques. **Quêtes** (v0.7) et **Sorts** (v0.9) sont masqués jusqu'à leur version : un onglet vide pendant six versions encombre la barre (300 pixels de large) sans rien apprendre au joueur.
- `screens/journal/` découpé en `mod.rs` (onglets), `recipes.rs`, `notes.rs` (objets, lieux).

## D122 — Pages de recettes (v0.3, jalon 13)

- Dossier de pack `recipe_pages/<objet>.ron` : `RecipePage(recipes: [...])` (objet et recettes vérifiés au chargement). Quatre pages de base, une texture commune : orientation (boussole, horloge), cordages (corde, échelle pliante), bivouac (tente, sac de couchage), écriture (papier, livre, livre et plume) — les recettes du J12 qui ne sont pas connues d'emblée.
- Lecture : clic droit en main (`InventoryRequest::ReadPage`), la page est **consommée** si elle apprend quelque chose, gardée sinon (et gardée quand toutes les recettes sont connues). Choisi plutôt qu'une page conservée : le savoir passe dans le journal, l'objet n'a plus d'usage et s'empilerait.
- Sources : créatif et `/give` pour l'instant ; le camp du J14 et les butins des versions suivantes en placeront. Écarté : une page unique avec la recette dans ses données (invisible en créatif, `/give` et tables de butin sans données).
- **Tests et captures (J13)** : `core/knowledge/tests.rs`, `server/game/knowledge_tests.rs`, `persistence_utility_tests.rs` (studies), `client/screens/journal/tests.rs` ; expérimentation et indice déjà couverts (D071). Captures `screenshots/v0.3-knowledge-{tooltip-before,tooltip-after,study-table,journal,protection}-ultra.png` et `v0.3-knowledge-{tooltip-before,study-table,journal,protection}-ds.png` (Xvfb, ultra en français, DS en anglais).

- **Revue du J13** :
  - Rien ne doit trahir les chiffres d'un objet inconnu : la protection de l'inventaire n'additionne que les pièces comprises et affiche « n+? » tant qu'une pièce portée ne l'est pas (le total, bonus d'ensemble compris, seulement quand toutes le sont) ; le mannequin affiche « ? » pour les dégâts d'une arme tenue inconnue (il ne révèle pas) ; un objet inconnu garde sa barre d'usure mais pas ses utilisations restantes/maximum.
  - Table d'étude : un objet rare n'est détruit que si l'étude lui apprend une **recette** (ses chiffres seuls viennent par l'usage) ; les statistiques ne sont marquées comprises que si l'objet en cache. 
  - Usage : en main secondaire, seules les pièces d'armure et les accessoires comptent comme portés ; rien n'est compté (ni alloué) quand tout est connu ; les pièces cassées ne comptent pas. Une entrée `item_uses` sur un objet sans chiffres cachés donne un avertissement de pack (pioche, hache et pelle en bois retirées de `knowledge.ron`).
  - Une page qui n'apprend rien le dit, créatif compris ; les distances des lieux ne sont calculées que journal ouvert.
  - Tests ajoutés : rare à recette connue gardé, bonus d'ensemble strict (une pièce : rien ; deux : seulement les pièces portées), main secondaire, page en créatif, protection et utilisations cachées, mannequin.

## D123 — Camp de départ posé par le serveur, une fois (v0.3, jalon 14)

- **Pack** : `start_camp.ron` (grille de lettres, blocs, variantes par biome, coffre, notes, lignes du journal, indice, rayon de recherche).
- **Placement** : planifié depuis le générateur seul (`server::start_camp::plan`, déterministe pour une graine), en anneaux autour du point d'apparition jusqu'à 32 blocs : chaque case sur le sol du relief (pas d'arbre), solide, sec, au-dessus du niveau de la mer, 3 blocs libres au-dessus, sans grotte ni ravin, dénivelé ≤ 1 (comblé). Les colonnes touchées sont générées, modifiées et rangées dans la sauvegarde ; le chargeur les relit comme des colonnes modifiées. Une passe, quelques colonnes, rien dans la génération.
- **Quand** : option de monde `start_camp` (défaut oui, absente = non dans les anciens mondes), joueur nouveau, monde en survie ou aventure (pas en créatif ni spectateur : rien à y apprendre). Pas de terrain : pas de camp, les provisions vont dans le sac (voir « Revue du J14 »). Le camp posé est noté dans `world.ron` (`camp`, `camp_laid`) et ne l'est qu'une fois.
- **Indice** : une carte griffonnée (note marquant un lieu) vers le gisement de fer ou de cuivre le plus proche (≤ 768 blocs) : un vrai point d'intérêt déjà généré, utile à la progression, visible en surface. Le village de la v0.7 remplacera la cible.
- Écarté : structure dans la génération (le coffre a besoin du serveur, et l'option du monde y serait mêlée) ; panneau (pas encore de panneau écrit, J16).

## D124 — La tente du camp, première réapparition (v0.3, jalon 14)

- Sans lit, le joueur revient devant la tente du camp (case de réveil) ; un lit la remplace ; une tente disparue fait oublier le camp (message) et renvoie au point d'apparition. Mécanisme propre au camp (`Game::camp_respawn`), les tentes ordinaires ne changent toujours rien (D115). Repère `strata:camp` sur la bande de cap.
- **Dette multijoueur (v1.0)** : le camp est rangé au niveau du **monde** (`world.ron` : `camp`, `camp_laid`), comme le point d'apparition ; il ne sert qu'au premier joueur. En multijoueur, il faudra un camp (ou au moins sa tente comme réapparition et son coffre) par joueur, rangé dans ses données, ou un camp commun dont la tente sert à tous ceux qui n'ont pas de lit.

## D125 — Messages signés : notes et lignes du journal (v0.3, jalon 14)

- `signers/` : un signataire = l'objet note qui porte son symbole (`seal`), dessiné dans le journal. `messages/` : signataire ou icône ; texte en traduction. Une note garde son message (et un lieu marqué) dans ses données, comme les livres.
- Lecture au clic droit (`InventoryRequest::ReadNote`) : message recopié dans le journal (sauvegardé par joueur, dans l'ordre lu), note **gardée** (souvenir, rien à empiler, contrairement aux pages de recettes), journal ouvert dessus (`ServerMessage::Journal { lines, open }`). Lieux marqués sauvegardés (`marks`), repère `strata:marked`.
- Onglet **Notes** du journal (avant Statistiques). Sanatrix signe par une note dans le coffre, Somnifer par une ligne du journal : les deux voies du lore.

## D126 — Cuisson sur le feu de camp (v0.3, jalon 14)

- `grills/` : blocs qui cuisent sans combustible ce qu'on pose dessus (clic droit, nourriture en main). Feu de camp : 4 places, recettes `strata:food` (dont l'eau salée), 300 % du temps de four ; le cuit saute au-dessus du feu. Contenu et temps dans l'entité de bloc (données), sauvegardés ; éteint ou cassé, le feu lâche ce qui cuisait.
- Les pièces posées ne sont pas dessinées sur le feu (pas de modèle d'objet posé) : à faire avec les modèles de blocs.
- **Tests (J14)** : `core/camp.rs`, `core/messages/tests.rs`, `core/cooking/tests.rs` (gril) ; `server/start_camp/tests.rs` (même camp pour une graine, sol sec et solide sur six graines, carte, colonnes sauvegardées, option, créatif, anciens mondes) ; `server/game/start_camp_tests.rs` (coffre, tente puis lit, tente cassée, note lue et carte, note vierge) ; `server/game/grill_tests.rs` ; `persistence_camp_tests.rs` ; `client/screens/journal/tests.rs`. Captures `screenshots/v0.3-camp-{wake,chest,note,map}-{ultra,ds}.png`, `v0.3-camp-option-ds.png`.
- Option « À la mort hors de Terra » raccourcie (« Mort hors Terra ») pour loger le bouton « Camp de départ ».
- **Revue du J14** :
  - Le camp n'est posé **qu'une fois par monde** : marqueur `camp_laid` dans `world.ron`, distinct de `camp` (la réapparition) ; une tente cassée oublie `camp` mais ne fait plus reposer le camp par-dessus les constructions du joueur.
  - Placement : le premier emplacement au dénivelé ≤ 1 est gardé ; sinon le **meilleur** trouvé (dénivelé le plus faible, ≤ 4, comblé jusqu'au plus haut). Les feuilles et lianes des arbres (lues dans les `Feature::Tree` des packs) au-dessus du camp sont **coupées** ; un tronc reste un refus. Aucun emplacement (océan, rayon trop petit) : le joueur se réveille au point d'apparition avec le journal, les provisions, la note et la carte **dans son sac** (`stock_camp` sans coffre) ; rien n'est rangé comme camp, pas de tente de réapparition.
  - Les colonnes générées pendant la recherche sont réutilisées pour poser le camp (plus de double génération). Pire cas : rayon 32 + grille 5×5, soit environ 25 colonnes générées une fois, à la création du monde, plus la recherche de gisements de l'indice.
  - La carte ne vise plus un gisement sous la mer ou un lac (sol du centre sous le niveau de la mer écarté). Le lieu marqué garde sa **dimension** : `strata:mark` = `[Id dimension, x, y, z]` (`NoteMark`) ; les anciennes cartes sans dimension marquent dans celle du lecteur.
  - `SavedCamp.tent` et `CampSite.tent` optionnels : pas de tente dans le plan, pas de réapparition au camp. Une tente dans une colonne non chargée est vérifiée à son arrivée, comme un lit (`camp_check`) : le joueur attend au camp, puis part au point d'apparition si elle a disparu.
  - Provisions découpées en piles selon `max_stack`.
  - Feu de camp : une entité de gril sauvegardée avec plus de places que le pack actuel est ramenée à `grill.slots` (le surplus saute du feu, plus de panique d'index) ; les temps sont modifiés en place (pas d'allocation par tick, rien quand aucun feu ne cuit) ; une pièce que le feu ne cuit plus (pack changé) saute du feu crue.
  - Modules ramenés sous 400 lignes : `game/setup.rs`, `game/block_entities.rs`, `rules/{kits,tables}.rs`, `save/tests.rs`, `client/gameplay/setup.rs`.
  - Symboles des signataires marqués `[À VALIDER]` dans les trois langues.
  - Tests ajoutés : camp jamais reposé (tente cassée), jungle dense (feuilles coupées, trois graines), aucun sol sec (provisions au point d'apparition), carte jamais sous la mer, colonnes réutilisées, provisions dans le sac en piles pleines, tente hors du monde chargé (debout ou disparue), camp sans tente, carte lue dans une autre dimension, gril ramené à ses places, pièce sans recette.

## D127 — Progrès en pack, conditions génériques (v0.3, jalon 15)

- `advancement_tabs/` (icône, ordre) et `advancements/` (onglet, parent du même onglet, icône, conditions, `any`, `hidden`, récompense, ordre). Titre et indice en Fluent (`advancement-<ns>-<nom>`, `…-hint`). Onglets sans progrès masqués : Aventure, Mécanique, Magie et Dimensions viendront comme simples fichiers.
- Conditions par briques (`Criterion`) : objet/tag obtenu, fabriqué, posé, cassé, cuit (four), grillé (feu de camp), consommé, porté, étudié ; note lue ; recette apprise ; biome, nombre de biomes, dimension ; sous/au-dessus d'une hauteur ; sommeil (lit, abri, partout) ; amélioration, bonus de set, niveau ; frapper/vaincre une entité ; statistique ≥ seuil (réutilise J10).
- Validation au chargement : parent inconnu, d'un autre onglet ou cycle → erreur de pack, progrès écarté.
- Les conditions remplies avant le parent comptent ; le progrès s'accomplit en cascade dès que le parent l'est. Récompense donnée une seule fois, à l'accomplissement (objets jetés si le sac est plein, expérience, recettes apprises par le savoir de J13).
- `Defeat` est prêt mais sans appelant : à brancher sur la mort des mobs en v0.4.
- `Grill` crédite **le** joueur de la partie quand une pièce cuit sur un feu de camp (le feu ne retient pas qui l'a posée) : à revoir au multijoueur (v1.0), avec le joueur qui a posé la pièce.

## D128 — Évaluation par événements (v0.3, jalon 15)

- Index `Trigger` → conditions qui l'écoutent ; un événement ne touche que les conditions encore en attente de ce type. L'inventaire n'est relu que s'il a changé et qu'une condition `Obtain`/`Wear` attend.
- Hauteur, biome, dimension, niveau, statistiques et sets : contrôle une fois par seconde, et plus du tout quand aucune condition de ces types n'attend (test de coût dans `server/game/advancement_tests.rs`).

## D129 — Modes, options et sauvegarde des progrès (v0.3, jalon 15)

- Survie et aventure seulement. Créatif : arbre entièrement visible, sans état, rien ne s'accomplit ; spectateur : rien, pas d'encart.
- Règle de monde `advancements` (oui par défaut, `world.ron`), réglage d'interface « Annonce des progrès ». Pas de commande `/advancement` pour l'instant.
- Sauvegarde dans `PlayerData.progress` : progrès accomplis et biomes visités par nom ; conditions remplies par progrès (nom) puis par **numéro** de condition dans sa liste (réordonner les conditions d'un pack décale ce qui était rempli). Champ par défaut : les anciens mondes commencent vide, puis rattrapent au chargement ce que les statistiques disent fabriqué, posé ou cassé.
- Le client reçoit `ServerMessage::Progress` (vue complète, envoyée seulement si elle change) et `AdvancementMade` (encart, file de 8, 4 s chacun).

## D130 — Écran en arbre (v0.3, jalon 15)

- Nœud d'interface générique `Tree` (`TreeView` du modèle) : une colonne par génération, une ligne par feuille, coudes parent → enfant, trois zooms, défilement (molette, flèches, stick), la vue suit la case choisie.
- Les cases hors de la vue ont une zone de clic vide : clavier et manette les atteignent (la vue se déplace), la souris non.
- Accès par la touche L (`Action::Advancements`, réglable) et par l'onglet Progrès du journal.
- **Tests (J15)** : `core/advancement/tests.rs` (pack Survie chargé et traduit, parents et cycles, chaque condition, parent requis, `any`, caché, sauvegarde par nom, coût), `server/game/advancement_tests.rs` (déclenchement, parent, récompense unique, créatif et règle, actions dans le monde, sauvegarde, coût par tick), `server/persistence_progress_tests.rs` (fichier, ancien joueur), `client/screens/advancements_tests.rs`, `client/gameplay/toasts.rs`, `client/ui/widgets/tree.rs`. Captures `screenshots/v0.3-advancements-{tree,toast}-{ultra,ds}.png`.
- **Revue du J15** :
  - `Obtain` lit aussi le contenu des sacs portés (une bourse à minerais ramassait diamants et charbon sans valider « Des diamants ! » ni « Charbon ardent »).
  - Validation au chargement des notes (`ReadNote`), biomes, dimensions (noms des fichiers des packs, lus par `worldgen`) et du `kind` des statistiques (bloc ou objet selon `per`) ; `Defeat` prévient dans le journal tant qu'il n'a pas d'appelant. Lecteur découpé (`advancement/resolve.rs`), tests découpés (`progress_tests.rs`).
  - Recettes « toutes connues » : fabriquer ou lire une page compte comme apprendre (« Nouvelle recette » restait impossible).
  - « Casse-croûte » demande le tag `strata:foods` (boire ou se bander ne compte plus).
  - Changement de mode ou de règle : ce qui a été rempli compte, l'inventaire est relu, le client apprend s'il enregistre. Récompense en objets : l'inventaire est relu aussitôt.
  - Anciens mondes : rattrapage par les statistiques `crafted`, `placed`, `mined` au chargement (sans effet si rien n'écoute).
  - Chargement : un seul message `Progress` ; la révision ne repart plus de 0 à la restauration (le client pouvait garder l'ancien état).
  - Écran : disposition et ensemble des accomplis en cache par (onglet, créatif, nombre d'accomplis) ; taille de la vue donnée par le widget (`ScreenModel::tree(id, view)`) ; séparateurs et pluriel par Fluent. Les arguments entiers de `text_with` passent à Fluent comme nombres (les `[one]` des traductions ne marchaient nulle part).
  - Indices : `<key:Attack>` et `<key:Use>` au lieu de « clic » (juste à la manette) ; le wiki écrit la touche par défaut.
  - Option « Progrès » à la création du monde (« Plus d'options », rangées ramenées à 13 pixels pour tenir en 320 × 220).
  - DS : la fenêtre interactive ignore `--size` (toujours 1280 × 720) ; les captures 800 × 480 sont prises après `xdotool windowsize`. L'écran tient en 800 × 480 (échelle 2) ; le « débordement » vu avant venait d'une capture plus petite que la fenêtre. L'encart descend sous le nom du bloc visé, qu'il chevauchait sur écran étroit. Captures `v0.3-advancements-{tree,toast,hint}-{ultra,ds}.png`, `v0.3-advancements-world-option-ds.png`.

## D131 — Familles de blocs générées depuis les packs (v0.3, jalon 16a)

- `block_forms/` dit **comment** une forme se fait (nom, placement, texture dérivée, recettes, étiquettes) ; `block_families/` dit **quoi** : des matériaux et leurs formes. Le chargeur en tire blocs, objets, textures, recettes, butins et noms.
- Les entrées générées sont la couche la plus basse : tout fichier de pack au même identifiant gagne. Les blocs existants (`stone_bricks`, `polished_stone`, `cut_sandstone`…) sont ainsi réutilisés sans changer d'identifiant. Forme ou matériau inconnu, deux familles pour le même bloc : erreur de pack nommant le fichier.
- `recolors: Some(Recolors(ramp, into))` copie un matériau dans d'autres rampes de la palette : c'est l'entrée prévue pour les 16 couleurs du J16c.
- **Pas d'argile dans le jeu** : les briques viennent de la terre cuite, elle-même obtenue en cuisant de la boue. Nouveaux matériaux : briques, briques de boue, grès rouge.
- 252 blocs posables, 2 888 états (un identifiant numérique par état). Un état pèse environ 700 octets une fois, soit 2 Mo ; les sections gardent leur palette, donc la mémoire du monde ne dépend que des états présents. Les sauvegardes écrivent les noms : les anciens mondes se relisent (test).

## D132 — Formes non pleines (v0.3, jalon 16a)

- `Shape` (vide, pleine, huitièmes de bloc, muret) sert à tout : maillage, collision, visée, contour, fissures, particules, icône, objet au sol. `Form` donne les états : dalle 3, escalier 40, muret 36.
- Le serveur choisit l'état : le point visé dans le bloc est dans `WorldAction::Place` (`PROTOCOL_VERSION` 18). Coins et liaisons sont recalculés par les mises à jour de voisinage, avec les règles de Minecraft.
- Sommet toujours à 12 octets : un drapeau réutilise les champs des liquides pour des positions au seizième. Banc de maillage avant → après : terrain 231 → 243 µs, damier 2,38 → 2,24 ms, voisinage 62 → 44 µs, dans le bruit de mesure de la machine cloud. Pire cas (section pleine d'escaliers et de murets, banc `mesh_section_stairs_and_walls`) : 8,3 ms.
- La lumière traverse un bloc partiel sauf par les faces qu'il couvre entièrement.
- Correction au passage : `Facing::front_toward_viewer` inversait est et ouest ; fours et lits posés vers l'est ou l'ouest tournaient le dos au joueur. Ceux déjà posés gardent leur orientation.

## D133 — Recettes, noms, inventaire et wiki par famille (v0.3, jalon 16a)

- `Recipe.group` = la forme : apprendre une dalle apprend toutes les dalles (une seule annonce), et le livre montre une ligne par forme, plus celles qu'on peut fabriquer ou qu'on cherche.
- Noms composés par Fluent (`block-form-<ns>-<forme>`), le matériau fournissant `.of` et `.gender` pour les accords français.
- Inventaire créatif : catégorie « Dalles, escaliers et murets », matériaux suivis de leurs formes ; les onglets, qui débordaient déjà de la fenêtre, viennent en pages avec une flèche à chaque bout. La recherche reste limitée à l'onglet choisi.
- Atlas de l'interface 2048 × 1024, taille des icônes réduite si elles ne tiennent plus.
- Wiki : les blocs générés sont des lignes de la page de leur matériau, sauf s'ils ont leur propre texte.
- **Tests (J16a)** : `core/{shape,families}/tests.rs`, `core/updates/forms_tests.rs`, `client/mesher/shapes_tests.rs`, `client/ui/widgets/tabs.rs`, `server/game/family_tests.rs`. Scène `assets/scenes/block_families.ron`, captures `screenshots/v0.3-block-families-{ultra,ds}.png` et `v0.3-block-families-inventory-{ultra,ds}.png`.
- **Revue du J16a** :
  - Tailleur de pierre : la liste défile par rangées (12 cases, la pierre a 13 découpes) ; un test essaie chaque objet du pack.
  - Minage : une face est frappable si elle est à l'intérieur de la case ou si le voisin ne la cache pas, plan par plan. Une dalle sous un bloc plein se mine donc.
  - Visée : le bloc partiel de la case des yeux compte (porte ouverte, échelle), seulement devant les yeux.
  - Murets et barrières : pose, chute de blocs et sortie de lit utilisent leur vraie hauteur (1,5 bloc). On ne monte donc pas en colonne avec des murets, comme dans Minecraft.
  - `remove.ron` retire aussi blocs, recettes, découpes, cuissons et textures générés ; un bloc retiré n'est plus régénéré, un matériau retiré emporte ses formes. Les textures d'une forme sont dessinées même si un pack écrit le bloc.
  - Une dalle prend la place de l'herbe visée ; le feu demande un sol qui le touche (il peut toujours brûler à côté d'un bloc inflammable, sans sol, comme avant).
  - `LearnRecipe(Some(id))` se valide avec n'importe quelle recette du même groupe.
  - 32 **blocs** fissurés au plus (et non 32 boîtes) ; textures connectées aussi sur les formes partielles.
  - En s'asseyant, le joueur regarde une fois vers l'avant de la chaise (client seul). Texte des panneaux ramené dans le cadre de la planche.
  - **Couches de textures** : 495 textures (J16b compris), plus que les 256 garanties par Vulkan ; la règle « le jeu de base tient dans 256 » de la v0.2 est abandonnée. Il faut une carte à 2 048 couches, le cas général ; au-dessous, le jeu tourne avec de mauvaises images et un avertissement. À vérifier sur le N100 (ligne « more textures than the card supports » absente du journal).
  - **Eau autour des formes : pas fait.** Prolonger l'eau au rendu seulement mentirait : la case resterait sèche pour la nage, le souffle, la lumière et le feu, et une barrière qui retient l'eau montrerait une paroi d'eau du côté sec. La déduction demande aussi des voisins à deux cases, que le maillage n'a pas aux bords de section. La vraie solution est un bloc « gorgé d'eau » : écoulement, seaux, physique, lumière, sauvegarde et rendu, avec un drapeau rangé à côté des blocs plutôt que 3 000 états de plus. À faire comme une tâche à part.

## D134 — Menuiserie et meubles : des formes de plus (v0.3, jalon 16b)

- Porte, trappe, portillon, barrière, échelle, panneau, chaise, table, étagère, bibliothèque et tapis sont des `block_forms/` ; `block_families/wood.ron` les donne aux cinq essences. Chaîne et pot de fleurs sont de simples blocs. Nouvelle variante `Shape::Model(Model)` : une liste fixe de boîtes par état, sans allocation.
- **304 blocs posables, 3 437 états.** Tout reste un identifiant par état : rien à lire à côté du bloc pour dessiner ou heurter.
- **Pas de porte en fer** : elle ne s'ouvre qu'avec un signal, qui n'existe pas encore. À ajouter avec la mécanique (même `FormKind::Door`, un drapeau « pas à la main »).
- Forme `icon` : l'objet de porte, d'échelle, de panneau, de pot et de chaîne montre une image plate, plus lisible qu'un cube minuscule.
- Un tapis (1/16) se monte toujours, même sans l'option « monter les demi-blocs » : sinon il arrêterait le joueur.
- Barrières et portillons fermés arrêtent les corps sur 1,5 bloc (`barrier()`), mais se visent et se dessinent à leur taille.

## D135 — Portes en deux moitiés (v0.3, jalon 16b)

- Les deux moitiés sont le même objet, dans deux états. **La moitié cassée rend la porte ; l'autre disparaît sans butin** (`settle_doors`, juste après `settle_beds`, à chaque suite de changements : casse, marteau, feu, appui perdu). Un feu qui prend une moitié ne rend rien.
- Seule la moitié basse demande un sol. Les portes sont rigides pour l'intégrité structurelle : elles ne tombent pas en blocs.
- Charnière choisie à la pose : contre la porte voisine (paire), sinon contre le côté plein, sinon du côté visé. Une paire s'ouvre d'un seul clic si les deux battants sont dans le même état.
- Rien ne s'ouvre ni ne se ferme si un battant se refermait sur un joueur.
- `WorldAction::UseBlock` porte le point visé (`at`) : la place de l'étagère. **`PROTOCOL_VERSION` 19.** Un clic refusé renvoie la case visée.
- Le client ne prédit pas l'ouverture (un aller-retour, imperceptible en solo). Tenir « utiliser » sur un bloc utilisable ne pose plus de bloc contre lui après 0,25 s.

## D136 — Panneaux : du texte brut (v0.3, jalon 16b)

- `SignText` : 4 lignes de 18 caractères, dans les données de la case (`strata:sign_text`). Le serveur coupe, retire les caractères de contrôle, invisibles ou qui changent le sens de lecture, et recommence à la lecture d'une sauvegarde.
- **Jamais interprété** : le texte n'entre ni dans Fluent ni dans le texte riche. Dessin caractère par caractère ; saisie dans des champs de texte simples.
- Écrire demande que le serveur ait ouvert ce panneau à ce joueur (`SignOpened`), la portée et le droit de casser le bloc : en aventure, on lit seulement.
- Dessin : chaque glyphe de la police pixel devient quelques rectangles d'encre dans le tuyau des modèles, calculés une fois par texte tant qu'il est proche. Pas d'atlas ni de passe en plus. Toujours la police pixel, même avec la police lisible (vectorielle). Lu de face seulement, comme le modèle d'un ancien panneau de Minecraft.
- Réglage « Panneaux lisibles » (`sign_distance`, 0 à 48 blocs, 0 = coupé).

## D137 — S'asseoir, poser, planter (v0.3, jalon 16b)

- **Chaise** : `Seat` dans le contrôle du joueur ; le corps est tenu par le serveur, le client ne prédit rien (comme en barque). Saut, accroupi, dégât, chaise cassée, téléportation, barque, spectateur : debout, à la place d'avant si elle est libre, sinon sur l'assise. La sauvegarde écrit toujours le joueur **debout**.
- **Étagère et pot** : un `BlockEntity` sans écran ; un clic pose un objet ou reprend celui de la place visée. L'objet garde usure et données. Casse, feu et appui perdu passent par la règle commune des conteneurs : le contenu tombe une fois. Le dépôt rapide les ignore. En aventure, on n'y touche pas.
- Le pot accepte le tag `strata:potted_plants` ; un pack y ajoute ses plantes.
- `ServerMessage::BlockShows` décrit ce que montre une case (texte ou objets), envoyé après sa colonne puis à chaque changement ; le client l'oublie avec la colonne et ne dessine rien si le bloc n'a plus la bonne forme. Objets montrés limités par `item_distance`.
- Correction au passage : l'image des objets plats au sol était coupée en deux moitiés inversées, et ses tranches montraient des bouts d'image.

## D138 — Progrès et découverte de la décoration (v0.3, jalon 16b)

- Cinq progrès dans l'onglet Survie : porte posée, chaise, panneau écrit, étagère pleine, pot planté (critère `Furnish(Sit | WriteSign | FillShelf | PotPlant)`). Leurs récompenses **apprennent les recettes** suivantes, pour que la menuiserie se découvre sans wiki.
- Sons `open` et `close` dans les `sound_sets/` ; la moitié haute d'une porte est muette.
- **Tests (J16b)** : `core/updates/joinery_tests.rs`, `core/families/tests.rs`, `core/sign_text.rs`, `core/physics/body_tests.rs`, `server/game/{joinery,seat,sign,shelf}_tests.rs`, `server/persistence_furniture_tests.rs`, `client/{sign_ink,world/displays,screens/sign,prediction,audio}` . Scène `assets/scenes/furniture.ron`, captures `screenshots/v0.3-furniture-{ultra,ds}.png` et `v0.3-sign-edit-{ultra,ds}.png`.
- **Vu à l'écran, non corrigé** : l'eau laisse un trou sec autour de chaque forme non pleine (voir « Revue du J16a » sous D133).

**Revue du J16b** (corrections, v0.3) :

  - **Grimper** : `Climb` (corde, côté, trappe) remplace le simple « grimpable » de la physique partagée (`core/physics/climb.rs`). Une échelle fixe ne monte que si l'on pousse vers son côté (à 60° près), si un mur arrête la marche, ou en sautant ; la longer ne décolle plus. Une trappe ouverte ne se grimpe que dans le prolongement d'une échelle fixée juste dessous au même côté. La corde se grimpe en sautant ou contre un mur, et se traverse à pied ailleurs.
  - **Clic consommé** : un appui sur « utiliser » qui a ouvert, assis, embarqué, ouvert un sac ou un livre ne fait plus rien jusqu'au relâchement (`use_spent`), quel que soit l'appareil. Seules la pose et les objets d'action se répètent.
  - **Relever d'une chaise** : la place de retour est vérifiée à chaque tick (libre, avec un sol) et, au changement de chaise, à portée sans mur entre les deux ; sinon une case sèche avec sol autour de la chaise, sinon l'assise. Mort, barque et sauvegarde prennent la même place. S'asseoir en tombant compte la chute. Le corps assis ne prend pas de place sous le sol de la chaise (feu, eau, pose de bloc).
  - **Texte des panneaux** : encre refaite et envoyée seulement quand les panneaux en vue changent ; nombre plafonné par préréglage (`sign_count` : 16 sur DS, 128 en ultra). Banc `signs`, 100 panneaux : 400 µs et 5,5 Mo par image avant, 11 µs sans envoi après.
  - **Doubles portes** : la seconde porte prend la charnière opposée à celle de sa voisine. Si la première a sa charnière du côté de la seconde, les deux battants s'ouvrent donc autour du milieu : la première porte posée n'est jamais retournée.
  - **Bibliothèque en chêne** : son identifiant ne change pas ; sa recette rejoint le groupe de la famille (champ `group` des recettes en pack) et le tag `strata:bookshelves`.
  - **Données de case par colonne** : `BlockEntities` devient un type qui tient aussi l'index par colonne ; il ne se modifie que par ses fonctions.
  - **Écrire un panneau** : le droit de casser est revérifié à l'écriture, sauf sur le panneau qu'on vient de poser. Mourir perd le texte non envoyé (le serveur n'accepte rien d'un mort).
  - **Couches de textures** (corrige la note du J16a) : le client demande la limite réelle de la carte ; le pack compte maintenant 557 couches. Si la carte en a moins, les animations et variantes qui ne tiennent pas sont abandonnées et une texture absente montre l'image « texture manquante », jamais celle d'un autre bloc, avec un avertissement clair au journal. Plusieurs tableaux : écarté, chaque face coûterait un choix de tableau pour des cartes qui n'existent presque plus. Vérifié en bridant la limite à 300.

## D139 — Une teinte au rendu plutôt qu'une image par couleur (v0.3, jalon 16c)

- Un bloc coloré garde un identifiant par couleur (`strata:red_wool`), mais les seize partagent **une texture grise** multipliée par la couleur de la teinture (`Paint.tint`), dans le maillage, les modèles, les particules et les icônes. Un pixel d'alpha 254 n'est jamais teint (hampe d'une bannière).
- `dyes/*.ron` : couleur, ordre, objet. Une famille qui déclare `colors` est déclinée dans toutes les teintures des packs. L'ordre des teintures est celui des listes (créatif, livre).
- **Mesures** : 557 couches avant, **634** après (dont 35 environ pour les tableaux et 16 pour les motifs) ; une image par couleur en aurait demandé environ 100 de plus. Mémoire du tableau en 16 × 16 avec mipmaps : 0,73 Mio → 0,83 Mio. États : 3 437 → **6 001**. Objets-blocs : 304 → **497**.
- `white_carpet`, `white_terracotta`, `orange_`, `yellow_` et `red_terracotta` gardent leur identifiant : les anciens mondes ne changent pas.
- La laine du métier à tisser (`strata:wool`) reste un ingrédient ; le bloc est `white_wool`, fait de quatre laines.
- Terre cuite et béton ont dalle, escalier et muret ; laine : tapis et bannière ; verre et poudre : le bloc seul.

## D140 — Teintures, toutes accessibles (v0.3, jalon 16c)

- **Aucune source ajoutée** : fleurs, champignon, cactus, charbon et deux roches suffisent. Un test (`worldgen/tests/dyes.rs`) génère des colonnes, part de ce qu'elles contiennent, applique les recettes et exige les seize.
- Mélanges de deux teintures donnant deux : ni gain ni perte. Un test interdit tout gain de matière par aller-retour.
- Apprendre une couleur d'une famille apprend les autres (groupe de recettes). Progrès « fleur » et « première teinture » pour découvrir le reste sans wiki.

## D141 — Béton : poudre durcie par l'eau (v0.3, jalon 16c)

- Champ `hardens` d'un bloc : au contact de l'eau, la mise à jour de blocs le remplace. La poudre tombe comme le sable et durcit où elle s'arrête. Lave et autres liquides : sans effet.

## D142 — Tableaux (v0.3, jalon 16c)

- Un seul objet. Chaque image est un bloc du pack (`blocks/painting*.ron`) avec sa taille et son dessin (formes simples peintes au chargement) ; un état par morceau et par côté, donc rien à garder à côté du bloc.
- À la pose, la première image ; **utiliser** le tableau passe à la suivante qui tient sur le mur libre, sans coût. Casse, mur perdu ou feu : l'ensemble part, comme les moitiés d'une porte (D135), et rend un tableau au plus.
- Pas de titre : seulement des noms descriptifs. Aucun lore.

## D143 — Bannières et métier (v0.3, jalon 16c)

- Couches = liste (motif, teinture) dans les données de la pile, puis de la case (`strata:banner_layers`), donc coffre, sauvegarde et objet au sol sans code en plus. À la lecture, motifs ou teintures inconnus sont écartés et la liste coupée à six.
- **Hauteur d'un bloc**, et non deux : aucune moitié à lier. Le dos est uni.
- Le métier est un poste comme le tailleur : trois cases, liste de choix (`ChooseCut`), résultat ; aucun message nouveau côté client. Le serveur vérifie poste, portée, choix et ingrédients. La troisième case copie une bannière sur une bannière unie.
- `BlockDisplay::Banner` décrit les motifs d'une case. **`PROTOCOL_VERSION` 20.**
- **Dessin** : un rectangle teint par couche, dans le tampon de l'encre des panneaux (refait seulement quand la vue change), même plafond de nombre par préréglage. Distance triple de celle des panneaux : un motif se reconnaît de plus loin que du texte et ne coûte que six rectangles. 0 coupe tout.
- **Pas fait** : lits colorés (un lit a deux moitiés et ses propres textures, à redessiner en gris) ; motifs sur la bannière au sol ou en main (la bannière unie y est montrée ; l'inventaire et l'infobulle les montrent).
- **Tests (J16c)** : `core/families/colors_tests.rs`, `core/crafting/banner_loom_tests.rs`, `core/updates/hardening_tests.rs`, `worldgen/tests/dyes.rs`, `server/game/{paintings,banners}_tests.rs`, `client/{banner_cloth,world/displays}`. Scènes `colours.ron` et `paintings.ron` ; captures `screenshots/v0.3-{colours,banner-loom,paintings}-{ultra,ds}.png`.

**Revue du J16c** (corrections, v0.3) :

  - **Tableaux dupliqués** : plusieurs blocs tombés dans le même tick sur un tableau rendaient un tableau par case. `settle_falls` ne rend qu'un objet par tableau (premier bloc et coin). Portes, lits, échelle pliante et tente n'avaient pas le défaut (testés).
  - **Tableau à cheval sur une colonne absente** : il est revérifié à l'arrivée de sa colonne ou d'une voisine ; les cases orphelines partent sans objet.
  - **Verre coloré en objet** : le cadre n'était pas teint (alpha entre les deux). Seul l'alpha 254 échappe à la teinture, dans les modèles comme dans les blocs. La vitre elle-même reste invisible au sol et sur étagère, comme celle du verre ordinaire : les modèles n'ont pas de transparence.
  - **Verres de couleurs différentes** : une seule face entre deux, celle du plus petit identifiant, donc la même des deux côtés d'une section. Les faces translucides se voient des deux côtés.
  - **Poudre de béton** : elle durcit aussi dans l'eau qu'elle remplace, posée ou tombée (flaque d'une case).
  - **Scène des couleurs** : plus de croix rouge sur fond blanc, emblème protégé. Le joueur reste libre de ses motifs.
  - Motifs résolus pour les seules bannières gardées par le plafond ; règle des tableaux sans allocation par changement ; motifs vidés avec le monde.
  - Erreurs de pack : fichier cité pour une teinture ; plus de 256 teintures ou motifs, atlas d'interface plein et motif inconnu dans une scène sont signalés.
  - `server/game/settling.rs` regroupe la pose de blocs et ses suites ; `Column::find` cherche des blocs dans une colonne par la palette (feux, tableaux).

## D150 — Paliers de `/kit` en pack, `/know all` sans annonce (v0.3, jalon 17)

- `loadouts/<nom>.ron` : ce qui est porté, la main gauche et les objets. Paliers `start`, `iron`, `diamond`. Ce qui ne tient pas dans l'inventaire tombe au sol.
- `/know all` révèle recettes et statistiques sans annonce ni progrès : c'est un outil de test.

## D151 — Crate `balance` (v0.3, jalon 17)

- Binaire sans GPU. Aucune dépendance nouvelle : le CSV tient en quelques lignes, `clap` et `serde` servaient déjà.
- **Coûts** : un seul graphe de procédés (établi, stations, fours, taille, kits, travail du sol…), le moins cher gagne. Boucle gagnante ou objet dépendant de lui-même : erreur, donc échec du test. Le charbon de bois n'est pas compté comme combustible, sinon son coût dépendrait de lui-même.
- **Objets sans source** : liste explicite dans `crates/balance/src/tests.rs`. Un nouvel objet impossible à obtenir fait échouer le test.
- **Rareté** mesurée sur 2 592 colonnes de 8 graines, jamais déduite des fichiers.
- Rapport et noms de colonnes en français, dans le code : c'est un outil de développement, pas un texte du jeu.
- Monstres, boss et sorts : ni table ni code tant qu'ils n'existent pas.

## D152 — Estimation de la progression (v0.3, jalon 17)

- Hypothèses du joueur moyen (`player.rs`) et tolérance (facteur 1,5) écrites **avant** le premier calcul de progression, puis laissées telles quelles.
- « Palier atteint » = pioche, hache, pelle, épée et armure de plates. Le document de règles ne le précise pas ; **à confirmer par l'utilisateur**, car le verdict en dépend.
- **Définition retenue pour l'instant** : équipement complet (l'utilisateur pourra en changer). Résultats actuels : 0,86 h (fer) et 4,22 h (diamant), voir D156 ; les premiers chiffres (0,94 h et 3,67 h) dataient d'avant la revue.
- Signalé à la première version, traité par D154 et D155 : objets sans source, ensemble de diamant au-dessus du plafond.

## D153 — Mondes de test (v0.3, jalon 17)

- Décrits en pack (`test_worlds/`), écrits par `balance -- worlds`, versionnés dans `test-worlds/` (environ 70 Ko en tout) : sans bloc modifié, une sauvegarde ne contient que la graine et le joueur.
- Un test ouvre les fichiers versionnés avec le vrai serveur : un changement de format qui les casse se voit aussitôt. À régénérer à chaque version.

### Revue du J17

- **Coûts** : l'usure des outils entre dans chaque coût (usage ÷ utilisations × prix de l'outil) ; les prix se recalculent jusqu'à se stabiliser. Un outil qui dépense plus d'un minerai qu'il n'en rapporte est écarté (la pioche en or sur l'or).
- **Progression** : l'escalier n'est creusé qu'une fois et se prolonge ; les allers-retours d'un palier sont partagés entre ses deux étapes ; toutes les pioches usées sont payées, y compris le fer de celles usées pour le diamant.
- **Grottes** : le sol sous les feuillages et au-dessus de la lave n'est plus compté. Il gonflait le temps de recherche : le diamant tombait en réalité à 2,83 h, hors cible.
- **Tableaux périmés** : le rapport porte l'empreinte des fichiers `.ron` des packs, hors dossiers cosmétiques (textures, langues, sons…). Un test échoue si elle ne correspond plus et cite la commande à lancer. Un changement du seul code de `balance` n'est pas détecté.
- **CSV** pour tableur français : UTF-8 avec BOM, `;`, virgule décimale.
- **Combustibles** : le seau de lave n'est pas compté dans les coûts, comme le charbon de bois (il faut du fer fondu pour le faire, et le trajet jusqu'à la lave n'est pas chiffré).
- Stations exigées aussi pour la cuisson et la taille. Les trousses n'en demandent pas : elles s'utilisent sur le bloc posé, déjà compté comme ingrédient.
- `/kit` : nom traduit (`loadout-<espace>-<nom>`), identifiant complet hors `strata`. Mondes de test fer et diamant marqués « commandes utilisées ». Règle d'usure de l'armure partagée (`ArmorRules::wear`).

## D154 — Seau, briquet et lanterne en survie (v0.3, jalon 17)

- Seau : 3 lingots de fer. Briquet : 1 lingot et 1 silex. Lanterne : torche et 8 pépites de fer. Les trois recettes viennent avec le progrès « Forger le fer ».
- **Silex** : nouveau matériau, une chance sur huit en cassant du gravier (le gravier n'est alors pas rendu). Environ 5 s par silex : ni attente ni abondance.
- Progrès « seau » (rempli d'eau ou de lave ; apprend l'amélioration de réservoir et le module d'économie, que le seau rend fabricables) et « briquet ».
- Pages « cordages » et « écriture » : dans le coffre du camp, comme prévu par D122. Note à la lune : deuxième note du coffre, texte `[LORE À ÉCRIRE]`, emplacement à valider.
- **Pierre lumineuse** : pas de source. La lanterne éclaire autant et l'Infernum (v0.10) est son lieu naturel. Les autres objets sans source le sont exprès ; la raison de chacun est dans `crates/balance/src/tests.rs`.

## D155 — Protection : le plafond ne mange plus les bonus (v0.3, jalon 17)

- Baisser seulement les plates de diamant ne suffisait pas : le bonus d'ensemble (+4) oblige à rester sous 16 pour tenir dans les 20 points comptés, soit au niveau du fer (15), et le renfort compte **par pièce** (jusqu'à +12).
- Deux changements : plates de diamant 20 → **18** (3 / 7 / 5 / 3) et 4 % → **3 %** par point, donc plafond de 80 % à 27 points au lieu de 20.

| Ensemble, bonus compris | Avant | Après | Après, renfort I partout |
|---|---|---|---|
| Plates de fer | 18 pts, 72 % | 18 pts, 54 % | 22 pts, 66 % |
| Écailles de diamant (plus légères) | 19 pts, 76 % | 19 pts, 57 % | 23 pts, 69 % |
| Plates de diamant | 24 pts, 80 % (plafond) | 22 pts, 66 % | 26 pts, 78 % |

- Toute armure protège donc un peu moins. À revoir avec les monstres (v0.4), qui n'existent pas encore. Les renforts II et III sur quatre plates de diamant touchent le plafond : ils servent surtout à durer, ou à l'atteindre avec moins de pièces.

## D156 — Diamant plus rare (v0.3, jalon 17)

- Après la revue, l'équipement en diamant complet sortait à 2,83 h, sous la limite de 3,33 h. `per_column` des filons de diamant : 1,2 → **0,7**. Hypothèses inchangées.
- **Résultat** : fer 0,86 h (cible 1 h), diamant 4,22 h (cible 5 h), équipement complet. Première pioche : 0,17 h et 1,3 h.
- L'estimation reste sensible au joueur : de 2,86 h (grottes seules) à 8,34 h (tunnels seuls) pour le diamant.
- Le monde d'une graine change (test `golden` mis à jour) : dans un monde existant, seules les colonnes pas encore visitées ont la nouvelle rareté.

## D157 — Manques comblés avant la clôture (v0.3, jalon 18a)

- **Test de bout en bout** : `server/integrated/diamond_tests.rs` joue du monde neuf à la pioche en diamant par les messages du client (`ClientMessage`), commandes interdites. Seul le terrain est préparé ; l'inventaire n'est jamais touché.
- **Options sans effet** : `monsters`, `away_death`, `discover_spells` et `discover_bestiary` quittent l'écran de création et `/gamerule`. Les champs restent dans `WorldMeta` : aucune sauvegarde ne change. À remontrer avec leur contenu (v0.4, v0.9, v0.10).
- **`discover_lore`** : « tout connu » ajoute au journal envoyé au client les notes non lues, à la suite. Le journal sauvegardé ne contient que les notes lues. Le créatif connaît tout, notes comprises.
- **Recettes apprises par l'arbre** : tout objet que l'arbre demande de fabriquer est connu d'emblée, appris (page ou récompense) ou décrit dans l'indice. Un test le vérifie. Une récompense de plusieurs recettes n'affiche que leur nombre dans l'arbre ; une annonce groupée les nomme, comme pour une page.
- **Écran des progrès** : état et récompense sur deux lignes séparées ; ensemble, ils débordaient sur l'indice.
- **Annonces de savoir** : au-delà d'un nom, « … (et 3 de plus) ». La liste entière sortait de l'écran après `/kit iron` ; le journal les nomme toutes.

### Revue du J18a

- **Recettes des progrès jamais perdues** (`server/game/rewards.rs`) : à l'ouverture d'un monde, les `reward.recipes` de tous les progrès accomplis sont réapprises sans annonce, ni expérience, ni objet. Elles sont aussi retenues quand `discover_recipes` est coupée, pour le jour où l'option revient.
- **Option `advancements` coupée** : un second suivi (`recipe_progress`), ni montré ni sauvegardé, évalue les seuls progrès qui ont encore des recettes à apprendre. Au chargement, il se déduit des recettes connues. Rien n'est accompli dans l'arbre : à la remise en marche, les progrès gardent leur récompense entière.
- **Recette enseignée ≠ recette découverte** : une récompense (`Event::TaughtRecipe`) n'accomplit pas « Nouvelle recette », sinon le premier établi le donnerait. Elle compte pour un progrès qui demande cette recette précise.
- **Toutes les recettes du pack sont enseignées sans le camp** : départ, récompense d'un progrès qui ne dépend pas de la note du camp, ou indice (pioches en fer et en diamant, porte). Un test parcourt toutes les recettes. Les pages du camp ne sont plus qu'une avance.
- **Rien n'est effacé par une pose** : un seau ou un bloc ne va que dans l'air, un liquide, le feu ou une plante remplaçable (`Game::gives_way`). Une torche, une lanterne, un feu de camp ou un panneau refuse la pose. Un test parcourt tous les blocs.
- **Le seau « dessale » l'eau de mer** : choix de design, inchangé. Le sel est une propriété du biome, pas du bloc d'eau. Le seau ne se boit pas et ne remplit pas de gourde : il faudrait d'abord verser la source, et une source versée suit son biome. Marquer le seau n'aurait donc aucun effet. Transporter de l'eau de mer loin de la mer pour la boire coûte trois lingots ; à revoir si l'équilibrage de la soif le demande.
- **Protection** : valeur par défaut du code alignée sur le pack (3 % par point, D155).

## D158 — Modèles articulés et animation (v0.4, jalon 1a)

- **Trois nouvelles catégories de pack** : `rigs/` (os, cubes, attaches), `skins/` (textures dépliées), `animations/`. Les `models/` en boîtes des bateaux et du mannequin restent tels quels. Tout est lu à travers les packs de contenu **puis** les packs de ressources : un modèle ne change que l'apparence, jamais la boîte de collision.
- **Rôles plutôt qu'espèces** : une animation bouge des rôles (`leg`, `head`, `wing`…), un os dit quels rôles il joue, avec sa `phase`, son `gain` et son `mirror`. Une seule animation sert à tous les quadrupèdes. Un rôle de l'os que l'animation ne connaît pas est une erreur (faute de frappe) ; l'inverse est permis (une vache sans crinière).
- **Coordonnées absolues** : pivots et cubes sont donnés dans le modèle au repos, comme dans Blockbench. Les os peuvent être écrits dans n'importe quel ordre. Angles en degrés `(tangage, lacet, roulis)`, de même sens que le regard du joueur.
- **Points d'attache fermés** : `MainHand`, `OffHand`, `Head`, `Neck`, `Chest`, `Back`, `Mouth`, `Seat`. C'est le code qui y accroche les choses : un nom inventé est une erreur de lecture.
- **Peaux à part du tableau de textures** : elles ont chacune leur taille (16 à 512 px), le tableau des blocs n'a qu'une résolution. Un PNG peut être un multiple entier de la taille annoncée. `Recolor` change les rampes d'une peau dessinée (pelages, laines).
- **Pas de saut** : la vitesse et le regard sont lissés, les poids des mouvements en découlent. Le pas avance avec la **distance** parcourue, pas le temps : les pieds glissent peu. Une attaque relancée avant sa fin s'efface sous la nouvelle ; une troisième pendant cet effacement (0,15 s) est ignorée.
- **Attaque, blessure** : jouées une fois, adoucies aux deux bouts. **Mort** : atteinte puis tenue. `air` et `rest` ajoutés dès maintenant pour les oiseaux, la nage, les familiers assis et le sommeil.
- **Entités lointaines** : `detail` va de 1 à 0 et retire peu à peu le regard et les pistes `fine`. Gain mesuré faible (environ 20 %) : au loin, mieux vaut surtout calculer moins souvent.
- **Mesure** (banc `rig`, machine cloud) : 100 créatures par image, 0,11 ms de près, 0,09 ms au loin.
- **Rayon d'élimination** : somme des longueurs le long de la chaîne d'os, valable pour toute pose, donc large (3,8 blocs pour la vache). Remplacé par `Rig::reach` (D159).
- **Laine et armures** : prévues comme un second modèle, aux mêmes os et aux cubes gonflés (`inflate`), posé avec les matrices du premier. Champ `over` et contrôle des os au chargement : D162.

## D159 — Dessin des créatures (v0.4, jalon 1b)

- **Espèce → modèle** : `EntityDef` a soit `rig`, soit `model` et `texture`. Un `rig` inconnu (pack de ressources cassé) est signalé et l'espèce reste en jeu, dessinée comme une boîte magenta à sa taille : un pack d'apparence ne retire jamais une espèce. `strata:cow` et `strata:zombie` existent comme espèces, sans rien qui les fasse apparaître avant les jalons suivants ; la scène `creatures` les montre.
- **Instances** : tous les modèles dans un seul tampon de sommets, envoyé au chargement. Par image : un tampon des matrices d'os (`storage`, 48 octets par os) et une instance de 60 octets par créature ; un appel de dessin par modèle. Le numéro du premier os est dans l'instance et non déduit de `instance_index`, dont le sens change entre Vulkan et DX12.
- **Plafond** : 16 384 os par image (0,8 Mo réservés une fois, donc une liaison qui ne change jamais), soit plus de 1 000 créatures. Au-delà, les plus éloignées ne sont pas dessinées.
- **Peaux en atlas** (étagères ; taille et plafond revus en D162), sans mipmaps : leurs tailles vont de 16 à 512 px, un tableau de textures gaspillerait. La place dans l'atlas est donnée par instance : un même modèle pourra porter plusieurs peaux. `max_texture_size` réduit aussi les peaux plus fines que lui, `density` comprise.
- **Éclairage** : même `light.wgsl` que les blocs ; l'ombrage des faces est mélangé selon la normale, égal à celui des blocs quand la face est droite. Lumière de la cellule des pieds, comme les autres entités. Pas d'ombre au sol : aucune entité n'en a.
- **Élimination** : `Rig::reach` remplace `Rig::radius`. Cylindre autour des pieds, calculé au chargement en suivant chaque coin de cube le long de ses os avec l'angle et le glissement les plus grands que l'animation permet ; un second, plus large, sert aux mourants. Vache : 1,7 bloc au lieu de 3,8. C'est une borne, pas un échantillon : rien ne disparaît au bord de l'écran.
- **Niveaux de détail** : la position glisse à chaque image, seule la pose est calculée moins souvent. Animation complète : chaque image jusqu'à 16 blocs, puis 30, 15 et 8 fois par seconde ; réduite : chaque image jusqu'à 6 blocs, puis 15, 10 et 5. Chaque créature a son décalage, tiré de son numéro.
- **Réglages** : `creature_distance` (16 à 160 blocs ; très bas 32, bas et DS 48, moyen 64, élevé 80, ultra 112) et `animation_quality` (désactivée, réduite, complète ; réduite pour très bas, bas et DS). Désactivée : pattes immobiles, mais les morts tombent. Bateaux et mannequins ne dépendent pas de cette distance.
- **Vitesse des pattes** : distance réellement parcourue vers l'avant à l'écran, divisée par le temps. Être poussé de côté ne fait donc pas marcher. Plus de 8 blocs en un tick est une téléportation : ni glissement, ni pas.
- **Protocole 21** : `EntityLooked` (regard, envoyé à part car la plupart des entités n'en ont pas) et `EntityActed` (`Attack`, `Hurt`, `Die`). Après `Die`, le client garde la créature jusqu'à la fin de sa chute même si `EntityRemoved` suit aussitôt ; elle ne peut plus être visée. Aucun serveur ne les envoie encore : ce sera le travail des jalons 3 à 8.
- **Pause** : les entités s'arrêtent maintenant avec le monde (les objets au sol tournaient encore).
- **Mémoire** : les tampons d'une image sont gardés d'une image à l'autre ; un test vérifie qu'ils ne sont pas réalloués. Compter toutes les allocations demanderait un allocateur `unsafe`, donc ce n'est pas fait.
- **Mesure** (banc `creatures`, machine cloud, sans l'envoi à la carte) : 100 créatures par image, 0,12 ms de près, 0,04 ms au loin, 0,02 ms au loin en animation réduite, 0,005 ms hors champ.

## D160 — Modèle du joueur et objets tenus (v0.4, jalon 2a)

- **`strata:player`** : 31 pixels de haut pour 1,8 bloc (densité 17,2), yeux à 1,62. Peau 64×64 dont les places sont **définitives** (tableau dans `docs/guide-textures.md`), deux couches par partie. Jambes gauche et droite ont chacune leur place. Voyageur en veste verte et écharpe rouille : apparence provisoire, sans lore.
- **Rampes `player_*`** : peau, cheveux, chemise, veste, écharpe, pantalon, bottes. Un `Recolor` suffit à changer une couleur (base de l'éditeur J2c).
- **Format d'animation étendu**, sans cas particulier : mouvements `swim` et `climb`, couches `sneak`, `work`, `consume` ajoutées par-dessus, `swap` joué une fois. Tous optionnels : la vache et le zombie n'ont pas changé.
- **Bras à la première personne : un second modèle** (`player_hands`), même peau, origine à l'œil. Plutôt que le bras du corps, qu'il faudrait tordre pour le garder à l'écran.
- **`grips/`**, 34e catégorie de pack (apparence, donc aussi dans les packs de ressources) : prise par famille ou par objet, au corps et à la première personne. La main secondaire est le reflet de l'autre.
- **`ModelPlace`** (origine et matrice complète) remplace position et cap dans `ModelPipeline`. L'ombrage reste celui du modèle au repos : il ne clignote pas quand la main bouge.
- **Images épaissies** : bord par pixel, 32 au plus par côté, fabriquées à la première prise en main.
- **`PlayerView`** (protocole, sérialisable) : posture, accroupi, objets tenus, tâche. Avec la place, le regard et les actions déjà définis, c'est tout ce qu'il faut pour dessiner un joueur. Aucun message ne l'envoie encore (v1.0).

## D161 — Vues et caméra (v0.4, jalon 2a)

- **F5 change la vue**, comme attendu dans ce genre de jeu ; le rechargement des ressources passe à **F6**. Manette : **croix droite**. La croix gauche et droite ne déplacent donc plus le joueur en jeu (le stick gauche le fait). Les anciens fichiers de réglages sont convertis, sauf si le joueur avait déjà donné ces touches à autre chose.
- **Vue, distance et balancement** sont des réglages d'interface, gardés d'une partie à l'autre.
- **Yeux et caméra séparés** : visée, minage et lumière tenue partent des yeux ; rendu, son, brouillard, chargement et icône du monde suivent la caméra.
- **Collision** : boîte de 20 cm contre les formes exactes ; limite dure à chaque image, approche en douceur annoncée par une boîte plus large (à l'horizontale seulement, sinon tout tunnel de deux blocs rapprocherait la caméra).
- **Corps caché à moins de 0,7 bloc des yeux** : les bras le remplacent, comme à la première personne.
- **Bras** : champ de vision fixe de 65°, élargi sous un rapport d'image de 1,6 ; tranche de profondeur 0,96 à 1 ; ni mur ni brouillard devant.
- **Captures** : ni bras ni corps sans `--view`. Les captures de référence antérieures restent donc comparables. Les scènes de bench n'en montrent pas non plus : les mesures restent comparables.

## D162 — Corrections de la revue du jalon 1 (v0.4)

- **Modèles superposés** : un modèle à enfiler nomme celui qu'il recouvre (`over`). Ses os n'ont qu'un nom et des cubes, attachés au chargement aux os du modèle de dessous : ses matrices sont justes par construction, quel que soit l'ordre des os. Un os inconnu, un pivot ou un parent différent est une erreur du pack, et le modèle est écarté. Un modèle `over` ne peut pas en recouvrir un autre.
- **Ce qui est porté** (`Outfit`) est gardé **par nom** : les numéros changent au rechargement des packs. Les couches partagent les matrices de la créature. Elle est dessinée avec tout ce qu'elle porte, ou pas du tout.
- **Budget d'une image** : 16 384 os et 4 096 modèles (couches comprises), dont 128 os et 64 modèles réservés au joueur, ajouté en dernier.
- **Élimination** : cylindre qui contient le modèle et ses couches, plus une marge pour ce qui est accroché sans être une couche (objet tenu). Le glissement d'un os sous un parent tourné au repos est maintenant suivi dans le bon sens.
- **Échelle par créature** dans l'instance, pas dans les os : les normales restent justes. Elle joue sur l'élimination, la cadence et la vitesse des pattes ; une grande créature se voit de plus loin d'autant. **Bébé à grosse tête : un modèle séparé** (mêmes rôles, même animation, même peau), en plus de l'échelle. Une échelle d'os demanderait un champ de format, des normales à corriger et une borne d'élimination plus complexe, pour un résultat moins libre.
- **Atlas des peaux** : 4 096 pixels de côté au plus (64 Mo), pas forcément carré, écrit directement sur la carte sans copie entière en mémoire. S'il déborde, les plus grandes peaux sont réduites de moitié en moitié, avec un avertissement ; jamais celle du joueur. Une peau n'est réduite que si elle reste au moins aussi fine que `max_texture_size` : celle du joueur (17,2 px par bloc) garde donc sa taille à 16.
- **Peau choisie en jeu (J2c)** : 512×512 pixels réservés dans l'atlas, remplis par `CreaturePipeline::set_custom_skin`. Une texture à part aurait demandé une seconde liaison et un appel de dessin de plus.
- **Erreurs de la carte** : `Gpu::guarded` retient les erreurs de validation et de mémoire. Un chargement refusé laisse les créatures d'avant.
- **Rechargement des packs** : l'animation, le regard et la mort en cours continuent ; seule la pose est refaite.
- **`phase` d'un os** : reste une part d'**onde**, la documentation était fausse. La multiplier par la fréquence mettrait les deux jambes d'accord dans la nage du joueur.
- **Mort** : 5 s au plus. **PNG** : taille contrôlée sur l'en-tête, avant toute allocation.
- **Tests sans carte** : le moteur factice `noop` de `wgpu`, pour les tests seulement, vérifie les ressources sans GPU.
- **Captures** : 0 à 3 pixels changent par image. L'atlas a changé de taille, et l'arrondi choisit l'autre texel quand un pixel tombe juste entre deux.

## D163 — Équipement visible (v0.4, jalon 2b)

- **`worn_looks/`**, 35e catégorie de pack (apparence, donc aussi dans les packs de ressources) : objet → modèles enfilés. Le code ne connaît aucun nom d'armure. Un test échoue si une pièce du pack n'a pas d'apparence ; seuls les anneaux, trop petits, en sont dispensés.
- **Un modèle par poids, une peau par matériau** : la silhouette dit le poids, la couleur dit le palier. Bottes spéciales : chaussures légères, recolorées ou avec crampons. Sacs : même forme, boucles et bords de la couleur du palier.
- **Remplacement par (objet, modèle habillé)** : un pack qui habille un monstre avec un plastron ne déshabille pas le joueur. `skins` donne une peau par modèle. Une erreur dans l'apparence d'un objet garde celle des packs d'avant. Liste vide : objet caché.
- **`unless`** regarde ce qui **se voit** à un emplacement, pas ce qui l'occupe. Une clé qui ne nomme aucun modèle du fichier est une erreur.
- **Sac et cape ensemble** : le sac l'emporte, il ne reste que le col. Plastron : cache l'amulette et les bretelles.
- **Cape en deux os** (`cape`, `cape_end`) dans le squelette du joueur, animés par la vitesse et bornés. Pas de tissu simulé : plus cher, et impossible à borner pour l'élimination.
- **Rien ne clignote** : un test vérifie que deux faces portées ensemble ne sont jamais dans le même plan.
- **Budget** : 10 os pour le joueur, ses vêtements n'en ajoutent aucun ; 8 modèles au plus avec tout l'équipement. Banc `creatures`, 100 joueurs de près : 0,079 ms nus, 0,120 ms en plates avec ceinture et cape (machine cloud, sans l'envoi à la carte).
- **Pièce cassée** : elle ne se voit plus, comme elle ne protège plus. **Mort** : l'armure reste pendant la chute, bien que l'inventaire se vide au premier instant.
- **Au sol** : le corps monte de ce qui dépasserait sous ses pieds (calcul sur la pose), plutôt qu'une animation par sac.
- **Animation plus ancienne que le modèle** : un rôle inconnu est signalé et son os reste immobile ; auparavant tout le joueur était figé.
- **Assis** : les yeux sont exactement à la hauteur debout (1,62 au-dessus du pied de la chaise), contre 1,66 avant. Le modèle descend de 0,04 bloc, les cuisses entrent un peu dans l'assise. S'asseoir est refusé avec un message s'il n'y a pas 1,8 bloc libre.
- **Teinte** : `SeenItem` (objet montré, teinte facultative) va de `PlayerView` jusqu'à l'instance de dessin (72 octets), où elle multiplie la peau. Rien ne la remplit avant J2d.
- **Portrait sans carte graphique** (`rig::draw`) : sert à l'inventaire et au wiki (`--render-worn`, en 0,3 s, sans lavapipe). Le panneau tient à côté de l'inventaire à 800 × 480. Redessiné seulement si l'équipement change.
- **Bâtons (v0.9)** : attache `Slung` en travers du dos ; prise par objet nommé dans `grips/`, sans nouvelle famille tant qu'aucun objet ne la demande.
- **Corrections de J2a** : F3 donne la place du joueur et non celle de la caméra ; une cinématique ne tourne plus le corps et finit aux yeux ; l'option « Animation des créatures » ne fige pas le joueur ; deux seuils évitent que bras et corps alternent, et les bras ne se voient plus de face contre un mur ; les prises suivent la priorité des packs ; la tente arrête la caméra (`stops_camera`).
- **Captures** : 14 vues `worn-*`, et l'inventaire. `player-sitting` refaite (modèle abaissé) ; les autres `player-*` et `creatures-*` ne changent que de 0 à 4 pixels, elles sont gardées.

## D164 — Apparence du joueur : images et éditeur (v0.4, jalon 2c)

- **Deux catégories de pack** : `skin_parts/` (pièces peintes l'une sur l'autre) et `skin_colors/` (rampes que le joueur recolore). Apparence seulement, donc ouvertes aux packs de ressources.
- **Description, pas image** : `SkinDesign` garde des noms et des couleurs, moins de 1 Ko. Une pièce ou une couleur disparue des packs redevient la première de sa sorte.
- **Une couleur choisie, une rampe déduite** : elle prend la place de la teinte du milieu, les autres gardent l'écart de la palette.
- **Image refusée plutôt que réparée** : un trou dans la peau de base est annoncé avec son pixel. Le boucher en silence donnerait un résultat que le joueur ne comprend pas. Contrôles dans l'ordre : nom sans chemin, fichier ordinaire, 4 Mo, signature, taille annoncée (avant toute allocation), décodage, trous.
- **Fichier absent** : apparence du jeu, choix gardé dans les réglages.
- **Aucune image écrasée** : `template-2.png`, `skin-2.png`… Seul le guide, dans son sous-dossier, est remplacé.
- **Multijoueur (v1.0), non codé** : la description voyage telle quelle ; le serveur bornera le nombre d'entrées et la longueur des noms. Une image voyagera une fois, désignée par son empreinte, demandée par ceux qui ne l'ont pas ; mêmes contrôles à la réception, taille limitée par le serveur, et réglage pour ne pas afficher celles des autres.
- **Aperçu** sans équipement, dessiné par le processeur ; il ne tourne pas seul avec « Réduire les effets caméra ».
- **`skins/player.ron`** reste une recette à part, qui répète la frange et la tenue de voyage : un pack peut remplacer l'une sans l'autre.
- **Captures** : `--skin <image|nombre>` et `--skin-menu <choose|editor>`, images d'essai dans `docs/captures/skins/`.

## D165 — Emplacements d'apparence (v0.4, jalon 2d)

- **Cinq emplacements** (tête, buste, jambes, pieds, cape), slots 47 à 51 de l'inventaire du joueur. Ils sont lus par `PlayerInventory::seen` seulement : statistiques, ensembles, poids et usure ne regardent que ce qui est porté, sans exception à écrire.
- **Pas pour le sac, la ceinture ni le collier** : un sac posé là cacherait son contenu, les deux autres sont trop petits. On peut les **masquer**, comme les cinq autres (`hidden`, gardé dans la sauvegarde).
- **L'objet y est rangé pour de vrai** : mêmes clics, mêmes contrôles et même règle du monde à la mort que l'équipement (gardé, au sol ou en tombe). Une pièce cassée posée là se voit quand même ; Maj-clic la remet dans le sac, jamais dans l'équipement.
- **Anciennes tombes** : elles rangeaient leurs objets en vrac juste après l'emplacement 46. La tombe note maintenant le nombre d'emplacements du joueur (`strata:slots`, 47 si absent), sinon ces objets seraient arrivés dans l'apparence.
- **Panneau** ouvert par « Tenue », à gauche de l'inventaire et fermé par défaut.

## D166 — Teindre l'équipement (v0.4, jalon 2d)

- **Au métier à bannières** : il prend déjà « un objet et une teinture » et montre le résultat ; ses trois cases suffisent (pièce, teinture, seconde teinture à mélanger). Une station de plus n'apporterait rien ; la table d'artisanat n'aurait pas montré la couleur avant de payer.
- **Prix** : une ou deux teintures. Retirer la couleur est gratuit : la teinture est perdue, l'essai ne doit pas coûter la pièce.
- **La pile garde les noms des teintures**, triés et sans doublon (`strata:dye`), pas une couleur : bleu et rouge donnent le même objet que rouge et bleu, et un pack qui change une teinture change l'équipement déjà teint. Couleurs différentes : pas d'empilement (règle générale des données). L'enclume clone la pile, donc la couleur survit à l'amélioration et à la réparation.
- **Mélange** : moyenne quadratique, plus claire et plus proche de l'œil que la moyenne simple.
- **Un client créatif** ne peut poser qu'une couleur que le métier aurait donnée (teintures connues, triées, deux au plus, sur un objet qui se teint).
- **Bottes à crampons et de saut** (et toute recette, à une station ou à la grille, dont un ingrédient et le résultat se teignent) : le résultat garde la couleur. En posant les ingrédients, le jeu prend d'abord les piles sans données.
- **`dyeing/`**, 38e catégorie de pack (le pack le plus prioritaire décide pour chaque objet, comme `worn_looks/`) : les rampes qui prennent la couleur (cuir, tissu et laine entiers), ou des bandes de tissu peintes par-dessus (mailles : baudrier ; plates : tabard et cimier). Le métal reste donc reconnaissable. Le jeu en tire au chargement une peau grise et un calque d'icône ; un pixel d'alpha 254 n'est jamais teint (règle des blocs peints, reprise dans `creature.wgsl` et `rig::draw`). Une image PNG d'un pack est mise en gris en entier, faute de rampes.
- **Pas teints** : l'objet tenu en main et l'objet tombé au sol, dont le message ne porte que le numéro de l'objet. Ramassé, il a sa couleur.
- **Captures** : `--wear objet=teinture+teinture`, `--appear`, `--slots-menu <inventory|looks|loom>` et `--lay`.

## D167 — Chapeaux et vêtements décoratifs (v0.4, jalon 2d)

- **Six chapeaux et cinq vêtements**, catégorie `strata:clothes` : de simples objets `equip` sans `armor` ni `durability`. Rien de particulier dans le code ; un chapeau posé dans la vraie case de tête s'affiche aussi, au prix de la protection.
- **Coût proche d'une pièce de tissu** : décorer est accessible tôt, sans prendre la place d'une armure dans la progression. Au métier à tisser, déjà la station du tissu et de la laine ; le chapeau de paille et la couronne de fleurs à la grille, appris avec la première fleur.
- **Teinture sur la partie en tissu** : le ruban sur la paille, les pétales sur la couronne, tout le reste en entier, motifs clairs gardés.
- **Jupe en deux moitiés**, une par jambe : elle suit la marche sans être traversée.
- **Têtes de mobs (jalon 9)** : même recette. Un objet `equip: Some(Head)` sans armure, un fichier `worn_looks/` avec un modèle `over: "strata:player"`, et rien d'autre à coder ; l'emplacement d'apparence les accepte déjà. Les tests `clothes_tests.rs` vérifient la catégorie entière.

## D168 — Écran Apparence et réglages plus solides (v0.4, jalon 2d)

- **Aperçu équipé** (change D164) : en partie, il porte l'équipement visible, avec un bouton pour l'enlever. Depuis le menu principal, rien à montrer, donc pas de bouton.
- **Peau de l'éditeur trouée** (un pack a retiré `strata:body`) : refusée comme une image trouée, avec un message. Une pièce qu'un pack abîme laisse celle du pack d'avant (`PackSet::checked`).
- **Image gardée décodée** : relue quand on la choisit, sur demande et au rechargement des packs seulement.
- **Ouvrir le dossier** : `xdg-open` échoue sans rien dire. Le message rappelle donc toujours où est le chemin, sans prétendre qu'une fenêtre s'est ouverte.
- **Réglages lus partie par partie** : une partie illisible revient à ses valeurs par défaut, `graphics` à celles du préréglage. Pas de tolérance valeur par valeur : il faudrait un lecteur écrit à la main.
- **Fichier de réglages gardé** : dès qu'une partie est illisible, une copie exacte est faite à côté (`settings.toml.bad`, puis `.bad2`… sans jamais écraser une autre) et un message le dit au menu principal.
- **`base_preset`** : dernier préréglage choisi, gardé même quand les réglages sont personnalisés ; c'est le repli. Un ancien fichier ne l'a pas et ne distingue pas « personnalisé » de High : on prend le préréglage dont ses valeurs graphiques sont les plus proches.
- **Assis** : les cuisses sont relevées par l'animation (`rest`), la vue ne bouge pas.

## D169 — Créatures : espèce, physique et sauvegarde (v0.4, jalon 3a)

- **Une seule physique** : `Body` porte sa taille (`Stature`) et `step_with` reçoit des vitesses (`Gait`). Le joueur garde exactement ses valeurs. Une créature donne des `MoveInput`, comme un joueur : tout ce qui sera ajouté à la physique vaudra pour les deux.
- **Taille jamais écrite** (`serde(skip)`) : seul le corps du joueur est sauvé ou envoyé. Une créature la retrouve dans son espèce et son échelle.
- **`MobDef`**, champ `mob` d'`entities/` : une valeur fausse retire la créature, pas le type d'entité (même règle que les autres champs). `hostile` y est déjà, car le lit ne doit pas refuser le sommeil à cause d'une vache.
- **Courant** : il n'existait pas. `motion.current` (eau 1,6, lave 0,6 bloc par seconde voulus, soit environ la moitié en dérive) suit la pente de la surface, calculée par la physique partagée : client et serveur restent d'accord. Il touche donc aussi le **joueur**, qui peut nager à contre-courant. 0 le coupe. Les objets au sol et les bateaux n'y sont pas soumis.
- **`MoveIntent`**, un composant qui dure jusqu'à la prochaine écriture : la réflexion pourra tourner moins souvent que la physique. Une valeur non finie vaut « ne rien faire ».
- **Flotter est un réflexe**, pas une décision : l'espèce le dit (`floats`), sinon chaque comportement devrait y penser. La ligne d'eau est à 80 % de la hauteur des yeux (`WATERLINE`) et la poussée grandit avec la profondeur (`Gait::buoyancy`) : environ 77 % du corps est dans l'eau, sans oscillation, les yeux dehors à toute taille. Le joueur garde sa nage.
- **Sortir de l'eau** (`climb_out`) demande de nager vers la berge : un corps seulement poussé par le courant ne grimpe plus, joueur compris.
- **`Gait::careful`** : s'accroupir ne retient au bord que le joueur ; pour une créature, `sneak` veut dire descendre.
- **Vitesse bornée** à 200 blocs par seconde et par axe, à chaque tick : une sauvegarde abîmée ne fige plus le jeu.
- **Bloc arrivé sur un corps** : sortie par le plus court chemin (1,25 bloc au plus), sur deux côtés à la fois dans un coin, sans que son milieu traverse un bloc. Sans issue, il reste et étouffe.
- **Grandir** (`resize_mob`) attend la place (`Mob::growing`, sauvegardé, un essai tous les 8 ticks) ; rétrécir est immédiat.
- **Colonnes voisines absentes** : la créature attend, sans vieillir ni souffrir.
- **Foule** : tri le long de x, 48 voisins examinés et 8 poussées au plus par corps. Le joueur est poussé deux fois moins, car son client ne prévoit pas ces poussées, et un troupeau ne le pousse pas plus qu'une seule créature.
- **Mort** : `Die` puis `EntityRemoved` aussitôt ; la chute du corps n'existe que chez le client. Un coup tue aussitôt, même une créature en attente d'une colonne ; aucun soin ne ranime. Expérience et statistique seulement si un coup du joueur a fait des dégâts dans les 5 dernières secondes. Une cible se frappe si son milieu **ou** son sommet est visible.
- **Protocole 23** : posture et échelle dans `EntityState`, puis `EntityPosed`. `Posture` est celle du joueur. Portée : distance de vue, 160 blocs au plus, 8 de marge avant l'oubli. Une créature n'est présentée qu'une fois sa colonne envoyée.
- **`mobs/`, un fichier par région** au lieu d'`entities/<dimension>.ron` : des milliers de créatures lointaines ne sont ni en mémoire de jeu ni réécrites. Numéro de format ; fichier plus récent laissé intact, fichier abîmé mis de côté (`.damaged`, puis `.damaged2`…) ; une créature illisible n'écarte qu'elle-même, avec une copie du fichier ; une position trop haute est ramenée dans le monde, une créature qui ne peut pas revenir reste rangée ; espèce inconnue gardée jusqu'au retour de son pack. Les régions s'écrivent l'une après l'autre : un arrêt brutal entre deux peut dédoubler ou perdre une créature qui venait de passer de l'une à l'autre.
- **RON compact** : 1 000 créatures en 164 Ko et 3,0 ms au lieu de 467 Ko et 3,4 ms (cloud, release). Pas de tri des régions inchangées : l'âge de toute créature éveillée change à chaque tick.
- **Feature `bench`** : `mob_bench` et `ColumnLoader::insert` n'existent plus dans le jeu livré. `strata-server` se cite lui-même en dépendance de développement, donc `cargo bench --workspace` et `cargo test` s'en servent sans option.
- **`Mob::data`** (clé → valeur, comme les objets) : place de l'apprivoisement, du nom, de la couleur… Une clé que personne ne lit est gardée.
- **`/summon` avancé du J13** : les jalons suivants en ont besoin.
- **Mesure** (banc `mobs`, machine cloud instable) : 100 créatures en marche 0,33 à 0,46 ms par tick, 300 de 0,9 à 1,5 ms ; la part de la physique varie trop d'un passage à l'autre pour être chiffrée finement (de 40 à 90 %).

## D170 — Chemins des créatures : A* (v0.4, jalon 3b)

- **Dans `core` (`path/`)** : la recherche ne connaît qu'une grille (`Grid`). Elle se teste sans serveur, sur des dessins de blocs.
- **Hauteurs en seizièmes de bloc**, entières : dalles, escaliers, murets et barrières (1,5 bloc) suivent leurs vraies boîtes de collision, sans liste de cas. Un nœud est un coin de cellules et une hauteur de pieds ; un corps large occupe plusieurs cellules et se tient en leur milieu.
- **Coûts par espèce dans le pack** (`path` du `mob`) : eau, eau profonde permise ou non, danger, saut, chute maximale, portes, grimpe. Une valeur fausse retire la créature, comme les autres (D169). Ces nombres sont des ordres de grandeur, à régler en jouant.
- **Blocs évités** : tout bloc qui a une entrée `contacts/` (lave, feu, feu de camp), et ce qui le touche coûte plus cher. Le **cactus ne blesse personne aujourd'hui** (aucun contact dans le pack) : c'est un simple obstacle ; il sera évité dès qu'il aura son entrée.
- **Porte fermée** : un mur, sauf pour une espèce qui sait ouvrir (`doors`). Aucune espèce livrée ne l'a ; la créature laisse la porte ouverte derrière elle. Casser une porte est au J8.
- **Limites** : 2 000 places et 48 blocs de près, 600 et 32 au loin. Au-delà, ou sans issue, le chemin mène au point atteint le plus proche et le dit (`End::Nearest`, `End::Cut`).
- **Estimation × 1,01** : sur un terrain nu, des milliers de chemins se valent ; ce rien suffit à en suivre un jusqu'au bout. Le chemin peut être 1 % plus long que le meilleur.
- **Lissage après coup** : on retire les points inutiles si la ligne droite passe pour tout le corps, plutôt qu'une grille plus fine.
- **Colonne non chargée = mur**, et la rangée de blocs qui la borde aussi : une créature qui y poserait le pied se figerait (`Mob::awake`).
- **Correction de la nage** : un poisson restait coincé à mi-hauteur sous une eau profonde, car la physique le croyait dehors dans le haut de chaque bloc d'eau. Un liquide sous un autre remplit maintenant toute sa cellule (`physics::is_under`), pour les nageuses et le souffle des créatures.
- **Revue** : tout long segment d'un chemin est revérifié sur toute sa longueur (marche, nage, vol) ; ce qui ne se vérifie pas est refusé. Une chute dans l'eau est acceptée de toute hauteur, sauf pour une espèce dont `fall` vaut 0. Une porte qui ne s'ouvre pas est abandonnée après deux secondes. Le souffle des créatures suit `is_under` ; celui du **joueur garde son creux d'air** en haut de chaque bloc d'eau.


## D171 — Recherches hors du tick, cache et ce qui dépend de l'ordonnancement (v0.4, jalon 3b)

- **Threads de génération réutilisés** : une seconde file, de 16 tâches, lue avant celle des colonnes. Une recherche dure quelques millisecondes : le chargement du monde n'en souffre guère, et la DS n'a pas de thread de plus.
- **Instantané** : les colonnes sont des `Arc<Column>`. En prendre une copie coûte 2 µs ; une colonne n'est recopiée que si on y écrit pendant qu'une recherche la lit.
- **Budget** : 8 demandes traitées par tick, 8 recherches en cours, donc 8 résultats au plus. Les créatures proches du joueur d'abord ; un tick d'attente vaut un bloc de distance, pour que personne n'attende toujours. Le tick n'attend jamais un résultat.
- **Annulation** : lâcher le `Ticket` suffit (créature disparue, arrêtée, autre but).
- **Cache** : 32 chemins, 10 secondes. Une autre créature de même gabarit et de même but rejoint un chemin connu si elle va droit à l'un de ses derniers points. `ColumnLoader::changes` garde les 2 048 derniers blocs changés ; un chemin dont la zone est touchée est relu, puis recalculé s'il ne passe plus.
- **Pas de cache de navigation par section** : utile à des centaines de recherches par seconde, dont on est loin, et coûteux en mémoire sur la DS.
- **Déterminisme** : pour un même instantané, une recherche donne toujours le même chemin, et les résultats reçus au même tick sont pris dans l'ordre des demandes. **Seul le tick où un résultat arrive dépend des threads** ; donc aussi l'instant où la créature part, et ce qui en découle. `Paths::inline` fait la recherche dans le tick : les tests l'utilisent, sauf un qui passe par les threads.
- **Terrain** : dernière colonne lue gardée (`WorldTerrain`) et table au hachage simple. Le tick de 100 créatures passe de 277 à 154 µs, celui de 300 de 866 à 470 µs (même machine, même jour).
- **Protocole 24** : `CreatureDistance`, `ShowPaths` et `CreaturePath`, envoyé seulement à qui l'a demandé et quand il change. Le client l'ignore jusqu'au J4.
- **`/goto`** : soumis aux commandes de triche, utile tant que rien ne pense, puis pour chercher un défaut.
- **Revue, chemin partagé** : on ne le rejoint qu'à la même hauteur, en marchant, nageant ou volant, si la ligne jusqu'au point rejoint est libre et sûre. La file ne recompare une demande que lorsqu'un nouveau chemin est connu.
- **Revue, chemin en retard** : la recherche part de la position à l'envoi ; à l'arrivée, la créature entre dans le chemin là où elle est, ou redemande si elle en est trop loin. Sans réponse, elle garde le chemin qu'elle suivait.
- **Revue, échecs** : oubliés après 4 blocs parcourus ; attente de 48 s au plus vers un lieu, **6 s au plus** derrière quelqu'un.
- **Revue, threads** : recherches et colonnes alternent. Une panique est journalisée, le thread continue et la recherche répond « rien ». Mesure en cloud avec 2 threads : les colonnes à distance 14 arrivent en 0,85 à 1,0 s, et en 1,2 à 1,8 s si 60 créatures visent un joueur inaccessible qui bouge. Sans alternance, l'écart est le même au bruit près : l'alternance borne le pire cas, elle n'accélère pas celui-ci.
- **Revue, colonnes** : celles qui arrivent ou partent comptent dans `Changes`, comme un bloc changé.


## D172 — Niveaux de détail des créatures (v0.4, jalon 3b)

- **Trois niveaux selon la distance au joueur** : `Full` jusqu'à la distance réglée, `Simple` jusqu'au double, `Asleep` au-delà. Quatre blocs de marge évitent les allers-retours.
- **Seules la pensée et les recherches ralentissent** : une créature qui bouge bouge à chaque tick, à tout niveau. Un niveau « physique réduite » se verrait à la transition et changerait les chutes.
- **Endormie, elle s'arrête** et garde son but, repris au retour du joueur. Une créature en l'air finit de tomber.
- **Au repos** (`Mob::dormant`), à toute distance : ni physique ni lecture des blocs autour, jusqu'à un déplacement, une poussée, une intention ou un bloc changé tout près. 100 créatures au repos coûtent 15 µs par tick au lieu de 154 en marche.
- **Réglage « Activité des créatures »**, de 16 à 160 blocs : très bas 24, bas et DS 32, moyen 48, élevé 64, ultra 80. Un test vérifie qu'aucun préréglage n'endort une créature encore dessinée. C'est un réglage du client, transmis au serveur intégré ; en multijoueur (v1.0), le serveur devra le borner.
- **Revue** : une créature au repos est de nouveau examinée dès qu'un bloc change contre elle (feu, ensevelissement), même si rien ne la déplace.
- **Réglage absent d'un ancien fichier** : il prend la valeur du préréglage du joueur (`base_preset`), pour toutes les options graphiques, et non plus celle d'« élevé ».

## D173 — IA par utilité, en liste plate (v0.4, jalon 4a)

- **Utilité plutôt qu'arbre de comportement** : un esprit est une liste de comportements nommés et pesés ; le plus lourd qui a un sens gagne. Un pack ajoute, remplace ou retire un comportement par son nom (`mind_changes/`) ; dans un arbre, il faudrait en connaître la forme.
- **Deux canaux**, les jambes et les bras : frapper n'arrête pas la marche, sans brique « avancer en frappant ».
- **Poids fixes** : la brique dit seulement si elle a un sens. Une courbe d'urgence par brique serait plus fine, mais illisible dans un fichier. Les conditions `when` (jour, nuit, santé) couvrent les variantes.
- **Stabilité** : bonus de 25 pendant la première seconde, de 5 ensuite, et deux seuils pour les distances.
- **Une erreur ne coûte que son comportement** ; une brique inconnue fait refuser le fichier, et celui du pack d'en dessous reste.
- **Un fichier aux valeurs fausses** laisse aussi la place à celui du pack d'en dessous (`PackSet::ranked_checked`), et chaque erreur nomme le fichier où le comportement est écrit, même s'il vient de `mind_changes/`.
- **Les coups entre membres d'un même groupe ne donnent pas de rancune**, sauf si l'esprit dit `feuds: true` : une flèche perdue ne retourne pas un groupe contre lui-même.
- **Rien n'est sauvegardé** : ni cible, ni rancune, ni foyer. La rancune dure moins d'une demi-minute ; la perdre au rechargement ne se remarque pas.

## D174 — Perception des créatures (v0.4, jalon 4a)

- **Une ligne de vue par regard**, vers la tête puis le milieu, tous les 6 ticks au plus pour une même cible ; 48 par tick pour tout le monde. Celle qui n'en a plus garde ce qu'elle savait et passe en premier la fois suivante : seul un regard réellement fait compte comme un regard. Ceux qui comptent (qui l'a frappée, ennemis, proies, craintes) sont regardés et retenus avant les siens, donc une foule ne fait pas oublier un ennemi.
- **`see_through`** sur les blocs : le verre clair laisse voir, le verre teinté non. Le rendu ne suffit pas à le dire (les feuilles et le verre clair ont le même).
- **Lumière sans éclairer le monde** : `light::glimpse` cherche lampes et ciel ouvert à 10 pas, réponse gardée 40 à 60 ticks. Le pire cas, une plaine la nuit, coûte 28 µs (83 avant J4b, grâce à un tableau de bits à la place d'un ensemble) et compte pour 12 lignes de vue : 4 par tick au plus, toutes créatures réunies. Éclairer les colonnes côté serveur coûterait mémoire et temps pour une question par seconde. Sous 6 sur 15, la valeur peut être sous-estimée.
- **L'ouïe donne un endroit**, à travers les murs, sans calcul de propagation.
- **Le joueur en créatif** est vu mais jamais attaqué ni entendu ; le spectateur n'existe pas.
- **Option `monsters` coupée** : aucune créature n'attaque la première ; frappée, elle se défend.

## D175 — Projectiles (v0.4, jalon 4a)

- **Un champ `projectile` de type d'entité** : gravité, frottement, durée, type de dégâts, recul. Vitesse et dégâts viennent du tireur.
- **Trajet par segment** à chaque tick : ni un mur mince ni un corps ne sont traversés, quelle que soit la vitesse.
- **Bornés** : 256 en l'air, durée limitée, retirés hors des colonnes chargées, jamais sauvegardés.
- **Plantés, ils ne coûtent rien** ; en vol, ils cherchent les corps dans la même grille que les créatures. Ils touchent aussi les mannequins.
- **Aucun message nouveau** : `EntitySpawned`, `EntityMoved`, `EntityLooked` (inclinaison) et `EntityRemoved` suffisent.

## D176 — Coups des créatures (v0.4, jalon 4a)

- **Un coup se montre avant de toucher** (0,25 s pour le zombie), puis vérifie portée et ligne de vue : reculer à temps sert à quelque chose.
- **Zombie plus lent que la marche du joueur** : dangereux en groupe, dans le noir ou dans un cul-de-sac, jamais inévitable.
- **Même porte pour tous** : `land_blow` applique `Game::hurt`, le recul et la rancune, pour un coup comme pour une flèche.
- **Voir et toucher demandent la même chose** : la cible montre sa tête ou son milieu. Avant, une créature pouvait voir sans pouvoir frapper.
- **Un coup commencé appartient au comportement en cours** : en changer annule le coup.
- **Rien n'attaque pendant l'arrivée** du joueur : la paix dure jusqu'à 3 secondes après l'envoi des colonnes autour de lui.
- **Sortir de la lave** : le calcul de chemin refuse de traverser des blocs dangereux ; la créature cherche donc de proche en proche l'endroit sûr le plus près et y va à pied, sans lui.

## D177 — Troupeau et meute (v0.4, jalon 4b)

- **Pas de meneur ni de groupe enregistré** : chacun compare sa place au milieu des 7 siens les plus proches (24 blocs), recomptés une fois par seconde. Un troupeau se coupe et se reforme sans code ni sauvegarde.
- **Deux seuils** (`far` pour partir, `near` pour s'arrêter) et un pas de côté pour `Spread` : ni oscillation, ni animaux superposés.
- **Encercler** : chaque chasseur prend un angle autour de la proie, à parts égales, et ne se rapproche qu'une fois près de sa place. La cible est partagée par `rally`, comme l'alerte.
- **Une peur ne se transmet pas**, seulement un coup : une vache qui voit un prédateur fuit seule. À revoir avec le loup (J6).
- Aucune espèce du jeu ne chasse en meute : le loup vient au J6, une espèce d'essai sert aux tests.

## D178 — Dormir, s'abriter, brouter (v0.4, jalon 4b)

- **Dormir est un comportement**, pas un état : ses heures sont dans `when`, ses réveils sont ceux qui lui retirent son sens (quelqu'un de `wary` trop près, coup, lumière) ou une envie plus forte. Endormie, une créature pense tous les 10 ticks et ses sens sont réduits.
- **Couchers décalés** de créature en créature : un troupeau ne tombe pas d'un bloc.
- **Abri = un bloc opaque au-dessus** (`is_covered`). La recherche avance en spirale, 16 endroits par pensée et 64 par tick. La pluie (v0.5) n'aura besoin que d'une condition `when`.
- **Le zombie cherche l'ombre le jour** ; il ne brûle pas : c'est au J8 d'en décider.
- **Brouter change le bloc**, selon une liste du pack, si l'option de monde `creatures_change_blocks` le permet (activée par défaut, aussi dans `/gamerule`). Coupée, l'animal broute sans rien abîmer : le J6 pourra le nourrir quand même.
- **L'herbe broutée ne repousse pas** : aucun mécanisme de repousse n'existe encore. Une vache mange au plus un bloc par minute ou deux.

## D179 — Bruits des créatures (v0.4, jalon 4b)

- Pas et portes des créatures s'entendent, avec les mêmes portées que ceux du joueur, un pas tous les 8 ticks. Chacune n'écoute que ceux qui comptent pour elle : ennemis, proies, craintes.
- **Coût borné** : les bruits d'un tick ont un nombre limité, dont 16 places gardées pour le joueur.

## D180 — Vue de débogage des créatures (v0.4, jalon 4b)

- **F3 + I**, réaffectable. F3 seul agit désormais au relâchement, pour ne pas ouvrir l'écran quand il sert de combinaison ; I seul ne fait rien.
- **Permise au mode créatif et aux mondes à commandes** : voir à travers les murs est une triche. Le serveur vérifie à la demande puis à chaque tick, et refuse avec un message.
- **Rien n'est envoyé quand elle est éteinte.** Allumée : 32 créatures à 48 blocs, tous les 4 ticks, seulement ce qui change. Protocole 25.
- **Noms des comportements non traduits** : ce sont ceux des fichiers du pack, à retrouver tels quels pour les modifier. Le reste (vie, cible) est traduit.
- **Champ de vue et ouïe d'une seule créature**, celle qu'on regarde : ceux de tout un troupeau seraient illisibles en 800 × 480.
- Le contour du bloc visé et ces lignes partagent un même dessin de lignes colorées (`render/overlays/lines.rs`).

## D181 — Règles et catégories d'apparition en pack (v0.4, jalon 5a)

- **Deux dossiers** : `creature_spawns/` (qui, où, quand) et `spawn_categories/` (combien, à quel rythme, disparition). Une espèce peut avoir plusieurs règles ; la première dans l'ordre des packs fixe sa catégorie.
- **Deux façons d'apparaître** : peuplement unique des terres nouvelles, vagues autour du joueur. Les animaux tués ne reviennent que lentement et sous 8 (`refill`), pour qu'une région chassée se vide sans devenir stérile.
- **Un groupe est entier ou ne vient pas** : `Gather` a besoin de semblables.
- **Coût borné** : 32 endroits et 8 lumières (`light::glimpse`) par tick, un seul troupeau peuplé par tick.
- **Hasard tiré de la graine**, du tick et de la colonne, jamais de l'horloge.
- **`Game::suits` est la seule porte** : le J5b y ajoutera l'éloignement des lumières et des constructions.

## D182 — Peuplement noté dans la sauvegarde (v0.4, jalon 5a)

- La marque « déjà peuplée » est dans le fichier de région de `mobs/`, champ facultatif : le format reste 1.
- **Une colonne modifiée n'est pas peuplée** : ni camp ni construction envahis. Les anciens mondes reçoivent des animaux sur leurs terres intactes.
- Un fichier de région illisible ou abîmé compte comme entièrement peuplé (la marque est réécrite) : personne ne sait plus qui y vivait. Un build plus ancien qui réécrit la région perd les marques : la terre se repeuplerait.

## D183 — Disparition (v0.4, jalon 5a)

- **Seules les catégories avec `vanishes` disparaissent.** Exceptions : les clés `strata:name`, `strata:owner`, `strata:persistent` de `Mob::data` (`Mob::is_kept`), que le J7 remplira.
- **`misplaced`** : un monstre dont l'endroit est devenu trop clair s'en va, hors de vue et à plus de 24 blocs. Sans cela, la surface gardait environ 30 zombies toute la journée ; il en reste 1 à 5.
- **40 monstres, un essai toutes les 4 s** (revu par D190) au lieu de 50 et 2 s : la nuit se remplit en 3 à 4 minutes au lieu d'une à deux.
- Limite connue : un monstre du matin resté à moins de 24 blocs ne disparaît pas. Le J8 décidera s'il brûle.

## D184 — Options et réglage des créatures (v0.4, jalon 5a)

- **Deux options de monde** : `monsters` (remontrée à la création) et `creature_spawning`. Aucune n'enlève les créatures présentes.
- **Réglage `creature_limit`** (0 à 200) : très bas 30, DS 40, bas 50, moyen 70, élevé et ultra 100. Les limites du pack sont réduites en proportion quand leur somme le dépasse. Un fichier de réglages sans cette valeur prend celle de son préréglage : une DS déjà configurée reçoit 40.
- **Tranquillité à l'arrivée** : pas de vague pendant le chargement, le sommeil, la mort ou en spectateur ; abords du point d'apparition et du camp toujours libres.
- Le serveur ignore la vue de face (F5) : un monstre peut alors apparaître dans l'image, jamais près.
- Protocole 26.

## D185 — Créatures qui ne peuvent pas (v0.4, jalon 5c)

- **Renoncer un temps** plutôt que recommencer sans cesse. `Gather` sans chemin : une minute, ou jusqu'à ce que les siens aient bougé de 4 blocs. `Surround` sans accès à sa place : 5 secondes de poursuite directe.
- **Distances à plat** pour les créatures au sol, comme les trajets : une marche entre deux vaches les figeait, l'une se croyant arrivée et trop loin à la fois.
- **La recherche d'abri n'est plus un comportement** : elle avance pendant que la créature flâne, et `Shelter` n'a de sens qu'une fois l'endroit trouvé. Avant, 92 zombies sur 100 restaient plantés 10 secondes au lever du jour.
- **Budgets partagés** (`minds/searches.rs`) : 64 cases d'abri et 8 sorties de danger par tick. Le premier refusé passe en tête au tick suivant, comme pour les lignes de vue. Une sortie coûte 0,03 ms, 0,2 au pire.
- **Pause du zombie entre deux promenades** : 3 à 8 s au lieu de 5 à 15. Immobilité la plus longue en 30 s, médiane de trois mondes : 8 à 13 s le jour (15 à 17 avant), 8 à 11 s la nuit (12 à 13 avant). Un sur dix reste encore 18 à 30 s : sous un arbre ou dans une petite grotte, il a peu d'endroits où aller.
- **`LOYALTY`** (garder sa proie si une autre n'est pas nettement plus proche) s'applique enfin aux déplacements.

## D186 — Attente avant une scène de mesure (v0.4, jalon 5c)

- **La caméra attend à la première image clé**, dès que le point d'apparition est connu. Elle attendait en (0, 0, 0) : en profil DS (4 sections de haut), le sol n'était donc pas maillé avant la mesure, qui en payait le prix.
- **Le repos complet reste exigé** : il arrive toujours (6 à 9 minutes en rendu logiciel, distance de vue 16). Partir plus tôt mêlerait le chargement à la mesure.
- La progression est écrite dans le journal toutes les 10 secondes.

## D187 — Corrections de l'apparition (v0.4, jalon 5c)

- **Part garantie** : la limite d'une catégorie est sa part du réglage, dont la somme fait exactement le réglage. Avant, des animaux en surnombre (réglage baissé, `/summon`) empêchaient les monstres de venir. Le total peut donc dépasser le réglage quand une catégorie dépassait déjà sa part, jamais par apparition.
- **Budget séparé** pour les terres nouvelles et les vagues, et un seul troupeau cherché par tick. Un budget épuisé sur un tirage toujours identique compte comme « personne » : la colonne ne revient plus dans la file.
- **Un troupeau attend tout entier** si l'un des siens apparaîtrait sous les yeux du joueur : le même tirage redonnera le même troupeau.
- **Une terre bâtie pendant l'attente** n'est pas peuplée. Une colonne n'attend qu'une fois, et sort de la file quand elle est déchargée.
- **Le lit** du joueur est protégé comme le point d'apparition.
- `settles` et `vanishes` ensemble sont refusés : la terre serait vide pour toujours.

## D188 — Refuges et monstres loin de tout (v0.4, jalon 5b)

- **Ce qui fait un refuge** : les lumières posées et les blocs de construction (`refuge.ron`, un poids par catégorie de blocs), seulement sur une terre **modifiée**. Un seau d'eau, un trou, de la terre ou des rondins posés ne comptent pas ; la lave et les lumières naturelles des terres intactes non plus. Limite acceptée : des torches jetées au hasard forment un refuge (pour les murs, voir D196).
- **Le calme** (0 à 1) additionne ces poids, de moins en moins avec la distance, jusqu'à 40 blocs. Une torche seule ne suffit pas : il faut s'installer. Poids et distances revus par D196.
- **Deux effets**, réglés par `wild` dans la catégorie : la part de la limite là où est le joueur, et la chance qu'un groupe accepte l'endroit tiré. Un refus termine la recherche : essayer ailleurs ne ferait que déplacer le groupe.
- **Coût borné** : poids retenus par section de 16 blocs, deux colonnes relues par tick, seulement après un changement ou un chargement.
- **Option `wild_danger`** (0 à 200 %) : 0 rend le monde partout pareil, plus de 100 accélère les vagues loin de tout sans dépasser la limite ni toucher aux refuges. À la création, elle partage le bouton « Monstres », car la page est pleine.
- **Villages (v0.7)** : `Homes::look_at(colonne)` suffira à faire compter un village généré.

## D189 — Nuits sombres (v0.4, jalon 5b)

- Loin de toute lampe, le ciel de nuit éclaire deux fois moins et le brouillard se ferme à 64 blocs. À 48, les torches de sa propre maison disparaissaient trop tôt.
- Une lampe près des yeux ou en main rend la vue, en douceur. La pleine lune enlève 40 % de l'obscurité.
- **Jamais de noir total** : le plancher d'ambiance ne change pas. Sous terre non plus : une grotte fermée est identique au pixel près le jour et la nuit.
- Réglage « Nuits sombres », gardé par tous les préréglages. La luminosité l'allège à partir de 50 % et l'annule à 100 %. Sans éclairage (« plat »), l'effet est coupé.
- Seuls deux nombres de l'image changent : rien à recalculer, donc aucun coût attendu sur DS.

## D190 — Nombre de monstres réglé par simulation (v0.4, jalons 5b et 5c)

`cargo run --release -p strata-server --example nights` joue des nuits entières avec un joueur très simple : immobile, ou qui frappe à l'épée de fer avec retard et 35 % de coups manqués, sans reculer ni s'abriter. La première série partait de grottes vides, sur 8 et 16 nuits différentes : ses conclusions ne valaient rien. Refaite après 6 minutes de jour, sur les 48 mêmes mondes, en nature, avec l'épée :

| Réglage | Sans armure | Avec armure de fer | Dehors / sous un toit (médianes) |
|---|---|---|---|
| Ancien : 40 monstres, 4 s | 24/48 | 42/48 | 14 / 25 |
| J5b : 28, 8 s (deux séries) | 61/96 | 89/96 | 10 / 13 |
| J5b en DS (40 créatures, deux séries) | 91/96 | 93/96 | 4 / 10 |
| **Retenu : 24, 8 s, 35 % sous un toit** | 19/48 | 42/48 | 13 / 8 |
| **Retenu, en DS** | 35/48 | 47/48 | 8 / 4 |

- Les deux premiers réglages ne se distinguent pas avec armure : 40 monstres n'étaient pas « trop ». Le vrai défaut était ailleurs : **les grottes prenaient plus de la moitié de la limite**, et la surface d'une DS restait presque vide.
- Incertitude à 95 % : 27 à 54 % de nuits survécues sans armure, 75 à 94 % avec ; en DS, 59 à 83 % et 89 à 100 %. Deux séries identiques diffèrent de quelques nuits.
- C'est une simulation : le ressenti reste à juger en jeu.

## D191 — Élevage en pack (v0.4, jalon 6a)

- **`livestock/` est séparé de `entities/`** : un pack rend une espèce élevable sans recopier sa définition. Aliments, petit, reproduction, toison et lait sont indépendants.
- **Les bornes refusent avant de dépenser** : 24 de l'espèce à 24 blocs, et le double de la part de la catégorie. Un élevage peut donc dépasser la limite d'apparition, sans excès.
- **Manger au sol suffit pour se reproduire**, sans expérience : la voie mécanique pourra automatiser (v0.8). Un petit digère 60 s entre deux repas au sol.
- **Pas de rareté aléatoire** : seule la quantité de viande, de cuir ou de laine varie.

## D192 — Laine, cuir et fibres (v0.4, jalon 6a)

- Un mouton donne des **blocs** de laine, qui existaient déjà. Au métier, un bloc redonne une laine, et quatre laines font quatre blocs : l'échange est neutre, dans les deux sens.
- Les recettes de fibres restent, plus chères (6 par laine, 4 par cuir) : un monde sans animaux reste finissable. Provisoire.
- Les animaux ne sont pas dans le modèle de coûts de `balance` : leurs objets y sont déclarés sans source.

## D193 — Herbe qui repousse (v0.4, jalon 6a)

Seules les colonnes modifiées sont regardées, 16 cases par tick au plus. Conséquence acceptée : la terre laissée par une pelle reverdit aussi à côté de l'herbe. L'option `creatures_change_blocks` arrête broutage et repousse ensemble.

## D194 — Clic droit sur une créature (v0.4, jalon 6a)

Le client n'envoie l'interaction que si l'objet tenu concerne la créature ; sinon l'objet sert normalement. Avant, viser une créature empêchait de manger. Le serveur reste seul juge.

## D195 — Peuplement à 4 % (v0.4, jalon 6a)

Mesuré sur 16 graines avec trois espèces : 15,2 animaux en moyenne à distance de vue 8 (11,0 à 3 %), 30,7 à distance 12 (22,6). Aucune graine vide, limite de 50 jamais atteinte. À revoir avec les espèces de J6b.

## D196 — Murs et refuges (v0.4, jalon 5c) — **à valider par l'utilisateur**

- **Des murs seuls ne font jamais un refuge** : construction, formes, couleurs et menuiserie comptent pour 9 points sur 30 au plus. Lumières, meubles, coffres et stations n'ont pas cette borne. Une ferme à monstres (salle noire et vide) reste donc possible, comme le veut la voie mécanique.
- **Rythme mesuré par un test** : une salle noire de 20 × 20, à 40 blocs du joueur, de jour, sur un terrain sans grotte, donnait environ 2 monstres par minute. Éclairée, elle ne donne rien. Avec de vraies grottes autour, elle n'en donnait que 0,3 : corrigé par D204.
- **Poids par bloc** (`named`) quand la catégorie ne suffit pas : lit, établi et bibliothèque comptent comme des meubles, la pierre lumineuse peu, le portail et les terres cuites des badlands pas du tout.
- **Distance mesurée depuis le milieu des blocs** de chaque section, et non depuis son bord, qui portait à 67 blocs au lieu de 40.

## D197 — Surface et grottes se partagent les monstres (v0.4, jalon 5c)

- `apart: Some(0.35)` : 35 % de la limite au plus de l'autre côté d'un toit par rapport au joueur. Dehors, les grottes ne vident plus la surface ; dans une grotte, c'est l'inverse. Un toit est un bloc opaque au-dessus : un arbre n'en est pas un.
- Le total ne dépasse jamais la limite. Qui s'en va, et quand : revu par D204.
- **Une vague sans place réessaie chaque seconde**, et regarde aussi les étages sous le premier sol. Sans cela, une salle noire ne donnait que 0,2 monstre par minute. L'écart entre deux groupes reste celui de la catégorie.

## D198 — Lumière tenue et nuits sombres (v0.4, jalon 5c)

Une torche en main rend la vue avec tous les réglages de lumière tenue, même réduite (DS) ou coupée : le réglage change le dessin, pas le jeu. En spectateur, les nuits ne sont pas assombries. La brume d'une nuit sombre prend la couleur du ciel d'en haut : les collines lointaines ne brillent plus devant lui.

## D199 — Corrections de l'élevage (v0.4, jalon 6d)

- **Le total d'une catégorie est borné, soignés compris** : deux fois sa part, 16 au moins. Un animal soigné laisse sa place à un sauvage, mais plus sans fin (un test montait à 1 024 animaux).
- **Toutes les colonnes modifiées ont leur tour** pour l'herbe. Au-delà de 64, la repousse ralentit en proportion.
- **Un aliment que le joueur mange aussi** ne va à l'animal que s'il a faim : le client connaît cet état (`Looks::hungry`). Une fougère est toujours proposée, car elle ne sert qu'à cela.
- **Infobulles** : cisailles, teintures et seau disent à quel animal ils servent. Le savoir ne cache que les statistiques d'équipement : aucun de ces objets n'en a, donc la ligne est toujours visible. Un objet à statistiques cachées la montrerait une fois étudié.

## D200 — Poule, lapin et poissons (v0.4, jalon 6b)

- **Production** : `lays` dans `livestock/` (objet, quantité, délai). L'œuf tombe au sol, donc une machine pourra le ramasser. L'échéance est sauvegardée.
- **Démarches en pack** : `glides` (chute lente) et `hops` (bonds) dans `mob`. Le lapin garde la physique commune : devant une marche, il fait un vrai saut.
- **Le lapereau** garde le modèle de l'adulte, en petit : sa tête est déjà grosse.
- **Le cuir de lapin** passe par la tannerie (4 peaux) : pas de second cuir.
- **Poissons** : catégorie `fish` à part, qui disparaît au loin. Ils ne prennent ainsi pas la place des animaux.
- **Pas de réglage `settles` changé** : cinq espèces se partagent les mêmes groupes, le total bouge peu.

## D201 — Le loup chasse sans vider le monde (v0.4, jalon 6b)

- **Faim** : condition `Hungry` et champ `sated` de l'esprit. Une prise rassasie toute la meute un jour. Une meute qui apparaît n'a pas faim tout de suite.
- **Rien ne tombe d'une proie dévorée** : une meute n'est pas une machine à viande pour le joueur, ni un champ d'objets au sol.
- **Catégorie `predators`** : 4 au plus, loin des maisons (`wild`), sans disparition.
- **Neutre** : il n'attaque que qui le frappe, et sa meute avec lui.

## D202 — Apprivoiser : une jauge, un propriétaire, un ordre (v0.4, jalon 6b)

- **Jauge plutôt que chance par repas** : `taming.meals: (3, 6)`, chaque animal a son nombre, tiré au premier repas. Pas de série noire, et chaque repas compte.
- **Propriétaire** : `strata:owner` dans `Mob::data`, donc sauvegardé et jamais retiré du monde. En solo, il n'y a qu'un nom (`LOCAL_PLAYER`), comme pour les tombes.
- **Un apprivoisé change de camp** : ni proie, ni menace, ni parent des loups sauvages. Frapper un loup sauvage n'alerte donc pas les siens contre le joueur.
- **Défense** : `Who::Foe` est qui a frappé le maître, ou qui le maître a frappé, 10 secondes. Jamais un animal soigné.
- **Assis ou debout** : un clic droit de son maître. Les autres ordres et rôles viennent au J7.

## D203 — Mémoire des sons (v0.4, jalon 6b)

La banque de sons était presque à sa borne de 24 Mo. Les nouveaux sons n'ont qu'une ou deux variantes, et grenouille, cochon et broutage en ont une de moins. Prochaine place à gagner : garder les échantillons sur 16 bits au lieu de 32, soit la moitié de la mémoire.

## D204 — Passer sous un toit, et fermes à monstres (v0.4, jalon 5d)

- **Changer de côté prend 30 secondes** : traverser un tunnel ne renvoie personne. Avant, les monstres de la surface partaient en une quinzaine de secondes.
- **Une place n'est prise qu'au profit d'un groupe qui en a trouvé une** du côté du joueur : un autre, hors de vue, s'en va (le plus lointain d'abord ; tiré au hasard depuis D210) au moment où l'autre arrive.
- **La borne de 35 % ne vaut que si le côté du joueur peut recevoir quelqu'un.** Après cinq recherches vaines (de jour, dehors), les grottes et les salles noires peuvent prendre toute la limite. La nuit, les grottes rendent la place à mesure que la surface en trouve.
- **Une fois tout le monde là**, les plus lointains de l'autre côté du toit cèdent encore leur place, hors de vue. Du côté du joueur, personne ne tourne.
- **`built: 0.35`** (restreint aux salles par D210) : un groupe sur trois cherche d'abord dans ce que quelqu'un a bâti. Une salle est minuscule à côté des grottes ; au hasard, elle ne recevait presque rien. Conséquence acceptée : une maison laissée noire et vide attire des monstres.
- **Rendement mesuré** (`--example farms`, salle noire de 20 × 20 à 30 blocs, 12 mondes avec leurs grottes, 10 minutes après 6 minutes d'attente), en monstres par minute :

| | Avant, jour | Après, jour | Avant, nuit | Après, nuit |
|---|---|---|---|---|
| 200 créatures au plus | 0,33 | 3,6 (2,4 à 5,1) | 0,01 | 0,8 (0 à 2,3) |
| DS (40) | 0,22 | 3,0 (2,1 à 5,1) | 0,01 | 0,4 (0 à 1,3) |

- **Nuits simulées**, avant puis après, sur les mêmes 48 mondes avec les créatures de J6b : sans armure 24 puis 21, avec armure 41 puis 43 ; en DS, 36 puis 34, et 47 puis 44. Les écarts tiennent dans l'incertitude (environ 10 points de pourcentage de chaque côté).

## D205 — Ce qui arrête un coup (v0.4, jalon 6d)

- **Ce qui arrête un corps arrête les coups des créatures.** Une ligne part des yeux de l'attaquant vers le milieu ou la tête de la cible. Clôtures et murets comptent sur un bloc et demi, sans jour entre les lisses. Un loup ne mord plus un mouton dans son enclos.
- Un zombie, dont les yeux passent au-dessus d'une clôture, peut frapper un joueur collé de l'autre côté, mais pas à travers deux clôtures empilées.
- **Le joueur garde sa règle** : il touche ce que montre son viseur, donc aussi par-dessus une clôture ou entre deux lisses. L'aligner ferait refuser au serveur un coup que l'écran annonce.
- **`Who::Stranger`** : un joueur qui ne tend rien à manger. Le lapin fuit l'étranger et vient vers qui le nourrit.
- Une créature soignée qui frappe le maître devient un adversaire pour ses compagnons ; seuls les animaux apprivoisés restent épargnés. Quand c'est le maître qui frappe, les animaux soignés sont épargnés comme avant.

## D206 — La laisse (v0.4, jalon 6c)

- **`leashes/<nom>.ron`** décrit la laisse : marche derrière le joueur au-delà de 3 blocs, tendue à 6, elle se détache à 12. `ties_to` est une étiquette d'objets : toute clôture, d'un autre pack aussi, sert de poteau. Les espèces concernées le disent dans `livestock/` (`leashable`).
- **Un seul endroit rend la laisse** : ce qui retire une créature du monde la fait tomber sur place. Tuée, mangée ou effacée, rien ne se perd ni ne se double. Tenue par le joueur quand la colonne se décharge, elle revient dans son inventaire. Prise à une main en créatif, elle ne laisse rien.
- **L'animal marche avec la recherche de chemin habituelle** ; au-delà de la longueur, la laisse tire son corps avec la physique du jeu, donc jamais à travers un mur. Mené, il ne pense plus à ses jambes : il se lève, se réveille et ne broute plus.
- **Un clic droit sur une clôture** attache tous les animaux tenus ; un autre les reprend en main. Sur l'animal, il est lâché et la laisse revient, sauf avec une laisse en main : un clic de trop ne défait pas ce qu'on vient de mettre. Un geste utile (nourrir, tondre, traire) passe avant.
- La corde est faite de dix petits bâtons par animal, dans le rendu des entités : pas de réglage, le coût est celui d'un objet au sol.
- **Le portillon fait un enclos correct** : fermé, il retient une vache et une poule, même tirée par sa laisse ; ouvert, la vache en sort (test).

## D207 — Monter une créature (v0.4, jalon 6c)

- **`mount` dans `entities/<nom>.ron`** suffit à rendre une créature montable : place du cavalier, trot, pas de côté, durée du saut chargé, marche franchie, conduite en eau profonde (`Swims` ou `Throws`). Vitesse, saut et nage sont ceux de l'espèce. Le vol (v0.9) s'ajoutera au même endroit.
- **Une seule fonction de déplacement**, `step_ride` dans `core`, pour le serveur et la prédiction du client. Le serveur envoie au cavalier la conduite de sa monture (`Handling`) puis son état à chaque tick ; le client rejoue ses entrées, comme à pied.
- **Une seule boîte pour les deux** : la monture passe là où son cavalier passe. La caméra n'entre donc jamais dans un bloc, et l'on peut toujours descendre sur place. Sans la place de monter, un message le dit.
- **Tout ce qui finit une chevauchée passe par `leave_mount`** : mort des deux côtés, lit, téléportation, spectateur, déchargement, effacement. Descendre soi-même cherche un sol sûr sur les côtés, derrière, puis devant ; à défaut, là où se tient la monture.
- **Chute** : la monture la subit, pas le cavalier. **Sauvegarde** : la créature garde la marque « montée » ; au chargement le joueur se retrouve en selle s'il est à portée.
- **Clic droit sur un animal** : geste utile (nourrir, traire, laisse), puis reprendre la laisse, monter, s'asseoir. `sits` devient une option de `taming`.
- Une créature sauvage ne porte personne si son espèce s'apprivoise ; un petit jamais. La jauge du saut est sous le viseur ; la vie de la monture, sous celles du joueur (survie).

- **En selle, aucun coup n'est critique** : la chute est celle de la monture. Une monture ne grimpe ni échelle ni corde, et la foule la pousse comme elle pousse le joueur.
- **Limite connue, pour la v0.8** : `mount` complète `mob`, donc une monture est une créature (vie, esprit, apparition). Un véhicule mécanique demandera de séparer la conduite (`Handling`, `step_ride`, déjà indépendants) de ce que le serveur lit dans `Mob` : cavalier, orientation, vitesse de nage.

## D208 — Sons gardés sur 16 bits (v0.4, jalon 6c)

La banque garde ses échantillons sur 16 bits (`audio/samples.rs`) au lieu de 32 : environ 12 Mo au lieu de 24. Le mélange se fait toujours en flottant ; le bruit ajouté est à 90 dB sous le son le plus fort, donc inaudible. Le test de taille descend à 16 Mo.

## D209 — Le cheval (v0.4, jalon 6c)

- **Trois parties de `livestock/`, sans code propre au cheval** : `hides` (robes, avec la peau du petit), `traits` (ce qui varie d'un animal à l'autre) et `heals` dans `taming` (l'aliment d'apprivoisement soigne aussi, loup compris).
- **Héritage borné** : chaque don vaut de 0 à 1 et choisit un point entre les deux bornes de l'espèce. Un petit reçoit la moyenne de ses parents, à 0,12 près, ramenée dans les bornes. Une lignée progresse, mais ne dépasse jamais le meilleur cheval possible.
- **Les statistiques se découvrent en montant** : la vie dès la mise en selle, le saut après un saut bien chargé, la vitesse après un moment de galop. L'écran du harnais montre « ? » avant ; tout est connu en créatif. Ce savoir est écrit sur l'animal.
- **`harnesses/<nom>.ron`** dit où va une pièce, ce qu'elle protège, ce qu'elle contient et ce qu'elle montre. L'espèce dit ses places (quatre au plus) et ce qu'il lui faut pour porter un cavalier (`needs`).
- **La charge appartient à l'animal, pas aux sacoches** : les retirer rend leur contenu au joueur, ou au sol. Une seule sortie fait tomber harnais et charge quand l'animal meurt ou est effacé ; un déchargement les sauvegarde.
- **Ouvrir le harnais** : touche d'inventaire en selle, ou accroupi avec un clic droit sur un animal apprivoisé.
- **La selle demande cuir, corde, laine et deux lingots de fer.** L'armure se fait à la forge ; elle protège comme celle d'un joueur (fer 10, or 12, diamant 16) et ne s'use pas.
- **Sans sa selle, un cheval ne garde personne** : la retirer fait descendre, et un chargement sans elle laisse le joueur à pied. Un cheval sauvage s'écarte d'un inconnu et vient à qui tient de quoi le nourrir.

## D210 — Les monstres viennent dans les salles, pas autour (v0.4, jalon 5e)

- **Une salle** a un sol et un plafond bâtis (blocs `walls` de `refuge.ron`). Les groupes de `built` ne cherchent que là : avant, ils venaient surtout sur le toit, dans l'herbe autour et près d'un simple muret, et jamais à l'intérieur dans le test de nuit. Une ferme creusée dans la pierre, ou au sol de terre, n'a donc pas ce bonus.
- **`wild_danger: 0` coupe ce bonus** : les constructions n'attirent plus personne. Entre 0 et 100 %, il est réduit d'autant.
- **Une maison meublée ne coûte plus sa vague à la nature** : un refuge rencontré dans une salle fait chercher ailleurs.
- **`apart` exige `vanishes`** au chargement : échanger des places retire des créatures, ce qu'une catégorie sans disparition interdit.
- **Un échange se fait en entier ou pas du tout**, et une place libre trop petite pour le plus petit groupe compte comme aucune : des groupes de deux restaient bloqués à 8 monstres sur 24.
- **Qui cède sa place est tiré au hasard** : retirer toujours le plus lointain resserrait les monstres autour du joueur (30 blocs en moyenne après 5 minutes, plus de 40 maintenant). Le prix est mesuré : sans armure, 66 nuits survécues sur 192, contre 85 avec le plus lointain et tout le reste égal ; avec armure, 166 contre 164.
- **Ferme**, en monstres par minute (12 mondes, 10 minutes, `--example farms`) :

| | D204, jour | Maintenant, jour | D204, nuit | Maintenant, nuit |
|---|---|---|---|---|
| 200 créatures au plus | 3,6 | 3,6 (1,7 à 5,9) | 0,8 | 2,0 (1,0 à 3,9) |
| DS (40) | 3,0 | 3,3 (1,6 à 5,7) | 0,4 | 1,2 (0 à 2,3) |

## D211 — Rôles et ordres des familiers (v0.4, jalon 7a)

- **Le rôle est un mot, les briques font le travail** : `companion: (role: …)` dans `livestock/` sert à l'affichage et dit qui obéit. Ce que fait l'animal vient de son esprit, avec trois briques générales de plus : `Bless` (effet donné), `Taunt` (provoquer), `Fetch` (rapporter). La lumière est un champ `glow` de l'espèce. Les familiers magiques de la v0.9 s'en serviront tels quels.
- **« Attendre » est l'ancien « assis »** : le clic droit et la roue écrivent le même ordre. Les vieilles sauvegardes sont relues.
- **« Attaquer » finit tout seul** : cible morte, trop loin ou intouchable, l'animal se remet à suivre.
- **Pas de limite aux dégâts d'un familier sur un monstre, mais aucun sur les animaux gardés** : un coup donné par erreur à sa vache n'envoie pas le loup sur elle.
- **Le soin passe par un effet de statut**, donc deux soigneurs ne s'additionnent pas. **Provoquer** change la cible des ennemis, sans leur faire oublier les autres.
- **Repérer les pièges est reporté** : il n'y a pas de piège en v0.4.

## D212 — Trois familiers actifs, un sifflet, pas de niche (v0.4, jalon 7a)

- **Limite de 3** (`companions.ron`), option de monde de 0 à 8. Au-delà, un nouvel apprivoisé s'assoit : il n'est ni perdu ni refusé. Un assis ne compte pas.
- **Le sifflet seul** : un clic droit appelle tout le monde ; le porter permet de ranger et de rappeler depuis la roue. Une niche demanderait un bloc, son modèle et sa sauvegarde pour le même résultat. Recette : un bâton et une fibre, apprise au premier apprivoisement.
- **Un absent est rangé dans la sauvegarde du joueur**, pas dans la colonne : une seule copie existe à la fois, le test de sauvegarde le vérifie.

## D213 — Retrouver un compagnon et sa défaite (v0.4, jalon 7a)

- **Perdu** : à plus de 24 blocs, à plus de 10 blocs pendant 10 secondes, ou dans une colonne qu'on décharge. Il revient à 2 à 4 blocs, au calme depuis 5 secondes, le maître au sol. Se téléporter en plein combat serait une triche, dans un sens comme dans l'autre.
- **Un compagnon battu ne meurt pas** : il rentre se reposer 10 minutes de jeu, puis revient guéri. La perte se sent (un allié en moins pendant le combat et après), sans punir l'attachement : l'ambiance voulue est chaleureuse. L'option de monde « Compagnon battu » le fait mourir pour qui préfère.
- Le repos ne compte que pendant qu'on joue.

## D214 — La roue d'ordres (v0.4, jalon 7a)

- **G, ou croix gauche** : maintenir, pointer, relâcher ; ou un appui bref, puis choisir. La souris et les sticks comptent par leur **direction** depuis le centre. Six ordres fixes, toujours au même endroit, plus vite retenus qu'une liste. Molette, L1 et R1 changent à qui l'on parle ; 1 à 6 choisissent directement.
- **C'est un écran comme un autre** (`assets/ui/orders.ron`) : le joueur ne marche pas pendant ce temps, et l'option de pause dans les menus s'y applique.
- **Pour tous les menus** : la souris y part du centre, et le clic ou le bouton qui ferme un menu ne fait plus rien en jeu. Avant, il pouvait donner un coup.
- Une touche déjà prise par le joueur le reste.

## D215 — Le chien (v0.4, jalon 7a)

Chiens errants, seuls ou par deux, en plaine, prairie fleurie, savane et forêts claires : les villages n'existent pas avant la v0.7. Ils suivent un moment les passants et s'apprivoisent en 1 à 3 morceaux de viande, crue ou cuite. Plus résistants que le loup (20 de vie contre 16), ils mordent moins fort (3 contre 4). Quatre robes, un chiot. Mesuré avec `census 0` (16 mondes, vue 8) : 1,4 chien autour du point de départ.

## D216 — Le chat sauvage et le bond (v0.4, jalon 7b)

- **Brique `Pounce`** : l'animal se ramasse, saute sur sa cible et frappe au contact. Bond et griffes partagent le même délai entre deux coups : ils ne se doublent pas. Le chat se distingue ainsi du loup (meute) et du chien (solide) : seul, rapide, fragile (12 de vie), un gros coup puis de petits.
- **`noticed` dans l'espèce** : part de la distance à laquelle les autres la voient et l'entendent. Un lapin remarque un chat bien plus tard qu'un loup.
- **Le chat vit où le loup ne vit pas** (jungle, savane, marais, montagnes chaudes, prairies fleuries). Dans les mêmes forêts, un chat seul prenait la place d'une meute : en DS, 0 loup contre 1,9 avant.
- **S'approcher pour frapper** : une créature arrivée ne recule plus qu'à 30 % de sa distance d'arrêt. Celles qui frappent de près restaient sinon hors de portée.
- **Ces cinq espèces ne laissent que de l'expérience**, sauf une plume pour le perroquet : rien ne pousse à tuer ce qu'on peut apprivoiser.

## D217 — Le perroquet, soigneur (v0.4, jalon 7b)

- **Son chant soigne d'un coup tous les blessés proches**, le maître et ses autres compagnons (nouveau rapport `Comrade`). Un à la fois, le maître prenait tout.
- **Les animaux volants se posent** pour se reposer ou s'asseoir, si le sol dessous est sec et sans danger ; sinon ils restent en l'air. `aloft: true` garde la luciole en vol. Un volant suit la poitrine de son maître, pas ses pieds.
- Quatre robes : écarlate, émeraude, azur, cendrée (rare). Le petit a celle d'un de ses parents.

## D218 — La tortue géante, protecteur (v0.4, jalon 7b)

60 de vie, insensible à 90 % des reculs, très lente. Elle ne suit pas un joueur qui court : elle le rejoint par le retour des compagnons perdus (D213), vérifié par un test. Sa morsure est faible (1) : son rôle est de prendre les coups. Pas de laisse, elle est trop lourde.

## D219 — Le furet, utilitaire (v0.4, jalon 7b)

- Il ne se bat pas et ramasse tout ce que son maître peut porter, sauf ce que le maître a jeté.
- **Un objet inaccessible est laissé 30 secondes** : il bloquait les autres.
- **Il lâche ce qu'il porte dès qu'on le tient** (laisse, monture).
- Repérer les pièges reste reporté (D211).

## D220 — La luciole géante, utilitaire (v0.4, jalon 7b)

- **Une seule lumière par image**, celle qui éclaire le mieux le joueur (main ou luciole) : plusieurs lucioles ne s'ajoutent pas et le coût ne change pas. L'option « Lumière tenue » la raccourcit (préréglage DS) ou la coupe.
- **Une luciole sauvage brille sans éclairer autour d'elle** : la lumière sauterait de l'une à l'autre.
- Sa lumière n'éloigne pas les monstres : elle n'existe que sur l'écran. Seules les vraies lumières protègent un lieu.
- **Catégorie `insects`** (4 au plus, la nuit, disparaît le jour). La somme des limites passe à 90 ; en DS, les monstres gardent leur part de 11.
- Pas de petit : elle vient seule, la nuit, et se gagne avec des fleurs.

## D221 — L'équipe de trois, mesurée (v0.4, jalon 7b)

- **Mesure** : `--example team`, 48 nuits par équipe dans les mêmes mondes, joueur simulé avec épée sans armure. Détail dans `docs/regles/equilibrage.md`.
- **Résultat** : seul, 12 nuits survécues sur 48 ; trois attaquants, 46 ; loup, perroquet et tortue, 44, avec moins de vie perdue (14 contre 23, et 37 seul).
- **Premiers réglages trop forts** : le joueur immobile survivait à toutes ses nuits avec l'équipe variée. Le chant passe de 4 s toutes les 4 à 5 s à 4 s toutes les 13 à 15 s, sous 70 % de vie ; la provocation, de 6 s toutes les 6 à 8 s à toutes les 14 à 16 s, à 8 blocs. L'immobile meurt maintenant plus d'une nuit sur trois.
- **Coût** : environ 16 µs de plus par tick pour trois familiers qui marchent, 40 µs pour huit, sur 50 000 disponibles (machine de la session, sans valeur pour la DS).

## D222 — Suites de la revue de J7a (v0.4, jalon 7b)

- **« Attaquer » s'arrête** si l'animal reste 5 secondes sur place sans toucher sa cible (vitre, ravin).
- **Apprivoiser un petit compte** : message, statistique et recette du sifflet. Il ne prend une place qu'adulte. Un petit né de parents apprivoisés ne compte pas.
- **Manette** : ouvrir un menu replaçait la souris au centre, ce que le système annonce comme un mouvement de souris. Le jeu ne la déplace plus manette en main, et ignore ce faux mouvement.
- **Limite de compagnons** à la création du monde : 3 (normal), aucun, 1, 2, 5 ou 8.
- **64 compagnons** au plus dans la liste, au lieu de 16 ; ceux qu'on ne peut joindre qu'au sifflet passent avant ceux qui attendent sur place.

## D223 — L'équipement de familier (v0.4, jalon 7c)

- **Trois places** (armure, collier, harnais), dites par l'espèce (`wears`). Les pièces sont des `harnesses/`, comme la selle : même rangement, même sauvegarde, même écran que le cheval. Seul le maître y touche.
- **Améliorations** : celles de l'enclume du joueur, avec une famille d'emplacements à part (`strata:companion`). Sept, au moins une par rôle.
- **Même effet non cumulable** : par sorte, l'effet de base le plus fort des pièces, puis l'amélioration la plus forte par-dessus, comme pour le joueur.
- **Protection** 6, 10, 12, 16 (cuir, fer, or, diamant) et 1, 1, 2, 2 emplacements, comme le joueur.
- **Plus de vie ne soigne pas** : sinon, remettre son collier soignerait en plein combat.
- **La lumière d'une luciole** s'arrête à 15 avec le verre poli.

## D224 — L'équipement à l'écran (v0.4, jalon 7c)

- **Une texture par métal pour les sept modèles d'armure** : 4 textures de 64×64 au lieu de 28 (mémoire de la DS).
- Le collier porté remplace le collier rouge des apprivoisés. **Le harnais ne se voit pas** : il se confondait avec l'armure.
- **Accroupi et clic droit** ouvre l'écran ; clic droit avec la pièce la met. Le clic droit seul fait toujours asseoir.

## D225 — Suites de la revue de J7b (v0.4, jalon 7d)

- **Le repos appartient à qui reçoit** : 13 s entre deux chants sur le même blessé, 14 s entre deux provocations du même ennemi, quel que soit le familier (`rest` dans l'esprit). Avant, trois perroquets couvraient 497 ticks sur 600, un seul 180.
- **Un familier assis ou petit n'aide plus** : il échappait à la limite de trois.
- **« Attendre » interdit de bondir** : le chat quittait sa place. Il griffe encore qui le touche.
- **Une attaque sans coup porté s'arrête après 20 s**, même si l'animal court : une cible derrière une vitre l'occupait sans fin. Le dernier coup est noté pour lui seul, plus d'après le dernier agresseur de la cible.
- **Remesuré** : l'équipe de D221 n'en souffre pas (23 nuits sur 24, joueur qui se défend). L'équipement n'apporte un gain net qu'au soigneur et au protecteur ; détail dans `docs/regles/equilibrage.md`.

## D226 — L'arc et les flèches (v0.4, jalon 8a)

- **Un champ `bow` d'objet, pas un `weapon`** : frapper avec l'arc est un coup de poing. L'amélioration de dégâts de l'enclume compte quand même pour les tirs.
- **L'arc ne domine pas l'épée** : 6 dégâts par tir complet, 1,1 s pour bander, donc moins de dégâts par seconde qu'une épée de bois. Il paie en flèches, en endurance et en lenteur ce qu'il gagne en distance.
- **Le serveur décide** : le client dit « bander », « lâcher » ou « abaisser » (`CancelUse`). Le tir est lancé d'abord, la flèche n'est prise que s'il part.
- **À qui sont les flèches** : le projectile porte l'objet que le joueur reprendra. Seules celles tirées en survie en portent un. Plantées, elles restent dans le mur si l'inventaire est plein ; bloc cassé, fin de vol ou monde non chargé : elles tombent en objet. Celles qui blessent sont perdues, un mannequin les rend. Celles des monstres et du créatif sont à personne et disparaissent.
- **Sauvegarde** des seules flèches à reprendre, en vol ou plantées (`entities.ron`, champ `arrows`).
- **256 projectiles au plus** : au-delà, la plus ancienne plantée tombe pour laisser place.
- **Pas de tir ami** : les flèches du joueur passent à côté de ses familiers et de sa monture.
- **Correction au passage** : un objet jeté partait en miroir du regard (est et ouest, haut et bas inversés). Jet et tir utilisent maintenant la même direction (`Game::look_direction`), avec un test pour chacun.

## D227 — Le squelette archer (v0.4, jalon 8a)

- **Esprit du pack** : `Shoot` et `KeepAway` ensemble, puis `Hunt` quand il ne voit plus personne. Il recule sous 6 blocs et tire jusqu'à 14.
- **Visée imparfaite** : `lead: (0.2, 1.1)` dit quelle part du déplacement de la cible il prévoit, tirée à chaque flèche, et `spread` l'écart. Un test vérifie qu'un joueur qui change de sens toutes les demi-secondes est touché deux fois moins au moins qu'un joueur immobile.
- **Il ne tire pas à travers ce qui arrête un corps** (mur, vitre, barrière), au début du geste comme au tir.
- **Le geste se voit et s'entend** : signe `Draw` une seconde avant le tir, `Attack` au tir.
- **Son arc est dans son modèle**, pas un objet tenu : un modèle et une texture de 64×32, comme le zombie.
- **Fréquence** : environ un monstre sur six (poids 2 contre 10, seul), dans la même limite, donc pas plus de monstres au total. Un premier réglage (poids 5, par deux, 3 dégâts, 16 blocs) faisait passer les nuits survécues en armure de 21 à 10 sur 24 : dégâts à 2, portée à 14, écart de 5°, un tir toutes les 3,5 s.
- **Le joueur simulé** (`--example nights`) ne connaissait que le zombie et restait planté devant les archers. Il frappe désormais tout monstre hostile et, dans la nature, avance vers qui le blesse de loin. Les nuits simulées ne se comparent donc plus à celles d'avant D227.

## D228 — Le soleil et les monstres (v0.4, jalon 8a)

- **Le zombie brûle, le squelette fuit.** Le fichier de version demande « brûlent ou fuient le soleil selon l'espèce ». Le zombie, lent et têtu, ne cherche plus l'ombre : `burns: true` dans `mob`, et sa brique `Shelter` est retirée. Le squelette garde la sienne et ne brûle pas. Deux espèces, deux réactions à comprendre.
- **Règle** : de jour, sans rien au-dessus de la tête, hors de l'eau et tête nue, regardée une fois par seconde. Le feu dure 4 s de plus à l'ombre ; c'est l'effet `burning` du joueur, donc l'eau l'éteint et un zombie en feu y court (`Escape`).
- **Casque** : `helmets` dans `creature_spawns/` (objet, part). Un zombie sur dix a un bonnet de cuir, visible, sauvegardé, laissé à sa mort. Un zombie invoqué n'en a pas.
- **Signe** : flammes et crépitement (`Burn`) chaque seconde.
- Les mondes des tests gardent des zombies qui ne brûlent pas : ils sont presque tous de jour. Le soleil a les siens (`sun_tests.rs`).

## D229 — Les zombies et les portes (v0.4, jalon 8a)

- **Pas de réglage « difficulté » dans le jeu** : « difficile » est donc un danger loin de tout au-dessus de 100 % (« nuits terribles »). Option de monde `monsters_break_doors` : `hard` (par défaut), `never`, `always`. `creatures_change_blocks` coupé l'interdit aussi : aucune créature ne touche alors aux blocs.
- **En pack** : `batters: (seconds, cost)` dans le `path` de l'espèce. Pour qui poursuit quelqu'un, une porte fermée devient un chemin qui coûte `cost` blocs : il fait le tour s'il y a plus court.
- **Signe avant la rupture** : coups sourds chaque seconde, éclats, bras qui frappe et fissures, pendant 12 s. La porte cassée laisse son objet.
- **Un seul compte par porte** : à plusieurs, pas plus vite. Trois secondes sans coup, et elle est intacte.
- **Se taire suffit** : il oublie en 9 s qui il n'entend plus, la porte en tient 12. Une troisième défense, avec les murs et la lumière.
- **Écarté** : casser une porte par simple promenade, ou d'autres blocs que portes et portillons ; sauvegarder les coups en cours.

## D230 — Corrections de la revue des compagnons (v0.4, jalon 8d)

- **Aucun constat n'est faux**, sauf la moitié du dernier. Confirmés par un test qui échoue sans la correction : 2, 3 (pièce d'un pack absent), 6 et 7. Les autres le sont à la lecture du code. Pour le dernier : un maître qui saute ne fait pas lâcher l'objet au furet, un maître qui grimpe si. Le furet attend maintenant 4 s sans chemin avant de renoncer.
- **Un pack qui change les places** : au réveil, chaque pièce va à la place de son type ; celle qui n'en a plus tombe à côté de l'animal. Une pièce d'un pack absent reste dans la sauvegarde, même si une autre a pris sa place.
- **Coup sans effet** : un compagnon dont le coup touche une cible déjà blessée à l'instant par un autre garde sa cible.
- **Repos** : une provocation ou un soin allongé par l'équipement ne recommence pas avant sa fin, même si le pack donne un repos plus court.
- **Pièces portées** : comprises avec le temps, comme l'armure du joueur, par les compagnons qui accompagnent (pas par ceux qui attendent).
- **Ramassage** : au plus 12 sortes d'objets sans place examinées à chaque regard du furet. Au-delà, il attend que le joueur libère de la place.
- **Écran d'un animal sans sacoches** : ses pièces et sa fiche à la place du coffre vide.
- **Tests** : `companions/lasting_tests.rs`, `screens/slots/tests.rs`, `input/action.rs`. Le clonage des sacs (point 4) est une affaire de coût : aucun test ne le mesure.

## D231 — L'araignée et les murs (v0.4, jalon 8b)

- **Le mur est un chemin** : la recherche connaît monter, longer, passer un rebord, redescendre et se laisser tomber de la hauteur permise. La physique suit : qui grimpe **tient** au mur sans glisser, regarde le mur, et ne tombe pas plus vite qu'il ne descend.
- **Jamais la tête en bas** : un toit qui dépasse d'un bloc l'arrête. C'est une défense à découvrir, en plus de fermer.
- **Une maison fermée reste un refuge** : ni porte, ni vitre, ni toit ne cèdent. Un trou d'un bloc suffit : elle est petite (0,9 × 0,8) exprès, pour que toit ouvert et fenêtre vide comptent.
- **Un coup la décroche** : une vraie poussée dépasse sa prise.
- **Neutre le jour**, d'après l'heure et non la lumière : même dans une grotte, le jour, elle laisse en paix. Frappée, elle se défend 15 s.
- **Écarté** : toiles (aucun bloc de toile), poison (types de dégâts au J11), objet « soie » sans usage. Elle laisse des fibres en attendant.

## D232 — La vesse-de-loup marcheuse et les explosions (v0.4, jalon 8b)

- **L'idée** : un champignon qui gonfle, pas un creeper. On le voit grossir de 60 % et on l'entend siffler deux secondes. Il a quatre parades (partir, se cacher, mouiller, tuer) et deux usages (le renvoyer comme un ballon, déclencher une réaction en chaîne). Le message de mort donne l'indice de l'eau.
- **Jamais contre un abri fermé** : la brique `Swell` demande de voir la proie sans mur ni vitre entre les deux, du début à la fin.
- **Brique réutilisable** : `core::blast::Blast` (puissance, portée, dégâts, poussée, écrits dans le pack) et `Game::explode`, à appeler telle quelle pour la poudre et les boss. Un bloc cède si sa distance et la dureté de tout ce qui est sur le chemin tiennent dans la puissance : pas de deuxième valeur par bloc.
- **Rien de perdu** : chaque bloc cassé laisse son objet comme avec le bon outil (l'expérience des minerais, non), en un tas par sorte. Les objets au sol sont épargnés.
- **Coffres protégés** plutôt que vidés : tout ce qui contient quelque chose (coffre, four, établi, tombe, lit, tableau) résiste, et un bloc solide de ce genre abrite ce qui est derrière. Vider un coffre inonderait le sol jusqu'à la limite d'objets, donc en perdrait.
- **Effondrement borné** : ce qu'une explosion prive de support tombe à 6 blocs au plus du centre (`shake_from`), contre 16 pour un coup de pioche.
- **Dans l'eau**, une explosion blesse mais ne casse rien.
- **Option** `explosions_break_blocks`, activée par défaut. Pour les créatures, `creatures_change_blocks` doit l'être aussi.
- **Familiers** : blessés comme les autres, ils s'évanouissent (D213) et ne sont pas perdus.
- **Mèche non sauvegardée** : au rechargement, elle est à plat.

## D233 — Le rôdeur des grottes et les bruits qu'on fait exprès (v0.4, jalon 8b)

- **Presque aveugle** : il voit à deux blocs, de tous côtés, quelle que soit la lumière. Tout le reste passe par l'ouïe (× 1,8), avec la chasse et la mémoire des autres monstres : aucun code propre à l'espèce.
- **Un leurre est un bruit du joueur, ailleurs** : un objet jeté qui touche le sol, ou une flèche du joueur qui se plante, fait le bruit `clatter` à l'endroit de la chute. Tout ce qui écoute s'y laisse prendre, zombies compris.
- **Un signe pour l'ouïe** (`Hear`) : la créature montre qu'elle part vers un nouveau bruit. Sans lui, on ne pourrait pas apprendre ce qui l'attire.
- **Seulement en grotte** : champ `caves` des règles d'apparition. Le sol et le plafond doivent être naturels, donc ni surface ni cave construite.

## D234 — La chauve-souris géante : pendre, tourner, plonger (v0.4, jalon 8b)

- **Le piqué est une ligne droite** (brique `Swoop`) vers l'endroit où se trouve la proie à la fin du cri. Pas de poursuite : la parade est un pas de côté. Elle ne plonge que si son corps entier passe jusqu'à la proie, et un choc ou un dépassement met fin au piqué.
- **Dormir au plafond** (brique `Roost`) : quelques colonnes sondées par réflexion, un bloc plein au-dessus et la place de s'y tenir. Pendue et loin, elle ne coûte presque rien. Rien n'est sauvegardé de plus : elle se recouche au chargement.
- **Une créature volante qui garde ses distances tourne** au-dessus de sa proie au lieu d'attendre sur place. Elle restait sinon figée derrière un obstacle trop étroit pour elle.
- **`KeepAway` ne vaut plus derrière une vitre** : hors de portée minimale, il faut une ligne libre jusqu'à la proie. Le squelette en profite (point 6 de la revue de J8a).
- `MobDef.dive` : vitesse d'une créature volante pressée. Nouvelle posture `Hanging`, protocole 30.

## D235 — Corrections de la revue de J8a (v0.4, jalon 8d)

- **Porte attaquée, puis interdite** : si une option ou le danger change pendant l'attaque, le monstre abandonne sa route ; il n'ouvre une porte que si son espèce sait le faire.
- **Arc d'un pack** : étiquette de munitions ou son inconnus signalés au chargement.
- **Bourse rétrécie par un pack** : sautée par la recherche de flèches, comme par le retrait.
- **Flèche plantée** : sa position reste dans le bloc touché (0,004 bloc au moins), donc rien de plus à sauvegarder et aucune arête ambiguë.
- **Recul d'une flèche** multiplié par la tension de l'arc. Une flèche sauvegardée en plein vol reprend un recul entier.
- **Aucun rayon** n'est lancé pour un tir ou un coup avant le tick où il peut partir ou porter.

## D236 — Ce qu'est une grotte, et à qui revient le tour (v0.4, jalon 8c)

- **Une grotte** a un sol et un plafond naturels, au moins 5 blocs opaques naturels au-dessus, et reste sombre en plein jour. Une cabane de rondins sur la terre et le dessous d'une arche n'en sont plus : rôdeur et chauve-souris n'y viennent pas.
- **Une espèce de grotte tirée là où il n'y en a pas** laisse aussitôt son tour à une autre, au même endroit. Avant, 7 tirages sur 24 étaient perdus à la surface, et elle se remplissait plus lentement la nuit.

## D237 — Butin des monstres, et ce que le soleil tue (v0.4, jalon 8c)

- **Chaque butin sert** : tissu et pépite (zombie), flèches et plume (squelette), corde (araignée, à la place des fibres que l'herbe donne déjà), champignon (vesse-de-loup), charbon et pépites (rôdeur), cuir (chauve-souris). Un test vérifie que tout objet laissé entre dans une recette ou se tire. Aucune pièce d'équipement tirée au sort ; le bonnet d'un zombie se voit avant.
- **Mort au soleil dans la nature : rien.** Condition de butin `Scorched`, écrite dans le pack (`Not(Scorched)` chez le zombie) : le feu du soleil a tué, sur un sol que personne n'a bâti, sans coup du joueur depuis 5 s.
- **Sol bâti : butin entier.** Les blocs bâtis sont ceux des murs de `refuge.ron`. Une ferme qui fait brûler ses zombies dans une cour pavée marche donc, comme toutes celles qui tuent par chute, lave, noyade ou explosion. Le joueur caché chez lui la nuit ne ramasse plus rien au matin dans les prés.
- **Sol bâti, au plus court** (précisé au J8e) : seul compte le bloc sous les pieds. Une bande de planches au pied de ses murs suffit donc à garder le butin du matin. C'est assumé : préparer le terrain, c'est déjà s'en mêler, et cela se découvre. Coffres, fours et établis comptent aussi ; un bloc naturel posé à la main (terre, pierre brute) ne compte pas, rien ne le distingue du terrain.
- **Écarté** : exiger un coup du joueur pour tout butin (casserait toutes les fermes) ; ne regarder que l'apparition dans une salle bâtie (invisible pour le joueur).
- **Expérience** : inchangée, seulement avec un coup du joueur. Une ferme donne des objets sans limite, le combat donne l'expérience en plus : c'est l'écart voulu entre les deux voies.

## D238 — Des simulations qui ne dépendent plus de la machine (v0.4, jalon 8c)

- **Passage tronqué** : chaque monde relisait les packs sur le disque, et un monde impossible à lire était sauté sans bruit. Un pack en cours d'écriture ou un changement de version pendant la mesure suffisait donc à perdre des mondes, ou à en mesurer d'autres. C'est l'explication la plus probable ; l'incident d'origine ne peut plus être vérifié. Les packs sont maintenant lus une fois, et un monde manquant arrête la mesure avec une erreur.
- **Chemins trouvés dans le tick** : les recherches se faisaient à côté, pendant que la simulation filait bien plus vite que le temps réel. Plus la machine était chargée, plus les monstres réfléchissaient en retard. Les nuits mesurées avant J8c ne se comparent donc pas à celles d'après.
- **Le joueur simulé** a une épée, ou un arc et la même épée au contact ; il remonte à la surface quand il coule. Il n'esquive toujours rien.
- **Grotte** : la plus proche grotte spacieuse, 10 minutes de jour, le joueur mine (un bruit toutes les 1,5 s). La vie perdue est comptée par espèce.

## D239 — Corrections de la revue de J8b (v0.4, jalon 8d)

Un test par point ; chaque test échoue sans sa correction, sauf les deux indiqués.

- **Explosion et supports** : ce qui perd son support pendant l'explosion laisse le même butin que ce qu'elle casse (une lanterne se retrouve). Ce qui s'effondre ensuite, aux ticks suivants, garde la règle ordinaire.
- **Portes** : retirées d'abord et entières ; une seule est rendue, quel que soit le centre.
- **Secousse** : 2 blocs par point de puissance au lieu de 6 blocs fixes ; la vesse-de-loup (2,9) ne change pas.
- **Aventure** : une explosion ne casse que ce que la carte permet au joueur de casser, qui que soit son auteur ; sans règle de la carte, rien. Elle blesse et repousse toujours.
- **Signe « a entendu »** : une fois par bruit nouveau, même si la créature a fait autre chose entre-temps.
- **Objets restaurés** : ils ne font plus de bruit au chargement. Un objet sauvé en plein vol tombe donc sans bruit.
- **Plafond occupé** : une chauve-souris choisit une autre place. Avant, elle visait celle d'une autre et perdait jusqu'à 15 s ; elles ne se superposaient pas.
- **Hors de sa grotte**, une espèce de grotte s'en va comme un zombie en pleine lumière : loin du joueur, hors de sa vue, en 30 s environ. Cela vaut aussi dans une base reliée à une grotte. Près du joueur, elle reste.
- **Araignée sur une corde ou une échelle sans mur** : constat infondé, elle monte ; un test le garde.
- **Résistance des blocs retenue par cellule** (sans test propre : même résultat, plus vite). Gain modeste : à puissance 12, 1,37 ms au lieu de 1,84 dans le jeu (une mesure sur machine chargée) ; à puissance 3, aucun gain, environ 1 µs de plus sur 6 dans le benchmark `blast`.

## D240 — « Crocs et griffes » et le vrai gain de l'équipement (v0.4, jalon 8c)

- **Mesure** : un familier seul contre des vagues de 1, 2 puis 3 zombies, 200 graines, les mêmes pour chaque équipement (`--example duels`). Tableau dans `equilibrage.md`.
- **L'équipement des attaquants sert beaucoup** : tout en fer, un loup tue 2,0 zombies de plus ; tout en diamant, 6,5. Les nuits ne le montraient pas, car une équipe y survit déjà presque toujours.
- **Crocs et griffes : +15 / +25 / +35 %** au lieu de +10 / +20 / +30. Ce qui compte est le nombre de coups pour abattre un zombie (20 PV) : le chien passe de 7 à 6 dès +15 %, à 5 vers +33 % ; le loup de 5 à 4 à +25 %. À l'ancien +10 %, aucun des trois ne gagnait un coup.
- **Par niveau, contre 20 PV** (relu au J8e) : le chien gagne un coup aux niveaux 1 et 3 (7, 6, 6, 5), le loup au niveau 2 seulement (5, 5, 4, 4). Un niveau sur deux ne change donc rien pour un même familier. Paliers gardés : chaque niveau sert à l'un des deux, et J11 (types de dégâts, résistances) changera ces comptes. À refaire à ce moment.
- **Ce qui reste faible** : le premier niveau n'apporte rien de mesurable au loup ni au chat. Le niveau 2 n'a pas été mesuré seul. +25 / +35 / +50 n'apportait guère plus : écarté.

## D241 — Poids des monstres et cibles des nuits (v0.4, jalon 8c)

- **Poids** : zombie 8 (10), araignée 4 (3), squelette 3 (2), vesse-de-loup 2, rôdeur 4 et chauve-souris 3 en grotte. But : plus de variété à danger comparable, pas une nuit plus dure. Aucun écart de survie démontré ; le zombie reste l'espèce la plus fréquente.
- **Cibles** : proposées dans `equilibrage.md`, par armure, arme et profil, à valider. Elles décrivent à peu près l'état mesuré : dégâts, vies et rythme des vagues n'ont donc pas été touchés.
- **Fermes** : environ un quart de monstres en moins qu'en D210 (2,6 par minute au lieu de 3,6). Cause : la taille moyenne des groupes passe de 2 à 1,53 (26 monstres pour 17 points de poids dans une salle), ce qui prévoit 2,75 par minute. Le butin par monstre reste proche (1,26 objet au lieu de 1,2), donc environ un quart d'objets en moins par minute. Non compensé.
- **Non traité** : le joueur simulé n'esquive rien, la chauve-souris gêne sans blesser, `wild_danger` à 200 % n'est pas nettement plus dur que 100 %.

## D242 — Têtes de créatures générées depuis les modèles (v0.4, jalon 9)

- **Choix** : au chargement, chaque espèce qui a une vie (`mob`) reçoit sa tête sans une ligne de plus : bloc, objet, icône, nom et modèle sont tirés de son propre modèle (l'os de la tête et ce qu'il porte). Un test échoue si une espèce n'en a pas, boss et dieux compris.
- **Couche la plus basse** : un pack remplace n'importe quelle partie en l'écrivant lui-même (`blocks/`, `rigs/`, `textures/`, traductions). Le champ `head` de l'espèce règle la chance, le déguisement, l'os et la taille.
- **Mémoire** : aucune peau ajoutée à l'atlas, seulement deux images de 16 px par espèce (face et icône).
- **Un nom pour toutes** : une seule phrase (`mob-head`) ; en français, chaque espèce donne l'attribut `.of` (« de loup », « d'araignée »).
- **Plusieurs robes** : la tête a toujours la robe par défaut. À revoir si l'utilisateur veut une tête par robe.
- **Alternative écartée** : dessiner chaque tête à la main (oubli assuré à chaque nouvelle espèce).

## D243 — Qui laisse sa tête (v0.4, jalon 9)

- **2 % pour toute créature adulte et sauvage**, de quelque façon qu'elle meure : une ferme en donne donc aussi (voie mécanique).
- **Jamais** : un petit, une bête apprivoisée ou qui a un maître, un monstre tué par le soleil dans la nature (même règle que son butin, D237), une vesse-de-loup qui éclate d'elle-même.
- **Hache de bourreau** : +10 points, seulement si c'est son coup qui tue. Lente, recette apprise avec la première tête.
- **Rune ou module plus tard** : la statistique `strata:beheading` existe ; un fichier dans `upgrades/` suffit, un test le prouve avec un pack.

## D244 — Têtes posées (v0.4, jalon 9)

- **Orientation dans le bloc** : 16 directions au sol, 4 au mur, sans donnée à côté. Casse, explosion, appui perdu et sauvegarde suivent donc les règles ordinaires des blocs : ni perte ni doublon.
- **Refuges** : la catégorie `strata:heads` n'y compte pour rien.
- **Affichage** : dessinées avec les créatures, un seul appel par espèce quel que soit le nombre. Réglage « Têtes affichées » (64 en DS, 0 = aucune), les plus proches d'abord, après les créatures vivantes.

## D245 — Têtes portées et détection (v0.4, jalon 9)

- **Emplacement d'apparence** : pour les yeux seulement. L'apparence ne change jamais une statistique (D167).
- **Emplacement de casque** : certaines têtes trompent l'espèce dont elles viennent, pour la vue et pour l'ouïe (de 30 à 50 % de portée en moins). Le prix est de renoncer à l'armure d'un casque.
- **Statistique cachée**, apprise en portant la tête, comme les autres.
- **Déguisement et invisibilité sont le même effet** (D249) : seul le plus fort compte. S'accroupir s'y multiplie. Aucun des deux ne fait perdre une proie déjà suivie.
- **Affichage** : la tête du joueur est masquée et celle de la créature suit son cou ; taille tirée de la moyenne de la largeur et de la hauteur, pour que le long cou du cheval reste lisible.

## D246 — Collection de têtes (v0.4, jalon 9)

- **Journal** : onglet « Têtes » à part du bestiaire, qui dira autre chose (J10). Les manquantes sont des « ? » sans nom : le savoir se découvre.
- **Progrès** : critères `Heads(n)` et `AllHeads`. Le second compte les espèces des packs présents, il s'étend donc seul ; déjà obtenu, il le reste.
- **Compte dès que la tête est en main ou dans un sac porté**, même si le monde n'enregistre pas les progrès. Rien ne compte tant qu'on est en créatif, mais une tête prise en créatif compte au retour en survie : elle est alors dans l'inventaire, comme tout autre objet.

## D247 — Corrections de la revue de J8c (v0.4, jalon 8e)

- **`wild_danger` relève enfin le nombre de monstres** : jusqu'à moitié plus à 200 % (36 au lieu de 24), loin des maisons seulement. « Créatures au plus » reste un plafond strict : les monstres en plus ne prennent que la place libre, et tant qu'ils débordent de leur part, personne d'autre ne vient au-delà du total. À 100 %, rien ne change (mêmes fermes, à l'arrondi).
- **Effet mesuré** (refait au J11) : 15 à 16 monstres dehors au lieu de 10 à 11, 11 au lieu de 7 en DS. Sans armure à l'épée, 21/48 nuits (31 à 58 %) contre 71/96 (64 à 82 %) : la survie baisse nettement.
- **Soleil seul coupable** : un autre feu (lave, flammes), une morsure de familier ou un coup du joueur suffisent à garder le butin. La morsure ne donne pas d'expérience. En l'air, c'est le dernier sol touché qui compte.
- **Sol bâti** : coffres, fours, établis et meubles en font partie, pour le butin comme pour reconnaître une salle ou une grotte. Une simple lumière non, car la nature en a.
- **Indice en jeu** : une note du journal (`strata:sunburnt`) s'écrit la première fois que le soleil ne laisse rien à moins de 32 blocs du joueur. C'est une règle du jeu, pas du lore.
- **Chauve-souris** : la place visée par une autre compte comme prise.
- **Simulations** : tout monde manquant arrête `farms`, `census` et `team` ; `nights` annonce les mondes sans grotte. Les monstres amassés avant la mesure sont retirés et chaque monde a sa chance : ne pas comparer aux nuits de J8c. **Corrigé au J11** : ceux à plus de 24 blocs restaient. Sans armure à l'épée, la référence passe de 56/96 à 76/96 (70 à 86 %).
- **Constat à moitié faux** (point 12) : le butin **par monstre** reste proche, mais une ferme donne environ un quart d'objets en moins par minute (D241).

## D248 — Éléments et natures (v0.4, jalon 11a)

- **Un élément par sorte de dégâts** (`elements/`, champ `element` de `damage_types/`) : physique et huit éléments. Brûlure, feu, lave, chaleur : feu. Froid : glace. Noyade : eau. Étouffement : air. Le reste est physique. Terre, foudre, vie et esprit n'ont pas encore de source : ils attendent la magie (v0.9), mais les espèces disent déjà ce qu'elles en craignent.
- **Résistance du joueur inchangée** : l'élément nomme la statistique (`strata:fire_resistance`, `strata:cold_resistance`) et le calcul reste celui de la v0.3. Un test compare les valeurs.
- **Nature d'une espèce** (`nature`) : des parts par élément et par sorte précise (×1,5 faible, ×0,5 résiste, 0 insensible). La sorte précise l'emporte sur l'élément : un squelette résiste aux flèches, pas aux coups. Un test échoue si une espèce vivante n'en déclare pas.
- **Force chez soi** : un seul nombre par espèce (`home`), dans ses biomes, dans les grottes ou dans l'eau. La force d'une espèce ne dépend jamais du joueur. Rôdeur et chauve-souris vivent en grotte : leurs dégâts de base baissent d'autant, leur force y reste celle d'avant.
- **Lisible en jeu** : viser une créature montre son nom, « chez lui, plus fort », et pendant 2,5 s si le coup a porté là où ça fait mal. La première fois, un message le dit.
- **Accroche du bestiaire (J10)** : `Insight { species, about }` est gardé avec les progrès du joueur et sauvegardé. Rien n'est appris en créatif.
- **Conséquence** : un zombie au soleil meurt en 13 s environ au lieu de 20, car le feu lui fait moitié plus mal.

## D249 — Effets de statut (v0.4, jalon 11b)

- **Un effet est un fichier** (`status_effects/`) fait de briques : dégâts répétés, vie rendue, allure, bouclier, actions interdites, fuite, portée à laquelle on est remarqué. Aucune espèce ni aucun effet n'est nommé dans le code.
- **Jamais de cumul** : le plus fort agit ; un plus faible mais plus long attend derrière et reprend pour le temps qui lui reste (quatre au plus en attente). Fort et court puis faible et long, ou l'inverse : même résultat. Entre effets différents, seul le pire ralentissement et la meilleure hâte comptent.
- **Contrôle** (étourdi, enraciné, peur, sommeil) : 2,5 s au plus sur un joueur, puis « Ressaisi », qui empêche tout contrôle pendant 8 s. Même répit pour les créatures, sans la limite de durée. Un coup réveille le dormeur.
- **Peur sur le joueur** : il ne peut plus frapper, mais garde ses jambes. Retirer la direction au joueur serait désagréable, surtout à la manette. Une créature, elle, s'enfuit.
- **Mode créatif et spectateur** : les effets nuisibles sont retirés et refusés. **Monture** : si elle est tenue, le cavalier ne va nulle part. **Mort** : rien ne reste. Changer de dimension garde les effets, comme la vie.
- **Affichage** : une ligne au HUD (trois noms, puis « +n ») et une feuille à gauche de l'inventaire, avec le remède des malédictions. Sur une créature, une particule toutes les 0,35 s, réduite ou coupée par le réglage **Particules**.
- **Coût** : environ 0,5 µs par tick et par créature qui porte cinq effets, soit 0,17 ms pour 300.
- **Armes** : `weapon_effects/` est à part des objets, car la torche est un bloc.

## D250 — Malédictions et sources (v0.4, jalon 11c)

- **Une malédiction est un effet sans durée** : son champ `curse` liste ses remèdes, et un seul suffit. Trois remèdes existent : une nuit, un feu, un bain. Tous sont à portée d'un débutant.
- **Découvrable en jeu** : un message l'annonce, la feuille à gauche de l'inventaire donne le remède, un autre message dit quand elle est levée.
- **Légères** : aucune ne tue ni n'interdit quoi que ce soit. Elles ne touchent que les joueurs, car une créature n'irait jamais chercher le remède.
- **Sources** : les monstres qui existent déjà, la hache (saignement) et la torche (feu). Pas de nouvelle arme : c'est le jalon 12.
- **Sans source pour l'instant** : gel, enraciné, peur, sommeil, hâte, bouclier, invisibilité. Ils attendent la magie et les potions ; `/effect` permet de les essayer. La page « Effets » du wiki le dit.
- **Nuits** : 71/96 sans armure à l'épée, contre 76/96 sans J11 ; aucun écart démontré sur les six lignes, ni en grotte, ni dans les duels. Détail dans `equilibrage.md`.

## D251 — Corrections des revues de J9 et J8e (v0.4, jalon 11d)

- **Hache puis flèche** : le bonus de la hache ne vaut que pour son propre coup. Un projectile l'efface.
- **Animaux à 200 %** (constat en partie faux) : leur part ne tombe pas à zéro. Les monstres en plus leur prennent au plus leur excédent, soit 5 places sur 22 en DS. Laissé tel quel, avec un test : réserver toute leur part annulerait l'option, car les parts font déjà le total.
- **Icône de progrès introuvable** : erreur signalée, premier objet du jeu à la place. Rien d'autre ne disparaît.
- **Tête d'une espèce sans modèle** : cube à texture manquante et erreur de pack, au lieu d'un bloc solide invisible.
- **Portrait** : il recule si une oreille ou une corne dépasse.
- **Tête en main gauche** : pas « portée ». **Four allumé** : bien un sol bâti.
- **Têtes posées** : position, orientation et modèle gardés par colonne. Poser un bloc ne fait relire la colonne que si l'un des deux est une tête. 640 têtes sur un mur : 39 µs par image au lieu de 76 (`heads_wall_640`).
