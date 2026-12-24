//! `toothless msg`: one line in, one line back, over a unix socket.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, bail};

use crate::dragon::NAMES;
use crate::pet::Place;

pub const USAGE: &str = "\
toothless msg <command>

  dragon <name|next|prev>   switch dragon
  say <text>                say something in a bubble
  trick                     do a twirl
  feed                      have a snack
  sleep                     go to sleep until woken
  wake                      wake up
  go <left|centre|right>    go to that part of the edge
  status                    how it's doing, as JSON";

/// A client gets this long to say what it wants, since nothing else happens meanwhile.
const PATIENCE: Duration = Duration::from_millis(100);
const LONGEST: u64 = 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Dragon(String),
    Next,
    Previous,
    Say(String),
    Trick,
    Feed,
    Sleep,
    Wake,
    Go(Place),
    Status,
    // easter eggs, so not in `USAGE`
    Moonwalk,
    MeltDown,
}

impl Command {
    pub fn parse(line: &str) -> Result<Self> {
        let line = line.trim();
        let (verb, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        let rest = rest.trim();
        let command = match (verb, rest) {
            ("dragon", "next") => Self::Next,
            ("dragon", "prev") => Self::Previous,
            ("dragon", name) if NAMES.contains(&name) => Self::Dragon(name.to_owned()),
            ("dragon", _) => bail!("dragon takes next, prev or one of: {}", NAMES.join(", ")),
            ("say", "") => bail!("say what?"),
            ("say", text) => Self::Say(text.to_owned()),
            ("go", "left") => Self::Go(Place::Left),
            ("go", "centre" | "center") => Self::Go(Place::Centre),
            ("go", "right") => Self::Go(Place::Right),
            ("go", _) => bail!("go takes left, centre or right"),
            ("trick", "") => Self::Trick,
            ("feed", "") => Self::Feed,
            ("sleep", "") => Self::Sleep,
            ("wake", "") => Self::Wake,
            ("status", "") => Self::Status,
            ("moonwalk", "") => Self::Moonwalk,
            ("meltdown", "") => Self::MeltDown,
            ("trick" | "feed" | "sleep" | "wake" | "status" | "moonwalk" | "meltdown", _) => {
                bail!("{verb} doesn't take anything after it")
            }
            _ => bail!("unknown command `{verb}`"),
        };
        Ok(command)
    }
}

fn socket_path() -> Result<PathBuf> {
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").context("XDG_RUNTIME_DIR is not set")?;
    let display = std::env::var_os("WAYLAND_DISPLAY").unwrap_or_else(|| "wayland-0".into());
    // the display can be a whole path
    let display = Path::new(&display).file_name().unwrap_or_default();
    Ok(PathBuf::from(runtime).join(format!("toothless-{}.sock", display.to_string_lossy())))
}

pub struct Server {
    listener: UnixListener,
    path: PathBuf,
}

impl Server {
    pub fn bind() -> Result<Self> {
        Self::bind_to(socket_path()?)
    }

    fn bind_to(path: PathBuf) -> Result<Self> {
        let listener = match UnixListener::bind(&path) {
            // left behind by one that was killed, unless somebody answers
            Err(err) if err.kind() == io::ErrorKind::AddrInUse => {
                if UnixStream::connect(&path).is_ok() {
                    bail!(
                        "another toothless is already listening on {}",
                        path.display()
                    );
                }
                std::fs::remove_file(&path)?;
                UnixListener::bind(&path)
            }
            other => other,
        }
        .with_context(|| format!("could not listen on {}", path.display()))?;
        listener.set_nonblocking(true)?;
        Ok(Self { listener, path })
    }

    pub fn listener(&self) -> &UnixListener {
        &self.listener
    }

    /// Answers everyone waiting.
    pub fn serve(&self, mut answer: impl FnMut(Command) -> String) {
        while let Ok((stream, _)) = self.listener.accept() {
            if let Err(err) = converse(stream, &mut answer) {
                log::debug!("lost a msg client: {err}");
            }
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn converse(mut stream: UnixStream, answer: &mut impl FnMut(Command) -> String) -> io::Result<()> {
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(PATIENCE))?;
    stream.set_write_timeout(Some(PATIENCE))?;
    let mut line = String::new();
    BufReader::new((&stream).take(LONGEST)).read_line(&mut line)?;
    let reply = match Command::parse(&line) {
        Ok(command) => format!("ok {}\n", answer(command)),
        Err(err) => format!("error {err}\n"),
    };
    stream.write_all(reply.as_bytes())
}

/// Sends `words` to the running toothless and prints what it says.
pub fn send(words: &[String]) -> Result<()> {
    let line = words.join(" ").replace('\n', " ");
    // catch a mistake here, where there's room to explain
    if let Err(err) = Command::parse(&line) {
        bail!("{err}\n\n{USAGE}");
    }
    let path = socket_path()?;
    let mut stream = UnixStream::connect(&path)
        .with_context(|| format!("no toothless is listening on {}", path.display()))?;
    writeln!(stream, "{line}")?;
    let mut reply = String::new();
    stream.read_to_string(&mut reply)?;
    match reply
        .trim_end()
        .split_once(' ')
        .unwrap_or((reply.trim_end(), ""))
    {
        ("ok", "") => {}
        ("ok", said) => println!("{said}"),
        (_, said) => bail!("{said}"),
    }
    Ok(())
}

/// `text` as a JSON string.
pub fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_every_command() {
        for (line, command) in [
            ("dragon next", Command::Next),
            ("dragon  prev", Command::Previous),
            ("dragon nadder\n", Command::Dragon("nadder".to_owned())),
            ("say hello  there", Command::Say("hello  there".to_owned())),
            ("trick", Command::Trick),
            ("feed", Command::Feed),
            ("sleep", Command::Sleep),
            ("wake", Command::Wake),
            ("go center", Command::Go(Place::Centre)),
            ("status", Command::Status),
            ("moonwalk", Command::Moonwalk),
            ("meltdown", Command::MeltDown),
        ] {
            assert_eq!(command, Command::parse(line).unwrap(), "{line}");
        }
        for bad in [
            "",
            "dragon",
            "dragon nobody",
            "say",
            "go up",
            "trick twice",
            "dance",
        ] {
            assert!(Command::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn answers_over_the_socket_and_replaces_a_stale_one() {
        let path = std::env::temp_dir().join(format!("toothless-ipc-{}.sock", std::process::id()));
        // bound and dropped without tidying up, as if it had been killed
        drop(UnixListener::bind(&path).unwrap());
        let server = Server::bind_to(path.clone()).unwrap();
        assert!(Server::bind_to(path.clone()).is_err());

        for (line, reply) in [
            ("say hi\n", "ok hi\n"),
            ("dance\n", "error unknown command `dance`\n"),
        ] {
            let mut client = UnixStream::connect(&path).unwrap();
            client.write_all(line.as_bytes()).unwrap();
            server.serve(|command| match command {
                Command::Say(text) => text,
                other => format!("{other:?}"),
            });
            let mut said = String::new();
            client.read_to_string(&mut said).unwrap();
            assert_eq!(reply, said);
        }
        drop(server);
        assert!(!path.exists());
    }

    #[test]
    fn quotes_for_json() {
        assert_eq!(r#""a\"b\\c\u000a""#, quote("a\"b\\c\n"));
    }
}
