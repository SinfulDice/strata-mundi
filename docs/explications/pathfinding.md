# Trouver son chemin

## À quoi ça sert

Une créature sait où elle veut aller : vers le joueur, loin du feu, à un pré. Il lui faut un **chemin** : contourner le mur, prendre l'escalier, éviter la lave. Cette page explique comment il est trouvé, puis suivi. Ce que la créature **veut** est expliqué dans [Comportement des créatures](comportement-des-creatures.md) ; son corps est décrit dans [Créatures](creatures.md).

## Comment ça marche

### A*, l'algorithme

Le monde est vu comme un ensemble de **places** où la créature peut se tenir, reliées par des **pas** qui ont un coût. A* (« A étoile ») garde une liste de places à examiner et prend toujours celle dont le total est le plus petit :

> coût déjà payé pour y venir + estimation de ce qui reste (à vol d'oiseau)

Sans l'estimation, la recherche s'étendrait en rond, comme une tache d'huile. Avec elle, elle file vers le but et ne s'élargit que devant un obstacle.

```text
. . . . . . .      D départ, B but, # mur
. . * * * . .      * chemin trouvé
. * # # # * .
. D # . . B .
. . # . . . .
```

### Ce qu'est un pas

- **Marcher** : les huit directions. En diagonale, les deux côtés doivent être libres : on ne coupe pas les coins.
- **Monter** : un demi-bloc en marchant, un bloc en sautant. Une barrière mesure 1,5 bloc, donc elle arrête.
- **Descendre** : jusqu'à la chute que l'espèce accepte.
- **Nager, grimper, ouvrir une porte** : selon l'espèce.
- **Grimper aux murs** (`climbs: Walls`) : monter, longer, passer par-dessus un rebord et redescendre, tant qu'un mur touche le bas du corps. Jamais la tête en bas : un toit qui dépasse arrête. Le corps **tient** au mur quand il s'arrête (`mobs/cling.rs`) ; une poussée l'en détache.
- **Voler ou nager sous l'eau** : les mêmes règles en trois dimensions.

Le corps compte en entier. Une créature large ne passe pas dans un couloir d'un bloc, une petite de la même espèce y passe.

### Les goûts de chaque espèce

Dans `entities/<nom>.ron`, `path` donne des coûts en blocs. Avec `water: 5`, une vache préfère jusqu'à cinq blocs de détour à un bloc d'eau.

| Champ | Sens |
|---|---|
| `water`, `deep_water` | coût de l'eau ; accepte ou non l'eau où elle n'a plus pied |
| `danger` | coût en plus à côté de ce qui blesse (la lave elle-même est interdite) |
| `jump` | coût en plus d'un saut |
| `fall` | plus haute chute acceptée |
| `doors` | coût d'une porte à ouvrir ; absent : ne sait pas ouvrir |
| `climbs` | `Nothing`, `Ladders` (échelles) ou `Walls` (tous les murs) |

### Quand il n'y a pas de chemin

C'est le cas le plus cher : il faudrait tout visiter pour en être sûr. La recherche s'arrête donc après un nombre de places ou une distance. Elle rend alors le chemin vers la place **la plus proche du but**, en le signalant comme partiel. Le zombie vient ainsi se coller au mur au lieu de rester figé.

### Pas dans le tick

Une longue recherche prend plusieurs millisecondes, et le serveur en a 50 pour tout faire. Elle part donc sur les threads qui génèrent le monde.

```mermaid
sequenceDiagram
    participant IA as Comportement
    participant T as Tick du serveur
    participant W as Thread de travail
    IA->>T: mob_go(créature, but)
    T->>W: instantané du monde + demande
    Note over T: le jeu continue
    W-->>T: chemin
    loop chaque tick
        T->>T: suit le chemin, écrit MoveIntent
    end
    IA->>T: mob_travel : en route, arrivée, partiel, bloquée
```

- **Instantané** : la recherche lit des colonnes partagées, que personne ne modifie sous ses yeux.
- **Budget** : huit recherches à la fois, les créatures proches du joueur d'abord.
- **Partage** : une créature qui va au même endroit rejoint un chemin déjà trouvé.

### Suivre le chemin

Le chemin est d'abord **redressé** : si l'on peut aller droit d'un point à un autre, les points du milieu disparaissent. Puis, à chaque tick, la créature vise un point un peu en avant sur sa ligne. Elle saute au bon endroit, ralentit avant une chute et pour s'arrêter.

Un bloc posé ou une porte fermée près du chemin le fait vérifier, et recalculer s'il ne passe plus. Si elle n'avance plus pendant deux secondes, elle cherche de nouveau ; après trois échecs, elle se dit **bloquée** et attend de plus en plus longtemps avant de réessayer.

### Loin du joueur

| Niveau | Distance | Ce qui change |
|---|---|---|
| Complet | jusqu'au réglage | pense 10 fois par seconde |
| Simplifié | jusqu'au double | pense 2 fois par seconde, recherches plus courtes |
| Endormi | au-delà | s'arrête, garde son but |

Le mouvement, lui, reste calculé à chaque tick : rien ne se voit quand on s'approche. À toute distance, une créature immobile ne coûte presque rien tant que rien ne la touche. Le réglage s'appelle **Activité des créatures**.

### Essayer

`/summon zombie ~10 ~ ~`, un mur entre vous, puis `/goto me`. `/goto away` les éloigne, `/goto stop` les arrête.

**Les portes.** Fermée, une porte est un mur, sauf pour qui sait l'ouvrir (`doors`) ou l'enfoncer (`batters`) : elle devient alors un passage qui coûte plus cher. Un zombie qui poursuit quelqu'un s'arrête devant, frappe jusqu'à ce qu'elle cède (`mobs/batter.rs`), puis reprend sa route. L'option de monde `monsters_break_doors` dit où c'est permis.

## Où c'est dans le code

| Quoi | Où |
|---|---|
| Recherche | `crates/core/src/path/search.rs` (`find`) |
| Pas au sol, en nageant, en volant | `crates/core/src/path/{ground,open,probe}.rs` |
| Blocs vus par une créature, instantané | `crates/core/src/path/{block,region}.rs` |
| Redressement, suivi | `crates/core/src/path/{route,follow}.rs` |
| Goûts d'une espèce | `crates/core/src/content/mob_path.rs` (`PathDef`) |
| Demandes et états | `crates/server/src/ecs/trip.rs` (`Aim`, `Travel`) |
| Voyage d'une créature | `crates/server/src/game/mobs/travel.rs` |
| File, budget, cache | `crates/server/src/game/mobs/paths.rs` |
| Niveaux de détail | `crates/server/src/game/mobs/detail.rs` |
| Bancs | `crates/core/benches/path.rs`, `crates/server/benches/mobs.rs` |

<details><summary>Côté Rust</summary>

- **`BinaryHeap` et `Reverse`** : le tas de Rust rend le plus grand élément. `Reverse` inverse l'ordre pour obtenir le plus petit coût.
- **`Arc<Column>` et `Arc::make_mut`** : plusieurs threads lisent la même colonne sans copie. `make_mut` n'en fait une que si quelqu'un d'autre la tient encore au moment d'écrire.
- **`Drop` pour annuler** : le `Ticket` d'une recherche lève un drapeau quand il est détruit. Retirer la créature suffit à arrêter sa recherche, sans y penser.
- **Trait `Grid`** : la recherche ignore si elle lit le vrai monde, un instantané ou un dessin de test.

</details>
