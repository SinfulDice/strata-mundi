## Principe

En survie, casser certains minerais (charbon, diamant) laisse de petites **orbes vertes** qui scintillent. Approchez-vous : à moins de huit blocs, elles **volent jusqu'à vous** et se ramassent toutes seules, avec un petit tintement. Les orbes proches les unes des autres se **rassemblent** en une seule, plus grosse ; une orbe oubliée disparaît au bout de cinq minutes.

Les points s'additionnent en **niveaux** : la barre verte au-dessus de la barre d'objets se remplit, et le niveau s'affiche à sa gauche. Les premiers niveaux viennent vite (7 points pour le niveau 1), les suivants demandent de plus en plus : c'est la courbe de Minecraft.

## Sources

- **Minerais** : le charbon (0 à 2 points) et le diamant (3 à 7), seulement s'ils sont vraiment récoltés (bon outil).
- **Fours** : chaque cuisson met un peu d'expérience de côté dans le four (0,7 point pour un lingot de fer). Elle vous revient quand vous **retirez les résultats** : une part si vous en prenez une partie, le reste en vidant la sortie. Un four cassé laisse son expérience en orbes.
- Plus tard : les créatures (v0.4) et d'autres sources.

## Dépenses

L'**enclume** coûte des **niveaux** : améliorer ou réparer un objet affiche son prix, en vert si vous avez assez de niveaux, en rouge sinon (avec le nombre que vous avez). Sans assez de niveaux, le résultat ne se prend pas et un message le dit. En **créatif**, l'enclume est gratuite et la barre d'expérience est cachée. Plus tard, la magie paiera aussi en expérience.

## Conseils

Gardez vos lingots dans le four jusqu'à en avoir une bonne pile : l'expérience attend sagement. Un niveau élevé coûte autant à dépenser qu'un petit, alors faites vos améliorations quand vous en avez plusieurs à faire.

## Pour les créateurs de packs

`experience.ron` (courbe par paliers `(from, base, per_level)`, valeurs des orbes, niveau maximal, ce que lâche la mort) ; entité `entities/xp_orb.ron` avec `xp_orb: Some(XpOrb(lifetime, attract_radius, attract_speed, pickup_radius, merge_radius, merge_period, max_count))` ; champ `experience: Some(Experience(points: (min, max), conditions: []))` des tables de butin ; champ `experience` des recettes de cuisson.
