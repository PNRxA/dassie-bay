//! Music with day/night crossfades, layered ambience and sound effects.
//! Every file is optional: a missing one is simply silent.
use super::paint::Rng;
use crate::ui::Settings;
use dassie_shared::*;
use godot::classes::{AudioEffectLowPassFilter, AudioServer, AudioStream, AudioStreamOggVorbis, AudioStreamPlayer, AudioStreamPlayer2D, Node2D, ResourceLoader};
use godot::global::linear_to_db;
use godot::prelude::*;
use std::collections::{BTreeSet, HashMap};

const AMBIENCE: [&str; 12] = ["waves", "birds", "crickets", "rain", "wind", "cave", "jungle", "underwater", "baobab_hum", "campfire", "springs", "crowd"];
const VOICES: usize = 14;
const UI_VOICES: usize = 6;
/// Place of the under-water filter among the effects of the Sfx bus, after the caves' echo.
const MUFFLE: i32 = 1;
/// Pause between two passes of a tune's fade.
const FADE: f32 = 2.2;

struct Music { player: Gd<AudioStreamPlayer>, vol: f32, name: String }

pub struct Audio {
    streams: HashMap<String, Option<Gd<AudioStream>>>,
    music: [Music; 2],
    active: usize,
    song: Option<String>,
    ambience: Vec<(Gd<AudioStreamPlayer>, f32)>,
    voices: Vec<Gd<AudioStreamPlayer2D>>,
    ui: Vec<Gd<AudioStreamPlayer>>,
    next: usize,
    next_ui: usize,
    ears: Gd<Node2D>,
    rng: Rng,
    /// The last syllable anybody said.
    said: u32,
    volume: (f32, f32, f32),
    cave: bool,
    wet: bool,
    /// Every effect started so far, for `report`.
    heard: BTreeSet<String>,
}

/// What should be heard right now.
pub struct Mood<'a> { pub music: Option<String>, pub region: &'a str, pub weather: Weather, pub hour: f32, pub season: Season, pub outdoors: bool, pub cave: bool, pub underwater: bool, /** 0..1 */ pub shore: f32, /** 0..1: how near the old tree is, when she has all her verses */ pub hum: f32, /** 0..1: how near a fire is */ pub fire: f32, /** 0..1: how near a hot spring is */ pub springs: f32, /** 0..1: how many have come to the festival, and how near they are */ pub crowd: f32 }

pub fn blip(s: Species) -> &'static str { match s { Species::Dinosaur => "chat_blip_dino", Species::Seal => "chat_blip_seal", Species::Hyrax => "chat_blip_hyrax" } }

/// 1 up to `near` tiles away, nothing from `far` on.
pub fn nearness(d: f32, near: f32, far: f32) -> f32 { ((far - d) / (far - near)).clamp(0.0, 1.0) }

/// Three are a conversation. Nine are a crowd.
pub fn crowded(n: usize) -> f32 { ((n as f32 - 3.0) / 6.0).clamp(0.0, 1.0) }

/// Music and ambience go round; a choir song is sung once, however it is looked up.
fn loops(path: &str) -> bool { path.starts_with("music/") || path.starts_with("ambience/") }

fn db(v: f32) -> f32 { if v < 0.001 { -80.0 } else { linear_to_db(v as f64) as f32 } }

