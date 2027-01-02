//! SQLite storage. Saves are JSON documents (`PlayerSave`, `WorldSave`), so
//! new fields need no migration; the table layout itself is versioned.
//! All writing happens on its own thread, each batch in one transaction.
use crate::restore::{MapRefs, ObjectRef};
use crate::systems::spawning::Taken;
use anyhow::{Context, Result, bail};
use rusqlite::ErrorCode;
use dassie_shared::*;
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::thread::JoinHandle;

/// Each entry upgrades the layout by one version (`PRAGMA user_version`).
const MIGRATIONS: [&str; SAVE_VERSION] = ["
    CREATE TABLE world (id INTEGER PRIMARY KEY CHECK (id = 1), save TEXT NOT NULL, taken TEXT NOT NULL);
    CREATE TABLE players (
        id INTEGER PRIMARY KEY, token_hash TEXT NOT NULL UNIQUE, name TEXT NOT NULL, save TEXT NOT NULL,
        updated INTEGER NOT NULL DEFAULT (unixepoch())
    );
", "
    -- What the map object indexes inside the saves stood for, and which maps they were made on.
    CREATE TABLE object_refs (map TEXT NOT NULL, idx INTEGER NOT NULL, kind TEXT NOT NULL, x INTEGER NOT NULL, y INTEGER NOT NULL, PRIMARY KEY (map, idx));
    CREATE TABLE map_hashes (map TEXT PRIMARY KEY, hash TEXT NOT NULL);
", "
    -- The tables stay as they are. New in the saves: ranches, treasure maps, scenes, keepsakes, visitors' books, the big dig, pots.
", "
    -- The tables stay as they are. New in the saves: favours, colours of furniture, a style for each room.
", "
    -- The tables stay as they are. New in the saves: what was heard, walks, bonds, tales, the task for the bay, the Bay Book, parties.
", "
    -- The tables stay as they are. New in the saves: what a player has to do with the places below.
"];

pub struct Db { conn: Connection }

/// A copy of the save as it is, recent changes included, beside it: `bay.db.v2.bak`, or `bay.db.v2-2.bak` if there is one already.
fn back_up(conn: &Connection, path: &Path, version: usize) -> Result<PathBuf> {
    let beside = |end: String| { let mut n = path.file_name().unwrap_or_default().to_os_string(); n.push(end); path.with_file_name(n) };
    let part = beside(".bak.part".into());
    if part.exists() { std::fs::remove_file(&part)?; }
    let copy = || -> Result<()> {
        conn.execute("VACUUM INTO ?1", [part.to_str().context("the path is not valid text")?]).map_err(explain)?;
        Ok(std::fs::OpenOptions::new().write(true).open(&part)?.sync_all()?)
    };
    if let Err(e) = copy() { let _ = std::fs::remove_file(&part); return Err(e); }
    let to = (1..).map(|n| beside(if n == 1 { format!(".v{version}.bak") } else { format!(".v{version}-{n}.bak") })).find(|p| !p.exists()).context("no name left")?;
    std::fs::rename(&part, &to)?;
    Ok(to)
}

/// Why a save file won't open, for those who want to say it their own way. In the error chain of `start`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenError {
    /// Another server or game has it open.
    InUse,
    /// Saved by a newer version of the game.
    TooNew,
    /// Not a save file, or a damaged one.
    Damaged,
    /// No room on the disk.
    Full,
}
impl std::fmt::Display for OpenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            OpenError::InUse => "another server is using this bay",
            OpenError::TooNew => "this bay was saved by a newer version of the game",
            OpenError::Damaged => "the save file is damaged, or not a save file at all",
            OpenError::Full => "the disk is full",
        })
    }
}
impl std::error::Error for OpenError {}

