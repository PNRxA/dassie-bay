//! Social and story systems. The core calls the functions in this file only.
//!
//! Per module: `handle` (its messages), `tick` (30 Hz, only while someone is online), `on_event`, `on_join`
//! (after `Welcome` and `EnterZone`), `on_leave` (save still in `g.players`), `on_new_day` (05:00, after core's
//! growth and respawns). Transient state lives in each module's `State` under `g.social.<module>`.
//!
//! `interact` covers: Shop, Craft, MuseumDesk, ProjectBoard, DailyBoard, Mailbox, Nest, SunRock, ChoirStage,
//! RaceFlag, TravelPost, Bed, Pot, Seesaw, BigDig, Guestbook, RanchShed, RanchNursery. Core handles None, Node, Pick, Door, Seat, Sign, Storage, Wardrobe, HomeUpgrade.
//! Core has already checked that the object exists, is present and is in reach.
use crate::game::*;
use dassie_shared::*;

pub mod bag;
pub(crate) mod goals;
mod letters;
pub mod npc;
pub mod dialogue;
pub mod quests;
pub mod dailies;
pub mod achievements;
pub mod rewards;
pub mod shops;
pub mod crafting;
pub mod museum;
pub mod projects;
pub mod mail;
pub mod trade;
pub mod festivals;
pub mod songs;
pub mod races;
pub mod companions;
pub mod buffs;
pub mod sleep;
pub mod travel;
pub mod ranch;
pub mod coop;
pub mod scenes;
pub mod voices;
pub mod tales;
pub mod walks;
pub mod party;
pub mod baytask;
pub mod book;
mod paws;
#[cfg(test)]
mod playthrough;

#[derive(Default)]
pub struct State {
    pub npc: npc::State,
    pub dialogue: dialogue::State,
    pub quests: quests::State,
    pub dailies: dailies::State,
    pub achievements: achievements::State,
    pub rewards: rewards::State,
    pub shops: shops::State,
    pub crafting: crafting::State,
    pub museum: museum::State,
    pub projects: projects::State,
    pub mail: mail::State,
    pub trade: trade::State,
    pub festivals: festivals::State,
    pub songs: songs::State,
    pub races: races::State,
    pub companions: companions::State,
    pub buffs: buffs::State,
    pub sleep: sleep::State,
    pub travel: travel::State,
    pub ranch: ranch::State,
    pub coop: coop::State,
    pub scenes: scenes::State,
    pub voices: voices::State,
    pub tales: tales::State,
    pub walks: walks::State,
    pub party: party::State,
    pub baytask: baytask::State,
    pub book: book::State,
    pub paws: paws::State,
}

macro_rules! each {
    ($f:ident($($a:expr),*)) => {{ npc::$f($($a),*); dialogue::$f($($a),*); quests::$f($($a),*); dailies::$f($($a),*); achievements::$f($($a),*); rewards::$f($($a),*); shops::$f($($a),*); crafting::$f($($a),*); museum::$f($($a),*); projects::$f($($a),*); mail::$f($($a),*); trade::$f($($a),*); festivals::$f($($a),*); songs::$f($($a),*); races::$f($($a),*); companions::$f($($a),*); buffs::$f($($a),*); sleep::$f($($a),*); travel::$f($($a),*); ranch::$f($($a),*); coop::$f($($a),*); scenes::$f($($a),*); voices::$f($($a),*); tales::$f($($a),*); walks::$f($($a),*); party::$f($($a),*); baytask::$f($($a),*); book::$f($($a),*); paws::$f($($a),*); }};
}

pub fn tick(g: &mut Game) {
    // Only the systems that do anything between messages; keep in step with their `tick`.
    timed(g, "npc", npc::tick);
    timed(g, "quests", quests::tick);
    timed(g, "dailies", dailies::tick);
    timed(g, "achievements", achievements::tick);
    timed(g, "trade", trade::tick);
    timed(g, "festivals", festivals::tick);
    timed(g, "songs", songs::tick);
    timed(g, "races", races::tick);
    timed(g, "companions", companions::tick);
    timed(g, "buffs", buffs::tick);
    timed(g, "sleep", sleep::tick);
    timed(g, "ranch", ranch::tick);
    timed(g, "coop", coop::tick);
    timed(g, "scenes", scenes::tick);
    timed(g, "voices", voices::tick);
    timed(g, "tales", tales::tick);
    timed(g, "walks", walks::tick);
    timed(g, "party", party::tick);
    timed(g, "baytask", baytask::tick);
    timed(g, "book", book::tick);
    timed(g, "paws", paws::tick);
}
pub fn on_event(g: &mut Game, p: PlayerId, e: &GameEvent) { each!(on_event(g, p, e)); paws::share(g, p, e); }
pub fn on_join(g: &mut Game, p: PlayerId) { each!(on_join(g, p)) }
pub fn on_leave(g: &mut Game, p: PlayerId) { each!(on_leave(g, p)) }
pub fn on_new_day(g: &mut Game) { each!(on_new_day(g)) }

