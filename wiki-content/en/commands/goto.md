## Description

`/goto` sends the creatures around you somewhere, up to 48 blocks away: handy to watch how they find their way, or to try a pen.

## Syntax

- `/goto me`: they come to you and follow you.
- `/goto away`: they move away from where you are.
- `/goto <x y z>`: they go to that place. `~` is your own position, `~4` four blocks further.
- `/goto stop`: they stop there and go back to their lives. Until then, they only obey.

## Examples

- `/goto me`
- `/goto ~20 ~ ~`

## Behaviour

Run by the server, where cheating commands are allowed. Creatures walk, swim or fly according to their species, go around obstacles and avoid lava and fire. When the place is out of reach, they get as near as they can.

## Discovery in game

`/help goto` recalls the syntax; Tab completes the possible choices.
