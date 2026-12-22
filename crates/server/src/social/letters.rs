//! Post from the neighbours, sent when a friendship reaches a milestone and to welcome newcomers.
use crate::game::*;
use dassie_shared::*;

/// (npc, subject, body, present), sent at friendship level 5.
const HALFWAY: [(&str, &str, &str, (&str, u32)); 26] = [
    ("bronwyn", "I wrote this down so I'd remember", "Dear {name}, I had something important to say and walked all the way to the pond before it left me. It came back! It's this: the bay is better with you in it. Please keep this letter in case I forget I sent it. I may send another.", ("flower_bouquet", 1)),
    ("tilly", "From the good end of the field", "{name}, I put a row aside for you this year. You don't have to weed it. That's the present. Well, that and what's in the envelope. Mind the soil, it gets everywhere. Tilly", ("strawberry_seeds", 8)),
    ("rexford", "A pastry crisis (solved)", "My dear {name}! Last night the croissants refused to rise. I despaired. I lay on the floor. Then I thought, what would {name} do? You would have a biscuit. So I did. Triumph! Yours, dustily, Rexford", ("strawberry_cake", 1)),
    ("stig", "Spare parts", "{name}. Had some bars left over. Not saying I made them for you. They were just left over in a box with your name on. Look after your tools. Stig", ("iron_bar", 3)),
    ("pterry", "Special delivery, no stamp", "Dear {name}, usually I only carry letters. It turns out writing one is much harder! I have crossed out nine beginnings. Anyway. Yours is my favourite door to land at, and only partly because of the perch. Pterry (not a dinosaur, still a friend)", ("feather", 5)),
    ("ankie", "Sorry about the fence", "Hi {name}! You may not have noticed that your fence was ever broken, and if so please ignore this letter. If you did notice: I turned round too fast. I've enclosed something sturdier than the fence was. Love, Ankie", ("wooden_bench", 1)),
    ("veloria", "URGENT (it's about hats)", "Darling {name}, quick note, no time, scissors in other claw. I saw this and thought of you immediately, which never happens, I normally think of me. Wear it. Don't argue. Kisses, V.", ("red_scarf", 1)),
    ("parker", "A tune with your name in it", "Hey {name}. I've been working on a slow one. It goes up at the end the way you do when you say hello. It isn't finished, but I didn't want to wait to tell you. Keep humming. Parker", ("music_stand", 1)),
    ("saltwick", "The true account of the whale", "Ahoy {name}! In my last telling the whale was the size of a church. I must be honest with a friend: it was the size of TWO churches. Found this in my coat from that very voyage. Your captain, Saltwick", ("message_bottle", 2)),
    ("pip", "HELLO", "HELLO {name}! Coralie helped with the spelling. I can hold my breath for eleven now. This is my second best shell. The best one is mine but you can come and look at it. FROM PIP", ("conch", 1)),
    ("coralie", "Don't make a thing of it", "{name}. Caught too many. These would only have gone to Flop, and he names them. Eat something. Coralie", ("grilled_sardines", 3)),
    ("moss", "A small stillness", "Dear {name}, today the steam went straight up, and I thought of you, unhurried. There is a warm place at the pool with your shape in it. Nothing is needed from you there. Moss", ("scented_candle", 1)),
    ("nerida", "Preliminary findings", "Dear {name}, I have now observed you over several weeks. Results: kind (n = every time). Curious. Rarely dry. I would like to continue the study indefinitely, if the subject agrees. Regards, Dr. Nerida", ("aquarium_small", 1)),
    ("flop", "Signed photo (no photo)", "{name}!! It's me!! I was going to send a signed picture but I kept moving. So here's a medal instead, or a thing shaped a bit like one. You're my second favourite slider. That's huge. FLOP", ("polished_pebble", 1)),
    ("bristle", "The light, and so on", "{name}. I don't write much. The nights are long up here and I used to count the turns of the lamp. Lately I count who's come up the stairs. You're most of the number. Thank you. Bristle", ("candle", 2)),
    ("selkie", "Folded inside a shell", "{name}, the tide told me a story last night and it had you in it. I won't say how it ends. I will say that you were humming. Come to the lagoon when the moon is fat. S.", ("moonstone", 1)),
    ("dassington", "A point of scholarship", "My dear {name}, I enclose further proof that hyraxes are cousins of the elephant (see my toenails, page 40). You are the first person to read as far as page 40. I was so moved I had to sit on the catalogue. Yours, Prof. Dassington", ("ammonite", 1)),
    ("nibbles", "Valued customer!!", "Dear {name}, congratulations! You have been chosen as Customer of the Month out of a list of one. Your prize is attached, retail value considerable. No refunds, only hugs. Nibbles, Proprietor", ("honey_toast", 3)),
    ("boulder", "Rock", "{name}. Found a good rock. You should have it. Boulder", ("amethyst", 2)),
    ("clementine", "Pressed between two leaves", "Dear {name}, the woods have started going quiet when you walk in, the polite sort of quiet, like when a friend sits down. I thought you'd want to know you've been noticed. Plant these somewhere soft. Clementine", ("sunflower_seeds", 6)),
    ("twitch", "BUG REPORT", "{name}!!! Today I saw: 4 beetles, 1 very good beetle, a snail (Gerald), and a moth that LANDED ON ME. I told all of them about you. The very good beetle seemed interested. Twitch. PS please find Gerald's friend enclosed", ("snail", 1)),
    ("granny", "Knit one, think of one", "Little {name}, I dropped a stitch when I heard you laugh outside, and I've left it in, for luck. Wrap up. Eat. Bring a friend next time, there's always room on the rock. Granny Kopje", ("striped_scarf", 1)),
    ("yowl", "FORTISSIMO", "{name}! I have been told my letters are too loud. I AM WRITING THIS QUIETLY. You have an ear, a voice, and heart enough for a back row. Never let anyone tell you to sing softer. Unless it's after midnight. Maestro Yowl", ("music_box", 1)),
    ("sunny", "Doctor's orders (I'm not a doctor)", "Hiya {name}! Coach's plan for the week: Monday, lie down. Tuesday, turn over. Wednesday is a rest day. You're doing brilliantly, I've never seen anybody progress this fast at doing nothing. Shine on, Sunny", ("sun_lounger", 1)),
    ("marlow", "Regarding the lettuce", "Dear {name}, I am told that letters go up in a bubble, so I hope that this is dry. The sea lettuce has come on. I told it that you had asked after it. You had not, but you would have, and it stood up straighter at once. There is no hurry to reply. There is no hurry about anything. Marlow", ("kelp_curtain", 1)),
    ("dulse", "You left a scarf", "Hello, love. You left a scarf down here, so I have put it in with this. Then I saw that it was not your scarf. I don't know whose scarf it is. I have counted everybody's necks. Keep it warm for them, would you? It gave me a reason to write, and I had been wanting one. Dulse", ("rainbow_scarf", 1)),
];

