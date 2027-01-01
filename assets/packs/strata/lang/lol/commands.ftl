command-empty = TYPE A COMMANDZ (/help 4 LIST).
command-usage = HOW 2 USE: { $usage }
command-unknown = WUT IZ { $name }? (/help 4 LIST)
command-needs-world = NEEDZ A WORLD 4 DAT.
command-cinematic-unknown = NO SUCH MOOVEE.
command-tp-done = ZOOPED 2 { $x } { $y } { $z }.
command-give-done = { $count } × { $item } IN UR STUFFZ. U WELCOME.
command-give-unknown = WUT IZ { $item }?
command-time-now = TIEM: { $ticks } OF { $length } (DAI { $day }).
command-daycycle-now = DAI AN NITE: { $cycle ->
        [on] TIEM GOEZ ON
       *[off] TIEM IZ STUCK
    }.
command-fire-now = HOT FIRE: { $spread ->
        [on] GOEZ EVRYWHER
       *[off] STAYZ PUT
    }, { $destroy ->
        [on] NOMZ WUT BURNZ
       *[off] NOMZ NOTHIN
    }.
command-seed-is = SEED: { $seed }
command-fluids-now = WATR AN LAVA: { $flow ->
        [on] GOEZ SPLOOSH
       *[off] STUK IN PLAIS
    }, { $budget } UPDAETZ PER TICK MAX.
command-fluids-budget = BUDGIT IZ 1 TO { $max } UPDAETZ PER TICK.
command-help-usage = /help [command]
command-help-help = LISTZ ALL TEH COMMANDZ.
command-tp-usage = /tp <x> <y> <z>  (~ = WER U R)
command-tp-help = ZOOPZ U (~5 = 5 BLOKZ MOAR).
command-give-usage = /give <item> [HOW MANY]
command-give-help = GIVEZ STUFFZ (TOO MUCH FALLZ ON TEH FLOOR).
command-gamemode-usage = /gamemode <survival|creative|adventure|spectator>
command-gamemode-help = CHANGEZ TEH GAEM MODE.
command-time-usage = /time <set|add|query> [value]
command-time-help = SETZ TEH TIEM: set GOEZ 2 NEXT day, noon, night, midnight OR TICKZ; add SKIPZ DAT MANY TICKZ.
command-seed-usage = /seed
command-seed-help = SHOWZ TEH WORLD SEED.
command-fluids-usage = /fluids [on|off|query|<budget>]
command-fluids-help = MAEKZ WATR AN LAVA GO SPLOOSH OR STOP; A NUMBR SETZ HOW MANY UPDAETZ PER TICK, SHARD WIF FIER (1 FIER STEP IZ 3).
command-daycycle-usage = /daycycle [on|off|query]
command-daycycle-help = MAEKZ TIEM GO OR STOP.
command-fire-usage = /fire [spread|destroy] [on|off] OR /fire query
command-fire-help = LETZ HOT FIRE GO EVRYWHER OR NOT, AN NOM BLOKZ OR NOT.
command-cinematic-usage = /cinematic <id>
command-cinematic-help = PLAYZ A MOOVEE.
ui-console-placeholder = TYPE A COMMANDZ…
ui-console-help = <key:Complete>: FINISH 4 ME
command-not-allowed = NO CHEATZ IN DIS WURLD.
command-xp-now = LEVL { $level } ({ $points } SHINY POINTZ).
command-xp-usage = /xp add|set <n> [levels|points] OR /xp query
command-xp-help = GIVZ OR TAEKS OR SETZ SHINY POINTZ (OR LEVLZ).
command-kit-done = U GOTZ TEH "{ $names }" STUFFZ. SO FANCY.
loadout-strata-start = TINY KITTEH
loadout-strata-iron = IRUN
loadout-strata-diamond = SHINY DIAMUND
command-kit-unknown = WUT IZ { $kit }? I HAZ: { $kits }
command-kit-usage = /kit <STAGE>
command-kit-help = GIVEZ ALL TEH STUFFZ OV A STAGE (TOO MUCH FALLZ ON TEH FLOOR).
command-know-all = KITTEH KNOWZ EVRYFING NAO: { $recipes } MOAR RECIPEEZ AN { $items } MOAR STUFFZ.
command-know-usage = /know all
command-know-help = SHOWZ ALL TEH RECIPEEZ AN ALL TEH NUMBRZ.
command-summon-done = { $names } IZ HERE NAO.
command-summon-unknown = WUT IZ { $species }?
command-summon-refused = NOPE. OUTSIDE TEH WURLD OR 2 MANY CRITTERZ.
command-summon-usage = /summon <CRITTER> [x y z]
command-summon-help = MAEKZ A CRITTER, AT UR PAWZ OR OVER THERE.
command-goto-done = CRITTERZ DAT LISTENZ: { $count }.
command-goto-outside = NOPE: dat place iz outside teh wurld.
command-goto-usage = /goto me | away | stop | <x y z>
command-goto-help = MAEKZ CRITTERZ COME, GO WAY OR WALK SUMWHERE. U WATCH DEM FIND TEH WAY.
command-effect-given = U GOTZ { $effect }.
command-effect-cleared = ALL GONE.
command-effect-ended = { $effect }: BAI.
command-effect-absent = NOT DER.
command-effect-unknown = WUT IZ { $effect }?
command-effect-refused = NOPE. CREATIV, OR KRITTER NO CAREZ, OR HAZ BETTR WUN.
command-effect-nobody = NO KRITTER NEER.
command-effect-usage = /effect <give|clear> <me|near> [THING] [SECONDZ] [STRONK]
command-effect-help = PUTZ THING ON U OR ON TEH NEER KRITTER. OR TAEKZ IT OFF.
