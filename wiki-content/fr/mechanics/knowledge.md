## Principe

Le savoir est une ressource : on ne sait pas tout en arrivant. Le **journal** (touche J, bouton Select à la manette) garde ce que vous avez appris.

## Le journal

- **Recettes** : les recettes connues, une recherche, « réalisables maintenant » ; depuis une grille, un second clic place la recette.
- **Objets** : les objets étudiés ; choisissez-en un pour lire toutes ses statistiques.
- **Bestiaire** : vide pour l'instant, les créatures arrivent bientôt.
- **Lieux** : votre point d'apparition et votre lit, et à quelle distance ils sont.
- Le dernier onglet ouvre les **statistiques**.

## Recettes connues au départ

Planches, bâtons, établi, outils en bois et en pierre, torches, coffre, four, tannerie, métier à tisser et table d'étude. Les autres s'apprennent.

## Apprendre une recette

- **Expérimenter** : posez des ingrédients dans la grille. Une combinaison juste fonctionne même inconnue, et s'apprend au premier craft, sans aucune pénalité. Quand les objets posés appartiennent à une recette inconnue, un indice discret apparaît sous la grille.
- **Pages de recettes** : clic droit en tenant une page ; ses recettes s'ajoutent au journal et la page est consommée (gardée si elle n'apprend rien).
- **Progrès** : beaucoup de progrès enseignent des recettes quand ils s'accomplissent (le premier lingot de fer, par exemple, apprend le seau, l'enclume et la forge). Une annonce les nomme. Toutes les recettes s'apprennent ainsi ou sont décrites dans un indice de l'arbre : aucune ne dépend du camp de départ.
- **Table d'étude** : posez-y un objet trouvé et étudiez-le : ses recettes inconnues et ses statistiques sont révélées. Les objets communs restent intacts ; les objets rares (en diamant) sont détruits, l'écran le prévient.

## Découvrir les statistiques

Les dégâts, la protection, les effets portés, les emplacements d'amélioration et les bonus d'ensemble d'un objet restent cachés (« Statistiques inconnues ») jusqu'à ce que vous le compreniez :

- en vous en servant : 20 utilisations (10 pour l'épée et la houe en bois) — un coup, un bloc miné, un coup reçu par une armure, ou une minute portée pour une armure ou un accessoire ;
- quand son bonus d'ensemble se déclenche : toutes les pièces portées de l'ensemble sont comprises ;
- sur une table d'étude, tout de suite.

## Options

Écran de création du monde, page « Plus d'options », bloc Savoir : « Recettes » et « Statistiques » à découvrir ou toutes connues (aussi `/gamerule discover_recipes` et `discover_stats`). En créatif, tout est connu.

## Pour les créateurs de packs

`knowledge.ron` : `uses_to_learn`, `item_uses` (par objet), `worn_ticks_per_use`, `consumed_by_study` (un tag, `strata:rare` par défaut). `recipe_pages/<objet>.ron` : `RecipePage(recipes: [...])`. Recettes de départ : `starting: true` dans la recette. Table d'étude : `station: Some(Study)`.
