# Orientation et utilitaires

## À quoi ça sert

Se repérer et explorer sans wiki : une **bande de cap** en haut de l'écran, une **boussole**, une **horloge**, les **coordonnées** en option, et des objets d'exploration : **corde**, **échelle pliante**, **lanterne tenue**, **tente**, **sac de couchage**, **livre et plume**. Tout est décrit dans le pack `strata` ; le moteur ne connaît que des comportements génériques.

## Ce que dit le pack

| Champ | Où | Effet |
|---|---|---|
| `climbable: true` | bloc | on grimpe dedans (corde, échelle) |
| `unrolls: Some(Unroll(upward, length))` | bloc | se déroule vers le bas (corde, une pile = autant de longueurs) ou se déplie vers le haut (`upward: true`, `length: Some(4)` : un objet = quatre longueurs) |
| `sleeping_spot: Some(SleepingSpot(pack_up))` | bloc | on y dort comme dans un lit sans changer le point de réapparition ; `pack_up: true` : revient dans l'inventaire au matin |
| `held_light: Some(n)` | bloc (son objet) ou objet | éclaire autour du joueur qui le tient (main ou main secondaire) |
| `utility: (instrument: Some(Compass \| Clock))` | objet | ligne au-dessus de la barre d'objets |
| `utility: (book: Some(Writable("strata:written_book") \| Written))` | objet | livre à écrire (et ce qu'il devient signé) ou livre écrit |
| `Result(…, copy: true)` | recette | copie le livre de la grille, l'original reste |

## Corde et échelle pliante

```mermaid
graph TD
    A[Pose contre une paroi ou sous un bloc] --> B[Première longueur]
    B --> C{Case suivante vide ?}
    C -- oui, objets restants --> D[Longueur suivante, un objet de moins]
    D --> C
    C -- non --> E[Fin]
```

- Une longueur de corde tient si le bloc au-dessus est solide ou une autre corde, **ou** si un mur solide la touche sur le côté (`Support::walls`). C'est ce qui permet d'attacher une corde au bord d'un ravin.
- L'échelle a deux blocs : le **pied** (`strata:folding_ladder`, qui tient comme une corde et seul rend l'objet) et les **barreaux** au-dessus (`strata:folding_ladder_rung`, butin `nothing`), qui ne tiennent que par la longueur juste en dessous. Marteau, feu ou appui perdu : les barreaux tombent sans rien rendre, le pied rend une échelle, jamais plus.
- Cliquer une corde avec des cordes la rallonge par le bas (la portée se mesure à la corde visée).
- **Casser à la main** : le serveur retire d'abord les longueurs au-delà, de la plus éloignée de l'appui vers celle cassée (aucune ne tombe seule), puis rend une corde par longueur, une seule échelle pour toute la colonne. Les objets tombent là où l'on a cassé. Deux échelles pliantes ne se touchent jamais (pose et dépliage refusés).
- **Grimper** (physique partagée client et serveur, `physics/climb.rs`) : dans une corde, sauter ou pousser contre un mur fait monter à 2,4 blocs/s ; sur une échelle fixe, il faut pousser vers le côté où elle tient (la longer ne fait pas décoller) ; une trappe ouverte ne prolonge qu'une échelle fixée juste dessous, du même côté ; s'accroupir fait tenir, sinon on glisse à 2 blocs/s, sous le seuil d'une chute : aucun dégât.

## Tente et sac de couchage

Mêmes règles que le lit (nuit, pas de danger à moins de 8 blocs, réveil au moindre pas ou coup), mais **le point de réapparition ne change pas**. Le sac se roule tout seul au matin et revient dans l'inventaire (ou au sol). Les deux sont dessinés en plans croisés (comme les plantes), faute de modèles de blocs : une tente en triangle, un sac roulé au ras du sol.

## Lumière tenue

