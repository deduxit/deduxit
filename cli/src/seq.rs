// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! `seq print`, `seq json` and `seq fragment`: a sequent printed, written
//! as JSON, or named by its fragment.

use crate::argument_parsing::{
    Format, JsonSuite, LogicArgs, PrintCommon, PrintSuite, SeqCommand, SequentFormat,
};
use crate::settings::{self, Given};
use crate::{Status, exit_on_interrupt, io, show, style};
use anyhow::{Result, bail};
use deduxit::Settings;
use deduxit::linear::{IllSequent, InputOptions, Mode, Sequent};
use std::io::Write as _;

/// Runs a `seq` command.
///
/// # Errors
///
/// An input that cannot be read or is no sequent, a settings file or a
/// style that cannot be read, an output that cannot be made, and a
/// drawing the memory bound refuses.
pub(crate) fn run(command: &SeqCommand, given: &Given) -> Result<Status> {
    match command {
        SeqCommand::Translate(args) => return crate::transform::translate(args, given),
        SeqCommand::Normalize(args) => return crate::transform::normalize(args, given),
        SeqCommand::Print { suite } => print(suite, given)?,
        SeqCommand::Json { suite } => json(suite)?,
        SeqCommand::Fragment {
            input,
            mode,
            memory_limit,
        } => {
            let limits = io::bound(input.most()).with_memory_bytes(memory_limit.0);
            let fragment = input
                .sequent(&limits, &InputOptions::default(), Mode::CLASSICAL)?
                .fragment();
            io::write(None, fragment.name_in(mode.mode()))?;
        }
    }
    Ok(Status::Yes)
}

/// Runs `seq print`: the sequent of the suite named, or with `seq print
/// ordinary --image` its image in linear logic.
fn print(suite: &PrintSuite, given: &Given) -> Result<()> {
    exit_on_interrupt();
    let common = suite.common();
    let input = &common.input;
    let settings = settings::of_print(
        common.settings.path(),
        common.memory_limit.0,
        input.occurrence_limit.0,
        match suite {
            PrintSuite::Linear(args) => Some(args.ill.ill_syntax),
            PrintSuite::Ordinary(_) | PrintSuite::Modal(_) => None,
        },
        given,
    )?;
    let (sequent, mode) = match suite {
        PrintSuite::Ordinary(args) if args.image => {
            let logic = LogicArgs {
                logic: Some(args.logic.unwrap_or(deduxit::ordinary::Logic::Classical)),
                translation: args.translation,
            };
            let options = settings::ordinary(&settings, &logic, false).expect("the logic is named");
            let image = input.image(&options, &settings.limits)?.1;
            let mode = image.mode();
            (image.sequent().clone(), mode)
        }
        PrintSuite::Ordinary(_) => {
            let sequent = input.ordinary(&settings.limits)?;
            return as_text(common, &sequent.to_string());
        }
        PrintSuite::Modal(_) => {
            let sequent = input.modal(&settings.limits)?;
            return as_text(common, &sequent.to_string());
        }
        PrintSuite::Linear(args) => {
            // A sequent of the Lambek calculus prints whether or not it has
            // a hypothesis.
            let mode = match args.mode.mode() {
                Mode::LAMBEK => Mode::LAMBEK.with_empty_antecedents(),
                mode => mode,
            };
            (
                input.sequent(&settings.limits, &settings.linear.input, mode)?,
                mode,
            )
        }
    };
    drawn(common, &settings, &sequent, mode)
}

/// Writes the text of a sequent of ordinary or modal logic, which is
/// printed as text alone.
fn as_text(common: &PrintCommon, text: &str) -> Result<()> {
    if common.format != SequentFormat::Text {
        bail!(
            "a sequent of ordinary or modal logic prints as text; seq print ordinary --image \
             prints its image in linear logic in every format"
        );
    }
    show::form(common.standalone, false)?;
    io::write(common.output.as_deref(), text)
}

/// Writes a sequent of linear logic in the format asked for.
fn drawn(common: &PrintCommon, settings: &Settings, sequent: &Sequent, mode: Mode) -> Result<()> {
    let format = common.format;
    show::form(common.standalone, Format::from(format).has_document())?;
    let written = Format::from(format);
    let binary = written.is_binary().then_some(written);
    let styles = style::read(
        &settings.export,
        &common.style,
        None,
        written.style_key(),
        common.standalone,
    )?;
    let text = show::sequent_in(sequent, mode, format, &styles, &settings.limits)?;
    let output = common.output.as_deref();
    match binary {
        None => io::write(output, &text)?,
        Some(format) => {
            show::for_terminal(format, output)?;
            // The sequent is all the output: a render the bound refuses is
            // an error.
            let memory = settings.limits.memory_bytes;
            let bytes = match show::render(text, format, &styles, memory, &|| false)? {
                show::Rendered::Bytes(bytes) => bytes,
                show::Rendered::Refused(line) => bail!("{line}"),
                show::Rendered::Stopped => unreachable!("nothing stops it"),
            };
            let mut out = io::Output::open(output, true)?;
            out.stream().write_all(&bytes)?;
            out.finish()?;
        }
    }
    Ok(())
}

/// Runs `seq json`: the sequent of the suite named as JSON.
fn json(suite: &JsonSuite) -> Result<()> {
    let common = suite.common();
    let input = &common.input;
    let limits = io::bound(input.most()).with_memory_bytes(common.memory_limit.0);
    let written = match suite {
        JsonSuite::Ordinary(_) => serde_json::to_string(&input.ordinary(&limits)?)?,
        JsonSuite::Modal(_) => serde_json::to_string(&input.modal(&limits)?)?,
        JsonSuite::Linear(args) => {
            let mode = args.mode.mode();
            if mode.is_intuitionistic() && !mode.is_ordered() {
                if args.optimize {
                    bail!("--optimize sorts a one-sided sequent: leave it out in {mode} mode");
                }
                let read = InputOptions::default().with_intuitionistic(args.ill.ill_syntax);
                let sequent = input.sequent(&limits, &read, mode)?;
                let sequent = IllSequent::read_one_sided(sequent.clone(), &limits)
                    .map_err(|e| crate::prove::describe(e, &sequent))?;
                serde_json::to_string(&sequent)?
            } else {
                // The ordered modes read the text as cyclic linear logic
                // does; the others as classical linear logic.
                let read_in = if mode.is_ordered() {
                    Mode::CYCLIC
                } else {
                    Mode::CLASSICAL
                };
                let mut sequent = input.sequent(&limits, &InputOptions::default(), read_in)?;
                if args.optimize {
                    sequent.optimize();
                }
                serde_json::to_string(&sequent)?
            }
        }
    };
    io::write(common.output.as_deref(), &written)
}
