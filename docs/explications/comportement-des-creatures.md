# Comportement des créatures

## À quoi ça sert

Une vache flâne, regarde passer le joueur et détale quand on la frappe. Un zombie voit, entend, poursuit, cherche, frappe. Cette page explique comment une créature **décide**. Son corps est décrit dans [Créatures](creatures.md), son chemin dans [Trouver son chemin](pathfinding.md).

## Comment ça marche

### Des envies qui se comparent

Un esprit est un fichier `minds/<nom>.ron` : une liste de **comportements**, chacun avec un nom, une **brique** (ce qu'il fait) et un **poids**. À chaque pensée :

1. la créature regarde et écoute autour d'elle ;
2. elle garde les comportements qui ont un sens maintenant (fuir n'en a pas sans menace) ;
3. le plus lourd gagne.

C'est une **IA par utilité**. L'autre méthode courante, l'arbre de comportement, range les choix dans des branches. Une liste à plat convient mieux aux packs : on y ajoute ou on y retire une ligne sans connaître le reste.

```mermaid
graph LR
    S[Perception<br>vue, ouïe, mémoire] --> C[Choix<br>le plus lourd]
    C --> J[Jambes<br>flâner, fuir, chasser]
    C --> B[Bras<br>frapper, tirer]
    J --> T[mob_go<br>chemin]
    B --> H[hurt ou launch<br>coup, projectile]
```

Il y a deux choix séparés, un pour les **jambes** et un pour les **bras** : un zombie frappe donc sans cesser d'avancer.

### Ne pas hésiter

Deux envies de poids voisins feraient changer d'avis sans arrêt. Le comportement en cours reçoit donc un bonus : 25 points pendant sa première seconde, 5 ensuite. Seule une envie nettement plus forte (un danger) l'interrompt. Les distances ont aussi deux seuils : on fuit à partir de 60 % de `distance`, on s'arrête à 100 %.

### Voir

Quelqu'un est vu si les quatre conditions sont réunies :

- il est dans le **cône** de vision (à moins de un bloc, le cône ne compte pas) ;
- il est assez **près**, selon la lumière qu'il reçoit et s'il est accroupi ;
- **rien ne le cache** : une ligne part des yeux vers sa tête, puis vers son milieu. Les murs, les feuilles et le verre teinté arrêtent la vue ; le verre clair, non (`see_through` du bloc) ;
- il n'est pas spectateur.

Tenir une torche éclaire celui qui la porte, donc le trahit la nuit.

Le serveur ne calcule pas la lumière du monde. `light::glimpse` cherche seulement les lampes et le ciel ouvert à 10 pas autour de la personne regardée, et garde la réponse deux secondes environ.

### Entendre

Pas, course, atterrissage, bloc cassé ou posé, porte, coup : chaque bruit porte à une distance écrite dans `perception.ron`, même à travers les murs. Entendre donne un **endroit**, pas une cible : la créature va voir. Accroupi, on ne s'entend presque pas. En créatif, on ne fait aucun bruit.

### Se souvenir

Ce qui n'est plus vu reste connu `memory` secondes, à la dernière place. Un chasseur y va, regarde autour, puis oublie. Rien de cela n'est sauvegardé : au rechargement, tout le monde repart calme.

### Les relations

`enemies`, `prey` et `fears` désignent `Player`, `Species("strata:cow")` ou `Group("strata:undead")`. Les briques parlent ensuite de `Enemies`, `Prey`, `Fears`, `Kin` (les siens) ou `Offender` (qui l'a frappée il y a moins de `grudge` secondes). Une créature **neutre jusqu'au premier coup** chasse seulement `Offender`. Avec `rally`, les siens autour d'elle prennent le coup pour eux.

### Coup et projectile

Un coup se montre d'abord (`windup`) : le joueur a le temps de reculer. Il ne touche que si la cible est encore à portée et visible. Un projectile est une entité avec un champ `projectile` : il vole, ralentit, tombe, touche le premier corps ou se plante dans un bloc. Le tireur vise un peu devant celui qui marche.

### Ce que ça coûte

- Près du joueur, on pense tous les 2 ticks, chacun son tour ; plus loin, tous les 10 ; au-delà, on dort.
- 48 lignes de vue par tick au plus, toutes créatures réunies. Celle qui n'a pas eu la sienne passe en premier la fois suivante.
- Le hasard vient de la graine du monde, du tick et de la créature : le même monde vit deux fois la même chose.

## Ajouter ou changer

**Une espèce** : un fichier `entities/<nom>.ron` avec `mob` et `mind: "pack:nom"`, et un fichier `minds/<nom>.ron`. Aucun code.

**Changer l'esprit d'une autre espèce** depuis un pack, sans recopier son fichier :

```ron
// mind_changes/calm.ron
MindChange(
    minds: ["strata:zombie"],
    remove: ["hunt"],
    set: { "stroll": (does: Wander(range: 4, home: 8), weight: 20) },
)
```

**Une brique** : une variante de `Brick` et ses limites (`core/src/mind/brick.rs`), puis dans `server/src/game/minds/mod.rs` quand elle a un sens (`makes_sense`) et ce qu'elle fait (`perform`). Le compilateur montre les endroits oubliés.

| Brique | Ce qu'elle fait |
|---|---|
| `Rest` | se tient là, regarde autour ou regarde `watches` |
| `Wander` | va flâner à `range` blocs au plus, autour de chez elle (`home`) |
| `Follow` | rejoint quelqu'un trop loin |
| `Flee` | s'éloigne de quelqu'un |
| `Escape` | quitte ce qui la brûle ou la noie |
| `Hunt` | poursuit, puis cherche `search` secondes |
| `KeepAway` | reste entre `least` et `most` blocs |
| `Strike` | frappe à portée |
| `Shoot` | tire un projectile |

Une erreur dans un comportement est signalée avec le nom du fichier et du comportement ; les autres restent.

## Où regarder dans le code

- `crates/core/src/mind/` : briques, choix, sens, lecture des packs (testé sans monde).
- `crates/server/src/game/minds/` : perception, puis une page par famille de briques.
- `crates/server/src/game/projectiles.rs` : ce qui vole.
- Tests : `mind_tests.rs`, `mind_fight_tests.rs`, `projectile_tests.rs`.
