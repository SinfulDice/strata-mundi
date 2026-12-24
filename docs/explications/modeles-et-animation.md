# Modèles articulés et animation

## À quoi ça sert

Une vache marche, tourne la tête, tombe quand elle meurt. Son modèle est un squelette d'**os** qui portent des **cubes** ; une animation fait tourner les os. Tout est décrit en pack : ajouter une espèce ne demande aucun code.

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

L'animation ne connaît pas la vache : elle bouge des **rôles**. « Les `leg` balancent de 28 degrés à chaque pas. » Chaque os dit quel rôle il joue et avec quel décalage : une patte à `phase: 0.5` est en avant quand l'autre est en arrière. La `phase` est une part de **vague**, pas de cycle : avec `frequency: 2`, 0,5 oppose toujours deux pattes. `mirror: true` inverse les mouvements de côté (l'aile gauche reflète la droite), `gain` les amplifie.

Une piste suit la formule `centre + amplitude × vague`. La vague monte et descend (`Sine`) ou rebondit (`Bounce`, le corps à chaque pas).

| Mouvement | Quand | `length` |
|---|---|---|
| `idle` | immobile | secondes par cycle |
| `walk`, `run` | selon la vitesse | blocs parcourus par cycle |
| `air` | vole, tombe | secondes par cycle |
| `swim` | nage (`air` s'il manque) | secondes par cycle |
| `climb` | échelle (`walk` s'il manque) | blocs montés par cycle |
| `rest` | assis | secondes par cycle |
| `lie` | endormi au sol (`rest` s'il manque) | secondes par cycle |
| `sneak`, `work`, `consume` | **s'ajoute** aux autres : accroupi, mine, mange | secondes par cycle |
| `attack`, `hurt`, `swap` | une fois (`swap` : change d'objet, à mi-course) | durée |
| `death` | atteint puis tenu | durée (5 s au plus) |

### Mélanger sans à-coups

Passer d'un coup de la marche à la course ferait sauter les pattes. Chaque mouvement a donc un **poids** entre 0 et 1, et la pose est la somme des mouvements multipliés par leur poids. Quand la vache accélère, le poids de la marche descend pendant que celui de la course monte. La vitesse elle-même est lissée, donc les poids le sont aussi.

Le pas avance avec la **distance** parcourue et non avec le temps : une vache lente fait des pas lents, et ses pieds glissent peu.

### Au loin

`pose` reçoit un `detail` de 1 à 0. À 0, la créature ne suit plus du regard et perd les petits mouvements marqués `fine: true` (oreilles, queue).

Au loin, le plus coûteux n'est pas de dessiner mais de calculer la pose. Une vache à 50 blocs ne la recalcule donc que 15 fois par seconde, puis 8 plus loin encore. Elle **glisse** quand même à chaque image : seules les pattes ont moins d'étapes, et cela ne se voit pas. Chaque créature a son propre décalage, sinon tout le troupeau serait recalculé dans la même image et le jeu aurait des à-coups.

## Une espèce et son modèle

Le fichier `entities/cow.ron` nomme le modèle :

```ron
Entity(rig: "strata:cow", size: (0.9, 1.4))
```

`size` est la boîte de collision. Elle ne dépend jamais du modèle.

## Dessiner cent créatures

```mermaid
graph LR
    M[Messages du serveur] --> E[ClientEntities : positions, regards]
    E --> C{Dans le champ ?}
    C -- non --> X[rien]
    C -- oui --> P[Puppet : pose, à son rythme]
    P --> F[CreatureFrame : os et instances]
    F --> G[Un appel de dessin par modèle]
```

1. **Une fois, au chargement** : les faces de tous les modèles et toutes les peaux (réunies dans une seule image, l'**atlas**) partent sur la carte graphique. L'atlas est borné à 64 Mo : si un pack a trop de grandes peaux, elles sont réduites, sauf celle du joueur.
2. **À chaque image**, on ne garde que les créatures assez proches et dans le champ de la caméra.
3. Chacune donne ses **matrices d'os** et une **instance** : sa place, son cap, sa lumière, sa peau.
4. La carte dessine toutes les vaches en **un seul appel** : même géométrie, instance différente. C'est le **rendu instancié**.

Les places sont relatives à la caméra : même à des millions de blocs de l'origine, rien ne tremble.

### Est-elle à l'écran ?

`rig.reach` est un cylindre autour des pieds qui contient la créature **quoi qu'elle fasse**. On le calcule au chargement, à partir des plus grands angles que l'animation permet. S'il touche le champ de vision, on dessine. Ce que la créature porte agrandit le cylindre. Un cylindre trop petit ferait disparaître un museau au bord de l'écran, un trop grand ferait dessiner pour rien.

### Entre deux ticks

Le serveur parle 20 fois par seconde, l'écran affiche 60 images ou plus. Le client fait donc glisser la créature entre ses deux dernières positions. Les angles prennent le chemin le plus court : de 350° à 10°, on tourne de 20°, pas de 340°.

La vitesse des pattes vient de la distance vraiment parcourue vers l'avant. Une vache poussée de côté ne marche pas, une créature téléportée ne fait pas mille pas d'un coup.

### Coups, blessures, mort

Le serveur envoie `EntityActed` : `Attack`, `Hurt` ou `Die`. Une blessure joue son mouvement et teinte la créature en rouge un court instant. Après `Die`, le client garde la créature jusqu'à la fin de sa chute, même si le serveur l'a déjà oubliée et même si les packs sont rechargés entre-temps.

### Réglages

| Réglage | Effet |
|---|---|
| Distance des créatures | au-delà, elles ne sont pas dessinées |
| Activité des créatures | au-delà, elles pensent moins souvent, puis se reposent ([Trouver son chemin](pathfinding.md)) |
| Animation des créatures | complète, réduite (poses plus rares), désactivée (pattes immobiles) |

## Accrocher ou superposer quelque chose

- `puppet.pose()` donne les matrices de la dernière pose ; `rig.attached(point, pose)` la place d'un objet accroché.
- Une armure, une laine ou une selle est un second modèle **enfilé** sur le premier. Son fichier le nomme avec `over` et ne répète que le nom des os qui portent des cubes :

```ron
Rig(skin: "strata:iron_armor", texture_size: (64, 32), over: "strata:player", bones: [
    (name: "body", cubes: [(from: (-4, 11, -2), size: (8, 12, 4), uv: (0, 0), inflate: 0.8)]),
])
```

- Au chargement, ces cubes sont attachés aux os du modèle de dessous. Il n'y a donc qu'une pose à calculer et à envoyer, et l'armure suit le corps exactement. Un os qui n'existe pas est signalé.
- `ClientEntities::dress` habille une créature : une liste de modèles (`Worn`), chacun avec une peau et une teinte au choix, et une marge pour ce qu'elle tient. `Outfit` garde cette liste et vérifie ce qui convient.
- Un rôle que l'animation ne connaît pas (vieux pack) est signalé ; son os reste immobile, les autres bougent.
- `CreatureFrame::add` dessine une créature (`Drawn`) et ses couches (`over`), ou rien si l'image est pleine.

### Petits et géants

`ClientEntities::resize` donne une échelle à une créature. Un veau à moitié taille fait deux fois plus de pas pour la même distance, un géant se voit de plus loin. L'échelle ne change pas les proportions : pour une grosse tête de bébé, il faut un modèle à part, qui peut garder la peau et l'animation de l'adulte.

Le joueur se sert des deux : voir [Le joueur à l'écran](joueur-a-l-ecran.md).

## Où c'est dans le code

| Quoi | Où |
|---|---|
| Format des fichiers | `crates/core/src/rig/def.rs` |
| Vérifications, tri des os | `crates/core/src/rig/build.rs` |
| Cylindre qui contient le modèle | `crates/core/src/rig/reach.rs` |
| Animation reliée aux os | `crates/core/src/rig/motion.rs` |
| État d'une créature, poids des mouvements | `crates/core/src/rig/state.rs` |
| Calcul de la pose | `crates/core/src/rig/pose.rs` |
| Faces à dessiner | `crates/core/src/rig/quads.rs` |
| Peinture des peaux | `crates/core/src/texture/skin.rs`, `crates/core/src/content/skins.rs` |
| Espèces | `crates/core/src/content/entity.rs` |
| Positions, regards, coups reçus du serveur | `crates/client/src/entities.rs`, `entities/creatures.rs` |
| Pose et rythme d'une créature | `crates/client/src/creatures/{puppet,cadence}.rs` |
| Ce qu'une créature porte | `crates/client/src/creatures/outfit.rs` |
| Contenu d'une image | `crates/client/src/creatures/frame.rs` |
| Carte graphique | `crates/client/src/render/creature_pipeline.rs`, `creature_mesh.rs`, `skin_atlas.rs`, `shaders/creature.wgsl` |
| Vache, zombie | `assets/packs/strata/{entities,rigs,skins,animations}/` |
| Scène de captures | `assets/scenes/creatures.ron` |
| Bancs de mesure | `crates/core/benches/rig.rs`, `crates/client/benches/creatures.rs` |

Pour peindre une peau, voir le [guide des textures](../guide-textures.md).

<details><summary>Côté Rust</summary>

- **Matrice `Affine3A`** : douze nombres qui résument « tourne puis déplace ». Multiplier la matrice du parent par celle de l'enfant enchaîne les deux mouvements : c'est ainsi que la tête suit le corps.
- **Tampon réutilisé** : `pose` écrit dans un `&mut Vec` fourni par l'appelant. Vidé avec `clear()`, il garde sa mémoire : plus aucune allocation après les premières images. Les calculs intermédiaires tiennent dans un tableau de taille fixe sur la pile.
- **Fonction pure** : mêmes entrées, même résultat, sans rien lire ni modifier ailleurs. On peut donc tester une animation sans fenêtre ni carte graphique.
- **Noms résolus au chargement** : les rôles sont des textes dans le pack, mais deviennent des numéros d'os une fois pour toutes. Comparer des textes à chaque image serait bien plus lent.

</details>
