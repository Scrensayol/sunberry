// How the computer the server runs on is doing: what the server page and the standby screen show.
// Read from /proc and /sys, so other systems than Linux only get what they have: nothing yet.

use std::{
    collections::VecDeque,
    fs::read_to_string,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};

use serde::Serialize;
use serde_json::{Value, json};

use super::sealed::now;

/// Seconds between two readings, and how many are remembered: half an hour
const EVERY: u64 = 5;
const KEPT: usize = 360;

#[derive(Clone, Copy, Default, Debug, PartialEq, Serialize)]
struct Reading {
    time: u64,
    /// of all cores together, 0 to 100
    cpu: Option<f32>,
    /// bytes in use
    memory: Option<u64>,
    /// degrees Celsius
    heat: Option<f32>,
}

pub struct Machine {
    readings: Mutex<VecDeque<Reading>>,
    // where its temperature is, if it has one
    sensor: Option<PathBuf>,
}

impl Machine {
    /// Starts reading, for as long as anyone still has this
    pub fn watch() -> Arc<Machine> {
        let machine = Arc::new(Machine { readings: Mutex::default(), sensor: sensor() });
        let watched = Arc::downgrade(&machine);
        let mut before = times();
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(Duration::from_secs(EVERY));
                let Some(machine) = watched.upgrade() else { return };
                let after = times();
                let cpu = before.zip(after).and_then(|(b, a)| busy(b, a));
                before = after;
                machine.add(cpu);
            }
        });
        machine.add(None);
        machine
    }

    fn add(&self, cpu: Option<f32>) {
        let memory = memory().map(|(used, _)| used);
        let heat = self.sensor.as_ref().and_then(|s| read_to_string(s).ok()?.trim().parse::<f32>().ok()).map(|t| t / 1000.0);
        let mut readings = self.readings.lock().unwrap_or_else(|e| e.into_inner());
        readings.push_back(Reading { time: now(), cpu, memory, heat });
        if readings.len() > KEPT {
            readings.pop_front();
        }
    }

    /// The newest reading, and what doesn't change. `workers`: what those have in memory
    pub fn now(&self, workers: u64) -> Value {
        let last = self.readings.lock().unwrap_or_else(|e| e.into_inner()).back().copied().unwrap_or_default();
        json!({
            "cpu": last.cpu, "memory": last.memory, "heat": last.heat,
            "memory_total": memory().map(|m| m.1), "own_memory": memory_of(std::process::id()).map(|m| m + workers),
            "cores": std::thread::available_parallelism().map_or(1, |n| n.get()),
        })
    }

    pub fn readings(&self) -> Value {
        self.readings.lock().unwrap_or_else(|e| e.into_inner()).iter().map(|r| json!([r.time, r.cpu, r.memory, r.heat])).collect()
    }
}

// how long all cores were busy, and how long they were there
fn times() -> Option<(u64, u64)> {
    parse_times(&read_to_string("/proc/stat").ok()?)
}

fn parse_times(stat: &str) -> Option<(u64, u64)> {
    // user nice system idle iowait irq softirq steal (and guests, which are in user already)
    let times = stat.lines().next()?.strip_prefix("cpu ")?.split_whitespace().take(8).map(|n| n.parse().ok()).collect::<Option<Vec<u64>>>()?;
    let all = times.iter().sum::<u64>();
    Some((all - times.get(3)? - times.get(4)?, all))
}

fn busy(before: (u64, u64), after: (u64, u64)) -> Option<f32> {
    // (iowait may go backwards)
    let (busy, all) = (after.0.saturating_sub(before.0), after.1.checked_sub(before.1)?);
    (all > 0).then(|| (busy as f32 / all as f32 * 1000.0).round().min(1000.0) / 10.0)
}

// in use, and all there is
pub fn memory() -> Option<(u64, u64)> {
    parse_memory(&read_to_string("/proc/meminfo").ok()?)
}

fn parse_memory(info: &str) -> Option<(u64, u64)> {
    let of = |name: &str| info.lines().find_map(|l| l.strip_prefix(name))?.trim().strip_suffix(" kB")?.trim().parse::<u64>().ok();
    let all = of("MemTotal:")?;
    Some((all.saturating_sub(of("MemAvailable:")?) * 1024, all * 1024))
}

pub fn memory_of(process: u32) -> Option<u64> {
    let status = read_to_string(format!("/proc/{process}/status")).ok()?;
    Some(status.lines().find_map(|l| l.strip_prefix("VmRSS:"))?.trim().strip_suffix(" kB")?.trim().parse::<u64>().ok()? * 1024)
}

// the processor's, by what boards and laptops call it, the best name first
fn sensor() -> Option<PathBuf> {
    const NAMES: [&str; 6] = ["x86_pkg_temp", "cpu-thermal", "cpu_thermal", "soc_thermal", "TCPU", "acpitz"];
    let zones = std::fs::read_dir("/sys/class/thermal").ok()?.flatten().filter_map(|z| {
        let name = read_to_string(z.path().join("type")).ok()?;
        Some((NAMES.iter().position(|n| *n == name.trim())?, z.path().join("temp")))
    });
    zones.min().map(|z| z.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_linux_says() {
        let (before, after) = ("cpu  100 0 100 700 100 0 0 0 0 0\ncpu0 1 1 1 1\n", "cpu  150 0 150 850 150 0 0 0 9 9\n");
        assert_eq!(busy(parse_times(before).unwrap(), parse_times(after).unwrap()), Some(33.3));
        assert_eq!(busy((5, 9), (5, 9)), None);
        assert!(parse_times("").is_none() && parse_times("cpu  1 2 x").is_none() && parse_times("cpu  1 2 3").is_none());
        assert_eq!(parse_memory("MemTotal:  1000 kB\nMemFree:  1 kB\nMemAvailable:   400 kB\n"), Some((600 << 10, 1000 << 10)));
        assert_eq!(parse_memory("MemTotal:  1000 kB\n"), None);
    }

    #[test]
    fn remembers_half_an_hour() {
        let machine = Machine { readings: Mutex::default(), sensor: None };
        for _ in 0..KEPT + 5 {
            machine.add(Some(1.0));
        }
        assert_eq!(machine.readings().as_array().unwrap().len(), KEPT);
        assert_eq!(machine.now(0)["cpu"], 1.0);
    }
}
