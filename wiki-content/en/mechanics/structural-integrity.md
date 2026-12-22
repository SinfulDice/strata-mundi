## Principle

With **structural integrity**, a block cannot hang in the air just anyhow. Each material has an **overhang reach**: how many blocks it may stick out over the void from what holds it. Beyond that, it **falls straight down** and stays where it lands, like sand. This goes for what you build and for what you dig: a mine room too wide ends up caving in at its middle.

## What holds a block

- A block **standing on a column** that goes down to the ground always holds.
- A block standing on another block takes its distance: a tower built at the end of a beam is as far from its support as the end of the beam.
- Beside a support (or **hanging** under a block), count one block more.
- Blocks **without a reach** (leaves, ice, chests, work stations, furnaces…) never move and keep their contents; they hold what leans on them **as long as they are held themselves**. With no support at all, a crafting table stays in the air but holds nothing.
- **Bedrock** holds anything, at any distance. A falling block stops above a portal.
- A flower or a torch a block falls on leaves its item; so does a torch set on a falling block. Whatever stood there (you, an item) is lifted on top of the block.

The preview also says **"Will stay, holding nothing"** when the block would be out of reach but resting on a solid block.

## Reaches of the base game

| Material | Reach |
|---|---|
| Sand, red sand, gravel | 0 (they need a block beneath) |
| Mud | 1 |
| Dirt, grass, podzol, mycelium, farmland | 2 |
| Glass | 2 |
| Sandstone, red sandstone, bookshelf | 3 |
| Wood (logs, planks), cut sandstone, mud bricks | 4 |
| Cobblestone, terracotta | 5 |
| Stone, deep stone, ores, rocks, bricks, polished stone, gold | 6 |
| Stone bricks | 7 |
| Obsidian | 8 |
| Copper | 9 |
| Diamond | 10 |
| Iron | 12 |

Each block's page tells its reach.

## Preview while placing

Under the crosshair, while you hold a block: **"Reach: 2 / 4"** tells how many more blocks you can stick out after this one; **"Would fall!"** warns that it would fall at once. The preview can be turned off in the options (Interface → Block reach).

## The world as generated

Nothing is checked when the world loads: caves, cliffs and trees stay as the generator made them. Only the blocks **around a change** (a block placed, broken, burnt) are looked at, **16 blocks** away at most: a huge natural cave only caves in around your pickaxe stroke, never the whole area.

## Settings

World option **Structural integrity** ("More options" page when creating a world, on by default), changed with `/gamerule structural_integrity true|false`; the distance looked at is set with `/gamerule structural_radius` (4 to 64, 16 by default). Worlds created before this version keep it **off**, so that their buildings stay up.
