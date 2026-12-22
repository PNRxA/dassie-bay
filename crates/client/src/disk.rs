//! Small files that must survive a crash, a full disk or a bad edit. No Godot
//! types: paths come in as real ones, so all of it is tested on real files.
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

fn beside(path: &Path, ext: &str) -> PathBuf {
    let mut p = path.as_os_str().to_owned();
    p.push(ext);
    p.into()
}

/// Replaces `path` in one step, and only once every byte is safely on the disk.
/// Whatever was there stays untouched when anything goes wrong.
pub fn write(path: &Path, text: &str) -> io::Result<()> {
    if let Some(d) = path.parent() { fs::create_dir_all(d)?; }
    let tmp = beside(path, ".tmp");
    let done = File::create(&tmp).and_then(|mut f| { f.write_all(text.as_bytes())?; f.sync_all() }).and_then(|()| fs::rename(&tmp, path));
    if done.is_err() { let _ = fs::remove_file(&tmp); }
    done
}

/// Like [`write`], keeping the previous version as `<path>.bak` as long as it was a good one.
pub fn write_kept(path: &Path, text: &str, good: impl Fn(&str) -> bool) -> io::Result<()> {
    if let Ok(old) = fs::read_to_string(path) && old != text && good(&old) { write(&beside(path, ".bak"), &old)?; }
    write(path, text)
}

/// The file or, failing that, its backup.
#[derive(Debug, PartialEq)]
pub enum Read<T> {
    Fresh,
    Good(T),
    /// The file was damaged; this came from the backup or from what could be read of it.
    Rescued(T),
    /// There was something, and nothing of it could be used.
    Lost,
}

/// `parse` reads a whole file, `salvage` makes the best of a damaged one.
/// A damaged file is moved aside, never deleted. An error means even that was
/// not possible: then nothing may be written over it.
pub fn read<T>(path: &Path, parse: impl Fn(&str) -> Option<T>, salvage: impl Fn(&str) -> Option<T>) -> io::Result<Read<T>> {
    let text = |p: &Path| match fs::read(p) {
        Ok(b) => Ok(Some(String::from_utf8_lossy(&b).into_owned())),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    };
    let (main, backup) = (text(path), text(&beside(path, ".bak")).ok().flatten());
    if let Ok(Some(t)) = &main && let Some(v) = parse(t) { return Ok(Read::Good(v)); }
    let nothing = matches!(main, Ok(None));
    if !nothing { set_aside(path)?; }
    let main = main.ok().flatten();
    let saved = backup.as_deref().and_then(&parse).or_else(|| main.as_deref().and_then(&salvage)).or_else(|| backup.as_deref().and_then(&salvage));
    Ok(match saved { Some(v) => Read::Rescued(v), None if nothing && backup.is_none() => Read::Fresh, None => Read::Lost })
}

/// Moves a damaged file to the first free `<path>.broken`, `.broken2`...
pub fn set_aside(path: &Path) -> io::Result<PathBuf> {
    let to = (1..).map(|n| beside(path, &if n == 1 { ".broken".to_string() } else { format!(".broken{n}") })).find(|p| !p.exists()).expect("some name is free");
    fs::rename(path, &to)?;
    Ok(to)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A folder of its own for one test, gone afterwards.
    pub struct Dir(pub PathBuf);
    impl Dir {
        pub fn new(name: &str) -> Dir {
            let d = std::env::temp_dir().join(format!("dassie-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&d);
            fs::create_dir_all(&d).unwrap();
            Dir(d)
        }
    }
    impl Drop for Dir { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

    fn num(s: &str) -> Option<u32> { s.parse().ok() }
    fn first(s: &str) -> Option<u32> { s.split(' ').next()?.parse().ok() }

    #[test]
    fn damaged_files_are_rescued_and_kept() {
        let d = Dir::new("rescue");
        let p = d.0.join("sub/a.json");
        assert_eq!(read(&p, num, first).unwrap(), Read::Fresh);
        write_kept(&p, "1", |s| num(s).is_some()).unwrap();
        write_kept(&p, "2", |s| num(s).is_some()).unwrap();
        assert_eq!(read(&p, num, first).unwrap(), Read::Good(2));
        // Damaged: the backup answers, and the damaged one is still there to look at.
        fs::write(&p, "3 oops").unwrap();
        assert_eq!(read(&p, num, first).unwrap(), Read::Rescued(1));
        assert_eq!(fs::read_to_string(beside(&p, ".broken")).unwrap(), "3 oops");
        // Gone altogether: same.
        assert_eq!(read(&p, num, first).unwrap(), Read::Rescued(1));
        // A damaged file never becomes the backup.
        fs::write(&p, "4 oops").unwrap();
        write_kept(&p, "5", |s| num(s).is_some()).unwrap();
        assert_eq!(fs::read_to_string(beside(&p, ".bak")).unwrap(), "1");
        // Both damaged: whatever can be read of them, and a second name for the pieces.
        fs::write(&p, "6 oops").unwrap();
        fs::write(beside(&p, ".bak"), "").unwrap();
        assert_eq!(read(&p, num, first).unwrap(), Read::Rescued(6));
        assert_eq!(fs::read_to_string(beside(&p, ".broken2")).unwrap(), "6 oops");
        fs::write(&p, [0xff, 0xfe]).unwrap();
        assert_eq!(read(&p, num, first).unwrap(), Read::Lost);
    }

    #[test]
    fn a_failed_write_leaves_the_old_file() {
        let d = Dir::new("full");
        let p = d.0.join("a.json");
        write(&p, "old").unwrap();
        // Something in the way of the side file, as a full disk would be.
        fs::create_dir(beside(&p, ".tmp")).unwrap();
        assert!(write(&p, "new").is_err());
        assert_eq!(fs::read_to_string(&p).unwrap(), "old");
    }
}
