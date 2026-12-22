//! Player to player trades. Nothing changes hands until both sides have agreed to exactly what
//! is on the table, and then everything does at once.
use super::bag;
use crate::game::*;
use dassie_shared::*;
use std::collections::HashMap;

const START_DIST: f32 = 6.0;
const KEEP_DIST: f32 = 9.0;
const REQUEST_TICKS: u64 = 30 * TICK_HZ as u64;
const MAX_STACKS: usize = 12;

#[derive(Default)]
pub struct State {
    /// Who asked whom, and when.
    asked: HashMap<PlayerId, (PlayerId, u64)>,
    trades: Vec<Trade>,
}

struct Trade {
    who: [PlayerId; 2],
    sides: [Side; 2],
    /// Which table this is: moves on with every change, so a yes to an older one can be told apart.
    rev: u32,
}

impl Trade {
    /// Any change needs a fresh yes from both, to what is there now.
    fn changed(&mut self) {
        self.rev += 1;
        for side in &mut self.sides { side.accepted = false; }
    }
}

#[derive(Clone, Default)]
struct Side { pebbles: u32, slots: Vec<(u8, Stack)>, accepted: bool }

fn seat(g: &Game, p: PlayerId) -> Option<(usize, usize)> {
    g.social.trade.trades.iter().enumerate().find_map(|(i, t)| t.who.iter().position(|w| *w == p).map(|s| (i, s)))
}

fn together(g: &Game, a: PlayerId, b: PlayerId, dist: f32) -> bool {
    let Some(o) = g.players.get(&b).filter(|o| o.lingering.is_none()) else { return false };
    g.is_near(a, &o.save.zone, o.body.x, o.body.y, dist)
}

/// TradeRequest, TradeOffer, TradeAccept, TradeAgree.
pub fn handle(g: &mut Game, p: PlayerId, m: ClientMsg) {
    match m {
        ClientMsg::TradeRequest(other) => ask(g, p, other),
        ClientMsg::TradeOffer { pebbles, slots } => offer(g, p, pebbles, &slots),
        ClientMsg::TradeAccept(yes) => match (seat(g, p), yes) {
            // Says yes, but not to what: show the table again.
            (Some((i, _)), true) => show(g, i),
            (Some((i, _)), false) => close(g, i, "The trade was called off."),
            // Answering a request without an open trade.
            (None, yes) => {
                let Some(from) = asker(g, p) else { return };
                if yes { return ask(g, p, from); }
                g.social.trade.asked.remove(&from);
                g.notice(from, NoticeKind::Info, format!("{} would rather not trade just now.", g.name(p)));
            }
        },
        ClientMsg::TradeAgree(rev) => {
            let Some((i, s)) = seat(g, p) else { return };
            let t = &mut g.social.trade.trades[i];
            if rev != t.rev { return show(g, i); }
            t.sides[s].accepted = true;
            if t.sides.iter().all(|s| s.accepted) { settle(g, i); } else { show(g, i); }
        }
        _ => {}
    }
}

/// Whoever most recently asked `p` to trade.
fn asker(g: &Game, p: PlayerId) -> Option<PlayerId> { g.social.trade.asked.iter().filter(|(_, (to, _))| *to == p).max_by_key(|(_, (_, t))| *t).map(|(from, _)| *from) }

fn ask(g: &mut Game, p: PlayerId, other: PlayerId) {
    if p == other || !g.players.contains_key(&other) || seat(g, p).is_some() { return; }
    if !together(g, p, other, START_DIST) { return g.notice(p, NoticeKind::Info, "Stand a bit closer to trade."); }
    if seat(g, other).is_some() { return g.notice(p, NoticeKind::Info, format!("{} is in the middle of a trade.", g.name(other))); }
    if g.social.trade.asked.get(&other).is_some_and(|(to, _)| *to == p) {
        for w in [p, other] { g.social.trade.asked.remove(&w); }
        g.social.trade.trades.push(Trade { who: [other, p], sides: Default::default(), rev: 1 });
        return show(g, g.social.trade.trades.len() - 1);
    }
    let now = g.tick;
    // Asking the same person again straight away is just impatience.
    if g.social.trade.asked.insert(p, (other, now)).is_some_and(|(to, t)| to == other && now < t + 3 * TICK_HZ as u64) { return; }
    if !crate::systems::chat::allowed(g, p, 1.0) { return g.notice(p, NoticeKind::Info, "Give everyone a moment to answer."); }
    g.send(other, ServerMsg::TradeRequested { from: p, name: g.name(p) });
    g.notice(p, NoticeKind::Info, format!("You asked {} to trade.", g.name(other)));
}

