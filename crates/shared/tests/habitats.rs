//! Fishing habitats on the real maps.
use dassie_shared::*;

#[test]
fn water_has_the_habitat_you_would_expect() {
    let Some(m) = content().map("overworld") else { return };
    let near = |spot: &str, want: &str| {
        let s = &m.spots[spot];
        let (x, y) = (s.x as i32, s.y as i32);
        let found: Vec<_> = (0..14).flat_map(|r: i32| (-r..=r).flat_map(move |d| [(x + d, y - r), (x + d, y + r), (x - r, y + d), (x + r, y + d)]))
            .filter_map(|(x, y)| m.fish_habitat(x, y)).collect();
        assert_eq!(found.first(), Some(&want), "{spot}");
    };
    near("woods_pond", "pond");
    near("dock", "shore");
    near("ember_springs", "hot_spring");
    near("lagoon_shore", "pond");
    near("tidepools", "shore");
    let mut seen = std::collections::BTreeMap::new();
    for y in 0..m.height { for x in 0..m.width { if let Some(h) = m.fish_habitat(x, y) { *seen.entry(h).or_insert(0) += 1; } } }
    for h in ["shore", "river", "pond", "deep", "hot_spring"] { assert!(seen.get(h).is_some_and(|n| *n > 40), "{h}: {seen:?}"); }
    for r in ["fern_vale", "clover_meadow"] {
        assert!((0..m.height).any(|y| (0..m.width).any(|x| m.fish_habitat(x, y) == Some("river") && m.region_at(x, y).is_some_and(|q| q == r))), "{r}");
    }
    for c in ["tide_caves", "crystal_grotto"] {
        let m = content().map(c).unwrap();
        assert!((0..m.height).any(|y| (0..m.width).any(|x| m.fish_habitat(x, y) == Some("cave"))), "{c}");
    }
}
