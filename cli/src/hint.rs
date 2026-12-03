// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

use crate::Explained;
use crate::argument_parsing::{Cli, Command, InputFormat};
use clap::builder::StyledStr;
use clap::error::{ContextKind, ContextValue, ErrorKind};
use clap::{ArgMatches, CommandFactory};
use deduxit::Error;

/// Returns clap's error with a tip of what to write where the command
/// line is a sequent that names no command, a verb that names no suite,
/// or a sequent that the shell split into words because it was not
/// quoted. `args` is the command line,
/// the program's name first.
pub(crate) fn command_line(mut error: clap::Error, args: &[String]) -> clap::Error {
    let suite = matches!(
        error.kind(),
        ErrorKind::InvalidSubcommand | ErrorKind::UnknownArgument
    )
    .then(|| no_suite(args))
    .flatten();
    let tip = suite.or_else(|| match error.kind() {
        ErrorKind::InvalidSubcommand if error.get(ContextKind::SuggestedSubcommand).is_none() => {
            no_command(&error, args)
        }
        ErrorKind::UnknownArgument => split(&error, args),
        _ => None,
    });
    if let Some(tip) = tip {
        error.insert(
            ContextKind::Suggested,
            ContextValue::StyledStrs(vec![StyledStr::from(tip)]),
        );
    }
    error
}

/// Returns the tip for a command line whose first word is no command:
/// that `prove` decides a sequent, in the suite its text looks like.
fn no_command(error: &clap::Error, args: &[String]) -> Option<String> {
    let Some(ContextValue::String(word)) = error.get(ContextKind::InvalidSubcommand) else {
        return None;
    };
    let at = args.iter().skip(1).position(|arg| arg == word)? + 1;
    let words: Vec<String> = args[at..].iter().map(|w| shell_word(w)).collect();
    Some(format!(
        "to decide a sequent, run deduxit prove {} {}",
        suite_of(&args[at..].join(" ")),
        words.join(" ")
    ))
}

/// The verbs that take a suite, by their words, and the suites each
/// takes.
const SUITE_VERBS: [(&[&str], &[&str]); 4] = [
    (&["prove"], &["ordinary", "linear", "modal"]),
    (&["interact"], &["ordinary", "linear", "calculus"]),
    (&["seq", "print"], &["ordinary", "linear", "modal"]),
    (&["seq", "json"], &["ordinary", "linear", "modal"]),
];

/// Returns the tip for a verb that takes a suite and was given none: the
/// command line with the suite named after the verb, the one that the
/// flags of 0.8.0 name (`--logic`, `--system`, the mode flags, which
/// become `--mode`) or the text looks like.
fn no_suite(args: &[String]) -> Option<String> {
    let (verb, suites) = SUITE_VERBS.iter().find(|(verb, _)| {
        args.len() > verb.len() && verb.iter().zip(&args[1..]).all(|(v, a)| v == a)
    })?;
    let rest = &args[1 + verb.len()..];
    let first = rest.first()?;
    if suites.contains(&first.as_str())
        || ["-h", "--help"].contains(&first.as_str())
        || rest.iter().any(|word| word == "--state")
    {
        return None;
    }
    // The mode flags of 0.8.0 given, by their meaning, in any order.
    let mut flags: Vec<&str> = Vec::new();
    let mut suite = None;
    let mut words = Vec::new();
    for word in rest {
        let flag = match word.as_str() {
            "-i" | "--intuitionistic" => Some("intuitionistic"),
            "-a" | "--affine" => Some("affine"),
            "--mix" => Some("mix"),
            "--cyclic" => Some("cyclic"),
            "--lambek" => Some("lambek"),
            "--empty-antecedents" => Some("empty"),
            _ => None,
        };
        if let Some(flag) = flag {
            flags.push(flag);
            continue;
        }
        match word.as_str() {
            "--logic" | "--translation" | "--method" | "--szs" => {
                suite = Some("ordinary");
                words.push(shell_word(word));
            }
            "--linear" => {
                suite = Some("ordinary");
                words.push("--image".to_owned());
            }
            "--system" => {
                suite = Some("modal");
                words.push(shell_word(word));
            }
            "--calculus" if verb == &["interact"] => {
                suite = Some("calculus");
                words.push(shell_word(word));
            }
            _ => words.push(shell_word(word)),
        }
    }
    if !flags.is_empty() {
        suite = Some("linear");
        // A combination 0.8.0 refused has no name: the tip names the suite
        // alone, whose --help lists the modes.
        if let Some(mode) = mode_of(&flags) {
            words.insert(0, format!("--mode {mode}"));
        }
    }
    let suite = suite.unwrap_or_else(|| suite_of(&rest.join(" ")));
    // 0.8.0's `seq print --logic` printed the image, which `seq print
    // ordinary` prints under `--image` alone; its `--logic` and
    // `--translation` require it.
    if verb == &["seq", "print"]
        && suite == "ordinary"
        && words.iter().any(|w| w == "--logic" || w == "--translation")
        && !words.iter().any(|w| w == "--image")
    {
        words.insert(0, "--image".to_owned());
    }
    Some(format!(
        "name the suite after the verb: deduxit {} {suite} {}",
        verb.join(" "),
        words.join(" ")
    ))
}

