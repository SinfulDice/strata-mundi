# Familles de blocs

## À quoi ça sert

Un matériau (pierre, chêne, briques…) existe en dalle, escalier, muret, pilier, version polie, fissurée… Écrire chaque bloc à la main ferait des centaines de fichiers. Ici, le pack déclare **le matériau et la liste de ses formes**, et le jeu fabrique le reste au chargement : bloc, objet, texture, recettes, butin et nom traduit.

## Comment ça marche

```mermaid
graph LR
    F[block_forms/slab.ron<br>comment faire une dalle] --> G[Chargeur]
    M[block_families/stone.ron<br>pierre : dalle, escalier…] --> G
    B[blocks/stone.ron<br>dureté, outil, sons…] --> G
    G --> R[stone_slab : bloc, objet,<br>texture, recettes, nom]
    E[blocks/stone_slab.ron<br>facultatif] -.gagne toujours.-> R
```

- **Héritage** : une dalle de pierre prend à la pierre sa dureté, son outil, ses sons, sa portée en surplomb et son inflammabilité.
- **Surcharge** : un fichier de bloc au même nom remplace le bloc généré. C'est ainsi que `stone_bricks`, plus ancien que les familles, est réutilisé.
- **Textures** : soit celle du matériau telle quelle (dalle), soit un dessin par-dessus : un *relief* (rainures et arêtes, éclaircit ou assombrit) ou une *couche* (mousse, fissures).
- **Noms** : la forme fournit la phrase (« Escalier en … »), le matériau son complément et son genre.

### Formes et états

Un bloc non plein est découpé en huit petits cubes (dalles, escaliers) ou décrit par ses branches (murets). Cette seule description sert au dessin, aux collisions, à la visée et à la lumière : ils ne peuvent pas se contredire.

Chaque position possible est un **état** : 3 pour une dalle, 40 pour un escalier (4 sens × haut ou bas × 5 coins), 36 pour un muret. Quand un voisin change, le serveur recalcule le coin ou les liaisons.

### Pas de matière gratuite

Un test essaie toutes les recettes de toutes les familles (établi, tailleur, four) et vérifie qu'aucune boucle ne rend plus de blocs qu'au départ.

## Ajouter un matériau

1. Le bloc de base dans `blocks/`, avec sa texture et ses noms (`.of` et `.gender` compris).
2. Une famille :

```ron
BlockFamily(
    materials: ["strata:marble"],
    shapes: ["strata:slab", "strata:stairs", "strata:wall"],
    variants: { "strata:polished": Variant(shapes: ["strata:slab"]) },
)
```

Pour des couleurs, `recolors` copie le matériau dans d'autres rampes de la palette.

## Où regarder

- `crates/core/src/families/` : lecture, génération, noms.
- `crates/core/src/shape/` et `content/form/` : formes et états.
- `crates/client/src/mesher/shapes.rs` : dessin.
- `cargo run --release --bin strata -- --screenshot vue.png --scene block_families` : la maison témoin.

<details><summary>Côté Rust</summary>

- `Shape` et `Form` sont des **enums** : le compilateur oblige chaque `match` à traiter toutes les formes, donc en ajouter une signale les endroits à compléter.
- Un état tient dans un `u8` (`code` / `from_code`) : pas d'allocation quand un voisin change.
- `#[serde(deny_unknown_fields)]` transforme une faute de frappe dans un pack en erreur claire.

</details>