fn offer(g: &mut Game, p: PlayerId, pebbles: u32, slots: &[(u8, u32)]) {
    let Some((i, s)) = seat(g, p) else { return };
    let c = g.c;
    let slots = bag::merge(slots);
    let Some(save) = g.save(p) else { return };
    let mut inv = save.inventory.clone();
    let mut items = vec![];
    let mut ok = pebbles <= save.pebbles && slots.len() <= MAX_STACKS;
    for (slot, n) in slots {
        match bag::take(&mut inv, slot, n) { Some(st) if !bag::keepsake(c, &st.item) => items.push((slot, st)), _ => ok = false }
    }
    if ok {
        let t = &mut g.social.trade.trades[i];
        t.sides[s] = Side { pebbles, slots: items, accepted: false };
        t.changed();
    } else {
        g.notice(p, NoticeKind::Info, "That can't go on the table.");
    }
    show(g, i);
}

fn show(g: &Game, i: usize) {
    let t = &g.social.trade.trades[i];
    let side = |s: &Side| TradeSide { pebbles: s.pebbles, items: s.slots.iter().map(|x| x.1.clone()).collect(), accepted: s.accepted };
    for (me, them) in [(0, 1), (1, 0)] {
        g.send(t.who[me], ServerMsg::Trade(Some(TradeState { with: g.name(t.who[them]), mine: side(&t.sides[me]), theirs: side(&t.sides[them]), rev: t.rev })));
    }
}

fn close(g: &mut Game, i: usize, why: &str) {
    let t = g.social.trade.trades.swap_remove(i);
    for p in t.who { g.send(p, ServerMsg::Trade(None)); g.notice(p, NoticeKind::Info, why); }
}

/// What is left of a bag and purse after handing over a side; `None` if it is not all there any more.
fn without(g: &Game, p: PlayerId, side: &Side) -> Option<(Inventory, u32)> {
    let s = g.save(p)?;
    let mut inv = s.inventory.clone();
    for (slot, st) in &side.slots { if bag::take(&mut inv, *slot, st.count)?.item != st.item { return None; } }
    Some((inv, s.pebbles.checked_sub(side.pebbles)?))
}

/// Both said yes: swap everything, or nothing.
fn settle(g: &mut Game, i: usize) {
    let c = g.c;
    let (who, sides) = { let t = &g.social.trade.trades[i]; (t.who, t.sides.clone()) };
    let (Some(mut a), Some(mut b)) = (without(g, who[0], &sides[0]), without(g, who[1], &sides[1])) else { return stale(g, i) };
    for (bag_and_purse, incoming, p, o) in [(&mut a, &sides[1], who[0], who[1]), (&mut b, &sides[0], who[1], who[0])] {
        let fits = incoming.slots.iter().all(|(_, st)| bag::add(c, &mut bag_and_purse.0, &st.item, st.count) == 0);
        match bag_and_purse.1.checked_add(incoming.pebbles) {
            Some(n) if fits => bag_and_purse.1 = n,
            _ => {
                for s in &mut g.social.trade.trades[i].sides { s.accepted = false; }
                g.notice(p, NoticeKind::Warn, "Your bag is too full for this trade.");
                g.notice(o, NoticeKind::Warn, format!("{}'s bag is too full for this trade.", g.name(p)));
                return show(g, i);
            }
        }
    }
    for (p, (inv, purse), incoming) in [(who[0], a, &sides[1]), (who[1], b, &sides[0])] {
        if let Some(s) = g.save_mut(p) { s.inventory = inv; s.pebbles = purse; }
        g.sync_inventory(p);
        g.sync_money(p);
        g.fx_on(p, Fx::Hearts);
        let got: Vec<(Id, u32)> = incoming.slots.iter().map(|(_, st)| (st.item.clone(), st.count)).collect();
        for (item, count) in &got { g.emit(p, GameEvent::Obtained { item: item.clone(), count: *count }); }
        if !got.is_empty() { g.send(p, ServerMsg::Gained(got)); }
    }
    g.save_now = true;
    close(g, i, "A fine trade! Everybody's happy.");
}

