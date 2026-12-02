// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

use crate::argument_parsing::{Format, InteractArgs};
use crate::limit::{Deadline, Notice};
use crate::prove::{Ended, describe, notice_line, on_large_stack, searched, stopped, verdict_line};
use crate::settings::{Given, Threads, time_limit};
use crate::show::{Rendered, Show, Shown, bytes_text, derivation, render};
use crate::{Status, catch_interrupt, clear_interrupt, interrupted, io, style};
use anyhow::{Context, Result, bail};
use clap::ValueEnum;
use deduxit::export::{Styles, latex, svg, typst};
use deduxit::linear::{Goal, Needs, Options, Outcome, Verdict};
use deduxit::session::GoalId;
use deduxit::view::ViewOptions;
use deduxit::{
    Error, Limits, Refusal,
    linear::{
        CutFormula, InputOptions, Interactive, Mode, Named, Position, Reading, Rule, Step,
        StepError,
    },
};
use std::fmt::Write as _;
use std::io::{IsTerminal, Write};
use std::path::Path;
use std::time::{Duration, Instant};

mod ordinary;
/// `interact --calculus`: a session in a calculus given as data.
mod rules;

/// The commands, as `help` prints them.
const HELP: &str = "\
goals               the open goals, with the positions of their formulas
rules G P           the rules that act on formula P of goal G
apply G P RULE [P…] apply a rule; further positions go to the left premise of a ⊗ or Mix
apply G P RULE [T]  ∃R or ∀L (∃ one-sided) with the witness T, a term of the sequent's
                    symbols and the eigenvariables a, b, … the goal shows; without T
                    the witness is left open, $1, $2, …, for an axiom or close to fill
cut G C [P…]        cut goal G on the formula C, written as the mode writes formulas (quote
                    it if it has blanks): the positions P go to the first premise, which
                    proves C, the others to the second, which uses it
undo                retract the last step, with the invertible steps that followed it
invertible on|off   apply every invertible rule by itself, at once to every open goal and
                    then to the goals each step opens, or stop doing so
close [G]           let the search close goal G, or every open goal
show [--FORMAT] [FILE]
                    the derivation so far, open goals included, printed or written to FILE:
                    as text, or --latex, --typst, --svg, --png or --pdf (these two need a
                    FILE); with a FILE and no format, the one its extension names
proof [--FORMAT] [FILE]
                    check the finished proof and print it or write it to FILE: as text,
                    or --json, --latex, --typst, --svg, --png, --pdf, or --rocq for a
                    certificate (--png and --pdf need a FILE);
                    with a FILE and no format, the one its extension names, else JSON
lambda              the finished proof's lambda-term, as its typing judgement (prove's
                    --lambda); an open goal or a classical proof says why it has none
save FILE           write the session as JSON
load FILE           resume a session written by save
help                this list
quit                end the session";

/// Runs `interact`: starts or resumes a session, then reads commands from
/// standard input until `quit` or the end of input, on a thread whose stack
/// fits the recursion limit.
///
/// # Errors
///
/// A sequent or a saved session that cannot be read or has no session,
/// or a terminal on standard input; a command's error is its output and
/// the session goes on.
pub(crate) fn interact(args: &InteractArgs, given: &Given) -> Result<Status> {
    let settings = args.settings(given)?;
    let ran = session(args, settings, Input::Stdin)?;
    Ok(if ran.finished {
        Status::Yes
    } else {
        Status::No
    })
}

/// Where a session's commands come from.
pub(crate) enum Input {
    /// Standard input, each command's output printed.
    Stdin,
    /// The lines of an answer to grade: their output is dropped, and the
    /// commands that search or read or write a file are refused, so that
    /// every step is the answer's own.
    Script(String),
}

/// How a session ended.
#[derive(Debug, Default)]
pub(crate) struct Ran {
    /// Whether the proof is finished and checks.
    pub(crate) finished: bool,
    /// The commands run.
    pub(crate) commands: usize,
    /// The first command of a script that failed or was refused: its line,
    /// from 1, and why.
    pub(crate) failed: Option<(usize, String)>,
}

/// Starts or resumes the session `args` describe under `settings` and
/// runs the commands of `input` on it, on a thread whose stack fits the
/// recursion limit.
///
/// # Errors
///
/// As [`interact`].
pub(crate) fn session(
    args: &InteractArgs,
    settings: deduxit::Settings,
    input: Input,
) -> Result<Ran> {
    let saved = match &args.state {
        Some(path) => Some(load(path, &settings.limits)?),
        None => None,
    };
    // `--state` conflicts with `--logic`, so a session is saved or has a
    // logic, never both.
    if args.logic.logic.is_some() {
        return ordinary::interact(args, settings, None, input);
    }
    if args.calculus.is_some() && saved.is_none() {
        return rules::interact(args, settings, None, input);
    }
    let state = match saved {
        Some(Saved::Linear(state)) => *state,
        Some(Saved::Ordinary(state)) => {
            return ordinary::interact(args, settings, Some(*state), input);
        }
        Some(Saved::Rules(state)) => return rules::interact(args, settings, Some(*state), input),
        None => {
            no_standard_input(args)?;
            let sequent =
                args.input
                    .sequent(&settings.limits, &settings.linear.input, args.mode.mode())?;
            Interactive::within(
                &sequent,
                args.input.mode(args.mode.mode()),
                &settings.limits,
            )
            .map_err(|e| describe(e, &sequent))?
        }
    };
    let limits = settings.limits;
    let threads = Threads::of(&settings);
    catch_interrupt();
    let stack_size = limits.stack_bytes();
    let styles = style::read(&settings.export, &args.style, Some(&args.rocq), None, false)?;
    let mut session = Session {
        styles,
        lambda: settings.lambda,
        state,
        deepens: settings.linear.search.copies.is_none(),
        timeout: time_limit(&settings),
        options: settings.linear.search,
        view: ViewOptions::default(),
        input: settings.linear.input,
        limits,
        threads,
        invertible: false,
        groups: Vec::new(),
    };
    let invertible = settings.session.invertible;
    on_large_stack(stack_size, move || {
        let first = if invertible {
            invert_all(&mut session)
        } else {
            None
        };
        run(
            &mut session,
            first.map(|taken| format!("applied {taken}")),
            input,
        )
    })?
}

/// A session's commands, as the loop of [`run`] hands them over.
trait Commands {
    /// Runs one command, its words as [`words`] split them, and returns
    /// what to print.
    fn command(&mut self, words: &[&str]) -> Result<String>;
    /// Returns whether the proof is finished and checks.
    fn finished(&self) -> bool;
}

