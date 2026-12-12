use rustix::fs::{AtFlags, Mode, OFlags, fchmod, fstat, open, openat, statat, unlinkat};
use std::{
    ffi::OsString,
    fs::File,
    io::{self, IsTerminal, Write},
    path::Path,
};

pub(super) struct LaunchFile {
    dir: File,
    name: OsString,
    file: File,
}
impl Drop for LaunchFile {
    fn drop(&mut self) {
        if let (Ok(original), Ok(current)) = (
            fstat(&self.file),
            statat(&self.dir, &self.name, AtFlags::SYMLINK_NOFOLLOW),
        ) && original.st_dev == current.st_dev
            && original.st_ino == current.st_ino
        {
            let _ = unlinkat(&self.dir, &self.name, AtFlags::empty());
        }
    }
}
pub(super) fn deliver(path: Option<&Path>, url: &str) -> io::Result<Option<LaunchFile>> {
    let Some(path) = path else {
        if !io::stderr().is_terminal() {
            return Err(io::Error::other(
                "use --launch-url-file in a private directory when stderr is redirected",
            ));
        }
        writeln!(io::stderr().lock(), "Open {url}")?;
        return Ok(None);
    };
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::other("missing launch file name"))?
        .to_owned();
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let dir = File::from(open(
        parent,
        OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )?);
    let metadata = fstat(&dir)?;
    if metadata.st_uid != rustix::process::geteuid().as_raw() || metadata.st_mode & 0o077 != 0 {
        return Err(io::Error::other(
            "launch directory must be private and caller-owned",
        ));
    }
    let file = File::from(openat(
        &dir,
        &name,
        OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::RUSR | Mode::WUSR,
    )?);
    let mut delivery = LaunchFile { dir, name, file };
    fchmod(&delivery.file, Mode::RUSR | Mode::WUSR)?;
    writeln!(delivery.file, "{url}")?;
    delivery.file.sync_all()?;
    Ok(Some(delivery))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        os::unix::fs::{DirBuilderExt, PermissionsExt, symlink},
    };
    #[test]
    fn exclusive_private_file_cleanup_uses_open_identity() {
        let mut nonce = [0; 8];
        getrandom::fill(&mut nonce).unwrap();
        let root = std::env::temp_dir().join(format!("bn-launch-{}", u64::from_ne_bytes(nonce)));
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        let path = root.join("launch");
        let first = deliver(Some(&path), "test").unwrap();
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert!(deliver(Some(&path), "other").is_err());
        fs::rename(&path, root.join("old")).unwrap();
        symlink("old", &path).unwrap();
        drop(first);
        assert!(path.is_symlink());
        assert!(deliver(Some(&path), "other").is_err());
        fs::remove_file(&path).unwrap();
        fs::set_permissions(&root, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(deliver(Some(&path), "other").is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
