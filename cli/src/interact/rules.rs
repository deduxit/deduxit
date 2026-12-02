// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! `interact --calculus`: a session of step-by-step proving in a calculus
//! given as data, over `deduxit::rules::Interactive`.

use super::{Commands, Input, Ran, Saved, load, run};
use crate::argument_parsing::Format;
use crate::argument_parsing::InteractArgs;
use crate::io;
use crate::limit::Deadline;
use crate::prove::on_large_stack;
use crate::show::{Rendered, Show, render};
use crate::{catch_interrupt, clear_interrupt, interrupted};
use anyhow::{Context, Result, bail};
use deduxit::Settings;
use deduxit::linear::search::Options;
use deduxit::ordinary::Verdict;
use deduxit::rules::{Apply, Derive, GoalId, Interactive, LineId, Undone};
use deduxit::view::{Layout, ViewOptions};
use std::io::Write as _;
use std::path::Path;
use std::time::{Duration, Instant};

/// The session's commands, as `help` lists them.
const HELP: &str = "\
goals               the open goals, each member numbered across the zones: 0, 1, …,
                    with the lines in force, numbered 1, 2, …
rules G             the rules that apply to goal G, with the members they act on and what
                    each needs given
apply G RULE [N…] [NAME=TEXT…]
                    apply a rule backwards to goal G, acting on members N…; NAME=TEXT
                    gives what the goal leaves open: a formula for a variable, members
                    separated by commas for a context (in quotes if TEXT has blanks)
derive G RULE L… [NAME=TEXT…]
                    apply a rule forwards from lines L… in force at goal G, which adds
                    its conclusion as a new line there; NAME=TEXT gives what the lines
                    leave open. In a sequent calculus (a calculus with contexts) L… are
                    members of goal G, and what the rule derives from them joins them
assume G [L]        close goal G by line L in force, or by the line in force equal to it
close [G]           in a natural deduction calculus deduxit ships (NJ, NK, NM, their
                    variants): let the search decide goal G, or every open goal, and
                    take the proof it finds step by step
undo                retract the last step
show [--FORMAT] [FILE]
                    the derivation so far, open goals included, printed or written to FILE:
                    a line per node, or --latex, --typst, --svg, --png or --pdf (these two
                    need a FILE); with a FILE and no format, the one its extension names
proof [--FORMAT] [FILE]
                    check the finished derivation and print it or write it to FILE: a line
                    per node, or --json, --latex, --typst, --svg, --png, --pdf (these two
                    need a FILE); with a FILE and no format, the one its extension names,
                    else JSON
proof --rocq [FILE] the certificate of a finished derivation in a modal system's labelled
                    calculus (G3S4) for deduxit's Rocq library, printed or written to FILE
save FILE           write the session as JSON
load FILE           resume a session written by save
help                this list
quit                end the session";

/// A session in a calculus given as data, and the bounds it keeps to.
struct Session {
    /// The state.
    state: Interactive,
    /// The bounds of a file read.
    limits: deduxit::Limits,
    /// The options of every format `show` and `proof` write.
    styles: deduxit::export::Styles,
    /// How `show` and `proof` draw: a tree, or a Fitch proof.
    layout: Layout,
    /// The search options of `close`.
    options: Options,
    /// How long a `close` may take.
    timeout: Option<Duration>,
}