/// What the commands the linear and the ordinary session share ask of a
/// session: its steps, its goals, its invertible rules and the steps
/// `undo` takes back together.
trait Driven {
    /// A goal of the session.
    type Goal: Copy;
    /// Whether the invertible rules clear a stop that ended an earlier
    /// command before they run: the ordinary session's do, the linear
    /// session's run under it.
    const CLEARS_STOP: bool;
    /// Returns how many steps the session has taken.
    fn steps(&self) -> usize;
    /// Takes the last step back, and returns the goal it reopened.
    fn undo_step(&mut self) -> Option<Self::Goal>;
    /// Returns the open goals, in order.
    fn open_goals(&self) -> Vec<Self::Goal>;
    /// Returns whether no goal is open.
    fn is_finished(&self) -> bool;
    /// Returns `goal G: ` and the goal's sequent.
    fn goal_line(&self, goal: Self::Goal) -> String;
    /// Applies the invertible rules to every open goal until Ctrl-C, and
    /// returns the steps taken and the refusal that ended the run.
    fn invert_every(&mut self) -> (usize, Option<deduxit::Refusal>);
    /// Applies the invertible rules to one goal until Ctrl-C, and returns
    /// the steps taken, the goals left open and the refusal that ended it.
    ///
    /// # Errors
    ///
    /// A goal the session does not have.
    fn invert_goal(
        &mut self,
        goal: Self::Goal,
    ) -> Result<(usize, Vec<Self::Goal>, Option<deduxit::Refusal>)>;
    /// Returns whether the invertible rules apply after each step.
    fn invertible(&self) -> bool;
    /// Sets whether the invertible rules apply after each step.
    fn set_invertible(&mut self, on: bool);
    /// The runs of steps `undo` takes back together, each the steps before
    /// and after it.
    fn groups(&mut self) -> &mut Vec<(usize, usize)>;
}

/// Runs `undo`: takes back the last step, or the last run of invertible
/// steps with the step that set it off, and says which goal it reopened.
fn undo<S: Driven>(session: &mut S) -> String {
    let steps = session.steps();
    let back = match session.groups().last() {
        Some(&(before, after)) if after == steps => {
            session.groups().pop();
            steps - before
        }
        _ => 1,
    };
    let mut reopened = None;
    for _ in 0..back {
        reopened = session.undo_step().or(reopened);
    }
    match reopened {
        Some(goal) if back > 1 => {
            format!(
                "retracted {back} steps\nreopened {}",
                session.goal_line(goal)
            )
        }
        Some(goal) => format!("reopened {}", session.goal_line(goal)),
        None => "nothing to undo".to_owned(),
    }
}

/// Runs `invertible on|off`: on applies the rules to every open goal
/// first and lists the goals.
///
/// # Errors
///
/// Words other than `on` and `off`.
fn invertible<S: Driven>(session: &mut S, rest: &[&str]) -> Result<String> {
    Ok(match rest {
        ["on"] => {
            let then = invert_all(session);
            let goals = goals(session);
            match then {
                Some(then) => format!("invertible rules on; then {then}\n{goals}"),
                None => format!("invertible rules on\n{goals}"),
            }
        }
        ["off"] => {
            session.set_invertible(false);
            "invertible rules off".to_owned()
        }
        _ => bail!("invertible on|off: say which"),
    })
}

/// Turns the invertible rules on and applies them to every open goal, as
/// one step for `undo`, and says how many steps that took. Ctrl-C ends a
/// long run, the steps taken standing; in the ordinary session a stop that
/// ended an earlier command does not end this one ([`Driven::CLEARS_STOP`]).
fn invert_all<S: Driven>(session: &mut S) -> Option<String> {
    session.set_invertible(true);
    let before = session.steps();
    if S::CLEARS_STOP {
        clear_interrupt();
    }
    let (steps, refused) = session.invert_every();
    if steps > 0 {
        let after = session.steps();
        session.groups().push((before, after));
    }
    inverted_line(steps, refused.as_ref())
}

