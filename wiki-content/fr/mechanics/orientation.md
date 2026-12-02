## Principe

Trouver son chemin sans carte ni wiki : une **bande de cap** en haut de l'écran, une **boussole**, une **horloge** et, si vous le voulez, vos **coordonnées**.

## La bande de cap

En haut de l'écran, comme dans Skyrim : les points cardinaux (N, NE, E…) défilent quand vous tournez, avec un petit trait entre eux. Des **losanges de couleur** marquent les lieux qui comptent : le **point d'apparition** en doré, votre **lit** en rouge. Les balises et les quêtes viendront s'y ajouter. Réglage **Interface → Bande de cap** pour la masquer.

## Boussole et horloge

Tenues dans une main ou l'autre, elles écrivent une ligne au-dessus de la barre d'objets : la boussole dit où est sa cible, à combien de mètres et de quel côté tourner (un clic droit dans le vide la fait passer du point d'apparition à votre lit) ; l'horloge donne le jour et l'heure (lever du soleil à 6 h).

## Coordonnées

Réglage **Interface → Coordonnées** : la position de vos pieds (X, Y, Z) dans le coin en haut à droite. Désactivées par défaut, pour garder la surprise.

## Utilitaires d'exploration

- **Corde** : se déroule le long d'une paroi jusqu'au sol, se grimpe, se reprend en cassant le haut.
- **Échelle pliante** : se déplie sur quatre blocs, se replie en un objet.
- **Lanterne ou torche en main** : éclaire autour de vous (réglage **Graphismes → Lumière tenue**).
- **Tente** et **sac de couchage** : dormir sans changer votre point de réapparition.
- **Livre et plume** : un carnet à écrire, à signer et à copier.

## Pour les créateurs de packs

Objets : `utility: (instrument: Some(Compass | Clock), book: Some(Writable("<livre signé>") | Written), held_light: Some(n))`. Blocs : `climbable: true`, `unrolls: Some(Unroll(upward, length))`, `sleeping_spot: Some(SleepingSpot(pack_up))`, `held_light: Some(n)`. Recettes : `Result(…, copy: true)` copie le livre de la grille. Couleurs des repères : `landmark_<nom>` dans `theme.ron`.
