//! Chat and emotes.
use crate::game::*;
use dassie_shared::*;

const CHAT_MAX: usize = 200;
/// Messages that may be sent in a burst; one more is earned every 1.5 s.
const BURST: f32 = 5.0;
const PER_SECOND: f32 = 1.0 / 1.5;

/// One budget for everything a player does that shows up on other people's screens unasked.
pub fn allowed(g: &mut Game, p: PlayerId, cost: f32) -> bool {
    let tick = g.tick;
    g.players.get_mut(&p).is_some_and(|pl| pl.chatter.spend(tick, cost, BURST, PER_SECOND))
}

pub fn say(g: &mut Game, p: PlayerId, text: &str) {
    let text = clean_text(text, CHAT_MAX);
    if text.is_empty() { return; }
    if !allowed(g, p, 1.0) { return g.notice(p, NoticeKind::Info, "Slow down, chatterbox! Give everyone a moment."); }
    let Some(pl) = g.players.get(&p) else { return };
    g.send_all(ServerMsg::Chat { from: pl.save.name.clone(), entity: Some(pl.entity), text });
}

pub fn emote(g: &mut Game, p: PlayerId, emote: Emote) {
    if !allowed(g, p, 0.5) { return; }
    let Some(pl) = g.players.get_mut(&p) else { return };
    if pl.fishing.is_none() {
        pl.pose = match emote {
            Emote::Sit => Some(Anim::Sit),
            Emote::Sleepy => Some(Anim::Sleep),
            Emote::Sing | Emote::Dance | Emote::Cheer => Some(Anim::Sing),
            _ => pl.pose,
        };
    }
    let (zone, entity) = (pl.save.zone.clone(), pl.entity);
    g.send_zone(&zone, ServerMsg::Emote { entity, emote });
    g.emit(p, GameEvent::Emoted { emote });
}
