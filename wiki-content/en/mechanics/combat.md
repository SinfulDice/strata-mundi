## Principle

A **left click** (right trigger on a gamepad) on a creature or a dummy lands a blow. Every weapon has an **attack speed**: after a blow it recharges, and a small bar under the crosshair shows how far (setting « Attack recharge »). Hitting too soon hurts less: a blow without any charge deals a fifth of the damage, a fully charged one all of it.

## Damage

The damage comes from the weapon held (its material and upgrades count); bare-handed or with a tool that is no weapon, it is a quick little punch. A well-charged blow landed **while falling** (after a jump) is **critical**: one and a half times the damage. The blow **pushes** the target back.

## With a bow

With a **bow** in hand and **arrows** on you, hold the **right click** (left trigger on a gamepad) to draw it, then let go to shoot. The gauge under the crosshair shows the tension. The more it is drawn, the faster, straighter and harder the arrow flies; hardly pulled, it shoots nothing. Drawing slows you down and keeps you from sprinting. The **left click**, another slot or an open screen lower the bow: nothing is lost.

Fully drawn, a bow hurts as an iron sword does, but only about once a second: it keeps things at a distance, it does not replace the sword. Every shot costs stamina and one use. Your arrows fly past your companions and your mount without harm.

Arrows come from the **ammunition pouch**, then from the inventory. **Planted in a block**, your arrow is taken back by walking over it, for as long as an item on the ground lasts; if the block breaks, it falls. An arrow that wounds is lost; a dummy gives it back. Those of monsters and of creative mode cannot be picked up.

## Cost

Each blow costs **stamina** and a little hunger, and **wears** the weapon by one use (a tool, two). The armour you wear also wears under the blows you take, more for stronger ones.

## Training dummy

Crafted from cloth, wool and a stick, put down like a boat, facing you. Aim at it: its name shows with the damage of the last blow and the total. It never dies and is whole again after five quiet seconds. Sneaking, a blow takes it down (you get it back); in creative a single blow does.

## For pack makers

The `combat` section of `survival.ron` (fist, minimum share, critical, reach, knockback, stamina, wear); `weapon: Some(Weapon(damage, attack_speed))` of items; an entity with `dummy: Some(Dummy(health, heal_after, knockback_resistance))`; `armor.wear_per_damage`. Bow: `bow: Some(Bow(ammo: tag, draw, damage, speed, least, spread, pace, frames, draw_sound, shot_sound))`; ammunition: `ammo: Some(Ammo(projectile, damage))`.
