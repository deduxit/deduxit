// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The settings a command runs under, as the library's one value: the
//! command's defaults, then the JSON of `--settings FILE` over them, then
//! the flags given on the command line, each the spelling of one key.

use crate::argument_parsing::{
    CheckArgs, CoresArg, EliminateArgs, GradeArgs, InteractArgs, LambdaArgs, LogicArgs,
    OrdinaryBounds, ProofArgs, ProofView, ProveArgs, RunArgs, SearchArgs, Suite, TransformArgs,
    WorkspaceArgs,
};
use crate::io;
use anyhow::{Context, Result};
use clap::ArgMatches;
use clap::parser::ValueSource;
use deduxit::Settings;
use deduxit::linear::Options;
use deduxit::linear::search::Jobs;
use deduxit::linear::search::batch::{self, Cores};
use serde_json::Value;
use std::collections::HashSet;
use std::path::Path;
use std::time::Duration;

/// The flags given on the command line, by the names of their arguments.
#[derive(Clone, Debug, Default)]
pub(crate) struct Given(HashSet<String>);

impl Given {
    /// Returns whether the flag of argument `id` was given on the command
    /// line.
    pub(crate) fn has(&self, id: &str) -> bool {
        self.0.contains(id)
    }

    /// Returns the flags given to the command the matches lead to, its
    /// subcommands followed to the last.
    #[must_use]
    pub(crate) fn of(matches: &ArgMatches) -> Self {
        let mut leaf = matches;
        while let Some((_, sub)) = leaf.subcommand() {
            leaf = sub;
        }
        Self(
            leaf.ids()
                .filter(|id| leaf.value_source(id.as_str()) == Some(ValueSource::CommandLine))
                .map(|id| id.as_str().to_owned())
                .collect(),
        )
    }
}

/// Which flags a command applies over its settings: every one, since a
/// flag's default is the command's, when no file was read; else the
/// flags given, so that a file's value stands where no flag overrides it.
struct Apply<'a> {
    /// Whether a settings file was read.
    file: bool,
    /// The flags given.
    given: &'a Given,
}

#[cfg(test)]
thread_local! {
    /// The ids `Apply::set` was asked about, for the test that each is an
    /// argument of its command: a misspelt id would never be given.
    static ASKED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

impl Apply<'_> {
    /// Whether the flag of this argument sets its key.
    fn set(&self, id: &str) -> bool {
        #[cfg(test)]
        ASKED.with_borrow_mut(|asked| asked.push(id.to_owned()));
        !self.file || self.given.0.contains(id)
    }
}

/// Returns the command's defaults: the library's, but a batch has as many
/// workers as the machine runs threads and holds half the memory the
/// process may use.
fn defaults() -> Settings {
    let mut settings = Settings::default();
    settings.linear.batch.workers = std::thread::available_parallelism()
        .map_or(1, std::num::NonZero::get)
        .clamp(1, Options::MAX_JOBS);
    settings.linear.batch.total_memory_bytes = Some(
        crate::batch::machine_memory()
            .map_or(batch::Options::DEFAULT_TOTAL_MEMORY_BYTES, |m| m / 2),
    );
    settings
}

/// Returns the command's defaults with the settings file read over them,
/// if one is given: a key the file leaves out keeps the default.
///
/// # Errors
///
/// A file that cannot be read, is no JSON, or holds a key or a value the
/// settings do not have.
fn read(path: Option<&Path>) -> Result<Settings> {
    let base = defaults();
    let Some(path) = path else {
        return Ok(base);
    };
    let text = io::read_configuration(path, "settings file")?;
    let file: Value =
        serde_json::from_str(&text).with_context(|| format!("{} is not JSON", path.display()))?;
    let mut value = serde_json::to_value(&base)?;
    over(&mut value, file);
    serde_json::from_value(value)
        .with_context(|| format!("{} holds settings deduxit does not know", path.display()))
}

/// Writes `new` over `value`: an object key by key, anything else whole.
pub(crate) fn over(value: &mut Value, new: Value) {
    match (value, new) {
        (Value::Object(old), Value::Object(new)) => {
            for (key, new) in new {
                match old.get_mut(&key) {
                    Some(at) => over(at, new),
                    None => {
                        old.insert(key, new);
                    }
                }
            }
        }
        (value, new) => *value = new,
    }
}

/// Returns a duration as the settings' milliseconds, the most there are
/// for one past them.
fn millis(time: Duration) -> u64 {
    u64::try_from(time.as_millis()).unwrap_or(u64::MAX)
}

impl SearchArgs {
    /// Writes the flags that apply over the settings' search options,
    /// limits and clock.
    fn apply(&self, settings: &mut Settings, apply: &Apply) {
        let (search, limits, clock) = (
            &mut settings.linear.search,
            &mut settings.limits,
            &mut settings.clock,
        );
        if apply.set("bias") {
            search.bias = self.bias;
        }
        if apply.set("copies") {
            search.copies = self.copies.0;
        }
        if apply.set("forward_copies") {
            search.forward_copies = self.forward_copies;
        }
        if apply.set("memo_limit") {
            search.memo_limit = self.memo_limit;
        }
        if apply.set("classical_work") {
            search.classical_work = self.classical_work;
        }
        if apply.set("witness_depth") {
            search.witness_depth = self.witness_depth;
        }
        if apply.set("instances") {
            search.instances = self.instances;
        }
        if apply.set("test_period") {
            search.test_period = self.test_period;
        }
        if apply.set("schedule") {
            search.schedule = self.schedule;
        }
        self.limits.apply(clock, limits, apply);
        if apply.set("recursion_limit") {
            limits.recursion_depth = self.recursion_limit;
        }
        // `--jobs N` searches with N threads from the start unless
        // `--pool-after` says otherwise, and `--deterministic` on one.
        if self.deterministic {
            *settings = std::mem::take(settings).deterministic();
            return;
        }
        if let Some(jobs) = self.jobs {
            search.jobs = Jobs::Count(jobs);
            clock.pool_after_ms = None;
        }
        if let Some(after) = self.pool_after {
            clock.pool_after_ms = Some(millis(after));
        }
    }
}