/// Something on the table is no longer in the bag it came from.
fn stale(g: &mut Game, i: usize) {
    let who = g.social.trade.trades[i].who;
    for (s, p) in who.into_iter().enumerate() {
        let gone = without(g, p, &g.social.trade.trades[i].sides[s]).is_none();
        let side = &mut g.social.trade.trades[i].sides[s];
        if gone { *side = Side::default(); }
    }
    g.social.trade.trades[i].changed();
    show(g, i);
}

pub fn tick(g: &mut Game) {
    if !g.tick.is_multiple_of(TICK_HZ as u64 / 3) { return; }
    let now = g.tick;
    g.social.trade.asked.retain(|_, (_, t)| now < *t + REQUEST_TICKS);
    for i in (0..g.social.trade.trades.len()).rev() {
        let [a, b] = g.social.trade.trades[i].who;
        if !together(g, a, b, KEEP_DIST) || !together(g, b, a, KEEP_DIST) { close(g, i, "The trade was called off: too far apart."); continue; }
        let sides = &g.social.trade.trades[i].sides;
        if without(g, a, &sides[0]).is_none() || without(g, b, &sides[1]).is_none() { stale(g, i); }
    }
}
pub fn on_event(_g: &mut Game, _p: PlayerId, _e: &GameEvent) {}
pub fn on_join(g: &mut Game, p: PlayerId) {
    // A reconnecting client has lost its trade window.
    if let Some((i, _)) = seat(g, p) { close(g, i, "The trade was called off."); }
}
pub fn on_leave(g: &mut Game, p: PlayerId) {
    if let Some((i, _)) = seat(g, p) { close(g, i, "The trade was called off."); }
    g.social.trade.asked.retain(|from, (to, _)| *from != p && *to != p);
}
pub fn on_new_day(_g: &mut Game) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;
    use rand::{Rng, SeedableRng, rngs::SmallRng};

    fn pair() -> (Game, PlayerId, PlayerId) {
        let mut g = game();
        let ((a, ra), (b, rb)) = (join(&mut g, "Ada"), join(&mut g, "Bo"));
        // Keep the queues open for the length of the test.
        std::mem::forget((ra, rb));
        for p in [a, b] { g.save_mut(p).unwrap().inventory.slots[20] = Some(Stack { item: if p == a { "wood" } else { "stone" }.into(), count: 50 }); }
        (g, a, b)
    }
    fn start(g: &mut Game, a: PlayerId, b: PlayerId) {
        dispatch(g, a, ClientMsg::TradeRequest(b));
        dispatch(g, b, ClientMsg::TradeRequest(a));
    }
    fn table(g: &mut Game, p: PlayerId, pebbles: u32, slots: &[(u8, u32)]) { dispatch(g, p, ClientMsg::TradeOffer { pebbles, slots: slots.to_vec() }); }
    fn rev(g: &Game, p: PlayerId) -> u32 { seat(g, p).map_or(0, |(i, _)| g.social.trade.trades[i].rev) }
    /// Agrees to the table as it is now.
    fn yes(g: &mut Game, p: PlayerId) { let rev = rev(g, p); dispatch(g, p, ClientMsg::TradeAgree(rev)); }

    #[test]
    fn a_yes_to_an_older_table_counts_for_nothing() {
        let (mut g, a, b) = pair();
        start(&mut g, a, b);
        table(&mut g, b, 0, &[(20, 50)]);
        table(&mut g, a, 200, &[]);
        let seen = rev(&g, a);
        // Bo takes the stone back just as Ada's yes is on its way.
        table(&mut g, b, 0, &[]);
        dispatch(&mut g, a, ClientMsg::TradeAgree(seen));
        dispatch(&mut g, a, ClientMsg::TradeAccept(true));
        yes(&mut g, b);
        assert_eq!((g.save(a).unwrap().pebbles, g.save(b).unwrap().pebbles), (500, 500));
        yes(&mut g, a);
        assert_eq!(g.save(b).unwrap().pebbles, 700);
    }

    #[test]
    fn swaps_both_ways() {
        let (mut g, a, b) = pair();
        start(&mut g, a, b);
        table(&mut g, a, 100, &[(20, 30)]);
        table(&mut g, b, 0, &[(20, 50)]);
        yes(&mut g, a);
        // A last-second change needs a new yes.
        table(&mut g, b, 0, &[(20, 1)]);
        yes(&mut g, b);
        assert_eq!(g.count_item(a, "stone"), 0);
        yes(&mut g, a);
        assert_eq!((g.count_item(a, "wood"), g.count_item(a, "stone"), g.save(a).unwrap().pebbles), (20, 1, 400));
        assert_eq!((g.count_item(b, "wood"), g.count_item(b, "stone"), g.save(b).unwrap().pebbles), (30, 49, 600));
        assert!(g.social.trade.trades.is_empty());
        yes(&mut g, a);
        yes(&mut g, b);
        assert_eq!(g.count_item(b, "wood"), 30);
    }

    #[test]
    fn spending_what_is_on_the_table_voids_it() {
        let (mut g, a, b) = pair();
        start(&mut g, a, b);
        table(&mut g, a, 500, &[(20, 30)]);
        yes(&mut g, b);
        g.take_slot(a, 20, 40);
        g.pay(a, Currency::Pebbles, 1);
        yes(&mut g, a);
        assert_eq!((g.count_item(b, "wood"), g.save(b).unwrap().pebbles), (0, 500));
        assert_eq!(g.social.trade.trades.len(), 1);
        yes(&mut g, a);
        yes(&mut g, b);
        assert_eq!((g.count_item(b, "wood"), g.count_item(a, "wood")), (0, 10));
    }

    #[test]
    fn no_room_or_too_far_means_no_trade() {
        let (mut g, a, b) = pair();
        start(&mut g, a, b);
        for (i, s) in g.save_mut(b).unwrap().inventory.slots.iter_mut().enumerate() { if i != 20 { *s = Some(Stack { item: "quartz".into(), count: 99 }); } }
        table(&mut g, a, 0, &[(20, 5)]);
        yes(&mut g, a);
        yes(&mut g, b);
        assert_eq!(g.count_item(b, "wood"), 0);
        put(&mut g, a, 20.0, 20.0);
        run(&mut g, 12);
        assert!(g.social.trade.trades.is_empty());
        table(&mut g, a, 0, &[(0, 1)]);
        dispatch(&mut g, a, ClientMsg::TradeRequest(b));
        assert!(g.social.trade.asked.is_empty());
    }

    #[test]
    fn random_haggling_conserves_everything() {
        let (mut g, a, b) = pair();
        let total = |g: &Game| ["wood", "stone", "axe_1", ""].map(|i| g.count_item(a, i) + g.count_item(b, i));
        let purses = |g: &Game| g.save(a).unwrap().pebbles + g.save(b).unwrap().pebbles;
        let (items, money) = (total(&g), purses(&g));
        let mut r = SmallRng::seed_from_u64(5);
        for _ in 0..20_000 {
            let (p, o) = if r.random() { (a, b) } else { (b, a) };
            match r.random_range(0..12) {
                0 => dispatch(&mut g, p, ClientMsg::TradeRequest(o)),
                1..5 => {
                    let slots = (0..r.random_range(0..4)).map(|_| (r.random_range(0..45), r.random_range(0..60))).collect();
                    dispatch(&mut g, p, ClientMsg::TradeOffer { pebbles: r.random_range(0..700), slots });
                }
                5..10 => yes(&mut g, p),
                10 => dispatch(&mut g, p, ClientMsg::MoveStack { from: SlotRef::Bag(r.random_range(0..40)), to: SlotRef::Bag(r.random_range(0..40)), count: r.random_range(0..9) }),
                _ => if r.random_range(0..9) == 0 { dispatch(&mut g, p, ClientMsg::TradeAccept(false)) },
            }
            g.tick += 1;
            assert_eq!((total(&g), purses(&g)), (items, money));
        }
        assert!(g.count_item(a, "stone") > 0 || g.count_item(b, "wood") > 0, "some trades went through");
    }
}
