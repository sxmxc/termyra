//! Every lookup is relative to a verified directory descriptor. Never reopen
//! a checked pathname for writing, even during rotation.
use rustix::{
    fs::{AtFlags, Mode, OFlags, mkdirat, openat, renameat, statat, unlinkat},
    io::Errno,
    process::geteuid,
};
use sha2::{Digest, Sha256};
use std::{
    env,
    fs::File,
    io::{self, Read, Write},
    os::unix::fs::MetadataExt,
    path::{Component, Path, PathBuf},
};

pub struct Local {
    dir: File,
    name: String,
    _lock: File,
}
fn require(ok: bool) -> io::Result<()> {
    if ok {
        Ok(())
    } else {
        Err(io::ErrorKind::PermissionDenied.into())
    }
}
fn private(f: &File) -> io::Result<()> {
    let m = f.metadata()?;
    require(
        m.is_file()
            && m.uid() == geteuid().as_raw()
            && m.nlink() == 1
            && m.mode() & 0o7777 == 0o600,
    )
}
pub fn digest(origin: &str) -> String {
    Sha256::digest(origin.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
const SAFE: OFlags = OFlags::NOFOLLOW
    .union(OFlags::CLOEXEC)
    .union(OFlags::NONBLOCK);
impl Local {
    pub fn open(origin: &str) -> io::Result<Self> {
        let base = env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| env::home_dir().map(|p| p.join(".local/state")))
            .ok_or(io::ErrorKind::NotFound)?;
        Self::at(&base, origin)
    }
    fn at(base: &Path, origin: &str) -> io::Result<Self> {
        require(base.is_absolute())?;
        let mut dir = File::open("/")?;
        for (part, owned) in base.components().skip(1).map(|c| (c, false)).chain(
            Path::new("termyra/credentials")
                .components()
                .map(|c| (c, true)),
        ) {
            let Component::Normal(name) = part else {
                return Err(io::ErrorKind::InvalidInput.into());
            };
            // A misplaced XDG setting must never put a token in a checkout.
            require(matches!(
                statat(&dir, ".git", AtFlags::SYMLINK_NOFOLLOW),
                Err(Errno::NOENT)
            ))?;
            match mkdirat(&dir, name, Mode::RWXU) {
                Ok(()) | Err(Errno::EXIST) => (),
                Err(e) => return Err(e.into()),
            }
            dir = openat(
                &dir,
                name,
                SAFE | OFlags::DIRECTORY | OFlags::RDONLY,
                Mode::empty(),
            )?
            .into();
            let m = dir.metadata()?;
            let user = m.uid() == geteuid().as_raw();
            require(if owned {
                user && m.mode() & 0o7777 == 0o700
            } else {
                (user || m.uid() == 0)
                    && (m.mode() & 0o022 == 0 || m.uid() == 0 && m.mode() & 0o1000 != 0)
            })?;
        }
        let name = digest(origin);
        let lock = File::from(openat(
            &dir,
            format!("{name}.lock"),
            SAFE | OFlags::CREATE | OFlags::RDWR,
            Mode::RUSR | Mode::WUSR,
        )?);
        private(&lock)?;
        lock.try_lock()?;
        let store = Self {
            dir,
            name,
            _lock: lock,
        };
        // Recover a staged write left by an interrupted process.
        store.remove(&format!("{}.new", store.name))?;
        Ok(store)
    }
    fn entry(&self, name: &str) -> io::Result<Option<File>> {
        match openat(&self.dir, name, SAFE | OFlags::RDONLY, Mode::empty()) {
            Err(Errno::NOENT) => Ok(None),
            Err(e) => Err(e.into()),
            Ok(fd) => {
                let f = File::from(fd);
                private(&f)?;
                Ok(Some(f))
            }
        }
    }
    fn remove(&self, name: &str) -> io::Result<()> {
        if self.entry(name)?.is_some() {
            unlinkat(&self.dir, name, AtFlags::empty())?;
        }
        Ok(())
    }
    pub fn read(&self) -> io::Result<Option<String>> {
        let Some(file) = self.entry(&self.name)? else {
            return Ok(None);
        };
        let mut value = String::new();
        file.take(33).read_to_string(&mut value)?;
        require(super::valid(&value))?;
        Ok(Some(value))
    }
    pub fn replace(&self, value: Option<&str>) -> io::Result<()> {
        if let Some(value) = value {
            require(super::valid(value))?;
            self.entry(&self.name)?;
            let temp = format!("{}.new", self.name);
            let mut f = File::from(openat(
                &self.dir,
                &temp,
                SAFE | OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL,
                Mode::RUSR | Mode::WUSR,
            )?);
            let result = (|| -> io::Result<()> {
                private(&f)?;
                f.write_all(value.as_bytes())?;
                f.sync_all()?;
                renameat(&self.dir, &temp, &self.dir, &self.name)?;
                Ok(())
            })();
            if result.is_err() {
                self.remove(&temp)?;
            }
            result?;
        } else {
            self.remove(&self.name)?;
        }
        self.dir.sync_all()
    }
}

#[test]
fn isolated_rotation() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let root = tempfile::Builder::new()
        .permissions(std::fs::Permissions::from_mode(0o700))
        .tempdir()
        .unwrap();
    // The OS temporary directory itself can be a symlink. Resolve it before
    // exercising the vault's strict no-follow policy inside the fixture.
    let base = root.path().canonicalize().unwrap();
    let open = |o| Local::at(&base, o);
    let origin = "https://game.test";
    let s = open(origin).unwrap();
    assert!(open(origin).is_err());
    s.replace(Some(&"a".repeat(32))).unwrap();
    assert!(
        open("https://game.test:8443")
            .unwrap()
            .read()
            .unwrap()
            .is_none()
    );
    drop(s);
    let s = open(origin).unwrap();
    assert!(s.read().unwrap().is_some());
    s.replace(Some(&"b".repeat(32))).unwrap();
    assert!(s.read().unwrap().unwrap() == "b".repeat(32));
    s.replace(None).unwrap();
    assert!(s.read().unwrap().is_none());
    let path = root.path().join("termyra/credentials").join(&s.name);
    symlink("/dev/null", &path).unwrap();
    assert!(s.read().is_err() && s.replace(Some(&"a".repeat(32))).is_err());
    std::fs::remove_file(&path).unwrap();
    std::fs::write(&path, "invalid").unwrap();
    for mode in [0o600, 0o644] {
        if mode == 0o644 {
            std::fs::write(&path, "b".repeat(32)).unwrap();
        }
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
        assert!(s.read().is_err());
    }
    drop(s);
    std::fs::set_permissions(
        path.parent().unwrap(),
        std::fs::Permissions::from_mode(0o755),
    )
    .unwrap();
    assert!(open(origin).is_err());
    let link = root.path().join("alias");
    symlink(root.path(), &link).unwrap();
    assert!(Local::at(&link, origin).is_err());
}
