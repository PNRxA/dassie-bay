use dassie_shared::*;
use std::collections::*;
fn way(m: &WorldMap, blocked: &Blocked, caps: &MoveCaps, from: (f32, f32), to: (f32, f32)) -> Option<usize> {
    let open = |t: (i32, i32)| t.0 >= 0 && t.1 >= 0 && t.0 < m.width && t.1 < m.height && passable(m, blocked, caps, t.0, t.1);
    let near = |q: (f32, f32)| { let (x, y) = (q.0.floor() as i32, q.1.floor() as i32);
        (-3..=3).flat_map(|a| (-3..=3).map(move |b| (x + a, y + b))).filter(|t| open(*t)).min_by_key(|t| (t.0 - x).pow(2) + (t.1 - y).pow(2)) };
    let (from, to) = (near(from)?, near(to)?);
    let mut seen = HashSet::from([from]); let mut next = VecDeque::from([(from, 0)]);
    while let Some((t, n)) = next.pop_front() { if t == to { return Some(n); }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { let q = (t.0 + dx, t.1 + dy); if open(q) && seen.insert(q) { next.push_back((q, n + 1)); } } }
    None
}
#[test] fn gear() {
    let c = content();
    for w in c.walks.values() { let m = c.map(&w.zone).unwrap(); let n = &c.npcs[&w.npc];
        let mut begins: BTreeSet<&Id> = BTreeSet::new();
        for h in w.hours.0..w.hours.1 { begins.insert(&n.schedule.iter().rev().find(|e| e.hour <= h).or(n.schedule.last()).unwrap().spot); }
        let done = |x: &str| w.after_project.as_ref().is_some_and(|p| project_of(p) == project_of(x));
        let b = Blocked::build(c, m, &done, &|_| false, []);
        for s in begins { let spots: Vec<_> = [s].into_iter().chain(w.stops.iter().map(|s| &s.0)).chain([&w.end]).map(|s| (m.spots[s].x, m.spots[s].y)).collect();
            let r: Vec<_> = [(false,false),(false,true),(true,false),(true,true)].iter().map(|(deep,climb)| { let k = MoveCaps { deep: *deep, climb: *climb, ..Default::default() }; spots.windows(2).map(|s| way(m, &b, &k, s[0], s[1])).collect::<Option<Vec<_>>>().map(|l| l.iter().sum::<usize>()) }).collect();
            if r[0].is_none() || r[0] != r[3] { println!("{} from {s}: none {:?} climb {:?} deep {:?} both {:?}", w.id, r[0], r[1], r[2], r[3]); } } }
}
