// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The wire forms of earlier releases and levels, read by this one.
//! `wire/level-1.txt` is the JSON lock (`lock/json.txt`) as version 0.1.0
//! wrote it, followed by the disproofs of every refutation and a proof and
//! a disproof of a goal off the roots, as 0.1.0 wrote them, one `NAME:
//! JSON` per line, `wire/level-2.txt` the forms level 2 added and
//! `wire/level-3.txt` those level 3 added, `wire/level-4.txt` those
//! level 4 added, `wire/level-5.txt` those level 5 added,
//! `wire/level-6.txt` those level 6 added, `wire/level-7.txt` those
//! level 7 added, `wire/level-8.txt` those level 8 added,
//! `wire/level-11.txt` those level 11 added, `wire/level-12.txt` the
//! ordinary outcomes of level 12, `wire/level-13.txt` a Kripke model and
//! an outcome that holds one (at level 12), `wire/level-22.txt` two
//! refutations by resolution and `wire/level-23.txt` four lambda-terms,
//! as 0.7.0 wrote them, and `wire/level-25.txt` a first-order ordinary
//! sequent and derivation as the first release with them writes them,
//! `wire/level-26.txt` two outcomes of the finite model search, one
//! whose structure has a function table, `wire/level-27.txt` three
//! outcomes refuted by Kripke models with growing domains or unknown at
//! their bounds, and `wire/level-32.txt` a workspace whose settings hold
//! the bounds of ordinary logic under `ordinary` and the search's options
//! under `linear.search`, a first-order
//! resolution whose refutation was not read back, a workspace whose
//! record holds a refusal, an ordinary outcome made of a derivation a
//! caller gave and a term of System F, as 0.9.0 writes them;
//! none is ever
//! rewritten: where
//! the lock moves on, these files stay. Every
//! line of a form that is read back reads through
//! `wire::upgrade`, and writes the same bytes again; an outcome reads back
//! as the proof or the disproof it holds. A release that fails here can no
//! longer read what an earlier one wrote at a level it claims, which its
//! wire level promises.
#![cfg(all(feature = "serialize", feature = "interactive"))]

use deduxit::Limits;
use deduxit::linear::nets::{MellStructure, ProofStructure};
use deduxit::linear::{Disproof, IllSequent, Interactive, Outcome, Proof, Sequent};
use deduxit::wire::{self, Readable};

/// Reads one document of the form `T`.
fn read<T: Readable>(name: &str, json: &str) -> T {
    let mut document = serde_json::Deserializer::from_str(json);
    let value = wire::upgrade(&mut document, &Limits::default())
        .unwrap_or_else(|error| panic!("{name}: {error}"));
    document.end().unwrap();
    value
}

/// Reads one document of the form `T` and asserts that it writes the same
/// bytes again, but for the version of deduxit that wrote it (an
/// outcome's `deduxit`, which no reader reads): this build writes its own.
fn again<T: Readable + serde::Serialize>(name: &str, json: &str) {
    let value: T = read(name, json);
    assert_eq!(
        serde_json::to_string(&value).unwrap(),
        written_now(json),
        "{name}"
    );
}

/// The document with its first `"deduxit"` key, the top level's, naming
/// this build's version.
fn written_now(json: &str) -> String {
    const KEY: &str = r#""deduxit":""#;
    let Some(start) = json.find(KEY).map(|at| at + KEY.len()) else {
        return json.to_owned();
    };
    let end = start + json[start..].find('"').unwrap();
    format!(
        "{}{}{}",
        &json[..start],
        env!("CARGO_PKG_VERSION"),
        &json[end..]
    )
}