impl OrdinaryBounds {
    /// Writes the flags that apply over the settings' bounds of ordinary
    /// logic's methods.
    fn apply(&self, settings: &mut Settings, apply: &Apply) {
        let ordinary = &mut settings.ordinary;
        if apply.set("path_length") {
            ordinary.path_length = self.path_length.0;
        }
        if apply.set("model_size") {
            ordinary.model_size = self.model_size.0;
        }
        if apply.set("model_worlds") {
            ordinary.model_worlds = self.model_worlds.0;
        }
        if apply.set("restricted_backtracking") {
            ordinary.restricted_backtracking = self.restricted_backtracking;
        }
    }
}

impl ProveArgs {
    /// Returns the settings `prove` runs under: the flags of its suite
    /// over the file's, each flag of another suite left to the file.
    ///
    /// # Errors
    ///
    /// Those of reading the settings file.
    pub(crate) fn settings(&self, given: &Given) -> Result<Settings> {
        let mut settings = read(self.settings.as_deref())?;
        let apply = Apply {
            file: self.settings.is_some(),
            given,
        };
        if self.suite == Suite::Modal {
            self.search
                .limits
                .apply(&mut settings.clock, &mut settings.limits, &apply);
        } else {
            self.linear(&mut settings, &apply);
        }
        if self.suite == Suite::Ordinary {
            self.bounds.apply(&mut settings, &apply);
            if apply.set("structural") {
                settings.view.structural = self.structural.structural;
            }
            if apply.set("method") {
                settings.ordinary.method = self.method;
            }
            if apply.set("table_atoms") {
                settings.limits.table_atoms = self.table_atoms.0;
            }
        }
        if self.suite == Suite::Linear && apply.set("mode") {
            settings.linear.batch.mode = Some(self.mode.mode());
        }
        if apply.set("occurrence_limit") {
            settings.limits.occurrences = self.input.occurrence_limit.0;
        }
        if apply.set("term_limit") {
            settings.limits.terms = self.input.term_limit.0;
        }
        if self.suite == Suite::Linear && apply.set("ill_syntax") {
            settings.linear.input.intuitionistic = self.ill.ill_syntax;
        }
        if apply.set("derivation_limit") {
            settings.limits.derivation_bytes = self.output.derivation_limit.0;
        }
        // A modal derivation has no view of a linear proof and no
        // lambda-term, so `prove modal` takes none of their flags.
        if self.suite != Suite::Modal {
            self.view.apply(&mut settings, &apply);
            self.lambda.lambda_style.apply(&mut settings, &apply);
        }
        Ok(settings)
    }

    /// Writes the flags of the linear search, which `prove linear` runs and
    /// `prove ordinary`'s embedding too, and of the batch, which both run.
    fn linear(&self, settings: &mut Settings, apply: &Apply<'_>) {
        self.search.apply(settings, apply);
        if apply.set("engine") {
            settings.linear.search.engine = self.engine.0;
        }
        if apply.set("fragment") {
            settings.linear.search.fragment = self.fragment;
        }
        if apply.set("no_check") {
            settings.linear.search.check = !self.no_check;
        }
        let batch = &self.batch;
        if let Some(workers) = batch.workers {
            settings.linear.batch.workers = workers.clamp(1, Options::MAX_JOBS);
        }
        if apply.set("cores") {
            settings.linear.batch.cores = match batch.cores {
                CoresArg::Auto => Cores::Auto,
                CoresArg::Across => Cores::Across,
                CoresArg::Within => Cores::Within,
            };
        }
        if let Some(memory) = batch.batch_memory {
            settings.linear.batch.total_memory_bytes = memory.0;
        }
        if apply.set("batch_timeout") {
            settings.clock.batch_time_limit_ms = batch.batch_timeout.0.map(millis);
        }
    }
}

impl InteractArgs {
    /// Returns the settings a session runs under: its search's, a
    /// `close`'s clock, and the bounds of its derivations.
    ///
    /// # Errors
    ///
    /// Those of reading the settings file.
    pub(crate) fn settings(&self, given: &Given) -> Result<Settings> {
        let mut settings = read(self.settings.as_deref())?;
        let apply = Apply {
            file: self.settings.is_some(),
            given,
        };
        self.search.apply(&mut settings, &apply);
        // A saved session takes no sequent, so its reader's flags are a
        // new session's alone.
        if self.state.is_none() {
            if apply.set("occurrence_limit") {
                settings.limits.occurrences = self.input.occurrence_limit.0;
            }
            if apply.set("term_limit") {
                settings.limits.terms = self.input.term_limit.0;
            }
            if let Some(ill) = &self.ill
                && apply.set("ill_syntax")
            {
                settings.linear.input.intuitionistic = ill.ill_syntax;
            }
        }
        if apply.set("derivation_limit") {
            settings.limits.derivation_bytes = self.derivation_limit.0;
        }
        if apply.set("invertible") {
            settings.session.invertible = self.invertible;
        }
        self.lambda_style.apply(&mut settings, &apply);
        if apply.set("structural") {
            settings.view.structural = self.structural.structural;
        }
        Ok(settings)
    }
}

impl ProofArgs {
    /// Applies the flags `check` and `eliminate` share to `settings`: the
    /// bounds of the check and of its derivation, and how that is shown.
    fn apply(&self, settings: &mut Settings, apply: &Apply<'_>) {
        self.limits
            .apply(&mut settings.clock, &mut settings.limits, apply);
        if apply.set("occurrence_limit") {
            settings.limits.occurrences = self.occurrence_limit.0;
        }
        if apply.set("term_limit") {
            settings.limits.terms = self.term_limit.0;
        }
        if apply.set("derivation_limit") {
            settings.limits.derivation_bytes = self.output.derivation_limit.0;
        }
        self.view.apply(settings, apply);
    }
}

impl ProofView {
    /// Applies how a proof of linear logic is drawn to `settings`.
    fn apply(&self, settings: &mut Settings, apply: &Apply<'_>) {
        if apply.set("compact") {
            settings.view.compact = self.compact;
        }
        if apply.set("classical_sides") {
            settings.view.classical = self.classical_sides;
        }
    }
}

