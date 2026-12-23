# Couleurs, tableaux et bannières

## À quoi ça sert

Seize couleurs pour bâtir, des tableaux et des bannières pour décorer. Le défi technique : ne pas multiplier les images par seize.

## Comment ça marche

```mermaid
flowchart LR
    F[Fleur, roche, charbon] --> T[Teinture]
    T --> M[Mélange]
    M --> T
    T --> B[Blocs teints]
    T --> L[Métier à bannières]
    B --> N[Bannière unie] --> L
    L --> D[Bannière à motifs]
```

### Une image grise, seize couleurs

La texture de la laine est dessinée **en gris clair**. Au moment de dessiner un bloc, la carte graphique multiplie chaque pixel par la couleur de la teinture. Gris clair × rouge = rouge avec les mêmes ombres. C'est le mécanisme de l'herbe, dont le vert change selon le biome.

Résultat : seize laines, une seule image. Certains pixels, comme le bois d'une hampe, portent une marque (transparence 254 au lieu de 255) qui veut dire « ne pas teindre ».

### La poudre de béton

La poudre tombe comme le sable. Quand un bloc voisin change, le serveur regarde si de l'eau la touche ; si oui, il la remplace par le béton de sa couleur.

### Les tableaux

Un tableau de 4 × 2 est fait de huit blocs, chacun montrant son morceau d'image. En casser un retire les autres sans rien donner de plus : on récupère toujours **un** tableau, comme pour une porte.

### Les bannières

Une bannière est un bloc uni, plus une **liste de couches** : « croix, blanche », « étoile, jaune ». Cette liste suit l'objet partout : pile, coffre, bloc posé, sauvegarde.

Le métier ne fabrique rien côté client : on choisit un motif, le serveur vérifie la bannière, la teinture et le nombre de couches, puis renvoie l'aperçu.

Au mur, chaque couche est un rectangle teint posé un cheveu devant la précédente. Sans ce petit écart, les couches scintilleraient, car elles seraient exactement au même endroit.

## Où regarder dans le code

| Fichier | Rôle |
|---|---|
| `crates/core/src/content/dye.rs` | teintures et teinte d'un bloc |
| `crates/core/src/families/colors.rs` | déclinaison d'une famille en seize couleurs |
| `crates/core/src/texture/art.rs` | dessin des tableaux |
| `crates/core/src/banner.rs`, `crafting/banner_loom.rs` | couches et métier |
| `crates/server/src/game/{paintings,banners}.rs` | pose, casse, choix du motif |
| `crates/client/src/banner_cloth.rs` | motifs dans le monde |
| `assets/packs/strata/{dyes,banner_patterns}/` | couleurs et motifs, modifiables par un pack |

## Pour aller plus loin

- Ajouter un motif : un fichier dans `banner_patterns/`, sa texture grise et son nom dans les trois langues.
- Décisions : D139 à D143.
