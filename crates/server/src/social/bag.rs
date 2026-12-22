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

/// Which slots pay for `count` of `what` (id or `tag:`), cheapest things first. A tag never
/// picks keepsakes; naming an item outright does. `None` if there is not enough.
pub fn pick(c: &Content, inv: &Inventory, what: &str, count: u32) -> Option<Vec<(u8, u32)>> {
    let exact = !what.is_empty() && !what.starts_with("tag:");
    let mut from: Vec<(u32, u32, u8)> = inv.slots.iter().enumerate().filter_map(|(i, s)| {
        let s = s.as_ref()?;
        let ok = if exact { s.item == what } else { c.matches(what, &s.item) && !keepsake(c, &s.item) };
        ok.then(|| (c.item(&s.item).map_or(0, |d| d.sell), s.count, i as u8))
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

/// How many of `what` could be handed over (see `pick`).
pub fn spare(c: &Content, inv: &Inventory, what: &str) -> u32 {
    let exact = !what.is_empty() && !what.starts_with("tag:");
    inv.slots.iter().flatten().filter(|s| if exact { s.item == what } else { c.matches(what, &s.item) && !keepsake(c, &s.item) }).map(|s| s.count).sum()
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
