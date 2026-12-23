# Menuiserie et meubles

## À quoi ça sert

Portes, barrières, panneaux, chaises, étagères : des blocs **qui font quelque chose** ou qui montrent leur contenu. Ils s'appuient sur les [familles de blocs](familles-de-blocs.md) pour exister dans chaque bois.

## Comment ça marche

```mermaid
sequenceDiagram
    participant C as Client
    participant S as Serveur
    C->>S: UseBlock(case, point visé)
    alt porte, trappe, portillon
        S->>C: BlockChanged (chaque moitié)
    else panneau
        S->>C: SignOpened(texte)
        C->>S: WriteSign(texte)
        S->>C: BlockShows(texte nettoyé)
    else étagère, pot
        S->>C: BlockShows(objets)
    else chaise
        S->>C: Seated(case)
    end
```

### L'état est dans le bloc

« Porte en chêne, côté nord, charnière à droite, ouverte, moitié haute » est **un numéro de bloc**. La collision, la visée et le dessin suivent donc tout seuls quand le serveur change ce numéro.

### Une porte, un objet

Les deux moitiés vivent et partent ensemble. Celle qu'on casse rend la porte ; l'autre est retirée sans butin. La règle est la même pour le marteau, le feu ou un sol qui disparaît.

### Ce qui ne tient pas dans un numéro

Le texte d'un panneau et les objets d'une étagère sont dans les données de la case, comme le contenu d'un coffre. Le client en reçoit une version « à montrer » (`BlockDisplay`), qu'il dessine sans jamais la modifier.

### Un texte sans danger

Un joueur peut écrire n'importe quoi, par exemple `<c:red>` ou `{ $x }`. Le serveur coupe à 4 lignes de 18 caractères et retire les caractères invisibles ; le client dessine chaque caractère comme une image. Rien n'est jamais interprété.

### Un texte écrit une fois

Le client ne refait l'encre et ne l'envoie à la carte que si les panneaux en vue changent. Les points sont placés autour du premier panneau ; quand la caméra bouge, seul ce point d'origine change. Pour 100 panneaux : 400 µs et 5,5 Mo par image avant, 11 µs et rien à envoyer maintenant (banc `signs`).

### S'asseoir

Assis, le serveur tient le corps du joueur et ignore la marche. Il garde la place d'avant et la vérifie à chaque tick : si elle n'est plus libre, n'a plus de sol, ou si l'on a changé de chaise trop loin, il en cherche une à côté (`seat_exit.rs`), jamais à travers un mur. La sauvegarde écrit toujours un joueur debout.

## Régler

- **Graphismes → Panneaux lisibles** : distance du texte (8 blocs sur la DS, 0 pour couper).
- **Graphismes → Panneaux affichés** : combien de panneaux au plus, les plus proches d'abord (16 sur la DS).
- **Graphismes → Objets au sol visibles** : vaut aussi pour les étagères et les pots.

## Où regarder

- `crates/core/src/content/form/` : états des portes, panneaux… ; `crates/core/src/shape/models.rs` : leurs boîtes.
- `crates/server/src/game/{joinery,signs,seats,shelves}.rs` : les règles.
- `crates/client/src/sign_ink.rs` et `world/displays.rs` : le dessin.
- `cargo run --release --bin strata -- --screenshot vue.png --scene furniture --pos 2.6,5.4,8 --look 0,-12`

<details><summary>Côté Rust</summary>

- `Option<BlockDisplay>` dit « ce que montre la case, ou plus rien » : le compilateur oblige à traiter les deux.
- Le texte est partagé par `Arc` : le même panneau sert à chaque image sans être recopié.

</details>
