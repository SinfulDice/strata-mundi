# Les têtes de créatures

## À quoi ça sert

Chaque espèce peut laisser sa tête : un trophée à poser, à porter et à collectionner. Personne ne les dessine : le jeu les fabrique au chargement, à partir du modèle de la créature.

## Comment ça marche

```mermaid
graph LR
    M[Modèle de l'espèce] -->|os de la tête| T[Petit modèle]
    T --> B[Bloc et objet]
    T --> I[Icône 16 px]
    P[Pack] -.->|remplace ce qu'il veut| B
```

- **Tirage** : à la mort, `head_chance` décide. Rien pour un petit, un compagnon ou un monstre brûlé par le soleil. La hache de bourreau ajoute ses points si son coup tue.
- **Pose** : un bloc a 20 états, 16 directions au sol et 4 côtés de mur. Le maillage du monde l'ignore ; le client la dessine avec les créatures, un appel par espèce. Il retient où sont les têtes de chaque colonne et ne cherche de nouveau que si la colonne change.
- **Port** : le modèle est posé sur l'os de la tête du joueur, dont la tête à lui est réduite à rien. Dans l'emplacement de casque, `unmasked` réduit la portée de la vue et de l'ouïe de la même espèce.
- **Collection** : les têtes vues dans l'inventaire entrent dans la progression du joueur et y restent.

## Régler une espèce

Dans `entities/<id>.ron`, tout est facultatif :

```ron
head: Some((chance: 0.005, disguise: 0.5, bone: "head", size: 0.75)),
```

Les valeurs communes sont dans `heads.ron`. Une espèce sans os de tête (rôle `head`) doit nommer `bone`.

## Où c'est dans le code

- `crates/core/src/heads/` : règles, fabrication, icône, noms, tête portée.
- `crates/core/src/content/form/head.rs` : les 20 états posés.
- `crates/server/src/game/mobs/heads.rs` : tirage, déguisement, collection.
- `crates/client/src/world/heads.rs` : têtes posées ; `avatar/show.rs` et `avatar/portrait.rs` : tête portée ; `screens/journal/heads.rs` : collection.
- Captures : `--scene heads`, `--wear strata:wolf_head`, `--slots-menu heads --lay strata:wolf_head,…`.
