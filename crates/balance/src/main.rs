//! Balancing tools. `export` writes the tables and the report of `docs/equilibrage/`, all
//! computed from the packs and from generated worlds; `worlds` writes the saves of
//! `test-worlds/`.

mod combat;
mod cost;
mod csv;
mod economy;
mod game;
mod gather;
mod gear;
mod loot;
mod mining;
mod patch;
mod player;
mod process;
mod production;
mod progression;
mod report;
mod survey;
mod tables;
mod tables_world;
#[cfg(test)]
mod tests;
mod worlds;

use clap::{Parser, Subcommand};
use game::Game;
use mining::World;
use player::Player;
use std::path::{Path, PathBuf};
use strata_core::content::BlockId;
use survey::{Plan, Survey};

#[derive(Debug, Parser)]
#[command(name = "balance", about = "Balancing tools of Strata Mundi")]
struct Args {
    /// Game assets (packs).
    #[arg(long, default_value = "assets")]
    assets: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Write the CSV tables and the report (a few minutes in a debug build).
    Export {
        #[arg(long, default_value = "docs/equilibrage")]
        out: PathBuf,
    },
    /// Write the test worlds described by the packs, replacing those already there.
    Worlds {
        #[arg(long, default_value = "test-worlds")]
        out: PathBuf,
    },
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let game = Game::load(&args.assets)?;
    match args.command {
        Command::Export { out } => export(&game, &Plan::default(), &out),
        Command::Worlds { out } => worlds::write(&game, &out),
    }
}

fn export(game: &Game, plan: &Plan, out: &Path) -> anyhow::Result<()> {
    let ores = mining::ores(game);
    let blocks: Vec<BlockId> = ores.iter().flat_map(|ore| ore.blocks.clone()).collect();
    let survey = Survey::run(&game.worldgen, plan, &blocks);
    let world = World {
        game,
        survey: &survey,
        player: &Player::default(),
        ores: &ores,
    };
    let stages = gear::stages(game);
    let book = tables::Book {
        world: &world,
        stages: &stages,
        ledger: &world.reference(&stages)?,
    };
    book.write(out)?;
    std::fs::write(out.join("rapport.md"), report::write(&book)?)?;
    Ok(())
}
