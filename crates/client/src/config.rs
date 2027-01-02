//! Things kept on this computer: settings, profile, and test command-line options.
use crate::disk::{self, Read};
use crate::ui::{Profile, Settings};
use dassie_shared::{Identity, Season, Species, Weather, to_hex, from_hex};
use godot::classes::{Os, ProjectSettings};
use godot::prelude::*;
use serde::{Serialize, de::DeserializeOwned};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

const SETTINGS: &str = "user://settings.json";
const PROFILE: &str = "user://profile.json";

/// Where `user://name` really is.
pub fn real(path: &str) -> PathBuf { ProjectSettings::singleton().globalize_path(path).to_string().into() }

pub fn load_settings() -> Settings {
    let whole = |t: &str| serde_json::from_str::<Settings>(t).ok();
    match disk::read(&real(SETTINGS), whole, salvage_settings) {
        Ok(Read::Good(s) | Read::Rescued(s)) => s,
        Ok(_) => Settings::default(),
        Err(e) => { godot_warn!("{SETTINGS}: {e}"); Settings::default() }
    }
}
/// Whatever still makes sense: one odd value must not cost the others.
fn salvage_settings(text: &str) -> Option<Settings> {
    let serde_json::Value::Object(old) = serde_json::from_str(text).ok()? else { return None };
    let serde_json::Value::Object(mut good) = serde_json::to_value(Settings::default()).ok()? else { return None };
    for (k, v) in old {
        let was = good.insert(k.clone(), v);
        if serde_json::from_value::<Settings>(good.clone().into()).is_err() { match was { Some(w) => good.insert(k, w), None => good.remove(&k) }; }
    }
    serde_json::from_value(good.into()).ok()
}
pub fn save_settings(s: &Settings) {
    if let Err(e) = disk::write(&real(SETTINGS), &json(s)) { godot_warn!("cannot save {SETTINGS}: {e}"); }
}
fn json<T: Serialize>(v: &T) -> String { serde_json::to_string_pretty(v).expect("plain data") }

/// A profile without a secret is no profile.
fn parse_profile(text: &str) -> Option<Profile> { serde_json::from_str::<Profile>(text).ok().filter(|p| from_hex::<32>(&p.key).is_some() || p.key.is_empty() && !p.token.is_empty()) }

/// Profiles from before there were keys get theirs.
fn with_key(mut p: Profile) -> Profile {
    if from_hex::<32>(&p.key).is_none() { p.key = to_hex(&Identity::generate().secret()); }
    p
}
impl Profile {
    pub fn identity(&self) -> Identity { from_hex(&self.key).map_or_else(Identity::generate, Identity::from_secret) }
}

/// From a damaged file: the secret above all, and the name if it is still legible.
fn salvage_profile(text: &str) -> Option<Profile> {
    let field = |k: &str| {
        let after = text.split_once(&format!("\"{k}\""))?.1.trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
        after.split_once('"').map(|v| v.0.to_string())
    };
    let key = field("key").filter(|k| from_hex::<32>(k).is_some()).unwrap_or_default();
    let token = field("token").filter(|t| t.len() >= 32 && t.chars().all(|c| c.is_ascii_hexdigit())).unwrap_or_default();
    if key.is_empty() && token.is_empty() { return None; }
    let looks = serde_json::from_str::<serde_json::Value>(text).ok().and_then(|v| serde_json::from_value(v.get("appearance")?.clone()).ok());
    Some(Profile { key, token, name: field("name").map(|n| dassie_shared::clean_text(&n, 16)).unwrap_or_default(), appearance: looks.unwrap_or_default() })
}