impl Audio {
    pub fn new(root: &mut Gd<Node2D>, s: &Settings) -> Audio {
        let mut ears = Node2D::new_alloc();
        ears.set_name("Sounds");
        root.add_child(&ears);
        let mut plain = |bus: &str| { let mut p = AudioStreamPlayer::new_alloc(); p.set_bus(bus); p.set_volume_db(-80.0); root.add_child(&p); p };
        let music = [0, 1].map(|_| Music { player: plain("Music"), vol: 0.0, name: String::new() });
        let ambience = AMBIENCE.iter().map(|_| (plain("Ambience"), 0.0)).collect();
        let ui = (0..UI_VOICES).map(|_| { let mut p = plain("Ui"); p.set_volume_db(0.0); p }).collect();
        let voices = (0..VOICES).map(|_| {
            let mut p = AudioStreamPlayer2D::new_alloc();
            p.set_bus("Sfx");
            p.set_max_distance(420.0);
            p.set_attenuation(1.6);
            p.set_panning_strength(0.6);
            ears.add_child(&p);
            p
        }).collect();
        let mut a = Audio { streams: HashMap::new(), music, active: 0, song: None, ambience, voices, ui, next: 0, next_ui: 0, ears, rng: Rng(77), said: 0, volume: (0.0, 0.0, 0.0), cave: false, wet: false, heard: BTreeSet::new() };
        a.settings(s);
        let mut srv = AudioServer::singleton();
        let i = srv.get_bus_index("Sfx");
        if i >= 0 && srv.get_bus_effect_count(i) == MUFFLE {
            let mut f = AudioEffectLowPassFilter::new_gd();
            f.set_cutoff(2400.0);
            srv.add_bus_effect(i, &f);
            srv.set_bus_effect_enabled(i, MUFFLE, false);
        }
        a
    }

    pub fn settings(&mut self, s: &Settings) {
        self.volume = (s.music, s.ambience, s.sfx);
        let mut srv = AudioServer::singleton();
        for (bus, v) in [("Music", s.music), ("Ambience", s.ambience), ("Sfx", s.sfx)] {
            let i = srv.get_bus_index(bus);
            // Perceived loudness is closer to the square.
            if i >= 0 { srv.set_bus_volume_db(i, db(v * v)); srv.set_bus_mute(i, v < 0.01); }
        }
    }

    fn stream(&mut self, path: &str) -> Option<Gd<AudioStream>> {
        if let Some(s) = self.streams.get(path) { return s.clone(); }
        let full = format!("res://assets/audio/{path}");
        let s = if ResourceLoader::singleton().exists(&full) { try_load::<AudioStream>(&full).ok() } else { None };
        if let Some(s) = &s && let Ok(mut o) = s.clone().try_cast::<AudioStreamOggVorbis>() { o.set_loop(loops(path)); }
        self.streams.insert(path.to_string(), s.clone());
        s
    }

    /// One syllable of a neighbour's own voice and its pitch; somebody without a voice has the species' blip.
    fn syllable(&mut self, npc: &str) -> (String, f32) {
        let n = content().npcs.get(npc);
        let Some(v) = n.and_then(|n| n.voice) else { return (blip(n.map_or(Species::Hyrax, |n| n.species)).into(), 1.0) };
        // Never the same one twice running.
        self.said = (self.said + 1 + (self.rng.f() * (SYLLABLES - 1) as f32) as u32) % SYLLABLES;
        (format!("voice_{npc}_{}", self.said + 1), (self.rng.range(-v.spread, v.spread) / 12.0).exp2())
    }

    /// A neighbour talking to us, in the conversation box.
    pub fn speak(&mut self, npc: &str) { let (name, pitch) = self.syllable(npc); self.ui_pitch(&name, pitch); }
    /// A neighbour heard from where they stand.
    pub fn speak_at(&mut self, npc: &str, pos: Vector2, volume: f32) { let (name, pitch) = self.syllable(npc); self.at_pitch(&name, pos, volume, pitch); }

    /// One of the herd is pleased. Somebody else's is not our business, but nice to hear.
    pub fn herd(&mut self, kind: &str, baby: bool, mine: bool, pos: Vector2) {
        self.at_pitch(&format!("herd_{kind}"), pos, if mine { 0.8 } else { 0.4 }, if baby { 1.4 } else { 1.0 });
    }

    /// Interface sound, not positional.
    pub fn ui(&mut self, name: &str) { self.ui_pitch(name, 1.0); }

