use super::*;

/// The rigs of the base pack.
fn packed() -> Vec<Rig> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let content = crate::content::Content::load(&packs, &PackSet::default()).0;
    content.rigs.iter().map(|(_, _, rig)| rig.clone()).collect()
}

#[test]
fn the_reach_holds_every_pose_and_fits_the_living() {
    let packed = packed();
    assert!(packed.len() >= 2);
    for rig in packed.iter().chain([&rig(), &tilted()]) {
        let [alive, dying] = [false, true].map(|dying| rig.reach(dying));
        play_a_life(rig, 0.01, |time, state| {
            // The dead of `play_a_life` start at 7.5 s.
            let reach = if time > 7.5 { dying } else { alive };
            for corner in corners(rig, &pose(rig, state)) {
                assert!(corner.x.hypot(corner.z) <= reach.radius + 1e-4, "{time}");
                assert!(corner.y >= reach.bottom - 1e-4, "{time}: {corner}");
                assert!(corner.y <= reach.top + 1e-4, "{time}: {corner}");
            }
        });
    }
    for rig in &packed {
        let mut rest = Vec::new();
        rig.rest_pose(&mut rest);
        let still = corners(rig, &rest);
        let wide = still.iter().map(|c| c.x.hypot(c.z)).fold(0.0, f32::max);
        let alive = rig.reach(false);
        // A swimmer lies down: their cloak swings on top, their hat goes ahead.
        assert!(alive.radius < wide + 2.1, "{alive:?} for {wide} at rest");
    }
}

/// A long slide along an axis its tilted parent lays down.
fn tilted() -> Rig {
    let rig = RIG.replace(
        r#"(name: "arm", parent: "body","#,
        r#"(name: "arm", parent: "body", rotation: (90, 0, 20),"#,
    );
    let slide =
        r#"run: (length: 3, tracks: [(role: "hand", channel: Y, center: 24, amplitude: 8),"#;
    make(&rig, &MOVE.replace("run: (length: 3, tracks: [", slide)).unwrap()
}
