## Principe

Un **clic gauche** (gâchette droite à la manette) sur une créature ou un mannequin porte un coup. Chaque arme a une **vitesse d'attaque** : après un coup, elle se recharge, et une petite barre sous le viseur montre où en est la recharge (réglage « Recharge des coups »). Frapper trop tôt fait moins mal : un coup sans recharge ne fait qu'un cinquième des dégâts, un coup à pleine charge les fait tous.

## Dégâts

Les dégâts viennent de l'arme tenue (son matériau et ses améliorations comptent) ; à mains nues ou avec un outil qui n'est pas une arme, c'est un petit coup de poing rapide. Un coup bien chargé porté **en tombant** (après un saut) est **critique** : une fois et demie les dégâts. Le coup **repousse** la cible.

## À l'arc

Avec un **arc** en main et des **flèches** sur vous, gardez le **clic droit** (gâchette gauche à la manette) enfoncé pour bander l'arc, puis relâchez pour tirer. La jauge sous le viseur montre la tension. Plus l'arc est bandé, plus la flèche va vite, droit et fort ; à peine tiré, il ne lance rien. Bander ralentit le pas et empêche de courir. Le **clic gauche**, une autre case ou un écran ouvert abaissent l'arc : rien n'est perdu.

Entièrement bandé, l'arc fait les dégâts d'une épée de fer, mais un seul tir par seconde environ : il garde à distance, il ne remplace pas l'épée. Chaque tir coûte de l'endurance et une utilisation. Vos flèches passent à côté de vos familiers et de votre monture sans les blesser.

Les flèches sont prises dans la **bourse à munitions**, puis dans l'inventaire. **Plantée dans un bloc**, votre flèche se reprend en marchant dessus, aussi longtemps qu'un objet au sol ; si le bloc casse, elle tombe. Une flèche qui blesse est perdue ; un mannequin la rend. Celles des monstres et du mode créatif ne se ramassent pas.

## Coût

Chaque coup coûte de l'**endurance** et un peu de faim, et **use** l'arme d'une utilisation (un outil, deux). L'armure que vous portez s'use aussi sous les coups reçus, d'autant plus que le coup est fort.

## Mannequin d'entraînement

Se fabrique avec du tissu, de la laine et un bâton, et se pose comme un bateau, tourné vers vous. Visez-le : son nom s'affiche avec les dégâts du dernier coup et le total. Il ne meurt jamais et se remet d'aplomb après cinq secondes de calme. Accroupi, un coup le démonte (il vous revient) ; en créatif, un seul coup suffit.

## Pour les créateurs de packs

Section `combat` de `survival.ron` (poing, part minimale, critique, portée, recul, endurance, usure) ; `weapon: Some(Weapon(damage, attack_speed))` des objets ; entité avec `dummy: Some(Dummy(health, heal_after, knockback_resistance))` ; `armor.wear_per_damage`. Arc : `bow: Some(Bow(ammo: tag, draw, damage, speed, least, spread, pace, frames, draw_sound, shot_sound))` ; munition : `ammo: Some(Ammo(projectile, damage))`.
