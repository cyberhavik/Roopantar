//! Read-only Linux tools. No runtime dependencies outside the standard library.
use std::{env, fs, io, path::{Path, PathBuf}, os::unix::fs::MetadataExt};

pub fn clean(s: &str) -> String {
    let mut result = String::new();
    for c in s.chars() {
        if c.is_control() {
            result.extend(c.escape_default());
        } else {
            result.push(c);
        }
    }
    result
}

// Linux adaptation of WinRust common/src/search/rules.rs (MIT).
fn excludes(text: &str) -> Vec<Vec<String>> {
    text.trim_start_matches('\u{feff}').lines().map(str::trim)
        .filter(|s| !s.starts_with('#'))
        .map(|s| s.split('/').filter(|p| !p.is_empty()).map(str::to_lowercase).collect::<Vec<_>>())
        .filter(|parts| !parts.is_empty()).collect()
}

fn hidden(path: &Path, rules: &[Vec<String>]) -> bool {
    if rules.is_empty() { return false; }
    let parts: Vec<_> = path.iter().map(|p| p.to_string_lossy().to_lowercase()).collect();
    rules.iter().any(|r| parts.windows(r.len()).any(|w| w == r))
}

use std::fmt::Write;
use std::collections::BinaryHeap;

#[derive(Default)]
pub struct View {
    pub text: String,
    pub note: String,
    pub files: Vec<(bool, PathBuf)>,
}

pub fn files(root: &Path, cancel: &dyn Fn() -> bool) -> io::Result<View> {
    let mut entries = BinaryHeap::new();
    let mut count = 0;
    let mut skipped = 0;
    for item in fs::read_dir(root)? {
        if cancel() { return Err(io::ErrorKind::Interrupted.into()); }
        let Ok(item) = item else { skipped += 1; continue };
        let Ok(kind) = item.file_type() else { skipped += 1; continue };
        count += 1;
        entries.push((!kind.is_dir(), item.path()));
        if entries.len() > 500 { entries.pop(); }
    }
    let mut view = View::default();
    view.files = entries.into_sorted_vec();
    view.note = format!("Showing {} of {count} entries · {skipped} skipped", view.files.len());
    Ok(view)
}

pub fn scan(root: &Path, query: Option<&str>, cancel: &dyn Fn() -> bool) -> io::Result<View> {
    let mut view = View::default();
    let root = root.canonicalize()?;
    let device = root.metadata()?.dev();
    let config = env::var_os("XDG_CONFIG_HOME").map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")));
    let rules = config.and_then(|p| match fs::read_to_string(p.join("roopantar/search-exclude.txt")){
        Err(e) if e.kind()==io::ErrorKind::NotFound=>fs::read_to_string(p.join("winrust/search-exclude.txt")).ok(),
        other=>other.ok(),
    })
        .map(|s| excludes(&s)).unwrap_or_default();
    let needle = query.map(str::to_lowercase);
    let mut pending = vec![root.clone()];
    let mut largest = std::collections::BinaryHeap::new();
    let mut count = 0;
    let mut skipped = 0;
    while let Some(dir) = pending.pop() {
        if cancel() { return Err(io::ErrorKind::Interrupted.into()); }
        let entries = match fs::read_dir(&dir) {
            Ok(e) => e, Err(e) if dir == root => return Err(e),
            Err(_) => { skipped += 1; continue; }
        };
        for entry in entries {
            if cancel() { return Err(io::ErrorKind::Interrupted.into()); }
            let Ok(item) = entry else { skipped += 1; continue };
            let path = item.path();
            if hidden(path.strip_prefix(&root).unwrap_or(&path), &rules) { continue; }
            let Ok(meta) = item.metadata() else { skipped += 1; continue };
            if meta.dev() != device || meta.is_symlink() { continue; }
            if meta.is_dir() { pending.push(path.clone()); }
            if let Some(q) = &needle {
                if item.file_name().to_string_lossy().to_lowercase().contains(q) {
                    writeln!(view.text, "{}", clean(&path.to_string_lossy())).unwrap();
                    count += 1;
                    if count == 500 { view.note = "Stopped at 500 matches".into(); return Ok(view); }
                }
            } else if meta.is_file() {
                largest.push(std::cmp::Reverse((meta.len(), path)));
                if largest.len() > 100 { largest.pop(); }
            }
        }
    }
    for std::cmp::Reverse((size, path)) in largest.into_sorted_vec() {
        writeln!(view.text, "{:10.2} MiB  {}", size as f64 / 1048576., clean(&path.to_string_lossy())).unwrap();
    }
    view.note = format!("{} results · {skipped} unreadable entries", view.text.lines().count());
    Ok(view)
}

fn field<'a>(s: &'a str, name: &str) -> Option<&'a str> {
    s.lines().find_map(|l| l.strip_prefix(name)).map(str::trim)
}