fn explain(e: impl Into<anyhow::Error>) -> anyhow::Error {
    let e = e.into();
    if e.downcast_ref::<serde_json::Error>().is_some() { return e.context(OpenError::Damaged); }
    let why = match e.downcast_ref::<rusqlite::Error>().and_then(|e| e.sqlite_error_code()) {
        Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => OpenError::InUse,
        Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) => OpenError::Damaged,
        Some(ErrorCode::DiskFull) => OpenError::Full,
        _ => return e,
    };
    e.context(why)
}

/// Things to write together. Later batches supersede earlier ones.
#[derive(Default)]
pub struct Batch { pub world: Option<(WorldSave, Taken)>, pub players: HashMap<PlayerId, (String, PlayerSave)>, pub refs: Option<MapRefs> }

#[derive(Default)]
pub struct Loaded { pub world: Option<(WorldSave, Taken)>, pub players: Vec<(String, PlayerSave)>, pub refs: MapRefs }

impl Db {
    pub fn open(path: &Path) -> Result<Db> {
        if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        }
        Self::init(Connection::open(path).with_context(|| format!("opening {}", path.display()))?, path)
            .with_context(|| format!("opening {}", path.display()))
    }

    fn init(mut conn: Connection, path: &Path) -> Result<Db> {
        // One server per bay: the lock is held for as long as the file is open.
        let settings = |conn: &Connection| {
            conn.pragma_update(None, "locking_mode", "EXCLUSIVE")?;
            conn.pragma_update(None, "journal_mode", "WAL")?;
            conn.pragma_update(None, "synchronous", "NORMAL")?;
            conn.pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))
        };
        let v = settings(&conn).map_err(explain)? as usize;
        if v > MIGRATIONS.len() { bail!(OpenError::TooNew); }
        if v == MIGRATIONS.len() { return Ok(Db { conn }); }
        // There is no way back from here, except this. A new file has nothing to keep.
        let kept = if v > 0 { Some(back_up(&conn, path, v).context("backing up the save before upgrading it")?) } else { None };
        let migrate = |conn: &mut Connection| {
            let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
            for sql in &MIGRATIONS[v..] { tx.execute_batch(sql)?; }
            tx.pragma_update(None, "user_version", MIGRATIONS.len() as u32)?;
            tx.commit()
        };
        if let Err(e) = migrate(&mut conn) {
            // Nothing has changed, and the next attempt makes its own.
            if let Some(k) = kept { let _ = std::fs::remove_file(k); }
            return Err(explain(e));
        }
        if let Some(k) = kept { tracing::info!("the save is now in layout {}; the file as it was is kept as {}", MIGRATIONS.len(), k.display()); }
        Ok(Db { conn })
    }

    pub fn load(&self) -> Result<Loaded> { self.read().map_err(explain) }
    fn read(&self) -> Result<Loaded> {
        let world = self.conn.query_row("SELECT save, taken FROM world", [], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))).optional()?;
        let world = match world {
            Some((w, t)) => Some((serde_json::from_str(&w).context("reading the world save")?, serde_json::from_str(&t).unwrap_or_default())),
            None => None,
        };
        let mut q = self.conn.prepare("SELECT id, token_hash, save FROM players ORDER BY id")?;
        let rows = q.query_map([], |r| Ok((r.get::<_, u32>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))?;
        let mut players = vec![];
        for r in rows {
            let (id, token, json) = r?;
            // Refuse to run rather than silently replace somebody's save.
            let mut save: PlayerSave = serde_json::from_str(&json).with_context(|| format!("reading the save of player {id}"))?;
            save.id = id;
            players.push((token, save));
        }
        let mut refs = MapRefs::default();
        let mut q = self.conn.prepare("SELECT map, idx, kind, x, y FROM object_refs")?;
        for r in q.query_map([], |r| Ok(((r.get(0)?, r.get(1)?), ObjectRef { kind: r.get(2)?, x: r.get(3)?, y: r.get(4)? })))? {
            let (k, v) = r?;
            refs.objects.insert(k, v);
        }
        let mut q = self.conn.prepare("SELECT map, hash FROM map_hashes")?;
        for r in q.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))? { let (k, v) = r?; refs.hashes.insert(k, v); }
        Ok(Loaded { world, players, refs })
    }

    pub fn write(&mut self, b: &Batch) -> Result<()> {
        let tx = self.conn.transaction()?;
        if let Some((w, t)) = &b.world {
            tx.execute("INSERT INTO world (id, save, taken) VALUES (1, ?1, ?2) ON CONFLICT (id) DO UPDATE SET save = ?1, taken = ?2",
                params![serde_json::to_string(w)?, serde_json::to_string(t)?])?;
        }
        for (id, (token, s)) in &b.players {
            tx.execute("INSERT INTO players (id, token_hash, name, save) VALUES (?1, ?2, ?3, ?4)
                ON CONFLICT (id) DO UPDATE SET token_hash = ?2, name = ?3, save = ?4, updated = unixepoch()",
                params![id, token, s.name, serde_json::to_string(s)?])?;
        }
        if let Some(refs) = &b.refs {
            tx.execute_batch("DELETE FROM object_refs; DELETE FROM map_hashes;")?;
            let mut q = tx.prepare_cached("INSERT INTO object_refs (map, idx, kind, x, y) VALUES (?1, ?2, ?3, ?4, ?5)")?;
            for ((map, idx), o) in &refs.objects { q.execute(params![map, idx, o.kind, o.x, o.y])?; }
            let mut q = tx.prepare_cached("INSERT INTO map_hashes (map, hash) VALUES (?1, ?2)")?;
            for (map, hash) in &refs.hashes { q.execute(params![map, hash])?; }
        }
        tx.commit()?;
        Ok(())
    }
}