    fn ui_pitch(&mut self, name: &str, pitch: f32) {
        let Some(s) = self.stream(&format!("sfx/{name}.wav")) else { return };
        let i = self.next_ui;
        self.next_ui = (i + 1) % UI_VOICES;
        self.heard.insert(name.into());
        self.ui[i].set_stream(&s);
        self.ui[i].set_pitch_scale(pitch);
        self.ui[i].play();
    }

    /// Sound at a world position (px), pitched a little differently every time.
    pub fn at(&mut self, name: &str, pos: Vector2, volume: f32) { self.at_pitch(name, pos, volume, 1.0); }

    /// One sample per surface, so no two steps may sound the same.
    pub fn step(&mut self, name: &str, pos: Vector2, volume: f32) {
        let (pitch, vol) = (self.rng.range(0.9, 1.1), self.rng.range(0.7, 1.0));
        self.at_pitch(name, pos, volume * vol, pitch);
    }

    /// Far-off thunder is a rockfall, very slow.
    pub fn thunder(&mut self, pos: Vector2) { self.at_pitch("rock_break", pos, 0.8, 0.28); }

    fn at_pitch(&mut self, name: &str, pos: Vector2, volume: f32, base: f32) {
        let Some(s) = self.stream(&format!("sfx/{name}.wav")) else { return };
        let i = self.next;
        self.next = (i + 1) % VOICES;
        self.heard.insert(name.into());
        let pitch = base * self.rng.range(0.94, 1.07);
        let v = &mut self.voices[i];
        v.set_stream(&s);
        v.set_position(pos);
        v.set_pitch_scale(pitch);
        v.set_volume_db(db(volume));
        v.play();
    }

    pub fn song(&mut self, track: Option<String>) { self.song = track; }

    /// What is sounding, for scripted tests: nobody listens to those.
    pub fn report(&self) -> String {
        let line = |name: &str, p: &Gd<AudioStreamPlayer>| {
            let looped = p.get_stream().and_then(|s| s.try_cast::<AudioStreamOggVorbis>().ok()).is_some_and(|s| s.has_loop());
            format!("{name} at {:.1}s {:.0}dB{}", p.get_playback_position(), p.get_volume_db(), if looped { " looping" } else { " once" })
        };
        let music: Vec<_> = self.music.iter().filter(|m| m.player.is_playing()).map(|m| line(&m.name, &m.player)).collect();
        let ambience: Vec<_> = self.ambience.iter().zip(AMBIENCE).filter(|(a, _)| a.0.is_playing()).map(|(a, n)| line(n, &a.0)).collect();
        format!("music={music:?} ambience={ambience:?} heard={:?}", self.heard)
    }

    fn first(&mut self, names: &[String]) -> Option<String> {
        names.iter().find(|n| self.stream(n).is_some()).cloned()
    }