impl CheckArgs {
    /// Returns the settings `check` runs under: the bounds of the check
    /// and of its derivation, and how that is shown.
    ///
    /// # Errors
    ///
    /// Those of reading the settings file.
    pub(crate) fn settings(&self, given: &Given) -> Result<Settings> {
        let mut settings = read(self.common.settings.path())?;
        let apply = Apply {
            file: self.common.settings.path().is_some(),
            given,
        };
        self.common.apply(&mut settings, &apply);
        if apply.set("table_atoms") {
            settings.limits.table_atoms = self.table_atoms.0;
        }
        if apply.set("layout") {
            settings.view.layout = self.layout;
        }
        self.lambda.lambda_style.apply(&mut settings, &apply);
        Ok(settings)
    }
}

/// The flag that sets each settings key a bound reads, with what it
/// takes, as a refusal's advice names it.
const RAISED_BY: [(&str, &str); 6] = [
    ("limits.memory_bytes", "--memory-limit SIZE"),
    ("limits.work", "--work-limit N"),
    ("limits.occurrences", "--occurrence-limit N"),
    ("limits.terms", "--term-limit N"),
    ("limits.derivation_bytes", "--derivation-limit SIZE"),
    ("linear.cut.nodes", "--node-limit N"),
];

/// The keys of [`LimitArgs`](crate::argument_parsing::LimitArgs)'s two
/// bounds, which most commands raise by a flag.
pub(crate) const LIMITS: &[&str] = &["limits.memory_bytes", "limits.work"];

/// Returns `; raise it with FLAG` for a refusal whose settings key is one
/// of `offered`, the keys the command has a flag for, and nothing for any
/// other: a command never names a flag it does not take.
pub(crate) fn raise(setting: Option<&str>, offered: &[&str]) -> String {
    setting
        .filter(|key| offered.contains(key))
        .and_then(|key| RAISED_BY.iter().find(|(k, _)| *k == key))
        .map_or_else(String::new, |(_, flag)| format!("; raise it with {flag}"))
}

impl crate::argument_parsing::LimitArgs {
    /// Applies the time limit, the memory bound and the work bound the
    /// flags give to `clock` and `limits`, each where its flag is given or
    /// no settings file is read.
    fn apply(&self, clock: &mut deduxit::Clock, limits: &mut deduxit::Limits, apply: &Apply<'_>) {
        if apply.set("timeout") {
            clock.time_limit_ms = self.timeout.0.map(millis);
        }
        if apply.set("memory_limit") {
            limits.memory_bytes = self.memory_limit.0;
        }
        if apply.set("work_limit") {
            limits.work = self.work_limit.0;
        }
    }

    /// Returns the settings file's settings with these flags applied: the
    /// time limit, the memory bound and the work bound.
    ///
    /// # Errors
    ///
    /// Those of reading the settings file.
    fn settings(&self, path: Option<&Path>, given: &Given) -> Result<Settings> {
        let mut settings = read(path)?;
        let apply = Apply {
            file: path.is_some(),
            given,
        };
        self.apply(&mut settings.clock, &mut settings.limits, &apply);
        Ok(settings)
    }
}

impl crate::argument_parsing::TermCheckArgs {
    /// Returns the settings `term check` runs under: the settings file's,
    /// or the command's defaults, with the limits' flags applied.
    ///
    /// # Errors
    ///
    /// Those of reading the settings file.
    pub(crate) fn settings(&self, given: &Given) -> Result<Settings> {
        self.limits.settings(self.settings.path(), given)
    }
}

impl crate::argument_parsing::TermReduceArgs {
    /// Returns the settings `term reduce` runs under: the settings file's,
    /// or the command's defaults, with the limits' flags applied.
    ///
    /// # Errors
    ///
    /// Those of reading the settings file.
    pub(crate) fn settings(&self, given: &Given) -> Result<Settings> {
        self.limits.settings(self.settings.path(), given)
    }
}

impl crate::argument_parsing::TermInferArgs {
    /// Returns the settings `term infer` runs under: the settings file's,
    /// or the command's defaults, with the limits' flags applied.
    ///
    /// # Errors
    ///
    /// Those of reading the settings file.
    pub(crate) fn settings(&self, given: &Given) -> Result<Settings> {
        self.limits.settings(self.settings.path(), given)
    }
}

impl TransformArgs {
    /// Returns the settings the commands over one ordinary sequent run
    /// under ([`TransformArgs`]):
    /// the bounds of their searches and of the sequent.
    ///
    /// # Errors
    ///
    /// Those of reading the settings file.
    pub(crate) fn settings(&self, given: &Given) -> Result<Settings> {
        let mut settings = read(self.settings.path())?;
        let apply = Apply {
            file: self.settings.path().is_some(),
            given,
        };
        self.limits
            .apply(&mut settings.clock, &mut settings.limits, &apply);
        if apply.set("occurrence_limit") {
            settings.limits.occurrences = self.input.occurrence_limit.0;
        }
        if apply.set("term_limit") {
            settings.limits.terms = self.input.term_limit.0;
        }
        Ok(settings)
    }
}

impl GradeArgs {
    /// Returns the settings `grade` runs under: the bounds of the check
    /// and of the sequent.
    ///
    /// # Errors
    ///
    /// Those of reading the settings file.
    pub(crate) fn settings(&self, given: &Given) -> Result<Settings> {
        let mut settings = read(self.settings.path())?;
        let apply = Apply {
            file: self.settings.path().is_some(),
            given,
        };
        self.limits
            .apply(&mut settings.clock, &mut settings.limits, &apply);
        if apply.set("occurrence_limit") {
            settings.limits.occurrences = self.input.occurrence_limit.0;
        }
        if apply.set("term_limit") {
            settings.limits.terms = self.input.term_limit.0;
        }
        if apply.set("ill_syntax") {
            settings.linear.input.intuitionistic = self.ill.ill_syntax;
        }
        Ok(settings)
    }
}

impl crate::argument_parsing::FormLimit {
    /// Returns the settings of a command of [`TransformArgs`] with the
    /// bound on the normal form applied over them.
    ///
    /// # Errors
    ///
    /// Those of reading the settings file.
    fn settings(&self, common: &TransformArgs, given: &Given) -> Result<Settings> {
        let mut settings = common.settings(given)?;
        let apply = Apply {
            file: common.settings.path().is_some(),
            given,
        };
        if apply.set("form_limit") {
            settings.limits.form_occurrences = self.form_limit.0;
        }
        Ok(settings)
    }
}