/// Last used name and looks, with news for the player if the file was damaged.
/// The key is created once and opens this player's saves on every
/// bay: it is only ever made anew when no file, backup or fragment has it, and
/// a damaged file is moved aside, not overwritten.
pub fn load_profile() -> (Profile, Option<String>) {
    let fresh = || with_key(Profile::default());
    match disk::read(&real(PROFILE), parse_profile, salvage_profile) {
        Ok(Read::Good(p)) => { let old = p.key.is_empty(); let p = with_key(p); if old { save_profile(&p); } (p, None) }
        Ok(Read::Fresh) => { let p = fresh(); save_profile(&p); (p, None) }
        Ok(Read::Rescued(p)) => {
            let p = with_key(p);
            save_profile(&p);
            (p, Some("Your player file was damaged, so an earlier copy was put back. You are still you in every bay.".into()))
        }
        Ok(Read::Lost) => {
            let p = fresh();
            save_profile(&p);
            (p, Some(format!("Your player file could not be read, so you have a new one, and bays will greet you as a stranger. The old file is kept next to it: {}.broken", real(PROFILE).display())))
        }
        // It is there but out of reach: play with a borrowed key and leave the file alone.
        Err(e) => {
            godot_warn!("{PROFILE}: {e}");
            SEALED.store(true, Relaxed);
            (fresh(), Some(format!("Your player file cannot be opened ({e}). Until that is fixed, bays will greet you as a stranger. The file has been left alone: {}", real(PROFILE).display())))
        }
    }
}
/// The profile on disk could not even be read: never write over it.
static SEALED: AtomicBool = AtomicBool::new(false);
pub fn save_profile(p: &Profile) {
    if p.key.is_empty() || SEALED.load(Relaxed) { return; }
    if let Err(e) = disk::write_kept(&real(PROFILE), &json(p), |t| parse_profile(t).is_some()) { godot_warn!("cannot save {PROFILE}: {e}"); }
}

/// `godot --path game -- --solo --name Test --shot out.png --after 8 ...`
#[derive(Clone, Debug, Default)]
pub struct Cli {
    pub solo: bool,
    /// With `--solo`: open to others too, on the usual port.
    pub host: bool,
    /// Look around a map without any server: `--view --zone museum --at entry`.
    pub view: bool,
    pub join: Option<String>,
    pub join_code: Option<String>,
    /// With `--solo`: open to friends with a code.
    pub host_online: bool,
    /// Never ask the router for a port when playing with a code.
    pub no_port_mapping: bool,
    pub password: String,
    pub name: Option<String>,
    pub species: Option<Species>,
    pub palette: Option<u8>,
    /// Save slot name, so tests never touch the player's bay.
    pub save: Option<String>,
    pub shot: Option<String>,
    pub after: f64,
    /// Steps such as `right:2,run_down:1.5,interact,use_tool,wait:1,shot:/tmp/a.png`.
    pub script: Vec<String>,
    pub hide_ui: bool,
    /// Write the engine's copyright notices to this file, and quit.
    pub godot_notices: Option<String>,
    /// Debug builds: keep reading script steps, one a line, from this file.
    pub drive: Option<String>,
    /// Debug builds: pretend that the bay is so many milliseconds away, each way, and up to so many more now and then.
    pub lag: [u32; 2],
    pub over: Overrides,
}

/// World overrides for screenshots and tests. Only ever given to the embedded server.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Overrides {
    pub zone: Option<String>,
    pub at: Option<(f32, f32)>,
    /// Named spot instead of coordinates.
    pub spot: Option<String>,
    pub hour: Option<f64>,
    pub day: Option<u32>,
    pub season: Option<Season>,
    pub weather: Option<Weather>,
    pub projects: Vec<String>,
    pub give: Vec<(String, u32)>,
    pub gear: bool,
}

pub fn cli() -> Cli {
    let args: Vec<String> = Os::singleton().get_cmdline_user_args().as_slice().iter().map(|s| s.to_string()).collect();
    parse_cli(&args)
}

fn word<T: DeserializeOwned>(s: &str) -> Option<T> { serde_json::from_value(serde_json::Value::String(s.to_lowercase())).ok() }

