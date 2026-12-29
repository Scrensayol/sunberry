// The server decompiles in processes of their own, which stay around for the next script. A script
// made to break a decompiler takes down one of those and not the server: it's stopped when it takes
// too long or too much memory, and whoever sent the script is told so.
//
// Both sides are this program. To a worker: how long the job is, the job as JSON, the bytecode. Back
// from it: what kind of answer, how it went, how long the text is, the text.

use std::{
    io::{BufReader, BufWriter, Error, Read, Write},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    sync::{Arc, Condvar, Mutex, MutexGuard, mpsc},
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};

use super::{Outcome, decompile::{Job, run}, machine};

const LOOK: Duration = Duration::from_millis(50);
/// Every level of nesting takes some stack in every pass over the tree. Only what's used is real
pub const STACK: usize = 256 << 20;
/// A worker that grew bigger than this isn't kept: allocators hold on to what they had
const KEPT: u64 = 64 << 20;
/// One that's bigger than this is stopped when the whole computer runs out
const BIG: u64 = 256 << 20;
/// After this long, a script lets quicker ones go first
const SLOW: Duration = Duration::from_secs(3);
const IDLE: Duration = Duration::from_secs(30);

#[derive(Serialize, Deserialize)]
struct Head {
    job: Job,
    size: usize,
}

// kinds of answers
const REFUSED: u8 = 0; // the new core refused it, why, and the old one is having a go
const DONE: u8 = 1;

const OUTCOMES: [Outcome; 3] = [Outcome::Exact, Outcome::Old, Outcome::Refused];

// ---- the worker ----

fn read_block(from: &mut impl Read, most: usize) -> Result<Vec<u8>, Error> {
    let mut size = [0; 8];
    from.read_exact(&mut size)?;
    let size = usize::try_from(u64::from_le_bytes(size)).ok().filter(|&s| s <= most).ok_or_else(|| Error::other("that's too long"))?;
    let mut block = vec![0; size];
    from.read_exact(&mut block)?;
    Ok(block)
}

fn write_block(to: &mut impl Write, block: &[u8]) -> Result<(), Error> {
    to.write_all(&(block.len() as u64).to_le_bytes())?;
    to.write_all(block)
}

fn answer(kind: u8, outcome: Outcome, text: &str) {
    let mut out = std::io::stdout().lock();
    let outcome = OUTCOMES.iter().position(|o| *o == outcome).unwrap_or(2) as u8;
    let sent = out.write_all(&[kind, outcome]).and_then(|()| write_block(&mut out, text.as_bytes())).and_then(|()| out.flush());
    if sent.is_err() {
        std::process::exit(0);
    }
}

pub fn work() -> Result<(), Error> {
    // when memory runs out, the system stops this one first
    #[cfg(target_os = "linux")]
    let _ = std::fs::write("/proc/self/oom_score_adj", "1000");
    let (send, jobs) = mpsc::channel::<(Job, Vec<u8>)>();
    std::thread::Builder::new().stack_size(STACK).spawn(move || {
        for (job, bytecode) in jobs {
            let mut refused = |why: &str| answer(REFUSED, Outcome::Refused, why);
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(&bytecode, &job, &mut refused))) {
                Ok((text, outcome)) => answer(DONE, outcome, &text),
                Err(_) => answer(DONE, Outcome::Refused, "-- sunberry: this script broke the decompiler\n"),
            }
        }
    })?;
    // (it keeps reading while a script runs, to end with the server whatever that's doing)
    let mut from = std::io::stdin().lock();
    while let Ok(head) = read_block(&mut from, usize::MAX) {
        let Head { job, size } = serde_json::from_slice(&head)?;
        let mut bytecode = vec![0; size];
        if from.read_exact(&mut bytecode).is_err() || send.send((job, bytecode)).is_err() {
            break;
        }
    }
    std::process::exit(0)
}

// ---- the server's side ----

struct Worker {
    child: Arc<Mutex<Child>>,
    pid: u32,
    to: BufWriter<ChildStdin>,
    from: BufReader<ChildStdout>,
    since: Instant,
}