/// Lists the open goals, or says that none is.
fn goals<S: Driven>(session: &S) -> String {
    let goals = session.open_goals();
    if goals.is_empty() {
        return "no goal is open: `proof` checks the proof".to_owned();
    }
    goals
        .iter()
        .map(|&g| session.goal_line(g))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Returns what a step that opened `opened` prints, the session's steps
/// having been `before` steps: with the invertible rules on, after applying
/// them to the goals it opened, as one step for `undo`.
///
/// # Errors
///
/// A goal the session does not have.
fn stepped<S: Driven>(session: &mut S, before: usize, opened: Vec<S::Goal>) -> Result<String> {
    if !session.invertible() {
        return Ok(opened_line(session, &opened));
    }
    let (mut steps, mut open, mut refused) = (0, Vec::new(), None);
    if S::CLEARS_STOP {
        clear_interrupt();
    }
    for goal in opened {
        let (taken, left, ended) = session.invert_goal(goal)?;
        steps += taken;
        open.extend(left);
        refused = refused.or(ended);
    }
    let after = session.steps();
    session.groups().push((before, after));
    let then = inverted_line(steps, refused.as_ref());
    let then = then.map(|t| format!("then {t}\n")).unwrap_or_default();
    Ok(format!("{then}{}", opened_line(session, &open)))
}

/// Lists goals just opened, or says that the step closed its goal.
fn opened_line<S: Driven>(session: &S, goals: &[S::Goal]) -> String {
    if goals.is_empty() {
        return if session.is_finished() {
            "closed; no goal is open: `proof` checks the proof".to_owned()
        } else {
            "closed".to_owned()
        };
    }
    goals
        .iter()
        .map(|&g| format!("opened {}", session.goal_line(g)))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Returns the goal number a word gives, or the answer every session
/// gives to a missing word or one that is no number.
fn goal_number(word: Option<&&str>) -> Result<u32> {
    let word = word.context("which goal? see `goals`")?;
    // Rust's parse error says nothing a user can act on.
    word.parse().map_err(|_| {
        anyhow::anyhow!("{word:?} is not a goal: a goal is a number, and `goals` lists them")
    })
}

/// The answer to `rules` where no rule applies.
const NO_RULE: &str = "no rule applies there";

/// Returns the answer to a command no session has.
fn unknown_command(command: &str) -> anyhow::Error {
    anyhow::anyhow!("unknown command {command:?}; `help` lists the commands")
}

/// Returns the answer to `load` of a file that holds another kind of
/// session than the one running, naming the kind it holds.
fn another_kind(path: &str, saved: &Saved) -> anyhow::Error {
    let kind = match saved {
        Saved::Linear(_) => "linear logic",
        Saved::Ordinary(_) => "LK or LJ",
        Saved::Rules(_) => "a calculus given as data",
    };
    anyhow::anyhow!(
        "{path} holds a session of {kind}; `load` resumes one of this kind, and `deduxit \
         interact --state {path}` starts that one"
    )
}

/// Returns the answer to `load` of a file that holds a session of the
/// same kind but of another question: `what` names what differs.
fn another_question(path: &str, what: &str) -> anyhow::Error {
    anyhow::anyhow!(
        "{path} holds a session of another {what}; `load` resumes a session of this one, and \
         `deduxit interact --state {path}` starts that one"
    )
}

/// Runs `save FILE`: writes the session's document.
///
/// # Errors
///
/// Not one file named, an output that cannot be made.
fn save(state: &impl serde::Serialize, rest: &[&str]) -> Result<String> {
    let [path] = rest else {
        bail!("save where? give one file, in quotes if its name has blanks");
    };
    io::write(Some(Path::new(path)), &serde_json::to_string(state)?)?;
    Ok(format!("session written to {path}"))
}

/// Runs the commands of `input` until `quit` or their end, and returns
/// how the session ended. From standard input it prints `first`, if
/// given, and each command's output; a script's output is dropped.
fn run(session: &mut impl Commands, first: Option<String>, input: Input) -> Result<Ran> {
    let mut ran = match input {
        Input::Stdin => from_stdin(session, first)?,
        Input::Script(text) => script(session, &text),
    };
    ran.finished = session.finished();
    Ok(ran)
}

/// The line a session at a terminal starts with, after its goals: what
/// lists the commands and how to leave.
const HOW_TO_LEAVE: &str = "type `help` for the commands, and `quit` to end";

/// Returns what a session at a terminal shows before its first prompt:
/// the goals it starts from and [`HOW_TO_LEAVE`]. A pipe or a script gets
/// none of it, so that its output is its commands' alone.
fn greeting(session: &mut impl Commands) -> String {
    let goals = session
        .command(&["goals"])
        .unwrap_or_else(|e| format!("error: {e:#}"));
    format!("{goals}\n{HOW_TO_LEAVE}")
}

/// Prints `first` if given, then reads and runs commands from standard
/// input until `quit` or the end of input; at a terminal it shows the
/// goals and how to leave first ([`greeting`]).
fn from_stdin(session: &mut impl Commands, first: Option<String>) -> Result<Ran> {
    let stdin = std::io::stdin();
    let prompt = stdin.is_terminal();
    let mut stdout = io::Stdout::lock();
    if let Some(first) = first {
        writeln!(stdout, "{first}")?;
    }
    if prompt {
        writeln!(stdout, "{}", greeting(session))?;
    }
    let mut input = stdin.lock();
    let mut ran = Ran::default();
    // A reader that closed the pipe ends the session as the end of its
    // input does.
    while !io::closed() {
        if prompt {
            write!(stdout, "> ")?;
            stdout.flush()?;
        }
        let Some(line) = io::line(&mut input).context("cannot read standard input")? else {
            break;
        };
        let text = match words(&line) {
            Ok(words) if words.first().is_some_and(|w| w == "quit") => break,
            Ok(words) => {
                let words: Vec<&str> = words.iter().map(String::as_str).collect();
                ran.commands += 1;
                session
                    .command(&words)
                    .unwrap_or_else(|e| format!("error: {e:#}"))
            }
            Err(e) => format!("error: {e:#}"),
        };
        if !text.is_empty() {
            writeln!(stdout, "{text}")?;
        }
    }
    Ok(ran)
}

/// The commands of a script that only show the session: an answer may
/// hold them, and they are passed over.
const SHOWING: [&str; 6] = ["help", "goals", "rules", "show", "proof", "lambda"];

/// The commands a script may not hold: a search, the invertible rules
/// applied by themselves, and files.
const BARRED: [&str; 4] = ["close", "invertible", "save", "load"];

/// Runs a script's lines, an answer to grade, until `quit` or their end:
/// blank lines, `#` comments and the fences of a Markdown code block are
/// passed over, and so are the commands that only show the session.
/// Records the first command that fails or is barred, and goes on.
fn script(session: &mut impl Commands, text: &str) -> Ran {
    let mut ran = Ran::default();
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("```") {
            continue;
        }
        let failed = match words(line) {
            Ok(words) if words.first().is_some_and(|w| w == "quit") => break,
            Ok(words) => {
                let words: Vec<&str> = words.iter().map(String::as_str).collect();
                let command = words.first().copied().unwrap_or_default();
                if SHOWING.contains(&command) {
                    continue;
                }
                if BARRED.contains(&command) {
                    Some(format!(
                        "`{command}` is not part of an answer: every step must be the answer's \
                         own, and an answer reads and writes no file"
                    ))
                } else {
                    ran.commands += 1;
                    session.command(&words).err().map(|e| format!("{e:#}"))
                }
            }
            Err(e) => Some(format!("{e:#}")),
        };
        if let (Some(why), None) = (failed, &ran.failed) {
            ran.failed = Some((index + 1, why));
        }
        if interrupted() {
            break;
        }
    }
    ran
}

/// Refuses a session whose sequent would come from standard input, which
/// carries the commands: the sequent is an argument or a file.
fn no_standard_input(args: &InteractArgs) -> Result<()> {
    let stdin = args.input.file.iter().any(|f| f.as_os_str() == "-");
    if stdin || (args.input.sequent.is_none() && args.input.file.is_empty()) {
        bail!(
            "no sequent given: pass it as an argument or with --file, since standard input carries the commands"
        );
    }
    Ok(())
}

/// What a target's `write` makes of a derivation, as a string.
fn written(write: impl FnOnce(&mut String) -> Result<(), deduxit::Error>) -> Result<String> {
    let mut out = String::new();
    write(&mut out)?;
    Ok(out)
}

/// Splits a command line into its words as a shell does: at blanks, but
/// not within single or double quotes, and a backslash outside single
/// quotes takes the next character as it is.
///
/// # Errors
///
/// A quote left open, or a backslash at the end of the line.
fn words(line: &str) -> Result<Vec<String>> {
    let (mut words, mut word, mut quote, mut started) = (Vec::new(), String::new(), None, false);
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (None | Some('"'), '\\') => {
                word.push(chars.next().context("a backslash ends the line")?);
                started = true;
            }
            (Some(_), c) => word.push(c),
            (None, '\'' | '"') => {
                quote = Some(c);
                started = true;
            }
            (None, c) if c.is_whitespace() => {
                if started {
                    words.push(std::mem::take(&mut word));
                    started = false;
                }
            }
            (None, c) => {
                word.push(c);
                started = true;
            }
        }
    }
    if let Some(q) = quote {
        bail!("the quote {q} is not closed");
    }
    if started {
        words.push(word);
    }
    Ok(words)
}

