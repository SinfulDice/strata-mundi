## Description

`/summon` makes a creature appear: handy to try a fight, a pen or a farm.

## Syntax

`/summon <creature> [x y z]`: the identifier of a species, then the place. Without one, it appears at your feet. `~` is your own position, `~4` four blocks further.

## Examples

- `/summon cow`
- `/summon zombie ~5 ~ ~`

## Behaviour

Run by the server, where cheating commands are allowed. A creature put in an area not loaded yet waits there for you. The command is refused outside the world, or when too many creatures are already around.

## Discovery in game

`/help summon` recalls the syntax; Tab completes the species, those of the packs included.
