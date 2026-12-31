// Games on the server's disk, when a master wants them there: one file for each, only for the
// server's own user to read. What a game is about comes first, so a start doesn't have to unpack
// them all, and then every script's source and the game itself, squeezed.

use std::{
    io::{Error, Read, Write},
    path::{Path, PathBuf},
};

use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Job, Outcome, accounts::open_private};
use crate::game::{self, Game, Script};

const MAGIC: &[u8] = b"SBKEPT1\n";
const MOST_HEAD: usize = 64 << 20;

/// What there is to know about a game without unpacking it
#[derive(Clone, Serialize, Deserialize)]
pub struct Head {
    pub id: u64,
    pub account: String,
    pub added: u64,
    pub place: u64,
    pub version: u64,
    pub time: u64,
    pub about: Value,
}

#[derive(Serialize, Deserialize)]
struct Whole {
    head: Head,
    job: Job,
    // of each script's source, and how it went
    texts: Vec<(usize, Outcome)>,
    game: usize,
}

pub struct Saved {
    pub head: Head,
    pub bytes: u64,
    path: PathBuf,
}

fn broken() -> Error {
    Error::other("its file is damaged")
}

impl Saved {
    /// Writes a game next to the others, under a name `keep` changes to its own
    pub fn write(folder: &Path, head: Head, job: &Job, game: &Game, scripts: &[Script]) -> Result<Saved, Error> {
        let path = folder.join(format!("{}.new", head.id));
        let saved = Saved { bytes: 0, path, head };
        let done = saved.fill(job, game, scripts);
        // (or a full disk stays full)
        done.inspect_err(|_| saved.remove()).map(|bytes| Saved { bytes, ..saved })
    }

    fn fill(&self, job: &Job, game: &Game, scripts: &[Script]) -> Result<u64, Error> {
        let data = game.data();
        let whole = Whole { head: self.head.clone(), job: job.clone(), texts: scripts.iter().map(|s| (s.text.len(), s.outcome)).collect(), game: data.len() };
        let about = serde_json::to_vec(&whole)?;
        let mut file = open_private(&self.path)?;
        file.write_all(MAGIC)?;
        file.write_all(&(about.len() as u32).to_le_bytes())?;
        file.write_all(&about)?;
        let mut out = GzEncoder::new(std::io::BufWriter::new(file), Compression::new(4));
        for s in scripts {
            out.write_all(s.text.as_bytes())?;
        }
        out.write_all(&data)?;
        let file = out.finish()?.into_inner().map_err(|e| e.into_error())?;
        file.sync_all()?;
        Ok(file.metadata()?.len())
    }

    pub fn keep(&mut self) -> Result<(), Error> {
        let path = self.path.with_extension("game");
        std::fs::rename(&self.path, &path)?;
        self.path = path;
        Ok(())
    }

    pub fn remove(&self) {
        if let Err(e) = std::fs::remove_file(&self.path)
            && e.kind() != std::io::ErrorKind::NotFound
        {
            tracing::warn!("{} can't be removed: {e}", self.path.display());
        }
    }

    pub fn path(&self) -> PathBuf {
        self.path.clone()
    }

    fn head(path: &Path) -> Result<(Whole, std::io::BufReader<std::fs::File>), Error> {
        let mut file = std::io::BufReader::new(std::fs::File::open(path)?);
        let mut start = [0; 12];
        file.read_exact(&mut start)?;
        let size = u32::from_le_bytes(start[8..].try_into().unwrap()) as usize;
        if !start.starts_with(MAGIC) || size > MOST_HEAD {
            return Err(broken());
        }
        let mut about = vec![0; size];
        file.read_exact(&mut about)?;
        Ok((serde_json::from_slice(&about).map_err(|_| broken())?, file))
    }

    /// The game again, with every script's source as it was
    pub fn read(path: &Path) -> Result<(Head, Job, Game, Vec<Script>), Error> {
        let (Whole { head, job, texts, game }, file) = Self::head(path)?;
        let size = texts.iter().map(|t| t.0).chain([game]).try_fold(0usize, usize::checked_add).filter(|&s| s < 1 << 30).ok_or_else(broken)?;
        let mut data = Vec::with_capacity(size);
        GzDecoder::new(file).take(size as u64 + 1).read_to_end(&mut data)?;
        if data.len() != size {
            return Err(broken());
        }
        let read = Game::read(&data[size - game..])?;
        if read.codes.len() != texts.len() {
            return Err(broken());
        }
        let ends = texts.iter().scan(0, |at, t| { *at += t.0; Some(*at) }).collect::<Vec<_>>();
        let pieces = texts.iter().zip(&ends).map(|(t, &end)| std::str::from_utf8(&data[end - t.0..end]).map_err(|_| broken())).collect::<Result<Vec<_>, _>>()?;
        let scripts = game::each(texts.len(), |i| Script::new(pieces[i].to_string(), texts[i].1));
        Ok((head, job, read, scripts))
    }

    /// What's in the folder from before, the oldest first
    pub fn all(folder: &Path) -> Vec<Saved> {
        let mut all = Vec::new();
        for path in std::fs::read_dir(folder).into_iter().flatten().flatten().map(|f| f.path()) {
            match path.extension().and_then(|e| e.to_str()) {
                Some("game") => match Self::head(&path).and_then(|(whole, _)| Ok((whole.head, std::fs::metadata(&path)?.len()))) {
                    Ok((head, bytes)) => all.push(Saved { head, bytes, path }),
                    Err(e) => tracing::warn!("{} can't be read: {e}", path.display()),
                },
                // (the server stopped halfway)
                Some("new") => drop(std::fs::remove_file(path)),
                _ => {}
            }
        }
        all.sort_by_key(|s| (s.head.added, s.head.id));
        all
    }
}
