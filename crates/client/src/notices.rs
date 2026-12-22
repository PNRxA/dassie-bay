//! `-- --godot-notices <file>`: the copyright notices of the engine and of everything in it, as the engine
//! itself knows them. `scripts/export.sh` packs them with every client (`scripts/notices.py` adds the crates).
use godot::classes::Engine;
use godot::prelude::*;
use std::fmt::Write;

const RULE: &str = "====================================================================================================";

fn text(v: Option<Variant>) -> String { v.map(|v| v.to_string()).unwrap_or_default() }
fn list(v: Option<Variant>) -> Vec<String> { v.and_then(|v| v.try_to::<PackedStringArray>().ok()).map(|a| a.as_slice().iter().map(|s| s.to_string()).collect()).unwrap_or_default() }

pub fn godot() -> Result<String, String> {
    let e = Engine::singleton();
    let version = text(e.get_version_info().get("string"));
    let mut o = format!("{RULE}\nGodot Engine {version}\n{RULE}\n\nThis game uses Godot Engine, available under the following license:\n\n{}\n\nGodot contains work of others in its turn:\n", e.get_license_text());
    let mut parts = 0;
    for c in e.get_copyright_info().iter_shared() {
        let _ = write!(o, "\n{}\n", text(c.get("name")));
        let Some(of) = c.get("parts").and_then(|v| v.try_to::<VarArray>().ok()) else { return Err("the engine described its parts in a new way".into()) };
        for p in of.iter_shared().filter_map(|p| p.try_to::<VarDictionary>().ok()) {
            let who = list(p.get("copyright"));
            if who.is_empty() { return Err(format!("no copyright for {}", text(c.get("name")))); }
            for w in who { let _ = writeln!(o, "    (c) {w}"); }
            let _ = writeln!(o, "    Licence: {}", text(p.get("license")));
            parts += 1;
        }
    }
    if parts < 20 || !o.contains("Permission is hereby granted") { return Err("the engine's notices are incomplete".into()); }
    for (name, t) in e.get_license_info().iter_shared() { let _ = write!(o, "\n{RULE}\nThe licence called {name}:\n{RULE}\n\n{}\n", t.to_string().trim_matches('\n')); }
    Ok(o)
}
