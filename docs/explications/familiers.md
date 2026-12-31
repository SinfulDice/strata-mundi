# Les familiers

Un familier est une créature apprivoisée dont l'espèce a un **rôle** (`companion` dans `livestock/`). Il y en a sept. Un cheval a un maître, mais pas de rôle : il n'obéit pas aux ordres et ne compte pas dans la limite.

## Les ordres

```mermaid
graph LR
    R[Roue ou clic droit] -->|intention| S[Serveur vérifie :<br>maître, portée, limite]
    S --> O[Ordre écrit<br>sur l'animal]
    O --> E[Son esprit choisit<br>quoi faire]
```

| Ordre | Ce qu'il fait |
|---|---|
| Suivre | accompagne, combat qui se bat avec le maître |
| Attaquer | va vers la créature visée, puis redevient « suivre » ; abandonne après 5 s sur place sans la toucher, ou 20 s à courir sans la toucher |
| Défendre | s'en prend aussi aux monstres à 8 blocs du maître |
| Attendre | s'assoit là où il est (le clic droit fait la même chose) ; se défend sans bouger |
| Rester en retrait | suit sans combattre et s'écarte des ennemis |

Le client n'envoie que la demande (`CompanionRequest`). Le serveur renvoie la liste des familiers (`CompanionsView`), seulement quand elle change.

## Combien, et où sont les autres