impl Worker {
    fn start() -> Result<Worker, Error> {
        // (on Linux also after the file was replaced by a newer one)
        let program = if cfg!(target_os = "linux") { "/proc/self/exe".into() } else { std::env::current_exe()? };
        let mut child = Command::new(program).arg("worker").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
        let (to, from) = (BufWriter::new(child.stdin.take().unwrap()), BufReader::new(child.stdout.take().unwrap()));
        Ok(Worker { pid: child.id(), child: Arc::new(Mutex::new(child)), to, from, since: Instant::now() })
    }

    fn alive(&self) -> bool {
        matches!(lock(&self.child).try_wait(), Ok(None))
    }

    fn give(&mut self, bytecode: &[u8], job: &Job) -> Result<(), Error> {
        let head = Head { job: job.clone(), size: bytecode.len() };
        write_block(&mut self.to, &serde_json::to_vec(&head)?)?;
        self.to.write_all(bytecode)?;
        self.to.flush()
    }

    fn take(&mut self) -> Result<(u8, Outcome, String), Error> {
        let mut kind = [0; 2];
        self.from.read_exact(&mut kind)?;
        let text = String::from_utf8(read_block(&mut self.from, usize::MAX)?).map_err(Error::other)?;
        Ok((kind[0], OUTCOMES.get(kind[1] as usize).copied().unwrap_or(Outcome::Refused), text))
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let mut child = lock(&self.child);
        let _ = child.kill();
        let _ = child.wait();
    }
}

fn lock<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(|e| e.into_inner())
}

// (there's no way back up from this, so it isn't used for another script)
#[cfg(target_os = "linux")]
fn slow_down(process: u32) {
    let threads = std::fs::read_dir(format!("/proc/{process}/task")).into_iter().flatten().flatten();
    for thread in threads.filter_map(|t| t.file_name().to_str()?.parse::<u32>().ok()) {
        // SAFETY: takes three numbers, and fails when there's no such thread
        unsafe { libc::setpriority(libc::PRIO_PROCESS, thread, 10) };
    }
}

#[cfg(not(target_os = "linux"))]
fn slow_down(_: u32) {}

struct Watched {
    child: Arc<Mutex<Child>>,
    pid: u32,
    since: Instant,
    slow: bool,
    stopped: Option<&'static str>,
}

#[derive(Default)]
struct State {
    idle: Vec<Worker>,
    running: Vec<Watched>,
    // whose they are, the ones that are starting too
    busy: Vec<String>,
}

struct Inner {
    state: Mutex<State>,
    changed: Condvar,
    // how many at a time, and how much memory each can take
    most: usize,
    memory: Option<u64>,
    longest: Duration,
}

/// None when it all happens in the server itself
pub struct Workers(Option<Arc<Inner>>);

impl Workers {
    /// `memory`: in MB, a quarter of what there is when left out
    pub fn new(longest: Duration, memory: Option<u64>) -> Result<Workers, Error> {
        let most = std::thread::available_parallelism().map_or(4, |n| n.get()).max(4);
        // (a script of 10 MB takes about 1 GB)
        let memory = memory.map(|mb| mb << 20).or_else(|| machine::memory().map(|(_, all)| (all / 4).clamp(512 << 20, 4 << 30)));
        let inner = Arc::new(Inner { state: Mutex::default(), changed: Condvar::new(), most, memory, longest });
        let watching = inner.clone();
        std::thread::spawn(move || watching.watch());
        let workers = Workers(Some(inner));
        let (text, outcome) = workers.run(super::dashboard::SAMPLE, &Job::sample(), "");
        if outcome != Outcome::Exact {
            let why = text.lines().next().unwrap_or_default().trim_start_matches("-- sunberry: ");
            return Err(Error::other(format!("the processes scripts are decompiled in don't work here: {why}. (--in-process does it without them, but then a bad script can take the server down)")));
        }
        Ok(workers)
    }

    pub fn none() -> Workers {
        Workers(None)
    }

    /// `who`: whose script it is, so nobody gets every worker
    pub fn run(&self, bytecode: &[u8], job: &Job, who: &str) -> (String, Outcome) {
        match &self.0 {
            Some(inner) => inner.run(bytecode, job, who),
            None => run(bytecode, job, &mut |_| ()),
        }
    }

    /// What they all have in memory, in bytes
    pub fn memory(&self) -> u64 {
        let Some(inner) = &self.0 else { return 0 };
        let state = lock(&inner.state);
        let pids = state.idle.iter().map(|w| w.pid).chain(state.running.iter().map(|w| w.pid));
        pids.filter_map(machine::memory_of).sum()
    }
}

