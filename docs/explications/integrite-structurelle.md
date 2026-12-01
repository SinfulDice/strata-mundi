# Intégrité structurelle

## À quoi ça sert

Un bloc qui s'avance trop loin dans le vide depuis ce qui le porte **tombe tout droit** et reste où il atterrit, comme du sable. Chaque matériau a sa **portée en surplomb**, écrite dans son pack. Cela vaut pour les constructions et pour les mines (une salle trop large s'effondre en son milieu). C'est une option de monde (`/gamerule structural_integrity`), activée par défaut dans les nouveaux mondes.

## Comment ça marche

### Ce que dit le pack

Un bloc de `blocks/` porte `overhang: Some(n)` (0 à 16) : il peut s'avancer de `n` blocs. Sans ce champ, il est **fixe** : il ne tombe jamais et porte ce qui s'appuie sur lui (feuilles, glace, coffres, établis, roche-mère). Le chargeur refuse une portée sur un bloc non solide ou qui garde un contenu (coffre, four, établi), car un bloc qui tombe ne déplace pas ce contenu. Les valeurs du jeu de base sont dans `docs/regles/equilibrage.md`.

### La distance à l'appui

Pour chaque bloc avec une portée, on cherche sa **distance** à un appui :

- 0 s'il repose sur une **colonne** de blocs qui descend jusqu'au sol, un bloc fixe ou le bas du monde (au-delà de 64 blocs de colonne, on considère qu'elle touche le sol) ;
- la distance du bloc **sur lequel il repose** (une tour au bout d'une poutre est aussi loin que le bout de la poutre) ;
- un de plus qu'un voisin **à côté** ou **au-dessus** (pendu).

Un bloc dont la distance dépasse sa portée tombe s'il a du vide dessous ; s'il repose sur quelque chose, il reste (comme du sable posé) et ne porte plus rien. C'est une recherche en largeur où « reposer » ne coûte rien (une file à deux bouts).

```mermaid
graph TD
    A[Bloc changé : posé, cassé, brûlé] --> B[Lui et ses 6 voisins]
    B --> C{Repose sur une colonne jusqu'au sol ?}
    C -->|oui| D[Tenu : distance 0, on s'arrête là]
    C -->|non| E[On suit ses voisins qui ont une portée]
    E --> C
    D --> F[Distances depuis les blocs tenus et fixes]
    F --> G{Distance > portée et vide dessous ?}
    G -->|oui| H[Tombe tout droit jusqu'au premier bloc solide]
    G -->|non| I[Reste]
    H --> A
```

### Seulement autour des changements

Rien n'est calculé au chargement : grottes, falaises et arbres restent comme le générateur les a faits. `BlockUpdates` note chaque bloc dont la nature change (solide ↔ non solide, ou portée différente) ; à la fin du tick, `Integrity::fallers` examine la structure reliée à ces blocs, en s'arrêtant aux blocs posés sur une colonne qui touche le sol. Dans la roche pleine, presque tout est « posé » : l'examen s'arrête tout de suite. Les blocs qui tombent sont de nouveaux changements, examinés au tick suivant : un grand effondrement se fait couche par couche.

Le coût est **borné** : au plus `cells_per_tick` blocs examinés par tick (8 192 par défaut, champ `structure` de `world.ron`) ; au-delà, la structure est considérée comme tenue. Mesures (`cargo bench -p strata-core --bench structure`) : casser un bloc dans la pierre ~130 µs, casser un mur de maison en planches ~100 µs, effondrement d'une salle de 15 × 15 sous 10 blocs de pierre ~2 ms, aperçu ~1,5 µs.

### La chute

Un bloc qui tombe descend tant que la case du dessous n'est pas solide (air, plantes, liquides, torches) et la remplace. Au-dessus d'une colonne non chargée, il ne bouge pas. Tout passe par `BlockUpdates::set_block` : les torches et plantes qui perdent leur appui tombent aussi, les liquides se réveillent. Le résultat ne dépend que de l'ordre des changements (déterministe).

### L'aperçu

Le client a les mêmes règles (`UpdateRules::structure`) et calcule, pour le bloc qu'on s'apprête à poser (même placement que la prédiction), sa distance avec `structure::reach` sur le monde qu'il connaît (1 024 blocs au plus). Le HUD affiche « Portée : restant / portée » ou « Tomberait ! » sous le viseur, seulement si le serveur a dit que l'option est active (`ServerMessage::StructuralIntegrity`) et si le réglage « Portée des blocs » est activé.

## Fichiers

- `crates/core/src/structure/` : règles, `Integrity`, recherche (`region.rs`), chute, aperçu ; tests.
- `crates/core/src/updates/mod.rs` : notes des changements et effondrement en fin de tick.
- `crates/core/benches/structure.rs` : mesures.
- `crates/server/src/save/meta.rs` (`WorldMeta::structure`), `gamerules.rs` (règle `structural_integrity`).
- `crates/client/src/screens/hud_reach.rs`, `assets/ui/hud.ron` (étiquette `reach`), `assets/ui/world_options.ron`.

## Pour aller plus loin

- Pas d'animation de chute : le bloc disparaît et réapparaît en bas dans le même tick. Une entité « bloc qui tombe » pourrait venir plus tard.
- Pas de poids : une tour posée au bout d'une poutre ne la fait pas céder.