/// Returns the name of the mode that the mode flags of 0.8.0 named
/// together, whatever their order, or `None` for a combination that names
/// no mode.
fn mode_of(flags: &[&str]) -> Option<&'static str> {
    let has = |flag| flags.contains(&flag);
    let (i, a, mix, cyclic, lambek, empty) = (
        has("intuitionistic"),
        has("affine"),
        has("mix"),
        has("cyclic"),
        has("lambek"),
        has("empty"),
    );
    match (lambek, cyclic, i, a, mix, empty) {
        (true, false, false, false, false, true) => Some("lambek-star"),
        (true, false, false, false, false, false) => Some("lambek"),
        (false, true, false, false, false, false) => Some("cyclic"),
        (false, false, true, true, false, false) => Some("intuitionistic-affine"),
        (false, false, true, false, false, false) => Some("intuitionistic"),
        (false, false, false, true, true, false) => Some("affine-mix"),
        (false, false, false, true, false, false) => Some("affine"),
        (false, false, false, false, true, false) => Some("mix"),
        _ => None,
    }
}

/// Returns the suite a sequent's text looks like: modal logic's with a
/// box or a diamond, ordinary logic's with one of its connectives that
/// linear logic lacks, else linear logic's.
fn suite_of(text: &str) -> &'static str {
    if ["[]", "<>", "□", "◇"].iter().any(|op| text.contains(op)) {
        "modal"
    } else if ["->", "/\\", "\\/", "→", "∧", "∨", "¬", "<->"]
        .iter()
        .any(|op| text.contains(op))
    {
        "ordinary"
    } else {
        "linear"
    }
}

/// Returns the tip for an argument a command does not take, where it is a
/// word of a sequent the shell split: the sequent quoted. The command line
/// is parsed again without each word refused, at most once per word, until
/// the command reads a sequent; the sequent is then the words of the
/// command line from the first of those up to a flag.
fn split(error: &clap::Error, args: &[String]) -> Option<String> {
    let refused = |error: &clap::Error| match error.get(ContextKind::InvalidArg) {
        Some(ContextValue::String(word)) if !word.starts_with('-') => Some(word.clone()),
        _ => None,
    };
    let mut word = refused(error)?;
    // The words left, each with its place in `args`.
    let mut kept: Vec<(usize, String)> = args.iter().cloned().enumerate().collect();
    let mut first = usize::MAX;
    for _ in 0..args.len() {
        // A word of the sequent's equal to the refused one may come first;
        // the sequent's words are taken from the first place either way.
        let at = kept.iter().skip(1).position(|(_, arg)| *arg == word)? + 1;
        first = first.min(kept.remove(at).0);
        let words: Vec<String> = kept.iter().map(|(_, arg)| arg.clone()).collect();
        match Cli::command().try_get_matches_from(&words) {
            Ok(matches) => {
                let (path, matches) = innermost(&matches);
                let sequent = matches.try_get_one::<String>("sequent").ok().flatten()?;
                let ordinary = matches.try_contains_id("logic").unwrap_or(false);
                let from = first.min(kept[sequent_at(&words, sequent)?].0);
                return Some(quote(&path, &words_from(args, from).join(" "), ordinary));
            }
            Err(error) if error.kind() == ErrorKind::UnknownArgument => word = refused(&error)?,
            Err(_) => return None,
        }
    }
    None
}