/// Runs `interact --calculus` on the sequent and assumptions the
/// arguments give, or on the session `saved` holds: runs the commands of
/// `input` until `quit` or their end, and returns how it ended.
///
/// # Errors
///
/// A calculus or a sequent that cannot be read, or an output that cannot
/// be written.
pub(super) fn interact(
    args: &InteractArgs,
    settings: Settings,
    saved: Option<Interactive>,
    input: Input,
) -> Result<Ran> {
    if args.mode.given() || args.logic.logic.is_some() {
        bail!(
            "a session in a calculus given as data has its calculus's rules: leave out the mode flags and --logic"
        );
    }
    let limits = settings.limits;
    let state = match saved {
        Some(state) => state,
        None => {
            let path = args
                .calculus
                .as_deref()
                .context("--calculus names the calculus")?;
            let calculus = crate::calculus::named(path, &limits)?;
            let Some(goal) = &args.input.sequent else {
                bail!("give the sequent to derive as the argument, or a session with --state");
            };
            let assumptions: Vec<&str> = args.assume.iter().map(String::as_str).collect();
            Interactive::within(calculus, goal, &assumptions, &limits)?
        }
    };
    // The command line's `--style`, `--lemma`, `--prelude` and `--kernel`
    // over the settings', as the linear session reads them.
    let styles = crate::style::read(&settings.styles, &args.style, Some(&args.rocq), None, false)?;
    // The library's `close` searches on one thread unless `--jobs` asks
    // for a count from the start, as a session of LK or LJ does.
    let threads = crate::settings::Threads::of(&settings);
    let jobs = if threads.alone.is_some() {
        1
    } else {
        threads.jobs
    };
    catch_interrupt();
    let mut session = Session {
        state,
        limits,
        styles,
        layout: settings.view.layout,
        timeout: crate::settings::time_limit(&settings),
        options: settings.search.with_jobs(jobs),
    };
    on_large_stack(limits.stack_bytes(), move || run(&mut session, None, input))?
}

impl Session {
    /// Returns a goal's line: its members numbered across the zones, and
    /// the hypotheses in force where there are any.
    fn goal_line(&self, goal: GoalId) -> String {
        let calculus = self.state.calculus();
        let terms = self.state.terms();
        let mut text = format!("goal {}:", goal.index());
        let mut number = 0usize;
        let mut written = false;
        for (zone, (members, mark)) in self
            .state
            .goal(goal)
            .unwrap_or_default()
            .iter()
            .zip(calculus.marks())
            .enumerate()
        {
            if let Some(mark) = mark {
                text.push(' ');
                text.push_str(mark);
            } else if zone > 0 && written {
                text.push_str(" ;");
            }
            for (place, &member) in members.iter().enumerate() {
                let separator = if place == 0 { " " } else { ", " };
                text.push_str(&format!(
                    "{separator}{number}: {}",
                    calculus.show(terms, member)
                ));
                number += 1;
                written = true;
            }
        }
        let lines = self.state.lines(goal);
        if !lines.is_empty() {
            let shown: Vec<String> = lines
                .iter()
                .map(|(line, sequent)| {
                    format!(
                        "{}. {}",
                        line.number(),
                        crate::calculus::sequent_of(calculus, terms, sequent)
                    )
                })
                .collect();
            text.push_str(&format!("\n    lines: {}", shown.join("; ")));
        }
        text
    }

