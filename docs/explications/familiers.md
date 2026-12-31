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
| Attaquer | va vers la créature visée, puis redevient « suivre » ; abandonne après 5 s sur place sans la toucher |
| Défendre | s'en prend aussi aux monstres à 8 blocs du maître |
| Attendre | s'assoit là où il est (le clic droit fait la même chose) |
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

- **Deux soigneurs ne soignent pas deux fois plus** : un effet déjà là est seulement prolongé ou remplacé par un plus fort.
- **Le butin** porté reste un objet au sol qui suit la gueule de l'animal. S'il meurt, disparaît ou se fait tirer par une laisse, l'objet tombe : rien n'est perdu ni doublé. Un objet inaccessible est laissé de côté 30 secondes. Ce que le joueur a jeté lui-même n'est pas rapporté.
- **La lumière** d'une créature prend la place de celle tenue en main quand elle éclaire mieux. Une seule lumière est calculée par image, donc le coût ne change pas. Une luciole sauvage brille sans éclairer autour d'elle.
- **Une équipe variée** protège mieux qu'elle ne tue : mesures dans [`equilibrage.md`](../regles/equilibrage.md), avec `--example team`.
- **Une créature volante** se pose pour se reposer ou s'asseoir, sauf si son esprit dit `aloft: true`.

## Ajouter un familier

1. Une espèce apprivoisable avec `sits: true` et `companion: Some((role: Attacker))` dans `livestock/`.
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
- `crates/server/src/game/minds/aid.rs` : soigner, provoquer, rapporter.
- `crates/client/src/screens/orders.rs` et `companions.rs` : roue et affichage.

![Les cinq espèces du jalon 7b](../../screenshots/companion-species-ultra.png)

![Une luciole la nuit](../../screenshots/firefly-night-ultra.png)

![La roue d'ordres sur la DS](../../screenshots/companions-orders-ds.png)