/// A session read from a file: of linear logic, or of LK or LJ.
enum Saved {
    /// A session of linear logic.
    Linear(Box<Interactive>),
    /// A session of LK or LJ.
    Ordinary(Box<deduxit::ordinary::Interactive>),
    /// A session in a calculus given as data.
    Rules(Box<deduxit::rules::Interactive>),
}

/// Reads a session from a JSON file, its sequent within
/// `limits.occurrences` and its first-order terms within `limits.terms`:
/// a session of LK or LJ when the document names a logic, else one of
/// linear logic.
fn load(path: &Path, limits: &Limits) -> Result<Saved> {
    /// The key a session of LK or LJ has and a linear one lacks.
    #[derive(serde::Deserialize)]
    struct Probe {
        /// The session's logic.
        logic: Option<serde::de::IgnoredAny>,
        /// The rule file of a session in a calculus given as data.
        calculus: Option<serde::de::IgnoredAny>,
    }
    let text = io::read(Some(path), "session", limits.memory_bytes)?;
    let mut document = serde_json::Deserializer::from_str(&text);
    let not = || format!("{} is not a saved session", path.display());
    let probe = serde_json::from_str::<Probe>(&text).ok();
    let ordinary = probe.as_ref().is_some_and(|probe| probe.logic.is_some());
    let rules = probe.as_ref().is_some_and(|probe| probe.calculus.is_some());
    let read = if rules {
        deduxit::wire::upgrade::<deduxit::rules::Interactive, _>(&mut document, limits)
            .map(|session| Saved::Rules(Box::new(session)))
    } else if ordinary {
        deduxit::wire::upgrade::<deduxit::ordinary::Interactive, _>(&mut document, limits)
            .map(|session| Saved::Ordinary(Box::new(session)))
    } else {
        deduxit::wire::upgrade::<Interactive, _>(&mut document, limits)
            .map(|session| Saved::Linear(Box::new(session)))
    };
    match read {
        Ok(session) => {
            document.end().with_context(not)?;
            Ok(session)
        }
        Err(e) if e.kind() == deduxit::ErrorKind::Limit => {
            let flag = crate::settings::raise(
                e.setting(),
                &[
                    "limits.terms",
                    "limits.occurrences",
                    "limits.memory_bytes",
                    "limits.work",
                ],
            );
            bail!("{e}{flag}")
        }
        Err(e) => Err(anyhow::Error::from(e).context(not())),
    }
}

/// A running session: the state, the search settings and the styles of
/// the outputs.
struct Session {
    /// How `show` and `proof` write each format.
    styles: Styles,
    /// How `lambda` prints the proof's lambda-term.
    lambda: deduxit::lambda::Options,
    /// The proof in progress.
    state: Interactive,
    /// The search settings of `close`.
    options: Options,
    /// How the derivation `close` grafts is shown.
    view: ViewOptions,
    /// How a cut formula's text is read.
    input: InputOptions,
    /// The bounds of a `close`'s search and of the derivation it grafts.
    limits: Limits,
    /// How long a `close` may take.
    timeout: Option<Duration>,
    /// The threads of a `close`, and how long one searches alone.
    threads: Threads,
    /// Whether a `close` deepens the copy bound without a bound.
    deepens: bool,
    /// Whether every invertible rule is applied to the goals each step
    /// opens.
    invertible: bool,
    /// The steps `undo` retracts together, each a step with the invertible
    /// steps after it or the invertible steps on every goal, by the
    /// session's count of steps before and after them; a step outside
    /// them is retracted alone.
    groups: Vec<(usize, usize)>,
}

impl Commands for Session {
    fn command(&mut self, words: &[&str]) -> Result<String> {
        self.answer(words)
    }

    fn finished(&self) -> bool {
        self.state.is_finished() && self.state.finished(&self.limits, |_| false).is_ok()
    }
}

impl Driven for Session {
    type Goal = GoalId;
    const CLEARS_STOP: bool = false;
    fn steps(&self) -> usize {
        self.state.steps()
    }
    fn undo_step(&mut self) -> Option<GoalId> {
        self.state.undo()
    }
    fn open_goals(&self) -> Vec<GoalId> {
        self.state.goals().collect()
    }
    fn is_finished(&self) -> bool {
        self.state.is_finished()
    }
    fn goal_line(&self, goal: GoalId) -> String {
        Self::goal_line(self, goal)
    }
    fn invert_every(&mut self) -> (usize, Option<deduxit::Refusal>) {
        let inverted = self
            .state
            .invert_all_within(&self.limits, |_| interrupted());
        (inverted.steps, inverted.finished.err())
    }
    fn invert_goal(
        &mut self,
        goal: GoalId,
    ) -> Result<(usize, Vec<GoalId>, Option<deduxit::Refusal>)> {
        let inverted = self
            .state
            .invert_within(goal, &self.limits, |_| interrupted())?;
        Ok((inverted.steps, inverted.open, inverted.finished.err()))
    }
    fn invertible(&self) -> bool {
        self.invertible
    }
    fn set_invertible(&mut self, on: bool) {
        self.invertible = on;
    }
    fn groups(&mut self) -> &mut Vec<(usize, usize)> {
        &mut self.groups
    }
}

