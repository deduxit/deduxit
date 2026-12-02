// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! Formulas nested deeper than a stack lets a recursion follow them: every
//! walk over a formula that the public API offers, on a thread whose stack
//! holds a few bytes per level. The sequents come from JSON, whose form is
//! flat.

#![cfg(all(feature = "serde", feature = "search"))]

use deduxit::linear::{
    Forest, Fragment, Member, Mode, Proof, ProofNode, ProofNodeId, Reading, Sequent,
};
use deduxit::notation::Visit;

/// How deep the formulas are nested: deep enough that the stack below
/// holds about five bytes per level, less than a call frame even where
/// one frame serves two levels, so that a recursion over them overflows.
const DEPTH: usize = 50_000;

/// The stack of the thread the walks run on.
const STACK: usize = 256 * 1024;

/// Returns the JSON of the sequent over the one atom `a` whose arena starts
/// with `⊤`, `~a` and `a` and goes on with `terms`, and whose root formulas
/// are the `⊤` and the terms at `roots`.
fn json(terms: &[String], roots: &[usize]) -> String {
    let roots: Vec<String> = roots.iter().map(usize::to_string).collect();
    format!(
        r#"{{"version":1,"terms":["⊤",{{"D":0}},{{"V":0}},{}],"roots":[0,{}],"atoms":["a"]}}"#,
        terms.join(","),
        roots.join(",")
    )
}

