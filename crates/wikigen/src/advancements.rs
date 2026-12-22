//! The « Advancements » page: each tab of the progress tree, its advancements in tree
//! order (indented by generation) with their hint, parent and reward, read from the packs.

use crate::html::escape;
use crate::items::item_link;
use crate::recipes::icon;
use crate::site::Ctx;
use strata_client::input::{Action, Bindings, InputDevice, KeyNames};
use strata_core::advancement::{Advancement, AdvancementId, Advancements, Reward};

pub fn tables(ctx: &Ctx<'_>, from: &str) -> String {
    let advancements = &ctx.data.content.advancements;
    let head = ["name", "hint", "parent", "reward"]
        .map(|column| {
            let title = ctx.tr(&format!("wiki-advancements-{column}"));
            format!("<th>{}</th>", escape(&title))
        })
        .concat();
    (advancements.tabs.iter())
        .map(|tab| {
            let rows: String = (advancements.layout(&tab.id, |_| true).nodes.iter())
                .filter_map(|node| {
                    let entry = advancements.get(node.advancement)?;
                    Some(row(
                        ctx,
                        from,
                        advancements,
                        entry,
                        usize::from(node.column),
                    ))
                })
                .collect();
            format!(
                "<h2>{}</h2><table class=\"data\"><tr>{head}</tr>{rows}</table>",
                escape(&ctx.tr(&tab.title_key()))
            )
        })
        .collect()
}

fn row(ctx: &Ctx<'_>, from: &str, all: &Advancements, entry: &Advancement, depth: usize) -> String {
    let title = ctx.tr(&entry.title_key());
    let hidden = if entry.hidden {
        format!(
            " <span class=\"dim\">{}</span>",
            escape(&ctx.tr("wiki-advancements-hidden"))
        )
    } else {
        String::new()
    };
    format!(
        "<tr><td>{}{} {}{hidden}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
        "&nbsp;&nbsp;".repeat(depth),
        icon(ctx, from, entry.icon, &title),
        escape(&title),
        with_keys(ctx, &ctx.tr(&entry.hint_key())),
        escape(&parent_name(ctx, all, entry.parent)),
        reward(ctx, from, &entry.reward)
    )
}

fn parent_name(ctx: &Ctx<'_>, all: &Advancements, parent: Option<AdvancementId>) -> String {
    (parent.and_then(|p| all.get(p))).map_or_else(String::new, |p| ctx.tr(&p.title_key()))
}

fn reward(ctx: &Ctx<'_>, from: &str, reward: &Reward) -> String {
    let items = (reward.items.iter())
        .map(|&(item, count)| format!("{count} × {}", item_link(ctx, from, item)));
    let points = [("points", reward.experience.to_string())];
    let experience =
        (reward.experience > 0).then(|| escape(&ctx.tr_with("ui-advancements-reward-xp", &points)));
    let content = &ctx.data.content;
    let recipes = (reward.recipes.iter())
        .filter_map(|&r| content.recipes.get(r))
        .map(|recipe| item_link(ctx, from, recipe.result));
    items
        .chain(experience)
        .chain(recipes)
        .collect::<Vec<_>>()
        .join(", ")
}

/// `text` escaped, each `<key:Action>` written as its default key (as the game shows it).
fn with_keys(ctx: &Ctx<'_>, text: &str) -> String {
    let (bindings, names) = (Bindings::default(), KeyNames::default());
    let translations = &ctx.data.content.translations;
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("<key:") {
        let Some(end) = rest[start..].find('>').map(|e| start + e) else {
            break;
        };
        out.push_str(&escape(&rest[..start]));
        let name = &rest[start + "<key:".len()..end];
        let label = Action::from_name(name).map_or_else(
            || name.to_owned(),
            |action| {
                names.label(
                    &bindings,
                    InputDevice::KeyboardMouse,
                    action,
                    translations,
                    ctx.lang,
                )
            },
        );
        out.push_str(&format!("<kbd>{}</kbd>", escape(&label)));
        rest = &rest[end + 1..];
    }
    out.push_str(&escape(rest));
    out
}
