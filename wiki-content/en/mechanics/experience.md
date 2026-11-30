## How it works

In survival, breaking some ores (coal, diamond) leaves small glittering **green orbs**. Come close: within eight blocks they **fly to you** and are gathered on their own, with a little chime. Orbs close to each other **join** into a bigger one; an orb left alone disappears after five minutes.

Points add up to **levels**: the green bar above the hotbar fills, and the level shows at its left. The first levels come quickly (7 points for level 1), the next ones ask for more and more: it is Minecraft's curve.

## Sources

- **Ores**: coal (0 to 2 points) and diamond (3 to 7), only when truly harvested (the right tool).
- **Furnaces**: each cooking puts a little experience aside in the furnace (0.7 point for an iron ingot). It comes to you when you **take the results out**: a share if you take some, the rest when you empty the output. A broken furnace leaves its experience as orbs.
- Later: creatures (v0.4) and other sources.

## Spending

The **anvil** costs **levels**: upgrading or repairing an item shows its price, in green if you have enough levels, in red otherwise (with how many you have). Without enough levels the result cannot be taken and a message says so. In **creative**, the anvil is free and the experience bar is hidden. Later, magic will be paid in experience too.

## Tips

Leave your ingots in the furnace until you have a nice pile: the experience waits patiently. A high level costs as much to spend as a low one, so do your upgrades when you have several to make.

## For pack makers

`experience.ron` (curve in steps `(from, base, per_level)`, orb values, highest level, what death leaves); entity `entities/xp_orb.ron` with `xp_orb: Some(XpOrb(lifetime, attract_radius, attract_speed, pickup_radius, merge_radius, merge_period, max_count))`; loot table field `experience: Some(Experience(points: (min, max), conditions: []))`; the `experience` field of cooking recipes.