/// `⊢ ⊤, ~a ⅋ (~a ⅋ (… ⅋ a))`, which reads `0 ⊢ a ⊸ (a ⊸ (… ⊸ a))`.
fn right_nested() -> String {
    let terms: Vec<String> = (0..DEPTH)
        .map(|i| format!(r#"{{"⅋":[1,{}]}}"#, i + 2))
        .collect();
    json(&terms, &[DEPTH + 2])
}

/// `⊢ ⊤, (((a ⊗ ~a) ⅋ a) ⊗ ~a) ⅋ …`, which reads
/// `0 ⊢ (((a ⊸ a) ⊸ a) ⊸ a) ⊸ …`.
fn left_nested() -> String {
    let terms: Vec<String> = (0..DEPTH)
        .map(|i| match i % 2 {
            0 => format!(r#"{{"⊗":[{},1]}}"#, i + 2),
            _ => format!(r#"{{"⅋":[{},2]}}"#, i + 2),
        })
        .collect();
    json(&terms, &[DEPTH + 2])
}

/// `⊢ ⊤, ?…?~a, !…!a`, which reads `0, !…!a ⊢ !…!a`.
fn tower() -> String {
    let below = |i: usize, leaf: usize, tower: usize| if i == 0 { leaf } else { tower + i - 1 };
    let mut terms: Vec<String> = (0..DEPTH)
        .map(|i| format!(r#"{{"?":{}}}"#, below(i, 1, 3)))
        .collect();
    terms.extend((0..DEPTH).map(|i| format!(r#"{{"!":{}}}"#, below(i, 2, DEPTH + 3))));
    json(&terms, &[DEPTH + 2, 2 * DEPTH + 2])
}

/// Counts the formulas a walk enters.
fn entered<T>(walk: impl Iterator<Item = Visit<T>>) -> usize {
    walk.filter(|visit| matches!(visit, Visit::Enter(_)))
        .count()
}

/// Runs every walk over the formulas of the sequent that `json` holds,
/// which lies in `fragment` and whose last formula is the goal.
fn walk(json: &str, fragment: Fragment) {
    let sequent: Sequent = serde_json::from_str(json).unwrap();
    assert_eq!(serde_json::to_string(&sequent).unwrap(), json);
    assert_eq!(sequent.fragment(), fragment);
    let mut optimized = sequent.clone();
    optimized.optimize();
    assert_eq!(optimized.nodes().len(), sequent.nodes().len());

    // One-sided: the sequent is its formulas.
    let forest = Forest::new(&sequent).unwrap();
    let deepest = forest.ids().map(|o| forest.depth(o)).max();
    assert_eq!(deepest, Some(DEPTH as u32));
    let formulas: Vec<String> = forest
        .roots()
        .iter()
        .map(|&root| forest.formula(root).to_string())
        .collect();
    let printed = sequent.to_string();
    assert!(printed.chars().count() > DEPTH);
    assert_eq!(printed, format!("⊢ {}", formulas.join(", ")));

    // Two-sided: the hypotheses, then the goal.
    let reading = Reading::new(&forest).unwrap();
    let goal = *forest.roots().last().unwrap();
    assert_eq!(reading.goal(), goal);
    let hypotheses: Vec<String> = reading
        .hypotheses()
        .map(|h| reading.formula(h).to_string())
        .collect();
    let two_sided = reading.to_string();
    assert!(two_sided.chars().count() > DEPTH);
    assert_eq!(
        two_sided,
        format!("{} ⊢ {}", hypotheses.join(", "), reading.formula(goal))
    );

    // The public walks, one-sided and under the reading, enter every
    // occurrence once.
    let occurrences = forest.ids().count();
    let terms: usize = (sequent.roots().iter())
        .map(|&root| entered(sequent.walk(root)))
        .sum();
    assert_eq!(terms, occurrences);
    let read: usize = (forest.roots().iter())
        .map(|&root| entered(reading.walk(root)))
        .sum();
    assert_eq!(read, occurrences);

    #[cfg(feature = "export")]
    {
        use deduxit::export::latex;
        for mode in [Mode::CLASSICAL, Mode::INTUITIONISTIC] {
            let printed = latex::sequent(
                &sequent,
                mode,
                &latex::Options::default(),
                &deduxit::Limits::default(),
            );
            assert!(printed.unwrap().len() > DEPTH);
        }
    }
    #[cfg(feature = "export")]
    {
        use deduxit::export::typst;
        for mode in [Mode::CLASSICAL, Mode::INTUITIONISTIC] {
            let printed = typst::sequent(
                &sequent,
                mode,
                &typst::Options::default(),
                &deduxit::Limits::default(),
            );
            assert!(printed.unwrap().len() > DEPTH);
        }
    }
    #[cfg(feature = "export")]
    {
        use deduxit::export::svg::{self, Style};
        for mode in [Mode::CLASSICAL, Mode::INTUITIONISTIC] {
            let printed = svg::sequent(
                &sequent,
                mode,
                &Style::default(),
                &deduxit::Limits::default(),
            );
            assert!(printed.unwrap().len() > DEPTH);
        }
    }

    // The `⊤` proves the sequent in one inference, which concludes all of
    // it: a derivation is what reaches the printer of the certificates.
    let top = ProofNode::Top(Member::from(forest.roots()[0]));
    let proof = Proof::new(forest.clone(), vec![top], ProofNodeId::new(0)).unwrap();
    proof.check(Mode::CLASSICAL).unwrap();
    let derivation = proof.derivation().unwrap();
    assert!(derivation.to_string().ends_with(&printed));

    // Read two-sided, the `⊤` is `0L`, whose term carries the goal's type
    // and the other hypotheses: its types are converted and printed.
    let intuitionistic = proof.clone().with_mode(Mode::INTUITIONISTIC);
    let term = intuitionistic.derivation().unwrap();
    let term = term.term(&deduxit::Limits::default(), |_| false).unwrap();
    let options = deduxit::lambda::Options::default().with_types(true);
    let mut written = String::new();
    let unbounded = deduxit::Limits::default().with_derivation_bytes(None);
    term.write_judgement(&mut written, &options, &unbounded, |_| false)
        .unwrap();
    assert!(written.chars().count() > DEPTH);
    #[cfg(feature = "rocq")]
    {
        use deduxit::export::rocq::{self, Options};
        let mut certificate = String::new();
        rocq::write(&derivation, &Options::default(), &mut certificate, |_| {
            false
        })
        .unwrap();
        assert!(certificate.len() > DEPTH);
    }
}

/// A sequent whose formulas are nested 50 000 deep, to the right, to the
/// left, or as towers of `?` and of `!`, is read, printed, optimized,
/// numbered, read two-sided, walked, exported, read back as a term and
/// written back on a stack
/// of 256 KiB.
#[test]
fn deep_formulas_need_no_stack() {
    let walks = std::thread::Builder::new().stack_size(STACK).spawn(|| {
        let nested = Fragment::MULTIPLICATIVES | Fragment::ADDITIVE_UNITS;
        walk(&right_nested(), nested);
        walk(&left_nested(), nested);
        walk(&tower(), Fragment::EXPONENTIALS | Fragment::ADDITIVE_UNITS);
    });
    walks.unwrap().join().unwrap();
}

/// Prints an ordinary formula nested `DEPTH` deep, which reads back as
/// the text it was parsed from with Unicode symbols, translates it with
/// every translation, each in a logic it decides, and decides it by LJT
/// within a bound on its work, a proof translated into LJ and checked.
#[cfg(feature = "parse")]
fn ordinary(text: &str, unicode: &str) {
    use deduxit::ordinary::{Logic, Translation, translate};
    let sequent: deduxit::ordinary::Sequent = text.parse().unwrap();
    assert!(sequent.to_string() == format!("⊢ {unicode}"), "printed");
    for &translation in Translation::ALL {
        let logic = match translation {
            Translation::Affine => Logic::Classical,
            _ => Logic::Intuitionistic,
        };
        let image = translate(&sequent, logic, translation, &deduxit::Limits::default()).unwrap();
        assert!(image.sequent().to_string().starts_with('⊢'));
    }
    // Each formula is written with tens of thousands of characters, so
    // the derivation's estimate passes the default bound on its size.
    let work = deduxit::Limits::default()
        .with_work(Some(4 * DEPTH as u64))
        .with_derivation_bytes(None);
    let outcome = deduxit::ordinary::ljt::decide(&sequent, Logic::Intuitionistic, &work, |_| false);
    assert!(outcome.is_ok(), "{outcome:?}");
}

/// Ordinary formulas nested 50 000 deep, a tower of negations and
/// implications nested to the right in brackets, are parsed, printed and
/// translated on a stack of 256 KiB.
#[cfg(feature = "parse")]
#[test]
fn deep_ordinary_formulas_need_no_stack() {
    let walks = std::thread::Builder::new().stack_size(STACK).spawn(|| {
        let negations = format!("{}a", "~".repeat(DEPTH));
        ordinary(&negations, &negations.replace('~', "¬"));
        let nested = DEPTH - 1;
        let implications = format!("{}a -> a{}", "a -> (".repeat(nested), ")".repeat(nested));
        ordinary(&implications, &implications.replace("->", "→"));
    });
    walks.unwrap().join().unwrap();
}

/// Modal formulas nested 50 000 deep, a tower of `□` and `◇` and
/// implications nested to the right in brackets, are parsed and printed
/// on a stack of 256 KiB.
#[cfg(feature = "parse")]
#[test]
fn deep_modal_formulas_need_no_stack() {
    let walks = std::thread::Builder::new().stack_size(STACK).spawn(|| {
        let modal = |text: &str, unicode: &str| {
            let sequent: deduxit::modal::Sequent = text.parse().unwrap();
            assert!(sequent.to_string() == format!("⊢ {unicode}"), "printed");
        };
        let tower = format!("{}a", "[]<>".repeat(DEPTH / 2));
        modal(&tower, &tower.replace("[]", "□").replace("<>", "◇"));
        let nested = DEPTH - 1;
        let implications = format!("{}a -> a{}", "[]a -> (".repeat(nested), ")".repeat(nested));
        modal(
            &implications,
            &implications.replace("->", "→").replace("[]", "□"),
        );
    });
    walks.unwrap().join().unwrap();
}

/// A term of a calculus given as data nested 50 000 deep, a chain of
/// negations and one of implications, is read from JSON, checked in an
/// axiom of LK, printed whole and written back, on a stack of 256 KiB.
#[test]
fn deep_rule_terms_need_no_stack() {
    use deduxit::rules::{Calculus, Derivation, LK};
    use deduxit::{Limits, wire};
    let walks = std::thread::Builder::new().stack_size(STACK).spawn(|| {
        let mut file = serde_json::Deserializer::from_str(LK);
        let lk: Calculus = wire::upgrade(&mut file, &Limits::default()).unwrap();
        for (connective, text) in [(r#"["¬",{}]"#, "¬"), (r#"["→",0,{}]"#, "a → ")] {
            let mut terms = vec![r#""a""#.to_owned()];
            terms.extend((0..DEPTH).map(|i| connective.replace("{}", &i.to_string())));
            let json = format!(
                r#"{{"version":15,"calculus":"LK","terms":[{}],"nodes":[{{"sequent":[[{DEPTH}],[{DEPTH}]],"rule":"ax"}}]}}"#,
                terms.join(",")
            );
            let derivation: Derivation =
                wire::upgrade(&mut serde_json::Deserializer::from_str(&json), &Limits::default())
                    .unwrap();
            derivation.check(&lk, &Limits::default(), |_| false).unwrap();
            let root = derivation.root().unwrap().id();
            let shown = lk.show_sequent(&derivation, root).limit(usize::MAX).to_string();
            let formula = format!("{}a", text.repeat(DEPTH));
            assert!(shown == format!("{formula} ⊢ {formula}"), "printed");
            assert!(serde_json::to_string(&derivation).unwrap().len() > DEPTH);
        }
    });
    walks.unwrap().join().unwrap();
}