pub fn friend_level(g: &mut Game, p: PlayerId, n: &NpcDef, level: u32) {
    match level {
        5 => {
            let Some((_, subject, body, present)) = HALFWAY.iter().find(|h| h.0 == n.id) else { return };
            post(g, p, &n.name, subject, body, &[*present]);
        }
        10 => post(g, p, &n.name, "Best of friends",
            "Dear {name}, I don't think I have a word big enough, so I'm sending this instead. Whatever the weather does, there's a place next to me with your name on it. Always.", &[("friendship_bracelet", 1)]),
        _ => {}
    }
}

/// A letter whose presents are only those that exist.
pub fn post(g: &mut Game, p: PlayerId, from: &str, subject: &str, body: &str, presents: &[(&str, u32)]) {
    let c = g.c;
    let attached = presents.iter().filter(|(i, _)| c.items.contains_key(*i)).flat_map(|(i, n)| super::bag::stacks(c, i, *n)).collect();
    let name = g.name(p);
    let body = body.replace("{bay}", &g.world.bay_name).replace("{name}", &name);
    if g.mail(p, from, subject, &body, attached) { g.notice(p, NoticeKind::Social, format!("A letter from {from} has arrived.")); }
}

pub fn welcome(g: &mut Game, p: PlayerId) {
    let from = g.c.npcs.get("bronwyn").map_or("The Mayor", |n| n.name.as_str());
    post(g, p, from, "Welcome home!",
        "Dear {name}, welcome to {bay}! Your burrow is under the big baobab, the one that snores. There are no rules here except to say hello and to mind the tide. Here is a little something for the pantry. I would have carried it round myself, but I got talking.",
        &[("apple", 5), ("wooden_chair", 1)]);
}

