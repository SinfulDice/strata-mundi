# Les montures

Une monture est une créature ordinaire que le joueur conduit. Rien dans le code ne parle de cheval : tout est décrit en pack.

## Le format

Dans `entities/<nom>.ron`, à côté de `mob` :

| Champ | Sens |
|---|---|
| `seat` | hauteur des pieds du cavalier au-dessus de ceux de la monture |
| `trot` | part de la vitesse (`run`) sans courir ; courir donne le galop |
| `aside` | part de la vitesse de côté et en arrière |
| `charge` | secondes pour charger le saut le plus haut |
| `step` | hauteur franchie sans sauter |
| `speed`, `jump` | vitesse au galop et hauteur du saut une fois montée ; sans `speed`, celle de l'espèce |
| `places` | où va le harnais (quatre au plus) |
| `needs` | la place à remplir pour porter un cavalier, comme la selle |
| `water` | `Swims` : elle nage avec son cavalier ; `Throws` : elle le quitte en eau profonde |

## Qui fait quoi

1. Un clic droit envoie l'intention « utiliser cette créature ». Le serveur vérifie : adulte, apprivoisée, libre, assez de place.
2. Le client reçoit la conduite de sa monture et l'état de départ.
3. À chaque tick, il envoie les **mêmes entrées qu'à pied**. `step_ride` les applique des deux côtés.
4. Le serveur renvoie l'état réel. Le client repart de là et rejoue ce qui n'a pas encore de réponse : c'est la prédiction du joueur, avec un autre corps.

Pendant ce temps l'esprit de la créature attend : elle ne broute plus et ne fuit plus.

## Descendre

S'accroupir fait descendre. Le serveur cherche un sol libre, sans danger, à droite, à gauche, derrière puis devant, à la même hauteur ou à un bloc près. S'il n'y en a pas, le joueur reste où se tient la monture : la place y est toujours, car les deux partagent une seule boîte de collision.

## Le harnais

`harnesses/<nom>.ron` transforme un objet en pièce de harnais :

| Champ | Sens |
|---|---|
| `item`, `place` | l'objet, et la place qu'il prend |
| `protection` | points d'armure, comptés comme ceux d'un joueur |
| `storage` | cases ajoutées à la monture |
| `worn` | modèles posés sur elle |

Un clic droit pose la pièce tenue. L'écran du harnais s'ouvre avec la touche d'inventaire en selle, ou accroupi avec un clic droit. Il montre la charge, les places et ce que l'on sait de l'animal.

La charge est rangée **sur l'animal**. Quand il meurt, tout tombe une seule fois ; quand on retire les sacoches, leur contenu revient au joueur.

![Un cheval harnaché et son cavalier](../../screenshots/riding-behind-ultra.png)

## Où regarder dans le code

- `crates/core/src/physics/ride.rs` : format, conduite, déplacement.
- `crates/server/src/game/mounts.rs` : monter, descendre, sauvegarde. `crates/server/src/systems/steed.rs` : déplacement à chaque tick.
- `crates/core/src/harness.rs` et `crates/server/src/game/mobs/tack.rs` : harnais et charge.
- `crates/client/src/player.rs` : prédiction. `crates/client/src/gameplay/seat.rs` : ce que l'on chevauche.
