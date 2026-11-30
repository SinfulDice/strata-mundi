## Description

`/xp` gives, takes or sets the player's experience, in points or in levels.

## Syntax

`/xp add <n> [levels|points]`, `/xp set <n> [levels|points]`, `/xp query`
- `add` adds `n` (a negative number takes away); `set` sets the value.
- `levels` counts in levels, `points` (or nothing) in points.
- `query` (or nothing): shows the level and the points.

## Examples

- `/xp add 30 levels`: enough to try every upgrade of the anvil.
- `/xp set 0`: start again from nothing.

## Behaviour

Run by the server, where cheating commands are allowed. Adding levels keeps the share of the bar already filled.

## Discovering it in game

`/help xp` recalls the syntax; Tab completes `add`, `set`, `query`, then `levels` and `points`.
