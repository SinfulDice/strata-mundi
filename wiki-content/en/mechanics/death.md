## Principle

At zero health you **die**: a message (often teasing, depending on what got you) shows on the death screen and in the console, with your **score** (the experience gathered) and where your things are. The **Respawn** button brings you back with all gauges full.

## Your things

World option **« On death »**:
- **drop all** (default, as in Minecraft): everything you carry falls around the body — hotbar, inventory, armour, accessories, backpack with its contents intact, the stack on the cursor and the crafting grid — with part of the experience as orbs. Items wait five minutes (a filled backpack, forever).
- **gravestone**: everything goes into a **gravestone** put down as close as possible, above any lava, water or void. Unbreakable and fireproof, it only opens for you: a right click puts every item back in its slot.
- **keep all**: nothing is lost, not even the experience.

## Where you come back

Beside your **bed** if you used one (a right click on it is enough), at the world's spawn point otherwise. A broken or obstructed bed sends you to the spawn point, with a message. The bed also **skips the night**: lying in it at night, with no danger closer than eight blocks, the day breaks after a few seconds.

## Hardcore

World option: one life only. On death the full statistics screen opens and there is no respawn button: you can only **watch the world as a spectator** (where you fell, through blocks) or leave. The world is then over, marked with a grey heart in the world list.

## For pack makers

`death_messages` (number of variants) of each `damage_types/*.ron` and the generic `death_messages` of `survival.ron`; texts `death-<namespace>-<name>-<n>`; `gravestone`, `sleep` and `void_below` of `survival.ron`; beds in `beds/` (foot and head, two `placement: Facing()` blocks).