/// From everybody, for every full year somebody has been here: (subject, body, present), round and round.
const YEARLY: [(&str, &str, (&str, u32)); 3] = [
    ("Signed by a great many people", "Dear {name}, there is a card going round the plaza with your name on it. Everybody has signed it, and Yowl has signed it twice. There is a splash of squid and a drawing of a beetle. Rexford has used up two lines on his R. It says thank you for staying. It is still going round, so here is the cake that came with it.", ("strawberry_cake", 1)),
    ("Item one: {name}", "Dear {name}, at the last town meeting there was one item, and it was you. Everybody was for it. Boulder spoke. He said \"Yes.\" The rest was tea. It is written down in the big book now, and I am told that means it has to go on being true. Your friends in {bay}", ("flower_bouquet", 2)),
    ("We tried to count", "Dear {name}, we tried to add up the good mornings. Pip did the counting, and got as far as a hundred and six, twice. So we have put down \"lots\", and under it \"more, please\". Something for the shelf is enclosed. Everyone here in {bay}", ("snow_globe", 1)),
];

/// From people who read what was written in `the_second_letter`. One each season, on its third morning or when they next come in.
const THANKS: [(&str, &str, &str, (&str, u32)); 3] = [
    ("The nineteenth floor", "It is louder", "Dear {name}, I held the shell to my ear at the window. The sea won. I have lent it to the lady downstairs, and she has lent it to her brother. We take turns. I am not ready for a boat, but I have found out where the boats go from. Thank you.", ("message_bottle", 1)),
    ("Somebody with a windowsill", "It took", "Dear {name}, I watered it, as the label said. Then I bought it a friend. There are five of them now, and I have had to move the clock. I wrote to you that I used to grow things. I would like to correct that. These are from the first one.", ("sunflower_seeds", 6)),
    ("Me again", "I got better at one thing", "Dear {name}, I read your letter so often that it came apart, and I mended it. The mend is really good. So that is a thing I am good at! I have not told anybody else yet. You did not say I had to be good at things. That was the best bit.", ("paper", 5)),
];

/// How many of a row of letters somebody has had is kept beside the festivals, which count in years as well.
fn sent(g: &Game, p: PlayerId, row: &str) -> u32 { g.save(p).and_then(|s| s.festival_done.get(row)).copied().unwrap_or(0) }

fn yearly(g: &mut Game, p: PlayerId) {
    let years = g.days_here(p) / (4 * DAYS_PER_SEASON);
    if years <= sent(g, p, "yearly_letter") { return; }
    let (subject, body, present) = YEARLY[(years as usize - 1) % YEARLY.len()];
    let subject = subject.replace("{name}", &g.name(p));
    if let Some(s) = g.save_mut(p) { s.festival_done.insert("yearly_letter".into(), years); }
    post(g, p, "Everybody", &subject, body, &[present]);
}

/// Key in `festival_done` for the first season whose answer is still to come. One that is due while they are away waits for them.
const ANSWERED: &str = "thanks_season";

fn answered(g: &Game, p: PlayerId) -> bool { g.save(p).is_some_and(|s| s.quests.done.contains("the_second_letter")) }

/// The first time after writing: an answer comes this season if its third morning has yet to come.
fn await_answers(g: &mut Game, p: PlayerId, dawn: bool) {
    if !answered(g, p) || g.save(p).is_some_and(|s| s.festival_done.contains_key(ANSWERED)) { return; }
    let t = g.time();
    let from = t.day_index() / DAYS_PER_SEASON + (t.day_of_season() > 3 || t.day_of_season() == 3 && !dawn) as u32;
    if let Some(s) = g.save_mut(p) { s.festival_done.insert(ANSWERED.into(), from); }
}

fn thanks(g: &mut Game, p: PlayerId, dawn: bool) {
    await_answers(g, p, dawn);
    let n = sent(g, p, "thanks_letter");
    let Some((from, subject, body, present)) = THANKS.get(n as usize) else { return };
    let season = g.time().day_index() / DAYS_PER_SEASON;
    if g.time().day_of_season() < 3 || !answered(g, p) || season < sent(g, p, ANSWERED) { return; }
    if let Some(s) = g.save_mut(p) { s.festival_done.extend([("thanks_letter".into(), n + 1), (ANSWERED.into(), season + 1)]); }
    post(g, p, from, subject, body, &[*present]);
}

