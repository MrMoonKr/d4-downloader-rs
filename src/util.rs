//! Small helpers: threads, whole-file writes, patterns, hex.

use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use anyhow::{bail, ensure, Context, Result};

pub fn human(n: u64) -> String {
    let mut amount = n as f64;
    for unit in ["B", "KB", "MB", "GB"] {
        if amount < 1000.0 {
            return if unit == "B" {
                format!("{amount} B")
            } else {
                format!("{amount:.1} {unit}")
            };
        }
        amount /= 1000.0;
    }
    format!("{amount:.2} TB")
}

/// Runs `work` on every item over `jobs` threads, stopping at the first error.
pub fn parallel<T: Sync>(jobs: usize, items: &[T], work: impl Fn(&T) -> Result<()> + Sync) -> Result<()> {
    let next = AtomicUsize::new(0);
    let first_error = Mutex::new(None);
    let run_worker = || loop {
        let index = next.fetch_add(1, Ordering::Relaxed);
        let Some(item) = items.get(index) else {
            break;
        };
        let result = work(item);
        if let Err(e) = result {
            next.store(items.len(), Ordering::Relaxed);
            first_error.lock().unwrap().get_or_insert(e);
        }
    };

    let threads = jobs.min(items.len());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(run_worker);
        }
    });

    let error = first_error.into_inner().unwrap();
    match error {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

/// Through a temporary name, so an interrupted write never looks complete.
pub fn write_whole(path: &Path, data: &[u8]) -> Result<()> {
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    let folder = path.parent().context("no parent folder")?;
    fs::create_dir_all(folder)?;

    let process = std::process::id();
    let number = COUNT.fetch_add(1, Ordering::Relaxed);
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(format!(".{process}.{number}.part"));

    let written = fs::write(&tmp, data);
    let done = written.and_then(|()| fs::rename(&tmp, path));
    if done.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    done.with_context(|| format!("writing {}", path.display()))
}

/// Makes the folder, and fails when its disk has less than `need` free.
pub fn make_room(out: &Path, need: u64) -> Result<()> {
    fs::create_dir_all(out)?;
    let free = fs4::available_space(out)?;
    ensure!(
        need <= free,
        "{} needed, {} free on the disk of {}",
        human(need),
        human(free),
        out.display()
    );
    Ok(())
}

/// Whether `text` matches `pattern` (* any run, ? one character), case ignored.
pub fn glob(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.to_lowercase().chars().collect();
    let text: Vec<char> = text.to_lowercase().chars().collect();
    let mut pattern_at = 0;
    let mut text_at = 0;
    // Where the last * is, and where in the text what follows it was last tried.
    let mut star: Option<(usize, usize)> = None;
    while text_at < text.len() {
        let wanted = pattern.get(pattern_at).copied();
        let actual = text[text_at];
        if wanted == Some('*') {
            star = Some((pattern_at, text_at));
            pattern_at += 1;
        } else if wanted == Some('?') || wanted == Some(actual) {
            pattern_at += 1;
            text_at += 1;
        } else if let Some((star_at, tried_at)) = star {
            // The * takes one character more.
            let retry_at = tried_at + 1;
            star = Some((star_at, retry_at));
            pattern_at = star_at + 1;
            text_at = retry_at;
        } else {
            return false;
        }
    }
    let rest = &pattern[pattern_at..];
    rest.iter().all(|&c| c == '*')
}

/// Whether any pattern matches; with no patterns, everything does.
pub fn any_glob(patterns: &[String], text: &str) -> bool {
    patterns.is_empty() || patterns.iter().any(|p| glob(p, text))
}

/// Fails on a path from a CDN that would leave the output folder.
pub fn check_paths<'a>(paths: impl IntoIterator<Item = &'a str>) -> Result<()> {
    for path in paths {
        let has_windows_part = path.contains([':', '\\']);
        let is_absolute = path.starts_with('/');
        let goes_up = path.split('/').any(|part| part == "..");
        if has_windows_part || is_absolute || goes_up {
            bail!("path leaves the output folder: {path}");
        }
    }
    Ok(())
}

/// The text as a JSON string, in its quotes.
pub fn json_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            c if c.is_control() => {
                let code = c as u32;
                let escaped = format!("\\u{code:04x}");
                out.push_str(&escaped);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn unhex(text: &str) -> Result<Vec<u8>> {
    let is_even = text.len().is_multiple_of(2);
    ensure!(is_even && text.is_ascii(), "{text:?} is not hex");
    let mut bytes: Vec<u8> = Vec::with_capacity(text.len() / 2);
    for at in (0..text.len()).step_by(2) {
        let digits = &text[at..at + 2];
        let byte = u8::from_str_radix(digits, 16).with_context(|| format!("{text:?} is not hex"))?;
        bytes.push(byte);
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patterns() {
        assert!(glob("base/meta/*", "Base/meta/12"));
        assert!(glob("*barb*axe", "Big_Barbarian_Axe_axe"));
        assert!(glob("base/?.dat", "base/a.dat") && !glob("base/?.dat", "base/ab.dat"));
        assert!(!glob("meta", "base/meta") && glob("*", ""));
        assert!(any_glob(&[], "a") && !any_glob(&["b".into()], "a"));
    }

    #[test]
    fn paths_stay_in_the_output_folder() {
        assert!(check_paths(["a/b..c", "a"]).is_ok());
        for bad in ["../a", "a/../b", "C:/a", "/a", "a\\..\\b"] {
            assert!(check_paths([bad]).is_err(), "{bad}");
        }
    }

    #[test]
    fn parallel_does_every_item_or_tells_the_error() {
        let sum = AtomicUsize::new(0);
        let items: Vec<usize> = (1..=100).collect();
        parallel(7, &items, |n| {
            sum.fetch_add(*n, Ordering::Relaxed);
            Ok(())
        })
        .unwrap();
        assert_eq!(sum.into_inner(), 5050);
        assert!(parallel(3, &items, |n| if *n == 50 { bail!("no") } else { Ok(()) }).is_err());
    }
}
