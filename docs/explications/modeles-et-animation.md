# Modèles articulés et animation

## À quoi ça sert

Une vache marche, tourne la tête, tombe quand elle meurt. Son modèle est un squelette d'**os** qui portent des **cubes** ; une animation fait tourner les os. Tout est décrit en pack : ajouter une espèce ne demande aucun code.

> Cette page couvre le format et le calcul des poses. Le dessin à l'écran s'ajoutera avec la suite du jalon.

## Comment ça marche

```mermaid
graph LR
    R[rigs/cow.ron : os et cubes] --> G[Rig]
    A[animations/quadruped.ron : mouvements par rôle] --> G
    S[skins/cow.ron : image dépliée] --> G
    E[Vitesse, regard, coup, mort] --> T[AnimationState]
    G --> P[pose : une matrice par os]
    T --> P
```

### Le squelette

Chaque os a un nom, un **pivot** (le point autour duquel il tourne) et parfois un **parent**. Quand le corps penche, la tête et la queue suivent, car elles sont ses enfants. Les positions sont en pixels (16 par bloc, réglable avec `density`), pieds à l'origine, l'avant vers le nord.

```ron
(name: "head", parent: "body", pivot: (0, 19, -8), roles: ["head"], cubes: [
    (from: (-4, 16, -15), size: (8, 8, 6), uv: (0, 28)),
]),
```

Les **attaches** (`MainHand`, `Head`, `Back`, `Seat`…) sont des points accrochés à un os : on y mettra objets tenus, chapeaux, selles et cavaliers.

### Les rôles

L'animation ne connaît pas la vache : elle bouge des **rôles**. « Les `leg` balancent de 28 degrés à chaque pas. » Chaque os dit quel rôle il joue et avec quel décalage : une patte à `phase: 0.5` est en avant quand l'autre est en arrière. `mirror: true` inverse les mouvements de côté (l'aile gauche reflète la droite), `gain` les amplifie.

Une piste suit la formule `centre + amplitude × vague`. La vague monte et descend (`Sine`) ou rebondit (`Bounce`, le corps à chaque pas).

| Mouvement | Quand | `length` |
|---|---|---|
| `idle` | immobile | secondes par cycle |
| `walk`, `run` | selon la vitesse | blocs parcourus par cycle |
| `air` | vole, tombe, nage | secondes par cycle |
| `rest` | assis, couché | secondes par cycle |
| `attack`, `hurt` | une fois | durée |
| `death` | atteint puis tenu | durée |

### Mélanger sans à-coups

Passer d'un coup de la marche à la course ferait sauter les pattes. Chaque mouvement a donc un **poids** entre 0 et 1, et la pose est la somme des mouvements multipliés par leur poids. Quand la vache accélère, le poids de la marche descend pendant que celui de la course monte. La vitesse elle-même est lissée, donc les poids le sont aussi.

Le pas avance avec la **distance** parcourue et non avec le temps : une vache lente fait des pas lents, et ses pieds glissent peu.

### Au loin

`pose` reçoit un `detail` de 1 à 0. À 0, la créature ne suit plus du regard et perd les petits mouvements marqués `fine: true` (oreilles, queue).

## Dessiner une créature (pour le client)

1. Une fois par modèle : `rig.quads()` donne les faces (positions, normale, place sur la peau, os), et `content.skins` l'image `rig.skin`.
2. Par créature : garder un `AnimationState::new(numéro)`. À chaque image, `advance(&rig.motion, &input, secondes)` ; `attack()` et `hurt()` quand le serveur annonce un coup.
3. `rig.pose(&state, detail, &mut matrices)` ajoute une matrice par os à un tampon commun à toutes les créatures.
4. Place d'un sommet : position et cap de la créature × matrice de l'os × position du sommet.
5. `rig.attached(point, pose)` donne la place d'un objet accroché, `rig.radius` la sphère pour savoir si la créature est à l'écran.

## Où c'est dans le code

| Quoi | Où |
|---|---|
| Format des fichiers | `crates/core/src/rig/def.rs` |
| Vérifications, tri des os, rayon | `crates/core/src/rig/build.rs` |
| Animation reliée aux os | `crates/core/src/rig/motion.rs` |
| État d'une créature, poids des mouvements | `crates/core/src/rig/state.rs` |
| Calcul de la pose | `crates/core/src/rig/pose.rs` |
| Faces à dessiner | `crates/core/src/rig/quads.rs` |
| Peinture des peaux | `crates/core/src/texture/skin.rs`, `crates/core/src/content/skins.rs` |
| Vache, zombie | `assets/packs/strata/{rigs,skins,animations}/` |
| Banc de mesure | `crates/core/benches/rig.rs` |

Pour peindre une peau, voir le [guide des textures](../guide-textures.md).

<details><summary>Côté Rust</summary>

- **Matrice `Affine3A`** : douze nombres qui résument « tourne puis déplace ». Multiplier la matrice du parent par celle de l'enfant enchaîne les deux mouvements : c'est ainsi que la tête suit le corps.
- **Tampon réutilisé** : `pose` écrit dans un `&mut Vec` fourni par l'appelant. Vidé avec `clear()`, il garde sa mémoire : plus aucune allocation après les premières images. Les calculs intermédiaires tiennent dans un tableau de taille fixe sur la pile.
- **Fonction pure** : mêmes entrées, même résultat, sans rien lire ni modifier ailleurs. On peut donc tester une animation sans fenêtre ni carte graphique.
- **Noms résolus au chargement** : les rôles sont des textes dans le pack, mais deviennent des numéros d'os une fois pour toutes. Comparer des textes à chaque image serait bien plus lent.

</details>
