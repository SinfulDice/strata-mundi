# Comportement des créatures

## À quoi ça sert

Une vache broute avec son troupeau, dort la nuit, et tout le troupeau détale quand on en frappe une. Un zombie voit, entend, poursuit, cherche, frappe. Cette page explique comment une créature **décide**. Son corps est décrit dans [Créatures](creatures.md), son chemin dans [Trouver son chemin](pathfinding.md).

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

Une espèce discrète (`noticed` dans `entities/`) se voit et s'entend de moins loin : 40 % de la distance pour le chat sauvage.

Les menaces et les proies sont regardées avant les autres : une foule ne fait pas oublier un ennemi.

Tenir une torche éclaire celui qui la porte, donc le trahit la nuit.

Le serveur ne calcule pas la lumière du monde. `light::glimpse` cherche seulement les lampes et le ciel ouvert à 10 pas autour de la personne regardée, et garde la réponse deux secondes environ.

### Entendre

Pas, course, atterrissage, bloc cassé ou posé, porte, coup : chaque bruit porte à une distance écrite dans `perception.ron`, même à travers les murs. Entendre donne un **endroit**, pas une cible : la créature va voir. Accroupi, on ne s'entend presque pas. En créatif, on ne fait aucun bruit. Les créatures s'entendent aussi entre elles : leurs pas et les portes qu'elles ouvrent font du bruit. Un objet jeté qui tombe ou une flèche plantée font du bruit là où ils arrivent : de quoi envoyer ailleurs qui chasse à l'oreille.

### Se souvenir

Ce qui n'est plus vu reste connu `memory` secondes, à la dernière place. Un chasseur y va, regarde autour, puis oublie. Rien de cela n'est sauvegardé : au rechargement, tout le monde repart calme.

### Les relations

