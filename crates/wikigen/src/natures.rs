//! What each species fears, shrugs off, and where it is at its strongest.

use crate::html::escape;
use crate::site::Ctx;
use strata_core::id::Identifier;
use strata_core::nature::Nature;

pub fn table(ctx: &Ctx<'_>) -> String {
    let rows: String = (ctx.data.content.entities.iter())
        .filter_map(|(_, id, species)| Some(row(ctx, id, species.nature.as_deref()?)))
        .collect();
    let head: String = ["species", "fears", "resists", "home"]
        .map(|column| {
            let name = ctx.tr(&format!("wiki-natures-{column}"));
            format!("<th>{}</th>", escape(&name))
        })
        .concat();
    format!(
        "<h2>{}</h2><table class=\"data\"><tr>{head}</tr>{rows}</table>",
        escape(&ctx.tr("wiki-natures-table"))
    )
}

fn row(ctx: &Ctx<'_>, id: &Identifier, nature: &Nature) -> String {
    let shares = |keep: fn(f32) -> bool| {
        let elements = nature.elements.iter();
        let elements = elements.map(|(id, share)| (id.translation_key("element"), *share));
        let kinds = nature.kinds.iter();
        let kinds = kinds.map(|(id, share)| (id.translation_key("damage"), *share));
        let named: Vec<String> = (elements.chain(kinds))
            .filter(|(_, share)| keep(*share))
            .map(|(key, share)| format!("{} ×{}", ctx.tr(&key), number(ctx, share)))
            .collect();
        escape(&named.join(", "))
    };
    format!(
        "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
        escape(&ctx.tr(&id.translation_key("entity"))),
        shares(|share| share > 1.0),
        shares(|share| share < 1.0),
        escape(&home(ctx, nature)),
    )
}

fn home(ctx: &Ctx<'_>, nature: &Nature) -> String {
    let Some(home) = &nature.home else {
        return "—".to_owned();
    };
    let biomes = (home.biomes.iter()).map(|biome| ctx.tr(&biome.translation_key("biome")));
    let places = [("caves", home.caves), ("water", home.water)];
    let places = (places.into_iter())
        .filter(|(_, on)| *on)
        .map(|(place, _)| ctx.tr(&format!("wiki-natures-{place}")));
    let places: Vec<String> = biomes.chain(places).collect();
    format!("{} ×{}", places.join(", "), number(ctx, home.damage))
}

fn number(ctx: &Ctx<'_>, value: f32) -> String {
    (ctx.data.content.translations).short_decimal(ctx.lang, f64::from(value))
}
