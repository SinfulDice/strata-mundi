# Survival gauges (v0.3, milestone 8)
item-strata-berries = Berries
item-strata-apple = Apple
item-strata-baked_apple = Baked Apple
item-strata-roasted_mushroom = Roasted Mushroom
item-strata-bowl = Bowl
item-strata-mushroom_stew = Mushroom Stew
item-strata-glass_bottle = Glass Bottle
item-strata-water_bottle = Bottle of Water
item-strata-salt_water_bottle = Bottle of Salt Water
item-strata-waterskin = Leather Waterskin
item-strata-waterskin_of_water = Waterskin of Water
item-strata-waterskin_of_salt_water = Waterskin of Salt Water
item-strata-bandage = Bandage
item-strata-medical_kit = Medical Kit
category-strata-food = Food
category-strata-care = Care
item-stat-strata-fire_resistance = % fire resistance
effect-strata-bleeding = Bleeding
effect-strata-healing = Regeneration
effect-strata-burning = Burning
damage-strata-fall = Fall
damage-strata-drowning = Drowning
damage-strata-suffocation = Suffocation
damage-strata-starvation = Hunger
damage-strata-dehydration = Thirst
damage-strata-lava = Lava
damage-strata-fire = Fire
damage-strata-bleeding = Bleeding
damage-strata-burning = Burning
survival-food-line = Feeds { $food } (saturation { $saturation })
survival-thirst-line = Quenches { $thirst }
survival-salty-line = Makes thirsty ({ $thirst }): boil it in a furnace or a smoker
survival-effect-line = Gives: { $effect } ({ $seconds } s)
survival-cure-line = Stops: { $effect }
survival-sips-line = { $sips } sips
survival-fill-line = Fills at a water source (salty by the sea)
hud-effect = { $effect } { $seconds } s
hud-effects-sample = Regeneration 6 s
subtitle-eating = Someone eats
subtitle-drinking = Someone drinks
subtitle-bandaging = Bandage wound round
subtitle-hurt = Ouch
ui-new-world-hunger = Hunger: { $on ->
        [on] on
       *[off] off
    }
ui-new-world-thirst = Thirst: { $on ->
        [on] on
       *[off] off
    }
ui-new-world-stamina = Stamina: { $on ->
        [on] on
       *[off] off
    }
ui-new-world-survival-rate = Needs: { $rate } %
option-hurt-shake = Shake when hurt
option-hurt-shake-help = The view trembles for a moment at each hit (off with "Reduce camera effects").
option-hurt-flash = Red flash when hurt
option-hurt-flash-help = The screen turns red for a moment at each hit.
option-show-mana = Empty mana bar
option-show-mana-help = Show the mana bar before magic arrives.
hud-effect-separator = {", "}
ui-percent = { $value } %
# Temperature (v0.3, milestone 8)
damage-strata-freezing = Freezing
damage-strata-overheating = Heatstroke
item-stat-strata-heat_insulation = heat insulation
item-stat-strata-cold_resistance = % freezing resistance
temperature-zone-freezing = Freezing
temperature-zone-cold = Cold
temperature-zone-comfortable = Pleasant
temperature-zone-hot = Hot
temperature-zone-scorching = Scorching
hud-temperature = { $zone } { $degrees } °C
hud-temperature-wet = Wet
hud-temperature-hint-freezing = You are freezing and losing health: a fire, a shelter or wool, quick!
hud-temperature-hint-cold = It is cold: you slow down and get hungry faster. Fire, shelter or wool help.
hud-temperature-hint-hot = It is hot: you get thirsty faster and tire sooner. Find shade or water.
hud-temperature-hint-scorching = The heat hurts: get away from the fire, into the shade or the water!
hud-temperature-hint-comfortable = The temperature is pleasant.
ui-new-world-temperature = Temperature: { $on ->
        [on] on
       *[off] off
    }
option-temperature-edges = Frost and heat at the edges
option-temperature-edges-help = The edges of the screen frost over when you are cold and glow when you are hot.
# Effects and curses (v0.4, milestone 11)
effect-strata-bleeding-about = You lose a point of health every two seconds. A bandage stops it.
effect-strata-healing-about = Your health comes back little by little.
effect-strata-burning-about = You lose a point of health every second. Jump into water.
effect-strata-poison = Poison
effect-strata-poison-about = You lose health, but never the last point. Milk or a medical kit stops it.
effect-strata-frozen = Frost
effect-strata-frozen-about = You move at half the pace. Fire melts the frost.
effect-strata-slowness = Slowness
effect-strata-slowness-about = Your legs are heavy.
effect-strata-stunned = Stunned
effect-strata-stunned-about = Seeing stars: no moving and no acting for a moment.
effect-strata-rooted = Rooted
effect-strata-rooted-about = Your feet are stuck. Your hands are not.
effect-strata-afraid = Fear
effect-strata-afraid-about = You cannot strike anyone.
effect-strata-asleep = Asleep
effect-strata-asleep-about = You sleep on your feet. The first blow wakes you.
effect-strata-steadfast = Steadfast
effect-strata-steadfast-about = No stun, fear or sleep takes hold of you for now.
effect-strata-haste = Haste
effect-strata-haste-about = You move faster.
effect-strata-shielded = Shield
effect-strata-shielded-about = Takes the next blows for you.
effect-strata-invisible = Invisibility
effect-strata-invisible-about = You are only noticed from up close, unless already followed.
effect-strata-grave_chill = Chill of the grave
effect-strata-grave_chill-about = Curse. Your legs go numb. Warm up by a fire for a while.
effect-strata-weary = Weariness
effect-strata-weary-about = Curse. You heal half as fast. Sleep a night.
effect-strata-clinging_spores = Clinging spores
effect-strata-clinging_spores-about = Curse. You are noticed from farther away. Take a bath.
damage-strata-poison = Poison
curse-struck = Curse: { $effect }. Its remedy is in the inventory.
curse-lifted = { $effect }: lifted.
hud-curse = { $effect }
ui-inventory-effects = Effects
