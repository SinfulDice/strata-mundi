## Principe

Avec l'**intégrité structurelle**, un bloc ne tient pas en l'air n'importe comment. Chaque matériau a une **portée en surplomb** : le nombre de blocs dont il peut s'avancer dans le vide depuis ce qui le porte. Au-delà, il **tombe tout droit** et reste où il atterrit, comme du sable. Cela vaut pour ce que vous construisez et pour ce que vous creusez : une salle de mine trop large finit par s'effondrer en son milieu.

## Ce qui porte un bloc

- Un bloc **posé sur une colonne** qui descend jusqu'au sol tient toujours.
- Un bloc posé sur un autre bloc prend la distance de celui-ci : une tour posée au bout d'une poutre est aussi loin de son appui que le bout de la poutre.
- À côté d'un appui (ou **pendu** sous un bloc), on compte un bloc de plus.
- Les blocs **sans portée** (feuilles, glace, coffres, établis, fours…) ne bougent jamais et gardent leur contenu ; ils portent ce qui s'appuie sur eux **tant qu'ils sont eux-mêmes soutenus**. Privé de tout appui, un établi reste en l'air mais ne porte plus rien.
- La **roche-mère** porte tout, à n'importe quelle distance. Un bloc qui tombe s'arrête au-dessus d'un portail.
- Une fleur ou une torche sur laquelle un bloc tombe laisse son objet ; une torche posée sur un bloc qui tombe aussi. Ce qui se trouvait là (vous, un objet) est remonté sur le bloc.

L'aperçu dit aussi **« Tiendra, sans rien porter »** quand le bloc serait hors de portée mais posé sur un bloc solide.

## Portées du jeu de base

| Matériau | Portée |
|---|---|
| Sable, sable rouge, gravier | 0 (il leur faut un bloc dessous) |
| Boue | 1 |
| Terre, herbe, podzol, mycélium, terre labourée | 2 |
| Verre | 2 |
| Grès, grès rouge, bibliothèque | 3 |
| Bois (bûches, planches), grès taillé, briques de boue | 4 |
| Pierre taillée en pavés, terre cuite | 5 |
| Pierre, pierre profonde, minerais, roches, briques, pierre polie, or | 6 |
| Briques de pierre | 7 |
| Obsidienne | 8 |
| Cuivre | 9 |
| Diamant | 10 |
| Fer | 12 |

La page de chaque bloc indique sa portée.

## Aperçu en posant

Sous le viseur, quand vous tenez un bloc : **« Portée : 2 / 4 »** dit combien de blocs vous pourrez encore avancer après celui-ci ; **« Tomberait ! »** prévient qu'il tomberait aussitôt. L'aperçu se coupe dans les options (Interface → Portée des blocs).

## Le monde tel qu'il est généré

Rien n'est vérifié au chargement : grottes, falaises et arbres restent comme le générateur les a faits. Seuls les blocs **autour d'un changement** (bloc posé, cassé, brûlé) sont examinés, à **16 blocs** au plus : une immense grotte naturelle ne s'effondre qu'autour de votre coup de pioche, jamais toute la région.

## Réglages

Option de monde **Intégrité structurelle** (page « Plus d'options » à la création, activée par défaut), modifiable avec `/gamerule structural_integrity true|false` ; la distance examinée se règle avec `/gamerule structural_radius` (4 à 64, 16 par défaut). Les mondes créés avant cette version la gardent **désactivée**, pour ne pas faire tomber leurs constructions.