/// Who has a save here, for the host: (id, name, hours played, last saved).
pub fn residents(path: &Path) -> Result<Vec<(PlayerId, String, f64, String)>> {
    let db = existing(path)?;
    let mut q = db.conn.prepare("SELECT id, name, save, datetime(updated, 'unixepoch') FROM players ORDER BY id")?;
    let rows = q.query_map([], |r| Ok((r.get::<_, u32>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?)))?;
    rows.map(|r| {
        let (id, name, save, when) = r?;
        Ok((id, name, serde_json::from_str::<PlayerSave>(&save).map_or(0.0, |s| s.play_seconds / 3600.0), when))
    }).collect()
}

/// Deletes a player for good, with their furniture and fields outdoors. What they gave the bay stays.
pub fn remove_resident(path: &Path, who: &str) -> Result<String> {
    let mut db = existing(path)?;
    let mut l = db.load()?;
    let i = l.players.iter().position(|(_, s)| name_key(&s.name) == name_key(who) || who.strip_prefix('#').is_some_and(|n| n.parse() == Ok(s.id)))
        .with_context(|| format!("nobody called \"{who}\" has a save in this bay"))?;
    let (_, gone) = l.players.swap_remove(i);
    if let Some((w, _)) = &mut l.world {
        w.placed.retain(|f| f.owner != gone.id);
        w.soil.retain(|s| s.owner != gone.id);
        w.dropped.retain(|d| d.owner != gone.id);
        w.in_pots.retain(|x| x.0 != gone.id);
        for who in [&mut w.bay_task.here, &mut w.bay_task.by, &mut w.party.here, &mut w.party.by] { who.remove(&gone.id); }
        // Their number is never given to anyone else.
        w.last_player = w.last_player.max(gone.id);
    }
    db.write(&Batch { world: l.world, ..Default::default() })?;
    db.conn.execute("DELETE FROM players WHERE id = ?1", [gone.id])?;
    Ok(gone.name)
}

fn existing(path: &Path) -> Result<Db> {
    if !path.is_file() { bail!("there is no save file at {}", path.display()); }
    Db::open(path)
}

/// Owns the database on a background thread.
pub struct Writer { tx: Option<mpsc::Sender<Batch>>, thread: Option<JoinHandle<()>>, trouble: Trouble }

