//! `docs/equilibrage/rapport.md`: the simulations against the targets, for the user to read
//! (in French, like the rest of the documentation).

use crate::combat;
use crate::csv::{Table, number};
use crate::fingerprint::REFRESH;
use crate::gear::Stage;
use crate::mining::World;
use crate::player::Player;
use crate::production;
use crate::progression::{Milestone, Path};
use crate::tables::Book;
use std::fmt::Write;

/// Hours to each tier (`docs/regles/equilibrage.md`, « Durée et rythme »).
const TARGETS: [(&str, f64); 2] = [("iron", 1.0), ("diamond", 5.0)];
/// An estimate this many times off its target is out of it.
const TOLERANCE: f64 = 1.5;

pub fn verdict(hours: f64, target: f64) -> &'static str {
    if hours > target * TOLERANCE {
        "**HORS CIBLE : trop long**"
    } else if hours < target / TOLERANCE {
        "**HORS CIBLE : trop court**"
    } else {
        "dans la cible"
    }
}

pub fn target(tier: &str) -> Option<f64> {
    let found = TARGETS.iter().find(|(name, _)| *name == tier);
    found.map(|(_, hours)| *hours)
}

pub fn write(book: &Book<'_>, fingerprint: &str) -> anyhow::Result<String> {
    let path = book.world.progression(book.stages)?;
    let mut text = String::from(
        "# Rapport d'équilibrage\n\n\
         Fichier généré : ne pas le modifier à la main. \
         Les tableaux complets sont dans les fichiers `.csv` de ce dossier ; le mode d'emploi \
         est dans `docs/explications/outils-equilibrage.md`.\n\n",
    );
    writeln!(
        text,
        "Empreinte des packs : `{fingerprint}`. Si elle change, relancer `{REFRESH}`.\n"
    )?;
    summary(&mut text, book, &path)?;
    progression(&mut text, book, &path)?;
    fights(&mut text, book)?;
    production::describe(&mut text, book)?;
    sources(&mut text, book)?;
    Ok(text)
}

fn summary(text: &mut String, book: &Book<'_>, path: &Path) -> anyhow::Result<()> {
    writeln!(text, "## En bref\n")?;
    for milestone in &path.milestones {
        let tier = milestone.tier.name();
        if let Some(target) = target(tier) {
            writeln!(
                text,
                "- Palier `{tier}`, cible {} h : équipement complet en **{} h**, {} ; première \
                 pioche en **{} h**, {}.",
                number(target),
                number(milestone.equipped),
                verdict(milestone.equipped, target),
                number(milestone.first_tool),
                verdict(milestone.first_tool, target),
            )?;
        }
    }
    writeln!(
        text,
        "- `equilibrage.md` ne dit pas si un palier est atteint à la première pioche ou à \
         l'équipement complet. Cet outil retient l'**équipement complet** ; le verdict dépend \
         de ce choix, que l'utilisateur peut trancher autrement."
    )?;
    for stage in book.stages {
        let wasted = combat::wasted_protection(book.world.game, stage);
        if wasted > 0 {
            writeln!(
                text,
                "- **À revoir** : l'ensemble `{}` dépasse de {wasted} points de protection le \
                 maximum compté ({} % des dégâts) : son bonus d'ensemble et le renfort ne servent \
                 à rien.",
                stage.tier.name(),
                number(f64::from(book.world.game.content.survival.rules.armor.max) * 100.0),
            )?;
        }
    }
    let missing = book.without_source().len();
    if missing > 0 {
        writeln!(
            text,
            "- **{missing} objets** n'ont aucune source en survie (liste en fin de rapport)."
        )?;
    }
    writeln!(
        text,
        "- Monstres, boss et sorts n'existent pas encore (v0.4, v0.6, v0.9) : ni tableau ni \
         simulation. La cible « voie mécanique 1,5 fois plus longue que la magie » ne se mesure \
         pas non plus avant ces versions.\n"
    )?;
    Ok(())
}

fn progression(text: &mut String, book: &Book<'_>, path: &Path) -> anyhow::Result<()> {
    let world = book.world;
    writeln!(text, "## Du premier arbre au diamant\n\n### Hypothèses\n")?;
    writeln!(
        text,
        "Fixées avant de voir les résultats ; pour atteindre une cible, on change les packs, \
         jamais ces lignes. Un joueur moyen :\n"
    )?;
    for line in world.player.describe() {
        writeln!(text, "- {line} ;")?;
    }
    writeln!(
        text,
        "- ne se sert ni du coffre du camp de départ, ni des grands gisements exprès ;\n\
         - a « atteint » un palier quand il porte pioche, hache, pelle, épée et armure de plates \
         de ce matériau.\n\n\
         Les minerais viennent de **{} colonnes** générées dans plusieurs mondes (`minerais.csv`), \
         les temps de casse et les coûts des packs. Une estimation est « hors cible » à plus de \
         {} fois ou moins de 1/{} de la cible.\n",
        world.survey.columns,
        number(TOLERANCE),
        number(TOLERANCE),
    )?;
    writeln!(text, "### Étapes (minutes de travail utile)\n")?;
    text.push_str(&steps(world, path).markdown());
    writeln!(text, "\n### Si les hypothèses changent (heures de jeu)\n")?;
    text.push_str(&sensitivity(book)?.markdown());
    text.push('\n');
    Ok(())
}

