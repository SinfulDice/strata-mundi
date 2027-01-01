# Apparition des créatures

## À quoi ça sert

Un monde neuf a déjà ses troupeaux. La nuit et dans les grottes, des monstres surgissent hors de vue. Cette page explique **qui** apparaît, **où**, **quand**, et ce qui fait disparaître ceux qu'on laisse derrière soi.

## Comment ça marche

### Deux façons d'apparaître

```mermaid
graph TD
    N[Terrain nouveau chargé] -->|une seule fois| P[Peuplement<br>un troupeau, parfois]
    T[Toutes les quelques secondes] --> V[Vague<br>un groupe autour du joueur]
    P --> R{L'endroit convient-il<br>à la règle ?}
    V --> R
    R -->|oui| A[Le groupe apparaît]
    R -->|non| X[Rien, on réessaiera]
```

- **Peuplement** : à son premier chargement, chaque colonne de terrain tire au sort si elle reçoit un troupeau (4 % pour les animaux). C'est fait **une fois pour toutes**, et noté dans la sauvegarde : tuer un troupeau ne le fait pas revenir au rechargement. Une colonne modifiée avant son tour (camp de départ, construction) n'est pas peuplée.
- **Vague** : toutes les 8 secondes pour les monstres, 30 pour les animaux, le serveur cherche une place pour un groupe autour du joueur, sous les toits aussi. S'il n'en trouve pas pour des monstres, il réessaie chaque seconde. Les animaux ne reviennent ainsi que s'il en reste moins de 8 (`refill`).

### Un endroit qui convient

La règle est dans le pack ; le serveur pose les questions les moins coûteuses d'abord :

1. dimension, heure, hauteur, biome ;
2. le bloc sous les pieds (`on`), ou de l'eau si `habitat: Water` ;
3. la **place** pour le corps, sans toucher un bloc ni une autre créature ;
4. ni trop près ni trop loin du joueur, et **pas sous ses yeux** ;
5. la **lumière**, en dernier : c'est la question la plus chère.

Un endroit non chargé est toujours refusé. Si le groupe ne peut pas atteindre sa taille minimale, personne ne vient : une vache seule n'aurait pas de troupeau.

### Le joueur est laissé tranquille

Aucune vague pendant le chargement et les secondes qui suivent, pendant le sommeil, après la mort ou en spectateur. Les abords du point d'apparition, du réveil au camp et du lit du joueur restent toujours libres.

### Combien

Chaque **catégorie** a sa limite : 50 animaux, 24 monstres, 8 poissons, 4 prédateurs (loups et chats), 4 insectes (lucioles, la nuit). Le réglage **Créatures au plus** borne le total. S'il est plus petit que la somme des limites, toutes sont réduites en proportion. Chaque catégorie garde sa part, même si une autre dépasse la sienne : trop d'animaux n'empêchent pas les monstres de venir. Il vaut 40 sur le préréglage DS.

### Loin de tout, ou chez soi

Les monstres sont nombreux loin des lumières et des constructions, rares autour. Le serveur calcule le **calme** d'un endroit, de 0 (nature) à 1 (refuge) :

```mermaid
graph LR
    B[Terre modifiée] --> C[Torches, murs,<br>meubles, coffres…]
    C -->|poids de refuge.ron,<br>moindre avec la distance| K[Calme 0 à 1]
    K --> L[Moins de monstres<br>autour du joueur]
    K --> G[Les groupes refusent<br>souvent l'endroit]
```

- Seules les terres **modifiées** sont lues, et seuls les blocs qui ont un poids comptent : un seau d'eau ou un trou ne font pas un refuge, une torche seule un tout petit peu.
- **Les murs sont plafonnés** : sans lumière ni meuble, un bâtiment reste presque aussi dangereux que la nature. On peut donc construire une salle noire, loin de chez soi, pour attirer des monstres (2,6 par minute de jour pour 20 × 20 blocs, 1,3 la nuit). `built: 0.35` y aide : un groupe sur trois cherche d'abord dans les salles que quelqu'un a bâties, **sol et plafond** compris. Un muret, un pont ou un toit n'attirent personne, et rien n'attire quand `wild_danger` vaut 0.
- La catégorie dit quoi en faire : `wild: Some((near: 0.05, even: 0.5))`, soit 5 % de la limite dans un refuge, 100 % loin de tout. `even` sert quand le monde coupe ce danger : 50 % partout.
- Pour que ce soit rapide, les poids sont additionnés une fois par cube de 16 blocs, placés au milieu de ses blocs, et relus seulement quand un bloc change.

Cette règle ne remplace pas la lumière : un monstre peut toujours venir de loin en marchant. Un vrai refuge a des murs et une porte.

### La surface et les grottes

La nuit, les grottes sous les pieds du joueur pourraient garder tous les monstres, et laisser la surface vide. `apart: Some(0.35)` l'empêche : 35 % de la limite au plus de l'autre côté d'un toit. Si le joueur reste plus de 30 secondes dans une grotte, les rôles s'inversent ; traverser un tunnel ne change rien. Personne ne part pour laisser un vide : un monstre tiré au hasard, hors de vue et à plus de 24 blocs, cède sa place quand un groupe en a trouvé une du côté du joueur. `apart` demande donc `vanishes`.