impl crate::argument_parsing::NormalizeArgs {
    /// Returns the settings `seq normalize` runs under: those of
    /// `seq translate` and the bound on the normal form.
    ///
    /// # Errors
    ///
    /// Those of reading the settings file.
    pub(crate) fn settings(&self, given: &Given) -> Result<Settings> {
        self.form.settings(&self.common, given)
    }
}

impl crate::argument_parsing::ResolveArgs {
    /// Returns the settings `resolve` runs under: those of `seq translate`
    /// and the bound on the clausal form.
    ///
    /// # Errors
    ///
    /// Those of reading the settings file.
    pub(crate) fn settings(&self, given: &Given) -> Result<Settings> {
        self.form.settings(&self.common, given)
    }
}

impl crate::argument_parsing::HerbrandArgs {
    /// Returns the settings `herbrand` runs under: those of `seq translate`
    /// and the bound on the clausal form.
    ///
    /// # Errors
    ///
    /// Those of reading the settings file.
    pub(crate) fn settings(&self, given: &Given) -> Result<Settings> {
        self.form.settings(&self.common, given)
    }
}

impl WorkspaceArgs {
    /// Returns the settings a workspace's command runs under: the limits a
    /// node it makes or changes keeps, and the time limit of its runs.
    ///
    /// # Errors
    ///
    /// Those of reading the settings file.
    pub(crate) fn settings(&self, given: &Given) -> Result<Settings> {
        let mut settings = read(self.settings.path())?;
        let apply = Apply {
            file: self.settings.path().is_some(),
            given,
        };
        self.limits
            .apply(&mut settings.clock, &mut settings.limits, &apply);
        Ok(settings)
    }
}

impl RunArgs {
    /// Returns the settings `workspace run` and `workspace check` run
    /// under: the time limit and the workspace's bounds.
    ///
    /// # Errors
    ///
    /// Those of reading the settings file.
    pub(crate) fn settings(&self, given: &Given) -> Result<Settings> {
        let mut settings = read(self.settings.path())?;
        let apply = Apply {
            file: self.settings.path().is_some(),
            given,
        };
        if apply.set("timeout") {
            settings.clock.time_limit_ms = self.timeout.0.map(millis);
        }
        Ok(settings)
    }
}

impl LambdaArgs {
    /// Sets how a lambda-term is printed.
    fn apply(&self, settings: &mut Settings, apply: &Apply<'_>) {
        if apply.set("lambda_notation") {
            settings.lambda.notation = self.lambda_notation;
        }
        if apply.set("lambda_types") {
            settings.lambda.types = self.lambda_types;
        }
    }
}

impl EliminateArgs {
    /// Returns the settings `eliminate` runs under: `check`'s, and the
    /// bounds of the elimination.
    ///
    /// # Errors
    ///
    /// Those of reading the settings file.
    pub(crate) fn settings(&self, given: &Given) -> Result<Settings> {
        let mut settings = read(self.common.settings.path())?;
        let apply = Apply {
            file: self.common.settings.path().is_some(),
            given,
        };
        self.common.apply(&mut settings, &apply);
        if apply.set("steps") {
            settings.linear.cut.steps = self.steps.0;
        }
        if apply.set("node_limit") {
            settings.linear.cut.nodes = self.node_limit.0;
        }
        if apply.set("drawings_limit") {
            settings.linear.cut.drawn_bytes = self.drawings_limit.0;
        }
        Ok(settings)
    }
}

/// Returns the settings `seq print` runs under: the bound of a render
/// and the occurrences of the sequent.
///
/// # Errors
///
/// Those of reading the settings file.
pub(crate) fn of_print(
    path: Option<&Path>,
    memory: Option<u64>,
    occurrences: Option<u64>,
    syntax: Option<deduxit::linear::IllSyntax>,
    given: &Given,
) -> Result<Settings> {
    let mut settings = read(path)?;
    let apply = Apply {
        file: path.is_some(),
        given,
    };
    if apply.set("memory_limit") {
        settings.limits.memory_bytes = memory;
    }
    if apply.set("occurrence_limit") {
        settings.limits.occurrences = occurrences;
    }
    if let Some(syntax) = syntax
        && apply.set("ill_syntax")
    {
        settings.linear.input.intuitionistic = syntax;
    }
    Ok(settings)
}

/// The threads a search gets, and how long one thread searches before
/// they join it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Threads {
    /// The threads, at most those the machine runs at once.
    pub(crate) jobs: usize,
    /// How long one thread searches first, when the threads are more than
    /// one and do not start at once.
    pub(crate) alone: Option<Duration>,
}

impl Threads {
    /// Returns the threads the settings give: every thread the machine
    /// runs at once for `Jobs::Auto`, else the count, at most what the
    /// machine runs at once (with a note on standard error when the count
    /// is more) and at most the library's bound; one where the machine
    /// does not tell and the count is not given.
    pub(crate) fn of(settings: &Settings) -> Self {
        let machine = std::thread::available_parallelism()
            .map(std::num::NonZero::get)
            .ok();
        let most = machine.map_or(Options::MAX_JOBS, |m| m.min(Options::MAX_JOBS));
        let jobs = match settings.linear.search.jobs {
            Jobs::Count(asked) => {
                if asked > most {
                    eprintln!(
                        "note: --jobs {asked} is more than this machine runs at once; a search \
                         uses {most}"
                    );
                }
                asked.clamp(1, most)
            }
            _ => machine.map_or(1, |m| m.min(Options::MAX_JOBS)),
        };
        Self {
            jobs,
            alone: settings
                .clock
                .pool_after_ms
                .map(Duration::from_millis)
                .filter(|t| jobs > 1 && !t.is_zero()),
        }
    }
}

/// The mode of a batch's entry that names none, where neither `--mode`
/// nor `linear.batch.mode` of the settings file names one: classical
/// linear logic, `--mode`'s own default. The library has no default mode.
pub(crate) const BATCH_MODE: deduxit::linear::Mode = deduxit::linear::Mode::CLASSICAL;

/// Returns the options of the ordinary logic `--logic` names, if it names
/// one, with the translation `--translation` names, else the settings';
/// `linear`, the linear proof of the image asked for, names the
/// embedding where no method is given.
pub(crate) fn ordinary(
    settings: &Settings,
    logic: &LogicArgs,
    linear: bool,
) -> Option<deduxit::ordinary::Options> {
    let options = settings.ordinary_options(logic.logic?);
    let options = match logic.translation {
        Some(translation) => options.with_translation(Some(translation)),
        None => options,
    };
    Some(match options.method {
        None if linear => options.with_method(Some(deduxit::ordinary::Method::Embedding)),
        _ => options,
    })
}

