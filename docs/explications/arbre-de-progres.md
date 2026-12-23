# Arbre de progrès

## À quoi ça sert

Les progrès guident le joueur sans wiki : chaque case de l'arbre montre un objet, un titre et un **indice** (« Une épée : deux matériaux l'un sur l'autre, un bâton dessous »). Accomplir un progrès ouvre ses enfants, peut donner une récompense (objets, expérience, recettes) et s'annonce par un petit encart en haut à droite.

On ouvre l'arbre avec **L** (réglable) ou par l'onglet **Progrès** du journal.

## Ce que dit le pack

| Fichier | Effet |
|---|---|
| `advancement_tabs/<nom>.ron` | `AdvancementTab(icon, order)` : un onglet. Un onglet sans progrès n'est pas montré. |
| `advancements/<nom>.ron` | `Advancement(tab, parent, icon, criteria, any, hidden, reward, order)` |
| `lang/*/advancements.ftl` | `advancement-<espace>-<nom>` (titre), `…-hint` (indice), `advancement-tab-<espace>-<nom>` |

- `criteria` : liste de conditions ; toutes sont requises, ou une seule si `any: true`.
- `parent` : progrès du même onglet à accomplir d'abord. Les conditions remplies avant comptent : le progrès s'accomplit dès que le parent l'est.
- `hidden: true` : la case n'apparaît qu'une fois le parent accompli.
- `reward: Reward(items: [("strata:torch", 4)], experience: 5, recipes: [...])` : donnée **une seule fois**, au moment où le progrès s'accomplit.

Un parent inconnu, d'un autre onglet ou formant un cycle est signalé au chargement du pack ; le progrès fautif est écarté.

### Les conditions

| Condition | Remplie quand… |
|---|---|
| `Obtain(m)` | le joueur a l'objet dans son inventaire ou dans un sac qu'il porte (bourse à minerais) |
| `Craft(m)`, `Place(m)`, `Mine(m)` | il fabrique, pose ou casse l'objet |
| `Cook(m)`, `Grill(m)`, `Consume(m)` | il retire un objet cuit d'un four, en cuit un sur un feu de camp, en mange ou boit un |
| `Wear(m)` | il le porte (armure, accessoire) |
| `Study(m)` | il l'étudie à la table d'étude |
| `ReadNote(None)` / `ReadNote(Some(message))` | il lit une note |
| `LearnRecipe(None)` / `LearnRecipe(Some(recette))` | il apprend une recette |
| `Biome(id)`, `Biomes(n)`, `Dimension(id)` | il entre dans un biome, en a visité n, entre dans une dimension |
| `Below(y)`, `Above(y)` | il descend sous ou monte au-dessus d'une hauteur |
| `Sleep(Bed \| Shelter \| Anywhere)` | il dort |
| `Upgrade`, `SetBonus`, `Level(n)` | il améliore un objet à l'enclume, porte un set complet, atteint un niveau |
| `Strike(cible)`, `Defeat(cible)` | il frappe ou vainc une entité (`Defeat` prêt pour les mobs de la v0.4) |
| `Statistic(stat, kind, at_least)` (`kind` facultatif) | une statistique atteint un seuil (morts, blocs cassés…) |

`m` vaut `Any`, `Item("strata:…")` ou `Tag("strata:…")`.

## Comment le serveur évalue

```mermaid
graph TD
    A[Action du joueur : fabriquer, poser, manger, lire…] --> B[Événement]
    B --> C{Une condition en attente écoute ce type d'événement ?}
    C -- non --> Z[Rien]
    C -- oui --> D[Conditions concernées vérifiées]
    D --> E{Progrès complet et parent accompli ?}
    E -- oui --> F[Récompense, annonce, enfants déjà remplis accomplis à leur tour]
    G[Toutes les secondes] --> H{Reste-t-il une condition de hauteur, biome, niveau, statistique ou set ?}
    H -- oui --> B
```

- Le serveur garde, par type d'événement, la liste des conditions qui l'écoutent. Une condition remplie n'écoute plus.
- L'inventaire (et le contenu des sacs) n'est relu que lorsqu'il change, et seulement si une condition `Obtain` ou `Wear` attend encore. Il est relu aussi après une récompense en objets et à chaque changement de mode.
- Hauteur, biome, niveau, statistiques et sets sont regardés **une fois par seconde**, et plus du tout quand plus rien ne les attend.

## Modes et options

- **Survie et aventure** : les progrès s'accomplissent.
- **Créatif** : l'arbre montre tout (sans état), rien ne s'accomplit. **Spectateur** : rien non plus.
- Option « Progrès » à la création du monde, ou règle `advancements` (`/gamerule advancements false`) : coupe les progrès dans ce monde. Ce qui a été rempli pendant la coupure (ou en créatif) compte dès que l'enregistrement reprend.
- Recettes « toutes connues » : apprendre une recette n'arrive jamais, alors fabriquer une recette ou lire une page compte comme l'apprendre pour « Nouvelle recette ».
- Réglage d'interface « Annonce des progrès » : masque l'encart.

## Sauvegarde

Par joueur, dans `player.ron` du monde : progrès accomplis, conditions remplies (par nom, pour survivre aux changements de pack), biomes visités. Les conditions remplies sont rangées par **numéro** dans la liste du progrès : réordonner les conditions d'un progrès dans un pack décale ce qui était rempli. Les anciens mondes commencent avec un arbre vide ; au chargement, ce que les statistiques disent fabriqué, posé ou cassé compte, et ce que le joueur possède compte dès la première relecture de son inventaire.

## L'écran

- Une colonne par génération, une ligne par feuille ; un parent est sur la ligne de son premier enfant.
- Trois zooms (boutons − et +) ; molette, flèches ou stick pour se déplacer ; la vue suit la case choisie.
- Case dorée : accompli ; claire : à faire ; sombre : en attente du parent.
- En bas : titre, état (« En cours : 1 / 2 », « Accomplis d'abord … »), récompense et indice. Au-delà d'une recette, la récompense n'affiche que leur nombre. Les indices citent les touches par `<key:Action>` : la touche ou le bouton réglé s'affiche (le wiki montre la touche par défaut).
- La disposition et la vue sont recalculées une fois par onglet et par progrès reçu, pas à chaque image ; la vue s'adapte à la taille réelle de la fenêtre de l'arbre.

## Ajouter un onglet

Un fichier `advancement_tabs/<nom>.ron`, des progrès qui le citent dans `tab`, les traductions. Prévus au fil des versions : Aventure, Mécanique, Magie, Dimensions.
