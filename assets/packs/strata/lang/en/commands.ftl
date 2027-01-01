command-empty = Type a command (/help for the list).
command-usage = Usage: { $usage }
command-unknown = Unknown command: { $name } (/help for the list).
command-needs-world = This command works inside a world.
command-cinematic-unknown = Unknown cinematic.
command-tp-done = Teleported to { $x } { $y } { $z }.
command-give-done = { $count } × { $item } in the inventory.
command-give-unknown = Unknown item: { $item }
command-time-now = Time: { $ticks } out of { $length } (day { $day }).
command-daycycle-now = Day and night: { $cycle ->
        [on] time goes on
       *[off] time stands still
    }.
command-fire-now = Fire: { $spread ->
        [on] spreads
       *[off] does not spread
    }, { $destroy ->
        [on] destroys what burns
       *[off] destroys nothing
    }.
command-seed-is = Seed: { $seed }
command-fluids-now = Liquids: { $flow ->
        [on] flowing
       *[off] frozen
    }, { $budget } updates per tick at most.
command-fluids-budget = The budget goes from 1 to { $max } updates per tick.
command-help-usage = /help [command]
command-help-help = Lists the commands, or details one.
command-tp-usage = /tp <x> <y> <z>  (~ = your position)
command-tp-help = Teleports (~5 = 5 blocks further).
command-give-usage = /give <item> [count]
command-give-help = Gives items (what does not fit falls to the ground).
command-gamemode-usage = /gamemode <survival|creative|adventure|spectator>
command-gamemode-help = Changes the game mode.
command-time-usage = /time <set|add|query> [value]
command-time-help = Sets the time: set goes on to the next day, noon, night, midnight or tick count; add moves on by that many ticks.
command-seed-usage = /seed
command-seed-help = Shows the world seed.
command-fluids-usage = /fluids [on|off|query|<budget>]
command-fluids-help = Lets water and lava flow or freezes them; a number sets the updates per tick, shared with fire (a fire step counts as three).
command-daycycle-usage = /daycycle [on|off|query]
command-daycycle-help = Lets the time of day go on or stops it.
command-fire-usage = /fire [spread|destroy] [on|off] or /fire query
command-fire-help = Lets fire spread or not, and destroy what burns or not.
command-cinematic-usage = /cinematic <id>
command-cinematic-help = Plays a cinematic from the packs.
ui-console-placeholder = Type a command…
ui-console-help = <key:Complete>: complete
command-not-allowed = Cheating commands are off in this world.
command-xp-now = Level { $level } ({ $points } experience points).
command-xp-usage = /xp add|set <n> [levels|points] or /xp query
command-xp-help = Gives, takes or sets experience (in points, or in levels).
command-kit-done = "{ $names }" equipment given.
loadout-strata-start = Start
loadout-strata-iron = Iron
loadout-strata-diamond = Diamond
command-kit-unknown = Unknown stage: { $kit }. Stages: { $kits }
command-kit-usage = /kit <stage>
command-kit-help = Gives the equipment of a stage of the game (what does not fit falls to the ground).
command-know-all = Everything is known: { $recipes } more recipes and { $items } more items.
command-know-usage = /know all
command-know-help = Reveals every recipe and every statistic.
command-summon-done = { $names }: summoned.
command-summon-unknown = Unknown creature: { $species }
command-summon-refused = Not here: out of the world, or too many creatures.
command-summon-usage = /summon <creature> [x y z]
command-summon-help = Makes a creature appear, at your feet or at the given place.
command-goto-done = Creatures obeying: { $count }.
command-goto-outside = Impossible: that place is outside the world.
command-goto-usage = /goto me | away | stop | <x y z>
command-goto-help = Sends the creatures nearby to you, away from you or to a place, to watch them find their way.
command-effect-given = Effect given: { $effect }.
command-effect-cleared = No effect is left.
command-effect-ended = { $effect }: over.
command-effect-absent = That effect is not there.
command-effect-unknown = Unknown effect: { $effect }
command-effect-refused = No hold here: creative mode, species that does not feel it, or a stronger one already there.
command-effect-nobody = No creature within 16 blocks.
command-effect-usage = /effect <give|clear> <me|near> [effect] [seconds] [strength]
command-effect-help = Gives or takes away an effect, on you or on the nearest creature.
