// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The `deduxit` command, as a library so that the binary is one call and
//! this documentation exists. It is the binary's and no API:
//! [`main`] is its one public item, and it makes no semver promise.

/// The command line arguments.
mod argument_parsing;
/// `prove` over many sequents.
mod batch;
/// `check` of a derivation in a calculus given as data.
mod calculus;
/// The `check` command.
mod check;
/// The decision of one sequent, shared by `prove` and the batch.
mod decide;
/// The `eliminate` command.
mod eliminate;
/// `grade`: an answer to a problem, checked by its kind.
mod grade;
/// The shape every command's help shares: its headings' order, its
/// example and its chapter of the manual.
mod help;
/// Hints on the errors a newcomer meets first, each saying what to write.
mod hint;
/// The `interact` command.
mod interact;
/// Reading input and writing output.
mod io;
/// The time limit of a command.
mod limit;
/// Modal logic: `prove modal` deciding a sequent, `check` an outcome
/// or a model given.
mod modal;
/// Ordinary logic: its input, its verdict line and the derivation read
/// back.
mod ordinary;
/// The `prove` command, and what it shares with the batch and a session:
/// the search's thread, its verdict line and its statistics.
mod prove;
/// `resolve`, and `check` of clausal refutations.
mod resolve;
/// The `seq` commands.
mod seq;
/// The settings of a command, from its defaults, a file and its flags.
mod settings;
/// How a derivation, a net or a sequent is shown: its formats, its
/// bounds, and the lines that say why one is left out.
mod show;
/// The options of every output format, from a file and flags.
mod style;
/// `check --tableau`: a tableau written by hand, reviewed.
mod tableau;
/// The `term` commands: a lambda-term checked, a type's terms found.
mod term;
/// What a terminal gets from the command: shell completions and the man
/// pages.
mod terminal;
/// `seq translate` and `interpolate`.
mod transform;
/// `workspace`: linked values kept in a file.
mod workspace;

use anyhow::Result;
use argument_parsing::{Cli, Command};
use clap::FromArgMatches;
use deduxit::Error;
use std::fmt::Write;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};

/// What a command found, which decides the exit status.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Status {
    /// Provable, a valid proof, or a command that has no verdict: 0.
    Yes,
    /// Unprovable, or an invalid proof: 1.
    No,
    /// The search stopped before deciding: 3.
    Unknown,
    /// An entry of a batch was an error: 2.
    Error,
}

impl Status {
    /// Returns the worse of two verdicts of a batch: an error before
    /// unknown before unprovable before proved.
    #[must_use]
    pub(crate) fn worse(self, other: Self) -> Self {
        let rank = |s| match s {
            Status::Yes => 0,
            Status::No => 1,
            Status::Unknown => 2,
            Status::Error => 3,
        };
        if rank(other) > rank(self) {
            other
        } else {
            self
        }
    }
}

impl From<&deduxit::linear::Verdict> for Status {
    /// Returns the status of a verdict: proved, unprovable or unknown.
    fn from(verdict: &deduxit::linear::Verdict) -> Self {
        match verdict {
            deduxit::linear::Verdict::Proved(_) => Self::Yes,
            deduxit::linear::Verdict::Unprovable(_) => Self::No,
            deduxit::linear::Verdict::Unknown(_) => Self::Unknown,
        }
    }
}

/// The exit status of an error: bad arguments (as clap reports them),
/// unreadable input, a sequent no engine handles.
const ERROR: u8 = 2;

impl From<Status> for ExitCode {
    /// Returns the exit status for a verdict.
    fn from(s: Status) -> Self {
        ExitCode::from(match s {
            Status::Yes => 0,
            Status::No => 1,
            Status::Unknown => 3,
            Status::Error => ERROR,
        })
    }
}

/// Set by the first Ctrl-C.
static INTERRUPTED: AtomicBool = AtomicBool::new(false);

/// Whether the user pressed Ctrl-C to stop the search.
pub(crate) fn interrupted() -> bool {
    INTERRUPTED.load(Ordering::Relaxed)
}

/// Forgets a Ctrl-C that stopped a search, so that the next search runs.
pub(crate) fn clear_interrupt() {
    INTERRUPTED.store(false, Ordering::Relaxed);
}