/// Why the last attempt to save failed, if it did.
type Trouble = Arc<Mutex<Option<String>>>;
fn set(t: &Trouble, why: Option<String>) { *t.lock().unwrap_or_else(PoisonError::into_inner) = why; }

impl Writer {
    pub fn spawn(mut db: Db) -> Result<Writer> {
        let (tx, rx) = mpsc::channel::<Batch>();
        let trouble = Trouble::default();
        let shared = trouble.clone();
        let thread = std::thread::Builder::new().name("dassie-db".into()).spawn(move || {
            let mut pending = Batch::default();
            while let Ok(b) = rx.recv() {
                merge(&mut pending, b);
                while let Ok(b) = rx.try_recv() { merge(&mut pending, b); }
                match db.write(&pending) {
                    Ok(()) => { pending = Batch::default(); set(&shared, None); }
                    // Keep it: the next save tries again.
                    Err(e) => { tracing::error!("saving failed, will retry: {e:#}"); set(&shared, Some(format!("{e:#}"))); }
                }
            }
            if pending.world.is_some() || !pending.players.is_empty() {
                std::thread::sleep(std::time::Duration::from_millis(500));
                match db.write(&pending) {
                    Ok(()) => set(&shared, None),
                    Err(e) => { tracing::error!("final save failed: {e:#}"); set(&shared, Some(format!("{e:#}"))); }
                }
            }
        })?;
        Ok(Writer { tx: Some(tx), thread: Some(thread), trouble })
    }
    pub fn save(&self, b: Batch) { if let Some(tx) = &self.tx && tx.send(b).is_err() { tracing::error!("database thread is gone"); set(&self.trouble, Some("the thread that saves has stopped".into())); } }
    /// Why the last attempt to save failed, if it did.
    pub fn trouble(&self) -> Option<String> { self.trouble.lock().unwrap_or_else(PoisonError::into_inner).clone() }
    /// Waits for everything queued to reach the disk.
    pub fn finish(mut self) -> Result<(), String> { self.close(); self.trouble().map_or(Ok(()), Err) }
    fn close(&mut self) {
        self.tx = None;
        if let Some(t) = self.thread.take() && t.join().is_err() { set(&self.trouble, Some("the thread that saves has crashed".into())); }
    }
}

fn merge(into: &mut Batch, b: Batch) {
    if b.world.is_some() { into.world = b.world; }
    if b.refs.is_some() { into.refs = b.refs; }
    into.players.extend(b.players);
}

