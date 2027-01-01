//! Heads of creatures: made from the models, they have no page of their own but a row
//! each on the « Heads » page.

use crate::html::{escape, image};
use crate::site::{Ctx, id_path};
use strata_core::heads::Head;
use strata_core::id::Identifier;

/// The executioner's weapons, in the order of the packs.
fn executioners(ctx: &Ctx<'_>) -> Vec<f64> {
    let items = ctx.data.content.items.iter();
    items
        .filter_map(|(_, _, item)| item.gear.weapon.as_ref())
        .map(|weapon| f64::from(weapon.beheading))
        .filter(|points| *points > 0.0)
        .collect()
}

pub fn is_head(ctx: &Ctx<'_>, id: &Identifier) -> bool {
    let mut heads = ctx.data.content.heads.iter();
    heads.any(|head| head.name == *id) && !ctx.data.texts.has(&format!("blocks/{}", id_path(id)))
}

/// Where `id` is told about.
pub fn place(id: &Identifier) -> String {
    format!("mechanics/heads.html#{}", id.name())
}

pub fn table(ctx: &Ctx<'_>, from: &str) -> String {
    let best = executioners(ctx).into_iter().fold(0.0, f64::max);
    let rows: String = (ctx.data.content.heads.iter())
        .map(|head| row(ctx, from, head, best))
        .collect();
    let head: String = ["head", "chance", "axe", "disguise"]
        .map(|column| {
            format!(
                "<th>{}</th>",
                escape(&ctx.tr(&format!("wiki-heads-{column}")))
            )
        })
        .concat();
    format!(
        "<h2>{}</h2><table class=\"data\"><tr>{head}</tr>{rows}</table>",
        escape(&ctx.tr("wiki-heads-table"))
    )
}

fn row(ctx: &Ctx<'_>, from: &str, head: &Head, best: f64) -> String {
    let content = &ctx.data.content;
    let percent = |value: f64| {
        let value = content.translations.short_decimal(ctx.lang, value);
        escape(&ctx.tr_with("wiki-value-percent", &[("value", value)]))
    };
    let label = content.item_name(head.item, ctx.lang);
    let disguise = match head.disguise > 0.0 {
        true => percent(head.disguise * 100.0),
        false => "—".to_owned(),
    };
    format!(
        "<tr id=\"{}\"><td>{}{}</td><td>{}</td><td>{}</td><td>{disguise}</td></tr>",
        escape(head.name.name()),
        image(ctx, from, "icons", &id_path(&head.name), &label, "icon"),
        escape(&label),
        percent(head.chance * 100.0),
        percent((head.chance * 100.0 + best).min(100.0)),
    )
}