/// The word that stands for the sequent while a command line is parsed
/// again to find where the sequent is.
const MARK: &str = "\u{1}sequent";

/// Returns the place in `args` of the word the command reads as its
/// sequent: the word equal to `sequent` that, replaced by a mark, makes
/// the mark the sequent.
fn sequent_at(args: &[String], sequent: &str) -> Option<usize> {
    (1..args.len()).filter(|&i| args[i] == sequent).find(|&i| {
        let mut marked = args.to_vec();
        marked[i] = MARK.to_owned();
        Cli::command()
            .try_get_matches_from(&marked)
            .is_ok_and(|matches| {
                innermost(&matches)
                    .1
                    .try_get_one::<String>("sequent")
                    .ok()
                    .flatten()
                    .is_some_and(|read| read == MARK)
            })
    })
}

/// Returns the words of a sequent the shell split, from the one at
/// `from` up to a flag; `-o` is the implication.
fn words_from(args: &[String], from: usize) -> Vec<&str> {
    let rest = args[from + 1..]
        .iter()
        .map(String::as_str)
        .take_while(|word| !word.starts_with('-') || *word == "-o");
    std::iter::once(args[from].as_str()).chain(rest).collect()
}

/// Returns the names of the commands the matches go down through, and
/// the innermost command's matches.
fn innermost(matches: &ArgMatches) -> (Vec<&str>, &ArgMatches) {
    let mut path = Vec::new();
    let mut matches = matches;
    while let Some((name, sub)) = matches.subcommand() {
        path.push(name);
        matches = sub;
    }
    (path, matches)
}

/// Returns the hint to quote a sequent: the command with the sequent as
/// one word, behind a turnstile where it has none and is linear logic, so
/// that the command runs.
fn quote(path: &[&str], sequent: &str, ordinary: bool) -> String {
    let sequent = if ordinary || sequent.contains("|-") || sequent.contains('⊢') {
        sequent.to_owned()
    } else {
        format!("|- {sequent}")
    };
    format!(
        "quote the sequent: deduxit {} {}",
        path.join(" "),
        quoted(&sequent)
    )
}

/// Returns the error a command ended with, with a hint where it is a parse
/// error that says what to write instead: a sequent given as an argument
/// whose text ends early while the command line has more words (the shell
/// split it, and `-o` became `--output`), a file or standard input of
/// `NAME: SEQUENT` lines read by `prove` as one sequent, and after the
/// library's hint on `->` the flag that reads ordinary logic, where the
/// command takes it.
pub(crate) fn parse(error: anyhow::Error, cli: &Cli, args: &[String]) -> anyhow::Error {
    let Some((path, input, ordinary)) = cli.command.sequent_input() else {
        return error;
    };
    let Some(Error::Parse(parsed)) = Explained::of(&error) else {
        return error;
    };
    // The `->` hint names the suite of ordinary logic beside the command,
    // or the flag where the command takes one.
    let suffix = match &input.sequent {
        _ if parsed
            .hint
            .is_some_and(|hint| hint.starts_with("-> is ordinary logic's arrow")) =>
        {
            match (&cli.command, cli.command.ordinary_beside()) {
                (_, Some(words)) => format!(", or run deduxit {words}"),
                (Command::Grade(args), None) if !args.mode.given() => {
                    ", or add --logic classical".to_owned()
                }
                _ => return error,
            }
        }
        Some(sequent) if parsed.found.is_none() => {
            let Some(at) = sequent_at(args, sequent) else {
                return error;
            };
            let words = words_from(args, at);
            if words.len() == 1 {
                return error;
            }
            format!("\n  {}", quote(path, &words.join(" "), ordinary))
        }
        // An unexpected `:` is a line's name, and a word at the start of
        // a later line a sequent of its own.
        None if path.first() == Some(&"prove")
            && !ordinary
            && matches!(input.format(false), InputFormat::Auto | InputFormat::Text)
            && (parsed.found.as_deref() == Some(":")
                || parsed.line > 1 && parsed.column == 1 && parsed.found.is_some()) =>
        {
            "\n  to read one sequent per line, add --input-format lines".to_owned()
        }
        _ => return error,
    };
    match error.downcast::<Explained>() {
        Ok(explained) => Explained::error(format!("{}{suffix}", explained.line), explained.error),
        Err(error) => error,
    }
}

