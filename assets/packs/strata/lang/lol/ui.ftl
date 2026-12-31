game-title = Strata Mundi
ui-menu-help = <key:MenuConfirm>: PIK    <key:MenuBack>: GO BAK
ui-ok = OK
ui-back = GO BAK
ui-cancel = NOPE
ui-on = YUS
ui-off = NOPE

ui-title-play = PLAI
ui-title-options = OPSHUNZ
ui-title-quit = BAI BAI

ui-worlds-title = WURLDZ
ui-worlds-play = PLAI
ui-worlds-create = NU WUN
ui-worlds-delete = DELEET
ui-worlds-empty = NO WURLDZ YET, MAEK WUN!
ui-world-detail = { $date } - { $mode } - { $time }
ui-world-too-old = MADE BY OLDR GAEM, CANT HAZ
ui-world-too-new = MADE BY NEWR GAEM, CANT HAZ
ui-world-broken = WURLD IZ BROKD
ui-play-time-minutes = { $minutes } MINZ
ui-play-time-hours = { $hours } HRZ { $minutes }
ui-mode-creative = CRAYTIV

ui-new-world-title = NU WURLD
ui-new-world-default-name = MAH WURLD
ui-new-world-name = WURLD NAEM
ui-new-world-seed = SEED
ui-new-world-seed-random = (NUTHIN: RANDUM)
ui-new-world-border = WURLD EDGE (BLOKZ FROM MIDDL)
ui-new-world-mode = GAEM MOAD: { $mode }
ui-new-world-fluids = WATR AN LAVA: { $flow ->
        [on] GOEZ SPLOOSH
       *[off] STUK IN PLAIS
    }
ui-new-world-day-cycle = DAI AN NITE: { $cycle ->
        [on] YES PLZ
       *[off] TIEM IZ STUCK
    }
ui-new-world-fire = HOT FIRE: { $fire ->
        [all] SPREDZ N NOMZ
        [spread] SPREDZ
        [destroy] NOMZ
       *[off] STAYZ PUT
    }
ui-new-world-creature-spawning = CRITTERZ: { $on ->
        [on] DEY COME
       *[off] NONE
    }
ui-new-world-companion-limit = FRENZ: { $limit ->
        [default] { $normal } (NORMUL)
        [0] NOPE
       *[other] { $limit }
    }
