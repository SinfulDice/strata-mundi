//! The « Experience » page: the level curve, the blocks that give experience and the
//! cooking that stores it, read from the packs.

use crate::blocks::block_link;
use crate::html::escape;
use crate::site::Ctx;

/// Levels shown in the curve table.
const LEVELS: [u32; 9] = [1, 2, 5, 10, 15, 16, 20, 30, 40];

pub fn tables(ctx: &Ctx<'_>, from: &str) -> String {
    curve(ctx) + &blocks(ctx, from) + &cooking(ctx)
}

fn curve(ctx: &Ctx<'_>) -> String {
    let rules = &ctx.data.content.experience;
    let rows: String = (LEVELS.iter())
        .map(|&level| {
            format!(
                "<tr><td>{level}</td><td>{}</td><td>{}</td></tr>",
                rules.needed(level - 1),
                rules.points_for_level(level)
            )
        })
        .collect();
    table(
        ctx,
        "wiki-experience-curve",
        &["level", "step", "total"],
        &rows,
    )
}

fn blocks(ctx: &Ctx<'_>, from: &str) -> String {
    let content = &ctx.data.content;
    let rows: String = (content.blocks.iter())
        .filter_map(|(block, _, _)| {
            let points = crate::harvest::experience(ctx, block)?;
            Some(format!(
                "<tr><td>{}</td><td>{}</td></tr>",
                block_link(ctx, from, block),
                escape(&points)
            ))
        })
        .collect();
    table(ctx, "wiki-experience-blocks", &["block", "points"], &rows)
}

fn cooking(ctx: &Ctx<'_>) -> String {
    let content = &ctx.data.content;
    let rows: String = (content.cooking.recipes().iter())
        .filter(|recipe| recipe.experience > 0.0)
        .map(|recipe| {
            let result = content.item_name(recipe.result, ctx.lang);
            let points = content
                .translations
                .short_decimal(ctx.lang, f64::from(recipe.experience));
            format!(
                "<tr><td>{}</td><td>{}</td></tr>",
                escape(&result),
                escape(&points)
            )
        })
        .collect();
    table(ctx, "wiki-experience-cooking", &["result", "points"], &rows)
}

fn table(ctx: &Ctx<'_>, title: &str, columns: &[&str], rows: &str) -> String {
    let head: String = columns
        .iter()
        .map(|column| format!("<th>{}</th>", escape(&ctx.tr(&format!("{title}-{column}")))))
        .collect();
    format!(
        "<h2>{}</h2><table class=\"data\"><tr>{head}</tr>{rows}</table>",
        escape(&ctx.tr(title))
    )
}
