# Intégrité structurelle

## À quoi ça sert

Un bloc qui s'avance trop loin dans le vide depuis ce qui le porte **tombe tout droit** et reste où il atterrit, comme du sable. Chaque matériau a sa **portée en surplomb**, écrite dans son pack. Cela vaut pour les constructions et pour les mines (une salle trop large s'effondre en son milieu). C'est une option de monde (`/gamerule structural_integrity`), activée par défaut dans les nouveaux mondes.

## Comment ça marche

### Ce que dit le pack

Un bloc de `blocks/` porte `overhang: Some(n)` (0 à 16, au-delà : avertissement et 16) : il peut s'avancer de `n` blocs. Les autres genres :

- **ancre** (`anchor: true`, la roche-mère ; le bas du monde et les colonnes non chargées comptent aussi) : ne bouge jamais et porte tout, à n'importe quelle distance. Une ancre non solide (le portail) n'est jamais écrasée : un bloc qui tombe s'arrête au-dessus.
- **rigide** (solide sans `overhang` : feuilles, glace, coffres, établis, fours, lits) : ne bouge jamais (son contenu reste en place) et transmet l'appui comme la plus longue portée (16), **seulement s'il est lui-même soutenu**. Un rigide qui perd tout appui reste où il est mais ne porte plus rien.
- **ouvert** (non solide : air, plantes, torches, liquides, feu) : ne porte rien ; un bloc qui tombe le traverse, et s'il atterrit dessus, l'objet de la plante ou de la torche tombe au sol.

Le chargeur refuse une portée sur un bloc non solide, ancré ou qui garde un contenu (coffre, four, établi), car un bloc qui tombe ne déplace pas ce contenu. Les valeurs du jeu de base sont dans `docs/regles/equilibrage.md`.

### La distance à l'appui

Pour chaque bloc avec une portée, on cherche sa **distance** à un appui :