Trois vont avec le maître (`active`, ou l'option de monde). Un nouvel apprivoisé au-delà de la limite **s'assoit et attend**. Un familier absent n'est plus une créature du monde : il est rangé entier dans la sauvegarde du joueur, et revient tel qu'il était. Il est donc toujours à un seul endroit, jamais deux.

```mermaid
graph TD
    A[Avec le maître] -->|trop loin, coincé,<br>colonne déchargée| P[Perdu]
    A -->|sifflet : ranger| M[À la maison]
    A -->|plus de vie| Z[Se repose 10 min]
    P -->|tout seul, au calme| A
    M -->|sifflet : appeler| A
    Z -->|tout seul, s'il y a de la place| A
```

Le retour attend que personne ne se batte depuis 5 secondes et que le maître soit vivant, éveillé, à pied et au sol. La place est cherchée entre 2 et 4 blocs de lui : sol ferme, sans danger, assez large, en vue.

## Qui ils attaquent

Qui frappe le maître, qui le maître frappe, et la cible désignée. Jamais le maître, un animal qui a un maître, ni un animal d'élevage (nourri, né en élevage). Au-delà de 24 blocs du maître, ils abandonnent. Si le maître est mort, spectateur ou absent, ils n'ont plus d'ennemi.

## Les rôles

Un rôle est un mot pour l'affichage. Ce que l'animal sait faire vient des **briques** de son esprit :

| Rôle | Espèces | Briques |
|---|---|---|
| Attaquant | loup, chien, chat sauvage | `Strike`, `Surround`, `Pounce` (le bond du chat) |
| Soigneur | perroquet | `Bless` : donne un effet aux blessés proches |
| Protecteur | tortue géante | `Taunt` : les ennemis proches s'en prennent à lui |
| Utilitaire | furet, luciole géante | `Fetch` rapporte le butin ; `glow` dans `entities/` éclaire |

- **Deux soigneurs ne soignent pas deux fois plus**, ni en même temps ni à tour de rôle : après un chant, le même blessé attend 13 s avant le suivant, quel que soit le chanteur (`rest` de `Bless`). De même, un ennemi provoqué ne peut l'être à nouveau avant 14 s, par aucune tortue (`rest` de `Taunt`).
- **Le butin** porté reste un objet au sol qui suit la gueule de l'animal. S'il meurt, disparaît ou se fait tirer par une laisse, l'objet tombe : rien n'est perdu ni doublé. Un objet inaccessible, ou impossible à livrer (maître perché), est laissé de côté 30 secondes. La place dans les sacs compte aussi. Ce que le joueur a jeté lui-même n'est pas rapporté.
- **La lumière** d'une créature prend la place de celle tenue en main quand elle éclaire mieux. Une seule lumière est calculée par image, donc le coût ne change pas. Une luciole sauvage brille sans éclairer autour d'elle.
- **Une équipe variée** protège mieux qu'elle ne tue : mesures dans [`equilibrage.md`](../regles/equilibrage.md), avec `--example team`.
- **Une créature volante** se pose pour se reposer ou s'asseoir, sauf si son esprit dit `aloft: true`.

## L'équipement

Pas de niveaux : un familier ne progresse que par ce qu'il porte. Son espèce dit ses places (`wears`), chaque pièce dit la sienne et ses effets (`harnesses/`, comme la selle du cheval).

```mermaid
graph LR
    P[Pièces portées] --> B[Effets de base :<br>le plus fort de chaque sorte]
    P --> A[Améliorations :<br>la plus forte de chaque sorte]
    B --> G[GearBonus]
    A --> G
    G --> V[Vie, protection, vitesse,<br>coup, soin, provocation,<br>distance, lumière]
```

- **Les améliorations sont celles de l'enclume** du joueur, avec une famille d'emplacements à elles (`strata:companion`). Elles restent sur l'objet.
- **Une seule source** : `GearBonus` est recalculé (`refit`) à chaque changement de pièce, jamais sauvegardé. Seules les pièces le sont.
- **Plus de vie ne soigne pas** : mettre un collier monte le maximum, pas la vie actuelle. L'enlever retire ce qui dépasse.
- **Les pièces sont toujours à un seul endroit** : sur l'animal, dans `SavedMob` s'il est absent, ou au sol s'il meurt. L'écran lit l'animal lui-même : dès qu'il part, l'écran se ferme et les clics en retard ne font rien. Un test par cas dans `companions/gear_tests.rs`.
- **Les « ? »** : vie et protection se découvrent quand il est touché, ses actions quand il les fait, sa vitesse quand il court. Tout est connu en créatif.
- **À l'écran** : un modèle d'armure par espèce, mais une seule texture par métal pour les sept. Le collier porté remplace le collier rouge. Le harnais ne se voit pas.

Ajouter une pièce : un objet avec ses `slots`, un fichier dans `harnesses/` avec `place` et `effects`, une recette. Un familier magique (v0.9) pourra avoir ses propres places dans `wears`, sans changer le code.

## Ajouter un familier

1. Une espèce apprivoisable avec `sits: true` et `companion: Some((role: Attacker, wears: [...]))` dans `livestock/`.
2. Dans son esprit : `sit`, `heel` (suivre), `stand_back` (condition `Told(StandBack)`), puis les briques de son rôle.

## Réglages

| Où | Réglage |
|---|---|
| `companions.ron` | limite, distances, calme, repos |
| Création du monde, `/gamerule companion_limit` | de 0 à 8, ou `default` |
| Création du monde, `/gamerule companion_death` | `rest` (se repose) ou `die` (meurt) |
| Options, Interface | « Compagnons à l'écran » |

## Où regarder dans le code

- `crates/core/src/companion.rs` et `mind/aid.rs` : rôles, ordres, briques d'aide.
- `crates/server/src/game/companions/` : `orders.rs`, `foes.rs`, `away.rs`, `view.rs`.
- `crates/core/src/companion_gear.rs`, `crates/server/src/game/mobs/{gear,tack}.rs` : équipement.
- `crates/server/src/game/minds/aid.rs` : soigner, provoquer, rapporter.
- `crates/client/src/screens/orders.rs` et `companions.rs` : roue et affichage.

![Les cinq espèces du jalon 7b](../../screenshots/companion-species-ultra.png)

![Des familiers équipés](../../screenshots/companion-gear-ultra.png)

![L'écran d'équipement sur la DS](../../screenshots/companion-gear-screen-ds.png)

![Une luciole la nuit](../../screenshots/firefly-night-ultra.png)

![La roue d'ordres sur la DS](../../screenshots/companions-orders-ds.png)
