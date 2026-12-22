//! SQLite storage. Saves are JSON documents (`PlayerSave`, `WorldSave`), so
//! new fields need no migration; the table layout itself is versioned.
//! All writing happens on its own thread, each batch in one transaction.
use crate::restore::{MapRefs, ObjectRef};
use crate::systems::spawning::Taken;
use anyhow::{Context, Result, bail};
use dassie_shared::*;
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::HashMap;
use std::path::Path;
use std::sync::mpsc;
use std::thread::JoinHandle;

/// Each entry upgrades the layout by one version (`PRAGMA user_version`).
const MIGRATIONS: [&str; 2] = ["
    CREATE TABLE world (id INTEGER PRIMARY KEY CHECK (id = 1), save TEXT NOT NULL, taken TEXT NOT NULL);
    CREATE TABLE players (
        id INTEGER PRIMARY KEY, token_hash TEXT NOT NULL UNIQUE, name TEXT NOT NULL, save TEXT NOT NULL,
        updated INTEGER NOT NULL DEFAULT (unixepoch())
    );
", "
    -- What the map object indexes inside the saves stood for, and which maps they were made on.
    CREATE TABLE object_refs (map TEXT NOT NULL, idx INTEGER NOT NULL, kind TEXT NOT NULL, x INTEGER NOT NULL, y INTEGER NOT NULL, PRIMARY KEY (map, idx));
    CREATE TABLE map_hashes (map TEXT PRIMARY KEY, hash TEXT NOT NULL);
"];

pub struct Db { conn: Connection }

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
        Self::init(Connection::open(path).with_context(|| format!("opening {}", path.display()))?)
            .with_context(|| format!("{} (is another server using this bay?)", path.display()))
    }

    fn init(mut conn: Connection) -> Result<Db> {
        // One server per bay: the lock is held for as long as the file is open.
        conn.pragma_update(None, "locking_mode", "EXCLUSIVE")?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        let v = conn.pragma_query_value(None, "user_version", |r| r.get::<_, u32>(0))? as usize;
        if v > MIGRATIONS.len() { bail!("this bay was saved by a newer version of the game (layout {v})"); }
        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        for sql in &MIGRATIONS[v..] { tx.execute_batch(sql)?; }
        tx.pragma_update(None, "user_version", MIGRATIONS.len() as u32)?;
        tx.commit()?;
        Ok(Db { conn })
    }

    pub fn load(&self) -> Result<Loaded> {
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

/// Owns the database on a background thread.
pub struct Writer { tx: Option<mpsc::Sender<Batch>>, thread: Option<JoinHandle<()>> }

impl Writer {
    pub fn spawn(mut db: Db) -> Result<Writer> {
        let (tx, rx) = mpsc::channel::<Batch>();
        let thread = std::thread::Builder::new().name("dassie-db".into()).spawn(move || {
            let mut pending = Batch::default();
            while let Ok(b) = rx.recv() {
                merge(&mut pending, b);
                while let Ok(b) = rx.try_recv() { merge(&mut pending, b); }
                match db.write(&pending) {
                    Ok(()) => pending = Batch::default(),
                    // Keep it: the next save tries again.
                    Err(e) => tracing::error!("saving failed, will retry: {e:#}"),
                }
            }
            if pending.world.is_some() || !pending.players.is_empty() {
                std::thread::sleep(std::time::Duration::from_millis(500));
                if let Err(e) = db.write(&pending) { tracing::error!("final save failed: {e:#}"); }
            }
        })?;
        Ok(Writer { tx: Some(tx), thread: Some(thread) })
    }
    pub fn save(&self, b: Batch) { if let Some(tx) = &self.tx && tx.send(b).is_err() { tracing::error!("database thread is gone"); } }
}

fn merge(into: &mut Batch, b: Batch) {
    if b.world.is_some() { into.world = b.world; }
    if b.refs.is_some() { into.refs = b.refs; }
    into.players.extend(b.players);
}

/// Waits for everything queued to reach the disk.
impl Drop for Writer {
    fn drop(&mut self) {
        self.tx = None;
        if let Some(t) = self.thread.take() { let _ = t.join(); }
    }
}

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
        assert!(Db::open(&path).is_err(), "one server at a time");
        drop(db);
        assert!(Db::open(&path).is_ok());
    }

    #[test]
    fn newer_layouts_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bay.db");
        Connection::open(&path).unwrap().pragma_update(None, "user_version", 99).unwrap();
        assert!(format!("{:#}", Db::open(&path).err().unwrap()).contains("newer version"));
    }
}
