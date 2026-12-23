## Principle

Knowledge is a resource: you do not know everything on arrival. The **journal** (J key, Select on a gamepad) keeps what you have learnt.

## The journal

- **Recipes**: the recipes known, a search, "can be made now"; from a grid, a second click lays the recipe.
- **Items**: the items studied; pick one to read all its statistics.
- **Bestiary**: empty for now, creatures come soon.
- **Places**: your spawn point and your bed, and how far they are.
- The last tab opens the **statistics**.

## Recipes known at the start

Planks, sticks, crafting table, wooden and stone tools, torches, chest, furnace, tannery, loom and study table. The others are learnt.

## Learning a recipe

- **Experimenting**: lay ingredients in the grid. A right combination works even unknown, and is learnt at the first craft, with no penalty at all. When the items laid belong to an unknown recipe, a discreet hint shows under the grid.
- **Recipe pages**: right click while holding a page; its recipes go into the journal and the page is used up (kept if it teaches nothing new).
- **Advancements**: many advancements teach recipes when they are made (the first iron ingot, for example, teaches the bucket, the anvil and the forge). A notice names them. Every recipe is taught this way or described in a hint of the tree: none depends on the starting camp.
- **Study table**: lay an item found on it and study it: its unknown recipes and its statistics are revealed. Common items stay whole; rare ones (diamond) are destroyed, the screen warns you.

## Discovering statistics

An item's damage, protection, worn effects, upgrade slots and set bonuses stay hidden ("Statistics unknown") until you understand it:

- by using it: 20 uses (10 for the wooden sword and hoe) — a blow, a block mined, a hit taken by armour, or a minute worn for armour or an accessory;
- when its set bonus triggers: every worn piece of the set is understood;
- on a study table, at once.

## Options

World creation screen, "More options" page, Knowledge block: "Recipes" and "Statistics" to discover or all known (also `/gamerule discover_recipes` and `discover_stats`). In creative, everything is known.

## For pack makers

`knowledge.ron`: `uses_to_learn`, `item_uses` (per item), `worn_ticks_per_use`, `consumed_by_study` (a tag, `strata:rare` by default). `recipe_pages/<item>.ron`: `RecipePage(recipes: [...])`. Starting recipes: `starting: true` in the recipe. Study table: `station: Some(Study)`.
