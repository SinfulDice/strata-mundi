//! Every status effect and curse: what it does, where it comes from and what ends it.

use crate::html::escape;
use crate::items::item_link;
use crate::site::Ctx;
use strata_core::id::Identifier;
use strata_core::survival::{Inflict, StatusEffectDef};

pub fn tables(ctx: &Ctx<'_>, from: &str) -> String {
    let of = |curses: bool| -> String {
        (ctx.data.content.survival.effects.iter())
            .filter(|(_, def)| def.is_curse() == curses)
            .map(|(id, def)| row(ctx, from, id, def))
            .collect()
    };
    let head: String = ["name", "about", "sources", "cures"]
        .map(|column| {
            let name = ctx.tr(&format!("wiki-effects-{column}"));
            format!("<th>{}</th>", escape(&name))
        })
        .concat();
    [("wiki-effects-table", false), ("wiki-effects-curses", true)]
        .map(|(title, curses)| {
            format!(
                "<h2>{}</h2><table class=\"data\"><tr>{head}</tr>{}</table>",
                escape(&ctx.tr(title)),
                of(curses)
            )
        })
        .concat()
}

fn row(ctx: &Ctx<'_>, from: &str, id: &Identifier, def: &StatusEffectDef) -> String {
    let key = id.translation_key("effect");
    let class = if def.harmful { "dim" } else { "" };
    format!(
        "<tr id=\"{}\"><td>{}</td><td class=\"{class}\">{}</td><td>{}</td><td>{}</td></tr>",
        escape(id.name()),
        escape(&ctx.tr(&key)),
        escape(&ctx.tr(&format!("{key}-about"))),
        listed(ctx, sources(ctx, from, id)),
        cures(ctx, from, id).join(", "),
    )
}

/// What has none yet says so.
fn listed(ctx: &Ctx<'_>, sources: Vec<String>) -> String {
    match sources.is_empty() {
        true => escape(&ctx.tr("wiki-effects-no-source")),
        false => sources.join(", "),
    }
}

fn sources(ctx: &Ctx<'_>, from: &str, id: &Identifier) -> Vec<String> {
    let content = &ctx.data.content;
    let survival = &content.survival;
    let given = |inflicts: &[Inflict], name: String| {
        let inflict = inflicts.iter().find(|inflict| inflict.effect == *id)?;
        let chance = content
            .translations
            .short_decimal(ctx.lang, f64::from(inflict.chance));
        let chance = ctx.tr_with("wiki-value-percent", &[("value", chance)]);
        Some(format!("{name} ({})", escape(&chance)))
    };
    let species = content.entities.iter().filter_map(|(_, name, species)| {
        let nature = species.nature.as_ref()?;
        let name = escape(&ctx.tr(&name.translation_key("entity")));
        given(&nature.inflicts, name)
    });
    let weapons = (survival.weapon_effects.iter())
        .filter_map(|(&item, inflicts)| given(inflicts, item_link(ctx, from, item)));
    let care = (survival.consumables.iter())
        .filter(|(_, use_)| use_.effects.iter().any(|grant| grant.effect == *id))
        .map(|(&item, _)| item_link(ctx, from, item));
    let blocks = content.blocks.iter().filter_map(|(key, name, block)| {
        let grant = survival.contact(key)?.effect.as_ref()?;
        let own = block.family(key) == key && grant.effect == *id;
        own.then(|| escape(&ctx.tr(&name.translation_key("block"))))
    });
    species.chain(weapons).chain(care).chain(blocks).collect()
}

fn cures(ctx: &Ctx<'_>, from: &str, id: &Identifier) -> Vec<String> {
    (ctx.data.content.survival.consumables.iter())
        .filter(|(_, use_)| use_.cures.contains(id))
        .map(|(&item, _)| item_link(ctx, from, item))
        .collect()
}
