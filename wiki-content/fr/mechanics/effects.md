## Principe

Un **effet** dure un moment sur un corps, le vôtre ou celui d'une créature. Ceux que vous portez s'affichent sous vos barres, avec le temps qui reste, et sont expliqués à côté de l'inventaire. Une créature qui en porte un laisse échapper quelques particules (réglage **Particules**).

## Jamais deux fois le même

Un effet ne s'ajoute jamais à lui-même : **le plus fort agit**. S'il finit avant un autre plus faible, celui-ci reprend pour le temps qui lui reste. Deux effets différents qui ralentissent ne s'ajoutent pas non plus : seul le pire compte.

## Ce qui prend le contrôle

Étourdissement, enracinement, peur et sommeil durent **deux secondes et demie au plus** sur vous. Ensuite, vous êtes **ressaisi** : aucun d'eux n'a de prise pendant huit secondes. Il en va de même pour les créatures, sauf la durée. Un coup réveille qui dort. Une monture étourdie ne bouge plus.

## Malédictions

Une malédiction ne passe pas avec le temps : elle attend son **remède**, écrit à côté de l'inventaire. Il est toujours à portée de main : un vrai feu, un bain ou une nuit de sommeil. Mourir les lève aussi.

## Se protéger

Certaines espèces sont insensibles à certains effets : un squelette n'a pas de sang à perdre. Un bandage arrête le saignement, le lait et la trousse de soin arrêtent le poison, l'eau éteint les flammes.

## Pour les créateurs de packs

`status_effects/<nom>.ron` décrit un effet ; `curse` en fait une malédiction (`Night`, `Warmth(seconds, degrees)`, `Bath(secondes)`). Sources : `nature.inflicts` d'une espèce, `weapon_effects/` pour des objets, `consumables/` et `contacts/`. Durée au plus et répit : `control` dans `survival.ron`. Commande d'essai : `/effect`.