/// Makes the first Ctrl-C stop the search, or the derivation or drawing
/// made after it, so that its verdict is unknown and the statistics still
/// print, and a second one end the program as Ctrl-C usually does, after
/// removing the files its outputs were being written to.
pub(crate) fn catch_interrupt() {
    // The handler runs on a thread of its own, once per signal, so it may
    // exit. Without it Ctrl-C ends the program, which is a fine fallback.
    let _ = ctrlc::set_handler(|| {
        if INTERRUPTED.swap(true, Ordering::Relaxed) {
            io::remove_partial_files();
            std::process::exit(130);
        }
    });
}

/// Makes Ctrl-C end the program as it usually does, after removing the
/// files its outputs were being written to: for a command that runs no
/// search.
pub(crate) fn exit_on_interrupt() {
    let _ = ctrlc::set_handler(|| {
        io::remove_partial_files();
        std::process::exit(130);
    });
}

/// How many characters of the input a parse error shows on either side of
/// the place where parsing failed.
const CONTEXT: usize = 60;

/// A library error under the line the command writes for it: the line is
/// all it prints, and a batch's JSON record finds the library's error
/// here for its `error` object.
#[derive(Debug)]
pub(crate) struct Explained {
    /// What the command writes.
    pub(crate) line: String,
    /// The library's error.
    pub(crate) error: Error,
}

impl std::fmt::Display for Explained {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.line)
    }
}

impl std::error::Error for Explained {}

impl Explained {
    /// Returns the library's `error` under `line`.
    pub(crate) fn error(line: String, error: Error) -> anyhow::Error {
        anyhow::Error::new(Self { line, error })
    }

    /// Returns the library's error that `error` holds, as it is or under
    /// the command's line.
    pub(crate) fn of(error: &anyhow::Error) -> Option<&Error> {
        error.chain().find_map(|e| {
            e.downcast_ref::<Self>()
                .map(|explained| &explained.error)
                .or_else(|| e.downcast_ref::<Error>())
        })
    }
}

/// Returns a parse error as a message that points at the place in the input
/// where parsing failed: the line of the input the place is in, with a
/// caret under the character there. Of a long line only the part around
/// the place is shown, with `…` where it is cut, and the message then
/// says which character of the line it is, counting from 1; for an input
/// of several lines it says which line as well. It ends with what could
/// have stood there, as the parser says.
pub(crate) fn parse_error(input: &str, error: Error) -> anyhow::Error {
    parse_error_in(input, error, "the sequent")
}

/// Returns [`parse_error`]'s error for an input that `what` names, such
/// as "the tableau".
pub(crate) fn parse_error_in(input: &str, error: Error, what: &str) -> anyhow::Error {
    let Error::Parse(parsed) = &error else {
        return error.into();
    };
    let errors = std::slice::from_ref(parsed.as_ref());
    if input.trim().is_empty() {
        return Explained::error(
            "the input is empty; write |- for the empty sequent".to_owned(),
            error,
        );
    }
    let mut message = format!("cannot parse {what}");
    for e in errors {
        // The end of the input is shown after its last visible character,
        // and a place that is none of this input's as its nearest.
        let mut at = match e.found {
            Some(_) => e.span.start.min(input.len()),
            None => input.trim_end().len(),
        };
        while !input.is_char_boundary(at) {
            at -= 1;
        }
        let (before, after) = input.split_at(at);
        let line = before.rfind('\n').map_or(0, |end| end + 1);
        let before = &before[line..];
        let after = &after[..after.find('\n').unwrap_or(after.len())];
        // The part shown starts at most `CONTEXT` characters before the
        // place and ends at most as many after its start.
        let from = before
            .char_indices()
            .rev()
            .nth(CONTEXT - 1)
            .map_or(0, |(start, _)| start);
        let to = after
            .char_indices()
            .nth(CONTEXT)
            .map_or(after.len(), |(end, _)| end);
        // A tab or another character without a width of one would move
        // the caret off its place.
        let shown = |part: &str| -> String {
            part.chars()
                .map(|c| {
                    if c.is_whitespace() || c.is_control() {
                        ' '
                    } else {
                        c
                    }
                })
                .collect()
        };
        let cut = |is_cut: bool| if is_cut { "…" } else { "" };
        let indent = usize::from(from > 0) + before[from..].chars().count();
        let found = match &e.found {
            Some(token) => format!("unexpected {token:?}"),
            None => "unexpected end of input".into(),
        };
        write!(
            message,
            "\n  {}{}{}{}\n  {}^ {found}",
            cut(from > 0),
            shown(&before[from..]),
            shown(&after[..to]),
            cut(to < after.len()),
            " ".repeat(indent),
        )
        .unwrap();
        let character = before.chars().count() + 1;
        if input.trim_end().contains('\n') {
            let number = input[..line].matches('\n').count() + 1;
            write!(message, " at line {number}, character {character}").unwrap();
        } else if from > 0 {
            write!(message, " at character {character}").unwrap();
        }
        if let Some((last, rest)) = e.expected.split_last() {
            message.push_str(", expected ");
            if !rest.is_empty() {
                write!(message, "{} or ", rest.join(", ")).unwrap();
            }
            message.push_str(last);
        }
        if let Some(hint) = e.hint {
            write!(message, "\n  {hint}").unwrap();
            // The hints of the strict intuitionistic syntax name what it
            // lacks; the flag that reads the classical syntax is theirs.
            if hint.starts_with("intuitionistic linear logic has no") {
                message.push_str("; --ill-syntax one-sided reads the classical syntax");
            }
        }
    }
    Explained::error(message, error)
}