impl Session {
    /// Runs one command and returns what to print.
    fn answer(&mut self, words: &[&str]) -> Result<String> {
        let (command, rest) = words.split_first().map_or(("", &[][..]), |(c, r)| (*c, r));
        // Rust's parse error says nothing a user can act on.
        let read_position = |word: &str| -> Result<usize> {
            word.parse().map_err(|_| {
                anyhow::anyhow!(
                    "{word:?} is not a position: a position is a number, and `goals` lists them"
                )
            })
        };
        let positions = |from: usize| -> Result<Vec<usize>> {
            rest.get(from..)
                .unwrap_or(&[])
                .iter()
                .map(|w| read_position(w))
                .collect()
        };
        let goal = |i: usize| -> Result<GoalId> { Ok(GoalId::new(goal_number(rest.get(i))?)) };
        let position = |i: usize| -> Result<usize> {
            read_position(rest.get(i).context("which formula? see `goals`")?)
        };
        Ok(match command {
            "" => String::new(),
            "help" => HELP.to_owned(),
            "goals" => goals(self),
            "rules" => {
                let rules = self.state.rules(goal(0)?, position(1)?)?;
                if rules.is_empty() {
                    NO_RULE.to_owned()
                } else {
                    rules
                        .iter()
                        .map(|r| match r.needs {
                            Needs::Split => format!("{} (with a split)", r.rule),
                            Needs::Witness => format!("{} (with a witness or none)", r.rule),
                            _ => r.rule.to_string(),
                        })
                        .collect::<Vec<_>>()
                        .join("  ")
                }
            }
            "apply" => {
                let (goal, position) = (goal(0)?, position(1)?);
                let word = rest.get(2).context("which rule? see `rules`")?;
                let rule: Named = word.parse().map_err(|error| match error {
                    Error::UnknownName { .. } => anyhow::anyhow!(
                        "{}",
                        unknown_rule(
                            word,
                            &linear_rules(self.state.mode(), self.state.forest().has_binders()),
                            LINEAR_ASCII
                        )
                    ),
                    error => error.into(),
                })?;
                let step = if rule.rule == Rule::Exists {
                    let step = Step::new(position, rule);
                    match rest.get(3..).filter(|words| !words.is_empty()) {
                        Some(words) => step.with_witness(self.state.witness(&words.join(" "))?),
                        None => step,
                    }
                } else {
                    Step::new(position, rule).left(&positions(3)?)
                };
                // The counts tell a split that cannot be closed before it
                // is made, within the session's bounds and until Ctrl-C; a
                // step the test refuses is left for `apply` to refuse.
                let splits = matches!(step.rule.rule, Rule::Tensor | Rule::Mix);
                let lost = splits
                    && matches!(
                        self.state
                            .split_passes_within(goal, &step, &self.limits, |_| interrupted()),
                        Ok(false)
                    );
                let before = self.state.steps();
                let opened = self.state.apply(goal, &step).map_err(|error| {
                    // The refusal names the formula; the command adds the
                    // command that helps.
                    if matches!(error, StepError::Rule { .. }) {
                        anyhow::anyhow!(
                            "{error}; `rules {} {position}` lists the rules that do",
                            goal.get()
                        )
                    } else {
                        error.into()
                    }
                })?;
                let mut text = stepped(self, before, opened)?;
                if lost {
                    text.push_str(
                        "\nwarning: one premise has no proof, so this split cannot be closed; \
                         `undo` takes it back",
                    );
                }
                text
            }
            "cut" => {
                let goal = goal(0)?;
                let text = rest
                    .get(1)
                    .context("which cut formula? quote it if it has blanks")?;
                let formula =
                    CutFormula::parse_within(text, self.state.mode(), &self.input, &self.limits)
                        .context("cannot read the cut formula")?;
                // A formula with blanks, unquoted, leaves its second word
                // where a position is read: where the words after it make
                // a longer formula with it, that is the one meant.
                let positions = positions(2).map_err(|error| {
                    let meant = (3..=rest.len()).rev().find_map(|end| {
                        let words = rest[1..end].join(" ");
                        CutFormula::parse_within(
                            &words,
                            self.state.mode(),
                            &self.input,
                            &self.limits,
                        )
                        .is_ok()
                        .then_some(words)
                    });
                    match meant {
                        Some(words) => error.context(format!(
                            "quote a cut formula that has blanks: cut {} \"{words}\" …",
                            rest[0]
                        )),
                        None => error,
                    }
                })?;
                let before = self.state.steps();
                let opened = self.state.cut(goal, &formula, &positions, &self.limits)?;
                stepped(self, before, opened.to_vec())?
            }
            "undo" => undo(self),
            "invertible" => invertible(self, rest)?,
            "close" => {
                let goals = match rest.first() {
                    Some(_) => vec![goal(0)?],
                    None => self.state.goals().collect(),
                };
                let mut text = String::new();
                for goal in goals {
                    let (outcome, ended) = self.close(goal)?;
                    let _ = writeln!(
                        text,
                        "goal {}: {}",
                        goal.get(),
                        verdict_line(&outcome, false, &ended)
                    );
                }
                text.pop();
                if self.state.is_finished() {
                    text.push_str("\nno goal is open: `proof` checks the proof");
                }
                text
            }
            "show" => {
                let (format, path) = show_target(rest)?;
                let derivation = self
                    .state
                    .derivation_within(&self.view, &self.limits, |_| false)?;
                let styles = &self.styles;
                let text = match format {
                    Format::Latex => {
                        written(|out| latex::write(&derivation, &styles.latex, out, |_| false))?
                    }
                    Format::Typst => {
                        written(|out| typst::write(&derivation, &styles.typst, out, |_| false))?
                    }
                    Format::Svg | Format::Png | Format::Pdf => {
                        written(|out| svg::write(&derivation, &styles.svg, out, |_| false))?
                    }
                    _ => written(|out| derivation.write_text(&styles.text, out, |_| false))?,
                };
                so_far(text, format, path, styles, &self.limits)?
            }
            "proof" => {
                let (format, path) = proof_target(rest)?;
                let proof = self.state.finished(&self.limits, |_| false)?;
                let mode = self.state.mode();
                let mut text = String::new();
                if path.is_none() {
                    text = format!("valid proof ({mode})");
                }
                if format == Format::Json {
                    let separator = if text.is_empty() { "" } else { "\n" };
                    text = format!("{text}{separator}{}", serde_json::to_string(&proof)?);
                    return proof_written(Shown::Written, text, path);
                }
                let mut show = Show::session(format, self.view, self.limits, self.styles.clone());
                show.verdict = path.is_none();
                // A Ctrl-C of an earlier `close` must not stop it.
                clear_interrupt();
                let stopped = || "interrupted".to_owned();
                let prefix = (!text.is_empty()).then_some("\n");
                let shown = derivation(
                    &proof,
                    mode,
                    None,
                    &show,
                    interrupted,
                    stopped,
                    prefix,
                    &mut text,
                )?;
                proof_written(shown, text, path)?
            }
            "lambda" => {
                let derivation = self
                    .state
                    .derivation_within(&self.view, &self.limits, |_| false)?;
                lambda_line(
                    &derivation.term(&self.limits, |_| false),
                    &self.lambda,
                    &self.limits,
                )
            }
            "save" => save(&self.state, rest)?,
            "load" => {
                let [path] = rest else {
                    bail!("load what? give one file, in quotes if its name has blanks");
                };
                let state = match load(Path::new(path), &self.limits)? {
                    Saved::Linear(state) => *state,
                    other => return Err(another_kind(path, &other)),
                };
                // The exit status answers for the session's sequent and
                // mode, so a file of another question is refused, as
                // `--state` beside a sequent is.
                // By their JSON forms: a first-order sequent read from JSON
                // numbers its argument lists apart from the parsed one.
                let written = |s: &deduxit::linear::Sequent| serde_json::to_string(s).ok();
                if written(state.sequent()) != written(self.state.sequent()) {
                    return Err(another_question(path, "sequent"));
                }
                if state.mode() != self.state.mode() {
                    bail!(
                        "{path} holds a session in {} mode, this one is in {} mode; \
                         `deduxit interact --state {path}` starts that one",
                        state.mode(),
                        self.state.mode()
                    );
                }
                self.state = state;
                self.groups.clear();
                goals(self)
            }
            _ => return Err(unknown_command(command)),
        })
    }