`enemies`, `prey` et `fears` désignent `Player`, `Species("strata:cow")` ou `Group("strata:undead")`. Les briques parlent ensuite de `Enemies`, `Prey`, `Fears`, `Kin` (les siens) ou `Offender` (qui l'a frappée il y a moins de `grudge` secondes). Une créature **neutre jusqu'au premier coup** chasse seulement `Offender`. Avec `rally`, les siens autour d'elle prennent le coup pour eux. Un coup venu des siens est pardonné, sauf avec `feuds: true`.

### Vivre en troupeau, chasser en meute

Personne ne mène un troupeau. Une vache regarde le milieu de ses 7 voisines les plus proches : à plus de `far` blocs elle les rejoint, à moins de `near` elle s'arrête (`Gather`). Trop serrée contre une autre, elle fait un pas de côté (`Spread`). Les deux distances sont éloignées l'une de l'autre, donc elle n'hésite pas entre les deux. Si une clôture l'empêche de rejoindre les autres, elle y renonce une minute et vit sa vie.

Quand on en frappe une, `rally` prévient les autres : toutes fuient, puis `Gather` les rassemble. Une **peur** (`fears`) se transmet de même : celle qui voit la menace alerte les siens pendant trois secondes.

Une meute utilise `Surround` : chacun prend un côté différent de la proie et ne se rapproche qu'une fois près de sa place. Dans un couloir, où cette place est dans le mur, il va droit sur la proie.

### Dormir, s'abriter, brouter

- **Dormir** (`Sleep`) : allongée, la créature perçoit moins et pense moins souvent. Elle se réveille si quelqu'un qu'elle surveille approche, si on la frappe, s'il fait clair ou quand la nuit finit.
- **S'abriter** (`Shelter`) : elle cherche autour d'elle un endroit avec un bloc opaque au-dessus, quelques cases à chaque pensée, tout en continuant ce qu'elle faisait. Elle n'y va qu'une fois l'endroit trouvé. S'il n'y en a pas, elle recommence 20 à 40 secondes plus tard.
- **Brouter** (`Eat`) : elle mange une plante ou le sol, qui devient un autre bloc. L'option de monde « Les créatures changent les blocs » coupe l'effet sur le monde.
- **Chercher à manger** (`Forage`) et **rejoindre un partenaire** (`Court`) : voir [Élevage](elevage.md).

### Coup et projectile

Un coup se montre d'abord (`windup`) : le joueur a le temps de reculer. Il ne touche que si la cible est encore à portée et visible. Un projectile est une entité avec un champ `projectile` : il vole, ralentit, tombe, touche le premier corps ou se plante dans un bloc. Le tireur vise un peu devant celui qui marche.

### Ce que ça coûte

- Près du joueur, on pense tous les 2 ticks, chacun son tour ; plus loin, tous les 10 ; au-delà, on dort.
- 48 lignes de vue par tick au plus, toutes créatures réunies. Celle qui n'a pas eu la sienne passe en premier la fois suivante.
- Les siens sont recomptés une fois par seconde, sans ligne de vue ; l'abri se cherche sur 64 cases par tick au plus, la sortie de la lave 8 fois par tick au plus. Celle qui n'a pas eu son tour passe en premier la fois suivante ; une créature endormie pense tous les 10 ticks.
- Le hasard vient de la graine du monde, du tick et de la créature : le même monde vit deux fois la même chose.

## Voir ce qu'elles pensent : F3 + I

Maintenir **F3** et appuyer sur **I** (en créatif, ou si les commandes sont permises). Au-dessus de chaque créature : le nom de son comportement dans le pack, sa vie et la distance de sa cible. Des lignes montrent le reste :

| Couleur | Sens |
|---|---|
| vert | son chemin (rouge s'il n'arrive pas au but) |
| rose | de ses yeux à sa cible |
| jaune | son champ de vue, pour celle qu'on regarde |
| bleu | jusqu'où elle entend un pas, pour celle qu'on regarde |

![Vue de débogage](../../screenshots/creature-debug-ds.png)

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

**Un archer** : `Shoot` (qui il vise, `projectile`, `spread` l'écart, `lead` la part du déplacement de la cible qu'il prévoit) avec `KeepAway`, dont le poids doit dépasser nettement celui du tir. Exemple : `minds/skeleton.ron`. Le signe `Draw` montre l'arc bandé, `Attack` le tir.

**Une brique** : une variante de `Brick` et ses limites (`core/src/mind/brick.rs`), puis dans `server/src/game/minds/mod.rs` quand elle a un sens (`makes_sense`) et ce qu'elle fait (`perform`). Le compilateur montre les endroits oubliés.

| Brique | Ce qu'elle fait |
|---|---|
| `Rest` | se tient là, regarde autour ou regarde `watches` |
| `Wander` | va flâner à `range` blocs au plus, autour de chez elle (`home`) |
| `Follow` | rejoint quelqu'un trop loin |
| `Flee` | s'éloigne de quelqu'un |
| `Escape` | quitte ce qui la brûle ou la noie |
| `Hunt` | poursuit, puis cherche `search` secondes |
| `KeepAway` | reste entre `least` et `most` blocs ; une créature volante tourne au-dessus au lieu d'attendre |
| `Swoop` | vole : crie, puis plonge tout droit (vitesse `dive` de son espèce) |
| `Roost` | vole : dort pendue à un plafond, `senses` réduits, tant que personne n'est à `within` blocs |
| `Gather` | rejoint les siens quand elle en est loin |
| `Spread` | s'écarte d'un des siens trop proche |
| `Surround` | encercle sa cible avec les siens, puis se rapproche |
| `Sleep` | dort, allongée |
| `Shelter` | va sous un toit ou un arbre |
| `Eat` | mange un bloc, qui en devient un autre |
| `Forage` | va manger un aliment tombé au sol |
| `Court` | rejoint un partenaire prêt, et un petit naît |
| `Sit` | reste assise là où son maître l'a laissée |
| `Pounce` | se ramasse, bondit sur sa cible et frappe au contact |
| `Swell` | s'enracine et gonfle près de sa cible, jusqu'à éclater (`bursts` dans son espèce) |
| `Bless` | donne un effet à ceux qui en ont besoin, comme un soin |
| `Taunt` | attire sur elle les ennemis proches |
| `Fetch` | rapporte à son maître ce qui traîne |
| `Strike` | frappe à portée |
| `Shoot` | tire un projectile |

Un comportement peut avoir des conditions (`when`) : `Day`, `Night`, `Young`, `Struck`, `Hungry`, `Tame`, `Wild`, `HealthBelow`, `HealthAbove`, `Told(ordre)` pour un familier.

### La faim du loup

Sans frein, une meute mangerait tous les moutons du monde. `sated: 1200` dans son esprit donne 20 minutes de repos après une prise, à toute la meute. Les comportements « chasser » et « mordre » demandent `Hungry` : rassasiés, les loups ne font que flâner. Les moutons, eux, fuient tout loup qu'ils voient.

Une erreur dans un comportement est signalée avec le nom du fichier et du comportement ; les autres restent.

## Où regarder dans le code

- `crates/core/src/mind/` : briques, choix, sens, lecture des packs (testé sans monde).
- `crates/server/src/game/minds/` : perception, puis une page par famille de briques.
- `crates/server/src/game/minds/searches.rs` : ce que toutes ensemble peuvent chercher en un tick.
- `crates/server/src/game/projectiles.rs` : ce qui vole.
- `crates/server/src/game/mobs/debug.rs` et `crates/client/src/creature_watch.rs` : la vue F3 + I.
- Tests : `mind_tests.rs`, `mind_fight_tests.rs`, `mind_edge_tests.rs`, `mind_group_tests.rs`, `mind_needs_tests.rs`, `mind_crowd_tests.rs`, `projectile_tests.rs`.