/// Runs the command the arguments name, with the flags given on the
/// command line.
fn run(cli: &Cli, given: &settings::Given) -> Result<Status> {
    match &cli.command {
        Command::Prove { suite } => prove::prove(&suite.clone().args(), given),
        Command::Check(args) => check::check(args, given),
        Command::Grade(args) => grade::grade(args, given),
        Command::Eliminate(args) => eliminate::eliminate(args, given),
        Command::Interact(args) => {
            let args = args.clone().args().unwrap_or_else(|e| e.exit());
            interact::interact(&args, given)
        }
        Command::Interpolate(args) => transform::interpolate(args, given),
        Command::Resolve(args) => resolve::resolve(args, given),
        Command::Herbrand(args) => transform::herbrand(args, given),
        Command::Seq { command } => seq::run(command, given),
        Command::Term { command } => term::run(command, given),
        Command::Workspace { command } => workspace::run(command, given),
        Command::Completions { shell } => terminal::completions(*shell),
        Command::Man { dir } => terminal::man(dir),
    }
}

/// Parses the command line arguments, runs the command, and returns the
/// exit status of its verdict, or 2 after printing an error.
pub fn main() -> ExitCode {
    let os_args: Vec<std::ffi::OsString> = std::env::args_os().collect();
    // The hints read the words as text; the command reads them as they are,
    // so that a path need not be UTF-8.
    let args: Vec<String> = os_args
        .iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let matches = help::command()
        .try_get_matches_from(&os_args)
        .unwrap_or_else(|e| hint::command_line(e, &args).exit());
    let mut cli = Cli::from_arg_matches(&matches).unwrap_or_else(|e| e.exit());
    cli.dash_is_standard_output();
    match run(&cli, &settings::Given::of(&matches)) {
        Ok(status) => status.into(),
        Err(e) => {
            let e = hint::parse(e, &cli, &args);
            eprintln!("error: {e:#}");
            ExitCode::from(ERROR)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::parse_error;
    use deduxit::{Error, linear::Sequent};

    /// The parse error's message is written for every text the parser
    /// refuses, without a panic, with its caret: texts drawn from the
    /// tokens, wide and multi-byte characters, tabs and line breaks, short
    /// and past the context shown, as no fuzz target reaches the command.
    #[test]
    fn every_parse_error_has_its_caret() {
        const PIECES: &[&str] = &[
            "A", "b_1", "é", "e\u{301}", "漢", "🦀", "*", "|", "par", "&", "+", "-o", "-", "~",
            "!", "?", "^", "(", ")", ",", "|-", "⊢", "⊗", "0", "1", "top", " ", "\t", "\n", "\r\n",
            "\u{200b}", "\u{0}",
        ];
        // A fixed generator, so that a failure is the same on every run.
        let mut state = 0x2545_f491_4f6c_dd1d_u64;
        let mut next = |below: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            usize::try_from(state % below as u64).expect("below fits")
        };
        for round in 0..4000 {
            let pieces = 1 + next(if round % 10 == 0 { 400 } else { 12 });
            let text: String = (0..pieces).map(|_| PIECES[next(PIECES.len())]).collect();
            if let Err(error @ Error::Parse(_)) =
                Sequent::parse_within(&text, &deduxit::Limits::default())
            {
                let message = format!("{:#}", parse_error(&text, error));
                assert!(
                    message.contains('^') || message.starts_with("the input is empty"),
                    "{text:?}: {message}"
                );
            }
        }
    }
}
