// The tables that use the rest come with the next commit.
#![allow(dead_code)]

mod cost;
mod game;
mod gather;
mod gear;
mod loot;
mod mining;
mod patch;
mod player;
mod process;
mod survey;
use std::collections::BTreeMap;
fn main() -> anyhow::Result<()> {
    let game = game::Game::load(std::path::Path::new("assets"))?;
    let ores = mining::ores(&game);
    let blocks: Vec<_> = ores.iter().flat_map(|o| o.blocks.clone()).collect();
    let plan = survey::Plan {
        seeds: 1..5,
        side: 4,
        spacing: 61,
    };
    let s = survey::Survey::run(&game.worldgen, &plan, &blocks);
    let player = player::Player::default();
    let w = mining::World {
        game: &game,
        survey: &s,
        player: &player,
        ores: &ores,
    };
    let stages = gear::stages(&game);
    for st in &stages {
        println!(
            "{} {:?} {:?}",
            st.tier,
            st.equipment()
                .iter()
                .map(|&i| game.item_id(i))
                .collect::<Vec<_>>(),
            st.pickaxe.map(|i| game.item_id(i))
        );
        if let Some(t) = st
            .pickaxe
            .and_then(|p| game.content.items.get(p)?.tool.clone())
        {
            for o in &ores {
                let r = |y: &mining::Yield| mining::ore_rate(y, o) * 3600.0;
                println!(
                    "   {} {:?}: tunnel {:.0}/h caves {:.0}/h mix {:.0}/h wear {:.0}/h",
                    game.block_id(o.blocks[0]),
                    o.heights,
                    r(&w.tunnel(o.heights.clone(), &t)),
                    r(&w.caves(o.heights.clone(), &t)),
                    r(&w.mine(o.heights.clone(), &t)),
                    w.mine(o.heights.clone(), &t).wear * 3600.0
                );
            }
        }
    }
    let all: Vec<_> = game
        .content
        .items
        .iter()
        .filter(|(_, _, i)| i.tool.is_some())
        .map(|(k, _, _)| k)
        .collect();
    let src = w.sources(&all);
    let c = cost::Costs::new(cost::Economy {
        processes: process::all(&game, &player),
        gathered: src.iter().map(|(&i, s)| (i, s.seconds())).collect(),
        fuels: game
            .content
            .cooking
            .fuels()
            .map(|(i, t)| (i, f64::from(t) / 20.0))
            .collect(),
        remainders: game
            .content
            .items
            .iter()
            .filter_map(|(i, _, e)| Some((i, e.remainder?)))
            .collect::<BTreeMap<_, _>>(),
        furnace_wait: 0.25,
    })?;
    for (k, id, _) in game.content.items.iter() {
        if c.bill(k).is_none() {
            print!("{id} ");
        }
    }
    println!();
    for (k, s) in &src {
        println!(
            "{} from {} with {:?} {:.2}s",
            game.item_id(*k),
            game.block_id(s.block),
            s.tool.map(|t| game.item_id(t)),
            s.seconds()
        );
    }
    Ok(())
}