    /// Runs the search on a goal, on one thread first as `prove` does,
    /// stopped by the time limit or Ctrl-C, and returns its outcome with
    /// how it ended.
    fn close(&mut self, goal: GoalId) -> Result<(Outcome, Ended)> {
        clear_interrupt();
        let start = Instant::now();
        let deadline = Deadline::start(self.timeout, start)?;
        let notice = Notice::start(
            crate::prove::NOTICE_AFTER,
            notice_line(self.timeout, self.deepens),
        );
        let halt = || interrupted() || deadline.passed();
        let closed = if self.state.forest().has_binders() {
            // A goal of instances is searched as a sequent of its own, on
            // one thread, by the session.
            self.state
                .close(goal, &self.options, &self.view, &self.limits, |_| halt())
                .and_then(|closed| {
                    closed
                        .grafted
                        .map(|()| closed.outcome)
                        .map_err(Error::Refused)
                })
        } else {
            let (forest, mode) = (self.state.forest(), self.state.mode());
            let target = Goal::new(forest, self.state.goal(goal)?)?;
            let passed = || deadline.passed();
            let searched = searched(
                target,
                mode,
                &self.options,
                &self.limits,
                self.threads,
                (deadline.limit(), &passed),
            );
            searched.and_then(|outcome| {
                if let Verdict::Proved(proof) = outcome.verdict() {
                    self.state
                        .close_with(goal, proof, &self.view, &self.limits, |_| halt())?;
                }
                Ok(outcome)
            })
        };
        drop(notice);
        let ended = Ended {
            stop: stopped(&deadline),
            elapsed: start.elapsed(),
            after_search: false,
        };
        match closed {
            Ok(outcome) => Ok((outcome, ended)),
            Err(Error::Refused(Refusal::Output {
                estimate_bytes,
                limit_bytes,
                ..
            })) => bail!(
                "the search proved the goal, but the derivation to graft is too large: it is \
                 estimated at {}, over the limit of {}; the goal stays open (--derivation-limit \
                 raises the limit)",
                bytes_text(estimate_bytes),
                bytes_text(limit_bytes)
            ),
            Err(Error::Refused(Refusal::Stopped { .. })) => bail!(
                "the search proved the goal, but its derivation was not grafted before the \
                 time limit or the interrupt; the goal stays open"
            ),
            Err(error) => Err(error.into()),
        }
    }

    /// Returns `goal G: ` and the goal's sequent with the position of every
    /// formula, two-sided in intuitionistic mode, an instance with its
    /// terms.
    fn goal_line(&self, goal: GoalId) -> String {
        let members = self.state.goal(goal).unwrap_or(&[]);
        let sequent: Vec<_> = members.iter().map(|&m| self.state.occurrence(m)).collect();
        let reading = self.state.reading();
        let mut line = format!("goal {}:", goal.get());
        let formula = |i: usize| self.state.formula(members[i]).to_string();
        let side = |o, side| {
            reading
                .as_ref()
                .is_none_or(|r: &Reading| r.position(o) == side)
        };
        let mut first = true;
        for (i, &o) in sequent.iter().enumerate() {
            if side(o, Position::Input) && reading.is_some() {
                let _ = write!(
                    line,
                    "{}{i}: {}",
                    if first { " " } else { ", " },
                    formula(i)
                );
                first = false;
            }
        }
        line.push_str(" ⊢");
        first = true;
        for (i, &o) in sequent.iter().enumerate() {
            if reading.is_none() || side(o, Position::Output) {
                let _ = write!(
                    line,
                    "{}{i}: {}",
                    if first { " " } else { ", " },
                    formula(i)
                );
                first = false;
            }
        }
        line
    }
}

/// The ASCII spellings of the rules of linear logic that have one, each
/// beside the rule's name.
const LINEAR_ASCII: &[(&str, &str)] = &[
    ("⊗", "*"),
    ("⅋", "par"),
    ("⊥", "bot"),
    ("⊕₁", "+1"),
    ("⊕₂", "+2"),
    ("⊤", "top"),
    ("∀", "forall"),
    ("∃", "exists"),
    ("⊸L", "-oL"),
    ("⊸R", "-oR"),
    ("⊗L", "*L"),
    ("⊗R", "*R"),
    ("&L₁", "&L1"),
    ("&L₂", "&L2"),
    ("⊕L", "+L"),
    ("⊕R₁", "+R1"),
    ("⊕R₂", "+R2"),
    ("⊤R", "topR"),
    ("∀R", "forallR"),
    ("∃L", "existsL"),
    ("∃R", "existsR"),
    ("∀L", "forallL"),
    // A session's words take `\` as an escape, so a division's rule is
    // typed with two.
    ("\\L", "\\\\L"),
    ("\\R", "\\\\R"),
];

