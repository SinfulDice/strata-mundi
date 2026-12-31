game-title = Strata Mundi
ui-menu-help = <key:MenuConfirm>: select    <key:MenuBack>: back
ui-ok = OK
ui-back = Back
ui-cancel = Cancel
ui-on = on
ui-off = off

ui-title-play = Play
ui-title-options = Options
ui-title-quit = Quit

ui-worlds-title = Worlds
ui-worlds-play = Play
ui-worlds-create = New
ui-worlds-delete = Delete
ui-worlds-empty = No world yet: create one!
ui-world-detail = { $date } - { $mode } - { $time }
ui-world-too-old = Made by an older version of the game
ui-world-too-new = Made by a newer version of the game
ui-world-broken = World description unreadable
ui-play-time-minutes = { $minutes } min
ui-play-time-hours = { $hours } h { $minutes }
ui-mode-creative = Creative

ui-new-world-title = New world
ui-new-world-default-name = New world
ui-new-world-name = World name
ui-new-world-seed = Seed
ui-new-world-seed-random = (empty: random)
ui-new-world-border = World border (blocks from the centre)
ui-new-world-mode = Game mode: { $mode }
ui-new-world-fluids = Liquids: { $flow ->
        [on] flowing
       *[off] frozen
    }
ui-new-world-day-cycle = Day and night: { $cycle ->
        [on] on
       *[off] stopped
    }
ui-new-world-fire = Fire: { $fire ->
        [all] spreads, destroys
        [spread] spreads only
        [destroy] destroys only
       *[off] contained
    }
ui-new-world-creature-spawning = Creatures: { $on ->
        [on] they appear
       *[off] none
    }
ui-new-world-companion-limit = Companions: { $limit ->
        [default] { $normal } (normal)
        [0] none
       *[other] { $limit }
    }
ui-new-world-companions = Beaten companion: { $rests ->
        [on] rests
       *[off] dies
    }
ui-new-world-monsters = Monsters: { $monsters ->
        [off] none
        [even] the same all over
        [fierce] terrible nights
       *[wild] dangerous nights
    }
ui-new-world-monster-doors = Broken doors: { $doors ->
        [never] never
        [always] always
       *[hard] in terrible nights
    }
ui-new-world-explosions = Craters: { $break ->
        [on] yes
       *[off] no
    }
ui-new-world-creature-blocks = The grass gets eaten: { $allowed ->
        [on] yes
       *[off] no
    }
ui-new-world-structure = Structural integrity: { $on ->
        [on] on
       *[off] off
    }
ui-new-world-recipes = Recipes: { $discover ->
        [on] to discover
       *[off] all known
    }
ui-new-world-durability = Worn items: { $keep ->
        [on] kept for repair
       *[off] break
    }
ui-new-world-gear-mobility = Gear moves: { $allowed ->
        [on] on
       *[off] off
    }
ui-new-world-magnets = Magnets: { $allowed ->
        [on] on
       *[off] off
    }
ui-new-world-on-death = On death: { $mode ->
        [tomb] gravestone
        [keep] keep all
       *[drop] drop all
    }
ui-new-world-hardcore = Hardcore: { $on ->
        [on] yes
       *[off] no
    }
ui-new-world-create = Create

ui-delete-question = Delete "{ $name }"?
ui-delete-warning = Backups are kept.
ui-delete-confirm = Delete

ui-error-incompatible = This world comes from an incompatible version.
ui-error-unavailable = This world cannot be opened (see the log).

ui-pause-title = Paused
ui-pause-resume = Resume
ui-pause-options = Options
ui-pause-save-quit = Save and quit

ui-options-title = Options
ui-scale-auto = auto

ui-editor-title = HUD layout
ui-editor-help-select = <key:Attack>: pick
ui-editor-help-move = Arrows, drag: move
ui-editor-reset = Default
ui-editor-done = Done
ui-editor-sample = Stone

ui-key-erase = <-
ui-key-shift = Aa
ui-key-space = [ ]
ui-key-done = OK

ui-inventory-title = Creative inventory
ui-search = Search…
ui-inventory-help = <key:Attack>, <key:MenuConfirm> or 1-9: to the hotbar
ui-tab-all = All

