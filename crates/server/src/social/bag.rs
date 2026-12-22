//! Pure inventory arithmetic, so multi-item exchanges can be tried on a copy and committed whole.
use dassie_shared::*;

pub fn stack_max(c: &Content, item: &str) -> u32 { c.item(item).map_or(1, |d| d.stack.max(1)) }

/// Adds as much as fits; returns the rest.
pub fn add(c: &Content, inv: &mut Inventory, item: &str, count: u32) -> u32 {
    let max = stack_max(c, item);
    let mut left = count;
    for st in inv.slots.iter_mut().flatten().filter(|s| s.item == item) {
        let n = left.min(max.saturating_sub(st.count));
        st.count += n;
        left -= n;
    }
    for slot in inv.slots.iter_mut().filter(|s| s.is_none()) {
        if left == 0 { break; }
        let n = left.min(max);
        *slot = Some(Stack { item: item.into(), count: n });
        left -= n;
    }
    left
}

/// Takes exactly `count` from one slot, or nothing.
pub fn take(inv: &mut Inventory, slot: u8, count: u32) -> Option<Stack> {
    let cell = inv.slots.get_mut(slot as usize)?;
    let st = cell.as_mut()?;
    if count == 0 || st.count < count { return None; }
    st.count -= count;
    let out = Stack { item: st.item.clone(), count };
    if st.count == 0 { *cell = None; }
    Some(out)
}

/// `(slot, count)` pairs with repeats of a slot added up and zero counts dropped.
pub fn merge(slots: &[(u8, u32)]) -> Vec<(u8, u32)> {
    let mut out: Vec<(u8, u32)> = vec![];
    for &(s, n) in slots {
        if n == 0 { continue; }
        match out.iter_mut().find(|o| o.0 == s) { Some(o) => o.1 = o.1.saturating_add(n), None => out.push((s, n)) }
    }
    out
}

/// Tools, gear and story things stay with their owner.
pub fn keepsake(c: &Content, item: &str) -> bool {
    c.item(item).is_none_or(|d| matches!(d.kind, ItemKind::Tool { .. } | ItemKind::Gear | ItemKind::Quest))
}

/// `count` pieces as stacks no bigger than the item allows.
pub fn stacks(c: &Content, item: &str, count: u32) -> Vec<Stack> {
    let max = stack_max(c, item);
    let mut out = vec![];
    let mut left = count;
    while left > 0 {
        let n = left.min(max);
        out.push(Stack { item: item.into(), count: n });
        left -= n;
    }
    out
}

/// "3 Wood", "Wood".
pub fn words(c: &Content, item: &str, count: u32) -> String {
    let name = c.item(item).map_or(item, |d| d.name.as_str());
    if count == 1 { name.into() } else { format!("{count} {name}") }
}

/// Which slots pay for `count` of `what` (id or `tag:`), the least precious things first. A tag never
/// picks what is not `spendable`; naming an item outright does. `None` if there is not enough.
pub fn pick(c: &Content, inv: &Inventory, what: &str, count: u32) -> Option<Vec<(u8, u32)>> {
    // What no shop will buy is priceless, not worthless.
    let worth = |i: &str| c.item(i).map_or((u32::MAX, 0), |d| (if d.sell == 0 { u32::MAX } else { d.sell }, d.rarity));
    let mut from: Vec<((u32, u32), u32, u8)> = inv.slots.iter().enumerate().filter_map(|(i, s)| {
        let s = s.as_ref()?;
        c.pays_for(what, &s.item).then(|| (worth(&s.item), s.count, i as u8))
    }).collect();
    from.sort_unstable();
    let mut left = count;
    let mut out = vec![];
    for (_, n, slot) in from {
        if left == 0 { break; }
        let n = n.min(left);
        out.push((slot, n));
        left -= n;
    }
    (left == 0).then_some(out)
}

/// What `pick` chose, in words: "2 Cowrie and Sea Glass".
pub fn list(c: &Content, inv: &Inventory, from: &[(u8, u32)]) -> String {
    let mut sum: Vec<(&str, u32)> = vec![];
    for (slot, n) in from {
        let Some(st) = inv.slots.get(*slot as usize).and_then(|s| s.as_ref()) else { continue };
        match sum.iter_mut().find(|x| x.0 == st.item) { Some(x) => x.1 += n, None => sum.push((&st.item, *n)) }
    }
    let mut names: Vec<String> = sum.into_iter().map(|(i, n)| words(c, i, n)).collect();
    let last = names.pop().unwrap_or_default();
    if names.is_empty() { last } else { format!("{} and {last}", names.join(", ")) }
}

/// How many of `what` could be handed over (see `pick`).
pub fn spare(c: &Content, inv: &Inventory, what: &str) -> u32 {
    inv.slots.iter().flatten().filter(|s| c.pays_for(what, &s.item)).map(|s| s.count).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::fixture;

    #[test]
    fn tags_spare_tools_and_take_the_cheapest() {
        let mut c = fixture();
        for i in ["axe_1", "wood", "hardwood"] { c.items.get_mut(i).unwrap().tags = vec!["wooden".into()]; }
        let st = |i: &str, n| Some(Stack { item: i.into(), count: n });
        let inv = Inventory { slots: vec![st("axe_1", 1), st("hardwood", 3), st("wood", 2), None] };
        assert_eq!(spare(&c, &inv, "tag:wooden"), 5);
        assert_eq!(pick(&c, &inv, "tag:wooden", 4), Some(vec![(2, 2), (1, 2)]));
        assert_eq!(pick(&c, &inv, "tag:wooden", 6), None);
        assert_eq!(pick(&c, &inv, "axe_1", 1), Some(vec![(0, 1)]));
    }

    #[test]
    fn a_general_request_never_takes_treasures() {
        let mut c = fixture();
        for i in ["mossy_egg", "sun_pearl", "quartz", "tuna", "plush_seal", "scallop"] { c.items.get_mut(i).unwrap().tags = vec!["shiny".into()]; }
        c.items.get_mut("tuna").unwrap().rarity = 5;
        c.items.get_mut("plush_seal").unwrap().sell = 0;
        let st = |i: &str| Some(Stack { item: i.into(), count: 1 });
        let inv = Inventory { slots: ["mossy_egg", "sun_pearl", "tuna", "plush_seal", "quartz", "scallop"].map(st).to_vec() };
        assert_eq!(spare(&c, &inv, "tag:shiny"), 3);
        assert_eq!(pick(&c, &inv, "tag:shiny", 3), Some(vec![(5, 1), (4, 1), (3, 1)]), "what cannot be sold goes last");
        assert_eq!(pick(&c, &inv, "tag:shiny", 4), None);
        assert_eq!(pick(&c, &inv, "mossy_egg", 1), Some(vec![(0, 1)]), "asked for by name");
        assert_eq!(list(&c, &inv, &[(5, 1), (4, 1)]), "scallop and quartz");
    }

    #[test]
    fn add_and_take_conserve() {
        let c = fixture();
        let mut inv = Inventory { slots: vec![None; 2] };
        assert_eq!(add(&c, &mut inv, "wood", 250), 52);
        assert_eq!(take(&mut inv, 0, 100), None);
        assert_eq!(take(&mut inv, 0, 99).unwrap().count, 99);
        assert_eq!(take(&mut inv, 9, 1), None);
        assert_eq!(merge(&[(1, 2), (0, 0), (1, u32::MAX)]), [(1, u32::MAX)]);
    }
}
