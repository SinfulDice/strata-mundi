use clap::Parser;
use std::path::PathBuf;
use std::str::FromStr;
use strata_client::avatar::PlayerPose;
use strata_client::screenshot::SkinTab;
use strata_client::settings::{GraphicsApi, Preset};
use strata_client::view_camera::ViewMode;
use strata_core::generation::WorldgenSettings;
use strata_core::id::{Identifier, InvalidIdentifier};

/// Strata Mundi — voxel sandbox.
#[derive(Debug, Clone, Parser)]
#[command(name = "strata", version, about)]
pub struct Args {
    /// Render a single frame without a window and save it as PNG, then quit.
    #[arg(long, value_name = "PNG")]
    pub screenshot: Option<PathBuf>,

    /// World seed: a number or any text. Random if omitted.
    #[arg(long, allow_hyphen_values = true)]
    pub seed: Option<String>,

    /// Generation settings of `--seed` worlds, as shared on the world creation screen
    /// (`S1-…`); the world of the pack if omitted.
    #[arg(long, value_name = "CODE", value_parser = parse_world_code)]
    pub world_code: Option<WorldgenSettings>,

    /// Dimension to play in.
    #[arg(long, default_value = "strata:terra")]
    pub dimension: Identifier,

    /// Camera position `x,y,z` (screenshot and initial position).
    #[arg(long, value_name = "X,Y,Z", value_parser = parse_vec3, allow_hyphen_values = true)]
    pub pos: Option<[f64; 3]>,

    /// Camera orientation `yaw,pitch` in degrees (0,0 looks north, toward -Z).
    #[arg(long, value_name = "YAW,PITCH", value_parser = parse_vec2, allow_hyphen_values = true)]
    pub look: Option<[f32; 2]>,

    /// World time of the capture, in ticks since the first sunrise (noon if omitted;
    /// 24 000 ticks a day in Terra).
    #[arg(long, value_name = "TICK")]
    pub time: Option<u64>,

    /// Screenshot: the block broken just before the capture, `x,y,z` (its fragments fly).
    #[arg(long = "break", value_name = "X,Y,Z", value_parser = parse_block, allow_hyphen_values = true)]
    pub break_block: Option<[i32; 3]>,

    /// Screenshot: cracks drawn on the block `x,y,z` at stage `s` (from 0, as many as
    /// the packs' `cracks.ron` has), as while breaking it; may be repeated.
    #[arg(long, value_name = "X,Y,Z,S", value_parser = parse_crack, allow_hyphen_values = true)]
    pub crack: Vec<[i32; 4]>,

    /// Screenshot: seconds of particles simulated before the capture (drips, fragments).
    #[arg(long, value_name = "SECONDS")]
    pub particles: Option<f32>,

    /// Screenshot: the item held by the camera's player (a lantern lights around it).
    #[arg(long, value_name = "ITEM")]
    pub hold: Option<Identifier>,

    /// Screenshot: shows the player whose eyes are at `--pos`, holding `--hold`, and seen
    /// from there: `first` (their arms), `behind` or `front`. Nobody is shown without it.
    #[arg(long, value_name = "VIEW")]
    pub view: Option<ViewMode>,

    /// Screenshot, with `--view`: what the player does (standing, walking, sitting…).
    #[arg(long, value_name = "POSE", default_value = "standing")]
    pub pose: PlayerPose,

    /// Screenshot, with `--view`: the item in their other hand.
    #[arg(long, value_name = "ITEM")]
    pub hold_off: Option<Identifier>,

    /// Screenshot, with `--view`: what they wear, separated by commas, each with its dyes
    /// if any (`strata:leather_cap=strata:red+strata:blue`).
    #[arg(long, value_name = "ITEMS", value_delimiter = ',')]
    pub wear: Vec<Piece>,

    /// Screenshot, with `--view`: what they show instead, as `--wear`.
    #[arg(long, value_name = "ITEMS", value_delimiter = ',')]
    pub appear: Vec<Piece>,

    /// Screenshot, with `--view`: blocks from their eyes to the camera.
    #[arg(long, value_name = "BLOCKS")]
    pub away: Option<f64>,

    /// Screenshot: the look of the player, a file of the skins folder (`--data-dir`) or the
    /// number of one made at random by the editor.
    #[arg(long, value_name = "PNG|NUMBER")]
    pub skin: Option<String>,

