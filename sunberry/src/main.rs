use clap::Parser;

use crate::commands::{Cli, Options, Users, decompile, serve};

mod commands;
mod game;

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("sunberry: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), std::io::Error> {
    // Run the requested command
    let cli = Cli::parse();
    // deeply nested code takes a deep stack, also on the threads that share the work
    if matches!(cli.command, commands::Commands::Decompile { .. } | commands::Commands::Worker) {
        // SAFETY: there are no other threads yet
        unsafe { std::env::set_var("RUST_MIN_STACK", commands::STACK.to_string()) };
    }
    match cli.command {
        commands::Commands::Decompile {
            input,
            output,
            encode_key,
            lua51,
            name,
            core,
            strict,
            options,
            renamer,
        } => {
            let work = move || decompile(&input, &output, encode_key, lua51, name, core, strict, options.as_deref(), &renamer);
            match std::thread::Builder::new().name("main".into()).stack_size(commands::STACK).spawn(work)?.join() {
                Ok(done) => done?,
                // (it said why already)
                Err(_) => std::process::exit(101),
            }
        }
        commands::Commands::Worker => commands::work()?,
        commands::Commands::Setup { data } => commands::setup(&data.unwrap_or_else(commands::default_dir))?,
        commands::Commands::Users { data, what } => {
            let dir = data.unwrap_or_else(commands::default_dir);
            match what {
                Users::List => commands::list(&dir)?,
                Users::Invite { name, master } => commands::invite(&dir, &name, master)?,
                Users::Promote { name } => commands::set_master(&dir, &name, true)?,
                Users::Demote { name } => commands::set_master(&dir, &name, false)?,
                Users::Remove { name } => commands::remove(&dir, &name)?,
                Users::Reset { name } => commands::reset(&dir, &name)?,
            }
        }
        commands::Commands::Key { output } => commands::new_key(output.as_deref())?,
        commands::Commands::Game { input, output, how } => commands::game(&input, &output, how.encode_key, how.options.as_deref())?,
        commands::Commands::Changes { old, new, output, how } => commands::changes(&old, &new, output.as_deref(), how.encode_key, how.options.as_deref())?,
        commands::Commands::Find { input, what, how } => commands::find(&input, &what, how.encode_key, how.options.as_deref())?,
        commands::Commands::Disasm { input, encode_key } => commands::disasm(&input, encode_key)?,
        // only the server needs the async runtime and the logger: starting them for a
        // one-shot decompile costs more CPU than the decompile itself on a small script
        commands::Commands::Serve { port, luau, lua51, core, key_file, dashboard, data, cloudflare, captcha, rename_when_asked, longest, most_memory, in_process, renamer } => {
            let subscriber = tracing_subscriber::fmt()
                .compact()
                .with_file(true)
                .with_line_number(true)
                .with_thread_ids(true)
                .with_target(false)
                .finish();
            tracing::subscriber::set_global_default(subscriber)
                .expect("failed to set global tracing subscriber");
            tokio::runtime::Runtime::new()?.block_on(serve(Options { port, luau, lua51, core, key_file, dashboard, data, cloudflare, captcha, rename_when_asked, longest, most_memory, in_process, renamer }))?
        }
    }

    // Done
    Ok(())
}
