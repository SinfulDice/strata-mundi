//! Families of building blocks: a generated block has no page of its own, it is a row of
//! the table on its material's page. One with a written text keeps its page.

use crate::html::{escape, image};
use crate::site::{Ctx, id_path};
use strata_core::families::FamilyMember;
use strata_core::id::Identifier;

/// The member of a family `id` is, when its material's page tells about it.
fn row_of<'a>(ctx: &Ctx<'a>, id: &Identifier) -> Option<&'a FamilyMember> {
    let member = ctx.data.content.families.member(id)?;
    (!ctx.data.texts.has(&format!("blocks/{}", id_path(id)))).then_some(member)
}

pub fn has_page(ctx: &Ctx<'_>, id: &Identifier) -> bool {
    row_of(ctx, id).is_none() && !crate::heads::is_head(ctx, id)
}

/// Where `id` is told about: its page, or its row on its material's or on the heads'.
pub fn place(ctx: &Ctx<'_>, id: &Identifier) -> String {
    let page = |id: &Identifier| format!("blocks/{}.html", id_path(id));
    if crate::heads::is_head(ctx, id) {
        return crate::heads::place(id);
    }
    match row_of(ctx, id) {
        Some(member) => format!("{}#{}", page(&member.material), id.name()),
        None => page(id),
    }
}

/// Every form of the material `id`, with how each is made.
pub fn section(ctx: &Ctx<'_>, from: &str, id: &Identifier) -> String {
    let content = &ctx.data.content;
    let rows: String = (content.families.of_material(id))
        .map(|member| {
            let label = crate::blocks::name(ctx, &member.block);
            let key = id_path(&member.block);
            let shown = match has_page(ctx, &member.block) {
                true => (content.blocks.key(&member.block)).map_or_else(String::new, |block| {
                    crate::blocks::block_link(ctx, from, block)
                }),
                false => format!(
                    "{}{}",
                    image(ctx, from, "icons", &key, &label, "icon"),
                    escape(&label)
                ),
            };
            let made = content.items.key(&member.block).map(|item| {
                crate::recipes::grids(ctx, from, item) + &crate::cooking::made(ctx, from, item)
            });
            format!(
                "<tr id=\"{}\"><td>{shown}<br><code>{}</code></td>\
                 <td><div class=\"recipes\">{}</div></td></tr>",
                escape(member.block.name()),
                member.block,
                made.unwrap_or_default()
            )
        })
        .collect();
    if rows.is_empty() {
        return String::new();
    }
    format!(
        "<h2>{}</h2><p>{}</p><table class=\"family\">{rows}</table>",
        escape(&ctx.tr("wiki-family")),
        escape(&ctx.tr("wiki-family-note"))
    )
}