    /// Lists goals just opened, or says that the step closed its goal.
    fn opened(&self, goals: &[GoalId]) -> String {
        if goals.is_empty() {
            return if self.state.is_finished() {
                "closed; no goal is open: `proof` checks the proof".to_owned()
            } else {
                "closed".to_owned()
            };
        }
        goals
            .iter()
            .map(|&g| format!("opened {}", self.goal_line(g)))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Decides a goal of a natural deduction session, stopped by the time
    /// limit or Ctrl-C, takes the proof found, and returns the verdict
    /// line: valid with the steps taken, not valid, or unknown and why.
    fn close(&mut self, goal: GoalId) -> Result<String> {
        clear_interrupt();
        let deadline = Deadline::start(self.timeout, Instant::now())?;
        let before = self.state.steps();
        let closed = self.state.close(goal, &self.options, &self.limits, |_| {
            interrupted() || deadline.passed()
        })?;
        let logic = closed.outcome.logic;
        let name = self.state.calculus().name().to_owned();
        Ok(match (&closed.outcome.verdict, closed.grafted) {
            (Verdict::Valid(_), Ok(())) => format!(
                "valid in {logic} logic: closed by {} steps of {name}",
                self.state.steps() - before
            ),
            (Verdict::Valid(_), Err(refusal)) => {
                format!("valid in {logic} logic, but the proof is not taken: {refusal}")
            }
            (Verdict::NotValid(_), _) => {
                format!("not valid in {logic} logic: the goal has no proof in {name}")
            }
            (Verdict::Unknown(reason), _) => format!("unknown: {reason}"),
            _ => "unknown".to_owned(),
        })
    }

    /// Returns the open goals, a line each, or that none is left.
    fn goals(&self) -> String {
        let goals: Vec<_> = self.state.goals().collect();
        if goals.is_empty() {
            return "no goal is open: `proof` checks the proof".to_owned();
        }
        goals
            .into_iter()
            .map(|goal| self.goal_line(goal))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Takes `derive G RULE N… [NAME=TEXT…]` in a sequent calculus: the
    /// rule applied forwards to members N… of goal G. Answers the goal
    /// that holds what it derived, and each member it added.
    fn extend(&mut self, rest: &[&str]) -> Result<String> {
        let target = goal(rest.first())?;
        let rule = rest.get(1).context("which rule? see `rules` and `help`")?;
        let mut at = Vec::new();
        let mut given = Vec::new();
        for word in rest.get(2..).unwrap_or_default() {
            if let Some((name, text)) = word.split_once('=') {
                given.push((name, text));
            } else {
                at.push(word.parse::<u32>().with_context(|| {
                    format!(
                        "{word:?} is neither a member's number nor NAME=TEXT: in a sequent \
                         calculus a forward step acts on the goal's members, as `goals` numbers them"
                    )
                })?);
            }
        }
        // The library refuses a goal that is not open, in its own words;
        // the goal's members stay as they were once the step closes it.
        let opened = self
            .state
            .extend(target, &Apply::new(rule).at(&at).given(&given))?;
        let mut before = self.state.members(target)?;
        let calculus = self.state.calculus();
        let mut text = format!("opened {}", self.goal_line(opened));
        // Counted as multisets: a copy in a multiset zone is a member added.
        for (number, (zone, member)) in self.state.members(opened)?.into_iter().enumerate() {
            match before.iter().position(|&kept| kept == (zone, member)) {
                Some(at) => {
                    before.swap_remove(at);
                }
                None => text.push_str(&format!(
                    "\nadded {number}: {}",
                    calculus.show(self.state.terms(), member)
                )),
            }
        }
        Ok(text)
    }

    /// Returns what `show` prints: the derivation so far, a line per node
    /// or drawn in a format, printed or written to a file.
    fn show(&self, rest: &[&str]) -> Result<String> {
        let (format, path) = super::show_target(rest)?;
        let calculus = self.state.calculus();
        let text = if format == Format::Text {
            crate::calculus::lines(&self.state.derivation()?, calculus)
        } else {
            // Every subproof opens with its hypotheses, those no step cites
            // yet too.
            let derivation = match self.layout {
                Layout::Fitch => self.state.fitch_derivation()?.0,
                _ => self.state.derivation()?,
            };
            self.drawn(&derivation, format, &|| false)?
        };
        super::so_far(text, format, path, &self.styles, &self.limits)
    }

    /// Returns a derivation drawn in `format`, its SVG for PNG and PDF, in
    /// the session's layout.
    fn drawn(
        &self,
        derivation: &deduxit::rules::Derivation,
        format: Format,
        halt: &dyn Fn() -> bool,
    ) -> Result<String> {
        let drawn = if format.is_binary() {
            Format::Svg
        } else {
            format
        };
        let show = Show::session(
            drawn,
            ViewOptions::default().with_layout(self.layout),
            self.limits,
            self.styles.clone(),
        );
        crate::calculus::made(
            derivation,
            self.state.calculus(),
            &show,
            (drawn, self.layout),
            halt,
        )
        .map_err(|error| {
            let flag = crate::settings::raise(
                error.setting(),
                &["limits.derivation_bytes", "limits.work"],
            );
            anyhow::anyhow!("the derivation is left out: {error}{flag}")
        })
    }
}

/// Returns the line a word names.
fn line(word: &str) -> Result<LineId> {
    let number: u32 = word.parse().with_context(|| {
        format!("{word:?} names no line: give its number, as a goal's `lines` shows it")
    })?;
    Ok(LineId::new(number))
}

/// Returns the goal a word names.
fn goal(word: Option<&&str>) -> Result<GoalId> {
    Ok(deduxit::rules::GoalId::new(super::goal_number(word)?))
}

impl Commands for Session {
    fn command(&mut self, words: &[&str]) -> Result<String> {
        let (command, rest) = words.split_first().map_or(("", &[][..]), |(c, r)| (*c, r));
        Ok(match command {
            "" => String::new(),
            "help" => HELP.to_owned(),
            "goals" => self.goals(),
            "rules" => {
                let rules = self.state.rules(goal(rest.first())?)?;
                if rules.is_empty() {
                    super::NO_RULE.to_owned()
                } else {
                    rules
                        .iter()
                        .map(|r| {
                            let mut line = r.rule.clone();
                            if !r.at.is_empty() {
                                let at: Vec<String> = r.at.iter().map(u32::to_string).collect();
                                line.push_str(&format!(" at {}", at.join(" ")));
                            }
                            if !r.needs.is_empty() {
                                line.push_str(&format!(", needs {}", r.needs.join(", ")));
                            }
                            line
                        })
                        .collect::<Vec<_>>()
                        .join("\n")
                }
            }
            "apply" => {
                let target = goal(rest.first())?;
                let rule = rest.get(1).context("which rule? see `rules`")?;
                let mut at = Vec::new();
                let mut given = Vec::new();
                for word in &rest[2..] {
                    if let Some((name, text)) = word.split_once('=') {
                        given.push((name, text));
                    } else {
                        at.push(word.parse::<u32>().with_context(|| {
                            format!("{word:?} is neither a member's number nor NAME=TEXT")
                        })?);
                    }
                }
                let opened = self
                    .state
                    .apply(target, &Apply::new(rule).at(&at).given(&given))?;
                self.opened(&opened)
            }
            "derive" if self.state.calculus().contexts().len() > 0 => self.extend(rest)?,
            "derive" => {
                let target = goal(rest.first())?;
                let rule = rest.get(1).context("which rule? see `rules` and `help`")?;
                let mut lines = Vec::new();
                let mut given = Vec::new();
                for word in &rest[2..] {
                    if let Some((name, text)) = word.split_once('=') {
                        given.push((name, text));
                    } else {
                        lines.push(line(word)?);
                    }
                }
                let derived = self
                    .state
                    .derive(target, &Derive::new(rule).lines(&lines).given(&given))?;
                let calculus = self.state.calculus();
                let sequent = self
                    .state
                    .lines(target)
                    .into_iter()
                    .find(|(l, _)| *l == derived)
                    .map(|(_, s)| crate::calculus::sequent_of(calculus, self.state.terms(), s))
                    .unwrap_or_default();
                format!("line {}: {sequent}", derived.number())
            }
            "assume" => {
                let target = goal(rest.first())?;
                match rest.get(1) {
                    Some(word) => self.state.cite(target, line(word)?)?,
                    None => self.state.assume(target)?,
                }
                self.opened(&[])
            }
            "close" => {
                let goals = match rest.first() {
                    Some(_) => vec![goal(rest.first())?],
                    None => self.state.goals().collect(),
                };
                let mut lines = Vec::new();
                for goal in goals {
                    lines.push(format!("goal {}: {}", goal.index(), self.close(goal)?));
                }
                if self.state.is_finished() {
                    lines.push("no goal is open: `proof` checks the proof".to_owned());
                }
                lines.join("\n")
            }
            "undo" => match self.state.undo() {
                Some(Undone::Reopened(goal)) => format!("reopened {}", self.goal_line(goal)),
                Some(Undone::Removed(line)) => format!("removed line {}", line.number()),
                Some(_) => "undone".to_owned(),
                None => "nothing to undo".to_owned(),
            },
            "show" => self.show(rest)?,
            "proof" => {
                let (format, path) = super::proof_target(rest)?;
                // A Ctrl-C of an earlier `close` must not stop it.
                clear_interrupt();
                let derivation = self.state.finished(|_| interrupted())?;
                let calculus = self.state.calculus();
                let root = derivation.root().expect("a finished derivation has a root");
                let line = format!(
                    "valid in the calculus given ({}): {}",
                    calculus.name(),
                    crate::calculus::sequent_of(
                        calculus,
                        derivation.terms(),
                        &zones(&derivation, root)
                    )
                );
                let text = match format {
                    Format::Text => crate::calculus::lines(&derivation, calculus),
                    Format::Json => serde_json::to_string(&derivation)?,
                    Format::Rocq => {
                        let mut text = String::new();
                        deduxit::export::rocq::write_labelled(
                            &derivation,
                            &self.styles.rocq,
                            &self.limits,
                            &mut text,
                            |_| interrupted(),
                        )
                        .map_err(|error| anyhow::anyhow!("no certificate: {error}"))?;
                        text
                    }
                    _ => self.drawn(&derivation, format, &interrupted)?,
                };
                let written = if format == Format::Rocq {
                    "certificate written"
                } else {
                    "written"
                };
                match path {
                    Some(path) if format.is_binary() => {
                        match render(
                            text,
                            format,
                            &self.styles,
                            self.limits.memory_bytes,
                            &interrupted,
                        )? {
                            Rendered::Bytes(bytes) => {
                                let mut out = io::Output::open(Some(Path::new(path)), true)?;
                                out.stream().write_all(&bytes)?;
                                out.finish()?;
                            }
                            Rendered::Refused(line) => bail!("{line}"),
                            Rendered::Stopped => bail!("the proof is not written: interrupted"),
                        }
                        format!("{line}; {written} to {path}")
                    }
                    Some(path) => {
                        io::write(Some(Path::new(path)), &text)?;
                        format!("{line}; {written} to {path}")
                    }
                    None if format == Format::Rocq => text,
                    None => format!("{line}\n{text}"),
                }
            }
            "save" => {
                let [path] = rest else {
                    bail!("save where? give one file, in quotes if its name has blanks");
                };
                io::write(Some(Path::new(path)), &serde_json::to_string(&self.state)?)?;
                format!("session written to {path}")
            }
            "load" => {
                let [path] = rest else {
                    bail!("load what? give one file, in quotes if its name has blanks");
                };
                let state = match load(Path::new(path), &self.limits)? {
                    Saved::Rules(state) => state,
                    other => return Err(super::another_kind(path, &other)),
                };
                // The exit status answers for the session's own question.
                if statement(&state) != statement(&self.state) {
                    bail!(
                        "{path} holds a session of another calculus, sequent or assumptions; \
                         `deduxit interact --state {path}` starts it"
                    );
                }
                self.state = *state;
                format!("session loaded from {path}\n{}", self.goals())
            }
            other => return Err(super::unknown_command(other)),
        })
    }

    fn finished(&self) -> bool {
        self.state.is_finished() && self.state.finished(|_| false).is_ok()
    }
}

/// Returns what a session derives, as text: its calculus, its sequent and
/// its assumptions.
fn statement(state: &Interactive) -> String {
    let calculus = state.calculus();
    let terms = state.terms();
    let mut text = format!(
        "{}: {}",
        calculus.name(),
        crate::calculus::sequent_of(
            calculus,
            terms,
            state.goal(GoalId::new(0)).unwrap_or_default()
        )
    );
    for hypothesis in state.assumptions() {
        text.push_str(" | ");
        text.push_str(&crate::calculus::sequent_of(calculus, terms, hypothesis));
    }
    text
}

/// Returns the members of each zone of a node.
fn zones(
    derivation: &deduxit::rules::Derivation,
    node: deduxit::rules::NodeRef<'_>,
) -> Vec<Vec<deduxit::rules::TermId>> {
    (0..derivation.zones())
        .map(|zone| node.zone(zone).to_vec())
        .collect()
}
