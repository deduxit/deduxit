// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The LaTeX, Typst, SVG and Rocq exports through the public API.
//! Derivations are pinned as standalone documents in `tests/snapshots/`,
//! which the flake's `export` check compiles and renders and its `rocq`
//! check runs through Rocq against NanoYalla, and the certificates for
//! deduxit's own Rocq library in `tests/snapshots/deduxit/`, which its
//! `rocq-deduxit` check compiles; run with `BLESS=1` to rewrite them after
//! an intended change, and review the diff.

#![cfg(all(
    feature = "parse",
    feature = "interactive",
    feature = "latex",
    feature = "rocq",
    feature = "svg",
    feature = "typst"
))]

use deduxit::export::rocq::{self, Kernel, Unsupported};
use deduxit::export::svg::{
    self, Conclusions, MathFont, NetDrawing, NetLook, Premises, Style, WhyNot,
};
use deduxit::export::{Drawable, Form, latex, typst};
use deduxit::linear::proofs::{Compact, Sides};
use deduxit::linear::{Named, Rule, Sequent, Verdict, prove};
use deduxit::session::GoalId;
use deduxit::view::{Labels, OpenGoal, ViewOptions};
use deduxit::{Error, Refusal};
use deduxit::{
    Limits,
    linear::{
        ClassicalSequent, Criterion, CutFormula, Derivation, Forest, IllSequent, Inference,
        InputOptions, Interactive, MellStructure, Mode, OccId, Options, Order, Parts, Placed,
        Proof, ProofStructure, Step, TwoSided, VertexId,
    },
};
use std::collections::BTreeSet;
use std::path::Path;

/// Compares `actual` with the snapshot `name`, or writes it there when the
/// environment sets `BLESS`.
fn snapshot(name: &str, actual: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/snapshots")
        .join(name);
    if std::env::var_os("BLESS").is_some() {
        std::fs::write(&path, format!("{actual}\n")).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}; run with BLESS=1", path.display()));
    assert_eq!(actual, expected.trim_end_matches('\n'), "{name}");
}

/// Pins a derivation, or a view of one, in every target as the snapshots
/// `name.tex`, `name.typ` and `name.svg`.
fn pin<'a>(name: &str, derivation: impl Into<Drawable<'a>> + Copy) {
    let mut latex = latex::Options::default();
    latex.form = Form::Standalone;
    snapshot(
        &format!("{name}.tex"),
        &written(|out| latex::write(derivation, &latex, out, |_| false)),
    );
    let mut typst = typst::Options::default();
    typst.form = Form::Standalone;
    snapshot(
        &format!("{name}.typ"),
        &written(|out| typst::write(derivation, &typst, out, |_| false)),
    );
    snapshot(
        &format!("{name}.svg"),
        &written(|out| svg::write(derivation, &Style::default(), out, |_| false)),
    );
}

/// Returns a proof of `input` in `mode`.
fn proof(input: &str, mode: Mode) -> Proof {
    let sequent: Sequent = input.parse().unwrap();
    let outcome = prove(&sequent, mode, &Options::default()).unwrap();
    let Verdict::Proved(proof) = outcome.into_verdict() else {
        panic!("{input} is provable");
    };
    *proof
}

/// Returns a proof of `input` in `mode` with a cut on `formula` at its
/// root, the formulas at `left` going to the cut's first premise, both
/// premises closed by the search.
fn cut_proof(input: &str, mode: Mode, formula: &str, left: &[usize]) -> Proof {
    let limits = Limits::default();
    let sequent = if mode.is_intuitionistic() {
        IllSequent::parse_within(input, &limits)
            .unwrap()
            .into_sequent()
    } else {
        input.parse().unwrap()
    };
    let mut session = Interactive::new(&sequent, mode).unwrap();
    let root = session.goals().next().unwrap();
    let formula = CutFormula::parse_within(formula, mode, &InputOptions::default(), &limits);
    session.cut(root, &formula.unwrap(), left, &limits).unwrap();
    for (_, closed) in session.close_all(
        &Options::default(),
        &ViewOptions::default(),
        &limits,
        |_| false,
    ) {
        assert!(closed.unwrap().grafted.is_ok());
    }
    session.finished(&limits, |_| false).unwrap()
}

/// Pins a derivation's certificates as the snapshots `name.v`, for
/// NanoYalla, and `deduxit/name.v`, for deduxit's library.
fn pin_certificate(name: &str, derivation: &Derivation) {
    let options = rocq::Options::default()
        .with_form(Form::Standalone)
        .with_kernel(Some(Kernel::NanoYalla));
    let script = certificate(|out| rocq::write(derivation, &options, out, |_| false));
    snapshot(&format!("{name}.v"), &script.unwrap());
    pin_deduxit(name, derivation);
}

/// Pins a derivation's certificate for deduxit's library as the snapshot
/// `deduxit/name.v`.
fn pin_deduxit(name: &str, derivation: &Derivation) {
    let options = rocq::Options::default()
        .with_form(Form::Standalone)
        .with_kernel(Some(Kernel::Deduxit));
    let script = certificate(|out| rocq::write(derivation, &options, out, |_| false));
    snapshot(&format!("deduxit/{name}.v"), &script.unwrap());
}

/// Proves `input` in `mode` and pins its derivation, two-sided in
/// intuitionistic mode, and its certificate.
fn pin_proof(name: &str, input: &str, mode: Mode) {
    let proof = proof(input, mode);
    let derivation = if mode.is_intuitionistic() {
        proof.derivation_within(
            &ViewOptions::default().with_sides(Sides::Two),
            &Limits::default(),
            |_| false,
        )
    } else {
        proof.derivation()
    };
    let derivation = derivation.unwrap();
    pin(name, &derivation);
    pin_certificate(name, &derivation);
}

/// The default limits but no bound on a drawing's size.
fn unbounded() -> Limits {
    Limits::default().with_derivation_bytes(None)
}

/// The default limits with a drawing's size bounded by `bytes`.
fn bounded(bytes: u64) -> Limits {
    Limits::default().with_derivation_bytes(Some(bytes))
}

/// What a target's `write` makes of a derivation, as a string.
fn written(write: impl FnOnce(&mut String) -> Result<(), deduxit::Error>) -> String {
    let mut out = String::new();
    write(&mut out).expect("a string takes any text and nothing stops");
    out
}

/// What Rocq's `write` makes of a derivation, or why it has no
/// certificate.
fn certificate(
    write: impl FnOnce(&mut String) -> Result<(), deduxit::Error>,
) -> Result<String, Unsupported> {
    let mut out = String::new();
    match write(&mut out) {
        Ok(()) => Ok(out),
        Err(deduxit::Error::NoCertificate(unsupported)) => Err(unsupported),
        Err(error) => panic!("{error}"),
    }
}

/// Derivations of each fragment, one-sided and two-sided, as ebproof,
/// curryst and SVG trees, and as Rocq scripts.
#[test]
fn derivations() {
    pin_proof("mll", "A * B |- B * A", Mode::CLASSICAL);
    pin_proof("mall", "A + B, 1 |- B + A", Mode::CLASSICAL);
    pin_proof("mell", "!A, !B |- !(A * A)", Mode::CLASSICAL);
    pin_proof("ill", "1, A & B, B -o C |- C", Mode::INTUITIONISTIC);
}

/// A tree higher than curryst sets is laid out by deduxit's own Typst
/// code, which the `export` check compiles at 41 inferences high; the
/// own layout of a proof in progress draws its open goal under dots.
#[test]
fn typst_layout() {
    let bots = vec!["bot"; 30].join(", ");
    let input = format!("|- {bots}, 1 * (1 * (1 * (1 * (1 * (1 * (1 * (1 * (1 * (1 * 1)))))))))");
    let high = proof(&input, Mode::CLASSICAL);
    let high = high.derivation().unwrap();
    let mut options = typst::Options::default();
    options.form = Form::Standalone;
    let text = written(|out| typst::write(&high, &options, out, |_| false));
    assert!(text.contains("#context"), "past curryst's height");
    snapshot("high.typ", &text);
    let sequent: Sequent = "A, A -o B |- B".parse().unwrap();
    let mut state = Interactive::new(&sequent, Mode::INTUITIONISTIC).unwrap();
    let goals = state
        .apply(
            GoalId::new(0),
            &Step::new(1, "⊸L".parse::<Named>().unwrap()).left(&[0]),
        )
        .unwrap();
    state.apply(goals[0], &Step::new(0, Rule::Ax)).unwrap();
    options.layout = typst::Layout::Deduxit;
    snapshot(
        "open-deduxit.typ",
        &written(|out| typst::write(&state.derivation().unwrap(), &options, out, |_| false)),
    );
}

/// A derivation of LJ read back from the linear proof of its image is
/// drawn two-sided in every drawn target, with the ordinary connectives
/// and the rules of LJ.
#[test]
fn ordinary_derivation() {
    use deduxit::ordinary::{self, Logic, Translation};
    let sequent: ordinary::Sequent = "a -> b, b -> c |- a -> c".parse().unwrap();
    let image = ordinary::translate(
        &sequent,
        Logic::Intuitionistic,
        Translation::CallByName,
        &Limits::default(),
    )
    .unwrap();
    let outcome = prove(image.sequent(), image.mode(), &Options::default()).unwrap();
    let Verdict::Proved(proof) = outcome.verdict() else {
        panic!("provable");
    };
    let derivation = image
        .read_back(proof, &Limits::default(), |_| false)
        .unwrap();
    derivation.check(&Limits::default(), |_| false).unwrap();
    let (mut tex, mut typ, mut drawing) = (String::new(), String::new(), String::new());
    let mut latex = latex::Options::default();
    latex.form = Form::Standalone;
    latex::write(&derivation, &latex, &mut tex, |_| false).unwrap();
    snapshot("ordinary.tex", &tex);
    let mut typst = typst::Options::default();
    typst.form = Form::Standalone;
    typst::write(&derivation, &typst, &mut typ, |_| false).unwrap();
    snapshot("ordinary.typ", &typ);
    svg::write(&derivation, &Style::default(), &mut drawing, |_| false).unwrap();
    snapshot("ordinary.svg", &drawing);

    // The same derivation in LJ's rule file is drawn by its rule names,
    // `→L` and `→R`, its formulas written by the rule file's symbols.
    let lj: deduxit::rules::Calculus = deduxit::wire::upgrade(
        &mut serde_json::Deserializer::from_str(deduxit::rules::LJ),
        &Limits::default(),
    )
    .unwrap();
    let generic = deduxit::rules::Derivation::from_ordinary(&derivation).unwrap();
    generic.check(&lj, &Limits::default(), |_| false).unwrap();
    let drawn = deduxit::rules::Drawing::new(&lj, &generic, &Limits::default()).unwrap();
    pin("rules", &drawn);
    let svg = svg::to_string(&drawn, &Style::default()).unwrap();
    assert!(svg.contains("<title>a → b, b → c ⊢ a → c</title>"), "{svg}");
    assert!(svg.contains(", by →R"), "{svg}");
    assert!(
        matches!(
            rocq::to_string(&drawn, &rocq::Options::default()),
            Err(Error::NoCertificate(Unsupported::Calculus))
        ),
        "a rule file's derivation has no certificate"
    );
}

/// A first-order derivation of LJ, made step by step, is drawn in every
/// drawn target with its binders, its witnesses and its eigenvariables by
/// the names the proof prints them with, and the quantifier rules'
/// labels.
#[test]
fn first_order_ordinary_derivation() {
    use deduxit::ordinary::{self, Interactive, Logic, Rule as Lj, Side, Step};
    let sequent: ordinary::Sequent = "exists x. forall y. r(x, y) |- forall y. exists x. r(x, y)"
        .parse()
        .unwrap();
    let mut state = Interactive::new(&sequent, Logic::Intuitionistic).unwrap();
    let mut goal = state.goals().next().unwrap();
    for (side, rule, witness) in [
        (Side::Right, Lj::ForallRight, None),
        (Side::Left, Lj::ExistsLeft, None),
        (Side::Left, Lj::ForallLeft, Some("a")),
        (Side::Right, Lj::ExistsRight, Some("b")),
    ] {
        let mut step = Step::new(side, 0, rule);
        if let Some(text) = witness {
            step = step.with_witness(state.witness(goal, text).unwrap());
        }
        goal = state.apply(goal, &step).unwrap()[0];
    }
    state
        .apply(goal, &Step::new(Side::Right, 0, Lj::Axiom))
        .unwrap();
    let derivation = state.finished(&Limits::default(), |_| false).unwrap();
    let (mut tex, mut typ, mut drawing) = (String::new(), String::new(), String::new());
    let mut latex = latex::Options::default();
    latex.form = Form::Standalone;
    latex::write(&derivation, &latex, &mut tex, |_| false).unwrap();
    snapshot("ordinary-first-order.tex", &tex);
    let mut typst = typst::Options::default();
    typst.form = Form::Standalone;
    typst::write(&derivation, &typst, &mut typ, |_| false).unwrap();
    snapshot("ordinary-first-order.typ", &typ);
    svg::write(&derivation, &Style::default(), &mut drawing, |_| false).unwrap();
    snapshot("ordinary-first-order.svg", &drawing);
}

/// A signed tableau in the tableau's rule file is drawn with its signs,
/// `T` and `F`, which no notation has, set upright, and an open branch
/// as an open goal.
#[test]
fn rules_tableau() {
    use deduxit::ordinary::{self, Logic, Method, Tableau};
    let sequent: ordinary::Sequent = "a \\/ b |- b \\/ a".parse().unwrap();
    let options = ordinary::Options::new(Logic::Classical).with_method(Some(Method::Embedding));
    let outcome = ordinary::decide(&sequent, &options).unwrap();
    let ordinary::Verdict::Valid(evidence) = &outcome.verdict else {
        panic!("valid");
    };
    let tableau = Tableau::of(evidence.derivation().unwrap(), |_| false).unwrap();
    let calculus: deduxit::rules::Calculus = deduxit::wire::upgrade(
        &mut serde_json::Deserializer::from_str(deduxit::rules::TABLEAU),
        &Limits::default(),
    )
    .unwrap();
    let generic = deduxit::rules::Derivation::from_tableau(&tableau).unwrap();
    generic
        .check(&calculus, &Limits::default(), |_| false)
        .unwrap();
    let drawn = deduxit::rules::Drawing::new(&calculus, &generic, &Limits::default()).unwrap();
    pin("rules-tableau", &drawn);
}

/// A modal derivation in its labelled calculus is drawn with `□` and `◇`
/// in every target's spelling, in its formulas and its rule labels.
#[test]
fn modal_derivation() {
    use deduxit::modal::{self, Evidence, System, Verdict};
    let sequent: modal::Sequent = "[]p, <>q |- <>([]p /\\ q)".parse().unwrap();
    let options = modal::Options::new(System::S4);
    let outcome = modal::decide(&sequent, &options).unwrap();
    let Verdict::Valid(Evidence::Derivation(derivation)) = &outcome.verdict else {
        panic!("valid in S4");
    };
    let calculus = modal::calculus(System::S4, &Limits::default()).unwrap();
    let drawn = deduxit::rules::Drawing::new(&calculus, derivation, &Limits::default()).unwrap();
    pin("modal", &drawn);
    let tex = latex::to_string(&drawn, &latex::Options::default()).unwrap();
    assert!(
        tex.contains(r"\mathrm{L}\Box") && tex.contains(r"\Diamond "),
        "{tex}"
    );
    assert!(!tex.contains('□') && !tex.contains('◇'), "{tex}");
}