ui-new-world-companions = BEATEN FREN: { $rests ->
        [on] NAPZ
       *[off] DIEZ :(
    }
ui-new-world-monsters = MONSTRZ: { $monsters ->
        [off] NOPE
        [even] SAEM EVRYWER
        [fierce] SUPR SCARY NITEZ
       *[wild] SCARY NITEZ
    }
ui-new-world-monster-doors = BROKD DOORZ: { $doors ->
        [never] NEVR
        [always] ALWAYZ
       *[hard] SCARY NITEZ
    }
ui-new-world-explosions = BOOM HOLEZ: { $break ->
        [on] YA
       *[off] NOPE
    }
ui-new-world-creature-blocks = CRITTERZ NOM GRASS: { $allowed ->
        [on] YUS
       *[off] NOPE
    }
ui-new-world-structure = BLOKZ FALL DOWN: { $on ->
        [on] YUS
       *[off] NOPE
    }
ui-new-world-recipes = HOW 2 MAEK: { $discover ->
        [on] FIND URSELF
       *[off] KNOW ALL
    }
ui-new-world-durability = OLD STUFFZ: { $keep ->
        [on] KEEP 4 FIXIN
       *[off] GO BREAKZ
    }
ui-new-world-gear-mobility = JUMPY BOOTZ: { $allowed ->
        [on] YUS
       *[off] NOPE
    }
ui-new-world-magnets = MAGNETZ: { $allowed ->
        [on] YESH
       *[off] NOPE
    }
ui-new-world-on-death = WEN DED: { $mode ->
        [tomb] SLEEPY ROCK
        [keep] KEEP ALL
       *[drop] DROP ALL
    }
ui-new-world-hardcore = HARDCOR: { $on ->
        [on] YESH
       *[off] NOPE
    }
ui-new-world-create = MAEK IT

ui-delete-question = DELEET "{ $name }"? RLY?
ui-delete-warning = BAKUPZ STAY, NO WORRY.
ui-delete-confirm = DELEET

ui-error-incompatible = DIS WURLD FROM WRONG GAEM VERSHUN.
ui-error-unavailable = CANT OPEN DIS WURLD (LOOK IN TEH LOG).

ui-pause-title = PAWS
ui-pause-resume = KEEP PLAYIN
ui-pause-options = OPSHUNZ
ui-pause-save-quit = SAEV AN BAI

ui-options-title = OPSHUNZ
ui-scale-auto = AUTO

ui-editor-title = HUD MOOVR
ui-editor-help-select = <key:Attack>: PIK
ui-editor-help-move = ARROWZ, DRAG: MOOV
ui-editor-reset = LIEK BEFOR
ui-editor-done = DUN
ui-editor-sample = ROCK

ui-key-erase = <-
ui-key-shift = Aa
ui-key-space = [ ]
ui-key-done = OK

ui-inventory-title = MAGIC STUFF BOX
ui-search = FIND STUFFZ…
ui-inventory-help = <key:Attack>, <key:MenuConfirm> OR 1-9: IN TEH BAR
ui-tab-all = ALL TEH STUFFZ

key-escape = ESC
key-space = SPAYS
key-enter = ENTR
key-backspace = BAKSPAYS
key-tab = TAB
key-shift = SHIFT
key-ctrl = CTRL
key-alt = ALT
key-up = UP
key-down = DOWN
key-left = LEFT
key-right = RITE
key-other = ?
key-mouse-left = CLIK
key-mouse-right = RITE CLIK
key-mouse-middle = MIDDL CLIK
key-mouse-other = MOUSE
pad-south = B
pad-east = A
pad-north = X
pad-west = Y
pad-l1 = L
pad-r1 = R
pad-l2 = ZL
pad-r2 = ZR
pad-select = SELECT
pad-start = START
pad-left-stick = L3
pad-right-stick = R3
pad-up = UP
pad-down = DOWN
pad-left = LEFT
pad-right = RITE
ui-error-broken = WURLD PAPERZ IZ BROKD.
ui-version = v{ $version }
ui-scale-times = ×{ $scale }
ui-crash-message = OH NOES, TEH GAEM FALLED OVR LAST TIEM.
ui-crash-detail = TEH REPORT IZ IN CRASH-REPORTS.
ui-crash-report = TELL TEH HOOMANS
ui-crash-ignore = NVM
ui-update-available = NEW GAEM { $version } ON GITHUB, KTHX
ui-settings-unreadable = SETTINGZ BROKEN: SUM R DEFAULT NAO. OLD FILE SAFE IN settings.toml.bad.
ui-reload-failed = NO RELOAD, CHECK TEH LOG.
ui-reload-blocks-changed = BLOKZ CHANGED, RESTART PLZ.
hud-dismount = <key:Sneak>: GIT OFF

# Riding a creature
mount-wild = NOT UR FREN YET, NO RIDEZ
mount-no-room = CEILING CAT IZ 2 LOW 4 RIDEZ
mount-bare = NO SEAT 4 UR BUTT: NEEDZ { $place }
mount-knows-speed = NAO U KNOE HOW FAST IT GOEZ
mount-knows-jump = NAO U KNOE HOW HIGH IT JUMPZ
ui-mount-harness = NEIGH NEIGH STUFFZ
ui-mount-unknown = ?
ui-mount-speed = ZOOM: { $value } BLOKZ/S
ui-mount-jump = HOP: { $value } BLOKZ
ui-mount-health = HELTH: { $value }
harness-place-strata-saddle = SEAT GOEZ HEER
harness-place-strata-barding = ARMUR GOEZ HEER
harness-place-strata-saddlebags = BAGZ GO HEER
harness-need-strata-saddle = SEAT
harness-need-strata-barding = ARMUR
harness-need-strata-saddlebags = BAGZ

world-type-strata-normal = NORMUL
world-type-strata-flat = FLAT LIEK PANCAEK
world-type-strata-amplified = SUPER BUMPY
world-type-strata-single_biome = WUN BIOME ONLY
world-type-strata-archipelago = LOTZ OF ILANDZ
world-code-malformed = DIS CODE IZ BROKED OR NOT A WURLD CODE.
world-code-future = DIS CODE IZ FROM TEH FUCHUR. UPDATE PLZ.
world-settings-unknown-type = WAT WURLD TYPE IZ { $id }? (PAK MISSIN?)
world-settings-unknown-biome = WAT BIOME IZ { $id }?
world-settings-unknown-block = WAT BLOK IZ { $id }?
world-settings-no-layers = FLAT WURLD NEEDZ AT LEEST WUN LAYR.

ui-new-world-customize = TWEEK TEH WURLD…
ui-gen-title = WURLD MAKIN
ui-gen-type = KIND: { $type }
ui-gen-tab-general = KNOBZ
ui-gen-tab-layers = LAYRZ
ui-gen-tab-biome = BIOME
ui-gen-tab-code = CODE
ui-gen-biome-size = BIOMEZ: { $value }
ui-gen-sea-level = WATR LEVL: { $value }
ui-gen-caves = HOLEZ: { $value }
ui-gen-ores = SHINIEZ: { $value }
ui-gen-percent = { $value }%
ui-gen-default = { $value } (NORMUL)
ui-gen-general-help = <key:MenuLeft> <key:MenuRight>: TWEEK
ui-gen-thickness = × { $count }
ui-gen-block = BLOK: { $block }
ui-gen-layer-thickness = THIKNES: { $count }
ui-gen-layer-add = MOAR
ui-gen-layer-remove = LES
ui-gen-layer-up = UP
ui-gen-layer-down = DOWN
ui-gen-code-current = CODE OV DIS WURLD:
ui-gen-copy = COPEE
ui-gen-code-paste = PASTE OR TAIP CODE:
ui-gen-code-placeholder = S1-…
ui-gen-paste = PASTE
ui-gen-apply = DO IT
ui-gen-code-applied = CODE DUN.
ui-gen-preview-off = NO PEEK
ui-gen-preview-busy = DRAWIN…
ui-gen-preview-legend = 2 KM WIDE
ui-gen-help = <key:HotbarPrevious> <key:HotbarNext>: TABZ
ui-gen-done = DUN
ui-gen-preview-failed = MAP BROKED (SEE TEH LOG)
ui-gen-copied = CODE COPEED.
ui-gen-no-clipboard = NO CLIPBORD: WRITE TEH CODE BY PAW.
decimal-separator = .
hud-hammer-area = BONK SIZE: { $width }×{ $height } (<key:HammerArea>)
hud-reach = REECH: { $left } / { $span }
hud-reach-falls = WUD FALL DOWN!!
hud-reach-rests = STAYZ BUT HOLDZ NOTHIN