fn steps(world: &World<'_>, path: &Path) -> Table {
    let mut table = Table::new(&[
        "Étape",
        "Récolte",
        "Minage",
        "Escaliers",
        "Fabrication",
        "Total",
        "Minerais",
        "Pioches usées",
    ]);
    let minutes = |seconds: f64| number((seconds / 6.0).round() / 10.0);
    for step in &path.steps {
        let ores: Vec<String> = (step.ores.iter())
            .map(|(&ore, count)| {
                let name = world.game.block_id(world.ores[ore].blocks[0]);
                format!("{} `{name}`", number(count.ceil()))
            })
            .collect();
        table.row([
            step.name.clone(),
            minutes(step.gathering),
            minutes(step.mining),
            minutes(step.stairs),
            minutes(step.making),
            minutes(step.work()),
            ores.join(", "),
            number(step.worn_out),
        ]);
    }
    table
}

fn sensitivity(book: &Book<'_>) -> anyhow::Result<Table> {
    let base = *book.world.player;
    let cases = [
        ("Joueur moyen", base),
        (
            "Seulement des tunnels",
            Player {
                tunnel_share: 1.0,
                ..base
            },
        ),
        (
            "Seulement des grottes",
            Player {
                tunnel_share: 0.0,
                ..base
            },
        ),
        (
            "Joueur efficace (1,5 s par seconde utile)",
            Player {
                detours: 1.5,
                ..base
            },
        ),
        (
            "Joueur flâneur (3 s par seconde utile)",
            Player {
                detours: 3.0,
                ..base
            },
        ),
    ];
    let mut table = Table::new(&[
        "Cas",
        "Pioche en fer",
        "Équipé en fer",
        "Pioche en diamant",
        "Équipé en diamant",
    ]);
    for (name, player) in cases {
        let world = World {
            player: &player,
            ..*book.world
        };
        let path = world.progression(book.stages)?;
        let hours = |m: &Milestone| [number(m.first_tool), number(m.equipped)];
        let cells = path.milestones.iter().flat_map(hours);
        table.row(std::iter::once(name.to_owned()).chain(cells));
    }
    Ok(table)
}

/// Every sword against every armour: blows, seconds, then what the winner's sword loses.
fn fights(text: &mut String, book: &Book<'_>) -> anyhow::Result<()> {
    writeln!(
        text,
        "## Combat\n\nCoups chargés à fond, sans critique, contre un joueur de {} points de vie \
         portant les plates du palier (bonus d'ensemble compris) : coups, secondes, part de \
         l'épée usée. `equilibrage.md` ne fixe pas encore de cible chiffrée : à lire comme une \
         comparaison entre paliers. Le poing frappe plus vite que l'invulnérabilité qui suit un \
         coup : un coup sur deux ne fait rien.\n",
        number(f64::from(book.world.game.content.survival.rules.health.max)),
    )?;
    let armored: Vec<&Stage> = book.stages.iter().filter(|s| !s.armor.is_empty()).collect();
    let mut rows = vec![("sans armure".to_owned(), &[][..])];
    rows.extend(
        armored
            .iter()
            .map(|s| (format!("plates `{}`", s.tier.name()), &s.armor[..])),
    );
    let mut table = Table::new(&[
        "Arme",
        "Armure",
        "Coups",
        "Secondes",
        "Épée usée",
        "Plastron usé",
    ]);
    let fist = std::iter::once(("poing".to_owned(), None));
    let swords = book
        .stages
        .iter()
        .map(|s| (format!("épée `{}`", s.tier.name()), s.sword));
    for (weapon, sword) in fist.chain(swords) {
        for (armor, pieces) in &rows {
            let percent = |share: f64| format!("{} %", number(share * 100.0));
            let Some(duel) = combat::duel(book.world.game, sword, pieces) else {
                let never = ["jamais", "", "", ""].map(str::to_owned);
                table.row([weapon.clone(), armor.clone()].into_iter().chain(never));
                continue;
            };
            table.row([
                weapon.clone(),
                armor.clone(),
                duel.blows.to_string(),
                number(duel.seconds),
                percent(duel.weapon_wear),
                percent(duel.armor_wear),
            ]);
        }
    }
    text.push_str(&table.markdown());
    text.push('\n');
    Ok(())
}

fn sources(text: &mut String, book: &Book<'_>) -> anyhow::Result<()> {
    writeln!(
        text,
        "## Objets sans source en survie\n\nNi trouvés dans le monde, ni fabriqués, ni dans le \
         camp de départ :\n"
    )?;
    for item in book.without_source() {
        let game = book.world.game;
        let name = game.content.item_name(item, "fr");
        writeln!(text, "- `{}` ({name})", game.item_id(item))?;
    }
    Ok(())
}