key-escape = Esc
key-space = Space
key-enter = Enter
key-backspace = Backspace
key-tab = Tab
key-shift = Shift
key-ctrl = Ctrl
key-alt = Alt
key-up = Up
key-down = Down
key-left = Left
key-right = Right
key-other = ?
key-mouse-left = Click
key-mouse-right = Right click
key-mouse-middle = Middle click
key-mouse-other = Mouse
pad-south = B
pad-east = A
pad-north = X
pad-west = Y
pad-l1 = L
pad-r1 = R
pad-l2 = ZL
pad-r2 = ZR
pad-select = Select
pad-start = Start
pad-left-stick = L3
pad-right-stick = R3
pad-up = Up
pad-down = Down
pad-left = Left
pad-right = Right
ui-error-broken = This world's description cannot be read.
ui-version = v{ $version }
ui-scale-times = ×{ $scale }
ui-crash-message = The game stopped abruptly last time.
ui-crash-detail = The report is in the crash-reports folder.
ui-crash-report = Report this crash
ui-crash-ignore = Don't report
ui-update-available = New version { $version } available on GitHub
ui-settings-unreadable = Some settings could not be read: defaults are used, the original is kept beside them (settings.toml.bad).
ui-reload-failed = Resources not reloaded: see the log.
ui-reload-blocks-changed = Blocks or items changed: restart the game.
hud-dismount = <key:Sneak>: get off

# Riding a creature
mount-wild = Not tamed yet: it carries nobody
mount-no-room = No room to get on here
mount-bare = Nothing to sit on: it needs { $place }
mount-knows-speed = You now know how fast it goes
mount-knows-jump = You now know how high it jumps
ui-mount-harness = Harness
ui-mount-unknown = ?
ui-mount-speed = Speed: { $value } blocks/s
ui-mount-jump = Jump: { $value } blocks
ui-mount-health = Health: { $value }
harness-place-strata-saddle = The saddle goes here
harness-place-strata-barding = Horse armour goes here
harness-place-strata-saddlebags = Saddlebags go here
harness-need-strata-saddle = a saddle
harness-need-strata-barding = horse armour
harness-need-strata-saddlebags = saddlebags

world-type-strata-normal = Normal
world-type-strata-flat = Flat
world-type-strata-amplified = Amplified
world-type-strata-single_biome = Single biome
world-type-strata-archipelago = Archipelago
world-code-malformed = This code is damaged or is not a world code.
world-code-future = This code comes from a newer version of the game.
world-settings-unknown-type = Unknown world type: { $id } (missing content pack?).
world-settings-unknown-biome = Unknown biome: { $id }.
world-settings-unknown-block = Unknown block: { $id }.
world-settings-no-layers = A flat world needs at least one layer.

ui-new-world-customize = Customize generation…
ui-gen-title = World generation
ui-gen-type = Type: { $type }
ui-gen-tab-general = Settings
ui-gen-tab-layers = Layers
ui-gen-tab-biome = Biome
ui-gen-tab-code = Code
ui-gen-biome-size = Biomes: { $value }
ui-gen-sea-level = Sea level: { $value }
ui-gen-caves = Caves: { $value }
ui-gen-ores = Ores: { $value }
ui-gen-percent = { $value }%
ui-gen-default = { $value } (normal)
ui-gen-general-help = <key:MenuLeft> <key:MenuRight>: adjust
ui-gen-thickness = × { $count }
ui-gen-block = Block: { $block }
ui-gen-layer-thickness = Thickness: { $count }
ui-gen-layer-add = Add
ui-gen-layer-remove = Remove
ui-gen-layer-up = Up
ui-gen-layer-down = Down
ui-gen-code-current = Code of these settings:
ui-gen-copy = Copy
ui-gen-code-paste = Paste or type a code:
ui-gen-code-placeholder = S1-…
ui-gen-paste = Paste
ui-gen-apply = Apply
ui-gen-code-applied = Code applied.
ui-gen-preview-off = Preview off
ui-gen-preview-busy = Drawing…
ui-gen-preview-legend = 2 km across
ui-gen-help = <key:HotbarPrevious> <key:HotbarNext>: tabs
ui-gen-done = Done
ui-gen-preview-failed = Map failed (see the log)
ui-gen-copied = Code copied.
ui-gen-no-clipboard = Clipboard unavailable: copy the code by hand.
decimal-separator = .
hud-hammer-area = Hammer area: { $width }×{ $height } (<key:HammerArea>)
hud-reach = Reach: { $left } / { $span }
hud-reach-falls = Would fall!
hud-reach-rests = Will stay, holding nothing