    /// `cam`: world px at the top-left of the view.
    pub fn update(&mut self, m: &Mood, cam: Vector2, dt: f32) {
        self.ears.set_position(-cam);
        let night = !(6.0..19.5).contains(&m.hour);
        let want = match (&self.song, &m.music) {
            (Some(t), _) => self.first(&[format!("songs/{t}.ogg")]),
            (None, Some(n)) => {
                let (a, b) = if night { ("night", "day") } else { ("day", "night") };
                self.first(&[format!("music/{n}_{a}.ogg"), format!("music/{n}.ogg"), format!("music/{n}_{b}.ogg")])
            }
            _ => None,
        }.unwrap_or_default();
        if self.music[self.active].name != want {
            let other = 1 - self.active;
            let s = if want.is_empty() { None } else { self.stream(&want) };
            let song = want.starts_with("songs/");
            let ch = &mut self.music[other];
            if ch.name != want || song {
                ch.player.stop();
                ch.name = want;
                ch.vol = if song { 1.0 } else { 0.0 };
                if let Some(s) = &s { ch.player.set_stream(s); ch.player.set_volume_db(db(ch.vol)); ch.player.play(); }
            }
            if song { self.music[self.active].vol = 0.0; }
            self.active = other;
        }
        for (i, ch) in self.music.iter_mut().enumerate() {
            let to = f32::from(i == self.active);
            let v = (ch.vol + (to - ch.vol).signum() * dt / FADE).clamp(0.0, 1.0);
            let v = if (to - ch.vol).abs() < dt / FADE { to } else { v };
            if v != ch.vol || v == 0.0 {
                ch.vol = v;
                ch.player.set_volume_db(db(v));
                if v == 0.0 && i != self.active && ch.player.is_playing() { ch.player.stop(); ch.name.clear(); }
            }
        }
        let wet = matches!(m.weather, Weather::Rain | Weather::Storm);
        let out = f32::from(m.outdoors);
        let jungle = m.region == "fern_vale";
        let targets = [
            out * m.shore,
            if night || wet || m.season == Season::Winter || jungle { 0.0 } else { 0.55 * out },
            if night && !wet && m.season != Season::Winter { 0.6 * out } else { 0.0 },
            if wet { if m.outdoors { if m.weather == Weather::Storm { 1.0 } else { 0.8 } } else if m.cave || m.underwater { 0.0 } else { 0.25 } } else { 0.0 },
            out * match m.weather { Weather::Windy => 0.9, Weather::Storm => 0.7, Weather::Snow => 0.35, _ => if matches!(m.region, "kopje_highlands" | "seal_skerries" | "emberpeak") { 0.4 } else { 0.0 } },
            if m.cave { 0.9 } else { 0.0 },
            if jungle { 0.8 * out } else { 0.0 },
            if m.underwater { 0.8 } else { 0.0 },
            if night && !wet { 0.7 * out * m.hum } else { 0.0 },
            0.9 * m.fire,
            0.8 * m.springs,
            0.9 * m.crowd,
        ];
        for (i, to) in targets.into_iter().enumerate() {
            let v = self.ambience[i].1;
            let n = v + (to - v) * (1.0 - (-dt * 1.1).exp());
            self.ambience[i].1 = n;
            let playing = self.ambience[i].0.is_playing();
            if to > 0.01 && !playing {
                if let Some(s) = self.stream(&format!("ambience/{}.ogg", AMBIENCE[i])) { let p = &mut self.ambience[i].0; p.set_stream(&s); p.play(); }
            } else if n < 0.01 && playing { self.ambience[i].0.stop(); }
            if playing || to > 0.01 { self.ambience[i].0.set_volume_db(db(n)); }
        }
        if m.cave != self.cave {
            self.cave = m.cave;
            let mut srv = AudioServer::singleton();
            let i = srv.get_bus_index("Sfx");
            if i >= 0 && srv.get_bus_effect_count(i) > 0 { srv.set_bus_effect_enabled(i, 0, m.cave); }
        }
        if m.underwater != self.wet {
            self.wet = m.underwater;
            // Water swallows the high notes.
            let mut srv = AudioServer::singleton();
            let i = srv.get_bus_index("Sfx");
            if i >= 0 && srv.get_bus_effect_count(i) > MUFFLE { srv.set_bus_effect_enabled(i, MUFFLE, m.underwater); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_fade_and_a_few_are_no_crowd() {
        assert_eq!((nearness(1.0, 2.0, 9.0), nearness(9.0, 2.0, 9.0), nearness(40.0, 2.0, 9.0)), (1.0, 0.0, 0.0));
        assert!(nearness(4.0, 2.0, 9.0) > nearness(6.0, 2.0, 9.0));
        assert_eq!((crowded(0), crowded(3), crowded(9), crowded(26)), (0.0, 0.0, 1.0, 1.0));
    }

    #[test]
    fn only_songs_end() {
        assert!(loops("music/village_day.ogg") && loops("ambience/rain.ogg"));
        assert!(!loops("songs/anything.ogg") && !loops("sfx/chop.wav"));
    }
}