impl Inner {
    fn run(&self, bytecode: &[u8], job: &Job, who: &str) -> (String, Outcome) {
        let kept = {
            let mut state = lock(&self.state);
            // (one place is always left for someone else)
            while state.busy.len() >= self.most || !who.is_empty() && state.busy.iter().filter(|b| *b == who).count() + 1 >= self.most {
                state = self.changed.wait(state).unwrap_or_else(|e| e.into_inner());
            }
            state.busy.push(who.into());
            state.idle.pop()
        };
        let done = self.run_in(kept.filter(Worker::alive), bytecode, job);
        {
            let mut state = lock(&self.state);
            if let Some(at) = state.busy.iter().position(|b| b == who) {
                state.busy.swap_remove(at);
            }
        }
        self.changed.notify_all();
        done
    }

    fn run_in(&self, kept: Option<Worker>, bytecode: &[u8], job: &Job) -> (String, Outcome) {
        let refused = |why: String| (format!("-- sunberry: {why}\n"), Outcome::Refused);
        let mut worker = match kept.map_or_else(Worker::start, Ok) {
            Ok(worker) => worker,
            Err(e) => return refused(format!("the decompiler couldn't be started ({e})")),
        };
        lock(&self.state).running.push(Watched { child: worker.child.clone(), pid: worker.pid, since: Instant::now(), slow: false, stopped: None });
        self.changed.notify_all();
        let mut why = None;
        let done = worker.give(bytecode, job).and_then(|()| {
            loop {
                match worker.take()? {
                    (REFUSED, _, text) => why = Some(text),
                    (_, outcome, text) => return Ok((text, outcome)),
                }
            }
        });
        let (stopped, slow) = {
            let mut state = lock(&self.state);
            let at = state.running.iter().position(|w| w.pid == worker.pid);
            at.map(|at| state.running.swap_remove(at)).map_or((None, false), |w| (w.stopped, w.slow))
        };
        match done {
            Ok(done) => {
                if stopped.is_none() && !slow && machine::memory_of(worker.pid).is_none_or(|m| m < KEPT) {
                    worker.since = Instant::now();
                    lock(&self.state).idle.push(worker);
                }
                done
            }
            Err(_) => {
                let stopped = stopped.unwrap_or("broke the decompiler");
                tracing::warn!("a script of {} bytes {stopped}", bytecode.len());
                match why {
                    Some(why) => refused(format!("the new core refused this script ({why}), and with the old one it {stopped}")),
                    None => refused(format!("this script {stopped}")),
                }
            }
        }
    }

    // stops what takes too much, and lets go of workers nobody needs
    fn watch(&self) {
        let mut state = lock(&self.state);
        loop {
            let low = !state.running.is_empty() && machine::memory().is_some_and(|(used, all)| all - used < all / 20);
            for w in state.running.iter_mut().filter(|w| w.stopped.is_none()) {
                let memory = machine::memory_of(w.pid).unwrap_or(0);
                let took = w.since.elapsed();
                if took > SLOW && !w.slow {
                    w.slow = true;
                    slow_down(w.pid);
                }
                w.stopped = if took > self.longest {
                    Some("took too long")
                } else if self.memory.is_some_and(|most| memory > most) || low && memory > BIG {
                    Some("needed too much memory")
                } else {
                    continue;
                };
                let _ = lock(&w.child).kill();
            }
            // (one stays, for the next script)
            let spare = state.idle.len().saturating_sub(1);
            let old = state.idle.iter().take(spare).take_while(|w| w.since.elapsed() > IDLE).count();
            let gone = state.idle.drain(..old).collect::<Vec<_>>();
            let wait = if state.running.is_empty() { if state.idle.len() > 1 { IDLE } else { Duration::from_secs(3600) } } else { LOOK };
            if !gone.is_empty() {
                drop(state);
                drop(gone);
                state = lock(&self.state);
            }
            state = self.changed.wait_timeout(state, wait).unwrap_or_else(|e| e.into_inner()).0;
            // (a script that's done before the first look costs no look)
            if !state.running.is_empty() {
                drop(state);
                std::thread::sleep(LOOK);
                state = lock(&self.state);
            }
        }
    }
}
