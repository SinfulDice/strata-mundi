## Principle

The game mode decides the rules. It is chosen when the world is created ("New world" screen), then each player has their own, changed by `/gamemode`. The world list shows each world's starting mode.

## Survival

The gauges (health, hunger, thirst, stamina, temperature) count, placed blocks come from the inventory, breaking takes time and sometimes the right tool, a broken block drops its item.

## Creative

- **every block** is in the creative inventory, never running out;
- you **break instantly**, even bedrock;
- you **fly** by double-tapping jump;
- **no damage**, the gauges stay full;
- **all knowledge** is known (recipes, statistics…).

## Adventure

Survival rules, but you **only break and place the blocks the map allows** (the base game allows none: each map says what may be broken or placed). Buckets and flint and steel do nothing. Chests, beds and workbenches still work. It's the mode for maps made by other players.

## Spectator

You **fly through blocks**, nothing hurts you, you touch nothing (no breaking, placing, picking up or inventory) and the screen keeps only subtitles and messages. It isn't chosen at creation: `/gamemode spectator`, or the end of a hardcore world.

## World options

At creation, the **More options…** page sets each point: hunger, thirst, stamina, temperature, fall damage, how fast hunger and thirst go down, monsters, liquids, day and night, fire, worn-out items, equipment mobility, storage magnets, how long items stay on the ground, belongings at death outside Terra, and what is **to discover** or **all known** (recipes, statistics, spells, bestiary, history). In game, `/gamerule` reads and changes these options.

## Allowed commands

A creation option: off by default in survival, allowed in creative. Once a cheating command has been used, the world shows a small **golden prompt** in the world list; progress still counts.

## Hardcore

One life only (survival only). At death you can only **watch the world as a spectator** or leave: the world is over. A **red heart** marks a hardcore world in the list, a **grey heart** a finished one.

## Discovery in game

The "New world" screen shows every option, the world list their marks, and `/help gamemode`, `/help gamerule` describe the commands.