pub fn parse_cli(args: &[String]) -> Cli {
    let mut c = Cli { after: 6.0, ..Default::default() };
    let mut it = args.iter().peekable();
    while let Some(a) = it.next() {
        let mut v = || it.next().cloned().unwrap_or_default();
        match a.as_str() {
            "--solo" => c.solo = true,
            "--host" => { c.solo = true; c.host = true; }
            "--view" => c.view = true,
            "--hide-ui" => c.hide_ui = true,
            "--godot-notices" => c.godot_notices = Some(v()),
            "--gear" => c.over.gear = true,
            "--host-online" => { c.solo = true; c.host_online = true; }
            "--join" => c.join = Some(v()),
            "--no-port-mapping" => c.no_port_mapping = true,
            "--join-code" => c.join_code = Some(v()),
            "--password" => c.password = v(),
            "--name" => c.name = Some(v()),
            "--species" => c.species = word(&v()),
            "--palette" => c.palette = v().parse().ok(),
            "--save" => c.save = Some(v()),
            "--shot" => c.shot = Some(v()),
            "--after" => c.after = v().parse().unwrap_or(6.0),
            "--script" => c.script = v().split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect(),
            "--drive" => c.drive = cfg!(debug_assertions).then(&mut v),
            "--lag" => c.lag[0] = v().parse().unwrap_or(0),
            "--jitter" => c.lag[1] = v().parse().unwrap_or(0),
            "--zone" => c.over.zone = Some(v()),
            "--at" => {
                let v = v();
                match v.split_once(',').and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?))) { Some(p) => c.over.at = Some(p), None => c.over.spot = Some(v) }
            }
            "--hour" => c.over.hour = v().parse().ok(),
            "--day" => c.over.day = v().parse().ok(),
            "--season" => c.over.season = word(&v()),
            "--weather" => c.over.weather = word(&v()),
            "--projects" => c.over.projects = v().split(',').map(str::to_string).collect(),
            "--give" => c.over.give = v().split(',').map(|s| s.split_once(':').map_or((s.to_string(), 1), |(i, n)| (i.to_string(), n.parse().unwrap_or(1)))).collect(),
            _ => {}
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn older_profiles_get_a_key_and_keep_their_token() {
        let t = "0123456789abcdef0123456789abcdef0123456789abcdef";
        let old = parse_profile(&format!(r#"{{"name": "Ann", "token": "{t}"}}"#)).unwrap();
        let new = with_key(old);
        assert_eq!((new.name.as_str(), new.token.as_str(), new.key.len()), ("Ann", t, 64));
        assert_eq!(with_key(new.clone()), new, "once");
        assert_eq!(parse_profile(&json(&new)), Some(new.clone()));
        assert!(parse_profile("{}").is_none() && parse_profile(r#"{"key": "short"}"#).is_none());
        // Half a file still has the key in it.
        let text = json(&new);
        let cut = &text[..text.find("\"token\"").unwrap()];
        assert_eq!(salvage_profile(cut).unwrap().identity().public(), new.identity().public());
    }

    #[test]
    fn test_options() {
        let a: Vec<String> = "--solo --name Test --species seal --shot out.png --after 8 --at 12,3.5 --hour 19 --season autumn --weather rain --script right:2,interact".split(' ').map(String::from).collect();
        let c = parse_cli(&a);
        assert!(c.solo && c.name.as_deref() == Some("Test") && c.species == Some(Species::Seal) && c.after == 8.0);
        assert_eq!((c.over.at, c.over.hour, c.over.season, c.over.weather), (Some((12.0, 3.5)), Some(19.0), Some(Season::Autumn), Some(Weather::Rain)));
        assert_eq!(c.script, ["right:2", "interact"]);
        assert_eq!(parse_cli(&["--lag", "75", "--jitter", "60"].map(String::from)).lag, [75, 60]);
        assert_eq!(parse_cli(&["--at".into(), "plaza".into()]).over.spot.as_deref(), Some("plaza"));
    }

    #[test]
    fn one_odd_setting_costs_only_itself() {
        let s = salvage_settings(r#"{"music":0.1,"calm":true,"screen_shake":false,"keys":{"interact":[{"juggle":3}]},"text_size":"huge"}"#).unwrap();
        assert_eq!(s, Settings { music: 0.1, calm: true, ..Default::default() });
        assert_eq!(salvage_settings("music"), None);
    }

    #[test]
    fn the_secret_outlives_a_damaged_profile() {
        let token = "0123456789abcdef0123456789abcdef0123456789abcdef";
        let mut p = Profile { name: "Ann".into(), token: token.into(), ..Default::default() };
        p.appearance.palette = 3;
        let text = json(&p);
        assert_eq!(parse_profile(&text), Some(p.clone()));
        // A species or field this version does not know: everything else stays.
        let odd = text.replace("dinosaur", "walrus").replace("Dinosaur", "Walrus");
        assert_ne!(odd, text);
        assert_eq!(parse_profile(&odd), None);
        assert_eq!(salvage_profile(&odd).map(|p| (p.name, p.token)), Some(("Ann".into(), token.into())));
        // Fields from a newer or older version.
        assert_eq!(parse_profile(&format!(r#"{{"token":"{token}","x":1}}"#)).map(|p| p.token).as_deref(), Some(token));
        // Cut off anywhere: either the whole secret or nothing, never half of one.
        for n in 0..text.len() {
            if let Some(q) = parse_profile(&text[..n]).or_else(|| salvage_profile(&text[..n])) { assert_eq!(q.token, token); }
        }
        assert_eq!(parse_profile("{}"), None);
        assert_eq!(parse_profile(""), None);
    }
}
