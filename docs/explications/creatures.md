# Créatures : vie et mouvement

## À quoi ça sert

Une vache, un zombie, un poisson ou une chauve-souris sont des **entités** (voir [ECS](ecs.md)) qui bougent, nagent, tombent, prennent des coups, meurent et reviennent au rechargement du monde. Cette page explique le corps. Le chemin qu'elle prend est expliqué dans [Trouver son chemin](pathfinding.md) ; ce qu'elle **décide**, dans [Comportement des créatures](comportement-des-creatures.md).

## Comment ça marche

### Une espèce est un fichier

Dans `entities/<nom>.ron`, le champ `mob` fait d'un type d'entité une créature : vie, vitesses de marche, de course, de nage et de vol, hauteur de saut, souffle, expérience laissée… Le champ `movement` dit si elle est terrestre (`Land`), nageuse (`Water`) ou volante (`Air`). Un pack peut tout changer ; une valeur impossible est signalée et l'espèce n'est alors pas une créature.

### La même physique que le joueur

Il n'y a **qu'une physique**, dans `core`. Elle reçoit un corps (`Body`, avec sa taille), des touches (`MoveInput`), et des vitesses (`Gait`). Le joueur a les siennes, chaque espèce aussi. Le serveur traduit donc ce que veut une créature en « touches » de joueur, et tout le reste suit : murs, escaliers, barrières, échelles, courant des rivières, chutes.

```mermaid
graph LR
    I[MoveIntent<br>ce qu'elle veut] --> D[drive<br>touches et vitesses]
    D --> P[step_with<br>physique partagée]
    P --> F[foule<br>on se pousse]
    F --> V[vie<br>chute, souffle, feu]
    V --> M[messages au client]
```

`MoveIntent` est la seule porte d'entrée : une direction, courir ou non, monter ou descendre, sauter, regarder, se reposer. L'intelligence écrit dedans, la physique fait ce qu'elle peut.

- Une créature **terrestre** flotte, le corps dans l'eau, la tête et le haut du dos dehors, sauf si son espèce ne flotte pas (le zombie marche au fond).
- Le **soleil** met le feu aux espèces marquées `burns`, à découvert, au sec et tête nue (`mobs/sun.rs`). `helmets`, dans `creature_spawns/`, dit combien naissent avec quelque chose sur la tête.
- Une **nageuse** ne coule ni ne monte toute seule, et ne sort pas de l'eau. Au sec, elle retombe et finit par manquer d'air.
- Une **volante** décolle si on lui demande de monter, se pose en descendant jusqu'au sol, et sort aussitôt de l'eau.

Un bloc qui arrive sur elle (sable, porte) la pousse vers la place libre la plus proche, jamais à travers un mur. Une jeune qui grandit fait pareil, et attend s'il n'y a pas de place. Si une colonne voisine n'est pas chargée, elle attend sans bouger : elle ne peut pas tomber dans un monde qui n'est pas encore là.

### Au repos

Une créature posée et immobile, à qui l'on ne demande rien, ne passe plus par la physique. Un coup, une poussée, une envie de bouger ou un bloc changé tout près la réveille au même tick.

### La foule

Deux corps qui se chevauchent se repoussent doucement, joueur compris. Comparer chacun à tous les autres coûterait trop cher (300 créatures feraient 45 000 comparaisons). On les **trie** donc le long d'un axe : chacun ne regarde que ses voisins dans la liste, et leur nombre est limité.

### Vie et mort

Chute, lave, feu, bloc sur la tête et noyade suivent les règles du joueur (`survival.ron`). Les coups aussi : portée, recharge, recul, courte invulnérabilité. À 0 point de vie, le client reçoit `Die` et joue la chute du corps ; le serveur, lui, a déjà oublié la créature. Si le joueur l'a frappée dans les 5 dernières secondes, elle laisse de l'expérience et compte dans les statistiques.

### Ce qui est envoyé

Le serveur garde ce que le client sait de chaque créature (`Shown`) et n'envoie que ce qui change : place, regard, posture ou taille. Au-delà de la distance de vue (160 blocs au plus), le client reçoit `EntityRemoved` ; au retour, `EntitySpawned` redonne tout. Une marge de 8 blocs évite les allers-retours à la limite.

### La sauvegarde

Une créature appartient à la **colonne** où elle se trouve. Quand la colonne se décharge, elle est rangée dans le `MobStore` ; quand la colonne revient, elle se réveille. Les fichiers `mobs/<espace>/<dimension>/r.<x>.<z>.ron` couvrent 32 × 32 colonnes chacun. Une espèce dont le pack a été retiré reste dans le fichier et revient avec son pack.

## Où c'est dans le code

| Quoi | Où |
|---|---|
| Espèce : lecture et contrôles | `crates/core/src/content/mob.rs` (`MobDef`) |
| Tailles et vitesses des corps | `crates/core/src/physics/gait.rs` (`Stature`, `Gait`) |
| Physique, nage et courant, sortie d'un bloc | `crates/core/src/physics/{body,swim,unstick}.rs` |
| Composants | `crates/server/src/ecs/mob.rs` (`Mob`, `MoveIntent`, `Shown`) |
| Un tick des créatures | `crates/server/src/game/mobs/mod.rs` |
| Mouvement, foule, vie, messages, réveil | `crates/server/src/game/mobs/{motion,crowd,life,reports,keeping}.rs` |
| Fichiers de sauvegarde | `crates/server/src/save/mobs.rs` (`MobStore`) |
| Commande `/summon` | `crates/server/src/commands/summon.rs` |
| Banc de mesure | `crates/server/benches/mobs.rs` |

<details><summary>Côté Rust</summary>

- **Une constante associée** : `Gait::PLAYER` regroupe les vitesses du joueur dans le type lui-même. `step` l'utilise, `step_with` accepte n'importe quelle autre.
- **`..Default::default()`** : `MoveIntent { heading, ..MoveIntent::default() }` ne remplit que ce qui compte et prend le reste par défaut.
- **`split_at_mut`** : pour pousser deux membres d'une même liste, il faut deux emprunts mutables. Rust les accepte si la liste est coupée en deux morceaux qui ne se recouvrent pas.
- **`#[serde(skip)]`** : la taille du corps n'est jamais écrite. Une créature la retrouve dans son espèce, et un fichier modifié à la main ne peut pas changer celle du joueur.

</details>