/// Pins a derivation with its lambda-term under the conclusion, binders
/// typed, as `name.tex`, `name.typ`, `name-deduxit.typ` (Typst's own
/// layout) and `name.svg`, which the `export` check compiles and renders.
fn pin_term<'a>(name: &str, derivation: impl Into<Drawable<'a>> + Copy) {
    let term = Some(deduxit::lambda::Options::default().with_types(true));
    let mut latex = latex::Options::default();
    latex.form = Form::Standalone;
    latex.lambda = term;
    let tex = written(|out| latex::write(derivation, &latex, out, |_| false));
    assert!(tex.contains(r"\infer[no rule]1{"), "{tex}");
    snapshot(&format!("{name}.tex"), &tex);
    let mut typst = typst::Options::default();
    typst.form = Form::Standalone;
    typst.lambda = term;
    let typ = written(|out| typst::write(derivation, &typst, out, |_| false));
    assert!(typ.contains("#stack("), "{typ}");
    snapshot(&format!("{name}.typ"), &typ);
    typst.layout = typst::Layout::Deduxit;
    snapshot(
        &format!("{name}-deduxit.typ"),
        &written(|out| typst::write(derivation, &typst, out, |_| false)),
    );
    let mut style = Style::default();
    style.lambda = term;
    let drawing = written(|out| svg::write(derivation, &style, out, |_| false));
    assert!(drawing.contains(r#"id="term""#), "{drawing}");
    snapshot(&format!("{name}.svg"), &drawing);
}

/// The lambda-term of a proof of intuitionistic linear logic and of a
/// derivation of LJ is written under the conclusion in every drawn
/// target; a classical derivation, which has none, is refused.
#[test]
fn lambda_terms() {
    let ill = proof(
        "1 * !(a -o b), a + c |- (b + c) & top",
        Mode::INTUITIONISTIC,
    );
    pin_term("term", &ill.derivation().unwrap());
    let cut = cut_proof("!a |- a * a", Mode::INTUITIONISTIC, "!a", &[0]);
    pin_term("term-cut", &cut.derivation().unwrap());
    use deduxit::ordinary::{self, Logic};
    let sequent: ordinary::Sequent = "a \\/ b, ~a |- b /\\ true".parse().unwrap();
    // The embedding's derivation, which the snapshots pin.
    let options = ordinary::Options::new(Logic::Intuitionistic)
        .with_method(Some(ordinary::Method::Embedding));
    let outcome =
        ordinary::decide_within(&sequent, &options, &Limits::default(), |_| false).unwrap();
    let ordinary::Verdict::Valid(ordinary::Evidence::Derivation(lj)) = outcome.verdict else {
        panic!("valid");
    };
    pin_term("term-lj", &*lj);
    let classical = proof("A * B |- B * A", Mode::CLASSICAL);
    let mut latex = latex::Options::default();
    latex.lambda = Some(deduxit::lambda::Options::default());
    let mut out = String::new();
    let refused = latex::write(&classical.derivation().unwrap(), &latex, &mut out, |_| {
        false
    });
    assert!(matches!(refused, Err(Error::NoTerm { .. })), "{refused:?}");
    assert!(out.is_empty(), "nothing written");
}

/// The certificate of an ordinary sequent without atoms or hypotheses
/// binds nothing, in both logics: `fun =>` is no term; and its prelude is
/// the one given, or the logic's own.
#[test]
fn ordinary_certificate_without_binders() {
    use deduxit::ordinary::{self, Logic};
    let sequent: ordinary::Sequent = "|- true".parse().unwrap();
    for logic in [Logic::Classical, Logic::Intuitionistic] {
        let options = ordinary::Options::new(logic);
        let unbounded = Limits::default();
        let outcome = ordinary::decide_within(&sequent, &options, &unbounded, |_| false).unwrap();
        let ordinary::Verdict::Valid(ordinary::Evidence::Derivation(derivation)) = outcome.verdict
        else {
            panic!("{logic}: {:?}", outcome.verdict);
        };
        let mut out = String::new();
        rocq::write(&*derivation, &rocq::Options::default(), &mut out, |_| false).unwrap();
        assert!(out.contains("exact (") && !out.contains("fun =>"), "{out}");

        // Standalone, a certificate over `Prop` starts with the prelude
        // given, or by default with the excluded middle's import if it is
        // classical and with the lemma if it is of LJ.
        let standalone = rocq::Options::default().with_form(Form::Standalone);
        let start = |options: &rocq::Options| {
            let mut out = String::new();
            rocq::write(&*derivation, options, &mut out, |_| false).unwrap();
            out.lines().next().unwrap().to_owned()
        };
        let own = match logic {
            Logic::Classical => rocq::CLASSICAL_PRELUDE,
            _ => "Lemma certificate : True.",
        };
        assert_eq!(start(&standalone), own);
        let given = standalone.with_prelude(Some("From Coq Require Import Classical_Prop.".into()));
        assert_eq!(start(&given), "From Coq Require Import Classical_Prop.");
    }
}

/// LK's forms of `¬L` and `¬R`, one premise each, which the checker takes
/// in LJ too (`Γ, ¬A ⊢` from `Γ ⊢ A`), have a certificate in both logics.
/// No search makes them, so the derivation of `a ⊢ ¬¬a` is read from a
/// file; the flake's Rocq check compiles the snapshots.
#[test]
fn ordinary_certificate_of_the_unary_negation_rules() {
    use deduxit::ordinary::{Derivation, Logic};
    for (name, logic) in [("lk", Logic::Classical), ("lj", Logic::Intuitionistic)] {
        let derivation: Derivation = deduxit::wire::upgrade(
            serde_json::json!({
                "version": 8, "logic": logic.to_string(),
                "sequent": {"formulas": [{"V": 0}, {"¬": 0}, {"¬": 1}, "⊥"],
                    "atoms": ["a"], "left": [0], "right": [2]},
                "inferences": [
                    {"left": [0], "right": [0], "rule": "ax"},
                    {"left": [0, 1], "right": [], "rule": "¬L",
                        "principal": ["left", 1], "premises": [0]},
                    {"left": [0], "right": [2], "rule": "¬R",
                        "principal": ["right", 0], "premises": [1]}
                ]
            }),
            &Limits::default(),
        )
        .unwrap();
        derivation.check(&Limits::default(), |_| false).unwrap();
        let options = rocq::Options::default().with_form(Form::Standalone);
        let mut out = String::new();
        rocq::write(&derivation, &options, &mut out, |_| false).unwrap();
        snapshot(&format!("ordinary_negation_{name}.v"), out.trim_end());
    }
}

/// A compact derivation draws a run of weakenings as one inference with a
/// starred label in every drawn target.
#[test]
fn compact_view() {
    let view = ViewOptions::default()
        .with_compact(Compact::Always)
        .with_sides(Sides::Two);
    let proof = proof("!A, !B, !C |- 1 * 1", Mode::INTUITIONISTIC);
    let derivation = proof
        .derivation_within(&view, &Limits::default(), |_| false)
        .unwrap();
    assert!(derivation.inferences().iter().any(|i| i.times() == 3));
    pin("compact", &derivation);
}

/// An open goal of a proof in progress is its sequent under vertical dots,
/// with no inference line, in every drawn target, and has no certificate.
#[test]
fn open_goal() {
    let sequent: Sequent = "A, A -o B |- B".parse().unwrap();
    let mut state = Interactive::new(&sequent, Mode::INTUITIONISTIC).unwrap();
    let goals = state
        .apply(
            GoalId::new(0),
            &Step::new(1, "⊸L".parse::<Named>().unwrap()).left(&[0]),
        )
        .unwrap();
    state.apply(goals[0], &Step::new(0, Rule::Ax)).unwrap();
    pin("open", &state.derivation().unwrap());
    pin_fragments(
        "open-dashed",
        &state.derivation().unwrap(),
        Labels::Upright,
        OpenGoal::Dashed,
    );
    let options = rocq::Options::default();
    assert_eq!(
        certificate(|out| rocq::write(&state.derivation().unwrap(), &options, out, |_| false)),
        Err(Unsupported::Open)
    );
}

/// Pins a derivation as LaTeX and Typst fragments, `name.frag.tex` and
/// `name.frag.typ`, under the labels and the open goal given: the
/// `export` check compiles them inside a document of its own.
fn pin_fragments(name: &str, derivation: &Derivation, labels: Labels, open: OpenGoal) {
    let mut latex = latex::Options::default();
    latex.labels = labels.clone();
    latex.open = open.clone();
    snapshot(
        &format!("{name}.frag.tex"),
        &written(|out| latex::write(derivation, &latex, out, |_| false)),
    );
    let mut typst = typst::Options::default();
    typst.labels = labels;
    typst.open = open;
    snapshot(
        &format!("{name}.frag.typ"),
        &written(|out| typst::write(derivation, &typst, out, |_| false)),
    );
}

/// Every rule label of every target is in a snapshot: the classical rules
/// on one sequent, Mix and affine weakening on their own, the
/// intuitionistic rules on one sequent; the intuitionistic ones also as
/// fragments with subscript labels.
#[test]
fn every_label() {
    let classical = "|- ((((~A | ~B) | (A * B)) & 1) & ((bot | 1) & top)) & \
                     (((1 + 0) & (0 + 1)) & ((!1 & ?1) & ((?A | 1) & (?~A | (A * A)))))";
    let intuitionistic = "|- (((A -o ((A -o B) -o B)) & ((A * B) -o (B * A))) & \
                          (((A & B) -o A) & ((A & B) -o B))) & \
                          ((((A + B) -o (B + A)) & (1 -o 1)) & \
                          (((0 -o A) & top) & ((!A -o (A * A)) & ((!A -o !A) & (!A -o 1)))))";
    let mut rules = BTreeSet::new();
    for (name, input, mode) in [
        ("labels", classical, Mode::CLASSICAL),
        ("mix", "A, B |- A, B", Mode::CLASSICAL.with_mix()),
        ("affine", "A, B |- A", Mode::CLASSICAL.with_affine()),
        ("labels_ill", intuitionistic, Mode::INTUITIONISTIC),
    ] {
        let proof = proof(input, mode);
        let derivation = if mode.is_intuitionistic() {
            proof.derivation_within(
                &ViewOptions::default().with_sides(Sides::Two),
                &Limits::default(),
                |_| false,
            )
        } else {
            proof.derivation()
        };
        let derivation = derivation.unwrap();
        rules.extend(derivation.inferences().iter().map(Inference::rule));
        pin(name, &derivation);
        if name.starts_with("labels") {
            pin_certificate(name, &derivation);
        } else {
            pin_deduxit(name, &derivation);
        }
        if name == "labels_ill" {
            pin_fragments(name, &derivation, Labels::Subscript, OpenGoal::Dots);
        }
    }
    // A cut on `A ⊸ B`, from `A ⊸ B ⊢ A ⊸ B` and `A, A ⊸ B ⊢ B`.
    for (name, mode) in [("cut", Mode::CLASSICAL), ("cut_ill", Mode::INTUITIONISTIC)] {
        let proof = cut_proof("A, A -o B |- B", mode, "A -o B", &[1]);
        let view = ViewOptions::default().with_sides(if mode.is_intuitionistic() {
            Sides::Two
        } else {
            Sides::One
        });
        let derivation = proof.derivation_within(&view, &Limits::default(), |_| false);
        let derivation = derivation.unwrap();
        rules.extend(derivation.inferences().iter().map(Inference::rule));
        pin(name, &derivation);
        pin_deduxit(name, &derivation);
    }
    // First-order derivations of proofs written by hand: the quantifier
    // rules one-sided, and two-sided as `∀R`, `∀L`, `∃R` and `∃L`, every
    // instance written with its frame's terms.
    for (name, sides) in [("swap", Sides::One), ("swap_ill", Sides::Two)] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/first-order")
            .join(format!("{name}.json"));
        let proof: Proof = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let view = ViewOptions::default().with_sides(sides);
        let derivation = proof.derivation_within(&view, &Limits::default(), |_| false);
        let derivation = derivation.unwrap();
        rules.extend(derivation.inferences().iter().map(Inference::rule));
        pin(&format!("first_order_{name}"), &derivation);
    }
    // The classical two-sided view's quantifier rules, `∃L`, `∀L`, `∀R`
    // and `∃R`, on a first-order sequent as written.
    let written: ClassicalSequent = "exists y. forall x. r(x, y) |- forall x. exists y. r(x, y)"
        .parse()
        .unwrap();
    let outcome = prove(written.sequent(), Mode::CLASSICAL, &Options::default()).unwrap();
    let derivation = outcome.verdict().proof().unwrap().derivation().unwrap();
    let view = TwoSided::new(&derivation, written.writing(), &Limits::default()).unwrap();
    pin("first_order_classical", &view);
    let missing: Vec<Named> = Named::ALL
        .into_iter()
        .filter(|r| r.rule != Rule::Open && !rules.contains(r))
        .collect();
    assert!(missing.is_empty(), "no snapshot has {missing:?}");
}

/// With ids per formula, the drawing of a proof in progress names every
/// formula of an open goal by its inference and position, and the
/// session's map turns the inference into the goal `apply` takes.
#[test]
fn ids_name_goals() {
    let sequent: Sequent = "A, A -o B |- B".parse().unwrap();
    let mut state = Interactive::new(&sequent, Mode::INTUITIONISTIC).unwrap();
    let goals = state
        .apply(
            GoalId::new(0),
            &Step::new(1, "⊸L".parse::<Named>().unwrap()).left(&[0]),
        )
        .unwrap();
    let mut style = Style::default();
    style.ids = true;
    let drawing = written(|out| svg::write(&state.derivation().unwrap(), &style, out, |_| false));
    let ids = state.derivation_ids();
    let drawn = ids.iter().position(|&id| id == goals[1]).unwrap();
    // The open goal `B ⊢ B` has the hypothesis at position 0.
    assert!(
        drawing.contains(&format!(r#"<g id="i{drawn}-0">"#)),
        "{drawing}"
    );
    assert!(
        drawing.contains(&format!(r#"<g id="i{drawn}-1">"#)),
        "{drawing}"
    );
    state.apply(ids[drawn], &Step::new(0, Rule::Ax)).unwrap();
}

/// A font of the caller's sets a drawing's widths: a table whose every
/// character is twice as wide as the monospace font's widens the drawing.
#[test]
fn a_font_of_the_callers_sets_the_widths() {
    use deduxit::export::svg::{Advances, Font, MONOSPACE};
    let proof = proof("A * B |- B * A", Mode::CLASSICAL);
    let derivation = proof.derivation().unwrap();
    let width = |font: Font| {
        let style = Style::default().with_font(font);
        let drawing = written(|out| svg::write(&derivation, &style, out, |_| false));
        let view = drawing.split(r#"viewBox="0 0 "#).nth(1).unwrap();
        view.split(' ').next().unwrap().parse::<u64>().unwrap()
    };
    let doubled = Advances::table(std::collections::BTreeMap::new(), 2 * MONOSPACE);
    let wide = width(Font::monospace().with_advances(doubled));
    assert!(wide > width(Font::monospace()));
}

/// The committed first-order proofs that their check accepts are pinned
/// as certificates for deduxit's library, one-sided and two-sided, with
/// their cuts, which the flake's `rocq-deduxit` check compiles; with no
/// kernel named a first-order derivation goes to the library, and
/// NanoYalla, whose formulas have no quantifier, refuses it.
#[test]
fn first_order_certificates() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/first-order");
    for name in [
        "apart",
        "cut",
        "cut_deep",
        "cut_deep_ill",
        "cut_ill",
        "cut_instance",
        "cut_shared",
        "cut_shared_ill",
        "cut_tensor",
        "cut_tensor_ill",
        "swap",
        "swap_ill",
        "unintroduced",
        "witness",
        "witness_ill",
    ] {
        let json = std::fs::read_to_string(dir.join(format!("{name}.json"))).unwrap();
        let proof: Proof = serde_json::from_str(&json).unwrap();
        let mode = proof.mode().unwrap_or(Mode::CLASSICAL);
        // `apart` weakens, which its tests check in affine mode.
        let mode = if name == "apart" {
            mode.with_affine()
        } else {
            mode
        };
        let view = ViewOptions::default().with_sides(if mode.is_intuitionistic() {
            Sides::Two
        } else {
            Sides::One
        });
        let derivation = proof
            .derivation_within(&view, &Limits::default(), |_| false)
            .unwrap();
        pin_deduxit(&format!("first_order_{name}"), &derivation);
    }
    let proof = proof("forall x. p(x) |- exists y. p(y)", Mode::CLASSICAL);
    let derivation = proof.derivation().unwrap();
    let chosen =
        certificate(|out| rocq::write(&derivation, &rocq::Options::default(), out, |_| false));
    assert!(
        chosen
            .unwrap()
            .starts_with("Lemma certificate : ll (symbol := string) Calculus.classical [")
    );
    let options = rocq::Options::default().with_kernel(Some(Kernel::NanoYalla));
    assert_eq!(
        certificate(|out| rocq::write(&derivation, &options, out, |_| false)),
        Err(Unsupported::Quantifiers)
    );
}

/// A proof of full linear logic with a contraction is pinned as a
/// certificate; the lemma's name and the prelude are options; a proof
/// with Mix or with the weakening of affine mode has no certificate for
/// NanoYalla. With no kernel named, the mode chooses: NanoYalla for
/// classical linear logic, deduxit's library for the others.
#[test]
fn certificates() {
    let ll = proof("!(A & B) |- !A * !B", Mode::CLASSICAL);
    let derivation = ll.derivation().unwrap();
    pin_certificate("ll", &derivation);
    let options = rocq::Options::default()
        .with_form(Form::Standalone)
        .with_lemma("bang_with".parse().unwrap())
        .with_prelude(Some("Require Import kernel.".to_owned()));
    // A lemma's name is an identifier and no keyword of Rocq.
    for name in ["two words", "1st", "fun", "_", ""] {
        let refused = name.parse::<rocq::Identifier>();
        assert!(
            matches!(
                &refused,
                Err(deduxit::Error::InvalidOption {
                    key: "rocq.lemma",
                    ..
                })
            ),
            "{name:?}: {refused:?}"
        );
    }
    let script = certificate(|out| rocq::write(&derivation, &options, out, |_| false)).unwrap();
    assert!(script.starts_with("Require Import kernel.\n\nLemma bang_with (A B : formula) : ll ["));
    assert!(script.contains("apply (co_r_ext []); cbn_sequent.\n"));
    assert!(script.ends_with("\nQed."));

    let options = rocq::Options::default().with_kernel(Some(Kernel::NanoYalla));
    let mix = proof("A, B |- A, B", Mode::CLASSICAL.with_mix());
    assert_eq!(
        certificate(|out| rocq::write(&mix.derivation().unwrap(), &options, out, |_| false)),
        Err(Unsupported::Mix)
    );
    let affine = proof("A, B |- A", Mode::CLASSICAL.with_affine());
    assert_eq!(
        certificate(|out| rocq::write(&affine.derivation().unwrap(), &options, out, |_| false)),
        Err(Unsupported::AffineWeakening)
    );

    let by_mode = |proof: &Proof, sides: Sides| {
        let view = ViewOptions::default().with_sides(sides);
        let derivation = proof
            .derivation_within(&view, &Limits::default(), |_| false)
            .unwrap();
        certificate(|out| rocq::write(&derivation, &rocq::Options::default(), out, |_| false))
            .unwrap()
    };
    assert!(by_mode(&ll, Sides::One).starts_with("Lemma certificate (A B : formula) : ll ["));
    let mixed = "Lemma certificate : ll (atom := string) {| mix := true; weakening := false; cut := false |} [";
    assert!(by_mode(&mix, Sides::One).starts_with(mixed));
    let weakened = "Lemma certificate : ll (atom := string) {| mix := false; weakening := true; cut := false |} [";
    assert!(by_mode(&affine, Sides::One).starts_with(weakened));
    let ill = proof("A, A -o B |- B", Mode::INTUITIONISTIC);
    let two_sided = "Lemma certificate : ill (atom := string) intuitionistic [";
    assert!(by_mode(&ill, Sides::Two).starts_with(two_sided));
}

/// Sequents print as math, one-sided or two-sided, with longer names in
/// italic and escaped; Greek names and those of the LLTP library are
/// pinned as a document that pdfLaTeX compiles.
#[test]
fn sequents() {
    let sequent: Sequent = "α, Γ -o P‿a·b |- P‿a·b * Γα".parse().unwrap();
    let mut options = latex::Options::default();
    options.form = Form::Standalone;
    let (classical, unbounded) = (Mode::CLASSICAL, Limits::default());
    let latex = |sequent, options| latex::sequent(sequent, classical, options, &unbounded).unwrap();
    snapshot("names.tex", &latex(&sequent, &options));

    let sequent: Sequent = "x_1 * foo, !A |- ?B & 1, B".parse().unwrap();
    assert_eq!(
        latex(&sequent, &latex::Options::default()),
        r"$\vdash \mathit{x\_1}^\bot \parr \mathit{foo}^\bot, \wn A^\bot, \wn B \with \mathbf{1}, B$"
    );
    assert_eq!(
        typst::sequent(&sequent, classical, &typst::Options::default(), &unbounded).unwrap(),
        r#"$⊢ italic("x_1")^⊥ ⅋ italic("foo")^⊥, class("normal", ?)A^⊥, class("normal", ?)B class("binary", \&) bold(1), B$"#
    );

    let sequent: Sequent = "!A, A -o (B + top) |- B & 0".parse().unwrap();
    let i = Mode::INTUITIONISTIC;
    assert_eq!(
        latex::sequent(&sequent, i, &latex::Options::default(), &unbounded).unwrap(),
        r"$\oc A, A \multimap (B \oplus \top) \vdash B \with 0$"
    );
    assert_eq!(
        typst::sequent(&sequent, i, &typst::Options::default(), &unbounded).unwrap(),
        r#"$!A, A ⊸ (B ⊕ ⊤) ⊢ B class("binary", \&) 0$"#
    );
    assert!(
        svg::sequent(&sequent, i, &Style::default(), &unbounded)
            .unwrap()
            .contains("<title>!A, A ⊸ (B ⊕ ⊤) ⊢ B &amp; 0</title>")
    );
    // A sequent's text past the bound is refused before it is laid out,
    // and one without an intuitionistic reading in intuitionistic mode.
    let tight = Limits::default().with_derivation_bytes(Some(100));
    assert!(matches!(
        svg::sequent(&sequent, classical, &Style::default(), &tight),
        Err(deduxit::Error::Refused(deduxit::Refusal::Output {
            what: "sequent",
            ..
        }))
    ));
    let classical_only: Sequent = "|- a, b".parse().unwrap();
    assert!(matches!(
        latex::sequent(&classical_only, i, &latex::Options::default(), &unbounded),
        Err(deduxit::Error::NotIntuitionistic(_))
    ));
}

/// A name's sub- and superscripts are each target's own: LaTeX's and
/// Typst's scripts, and in SVG digits and letters set smaller, lowered or
/// raised, which the `export` check renders in Euler Math, a font without
/// `₁` or `²`. A dual's `⊥` after a superscript finds a base of nothing,
/// as a third script does. Rocq keeps the subscripts in the identifiers.
#[test]
fn scripted_names() {
    pin_proof(
        "scripts",
        "p₁₂ * A², xᵢⱼ * foo₁bar, x₁²₃ |- (A² * p₁₂) * ((foo₁bar * xᵢⱼ) * x₁²₃)",
        Mode::CLASSICAL,
    );
    let sequent: Sequent = "A², xᵢ |- p₁₂".parse().unwrap();
    let (classical, limits) = (Mode::CLASSICAL, Limits::default());
    assert_eq!(
        latex::sequent(&sequent, classical, &latex::Options::default(), &limits).unwrap(),
        r"$\vdash A^{2}{}^\bot, x_{i}^\bot, p_{12}$"
    );
    assert_eq!(
        typst::sequent(&sequent, classical, &typst::Options::default(), &limits).unwrap(),
        r#"$⊢ A^(2)""^⊥, x_(i)^⊥, p_(12)$"#
    );
    let drawing = svg::sequent(&sequent, classical, &Style::default(), &limits).unwrap();
    // The title keeps the name as written; the drawing has no `₁` or `²`.
    assert!(
        drawing.contains("<title>⊢ A²⊥, xᵢ⊥, p₁₂</title>"),
        "{drawing}"
    );
    let body = drawing.split("</title>").nth(1).unwrap();
    assert!(!body.contains(['₁', '₂', '²', 'ᵢ']), "{drawing}");

    let net = ProofStructure::from_proof(
        &proof("p₁ * A² |- A² * p₁", Mode::CLASSICAL),
        Criterion::MLL,
        &Limits::default(),
        |_| false,
    )
    .unwrap();
    snapshot(
        "net-scripts.svg",
        &svg::net(&net, &Style::default(), &unbounded(), |_| false).unwrap(),
    );
}

/// A derivation of the cyclic mode is drawn as any other, each sequent
/// in its cyclic order, and its net with the conclusions in that order
/// and no link crossing another; Rocq's calculi are commutative, so its
/// certificate and a disproof's are refused.
#[test]
fn cyclic() {
    let cyclic = |text: &str| {
        let sequent = Sequent::parse_ordered(text, Order::Cyclic, &Limits::default()).unwrap();
        prove(&sequent, Mode::CYCLIC, &Options::default()).unwrap()
    };
    // ⊢ ~b ⅋ ~a, ~c, c ⊗ (a ⊗ b)
    let outcome = cyclic("c, a * b |- c * (a * b)");
    let net = outcome.net().expect("the net engine's net");
    let Verdict::Proved(proof) = outcome.verdict() else {
        panic!("the sequent is provable in the cyclic mode")
    };
    let derivation = proof.derivation().unwrap();
    pin("cyclic", &derivation);
    assert_eq!(
        certificate(|out| rocq::write(&derivation, &rocq::Options::default(), out, |_| false)),
        Err(Unsupported::Ordered)
    );
    snapshot(
        "planar.svg",
        &svg::net(net, &Style::default(), &unbounded(), |_| false).unwrap(),
    );
    // ⊢ ~b, ~a, b ⊗ a: provable only with an exchange.
    let Verdict::Unprovable(disproof) = cyclic("a, b |- b * a").into_verdict() else {
        panic!("the links cross")
    };
    assert_eq!(
        certificate(|out| rocq::write_disproof(&disproof, &rocq::Options::default(), out)),
        Err(Unsupported::Ordered)
    );
}

/// A derivation of the Lambek calculus is drawn two-sided with its
/// divisions and their rules, each sequent's hypotheses in their order,
/// and its net as a planar essential net; Rocq's certificate is refused,
/// as in the cyclic mode.
#[test]
fn lambek() {
    let text = "c / b, a, a \\ b |- c";
    let sequent = Sequent::parse_ordered(text, Order::Cyclic, &Limits::default()).unwrap();
    let outcome = prove(&sequent, Mode::LAMBEK, &Options::default()).unwrap();
    let net = outcome.net().expect("the essential engine's net");
    let Verdict::Proved(proof) = outcome.verdict() else {
        panic!("the sequent is provable in the Lambek calculus")
    };
    let derivation = proof.derivation().unwrap();
    assert!(
        derivation.to_string().ends_with("c / b, a, a \\ b ⊢ c"),
        "{derivation}"
    );
    pin("lambek", &derivation);
    assert_eq!(
        certificate(|out| rocq::write(&derivation, &rocq::Options::default(), out, |_| false)),
        Err(Unsupported::Ordered)
    );
    let style = Style::default().with_essential(true);
    snapshot(
        "lambek-net.svg",
        &svg::net(net, &style, &unbounded(), |_| false).unwrap(),
    );
}

/// A net's premise edges start below the deepest descender of the
/// drawing's math font (measured in each font's file), so that no edge
/// runs into a `g` written above it, in the drawing with formulas and in
/// the compact one alike.
#[test]
fn net_edges_clear_the_font_s_descenders() {
    let net = ProofStructure::from_proof(
        &proof("|- g par ~g", Mode::CLASSICAL),
        Criterion::MLL,
        &Limits::default(),
        |_| false,
    )
    .unwrap();
    for (font, descender) in [
        (MathFont::Euler, 210),
        (MathFont::StixTwo, 235),
        (MathFont::Garamond, 290),
        (MathFont::Asana, 286),
        (MathFont::NewComputerModern, 250),
    ] {
        for drawn in [NetDrawing::Formulas, NetDrawing::Compact] {
            let style = Style::default().with_font(font.font()).with_net(drawn);
            let drawing = svg::net(&net, &style, &unbounded(), |_| false).unwrap();
            // The literal `g` on the top layer, and where the edges below it end.
            let number = |text: &str| text.parse::<i64>().unwrap();
            let literal = drawing.split("id=\"o1\"").next().unwrap();
            let baseline = number(
                literal
                    .rsplit("y=\"")
                    .next()
                    .unwrap()
                    .split('"')
                    .next()
                    .unwrap(),
            );
            let feet: Vec<i64> = drawing
                .split("<path d=\"M")
                .skip(1)
                .filter_map(|path| path.split('"').next()?.split_once('L'))
                .map(|(_, end)| number(end.split(' ').nth(1).unwrap()))
                .collect();
            assert!(!feet.is_empty(), "{drawing}");
            assert_eq!(
                feet.iter().min().unwrap() - baseline,
                descender,
                "{font:?} {drawn:?}"
            );
        }
    }
}

/// Proof nets are pinned as SVG: a net whose links cross, drawn with its
/// formulas and compact, a structure whose switching cycle is
/// highlighted, and one whose second part is.
#[test]
fn nets() {
    let net = ProofStructure::from_proof(
        &proof("A * B |- B * A", Mode::CLASSICAL),
        Criterion::MLL,
        &Limits::default(),
        |_| false,
    )
    .unwrap();
    snapshot(
        "net.svg",
        &svg::net(&net, &Style::default(), &unbounded(), |_| false).unwrap(),
    );
    let compact = Style::default().with_net(NetDrawing::Compact);
    snapshot(
        "net-compact.svg",
        &svg::net(&net, &compact, &unbounded(), |_| false).unwrap(),
    );

    let forest = Forest::new(&"|- A * ~A".parse().unwrap()).unwrap();
    let links = [(VertexId::new(1), VertexId::new(2))];
    let cyclic = ProofStructure::from_links(forest, Criterion::MLL, &links).unwrap();
    assert!(cyclic.is_correct(|_| false).is_err());
    snapshot(
        "cycle.svg",
        &svg::net(&cyclic, &Style::default(), &unbounded(), |_| false).unwrap(),
    );

    // ⊢ A ⅋ B, ~A, ~B: the part of `B` and `~B` hangs off the right premise.
    let forest = Forest::new(&"|- A par B, ~A, ~B".parse().unwrap()).unwrap();
    let links = [
        (VertexId::new(1), VertexId::new(3)),
        (VertexId::new(2), VertexId::new(4)),
    ];
    let parted = ProofStructure::from_links(forest, Criterion::MLL, &links).unwrap();
    let drawing = svg::net(&parted, &Style::default(), &unbounded(), |_| false).unwrap();
    let highlight = format!(r#"stroke="{}""#, Style::default().highlight);
    assert!(drawing.contains(&highlight), "{drawing}");
    snapshot("disconnected.svg", &drawing);
}

/// Returns the rectangle a box's outline `b<k>` encloses in a drawing, as
/// its left, top, right and bottom.
fn outline(drawing: &str, b: u32) -> (i64, i64, i64, i64) {
    let d = drawing
        .split(&format!(r#"id="b{b}" d=""#))
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    let (mut xs, mut ys) = (Vec::new(), Vec::new());
    let mut rest = d;
    while let Some(letter) = rest.chars().next() {
        let end = rest[1..]
            .find(|c: char| c.is_ascii_uppercase())
            .map_or(rest.len(), |i| i + 1);
        let n: Vec<i64> = rest[1..end]
            .split(' ')
            .map(|v| v.parse().unwrap())
            .collect();
        match letter {
            'M' => {
                xs.push(n[0]);
                ys.push(n[1]);
            }
            'H' => xs.push(n[0]),
            'V' => ys.push(n[0]),
            _ => panic!("{d}"),
        }
        rest = &rest[end..];
    }
    let span = |v: &[i64]| (*v.iter().min().unwrap(), *v.iter().max().unwrap());
    let ((left, right), (top, bottom)) = (span(&xs), span(&ys));
    (left, top, right, bottom)
}

/// Every step of an elimination on a net is drawn in both looks and both
/// drawings, with every cut link as its bar (`c<x>-<y>`) and what the step
/// acted on in the highlight colour: the cut link reduced, the links at
/// its ends in the axiom case, the box of its `!` end in the exponential
/// cases and the box a box enters; the net reached has no cut link left.
/// The size estimate is at least the drawing. A step of each kind of net
/// is pinned.
#[test]
fn cut_elimination_is_drawn() {
    use deduxit::linear::nets::cut::{self, Step};
    use deduxit::linear::proofs::cut::{Case, Options as Bounds};
    let highlighted = |svg: &str| -> String {
        let colour = format!(r#"stroke="{}""#, Style::default().highlight);
        svg.split(&colour)
            .skip(1)
            .map(|group| group.split("</g>").next().unwrap_or_default().to_owned())
            .collect()
    };
    let check = |svg: &str, cuts: &[(VertexId, VertexId)], step: Option<&Step>, boxes: &[u32]| {
        structure(svg);
        for &(x, y) in cuts {
            assert!(
                svg.contains(&format!(r#"id="c{}-{}""#, x.get(), y.get())),
                "{svg}"
            );
        }
        let marked = highlighted(svg);
        match step {
            Some(step) => {
                let (x, y) = step.cut;
                assert!(
                    marked.contains(&format!(r#"id="c{}-{}""#, x.get(), y.get())),
                    "{svg}"
                );
                for b in boxes {
                    assert!(marked.contains(&format!(r#"id="b{b}""#)), "{step:?}: {svg}");
                }
            }
            None => assert!(!svg.contains(r#"id="c"#), "{svg}"),
        }
    };
    let looks = [NetLook::DEDUXIT, NetLook::TEXTBOOK];
    let drawings = [NetDrawing::Formulas, NetDrawing::Compact];
    let styles: Vec<Style> = looks
        .iter()
        .flat_map(|&look| {
            drawings
                .iter()
                .map(move |&d| Style::default().with_net_look(look).with_net(d))
        })
        .collect();
    let mut cases = BTreeSet::new();

    let proof = cut_proof("a * b |- b * a", Mode::CLASSICAL, "a * b", &[0]);
    let net =
        ProofStructure::from_proof(&proof, Criterion::MLL, &Limits::default(), |_| false).unwrap();
    let mut drawn = Vec::new();
    let end = cut::eliminate(
        &net,
        &Bounds::default(),
        &Limits::default(),
        |_| false,
        |net, step| {
            drawn.push((net.clone(), *step));
        },
    )
    .unwrap();
    for (net, step) in &drawn {
        cases.insert(step.case.name());
        for style in &styles {
            let svg = svg::net_step(net, step, style, &unbounded(), |_| false).unwrap();
            check(&svg, net.cuts(), Some(step), &[]);
            let bytes = svg.len() as u64;
            assert!(svg::net_step(net, step, style, &bounded(bytes - 1), |_| false).is_err());
            if step.case == Case::Axiom {
                for v in [step.cut.0, step.cut.1] {
                    let p = net.partner(v).unwrap();
                    let link =
                        format!(r#"id="l{}-{}""#, v.get().min(p.get()), v.get().max(p.get()));
                    assert!(highlighted(&svg).contains(&link), "{svg}");
                }
            }
        }
    }
    snapshot(
        "net-cut.svg",
        &svg::net_step(
            &drawn[0].0,
            &drawn[0].1,
            &Style::default(),
            &unbounded(),
            |_| false,
        )
        .unwrap(),
    );
    let last = svg::net(&end.net, &Style::default(), &unbounded(), |_| false).unwrap();
    check(&last, &[], None, &[]);

    for (input, mode) in [
        ("!a, !b |- !(a * b) * a", Mode::INTUITIONISTIC),
        ("|- ?~a, a * a", Mode::CLASSICAL),
        ("|- ?~a, ~b, b", Mode::CLASSICAL.with_mix()),
    ] {
        let proof = cut_proof(input, mode, "!a", &[0]);
        let criterion = Criterion::of(mode).unwrap();
        let net =
            MellStructure::from_proof(&proof, criterion, &Limits::default(), |_| false).unwrap();
        let mut drawn = Vec::new();
        let end = cut::eliminate(
            &net,
            &Bounds::default(),
            &Limits::default(),
            |_| false,
            |net, step| {
                drawn.push((net.clone(), *step));
            },
        )
        .unwrap();
        for (net, step) in &drawn {
            cases.insert(step.case.name());
            let (x, y) = step.cut;
            let bang = |v: VertexId| {
                net.forest().kind(net.occurrence(v).unwrap()) == deduxit::linear::Kind::Bang
            };
            let mut boxes = Vec::new();
            if matches!(
                step.case,
                Case::Weakening | Case::Dereliction | Case::Contraction | Case::BoxIntoBox
            ) {
                boxes.push(if bang(x) { x.get() } else { y.get() });
            }
            if step.case == Case::BoxIntoBox {
                boxes.push(step.above.unwrap().get());
            }
            for style in &styles {
                let svg = svg::mell_net_step(net, step, style, &unbounded(), |_| false).unwrap();
                check(&svg, net.cuts(), Some(step), &boxes);
                let bytes = svg.len() as u64;
                assert!(
                    svg::mell_net_step(net, step, style, &bounded(bytes - 1), |_| false).is_err()
                );
            }
            if step.case == Case::BoxIntoBox {
                snapshot(
                    "net-cut-boxes.svg",
                    &svg::mell_net_step(net, step, &Style::default(), &unbounded(), |_| false)
                        .unwrap(),
                );
            }
        }
        let last = svg::mell_net(&end.net, &Style::default(), &unbounded(), |_| false).unwrap();
        check(&last, &[], None, &[]);
    }
    let all = [
        "the axiom case",
        "the key case of ⊗ and ⅋",
        "weakening",
        "dereliction",
        "contraction",
        "a box entering a box",
    ];
    assert!(all.iter().all(|case| cases.contains(case)), "{cases:?}");
}

/// Proof nets with boxes are pinned as SVG in both drawings: a box with
/// two copies of one `?` inside and a contraction outside it, and boxes
/// nested, the inner rectangle inside the outer one; every drawing lies
/// in its view box, and its size estimate is at least its bytes and
/// within four times of them. A vertex of an occurrence with several has its own id
/// `v<k>`, one alone the occurrence's `o<n>`. A structure whose wire
/// closes a switching cycle through its box has it highlighted.
#[test]
fn mell_nets() {
    let net = |input: &str| {
        MellStructure::from_proof(
            &proof(input, Mode::CLASSICAL),
            Criterion::MLL,
            &Limits::default(),
            |_| false,
        )
        .unwrap()
    };
    let drawn = |net: &MellStructure, drawing: NetDrawing| {
        let style = Style::default().with_net(drawing);
        svg::mell_net(net, &style, &unbounded(), |_| false).unwrap()
    };
    for (name, input) in [
        ("net-boxes", "!a, !c |- !(a * a) * ?c"),
        ("net-nested", "!a |- ?a * !!a"),
    ] {
        let net = net(input);
        for (suffix, drawing) in [
            ("", NetDrawing::Formulas),
            ("-compact", NetDrawing::Compact),
        ] {
            let svg = drawn(&net, drawing);
            structure(&svg);
            // The estimate is at least the drawing and within four times.
            let (style, bytes) = (Style::default().with_net(drawing), svg.len() as u64);
            assert!(svg::mell_net(&net, &style, &bounded(bytes - 1), |_| false).is_err());
            assert!(svg::mell_net(&net, &style, &bounded(4 * bytes), |_| false).is_ok());
            snapshot(&format!("{name}{suffix}.svg"), &svg);
        }
    }

    // ⊢ ?~a, ?~c, !(a ⊗ a) ⊗ ?c: the two copies of ?~a in the box are
    // vertices of one occurrence; the box is `!(a ⊗ a)`'s.
    let boxes = net("!a, !c |- !(a * a) * ?c");
    let svg = drawn(&boxes, NetDrawing::Formulas);
    let copies: Vec<VertexId> = boxes.premises(VertexId::new(0)).collect();
    assert_eq!(copies.len(), 2);
    for c in copies {
        assert!(svg.contains(&format!(r#"id="v{}""#, c.get())), "{svg}");
    }
    assert!(svg.contains(r#"id="o0""#), "{svg}");
    let bang = boxes.boxes().next().unwrap();
    assert!(svg.contains(&format!(r#"id="b{}""#, bang.get())), "{svg}");

    // ⊢ ?~a ⊗ !!a… nested: the inner box within the outer one, in both
    // drawings.
    let nested = net("!a |- ?a * !!a");
    let (outer, inner): (Vec<_>, Vec<_>) =
        nested.boxes().partition(|&b| nested.inside(b).is_none());
    for drawing in [NetDrawing::Formulas, NetDrawing::Compact] {
        let svg = drawn(&nested, drawing);
        let (o, i) = (outline(&svg, outer[0].get()), outline(&svg, inner[0].get()));
        assert!(
            o.0 < i.0 && o.1 < i.1 && i.2 < o.2 && i.3 < o.3,
            "{o:?} {i:?}"
        );
    }

    // ⊢ ?~a ⊗ !a with the copy of ?~a in the box: ⊗, ?~a, the wire and
    // !a make a cycle.
    let forest = Forest::new(&"|- ?~a * !a".parse().unwrap()).unwrap();
    let (o, v) = (OccId::new, VertexId::new);
    let mut parts = Parts::default();
    parts.vertices = vec![
        Placed::new(o(1), v(0), None),
        Placed::new(o(3), v(0), None),
        Placed::new(o(4), v(2), Some(v(2))),
        Placed::new(o(2), v(1), Some(v(2))),
    ];
    parts.links = vec![(v(3), v(4))];
    let cyclic =
        MellStructure::from_parts(forest, Criterion::MLL, &parts, &Limits::default()).unwrap();
    assert!(cyclic.is_correct(|_| false).is_err());
    let svg = drawn(&cyclic, NetDrawing::Formulas);
    let highlight = format!(r#"stroke="{}""#, Style::default().highlight);
    assert!(svg.contains(&highlight), "{svg}");
    structure(&svg);
    snapshot("net-boxes-cycle.svg", &svg);
}

/// The rules look narrows a label to its node's room; a style whose node
/// has no room and a font whose label has no width draws it at no size,
/// rather than dividing by that width.
#[test]
fn a_label_of_no_width_in_no_room_is_drawn() {
    use deduxit::export::svg::{Advances, Font};
    let net = MellStructure::from_proof(
        &proof("!a |- (a * a) * !a", Mode::CLASSICAL),
        Criterion::MLL,
        &Limits::default(),
        |_| false,
    )
    .unwrap();
    let style = Style::default()
        .with_net_look(NetLook::DEDUXIT.with_why_not(WhyNot::Rules))
        .with_node_radius(0)
        .with_font(Font::euler().with_advances(Advances::Fixed(0)));
    let svg = svg::mell_net(&net, &style, &unbounded(), |_| false).unwrap();
    structure(&svg);
}

/// The looks of a net are pinned as SVG in both drawings: each option
/// alone and the textbook preset on a `!` conclusion with auxiliary doors,
/// a `⅋` and a weakening (the compact drawing has its conclusions at the
/// bottom already, so `bottom` leaves it as it is); the rules and the
/// preset on a `?` with copies at its depth and in a box, and on nested
/// boxes; plain premises on a multiplicative net, which the other two
/// options leave as they are. Each lies in its view box and is estimated
/// at least at its size and within four times of it. Wires running level
/// between the same two rows stand apart in both looks, and under the
/// rules a switching cycle through a door is still highlighted.
#[test]
fn net_looks() {
    let mell = |input: &str| {
        MellStructure::from_proof(
            &proof(input, Mode::CLASSICAL),
            Criterion::MLL,
            &Limits::default(),
            |_| false,
        )
        .unwrap()
    };
    let looks = [
        ("", NetLook::DEDUXIT),
        ("-plain", NetLook::DEDUXIT.with_premises(Premises::Plain)),
        (
            "-bottom",
            NetLook::DEDUXIT.with_conclusions(Conclusions::Bottom),
        ),
        ("-rules", NetLook::DEDUXIT.with_why_not(WhyNot::Rules)),
        ("-textbook", NetLook::TEXTBOOK),
    ];
    for (name, input, looks) in [
        (
            "net-promotion",
            "!a, !b, !(c * d) |- !((a * a) * (d * c))",
            &looks[..],
        ),
        ("net-contraction", "!a |- (a * a) * !a", &looks[3..]),
        ("net-nested", "!a |- ?a * !!a", &looks[4..]),
    ] {
        let net = mell(input);
        for &(look_name, look) in looks {
            for (suffix, drawing) in [
                ("", NetDrawing::Formulas),
                ("-compact", NetDrawing::Compact),
            ] {
                let style = Style::default().with_net(drawing).with_net_look(look);
                let svg = svg::mell_net(&net, &style, &unbounded(), |_| false).unwrap();
                structure(&svg);
                let bytes = svg.len() as u64;
                assert!(svg::mell_net(&net, &style, &bounded(bytes - 1), |_| false).is_err());
                assert!(svg::mell_net(&net, &style, &bounded(4 * bytes), |_| false).is_ok());
                if look_name == "-bottom" && drawing == NetDrawing::Compact {
                    let compact = Style::default().with_net(drawing);
                    let unchanged = svg::mell_net(&net, &compact, &unbounded(), |_| false);
                    assert_eq!(svg, unchanged.unwrap());
                    continue;
                }
                snapshot(&format!("{name}{look_name}{suffix}.svg"), &svg);
            }
        }
    }

    // Six wires running level between the same two rows, each bound for
    // its own `?`, and four from inner boxes' doors to the doors of two
    // `?`s on the box around them: each leg half the radius from the next
    // at least, in both drawings and both looks (the four only by
    // default: under the rules each door has one wire, straight down), so
    // that none reads as part of another.
    let six = mell("!a, !b, !c, !d, !e, !f |- !(((a * b) * (c * d)) * (e * f))");
    let doors = mell("!a, !b |- !(!a * !b * !a * !b)");
    let drawings = [NetDrawing::Formulas, NetDrawing::Compact];
    let cases = drawings.into_iter().flat_map(|d| {
        [
            (&six, d, NetLook::TEXTBOOK, 6),
            (&six, d, NetLook::DEDUXIT, 6),
            (&doors, d, NetLook::DEDUXIT, 6),
        ]
    });
    for (net, drawing, look, count) in cases {
        let style = Style::default().with_net(drawing).with_net_look(look);
        let svg = svg::mell_net(net, &style, &unbounded(), |_| false).unwrap();
        // A wire's path: down from its door, along its leg and down.
        let mut legs: Vec<i64> = svg
            .split("<path d=\"M")
            .skip(1)
            .filter_map(|d| d.split('"').next()?.split_once('V')?.1.split_once('H'))
            .filter_map(|(leg, _)| leg.parse().ok())
            .collect();
        legs.sort_unstable();
        legs.dedup();
        assert_eq!(legs.len(), count, "{svg}");
        let radius = i64::from(style.node_radius);
        assert!(
            legs.windows(2).all(|w| w[1] - w[0] >= radius / 2),
            "{legs:?}"
        );
    }

    // ⊢ ~A ⅋ ~B, B ⊗ A: plain premises, and the other options change nothing.
    let net = ProofStructure::from_proof(
        &proof("A * B |- B * A", Mode::CLASSICAL),
        Criterion::MLL,
        &Limits::default(),
        |_| false,
    )
    .unwrap();
    for (suffix, drawing) in [
        ("", NetDrawing::Formulas),
        ("-compact", NetDrawing::Compact),
    ] {
        let drawn = |look: NetLook| {
            let style = Style::default().with_net(drawing).with_net_look(look);
            svg::net(&net, &style, &unbounded(), |_| false).unwrap()
        };
        let plain = drawn(NetLook::DEDUXIT.with_premises(Premises::Plain));
        assert!(!plain.contains("stroke-dasharray"), "{plain}");
        assert_eq!(drawn(NetLook::TEXTBOOK), plain);
        snapshot(&format!("net-plain{suffix}.svg"), &plain);
    }

    // ⊢ ?~a ⊗ !a with the copy of ?~a in the box: the cycle through the
    // door under the rules.
    let forest = Forest::new(&"|- ?~a * !a".parse().unwrap()).unwrap();
    let (o, v) = (OccId::new, VertexId::new);
    let mut parts = Parts::default();
    parts.vertices = vec![
        Placed::new(o(1), v(0), None),
        Placed::new(o(3), v(0), None),
        Placed::new(o(4), v(2), Some(v(2))),
        Placed::new(o(2), v(1), Some(v(2))),
    ];
    parts.links = vec![(v(3), v(4))];
    let cyclic =
        MellStructure::from_parts(forest, Criterion::MLL, &parts, &Limits::default()).unwrap();
    let style = Style::default().with_net_look(NetLook::TEXTBOOK);
    let svg = svg::mell_net(&cyclic, &style, &unbounded(), |_| false).unwrap();
    let highlight = format!(r#"stroke="{}""#, Style::default().highlight);
    assert!(svg.contains(&highlight), "{svg}");
    structure(&svg);
    snapshot("net-boxes-cycle-textbook.svg", &svg);
}

/// No straight edge of a net with boxes runs through a box it does not
/// start or end in: the compact drawing once put a connective's circle
/// halfway between its premises, under a box of one of them, so that the
/// edge to the other rose through the box.
#[test]
fn edges_keep_out_of_boxes() {
    let number = |v: &str| v.parse::<i64>().unwrap();
    for input in [
        "|- (!?~b par ?~b), ?!b",
        "|- ~c, (!?a * ?~b), ((b * c) par ?!~a)",
        "!a, !c |- !(a * a) * ?c",
        "!a |- ?a * !!a",
    ] {
        let net = MellStructure::from_proof(
            &proof(input, Mode::CLASSICAL),
            Criterion::MLL,
            &Limits::default(),
            |_| false,
        )
        .unwrap();
        for drawing in [NetDrawing::Formulas, NetDrawing::Compact] {
            let style = Style::default().with_net(drawing);
            let svg = svg::mell_net(&net, &style, &unbounded(), |_| false).unwrap();
            let boxes: Vec<_> = net.boxes().map(|b| outline(&svg, b.get())).collect();
            let inside = |(x, y): (f64, f64), &(l, t, r, b): &(i64, i64, i64, i64)| {
                (l as f64) < x && x < r as f64 && (t as f64) < y && y < b as f64
            };
            for path in svg.split(r#"<path d="M"#).skip(1) {
                let d = path.split('"').next().unwrap();
                // A straight edge; a door's wire, which goes down and
                // along, may cross edges and is checked by eye.
                let Some((from, to)) = d.split_once('L').filter(|_| !d.contains(['V', 'H'])) else {
                    continue;
                };
                let point = |p: &str| {
                    let (x, y) = p.split_once(' ').unwrap();
                    (number(x) as f64, number(y) as f64)
                };
                let (a, b) = (point(from), point(to));
                for rect in &boxes {
                    if inside(a, rect) || inside(b, rect) {
                        continue;
                    }
                    let crosses = (1..64).any(|k| {
                        let t = f64::from(k) / 64.0;
                        inside((a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1)), rect)
                    });
                    assert!(!crosses, "{input} {drawing:?}: {d} through {rect:?}");
                }
            }
        }
    }
}

/// Essential nets are pinned as SVG: the net of `a ⊸ b, b ⊸ c ⊢ a ⊸ c`
/// with its arrows, polarities and the dotted line from the implication
/// to its antecedent, and a structure whose antecedent reaches the goal
/// around its implication, the path highlighted. Without the option, or
/// for a sequent without an intuitionistic reading, the proof net is
/// drawn as before.
#[test]
fn essential_nets() {
    let style = Style::default().with_essential(true);
    let net = ProofStructure::from_proof(
        &proof("a -o b, b -o c |- a -o c", Mode::INTUITIONISTIC),
        Criterion::MLL,
        &Limits::default(),
        |_| false,
    )
    .unwrap();
    let drawing = svg::net(&net, &style, &unbounded(), |_| false).unwrap();
    snapshot("essential.svg", &drawing);
    assert_ne!(
        drawing,
        svg::net(&net, &Style::default(), &unbounded(), |_| false).unwrap()
    );

    // `⊢ (a ⊸ b) ⊗ (b ⊸ a)`, each antecedent linked into the other
    // factor: a proof net of neither kind.
    let forest = Forest::new(&"|- (a -o b) * (b -o a)".parse().unwrap()).unwrap();
    let links = [
        (VertexId::new(2), VertexId::new(6)),
        (VertexId::new(5), VertexId::new(3)),
    ];
    let around = ProofStructure::from_links(forest, Criterion::MLL, &links).unwrap();
    let drawing = svg::net(&around, &style, &unbounded(), |_| false).unwrap();
    let highlight = format!(r#"stroke="{}""#, style.highlight);
    assert!(drawing.contains(&highlight), "{drawing}");
    snapshot("essential-around.svg", &drawing);

    let forest = Forest::new(&"|- A par B, ~A * ~B".parse().unwrap()).unwrap();
    let links = [
        (VertexId::new(1), VertexId::new(4)),
        (VertexId::new(2), VertexId::new(5)),
    ];
    let unread = ProofStructure::from_links(forest, Criterion::MLL, &links).unwrap();
    assert!(unread.reading().is_err());
    assert_eq!(
        svg::net(&unread, &style, &unbounded(), |_| false),
        svg::net(&unread, &Style::default(), &unbounded(), |_| false)
    );
    // The estimate holds the arrows.
    let bytes = svg::net(&around, &style, &unbounded(), |_| false)
        .unwrap()
        .len() as u64;
    assert!(svg::net(&around, &style, &bounded(bytes), |_| false).is_err());
    assert!(svg::net(&around, &style, &bounded(4 * bytes), |_| false).is_ok());

    // With boxes, in both drawings and the textbook look: a hypothesis
    // `!a` copied twice into the box of the goal, a hypothesis
    // `!(a ⊸ b)` once, and an implication whose antecedent is a `!`.
    let boxed = |input: &str| {
        MellStructure::from_proof(
            &proof(input, Mode::INTUITIONISTIC),
            Criterion::MLL,
            &Limits::default(),
            |_| false,
        )
        .unwrap()
    };
    let copies = boxed("!a, !(a -o b) |- !(b * a)");
    let implication = boxed("!(a -o b) |- !a -o !b");
    for (name, net, look, drawing) in [
        (
            "essential-boxes",
            &copies,
            NetLook::DEDUXIT,
            NetDrawing::Formulas,
        ),
        (
            "essential-boxes-compact",
            &copies,
            NetLook::DEDUXIT,
            NetDrawing::Compact,
        ),
        (
            "essential-boxes-textbook",
            &copies,
            NetLook::TEXTBOOK,
            NetDrawing::Formulas,
        ),
        (
            "essential-boxes-textbook-compact",
            &copies,
            NetLook::TEXTBOOK,
            NetDrawing::Compact,
        ),
        (
            "essential-boxes-implication",
            &implication,
            NetLook::DEDUXIT,
            NetDrawing::Formulas,
        ),
    ] {
        let style = style.clone().with_net(drawing).with_net_look(look);
        let svg = svg::mell_net(net, &style, &unbounded(), |_| false).unwrap();
        structure(&svg);
        assert!(
            svg.contains(&format!(r#"stroke="{}""#, style.input)),
            "{name}"
        );
        let bytes = svg.len() as u64;
        assert!(svg::mell_net(net, &style, &bounded(bytes - 1), |_| false).is_err());
        assert!(svg::mell_net(net, &style, &bounded(4 * bytes), |_| false).is_ok());
        let plain = Style::default().with_net(drawing).with_net_look(look);
        assert_ne!(
            svg,
            svg::mell_net(net, &plain, &unbounded(), |_| false).unwrap()
        );
        snapshot(&format!("{name}.svg"), &svg);
    }
    let dotted = format!(r#"stroke="{}""#, style.dominator);
    let drawing = svg::mell_net(&implication, &style, &unbounded(), |_| false).unwrap();
    assert!(drawing.contains(&dotted), "{drawing}");
}

/// A net's drawing estimated past its limit is not drawn; the estimate is
/// at least the drawing's bytes and within a few times of them, in every
/// drawing, also where a deep formula is written once per subformula.
#[test]
fn net_limit() {
    let chain = (1..=12)
        .map(|i| format!("a{i}"))
        .collect::<Vec<_>>()
        .join(" * (");
    let deep = format!("{chain}{} |- {chain}{}", ")".repeat(11), ")".repeat(11));
    for sequent in ["A * B |- B * A", deep.as_str()] {
        let net = ProofStructure::from_proof(
            &proof(sequent, Mode::CLASSICAL),
            Criterion::MLL,
            &Limits::default(),
            |_| false,
        );
        let net = net.unwrap();
        for style in [
            Style::default(),
            Style::default().with_net(NetDrawing::Compact),
            Style::default().with_essential(true),
        ] {
            let drawing = svg::net(&net, &style, &unbounded(), |_| false).unwrap();
            let bytes = drawing.len() as u64;
            assert!(matches!(
                svg::net(&net, &style, &bounded(bytes), |_| false),
                Err(Error::Refused(Refusal::Output { estimate_bytes, limit_bytes, .. }))
                    if estimate_bytes > bytes && limit_bytes == bytes
            ));
            assert_eq!(
                svg::net(&net, &style, &bounded(4 * bytes), |_| false),
                Ok(drawing)
            );
        }
    }
}

/// The SVG layout asks its stop condition in its first pass over the
/// inferences, before anything is written.
#[test]
fn svg_stops_in_its_layout() {
    let proof = proof("A * B |- B * A", Mode::CLASSICAL);
    let derivation = proof.derivation().unwrap();
    let mut out = String::new();
    let written = svg::write(&derivation, &Style::default(), &mut out, |_| true);
    assert!(matches!(
        written,
        Err(Error::Refused(Refusal::Stopped { .. }))
    ));
    assert_eq!(out, "");
}

/// Parses an SVG document, checks that every text, circle and path lies
/// inside its view box, and returns the number of `<text>`, `<path>` and
/// `<circle>` elements.
fn structure(document: &str) -> [usize; 3] {
    let document = roxmltree::Document::parse(document).expect("well-formed XML");
    let root = document.root_element();
    let view: Vec<i64> = root
        .attribute("viewBox")
        .unwrap()
        .split(' ')
        .map(|v| v.parse().unwrap())
        .collect();
    let inside = |x: i64, y: i64| (0..=view[2]).contains(&x) && (0..=view[3]).contains(&y);
    let mut counts = [0; 3];
    for e in document.descendants().filter(|e| e.is_element()) {
        let number = |name: &str| e.attribute(name).unwrap().parse::<i64>().unwrap();
        match e.tag_name().name() {
            "text" => {
                counts[0] += 1;
                let size = e
                    .attribute("font-size")
                    .map_or(1000, |_| number("font-size"));
                let (x, y) = (number("x"), number("y"));
                assert!(inside(x, y - size * 890 / 1000), "{e:?}");
                assert!(
                    inside(x + number("textLength"), y + size * 210 / 1000),
                    "{e:?}"
                );
            }
            "circle" => {
                counts[2] += 1;
                let (x, y, r) = (number("cx"), number("cy"), number("r"));
                assert!(inside(x - r, y - r) && inside(x + r, y + r), "{e:?}");
            }
            "path" => {
                counts[1] += 1;
                let d = e.attribute("d").unwrap();
                let (mut x, mut y) = (0, 0);
                // The commands, each a letter followed by its numbers.
                let mut rest = d;
                while let Some(letter) = rest.chars().next() {
                    let end = rest[1..]
                        .find(|c: char| c.is_ascii_uppercase())
                        .map_or(rest.len(), |i| i + 1);
                    let n: Vec<i64> = rest[1..end]
                        .split(' ')
                        .map(|v| v.parse().unwrap())
                        .collect();
                    match letter {
                        'M' | 'L' => (x, y) = (n[0], n[1]),
                        'H' => x = n[0],
                        'V' => y = n[0],
                        'A' => {
                            assert!(inside(x + n[0], y - n[1]), "{e:?}");
                            (x, y) = (n[5], n[6]);
                        }
                        _ => panic!("{d}"),
                    }
                    assert!(inside(x, y), "{e:?}");
                    rest = &rest[end..];
                }
            }
            _ => {}
        }
    }
    counts
}

/// The documents are well-formed and draw inside their view box, with one
/// text per conclusion and rule name and one line per inference; in a net
/// one text per piece of every occurrence's formula and one per
/// connective at its joint, and one path per premise edge and link, and
/// in a compact one a text per piece of the literals and the conclusions,
/// one per connective in its circle, and a path more per conclusion; the
/// raised `⊥` of a negated literal and the subscript of `&L₂` are texts
/// of their own.
#[test]
fn svg_structure() {
    let style = Style::default();
    let two_sided = proof("1, A & B, B -o C |- C", Mode::INTUITIONISTIC);
    let drawn = written(|out| {
        svg::write(
            &two_sided
                .derivation_within(
                    &ViewOptions::default().with_sides(Sides::Two),
                    &Limits::default(),
                    |_| false,
                )
                .unwrap(),
            &style,
            out,
            |_| false,
        )
    });
    assert_eq!(structure(&drawn), [11, 5, 0]);

    let sequent: Sequent = "A, A -o B |- B".parse().unwrap();
    let mut state = Interactive::new(&sequent, Mode::INTUITIONISTIC).unwrap();
    let goals = state
        .apply(
            GoalId::new(0),
            &Step::new(1, "⊸L".parse::<Named>().unwrap()).left(&[0]),
        )
        .unwrap();
    state.apply(goals[0], &Step::new(0, Rule::Ax)).unwrap();
    assert_eq!(
        structure(&written(|out| svg::write(
            &state.derivation().unwrap(),
            &style,
            out,
            |_| false
        ))),
        [6, 2, 0]
    );

    let net = ProofStructure::from_proof(
        &proof("A * B |- B * A", Mode::CLASSICAL),
        Criterion::MLL,
        &Limits::default(),
        |_| false,
    )
    .unwrap();
    assert_eq!(
        structure(&svg::net(&net, &style, &unbounded(), |_| false).unwrap()),
        [13, 6, 0]
    );
    let compact = style.clone().with_net(NetDrawing::Compact);
    assert_eq!(
        structure(&svg::net(&net, &compact, &unbounded(), |_| false).unwrap()),
        [13, 8, 2]
    );

    let sequent: Sequent = "x_1 * foo |- A".parse().unwrap();
    let drawn = svg::sequent(&sequent, Mode::CLASSICAL, &style, &Limits::default()).unwrap();
    assert_eq!(structure(&drawn), [5, 0, 0]);
}

/// PNG and PDF render a drawing with the font given: the PNG carries the
/// drawing's title, every PDF profile passes krilla's own validation, the
/// accessible one is tagged, and a PDF without a date is refused.
#[cfg(all(feature = "png", feature = "pdf"))]
#[test]
fn renders() {
    use deduxit::export::{pdf, png};
    let font =
        std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/fonts/Euler-Math.otf"))
            .unwrap();
    let derivation = proof("A, A -o B |- B", Mode::INTUITIONISTIC);
    let drawing = written(|out| {
        svg::write(
            &derivation
                .derivation_within(
                    &ViewOptions::default().with_sides(Sides::Two),
                    &Limits::default(),
                    |_| false,
                )
                .unwrap(),
            &Style::default(),
            out,
            |_| false,
        )
    });
    let image = png::from_svg(
        &drawing,
        &[&font],
        &png::Options::default(),
        &Limits::default(),
    )
    .unwrap();
    assert!(image.starts_with(b"\x89PNG"));
    assert!(image.windows(5).any(|w| w == b"Title"));
    let date = Some(pdf::Date::from_unix(1_791_158_399));
    for (compatible, accessible, version) in [
        (false, false, "%PDF-2.0"),
        (true, false, "%PDF-1.7"),
        (false, true, "%PDF-1.7"),
    ] {
        let mut options = pdf::Options::default();
        options.compatible = compatible;
        options.accessible = accessible;
        options.date = date;
        let document = pdf::from_svg(&drawing, &[&font], &options, &Limits::default()).unwrap();
        assert!(
            document.starts_with(version.as_bytes()),
            "{compatible} {accessible}"
        );
        let root = b"/StructTreeRoot";
        let tagged = document.windows(root.len()).any(|w| w == root);
        assert_eq!(tagged, accessible);
    }
    assert_eq!(
        pdf::from_svg(
            &drawing,
            &[&font],
            &pdf::Options::default(),
            &Limits::default()
        ),
        Err(Error::NoDate)
    );
}

/// The bounds of a render are compared before the SVG is parsed: a text
/// of many glyphs that is no document passes neither the memory bound
/// nor, with the size its root declares, the pixel bound, and each
/// refusal says so rather than that the document does not read.
#[cfg(all(feature = "png", feature = "pdf"))]
#[test]
fn render_bounds_come_first() {
    use deduxit::export::{pdf, png};
    let glyphs = format!("<svg><text>{}</text>", "x".repeat(1 << 16));
    let limits = Limits::default().with_memory_bytes(Some(64 << 20));
    assert!(matches!(
        png::from_svg(&glyphs, &[], &png::Options::default(), &limits),
        Err(Error::Refused(Refusal::Memory {
            limit_bytes: 67_108_864,
            needed_bytes: Some(estimate),
            ..
        })) if estimate > 1000 << 16
    ));
    let mut pdf = pdf::Options::default();
    pdf.date = Some(pdf::Date::from_unix(0));
    assert!(matches!(
        pdf::from_svg(&glyphs, &[], &pdf, &limits),
        Err(Error::Refused(Refusal::Memory { .. }))
    ));
    let wide = r#"<svg width="100000" height="1000.5px"><text>"#;
    assert!(matches!(
        png::from_svg(wide, &[], &png::Options::default(), &Limits::default()),
        Err(Error::Refused(Refusal::Pixels {
            pixels: 400_400_000,
            limit: png::Options::DEFAULT_PIXELS,
            ..
        }))
    ));
    // What no drawing of deduxit has is refused before the estimate, which
    // could not see its cost: six levels of seven `<use>` over a `<rect>`
    // took 227 MB under a bound of 64 MiB.
    for svg in [
        r##"<svg xmlns="http://www.w3.org/2000/svg"><rect id="r" width="9" height="9"/><use href="#r"/></svg>"##,
        r#"<svg><g><image width="9" height="9"/></g></svg>"#,
        r#"<svg><path xlink:href="x" d="M0 0"/></svg>"#,
        r#"<!DOCTYPE svg [<!ENTITY a "aa">]><svg><text>&a;</text></svg>"#,
        // An empty `<title/>` hid what followed it from the measure.
        r#"<svg><title/><use href="x"/></svg>"#,
        r#"<svg><desc/><image width="9" height="9"/></svg>"#,
        // A `>` in a quoted value ended the tag early, and white space in
        // an end tag left it open.
        r#"<svg><desc class=">"/><use href="x"/><desc></desc></svg>"#,
        r#"<svg><desc>a</desc ><use href="x"/><desc></desc></svg>"#,
    ] {
        assert!(
            matches!(
                png::from_svg(svg, &[], &png::Options::default(), &limits),
                Err(Error::NotSvg { .. })
            ),
            "{svg}"
        );
        assert!(
            matches!(
                pdf::from_svg(svg, &[], &pdf, &limits),
                Err(Error::NotSvg { .. })
            ),
            "{svg}"
        );
    }
}

/// Returns the disproof the default search gives `input` in `mode`.
fn disproof(input: &str, mode: Mode) -> deduxit::linear::Disproof {
    let sequent: Sequent = input.parse().unwrap();
    match prove(&sequent, mode, &Options::default())
        .unwrap()
        .into_verdict()
    {
        Verdict::Unprovable(disproof) => *disproof,
        other => panic!("{input}: {other:?}"),
    }
}

/// Every refutation `Disproof::check` accepts has a certificate for
/// deduxit's library, one-sided and two-sided, pinned as
/// `deduxit/refuted_*.v`, which the `rocq-deduxit` check compiles, but the
/// count equation of a sequent with a quantifier; an exhausted search,
/// and NanoYalla, have none. An ordinary sequent whose image an
/// assignment refutes has a certificate over `Prop` that it is not
/// valid, pinned as `not_valid_*.v`, which the `rocq` check compiles.
#[cfg(feature = "serialize")]
#[test]
fn disproof_certificates() {
    let options = rocq::Options::default().with_form(Form::Standalone);
    let write = |disproof: &deduxit::linear::Disproof, options: &rocq::Options| {
        let mut out = String::new();
        rocq::write_disproof(disproof, options, &mut out).map(|()| out)
    };
    let classical = Mode::CLASSICAL;
    let equation: deduxit::linear::Disproof = serde_json::from_str(
        r#"{"version":1,"sequent":{"terms":[{"V":0},{"D":1},{"⊗":[0,1]}],"roots":[2,0],
        "atoms":["A","B"],"antecedents":1},"mode":"intuitionistic","refutation":{"kind":
        "equation","formulas":2,"needed":3,"tensors":1,"pars":0,"ones":0,"bottoms":0,
        "mix":false}}"#,
    )
    .unwrap();
    for (name, disproof) in [
        ("classical", disproof("A + B |- A", classical)),
        (
            "classical_affine",
            disproof("A + B |- A", classical.with_affine()),
        ),
        ("unbalanced", disproof("A |- A * A", classical)),
        ("equation", disproof("|- A * ~A", classical)),
        (
            "equation_mix",
            disproof("|- (A * ~A) * 1", classical.with_mix()),
        ),
        (
            "ill_classical",
            disproof("A + B |- A", Mode::INTUITIONISTIC),
        ),
        ("ill_unbalanced", disproof("A |- B", Mode::INTUITIONISTIC)),
        ("ill_equation", equation),
        // Counts with copies of one sign, and state equations, some with
        // atoms no firing reaches, one with a clause used once.
        (
            "one_sided",
            disproof("!d, !((c * d * d) -o 1) |- c * c", classical),
        ),
        (
            "one_sided_negative",
            disproof("|- ~a * ~a, ?(~a * b), ~b", classical),
        ),
        (
            "ill_one_sided",
            disproof("!d, !((c * d * d) -o 1) |- c * c", Mode::INTUITIONISTIC),
        ),
        (
            "state_equation",
            disproof("|- a, ?(~a * (a par a)), ?((~a * ~c) * b), ~b", classical),
        ),
        (
            "state_equation_mix",
            disproof(
                "!(a -o a * a), !(a * c -o b * c), a |- b",
                classical.with_mix(),
            ),
        ),
        (
            "state_equation_affine",
            disproof(
                "|- a, ?(~a * (a par c)), ?(~a * b), ~a * ~b",
                classical.with_affine(),
            ),
        ),
        (
            "ill_state_equation",
            disproof(
                "a, a -o b, !(b -o b * c), !(b -o d) |- b * d",
                Mode::INTUITIONISTIC,
            ),
        ),
        (
            "ill_state_equation_affine",
            disproof(
                "!(a -o a * c), !(a -o b), a |- a * b",
                Mode::INTUITIONISTIC.with_affine(),
            ),
        ),
        // A sequent with a quantifier: a predicate weighed whole, or one
        // closed atom.
        (
            "first_order_one_sided",
            disproof("|- ~p(a), ?(exists x. ~p(x))", classical),
        ),
        (
            "first_order_unbalanced_symbol",
            disproof("forall x. p(x) |- p(a) * p(b)", classical),
        ),
        (
            "first_order_ill_one_sided",
            disproof("p(a), !(exists x. p(x)) |- 1", Mode::INTUITIONISTIC),
        ),
        (
            "first_order_ill_unbalanced",
            disproof(
                "p(a), !(forall x. p(x) -o q(x) * q(x)) |- r(a)",
                Mode::INTUITIONISTIC,
            ),
        ),
    ] {
        assert_eq!(disproof.check(), Ok(()), "{name}");
        snapshot(
            &format!("deduxit/refuted_{name}.v"),
            &write(&disproof, &options).unwrap(),
        );
    }
    let exhausted = disproof("A & B |- A * B", classical);
    assert!(matches!(
        write(&exhausted, &options),
        Err(Error::NoCertificate(Unsupported::Exhausted))
    ));
    // The library's count equation is propositional.
    let quantified = disproof("|- exists x. p(x) * ~p(x)", classical);
    assert!(matches!(
        quantified.refutation(),
        deduxit::linear::Refutation::Equation(_)
    ));
    assert!(matches!(
        write(&quantified, &options),
        Err(Error::NoCertificate(Unsupported::Quantifiers))
    ));
    // A disproof read from a file whose intuitionistic goal has no
    // conclusion holds, but has no two-sided statement.
    let headless: deduxit::linear::Disproof = serde_json::from_str(
        r#"{"version":2,"sequent":{"terms":[{"D":0},{"V":1}],"roots":[0,1],"atoms":["a","b"],
        "antecedents":1},"mode":"intuitionistic","refutation":{"kind":"classical",
        "assignment":[true,false]},"goal":[0]}"#,
    )
    .unwrap();
    assert_eq!(headless.check(), Ok(()));
    assert!(matches!(
        write(&headless, &options),
        Err(Error::GoalOutputs { count: 0, .. })
    ));
    let nanoyalla = options.clone().with_kernel(Some(Kernel::NanoYalla));
    assert!(matches!(
        write(&disproof("A |- B", classical), &nanoyalla),
        Err(Error::NoCertificate(Unsupported::Disproof))
    ));

    use deduxit::ordinary::{self, Logic};
    for (name, input, logic) in [
        ("lk", "a -> b, b |- a", Logic::Classical),
        ("lj", "|- a \\/ (b -> a)", Logic::Intuitionistic),
    ] {
        let sequent: ordinary::Sequent = input.parse().unwrap();
        let translation = ordinary::Options::new(logic).translation();
        let image = ordinary::translate(&sequent, logic, translation, &Limits::default()).unwrap();
        let outcome = prove(image.sequent(), image.mode(), &Options::default()).unwrap();
        let Verdict::Unprovable(refuted) = outcome.verdict() else {
            panic!("{input} is not valid");
        };
        let mut out = String::new();
        rocq::write_not_valid(&image, refuted, &options, &mut out).unwrap();
        snapshot(&format!("not_valid_{name}.v"), &out);
    }
}

/// A Kripke countermodel of an intuitionistic or minimal sequent has a
/// certificate for deduxit's library, pinned as `deduxit/countermodel_*.v`,
/// which the `rocq-deduxit` check compiles; a classical one, one world,
/// the certificate over `Prop`, pinned as `not_valid_kripke_lk.v`, which
/// the `rocq` check compiles. A model that does not refute, a text past
/// the bound and a stop write nothing.
#[test]
fn countermodel_certificates() {
    use deduxit::kripke::{Model, World};
    use deduxit::ordinary::{self, Countermodel, Logic};
    let options = rocq::Options::default().with_form(Form::Standalone);
    let world = |atoms: &[&str], falsity: bool, arrows: &[u32]| {
        World::new(
            atoms.iter().map(|&a| a.to_owned()).collect(),
            falsity,
            arrows.to_vec(),
        )
    };
    let countermodel = |input: &str, worlds: Vec<World>, at: u32| {
        let sequent: ordinary::Sequent = input.parse().unwrap();
        Countermodel::new(sequent, Model::new(worlds, at))
    };
    let write = |countermodel: &Countermodel, logic: Logic, limits: &Limits| {
        let mut out = String::new();
        rocq::write_countermodel(countermodel, logic, &options, limits, &mut out, |_| false)
            .map(|()| out)
    };
    let defaults = Limits::default();
    let two = || vec![world(&[], false, &[1]), world(&["a"], false, &[])];
    for (name, logic, model) in [
        (
            "excluded_middle",
            Logic::Intuitionistic,
            countermodel("|- a \\/ ~a", two(), 0),
        ),
        // Three worlds, and an atom only a later world names.
        (
            "independence",
            Logic::Intuitionistic,
            countermodel(
                "a -> b \\/ c |- (a -> b) \\/ (a -> c)",
                vec![
                    world(&[], false, &[1, 2]),
                    world(&["a", "b", "d"], false, &[]),
                    world(&["a", "c"], false, &[]),
                ],
                0,
            ),
        ),
        // A chain of three: world 0 sees world 2 through world 1, which
        // the certificate lists from the arrows' closure.
        (
            "chain",
            Logic::Intuitionistic,
            countermodel(
                "true, (a <-> b), false -> c |- ~~a -> a",
                vec![
                    world(&[], false, &[1]),
                    world(&[], false, &[2]),
                    world(&["a", "b"], false, &[]),
                ],
                0,
            ),
        ),
        // Minimal logic: a world forcing ⊥, and nothing right of ⊢.
        (
            "minimal",
            Logic::Minimal,
            countermodel("a, ~a |- b", vec![world(&["a"], true, &[])], 0),
        ),
        (
            "minimal_empty",
            Logic::Minimal,
            countermodel("a \\/ b |-", vec![world(&["a"], false, &[])], 0),
        ),
    ] {
        let out = write(&model, logic, &defaults).unwrap();
        snapshot(&format!("deduxit/countermodel_{name}.v"), &out);
    }
    let lk = countermodel("a -> b, b |- a", vec![world(&["b"], false, &[])], 0);
    snapshot(
        "not_valid_kripke_lk.v",
        &write(&lk, Logic::Classical, &defaults).unwrap(),
    );
    // World 1 forces the conclusion.
    assert!(matches!(
        write(
            &countermodel("|- a \\/ ~a", two(), 1),
            Logic::Intuitionistic,
            &defaults
        ),
        Err(Error::InvalidModel { .. })
    ));
    // ⊥ forced in intuitionistic logic.
    assert!(matches!(
        write(
            &countermodel("a, ~a |- b", vec![world(&["a"], true, &[])], 0),
            Logic::Intuitionistic,
            &defaults
        ),
        Err(Error::InvalidModel { .. })
    ));
    let mut small = Limits::default();
    small.derivation_bytes = Some(100);
    assert!(matches!(
        write(
            &countermodel("|- a \\/ ~a", two(), 0),
            Logic::Intuitionistic,
            &small
        ),
        Err(Error::Refused(Refusal::Output { .. }))
    ));
    // A chain of three takes three steps to list the worlds above each
    // world: three suffice to write it whole, two refuse it unwritten.
    let chain = || {
        countermodel(
            "~~a |- a",
            vec![
                world(&[], false, &[1]),
                world(&[], false, &[2]),
                world(&["a"], false, &[]),
            ],
            0,
        )
    };
    let mut three = Limits::default();
    three.work = Some(3);
    assert!(write(&chain(), Logic::Intuitionistic, &three).is_ok());
    three.work = Some(2);
    let mut out = String::new();
    assert!(matches!(
        rocq::write_countermodel(
            &chain(),
            Logic::Intuitionistic,
            &options,
            &three,
            &mut out,
            |_| false
        ),
        Err(Error::Refused(Refusal::Work { limit: 2, .. }))
    ));
    assert_eq!(out, "");
    let mut out = String::new();
    assert!(matches!(
        rocq::write_countermodel(
            &countermodel("|- a \\/ ~a", two(), 0),
            Logic::Intuitionistic,
            &options,
            &defaults,
            &mut out,
            |_| true,
        ),
        Err(Error::Refused(Refusal::Stopped { .. }))
    ));
    assert_eq!(out, "");
}

/// A Kripke countermodel is drawn as rows of worlds with arrows up,
/// pinned as `kripke_*.svg`, which the `export` check renders: its title
/// names the sequent, its description reads every world and ends with
/// why the sequent fails, and the model's world is outlined in the
/// highlight colour. A model that does not refute, and a drawing past
/// the bound, are not drawn.
/// A modal outcome has a certificate for deduxit's library, pinned as
/// `deduxit/modal_*.v`, which the `rocq-deduxit` check compiles: a valid
/// sequent for each frame rule (`Ref`, `Ser`, `Sym`, `Trans`, `Eucl`) and
/// one of every connective, a node two premises share (under a `let`), a
/// session's labelled root (`lvalid`), and a countermodel per kind of
/// system. A derivation of another calculus, one the checker refuses and a
/// text past the bound write nothing.
#[test]
fn modal_certificates() {
    use deduxit::modal::{self, System};
    use deduxit::rules::{Apply, Interactive as Session};
    let options = rocq::Options::default().with_form(Form::Standalone);
    let limits = Limits::default();
    let decided = |text: &str, system: System| {
        let sequent: modal::Sequent = text.parse().unwrap();
        modal::decide(&sequent, &modal::Options::new(system)).unwrap()
    };
    let derivation = |text: &str, system: System| match decided(text, system).verdict {
        modal::Verdict::Valid(modal::Evidence::Derivation(derivation)) => *derivation,
        other => panic!("{text} in {system}: {other:?}"),
    };
    let labelled = |derivation: &deduxit::rules::Derivation, limits: &Limits| {
        let mut out = String::new();
        rocq::write_labelled(derivation, &options, limits, &mut out, |_| false).map(|()| out)
    };
    for (name, text, system) in [
        ("reflexive", "[]p |- p", System::T),
        ("serial", "[]p |- <>p", System::D),
        ("symmetric", "p |- []<>p", System::B),
        ("transitive", "[]p -> [][]p", System::S4),
        ("euclidean", "<>p |- []<>p", System::K5),
        (
            "connectives",
            "[](p <-> q), ~<>~r, true |- ([]p -> []q) /\\ (r \\/ false), []r",
            System::K,
        ),
    ] {
        let out = labelled(&derivation(text, system), &limits).unwrap();
        snapshot(&format!("deduxit/modal_{name}.v"), &out);
    }
    // R∧ on p ∧ p: both premises are one node.
    let mut document = serde_json::to_value(derivation("p |- p /\\ p", System::K)).unwrap();
    let nodes = document["nodes"].as_array_mut().unwrap();
    let root = nodes.len() - 1;
    let first = nodes[root]["premises"][0].clone();
    nodes[root]["premises"] = serde_json::json!([first, first]);
    let shared: deduxit::rules::Derivation = deduxit::wire::upgrade(&document, &limits).unwrap();
    // Written once per use, as the library's checker walks it.
    let out = labelled(&shared, &limits).unwrap();
    assert_eq!(out.matches("(Ax ").count(), 2, "{out}");
    snapshot("deduxit/modal_shared.v", &out);
    // An outcome is stated as its sequent is written, repeated formulas
    // included, which the derivation's root holds once.
    let mut out = String::new();
    rocq::write_modal_outcome(
        &decided("q, p, q |- p, r, p", System::K),
        &options,
        &limits,
        &mut out,
        |_| false,
    )
    .unwrap();
    assert!(
        out.contains(r#"[var "q"; var "p"; var "q"] [var "p"; var "r"; var "p"]"#),
        "{out}"
    );
    snapshot("deduxit/modal_repeated.v", &out);
    // A derivation that rests on an assumption has no certificate.
    let calculus = modal::calculus(System::K, &limits).unwrap();
    let mut assumed = Session::within(calculus, "|- w0 : p", &["|- w0 : p"], &limits).unwrap();
    let goal = assumed.goals().collect::<Vec<_>>()[0];
    assumed.assume(goal).unwrap();
    assert!(matches!(
        labelled(&assumed.finished(|_| false).unwrap(), &limits),
        Err(Error::NoCertificate(Unsupported::Assumption))
    ));
    // A labelled root: w0 sees w1, and □p at w0 gives p at w1.
    let calculus = modal::calculus(System::K, &limits).unwrap();
    let mut session =
        Session::within(calculus, "w0 : []p, w0 R w1 |- w1 : p", &[], &limits).unwrap();
    let opened = session
        .apply(
            session.goals().collect::<Vec<_>>()[0],
            &Apply::new("L□").at(&[0, 1]),
        )
        .unwrap();
    let ax = session
        .rules(opened[0])
        .unwrap()
        .into_iter()
        .find(|r| r.rule == "ax")
        .unwrap();
    session
        .apply(opened[0], &Apply::new("ax").at(&ax.at))
        .unwrap();
    let out = labelled(&session.finished(|_| false).unwrap(), &limits).unwrap();
    assert!(
        out.contains("lvalid") && out.contains("labelled_soundness"),
        "{out}"
    );
    snapshot("deduxit/modal_labelled.v", &out);
    // Countermodels of the four kinds of system: none, reflexive,
    // transitive and reflexive, euclidean.
    for (name, text, system) in [
        ("k", "[]p |- p", System::K),
        ("t", "|- []p -> [][]p", System::T),
        ("s4", "<>[]p |- []<>p", System::S4),
        ("kd45", "[]p |- p", System::KD45),
        ("s5", "<>p |- []p", System::S5),
    ] {
        let outcome = decided(text, system);
        let countermodel = outcome
            .verdict
            .counterexample()
            .and_then(deduxit::modal::Counterexample::kripke)
            .unwrap();
        let mut out = String::new();
        rocq::write_modal_countermodel(countermodel, &options, &limits, &mut out, |_| false)
            .unwrap();
        snapshot(&format!("deduxit/modal_countermodel_{name}.v"), &out);
    }
    // Another calculus, a refused derivation and a small bound.
    let mut other = serde_json::to_value(derivation("[]p |- p", System::T)).unwrap();
    other["calculus"] = serde_json::json!("G3K");
    let other: deduxit::rules::Derivation = deduxit::wire::upgrade(&other, &limits).unwrap();
    assert!(labelled(&other, &limits).is_err());
    assert!(matches!(
        labelled(&shared, &Limits::default().with_derivation_bytes(Some(64))),
        Err(Error::Refused(Refusal::Output { .. }))
    ));
}

#[test]
fn countermodel_drawings() {
    use deduxit::kripke::{Model, World};
    use deduxit::ordinary::{self, Countermodel, Logic};
    let world = |atoms: &[&str], falsity: bool, arrows: &[u32]| {
        World::new(
            atoms.iter().map(|&a| a.to_owned()).collect(),
            falsity,
            arrows.to_vec(),
        )
    };
    let countermodel = |input: &str, worlds: Vec<World>, at: u32| {
        let sequent: ordinary::Sequent = input.parse().unwrap();
        Countermodel::new(sequent, Model::new(worlds, at))
    };
    let draw = |countermodel: &Countermodel, logic: Logic, limits: &Limits| {
        svg::countermodel(countermodel, logic, &Style::default(), limits, |_| false)
    };
    let defaults = Limits::default();
    // Arrows written twice and an arrow past a row: each drawn once.
    let independence = countermodel(
        "a -> b \\/ c |- (a -> b) \\/ (a -> c)",
        vec![
            world(&[], false, &[2, 1, 2]),
            world(&["a", "b"], false, &[]),
            world(&["a", "c"], false, &[]),
        ],
        0,
    );
    let drawn = draw(&independence, Logic::Intuitionistic, &defaults).unwrap();
    assert!(drawn.contains("<title>A countermodel of a → (b ∨ c) ⊢ (a → b) ∨ (a → c)</title>"));
    assert!(drawn.contains(
        "<desc>A Kripke model of 3 worlds. An arrow points from a world to a world above it, \
         which forces everything the world below forces.\nWorld 0, the model's world, forces \
         nothing; worlds 1 and 2 are above it.\nWorld 1 forces a and b.\nWorld 2 forces a and \
         c.\nWorld 0 forces each formula left of ⊢ and not the one right of it, so a → (b ∨ c) ⊢ \
         (a → b) ∨ (a → c) is not valid in intuitionistic logic.</desc>"
    ));
    assert!(drawn.contains(r##"<rect id="w0""##) && drawn.contains(r##"stroke="#d55e00""##));
    assert_eq!(
        drawn.matches("<path d=\"M").count(),
        4,
        "two arrows, two heads"
    );
    snapshot("kripke_independence.svg", &drawn);
    let minimal = countermodel(
        "~a |- b",
        vec![world(&[], false, &[1]), world(&["a"], true, &[])],
        0,
    );
    let drawn = draw(&minimal, Logic::Minimal, &defaults).unwrap();
    assert!(drawn.contains("World 1 forces a and ⊥."));
    snapshot("kripke_minimal.svg", &drawn);
    // LaTeX and Typst write the same models as tables, a row per world,
    // the model's world bold and `⊥` after the atoms.
    let latex_options = latex::Options::default().with_form(Form::Standalone);
    let typst_options = typst::Options::default().with_form(Form::Standalone);
    for (name, countermodel, logic) in [
        ("independence", &independence, Logic::Intuitionistic),
        ("minimal", &minimal, Logic::Minimal),
    ] {
        let tex =
            latex::countermodel(countermodel, logic, &latex_options, &defaults, |_| false).unwrap();
        snapshot(&format!("kripke_{name}.tex"), &tex);
        let typ =
            typst::countermodel(countermodel, logic, &typst_options, &defaults, |_| false).unwrap();
        snapshot(&format!("kripke_{name}.typ"), &typ);
    }
    let tex = latex::countermodel(
        &independence,
        Logic::Intuitionistic,
        &latex::Options::default(),
        &defaults,
        |_| false,
    )
    .unwrap();
    assert!(
        tex.contains("$\\mathbf{w_{0}}$ & $w_{1}$, $w_{2}$ &  \\\\\n$w_{1}$ &  & $a$, $b$ \\\\"),
        "{tex}"
    );
    let tex = latex::countermodel(
        &minimal,
        Logic::Minimal,
        &latex::Options::default(),
        &defaults,
        |_| false,
    )
    .unwrap();
    assert!(tex.contains("$w_{1}$ &  & $a$, $\\bot$ \\\\"), "{tex}");
    // A table past the bound is refused before it is written, a stop
    // ends it, and a model that does not refute its sequent is refused.
    assert!(matches!(
        latex::countermodel(
            &independence,
            Logic::Intuitionistic,
            &latex_options,
            &Limits::default().with_derivation_bytes(Some(100)),
            |_| false
        ),
        Err(Error::Refused(Refusal::Output { .. }))
    ));
    assert!(matches!(
        typst::countermodel(
            &independence,
            Logic::Intuitionistic,
            &typst_options,
            &defaults,
            |progress| progress.phase == deduxit::Phase::Write
        ),
        Err(Error::Refused(Refusal::Stopped { .. }))
    ));
    assert!(
        latex::countermodel(
            &minimal,
            Logic::Intuitionistic,
            &latex_options,
            &defaults,
            |_| false
        )
        .is_err()
    );
    // A modal model: its world at the top, loops as curls, two worlds
    // that see each other two arrows side by side, an arrow across a row.
    let sequent: deduxit::modal::Sequent = "[]p, <>~q |- q".parse().unwrap();
    let model = deduxit::kripke::Model::new(
        vec![
            world(&["p"], false, &[0, 1, 2]),
            world(&["p"], false, &[0, 1, 2]),
            world(&["p"], false, &[0, 1, 2]),
        ],
        0,
    );
    let modal = deduxit::modal::Countermodel::new(sequent, deduxit::modal::System::S5, model);
    let drawn = svg::modal_countermodel(&modal, &Style::default(), &defaults, |_| false).unwrap();
    assert!(drawn.contains("<title>A countermodel of □p, ◇¬q ⊢ q in S5</title>"));
    assert!(
        drawn
            .contains("World 0, the model's world, forces p; it sees itself, world 1 and world 2.")
    );
    assert_eq!(drawn.matches('C').count(), 3, "a curl per world: {drawn}");
    snapshot("kripke_modal.svg", &drawn);
    let tex = latex::modal_countermodel(&modal, &latex_options, &defaults, |_| false).unwrap();
    assert!(tex.contains("world & sees & forces"), "{tex}");
    snapshot("kripke_modal.tex", &tex);
    let typ = typst::modal_countermodel(&modal, &typst_options, &defaults, |_| false).unwrap();
    assert!(
        typ.contains("[$bold(w_0)$], [$w_0$, $w_1$, $w_2$], [$p$],"),
        "{typ}"
    );
    snapshot("kripke_modal.typ", &typ);
    // An arrow past a row bows out, so that it does not run through the
    // box between.
    let skipping = countermodel(
        "|- a \\/ ~a",
        vec![
            world(&[], false, &[1, 2]),
            world(&[], false, &[2]),
            world(&["a"], false, &[]),
        ],
        0,
    );
    let drawn = draw(&skipping, Logic::Intuitionistic, &defaults).unwrap();
    assert_eq!(
        drawn.matches('Q').count(),
        1,
        "one arrow past a row: {drawn}"
    );
    // World 1 forces the conclusion.
    let wrong = countermodel(
        "|- a \\/ ~a",
        vec![world(&[], false, &[1]), world(&["a"], false, &[])],
        1,
    );
    assert!(matches!(
        draw(&wrong, Logic::Intuitionistic, &defaults),
        Err(Error::InvalidModel { .. })
    ));
    let mut small = Limits::default();
    small.derivation_bytes = Some(1000);
    assert!(matches!(
        draw(&independence, Logic::Intuitionistic, &small),
        Err(Error::Refused(Refusal::Output { .. }))
    ));
}

/// Every step of an elimination on the net of an intuitionistic proof,
/// with and without boxes, drawn under `Style::essential` as the front
/// ends draw an intuitionistic net, is written in the intuitionistic
/// syntax: no classical symbol, every cut link's bar and the reduced one
/// in the highlight colour, in both drawings; the net reached too.
#[test]
fn an_intuitionistic_elimination_is_drawn_in_its_syntax() {
    use deduxit::linear::nets::cut;
    use deduxit::linear::proofs::cut::Options as Bounds;
    const CLASSICAL: [&str; 4] = ["~", "⅋", "⊥", "?"];
    let classical = |svg: &str| {
        let body = svg.replace("<?xml", "").replace("?>", "");
        CLASSICAL.into_iter().find(|symbol| body.contains(symbol))
    };
    let styles = [NetDrawing::Formulas, NetDrawing::Compact]
        .map(|d| Style::default().with_net(d).with_essential(true));
    let (mut drawn, mut steps) = (0, 0);
    for (input, formula, left) in [
        ("a, a -o b |- b", "a -o b", &[1][..]),
        ("a * b |- b * a", "b * a", &[0][..]),
        ("!a, !b |- !(a * b) * a", "!a", &[0][..]),
        ("!a |- a * a", "!a", &[0][..]),
    ] {
        let proof = cut_proof(input, Mode::INTUITIONISTIC, formula, left);
        let criterion = Criterion::of(Mode::INTUITIONISTIC).unwrap();
        let mut check = |svg: String, what: &str| {
            assert_eq!(classical(&svg), None, "{input}: {what}:\n{svg}");
            drawn += 1;
        };
        if proof.sequent().fragment().has_exponentials() {
            let net = MellStructure::from_proof(&proof, criterion, &Limits::default(), |_| false)
                .unwrap();
            let mut seen = Vec::new();
            let end = cut::eliminate(&net, &Bounds::default(), &Limits::default(), |_| false, {
                |before: &MellStructure, step: &cut::Step| seen.push((before.clone(), *step))
            })
            .unwrap();
            for (before, step) in &seen {
                let (x, y) = step.cut;
                for style in &styles {
                    let svg =
                        svg::mell_net_step(before, step, style, &unbounded(), |_| false).unwrap();
                    assert!(svg.contains(&format!(r#"id="c{}-{}""#, x.get(), y.get())));
                    check(svg, "a step");
                }
            }
            steps += seen.len();
            for style in &styles {
                check(
                    svg::mell_net(&end.net, style, &unbounded(), |_| false).unwrap(),
                    "the net reached",
                );
            }
        } else {
            let net = ProofStructure::from_proof(&proof, criterion, &Limits::default(), |_| false)
                .unwrap();
            let mut seen = Vec::new();
            let end = cut::eliminate(&net, &Bounds::default(), &Limits::default(), |_| false, {
                |before: &ProofStructure, step: &cut::Step| seen.push((before.clone(), *step))
            })
            .unwrap();
            for (before, step) in &seen {
                let (x, y) = step.cut;
                for style in &styles {
                    let svg = svg::net_step(before, step, style, &unbounded(), |_| false).unwrap();
                    assert!(svg.contains(&format!(r#"id="c{}-{}""#, x.get(), y.get())));
                    check(svg, "a step");
                }
            }
            steps += seen.len();
            for style in &styles {
                check(
                    svg::net(&end.net, style, &unbounded(), |_| false).unwrap(),
                    "the net reached",
                );
            }
        }
    }
    assert!(
        steps >= 8 && drawn > 2 * steps,
        "{steps} steps, {drawn} drawings"
    );
}

/// Each target's `to_string` is its `write` into a `String` with a stop
/// that never fires.
#[test]
fn to_string_is_write_into_a_string() {
    let proof = proof("a -o b, a |- b", Mode::INTUITIONISTIC);
    let derivation = proof.derivation().unwrap();
    let latex = latex::Options::default();
    assert_eq!(
        latex::to_string(&derivation, &latex).unwrap(),
        written(|out| latex::write(&derivation, &latex, out, |_| false)),
    );
    let typst = typst::Options::default();
    assert_eq!(
        typst::to_string(&derivation, &typst).unwrap(),
        written(|out| typst::write(&derivation, &typst, out, |_| false)),
    );
    let style = Style::default();
    assert_eq!(
        svg::to_string(&derivation, &style).unwrap(),
        written(|out| svg::write(&derivation, &style, out, |_| false)),
    );
    let rocq = rocq::Options::default();
    assert_eq!(
        rocq::to_string(&derivation, &rocq).unwrap(),
        certificate(|out| rocq::write(&derivation, &rocq, out, |_| false)).unwrap(),
    );
}

/// A derivation of a rule file is drawn well formed whatever the file
/// names: a rule named with `_` and `*` keeps them as text, a sequent cut
/// at the printer's bound closes every group it opened, and a control
/// character, which the drawings take as a mark, is refused when the file
/// is read.
#[test]
fn rules_drawings_stay_well_formed() {
    use deduxit::rules::{Calculus, Derivation, Drawing};
    let read = |file: serde_json::Value| -> Result<Calculus, Error> {
        deduxit::wire::upgrade(&file, &Limits::default())
    };
    let file = |rule: &str, symbol: &str| {
        serde_json::json!({
            "version": 15, "name": "Odd",
            "connectives": [{"name": "g", "arity": 1, "fixity": "function", "symbol": symbol}],
            "sequent": [{"name": "left", "discipline": "multiset"}, {"name": "right", "mark": "⊢", "discipline": "multiset"}],
            "variables": {"formula": ["A"]},
            "rules": [{"name": rule, "conclusion": {"left": ["A"], "right": ["A"]}}]
        })
    };
    let calculus = read(file("and_intro*", "g")).unwrap();
    // A term g(g(…(a…))) 800 deep and an atom of 5000 letters, each past
    // the printer's bound of 4096 characters.
    let long = "a".repeat(5000);
    let mut terms = vec![serde_json::json!("a"), serde_json::json!(long)];
    for depth in 0..800 {
        terms.push(serde_json::json!([
            "g",
            if depth == 0 { 0 } else { depth + 1 }
        ]));
    }
    let deep = terms.len() - 1;
    let derivation: Derivation = deduxit::wire::upgrade(
        serde_json::json!({
            "version": 15, "calculus": "Odd", "terms": terms,
            "nodes": [{"sequent": [[deep, 1], [deep]], "rule": "and_intro*"}]
        }),
        &Limits::default(),
    )
    .unwrap();
    let drawing = Drawing::new(&calculus, &derivation, &Limits::default()).unwrap();
    let tex = latex::to_string(&drawing, &latex::Options::default()).unwrap();
    let balanced = |text: &str, open: char, close: char| {
        text.chars().filter(|&c| c == open).count() == text.chars().filter(|&c| c == close).count()
    };
    assert!(
        balanced(&tex, '{', '}') && balanced(&tex, '(', ')'),
        "{tex}"
    );
    assert!(
        tex.contains(r"\mathrm{and}\mathrm{\_}\mathrm{intro}"),
        "{tex}"
    );
    let typ = typst::to_string(&drawing, &typst::Options::default()).unwrap();
    assert!(balanced(&typ, '(', ')'), "{typ}");
    assert_eq!(typ.matches('"').count() % 2, 0, "{typ}");
    assert!(!typ.contains("^*"), "{typ}");
    let svg = svg::to_string(&drawing, &Style::default()).unwrap();
    assert!(svg.contains("by and_intro*"), "{svg}");

    let refused = read(file("r", "\u{2}")).unwrap_err();
    assert_eq!(refused.code(), "invalid_calculus");
    assert!(read(file("r\u{3}", "g")).is_err());
}

/// Returns an NJ derivation of `(a ∨ b) → (b ∨ a)`: `∨E` discharges `a`
/// and `b` in two subproofs, `→I` discharges `a ∨ b`.
fn commuted_disjunction() -> (deduxit::rules::Calculus, deduxit::rules::Derivation) {
    let nj: deduxit::rules::Calculus = deduxit::wire::upgrade(
        &mut serde_json::Deserializer::from_str(deduxit::rules::NJ),
        &Limits::default(),
    )
    .unwrap();
    let derivation: deduxit::rules::Derivation = deduxit::wire::upgrade(
        serde_json::json!({
            "version": 15, "calculus": "NJ",
            "terms": ["a", "b", ["∨", 0, 1], ["∨", 1, 0], ["→", 2, 3]],
            "scopes": [0, 1, 1],
            "nodes": [
                {"sequent": [[2]], "hypothesis": true, "scope": 1},
                {"sequent": [[0]], "hypothesis": true, "scope": 2},
                {"sequent": [[3]], "rule": "∨I₂", "premises": [1], "scope": 2},
                {"sequent": [[1]], "hypothesis": true, "scope": 3},
                {"sequent": [[3]], "rule": "∨I₁", "premises": [3], "scope": 3},
                {"sequent": [[3]], "rule": "∨E", "premises": [0, 2, 4], "scope": 1},
                {"sequent": [[4]], "rule": "→I", "premises": [5]}
            ]
        }),
        &Limits::default(),
    )
    .unwrap();
    derivation
        .check(&nj, &Limits::default(), |_| false)
        .unwrap();
    (nj, derivation)
}

/// Natural deduction is drawn as textbooks draw it: hypotheses alone at
/// the leaves, each discharged one bracketed with its number and the rule
/// that discharges it carrying the number.
#[test]
fn natural_deduction_trees() {
    let (nj, derivation) = commuted_disjunction();
    let drawing = deduxit::rules::Drawing::new(&nj, &derivation, &Limits::default()).unwrap();
    pin("natural", &drawing);
    let tex = latex::to_string(&drawing, &latex::Options::default()).unwrap();
    assert!(tex.contains(r"\hypo{[a]^{1}}"), "{tex}");
    assert!(
        tex.contains(r"\infer3[$\lor\mathrm{E}^{1,2}$]{b \lor a}"),
        "{tex}"
    );
    assert!(tex.contains(r"\infer1[$\to\mathrm{I}^{3}$]"), "{tex}");
    let svg = svg::to_string(&drawing, &Style::default()).unwrap();
    assert!(svg.contains("[a ∨ b]³, by hypothesis"), "{svg}");
}

/// A Fitch proof keeps each subproof's lines together under its
/// hypotheses, with the line it concludes last, and cites a subproof by
/// its first and last line.
#[test]
fn fitch_text() {
    let (nj, derivation) = commuted_disjunction();
    let options = deduxit::rules::FitchOptions::default();
    let fitch = deduxit::rules::Fitch::new(&nj, &derivation, &options, &Limits::default()).unwrap();
    assert_eq!(
        fitch.to_string(),
        "\
1 │ │ a ∨ b
  │ ├───
2 │ │ │ a
  │ │ ├───
3 │ │ │ b ∨ a       ∨I₂ 2
4 │ │ │ b
  │ │ ├───
5 │ │ │ b ∨ a       ∨I₁ 4
6 │ │ b ∨ a         ∨E 1, 2–3, 4–5
7 │ a ∨ b → b ∨ a   →I 1–6
"
    );
    pin("fitch", &fitch);
    let typ = typst::to_string(&fitch, &typst::Options::default()).unwrap();
    assert!(
        typ.contains("  ($b ∨ a$, [$∨ upright(E)$ 1, 2–3, 4–5]),"),
        "{typ}"
    );
    let svg = svg::to_string(&fitch, &Style::default()).unwrap();
    assert!(
        svg.contains("Line 6, b ∨ a: by ∨E from line 1, the subproof of lines 2 to 3 and the subproof of lines 4 to 5."),
        "{svg}"
    );
}

/// A proof whose subproof's conclusion a line inside it uses has no
/// Fitch proof, which says why; it is still drawn as a tree.
#[test]
fn fitch_refuses_a_conclusion_used_inside_its_subproof() {
    let nj: deduxit::rules::Calculus = deduxit::wire::upgrade(
        &mut serde_json::Deserializer::from_str(deduxit::rules::NJ),
        &Limits::default(),
    )
    .unwrap();
    let derivation: deduxit::rules::Derivation = deduxit::wire::upgrade(
        serde_json::json!({
            "version": 15, "calculus": "NJ",
            "terms": ["a", ["∧", 0, 0], ["→", 0, 1]],
            "scopes": [0],
            "nodes": [
                {"sequent": [[0]], "hypothesis": true, "scope": 1},
                {"sequent": [[1]], "rule": "∧I", "premises": [0, 0], "scope": 1},
                {"sequent": [[0]], "rule": "∧E₁", "premises": [1], "scope": 1},
                {"sequent": [[2]], "rule": "→I", "premises": [1]}
            ]
        }),
        &Limits::default(),
    )
    .unwrap();
    derivation
        .check(&nj, &Limits::default(), |_| false)
        .unwrap();
    let options = deduxit::rules::FitchOptions::default();
    let refused =
        deduxit::rules::Fitch::new(&nj, &derivation, &options, &Limits::default()).unwrap_err();
    assert_eq!(refused.code(), "not_fitch");
    assert!(
        refused.to_string().contains("uses its conclusion"),
        "{refused}"
    );
    assert!(deduxit::rules::Drawing::new(&nj, &derivation, &Limits::default()).is_ok());
}

/// A rule that cites a hypothesis of a scope around it discharges
/// nothing and carries no mark; each `→I` carries the mark of the
/// hypothesis it discharges, and an assumption stands without brackets.
#[test]
fn only_a_discharge_is_marked() {
    let nj: deduxit::rules::Calculus = deduxit::wire::upgrade(
        &mut serde_json::Deserializer::from_str(deduxit::rules::NJ),
        &Limits::default(),
    )
    .unwrap();
    let read = |document: serde_json::Value| -> deduxit::rules::Derivation {
        let derivation = deduxit::wire::upgrade(document, &Limits::default()).unwrap();
        deduxit::rules::Derivation::check(&derivation, &nj, &Limits::default(), |_| false).unwrap();
        derivation
    };
    let latex_of = |derivation: &deduxit::rules::Derivation| {
        let drawing = deduxit::rules::Drawing::new(&nj, derivation, &Limits::default()).unwrap();
        latex::to_string(&drawing, &latex::Options::default()).unwrap()
    };
    let pair = read(serde_json::json!({
        "version": 15, "calculus": "NJ",
        "terms": ["a", "b", ["∧", 0, 1], ["→", 1, 2], ["→", 0, 3]],
        "scopes": [0, 1],
        "nodes": [
            {"sequent": [[0]], "hypothesis": true, "scope": 1},
            {"sequent": [[1]], "hypothesis": true, "scope": 2},
            {"sequent": [[2]], "rule": "∧I", "premises": [0, 1], "scope": 2},
            {"sequent": [[3]], "rule": "→I", "premises": [2], "scope": 1},
            {"sequent": [[4]], "rule": "→I", "premises": [3]}
        ]
    }));
    let tex = latex_of(&pair);
    assert!(tex.contains(r"\hypo{[a]^{2}}"), "{tex}");
    assert!(tex.contains(r"\hypo{[b]^{1}}"), "{tex}");
    assert!(tex.contains(r"\infer2[$\land\mathrm{I}$]"), "{tex}");
    assert!(tex.contains(r"\infer1[$\to\mathrm{I}^{2}$]"), "{tex}");
    // An assumption, used inside a subproof, has no brackets.
    let assumed = read(serde_json::json!({
        "version": 15, "calculus": "NJ",
        "terms": ["a", "b", ["∧", 0, 1], ["→", 1, 2]],
        "scopes": [0],
        "nodes": [
            {"sequent": [[0]], "hypothesis": true},
            {"sequent": [[1]], "hypothesis": true, "scope": 1},
            {"sequent": [[2]], "rule": "∧I", "premises": [0, 1], "scope": 1},
            {"sequent": [[3]], "rule": "→I", "premises": [2]}
        ]
    }));
    let tex = latex_of(&assumed);
    assert!(tex.contains(r"\hypo{a}"), "{tex}");
    assert!(tex.contains(r"\hypo{[b]^{1}}"), "{tex}");
    assert!(tex.contains(r"\infer2[$\land\mathrm{I}$]"), "{tex}");
}

/// A Fitch proof's description calls a line a hypothesis only when it is
/// one: a subproof without hypotheses opens with a rule's line.
#[test]
fn fitch_describes_each_line_by_what_it_is() {
    let nj: deduxit::rules::Calculus = deduxit::wire::upgrade(
        &mut serde_json::Deserializer::from_str(deduxit::rules::NJ),
        &Limits::default(),
    )
    .unwrap();
    // b → ⊤: `→I` discharges nothing of a subproof that holds `⊤I` alone.
    let derivation: deduxit::rules::Derivation = deduxit::wire::upgrade(
        serde_json::json!({
            "version": 15, "calculus": "NJ",
            "terms": ["b", ["⊤"], ["→", 0, 1]],
            "scopes": [0],
            "nodes": [
                {"sequent": [[1]], "rule": "⊤I", "scope": 1},
                {"sequent": [[2]], "rule": "→I", "premises": [0]}
            ]
        }),
        &Limits::default(),
    )
    .unwrap();
    derivation
        .check(&nj, &Limits::default(), |_| false)
        .unwrap();
    let options = deduxit::rules::FitchOptions::default();
    let fitch = deduxit::rules::Fitch::new(&nj, &derivation, &options, &Limits::default()).unwrap();
    let svg = svg::to_string(&fitch, &Style::default()).unwrap();
    assert!(svg.contains("Line 1, ⊤: by ⊤I."), "{svg}");
    assert!(
        svg.contains("Line 2, b → ⊤: by →I from the subproof of lines 1 to 1."),
        "{svg}"
    );
}

/// A hypothesis is a node per use; the Fitch proof shows those of one
/// subproof with equal formulas as one line, the tree a leaf per use.
#[test]
fn fitch_shows_a_hypothesis_used_twice_once() {
    let nj: deduxit::rules::Calculus = deduxit::wire::upgrade(
        &mut serde_json::Deserializer::from_str(deduxit::rules::NJ),
        &Limits::default(),
    )
    .unwrap();
    let derivation: deduxit::rules::Derivation = deduxit::wire::upgrade(
        serde_json::json!({
            "version": 15, "calculus": "NJ",
            "terms": ["a", ["∧", 0, 0], ["→", 0, 1]],
            "scopes": [0],
            "nodes": [
                {"sequent": [[0]], "hypothesis": true, "scope": 1},
                {"sequent": [[0]], "hypothesis": true, "scope": 1},
                {"sequent": [[1]], "rule": "∧I", "premises": [0, 1], "scope": 1},
                {"sequent": [[2]], "rule": "→I", "premises": [2]}
            ]
        }),
        &Limits::default(),
    )
    .unwrap();
    derivation
        .check(&nj, &Limits::default(), |_| false)
        .unwrap();
    let options = deduxit::rules::FitchOptions::default();
    let fitch = deduxit::rules::Fitch::new(&nj, &derivation, &options, &Limits::default()).unwrap();
    let text = fitch.to_string();
    assert_eq!(fitch.len(), 3, "{text}");
    assert!(
        text.contains("∧I 1, 1") && text.contains("→I 1–2"),
        "{text}"
    );
    let drawing = deduxit::rules::Drawing::new(&nj, &derivation, &Limits::default()).unwrap();
    assert_eq!(drawing.nodes().len(), 4);
}

/// A session's derived line cited twice is one node: the Fitch proof
/// shows it once and cites it twice, the tree draws it under each parent.
#[test]
fn a_line_cited_twice_is_one_fitch_line() {
    let nj: deduxit::rules::Calculus = deduxit::wire::upgrade(
        &mut serde_json::Deserializer::from_str(deduxit::rules::NJ),
        &Limits::default(),
    )
    .unwrap();
    // What `interact --calculus NJ` writes after `apply 0 →I`, three
    // `derive`s, `apply 1 ∧I` and both goals closed by line 4.
    let derivation: deduxit::rules::Derivation = deduxit::wire::upgrade(
        serde_json::json!({
            "version": 15, "calculus": "NJ",
            "terms": ["a", "b", ["∧", 0, 1], ["∧", 1, 0], ["∧", 3, 3], ["→", 2, 4]],
            "scopes": [0],
            "nodes": [
                {"sequent": [[2]], "hypothesis": true, "scope": 1},
                {"sequent": [[1]], "rule": "∧E₂", "premises": [0], "scope": 1},
                {"sequent": [[2]], "hypothesis": true, "scope": 1},
                {"sequent": [[0]], "rule": "∧E₁", "premises": [2], "scope": 1},
                {"sequent": [[3]], "rule": "∧I", "premises": [1, 3], "scope": 1},
                {"sequent": [[4]], "rule": "∧I", "premises": [4, 4], "scope": 1},
                {"sequent": [[5]], "rule": "→I", "premises": [5]}
            ]
        }),
        &Limits::default(),
    )
    .unwrap();
    derivation
        .check(&nj, &Limits::default(), |_| false)
        .unwrap();
    let options = deduxit::rules::FitchOptions::default();
    let fitch = deduxit::rules::Fitch::new(&nj, &derivation, &options, &Limits::default()).unwrap();
    assert_eq!(
        fitch.to_string(),
        "\
1 │ │ a ∧ b
  │ ├───
2 │ │ b                       ∧E₂ 1
3 │ │ a                       ∧E₁ 1
4 │ │ b ∧ a                   ∧I 2, 3
5 │ │ (b ∧ a) ∧ b ∧ a         ∧I 4, 4
6 │ a ∧ b → (b ∧ a) ∧ b ∧ a   →I 1–5
"
    );
    let drawing = deduxit::rules::Drawing::new(&nj, &derivation, &Limits::default()).unwrap();
    let shared = drawing.nodes().filter(|node| node.index() == 4).count();
    assert_eq!((drawing.nodes().len(), shared), (12, 2));
}

/// A lambda-term's typing derivation is drawn in every format, its
/// judgements `Γ ⊢ M : A` by the rules of natural deduction; in the
/// linear calculus each premise's context holds the variables it uses.
/// It has no Rocq certificate, and a tree past its bound is refused.
#[test]
fn typing_derivations() {
    use deduxit::lambda::{Calculus, Drawing, Options as LambdaOptions, Term};
    let limits = Limits::default();
    let drawing = |text: &str, calculus| {
        let term = Term::parse(text, calculus, &limits).unwrap();
        Drawing::new(&term, &LambdaOptions::default(), &limits, |_| false).unwrap()
    };
    let simple = drawing(
        r"\f:a -> b. \x:a \/ c. case x of inl(y) -> inl_(b \/ c)(f y) | inr(z) -> inr_(b \/ c)(z)",
        Calculus::Simple,
    );
    pin("typing", &simple);
    let svg = svg::to_string(&simple, &Style::default()).unwrap();
    assert!(
        svg.contains("<title>⊢ λf. λx. case x of inl(y) → inl(f y) ‖ inr(z) → inr(z) : (a → b) → ((a ∨ c) → (b ∨ c))</title>"),
        "{svg}"
    );
    // The application's premises have its whole context.
    assert!(
        svg.contains("4. f : a → b, x : a ∨ c, y : a ⊢ f y : b, by →E from 2 and 3."),
        "{svg}"
    );
    let linear = drawing(
        r"x : a * !b, f : b -o c |- let x be y * z in (f derelict(z)) * y",
        Calculus::Linear,
    );
    pin("typing-linear", &linear);
    let tex = latex::to_string(&linear, &latex::Options::default()).unwrap();
    // `f` goes to the function, `z` to the argument, `y` to the right of
    // `⊗`, and `x` to the term `let` takes apart.
    for judgement in [
        r"f : b \multimap c &\vdash f : b \multimap c",
        r"z : \oc b &\vdash \mathsf{derelict}(z) : b",
        r"y : a &\vdash y : a",
        r"x : a \otimes \oc b &\vdash x : a \otimes \oc b",
    ] {
        assert!(tex.contains(judgement), "{judgement} in {tex}");
    }
    assert!(matches!(
        rocq::to_string(&linear, &rocq::Options::default()),
        Err(Error::NoCertificate(Unsupported::Typing))
    ));
    // A name of several letters is set apart in LaTeX and Typst, as an
    // atom's is, and the digits at its end are an index.
    let named = drawing(r"\foo:a. \x_1:a. foo", Calculus::Simple);
    let tex = latex::to_string(&named, &latex::Options::default()).unwrap();
    assert!(
        tex.contains(r"\mathit{foo} : a, \mathit{x\_}_{1} : a &\vdash \mathit{foo} : a"),
        "{tex}"
    );
    let typ = typst::to_string(&named, &typst::Options::default()).unwrap();
    assert!(
        typ.contains(r#"italic("foo") : a, italic("x_")_1 : a ⊢ italic("foo") : a"#),
        "{typ}"
    );
    let term = Term::parse(r"\x:a. x", Calculus::Simple, &limits).unwrap();
    let small = Limits::default().with_derivation_bytes(Some(100));
    assert!(matches!(
        Drawing::new(&term, &LambdaOptions::default(), &small, |_| false),
        Err(Error::Refused(Refusal::Output {
            what: "typing derivation",
            ..
        }))
    ));
}

/// Named Kripke models with growing domains, each with its logic.
type KripkeModels = Vec<(
    &'static str,
    deduxit::ordinary::Logic,
    deduxit::ordinary::KripkeCountermodel,
)>;

/// Named finite structures, each with its logic.
type Structures = Vec<(
    &'static str,
    deduxit::ordinary::Logic,
    deduxit::ordinary::FiniteCountermodel,
)>;

/// The first-order countermodels of the tests below, each with its logic:
/// Kripke models with a growing domain, a function table and minimal
/// logic's `⊥`, and finite structures with and without functions.
fn first_order_models() -> (KripkeModels, Structures) {
    use deduxit::ordinary::{
        FiniteCountermodel, KripkeCountermodel, KripkeStructure, KripkeWorld, Logic, Sequent,
        Structure,
    };
    let world = |size: u32,
                 functions: &[(&str, &[u32])],
                 facts: &[(&str, &[&[u32]])],
                 falsity: bool,
                 arrows: &[u32]| {
        KripkeWorld::new(
            size,
            functions
                .iter()
                .map(|&(f, t)| (f.to_owned(), t.to_vec()))
                .collect(),
            facts
                .iter()
                .map(|&(p, ts)| (p.to_owned(), ts.iter().map(|t| t.to_vec()).collect()))
                .collect(),
            falsity,
            arrows.to_vec(),
        )
    };
    let kripke = |input: &str, worlds: Vec<KripkeWorld>, constants: &[(&str, u32)]| {
        let sequent: Sequent = input.parse().unwrap();
        let constants = constants.iter().map(|&(c, e)| (c.to_owned(), e)).collect();
        KripkeCountermodel::new(sequent, KripkeStructure::new(worlds, constants, 0))
    };
    let structure = |input: &str,
                     size: u32,
                     constants: &[(&str, u32)],
                     functions: &[(&str, &[u32])],
                     facts: &[(&str, &[&[u32]])]| {
        let sequent: Sequent = input.parse().unwrap();
        let mut structure = Structure::new(
            size,
            constants.iter().map(|&(c, e)| (c.to_owned(), e)).collect(),
            facts
                .iter()
                .map(|&(p, ts)| (p.to_owned(), ts.iter().map(|t| t.to_vec()).collect()))
                .collect(),
        );
        structure.functions = functions
            .iter()
            .map(|&(f, t)| (f.to_owned(), t.to_vec()))
            .collect();
        FiniteCountermodel::new(sequent, structure)
    };
    (
        vec![
            // World 1 adds the element 1 and makes p(0) true.
            (
                "not_forall",
                Logic::Intuitionistic,
                kripke(
                    "~(forall x. p(x)) |- exists x. ~p(x)",
                    vec![
                        world(1, &[], &[], false, &[1]),
                        world(2, &[], &[("p", &[&[0]])], false, &[]),
                    ],
                    &[],
                ),
            ),
            // A function table at each world, the later one keeping f(0).
            (
                "function",
                Logic::Intuitionistic,
                kripke(
                    "|- ~~p(f(a)) -> p(f(a))",
                    vec![
                        world(1, &[("f", &[0])], &[], false, &[1]),
                        world(2, &[("f", &[0, 1])], &[("p", &[&[0]])], false, &[]),
                    ],
                    &[("a", 0)],
                ),
            ),
            // Minimal logic: world 1 forces ⊥ and not p(a).
            (
                "minimal",
                Logic::Minimal,
                kripke(
                    "|- ~~(false -> p(a))",
                    vec![
                        world(1, &[], &[], false, &[1]),
                        world(1, &[], &[], true, &[]),
                    ],
                    &[("a", 0)],
                ),
            ),
        ],
        vec![
            (
                "exists_forall",
                Logic::Classical,
                structure(
                    "exists x. p(x) |- forall x. p(x)",
                    2,
                    &[],
                    &[],
                    &[("p", &[&[0]])],
                ),
            ),
            // f swaps the two elements; r is false.
            (
                "function",
                Logic::Classical,
                structure(
                    "p(a) |- p(f(a)), r",
                    2,
                    &[("a", 0)],
                    &[("f", &[1, 0])],
                    &[("p", &[&[0]])],
                ),
            ),
            // The structure as one world of intuitionistic logic.
            (
                "intuitionistic",
                Logic::Intuitionistic,
                structure(
                    "forall x. (p(x) \\/ q(x)) |- exists x. p(x)",
                    1,
                    &[],
                    &[],
                    &[("q", &[&[0]])],
                ),
            ),
        ],
    )
}

/// A first-order countermodel has a certificate for deduxit's library,
/// pinned as `deduxit/countermodel_fo_*.v` and `deduxit/structure_*.v`,
/// which the `rocq-deduxit` check compiles. A model that does not refute,
/// a text past the bound and a stop write nothing.
#[test]
fn first_order_countermodel_certificates() {
    use deduxit::ordinary::Logic;
    let options = rocq::Options::default().with_form(Form::Standalone);
    let defaults = Limits::default();
    let (kripke, structures) = first_order_models();
    for (name, logic, model) in &kripke {
        let mut out = String::new();
        rocq::write_kripke_structure(model, *logic, &options, &defaults, &mut out, |_| false)
            .unwrap();
        snapshot(&format!("deduxit/countermodel_fo_{name}.v"), &out);
    }
    for (name, logic, model) in &structures {
        let mut out = String::new();
        rocq::write_structure(model, *logic, &options, &defaults, &mut out, |_| false).unwrap();
        snapshot(&format!("deduxit/structure_{name}.v"), &out);
    }
    // With `=` each world states identity as facts, which the library
    // reads as a predicate: without them `a = a` was false in Rocq and
    // the certificate did not compile.
    {
        use deduxit::ordinary::{
            FiniteCountermodel, KripkeCountermodel, KripkeStructure, KripkeWorld, Structure,
        };
        let structure = FiniteCountermodel::new(
            "a = a |- a = b".parse().unwrap(),
            Structure::new(
                2,
                vec![("a".to_owned(), 0), ("b".to_owned(), 1)],
                Vec::new(),
            ),
        );
        let mut out = String::new();
        rocq::write_structure(
            &structure,
            Logic::Classical,
            &options,
            &defaults,
            &mut out,
            |_| false,
        )
        .unwrap();
        assert!(
            out.contains(r#"predicates := [("=", [0; 0]); ("=", [1; 1])]"#),
            "{out}"
        );
        snapshot("deduxit/structure_equality.v", &out);
        // The world above adds an element that is not `a`.
        let growing = KripkeCountermodel::new(
            "forall x. x = x |- exists x. ~x = a".parse().unwrap(),
            KripkeStructure::new(
                vec![
                    KripkeWorld::new(1, Vec::new(), Vec::new(), false, vec![1]),
                    KripkeWorld::new(2, Vec::new(), Vec::new(), false, Vec::new()),
                ],
                vec![("a".to_owned(), 0)],
                0,
            ),
        );
        let mut out = String::new();
        rocq::write_kripke_structure(
            &growing,
            Logic::Intuitionistic,
            &options,
            &defaults,
            &mut out,
            |_| false,
        )
        .unwrap();
        snapshot("deduxit/countermodel_fo_equality.v", &out);
    }
    // A symbol listed twice has its last table, the one the check reads.
    {
        use deduxit::ordinary::{KripkeCountermodel, KripkeStructure, KripkeWorld};
        let twice = KripkeCountermodel::new(
            "|- p(f(a)) \\/ ~p(f(a))".parse().unwrap(),
            KripkeStructure::new(
                vec![
                    KripkeWorld::new(
                        1,
                        vec![("f".to_owned(), vec![7, 7, 7]), ("f".to_owned(), vec![0])],
                        Vec::new(),
                        false,
                        vec![1],
                    ),
                    KripkeWorld::new(
                        1,
                        vec![("f".to_owned(), vec![0])],
                        vec![("p".to_owned(), vec![vec![0]])],
                        false,
                        Vec::new(),
                    ),
                ],
                vec![("a".to_owned(), 0)],
                0,
            ),
        );
        let mut out = String::new();
        rocq::write_kripke_structure(
            &twice,
            Logic::Intuitionistic,
            &options,
            &defaults,
            &mut out,
            |_| false,
        )
        .unwrap();
        assert!(
            out.contains(r#"tables := [[("a", 0, [0]); ("f", 1, [0])]; "#),
            "{out}"
        );
    }
    // A domain Rocq's unary numbers cannot hold has no certificate; its
    // drawing says the domain without listing it.
    {
        use deduxit::ordinary::{FiniteCountermodel, Structure};
        let large = FiniteCountermodel::new(
            "|- p(a)".parse().unwrap(),
            Structure::new(u32::MAX, vec![("a".to_owned(), 0)], Vec::new()),
        );
        let mut out = String::new();
        assert!(matches!(
            rocq::write_structure(
                &large,
                Logic::Classical,
                &options,
                &defaults,
                &mut out,
                |_| false
            ),
            Err(Error::NoCertificate(Unsupported::LargeModel))
        ));
        assert_eq!(out, "");
        // And so does a table of more values than Rocq reads in a list.
        let mut long = Structure::new(100, vec![("a".to_owned(), 0)], Vec::new());
        long.functions = vec![("g".to_owned(), vec![0; 10_000])];
        let long = FiniteCountermodel::new("|- p(g(a, a))".parse().unwrap(), long);
        assert!(matches!(
            rocq::write_structure(
                &long,
                Logic::Classical,
                &options,
                &defaults,
                &mut out,
                |_| false
            ),
            Err(Error::NoCertificate(Unsupported::LargeModel))
        ));
        assert_eq!(out, "");
        let drawn = svg::structure(
            &large,
            Logic::Classical,
            &Style::default(),
            &defaults,
            |_| false,
        )
        .unwrap();
        assert!(
            drawn.contains("has the elements 0 to 4294967294"),
            "{drawn}"
        );
    }
    let (_, _, not_forall) = &kripke[0];
    let mut out = String::new();
    // The minimal model's ⊥ in intuitionistic logic, and a model refused
    // for its size.
    let (_, _, minimal) = &kripke[2];
    assert!(matches!(
        rocq::write_kripke_structure(
            minimal,
            Logic::Intuitionistic,
            &options,
            &defaults,
            &mut out,
            |_| false
        ),
        Err(Error::InvalidStructure { .. })
    ));
    assert!(matches!(
        rocq::write_kripke_structure(
            not_forall,
            Logic::Intuitionistic,
            &options,
            &Limits::default().with_derivation_bytes(Some(100)),
            &mut out,
            |_| false
        ),
        Err(Error::Refused(Refusal::Output { .. }))
    ));
    assert!(matches!(
        rocq::write_kripke_structure(
            not_forall,
            Logic::Intuitionistic,
            &options,
            &defaults,
            &mut out,
            |_| true
        ),
        Err(Error::Refused(Refusal::Stopped { .. }))
    ));
    assert_eq!(out, "");
}

/// A first-order countermodel is drawn in SVG as boxes and in LaTeX and
/// Typst as a table, pinned as `kripke_fo_*` and `structure_*`, which the
/// `export` check renders and compiles.
#[test]
fn first_order_countermodel_drawings() {
    let defaults = Limits::default();
    let latex_options = latex::Options::default().with_form(Form::Standalone);
    let typst_options = typst::Options::default().with_form(Form::Standalone);
    let (kripke, structures) = first_order_models();
    for (name, logic, model) in &kripke {
        let drawn =
            svg::kripke_structure(model, *logic, &Style::default(), &defaults, |_| false).unwrap();
        snapshot(&format!("kripke_fo_{name}.svg"), &drawn);
        let tex =
            latex::kripke_structure(model, *logic, &latex_options, &defaults, |_| false).unwrap();
        snapshot(&format!("kripke_fo_{name}.tex"), &tex);
        let typ =
            typst::kripke_structure(model, *logic, &typst_options, &defaults, |_| false).unwrap();
        snapshot(&format!("kripke_fo_{name}.typ"), &typ);
    }
    let (_, logic, function) = &kripke[1];
    let drawn =
        svg::kripke_structure(function, *logic, &Style::default(), &defaults, |_| false).unwrap();
    assert!(drawn.contains(
        "World 0, the model's world, has the element 0, where a = 0, f(0) = 0, and forces nothing; \
         world 1 is above it."
    ));
    for (name, logic, model) in &structures {
        let drawn = svg::structure(model, *logic, &Style::default(), &defaults, |_| false).unwrap();
        snapshot(&format!("structure_{name}.svg"), &drawn);
        let tex = latex::structure(model, *logic, &latex_options, &defaults, |_| false).unwrap();
        snapshot(&format!("structure_{name}.tex"), &tex);
        let typ = typst::structure(model, *logic, &typst_options, &defaults, |_| false).unwrap();
        snapshot(&format!("structure_{name}.typ"), &typ);
    }
    assert!(matches!(
        svg::kripke_structure(
            function,
            *logic,
            &Style::default(),
            &Limits::default().with_derivation_bytes(Some(100)),
            |_| false
        ),
        Err(Error::Refused(Refusal::Output { .. }))
    ));
}

/// A label table of one rule, for the tests below.
fn table(rule: &str, label: &str) -> Labels {
    Labels::Table([(rule.to_owned(), label.to_owned())].into())
}

/// Returns a derivation's LaTeX under a label table.
fn labelled<'a>(derivation: impl Into<Drawable<'a>>, labels: Labels) -> String {
    let mut options = latex::Options::default();
    options.labels = labels;
    latex::to_string(derivation, &options).unwrap()
}

/// A label table reaches a linear derivation, and the two-sided view of a
/// classical one, by a rule's name or by an ASCII spelling of it, and
/// leaves the other rules upright.
#[test]
fn a_label_table_reaches_a_linear_derivation() {
    let proof = proof("A, A -o B |- B", Mode::INTUITIONISTIC);
    let derivation = proof.derivation().unwrap();
    for rule in ["⊸L", "-oL"] {
        let tex = labelled(&derivation, table(rule, "mp"));
        assert!(tex.contains(r"\infer2[$\mathrm{mp}$]"), "{rule}: {tex}");
        assert!(tex.contains(r"\infer0[$\mathrm{ax}$]"), "{rule}: {tex}");
    }
    // Of two spellings of one rule the last in the table's order wins,
    // as when the table was keyed by the rules.
    let proof = crate::proof("A | B |- B | A", Mode::CLASSICAL);
    let derivation = proof.derivation().unwrap();
    let both = Labels::Table(
        [("par", "x"), ("|", "y")]
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
            .into(),
    );
    let tex = labelled(&derivation, both);
    assert!(tex.contains(r"[$\mathrm{y}$]"), "{tex}");
    assert!(!tex.contains(r"[$\mathrm{x}$]"), "{tex}");
    let written: ClassicalSequent = "A * B |- B * A".parse().unwrap();
    let outcome = prove(written.sequent(), Mode::CLASSICAL, &Options::default()).unwrap();
    let derivation = outcome.verdict().proof().unwrap().derivation().unwrap();
    let view = TwoSided::new(&derivation, written.writing(), &Limits::default()).unwrap();
    for rule in ["⊗L", "*L"] {
        let tex = labelled(&view, table(rule, "split"));
        assert!(tex.contains(r"[$\mathrm{split}$]"), "{rule}: {tex}");
        assert!(tex.contains(r"[$\otimes\mathrm{R}$]"), "{rule}: {tex}");
    }
}

/// A label table reaches a derivation of LJ by the rule's name.
#[test]
fn a_label_table_reaches_a_derivation_of_lj() {
    use deduxit::ordinary::{self, Logic};
    let sequent: ordinary::Sequent = "a, a -> b |- b".parse().unwrap();
    let options =
        ordinary::Options::new(Logic::Intuitionistic).with_method(Some(ordinary::Method::Ljt));
    let outcome =
        ordinary::decide_within(&sequent, &options, &Limits::default(), |_| false).unwrap();
    let ordinary::Verdict::Valid(ordinary::Evidence::Derivation(lj)) = outcome.verdict else {
        panic!("valid");
    };
    let tex = labelled(&*lj, table("→L", "mp"));
    assert!(tex.contains(r"[$\mathrm{mp}$]"), "{tex}");
    assert!(!tex.contains(r"[$\to\mathrm{L}$]"), "{tex}");
}

/// A label table reaches a lambda-term's typing derivation by the typing
/// rule's name.
#[test]
fn a_label_table_reaches_a_typing_derivation() {
    use deduxit::lambda::{Calculus, Drawing, Options as LambdaOptions, Term};
    let limits = Limits::default();
    let term = Term::parse(r"\x:a. x", Calculus::Simple, &limits).unwrap();
    let drawing = Drawing::new(&term, &LambdaOptions::default(), &limits, |_| false).unwrap();
    let tex = labelled(&drawing, table("→I", "abs"));
    assert!(tex.contains(r"[$\mathrm{abs}$]"), "{tex}");
    assert!(!tex.contains(r"[$\to\mathrm{I}$]"), "{tex}");
}

/// A label table reaches a derivation in a rule file by the rule's name,
/// and a rule that discharges keeps the marks of what it discharges.
#[test]
fn a_label_table_reaches_a_derivation_in_a_rule_file() {
    let (nj, derivation) = commuted_disjunction();
    let drawing = deduxit::rules::Drawing::new(&nj, &derivation, &Limits::default()).unwrap();
    let tex = labelled(&drawing, table("→I", "abs"));
    assert!(tex.contains(r"\infer1[$\mathrm{abs}^{3}$]"), "{tex}");
    assert!(tex.contains(r"\infer3[$\lor\mathrm{E}^{1,2}$]"), "{tex}");
}
