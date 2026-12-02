// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! What the modules of calls share: the registry of the operations the
//! page runs, reading a document, writing an answer, and running a
//! protocol operation for its drawing or text.

use std::sync::LazyLock;

use crate::Failure;
use deduxit::protocol::{Registry, lambda, linear, modal, ordinary, rules};
use deduxit::{Settings, wire};
use serde::{Deserialize, Serialize};

/// The ordinary suite with what the page runs of it: the workspace's
/// proofs, translations and embeddings into linear logic, and the
/// decisions a translation's check asks for.
static ORDINARY: ordinary::Ordinary = ordinary::Ordinary::only(&[
    ordinary::DECIDE,
    ordinary::START,
    ordinary::TRANSLATE,
    ordinary::EMBED,
]);

/// The linear suite with what the page runs of it: a proof of an
/// embedding's image in the workspace, and the search an embedding's
/// check asks for.
static LINEAR: linear::Linear = linear::Linear::only(&[linear::PROVE, linear::START]);

/// The suite of modal logic with what the modal tab and the workspace
/// run of it.
static MODAL: modal::Modal = modal::Modal::only(&[
    modal::DECIDE,
    modal::COUNTERMODEL,
    modal::EVALUATE,
    modal::CALCULUS,
    modal::DRAW,
    modal::EXPORT,
]);

/// The suite of lambda-terms with what the tab of lambda-terms runs of
/// it.
static LAMBDA: lambda::Lambda = lambda::Lambda::only(&[
    lambda::CHECK,
    lambda::REDUCE,
    lambda::INFER,
    lambda::RENDER,
    lambda::INHABIT,
    lambda::ENUMERATE,
    lambda::DRAW,
    lambda::EXPORT,
]);

/// The suite of calculi given as data, which the page proves in step by
/// step alone.
static RULES: rules::Rules = rules::Rules::only(&[]);

/// Returns the registry of the suites in the page's order, each with the
/// operations the page runs: the module links no other operation's code.
/// Every protocol call and the workspace's runs go through it.
pub(crate) fn registry() -> &'static Registry {
    /// The registry, made at the first call.
    static REGISTRY: LazyLock<Registry> = LazyLock::new(|| {
        Registry::new(&[&ORDINARY, &LINEAR, &MODAL, &LAMBDA, &RULES])
            .expect("the suites, their operations and kinds have names of their own")
    });
    &REGISTRY
}

/// Reads a document of the wire forms within the settings' limits.
pub(crate) fn document<T: wire::Readable>(input: &str, settings: &Settings) -> Result<T, Failure> {
    wire::read(input, &settings.limits).map_err(Failure::from)
}

/// Writes a value as JSON.
pub(crate) fn written(value: &impl Serialize) -> Result<String, Failure> {
    serde_json::to_string(value).map_err(Failure::json)
}

/// Runs a protocol operation under the tab's settings and returns its
/// output.
pub(crate) fn ran(
    operation: &str,
    inputs: &[&str],
    parameters: &str,
    settings: &Settings,
) -> Result<String, Failure> {
    Ok(registry()
        .run(operation, inputs, parameters, settings, crate::unstopped())?
        .value)
}

/// The protocol's `drawing` form.
#[derive(Deserialize)]
struct Drawing {
    /// The SVG text.
    svg: String,
}

/// The protocol's `text` form.
#[derive(Deserialize)]
struct Text {
    /// The text.
    text: String,
}

/// Returns the SVG of a `drawing` an operation answered.
pub(crate) fn svg(drawn: &str) -> Result<String, Failure> {
    let drawing: Drawing = serde_json::from_str(drawn).map_err(Failure::json)?;
    Ok(drawing.svg)
}

/// Returns the text of a `text` an operation answered.
pub(crate) fn text(written: &str) -> Result<String, Failure> {
    let text: Text = serde_json::from_str(written).map_err(Failure::json)?;
    Ok(text.text)
}
