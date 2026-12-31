## Description

`/gamerule` reads or changes the **world rules** chosen when it was created: hunger, thirst, stamina, temperature, fall damage, how fast hunger and thirst go down, what becomes of the belongings at death, hardcore (read only: chosen at creation), storage magnets, how long items stay on the ground, knowledge to discover (recipes, statistics, notes), equipment mobility, worn-out items, day/night cycle, liquids, fire, creatures appearing, monsters, how dangerous the wild is and what creatures do to blocks.

## Syntax

- `/gamerule`: lists every rule and its value.
- `/gamerule <rule>`: shows a rule's value.
- `/gamerule <rule> <value>`: changes it.

Yes/no rules take `true` or `false` (`on` and `off` work too). `on_death` takes `drop`, `tomb` or `keep`; `durability` takes `break` or `keep`; `needs_rate` a percentage from 10 to 1000; `item_lifetime` a number of seconds (0: forever) or `default` (the usual time).

## Examples

- `/gamerule on_death keep`: everything is kept at death.
- `/gamerule hunger false`: no more hunger.
- `/gamerule item_lifetime 0`: items on the ground never vanish.
- `/gamerule monsters false`: no monster appears or attacks first any more; those already there stay.
- `/gamerule wild_danger 0`: as many monsters everywhere, even far from homes (100: normal, 200 at most).
- `/gamerule creature_spawning false`: no creature appears by itself any more.
- `/gamerule creatures_change_blocks false`: animals graze without harming the grass.
- `/gamerule monsters_break_doors never`: zombies never break doors (`hard`: when `wild_danger` is above 100; `always`: always).
- `/gamerule explosions_break_blocks false`: explosions hurt but break nothing. Those of creatures also need `creatures_change_blocks`.
- `/gamerule companion_limit 5`: five companions at once (0 to 8, or `default`).
- `/gamerule companion_death die`: a beaten companion dies (`rest`: it rests).
- `/gamerule discover_recipes false`: every recipe is known.

## Behaviour

Run by the server, only where commands are allowed. The change is saved with the world and applies at once. Using a cheating command marks the world (a small icon in the world list), without blocking anything.

## Discovery in game

`/help gamerule` recalls the syntax; Tab completes rule names, then their values.