/// Every line of the first release's forms reads, and a form read back
/// writes what it read.
#[test]
fn the_first_release_reads() {
    let lines = include_str!("wire/level-1.txt");
    let mut read_back = 0;
    for line in lines.lines() {
        let (name, json) = line.split_once(": ").unwrap();
        let verdict = |v: &str| json.contains(&format!(r#""verdict":"{v}""#));
        match name.split('-').next().unwrap() {
            "sequent" => again::<Sequent>(name, json),
            "proof" => again::<Proof>(name, json),
            "disproof" => again::<Disproof>(name, json),
            "structure" => again::<ProofStructure>(name, json),
            "session" => again::<Interactive>(name, json),
            "outcome" if verdict("proved") => {
                let _: Proof = read(name, json);
            }
            "outcome" if verdict("unprovable") => {
                let _: Disproof = read(name, json);
            }
            // An unknown outcome holds no proof or disproof;
            // `outcomes_read_back` reads it as an outcome.
            "outcome" => continue,
            other => panic!("{name}: no form {other}"),
        }
        read_back += 1;
    }
    assert_eq!(read_back, 37, "every line but the three unknown outcomes");
}

/// The forms level 2 added, as the release that made it wrote them: the
/// classical refutation of a disproof and of an unprovable outcome. Never
/// rewritten, as `wire/level-1.txt` is not.
#[test]
fn the_second_level_reads() {
    let lines = include_str!("wire/level-2.txt");
    for line in lines.lines() {
        let (name, json) = line.split_once(": ").unwrap();
        match name.split('-').next().unwrap() {
            "disproof" => again::<Disproof>(name, json),
            "outcome" => {
                let _: Disproof = read(name, json);
            }
            other => panic!("{name}: no form {other}"),
        }
    }
    assert_eq!(lines.lines().count(), 2);
}

/// The forms level 3 added, as the release that made it wrote them: the
/// refutation by a saturated set of a disproof and of an unprovable
/// outcome. Never rewritten, as `wire/level-1.txt` is not.
#[test]
fn the_third_level_reads() {
    let lines = include_str!("wire/level-3.txt");
    for line in lines.lines() {
        let (name, json) = line.split_once(": ").unwrap();
        match name.split('-').next().unwrap() {
            "disproof" => again::<Disproof>(name, json),
            "outcome" => {
                let disproof: Disproof = read(name, json);
                assert_eq!(disproof.check(), Ok(()), "{name}");
            }
            other => panic!("{name}: no form {other}"),
        }
    }
    assert_eq!(lines.lines().count(), 2);
}

/// The forms level 4 added, as the release that made it wrote them: a
/// proof structure with boxes. Never rewritten, as `wire/level-1.txt` is
/// not.
#[test]
fn the_fourth_level_reads() {
    let lines = include_str!("wire/level-4.txt");
    for line in lines.lines() {
        let (name, json) = line.split_once(": ").unwrap();
        match name.split('-').next().unwrap() {
            "structure" => {
                again::<MellStructure>(name, json);
                let net: MellStructure = read(name, json);
                assert_eq!(net.is_correct(|_| false), Ok(()), "{name}");
            }
            other => panic!("{name}: no form {other}"),
        }
    }
    assert_eq!(lines.lines().count(), 1);
}

/// The forms level 5 added, as the release that made it wrote them: an
/// intuitionistic sequent. Never rewritten, as `wire/level-1.txt` is not.
#[test]
fn the_fifth_level_reads() {
    let lines = include_str!("wire/level-5.txt");
    for line in lines.lines() {
        let (name, json) = line.split_once(": ").unwrap();
        match name.split('-').next().unwrap() {
            "sequent" => {
                again::<IllSequent>(name, json);
                let sequent: IllSequent = read(name, json);
                assert_eq!(sequent.to_string(), "!(A ⊸ B), ⊤, 0 ⊢ (A ⊗ 1) & (B ⊕ ⊤)");
            }
            other => panic!("{name}: no form {other}"),
        }
    }
    assert_eq!(lines.lines().count(), 1);
}

/// The forms level 6 added, as the release that made it wrote them: a
/// proof with a cut and a session with one, whose sequents hold their cut
/// formulas. Never rewritten, as `wire/level-1.txt` is not.
#[test]
fn the_sixth_level_reads() {
    let lines = include_str!("wire/level-6.txt");
    for line in lines.lines() {
        let (name, json) = line.split_once(": ").unwrap();
        match name.split('-').next().unwrap() {
            "proof" => {
                again::<Proof>(name, json);
                let proof: Proof = read(name, json);
                assert_eq!(
                    proof.check(deduxit::linear::Mode::CLASSICAL),
                    Ok(()),
                    "{name}"
                );
                assert_eq!(proof.sequent().cuts().len(), 1, "{name}");
            }
            "session" => {
                again::<Interactive>(name, json);
                let session: Interactive = read(name, json);
                assert_eq!(session.goals().count(), 1, "{name}");
            }
            other => panic!("{name}: no form {other}"),
        }
    }
    assert_eq!(lines.lines().count(), 2);
}

/// Every document of level 7, the first-order sequent in its one-sided and
/// its intuitionistic form, reads and writes the same bytes again.
#[test]
fn the_seventh_level_reads() {
    let lines = include_str!("wire/level-7.txt");
    for line in lines.lines() {
        let (name, json) = line.split_once(": ").unwrap();
        match name.split('-').next().unwrap() {
            "sequent" => {
                again::<Sequent>(name, json);
                let sequent: Sequent = read(name, json);
                assert!(sequent.is_first_order(), "{name}");
            }
            "intuitionistic" => {
                again::<IllSequent>(name, json);
                let sequent: IllSequent = read(name, json);
                assert!(sequent.sequent().fragment().has_quantifiers(), "{name}");
            }
            other => panic!("{other}: no form of level 7"),
        }
    }
}

/// Every document of level 8, the forms of ordinary logic (a sequent, a
/// derivation of LK and a proof in progress in LJ), reads and writes the
/// same bytes again; the derivation still checks and the proof in
/// progress still has its open goal. Never rewritten, as
/// `wire/level-1.txt` is not.
#[test]
fn the_eighth_level_reads() {
    use deduxit::ordinary;
    let lines = include_str!("wire/level-8.txt");
    for line in lines.lines() {
        let (name, json) = line.split_once(": ").unwrap();
        match name.split('-').next().unwrap() {
            "sequent" => again::<ordinary::Sequent>(name, json),
            "derivation" => {
                again::<ordinary::Derivation>(name, json);
                let derivation: ordinary::Derivation = read(name, json);
                assert_eq!(derivation.check(&Limits::default(), |_| false), Ok(()));
            }
            "session" => {
                again::<ordinary::Interactive>(name, json);
                let session: ordinary::Interactive = read(name, json);
                assert_eq!(session.goals().count(), 1, "{name}");
            }
            other => panic!("{other}: no form of level 8"),
        }
    }
    assert_eq!(lines.lines().count(), 3);
}

/// The forms level 11 added, as the release that made it wrote them: the
/// refutation by the basis of a backward search, of a disproof and of an
/// unprovable outcome, which still checks. Never rewritten, as
/// `wire/level-1.txt` is not.
#[test]
fn the_eleventh_level_reads() {
    let lines = include_str!("wire/level-11.txt");
    for line in lines.lines() {
        let (name, json) = line.split_once(": ").unwrap();
        match name.split('-').next().unwrap() {
            "disproof" => {
                again::<Disproof>(name, json);
                let disproof: Disproof = read(name, json);
                assert_eq!(disproof.check(), Ok(()), "{name}");
            }
            "outcome" => {
                let disproof: Disproof = read(name, json);
                assert_eq!(disproof.check(), Ok(()), "{name}");
            }
            other => panic!("{name}: no form {other}"),
        }
    }
    assert_eq!(lines.lines().count(), 2);
}

/// Every ordinary outcome of level 12 (LJT's, the embedding's with the
/// image's proof nested, the SAT solver's refutation) reads and writes
/// the same bytes again, and a derivation it holds still checks. Never
/// rewritten, as `wire/level-1.txt` is not.
#[test]
fn the_twelfth_level_reads() {
    use deduxit::ordinary;
    let lines = include_str!("wire/level-12.txt");
    for line in lines.lines() {
        let (name, json) = line.split_once(": ").unwrap();
        again::<ordinary::Outcome>(name, json);
        let outcome: ordinary::Outcome = read(name, json);
        if let ordinary::Verdict::Valid(evidence) = &outcome.verdict() {
            let derivation = evidence.derivation().unwrap();
            assert_eq!(derivation.check(&Limits::default(), |_| false), Ok(()));
        }
    }
    assert_eq!(lines.lines().count(), 3);
}

/// The forms level 13 added, a Kripke model, and an ordinary outcome that
/// holds one (still written at level 12: the key raises no level), read
/// and write the same bytes again, and the outcome's
/// countermodel still refutes its sequent. Never rewritten, as
/// `wire/level-1.txt` is not.
#[test]
fn the_thirteenth_level_reads() {
    use deduxit::{kripke, ordinary};
    let lines = include_str!("wire/level-13.txt");
    for line in lines.lines() {
        let (name, json) = line.split_once(": ").unwrap();
        match name.split('-').next().unwrap() {
            "model" => again::<kripke::Model>(name, json),
            "outcome" => {
                again::<ordinary::Outcome>(name, json);
                let outcome: ordinary::Outcome = read(name, json);
                let countermodel = outcome
                    .verdict()
                    .counterexample()
                    .and_then(ordinary::Counterexample::kripke)
                    .expect("a countermodel");
                assert_eq!(
                    countermodel.check(outcome.logic(), &deduxit::Limits::default(), |_| false),
                    Ok(())
                );
            }
            other => panic!("{name}: no form {other}"),
        }
    }
    assert_eq!(lines.lines().count(), 2);
}

/// The forms level 14 adds, a truth table and a tableau, read alone and
/// in an outcome of their method, and write the same bytes again; the
/// table read is the one computed from its sequent, and the outcome's
/// evidence still holds. Never rewritten, as `wire/level-1.txt` is not.
#[test]
fn the_fourteenth_level_reads() {
    use deduxit::ordinary;
    let limits = deduxit::Limits::default();
    let lines = include_str!("wire/level-14.txt");
    for line in lines.lines() {
        let (name, json) = line.split_once(": ").unwrap();
        match name.split('-').next().unwrap() {
            "table" => {
                again::<ordinary::TruthTable>(name, json);
                let table: ordinary::TruthTable = read(name, json);
                assert_eq!(table.falsifying(), [2], "{name}");
            }
            "tableau" => {
                again::<ordinary::Tableau>(name, json);
                let tableau: ordinary::Tableau = read(name, json);
                assert!(tableau.is_closed(), "{name}");
            }
            "outcome" => {
                again::<ordinary::Outcome>(name, json);
                let outcome: ordinary::Outcome = read(name, json);
                match (
                    &outcome.verdict(),
                    outcome
                        .verdict()
                        .counterexample()
                        .and_then(ordinary::Counterexample::kripke),
                ) {
                    (ordinary::Verdict::Valid(evidence), None) => {
                        let derivation = evidence.derivation().unwrap();
                        assert_eq!(derivation.check(&limits, |_| false), Ok(()), "{name}");
                    }
                    (ordinary::Verdict::NotValid(_), Some(countermodel)) => assert_eq!(
                        countermodel.check(outcome.logic(), &limits, |_| false),
                        Ok(()),
                        "{name}"
                    ),
                    other => panic!("{name}: {other:?}"),
                }
            }
            other => panic!("{name}: no form {other}"),
        }
    }
    assert_eq!(lines.lines().count(), 4);
    // A verdict its own tableau does not bear out is refused.
    let valid = lines
        .lines()
        .find(|l| l.starts_with("outcome-tableau"))
        .unwrap();
    let forged = valid
        .split_once(": ")
        .unwrap()
        .1
        .replace("\"valid\"", "\"not_valid\"");
    assert!(serde_json::from_str::<ordinary::Outcome>(&forged).is_err());
}

/// Every outcome the JSON lock holds (each verdict, refutation and reason,
/// at levels 1 and 2) reads as an `Outcome` and writes the same bytes
/// again; one the first release wrote reads too, as does an engine this
/// build does not know.
#[test]
fn outcomes_read_back() {
    let mut levels = std::collections::BTreeSet::new();
    for line in include_str!("lock/json.txt").lines() {
        let (name, json) = line.split_once(": ").unwrap();
        if name.starts_with("outcome-") {
            again::<Outcome>(name, json);
            let level: serde_json::Value = serde_json::from_str(json).unwrap();
            levels.insert(level["version"].as_u64().unwrap());
        }
    }
    assert_eq!(levels.into_iter().collect::<Vec<_>>(), [1, 2]);
    for line in include_str!("wire/level-1.txt").lines() {
        let (name, json) = line.split_once(": ").unwrap();
        if name.starts_with("outcome-") {
            let _: Outcome = read(name, json);
        }
    }

    let (name, json) = include_str!("lock/json.txt")
        .lines()
        .find_map(|line| {
            line.split_once(": ")
                .filter(|(name, _)| *name == "outcome-mll")
        })
        .unwrap();
    let later = json.replace(r#""engine":"focus""#, r#""engine":"sat""#);
    assert_ne!(later, json);
    let outcome: Outcome = read(name, &later);
    assert_eq!(outcome.engine().name(), "sat");
    assert_eq!(outcome.engine().built_in(), None);
}

/// The forms level 15 adds, a rule file and derivations in a calculus
/// given as data, read and written again byte for byte, each derivation
/// checked in its calculus. Never rewritten, as `wire/level-1.txt` is
/// not.
#[test]
fn the_fifteenth_level_reads() {
    use deduxit::rules::{Calculus, Derivation, LK};
    let lines = include_str!("wire/level-15.txt");
    let mut calculi: Vec<Calculus> = vec![read("lk", LK)];
    for line in lines.lines() {
        let (name, json) = line.split_once(": ").unwrap();
        match name.split('-').next().unwrap() {
            "calculus" => {
                again::<Calculus>(name, json);
                calculi.push(read(name, json));
            }
            "derivation" => {
                again::<Derivation>(name, json);
                let derivation: Derivation = read(name, json);
                let calculus = calculi
                    .iter()
                    .find(|c| c.name() == derivation.calculus())
                    .unwrap_or_else(|| panic!("{name}: no calculus"));
                assert_eq!(
                    derivation.check(calculus, &Limits::default(), |_| false),
                    Ok(()),
                    "{name}"
                );
            }
            other => panic!("{name}: no form {other}"),
        }
    }
    assert_eq!(lines.lines().count(), 3);
}

/// The forms level 20 adds, a modal sequent and the outcomes of deciding
/// one, read and written again byte for byte, each decided outcome's
/// evidence checked. Never rewritten, as `wire/level-1.txt` is not.
#[test]
fn the_twentieth_level_reads() {
    use deduxit::modal;
    let lines = include_str!("wire/level-20.txt");
    for line in lines.lines() {
        let (name, json) = line.split_once(": ").unwrap();
        match name.split('-').next().unwrap() {
            "sequent" => again::<modal::Sequent>(name, json),
            "outcome" => {
                again::<modal::Outcome>(name, json);
                let outcome: modal::Outcome = read(name, json);
                if !matches!(outcome.verdict(), modal::Verdict::Unknown(_)) {
                    assert_eq!(
                        outcome.check(&Limits::default(), |_| false),
                        Ok(()),
                        "{name}"
                    );
                }
            }
            other => panic!("{name}: no form {other}"),
        }
    }
    assert_eq!(lines.lines().count(), 4);
}

#[test]
fn the_twenty_second_level_reads() {
    use deduxit::ordinary::resolution::Refutation;
    let lines = include_str!("wire/level-22.txt");
    for line in lines.lines() {
        let (name, json) = line.split_once(": ").unwrap();
        again::<Refutation>(name, json);
        let refutation: Refutation = read(name, json);
        assert_eq!(
            refutation.check(&Limits::default(), |_| false),
            Ok(()),
            "{name}"
        );
    }
    assert_eq!(lines.lines().count(), 2);
}

#[test]
fn the_twenty_third_level_reads() {
    use deduxit::lambda::Term;
    let lines = include_str!("wire/level-23.txt");
    for line in lines.lines() {
        let (name, json) = line.split_once(": ").unwrap();
        again::<Term>(name, json);
        let term: Term = read(name, json);
        term.check(&Limits::default(), |_| false)
            .unwrap_or_else(|error| panic!("{name}: {error}"));
    }
    assert_eq!(lines.lines().count(), 4);
}

/// The first-order ordinary forms of level 25: a sequent and a derivation,
/// which reads back and checks. Never rewritten, as `wire/level-1.txt` is
/// not.
#[test]
fn the_twenty_fifth_level_reads() {
    use deduxit::ordinary;
    let lines = include_str!("wire/level-25.txt");
    for line in lines.lines() {
        let (name, json) = line.split_once(": ").unwrap();
        match name.split('-').next().unwrap() {
            "sequent" => again::<ordinary::Sequent>(name, json),
            "derivation" => {
                again::<ordinary::Derivation>(name, json);
                let derivation: ordinary::Derivation = read(name, json);
                assert_eq!(derivation.check(&Limits::default(), |_| false), Ok(()));
            }
            other => panic!("no form {other}"),
        }
    }
}

/// The forms level 26 added, two outcomes of the finite model search (a
/// structure with a function table, and an unknown at the bound on its
/// size), read and write the same bytes again, and the structure still
/// refutes its sequent. Never rewritten, as `wire/level-1.txt` is not.
#[cfg(feature = "sat")]
#[test]
fn the_twenty_sixth_level_reads() {
    use deduxit::ordinary;
    let lines = include_str!("wire/level-26.txt");
    for line in lines.lines() {
        let (name, json) = line.split_once(": ").unwrap();
        again::<ordinary::Outcome>(name, json);
        let outcome: ordinary::Outcome = read(name, json);
        if let Some(structure) = outcome
            .verdict()
            .counterexample()
            .and_then(ordinary::Counterexample::structure)
        {
            structure
                .check(ordinary::Logic::Classical, &Limits::default(), |_| false)
                .unwrap();
        }
    }
    assert_eq!(lines.lines().count(), 2);
}

/// The forms level 27 added, outcomes of the model search in
/// intuitionistic and minimal logic (a Kripke model with a growing
/// domain, one that forces `⊥`, and an unknown at both bounds), read and
/// write the same bytes again, and each model still refutes its sequent.
/// Never rewritten, as `wire/level-1.txt` is not.
#[cfg(feature = "sat")]
#[test]
fn the_twenty_seventh_level_reads() {
    use deduxit::ordinary;
    let lines = include_str!("wire/level-27.txt");
    for line in lines.lines() {
        let (name, json) = line.split_once(": ").unwrap();
        again::<ordinary::Outcome>(name, json);
        let outcome: ordinary::Outcome = read(name, json);
        if let Some(kripke) = outcome
            .verdict()
            .counterexample()
            .and_then(ordinary::Counterexample::kripke_structure)
        {
            kripke
                .check(outcome.logic(), &Limits::default(), |_| false)
                .unwrap();
        }
    }
    assert_eq!(lines.lines().count(), 3);
}

/// The workspace of level 32 reads and writes what it read, and the
/// first-order resolution, a form written only, is written as it was,
/// and so are the workspace whose record holds a refusal, the outcome
/// of what a caller gave and a term of System F.
#[cfg(all(feature = "protocol", feature = "sat"))]
#[test]
fn the_thirty_second_level_reads() {
    use deduxit::ordinary::resolution::first_order;
    let lines = include_str!("wire/level-32.txt");
    let mut lines = lines.lines().map(|line| line.split_once(": ").unwrap());
    let (name, json) = lines.next().unwrap();
    again::<deduxit::workspace::Workspace>(name, json);
    let (name, json) = lines.next().unwrap();
    let sequent: deduxit::ordinary::Sequent = "a = b, p(a) |- p(b)".parse().unwrap();
    let found =
        first_order::resolve(&sequent, &Default::default(), &Limits::default(), |_| false).unwrap();
    assert_eq!(
        serde_json::to_string(&found).unwrap(),
        written_now(json),
        "{name}"
    );
    // A record that holds a refusal: the error's form is 0.9.0's.
    let (name, json) = lines.next().unwrap();
    again::<deduxit::workspace::Workspace>(name, json);
    let (name, json) = lines.next().unwrap();
    again::<deduxit::ordinary::Outcome>(name, json);
    // A term of System F, its calculus spelt with `-`.
    let (name, json) = lines.next().unwrap();
    again::<deduxit::lambda::Term>(name, json);
    assert!(lines.next().is_none());
}

/// A lambda-term and a reduction whose names 0.8.0 spelt with `_` read
/// as before, and are written at level 32 with `-`.
#[cfg(feature = "parse")]
#[test]
fn the_calculi_and_strategies_of_before_read() {
    use deduxit::lambda::{Calculus, ReduceOptions, Strategy, Term};
    let term = Term::parse(r"/\X. \x:X. x", Calculus::SystemF, &Limits::default()).unwrap();
    let now = serde_json::to_string(&term).unwrap();
    assert!(
        now.starts_with(r#"{"version":32,"calculus":"system-f","#),
        "{now}"
    );
    let before = now.replace(
        r#""version":32,"calculus":"system-f""#,
        r#""version":31,"calculus":"system_f""#,
    );
    let read: Term = read("system_f", &before);
    assert_eq!(serde_json::to_string(&read).unwrap(), now);
    let options: ReduceOptions =
        serde_json::from_str(r#"{"strategy": "applicative_order"}"#).unwrap();
    assert_eq!(options.strategy, Strategy::ApplicativeOrder);
}
