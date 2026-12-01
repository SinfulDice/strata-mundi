## Description

`/gamerule` reads or changes the **world rules** chosen when it was created: hunger, thirst, stamina, temperature, fall damage, how fast hunger and thirst go down, what becomes of the belongings at death (here and outside Terra), hardcore (read only: chosen at creation), monsters, storage magnets, how long items stay on the ground, knowledge to discover (recipes, statistics, spells, bestiary, history), equipment mobility, worn-out items, day/night cycle, liquids and fire.

## Syntax

- `/gamerule`: lists every rule and its value.
- `/gamerule <rule>`: shows a rule's value.
- `/gamerule <rule> <value>`: changes it.

Yes/no rules take `true` or `false` (`on` and `off` work too). `on_death` takes `drop`, `tomb` or `keep`; `away_death` takes `drop` or `tomb`; `durability` takes `break` or `keep`; `needs_rate` a percentage from 10 to 1000; `item_lifetime` a number of seconds (0: forever) or `default` (the usual time).

## Examples

- `/gamerule on_death keep`: everything is kept at death.
- `/gamerule hunger false`: no more hunger.
- `/gamerule item_lifetime 0`: items on the ground never vanish.
- `/gamerule discover_recipes false`: every recipe is known.

## Behaviour

Run by the server, only where commands are allowed. The change is saved with the world and applies at once. Using a cheating command marks the world (a small icon in the world list), without blocking anything.

## Discovery in game

`/help gamerule` recalls the syntax; Tab completes rule names, then their values.
