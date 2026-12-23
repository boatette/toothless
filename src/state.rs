//! Which dragons were out last, so one picked by scrolling is still there tomorrow.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::config::xdg_dir;

fn path() -> Option<PathBuf> {
    Some(xdg_dir("XDG_STATE_HOME", ".local/state")?.join("toothless/dragons"))
}

/// The dragons that were out, as long as the config still asks for the same ones as then.
pub fn load(configured: &[String]) -> Option<Vec<String>> {
    parse(&fs::read_to_string(path()?).ok()?, configured)
}

pub fn save(configured: &[String], out: &[String]) -> Result<()> {
    let path = path().context("neither XDG_STATE_HOME nor HOME is set")?;
    write(&path, configured, out).with_context(|| format!("could not write {}", path.display()))
}

fn write(path: &Path, configured: &[String], out: &[String]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(
        path,
        format!("{}\n{}\n", configured.join(" "), out.join(" ")),
    )
}

// what the config asked for on the first line, what was out on the second
fn parse(text: &str, configured: &[String]) -> Option<Vec<String>> {
    let (asked, out) = text.split_once('\n')?;
    if asked != configured.join(" ") {
        return None;
    }
    let out: Vec<String> = out.split_whitespace().map(str::to_owned).collect();
    let known = |name: &String| crate::dragon::NAMES.contains(&name.as_str());
    (out.len() == configured.len() && out.iter().all(known)).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(names: &[&str]) -> Vec<String> {
        names.iter().map(|&n| n.to_owned()).collect()
    }

    #[test]
    fn remembers_until_the_config_changes() {
        let nightfury = names(&["nightfury"]);
        assert_eq!(
            Some(names(&["nadder"])),
            parse("nightfury\nnadder\n", &nightfury)
        );
        assert_eq!(None, parse("gronckle\nnadder\n", &nightfury));
        assert_eq!(None, parse("nightfury\nnobody\n", &nightfury));
        assert_eq!(None, parse("nightfury\nnadder gronckle\n", &nightfury));
        assert_eq!(None, parse("", &nightfury));
    }
}