/// Returns the names of the rules `apply` takes in a session: those of
/// its mode (one-sided classical, two-sided intuitionistic, or the
/// ordered ones' multiplicatives), Mix and weakening where the mode has
/// them, and the quantifiers' where the sequent has a binder.
fn linear_rules(mode: Mode, binders: bool) -> Vec<&'static str> {
    let mut names: Vec<&str> = match (mode.is_ordered(), mode.is_intuitionistic()) {
        (true, true) => vec!["ax", "⊗L", "⊗R", "\\L", "\\R", "/L", "/R"],
        (true, false) => vec!["ax", "⊗", "⅋"],
        (false, true) => vec![
            "ax", "⊸L", "⊸R", "⊗L", "⊗R", "&L₁", "&L₂", "&R", "⊕L", "⊕R₁", "⊕R₂", "1L", "1R", "0L",
            "⊤R", "!L", "!R", "!c", "!w",
        ],
        (false, false) => vec![
            "ax", "⊗", "⅋", "1", "⊥", "&", "⊕₁", "⊕₂", "⊤", "!", "?d", "?c", "?w",
        ],
    };
    if mode.has_mix() {
        names.push("mix");
    }
    if mode.is_affine() {
        names.push("wk");
    }
    if binders {
        if mode.is_intuitionistic() {
            names.extend(["∀R", "∃L", "∃R", "∀L"]);
        } else {
            names.extend(["∀", "∃"]);
        }
    }
    names
}

/// Returns the error for a rule `word` that no rule is called: the rules
/// of the session, `names`, each by its ASCII spelling from `ascii` first
/// where it has one.
fn unknown_rule(word: &str, names: &[&str], ascii: &[(&str, &str)]) -> String {
    let spelled: Vec<String> = names
        .iter()
        .map(|&name| match ascii.iter().find(|&&(n, _)| n == name) {
            Some(&(_, spelling)) => format!("{spelling} ({name})"),
            None => name.to_owned(),
        })
        .collect();
    let (last, rest) = spelled.split_last().expect("a session has rules");
    format!(
        "unknown rule `{word}`; the rules here are {} and {last}",
        rest.join(", ")
    )
}

/// Reads the words after `show`: the format a word with dashes names,
/// else the one the FILE's extension names, else text, and the FILE if
/// given.
///
/// # Errors
///
/// More than a format and a FILE, a format `show` does not write (JSON,
/// Rocq), and a format's name alone as the FILE.
fn show_target<'a>(rest: &[&'a str]) -> Result<(Format, Option<&'a str>)> {
    let (word, path) = match rest {
        [] => (None, None),
        [word] if word.starts_with("--") => (Some(*word), None),
        [path] => (None, Some(file_word(path)?)),
        [word, path] if word.starts_with("--") => (Some(*word), Some(*path)),
        _ => bail!("show [--FORMAT] [FILE]: one format and one file at most"),
    };
    let format = match (word, path) {
        (Some(word), _) => format_of(false, word)?,
        (None, Some(path)) => Format::of_path(Path::new(path)).unwrap_or(Format::Text),
        (None, None) => Format::Text,
    };
    if matches!(format, Format::Json | Format::Rocq) {
        bail!(
            "show writes the derivation so far as --text, --latex, --typst, --svg, --png or \
             --pdf; `save` writes the session, `proof --rocq` a finished proof"
        );
    }
    if format.is_binary() && path.is_none() {
        bail!("a {} needs a FILE to be written to", format.title());
    }
    Ok((format, path))
}

/// Returns what `show` prints: the derivation so far, `text` in `format`
/// (an SVG for PNG and PDF), printed, or rendered and written to `path`.
fn so_far(
    text: String,
    format: Format,
    path: Option<&str>,
    styles: &Styles,
    limits: &Limits,
) -> Result<String> {
    let Some(path) = path else {
        return Ok(text);
    };
    if format.is_binary() {
        // A Ctrl-C of an earlier `close` must not stop it.
        clear_interrupt();
        return Ok(
            match render(text, format, styles, limits.memory_bytes, &interrupted)? {
                Rendered::Bytes(bytes) => {
                    let mut out = io::Output::open(Some(Path::new(path)), true)?;
                    out.stream().write_all(&bytes)?;
                    out.finish()?;
                    format!("derivation so far written to {path}")
                }
                Rendered::Refused(line) => line,
                Rendered::Stopped => "the derivation so far is not written: interrupted".to_owned(),
            },
        );
    }
    let mut out = io::Output::open(Some(Path::new(path)), false)?;
    out.write_str(&text)?;
    out.finish()?;
    Ok(format!("derivation so far written to {path}"))
}

/// Reads the words after `proof`: the format a word with dashes names,
/// else the one the FILE's extension names, else JSON for a FILE and text
/// without one, and the FILE if given.
///
/// # Errors
///
/// More than a format and a FILE, an unknown format, a format's name
/// alone as the FILE, and PNG or PDF without one.
fn proof_target<'a>(rest: &[&'a str]) -> Result<(Format, Option<&'a str>)> {
    let (format, path) = match rest {
        [] => (None, None),
        [word] if word.starts_with("--") => (Some(format_of(true, word)?), None),
        [path] => (None, Some(file_word(path)?)),
        [word, path] if word.starts_with("--") => (Some(format_of(true, word)?), Some(*path)),
        _ => bail!("proof [--FORMAT] [FILE]: one format and one file at most"),
    };
    let format = match (format, path) {
        (Some(format), _) => format,
        (None, Some(path)) => Format::of_path(Path::new(path)).unwrap_or(Format::Json),
        (None, None) => Format::Text,
    };
    if format.is_binary() && path.is_none() {
        bail!("a {} needs a FILE to be written to", format.title());
    }
    Ok((format, path))
}

/// Returns what `proof` prints: `text`, the verdict and what was written
/// of the proof as `shown` says, printed or written to `path`, or the
/// rendered bytes written there.
///
/// # Errors
///
/// A proof left out (a refused certificate, a derivation past its limit)
/// when `path` names a file, which is made only with the proof in it, and
/// a file that cannot be written.
fn proof_written(shown: Shown, mut text: String, path: Option<&str>) -> Result<String> {
    match shown {
        Shown::LeftOut(line) if path.is_some() => bail!("{line}"),
        Shown::LeftOut(line) | Shown::Cut(line) => {
            text.push('\n');
            text.push_str(&line);
        }
        Shown::Rendered(bytes) => {
            let path = path.expect("a binary format has a file");
            let mut out = io::Output::open(Some(Path::new(path)), true)?;
            out.stream().write_all(&bytes)?;
            out.finish()?;
            return Ok(format!("valid proof written to {path}"));
        }
        Shown::Written | Shown::Nothing => {}
    }
    Ok(match path {
        Some(path) => {
            io::write(Some(Path::new(path)), &text)?;
            format!("valid proof written to {path}")
        }
        None => text,
    })
}

/// Returns the word given for `show`'s or `proof`'s FILE, refusing a
/// format's name alone: `show latex` meant `--latex` far more often than
/// a file named `latex`, which `./latex` still names.
fn file_word(word: &str) -> Result<&str> {
    if Format::from_str(word, false).is_ok() {
        bail!("{word} is a format's name: --{word} asks for the format, ./{word} names a file");
    }
    Ok(word)
}

