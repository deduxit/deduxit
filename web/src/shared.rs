// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! What the modules of calls share: reading a document, writing an
//! answer, and running a protocol operation for its drawing or text.

use crate::Failure;
use deduxit::{Settings, protocol, wire};
use serde::{Deserialize, Serialize};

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
    Ok(protocol::run(operation, inputs, parameters, settings, crate::unstopped())?.value)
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
