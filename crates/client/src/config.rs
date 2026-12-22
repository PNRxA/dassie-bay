//! Things kept on this computer: settings, profile, and test command-line options.
use crate::ui::{Profile, Settings};
use dassie_shared::{Season, Species, Weather};
use godot::classes::{Crypto, DirAccess, FileAccess, Os, file_access::ModeFlags};
use godot::prelude::*;
use serde::{Serialize, de::DeserializeOwned};

const SETTINGS: &str = "user://settings.json";
const PROFILE: &str = "user://profile.json";

fn load<T: DeserializeOwned>(path: &str) -> Option<T> {
    if !FileAccess::file_exists(path) { return None; }
    serde_json::from_str(&FileAccess::get_file_as_string(path).to_string()).map_err(|e| godot_warn!("{path}: {e}")).ok()
}
fn save<T: Serialize>(path: &str, v: &T) {
    let tmp = format!("{path}.tmp");
    let Some(mut f) = FileAccess::open(&tmp, ModeFlags::WRITE) else { godot_warn!("cannot write {path}"); return };
    f.store_string(&serde_json::to_string_pretty(v).expect("plain data"));
    f.close();
    // Replace in one step so a crash never leaves half a profile.
    if DirAccess::rename_absolute(&tmp, path) != godot::global::Error::OK { godot_warn!("cannot replace {path}"); }
}

pub fn load_settings() -> Settings { load(SETTINGS).unwrap_or_default() }
pub fn save_settings(s: &Settings) { save(SETTINGS, s); }

/// Last used name and looks. The token is created once and is the key to this
/// player's saves on every bay, so it is never regenerated.
pub fn load_profile() -> Profile {
    let mut p: Profile = load(PROFILE).unwrap_or_default();
    if p.token.is_empty() {
        p.token = Crypto::new_gd().generate_random_bytes(24).as_slice().iter().map(|b| format!("{b:02x}")).collect();
        save(PROFILE, &p);
    }
    p
}
pub fn save_profile(p: &Profile) { save(PROFILE, p); }

/// `godot --path game -- --solo --name Test --shot out.png --after 8 ...`
#[derive(Clone, Debug, Default)]
pub struct Cli {
    pub solo: bool,
    /// With `--solo`: open to others too, on the usual port.
    pub host: bool,
    /// Look around a map without any server: `--view --zone museum --at entry`.
    pub view: bool,
    pub join: Option<String>,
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
    /// Debug builds: keep reading script steps, one a line, from this file.
    pub drive: Option<String>,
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
            "--gear" => c.over.gear = true,
            "--join" => c.join = Some(v()),
            "--password" => c.password = v(),
            "--name" => c.name = Some(v()),
            "--species" => c.species = word(&v()),
            "--palette" => c.palette = v().parse().ok(),
            "--save" => c.save = Some(v()),
            "--shot" => c.shot = Some(v()),
            "--after" => c.after = v().parse().unwrap_or(6.0),
            "--script" => c.script = v().split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect(),
            "--drive" => c.drive = cfg!(debug_assertions).then(&mut v),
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
    fn test_options() {
        let a: Vec<String> = "--solo --name Test --species seal --shot out.png --after 8 --at 12,3.5 --hour 19 --season autumn --weather rain --script right:2,interact".split(' ').map(String::from).collect();
        let c = parse_cli(&a);
        assert!(c.solo && c.name.as_deref() == Some("Test") && c.species == Some(Species::Seal) && c.after == 8.0);
        assert_eq!((c.over.at, c.over.hour, c.over.season, c.over.weather), (Some((12.0, 3.5)), Some(19.0), Some(Season::Autumn), Some(Weather::Rain)));
        assert_eq!(c.script, ["right:2", "interact"]);
        assert_eq!(parse_cli(&["--at".into(), "plaza".into()]).over.spot.as_deref(), Some("plaza"));
    }
}
