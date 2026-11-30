## Principe

Un **clic gauche** (gâchette droite à la manette) sur une créature ou un mannequin porte un coup. Chaque arme a une **vitesse d'attaque** : après un coup, elle se recharge, et une petite barre sous le viseur montre où en est la recharge (réglage « Recharge des coups »). Frapper trop tôt fait moins mal : un coup sans recharge ne fait qu'un cinquième des dégâts, un coup à pleine charge les fait tous.

## Dégâts

Les dégâts viennent de l'arme tenue (son matériau et ses améliorations comptent) ; à mains nues ou avec un outil qui n'est pas une arme, c'est un petit coup de poing rapide. Un coup bien chargé porté **en tombant** (après un saut) est **critique** : une fois et demie les dégâts. Le coup **repousse** la cible.

## Coût

Chaque coup coûte de l'**endurance** et un peu de faim, et **use** l'arme d'une utilisation (un outil, deux). L'armure que vous portez s'use aussi sous les coups reçus, d'autant plus que le coup est fort.

## Mannequin d'entraînement

Se fabrique avec du tissu, de la laine et un bâton, et se pose comme un bateau, tourné vers vous. Visez-le : son nom s'affiche avec les dégâts du dernier coup et le total. Il ne meurt jamais et se remet d'aplomb après cinq secondes de calme. Accroupi, un coup le démonte (il vous revient) ; en créatif, un seul coup suffit.

## Pour les créateurs de packs

Section `combat` de `survival.ron` (poing, part minimale, critique, portée, recul, endurance, usure) ; `weapon: Some(Weapon(damage, attack_speed))` des objets ; entité avec `dummy: Some(Dummy(health, heal_after, knockback_resistance))` ; `armor.wear_per_damage`.
