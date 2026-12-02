// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! What the module tells the page of its suites (`about`) and the
//! protocol's forms, under WebAssembly in Node and as ordinary tests
//! elsewhere.

use deduxit_web::{calls, ordinary, session};
use serde_json::{Value, json};
use wasm_bindgen_test::wasm_bindgen_test;

/// Reads a call's JSON.
fn value(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

/// The module's exports, as `lib.rs` declares them.
const EXPORTS: &str = include_str!("../src/lib.rs");

/// The JSON Schema of the wire forms, which the manual publishes.
const SCHEMA: &str = include_str!("../../docs/src/wire.schema.json");

#[wasm_bindgen_test(unsupported = test)]
fn the_schema_describes_every_kind_s_form() {
    let schema = value(SCHEMA);
    let catalogue = serde_json::to_value(deduxit::protocol::catalogue()).unwrap();
    let kinds = catalogue["suites"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|suite| suite["kinds"].as_array().unwrap())
        .chain(catalogue["shared"].as_array().unwrap());
    for kind in kinds {
        let form = kind["form"].as_str().unwrap();
        assert!(
            schema["$defs"][form].is_object(),
            "{}'s form {form} is not in the schema",
            kind["name"]
        );
    }
}

/// `about` says which suites prove step by step, and every session call
/// is one export with the suite as its first argument.
#[wasm_bindgen_test(unsupported = test)]
fn about_names_the_suites_with_sessions() {
    let about = value(&calls::about());
    let stepped: Vec<&str> = about["suites"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|suite| suite["session"] == json!(true))
        .map(|suite| suite["suite"].as_str().unwrap())
        .collect();
    assert_eq!(stepped, ["ordinary", "linear", "rules"]);
    for call in [
        "start",
        "view",
        "candidates",
        "apply",
        "undo",
        "close",
        "hint",
    ] {
        assert!(
            EXPORTS.contains(&format!("pub fn {call}(\n        suite: &str,"))
                || EXPORTS.contains(&format!("pub fn {call}(suite: &str,")),
            "{call} is no export with the suite first"
        );
    }
    let refused = value(&session::start("modal", "|- p", "K", "").unwrap_err().0);
    assert_eq!(refused["code"], json!("invalid_option"));
}

#[wasm_bindgen_test(unsupported = test)]
fn every_view_says_its_layout() {
    let linear = session::start("linear", "A |- A", "classical", "").unwrap();
    assert_eq!(value(&linear)["view"]["layout"], json!("tree"));
    let session = session::start("ordinary", "a |- a", "intuitionistic", "").unwrap();
    assert_eq!(value(&session)["view"]["layout"], json!("tree"));
    let derivation = session::start("rules", "a |- a", "LJ", "").unwrap();
    assert_eq!(value(&derivation)["view"]["layout"], json!("tree"));
    let fitch = r#"{"view": {"layout": "fitch"}}"#;
    let session = value(&derivation)["session"].to_string();
    assert_eq!(
        value(&session::view("rules", &session, fitch).unwrap())["layout"],
        json!("list")
    );
}

#[wasm_bindgen_test(unsupported = test)]
fn the_ordinary_suite_reads_and_certifies() {
    let read = value(&ordinary::read("a, a -> b |- b", "intuitionistic", "").unwrap());
    assert_eq!(read["kind"], json!("sequent"));
    assert_eq!(read["text"], json!("a, a → b ⊢ b"));
    // Two formulas right of ⊢ are refused outside classical logic.
    let refused = ordinary::read("|- a, b", "minimal", "").unwrap_err();
    assert_eq!(value(&refused.0)["code"], json!("succedents"));
    // An outcome's certificate: a valid one's derivation, a refuted one's
    // countermodel.
    let settings = r#"{"ordinary": {"method": "ljt"}}"#;
    let session = value(&session::start("ordinary", "a |- a", "intuitionistic", settings).unwrap());
    let closed =
        value(&session::close("ordinary", &session["session"].to_string(), 0, "").unwrap());
    let certificate = ordinary::certificate(&closed["outcome"].to_string(), "").unwrap();
    assert!(certificate.contains("Proof."));
    let session = value(&session::start("ordinary", "a \\/ b |- a", "intuitionistic", "").unwrap());
    let closed =
        value(&session::close("ordinary", &session["session"].to_string(), 0, "").unwrap());
    let certificate = ordinary::certificate(&closed["outcome"].to_string(), "").unwrap();
    assert!(certificate.contains("Proof."));
}