/// Returns the settings' time limit as a duration.
pub(crate) fn time_limit(settings: &Settings) -> Option<Duration> {
    settings.clock.time_limit_ms.map(Duration::from_millis)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::argument_parsing::{Cli, Command};
    use clap::{CommandFactory, FromArgMatches};
    use deduxit::linear::search::Schedule;

    /// Returns the settings `prove` runs under with `args` before its
    /// sequent, and `--settings FILE` first where a file is given.
    fn prove_settings(file: Option<&Path>, args: &[&str]) -> Settings {
        let mut line = vec!["deduxit", "prove", "linear"];
        if let Some(file) = file {
            line.extend(["--settings", file.to_str().unwrap()]);
        }
        line.extend(args);
        line.push("A |- A");
        let matches = Cli::command().try_get_matches_from(line).unwrap();
        let Command::Prove { suite } = Cli::from_arg_matches(&matches).unwrap().command else {
            unreachable!("a prove command")
        };
        suite.args().settings(&Given::of(&matches)).unwrap()
    }

    /// A settings file is read over the defaults: a key it leaves out
    /// keeps the default, and one it holds replaces it.
    #[test]
    fn a_file_is_read_over_the_defaults() {
        let mut value = serde_json::to_value(defaults()).unwrap();
        over(
            &mut value,
            serde_json::json!({"linear": {"search": {"copies": 3}}, "limits": {"memory_bytes": null}}),
        );
        let settings: Settings = serde_json::from_value(value).unwrap();
        assert_eq!(settings.linear.search.copies, Some(3));
        assert_eq!(settings.limits.memory_bytes, None);
        assert_eq!(
            settings.linear.search.memo_limit,
            Options::DEFAULT_MEMO_LIMIT
        );
        assert_eq!(
            settings.linear.batch.workers,
            defaults().linear.batch.workers
        );
    }

    /// A settings file's key stands where no flag is given, and a flag
    /// given beside the file overrides it; a flag's default never does.
    #[test]
    fn flags_given_override_the_file() {
        let file =
            std::env::temp_dir().join(format!("deduxit-settings-{}.json", std::process::id()));
        std::fs::write(
            &file,
            r#"{"linear": {"search": {"copies": 0}}, "limits": {"work": 7}}"#,
        )
        .unwrap();
        let settings = |args: &[&str]| prove_settings(Some(&file), args);
        let read = settings(&["--memo-limit", "5"]);
        assert_eq!(
            (
                read.linear.search.copies,
                read.limits.work,
                read.linear.search.memo_limit
            ),
            (Some(0), Some(7), 5)
        );
        let overridden = settings(&["--copies", "3", "--work-limit", "none"]);
        assert_eq!(
            (overridden.linear.search.copies, overridden.limits.work),
            (Some(3), None)
        );
        std::fs::remove_file(&file).unwrap();
    }

    /// Returns the settings a whole command line runs under, as `main`
    /// makes them.
    fn settings_of(line: &[&str]) -> Settings {
        let matches = Cli::command().try_get_matches_from(line).unwrap();
        let given = Given::of(&matches);
        match Cli::from_arg_matches(&matches).unwrap().command {
            Command::Prove { suite } => suite.args().settings(&given).unwrap(),
            Command::Interact(args) => args.args().unwrap().settings(&given).unwrap(),
            Command::Check(args) => args.settings(&given).unwrap(),
            Command::Grade(args) => args.settings(&given).unwrap(),
            Command::Eliminate(args) => args.settings(&given).unwrap(),
            Command::Seq {
                command: crate::argument_parsing::SeqCommand::Print { suite },
            } => {
                let common = suite.common();
                of_print(
                    common.settings.path(),
                    common.memory_limit.0,
                    common.input.occurrence_limit.0,
                    match &suite {
                        crate::argument_parsing::PrintSuite::Linear(args) => {
                            Some(args.ill.ill_syntax)
                        }
                        _ => None,
                    },
                    &given,
                )
                .unwrap()
            }
            Command::Interpolate(args) => args.common.settings(&given).unwrap(),
            Command::Resolve(args) => args.settings(&given).unwrap(),
            Command::Herbrand(args) => args.settings(&given).unwrap(),
            Command::Seq {
                command: crate::argument_parsing::SeqCommand::Translate(args),
            } => args.common.settings(&given).unwrap(),
            Command::Seq {
                command: crate::argument_parsing::SeqCommand::Normalize(args),
            } => args.settings(&given).unwrap(),
            Command::Seq { .. } => {
                unreachable!("only `seq print`, `seq translate` and `seq normalize` read settings")
            }
            Command::Workspace { command } => workspace_settings(&command, &given),
            Command::Completions { .. } | Command::Man { .. } => {
                unreachable!("completions and man pages read no settings")
            }
            Command::Term { command } => match command {
                crate::argument_parsing::TermCommand::Check(args) => args.settings(&given).unwrap(),
                crate::argument_parsing::TermCommand::Reduce(args) => {
                    args.settings(&given).unwrap()
                }
                crate::argument_parsing::TermCommand::Infer(args) => args.settings(&given).unwrap(),
                crate::argument_parsing::TermCommand::Inhabit(args) => {
                    args.common.settings(&given).unwrap()
                }
                crate::argument_parsing::TermCommand::Enumerate(args) => {
                    args.common.settings(&given).unwrap()
                }
            },
        }
    }

    /// Returns the settings of a workspace's command that runs.
    fn workspace_settings(
        command: &crate::argument_parsing::WorkspaceCommand,
        given: &Given,
    ) -> Settings {
        use crate::argument_parsing::WorkspaceCommand::{Apply, Check, Run, Set};
        match command {
            Apply { common, .. } | Set { common, .. } => common.settings(given).unwrap(),
            Run { common, .. } | Check { common, .. } => common.settings(given).unwrap(),
            _ => unreachable!("the other workspace commands read no settings"),
        }
    }

    /// Every key a flag sets, on every command that reads settings: the
    /// file's value stands where the flag is not given and the flag's
    /// where it is, so that an argument's id and the name `Apply::set`
    /// asks about cannot drift apart unseen.
    #[test]
    fn each_flag_overrides_its_key_in_a_file() {
        // A line per key: the flag with its value, the key's place in the
        // settings' JSON, then the file's value and the flag's in JSON.
        const SEARCH: &str = r#"
            --bias factors          /linear/search/bias               "rarer"           "factors"
            --copies 4              /linear/search/copies             2                 4
            --forward-copies 7      /linear/search/forward_copies     5                 7
            --memo-limit 9          /linear/search/memo_limit         8                 9
            --classical-work 4      /linear/search/classical_work     3                 4
            --witness-depth 4       /linear/search/witness_depth      3                 4
            --instances 4           /linear/search/instances          3                 4
            --test-period 3         /linear/search/test_period        2                 3
            --schedule auto         /linear/search/schedule           "turns"           "auto"
            --jobs 3                /linear/search/jobs               2                 3
            --jobs 3                /clock/pool_after_ms       250               null
            --pool-after 1s         /clock/pool_after_ms       250               1000
            --deterministic         /linear/search/jobs               2                 1
            --deterministic         /clock/pool_after_ms       250               null
            --timeout 3s            /clock/time_limit_ms       5000              3000
            --memory-limit 2MiB     /limits/memory_bytes       1048576           2097152
            --recursion-limit 99    /limits/recursion_depth    77                99
            --work-limit 6          /limits/work               5                 6
            --occurrence-limit 12   /limits/occurrences        11                12
            --term-limit 12         /limits/terms              11                12
            --derivation-limit 3KiB /limits/derivation_bytes   1024              3072"#;
        const BOUNDS: &str = r#"
            --path-length 4         /ordinary/path_length      3                 4
            --model-size 4          /ordinary/model_size       3                 4
            --model-worlds 4        /ordinary/model_worlds     3                 4
            --restricted-backtracking /ordinary/restricted_backtracking false true"#;
        const PROVE: &str = r#"
            --engine focus          /linear/search/engine             "two-sided"       "focus"
            --fragment mall         /linear/search/fragment           "LL"              "MALL"
            --no-check              /linear/search/check              true              false
            --workers 3             /linear/batch/workers             2                 3
            --batch-memory 2MiB     /linear/batch/total_memory_bytes  1048576           2097152
            --compact never         /view/compact              "always"          "never"
            --cores within          /linear/batch/cores               "across"          "within"
            --batch-timeout 2s      /clock/batch_time_limit_ms 1000              2000
            --lambda-notation ascii /lambda/notation           "unicode"         "ascii"
            --lambda-types          /lambda/types              false             true"#;
        const PROVE_LINEAR: &str = r#"
            --mode affine           /linear/batch/mode                "intuitionistic"  "affine"
            --mode mix              /linear/batch/mode                "intuitionistic"  "mix"
            --mode intuitionistic-affine /linear/batch/mode           "intuitionistic"  "intuitionistic-affine"
            --mode cyclic           /linear/batch/mode                "intuitionistic"  "cyclic"
            --mode lambek           /linear/batch/mode                "intuitionistic"  "lambek"
            --mode lambek-star      /linear/batch/mode                "intuitionistic"  "lambek-star""#;
        const PROVE_ORDINARY: &str = r#"
            --structural admissible /view/structural           "explicit"        "admissible"
            --logic minimal --method ljt /ordinary/method      "embedding"       "ljt"
            --table-atoms 12        /limits/table_atoms        11                12"#;
        const PROVE_MODAL: &str = r#"
            --timeout 3s            /clock/time_limit_ms       5000              3000
            --memory-limit 2MiB     /limits/memory_bytes       1048576           2097152
            --work-limit 6          /limits/work               5                 6
            --occurrence-limit 12   /limits/occurrences        11                12
            --term-limit 12         /limits/terms              11                12
            --derivation-limit 3KiB /limits/derivation_bytes   1024              3072"#;
        const PROOF: &str = r#"
            --memory-limit 2MiB     /limits/memory_bytes       1048576           2097152
            --timeout 3s            /clock/time_limit_ms       5000              3000
            --work-limit 6          /limits/work               5                 6
            --occurrence-limit 12   /limits/occurrences        11                12
            --term-limit 12         /limits/terms              11                12
            --derivation-limit 3KiB /limits/derivation_bytes   1024              3072
            --compact never         /view/compact              "always"          "never""#;
        const CHECK: &str = r#"
            --table-atoms 12        /limits/table_atoms        11                12
            --layout fitch          /view/layout               "tree"            "fitch""#;
        const LAMBDA: &str = r#"
            --lambda-notation ascii /lambda/notation           "unicode"         "ascii"
            --lambda-types          /lambda/types              false             true"#;
        const ELIMINATE: &str = r#"
            --steps 4               /linear/cut/steps                 3                 4
            --node-limit 9          /linear/cut/nodes                 8                 9"#;
        const INTERACT: &str = r#"
            --invertible            /session/invertible    false             true
            --structural admissible /view/structural           "explicit"        "admissible"
            --lambda-notation ascii /lambda/notation           "unicode"         "ascii"
            --lambda-types          /lambda/types              false             true"#;
        const PRINT: &str = r#"
            --memory-limit 2MiB     /limits/memory_bytes       1048576           2097152
            --occurrence-limit 12   /limits/occurrences        11                12"#;
        const ILL: &str = r#"
            --ill-syntax one-sided  /linear/input/intuitionistic      "strict"          "one-sided""#;
        const TRANSFORM: &str = r#"
            --memory-limit 2MiB     /limits/memory_bytes       1048576           2097152
            --timeout 3s            /clock/time_limit_ms       5000              3000
            --work-limit 6          /limits/work               5                 6
            --occurrence-limit 12   /limits/occurrences        11                12
            --term-limit 12         /limits/terms              11                12"#;
        const NORMALIZE: &str = r#"
            --form-limit 12         /limits/form_occurrences   11                12"#;
        let file = std::env::temp_dir().join(format!(
            "deduxit-settings-flags-{}.json",
            std::process::id()
        ));
        let path = file.to_str().unwrap();
        for (command, operand, table) in [
            (
                &["prove", "linear"][..],
                "A |- A",
                [SEARCH, PROVE, PROVE_LINEAR, ILL].concat(),
            ),
            (
                &["prove", "ordinary"],
                "a |- a",
                [SEARCH, BOUNDS, PROVE, PROVE_ORDINARY].concat(),
            ),
            (&["prove", "modal"], "p |- p", PROVE_MODAL.to_owned()),
            (
                &["interact", "linear"],
                "A |- A",
                [SEARCH, INTERACT, ILL].concat(),
            ),
            (&["check"], "proof.json", [PROOF, CHECK, LAMBDA].concat()),
            (&["eliminate"], "proof.json", [PROOF, ELIMINATE].concat()),
            (&["seq", "print", "linear"], "A |- A", [PRINT, ILL].concat()),
            (&["seq", "print", "ordinary"], "a |- a", PRINT.to_owned()),
            (&["seq", "translate"], "a", TRANSFORM.to_owned()),
            (&["seq", "normalize"], "a", [TRANSFORM, NORMALIZE].concat()),
            (&["resolve"], "a", [TRANSFORM, NORMALIZE].concat()),
            (&["herbrand"], "a", [TRANSFORM, NORMALIZE].concat()),
            (&["interpolate"], "a |- a", TRANSFORM.to_owned()),
            (&["grade"], "a |- a", [TRANSFORM, ILL].concat()),
        ] {
            let cases: Vec<(Vec<&str>, &str, Value, Value)> = table
                .lines()
                .filter(|line| !line.trim().is_empty())
                .map(|line| {
                    let words: Vec<&str> = line.split_whitespace().collect();
                    let at = words.iter().position(|w| w.starts_with('/')).unwrap();
                    let json = |w: &str| serde_json::from_str(w).unwrap();
                    (
                        words[..at].to_vec(),
                        words[at],
                        json(words[at + 1]),
                        json(words[at + 2]),
                    )
                })
                .collect();
            let mut written = Value::Object(serde_json::Map::new());
            for (_, key, value, _) in &cases {
                let (object, field) = key.rsplit_once('/').unwrap();
                let mut at = &mut written;
                for part in object.split('/').skip(1) {
                    at = at
                        .as_object_mut()
                        .unwrap()
                        .entry(part)
                        .or_insert(Value::Object(serde_json::Map::new()));
                }
                at[field] = value.clone();
            }
            std::fs::write(&file, written.to_string()).unwrap();
            let read = |flag: &[&str]| {
                let line = [
                    &["deduxit"],
                    command,
                    &["--settings", path],
                    flag,
                    &[operand],
                ]
                .concat();
                serde_json::to_value(settings_of(&line)).unwrap()
            };
            let unflagged = read(&[]);
            for (flag, key, in_file, by_flag) in &cases {
                let without = format!("{command:?} without {flag:?}");
                assert_eq!(unflagged.pointer(key), Some(in_file), "{without}");
                assert_eq!(
                    read(flag).pointer(key),
                    Some(by_flag),
                    "{command:?} {flag:?}"
                );
            }
        }
        std::fs::remove_file(&file).unwrap();
    }

    /// A settings file's `ordinary` applies under `prove ordinary` alone,
    /// whose `--logic` names the logic, classical by default: the settings
    /// hold none, so a file's `ordinary.logic` is refused as any unknown
    /// key, and its translation is taken unless `--translation` names
    /// another.
    #[test]
    fn ordinary_applies_under_logic_alone() {
        use deduxit::ordinary::{Logic, Translation};
        let file = std::env::temp_dir().join(format!(
            "deduxit-settings-ordinary-{}.json",
            std::process::id()
        ));
        std::fs::write(&file, r#"{"ordinary": {"translation": "cbv"}}"#).unwrap();
        let ordinary_of = |suite: &str, args: &[&str]| {
            let line = [
                &[
                    "deduxit",
                    "prove",
                    suite,
                    "--settings",
                    file.to_str().unwrap(),
                ],
                args,
                &["a -> a"],
            ]
            .concat();
            let matches = Cli::command().try_get_matches_from(line).unwrap();
            let Command::Prove { suite } = Cli::from_arg_matches(&matches).unwrap().command else {
                unreachable!("a prove command")
            };
            let prove = suite.args();
            let settings = prove.settings(&Given::of(&matches)).unwrap();
            ordinary(&settings, &prove.logic, prove.image).map(|o| (o.logic, o.translation))
        };
        let suite = "linear";
        assert_eq!(ordinary_of(suite, &[]), None);
        let suite = "ordinary";
        assert_eq!(
            ordinary_of(suite, &[]),
            Some((Logic::Classical, Some(Translation::CallByValue)))
        );
        assert_eq!(
            ordinary_of(suite, &["--logic", "intuitionistic"]),
            Some((Logic::Intuitionistic, Some(Translation::CallByValue)))
        );
        assert_eq!(
            ordinary_of(suite, &["--logic", "intuitionistic", "--translation", "01"]),
            Some((Logic::Intuitionistic, Some(Translation::ZeroOne)))
        );
        std::fs::write(&file, r#"{"ordinary": {"logic": "classical"}}"#).unwrap();
        let error = read(Some(&file)).unwrap_err();
        assert!(
            format!("{error:#}").contains("unknown field `logic`"),
            "{error:#}"
        );
        std::fs::remove_file(&file).unwrap();
    }

    /// Every id a command asks `Apply::set` about is an argument of that
    /// command, so that a flag given on the command line can be found.
    #[test]
    fn every_id_asked_is_an_argument() {
        use clap::Parser;
        let cli = Cli::command();
        for line in [
            &["deduxit", "prove", "linear", "A |- A"][..],
            &["deduxit", "prove", "ordinary", "a |- a"],
            &["deduxit", "prove", "modal", "p |- p"],
            &["deduxit", "interact", "linear", "A |- A"],
            &["deduxit", "interact", "ordinary", "a |- a"],
            &["deduxit", "interact", "--state", "saved.json"],
            &["deduxit", "check", "proof.json"],
            &["deduxit", "grade", "A |- A"],
            &["deduxit", "eliminate", "proof.json"],
            &["deduxit", "seq", "print", "linear", "A |- A"],
            &["deduxit", "seq", "translate", "a"],
            &["deduxit", "seq", "normalize", "a"],
            &["deduxit", "interpolate", "a |- a"],
            &["deduxit", "herbrand", "a |- a"],
            &[
                "deduxit",
                "workspace",
                "apply",
                "w.json",
                "0",
                "ordinary.decide",
            ],
            &["deduxit", "workspace", "run", "w.json"],
        ] {
            ASKED.with_borrow_mut(Vec::clear);
            let given = Given::default();
            match Cli::try_parse_from(line).unwrap().command {
                Command::Prove { suite } => drop(suite.args().settings(&given).unwrap()),
                Command::Interact(args) => drop(args.args().unwrap().settings(&given).unwrap()),
                Command::Check(args) => drop(args.settings(&given).unwrap()),
                Command::Grade(args) => drop(args.settings(&given).unwrap()),
                Command::Eliminate(args) => drop(args.settings(&given).unwrap()),
                Command::Interpolate(args) => drop(args.common.settings(&given).unwrap()),
                Command::Resolve(args) => drop(args.settings(&given).unwrap()),
                Command::Herbrand(args) => drop(args.settings(&given).unwrap()),
                Command::Seq {
                    command: crate::argument_parsing::SeqCommand::Translate(args),
                } => drop(args.common.settings(&given).unwrap()),
                Command::Seq {
                    command: crate::argument_parsing::SeqCommand::Normalize(args),
                } => drop(args.settings(&given).unwrap()),
                Command::Seq { .. } => drop(of_print(None, None, None, None, &given).unwrap()),
                Command::Workspace { command } => drop(workspace_settings(&command, &given)),
                Command::Completions { .. } | Command::Man { .. } => {
                    unreachable!("completions and man pages read no settings")
                }
                Command::Term { command } => match command {
                    crate::argument_parsing::TermCommand::Check(args) => {
                        drop(args.settings(&given).unwrap());
                    }
                    crate::argument_parsing::TermCommand::Reduce(args) => {
                        drop(args.settings(&given).unwrap());
                    }
                    crate::argument_parsing::TermCommand::Infer(args) => {
                        drop(args.settings(&given).unwrap());
                    }
                    crate::argument_parsing::TermCommand::Inhabit(args) => {
                        drop(args.common.settings(&given).unwrap());
                    }
                    crate::argument_parsing::TermCommand::Enumerate(args) => {
                        drop(args.common.settings(&given).unwrap());
                    }
                },
            }
            let mut cli = cli.clone();
            cli.build();
            let mut leaf = &cli;
            for word in &line[1..] {
                if let Some(sub) = leaf.find_subcommand(word) {
                    leaf = sub;
                }
            }
            let ids: HashSet<&str> = leaf.get_arguments().map(|a| a.get_id().as_str()).collect();
            let asked = ASKED.with_borrow(Clone::clone);
            assert!(!asked.is_empty(), "{line:?}");
            for id in asked {
                assert!(ids.contains(id.as_str()), "{id} is no argument of {line:?}");
            }
        }
    }

    /// The library's own settings, as a front end keeps them, read as a
    /// file; its `linear.batch.mode` is the batch's unless --mode is given;
    /// and the file is never standard input, which carries the input.
    #[test]
    fn a_file_is_the_library_s_settings() {
        let file =
            std::env::temp_dir().join(format!("deduxit-settings-keys-{}.json", std::process::id()));
        let mut kept = Settings::default();
        kept.linear.batch.mode = Some(deduxit::linear::Mode::CLASSICAL.with_affine());
        std::fs::write(&file, serde_json::to_string(&kept).unwrap()).unwrap();
        let mode = |args: &[&str]| prove_settings(Some(&file), args).linear.batch.mode;
        assert_eq!(mode(&[]), kept.linear.batch.mode);
        assert_eq!(
            mode(&["--mode", "intuitionistic"]),
            Some(deduxit::linear::Mode::INTUITIONISTIC)
        );
        std::fs::remove_file(&file).unwrap();
        let error = read(Some(Path::new("-"))).unwrap_err().to_string();
        assert!(error.contains("standard input"), "{error}");
    }

    /// The search flags set their keys: `--deterministic` wins over
    /// `--jobs` and `--pool-after`, `--jobs` alone starts its threads at
    /// once, and `--pool-after` beside it makes them wait.
    #[test]
    fn search_flags_set_their_keys() {
        let settings = |args: &[&str]| prove_settings(None, args);
        let one = settings(&["--deterministic", "--jobs", "8", "--pool-after", "1s"]);
        assert_eq!(
            (
                one.linear.search.jobs,
                one.linear.search.schedule,
                one.clock.pool_after_ms
            ),
            (Jobs::Count(1), Schedule::Turns, None)
        );
        // The batch's flags set their keys, so a flag ignored fails here
        // where a batch's verdicts could not tell.
        let batch = settings(&[
            "--cores",
            "within",
            "--batch-memory",
            "1GiB",
            "--workers",
            "3",
        ]);
        assert_eq!(
            (
                batch.linear.batch.cores,
                batch.linear.batch.total_memory_bytes,
                batch.linear.batch.workers
            ),
            (Cores::Within, Some(1 << 30), 3)
        );
        let eight = settings(&["--jobs", "8"]);
        assert_eq!(
            (eight.linear.search.jobs, eight.clock.pool_after_ms),
            (Jobs::Count(8), None)
        );
        let later = settings(&["--jobs", "8", "--pool-after", "250ms"]);
        assert_eq!(later.clock.pool_after_ms, Some(250));
        let default = settings(&[]);
        assert_eq!(
            default.linear.search.jobs,
            Settings::default().linear.search.jobs
        );
        assert_eq!(
            default.clock.pool_after_ms,
            Some(deduxit::Clock::DEFAULT_POOL_AFTER_MS)
        );
    }

    /// The threads a search gets: one when deterministic, a count from
    /// the start, and every thread after the default wait by default.
    #[test]
    fn threads_follow_the_settings() {
        let mut one = Settings::default().with_linear(
            deduxit::settings::Linear::default().with_search(Options::default().with_jobs(1)),
        );
        one.clock.pool_after_ms = None;
        assert_eq!(
            Threads::of(&one),
            Threads {
                jobs: 1,
                alone: None
            }
        );
        let auto = Threads::of(&Settings::default());
        let machine = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
        assert_eq!(auto.jobs, machine.min(Options::MAX_JOBS));
        assert_eq!(
            auto.alone,
            (auto.jobs > 1).then(|| Duration::from_millis(deduxit::Clock::DEFAULT_POOL_AFTER_MS))
        );
    }
}
