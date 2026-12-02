// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! `completions` and `man`: the shell completion scripts and the man
//! pages, made from the command's own definition, so that they name every
//! command, suite and flag `--help` names.

use crate::argument_parsing::ShellArg;
use crate::{Status, io};
use anyhow::{Context, Result};
use clap_complete::{Shell, generate};
use std::path::Path;

/// The program's name, which the scripts complete and the pages are named
/// after; the package's is `deduxit-cli`.
const NAME: &str = "deduxit";

/// Returns the command's definition under the program's name.
fn command() -> clap::Command {
    crate::help::command()
        .name(NAME)
        .bin_name(NAME)
        .display_name(NAME)
}

/// Returns the completion script of `shell`.
fn script(shell: ShellArg) -> Vec<u8> {
    let mut command = command();
    let mut script = Vec::new();
    match shell {
        ShellArg::Bash => generate(Shell::Bash, &mut command, NAME, &mut script),
        ShellArg::Zsh => generate(Shell::Zsh, &mut command, NAME, &mut script),
        ShellArg::Fish => generate(Shell::Fish, &mut command, NAME, &mut script),
        ShellArg::Elvish => generate(Shell::Elvish, &mut command, NAME, &mut script),
        ShellArg::Powershell => generate(Shell::PowerShell, &mut command, NAME, &mut script),
        ShellArg::Nushell => generate(
            clap_complete_nushell::Nushell,
            &mut command,
            NAME,
            &mut script,
        ),
        ShellArg::Carapace => generate(carapace_spec_clap::Spec, &mut command, NAME, &mut script),
    }
    script
}

/// Writes the completion script of `shell` to standard output.
///
/// # Errors
///
/// Standard output that cannot be written.
pub(crate) fn completions(shell: ShellArg) -> Result<Status> {
    // Made whole first, then written as every output is, so that a reader
    // that closes the pipe early ends the command quietly.
    let text = String::from_utf8(script(shell)).context("the completion script is not UTF-8")?;
    io::write(None, text.trim_end())?;
    Ok(Status::Yes)
}

/// Writes the man pages, a page per command that is not hidden, into
/// `dir`, which is made if it does not exist: `deduxit.1`,
/// `deduxit-prove.1`, `deduxit-prove-linear.1` and so on.
///
/// # Errors
///
/// A folder or a page that cannot be written.
pub(crate) fn man(dir: &Path) -> Result<Status> {
    std::fs::create_dir_all(dir)
        .with_context(|| format!("cannot make the folder {}", dir.display()))?;
    // The `help` subcommand clap adds to every command is `--help`, which
    // each page already is.
    let mut command = command().disable_help_subcommand(true);
    command.build();
    let date = page_date();
    // Depth first over the commands a user can call: a hidden one, as
    // clap_mangen leaves out, gets no page.
    let mut stack = vec![command];
    while let Some(command) = stack.pop() {
        let name = command
            .get_display_name()
            .unwrap_or_else(|| command.get_name())
            .to_owned();
        let path = dir.join(format!("{name}.1"));
        std::fs::write(&path, page(&command, &name, &date)?)
            .with_context(|| format!("cannot write {}", path.display()))?;
        stack.extend(
            command
                .get_subcommands()
                .filter(|sub| !sub.is_hide_set())
                .cloned(),
        );
    }
    Ok(Status::Yes)
}

/// Returns the man page of one command, titled `name`.
///
/// # Errors
///
/// None in practice: the page is written into memory.
fn page(command: &clap::Command, name: &str, date: &str) -> Result<Vec<u8>> {
    let mut roff = Vec::new();
    clap_mangen::Man::new(command.clone())
        .title(name)
        .section("1")
        .date(date)
        .source(format!("deduxit {}", env!("CARGO_PKG_VERSION")))
        .manual("deduxit")
        .render(&mut roff)?;
    let roff = String::from_utf8(roff).context("a man page is not UTF-8")?;
    // A blank line is a paragraph break, which breaks the line already: a
    // `.br` beside one is a macro the formatters skip, and `mandoc -T
    // lint` warns of each.
    let lines: Vec<&str> = roff.lines().collect();
    let kept: Vec<&str> = lines
        .iter()
        .enumerate()
        .filter(|&(at, line)| {
            let blank = |other: Option<&&str>| other.is_some_and(|l| l.is_empty());
            !(*line == ".br"
                && (blank(at.checked_sub(1).and_then(|i| lines.get(i)))
                    || blank(lines.get(at + 1))))
        })
        .map(|(_, line)| *line)
        .collect();
    Ok((kept.join("\n") + "\n").into_bytes())
}

/// Returns the date the pages carry: that of `SOURCE_DATE_EPOCH` where it
/// is set, as a reproducible build sets it, else today's, in UTC.
fn page_date() -> String {
    let seconds = std::env::var("SOURCE_DATE_EPOCH")
        .ok()
        .and_then(|epoch| epoch.parse::<u64>().ok())
        .unwrap_or_else(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |since| since.as_secs())
        });
    civil(seconds / 86_400)
}

/// Returns the day `days` after 1970-01-01 as `YYYY-MM-DD`, by the
/// proleptic Gregorian calendar (Howard Hinnant's `civil_from_days`).
fn civil(days: u64) -> String {
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

#[cfg(test)]
mod tests {
    use super::{civil, script};
    use crate::argument_parsing::ShellArg;
    use clap::ValueEnum;

    /// Every shell's script names a suite's subcommand and a flag only
    /// that suite has, so that a completion reaches below the verb.
    #[test]
    fn every_script_completes_the_suites() {
        for &shell in ShellArg::value_variants() {
            let script = String::from_utf8(script(shell)).unwrap();
            assert!(script.contains("linear"), "{shell:?}");
            assert!(script.contains("ill-syntax"), "{shell:?}");
        }
    }

    /// The day count reads back as the calendar's date.
    #[test]
    fn a_day_count_is_its_date() {
        assert_eq!(civil(0), "1970-01-01");
        assert_eq!(civil(59), "1970-03-01");
        assert_eq!(civil(11_016), "2000-02-29");
        assert_eq!(civil(20_789), "2026-12-02");
    }
}
