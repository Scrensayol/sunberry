// The server as it's run: what a script can do to it, and what happens to the next one.

use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    process::{Child, Command, Stdio},
};

struct Server(Child, u16);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Server {
    fn start(more: &[&str]) -> Server {
        // (0 is whatever is free, and the log says what that was)
        let mut child = Command::new(env!("CARGO_BIN_EXE_sunberry")).args(["serve", "--port", "0"]).args(more).stdout(Stdio::piped()).spawn().unwrap();
        let mut log = BufReader::new(child.stdout.take().unwrap()).lines().map(Result::unwrap);
        let line = log.find(|l| l.contains("Listening on")).unwrap();
        let port = line.split("0.0.0.0:").nth(1).unwrap().chars().take_while(char::is_ascii_digit).collect::<String>().parse().unwrap();
        std::thread::spawn(move || log.for_each(drop));
        Server(child, port)
    }

    fn decompile(&self, bytecode: &[u8]) -> String {
        let mut to = TcpStream::connect(("127.0.0.1", self.1)).unwrap();
        write!(to, "POST /api/decompile?encode_key=1 HTTP/1.1\r\nHost: x\r\nConnection: close\r\nContent-Length: {}\r\n\r\n", bytecode.len()).unwrap();
        to.write_all(bytecode).unwrap();
        let mut answer = String::new();
        to.read_to_string(&mut answer).unwrap();
        assert!(answer.starts_with("HTTP/1.1 200") && answer.contains("cache-control: no-store"), "{answer}");
        answer.split_once("\r\n\r\n").unwrap().1.to_string()
    }

    #[cfg(target_os = "linux")]
    fn helpers(&self) -> Vec<i32> {
        let all = std::fs::read_dir("/proc").unwrap().flatten().filter_map(|p| p.file_name().to_str()?.parse::<i32>().ok());
        let parent = |pid: i32| std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?.rsplit_once(')')?.1.split_whitespace().nth(1)?.parse::<u32>().ok();
        all.filter(|&pid| parent(pid) == Some(self.0.id())).collect()
    }
}

const SMALL: &[u8] = include_bytes!("../src/dashboard/sample.luauc");
// 700 loops inside each other
const NESTED: &[u8] = include_bytes!("nested.luauc");

#[test]
fn deep_nesting() {
    let server = Server::start(&[]);
    assert_eq!(server.decompile(NESTED).matches("while ").count(), 700);
    assert!(server.decompile(SMALL).contains("function"));
}

// (what runs out is killed from outside here: a script that needs a minute or a gigabyte is no test)
#[cfg(target_os = "linux")]
#[test]
fn a_helper_that_dies() {
    let server = Server::start(&[]);
    let good = server.decompile(SMALL);
    for _ in 0..2 {
        let helpers = server.helpers();
        assert_eq!(helpers.len(), 1);
        assert!(Command::new("kill").args(["-9", &helpers[0].to_string()]).status().unwrap().success());
        std::thread::sleep(std::time::Duration::from_millis(100));
        assert_eq!(server.decompile(SMALL), good);
    }
}

#[test]
fn text_from_the_bytecode_stays_a_comment() {
    // (version 0 is a compile error, with its text)
    let answer = Server::start(&[]).decompile(b"\0:1: oh\nprint('no')");
    assert!(answer.starts_with("-- sunberry: ") && answer.trim_end().lines().count() == 1, "{answer}");
}

// (someone who hangs up still has it decompiled, and counted)
#[test]
fn hanging_up() {
    let server = Server::start(&[]);
    for _ in 0..20 {
        let mut to = TcpStream::connect(("127.0.0.1", server.1)).unwrap();
        write!(to, "POST /api/decompile?encode_key=1 HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n", NESTED.len()).unwrap();
        to.write_all(NESTED).unwrap();
    }
    assert!(server.decompile(SMALL).contains("function"));
}

// (it would be back to one bad script taking the server down, without anyone knowing)
#[cfg(target_os = "linux")]
#[test]
fn no_helpers_no_server() {
    let run = |more: &str| {
        let script = format!("ulimit -v 200000; exec timeout 3 '{}' serve --port 0 {more}", env!("CARGO_BIN_EXE_sunberry"));
        Command::new("bash").args(["-c", &script]).env("TOKIO_WORKER_THREADS", "1").output().unwrap()
    };
    let refused = run("");
    assert!(!refused.status.success() && String::from_utf8_lossy(&refused.stderr).contains("--in-process"), "{refused:?}");
    assert!(String::from_utf8_lossy(&run("--in-process").stdout).contains("Listening on"));
}
