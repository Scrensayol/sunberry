use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, Serialize, Deserialize)]
pub enum Core {
    /// the original decompiler, from shiny and medal
    Old,
    /// the rewrite (default): refuses what it can't do exactly instead of guessing, and then
    /// falls back to the old core's output, marked as such
    Next,
}

mod accounts;
pub use accounts::{default_dir, invite, list, remove, reset, set_master, setup};
mod ai;
mod dashboard;
mod decompile;
mod front;
mod game;
pub use game::{changes, find, game};
mod games;
mod machine;
pub use decompile::*;
mod options;
mod picture;
mod rename;
pub use rename::Renamer;
mod sealed;
pub use sealed::new_key;
mod serve;
mod session;
pub use serve::*;
mod worker;
pub use worker::{STACK, Workers, work};

/// Text without line breaks, control characters, and the invisible ones that make a name look like
/// another (Unicode's Cc and Cf)
pub fn visible(text: &str) -> impl Iterator<Item = char> + '_ {
    text.chars().filter(|&c| {
        !c.is_control()
            && !matches!(c,
                '\u{ad}' | '\u{600}'..='\u{605}' | '\u{61c}' | '\u{6dd}' | '\u{70f}' | '\u{890}' | '\u{891}' | '\u{8e2}' | '\u{180e}'
                | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}'
                | '\u{110bd}' | '\u{110cd}' | '\u{13430}'..='\u{1343f}' | '\u{1bca0}'..='\u{1bca3}' | '\u{1d173}'..='\u{1d17a}'
                | '\u{e0000}'..='\u{e007f}')
    })
}

