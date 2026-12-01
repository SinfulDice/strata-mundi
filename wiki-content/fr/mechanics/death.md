## Principe

À zéro point de vie, vous **mourez** : un message (souvent moqueur, selon ce qui vous a eu) s'affiche sur l'écran de mort et dans la console, avec votre **score** (l'expérience accumulée) et l'endroit où sont vos affaires. Le bouton **Réapparaître** vous ramène avec toutes vos jauges pleines.

## Vos affaires

Option de monde **« À la mort »** :
- **tout lâcher** (par défaut, comme dans Minecraft) : tout ce que vous portez tombe autour du corps — barre d'objets, inventaire, armure, accessoires, sac à dos avec son contenu intact, l'objet tenu par le curseur et la grille de fabrication — avec une partie de l'expérience en orbes. Les objets attendent cinq minutes (un sac à dos rempli, toujours).
- **tombe** : tout entre dans une **pierre tombale** posée au plus près, au-dessus de la lave, de l'eau ou du vide. Incassable et ininflammable, elle ne s'ouvre que pour vous : un clic droit remet chaque objet à sa case.
- **tout garder** : rien n'est perdu, même pas l'expérience.

## Où l'on revient

À côté de votre **lit** si vous en avez utilisé un (un clic droit dessus suffit), au point d'apparition du monde sinon. Un lit cassé ou obstrué vous renvoie au point d'apparition, avec un message. Le lit sert aussi à **passer la nuit** : couché la nuit, sans danger à moins de huit blocs, le jour se lève après quelques secondes.

## Hardcore

Option de monde : une seule vie. À la mort, l'écran complet des statistiques s'ouvre et il n'y a pas de bouton pour réapparaître : on peut seulement **regarder le monde en spectateur** (sur place, à travers les blocs) ou quitter. Le monde est alors terminé, marqué d'un cœur gris dans la liste des mondes.

## Pour les créateurs de packs

`death_messages` (nombre de variantes) de chaque `damage_types/*.ron` et `death_messages` génériques de `survival.ron` ; textes `death-<espace>-<nom>-<n>` ; `gravestone`, `sleep` et `void_below` de `survival.ron` ; lits dans `beds/` (pied et tête, deux blocs `placement: Facing()`).
