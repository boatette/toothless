use std::process::ExitCode;

use anyhow::{Result, bail};
use toothless::{app, config::Config, dragon, ipc};

const USAGE: &str = "\
toothless              live on the desktop
toothless list         every dragon there is
toothless msg <...>    talk to the one that's running, `toothless msg` for how";

fn main() -> ExitCode {
    env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or(concat!(env!("CARGO_PKG_NAME"), "=info")),
    )
    .init();

    match run() {
        Ok(()) => ExitCode::SUCCESS,
        // said plainly: a mistyped command is no occasion for a backtrace
        Err(err) => {
            eprintln!("toothless: {err:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => app::run(Config::load()?),
        Some("list") => {
            for dragon in dragon::all()? {
                println!("{:<10} {}", dragon.name(), dragon.about());
            }
            Ok(())
        }
        Some("msg") if args.len() == 1 => {
            println!("{}", ipc::USAGE);
            Ok(())
        }
        Some("msg") => ipc::send(&args[1..]),
        Some("-h" | "--help") => {
            println!("{USAGE}");
            Ok(())
        }
        Some("-V" | "--version") => {
            println!("toothless {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some(other) => bail!("unknown argument `{other}`\n\n{USAGE}"),
    }
}
