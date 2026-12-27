# Mesures de performance et captures

## À quoi ça sert

Deux outils en ligne de commande permettent de vérifier le jeu sans y jouer :
- `--screenshot` produit une image fixe, pour contrôler le rendu (même sur un serveur sans écran) ;
- `--bench-scene` rejoue un trajet de caméra scripté et écrit un **rapport de performance** que l'utilisateur committe dans `perf-reports/`. C'est la **seule source** des FPS par profil : les mesures faites sur le serveur cloud (rendu logiciel) ne valent rien.

## Comment ça marche

```sh
strata --screenshot screenshots/test.png --pos=-12,15.5,14 --look 41,-28 --size 1280x720
strata --bench-scene flyover --preset ds
```

- `--pos x,y,z` : position de la caméra ; `--look lacet,tangage` en degrés (0,0 regarde vers le nord, −Z ; 90 regarde vers l'est, +X ; un tangage positif regarde vers le haut).
- `--time <tick>` : heure du monde pour la capture, en ticks depuis le premier lever (24 000 par jour : 0 lever, 6 000 midi, 12 000 coucher, 18 000 minuit ; midi si absent). La position des nuages en découle aussi : deux captures à la même heure sont identiques. Avec `--seed`, c'est aussi l'heure de départ du monde temporaire. Ex. : `strata --screenshot screenshots/coucher.png --seed 42 --pos 0,175,0 --look=-90,8 --time 11700`.
- `--view first|behind|front` : montre le joueur dont les yeux sont à `--pos` (ses bras, ou son corps vu de derrière ou de devant). `--pose` choisit ce qu'il fait (`standing`, `walking`, `running`, `sneaking`, `jumping`, `swimming`, `climbing`, `sitting`, `lying`, `mining`, `eating`, `attacking`, `hurt`, `dead`), `--hold` et `--hold-off` ce qu'il tient, `--wear a,b,c` ce qu'il porte et `--away` la distance de la caméra en blocs. **Sans `--view`, ni bras ni corps** : `--hold` ne donne alors que sa lumière, et les captures de paysage ne changent pas.
- Une **scène de bench** est un fichier `assets/bench-scenes/<nom>.ron` : temps de chauffe (non mesuré), durée mesurée, et **images clés** (temps, position, orientation) entre lesquelles la caméra est interpolée.
- Avant la mesure, le jeu attend que les colonnes soient chargées, éclairées et maillées. La caméra regarde déjà depuis la première image clé : seules les sections proches de sa hauteur sont maillées. Le journal dit toutes les 10 secondes ce qui reste. En rendu logiciel et à une distance de vue de 16, compter 6 à 9 minutes.
- Pendant la mesure : synchronisation verticale coupée, temps de chaque image, temps CPU (préparer et soumettre l'image), temps GPU (requêtes d'horodatage, si la carte les supporte, lues quelques images plus tard pour ne rien ralentir), pic de mémoire du processus, ticks serveur par seconde.
- Le rapport `perf-reports/<date>-<machine>-<profil>.md` donne le FPS moyen, le **1 % low** (moyenne des 1 % d'images les plus lentes, converti en FPS : c'est ce qui se ressent comme des saccades), le 0,1 % low, et le contexte (système, processeur, carte graphique, résolution).
- Les captures de référence sont listées dans `docs/screenshots.ron` et vérifiées par l'agent `visual-tester`.

## Où c'est dans le code

- `crates/client/src/bench/` : `scene.rs` (lecture et interpolation), `stats.rs` (moyennes, 1 % low), `gpu_timer.rs` (horodatage GPU), `system.rs` (machine, mémoire), `report.rs` (Markdown), `mod.rs` (`BenchRun`).
- `crates/client/src/screenshot.rs`, `crates/client/src/render/offscreen.rs`.
- `crates/app/src/cli.rs` : les options de ligne de commande.

<details><summary>Côté Rust</summary>

- **`clap`** : `#[derive(Parser)]` sur la structure `Args` génère l'analyse des arguments et l'aide (`strata --help`). `value_parser = parse_vec3` branche une fonction de conversion maison.
- **`Arc<AtomicU8>`** : la carte graphique prévient quand une lecture est prête via une fonction de rappel exécutée ailleurs ; un entier atomique partagé (`Arc`) permet de le savoir sans verrou.
- **`serde` + `ron`** : `#[derive(Deserialize)]` sur `BenchScene` suffit pour lire le fichier RON.

</details>