De jour, la surface n'a pas de place pour eux. Après cinq recherches vaines, les grottes et les salles noires peuvent donc recevoir tout le monde. Et quand la limite est atteinte, certains, de l'autre côté du toit, continuent de céder leur place, pour qu'une ferme à monstres ne s'arrête pas.

### Disparaître

Une catégorie sans `vanishes` ne disparaît jamais : c'est le cas des animaux et des loups. Les poissons s'en vont au-delà de 80 blocs. Un monstre s'en va :

- aussitôt, au-delà de 112 blocs ;
- au bout de 40 secondes en moyenne, au-delà de 48 blocs et hors de vue ;
- pour céder sa place à un groupe, de l'autre côté d'un toit (voir plus haut), hors de vue et à plus de 24 blocs ;
- au bout de 30 secondes en moyenne s'il ne pourrait plus apparaître là où il est (le jour s'est levé, ou une espèce de grotte en est sortie), hors de vue et à plus de 24 blocs.

Une créature **nommée, apprivoisée ou marquée persistante** reste toujours, et ne compte pas dans les limites.

### Même graine, mêmes créatures

Le hasard est tiré de la graine du monde, de l'instant et de la colonne, jamais de l'horloge de l'ordinateur. Rejouer **exactement** la même partie donne les mêmes créatures, ce qui rend les tests possibles. Deux joueurs sur la même graine ne verront pourtant pas les mêmes : les vagues dépendent de l'heure et de la place du joueur, et un troupeau peut être décalé ou absent selon l'ordre d'arrivée des terres et la place déjà prise.

## Ajouter une règle

Un fichier dans `creature_spawns/` :

```ron
CreatureSpawn(
    creature: "strata:cow",
    category: "strata:animals",
    weight: 10,                    // face aux autres règles de la catégorie
    biomes: ["strata:plains"],     // absent : partout
    on: ["strata:grass_block"],    // absent : tout bloc plein et opaque
    light: (9, 15),
    hours: Day,                    // Any, Day ou Night
    group: (3, 5),
    spread: 6,                     // blocs autour du premier
    distance: (24, 80),            // blocs jusqu'au joueur
)
```

Autres champs : `dimensions`, `heights`, `habitat`, `caves` (grottes naturelles seulement). Les catégories sont dans `spawn_categories/`. Un nom inconnu ou une valeur impossible donne une erreur au chargement, avec le nom du fichier. Un pack peut remplacer ou retirer chaque règle (voir [Packs](packs.md)).

## Options et réglages

| Où | Nom | Effet |
|---|---|---|
| Création du monde, `/gamerule creature_spawning` | Apparition des créatures | Coupée : plus rien n'apparaît seul |
| Création du monde, `/gamerule monsters` | Monstres | Coupée : aucun monstre n'apparaît ni n'attaque en premier |
| Création du monde (bouton Monstres), `/gamerule wild_danger` | Danger loin de tout | De 0 (partout pareil) à 200 % (moitié plus de monstres loin des maisons, et des vagues une fois et demie plus rapides) |
| Options, graphismes | Créatures au plus | De 0 à 200. Le danger n'y change rien : ses monstres en plus ne prennent que la place libre |

Couper une option n'enlève pas les créatures déjà là.

## Où c'est dans le code

- `crates/core/src/spawning/` : format des règles et des catégories, vérifications au chargement.
- `crates/server/src/game/spawning/` : `mod.rs` (limites), `wave.rs` (vagues), `place.rs` (un endroit convient-il ?), `homes.rs` (refuges), `roof.rs` (surface et grottes), `settle.rs` (peuplement), `vanish.rs` (disparition).
- `crates/server/src/save/mobs.rs` : les colonnes déjà peuplées.
- `crates/server/examples/farms.rs` : rendement d'une salle noire parmi de vraies grottes.
- `crates/server/examples/nights.rs` : nuits simulées (nature, camp, maison, grotte ; armure ; épée ou arc), pour régler les monstres.
- `crates/server/examples/duels.rs` : ce que chaque pièce apporte à un familier qui attaque.
- `crates/server/benches/spawns.rs` : coût par tick, et nombre de créatures sur trois mondes.

<details><summary>Côté Rust</summary>

- **`Result<Vec<DVec3>, No>`** : chercher une place rend soit la liste des places, soit la raison du refus. `No::Never` et `No::NotNow` disent au peuplement s'il faut oublier la colonne ou la revoir plus tard.
- **Budget** : une petite structure prêtée en `&mut` à chaque recherche compte les endroits et les lumières regardés. Quand elle est vide, tout s'arrête jusqu'au tick suivant : le coût d'un tick est borné.
- **`VecDeque`** : une file où l'on ajoute à un bout et retire à l'autre, pour les colonnes en attente.

</details>