/// A player goes by another name now. Everything in the bay that is signed with the old one follows.
pub fn renamed(g: &mut Game, old: &str, new: &str) {
    museum::renamed(g, old, new);
    races::renamed(g, old, new);
    songs::renamed(g, old, new);
    book::renamed(g, old, new);
}

pub fn handle(g: &mut Game, p: PlayerId, m: ClientMsg) {
    use ClientMsg as M;
    match m {
        M::Gift { .. } => dialogue::handle(g, p, m),
        M::AcceptQuest(_) | M::TrackQuest(_) | M::DropFavour(_) => quests::handle(g, p, m),
        M::ClaimDaily(_) => dailies::handle(g, p, m),
        M::SetTitle(_) => achievements::handle(g, p, m),
        M::Buy { .. } | M::Sell { .. } | M::OpenShop(_) => shops::handle(g, p, m),
        M::Craft { .. } => crafting::handle(g, p, m),
        M::Donate { .. } => museum::handle(g, p, m),
        M::Contribute { .. } => projects::handle(g, p, m),
        M::ReadMail(_) | M::TakeMail(_) | M::DeleteMail(_) | M::SendMail { .. } => mail::handle(g, p, m),
        M::TradeRequest(_) | M::TradeOffer { .. } | M::TradeAccept(_) | M::TradeAgree(_) => trade::handle(g, p, m),
        M::FestivalJoin { .. } => festivals::handle(g, p, m),
        M::StartSong(_) | M::SongResult { .. } => songs::handle(g, p, m),
        M::LayEgg { .. } | M::Hatch | M::Follow(_) | M::NameCompanion { .. } | M::Companion(_) => companions::handle(g, p, m),
        M::Sleep(_) => sleep::handle(g, p, m),
        M::Travel(_) | M::Unstuck => travel::handle(g, p, m),
        M::Ranch(m) => ranch::handle(g, p, m),
        M::Coop(m) => coop::handle(g, p, m),
        M::Walk(m) => walks::handle(g, p, m),
        M::Pace(pace) => races::choose_pace(g, p, pace),
        M::LanternFor(_) => party::handle(g, p, m),
        M::OpenBayBook => book::show(g, p, false),
        M::PlayScene(_) | M::SceneDone { .. } => scenes::handle(g, p, m),
        _ => {}
    }
}

/// A map object only the social side understands.
pub fn interact(g: &mut Game, p: PlayerId, i: &Interact, idx: ObjectIdx) {
    match i {
        // A counter that names no shop belongs to whoever works in the building.
        Interact::Shop { shop } if shop.is_empty() => shops::ring(g, p),
        Interact::Shop { shop } => shops::open(g, p, shop),
        Interact::Craft { station } => crafting::open(g, p, *station),
        Interact::MuseumDesk => g.send(p, ServerMsg::OpenMuseum),
        Interact::ProjectBoard { project } => g.send(p, ServerMsg::OpenProject(project.clone())),
        Interact::DailyBoard => g.send(p, ServerMsg::OpenDailies),
        Interact::Mailbox => g.send(p, ServerMsg::OpenMail),
        Interact::Nest => g.send(p, ServerMsg::OpenNest),
        Interact::SunRock => buffs::bask(g, p),
        Interact::ChoirStage => songs::step_up(g, p, idx),
        Interact::RaceFlag { course } => races::ring(g, p, course),
        Interact::TravelPost => travel::touch(g, p, idx),
        Interact::Ferry { project, spot } => travel::board(g, p, project, spot),
        Interact::Bed => sleep::lie_down(g, p),
        Interact::Pot | Interact::Seesaw | Interact::BigDig | Interact::Guestbook => coop::interact(g, p, i, idx),
        Interact::BayBook => book::show(g, p, true),
        Interact::RanchShed | Interact::RanchNursery => ranch::interact(g, p, i),
        _ => {}
    }
}