#[cfg(test)]
#[test]
fn names_show_what_they_are() {
    let shown = |text| visible(text).collect::<String>();
    assert_eq!(shown("Ad\u{200b}min\u{202e}aul.\n\u{feff}x\u{e0041}"), "Adminaul.x");
    assert_eq!(shown("Bảng điểm 日本 العربية ☀ {1}"), "Bảng điểm 日本 العربية ☀ {1}");
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Decompile a single bytecode file, either raw or base64 encoded
    Decompile {
        /// The path to the bytecode
        #[arg(short, long)]
        input: PathBuf,

        /// The path to output the bytecode
        #[arg(short, long)]
        output: PathBuf,

        /// If the supplied bytecode is Luau, what encode key to use (shuffles instructions)
        #[arg(short, long, default_value_t = default_encode_key())]
        encode_key: u8,

        /// Indicate the bytecode is Lua 5.1, assumes Luau by default
        #[arg(short, long, default_value_t = false)]
        lua51: bool,

        /// The name of the script, used to name the table a module returns. Defaults to
        /// the input file's name
        #[arg(short, long)]
        name: Option<String>,

        /// Which decompiler core to use for Luau
        #[arg(long, value_enum, default_value_t = Core::Next)]
        core: Core,

        /// With the new core: when it refuses a script, print why and exit with status 3
        /// instead of falling back to the old core's output (what test suites like Rosetta
        /// want: a refusal isn't a wrong decompile)
        #[arg(long, default_value_t = false)]
        strict: bool,

        /// How to write the source, a JSON file (the dashboard's Options page can save one)
        #[arg(long, value_name = "FILE")]
        options: Option<PathBuf>,

        #[command(flatten)]
        renamer: Renamer,
    },

    /// Write a whole game as a folder: every script where it sits in the game, set up for VS Code
    /// (with the Luau Language Server extension) to follow each `require`. Save the game with
    /// scripts/dump.luau first
    Game {
        /// The .sbgame file
        input: PathBuf,

        /// The folder to make
        #[arg(short, long)]
        output: PathBuf,

        #[command(flatten)]
        how: How,
    },

    /// Show what an update of a game changed: scripts, functions and remotes
    Changes {
        /// The game before, a .sbgame file
        old: PathBuf,

        /// The game after
        new: PathBuf,

        /// Also write the changed lines to a file, as a diff
        #[arg(short, long)]
        output: Option<PathBuf>,

        #[command(flatten)]
        how: How,
    },

    /// Look for something in a whole game: who fires a remote, who loads a module, who calls its
    /// functions, and each line that says a word
    Find {
        /// The .sbgame file
        input: PathBuf,

        /// A name, the end of a path (Remotes/Buy), a module's function (Shop.Buy), or any text
        what: String,

        #[command(flatten)]
        how: How,
    },

    /// Disassemble Luau bytecode (raw or base64) with the new core's reader
    Disasm {
        #[arg(short, long)]
        input: PathBuf,

        #[arg(short, long, default_value_t = default_encode_key())]
        encode_key: u8,
    },

    /// Start a simple web server to handle decompiling.
    Serve {
        /// The port the web server should listen on
        #[arg(short, long, default_value_t = 3000)]
        port: u16,

        /// Whether to allow decompiling Luau bytecode
        #[arg(short, long, default_value_t = true)]
        luau: bool,

        /// Whether to allow decompiling Lua 5.1 bytecode
        #[arg(long, default_value_t = false)]
        lua51: bool,

        /// Which decompiler core to use for Luau when a request doesn't say (`?core=`)
        #[arg(long, value_enum, default_value_t = Core::Next)]
        core: Core,

        /// Only answer requests encrypted with the key in this file (make one with `sunberry key`,
        /// see scripts/client.luau for the other side)
        #[arg(long, value_name = "FILE")]
        key_file: Option<PathBuf>,

        /// Also serve a web page at /dashboard that shows what's been decompiled. The first time,
        /// this asks how people should sign in and makes the master account or key. Only people
        /// with an account or a key can use the server then
        #[arg(long, default_value_t = false, conflicts_with = "key_file")]
        dashboard: bool,

        /// The folder with the dashboard's accounts and history [default: sunberry in your data folder]
        #[arg(long, value_name = "DIR", requires = "dashboard")]
        data: Option<PathBuf>,

        /// The server is reached through a Cloudflare Tunnel that runs on this machine: go by who
        /// Cloudflare says a visitor is, and limit how much each of them can ask for
        #[arg(long, default_value_t = false, requires = "dashboard")]
        cloudflare: bool,

        /// Ask people who come through the tunnel for a Cloudflare Turnstile captcha when they sign
        /// in. The file has its site key on the first line and its secret key on the second
        #[arg(long, value_name = "FILE", requires = "cloudflare")]
        captcha: Option<PathBuf>,

        /// Only use the --rename model when someone asks for it: with the button on a script's page,
        /// or `?rename=true`. And only for scripts up to this many lines, since bigger ones can take
        /// it minutes
        #[arg(long, value_name = "LINES", requires = "rename", num_args = 0..=1, default_missing_value = "1000")]
        rename_when_asked: Option<usize>,

        /// Give up on a script that takes longer than this
        #[arg(long, value_name = "SECONDS", default_value_t = 60, value_parser = clap::value_parser!(u64).range(1..=86400))]
        longest: u64,

        /// Give up on a script that needs more memory than this, in MB (only on Linux) [default: a
        /// quarter of what the computer has, at least 512 and at most 4096]
        #[arg(long, value_name = "MB", value_parser = clap::value_parser!(u64).range(64..=1048576))]
        most_memory: Option<u64>,

        /// Decompile in the server itself instead of processes of their own, without those two
        /// limits. A bad script can take the server down then
        #[arg(long, default_value_t = false, conflicts_with_all = ["longest", "most_memory"])]
        in_process: bool,

        #[command(flatten)]
        renamer: Renamer,
    },

    /// Set up the dashboard without starting it, for a server that runs in the background
    Setup {
        /// The folder for its accounts and history [default: sunberry in your data folder]
        #[arg(long, value_name = "DIR")]
        data: Option<PathBuf>,
    },

    /// Who can use the dashboard. Works while the server runs
    Users {
        /// The folder with its accounts [default: sunberry in your data folder]
        #[arg(long, value_name = "DIR", global = true)]
        data: Option<PathBuf>,

        #[command(subcommand)]
        what: Users,
    },

    /// What the server decompiles with
    #[command(hide = true)]
    Worker,

    /// Make a key for `serve --key-file`
    Key {
        /// Where to write it, a file only you can read. Prints it when left out
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
}

/// How to decompile the scripts of a game
#[derive(Debug, clap::Args)]
pub struct How {
    /// What encode key the game's bytecode uses (shuffles instructions)
    #[arg(short, long, default_value_t = default_encode_key())]
    pub encode_key: u8,

    /// How to write the source, a JSON file (the dashboard's Options page can save one)
    #[arg(long, value_name = "FILE")]
    pub options: Option<PathBuf>,
}

#[derive(Debug, Subcommand)]
pub enum Users {
    /// Everyone with an account, and activation keys nobody used yet
    List,
    /// Let someone in: makes an activation key to sign up with or, when people sign in with keys,
    /// their key
    Invite {
        /// Who it's for
        #[arg(default_value = "")]
        name: String,
        /// Let them in as another master, who sees everything and can let people in too
        #[arg(long)]
        master: bool,
    },
    /// Make someone a master, who sees everything and can let people in
    Promote { name: String },
    /// Make a master a normal user again
    Demote { name: String },
    /// Remove someone and all their keys
    Remove { name: String },
    /// Give someone a new password or, when people sign in with keys, a new key. Works for
    /// masters too
    Reset { name: String },
}

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_options_dont_clash() {
        <Cli as clap::CommandFactory>::command().debug_assert();
    }
}
