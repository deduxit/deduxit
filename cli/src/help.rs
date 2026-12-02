// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The shape every command's help shares: the headings in one order, and
//! an example and the manual's chapter at its end.

use crate::argument_parsing::{BATCH, Cli, INPUT, LIMITS, LOGIC, OUTPUT, SEARCH};
use clap::CommandFactory;
use clap::builder::StyledStr;

/// The headings of the flags, in the order every command shows them.
const ORDER: [&str; 6] = [LOGIC, INPUT, OUTPUT, SEARCH, LIMITS, BATCH];

/// Where the manual is published; each chapter is a page under it.
const MANUAL: &str = "https://deduxit.github.io/deduxit/manual/";

/// Each command's example and its chapter of the manual, by the words
/// that name it after `deduxit`. The examples run as written, in this
/// order, in one folder (the workspace's build on the file the first one
/// makes).
pub(crate) const PAGES: &[(&str, &str, &str)] = &[
    (
        "",
        "deduxit prove ordinary 'a -> b, a |- b'",
        "introduction",
    ),
    ("prove", "deduxit prove linear 'A, A -o B |- B'", "commands"),
    (
        "prove ordinary",
        "deduxit prove ordinary --logic intuitionistic 'a -> b, a |- b'",
        "ordinary-logic",
    ),
    (
        "prove linear",
        "deduxit prove linear --mode intuitionistic 'A, A -o B |- B'",
        "commands",
    ),
    (
        "prove modal",
        "deduxit prove modal --system S4 '[]p |- [][]p'",
        "modal-logic",
    ),
    (
        "check",
        "deduxit prove linear --format json 'A |- A' | deduxit check",
        "check",
    ),
    (
        "grade",
        "deduxit prove linear --format json 'A |- A' | deduxit grade 'A |- A'",
        "grading",
    ),
    (
        "eliminate",
        "deduxit prove linear --format json 'A |- A' > proof.json; deduxit eliminate proof.json",
        "cut",
    ),
    (
        "interact",
        "echo close | deduxit interact linear 'A, A -o B |- B'",
        "interactive",
    ),
    (
        "interact ordinary",
        "echo close | deduxit interact ordinary 'a, a -> b |- b'",
        "interactive",
    ),
    (
        "interact linear",
        "echo close | deduxit interact linear 'A, A -o B |- B'",
        "interactive",
    ),
    (
        "interact calculus",
        "echo close | deduxit interact calculus --calculus NJ '(a -> b) -> a -> b'",
        "interactive",
    ),
    (
        "interpolate",
        "deduxit interpolate 'a /\\ b |- a \\/ c'",
        "transformations",
    ),
    (
        "resolve",
        "deduxit resolve 'a -> b, b -> c |- a -> c'",
        "resolution",
    ),
    (
        "herbrand",
        "deduxit herbrand 'forall x. (p(x) -> p(f(x))), p(a) |- p(f(f(a)))'",
        "transformations",
    ),
    (
        "seq",
        "deduxit seq print linear 'A -o B, A |- B'",
        "output-formats",
    ),
    (
        "seq print",
        "deduxit seq print linear 'A -o B, A |- B'",
        "output-formats",
    ),
    (
        "seq print ordinary",
        "deduxit seq print ordinary 'a -> b, a |- b'",
        "output-formats",
    ),
    (
        "seq print linear",
        "deduxit seq print linear 'A -o B, A |- B'",
        "output-formats",
    ),
    (
        "seq print modal",
        "deduxit seq print modal '[]p -> p'",
        "output-formats",
    ),
    (
        "seq translate",
        "deduxit seq translate '|- a \\/ ~a'",
        "transformations",
    ),
    (
        "seq normalize",
        "deduxit seq normalize '~(a -> b /\\ c)'",
        "transformations",
    ),
    (
        "seq json",
        "deduxit seq json linear 'A |- A'",
        "output-formats",
    ),
    (
        "seq json ordinary",
        "deduxit seq json ordinary 'a |- a'",
        "output-formats",
    ),
    (
        "seq json linear",
        "deduxit seq json linear 'A |- A'",
        "output-formats",
    ),
    (
        "seq json modal",
        "deduxit seq json modal '[]p |- p'",
        "output-formats",
    ),
    (
        "seq fragment",
        "deduxit seq fragment 'A & B |- 1'",
        "output-formats",
    ),
    ("term", "deduxit term check 'λf:a -> b. λx:a. f x'", "terms"),
    (
        "term check",
        "deduxit term check 'λf:a -> b. λx:a. f x'",
        "terms",
    ),
    (
        "term reduce",
        "deduxit term reduce '(λf. λx. f (f x)) (λy. y)'",
        "terms",
    ),
    (
        "term infer",
        "deduxit term infer 'λx. λy. λz. x z (y z)'",
        "terms",
    ),
    (
        "term inhabit",
        "deduxit term inhabit 'a /\\ b -> b /\\ a'",
        "terms",
    ),
    (
        "term enumerate",
        "deduxit term enumerate 'a -> a -> a'",
        "terms",
    ),
    (
        "workspace",
        "deduxit workspace new peirce.json '|- ((a -> b) -> a) -> a' --logic classical",
        "workspace",
    ),
    (
        "workspace new",
        "deduxit workspace new lem.json '|- a \\/ ~a' --logic classical",
        "workspace",
    ),
    (
        "workspace add",
        "deduxit workspace add lem.json '|- a -> a' --logic classical",
        "workspace",
    ),
    (
        "workspace apply",
        "deduxit workspace apply lem.json 0 ordinary.decide",
        "workspace",
    ),
    (
        "workspace set",
        "deduxit workspace set lem.json 0 '|- a -> b \\/ ~b'",
        "workspace",
    ),
    (
        "workspace run",
        "deduxit workspace run lem.json",
        "workspace",
    ),
    (
        "workspace remove",
        "deduxit workspace remove lem.json 1",
        "workspace",
    ),
    (
        "workspace undo",
        "deduxit workspace undo lem.json",
        "workspace",
    ),
    (
        "workspace redo",
        "deduxit workspace redo lem.json",
        "workspace",
    ),
    (
        "workspace log",
        "deduxit workspace log lem.json",
        "workspace",
    ),
    (
        "workspace show",
        "deduxit workspace show lem.json",
        "workspace",
    ),
    (
        "workspace check",
        "deduxit workspace check lem.json",
        "workspace",
    ),
    (
        "workspace operations",
        "deduxit workspace operations ordinary.outcome",
        "workspace",
    ),
    (
        "completions",
        "mkdir -p ~/.local/share/bash-completion/completions; deduxit completions bash > ~/.local/share/bash-completion/completions/deduxit",
        "installation",
    ),
    ("man", "deduxit man ~/.local/share/man/man1", "installation"),
];