Rien n'est remaillé : le rendu passe au shader la place de la main et le niveau de lumière (`CameraUniform::held`). Chaque pixel prend `max(lumière du bloc, (niveau − distance) / 15)`, la même pente que la lumière des blocs. **Coût** : une addition par pixel et un uniforme par image, rien côté CPU (pas de banc CPU possible, le GPU seul travaille). **Limite** : cette lumière est **seulement visuelle** : elle traverse les murs (pas de propagation) et n'empêche pas les monstres d'apparaître (le serveur ne la connaît pas ; pour protéger un lieu, il faut poser une lanterne ou une torche). C'est un compromis assumé pour ne pas reconstruire les sections à chaque pas. Le défaut suit le préréglage enregistré, même pour des réglages écrits avant l'option. Réglage **Graphismes → Lumière tenue** : complète, réduite (5 niveaux de moins, préréglages Bas et DS) ou désactivée (Très bas).

## Bande de cap, boussole, horloge

- Le serveur envoie les **repères** (`ServerMessage::Landmarks`) à l'arrivée et quand le point d'apparition, le lit ou la dimension change : le point d'apparition (`strata:spawn`, seulement dans sa dimension, enregistrée avec le monde) et le lit (`strata:bed`, idem). Un repère est une sorte (identifiant) et une position : les balises et quêtes s'y ajouteront sans nouveau message.
- Le client calcule (`heading.rs`, fonctions pures testées) le cap de chaque repère (0 = nord, sens horaire), sa place sur la bande (±90° autour du regard), et pour la boussole la distance et le côté où tourner (devant, à gauche, à droite, derrière, par quarts).
- La cible de la boussole est **dans l'objet** (`strata:compass_target`) : clic droit dans le vide → requête `TurnCompass`, que le serveur vérifie (boussole en main, sorte connue) et confirme par un message « La boussole indique désormais : … ». La liste des cibles est une seule constante, `protocol::COMPASS_TARGETS`, partagée par le client et le serveur.
- L'horloge lit l'heure du cycle de la dimension : lever du soleil à 6 h, 24 heures par cycle.
- La bande (160 pixels d'interface, lisible en DS) se masque par **Interface → Bande de cap** ; les **coordonnées** (pieds, bloc entier) s'affichent par **Interface → Coordonnées** (désactivées par défaut).

## Livres

- Le texte vit dans les données de la pile (`core::book::Book`) : pages, titre, auteur, génération. **Bornes** appliquées par le serveur : 50 pages de 256 caractères et 14 lignes, titre et auteur de 32 caractères, pas de caractère de contrôle.
- L'écran (`assets/ui/book.ron`) écrit page par page (clavier, ou clavier à l'écran à la manette), tourne les pages, et envoie les pages en fermant (`WriteBook`). **Signer** demande un titre non vide : le serveur change l'objet en livre écrit, qui ne se modifie plus.
- **Auteur** : jamais fourni par la requête. Le client envoie à la connexion le réglage **Jeu → Nom du joueur** (`ClientMessage::PlayerName`, vide = « Joueur » traduit) ; le serveur le nettoie (sans caractère de contrôle, 32 caractères, jamais vide) et signe avec. Les comptes du multijoueur (v1.0) le remplaceront.
- Seul un livre seul dans sa case s'écrit ou se signe (pas de pile de deux). Le message `WriteBook` ne garde que 50 pages dès son décodage.
- Un livre en main ne s'ouvre pas quand on vise un lit, une tente, un sac, un coffre ou un poste : le bloc passe d'abord.
- **Copie** : livre écrit + livre et plume → une copie (génération + 1), l'original reste dans la grille ; une copie de copie ne se copie plus.

## Tests

`core/physics/abilities_tests.rs` (corde), `core/book_tests.rs`, `server/game/{rope,camp,instruments,book}_tests.rs`, `server/persistence_utility_tests.rs`, `client/heading.rs`, `client/held_light.rs`, `client/instruments.rs`, `client/screens/book_tests.rs`.
