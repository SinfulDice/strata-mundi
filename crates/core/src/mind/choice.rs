//! Which behaviour wins: the heaviest, but one that goes on is only left for another that is
//! clearly better, and even more so in its first moments.

/// What another needs over the one going on, and over one that has just begun.
const STICK: f32 = 5.0;
const FRESH: f32 = 25.0;

/// The behaviour going on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Going {
    pub index: usize,
    pub fresh: bool,
}

/// `scores`: the behaviours in the order of the mind, 0 for one that makes no sense now.
/// Equal, the first wins.
pub fn choose(
    scores: impl IntoIterator<Item = (usize, f32)>,
    going: Option<Going>,
) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for (index, score) in scores {
        let bonus = match going {
            Some(going) if going.index == index && going.fresh => FRESH,
            Some(going) if going.index == index => STICK,
            _ => 0.0,
        };
        let total = score + bonus;
        if score > 0.0 && best.is_none_or(|(_, best)| total > best) {
            best = Some((index, total));
        }
    }
    best.map(|(index, _)| index)
}