    /// Screenshot: draws the skin screen over the capture, on this tab.
    #[arg(long, value_name = "TAB", value_parser = parse_skin_tab)]
    pub skin_menu: Option<SkinTab>,

    /// Screenshot: draws the inventory with `--wear` and `--appear` over the capture, the
    /// banner loom or the harness of a mount with `--lay` in its cells, or the companions in
    /// the HUD or in the wheel of orders.
    #[arg(long, value_name = "SCREEN", conflicts_with = "skin_menu")]
    pub slots_menu: Option<SlotsMenu>,

    /// Screenshot, with `--slots-menu loom` or `mount`: what lies in its cells, as `--wear`.
    #[arg(long, value_name = "ITEMS", value_delimiter = ',')]
    pub lay: Vec<Piece>,

    /// Screenshot, with `--slots-menu`: the effects on the player and their seconds, separated
    /// by commas (`strata:poison=12`; a curse without any).
    #[arg(long, value_delimiter = ',')]
    pub bear: Vec<Borne>,

    /// Without `--seed`: the diorama `assets/scenes/<NAME>.ron` captured by `--screenshot`.
    #[arg(long, value_name = "NAME", default_value = "preview")]
    pub scene: String,

    /// Save every texture side by side above a render of the preview scene, then quit.
    #[arg(long, value_name = "PNG")]
    pub texture_sheet: Option<PathBuf>,

    /// Write the icon of every item (`<DIR>/<namespace>/<name>.png`) for the wiki, then quit.
    #[arg(long, value_name = "DIR")]
    pub render_icons: Option<PathBuf>,

    /// Write the player wearing each piece of equipment (`<DIR>/<namespace>/<name>.png`) for
    /// the wiki, then quit.
    #[arg(long, value_name = "DIR")]
    pub render_worn: Option<PathBuf>,

    /// Write every variant of every synthesised sound (`<DIR>/<namespace>/<name>-<n>.wav`),
    /// then quit.
    #[arg(long, value_name = "DIR")]
    pub render_sounds: Option<PathBuf>,

    /// Write every piece of music of every theme (`<DIR>/<namespace>/<theme>-<n>.wav`, with
    /// a picture of its waveform and notes in `.png`), then quit.
    #[arg(long, value_name = "DIR")]
    pub render_music: Option<PathBuf>,

    /// Write a view of every biome (`<DIR>/<namespace>/<name>.png`) for the wiki, then quit.
    #[arg(long, value_name = "DIR")]
    pub render_biomes: Option<PathBuf>,

    /// Save a top-down map of the generation (`--size` pixels around `--pos`), then quit.
    #[arg(long, value_name = "PNG")]
    pub map: Option<PathBuf>,

    /// Blocks per pixel of `--map`.
    #[arg(long, default_value_t = 4, value_parser = clap::value_parser!(u32).range(1..=1024))]
    pub map_scale: u32,

    /// Activate a resource pack from the resource packs folder (repeatable; last wins).
    #[arg(long, value_name = "NAME")]
    pub resource_pack: Vec<String>,

    /// Folder containing resource packs.
    #[arg(long, value_name = "DIR", default_value = "resourcepacks")]
    pub resource_packs_dir: PathBuf,

    /// Language: fr, en or lol (otherwise the one chosen in the options).
    #[arg(long, value_parser = strata_core::lang::LANGUAGES)]
    pub lang: Option<String>,

    /// Folder for saves, backups and settings (default: the system's data folder).
    #[arg(long, value_name = "DIR")]
    pub data_dir: Option<PathBuf>,

    /// Run a scripted scene from `assets/bench-scenes/<SCENE>.ron` and write a report
    /// in `perf-reports/`.
    #[arg(long, value_name = "SCENE")]
    pub bench_scene: Option<String>,

    /// Folder where `--bench-scene` writes its report.
    #[arg(long, value_name = "DIR", default_value = "perf-reports")]
    pub report_dir: PathBuf,

    /// Quality preset: very-low, low, medium, high, ultra, ds. For the game, it replaces
    /// the graphics settings; captures and benchmarks default to `high`.
    #[arg(long)]
    pub preset: Option<Preset>,

    /// Graphics API: auto, vulkan or dx12 (Windows). Replaces the setting for this run;
    /// the `WGPU_BACKEND` variable wins over both.
    #[arg(long)]
    pub backend: Option<GraphicsApi>,