/// Waits as well.
impl Drop for Writer { fn drop(&mut self) { self.close(); } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_overwrite_and_lock() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sub/bay.db");
        let mut db = Db::open(&path).unwrap();
        assert!(db.load().unwrap().world.is_none());
        let mut s = PlayerSave { id: 3, name: "Ann".into(), pebbles: 5, ..Default::default() };
        s.collection.found.insert("sardine".into(), (2, 14.5));
        for pebbles in [5, 9] {
            s.pebbles = pebbles;
            let world = WorldSave { bay_name: "B".into(), time: pebbles as f64, ..Default::default() };
            db.write(&Batch { world: Some((world, Taken::default())), players: HashMap::from([(3, ("h".into(), s.clone()))]), refs: None }).unwrap();
        }
        let l = db.load().unwrap();
        assert_eq!(l.world.unwrap().0.time, 9.0);
        assert_eq!(l.players, vec![("h".to_string(), s)]);
        assert_eq!(why(&path), Some(OpenError::InUse), "one server at a time");
        drop(db);
        assert!(Db::open(&path).is_ok());
    }

    fn why(path: &Path) -> Option<OpenError> { Db::open(path).err().expect("refused").downcast_ref::<OpenError>().copied() }

    #[test]
    fn a_host_can_send_someone_away() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bay.db");
        assert!(residents(&path).is_err() && !path.exists(), "looking does not make a file");
        let mut db = Db::open(&path).unwrap();
        let world = WorldSave { placed: [1, 2].map(|owner| Placed { id: owner, item: "wooden_chair".into(), owner, ..Default::default() }).into(), ..Default::default() };
        let player = |id, name: &str| (id, (format!("h{id}"), PlayerSave { id, name: name.into(), play_seconds: 7200.0, ..Default::default() }));
        db.write(&Batch { world: Some((world, Taken::default())), players: HashMap::from([player(1, "Ann"), player(2, "Newcomer")]), refs: None }).unwrap();
        drop(db);
        assert_eq!(residents(&path).unwrap().iter().map(|r| (r.0, r.1.as_str(), r.2)).collect::<Vec<_>>(), [(1, "Ann", 2.0), (2, "Newcomer", 2.0)]);
        assert!(remove_resident(&path, "Bob").is_err());
        assert_eq!(remove_resident(&path, " newcomer").unwrap(), "Newcomer");
        let l = Db::open(&path).unwrap().load().unwrap();
        let w = l.world.unwrap().0;
        assert_eq!((l.players.len(), w.placed.len(), w.placed[0].owner, w.last_player), (1, 1, 1, 2));
    }

    #[test]
    fn the_reason_is_the_real_one() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bay.db");
        std::fs::write(&path, "just a text file, long enough to look like something. ".repeat(40)).unwrap();
        assert_eq!(why(&path), Some(OpenError::Damaged));
        let torn = dir.path().join("torn.db");
        Db::open(&torn).unwrap().conn.execute("INSERT INTO players (id, token_hash, name, save) VALUES (1, 'h', 'Ann', '{\"id\": ')", []).unwrap();
        let e = Db::open(&torn).unwrap().load().err().unwrap();
        assert!(e.downcast_ref::<OpenError>() == Some(&OpenError::Damaged) && format!("{e:#}").contains("player 1"), "{e:#}");
        let nowhere = path.join("inside a file/bay.db");
        assert_eq!(why(&nowhere), None, "none of the usual reasons");
    }

    #[test]
    fn newer_layouts_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bay.db");
        Connection::open(&path).unwrap().pragma_update(None, "user_version", 99).unwrap();
        assert_eq!(why(&path), Some(OpenError::TooNew));
    }

    #[test]
    fn an_older_layout_is_copied_before_it_is_raised() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bay.db");
        let files = || { let mut v: Vec<String> = std::fs::read_dir(dir.path()).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect(); v.sort(); v };
        let version = |p: &Path| Connection::open(p).unwrap().pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0)).unwrap() as usize;
        let old = |pebbles: u32| {
            let _ = std::fs::remove_file(&path);
            let db = Connection::open(&path).unwrap();
            for sql in &MIGRATIONS[..2] { db.execute_batch(sql).unwrap(); }
            db.pragma_update(None, "user_version", 2).unwrap();
            db.execute("INSERT INTO players (id, token_hash, name, save) VALUES (1, 'h', 'Ann', ?1)", [format!("{{\"pebbles\": {pebbles}}}")]).unwrap();
        };
        old(5);
        assert_eq!(Db::open(&path).unwrap().load().unwrap().players[0].1.pebbles, 5);
        assert_eq!(files(), ["bay.db", "bay.db.v2.bak"]);
        // Older games go by this number, and refuse.
        assert_eq!((version(&path), version(&dir.path().join("bay.db.v2.bak"))), (SAVE_VERSION, 2));
        drop(Db::open(&path).unwrap());
        assert_eq!(files().len(), 2, "once");
        // Back to the old game with its copy, and forward again: neither copy is lost.
        old(6);
        drop(Db::open(&path).unwrap());
        assert_eq!(files(), ["bay.db", "bay.db.v2-2.bak", "bay.db.v2.bak"]);
        assert_eq!(Db::open(&dir.path().join("bay.db.v2.bak")).unwrap().load().unwrap().players[0].1.pebbles, 5);
        // A new bay has nothing to copy.
        drop(Db::open(&dir.path().join("new.db")).unwrap());
        assert!(files().iter().all(|f| !f.starts_with("new.db.")), "{:?}", files());
    }
}
