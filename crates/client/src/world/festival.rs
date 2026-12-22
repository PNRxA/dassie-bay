//! What stands in the middle of a festival: somewhere to bring a dish, float a lantern,
//! light a rocket or ask what to do. The server knows the rules; this is the furniture.
use super::interact::{Act, Aim};
use super::paint::{SortList, sprite};
use super::*;

/// Tiles from the middle that reach the table.
const NEAR: f32 = 2.4;

/// The festival on right now and the middle of its grounds, if this map holds it.
pub(super) fn here(map: &WorldMap, s: &ClientState) -> Option<(&'static FestivalDef, Vector2)> {
    if map.id != "overworld" { return None; }
    let f = content().festivals.get(s.world.festival.as_ref()?)?;
    let q = map.spots.get(&f.spot)?;
    Some((f, v2(q.x, q.y)))
}

/// What taking part does, given what is in our hand: the prompt, and the slot to offer.
fn offer(f: &FestivalDef, held: Option<(u8, &str)>) -> Option<(String, Option<u8>)> {
    let c = content();
    Some(match &f.activity {
        FestivalActivity::Potluck { .. } => match held.and_then(|(i, q)| Some((i, c.item(q)?))).filter(|(_, d)| matches!(d.kind, ItemKind::Food { .. })) {
            Some((i, d)) => (format!("Share {} with everyone", d.name.to_lowercase()), Some(i)),
            None => ("Hold a dish to share it".into(), None),
        },
        FestivalActivity::Lanterns => ("Float a lantern".into(), None),
        FestivalActivity::Fireworks => ("Light a firework".into(), None),
        // The stage speaks for itself.
        FestivalActivity::Choir { .. } => return None,
        _ => (format!("Ask about {}", f.name), None),
    })
}

/// Pieces to draw: atlas, sprite, offset from the middle in px.
fn pieces(f: &FestivalDef) -> &'static [(&'static str, &'static str, f32, f32)] {
    match f.activity {
        FestivalActivity::Potluck { .. } => &[("furniture", "picnic_table_0", -32.0, 8.0), ("furniture", "picnic_table_0", 0.0, 8.0)],
        FestivalActivity::Lanterns => &[("furniture", "paper_lantern_0", -24.0, 4.0), ("furniture", "paper_lantern_0", -8.0, 8.0), ("furniture", "paper_lantern_0", 8.0, 4.0)],
        FestivalActivity::Fireworks => &[("objects", "crate_obj", -16.0, 8.0), ("objects", "barrel_obj", 0.0, 7.0)],
        FestivalActivity::Choir { .. } => &[],
        _ => &[("furniture", "festival_stall_0", -16.0, 8.0)],
    }
}

impl World {
    pub(super) fn festival_aim(&self, map: &WorldMap, s: &ClientState) -> Option<(f32, Aim)> {
        let (f, q) = here(map, s)?;
        let dist = (q - v2(self.pred.body.x, self.pred.body.y)).length();
        if dist > NEAR { return None; }
        let held = s.me.inventory.slots.get(s.held_slot as usize).and_then(|x| x.as_ref()).map(|x| (s.held_slot, x.item.as_str()));
        let (label, slot) = offer(f, held)?;
        Some((dist - 1.0, Aim { at: q * PX, label, act: Act::Send(ClientMsg::FestivalJoin { slot }) }))
    }

    pub(super) fn draw_festival(&mut self, map: &WorldMap, s: &ClientState, area: Rect2, list: &mut SortList) {
        let Some((f, q)) = here(map, s) else { return };
        let mid = (q * PX).round();
        if !area.grow(80.0).contains_point(mid) { return; }
        for (atlas, name, x, y) in pieces(f) {
            let Some(fr) = self.art.frame(atlas, name) else { continue };
            let at = mid + v2(*x, *y);
            list.push(at.y, sprite(fr, 0, at, false, WHITE));
            if *name == "paper_lantern_0" { self.lights.add(at + v2(8.0, -16.0), 2.2, light_color("paper_lantern")); }
        }
        if !matches!(f.activity, FestivalActivity::Potluck { .. }) { return; }
        let foods = f.shop.iter().map(|x| x.item.as_str()).filter(|i| content().item(i).is_some_and(|d| matches!(d.kind, ItemKind::Food { .. })));
        for (i, item) in foods.take(4).enumerate() {
            let Some(fr) = self.art.frame("items", item) else { continue };
            let (w, h) = (fr.1.w as f32, fr.1.h as f32);
            let mut sp = sprite(fr, 0, mid, false, WHITE);
            sp.dst = Rect2::new((mid + v2(-30.0 + i as f32 * 16.0 + (12.0 - w) / 2.0, -10.0 - h)).round(), v2(w, h));
            list.push(mid.y + 8.2, sp);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_festival_can_be_joined() {
        let c = content();
        let map = &c.maps["overworld"];
        for f in c.festivals.values() {
            assert!(map.spots.contains_key(&f.spot), "{}", f.id);
            let (food, wood) = (offer(f, Some((3, "fruit_salad"))), offer(f, Some((3, "wood"))));
            match f.activity {
                FestivalActivity::Potluck { .. } => assert!(food.is_some_and(|x| x.1 == Some(3)) && wood.is_some_and(|x| x.1.is_none())),
                FestivalActivity::Choir { .. } => assert!(food.is_none() && c.maps["overworld"].objects.iter().any(|o| o.kind == "choir_stage")),
                _ => assert!(food.is_some_and(|x| x.1.is_none())),
            }
        }
    }
}