- 0 s'il repose sur une **colonne** de blocs (avec portée ou rigides) qui descend jusqu'à une ancre ou le bas du monde (au-delà de 64 blocs de colonne, on considère qu'elle touche le sol) ;
- la distance du bloc **sur lequel il repose** (une tour au bout d'une poutre est aussi loin que le bout de la poutre) ;
- un de plus qu'un voisin **à côté** ou **au-dessus** (pendu). Le haut du monde et la bordure ne portent rien.

Un bloc dont la distance dépasse sa portée tombe s'il a du vide dessous ; s'il repose sur quelque chose, il reste (comme du sable posé) et ne porte plus rien. C'est une recherche en largeur où « reposer » ne coûte rien (une file à deux bouts).

```mermaid
graph TD
    A[Bloc changé : posé, cassé, brûlé] --> B[Lui et ses 6 voisins]
    B --> C{Repose sur une colonne jusqu'au sol ?}
    C -->|oui| D[Tenu : distance 0, on s'arrête là]
    C -->|non| E[On suit ses voisins avec portée ou rigides]
    E --> C
    D --> F[Distances depuis les blocs tenus et fixes]
    F --> G{Distance > portée et vide dessous ?}
    G -->|oui| H[Tombe tout droit jusqu'au premier bloc solide]
    G -->|non| I[Reste]
    H --> A
```

### Seulement autour des changements

Rien n'est calculé au chargement : grottes, falaises et arbres restent comme le générateur les a faits. `BlockUpdates` note chaque bloc dont la nature change (solide ↔ non solide, ou portée différente) ; à la fin du tick, `Integrity::fallers` examine la structure reliée à ces blocs, en s'arrêtant aux blocs posés sur une colonne qui touche le sol. Dans la roche pleine, presque tout est « posé » : l'examen s'arrête tout de suite. Les blocs qui tombent sont de nouveaux changements, examinés au tick suivant : un grand effondrement se fait couche par couche.

L'examen ne va **pas plus loin qu'un rayon** autour du changement d'où il part (16 blocs par défaut dans chaque direction, `/gamerule structural_radius`) : au-delà, les blocs comptent comme tenus. Un effondrement garde l'origine du premier changement : les blocs qui tombent ne déplacent pas ce rayon, si bien qu'un coup de pioche dans une grotte naturelle immense ne fait céder que les environs du coup, alors qu'une salle de mine trop large (jusqu'à ~30 blocs) ou une construction s'effondrent entièrement. Une explosion compte pour un seul changement, avec un rayon de 2 blocs par point de puissance (6 pour une vesse-de-loup marcheuse).

Le coût est **borné** : au plus `cells_per_tick` unités par tick (8 192 par défaut, 64 au moins, champ `structure` de `world.ron`), une par bloc examiné et une par bloc lu en descendant une colonne (chaque colonne n'est lue qu'une fois par examen). Une structure plus grande est examinée **sur plusieurs ticks** ; rien ne tombe avant qu'elle soit vue en entier, et l'examen recommence si un changement la touche entre-temps. Le résultat ne dépend donc pas du budget (testé sur un vrai terrain généré, au-dessus d'une grotte large à 40 blocs de profondeur). Mesures (`cargo bench -p strata-core --bench structure`) : casser un bloc dans la pierre ~65 µs, casser un mur de maison en planches ~150 µs, premier tick de l'effondrement d'une salle de 15 × 15 sous 10 blocs de pierre ~1 ms, aperçu ~6 µs.

### La chute

Un bloc qui tombe descend tant que la case du dessous est ouverte (air, plantes, liquides, torches) et prend la place de la dernière ; il s'arrête au-dessus de tout bloc solide, d'une ancre (portail) et du bas du monde. Une plante ou une torche écrasée laisse son objet (`BlockUpdates::take_popped`, lu par le serveur) ; comme celles qui perdent leur appui, y compris les torches posées sur le bloc qui tombe. Joueurs, objets, orbes et mannequins qui se trouvaient dans la case d'arrivée sont remontés sur le bloc (`take_landed`, `server/game/falls.rs`). Tout passe par `BlockUpdates::set_block` : les liquides se réveillent. Le résultat ne dépend que de l'ordre des changements (déterministe).

### L'aperçu

Le client a les mêmes règles (`UpdateRules::structure`) et calcule, pour le bloc qu'on s'apprête à poser (même placement que la prédiction), sa distance avec `structure::reach` sur le monde qu'il connaît (1 024 unités au plus, le reste compté comme tenu). Le calcul n'est refait que si la case, le bloc ou le monde changent (`ClientWorld::revision`, `client/src/reach.rs`). Le HUD affiche « Portée : restant / portée », « Tiendra, sans rien porter » (hors de portée mais posé sur un bloc solide) ou « Tomberait ! », seulement si le serveur a dit que l'option est active (`ServerMessage::StructuralIntegrity`, à l'arrivée du joueur et à chaque changement) et si le réglage « Portée des blocs » est activé.

## Fichiers

- `crates/core/src/structure/` : règles, `Integrity`, recherche (`region.rs`), chute, aperçu ; tests.
- `crates/core/src/updates/mod.rs` : notes des changements et effondrement en fin de tick.
- `crates/core/benches/structure.rs` : mesures.
- `crates/server/src/save/meta.rs` (`WorldMeta::structure`), `gamerules.rs` (règle `structural_integrity`).
- `crates/server/src/game/falls.rs` : objets des blocs écrasés, entités remontées.
- `crates/client/src/reach.rs` (calcul mis en cache), `crates/client/src/screens/hud_reach.rs`, `assets/ui/hud.ron` (étiquette `reach`), `assets/ui/world_options.ron`.

## Pour aller plus loin

- Pas d'animation de chute : le bloc disparaît et réapparaît en bas dans le même tick. Une entité « bloc qui tombe » pourrait venir plus tard.
- Pas de poids : une tour posée au bout d'une poutre ne la fait pas céder.
- Un effondrement réexamine la structure (dans le rayon) à chaque couche ; il dure quelques ticks.
- Un tronc coupé à la base glisse d'un bloc vers le bas (les bûches ont une portée, les feuilles sont rigides et ne portent que si elles sont soutenues).