pub fn processes() -> io::Result<View> {
    let mut view = View::default();
    let mut rows = vec![];
    for p in fs::read_dir("/proc")?.flatten() {
        let Ok(pid) = p.file_name().to_string_lossy().parse::<u32>() else { continue };
        let Ok(s) = fs::read_to_string(p.path().join("status")) else { continue };
        let rss = field(&s,"VmRSS:").and_then(|v| v.split_whitespace().next()?.parse::<u64>().ok()).unwrap_or(0);
        rows.push((rss, pid, clean(field(&s,"Name:").unwrap_or("?"))));
    }
    rows.sort_unstable();
    view.text.push_str("     PID    RAM (MiB)    PROCESS\n");
    for (rss,pid,name) in rows.into_iter().rev() {
        writeln!(view.text, "{pid:8}   {:10.1}    {name}", rss as f64 / 1024.).unwrap();
    }
    Ok(view)
}

#[test]
fn linux_rules() {
    let rules = excludes("# ignore\n.git\ncache/tmp\n/\n");
    assert!(hidden(Path::new("src/.Git/info"), &rules));
    assert!(hidden(Path::new("cache/tmp/a"), &rules));
    assert!(!hidden(Path::new("cache/tmp2"), &rules));
    assert_eq!(clean("a\nb"), "a\\nb");
}

fn mib(kib: &str) -> u64 {
    kib.split_whitespace().next().and_then(|v| v.parse::<u64>().ok()).unwrap_or(0) / 1024
}

pub fn status() -> io::Result<View> {
    let mem = fs::read_to_string("/proc/meminfo")?;
    let load = fs::read_to_string("/proc/loadavg")?;
    let kernel = fs::read_to_string("/proc/sys/kernel/osrelease")?;
    let uptime = fs::read_to_string("/proc/uptime")?;
    let minutes = uptime.split('.').next().and_then(|v| v.parse::<u64>().ok()).unwrap_or(0) / 60;
    let total = mib(field(&mem, "MemTotal:").unwrap_or(""));
    let available = mib(field(&mem, "MemAvailable:").unwrap_or(""));
    let mut view = View::default();
    view.text = format!(
        "LINUX       {}  ·  {}\nCPU         {} available threads\nUPTIME      {}d {}h {}m\n\nMEMORY      {} MiB available of {} MiB\nLOAD        {}\n            1 min    5 min    15 min\n",
        kernel.trim(), env::consts::ARCH, std::thread::available_parallelism()?,
        minutes / 1440, minutes / 60 % 24, minutes % 60, available, total,
        load.split_whitespace().take(3).collect::<Vec<_>>().join("     "));
    if let Ok(supplies) = fs::read_dir("/sys/class/power_supply") {
        for entry in supplies.flatten() {
            if let Ok(capacity) = fs::read_to_string(entry.path().join("capacity")) {
                writeln!(view.text, "\nBATTERY     {}%  {}", capacity.trim(), clean(&entry.file_name().to_string_lossy())).unwrap();
            }
        }
    }
    Ok(view)
}

pub fn network() -> io::Result<View> {
    let mut view = View::default();
    view.text.push_str("INTERFACE           RECEIVED MiB      SENT MiB\n");
    for line in fs::read_to_string("/proc/net/dev")?.lines().skip(2) {
        let Some((name, values)) = line.rsplit_once(':') else { continue };
        let mut fields = values.split_whitespace();
        let mut bytes = |n| fields.nth(n).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0) as f64 / 1048576.;
        writeln!(view.text, "{:<18}  {:12.2}  {:12.2}", clean(name.trim()), bytes(0), bytes(7)).unwrap();
    }
    view.note = "Local interface totals since each interface started".into();
    Ok(view)
}

#[test]
fn large_folder_limits_and_cancellation() {
    use std::{cell::Cell, os::unix::fs::symlink};
    let dir = env::temp_dir().join(format!("roopantar-test-{}-{}", std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    for i in 0..1500 {
        fs::File::create(dir.join(format!("sample-{i:04}"))).unwrap().set_len(i).unwrap();
    }
    symlink(&dir, dir.join("loop")).unwrap();
    let calls = Cell::new(0);
    let stop = || { calls.set(calls.get()+1); calls.get() >= 40 };
    assert_eq!(scan(&dir, None, &stop).err().unwrap().kind(), io::ErrorKind::Interrupted);
    assert_eq!(calls.get(), 40);
    assert_eq!(files(&dir, &|| false).unwrap().files.len(), 500);
    let hits = scan(&dir, Some("SAMPLE"), &|| false).unwrap();
    assert_eq!(hits.text.lines().count(), 500);
    let top = scan(&dir, None, &|| false).unwrap();
    assert_eq!(top.text.lines().count(), 100);
    assert!(top.text.lines().next().unwrap().ends_with("sample-1499"));
    fs::remove_dir_all(dir).unwrap();
}
