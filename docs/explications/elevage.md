# Élevage

## À quoi ça sert

Un joueur tend une fougère à deux vaches : des cœurs, un veau, et vingt minutes plus tard une vache de plus. Cette page explique ce qui rend une espèce élevable, et ce qui empêche une ferme de grossir sans fin.

## Comment ça marche

### Une espèce élevable est un fichier

`livestock/<nom>.ron` complète une espèce existante. Chaque partie est facultative :

| Champ | Ce qu'il apporte |
|---|---|
| `eats` | ce qu'elle mange (objets ou étiquettes) |
| `young` | le modèle du petit, sa taille au début et à la fin, sa durée de croissance |
| `breeding` | délais, distance du partenaire, bornes, expérience |
| `coat` | une toison : outil, quantité, couleurs naturelles et teintures |
| `milk` | un récipient pris, un autre rendu, un délai |
| `lays` | un objet laissé à ses pieds de temps en temps |
| `taming` | ce qui l'apprivoise, en combien de repas, un collier, s'il s'assoit (`sits`), son rôle de familier (`companion`), ce que l'aliment soigne (`heals`) |
| `leashable` | elle accepte une laisse |
| `hides` | ses robes : nom, peau de l'adulte et du petit, fréquence |
| `traits` | bornes de vitesse, de saut et de vie propres à chaque animal |

Une chèvre laitière à toison ne demande donc aucun code.

### Une naissance

```mermaid
graph TD
    F[Nourri à la main<br>ou au sol] --> P{Adulte, reposé,<br>assez de place ?}
    P -->|non| R[Refus : rien n'est dépensé]
    P -->|oui| A[Prêt pendant 30 s]
    A --> C[Court : rejoint<br>un partenaire prêt]
    C --> N[Un petit naît,<br>les parents se reposent]
```

Le petit a son propre modèle (grosse tête, pattes courtes), agrandi peu à peu. Devenu adulte, il change de modèle. Il ne grandit pas dans une colonne déchargée.

### Pas de ferme infinie

- 24 animaux de l'espèce au plus à 24 blocs à la ronde ;
- pour toute la catégorie, le double de sa part des créatures.

L'aliment est refusé **avant** d'être dépensé, avec un message. Nourrir depuis le sol fonctionne aussi : une machine qui lâche des objets pourra élever des animaux. Un petit qui mange au sol digère une minute, sinon il viderait la réserve.

### La toison

`coat` vaut une couleur ou rien (tondu). Tondre donne la laine **et** vide la toison dans le même geste, donc rien n'est doublé. Brouter la rend. L'agneau reçoit la couleur que donnent les deux teintures mélangées, si la recette existe, sinon celle d'un parent.

### Apprivoiser

```mermaid
graph LR
    S[Sauvage] -->|quelques repas<br>à la main| M[A un maître]
    M -->|clic droit| A[Assis]
    A -->|clic droit| M
    M --> D[Suit, défend,<br>a des petits apprivoisés]
```

Le nombre de repas est tiré au premier, puis décompté : une **jauge** ne fait jamais attendre plus que prévu. Le nom du maître est écrit dans les données de la créature, donc sauvegardé. `is_kept` la voit alors comme gardée : elle ne disparaît plus et ne compte plus dans les limites.

Six animaux ont un rôle de familier en plus du loup ; ce qu'ils aiment est dans `tags/` (`raw_fish`, `fruits`, `fodder`, `ferret_treats`, `flowers`). La luciole géante n'a pas de petit.

Une créature qui a un maître **change de camp**. `bonds` (qui aime, craint ou chasse qui) en tient compte : les moutons ne la fuient plus et les loups sauvages lui sont étrangers.

Quand le maître reçoit ou donne un coup, `note_foe` retient l'adversaire dix secondes et prévient les siens à 32 blocs. La suite est dans [Familiers](familiers.md).

![Poules, lapins, loups et poissons](../../screenshots/wildlife-ultra.png)

### La laisse

`leashes/` décrit la corde. Tenu, l'animal marche derrière le joueur ; un clic droit sur une clôture l'y attache. Au-delà de 6 blocs la corde tire, à 12 elle se détache et tombe au sol. Un animal tiré reste soumis à la physique : il ne traverse jamais un mur.

### Robes et dons du cheval

Chaque cheval naît avec trois **dons** entre 0 et 1. Un don choisit un point entre les bornes de l'espèce : 0 donne le plus lent, 1 le plus rapide.

```mermaid
graph LR
    A[Don du père] --> T[La moyenne<br>des deux]
    B[Don de la mère] --> T
    T --> E[Écart au hasard<br>d'au plus 0,12]
    E --> L[Ramené entre 0 et 1]
```

Croiser les meilleurs fait progresser la lignée, sans jamais dépasser les bornes. La robe vient d'un parent, sauf une fois sur dix où elle est tirée au hasard.

Le joueur ne lit ces valeurs qu'après les avoir essayées en selle.

![Robes, poulain et harnais](../../screenshots/horses-ultra.png)

### Le butin

`loot_tables/<nom>.ron`, comme pour les blocs, avec trois conditions de plus : `Young`, `OnFire` et l'entrée `Coat()`. Un autre pack peut remplacer la table.

### L'herbe qui repousse

`regrowth/` dit quel bloc en devient un autre, à côté de quoi. Le serveur ne regarde que les colonnes **modifiées** : une case au hasard par colonne, 16 par tick au plus. L'option « L'herbe est broutée » arrête le broutage et la repousse.

### Ce qu'on voit et entend

`signs`, dans l'espèce, donne un son et des particules à chaque action (`Eat`, `Love`, `Born`, `Shear`…). Le serveur envoie l'action ; le client choisit quoi montrer. Les cris au repos (`Murmur`) sont décidés par le client seul : ils ne changent rien au jeu.

Un clic droit ne va à l'animal que si l'objet tenu le concerne. Sinon l'objet sert comme d'habitude : on peut manger devant une vache.

![Vaches, moutons et cochons](../../screenshots/farm-ultra.png)

## Où regarder dans le code

- `crates/core/src/livestock/` : format et couleurs. `crates/core/src/regrowth.rs` : repousse.
- `crates/server/src/rules/husbandry.rs` et `game/mobs/{care,births,rearing,pasture,remains,pets}.rs` : soins, naissances, croissance et ponte, herbe, butin, apprivoisement. `strain.rs` : robes et dons. `leash.rs` : laisse.
- `crates/client/src/entities/signs.rs` : sons et particules.

<details><summary>Côté Rust</summary>

- **`Option<T>` dans le format** : une partie absente vaut `None`, et le code qui la lit doit traiter ce cas. Une vache sans toison ne peut donc pas être tondue par erreur.
- **`std::mem::take`** : vide une liste et la rend, en laissant une liste neuve à sa place. Chaque signe est montré une seule fois.

</details>
