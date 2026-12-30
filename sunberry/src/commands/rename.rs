// Better names for the locals sunberry has nothing to name after, from a provider's model (ai.rs)
// or from Fae: a small model that
// reads a script and guesses what its variables were called. It runs on this machine, as the
// `fae` program (https://github.com/mspaint-cc/oss) with a model file next to it.
//
// Either only suggests. Sunberry prints the script again with the names it takes, so all that can
// change is what a local variable is called, and never to a name that already means something.

use std::{
    collections::HashMap,
    io::{Error, Read},
    path::PathBuf,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

use clap::Args;
use serde::Deserialize;

use super::ai::Ai;

const TIMEOUT: Duration = Duration::from_secs(300);

#[derive(Debug, Clone, Args)]
pub struct Renamer {
    /// Name variables with this Fae model (a .snm file, see https://huggingface.co/mspaint-oss).
    /// Runs on this machine
    #[arg(long, value_name = "MODEL")]
    pub rename: Option<PathBuf>,

    /// The `fae` program that runs the model
    #[arg(long, value_name = "PROGRAM", default_value = "fae")]
    pub fae: PathBuf,

    /// How sure Fae has to be of a name, from 0 (take every guess) to 1. Most guesses are
    /// under 0.1, even good ones: one variable can be called many things
    #[arg(long, value_name = "0-1", default_value_t = 0.2)]
    pub min_confidence: f64,

    /// (from `serve --rename-when-asked`) the most lines a script can have
    #[arg(skip)]
    pub most_lines: Option<usize>,

    #[command(flatten)]
    pub ai: Ai,
}

#[derive(Deserialize)]
struct Answer {
    locals: Vec<Local>,
}

#[derive(Deserialize)]
struct Local {
    original: String,
    // best first
    candidates: Vec<(String, f64)>,
}

// v1, p2: a local sunberry found nothing to name after
pub fn placeholder(name: &str) -> bool {
    name.strip_prefix(['v', 'p']).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

impl Renamer {
    /// Whether there's a model to ask
    pub fn active(&self) -> bool {
        self.rename.is_some() || self.ai.ai.is_some()
    }

    /// Who the names are from
    pub fn model(&self) -> &str {
        if self.ai.ai.is_some() { self.ai.model().unwrap_or("?") } else { "Fae" }
    }

    /// What to call the placeholders in `source`
    pub fn suggest(&self, source: &str) -> Result<HashMap<String, String>, Error> {
        let mut names: Vec<&str> = source.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').filter(|n| placeholder(n)).collect();
        names.sort_unstable();
        names.dedup();
        if names.is_empty() {
            return Ok(HashMap::new());
        }
        // (a script can have a lot in one line)
        if let Some(most) = self.most_lines.filter(|&most| source.lines().count() > most || source.len() / 200 > most) {
            return Err(Error::other(format!("this server only names scripts up to {most} lines")));
        }
        if self.ai.ai.is_some() {
            return self.ai.suggest(source, &names);
        }
        let Some(model) = &self.rename else { return Ok(HashMap::new()) };
        let file = TempFile::new(source)?;
        // (names sunberry worked out itself stay, and Fae reads them as hints)
        let only = ["v", "p"].iter().flat_map(|p| (1..=9).map(move |d| format!("{p}{d}*"))).collect::<Vec<_>>().join(",");
        let mut fae = Command::new(&self.fae);
        after_the_rest(&mut fae);
        let mut child = fae
            .arg("rename")
            .arg("--model")
            .arg(model)
            .arg("--file")
            .arg(&file.0)
            .args(["--json", "--only", &only, "--min-confidence", &self.min_confidence.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| Error::new(e.kind(), format!("couldn't start {}: {e}", self.fae.display())))?;
        let reader = |mut from: Box<dyn Read + Send>| {
            std::thread::spawn(move || {
                let mut out = Vec::new();
                from.read_to_end(&mut out).map(|_| out)
            })
        };
        let out = reader(Box::new(child.stdout.take().unwrap()));
        let err = reader(Box::new(child.stderr.take().unwrap()));
        let started = Instant::now();
        let status = loop {
            if let Some(status) = child.try_wait()? {
                break status;
            }
            if started.elapsed() > TIMEOUT {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Error::other("fae took more than 5 minutes"));
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        let read = |t: std::thread::JoinHandle<Result<Vec<u8>, Error>>| t.join().unwrap_or_else(|_| Err(Error::other("reading fae's output failed")));
        let (out, err) = (read(out)?, read(err)?);
        if !status.success() {
            let why = String::from_utf8_lossy(&err);
            return Err(Error::other(format!("fae failed: {}", why.trim().lines().next().unwrap_or("it didn't say why"))));
        }
        let answer: Answer = serde_json::from_slice(&out).map_err(|e| Error::other(format!("fae's answer doesn't read: {e}")))?;
        Ok(answer
            .locals
            .into_iter()
            .filter(|l| placeholder(&l.original))
            .filter_map(|l| {
                let (name, _) = l.candidates.into_iter().find(|(name, sure)| *sure >= self.min_confidence && !placeholder(name))?;
                Some((l.original, name))
            })
            .collect())
    }
}

// It takes every core for seconds or minutes, so whatever else runs here goes first
#[cfg(unix)]
fn after_the_rest(program: &mut Command) {
    use std::os::unix::process::CommandExt;
    // SAFETY: only a system call between fork and exec, which is allowed there
    unsafe {
        program.pre_exec(|| {
            // (not being able to is no reason not to run)
            libc::setpriority(libc::PRIO_PROCESS, 0, 15);
            Ok(())
        });
    }
}

#[cfg(not(unix))]
fn after_the_rest(_: &mut Command) {}

// a file only this user can read, gone when this is dropped
struct TempFile(PathBuf);

/// Removes the ones left behind when sunberry was stopped in the middle of naming something. `older`
/// than it can take: another sunberry may be using the rest
pub fn sweep(dir: &std::path::Path, older: Duration) {
    let ours = |name: &str| name.strip_prefix("sunberry-").and_then(|n| n.strip_suffix(".luau")).is_some_and(|id| id.len() == 16 && id.bytes().all(|b| b.is_ascii_hexdigit()));
    for file in std::fs::read_dir(dir).into_iter().flatten().flatten().filter(|f| f.file_name().to_str().is_some_and(ours)) {
        if file.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|e| e >= older)) {
            let _ = std::fs::remove_file(file.path());
        }
    }
}
pub const LEFT_BEHIND: Duration = Duration::from_secs(2 * TIMEOUT.as_secs());

impl TempFile {
    fn new(text: &str) -> Result<TempFile, Error> {
        sweep(&std::env::temp_dir(), LEFT_BEHIND);
        let mut id = [0; 8];
        getrandom::fill(&mut id).map_err(|e| Error::other(e.to_string()))?;
        let path = std::env::temp_dir().join(format!("sunberry-{:016x}.luau", u64::from_le_bytes(id)));
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(&path)?;
        let made = TempFile(path);
        std::io::Write::write_all(&mut file, text.as_bytes())?;
        Ok(made)
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::{Duration, placeholder, sweep};

    #[test]
    fn only_removes_its_own() {
        let dir = std::env::temp_dir().join(format!("sunberry-sweep-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let names = ["sunberry-0123456789abcdef.luau", "sunberry-notes.luau", "sunberry-0123456789abcdeg.luau", "other-0123456789abcdef.luau"];
        names.iter().for_each(|n| std::fs::write(dir.join(n), "x").unwrap());
        sweep(&dir, Duration::from_secs(600));
        assert!(names.iter().all(|n| dir.join(n).exists()));
        sweep(&dir, Duration::ZERO);
        assert_eq!(names.map(|n| dir.join(n).exists()), [false, true, true, true]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn placeholders() {
        assert!(["v1", "p20"].into_iter().all(placeholder));
        assert!(!["v", "p", "v1x", "value", "p_1", "x1", "", "V1"].into_iter().any(placeholder));
    }
}