/// Returns a word of a command line as a shell reads it back: as it is
/// where it holds nothing a shell reads specially, else quoted.
fn shell_word(word: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "_-./=,:@+%^".contains(c);
    if !word.is_empty() && word.chars().all(plain) {
        word.to_owned()
    } else {
        quoted(word)
    }
}

/// Returns text quoted for a POSIX shell: in double quotes where nothing
/// in it is special there, else in single quotes (`!A` would be history
/// expansion in double quotes).
fn quoted(text: &str) -> String {
    if !text.contains(['"', '\\', '$', '`', '!']) {
        format!("\"{text}\"")
    } else {
        format!("'{}'", text.replace('\'', r"'\''"))
    }
}

#[cfg(test)]
mod tests {
    use super::{mode_of, no_suite, quoted, shell_word};

    /// 0.8.0's `seq print --logic L` printed the image: its tip names
    /// `--image`, which `seq print ordinary --logic` requires.
    #[test]
    fn the_old_seq_print_logic_names_the_image() {
        let args: Vec<String> = [
            "deduxit",
            "seq",
            "print",
            "--logic",
            "intuitionistic",
            "a -> a",
        ]
        .iter()
        .map(ToString::to_string)
        .collect();
        let tip = no_suite(&args).expect("a tip");
        assert!(
            tip.contains("seq print ordinary --image --logic intuitionistic"),
            "{tip}"
        );
        let args: Vec<String> = ["deduxit", "prove", "--logic", "intuitionistic", "a -> a"]
            .iter()
            .map(ToString::to_string)
            .collect();
        assert!(!no_suite(&args).expect("a tip").contains("--image"));
    }

    /// A sequent is quoted so that a shell reads it back as one word:
    /// double quotes by default, single quotes around `!` and the other
    /// characters special in double quotes, a `'` within those escaped.
    #[test]
    fn quoting_keeps_a_sequent_one_word() {
        assert_eq!(quoted("A |- A"), "\"A |- A\"");
        assert_eq!(quoted("!A |- A"), "'!A |- A'");
        assert_eq!(quoted("a /\\ b"), "'a /\\ b'");
        assert_eq!(quoted("it's !A"), r"'it'\''s !A'");
        assert_eq!(shell_word("-o"), "-o");
        assert_eq!(shell_word("A,"), "A,");
        assert_eq!(shell_word("A |- A"), "\"A |- A\"");
    }

    /// The mode flags of 0.8.0 name one mode whatever their order, and a
    /// combination 0.8.0 refused names none.
    #[test]
    fn the_old_mode_flags_name_their_mode_in_any_order() {
        assert_eq!(mode_of(&["empty", "lambek"]), Some("lambek-star"));
        assert_eq!(mode_of(&["lambek", "empty"]), Some("lambek-star"));
        assert_eq!(
            mode_of(&["affine", "intuitionistic"]),
            Some("intuitionistic-affine")
        );
        assert_eq!(mode_of(&["intuitionistic", "mix"]), None);
        assert_eq!(mode_of(&["cyclic", "affine"]), None);
        for name in [
            "lambek-star",
            "intuitionistic-affine",
            "affine-mix",
            "cyclic",
        ] {
            assert!(name.parse::<deduxit::linear::Mode>().is_ok(), "{name}");
        }
    }
}