pub fn on_join(g: &mut Game, p: PlayerId) { yearly(g, p); thanks(g, p, false); }
pub fn on_leave(g: &mut Game, p: PlayerId) { await_answers(g, p, false); }
pub fn on_new_day(g: &mut Game) { for p in g.player_ids() { yearly(g, p); thanks(g, p, true); } }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;

    #[test]
    fn a_year_brings_one_letter_and_the_second_letter_is_answered_by_post() {
        let mut g = game();
        let (p, mut rx) = join(&mut g, "Bo");
        let from = |g: &Game, who: &str| g.save(p).unwrap().mail.iter().filter(|l| l.from == who).count();
        for _ in 0..39 { g.skip_to_dawn(); drain(&mut rx); }
        assert_eq!(from(&g, "Everybody"), 0);
        g.skip_to_dawn();
        assert_eq!(from(&g, "Everybody"), 1);
        on_join(&mut g, p);
        g.save_mut(p).unwrap().quests.done.insert("the_second_letter".into());
        for _ in 0..79 { g.skip_to_dawn(); drain(&mut rx); }
        assert_eq!(from(&g, "Everybody"), 2);
        for t in THANKS { assert_eq!(from(&g, t.0), 1, "{}", t.0); }
        assert!(g.save(p).unwrap().mail.iter().all(|l| !l.subject.contains('{') && !l.body.contains('{')));
    }


    #[test]
    fn presents_exist_once_content_is_in() {
        let c = content();
        if c.items.is_empty() { return; }
        for (npc, subject, body, (item, n)) in HALFWAY {
            assert!(c.items.contains_key(item), "{npc}: {item}");
            assert!(n > 0 && subject.len() < 48 && body.len() < 480, "{npc}");
        }
        let years = YEARLY;
        for (subject, body, (item, n)) in THANKS.map(|(_, s, b, i)| (s, b, i)).into_iter().chain(years) {
            assert!(c.items.contains_key(item) && n > 0 && subject.len() < 48 && body.len() < 480, "{subject}");
        }
        for i in ["friendship_bracelet", "apple", "wooden_chair"] { assert!(c.items.contains_key(i), "{i}"); }
    }

    #[test]
    fn answers_wait_for_whoever_was_away() {
        let mut g = game();
        let (p, _rx) = join(&mut g, "Bo");
        let (_o, _ro) = join(&mut g, "Ann");
        let got = |g: &Game| THANKS.iter().filter(|t| g.any_save(p).unwrap().mail.iter().any(|l| l.from == t.0)).count();
        let back = |g: &mut Game| { let (out, rx) = Outbox::new(1000); assert!(crate::systems::session::join(g, p, out)); rx };
        let until = |g: &mut Game, day: u32| loop { g.skip_to_dawn(); if g.time().day_of_season() == day { break; } };
        // Written on the fifth of a season: no answer before the next one.
        until(&mut g, 5);
        g.save_mut(p).unwrap().quests.done.insert("the_second_letter".into());
        crate::systems::session::leave(&mut g, p);
        g.skip_to_dawn();
        let _rx = back(&mut g);
        assert_eq!(got(&g), 0);
        // Away on the third morning of the next.
        crate::systems::session::leave(&mut g, p);
        until(&mut g, 2);
        let _rx = back(&mut g);
        assert_eq!(got(&g), 0, "a day early");
        crate::systems::session::leave(&mut g, p);
        until(&mut g, 7);
        let _rx = back(&mut g);
        assert_eq!(got(&g), 1);
        g.skip_to_dawn();
        assert_eq!(got(&g), 1, "one a season");
        until(&mut g, 3);
        assert_eq!(got(&g), 2);
    }

    #[test]
    fn a_letter_written_just_before_leaving_is_answered_that_season() {
        let mut g = game();
        let (p, _rx) = join(&mut g, "Bo");
        let (_o, _ro) = join(&mut g, "Ann");
        while g.time().day_of_season() != 2 { g.skip_to_dawn(); }
        g.save_mut(p).unwrap().quests.done.insert("the_second_letter".into());
        crate::systems::session::leave(&mut g, p);
        for _ in 0..3 { g.skip_to_dawn(); }
        let (out, _rx) = Outbox::new(1000);
        assert!(crate::systems::session::join(&mut g, p, out));
        assert!(g.save(p).unwrap().mail.iter().any(|l| l.from == THANKS[0].0));
    }
}