    /// Screenshot size `WIDTHxHEIGHT`.
    #[arg(long, value_name = "WxH", value_parser = parse_size, default_value = "1280x720")]
    pub size: (u32, u32),
}

fn parse_numbers<T: std::str::FromStr, const N: usize>(text: &str) -> Result<[T; N], String> {
    let parts: Vec<T> = text
        .split(',')
        .map(|part| {
            part.trim()
                .parse::<T>()
                .map_err(|_| format!("invalid number: `{part}`"))
        })
        .collect::<Result<_, _>>()?;
    parts
        .try_into()
        .map_err(|_| format!("expected {N} comma-separated numbers"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum SlotsMenu {
    Inventory,
    Looks,
    Loom,
    Mount,
    /// The HUD, with companions.
    Companions,
    /// The wheel of orders.
    Orders,
    /// The collection of heads, those of `--lay` found.
    Heads,
}

/// An effect and the seconds left to it, none for a curse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Borne {
    pub effect: Identifier,
    pub seconds: Option<u32>,
}

impl FromStr for Borne {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let (effect, seconds) = match text.split_once('=') {
            Some((effect, seconds)) => (effect, Some(seconds)),
            None => (text, None),
        };
        let seconds = seconds.map(|text| text.parse().map_err(|_| format!("seconds: `{text}`")));
        Ok(Self {
            effect: (effect.parse()).map_err(|e: InvalidIdentifier| e.to_string())?,
            seconds: seconds.transpose()?,
        })
    }
}

/// An item and its dyes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piece {
    pub item: Identifier,
    pub dyes: Vec<Identifier>,
}

impl FromStr for Piece {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let (item, dyes) = text.split_once('=').unwrap_or((text, ""));
        let parse = |id: &str| id.parse().map_err(|e: InvalidIdentifier| e.to_string());
        let dyes = dyes.split('+').filter(|dye| !dye.is_empty());
        Ok(Self {
            item: parse(item)?,
            dyes: dyes.map(parse).collect::<Result<_, _>>()?,
        })
    }
}

fn parse_skin_tab(text: &str) -> Result<SkinTab, String> {
    match text {
        "choose" => Ok(SkinTab::Choose),
        "editor" => Ok(SkinTab::Editor),
        _ => Err("expected `choose` or `editor`".into()),
    }
}

fn parse_world_code(text: &str) -> Result<WorldgenSettings, String> {
    WorldgenSettings::from_code(text).map_err(|error| error.to_string())
}

fn parse_vec3(text: &str) -> Result<[f64; 3], String> {
    parse_numbers(text)
}

fn parse_block(text: &str) -> Result<[i32; 3], String> {
    parse_numbers(text)
}

fn parse_crack(text: &str) -> Result<[i32; 4], String> {
    let crack: [i32; 4] = parse_numbers(text)?;
    match crack[3] {
        0.. => Ok(crack),
        _ => Err("the stage cannot be negative".into()),
    }
}

fn parse_vec2(text: &str) -> Result<[f32; 2], String> {
    parse_numbers(text)
}

fn parse_size(text: &str) -> Result<(u32, u32), String> {
    let (width, height) = text
        .split_once(['x', 'X'])
        .ok_or_else(|| "expected WIDTHxHEIGHT".to_string())?;
    let parse = |v: &str| {
        v.trim()
            .parse::<u32>()
            .ok()
            .filter(|&n| (1..=8192).contains(&n))
    };
    match (parse(width), parse(height)) {
        (Some(w), Some(h)) => Ok((w, h)),
        _ => Err("width and height must be between 1 and 8192".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_negative_positions_and_sizes() {
        let args = Args::parse_from([
            "strata",
            "--pos",
            "-1.5,64,2",
            "--look",
            "-90,-30",
            "--size",
            "640x360",
        ]);
        assert_eq!(args.pos, Some([-1.5, 64.0, 2.0]));
        assert_eq!(args.look, Some([-90.0, -30.0]));
        assert_eq!(args.size, (640, 360));
    }

    #[test]
    fn rejects_malformed_values() {
        assert!(Args::try_parse_from(["strata", "--pos", "1,2"]).is_err());
        assert!(Args::try_parse_from(["strata", "--size", "0x10"]).is_err());
    }
}
