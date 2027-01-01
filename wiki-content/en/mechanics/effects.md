## Principle

An **effect** lasts a while on a body, yours or that of a creature. Yours show under your bars, with the time left, and are explained next to the inventory. A creature that bears one gives off a few particles (**Particles** setting).

## Never the same one twice

An effect never adds up with itself: **the strongest acts**. If it ends before a weaker one, that one takes over for the time it has left. Two different effects that slow down do not add up either: only the worst counts.

## What takes control

Stun, rooting, fear and sleep last **two and a half seconds at most** on you. Then you are **steadfast**: none of them takes hold for eight seconds. The same goes for creatures, duration aside. A blow wakes who sleeps. A stunned mount stays put.

## Curses

A curse does not wear off: it waits for its **remedy**, written next to the inventory. It is always within reach: a real fire, a bath or a night's sleep. Dying lifts them too.

## Protecting yourself

Some species do not feel some effects: a skeleton has no blood to lose. A bandage stops bleeding, milk and the medical kit stop poison, water puts out flames.

## For pack makers

`status_effects/<name>.ron` describes an effect; `curse` makes it a curse (`Night`, `Warmth(seconds, degrees)`, `Bath(seconds)`). Sources: `nature.inflicts` of a species, `weapon_effects/` for items, `consumables/` and `contacts/`. Longest duration and respite: `control` in `survival.ron`. To try them: `/effect`.
