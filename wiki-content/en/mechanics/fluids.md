## Principle

Water and lava **flow**. Each liquid has **sources** (the water of seas and lakes, the lava lakes of the depths) and thinner and thinner **flows**: downwards first, then sideways, heading for the nearest slope. Water that sees a hole 4 blocks away or less flows **only** towards it: a breach in a lake makes a stream running down step by step, not a sheet; with no hole in sight, it widens in all 4 directions. At the foot of a fall, water is full again and sets off anew. Two neighbouring sources above ground or a source make a third one. Water spreads up to 7 blocks on flat ground, lava only 3, and much more slowly. Removing the source makes the flow go away. Water and lava touching each other give **stone** or **obsidian**.

## What you see

The surface of a liquid **slopes** with the flow: full near the source, almost flat at the end. Two cells of the same liquid are never split by a wall, and a liquid with more of itself above fills its whole block (waterfalls). Water is translucent, lava opaque; their surface **ripples** gently, which the graphics option "Liquid animation" stops.

## Swimming

- You **sink slowly** when you touch nothing.
- **Hold jump**: you rise, until you float at the surface.
- You move **half as fast** in water, much slower still in lava.
- A **current** gently carries you down the slope; you can swim against it.
- Against a bank, a **little kick** helps you climb out of the water.
- With your head in a liquid, the view fades into a blue (water) or orange (lava) **fog**.
- Flying in creative, liquids don't get in the way.

## The bucket

Three iron ingots in a V in the grid: the recipe is learnt with the first iron ingot. In survival, the filled bucket takes the place of the empty one, and is empty again once poured.

- the **water bucket** and the **lava bucket** pour a source with a **right click**, against the targeted block (the cell must be free: a torch or a lantern is never erased);
- the empty **bucket**, pointed at a source, **takes it back**.

In creative, the buckets are in the **Tools** tab and the bucket stays as it is after use. The server checks every use (reach, targeted block), just like placing a block.

## Settings

The world option `fluids` sets the flow (`flow: false` stops it) and how many liquid cells are updated each tick (`updates_per_tick`).