/// Returns the format a word of a session's `show` or `proof` names
/// (`--latex`, a format's name as `--format` takes it); `show` draws the
/// derivation so far, so it has no JSON and no Rocq.
fn format_of(proof: bool, word: &str) -> Result<Format> {
    let format = word
        .strip_prefix("--")
        .and_then(|name| Format::from_str(name, false).ok())
        .filter(|format| proof || !matches!(format, Format::Json | Format::Rocq));
    let names = Format::value_variants()
        .iter()
        .filter(|format| proof || !matches!(format, Format::Json | Format::Rocq))
        .filter_map(|format| Some(format!("--{}", format.to_possible_value()?.get_name())))
        .collect::<Vec<_>>();
    let (last, rest) = names.split_last().expect("there are formats");
    format.ok_or_else(|| {
        let command = if proof { "proof" } else { "show" };
        let more = if proof {
            ""
        } else {
            "; `save` writes the session, `proof --rocq` a finished proof"
        };
        anyhow::anyhow!(
            "{command} {word}? the formats are {} and {last}{more}",
            rest.join(", ")
        )
    })
}

/// Says how many invertible steps were taken (`3 invertible steps`), and
/// why they stopped short if a bound or an interrupt stopped them; `None`
/// for none taken and none refused.
pub(super) fn inverted_line(steps: usize, refused: Option<&Refusal>) -> Option<String> {
    let taken = match steps {
        1 => "1 invertible step".to_owned(),
        n => format!("{n} invertible steps"),
    };
    match refused {
        Some(Refusal::Memory { limit_bytes, .. }) => Some(format!(
            "{taken}, stopped by the memory limit of {} (--memory-limit raises it)",
            bytes_text(*limit_bytes)
        )),
        Some(Refusal::Terms { limit, .. }) => Some(format!(
            "{taken}, stopped by the term limit of {limit} (--term-limit raises it)"
        )),
        Some(Refusal::Stopped { .. }) => Some(format!("{taken}, then interrupted")),
        Some(refusal) => Some(format!("{taken}, stopped: {refusal}")),
        None if steps == 0 => None,
        None => Some(taken),
    }
}

/// Returns what the command `lambda` prints: the term's typing judgement,
/// or why there is none.
fn lambda_line(
    term: &Result<deduxit::lambda::Term, deduxit::Error>,
    options: &deduxit::lambda::Options,
    limits: &Limits,
) -> String {
    let mut text = String::new();
    match term
        .as_ref()
        .map_err(Clone::clone)
        .and_then(|term| term.write_judgement(&mut text, options, limits, |_| false))
    {
        Ok(()) => text,
        Err(deduxit::Error::NoTerm { reason, .. }) => format!("no lambda-term: {reason}"),
        Err(error) => format!("the lambda-term is not written: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A session at a terminal starts with its goals, as `goals` lists
    /// them, and the line that says how to leave.
    #[test]
    fn a_terminal_session_says_where_it_starts_and_how_to_leave() {
        /// A session whose `goals` is one line.
        struct Shown;
        impl Commands for Shown {
            fn command(&mut self, words: &[&str]) -> Result<String> {
                assert_eq!(words, ["goals"]);
                Ok("goal 0: ⊢ 0: ~A, 1: A".to_owned())
            }
            fn finished(&self) -> bool {
                false
            }
        }
        assert_eq!(
            greeting(&mut Shown),
            format!("goal 0: ⊢ 0: ~A, 1: A\n{HOW_TO_LEAVE}")
        );
    }

    /// Every rule a session lists reads back as typed: its ASCII spelling,
    /// or its name where it has none, read through the session's word
    /// splitter, is the rule the library reads from its name. The lists
    /// are the command's, the spellings the library's.
    #[test]
    fn listed_rules_read_back() {
        let typed = |word: &str| words(word).ok().and_then(|w| w.into_iter().next());
        let shown = |name: &str, ascii: &[(&str, &str)]| {
            ascii
                .iter()
                .find(|&&(n, _)| n == name)
                .map_or(name.to_owned(), |&(_, spelling)| spelling.to_owned())
        };
        let linear = |word: &str| word.parse::<Named>().map(|r| format!("{r:?}")).ok();
        let lk = |word: &str| {
            word.parse::<deduxit::ordinary::Rule>()
                .map(|r| format!("{r:?}"))
                .ok()
        };
        let mut names: Vec<&str> = LINEAR_ASCII.iter().map(|&(name, _)| name).collect();
        for mode in [
            Mode::CLASSICAL.with_mix().with_affine(),
            Mode::INTUITIONISTIC.with_affine(),
            Mode::CYCLIC,
            Mode::LAMBEK,
        ] {
            names.extend(linear_rules(mode, true));
        }
        for name in names {
            let as_typed = typed(&shown(name, LINEAR_ASCII)).and_then(|word| linear(&word));
            assert!(linear(name).is_some() && as_typed == linear(name), "{name}");
        }
        let spellings = ordinary::ascii();
        let mut names: Vec<&str> = spellings.iter().map(|&(name, _)| name).collect();
        for &logic in deduxit::ordinary::Logic::ALL {
            names.extend(ordinary::ordinary_rules(logic, true));
        }
        for name in names {
            let as_typed = typed(&shown(name, &spellings)).and_then(|word| lk(&word));
            assert!(lk(name).is_some() && as_typed == lk(name), "{name}");
        }
    }

    /// A format's name alone is no file of `show` or `proof`, whose
    /// format is a word with dashes; a path that only looks like one is.
    #[test]
    fn a_format_s_name_is_no_file() {
        assert!(file_word("latex").is_err());
        assert_eq!(file_word("./latex").unwrap(), "./latex");
        assert_eq!(file_word("proof.tex").unwrap(), "proof.tex");
    }

    /// A command's words are split as a shell splits them: quotes keep
    /// blanks in a word, a backslash takes the next character, and a quote
    /// left open is an error.
    #[test]
    fn words_are_split_as_a_shell_splits_them() {
        assert_eq!(
            words(r#"save "my file.json""#).unwrap(),
            ["save", "my file.json"]
        );
        assert_eq!(
            words(r"  apply 1 0 '?d'  a\ b ''").unwrap(),
            ["apply", "1", "0", "?d", "a b", ""]
        );
        assert!(words("load 'open").is_err());
    }
}
