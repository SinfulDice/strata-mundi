use super::BlockInfo;
use std::path::Path;
use std::sync::Arc;
use strata_core::content::Content;
use strata_core::pack::PackSet;

fn info() -> BlockInfo {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let (content, _) = Content::load(&packs, &PackSet::default());
    BlockInfo::new(Arc::new(content))
}

fn usable(info: &BlockInfo, id: &str) -> bool {
    let block = info.content.blocks.key(&id.parse().unwrap()).unwrap();
    info.is_usable(block)
}

#[test]
fn a_book_gives_way_to_beds_tents_and_containers() {
    let info = info();
    for id in [
        "strata:chest",
        "strata:red_bed",
        "strata:red_bed_head",
        "strata:tent",
        "strata:sleeping_bag",
    ] {
        assert!(usable(&info, id), "{id}");
    }
    assert!(!usable(&info, "strata:stone"));
}