/// Returns the command's definition as the user meets it: the headings
/// of every command in [`ORDER`], and each command's help ending with its
/// example and its chapter.
pub(crate) fn command() -> clap::Command {
    arranged(Cli::command(), "")
}

/// Returns `command`, named by `path`, and its subcommands arranged.
fn arranged(mut command: clap::Command, path: &str) -> clap::Command {
    // clap shows the headings in the order of each one's first argument,
    // hidden ones included, and `mut_arg` moves an argument to the end:
    // moving them heading by heading leaves the headings in that order.
    // Within a heading the flags keep their order, which clap fixed when
    // each was added.
    let mut headed: Vec<(usize, String)> = command
        .get_arguments()
        .filter_map(|arg| {
            let rank = ORDER
                .iter()
                .position(|&heading| arg.get_help_heading() == Some(heading))?;
            Some((rank, arg.get_id().as_str().to_owned()))
        })
        .collect();
    headed.sort_by_key(|&(rank, _)| rank);
    for (_, id) in headed {
        command = command.mut_arg(id, |arg| arg);
    }
    command = ended(command, path);
    // `mut_subcommand` moves a subcommand to the end too, so taking each in
    // turn keeps their order.
    let names: Vec<String> = command
        .get_subcommands()
        .map(|sub| sub.get_name().to_owned())
        .collect();
    for name in names {
        let inner = if path.is_empty() {
            name.clone()
        } else {
            format!("{path} {name}")
        };
        command = command.mut_subcommand(&name, |sub| arranged(sub, &inner));
    }
    command
}

/// Returns `command` with its example and its chapter after the rest of
/// its help, in both `-h` and `--help`.
fn ended(command: clap::Command, path: &str) -> clap::Command {
    let Some(&(_, example, chapter)) = PAGES.iter().find(|(named, ..)| *named == path) else {
        return command;
    };
    let header = command.get_styles().get_header();
    let end = format!(
        "{header}Example:{header:#}\n  {example}\n\n{header}Manual:{header:#}\n  {MANUAL}{chapter}.html"
    );
    let joined = |before: Option<&StyledStr>| match before.map(StyledStr::to_string) {
        Some(before) if !before.is_empty() => format!("{before}\n\n{end}"),
        _ => end.clone(),
    };
    let short = joined(command.get_after_help());
    // A long text of its own makes `-h` say that `--help` shows more, so
    // only a command that had one gets one.
    match command.get_after_long_help() {
        Some(long) => {
            let long = joined(Some(long));
            command.after_help(short).after_long_help(long)
        }
        None => command.after_help(short),
    }
}

#[cfg(test)]
mod tests {
    use super::{PAGES, command};
    use std::path::Path;

    /// Every command a user can call has its example and chapter, and
    /// every chapter is a page of the manual.
    #[test]
    fn every_command_has_an_example_and_a_chapter() {
        let mut stack = vec![(String::new(), command())];
        while let Some((path, command)) = stack.pop() {
            assert!(
                PAGES.iter().any(|(named, ..)| *named == path),
                "`deduxit {path}` has no example"
            );
            for sub in command.get_subcommands() {
                if sub.is_hide_set() || sub.get_name() == "help" {
                    continue;
                }
                let inner = format!("{path} {}", sub.get_name());
                stack.push((inner.trim_start().to_owned(), sub.clone()));
            }
        }
        let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/src");
        for (path, example, chapter) in PAGES {
            assert!(
                docs.join(format!("{chapter}.md")).is_file(),
                "`deduxit {path}` names the chapter {chapter}, which the manual lacks"
            );
            assert!(
                example.contains(format!("deduxit {path}").trim_end()),
                "the example of `deduxit {path}` does not call it: {example}"
            );
        }
    }
}
