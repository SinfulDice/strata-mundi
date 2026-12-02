## Principle

Finding your way without a map or a wiki: a **heading strip** at the top of the screen, a **compass**, a **clock** and, if you like, your **coordinates**.

## The heading strip

At the top of the screen, as in Skyrim: the cardinal points (N, NE, E…) scroll as you turn, with a small tick between them. **Coloured diamonds** mark the places that matter: the **spawn point** in gold, your **bed** in red. Beacons and quests will join them. Setting **Interface → Heading strip** to hide it.

## Compass and clock

Held in either hand, they write a line over the hotbar: the compass tells where its target is, how many metres away and which way to turn (a right click in the air switches it from the spawn point to your bed); the clock gives the day and the time (sunrise at 6:00).

## Coordinates

Setting **Interface → Coordinates**: where your feet are (X, Y, Z) in the top right corner. Off by default, to keep the surprise.

## Exploring utilities

- **Rope**: unrolls down a wall to the ground, is climbed, comes back by breaking its top.
- **Folding ladder**: unfolds four blocks high, folds back into one item.
- **Lantern or torch in hand**: lights around you (setting **Graphics → Held light**).
- **Tent** and **sleeping bag**: sleep without changing your respawn point.
- **Book and quill**: a notebook to write, sign and copy.

## For pack makers

Items: `utility: (instrument: Some(Compass | Clock), book: Some(Writable("<signed book>") | Written), held_light: Some(n))`. Blocks: `climbable: true`, `unrolls: Some(Unroll(upward, length))`, `sleeping_spot: Some(SleepingSpot(pack_up))`, `held_light: Some(n)`. Recipes: `Result(…, copy: true)` copies the grid's book. Landmark colours: `landmark_<name>` in `theme.ron`.
