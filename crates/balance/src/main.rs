mod game;
mod patch;
mod survey;
use strata_worldgen::Feature;
fn main() -> anyhow::Result<()> {
    let game = game::Game::load(std::path::Path::new("assets"))?;
    let t = std::time::Instant::now();
    let mut ores = vec![];
    for f in &game.worldgen.features {
        match f {
            Feature::Ore { block, deep_block, .. } => { ores.push(*block); ores.extend(*deep_block); }
            _ => {}
        }
    }
    let plan = survey::Plan::default();
    let s = survey::Survey::run(&game.worldgen, &plan, &ores);
    println!("{:?} columns {} ground {}", t.elapsed(), s.columns, s.ground_height());
    for &o in &ores { println!("{} {:.2}/col", game.block_id(o), s.density(o)); }
    for y in (0..180).step_by(12) {
        let l = s.between(y..y + 12);
        print!("y{y}: {} m, dug/m {:.2} ", l.metres, l.dug.values().sum::<u64>() as f64 / l.metres as f64);
        for (b, n) in &l.ores { print!(" {}={:.4}", game.block_id(*b).trim_start_matches("strata:"), *n as f64 / l.metres as f64); }
        println!();
    }
    println!("{}", s.blocks.len());
    Ok(())
}
