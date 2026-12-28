use std::{env, fs, path::Path};
fn walk(root: &Path, dir: &Path, snapshot: &Path, out: &mut String) {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if dir == root && error.kind() == std::io::ErrorKind::NotFound => return,
        Err(error) => panic!("read UI directory {}: {error}", dir.display()),
    };
    let mut entries: Vec<_> = entries.map(|e| e.unwrap().path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            walk(root, &p, snapshot, out);
        } else if p.is_file() {
            println!("cargo:rerun-if-changed={}", p.display());
            let name = p.strip_prefix(root).unwrap().to_str().unwrap();
            let copy = snapshot.join(name);
            fs::create_dir_all(copy.parent().unwrap()).unwrap();
            fs::copy(&p, &copy).unwrap();
            out.push_str(&format!("({name:?}, include_bytes!({:?})),\n", copy));
        }
    }
}
#[path = "build_support/ui_kind.rs"]
mod ui_kind;

fn main() {
    println!("cargo:rerun-if-changed=ui/dist");
    println!("cargo:rerun-if-changed=build_support");
    println!("cargo:rerun-if-changed=src");
    // Worktrees have their own HEAD/index and share branch/tag references.
    let mut paths = vec![
        "HEAD".to_owned(),
        "index".into(),
        "refs/tags".into(),
        "packed-refs".into(),
    ];
    if let Some(branch) = git_output(&["symbolic-ref", "-q", "HEAD"]) {
        paths.push(branch);
    }
    for path in paths {
        if let Some(path) = git_output(&["rev-parse", "--git-path", &path]) {
            println!("cargo:rerun-if-changed={path}");
        }
    }
    // Dirty version metadata changes when any tracked file changes, including
    // docs and build policy outside src. Cargo otherwise caches build scripts.
    if let Some(files) = git_output(&["ls-files", "-z"]) {
        for path in files.split('\0').filter(|path| !path.is_empty()) {
            println!("cargo:rerun-if-changed={path}");
        }
    }
    println!("cargo:rerun-if-env-changed=BN_VERSION");
    let mut out = String::from("pub static ASSETS: &[(&str, &[u8])] = &[\n");
    let output = std::path::PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let snapshot = output.join("embedded-ui");
    if snapshot.exists() {
        fs::remove_dir_all(&snapshot).unwrap();
    }
    let root = Path::new("ui/dist");
    walk(root, root, &snapshot, &mut out);
    println!(
        "cargo:rustc-env=BN_UI_KIND={}",
        ui_kind::embedded_ui_kind(&snapshot)
    );
    out.push_str("];\n");
    fs::write(output.join("assets.rs"), out).unwrap();
    let version = env::var("BN_VERSION")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| {
            git_output(&["describe", "--tags", "--match", "v*", "--always", "--dirty"])
                .unwrap_or_else(|| "dev".into())
        });
    println!("cargo:rustc-env=BN_VERSION={version}");
}

fn git_output(args: &[&str]) -> Option<String> {
    std::process::Command::new("git")
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .filter(|s| !s.is_empty())
}
