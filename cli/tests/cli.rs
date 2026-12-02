// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The `deduxit` binary end to end: verdicts, exit statuses, the JSON round
//! trip from `prove` to `check`, the interactive session, the `seq`
//! commands and the help text.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

mod common;
use common::timeless;

/// Runs `deduxit` with the arguments and `stdin` as standard input, and
/// returns the exit status, standard output and standard error.
///
/// A machine of fewer threads than a call's `--jobs` adds a note that it
/// takes fewer, which is left out of standard error here
/// (`jobs_are_bounded` pins it).
fn deduxit(args: &[&str], stdin: &str) -> (i32, String, String) {
    let (status, out, err) = deduxit_as_is(args, stdin);
    let err: String = err
        .split_inclusive('\n')
        .filter(|line| !line.starts_with("note: --jobs "))
        .collect();
    (status, out, err)
}

/// Returns a proof file without the mode it states, so that `check` takes
/// the flags' mode.
fn without_mode(json: &str) -> String {
    let mut proof: serde_json::Value = serde_json::from_str(json).unwrap();
    proof.as_object_mut().unwrap().remove("mode");
    proof.to_string()
}

/// Runs `deduxit` as [`deduxit`] does, and returns its standard error as
/// it is.
fn deduxit_as_is(args: &[&str], stdin: &str) -> (i32, String, String) {
    let out = common::output(
        Command::new(env!("CARGO_BIN_EXE_deduxit")).args(args),
        stdin,
    );
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

/// `grade` reads an answer's kind from its shape and checks it against
/// the problem: a script must finish the proof by its own steps, a proof
/// or a refutation must be of the problem's sequent, a countermodel must
/// refute it, and an answer that does not read is incorrect, never an
/// error; the problem's own faults are errors.
#[test]
fn grade_reads_each_kind_of_answer() {
    let grade = |args: &[&str], answer: &str| {
        let mut line = vec!["grade"];
        line.extend_from_slice(args);
        let (status, out, err) = deduxit(&line, answer);
        assert_eq!(err, "", "{args:?}");
        (status, out)
    };
    let script = "# the split\napply 0 2 * 0\n```\napply 1 1 ax\napply 2 1 ax\nproof\n";
    assert_eq!(
        grade(&["A, B |- A * B"], script),
        (
            0,
            "correct: the script's 3 commands finish the proof, which checks\n".to_owned()
        )
    );
    assert_eq!(
        grade(&["A, B |- A * B"], "apply 0 2 * 0\nclose\n"),
        (
            1,
            "incorrect: the script's 1 command leaves the proof unfinished; the first that \
             failed: `close` is not part of an answer: every step must be the answer's own, \
             and an answer reads and writes no file (line 2)\n"
                .to_owned()
        )
    );
    let (_, proof, _) = deduxit(
        &["prove", "linear", "--format", "json", "A * B |- B * A"],
        "",
    );
    assert_eq!(
        grade(&["A * B |- B * A"], &proof),
        (
            0,
            "correct: valid proof of ⊢ ~A ⅋ ~B, B ⊗ A (classical)\n".to_owned()
        )
    );
    assert_eq!(
        grade(&["--mode", "intuitionistic", "A * B |- B * A"], &proof).0,
        1
    );
    assert_eq!(grade(&["A |- A"], &proof).0, 1);
    let (_, refuted, _) = deduxit(&["prove", "linear", "--format", "json", "A |- B"], "");
    assert_eq!(grade(&["A |- B"], &refuted).0, 0);
    let logic = ["--logic", "intuitionistic"];
    let (_, outcome, _) = deduxit(
        &[
            "prove",
            "ordinary",
            "--logic",
            "intuitionistic",
            "--format",
            "json",
            "~~a -> a",
        ],
        "",
    );
    let outcome: serde_json::Value = serde_json::from_str(&outcome).unwrap();
    let model = outcome["countermodel"]["model"].to_string();
    assert_eq!(grade(&[&logic[..], &["~~a -> a"]].concat(), &model).0, 0);
    let (status, out) = grade(&[&logic[..], &["a -> a"]].concat(), &model);
    assert_eq!(status, 1);
    assert!(
        out.starts_with("incorrect: the model does not refute the sequent"),
        "{out}"
    );
    // An LK derivation proves nothing intuitionistic, and the invertible
    // rules applied by themselves are no steps of the answer's.
    let (_, lem, _) = deduxit(
        &[
            "prove",
            "ordinary",
            "--logic",
            "classical",
            "--format",
            "json",
            "|- a \\/ ~a",
        ],
        "",
    );
    let lem: serde_json::Value = serde_json::from_str(&lem).unwrap();
    let derivation = lem["derivation"].to_string();
    assert_eq!(
        grade(&["--logic", "classical", "|- a \\/ ~a"], &derivation).0,
        0
    );
    let (status, out) = grade(&[&logic[..], &["|- a \\/ ~a"]].concat(), &derivation);
    assert_eq!(status, 1);
    assert!(
        out.contains("which proves nothing of intuitionistic logic"),
        "{out}"
    );
    let (status, out) = grade(
        &["--logic", "classical", "|- ((p -> q) -> p) -> p"],
        "invertible on\n",
    );
    assert_eq!(status, 1);
    assert!(
        out.contains("`invertible` is not part of an answer"),
        "{out}"
    );
    let tableau = "1 T p\n2 F q\nopen\n";
    assert_eq!(grade(&["--logic", "classical", "p |- q"], tableau).0, 0);
    assert_eq!(
        grade(
            &logic.iter().copied().chain(["p |- q"]).collect::<Vec<_>>(),
            tableau
        )
        .0,
        1
    );
    assert_eq!(
        grade(&["--format", "json", "A |- A"], "{\"x\": 1}"),
        (
            1,
            "{\"version\":1,\"verdict\":\"incorrect\",\"answer\":\"none\",\"message\":\"the \
             answer does not read: not a proof of deduxit's wire form: missing field `sequent` \
             at line 1 column 8\"}\n"
                .to_owned()
        )
    );
    let (status, _, err) = deduxit(&["grade", "A |-- A"], "apply 0 1 ax\n");
    assert_eq!(status, 2, "{err}");
}

/// A "not valid" answer stands on its countermodel of the problem's
/// sequent: one too large to check leaves the answer unknown, and the
/// outcome's image, of a sequent nothing ties to the problem, never makes
/// it correct (the image of `a |- b` once graded the valid `a |- a`
/// correct).
#[test]
fn a_not_valid_answer_stands_on_its_countermodel() {
    let (_, outcome, _) = deduxit(
        &[
            "prove",
            "ordinary",
            "--logic",
            "classical",
            "--method",
            "embedding",
            "--format",
            "json",
            "a |- b",
        ],
        "",
    );
    let mut outcome: serde_json::Value = serde_json::from_str(&outcome).unwrap();
    let grade = |problem: &str, answer: &serde_json::Value| {
        let args = ["grade", "--logic", "classical", "--memory-limit", "64KiB"];
        deduxit(&[&args[..], &[problem]].concat(), &answer.to_string())
    };
    let (status, out, err) = grade("a |- b", &outcome);
    assert_eq!(status, 0, "{out}{err}");
    let atoms: Vec<String> = std::iter::once("a".to_owned())
        .chain((0..5000).map(|k| format!("z{k}")))
        .collect();
    outcome["countermodel"] = serde_json::json!({
        "sequent": {"formulas": [{"V": 0}], "atoms": ["a"], "left": [0], "right": [0]},
        "model": {"worlds": [{"atoms": atoms}], "world": 0},
    });
    let (status, out, err) = grade("a |- a", &outcome);
    assert_eq!(status, 3, "{out}{err}");
    assert!(out.starts_with("unknown: the refutation of a ⊢ a"), "{out}");
}

/// A parse error shows the line it is in with a caret under the character
/// that cannot go on a sequent. Of a long line it shows the part around
/// that character, cut between characters, and says which character it
/// is; in an input of several lines it says which line.
#[test]
fn parse_errors() {
    let error = |args: &[&str], stdin: &str| {
        let (status, out, err) = deduxit(args, stdin);
        assert_eq!((status, out.as_str()), (2, ""), "{err}");
        err
    };
    assert_eq!(
        error(&["seq", "fragment", "|- A * )"], ""),
        "error: cannot parse the sequent\n  |- A * )\n         ^ unexpected \")\", expected a formula\n"
    );

    // The 70 001st character of one line, after 17 499 characters of
    // three bytes each.
    let head = format!("|- a{}", " ⊗ a".repeat(17_499));
    assert_eq!(head.chars().count(), 70_000);
    let input = format!("{head}${}", " ⊗ a".repeat(100));
    assert_eq!(
        error(&["seq", "fragment"], &input),
        format!(
            "error: cannot parse the sequent\n  …{}${} ⊗ …\n  {}^ unexpected \"$\" at \
             character 70001, expected a connective, `,` or the end\n",
            " ⊗ a".repeat(15),
            " ⊗ a".repeat(14),
            " ".repeat(61)
        )
    );

    assert_eq!(
        error(&["seq", "fragment"], "A,\n  B * |- C\n"),
        "error: cannot parse the sequent\n    B * |- C\n        ^ unexpected \"|\" at line 2, \
         character 7, expected a formula\n"
    );
}

/// `--timeout` ends a search that would run for hours (2⁴² splits that no
/// count cuts) with an unknown verdict, the limit in its line and exit
/// status 3, on one thread and on a pool, which the classical refutation
/// after it then answers by default; and it counts from the start of
/// the command, so a sequent that is not read in time is given up on with
/// a line that says so.
#[test]
fn timeout() {
    let literals: Vec<String> = (0..40).map(|i| format!("x{i}")).collect();
    let sequent = format!(
        "|- p * q, 0 * (~p par ~p), 0 * (~q par ~q), {}",
        literals.join(", ")
    );
    for threads in [["--deterministic"].as_slice(), &["--jobs", "2"]] {
        // The search alone: every assignment falsifies the sequent.
        let args = [
            &[
                "prove",
                "linear",
                "--mode",
                "affine",
                "--timeout",
                "200ms",
                "--classical-work",
                "0",
            ],
            threads,
            &[&sequent],
        ]
        .concat();
        let (status, out, err) = deduxit(&args, "");
        assert_eq!(
            (status, out.as_str(), err.as_str()),
            (
                3,
                "unknown (MALL, classical affine, focus engine): the time limit of 200ms was \
                 reached; --timeout DURATION gives the search longer\n",
                ""
            )
        );
    }
    // By default the classical refutation answers the search the time
    // limit ended, after it.
    let (status, out, _) = deduxit(
        &[
            "prove",
            "linear",
            "--mode",
            "affine",
            "--timeout",
            "200ms",
            &sequent,
        ],
        "",
    );
    assert_eq!(status, 1, "{out}");
    assert!(
        out.starts_with(
            "unprovable (MALL, classical affine, focus engine): the classical reading is false \
             where every atom is false"
        ),
        "{out}"
    );

    // Standard input stays open and empty until the command has answered.
    let mut child = Command::new(env!("CARGO_BIN_EXE_deduxit"))
        .args(["prove", "linear", "--timeout", "100ms"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let open = child.stdin.take();
    let status = child.wait().unwrap();
    drop(open);
    let mut out = String::new();
    std::io::Read::read_to_string(&mut child.stdout.take().unwrap(), &mut out).unwrap();
    assert_eq!(
        (status.code(), out.as_str()),
        (
            Some(3),
            "unknown: the time limit of 100ms was reached while the sequent was read\n"
        )
    );
}

/// A search that holds more than `--memory-limit` allows answers
/// "unknown" with the limit and the flag, exit status 3, and so does a
/// proof whose check would hold more, and a sequent
/// that unfolds beyond `--occurrence-limit` is an error before it is
/// unfolded: 25 doublings of one atom are some 430 bytes of JSON and 67 million
/// occurrences.
#[test]
fn limits_on_memory_and_occurrences() {
    let literals: Vec<String> = (0..40).map(|i| format!("x{i}")).collect();
    let sequent = format!(
        "|- p * q, 0 * (~p par ~p), 0 * (~q par ~q), {}",
        literals.join(", ")
    );
    for threads in [["--deterministic"].as_slice(), &["--jobs", "2"]] {
        let args = [
            &[
                "prove",
                "linear",
                "--mode",
                "affine",
                "--memory-limit",
                "1KiB",
            ],
            threads,
            &[&sequent],
        ]
        .concat();
        let (status, out, err) = deduxit(&args, "");
        assert_eq!(
            (status, timeless(&out), err),
            (
                3,
                "unknown (MALL, classical affine, focus engine): the memory limit of 1 KiB was \
                 reached after …; raise it with --memory-limit SIZE\n"
                    .to_owned(),
                String::new()
            )
        );
    }

    // A proof found within the bound whose check would need more: a Horn
    // counter of 3 000 tokens, whose firing sequence the search holds
    // beside the sequent under bounds from about 920 KiB, and the check of
    // its proof beside the sequent only from about 1 040 KiB.
    let counter = format!("!(a -o a * b), a |- a * {}", vec!["b"; 3000].join(" * "));
    let (status, out, err) = deduxit(
        &[
            "prove",
            "linear",
            "--mode",
            "intuitionistic",
            "--memory-limit",
            "960KiB",
            &counter,
        ],
        "",
    );
    assert_eq!(
        (status, timeless(&out), err),
        (
            3,
            "unknown (IMELL, intuitionistic, horn engine): a proof was found, but its check \
             would hold more than the memory limit of 960 KiB after …; raise it with \
             --memory-limit SIZE\n"
                .to_owned(),
            String::new()
        )
    );

    let doublings: Vec<String> = (0..25).map(|i| format!(r#"{{"⊗":[{i},{i}]}}"#)).collect();
    let shared = format!(
        r#"{{"terms":[{{"V":0}},{}],"roots":[25],"atoms":["A"]}}"#,
        doublings.join(",")
    );
    for command in [
        ["prove", "linear"].as_slice(),
        &["seq", "print", "linear"],
        &["seq", "fragment"],
    ] {
        let (status, out, err) = deduxit(&[command, &["--input-format", "json"]].concat(), &shared);
        assert_eq!(
            (status, out.as_str(), err.as_str()),
            (
                2,
                "",
                "error: the sequent unfolds to 67108863 subformula occurrences, more than the \
                 limit of 50000000; raise it with --occurrence-limit\n"
            )
        );
    }
    let (status, _, err) = deduxit(
        &["seq", "fragment", "--occurrence-limit", "2", "A |- A * A"],
        "",
    );
    assert_eq!(
        (status, err.as_str()),
        (
            2,
            "error: the sequent has more subformula occurrences than the limit of 2; raise it \
             with --occurrence-limit\n"
        )
    );
    assert_eq!(
        deduxit(
            &["seq", "fragment", "--occurrence-limit", "none", "A |- A"],
            ""
        ),
        (0, "MLL\n".to_owned(), String::new())
    );
}

/// `check` names `--occurrence-limit` only where that limit refused the
/// proof file: a sequent of more occurrences than a forest can number,
/// 32 doublings of one atom, is refused with no advice under `none`,
/// since no setting lifts that.
#[test]
fn check_advises_only_the_limit_that_refused() {
    let doublings: Vec<String> = (0..32).map(|i| format!(r#"{{"⊗":[{i},{i}]}}"#)).collect();
    let proof = format!(
        r#"{{"version":1,"sequent":{{"terms":[{{"V":0}},{}],"roots":[32],"atoms":["A"]}},"nodes":[]}}"#,
        doublings.join(",")
    );
    let (status, _, err) = deduxit(&["check", "--occurrence-limit", "none"], &proof);
    assert_eq!(status, 2, "{err}");
    assert!(!err.contains("--occurrence-limit"), "{err}");
    let (status, _, err) = deduxit(&["check"], &proof);
    assert_eq!(status, 2, "{err}");
    assert!(
        err.ends_with("; raise it with --occurrence-limit N\n"),
        "{err}"
    );
}

/// `--jobs` beyond what the machine runs at once is taken as that many,
/// and standard error says so; the verdict and the status are the
/// search's.
#[test]
fn jobs_are_bounded() {
    let (status, out, err) = deduxit_as_is(
        &["prove", "linear", "--quiet", "--jobs", "100000", "A |- A"],
        "",
    );
    assert_eq!(
        (status, out.as_str()),
        (0, "provable (MLL, classical, focus engine)\n")
    );
    assert!(
        err.starts_with(
            "note: --jobs 100000 is more than this machine runs at once; a search uses "
        ),
        "{err:?}"
    );
}

/// The three sessions give one answer to a goal that is no number, to an
/// unknown command and to a saved session of another kind, which they name.
#[test]
fn the_sessions_word_their_shared_answers_alike() {
    let tmp = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let linear = tmp.join("cli-kind-linear.json");
    let ordinary = tmp.join("cli-kind-ordinary.json");
    let (linear, ordinary) = (linear.to_str().unwrap(), ordinary.to_str().unwrap());
    deduxit(
        &["interact", "linear", "a |- a"],
        &format!("save {linear}\n"),
    );
    let ordinary_session = ["interact", "ordinary", "--logic", "classical", "a |- a"];
    deduxit(&ordinary_session, &format!("save {ordinary}\n"));
    let shared = "error: \"x\" is not a goal: a goal is a number, and `goals` lists them\n\
                  error: unknown command \"frob\"; `help` lists the commands\n";
    let refused = |saved: &str, kind: &str| {
        format!(
            "error: {saved} holds a session of {kind}; `load` resumes one of this kind, and \
             `deduxit interact --state {saved}` starts that one\n"
        )
    };
    for (args, words, saved, kind) in [
        (&ordinary_session[..], "x R0", linear, "linear logic"),
        (
            &["interact", "calculus", "--calculus", "NJ", "a -> a"][..],
            "x",
            linear,
            "linear logic",
        ),
        (
            &["interact", "linear", "a |- a"][..],
            "x 0",
            ordinary,
            "LK or LJ",
        ),
    ] {
        let (_, out, _) = deduxit(args, &format!("rules {words}\nfrob\nload {saved}\n"));
        let expected = format!("{shared}{}", refused(saved, kind));
        assert!(out.ends_with(&expected), "{args:?}: {out}");
    }
}

/// A session in a calculus given as data writes its proof in the format a
/// FILE's extension names, JSON for `.json`, and `show` draws the
/// derivation so far, as the other sessions do.
#[test]
fn a_rule_file_session_writes_the_formats_of_the_others() {
    let tmp = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let (tex, json) = (
        tmp.join("cli-rules-proof.tex"),
        tmp.join("cli-rules-proof.json"),
    );
    let (tex, json) = (tex.to_str().unwrap(), json.to_str().unwrap());
    let (status, out, _) = deduxit(
        &["interact", "calculus", "--calculus", "LK", "a |- a"],
        &format!("show --latex\napply 0 ax\nproof {tex}\nproof {json}\n"),
    );
    assert_eq!(status, 0, "{out}");
    assert!(
        out.starts_with("\\begin{prooftree}\n\\hypo{\\vdots}"),
        "{out}"
    );
    assert!(
        std::fs::read_to_string(tex)
            .unwrap()
            .starts_with("\\begin{prooftree}")
    );
    assert!(
        std::fs::read_to_string(json)
            .unwrap()
            .starts_with("{\"version\"")
    );
}

/// A derivation estimated above `--derivation-limit` is not written: the
/// verdict stands with its exit status, standard error says how large the
/// derivation is and how to get it, and `none` lifts the limit;
/// `--tree never` leaves the tree out without a word, and into a pipe
/// `--tree auto` writes it whatever its size.
#[test]
fn derivation_limit_and_tree_switch() {
    let sequent = "A, A -o B |- B";
    let verdict = "provable (MLL, classical, focus engine)\n";
    let (status, out, err) = deduxit(
        &[
            "prove",
            "linear",
            "--format",
            "latex",
            "--derivation-limit",
            "1KiB",
            sequent,
        ],
        "",
    );
    assert_eq!(status, 0);
    assert!(
        out.contains("\\begin{prooftree}") && err.is_empty(),
        "{out}{err}"
    );

    let (_, whole, _) = deduxit(&["prove", "linear", sequent], "");
    for when in ["always", "auto"] {
        let (status, out, err) = deduxit(
            &[
                "prove",
                "linear",
                "--tree",
                when,
                "--derivation-limit",
                "none",
                sequent,
            ],
            "",
        );
        assert_eq!((status, out, err), (0, whole.clone(), String::new()));
    }
    let (status, out, err) = deduxit(&["prove", "linear", "--tree", "never", sequent], "");
    assert_eq!((status, out.as_str(), err.as_str()), (0, verdict, ""));

    // `check` is under the same limit.
    let (_, proof, _) = deduxit(&["prove", "linear", "--format", "json", sequent], "");
    let (status, out, err) = deduxit(&["check", "--derivation-limit", "100"], &proof);
    assert_eq!(
        (status, out.as_str()),
        (0, "valid proof of ⊢ ~A, A ⊗ ~B, B (classical)\n")
    );
    assert!(
        err.starts_with("the derivation is not written: its 3 inferences"),
        "{err}"
    );

    // So is a session, whose line names its own word for the proof.
    let (status, out, _) = deduxit(
        &["interact", "linear", "--derivation-limit", "50", "a |- a"],
        "apply 0 0 ax\nproof\n",
    );
    assert_eq!(status, 0, "{out}");
    assert!(
        out.contains("the derivation is not written")
            && out.contains("proof --json writes the proof itself")
            && !out.contains("--format json"),
        "{out}"
    );

    // So is `check` of an ordinary derivation: the verdict alone.
    let (_, outcome, _) = deduxit(
        &[
            "prove",
            "ordinary",
            "--logic",
            "intuitionistic",
            "--format",
            "json",
            "a, a -> b |- b",
        ],
        "",
    );
    let (status, out, err) = deduxit(&["check", "--tree", "never"], &outcome);
    assert_eq!(status, 0, "{err}");
    assert_eq!(out.lines().count(), 1, "{out}");
    // The lambda-term is no tree, so it is still written.
    let (_, out, _) = deduxit(&["check", "--lambda", "--tree", "never"], &outcome);
    assert!(
        out.ends_with("lambda-term: x : a, f : a → b ⊢ f x : b\n"),
        "{out}"
    );
}

/// `check` refuses a Kripke model that reads `=` as a predicate: one
/// world with no facts does not refute `⊢ a = a`, which every world
/// forces, since every world reads `=` as identity.
#[test]
fn a_kripke_model_does_not_refute_reflexivity() {
    let forged = r#"{"version":27,"deduxit":"0.8.0","verdict":"not_valid","logic":"intuitionistic","search":{"method":"models","statistics":{}},"kripke_structure":{"sequent":{"formulas":[{"V":0}],"atoms":[{"P":[1,[0,0]]}],"symbols":[["a",0],["=",2]],"fo":[{"F":[0,[]]}],"left":[],"right":[0]},"model":{"worlds":[{"size":1}],"constants":[["a",0]],"world":0}}}"#;
    let (status, out, err) = deduxit(&["check"], forged);
    assert_eq!(status, 1, "{out}{err}");
    assert!(
        out.starts_with("invalid refutation of ⊢ a = a")
            && out.contains("forces the formula right of ⊢ a = a"),
        "{out}"
    );
}

/// A drawing past a bound is left out with a line that names the flag,
/// and no file is made: a PNG or PDF render the memory bound refuses
/// before it starts, and a proof net's drawing past `--derivation-limit`;
/// `seq print`, whose drawing is its whole output, fails instead.
#[test]
fn bounded_drawings() {
    let file = scratch("bounded.pdf");
    let path = file.to_str().unwrap();
    let args = [
        "prove",
        "linear",
        "-o",
        path,
        "--memory-limit",
        "1000",
        "A |- A",
    ];
    let (status, out, err) = deduxit(&args, "");
    assert_eq!((status, out.as_str()), (0, ""));
    assert!(
        err.starts_with(
            "provable (MLL, classical, focus engine)\nthe drawing is not rendered: the PDF is \
             estimated to take "
        ) && err.contains("over the memory limit of 1000 B; --memory-limit SIZE raises the limit"),
        "{err}"
    );
    assert!(!file.exists());

    let net = [
        "prove",
        "linear",
        "--net",
        "--format",
        "svg",
        "--derivation-limit",
        "100",
    ];
    let (status, out, err) = deduxit(&[&net[..], &["A * B |- B * A"]].concat(), "");
    assert_eq!((status, out.as_str()), (0, ""));
    assert!(
        err.contains("the proof net is not drawn: its 6 occurrences and 2 links are estimated at ")
            && err.contains("--derivation-limit SIZE raises the limit"),
        "{err}"
    );

    let file = scratch("bounded.png");
    let args = [
        "seq",
        "print",
        "linear",
        "--format",
        "png",
        "-o",
        file.to_str().unwrap(),
    ];
    let (status, _, err) = deduxit(
        &[&args[..], &["--memory-limit", "1KiB", "A |- A"]].concat(),
        "",
    );
    assert_eq!(status, 2);
    assert!(err.contains("the drawing is not rendered"), "{err}");
    assert!(!file.exists());
}

/// `prove` prints the verdict line and the derivation, and exits 0 for
/// provable, 1 for unprovable, 3 for unknown and 2 for an error.
#[test]
fn prove_verdicts_and_exit_statuses() {
    let (status, out, _) = deduxit(&["prove", "linear", "A, A -o B |- B"], "");
    assert_eq!(status, 0);
    assert_eq!(
        out,
        "provable (MLL, classical, focus engine)\n\
         ─────── ax   ─────── ax\n\
         ⊢ ~A, A      ⊢ ~B, B\n\
         ──────────────────── ⊗\n\
         \x20 ⊢ ~A, A ⊗ ~B, B\n"
    );

    for (args, status, line) in [
        (
            &[
                "prove",
                "linear",
                "-q",
                "--mode",
                "mix",
                "|- A par B, ~A, ~B",
            ][..],
            0,
            "provable (MLL, classical with Mix, focus engine)",
        ),
        (
            &["prove", "linear", "|- A par B, ~A, ~B"],
            1,
            "unprovable (MLL, classical, focus engine): the count equation fails: a provable \
             one-sided sequent of MLL has exactly #⊗ − #⅋ − #1 + #⊥ + 2 formulas, here 0 − 1 − 0 \
             + 0 + 2 = 1, and this one has 3",
        ),
        (
            &[
                "prove",
                "linear",
                "-q",
                "--engine",
                "focus",
                "A * B |- A * B",
            ],
            0,
            "provable (MLL, classical, focus engine)",
        ),
        (
            &[
                "prove",
                "linear",
                "--engine",
                "focus",
                "--recursion-limit",
                "1",
                "A * B |- A * B",
            ],
            3,
            "unknown (MLL, classical, focus engine): the recursion limit of 1 was reached \
             after …; raise it with --recursion-limit N",
        ),
        (
            &["prove", "linear", "-q", "--fragment", "mall", "A |- A"],
            0,
            "provable (MALL as asserted, classical, focus engine)",
        ),
        (
            &[
                "prove",
                "linear",
                "-q",
                "--engine",
                "focus",
                "--copies",
                "0",
                "--forward-copies",
                "0",
                "!A |- A",
            ],
            3,
            "unknown (MELL, classical, focus engine): the copy bound of 0 was reached after \
             …; raise it with --copies N, or lift it with --copies none to deepen it while the \
             time limit lasts",
        ),
        (
            &["prove", "linear", "-q", "--mode", "affine", "A, B |- A"],
            0,
            "provable (MLL, classical affine, focus engine)",
        ),
    ] {
        let (code, out, err) = deduxit(args, "");
        assert_eq!(
            (code, timeless(&out), err),
            (status, format!("{line}\n"), String::new())
        );
    }

    let (status, out, _) = deduxit(
        &[
            "prove",
            "linear",
            "-q",
            "--stats",
            "--deterministic",
            "--engine",
            "net",
            "|- a * b, ~a par ~b",
        ],
        "",
    );
    assert_eq!(status, 0);
    assert!(
        out.starts_with(
            "provable (MLL, classical, net engine)\nliterals chosen: 2\nlinks tried: 2\n\
             exact tests run: 2\nunits of work: 2\ntime: "
        ),
        "{out}"
    );

    for (args, error) in [
        (
            &["prove", "linear", "A * |- A"][..],
            "cannot parse the sequent",
        ),
        (
            &["prove", "linear", "--mode", "intuitionistic", "|- A par B"],
            "intuitionistic linear logic has no par",
        ),
        (
            &[
                "prove",
                "linear",
                "--mode",
                "intuitionistic",
                "--ill-syntax",
                "one-sided",
                "|- A par B",
            ],
            "not an intuitionistic sequent",
        ),
        (
            &["prove", "linear", "--fragment", "mll", "A & B |- A"],
            "outside MLL, the fragment asked for",
        ),
    ] {
        let (status, out, err) = deduxit(args, "");
        assert_eq!((status, out.as_str()), (2, ""), "{args:?}");
        assert!(err.contains(error), "{args:?}: {err}");
    }
}

/// Intuitionistic mode: the verdict line names the intuitionistic fragment
/// and the engine, the derivation is two-sided, `check -i` reads what
/// `prove -i` writes and prints the sequent two-sided, and a sequent with
/// no intuitionistic reading is an error that names the subformula.
#[test]
fn intuitionistic_mode() {
    let (status, out, _) = deduxit(
        &[
            "prove",
            "linear",
            "--mode",
            "intuitionistic",
            "A, A -o B |- B",
        ],
        "",
    );
    assert_eq!(status, 0);
    assert_eq!(
        out,
        "provable (IMLL, intuitionistic, two-sided engine)\n\
         ───── ax   ───── ax\n\
         A ⊢ A      B ⊢ B\n\
         ──────────────── ⊸L\n\
         \x20 A, A ⊸ B ⊢ B\n"
    );
    for (args, status, line) in [
        (
            &[
                "prove",
                "linear",
                "--mode",
                "intuitionistic",
                "-q",
                "A & B |- A",
            ][..],
            0,
            "provable (IALL, intuitionistic, additive engine)",
        ),
        (
            &[
                "prove",
                "linear",
                "--mode",
                "intuitionistic",
                "-q",
                "!A, !(A -o B) |- !B",
            ],
            0,
            "provable (IMELL, intuitionistic, two-sided engine)",
        ),
        (
            &[
                "prove",
                "linear",
                "--mode",
                "intuitionistic-affine",
                "-q",
                "A, B |- A",
            ],
            0,
            "provable (IMLL, intuitionistic affine, two-sided engine)",
        ),
        (
            &[
                "prove",
                "linear",
                "--mode",
                "intuitionistic",
                "-q",
                "--engine",
                "two-sided",
                "A |- A",
            ],
            0,
            "provable (IMLL, intuitionistic, two-sided engine)",
        ),
        (
            &[
                "prove",
                "linear",
                "--mode",
                "intuitionistic",
                "-q",
                "(A -o B) -o A |- A",
            ],
            1,
            "unprovable (IMLL, intuitionistic, two-sided engine): A occurs 1 more time on the left \
             than on the right, so they cannot all meet in axioms (an implication's antecedent \
             counts on the other side)",
        ),
        (
            &[
                "prove",
                "linear",
                "-q",
                "--engine",
                "additive",
                "|- A & B, ~A + ~B",
            ],
            0,
            "provable (ALL, classical, additive engine)",
        ),
    ] {
        let (got, out, err) = deduxit(args, "");
        assert_eq!(got, status, "{args:?}: {err}");
        assert_eq!(out.lines().next(), Some(line), "{args:?}");
    }
    for (args, error) in [
        (
            &[
                "prove",
                "linear",
                "--mode",
                "intuitionistic",
                "--ill-syntax",
                "one-sided",
                "|- A par B",
            ][..],
            "not an intuitionistic sequent: the subformula A ⅋ B is neither an intuitionistic \
             formula nor the negation of one",
        ),
        (
            &["prove", "linear", "--mode", "intuitionistic", "A |- B, C"],
            "exactly one formula right of ⊢, not 2: write the hypotheses left of ⊢",
        ),
        (
            &[
                "prove",
                "linear",
                "--mode",
                "intuitionistic",
                "--engine",
                "focus",
                "A |- A",
            ],
            "the focus engine does not search in intuitionistic mode",
        ),
        (
            &["prove", "linear", "--engine", "additive", "A, B |- A * B"],
            "the additive engine decides a sequent of two additive-only formulas, not one of MLL",
        ),
    ] {
        let (status, out, err) = deduxit(args, "");
        assert_eq!((status, out.as_str()), (2, ""), "{args:?}");
        assert!(err.contains(error), "{args:?}: {err}");
    }

    let (status, json, _) = deduxit(
        &[
            "prove",
            "linear",
            "--mode",
            "intuitionistic",
            "--format",
            "json",
            "A & B |- B",
        ],
        "",
    );
    assert_eq!(status, 0);
    assert!(
        json.contains(r#""verdict":"proved","checked":true,"fragment":"IALL","#),
        "{json}"
    );
    let (status, out, _) = deduxit(&["check", "--mode", "intuitionistic"], &json);
    assert_eq!(status, 0);
    assert_eq!(
        out,
        "valid proof of A & B ⊢ B (intuitionistic)\n\
         \x20 ───── ax\n\
         \x20 B ⊢ B\n\
         ───────── &L₂\n\
         A & B ⊢ B\n"
    );
    // The classical proof of a sequent classical linear logic proves and
    // intuitionistic linear logic does not is an invalid proof under -i.
    let schellinx = "((A * top) & (B * top)) -o 0 |- (A -o C) + (B -o C)";
    let (status, json, _) = deduxit(&["prove", "linear", "--format", "json", schellinx], "");
    assert_eq!(status, 0);
    let (status, out, _) = deduxit(
        &["check", "--mode", "intuitionistic", "-q"],
        &without_mode(&json),
    );
    assert_eq!(status, 1);
    assert!(
        out.contains("a sequent of the rule has 2 formulas right of ⊢ instead of one"),
        "{out}"
    );

    let (status, out, _) = deduxit(
        &[
            "seq",
            "print",
            "linear",
            "--mode",
            "intuitionistic",
            "A, A -o B |- B",
        ],
        "",
    );
    assert_eq!((status, out.as_str()), (0, "A, A ⊸ B ⊢ B\n"));
    let (status, _, err) = deduxit(
        &[
            "seq",
            "print",
            "linear",
            "--mode",
            "intuitionistic",
            "A, B |-",
        ],
        "",
    );
    assert_eq!(status, 2);
    assert!(
        err.contains("exactly one formula right of ⊢, not 0"),
        "{err}"
    );
    let (status, out, _) = deduxit(
        &["seq", "fragment", "--mode", "intuitionistic", "!A |- A & 1"],
        "",
    );
    assert_eq!((status, out.as_str()), (0, "ILL\n"));
}

/// A TPTP problem's includes are read from its directory or one above
/// it; a missing file and an include of itself are refused by name.
#[test]
fn tptp_includes_are_read() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-tptp-includes");
    let problems = dir.join("Problems/D");
    std::fs::create_dir_all(&problems).unwrap();
    std::fs::create_dir_all(dir.join("Axioms")).unwrap();
    std::fs::write(dir.join("Axioms/a.ax"), "fof(a, axiom, p).\n").unwrap();
    std::fs::write(dir.join("Axioms/b.ax"), "include('Axioms/b.ax').\n").unwrap();
    let mut answers = Vec::new();
    for (name, text) in [
        ("x.p", "include('Axioms/a.ax').\nfof(c, conjecture, p).\n"),
        (
            "y.p",
            "include('Axioms/none.ax').\nfof(c, conjecture, p).\n",
        ),
        ("z.p", "include('Axioms/b.ax').\nfof(c, conjecture, p).\n"),
    ] {
        let file = problems.join(name);
        std::fs::write(&file, text).unwrap();
        let line = [
            "prove",
            "ordinary",
            "--logic",
            "classical",
            "--quiet",
            "--file",
            file.to_str().unwrap(),
        ];
        let (status, out, err) = deduxit(&line, "");
        answers.push((status, out, err));
    }
    assert_eq!(answers[0].0, 0, "{:?}", answers[0]);
    assert_eq!(answers[1].0, 2);
    assert!(
        answers[1].2.contains("Axioms/none.ax is not under"),
        "{}",
        answers[1].2
    );
    assert_eq!(answers[2].0, 2);
    assert!(answers[2].2.contains("includes itself"), "{}", answers[2].2);
    // A problem named relative to the working directory searches above
    // its own directory too.
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_deduxit"))
        .args([
            "prove",
            "ordinary",
            "--logic",
            "classical",
            "--quiet",
            "--file",
            "x.p",
        ])
        .current_dir(&problems)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
}

/// A TPTP problem whose comments hold Latin-1 bytes is read, its own and
/// an included file's; such a byte in a formula is refused with its line.
#[test]
fn tptp_comments_need_not_be_utf8() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-tptp-latin1");
    std::fs::create_dir_all(dir.join("Axioms")).unwrap();
    // `é` in Latin-1, in a comment of each file.
    std::fs::write(dir.join("Axioms/a.ax"), b"% Jos\xe9\nfof(a, axiom, p).\n").unwrap();
    let cases: [(&str, &[u8]); 2] = [
        (
            "valid.p",
            b"% Author: Jos\xe9 '%'\ninclude('Axioms/a.ax').\nfof(c, conjecture, p).\n",
        ),
        ("refused.p", b"% fine\nfof(c, conjecture, p\xe9).\n"),
    ];
    let mut answers = Vec::new();
    for (name, bytes) in cases {
        let file = dir.join(name);
        std::fs::write(&file, bytes).unwrap();
        let line = [
            "prove",
            "ordinary",
            "--logic",
            "intuitionistic",
            "--quiet",
            "--file",
            file.to_str().unwrap(),
        ];
        answers.push(deduxit(&line, ""));
    }
    assert_eq!(answers[0].0, 0, "{:?}", answers[0]);
    assert_eq!(answers[1].0, 2, "{:?}", answers[1]);
    assert!(
        answers[1]
            .2
            .contains("line 2 holds a byte that is not UTF-8 outside a comment"),
        "{}",
        answers[1].2
    );
}

/// A search ended by the memory bound names the bound given, whatever
/// share of it the engine's own account had: the Horn engine's account in
/// a race leaves out the input, and its message once said "0 B".
#[test]
fn the_memory_limit_named_is_the_one_given() {
    let clauses: Vec<String> = (0..20_000)
        .map(|i| format!("!(a{i} -o a{})", i + 1))
        .collect();
    let sequent = format!("{}, a0 |- a20000", clauses.join(", "));
    let (status, out, _) = deduxit(
        &[
            "prove",
            "linear",
            "--mode",
            "intuitionistic",
            "--memory-limit",
            "1MiB",
            "--quiet",
        ],
        &sequent,
    );
    assert_eq!(status, 3, "{out}");
    assert!(
        out.contains("the memory limit of 1 MiB was reached"),
        "{out}"
    );
}

/// The clausal form's commands keep to the memory bound: the rewriting
/// past it is unknown and names the flag, and the steps' lines, each a
/// whole sequent, stop once their text passes it, the verdict standing.
/// The sequent is an argument: standard input is read within the bound.
#[test]
fn the_clausal_form_keeps_to_the_memory_limit() {
    let name = "p".repeat(200);
    let left: Vec<String> = (0..60).map(|i| format!("forall x. {name}{i}(x)")).collect();
    let right: Vec<String> = (0..60).map(|i| format!("{name}{i}(a)")).collect();
    let sequent = format!("{} |- {}", left.join(", "), right.join(" /\\ "));
    let (status, out, _) = deduxit(
        &[
            "seq",
            "normalize",
            "--to",
            "clausal",
            "--memory-limit",
            "16KiB",
            &sequent,
        ],
        "",
    );
    assert_eq!(status, 3, "{out}");
    assert!(
        out.starts_with("unknown: the rewriting takes more"),
        "{out}"
    );
    assert!(
        out.ends_with("raise it with --memory-limit SIZE\n"),
        "{out}"
    );
    let (status, out, _) = deduxit(&["herbrand", "--memory-limit", "1MiB", &sequent], "");
    assert_eq!(status, 0, "{out}");
    assert!(
        out.contains(
            "(the steps are cut short after 30 of 60: its text passed the memory limit of \
             1.0 MiB; --format json writes every step)"
        ),
        "{out}"
    );
    assert!(
        out.contains("\nvalid (classical logic by Herbrand's theorem)"),
        "{out}"
    );
}

/// A first-order session of LJ takes a witness after `∃R`'s name, names
/// a fresh eigenvariable for `∃L`, and refuses a witness that names
/// neither a symbol nor an eigenvariable made.
#[test]
fn first_order_ordinary_session() {
    let script = "rules 0 R0\napply 0 R0 existsR a\napply 0 L0 existsL\napply 1 R0 existsR a\n\
                  apply 2 R0 ax\nproof\nproof --rocq\n";
    let line = [
        "interact",
        "ordinary",
        "--logic",
        "intuitionistic",
        "exists x. p(x) |- exists y. p(y)",
    ];
    let (status, out, err) = deduxit(&line, script);
    assert_eq!(
        out,
        "ax  ∃R (with a witness or none)\n\
         error: the witness is not a term here: a is not a symbol of the sequent\n\
         opened goal 1: L0: p(a) ⊢ R0: ∃x. p(x)\n\
         opened goal 2: L0: p(a) ⊢ R0: p(a)\n\
         closed; no goal is open: `proof` checks the proof\n\
         valid proof in LJ (intuitionistic logic)\n    \
         ─────────── ax\n    \
         p(a) ⊢ p(a)\n  \
         ─────────────── ∃R\n  \
         p(a) ⊢ ∃x. p(x)\n\
         ─────────────────── ∃L\n\
         ∃x. p(x) ⊢ ∃x. p(x)\n\
         valid proof in LJ (intuitionistic logic)\n\
         no certificate: a certificate over Prop takes propositional sequents only, and this \
         one is first-order\n"
    );
    assert_eq!((status, err.as_str()), (0, ""));
}

/// `∀L` and `∃R` without a term leave their witness open, an axiom fills
/// it by unification and says so, and a witness left open at the end is a
/// fresh constant of the proof.
#[test]
fn ordinary_open_witness() {
    let script = "rules 0 R0\napply 0 R0 existsR\napply 1 L0 forallL\napply 2 L0 ax\nproof\n";
    let line = [
        "interact",
        "ordinary",
        "--logic",
        "minimal",
        "forall x. p(x) |- exists x. p(x)",
    ];
    let (status, out, err) = deduxit(&line, script);
    assert_eq!(
        out,
        "∃R (with a witness or none)\n\
         opened goal 1: L0: ∀x. p(x) ⊢ R0: p($1)\n\
         opened goal 2: L0: p($2), L1: ∀x. p(x) ⊢ R0: p($1)\n\
         filled $2 with $1\n\
         closed; no goal is open: `proof` checks the proof\n\
         valid proof in LJ (minimal logic)\n\
         ───────────────────── ax\n\
         p(a), ∀x. p(x) ⊢ p(a)\n\
         ───────────────────── ∀L\n\
        \x20  ∀x. p(x) ⊢ p(a)\n\
        \x20─────────────────── ∃R\n\
        \x20∀x. p(x) ⊢ ∃x. p(x)\n"
    );
    assert_eq!((status, err.as_str()), (0, ""));
    let script = "apply 0 R0 existsR\napply 1 R0 forallR\napply 2 L0 forallL\napply 3 L0 existsL\n\
                  apply 4 L0 ax\n";
    let line = [
        "interact",
        "ordinary",
        "--logic",
        "classical",
        "forall x. exists y. r(x, y) |- exists y. forall x. r(x, y)",
    ];
    let (status, out, _) = deduxit(&line, script);
    assert!(
        out.ends_with(
            "error: the axiom cannot fill the open witnesses: an open witness would take the \
             eigenvariable b, which a ∀R or ∃L introduced after the witness was left open or on \
             another branch\n"
        ),
        "{out}"
    );
    assert_eq!(status, 1);
    // An axiom that fills an earlier witness than the last one filled
    // says which.
    let script = "apply 0 R0 andR\napply 1 R0 existsR\napply 2 R0 existsR\napply 4 L0 forallL\n\
                  apply 5 L0 ax\napply 3 L0 forallL\napply 8 L0 ax\n";
    let line = [
        "interact",
        "ordinary",
        "--logic",
        "classical",
        "forall x. p(f(x)) |- (exists x. p(x)) /\\ (exists x. p(x))",
    ];
    let (_, out, _) = deduxit(&line, script);
    let filled: Vec<&str> = out.lines().filter(|l| l.starts_with("filled")).collect();
    assert_eq!(
        filled,
        ["filled $2 with f($3)", "filled $1 with f($4)"],
        "{out}"
    );
}

/// `interact --logic` proves an ordinary sequent by the rules of LK or
/// LJ: formulas named by side and position, a split sending formulas to
/// the first premise, a rule LJ lacks refused with the reason, an undo,
/// the session saved and resumed, the finished derivation checked, which
/// decides the exit status, and an axiom with a context drawn as G3's or
/// with its weakenings under `--structural explicit`.
#[test]
fn ordinary_session() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-ordinary-session");
    std::fs::create_dir_all(&dir).unwrap();
    let session = dir.join("session.json");
    let script = format!(
        "goals\napply x L0 ax\napply 0 L0 ->L L1\napply 1 R0 WR\napply 1 L0 ax\nundo\nsave {s}\n",
        s = session.display()
    );
    let line = [
        "interact",
        "ordinary",
        "--logic",
        "intuitionistic",
        "a -> b, a |- b",
    ];
    let (status, out, err) = deduxit(&line, &script);
    assert_eq!(
        out,
        format!(
            "goal 0: L0: a → b, L1: a ⊢ R0: b\n\
             error: \"x\" is not a goal: a goal is a number, and `goals` lists them\n\
             opened goal 1: L0: a ⊢ R0: a\n\
             opened goal 2: L0: b ⊢ R0: b\n\
             error: the rule WR is not available in intuitionistic logic: its premise would \
             have no formula right of ⊢, and every goal there has exactly one\n\
             closed\n\
             reopened goal 1: L0: a ⊢ R0: a\n\
             session written to {}\n",
            session.display()
        )
    );
    assert_eq!((status, err.as_str()), (1, ""));
    let script = "apply 1 L0 ax\napply 2 L0 ax\nproof\n";
    let (status, out, err) = deduxit(&["interact", "--state", session.to_str().unwrap()], script);
    assert_eq!(
        out,
        "closed\n\
         closed; no goal is open: `proof` checks the proof\n\
         valid proof in LJ (intuitionistic logic)\n\
         ───── ax   ───── ax\n\
         a ⊢ a      b ⊢ b\n\
         ──────────────── →L\n\
        \x20 a → b, a ⊢ b\n"
    );
    assert_eq!((status, err.as_str()), (0, ""));
    std::fs::remove_dir_all(&dir).unwrap();
    // The invertible rules: LJ leaves →L to the user, and undo takes a
    // step back with the steps that followed it.
    let line = [
        "interact",
        "ordinary",
        "--logic",
        "intuitionistic",
        "--invertible",
        "c, a -> b, a |- b /\\ c",
    ];
    let (status, out, _) = deduxit(&line, "apply 1 L1 ->L\nundo\n");
    assert_eq!(
        out,
        "applied 2 invertible steps\n\
         then 2 invertible steps\n\
         closed; no goal is open: `proof` checks the proof\n\
         retracted 3 steps\n\
         reopened goal 1: L0: c, L1: a → b, L2: a ⊢ R0: b\n"
    );
    assert_eq!(status, 1);

    let line = [
        "interact",
        "ordinary",
        "--logic",
        "classical",
        "a, b |- a, c",
    ];
    let (status, out, _) = deduxit(&line, "apply 0 L0 ax\nshow\n");
    assert_eq!(
        (status, out.as_str()),
        (
            0,
            "closed; no goal is open: `proof` checks the proof\n\
             ─────────── ax\n\
             a, b ⊢ a, c\n"
        )
    );
    let line = [&line[..], &["--structural", "explicit"]].concat();
    let (_, out, _) = deduxit(&line, "apply 0 L0 ax\nshow\n");
    assert_eq!(
        out,
        "closed; no goal is open: `proof` checks the proof\n\
        \x20 ───── ax\n\
        \x20 a ⊢ a\n\
        \x20──────── WR\n\
        \x20a ⊢ a, c\n\
         ─────────── WL\n\
         a, b ⊢ a, c\n"
    );
}

/// `interact` reads commands from standard input: rules are listed and
/// applied by goal and position, a mistyped goal or position is explained,
/// a step is refused with a reason, undone, goals are closed by the
/// search, the session is saved and resumed, the finished proof is
/// checked, which decides the exit status, a goal is cut on a formula
/// typed as written, and the invertible rules applied by themselves are
/// undone with the step they followed.
#[test]
fn interactive_session() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-session");
    std::fs::create_dir_all(&dir).unwrap();
    let session = dir.join("session.json");
    let proof = dir.join("proof.json");
    let script = format!(
        "goals\napply x 1 par\nrules 0 y\nrules 0 1\napply 0 1 par\napply 0 1 * 0\napply 1 0 ax\nundo\nsave {s}\nquit\n",
        s = session.display()
    );
    let (status, out, err) = deduxit(&["interact", "linear", "A, A -o B |- B"], &script);
    assert_eq!(
        out,
        format!(
            "goal 0: ⊢ 0: ~A, 1: A ⊗ ~B, 2: B\n\
             error: \"x\" is not a goal: a goal is a number, and `goals` lists them\n\
             error: \"y\" is not a position: a position is a number, and `goals` lists them\n\
             ⊗ (with a split)\n\
             error: the rule ⅋ does not act on formula 1, A ⊗ ~B; `rules 0 1` lists the rules \
             that do\n\
             opened goal 1: ⊢ 0: ~A, 1: A\n\
             opened goal 2: ⊢ 0: ~B, 1: B\n\
             closed\n\
             reopened goal 1: ⊢ 0: ~A, 1: A\n\
             session written to {}\n",
            session.display()
        )
    );
    assert_eq!((status, err.as_str()), (1, ""));
    let script = format!(
        "close 1\napply 2 1 ax\nshow\nproof {p}\n",
        p = proof.display()
    );
    let (status, out, err) = deduxit(&["interact", "--state", session.to_str().unwrap()], &script);
    assert_eq!(
        out,
        format!(
            "goal 1: provable (MLL, classical, focus engine)\n\
             closed; no goal is open: `proof` checks the proof\n\
             ─────── ax   ─────── ax\n\
             ⊢ ~A, A      ⊢ ~B, B\n\
             ──────────────────── ⊗\n\
            \x20 ⊢ ~A, A ⊗ ~B, B\n\
             valid proof written to {}\n",
            proof.display()
        )
    );
    assert_eq!((status, err.as_str()), (0, ""));
    let (status, _, _) = deduxit(&["check", "-q", proof.to_str().unwrap()], "");
    assert_eq!(status, 0);
    std::fs::remove_dir_all(&dir).unwrap();

    // Two-sided: the goals show both sides, the rules their ILL names, and
    // a split that leaves two goals on a side is refused.
    let script = "goals\nrules 0 1\napply 0 1 -oL 2\napply 0 1 -oL 0\nclose\nproof\n";
    let (status, out, err) = deduxit(
        &[
            "interact",
            "linear",
            "--mode",
            "intuitionistic",
            "A, A -o B |- B",
        ],
        script,
    );
    assert_eq!(
        out,
        "goal 0: 0: A, 1: A ⊸ B ⊢ 2: B\n\
         ⊸L (with a split)\n\
         error: a premise would have 2 formulas right of ⊢ instead of one\n\
         opened goal 1: 0: A ⊢ 1: A\n\
         opened goal 2: 0: B ⊢ 1: B\n\
         goal 1: provable (IMLL, intuitionistic, two-sided engine)\n\
         goal 2: provable (IMLL, intuitionistic, two-sided engine)\n\
         no goal is open: `proof` checks the proof\n\
         valid proof (intuitionistic)\n\
         ───── ax   ───── ax\n\
         A ⊢ A      B ⊢ B\n\
         ──────────────── ⊸L\n\
        \x20 A, A ⊸ B ⊢ B\n"
    );
    assert_eq!((status, err.as_str()), (0, ""));

    // A cut on a formula typed as written, which the first premise proves
    // and the second uses; text that is no formula is refused at the
    // place it stops; the proof written with its cut checks.
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-cut");
    std::fs::create_dir_all(&dir).unwrap();
    let proof = dir.join("proof.json");
    let script = format!(
        "cut 0 \"A * * B\"\ncut 0 \"A -o B\" 1\nclose\nproof {p}\n",
        p = proof.display()
    );
    let (status, out, err) = deduxit(&["interact", "linear", "A, A -o B |- B"], &script);
    assert_eq!(
        out,
        format!(
            "error: cannot read the cut formula: cannot parse the sequent: unexpected \"*\" at \
             line 1, character 5, expected a formula\n\
             opened goal 1: ⊢ 0: A ⊗ ~B, 1: ~A ⅋ B\n\
             opened goal 2: ⊢ 0: ~A, 1: B, 2: A ⊗ ~B\n\
             goal 1: provable (MLL, classical, focus engine)\n\
             goal 2: provable (MLL, classical, focus engine)\n\
             no goal is open: `proof` checks the proof\n\
             valid proof written to {}\n",
            proof.display()
        )
    );
    assert_eq!((status, err.as_str()), (0, ""));
    let (status, _, _) = deduxit(&["check", "-q", proof.to_str().unwrap()], "");
    assert_eq!(status, 0);
    // Its elimination: to the end, done; the one step asked for, done with
    // a cut left; a bound on nodes the first step passes, unknown with the
    // proof given; one step asked for by a settings file, done.
    let file = proof.to_str().unwrap();
    let last = |out: &str| out.lines().last().unwrap_or_default().to_owned();
    let (status, out, _) = deduxit(&["eliminate", "-q", file], "");
    assert!(last(&out).starts_with("cut-free proof of"), "{out}");
    assert_eq!(status, 0);
    let (status, out, _) = deduxit(&["eliminate", "-q", "--steps=1", file], "");
    assert!(
        last(&out).contains("left after 1 step: the elimination took"),
        "{out}"
    );
    assert_eq!(status, 0);
    let (status, out, _) = deduxit(&["eliminate", "-q", "--node-limit", "1", file], "");
    assert!(last(&out).contains("--node-limit N"), "{out}");
    assert_eq!(status, 3);
    let settings = dir.join("settings.json");
    std::fs::write(&settings, r#"{"linear": {"cut": {"steps": 1}}}"#).unwrap();
    let args = [
        "eliminate",
        "-q",
        "--settings",
        settings.to_str().unwrap(),
        file,
    ];
    let (status, _, _) = deduxit(&args, "");
    assert_eq!(status, 0);
    // On its net: the steps, the end cut-free and the net reached; each
    // step's drawing in a file of its own, the cut link the next step
    // reduces highlighted, the last without one; the record in JSON; no
    // drawing without a file to number.
    let (status, out, _) = deduxit(&["eliminate", "--net", file], "");
    assert!(
        out.starts_with("1. the key case of ⊗ and ⅋ on the cut of ~A ⅋ B\n"),
        "{out}"
    );
    assert!(
        out.contains("cut-free proof net of ⊢ ~A, A ⊗ ~B, B"),
        "{out}"
    );
    assert!(
        out.ends_with("proof net (the correctness criterion holds)\n"),
        "{out}"
    );
    assert!(!out.lines().any(|line| line.starts_with("cut ")), "{out}");
    assert_eq!(status, 0);
    let drawing = dir.join("net.svg");
    let args = ["eliminate", "--net", "--format", "svg", "--output"];
    let (status, out, _) = deduxit(
        &[&args[..], &[drawing.to_str().unwrap(), file]].concat(),
        "",
    );
    assert_eq!(status, 0);
    let steps = out.lines().count() - 1;
    for k in 1..=steps + 1 {
        let name = match k {
            k if k <= steps => format!("net-{k}.svg"),
            _ => "net.svg".to_owned(),
        };
        let svg = std::fs::read_to_string(dir.join(name)).unwrap();
        assert!(svg.starts_with("<!-- ") && svg.contains("<svg"), "{svg}");
        assert_eq!(svg.contains(r#"id="c"#), k <= steps, "{k}: {svg}");
    }
    assert!(!dir.join(format!("net-{}.svg", steps + 1)).exists());
    assert!(!dir.join("net-0.svg").exists());
    // A reader that closes standard output keeps the exit status, where
    // the verdict's line once panicked (exit status 101).
    let mut child = Command::new(env!("CARGO_BIN_EXE_deduxit"))
        .args([&args[..], &[drawing.to_str().unwrap(), file]].concat())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let closed = child.wait_with_output().unwrap();
    assert_eq!(
        closed.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&closed.stderr)
    );
    // Past the bound on the drawings' bytes the steps go on undrawn, a
    // line says from which step, and the net reached is still drawn.
    let bounded = dir.join("bounded.svg");
    let args = [
        "eliminate",
        "--net",
        "--format",
        "svg",
        "--drawings-limit",
        "1",
    ];
    let (status, out, err) = deduxit(
        &[&args[..], &["--output", bounded.to_str().unwrap(), file]].concat(),
        "",
    );
    assert_eq!(status, 0);
    assert_eq!(out.lines().count(), steps + 1, "{out}");
    assert!(
        err.starts_with("the steps from 1 on are not drawn"),
        "{err}"
    );
    assert!(err.contains("--drawings-limit SIZE"), "{err}");
    assert!(!dir.join("bounded-1.svg").exists());
    assert!(bounded.is_file());
    let (status, json, _) = deduxit(&["eliminate", "--net", "--format", "json", file], "");
    assert!(
        json.starts_with(r#"{"version":6,"net":{"sequent":"#)
            && json.contains(r#""steps":[{"cut":["#)
            && json.trim_end().ends_with(r#""end":"cut_free"}"#),
        "{json}"
    );
    assert_eq!(status, 0);
    let (status, _, err) = deduxit(&["eliminate", "--net", "--format", "svg", file], "");
    assert!(err.contains("--output FILE"), "{err}");
    assert_eq!(status, 2);
    // A proof that cuts one occurrence in two branches has a net with
    // boxes, two vertices of that occurrence, and eliminates there.
    let twice = dir.join("twice.json");
    std::fs::write(
        &twice,
        r#"{"version":6,"sequent":{"terms":[{"V":0},{"⊗":[0,0]},{"D":0},{"V":0}],"roots":[1,2,2],"atoms":["a"],"antecedents":0,"cuts":[3]},"nodes":[{"ax":[5,3]},{"ax":[1,6]},{"cut":[5,0,1]},{"ax":[5,4]},{"ax":[2,6]},{"cut":[5,3,4]},{"⊗":[0,2,5]}]}"#,
    )
    .unwrap();
    let (status, out, _) = deduxit(&["eliminate", "-q", "--net", twice.to_str().unwrap()], "");
    assert!(
        out.contains("cut-free proof net of ⊢ a ⊗ a, ~a, ~a"),
        "{out}"
    );
    assert_eq!(status, 0);
    std::fs::remove_dir_all(&dir).unwrap();

    // With the invertible rules on from the start, a search's graft is
    // undone alone and the start's invertible steps together.
    let script = "goals\nclose 2\nundo\nundo\nundo\n";
    let args = [
        "interact",
        "linear",
        "--invertible",
        "--mode",
        "intuitionistic",
        "A * B, 1 |- B * A",
    ];
    let (status, out, err) = deduxit(&args, script);
    assert_eq!(
        out,
        "applied 2 invertible steps\n\
         goal 2: 0: A, 1: B ⊢ 2: B ⊗ A\n\
         goal 2: provable (IMLL, intuitionistic, two-sided engine)\n\
         no goal is open: `proof` checks the proof\n\
         reopened goal 2: 0: A, 1: B ⊢ 2: B ⊗ A\n\
         retracted 2 steps\n\
         reopened goal 0: 0: A ⊗ B, 1: 1 ⊢ 2: B ⊗ A\n\
         nothing to undo\n"
    );
    assert_eq!((status, err.as_str()), (1, ""));
    let (status, _, err) = deduxit(&["interact", "linear"], "");
    assert_eq!(status, 2);
    assert!(err.contains("no sequent given"), "{err}");
}

/// The JSON output of `prove` is a proof file that `check` accepts in the
/// mode it was found in and rejects in a stricter one.
#[test]
fn check_reads_what_prove_writes() {
    let (status, json, _) = deduxit(
        &[
            "prove",
            "linear",
            "--mode",
            "mix",
            "--format",
            "json",
            "|- A par B, ~A, ~B",
        ],
        "",
    );
    assert_eq!(status, 0);
    assert!(json.contains(r#""verdict":"proved","checked":true,"fragment":"MLL","#));

    let (status, out, _) = deduxit(&["check", "--mode", "mix", "-q"], &json);
    assert_eq!(
        (status, out.as_str()),
        (0, "valid proof of ⊢ A ⅋ B, ~A, ~B (classical with Mix)\n")
    );
    let (status, out, _) = deduxit(&["check"], &without_mode(&json));
    assert_eq!(status, 1);
    assert!(
        out.starts_with("invalid proof of ⊢ A ⅋ B, ~A, ~B (classical): node 2 (mix from 0, 1)"),
        "{out}"
    );
}

/// `eliminate` names a cut of an invalid first-order proof by its
/// instance, as `check` does, not by its occurrence's id.
#[test]
fn eliminate_names_a_cut_by_its_instance() {
    // The core tests' `first-order/cut_frame.json`: a cut on `p(a)` whose
    // ∀ step's eigenvariable escapes into the other premise.
    let proof = r#"{"version":7,"sequent":{"terms":[{"V":0},{"∀":0},"⊤",{"V":0},{"∀":3},{"D":0},{"∃":5}],"roots":[1,2],"atoms":[{"P":[0,[0]]}],"symbols":[["p",1]],"fo":[{"B":0}],"binders":["x","x","x"],"antecedents":0,"cuts":[4]},"nodes":[{"⊤":2},{"ax":[7,9]},{"∀":[0,0,1]},{"cut":[8,0,2]}],"instances":{"members":[[1,0],[4,0],[6,0]],"frames":[[null,1]],"terms":[{"E":0}]}}"#;
    let (status, out, _) = deduxit(&["eliminate"], proof);
    assert_eq!(
        (status, out.as_str()),
        (
            1,
            "invalid proof of ⊢ ∀x. p(x), ⊤ (classical): node 3 (cut on p(a) from 0, 2) with \
             premises ⊢ ⊤, … and ⊢ ∀x. p(x), ~p(a): eigenvariable a occurs outside the ∀ step \
             that introduces it\n"
        )
    );
}

/// `interact`'s `cut` with a formula of blanks left unquoted says to quote
/// it, and a position mistyped after a quoted one says only that.
#[test]
fn an_unquoted_cut_formula_is_explained() {
    let script = "cut 0 b & a 0\ncut 0 \"b & a\" x\n";
    let (_, out, _) = deduxit(&["interact", "linear", "a & b |- b & a"], script);
    assert_eq!(
        out,
        "error: quote a cut formula that has blanks: cut 0 \"b & a\" …: \"&\" is not a \
         position: a position is a number, and `goals` lists them\n\
         error: \"x\" is not a position: a position is a number, and `goals` lists them\n"
    );
}

/// The refusal of an eigenvariable younger than the witness it would fill,
/// one an `∃L` step introduced, says that it was made after the witness.
#[test]
fn an_eigenvariable_of_exists_left_is_refused_by_its_step() {
    let sequent = "forall x. exists y. r(x, y) |- exists y. forall x. r(x, y)";
    let script = "apply 0 1 existsR\napply 1 1 forallR\napply 2 0 forallL a\n\
                  apply 3 1 existsL\napply 4 0 ax\n";
    let (_, out, _) = deduxit(
        &["interact", "linear", "--mode", "intuitionistic", sequent],
        script,
    );
    assert!(
        out.ends_with(
            "error: the eigenvariable b cannot fill the open witness: it was made after the \
             witness, so it may not stand there; fill the witness with a term made before it\n"
        ),
        "{out}"
    );
}

/// A batch's Rocq certificates are named by Rocq identifiers, which a
/// file's module name must be.
#[test]
fn a_batch_s_certificates_are_modules() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-certificates");
    let _ = std::fs::remove_dir_all(&dir);
    let entries = "{\"name\": \"modus ponens\", \"sequent\": \"A, A -o B |- B\"}\n\
                   {\"name\": \"1+1.p\", \"sequent\": \"A |- A\"}\n";
    let output = format!("{}/", dir.display());
    let args = [
        "prove",
        "linear",
        "--input-format",
        "jsonl",
        "--format",
        "rocq",
        "--output",
        &output,
    ];
    let (status, _, _) = deduxit(&args, entries);
    assert_eq!(status, 0);
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|f| f.unwrap().file_name())
        .collect();
    files.sort();
    assert_eq!(files, ["entry_1_1_p.v", "modus_ponens.v"]);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// `check` takes the mode a proof file states where no flag names one,
/// and refuses a flag that names another.
#[test]
fn check_takes_the_file_s_mode() {
    let (_, json, _) = deduxit(
        &[
            "prove",
            "linear",
            "--mode",
            "intuitionistic",
            "--format",
            "json",
            "a, b |- a * b",
        ],
        "",
    );
    let (status, out, _) = deduxit(&["check", "-q"], &json);
    assert_eq!(
        (status, out.as_str()),
        (0, "valid proof of a, b ⊢ a ⊗ b (intuitionistic)\n")
    );
    let (status, _, err) = deduxit(&["check", "--mode", "mix"], &json);
    assert_eq!(
        (status, err.as_str()),
        (
            2,
            "error: the proof is of intuitionistic and --mode asks for classical with Mix: \
             name the mode it was found in, or none\n"
        )
    );
}

/// A proof of the Lambek calculus with an empty antecedent passes `check`
/// only where empty antecedents are allowed, and without them no net of
/// it is drawn as correct: the verdict is the checker's, with its rule.
#[test]
fn check_keeps_the_lambek_calculus_s_antecedents() {
    let sequent = "e |- e * (a \\ a)";
    let (status, json, _) = deduxit(
        &[
            "prove",
            "linear",
            "--mode",
            "lambek-star",
            "--format",
            "json",
            sequent,
        ],
        "",
    );
    assert_eq!(status, 0);
    let (status, out, _) = deduxit(&["check", "--mode", "lambek-star", "-q"], &json);
    assert_eq!(
        (status, out.as_str()),
        (
            0,
            "valid proof of e ⊢ e ⊗ (a \\ a) (Lambek with empty antecedents)\n"
        )
    );
    for flags in [
        &["check", "--mode", "lambek"][..],
        &["check", "--mode", "lambek", "--net"],
    ] {
        let (status, out, _) = deduxit(flags, &without_mode(&json));
        assert_eq!(status, 1, "{flags:?}");
        assert!(
            out.starts_with("invalid proof of e ⊢ e ⊗ (a \\ a) (Lambek): ")
                && out.ends_with(
                    "the sequent has no formula left of ⊢, which the Lambek calculus without \
                     empty antecedents forbids\n"
                ),
            "{out}"
        );
    }
    let (status, _, _) = deduxit(&["prove", "linear", "--mode", "lambek", sequent], "");
    assert_eq!(status, 1);
}

/// `--format net` prints the proof net of a proof after the verdict line,
/// for `prove` and for `check`, and is refused outside unit-free MLL and
/// classical mode.
#[test]
fn net_format() {
    let expected = "⊢ ~A, A ⊗ ~B, B\n\
                    ~A[0] — A[2]\n\
                    ~B[3] — B[4]\n\
                    proof net (the correctness criterion holds)\n";
    let (status, out, _) = deduxit(&["prove", "linear", "--net", "A, A -o B |- B"], "");
    assert_eq!(status, 0);
    assert_eq!(
        out,
        format!("provable (MLL, classical, focus engine)\n{expected}")
    );
    let (status, out, _) = deduxit(
        &[
            "prove",
            "linear",
            "--net",
            "--engine",
            "focus",
            "A, A -o B |- B",
        ],
        "",
    );
    assert_eq!(status, 0);
    assert_eq!(
        out,
        format!("provable (MLL, classical, focus engine)\n{expected}")
    );
    let (_, json, _) = deduxit(
        &["prove", "linear", "--format", "json", "A, A -o B |- B"],
        "",
    );
    let (status, out, _) = deduxit(&["check", "--net"], &json);
    assert_eq!(status, 0);
    assert!(
        out.ends_with("~B[3] — B[4]\nproof net (the correctness criterion holds)\n"),
        "{out}"
    );
    for (args, error) in [
        (
            &["prove", "linear", "--net", "A & B |- A"][..],
            "proof nets exist for MLL without units only, not for ALL",
        ),
        (
            &["prove", "linear", "--net", "--mode", "affine", "A |- A"],
            "proof nets exist in linear mode only",
        ),
    ] {
        let (status, out, err) = deduxit(args, "");
        assert_eq!((status, out.as_str()), (2, ""), "{args:?}");
        assert!(err.contains(error), "{args:?}: {err}");
    }
}

/// A proof with exponentials gets its net with boxes wherever `--net`
/// shows an MLL net: its text form after the verdict line, for `prove` and
/// for `check`; its document with `--format json`, which the library reads
/// back as a proof net; its drawing, each box a rectangle, as SVG, PNG and
/// PDF. Intuitionistic mode has no such nets and is refused before the
/// search.
#[test]
fn mell_nets() {
    let sequent = "!a, !b |- !a";
    let expected = "⊢ ?~a, ?~b, !a\n\
                    ?~a[0]: ~a[3] in !a[2]\n\
                    ?~b[1]: no copy, hangs on a[4]\n\
                    ~a[3] — a[4]\n\
                    proof net (the correctness criterion holds)\n";
    let (status, out, _) = deduxit(&["prove", "linear", "--net", sequent], "");
    assert_eq!(status, 0);
    assert_eq!(
        out,
        format!("provable (MELL, classical, focus engine)\n{expected}")
    );
    let (_, proof, _) = deduxit(&["prove", "linear", "--format", "json", sequent], "");
    let (status, out, _) = deduxit(&["check", "--net"], &proof);
    assert_eq!(status, 0);
    assert!(out.ends_with(expected), "{out}");

    for args in [
        &["prove", "linear", "--net", "--format", "json", sequent][..],
        &["check", "--net", "--format", "json"],
    ] {
        let (status, json, _) = deduxit(args, &proof);
        assert_eq!(status, 0, "{args:?}");
        assert!(json.starts_with(r#"{"version":4,"#), "{json}");
        let mut document = serde_json::Deserializer::from_str(&json);
        let net: deduxit::linear::nets::MellStructure =
            deduxit::wire::upgrade(&mut document, &deduxit::Limits::default()).unwrap();
        assert_eq!(net.is_correct(|_| false), Ok(()));
        assert_eq!(format!("{net}\n"), expected);
    }

    let (status, svg, _) = deduxit(
        &["prove", "linear", "--net", "--format", "svg", sequent],
        "",
    );
    assert_eq!(status, 0);
    assert!(svg.contains(r#"<path id="b2" d="M"#), "{svg}");
    // The textbook look by its name is its three fields; another name is
    // refused.
    let drawn = |style: &[&str]| {
        deduxit(
            &[
                &["prove", "linear", "--net", "--format", "svg"],
                style,
                &[sequent],
            ]
            .concat(),
            "",
        )
    };
    let fields = [
        "--style",
        "svg.net_look.premises=plain",
        "--style",
        "svg.net_look.conclusions=bottom",
        "--style",
        "svg.net_look.why_not=rules",
    ];
    let textbook = drawn(&["--style", "svg.net_look=textbook"]);
    assert_eq!(textbook.0, 0);
    assert_eq!(textbook, drawn(&fields));
    assert_ne!(textbook.1, svg);
    let (status, _, err) = drawn(&["--style", "svg.net_look=textbooks"]);
    assert_eq!(status, 2);
    assert!(err.contains("textbook"), "{err}");
    for (name, magic) in [("boxes.png", &b"\x89PNG"[..]), ("boxes.pdf", b"%PDF")] {
        let path = scratch(name);
        let (status, _, _) = deduxit(
            &[
                "prove",
                "linear",
                "--net",
                "-o",
                path.to_str().unwrap(),
                sequent,
            ],
            "",
        );
        assert_eq!(status, 0, "{name}");
        assert!(std::fs::read(&path).unwrap().starts_with(magic), "{name}");
    }

    // An intuitionistic proof has the net of its one-sided sequent, in
    // `prove` and in `check`, written as the reading writes its formulas;
    // an affine one none.
    let (status, out, _) = deduxit(
        &[
            "prove",
            "linear",
            "--net",
            "--mode",
            "intuitionistic",
            "!a |- !a * !a",
        ],
        "",
    );
    assert_eq!(status, 0);
    assert!(out.contains("!a[0]: a[2] in !a[4], a[3] in !a[6]"), "{out}");
    let (status, proof, _) = deduxit(
        &[
            "prove",
            "linear",
            "--mode",
            "intuitionistic",
            "--format",
            "json",
            "!a |- !a * !a",
        ],
        "",
    );
    assert_eq!(status, 0);
    let (status, checked, _) = deduxit(&["check", "--net", "--mode", "intuitionistic"], &proof);
    assert_eq!(status, 0);
    assert!(
        checked.ends_with("proof net (the correctness criterion holds)\n"),
        "{checked}"
    );
    let (status, svg, _) = deduxit(
        &[
            "check",
            "--net",
            "--mode",
            "intuitionistic",
            "--format",
            "svg",
            "--style",
            "svg.essential=true",
        ],
        &proof,
    );
    assert_eq!(status, 0);
    assert!(svg.contains(r#"id="b"#), "{svg}");
    let (status, out, err) = deduxit(
        &[
            "prove",
            "linear",
            "--net",
            "--mode",
            "intuitionistic-affine",
            "!a |- !a",
        ],
        "",
    );
    assert_eq!((status, out.as_str()), (2, ""));
    assert!(
        err.contains("proof nets exist in linear mode only"),
        "{err}"
    );
}

/// `--format latex` and `--format typst` print the verdict as a comment and
/// the derivation as a proof tree, for `prove`, `check` and the session's
/// `show`, and the sequent for `seq print`; `--standalone` makes a document
/// and is refused for the other formats.
#[test]
fn latex_and_typst_formats() {
    let (status, out, _) = deduxit(
        &["prove", "linear", "--format", "latex", "A, A -o B |- B"],
        "",
    );
    assert_eq!(status, 0);
    assert_eq!(
        out,
        "% provable (MLL, classical, focus engine)\n\
         \\begin{prooftree}\n\
         \\infer0[$\\mathrm{ax}$]{\\vdash A^\\bot, A}\n\
         \\infer0[$\\mathrm{ax}$]{\\vdash B^\\bot, B}\n\
         \\infer2[$\\otimes$]{\\vdash A^\\bot, A \\otimes B^\\bot, B}\n\
         \\end{prooftree}\n"
    );
    let (_, json, _) = deduxit(
        &[
            "prove",
            "linear",
            "--mode",
            "intuitionistic",
            "--format",
            "json",
            "A, A -o B |- B",
        ],
        "",
    );
    let (status, out, _) = deduxit(
        &[
            "check",
            "--mode",
            "intuitionistic",
            "--format",
            "typst",
            "--standalone",
        ],
        &json,
    );
    assert_eq!(status, 0);
    assert!(
        out.starts_with(
            "// valid proof of A, A ⊸ B ⊢ B (intuitionistic)\n\
             #import \"@preview/curryst:0.6.0\": prooftree, rule\n"
        ),
        "{out}"
    );
    let printed = deduxit(
        &[
            "seq",
            "print",
            "linear",
            "--mode",
            "intuitionistic",
            "--format",
            "latex",
            "A, A -o B |- B",
        ],
        "",
    );
    assert_eq!(
        printed,
        (0, "$A, A \\multimap B \\vdash B$\n".into(), String::new())
    );
    let (status, out, err) = deduxit(&["prove", "linear", "--standalone", "A |- A"], "");
    assert_eq!((status, out.as_str()), (2, ""));
    assert!(err.contains("--standalone needs --format latex"), "{err}");
    let (status, out, _) = deduxit(&["interact", "linear", "A |- A"], "show --latex\nquit\n");
    assert_eq!(status, 1);
    assert_eq!(
        out,
        "\\begin{prooftree}\n\
         \\hypo{\\vdots}\n\
         \\infer[no rule]1{\\vdash A^\\bot, A}\n\
         \\end{prooftree}\n"
    );
}

/// An unprovable image of a first-order sequent leaves the sequent
/// unknown, and `--format rocq` writes no certificate for it: the image's
/// classical assignment stated over `Prop` named the atoms one way and
/// wrote them another, which Rocq refused.
#[test]
fn an_unknown_first_order_embedding_has_no_certificate() {
    for logic in ["classical", "intuitionistic"] {
        let args = [
            "prove",
            "ordinary",
            "--logic",
            logic,
            "--method",
            "embedding",
            "--format",
            "rocq",
        ];
        let (status, out, err) = deduxit(&[&args[..], &["p(a) |- q(b)"]].concat(), "");
        assert_eq!(status, 3, "{logic}: {out}{err}");
        assert!(out.starts_with("(* unknown ("), "{logic}: {out}");
        assert!(
            !out.contains("Lemma") && err.is_empty(),
            "{logic}: {out}{err}"
        );
    }
}

/// `check` confirms an outcome only where its countermodel and its image
/// are of one sequent: a countermodel of another sequent, right or too
/// large to check, beside the image's refutation leaves it unknown.
#[test]
fn a_countermodel_of_another_sequent_confirms_nothing() {
    let (_, outcome, _) = deduxit(
        &[
            "prove",
            "ordinary",
            "--logic",
            "classical",
            "--method",
            "embedding",
            "--format",
            "json",
            "a |- b",
        ],
        "",
    );
    let mut outcome: serde_json::Value = serde_json::from_str(&outcome).unwrap();
    let (status, out, err) = deduxit(&["check"], &outcome.to_string());
    assert_eq!(status, 0, "{out}{err}");
    let other = |atoms: serde_json::Value| {
        serde_json::json!({
            "sequent": {"formulas": [{"V": 0}, {"V": 1}], "atoms": ["c", "d"], "left": [0], "right": [1]},
            "model": {"worlds": [{"atoms": atoms}], "world": 0},
        })
    };
    let padded: Vec<String> = std::iter::once("c".to_owned())
        .chain((0..5000).map(|k| format!("z{k}")))
        .collect();
    for (countermodel, limit) in [
        (other(serde_json::json!(["c"])), "1GiB"),
        (other(serde_json::json!(padded)), "64KiB"),
    ] {
        outcome["countermodel"] = countermodel;
        let (status, out, err) = deduxit(&["check", "--memory-limit", limit], &outcome.to_string());
        assert_eq!(status, 3, "{limit}: {out}{err}");
        assert!(
            out.starts_with("unknown: the file's countermodel is of another sequent"),
            "{out}"
        );
    }
    // The image's refutation stands for the outcome only as the
    // refutation of the whole image, in the translation's mode.
    outcome.as_object_mut().unwrap().remove("countermodel");
    let mut goal = outcome.clone();
    goal["search"]["image"]["goal"] = serde_json::json!([1]);
    let mut mode = outcome.clone();
    mode["search"]["image"]["mode"] = "classical".into();
    for (edited, why) in [(goal, "of a goal"), (mode, "in another mode")] {
        let (status, out, err) = deduxit(&["check"], &edited.to_string());
        assert_eq!(status, 3, "{why}: {out}{err}");
        assert!(out.contains(why), "{out}");
    }
}

/// `check` confirms no evidence it cannot tie to the outcome's logic and
/// sequent: a minimal image claimed intuitionistic (`false |- a`, valid
/// intuitionistically), an intuitionistic image's proof claimed minimal,
/// and a derivation beside an image proof of another sequent are unknown.
#[test]
fn an_outcome_s_pieces_are_of_its_logic_and_sequent() {
    let prove = |logic: &str, extra: &[&str], sequent: &str| {
        let args = [
            "prove",
            "ordinary",
            "--logic",
            logic,
            "--method",
            "embedding",
            "--format",
            "json",
        ];
        let (_, out, err) = deduxit(&[&args[..], extra, &[sequent]].concat(), "");
        serde_json::from_str::<serde_json::Value>(&out).unwrap_or_else(|_| panic!("{err}"))
    };
    let unknown = |outcome: &serde_json::Value| {
        let (status, out, err) = deduxit(&["check"], &outcome.to_string());
        assert_eq!(status, 3, "{out}{err}");
        assert!(out.starts_with("unknown: "), "{out}");
    };
    let mut minimal = prove("minimal", &["--translation", "cbn"], "false |- a");
    assert_eq!(minimal["verdict"], "not_valid");
    minimal["logic"] = "intuitionistic".into();
    unknown(&minimal);
    let mut proved = prove("intuitionistic", &[], "false |- a");
    assert_eq!(proved["verdict"], "valid");
    proved.as_object_mut().unwrap().remove("derivation");
    proved["logic"] = "minimal".into();
    unknown(&proved);
    let mut aa = prove("intuitionistic", &[], "a |- a");
    let bb = prove("intuitionistic", &[], "b |- b");
    let (status, out, err) = deduxit(&["check"], &aa.to_string());
    assert_eq!(status, 0, "{out}{err}");
    aa["search"]["image"] = bb["search"]["image"].clone();
    unknown(&aa);
    // A truth table decides classical logic alone, and LJ proves nothing
    // of minimal logic.
    let native = |logic: &str, method: &str, sequent: &str| {
        let args = [
            "prove", "ordinary", "--logic", logic, "--method", method, "--format", "json",
        ];
        let (_, out, err) = deduxit(&[&args[..], &[sequent]].concat(), "");
        serde_json::from_str::<serde_json::Value>(&out).unwrap_or_else(|_| panic!("{err}"))
    };
    let mut table = native("classical", "table", "|- a \\/ ~a");
    table["logic"] = "intuitionistic".into();
    unknown(&table);
    let mut ljt = native("intuitionistic", "ljt", "false |- a");
    ljt["logic"] = "minimal".into();
    unknown(&ljt);
}

/// `check` answers a first-order sequent's outcome as `prove` does: an
/// outcome edited to say "not valid" on the strength of its image's
/// refutation is unknown, since the translation may lose a proof. So is
/// one whose image is written without its first-order tables (its
/// quantifier still there), and one with a finite structure beside the
/// image, which nothing ties to the image's sequent.
#[test]
fn a_first_order_not_valid_by_its_image_is_unknown() {
    let edited = |logic: &str, sequent: &str| {
        let args = [
            "prove",
            "ordinary",
            "--logic",
            logic,
            "--method",
            "embedding",
        ];
        let (status, out, err) = deduxit(&[&args[..], &["--format", "json", sequent]].concat(), "");
        assert_eq!(status, 3, "{logic} {sequent}: {out}{err}");
        let mut outcome: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(outcome["reason"]["kind"], "incomplete", "{out}");
        outcome["verdict"] = "not_valid".into();
        outcome.as_object_mut().unwrap().remove("reason");
        outcome
    };
    let unknown = |logic: &str, outcome: &serde_json::Value| {
        let (status, out, err) = deduxit(&["check"], &outcome.to_string());
        assert_eq!(status, 3, "{logic}: {out}{err}");
        assert!(
            out.starts_with(&format!(
                "unknown: the file says a first-order sequent of {logic} logic is not valid"
            )),
            "{logic}: {out}"
        );
    };
    for logic in ["classical", "intuitionistic"] {
        unknown(logic, &edited(logic, "p(a) |- q(b)"));
    }
    let mut stripped = edited("intuitionistic", "forall x. p |- q");
    let image = stripped["search"]["image"]["sequent"]
        .as_object_mut()
        .unwrap();
    image.insert("atoms".into(), serde_json::json!(["p", "q"]));
    for key in ["symbols", "binders", "fo"] {
        image.remove(key);
    }
    unknown("intuitionistic", &stripped);
    let (status, out, err) = deduxit(
        &[
            "prove",
            "ordinary",
            "--logic",
            "classical",
            "--method",
            "grounding",
            "--format",
            "json",
            "p(a) |- q(b)",
        ],
        "",
    );
    assert_eq!(status, 1, "{out}{err}");
    let grounded: serde_json::Value = serde_json::from_str(&out).unwrap();
    let mut beside = edited("classical", "p(a) |- q(b)");
    beside["structure"] = grounded["structure"].clone();
    unknown("classical", &beside);
}

/// `--format rocq` prints the verdict as a Rocq comment and the
/// derivation as a lemma with its proof script for `prove` and `check`;
/// `--standalone` adds the import; a proof with Mix has a certificate for
/// deduxit's library, which the mode chooses, and none for NanoYalla, whose
/// refusal leaves the verdict standing.
#[test]
fn rocq_format() {
    let (status, out, _) = deduxit(&["prove", "linear", "--format", "rocq", "A |- A"], "");
    assert_eq!(status, 0);
    assert_eq!(
        out,
        "(* provable (MLL, classical, focus engine) *)\n\
         Lemma certificate (A : formula) : ll [dual A; A].\nProof.\nax_expansion.\nQed.\n"
    );
    let (_, json, _) = deduxit(
        &["prove", "linear", "--format", "json", "A * B |- B * A"],
        "",
    );
    let (status, out, _) = deduxit(&["check", "--format", "rocq", "--standalone"], &json);
    assert_eq!(status, 0);
    assert!(
        out.starts_with(
            "(* valid proof of ⊢ ~A ⅋ ~B, B ⊗ A (classical) *)\n\
             From NanoYalla Require Import macroll.\n\nLemma certificate (A B : formula)"
        ),
        "{out}"
    );
    assert!(out.contains("apply (ex_perm_r [2; 0; 1] [dual B; tens B A; dual A]).\n"));
    let mix = [
        "prove",
        "linear",
        "--mode",
        "mix",
        "--format",
        "rocq",
        "A, B |- A, B",
    ];
    let (status, out, _) = deduxit(&mix, "");
    assert_eq!(status, 0);
    assert!(
        out.contains(
            "Lemma certificate : ll (atom := string) {| mix := true; weakening := false; cut := false |}"
        ),
        "{out}"
    );
    // A proof the kernel has no certificate for keeps its verdict and its
    // exit status, the reason on standard error.
    let (status, out, err) = deduxit(&[&mix[..], &["--kernel", "nanoyalla"]].concat(), "");
    assert_eq!(
        (status, out.as_str(), err.as_str()),
        (
            0,
            "(* provable (MLL, classical with Mix, focus engine) *)\n",
            "no certificate: NanoYalla has no Mix rule, so a proof with Mix has no certificate\n"
        )
    );
    // A session's `proof FILE.v` makes no file for a refused certificate.
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-refused-certificate");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("cert.v");
    let script = format!("close\nproof {}\n", file.display());
    let (_, out, _) = deduxit(
        &["interact", "linear", "--mode", "cyclic", "a |- a"],
        &script,
    );
    assert!(
        out.ends_with(
            "error: no certificate: the Rocq calculi are commutative, so a derivation or a \
             disproof of the cyclic mode has no certificate\n"
        ),
        "{out}"
    );
    assert!(!file.exists());
    std::fs::remove_dir_all(&dir).unwrap();
}

/// `--format svg`, with and without `--net`, prints the verdict as an XML
/// comment, with no `--` in it, before the derivation or the proof net as
/// an SVG document, and nothing without one, for `prove`, `check`, `seq print` and the session's
/// `show`; an SVG is always a document, so `--standalone` is refused.
#[test]
fn svg_formats() {
    let (status, out, _) = deduxit(&["prove", "linear", "--format", "svg", "A |- A"], "");
    assert_eq!(status, 0);
    assert!(
        out.starts_with("<!-- provable (MLL, classical, focus engine) -->\n<svg ")
            && out.ends_with("</svg>\n"),
        "{out}"
    );
    let (_, json, _) = deduxit(
        &["prove", "linear", "--format", "json", "A * B |- B * A"],
        "",
    );
    let (status, out, _) = deduxit(&["check", "--net", "--format", "svg"], &json);
    assert_eq!(status, 0);
    assert!(out.contains("<g id=\"o0\">"), "{out}");
    let bounds = [
        "--copies",
        "0",
        "--forward-copies",
        "0",
        "--classical-work",
        "0",
    ];
    let args = [
        &["prove", "linear", "--format", "svg"],
        &bounds[..],
        &["|- ?A"],
    ]
    .concat();
    // Without a drawing an SVG output is nothing, never a comment alone;
    // the verdict goes to standard error.
    let (status, out, err) = deduxit(&args, "");
    assert_eq!((status, out.as_str()), (3, ""));
    assert!(err.contains("while the time limit lasts"), "{err}");
    let (status, out, _) = deduxit(&["seq", "print", "linear", "--format", "svg", "A |- A"], "");
    assert_eq!(status, 0);
    assert!(out.contains("<title>⊢ A⊥, A</title>"), "{out}");
    let (status, _, err) = deduxit(
        &[
            "prove",
            "linear",
            "--format",
            "svg",
            "--standalone",
            "A |- A",
        ],
        "",
    );
    assert_eq!(status, 2);
    assert!(err.contains("--standalone needs --format latex"), "{err}");
    let (_, out, _) = deduxit(&["interact", "linear", "A |- A"], "show --svg\nquit\n");
    assert!(
        out.starts_with("<svg ") && out.contains(">⋮</text>"),
        "{out}"
    );
}

/// `seq` prints a sequent one-sided, as JSON that it reads back, and its
/// fragment.
#[test]
fn seq_commands() {
    let (status, json, _) = deduxit(&["seq", "json", "linear", "A, A -o B |- B"], "");
    assert_eq!(status, 0);
    let printed = deduxit(&["seq", "print", "linear", "--input-format", "json"], &json);
    assert_eq!(printed, (0, "⊢ ~A, A ⊗ ~B, B\n".into(), String::new()));
    let fragment = deduxit(&["seq", "fragment", "--file", "-"], "A & B |- 1");
    assert_eq!(fragment, (0, "MALL\n".into(), String::new()));
}

/// Returns the path of the file `name` in a directory of these tests
/// under the target's temporary directory, apart from the session test's,
/// which removes its own.
fn scratch(name: &str) -> std::path::PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-files");
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

/// PNG and PDF are drawn from the SVG, the derivation or with `--net` the
/// net, into a file whose extension names the format unless `--format`
/// does; the verdict goes to standard error. `--net` takes the drawn
/// formats and text only.
#[test]
fn binary_formats() {
    let (png, pdf) = (scratch("proof.png"), scratch("net.pdf"));
    let png_path = png.to_str().unwrap();
    let (status, out, err) = deduxit(&["prove", "linear", "-o", png_path, "A * B |- B * A"], "");
    assert_eq!((status, out.as_str()), (0, ""), "{err}");
    assert!(err.starts_with("provable"), "{err}");
    assert!(std::fs::read(&png).unwrap().starts_with(b"\x89PNG"));
    let pdf_path = pdf.to_str().unwrap();
    let (status, _, _) = deduxit(
        &["prove", "linear", "--net", "-o", pdf_path, "A * B |- B * A"],
        "",
    );
    assert_eq!(status, 0);
    assert!(std::fs::read(&pdf).unwrap().starts_with(b"%PDF-"));
    // `--format` wins over the extension.
    let (status, _, _) = deduxit(
        &[
            "prove", "linear", "--format", "text", "-o", png_path, "A |- A",
        ],
        "",
    );
    assert_eq!(status, 0);
    assert!(
        std::fs::read_to_string(&png)
            .unwrap()
            .starts_with("provable")
    );
    // An unprovable sequent leaves no derivation, so no file but JSON's,
    // and its verdict on standard error.
    for name in ["none.pdf", "none.svg", "none.tex", "none.json"] {
        let file = scratch(name);
        let (status, out, err) = deduxit(
            &["prove", "linear", "-o", file.to_str().unwrap(), "A |- B"],
            "",
        );
        assert_eq!((status, out.as_str()), (1, ""), "{name}");
        assert_eq!(file.exists(), name.ends_with(".json"), "{name}");
        assert_eq!(
            err.starts_with("unprovable"),
            !name.ends_with(".json"),
            "{name}"
        );
    }
    // A session writes its derivation so far, open goals included, in
    // the format its file's extension names.
    let part = scratch("part.pdf");
    let commands = format!("apply 0 1 -oL 0\nshow {}\nquit\n", part.to_str().unwrap());
    let (_, out, _) = deduxit(
        &[
            "interact",
            "linear",
            "--mode",
            "intuitionistic",
            "A, A -o B |- B",
        ],
        &commands,
    );
    assert!(out.contains("derivation so far written to"), "{out}");
    assert!(std::fs::read(&part).unwrap().starts_with(b"%PDF-2.0"));
    let (status, _, err) = deduxit(
        &["prove", "linear", "--net", "--format", "latex", "A |- A"],
        "",
    );
    assert_eq!(status, 2);
    assert!(
        err.contains("--net writes the formats text, json, svg, png and pdf"),
        "{err}"
    );
}

/// `--font` sets a drawing in one of the math fonts the command embeds:
/// the SVG asks for its family and is laid out in its advances, as
/// `--style svg.font=NAME` sets it, and the PNG is rendered with its file.
#[test]
fn fonts() {
    let svg = |args: &[&str]| {
        let (status, out, err) = deduxit(
            &[
                &["prove", "linear", "--format", "svg"],
                args,
                &["A * B |- B * A"],
            ]
            .concat(),
            "",
        );
        assert_eq!(status, 0, "{err}");
        out
    };
    let euler = svg(&[]);
    assert!(euler.contains("font-family=\"'Euler Math', 'Neo Euler', serif\""));
    assert_eq!(svg(&["--font", "euler"]), euler);
    for (name, family) in [
        ("stix-two", "'STIX Two Math', serif"),
        ("garamond", "'Garamond-Math', serif"),
        ("asana", "'Asana Math', serif"),
        ("new-computer-modern", "'NewComputerModernMath', serif"),
    ] {
        let set = svg(&["--font", name]);
        assert!(set.contains(&format!("font-family=\"{family}\"")), "{set}");
        assert_eq!(svg(&["--style", &format!("svg.font={name}")]), set);
        let laid = |text: &str| {
            let lines = text.lines().filter(|l| l.contains("textLength"));
            lines.map(str::to_owned).collect::<Vec<_>>()
        };
        assert_ne!(laid(&set), laid(&euler), "{name}");
    }
    let png = |args: &[&str]| {
        let file = scratch(&format!("font{}.png", args.len()));
        let path = file.to_str().unwrap();
        let (status, _, err) = deduxit(
            &[&["prove", "linear", "-o", path], args, &["A * B |- B * A"]].concat(),
            "",
        );
        assert_eq!(status, 0, "{err}");
        std::fs::read(&file).unwrap()
    };
    assert_ne!(png(&["--font", "stix-two"]), png(&[]));
    let (status, _, err) = deduxit(&["prove", "linear", "--font", "stix", "A |- A"], "");
    assert_eq!(status, 2, "{err}");
}

/// Every option of every format, set once with `--style KEY=VALUE` and
/// once from a `--style-file`, gives the same output, and one that differs
/// from the default's where the input shows the option.
#[test]
fn every_style_option() {
    let ill = ["--mode", "intuitionistic", "A, A -o B |- B"];
    // The arguments, the format's key, the option, its value, and whether
    // the input shows it. Open goals exist in a session only.
    let rows: &[(&[&str], &str, &str, &str, bool)] = &[
        (&ill, "text", "labels", "\"off\"", true),
        (&ill, "text", "bar", "\"=\"", true),
        (&["A * B |- A * B"], "text", "gap", "7", true),
        (&ill, "latex", "form", "\"standalone\"", true),
        (&ill, "latex", "labels", "\"off\"", true),
        (&ill, "latex", "align", "false", true),
        (&ill, "latex", "ebproof", "\"center=false\"", true),
        (
            &["--standalone", "--mode", "intuitionistic", "A |- A"],
            "latex",
            "preamble",
            "\"\\\\documentclass{article}\"",
            true,
        ),
        (&ill, "typst", "form", "\"standalone\"", true),
        (
            &ill,
            "typst",
            "labels",
            "{\"table\":{\"⊸L\":\"⊸_L\"}}",
            true,
        ),
        (
            &["--standalone", "A |- A"],
            "typst",
            "import",
            "\"#import \\\"x.typ\\\": *\"",
            true,
        ),
        (
            &["--standalone", "A |- A"],
            "typst",
            "page",
            "\"#set page(margin: 1cm)\"",
            true,
        ),
        (
            &ill,
            "svg",
            "font",
            "{\"family\":\"monospace\",\"advances\":{\"fixed\":600}}",
            true,
        ),
        (&ill, "svg", "font", "\"stix-two\"", true),
        (&ill, "typst", "layout", "\"deduxit\"", true),
        (
            &[
                "--style",
                "layout=deduxit",
                "--mode",
                "intuitionistic",
                "A, A -o B |- B",
            ],
            "typst",
            "premise_gap",
            "\"2em\"",
            true,
        ),
        (
            &[
                "--style",
                "layout=deduxit",
                "--mode",
                "intuitionistic",
                "A, A -o B |- B",
            ],
            "typst",
            "label_gap",
            "\"1em\"",
            true,
        ),
        (
            &[
                "--style",
                "layout=deduxit",
                "--mode",
                "intuitionistic",
                "A, A -o B |- B",
            ],
            "typst",
            "band",
            "\"2em\"",
            true,
        ),
        (
            &[
                "--style",
                "layout=deduxit",
                "--mode",
                "intuitionistic",
                "A, A -o B |- B",
            ],
            "typst",
            "stroke",
            "\"1pt\"",
            true,
        ),
        (&ill, "svg", "labels", "\"subscript\"", true),
        (&ill, "svg", "ids", "true", true),
        (&ill, "svg", "font_size", "20", true),
        (&ill, "svg", "label_size", "700", true),
        (&ill, "svg", "line_height", "1700", true),
        (&ill, "svg", "premise_gap", "2000", true),
        (
            &["--net", "A * B |- B * A"],
            "svg",
            "literal_gap",
            "1200",
            true,
        ),
        (&ill, "svg", "label_gap", "300", true),
        (&ill, "svg", "margin", "500", true),
        (&ill, "svg", "stroke_width", "60", true),
        (
            &["--net", "A * B |- B * A"],
            "svg",
            "link_height",
            "700",
            true,
        ),
        (
            &["--net", "A * B |- B * A"],
            "svg",
            "link_cap",
            "1000",
            true,
        ),
        (
            &["--net", "A * B |- B * A"],
            "svg",
            "node_radius",
            "400",
            true,
        ),
        (&ill, "svg", "text", "\"navy\"", true),
        (&ill, "svg", "line", "\"navy\"", true),
        (&["--net", "A * B |- B * A"], "svg", "par", "\"navy\"", true),
        (
            &["--net", "A * B |- B * A"],
            "svg",
            "link",
            "\"navy\"",
            true,
        ),
        // Only a structure that is no net shows the highlight.
        (
            &["--net", "A * B |- B * A"],
            "svg",
            "highlight",
            "\"navy\"",
            false,
        ),
        (&ill, "svg", "background", "\"white\"", true),
        // An intuitionistic net is drawn essential whatever the key says,
        // a classical one with a reading by the key.
        (
            &["--net", "A -o B, B -o C |- A -o C"],
            "svg",
            "essential",
            "true",
            true,
        ),
        (
            &[
                "--style",
                "svg.essential=true",
                "--net",
                "--mode",
                "intuitionistic",
                "A -o B, B -o C |- A -o C",
            ],
            "svg",
            "input",
            "\"navy\"",
            true,
        ),
        (
            &[
                "--style",
                "svg.essential=true",
                "--net",
                "--mode",
                "intuitionistic",
                "A -o B, B -o C |- A -o C",
            ],
            "svg",
            "dominator",
            "\"navy\"",
            true,
        ),
        (
            &["--net", "A * B |- B * A"],
            "svg",
            "net",
            "\"compact\"",
            true,
        ),
        (
            &["--net", "A * B |- B * A"],
            "svg",
            "net_look",
            "{\"premises\":\"plain\"}",
            true,
        ),
        (
            &["--net", "!a |- (a * a) * !a"],
            "svg",
            "net_look",
            "{\"why_not\":\"rules\"}",
            true,
        ),
        (
            &["--net", "!a |- (a * a) * !a"],
            "svg",
            "net_look",
            "\"textbook\"",
            true,
        ),
        (&ill, "png", "scale", "1", true),
        (&ill, "png", "pixels", "100", true),
        (&ill, "png", "memory", "1000", true),
        (&ill, "pdf", "memory", "1000", true),
        (&ill, "pdf", "embed_text", "false", true),
        (&ill, "pdf", "compatible", "true", true),
        (&ill, "pdf", "accessible", "true", true),
        (&ill, "pdf", "title", "\"A proof\"", true),
        (&ill, "pdf", "language", "\"de\"", true),
        (
            &ill,
            "pdf",
            "date",
            "{\"year\":2027,\"month\":1,\"day\":2,\"hour\":3,\"minute\":4,\"second\":5}",
            true,
        ),
        (&ill, "svg", "description", "false", true),
        (&["A |- A"], "rocq", "form", "\"standalone\"", true),
        (&["A |- A"], "rocq", "lemma", "\"identity\"", true),
        (&["A |- A"], "rocq", "kernel", "\"deduxit\"", true),
        (
            &["--standalone", "A |- A"],
            "rocq",
            "prelude",
            "\"Require Import x.\"",
            true,
        ),
    ];
    let run = |args: &[&str], format: &str, style: &[&str]| {
        let out = scratch(&format!("styled.{format}"));
        let _ = std::fs::remove_file(&out);
        let format = if format == "text" { "text" } else { format };
        let all = [
            &[
                "prove",
                "linear",
                "--format",
                format,
                "-o",
                out.to_str().unwrap(),
            ],
            style,
            args,
        ]
        .concat();
        let (status, _, err) = deduxit(&all, "");
        (
            status,
            std::fs::read(&out).unwrap_or_else(|_| err.into_bytes()),
        )
    };
    for (args, format, key, value, shows) in rows {
        let file = scratch("style.json");
        std::fs::write(&file, format!("{{\"{format}\":{{\"{key}\":{value}}}}}")).unwrap();
        let plain: String = match serde_json::from_str::<serde_json::Value>(value).unwrap() {
            serde_json::Value::String(text) => text,
            other => other.to_string(),
        };
        let flag = format!("{key}={plain}");
        let by_flag = run(args, format, &["--style", &flag]);
        let by_file = run(args, format, &["--style-file", file.to_str().unwrap()]);
        let default = run(args, format, &[]);
        assert_eq!(by_flag, by_file, "{format}.{key}");
        assert_eq!(by_flag != default, *shows, "{format}.{key}");
    }
    // In a session the key names its format, and the open goal's shape
    // is an option of every drawn format.
    for (format, show) in [
        ("text", "show"),
        ("latex", "show --latex"),
        ("typst", "show --typst"),
        ("svg", "show --svg"),
    ] {
        let commands = format!("apply 0 1 -oL 0\n{show}\nquit\n");
        let flag = format!("{format}.open=dashed");
        let file = scratch("open.json");
        std::fs::write(&file, format!("{{\"{format}\":{{\"open\":\"dashed\"}}}}")).unwrap();
        let session = |style: &[&str]| {
            let args = [
                &["interact", "linear", "--mode", "intuitionistic"],
                style,
                &["A, A -o B |- B"],
            ]
            .concat();
            deduxit(&args, &commands).1
        };
        let by_flag = session(&["--style", &flag]);
        assert_eq!(
            by_flag,
            session(&["--style-file", file.to_str().unwrap()]),
            "{format}"
        );
        assert_ne!(by_flag, session(&[]), "{format}");
    }
    let (status, _, err) = deduxit(
        &["interact", "linear", "--style", "labels=off", "A |- A"],
        "quit\n",
    );
    assert_eq!(status, 2);
    assert!(err.contains("name the format"), "{err}");
}

/// `--abbreviate` cuts the sequent of `check`'s verdict line and names its
/// formulas, `--quiet` included; `--no-verdict` leaves the line out.
#[test]
fn verdict_lines() {
    let (_, json, _) = deduxit(
        &[
            "prove",
            "linear",
            "--format",
            "json",
            "A, B, C |- A * B * C",
        ],
        "",
    );
    let (status, out, _) = deduxit(&["check", "--quiet", "--abbreviate", "8"], &json);
    assert_eq!(status, 0);
    assert_eq!(out, "valid proof of ⊢ ~A, ~B… (4 formulas) (classical)\n");
    let (status, out, _) = deduxit(
        &[
            "prove",
            "linear",
            "--format",
            "latex",
            "--no-verdict",
            "A |- A",
        ],
        "",
    );
    assert_eq!(status, 0);
    assert!(out.starts_with("\\begin{prooftree}\n"), "{out}");
}

/// `--compact` draws a run of weakenings as one starred inference, and
/// never in a certificate of either kernel.
#[test]
fn compact_runs() {
    let input = "!A, !B, !C |- 1";
    let (status, out, _) = deduxit(
        &[
            "prove",
            "linear",
            "--mode",
            "intuitionistic",
            "--compact",
            "always",
            input,
        ],
        "",
    );
    assert_eq!(status, 0);
    assert!(out.contains("!w*"), "{out}");
    let (_, out, _) = deduxit(
        &[
            "prove",
            "linear",
            "--mode",
            "intuitionistic",
            "--compact",
            "never",
            input,
        ],
        "",
    );
    assert!(!out.contains('*'), "{out}");
    let rocq = [
        "prove",
        "linear",
        "--mode",
        "intuitionistic",
        "--compact",
        "always",
        "--format",
        "rocq",
    ];
    let (status, out, _) = deduxit(&[&rocq[..], &["--kernel", "nanoyalla", input]].concat(), "");
    assert_eq!(status, 0);
    assert!(out.contains("wk_r_ext"), "{out}");
    // deduxit's library, the mode's kernel, has a term per weakening.
    let (status, out, _) = deduxit(&[&rocq[..], &[input]].concat(), "");
    assert_eq!(status, 0);
    assert_eq!(out.matches("(IWk ").count(), 3, "{out}");
}

/// A batch walks a directory in sorted order, links followed without
/// loops, for the files its format takes; reads a NUL-separated list and
/// problem lines; answers one line per entry in order, a malformed or
/// missing entry being that entry's error; ends with the worst status;
/// and answers the same in a child per entry.
#[test]
fn batch_inputs_and_exit_status() {
    let dir = scratch("batch");
    std::fs::create_dir_all(dir.join("b")).unwrap();
    std::fs::write(
        dir.join("b/x.p"),
        "fof(a, axiom, a).\nfof(c, conjecture, a).\n",
    )
    .unwrap();
    let (_, json, _) = deduxit(&["seq", "json", "linear", "A |- B"], "");
    std::fs::write(dir.join("a.json"), json).unwrap();
    std::fs::write(dir.join("c.txt"), "not read").unwrap();
    #[cfg(unix)]
    let _ = std::os::unix::fs::symlink("..", dir.join("b/up"));
    let d = dir.display();
    let (status, out, _) = deduxit(&["prove", "linear", "--file", &dir.to_string_lossy()], "");
    assert_eq!(
        out,
        format!(
            "{d}/a.json: unprovable (MLL, classical, focus engine): A on the left has no A on \
             the right to meet in an axiom\n\
             {d}/b/x.p: provable (MLL, classical, focus engine)\n"
        )
    );
    assert_eq!(status, 1);
    let list = format!("{d}/b/x.p\0{d}/missing.p\0");
    let (status, out, _) = deduxit(
        &["prove", "linear", "--files-from", "-", "--null", "-q"],
        &list,
    );
    assert!(out.starts_with(&format!("{d}/b/x.p: provable")), "{out}");
    assert!(
        out.contains(&format!("{d}/missing.p: error: cannot read")),
        "{out}"
    );
    assert_eq!(status, 2);
    let problems = "one; intuitionistic; -; -; A, A -o B |- B\ntwo; nonsense; -; -; A |- A\n";
    for isolate in [&[][..], &["--isolate"]] {
        let args = [
            &["prove", "linear", "--input-format", "problems"][..],
            isolate,
        ]
        .concat();
        let (status, out, _) = deduxit(&args, problems);
        assert_eq!(
            out,
            "one: provable (IMLL, intuitionistic, two-sided engine)\ntwo: error: unknown mode \
             `nonsense`: classical, affine, mix, affine-mix, intuitionistic, \
             intuitionistic-affine, cyclic, lambek or lambek-star\n"
        );
        assert_eq!(status, 2);
    }
}

/// A child of `--isolate` decides the entry it is given, however the
/// command's flags are spelt: `-qf DIR` bundles the batch's input with
/// another flag.
#[test]
fn isolated_entries_with_bundled_flags() {
    let dir = scratch("bundled");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.txt"), "A |- A").unwrap();
    std::fs::write(dir.join("b.txt"), "A |- A * A").unwrap();
    let d = dir.to_string_lossy();
    let common = ["prove", "linear", "--deterministic", "--workers", "1"];
    let flags = ["--input-format", "text", "-qf", &d];
    let (status, out, _) = deduxit(&[&common[..], &flags].concat(), "");
    let isolated = deduxit(&[&common[..], &["--isolate"], &flags].concat(), "");
    assert_eq!((isolated.0, &isolated.1), (status, &out));
    assert_eq!(status, 1);
    assert!(out.contains(&format!("{d}/b.txt: unprovable")), "{out}");
}

/// `--prelude` goes into a standalone certificate, and is refused where
/// it would do nothing.
#[test]
fn a_prelude_needs_a_standalone_certificate() {
    let prelude = [
        "prove",
        "linear",
        "--format",
        "rocq",
        "--prelude",
        "(* mine *)",
    ];
    let (status, out, err) = deduxit(&[&prelude[..], &["A |- A"]].concat(), "");
    assert_eq!((status, out.as_str()), (2, ""));
    assert!(
        err.contains("--prelude goes into a standalone certificate"),
        "{err}"
    );
    let (status, out, _) = deduxit(&[&prelude[..], &["--standalone", "A |- A"]].concat(), "");
    assert_eq!(status, 0);
    assert!(out.contains("(* mine *)"), "{out}");
}

/// An entry whose name starts with `-` gets its verdict under
/// `--isolate` too: the child reads the name as a value, not a flag.
#[test]
fn isolated_entries_named_like_flags() {
    let common = [
        "prove",
        "linear",
        "--deterministic",
        "--workers",
        "1",
        "--input-format",
        "lines",
    ];
    let input = "-x: A |- A\n--y: A |- B\n";
    let (status, out, _) = deduxit(&common, input);
    let isolated = deduxit(&[&common[..], &["--isolate"]].concat(), input);
    assert_eq!((isolated.0, &isolated.1), (status, &out));
    assert_eq!(status, 1);
    assert!(out.starts_with("-x: provable"), "{out}");
    assert!(out.contains("--y: unprovable"), "{out}");
}

/// A sequent typed as the argument is refused beside a batch's input,
/// which would otherwise decide its own entries, or none, and leave the
/// typed sequent unanswered.
#[test]
fn a_typed_sequent_is_no_batch_entry() {
    let list = scratch("typed.list");
    std::fs::write(&list, "").unwrap();
    for batch in [
        &["--input-format", "lines"][..],
        &["--files-from", &list.to_string_lossy()],
    ] {
        let (status, out, err) = deduxit(&[&["prove", "linear", "A |- B"][..], batch].concat(), "");
        assert_eq!((status, out.as_str()), (2, ""), "{batch:?}");
        assert!(err.contains("not read in a batch"), "{err}");
    }
}

/// A batch that holds no entry is an error, not a batch of verdicts all
/// proved: a directory of files its format does not take, an input of
/// comments.
#[test]
fn an_empty_batch_is_an_error() {
    let dir = scratch("none");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("c.txt"), "A |- A").unwrap();
    for (args, input) in [
        (
            &["prove", "linear", "--file", &dir.to_string_lossy()][..],
            "",
        ),
        (
            &["prove", "linear", "--input-format", "lines"],
            "# a comment\n\n",
        ),
    ] {
        let (status, out, err) = deduxit(args, input);
        assert_eq!((status, out.as_str()), (2, ""), "{args:?}");
        assert!(err.contains("the batch holds no sequent"), "{err}");
    }
}

/// An interrupted batch is unknown at best, whatever it decided before:
/// the interrupt ends its input, whose rest is never answered.
#[cfg(unix)]
#[test]
fn an_interrupted_batch_is_unknown() {
    use std::io::{BufRead, BufReader};
    let mut child = Command::new(env!("CARGO_BIN_EXE_deduxit"))
        .args(["prove", "linear", "--input-format", "lines"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(b"a: A |- A\n").unwrap();
    let mut line = String::new();
    BufReader::new(child.stdout.as_mut().unwrap())
        .read_line(&mut line)
        .unwrap();
    assert!(line.starts_with("a: provable"), "{line}");
    let pid = child.id().to_string();
    assert!(
        Command::new("kill")
            .args(["-INT", &pid])
            .status()
            .unwrap()
            .success()
    );
    // The handler sets the flag on a thread of its own; the end of the
    // input then finds it set.
    std::thread::sleep(std::time::Duration::from_millis(300));
    drop(stdin);
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&out.stderr).contains("interrupted"));
}

/// `load` resumes a session of the same sequent and mode only: the exit
/// status answers for the session's own question.
#[test]
fn load_keeps_the_question() {
    let saved = scratch("affine-session.json");
    let saved = saved.to_str().unwrap();
    let finished = format!("close\nsave {saved}\n");
    let (status, _, _) = deduxit(
        &["interact", "linear", "--mode", "affine", "a, b |- a"],
        &finished,
    );
    assert_eq!(status, 0);
    let load = format!("load {saved}\n");
    let (status, _, _) = deduxit(
        &["interact", "linear", "--mode", "affine", "a, b |- a"],
        &load,
    );
    assert_eq!(status, 0);
    for (args, why) in [
        (
            &["interact", "linear", "|- 1, 1"][..],
            "a session of another sequent",
        ),
        (
            &["interact", "linear", "a, b |- a"],
            "in classical affine mode, this one is in classical",
        ),
    ] {
        let (status, out, _) = deduxit(args, &load);
        assert_eq!(status, 1, "{args:?}");
        assert!(out.starts_with("error: ") && out.contains(why), "{out}");
    }
}

/// A `.spec` file is a coverability question, decided in affine mode
/// without `--affine`, alone and in a batch: here a marking covers the
/// target that no marking reaches exactly.
#[test]
fn a_spec_file_is_affine() {
    let dir = scratch("cover");
    std::fs::create_dir_all(&dir).unwrap();
    let spec = dir.join("cov.spec");
    std::fs::write(
        &spec,
        "vars x y\nrules\n  x >= 1 -> x' = x - 1, y' = y + 1;\ninit x = 2\ntarget y >= 1\n",
    )
    .unwrap();
    let (status, out, _) = deduxit(
        &["prove", "linear", "-q", "--file", spec.to_str().unwrap()],
        "",
    );
    assert_eq!(
        (status, out.as_str()),
        (0, "provable (MELL, classical affine, horn engine)\n")
    );
    let (status, out, _) = deduxit(
        &[
            "prove",
            "linear",
            "-q",
            "--file",
            dir.to_str().unwrap(),
            "--input-format",
            "spec",
        ],
        "",
    );
    assert_eq!(status, 0, "{out}");
    assert!(
        out.ends_with("cov.spec: provable (MELL, classical affine, horn engine)\n"),
        "{out}"
    );
}

/// A JSON Lines record is read key by key: a line with a record's keys
/// and no `sequent`, a key written twice and a sequent with a key written
/// twice are that line's errors, never a sequent read in another mode.
#[test]
fn json_lines_records_are_whole() {
    let lines = r#"{"name":"flat","mode":"affine","terms":[{"D":0},{"D":1},{"V":0}],"roots":[0,1,2],"atoms":["A","B"]}
{"name":"rec","mode":"affine","sequent":{"terms":[{"D":0},{"D":1},{"V":0}],"roots":[0,1,2],"atoms":["A","B"]}}
{"name":"dup","mode":"affine","mode":"classical","sequent":"A, B |- A"}
{"name":"ids","sequent":{"terms":[{"D":0},{"V":0}],"roots":[0,1],"roots":[1],"atoms":["A"]}}
"#;
    let (status, out, _) = deduxit(
        &[
            "prove",
            "linear",
            "--deterministic",
            "--input-format",
            "jsonl",
        ],
        lines,
    );
    let out: Vec<&str> = out.lines().collect();
    assert_eq!(status, 2);
    assert_eq!(out.len(), 4, "{out:?}");
    assert!(
        out[0].starts_with("-:1: error: a record's keys are"),
        "{}",
        out[0]
    );
    assert_eq!(
        out[1],
        "rec: provable (MLL, classical affine, focus engine)"
    );
    assert_eq!(out[2], "-:3: error: the record names `mode` twice");
    assert!(
        out[3].starts_with("ids: error: not a sequent in JSON: duplicate field"),
        "{}",
        out[3]
    );
}

/// A line named `/` or `.` is named by its place, so that its file lies
/// inside `--output DIR`, never beside it.
#[test]
fn every_entry_file_lies_inside_the_directory() {
    let dir = scratch("inside");
    std::fs::create_dir_all(&dir).unwrap();
    let out = dir.join("out");
    let args = [
        "prove",
        "linear",
        "--input-format",
        "lines",
        "--format",
        "json",
        "--output",
    ];
    let (status, lines, _) = deduxit(
        &[&args[..], &[out.to_str().unwrap()]].concat(),
        "/: A |- A\n.: A |- A\n",
    );
    assert_eq!(status, 0);
    assert!(
        lines.starts_with("-:1: provable") && lines.contains("\n-:2: provable"),
        "{lines}"
    );
    assert!(!dir.join("out.json").exists());
    assert!(out.join("-:1.json").is_file() && out.join("-:2.json").is_file());
}

/// A PNG's drawing is held as SVG text only within the memory bound: past
/// it the drawing is left out with a line that names the flag, before the
/// render's estimate is asked.
#[test]
fn a_drawing_is_held_within_the_memory_bound() {
    let atoms: Vec<String> = (0..60).map(|i| format!("a{i}")).collect();
    let sequent = format!("{} |- {}", atoms.join(", "), atoms.join(" * "));
    let png = scratch("held").with_extension("png");
    let (status, _, err) = deduxit(
        &[
            "prove",
            "linear",
            "--deterministic",
            "--memory-limit",
            "256KiB",
            "--output",
            png.to_str().unwrap(),
            &sequent,
        ],
        "",
    );
    assert!(
        status == 0
            && err.contains("its SVG passes the memory limit of 256.0 KiB")
            && !png.exists(),
        "{err}"
    );
}

/// A reader that closes standard output keeps the verdict's exit status:
/// what is written after is dropped, where it once ended in an error, exit
/// status 2.
#[test]
fn a_closed_pipe_keeps_the_verdict() {
    for (sequent, status) in [("|- a * b * c * d * e, ~a, ~b, ~c, ~d, ~e", 0), ("|- a", 1)] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_deduxit"))
            .args(["prove", "linear", "--tree", "always", sequent])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        drop(child.stdout.take());
        let out = child.wait_with_output().unwrap();
        assert_eq!(
            out.status.code(),
            Some(status),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

/// `check` gives up at its limits with an unknown verdict, exit status 3,
/// which its JSON says too, its time limit counting the read; an
/// unprovable outcome's refutation is checked with a proof's exit
/// statuses in the mode its file states, and an outcome that holds
/// neither is refused with what it is; an invalid proof is `invalid` in JSON with the error.
#[test]
fn check_s_verdicts() {
    let (_, proof, _) = deduxit(
        &[
            "prove",
            "linear",
            "--format",
            "json",
            "a * b, c * d |- (a * b) * (c * d)",
        ],
        "",
    );
    let (status, out, _) = deduxit(&["check", "--work-limit", "2"], &proof);
    assert!(
        status == 3 && out.starts_with("unknown: the proof of") && out.contains("--work-limit"),
        "{out}"
    );
    let (status, out, _) = deduxit(&["check", "--work-limit", "2", "--format", "json"], &proof);
    let checked: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!((status, &checked["verdict"]), (3, &"unknown".into()));
    assert_eq!(checked["error"]["code"], "work_limit");
    // The time limit counts from the start: the proof is read within it.
    let (status, out, _) = deduxit(&["check", "--timeout", "0ms", "--format", "json"], &proof);
    let checked: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!((status, &checked["verdict"]), (3, &"unknown".into()));
    assert!(
        checked["message"]
            .as_str()
            .unwrap()
            .contains("was reached while the proof was read"),
        "{out}"
    );
    let (_, classical, _) = deduxit(&["prove", "linear", "--format", "json", "|- a, ~a"], "");
    let classical = without_mode(&classical);
    let (status, out, _) = deduxit(
        &["check", "--mode", "intuitionistic", "--format", "json"],
        &classical,
    );
    let checked: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!((status, &checked["verdict"]), (1, &"invalid".into()));
    // An unprovable outcome's refutation is checked: it holds, or it is
    // invalid; an exhausted search has no check.
    let (_, outcome, _) = deduxit(&["prove", "linear", "--format", "json", "a |- b"], "");
    let (status, out, _) = deduxit(&["check"], &outcome);
    assert_eq!(
        (status, out.as_str()),
        (
            0,
            "valid refutation of a ⊢ b (classical): a on the left has no a on the right to \
             meet in an axiom\n"
        )
    );
    let wrong = outcome.replace(r#""least":-1,"most":-1"#, r#""least":-1,"most":0"#);
    assert_ne!(wrong, outcome);
    let (status, out, _) = deduxit(&["check", "--format", "json"], &wrong);
    let checked: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!((status, &checked["verdict"]), (1, &"invalid".into()));
    assert_eq!(checked["error"]["code"], "invalid_refutation");
    // In the file's mode: a flag that names another is an error.
    let (status, _, err) = deduxit(&["check", "--mode", "intuitionistic"], &outcome);
    assert_eq!(
        (status, err.as_str()),
        (
            2,
            "error: the refutation is of classical and the flags ask for intuitionistic: pass the \
             flags it was found with, or none\n"
        )
    );
    let (_, exhausted, _) = deduxit(
        &["prove", "linear", "--format", "json", "A & B |- A * B"],
        "",
    );
    let (status, out, _) = deduxit(&["check", "--format", "json"], &exhausted);
    let checked: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(
        (status, &checked["error"]["code"]),
        (3, &"uncertified".into())
    );
    let (_, unknown, _) = deduxit(
        &[
            "prove",
            "linear",
            "--format",
            "json",
            "--work-limit",
            "1",
            "A * B |- B * A",
        ],
        "",
    );
    let (status, _, err) = deduxit(&["check"], &unknown);
    assert_eq!(
        (status, err.as_str()),
        (
            2,
            "error: the file is the outcome of a sequent the search found unknown: it holds \
             no proof to check\n"
        )
    );
}

/// Every JSON Lines record of a batch has a name and a verdict: an entry
/// that could not be read is `error` with the error's message (and the
/// library's error where the error is the library's), one the batch's
/// time limit stopped is `unknown`; in text a name's control characters
/// and reordering marks are escaped, so it cannot read as another
/// entry's line; and two entries
/// of one file name in `--output DIR` are refused, the second an error.
#[test]
fn a_batch_s_records_names_and_files() {
    let (status, lines, _) = deduxit(
        &[
            "prove",
            "linear",
            "--input-format",
            "jsonl",
            "--format",
            "json",
        ],
        "{\"name\": \"bad\", \"sequent\": \"A |-|- B\"}\n\
         {\"name\": \"big\", \"sequent\": {\"terms\": [{\"V\": 0}], \"roots\": [0, 0, 0], \"var_dict\": [\"a\"]}}\n",
    );
    assert_eq!(status, 2);
    let records: Vec<serde_json::Value> = lines
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(records.len(), 2, "{lines}");
    for record in &records {
        assert_eq!(record["verdict"], "error", "{record}");
        assert!(record["message"].is_string(), "{record}");
    }
    // The parse error is the command's line with a caret, and the
    // library's error object beside it.
    assert_eq!(records[0]["error"]["code"], "parse", "{}", records[0]);
    let (status, lines, _) = deduxit(
        &[
            "prove",
            "linear",
            "--input-format",
            "lines",
            "--format",
            "json",
            "--batch-timeout",
            "0ms",
        ],
        "a: A |- A\n",
    );
    let record: serde_json::Value = serde_json::from_str(lines.trim()).unwrap();
    assert_eq!((status, &record["verdict"]), (3, &"unknown".into()));
    let (_, lines, _) = deduxit(
        &["prove", "linear", "--input-format", "jsonl"],
        "{\"name\": \"x\\ny: proved\", \"sequent\": \"A |- A\"}\n",
    );
    assert!(lines.starts_with("x\\ny: proved: provable"), "{lines}");
    // A line past the memory limit is an error of its own, skipped without
    // being held, and a line that is no UTF-8 too; the batch goes on.
    let long = format!("a: A |- A\nb: {}A |- A\nc: A |- A\n", "A * ".repeat(600));
    let (status, lines, _) = deduxit(
        &[
            "prove",
            "linear",
            "--input-format",
            "lines",
            "--memory-limit",
            "2KiB",
        ],
        &long,
    );
    assert_eq!(status, 2);
    assert_eq!(
        lines.lines().collect::<Vec<_>>(),
        [
            "a: provable (MLL, classical, focus engine)",
            "-:2: error: the line is longer than the memory limit of 2.0 KiB; raise it with \
             --memory-limit SIZE",
            "c: provable (MLL, classical, focus engine)",
        ]
    );
    // A mark that reorders the text after it is escaped too.
    let (_, lines, _) = deduxit(
        &["prove", "linear", "--input-format", "jsonl"],
        "{\"name\": \"a\\u202eb\", \"sequent\": \"A |- A\"}\n",
    );
    assert!(lines.starts_with("a\\u{202e}b: provable"), "{lines}");
    let dir = scratch("collide");
    let (status, lines, _) = deduxit(
        &[
            "prove",
            "linear",
            "--input-format",
            "lines",
            "--format",
            "json",
            "--output",
            dir.to_str().unwrap(),
        ],
        "x: A |- A\nx: B |- B\n",
    );
    assert_eq!(status, 2);
    assert!(
        lines.starts_with("x: provable") && lines.contains("\nx: error: its file"),
        "{lines}"
    );
}

/// `--logic` decides ordinary logic, intuitionistic and minimal logic by
/// the SAT solver and through the translation `--translation` or
/// `--method embedding` names: the exit statuses are the verdicts', the derivation
/// is read back as LK or LJ, `--linear` shows the image's proof instead,
/// a `.p` file is a TPTP problem, `seq print` prints the image, and the
/// linear connectives, a translation into the wrong logic, LJT for
/// classical logic and LJT beside a translation are refused, and `check`
/// says that it does not read LJT's outcome.
#[test]
fn ordinary_logic() {
    let decide = |args: &[&str]| {
        let mut all = vec!["prove", "ordinary", "--deterministic", "--copies", "6"];
        all.extend(args);
        deduxit(&all, "")
    };
    let (status, out, _) = decide(&["--logic", "classical", "~~a -> a"]);
    assert_eq!(status, 0);
    assert!(out.starts_with("valid (classical logic by the affine translation into affine MALL"));
    assert!(out.contains("¬R") && out.contains("→R"), "{out}");
    let (status, out, _) = decide(&["--logic", "intuitionistic", "~~a -> a"]);
    assert_eq!(status, 1);
    assert!(
        out.starts_with("not valid (intuitionistic logic by the SAT solver)"),
        "{out}"
    );
    let (status, out, _) = decide(&[
        "--logic",
        "intuitionistic",
        "--method",
        "embedding",
        "~~a -> a",
    ]);
    assert_eq!(status, 1);
    assert!(out.starts_with("not valid (intuitionistic logic by the cbn translation into ILL"));
    // `check` reads the ordinary outcome: it checks the derivation by the
    // rules of LJ, and a "not valid" of the SAT solver holds no refutation.
    let (_, json, _) = decide(&["--logic", "intuitionistic", "--format", "json", "a |- a"]);
    let (status, out, _) = deduxit(&["check", "-q"], &json);
    assert_eq!(status, 0);
    assert_eq!(
        out,
        "valid derivation in LJ of a ⊢ a (intuitionistic logic)\n"
    );
    let (_, json, _) = decide(&["--logic", "intuitionistic", "--format", "json", "a |- b"]);
    let (status, out, _) = deduxit(&["check"], &json);
    assert_eq!(status, 0);
    assert!(
        out.starts_with("valid refutation of a ⊢ b (intuitionistic logic): a Kripke model"),
        "{out}"
    );
    let (_, json, _) = decide(&[
        "--logic",
        "intuitionistic",
        "--method",
        "ljt",
        "--format",
        "json",
        "a |- b",
    ]);
    let (status, out, _) = deduxit(&["check"], &json);
    assert_eq!(status, 3);
    assert!(out.contains("holds no refutation to check"), "{out}");
    // The classical default's refutation by exhaustion names no atoms: the
    // SAT solver's model follows it.
    let (status, out, _) = decide(&["--logic", "classical", "--classical-work", "0", "a |- b"]);
    assert_eq!(status, 1);
    assert!(
        out.ends_with("the search was exhaustive\nworld 0 (the model's world): forces a\n"),
        "{out}"
    );
    // By default the SAT solver gives way to the embedding where a bound
    // stops it, and the line says so; the bound on a drawing stops no
    // derivation that is built.
    let (status, out, _) = decide(&[
        "--logic",
        "intuitionistic",
        "--work-limit",
        "6",
        "-q",
        "a -> b, b -> c |- a -> c",
    ]);
    assert_eq!(status, 3);
    assert!(
        out.starts_with("unknown (intuitionistic logic by the cbn")
            && out.contains("the SAT solver gave no verdict"),
        "{out}"
    );
    // A bound that ends the read-back or the check after the search
    // decided leaves an unknown, its outcome written as any other's.
    let (status, out, _) = decide(&[
        "--logic",
        "intuitionistic",
        "--method",
        "sat",
        "--work-limit",
        "5",
        "--format",
        "json",
        "a -> b, b -> c |- a -> c",
    ]);
    assert_eq!(status, 3, "{out}");
    let outcome: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(outcome["verdict"], "unknown", "{out}");
    assert_eq!(outcome["reason"]["kind"], "work_limit", "{out}");
    assert_eq!(outcome["search"]["statistics"]["calls"], 3, "{out}");
    let (status, out, err) = decide(&[
        "--logic",
        "intuitionistic",
        "--derivation-limit",
        "100",
        "a |- a",
    ]);
    assert_eq!(status, 0);
    assert!(
        out.starts_with("valid (intuitionistic logic by the SAT solver)"),
        "{out}"
    );
    assert!(err.contains("drawn, over the limit of 100 B"), "{err}");
    let (status, out, _) = decide(&["--logic", "minimal", "--stats", "a, a -> b |- b"]);
    assert_eq!(status, 0);
    assert!(
        out.starts_with("valid (minimal logic by the SAT solver)")
            && out.contains("derivation by LJT: "),
        "{out}"
    );
    let (status, _, _) = decide(&["--logic", "intuitionistic", "--quiet", "a |- b"]);
    assert_eq!(status, 1);
    let (status, out, _) = decide(&[
        "--logic",
        "minimal",
        "--translation",
        "cbv",
        "a, a -> b |- b",
    ]);
    assert_eq!(status, 0);
    assert!(out.contains("→L") && out.contains("a, a → b ⊢ b"), "{out}");
    let (_, out, _) = decide(&["--logic", "intuitionistic", "--image", "a, a -> b |- b"]);
    assert!(out.contains("⊸L") && !out.contains("→L"), "{out}");

    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-ordinary");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("SYN.p");
    std::fs::write(
        &file,
        "fof(a, axiom, p => q).\nfof(c, conjecture, ~q => ~p).\n",
    )
    .unwrap();
    let (status, _, _) = decide(&[
        "--logic",
        "intuitionistic",
        "--quiet",
        "--file",
        file.to_str().unwrap(),
    ]);
    assert_eq!(status, 0);
    std::fs::remove_dir_all(&dir).unwrap();

    let (status, out, _) = deduxit(
        &[
            "seq",
            "print",
            "ordinary",
            "--image",
            "--logic",
            "intuitionistic",
            "a -> b |- b",
        ],
        "",
    );
    assert_eq!((status, out.trim_end()), (0, "!(!a ⊸ b) ⊢ b"));
    for refused in [
        &["--logic", "classical", "a & b"][..],
        &["--logic", "classical", "--translation", "cbn", "a"],
        &["--logic", "intuitionistic", "|- a, b"],
        &["--logic", "intuitionistic", "--mode", "intuitionistic", "a"],
        &["--logic", "classical", "--method", "ljt", "a -> a"],
        &[
            "--logic",
            "minimal",
            "--method",
            "ljt",
            "--translation",
            "cbn",
            "a",
        ],
        &["--logic", "minimal", "--method", "ljt", "--image", "a"],
    ] {
        assert_eq!(decide(refused).0, 2, "{refused:?}");
    }
}

/// The search's flags change what they say: `--memo-limit 0` switches the
/// memo off and 1 holds one entry, `--deterministic` wins over `--jobs`,
/// and `--no-check` is taken with the verdict unchanged.
#[test]
fn search_flags() {
    let sequent = "!(a*a -o b), !(b*b -o c), !(c*c -o d), a,a,a,a,a,a,a,a |- d";
    let stats = |extra: &[&str]| {
        let args = [
            &[
                "prove",
                "linear",
                "-q",
                "--deterministic",
                "--stats",
                "--engine",
                "focus",
            ],
            extra,
            &[sequent],
        ]
        .concat();
        let (status, out, _) = deduxit(&args, "");
        assert_eq!(status, 0, "{out}");
        timeless(&out)
    };
    let memo = |out: &str| -> u64 {
        let line = out
            .lines()
            .find(|l| l.starts_with("memo entries at most: "))
            .unwrap();
        line["memo entries at most: ".len()..].parse().unwrap()
    };
    let default = stats(&[]);
    assert!(memo(&default) > 1, "{default}");
    assert_eq!(memo(&stats(&["--memo-limit", "0"])), 0);
    assert_eq!(memo(&stats(&["--memo-limit", "1"])), 1);
    assert_eq!(stats(&["--jobs", "8"]), default);
    assert_eq!(stats(&["--no-check"]), default);
    // The outcome says whether its proof was checked.
    for (flags, checked) in [
        (&["--format", "json"][..], true),
        (&["--format", "json", "--no-check"], false),
    ] {
        let (_, json, _) = deduxit(&[&["prove", "linear"], flags, &["A |- A"]].concat(), "");
        let outcome: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(outcome["checked"], checked, "{flags:?}");
    }
}

/// Ctrl-C stops a single call's search with an unknown verdict, exit
/// status 3, and says so; in a batch it stops the entry searched and ends
/// the input, an entry read but not begun saying it was not searched.
#[test]
fn interrupt() {
    use std::io::{BufRead, BufReader};
    let literals: Vec<String> = (0..40).map(|i| format!("x{i}")).collect();
    let hard = format!(
        "|- p * q, 0 * (~p par ~p), 0 * (~q par ~q), {}",
        literals.join(", ")
    );
    let interrupt = |child: &std::process::Child| {
        std::thread::sleep(std::time::Duration::from_millis(300));
        let pid = child.id().to_string();
        assert!(
            Command::new("kill")
                .args(["-INT", &pid])
                .status()
                .unwrap()
                .success()
        );
    };
    let child = Command::new(env!("CARGO_BIN_EXE_deduxit"))
        .args([
            "prove",
            "linear",
            "--mode",
            "affine",
            "--timeout",
            "none",
            "--deterministic",
            &hard,
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    interrupt(&child);
    let out = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(3), "{stdout}");
    assert!(
        stdout.starts_with("unknown (") && stdout.contains("interrupted after"),
        "{stdout}"
    );
    let mut child = Command::new(env!("CARGO_BIN_EXE_deduxit"))
        .args([
            "prove",
            "linear",
            "--mode",
            "affine",
            "--input-format",
            "lines",
            "--workers",
            "1",
            "--timeout",
            "none",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    writeln!(stdin, "hard: {hard}\nnext: A |- A").unwrap();
    drop(stdin);
    interrupt(&child);
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let first = lines.next().unwrap().unwrap();
    assert!(
        first.starts_with("hard: unknown") && first.contains("interrupted after"),
        "{first}"
    );
    // The interrupt ends the input: an entry never read gets no line, one
    // read and not begun says it was not searched, none is answered.
    // Whether `next` was read when the interrupt came is the reader
    // thread's race, so its line is there or not, and nothing else is.
    let rest: Vec<String> = lines.map(Result::unwrap).collect();
    assert!(
        rest.len() <= 1
            && rest
                .iter()
                .all(|line| line == "next: unknown: interrupted before it was searched"),
        "{rest:?}"
    );
    assert_eq!(child.wait().unwrap().code(), Some(3));
}

/// An `--output` file holds a whole output or is left as it was: a
/// derivation given up while it is built, after the search proved the
/// sequent, leaves an earlier run's file alone, and so does a verdict
/// without a derivation. The work limit gives up the derivation's check
/// where a time limit could not tell the search from the build.
#[test]
fn output_is_whole_or_untouched() {
    // 2^12 occurrences of A: the search's 8 191 units of work, the
    // derivation's check past the 20 000 the limit allows.
    let doublings: Vec<String> = (0..12).map(|i| format!(r#"{{"&":[{i},{i}]}}"#)).collect();
    let amp = format!(
        r#"{{"terms":[{{"V":0}},{},{{"D":0}}],"roots":[12,13],"atoms":["A"]}}"#,
        doublings.join(",")
    );
    let keep = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-keep.tex");
    let given_up = [
        "prove",
        "linear",
        "--input-format",
        "json",
        "--deterministic",
        "--no-check",
        "--work-limit",
        "20000",
        "--derivation-limit",
        "none",
    ];
    for (args, stdin, status) in [
        (given_up.to_vec(), amp.as_str(), 0),
        (vec!["prove", "linear", "A |- B"], "", 1),
    ] {
        std::fs::write(&keep, "OLD").unwrap();
        let args = [&args[..], &["--output", keep.to_str().unwrap()]].concat();
        let (got, _, err) = deduxit(&args, stdin);
        assert_eq!(got, status, "{err}");
        if status == 0 {
            assert!(err.contains("the derivation is not written"), "{err}");
        }
        assert_eq!(std::fs::read_to_string(&keep).unwrap(), "OLD");
    }
    // A directory is refused before the search, which it would lose.
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let (status, _, err) = deduxit(
        &[
            "prove",
            "linear",
            "--output",
            directory.to_str().unwrap(),
            "A |- A",
        ],
        "",
    );
    assert_eq!(status, 2);
    assert!(err.ends_with("it is a directory\n"), "{err}");
}

/// A batch's own flags: an unknown entry outranks an unprovable one in
/// the exit status; `--batch-timeout` answers the entries not begun as
/// unknown without searching them; `--cores across` and `within` and
/// `--batch-memory` give the verdicts single calls give; `--isolate`
/// answers a hard entry as a single call does.
#[test]
fn batch_flags() {
    let literals: Vec<String> = (0..40).map(|i| format!("x{i}")).collect();
    let hard = format!(
        "|- p * q, 0 * (~p par ~p), 0 * (~q par ~q), {}",
        literals.join(", ")
    );
    let lines = format!("hard: {hard}\nno: A |- B\n");
    // The search alone: every assignment falsifies the hard entry.
    let batch = |extra: &[&str], input: &str| {
        let args = [
            &[
                "prove",
                "linear",
                "--mode",
                "affine",
                "--input-format",
                "lines",
                "--classical-work",
                "0",
            ],
            extra,
        ]
        .concat();
        deduxit(&args, input)
    };
    let (status, out, err) = batch(&["--timeout", "100ms"], &lines);
    assert_eq!(status, 3, "{out}{err}");
    assert!(
        out.starts_with("hard: unknown") && out.contains("\nno: unprovable"),
        "{out}"
    );
    let (status, out, _) = batch(
        &[
            "--workers",
            "1",
            "--batch-timeout",
            "300ms",
            "--timeout",
            "none",
        ],
        &format!("hard1: {hard}\nhard2: {hard}\neasy: A |- A\n"),
    );
    assert_eq!(status, 3, "{out}");
    assert!(
        out.contains(
            "hard2: unknown: the batch's time limit of 300ms was reached before it was searched"
        ) && out.contains("easy: unknown: the batch's time limit"),
        "{out}"
    );
    // The entry the batch's limit stopped in its search names that limit.
    let hard1 = out.lines().find(|l| l.starts_with("hard1: ")).unwrap();
    assert!(
        hard1.contains("the batch's time limit of 300ms was reached")
            && hard1.contains("--batch-timeout DURATION"),
        "{out}"
    );
    let easy = "a: A |- A\nb: A |- B\n";
    for flags in [
        &["--cores", "across"][..],
        &["--cores", "within"],
        &["--batch-memory", "64MiB"],
    ] {
        let (status, out, _) = batch(&[flags, &["--timeout", "100ms"]].concat(), easy);
        assert_eq!(
            (status, timeless(&out)),
            (
                1,
                "a: provable (MLL, classical affine, focus engine)\nb: unprovable (MLL, classical \
                 affine, focus engine): the search was exhaustive\n"
                    .to_owned()
            ),
            "{flags:?}"
        );
    }
    let (status, out, _) = batch(
        &["--isolate", "--timeout", "100ms"],
        &format!("hard: {hard}\n"),
    );
    assert_eq!(status, 3, "{out}");
    assert!(
        out.starts_with("hard: unknown") && out.contains("the time limit of 100ms"),
        "{out}"
    );
    // A child of --isolate is stopped by the batch's limit as a search in
    // this process is, its entry unknown.
    let (status, out, _) = batch(
        &[
            "--isolate",
            "--workers",
            "1",
            "--timeout",
            "none",
            "--batch-timeout",
            "300ms",
        ],
        &format!(
            "hard: {hard}
"
        ),
    );
    assert_eq!(
        (status, out.as_str()),
        (
            3,
            "hard: unknown: the batch's time limit of 300ms was reached while it was searched\n"
        )
    );
}

/// A batch on standard input is a stream however the input is named: a
/// line is answered while the input stays open, so a program can ask and
/// wait for the answer.
#[test]
fn standard_input_is_answered_line_by_line() {
    use std::io::{BufRead, BufReader, Write};
    for named in [&[][..], &["--file", "-"]] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_deduxit"))
            .args([&["prove", "linear", "--input-format", "lines"][..], named].concat())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut input = child.stdin.take().unwrap();
        writeln!(input, "a: A |- A").unwrap();
        input.flush().unwrap();
        let mut answers = BufReader::new(child.stdout.take().unwrap());
        let mut line = String::new();
        answers.read_line(&mut line).unwrap();
        assert_eq!(
            line, "a: provable (MLL, classical, focus engine)\n",
            "{named:?}"
        );
        drop(input);
        assert_eq!(child.wait().unwrap().code(), Some(0));
    }
}

/// An `--output` that is a pipe gets the output once: the check that the
/// output can be made before the search opens only a file, since a pipe
/// opened and closed would end its reader before the output comes.
#[test]
fn an_output_pipe_gets_the_output() {
    let fifo = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-fifo");
    let _ = std::fs::remove_file(&fifo);
    assert!(
        Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success()
    );
    let reader = {
        let fifo = fifo.clone();
        std::thread::spawn(move || std::fs::read_to_string(fifo).unwrap())
    };
    let (status, _, err) = deduxit(
        &[
            "prove",
            "linear",
            "--output",
            fifo.to_str().unwrap(),
            "A |- A",
        ],
        "",
    );
    assert_eq!(status, 0, "{err}");
    assert!(reader.join().unwrap().starts_with("provable (MLL"));
    std::fs::remove_file(&fifo).unwrap();
}

/// The symbols of classical linear logic in the spellings of the text,
/// LaTeX, Typst and SVG outputs, of which no intuitionistic output has any.
const CLASSICAL: [&str; 8] = ["~", "⅋", "⊥", "?", r"\parr", r"\bot", r"\wn", "perp"];

/// A random formula of intuitionistic linear logic over `a` and `b`, at
/// most `depth` connectives deep, from the state of a linear congruence.
fn ill_formula(state: &mut u64, depth: u32) -> String {
    let mut next = |n: u64| {
        *state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (*state >> 33) % n
    };
    if depth == 0 || next(3) == 0 {
        return ["a", "b", "a", "b", "1", "top", "0"][next(7) as usize].to_owned();
    }
    let connective = next(6);
    let left = ill_formula(state, depth - 1);
    if connective == 5 {
        return format!("!{left}");
    }
    let right = ill_formula(state, depth - 1);
    let op = ["*", "-o", "&", "+", "-o"][connective as usize];
    format!("({left} {op} {right})")
}

/// No output of an intuitionistic sequent writes a symbol of classical
/// linear logic: over random sequents, provable or not, the verdict line,
/// the derivation as text, LaTeX, Typst, SVG and Rocq, the net as text
/// and drawn, `seq print` in every format, and a session's goals and
/// derivation (of a Rocq certificate its comments, whose code is Rocq's,
/// with no constructor of the classical calculus).
#[test]
fn no_intuitionistic_output_writes_a_classical_symbol() {
    let mut state = 40;
    let mut proved = 0;
    for _ in 0..24 {
        let hypotheses: Vec<String> = (0..state % 3).map(|_| ill_formula(&mut state, 2)).collect();
        let goal = ill_formula(&mut state, 3);
        let sequent = format!("{} |- {goal}", hypotheses.join(", "));
        let check = |what: &str, out: &str| {
            let out = out.replace("<?xml", "").replace("?>", "");
            let rocq = what == "rocq";
            let comments: String = out
                .lines()
                .filter(|line| !rocq || line.starts_with("(*"))
                .collect::<Vec<_>>()
                .join("\n");
            for symbol in CLASSICAL {
                assert!(
                    !comments.contains(symbol),
                    "{sequent:?}: {what} writes {symbol:?}:\n{out}"
                );
            }
            for word in ["parr", "wn ", "dual", " ll "] {
                assert!(
                    !rocq || !out.contains(word),
                    "{sequent:?}: {what} writes {word:?}"
                );
            }
        };
        for format in ["text", "latex", "typst", "svg", "rocq"] {
            let (status, out, err) = deduxit(
                &[
                    "prove",
                    "linear",
                    "--mode",
                    "intuitionistic",
                    "--timeout",
                    "2s",
                    "--format",
                    format,
                    &sequent,
                ],
                "",
            );
            assert!(status != 2, "{sequent:?}: {err}");
            proved += usize::from(status == 0 && format == "text");
            check(format, &out);
            check(format, &err);
        }
        for format in ["text", "svg"] {
            let (_, out, err) = deduxit(
                &[
                    "prove",
                    "linear",
                    "--mode",
                    "intuitionistic",
                    "--timeout",
                    "2s",
                    "--net",
                    "--format",
                    format,
                    &sequent,
                ],
                "",
            );
            check("the net", &out);
            check("the net", &err);
        }
        for format in ["text", "latex", "typst", "svg"] {
            let (status, out, _) = deduxit(
                &[
                    "seq",
                    "print",
                    "linear",
                    "--mode",
                    "intuitionistic",
                    "--format",
                    format,
                    &sequent,
                ],
                "",
            );
            assert_eq!(status, 0, "{sequent:?}");
            check(format, &out);
        }
        let (_, out, err) = deduxit(
            &["interact", "linear", "--mode", "intuitionistic", &sequent],
            "goals\nrules 0 0\nclose 0\nshow\nquit\n",
        );
        check("a session", &out);
        check("a session", &err);
    }
    assert!((4..24).contains(&proved), "{proved} of 24 proved");
}

/// An intuitionistic sequent in JSON whose shared subformulas unfold past
/// `--occurrence-limit` is refused before anything of that size is built,
/// as a one-sided one is.
#[test]
fn an_intuitionistic_json_sequent_is_read_within_the_limit() {
    let mut terms = vec![r#"{"V":0}"#.to_owned()];
    terms.extend((0..29).map(|n| format!(r#"{{"⊗":[{n},{n}]}}"#)));
    let json = format!(
        r#"{{"version":5,"terms":[{}],"atoms":["a"],"hypotheses":[],"goal":29}}"#,
        terms.join(",")
    );
    let (status, _, err) = deduxit(
        &[
            "prove",
            "linear",
            "--mode",
            "intuitionistic",
            "--input-format",
            "json",
            "--occurrence-limit",
            "1000",
        ],
        &json,
    );
    assert_eq!(
        (status, err.as_str()),
        (
            2,
            "error: the sequent has more subformula occurrences than the limit of 1000; raise it \
             with --occurrence-limit\n"
        )
    );
}

/// What 0.2.0 wrote, under the name linlog, is read: a proof file and a
/// refutation file with the writer's version under `"linlog"`, and a
/// settings file that names the kernel, the Typst layout and the net look
/// `linlog`, now `deduxit`.
#[test]
fn what_0_2_0_wrote_is_read() {
    let proof = r#"{"version":1,"linlog":"0.2.0","verdict":"proved","checked":true,"fragment":"MLL","mode":"classical","engine":"focus","statistics":{"nodes":1,"memo_hits":0,"memo_entries":1,"splits":1,"links":0,"tests":0,"copies":0,"forward_copies":0,"work":16},"sequent":{"terms":[{"D":0},{"D":1},{"⅋":[0,1]},{"V":1},{"V":0},{"⊗":[3,4]}],"roots":[2,5],"atoms":["A","B"],"antecedents":1},"nodes":[{"ax":[4,2]},{"ax":[5,1]},{"⊗":[3,0,1]},{"⅋":[0,2]}]}"#;
    let (status, out, err) = deduxit(&["check", "-q"], proof);
    assert_eq!(status, 0, "{out}{err}");
    let refutation = r#"{"version":1,"linlog":"0.2.0","verdict":"unprovable","refutation":{"kind":"unbalanced","atom":0,"least":-1,"most":-1},"fragment":"MLL","mode":"classical","engine":"focus","statistics":{"nodes":1,"memo_hits":0,"memo_entries":1,"splits":0,"links":0,"tests":0,"copies":0,"forward_copies":0,"work":16},"sequent":{"terms":[{"D":0},{"V":1}],"roots":[0,1],"atoms":["A","B"],"antecedents":1}}"#;
    let (status, out, err) = deduxit(&["check", "-q"], refutation);
    assert_eq!(status, 0, "{out}{err}");
    assert!(out.starts_with("valid refutation"), "{out}");

    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-0.2.0");
    std::fs::create_dir_all(&dir).unwrap();
    let settings = dir.join("settings.json");
    std::fs::write(
        &settings,
        r#"{"export": {"rocq": {"kernel": "linlog"}, "typst": {"layout": "linlog"}, "svg": {"net_look": "linlog"}}}"#,
    )
    .unwrap();
    let settings = settings.to_str().unwrap();
    let with = |format: &str| {
        let args = [
            "prove",
            "linear",
            "--settings",
            settings,
            "--format",
            format,
            "--standalone",
        ];
        deduxit(&[&args[..], &["A |- A"]].concat(), "")
    };
    let (status, out, err) = with("rocq");
    assert_eq!(status, 0, "{err}");
    assert!(out.contains("From Deduxit.Linear Require"), "{out}");
    let (status, _, err) = with("typst");
    assert_eq!(status, 0, "{err}");
    let (status, _, err) = deduxit(
        &["prove", "linear", "--settings", settings, "--net", "A |- A"],
        "",
    );
    assert_eq!(status, 0, "{err}");
}

/// The errors a newcomer meets first say what to write: a sequent with
/// no command before it, a sequent the shell split into words (`-o` read
/// as `--output`, or a word left over), `->` in a linear sequent, and
/// `NAME: SEQUENT` lines read as one sequent. `--format tex` is LaTeX.
#[test]
fn newcomer_errors_say_what_to_write() {
    for (args, stdin, hint) in [
        (
            &["A |- A"][..],
            "",
            "tip: to decide a sequent, run deduxit prove linear \"A |- A\"",
        ),
        (
            &["prove", "linear", "A", "-o", "B"],
            "",
            "\n  quote the sequent: deduxit prove linear \"|- A -o B\"\n",
        ),
        (
            &["prove", "linear", "!A,", "B"],
            "",
            "tip: quote the sequent: deduxit prove linear '|- !A, B'",
        ),
        (
            &["prove", "linear", "A", "+", "B", "+", "C"],
            "",
            "tip: quote the sequent: deduxit prove linear \"|- A + B + C\"",
        ),
        (
            &["prove", "linear", "A,", "B", "-o", "C"],
            "",
            "tip: quote the sequent: deduxit prove linear \"|- A, B -o C\"",
        ),
        (
            &["prove", "linear", "A -> B |- A"],
            "",
            "-> is ordinary logic's arrow: write -o, or run deduxit prove ordinary\n",
        ),
        (
            &["prove", "linear"],
            "id: A |- A\nmp: A, A -o B |- B\n",
            "\n  to read one sequent per line, add --input-format lines\n",
        ),
    ] {
        let (status, _, err) = deduxit(args, stdin);
        assert_eq!(status, 2, "{args:?}");
        assert!(err.contains(hint), "{args:?}: {err}");
    }
    // A verb named without its suite: the tip names the suite the flags
    // of 0.8.0 or the text call for.
    for (args, tip) in [
        (
            &["prove", "--logic", "intuitionistic", "a -> a"][..],
            "tip: name the suite after the verb: deduxit prove ordinary --logic intuitionistic \"a -> a\"",
        ),
        (
            &["prove", "-i", "-a", "A |- A"],
            "tip: name the suite after the verb: deduxit prove linear --mode intuitionistic-affine \"A |- A\"",
        ),
        (
            &["prove", "[]p -> p"],
            "tip: name the suite after the verb: deduxit prove modal \"[]p -> p\"",
        ),
        (
            &["interact", "A |- A"],
            "tip: name the suite after the verb: deduxit interact linear \"A |- A\"",
        ),
    ] {
        let (status, _, err) = deduxit(args, "");
        assert_eq!(status, 2, "{args:?}");
        assert!(err.contains(tip), "{args:?}: {err}");
    }
    // One sequent over two lines is no file of lines.
    let (_, _, err) = deduxit(&["prove", "linear"], "A, B\n|- A * B *\n");
    assert!(!err.contains("--input-format"), "{err}");
    let (status, out, _) = deduxit(&["prove", "linear", "-q", "--format", "tex", "A |- A"], "");
    assert_eq!(
        (status, out.as_str()),
        (0, "% provable (MLL, classical, focus engine)\n")
    );
}

/// A refutation names `-a` where an unused hypothesis explains it: a
/// hypothesis is the atom left over and no atom is missing right of `⊢`.
/// `A |- B` lacks a `B` that weakening cannot give, `|- ~B, A, ~A` has
/// no hypothesis, and affine mode needs no note.
#[test]
fn an_unused_hypothesis_names_affine_mode() {
    let note = "; with --mode affine, an unused hypothesis is allowed\n";
    for (args, named) in [
        (&["prove", "linear", "-q", "A, B |- A"][..], true),
        (
            &[
                "prove",
                "linear",
                "-q",
                "--mode",
                "intuitionistic",
                "A, B |- A",
            ],
            true,
        ),
        (&["prove", "linear", "-q", "A |- B"], false),
        (&["prove", "linear", "-q", "|- ~B, A, ~A"], false),
        (
            &["prove", "linear", "-q", "--mode", "affine", "A |- B"],
            false,
        ),
    ] {
        let (status, out, _) = deduxit(args, "");
        assert_eq!((status, out.ends_with(note)), (1, named), "{args:?}: {out}");
    }
    let (status, _, _) = deduxit(
        &["prove", "linear", "-q", "--mode", "affine", "A, B |- A"],
        "",
    );
    assert_eq!(status, 0);
}

/// A session's unknown rule lists the session's own rules, ASCII
/// spelling first, and a split whose premise the counts refute is made
/// with a warning that `undo` takes it back; a split that can close has
/// none.
#[test]
fn a_session_lists_its_rules_and_warns_at_a_lost_split() {
    let (_, out, _) = deduxit(
        &["interact", "linear", "A, B |- A * B"],
        "apply 0 2 tensor 1\napply 0 2 * 1\nundo\napply 0 2 * 0\n",
    );
    assert_eq!(
        out,
        "error: unknown rule `tensor`; the rules here are ax, * (⊗), par (⅋), 1, bot (⊥), &, +1 \
         (⊕₁), +2 (⊕₂), top (⊤), !, ?d, ?c and ?w\n\
         opened goal 1: ⊢ 0: ~B, 1: A\n\
         opened goal 2: ⊢ 0: ~A, 1: B\n\
         warning: one premise has no proof, so this split cannot be closed; `undo` takes it \
         back\n\
         reopened goal 0: ⊢ 0: ~A, 1: ~B, 2: A ⊗ B\n\
         opened goal 1: ⊢ 0: ~A, 1: A\n\
         opened goal 2: ⊢ 0: ~B, 1: B\n"
    );
    // A Mix at a `⊗` formula is no `⊗` split; the Lambek calculus's
    // divisions are typed with the backslash doubled.
    let (_, out, _) = deduxit(
        &[
            "interact",
            "linear",
            "--mode",
            "mix",
            "|- A * B, ~A, ~B, C, ~C",
        ],
        "apply 0 0 mix 1 2\n",
    );
    assert!(!out.contains("warning"), "{out}");
    let (_, out, _) = deduxit(
        &["interact", "linear", "--mode", "lambek", "A |- A"],
        "apply 0 1 foo\n",
    );
    assert!(out.contains(", \\\\L (\\L), "), "{out}");
    let (_, out, _) = deduxit(
        &[
            "interact",
            "linear",
            "--mode",
            "intuitionistic-affine",
            "A |- A",
        ],
        "apply 0 1 tensor\n",
    );
    assert!(
        out.contains("the rules here are ax, -oL (⊸L), -oR (⊸R), *L (⊗L),")
            && out.ends_with("!c, !w and wk\n"),
        "{out}"
    );
}

/// `prove -h` shows the common flags under headings and leaves the
/// expert ones to `--help`, which a line names; both end with an example
/// and the manual's chapter.
#[test]
fn short_help_keeps_to_the_common_flags() {
    let (_, short, _) = deduxit(&["prove", "linear", "-h"], "");
    let (_, long, _) = deduxit(&["prove", "linear", "--help"], "");
    for heading in ["Logic", "Input", "Output", "Search", "Limits"] {
        assert!(short.contains(&format!("\n\n{heading}:\n")), "{heading}");
    }
    for expert in [
        "--bias",
        "--forward-copies",
        "--memo-limit",
        "--pool-after",
        "--recursion-limit",
        "--work-limit",
        "--files-from",
    ] {
        assert!(!short.contains(expert) && long.contains(expert), "{expert}");
    }
    assert!(
        short.contains("\n\n--help shows every option.\n"),
        "{short}"
    );
    assert!(!long.contains("--help shows every option"));
    // Both end with an example and the chapter of the manual.
    for help in [&short, &long] {
        assert!(
            help.ends_with(
                "Example:\n  deduxit prove linear --mode intuitionistic 'A, A -o B |- B'\n\n\
                 Manual:\n  https://deduxit.github.io/deduxit/manual/commands.html\n"
            ),
            "{help}"
        );
    }
}

/// Every command's help ends with an example and the manual's chapter,
/// and every example runs. They run in the order the help lists the
/// commands, in one folder, so that the workspace's examples build on the
/// file the first one makes; a verdict, valid or not, is a run, and an
/// error is not.
#[test]
fn every_help_ends_with_an_example_that_runs() {
    const MANUAL: &str = "\nManual:\n  https://deduxit.github.io/deduxit/manual/";
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("help-examples");
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let binary = std::path::PathBuf::from(env!("CARGO_BIN_EXE_deduxit"));
    let mut path = binary.parent().unwrap().as_os_str().to_owned();
    if let Some(inherited) = std::env::var_os("PATH") {
        path.push(":");
        path.push(inherited);
    }
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/src");
    let mut commands = vec![Vec::<String>::new()];
    while let Some(words) = commands.pop() {
        let named = words.join(" ");
        let mut asked: Vec<&str> = words.iter().map(String::as_str).collect();
        asked.push("--help");
        let (status, help, _) = deduxit(&asked, "");
        assert_eq!(status, 0, "deduxit {named} --help");
        let example = help
            .split_once("\nExample:\n  ")
            .and_then(|(_, rest)| rest.lines().next())
            .unwrap_or_else(|| panic!("`deduxit {named} --help` has no example"));
        let chapter = help
            .split_once(MANUAL)
            .and_then(|(_, rest)| rest.lines().next())
            .and_then(|page| page.strip_suffix(".html"))
            .unwrap_or_else(|| panic!("`deduxit {named} --help` names no chapter"));
        assert!(
            docs.join(format!("{chapter}.md")).is_file(),
            "`deduxit {named} --help` names {chapter}, which the manual lacks"
        );
        let ran = Command::new("sh")
            .arg("-c")
            .arg(example)
            .current_dir(&folder)
            .env("PATH", &path)
            .env("HOME", &folder)
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap();
        // A verdict exits 0 or 1, and so does a shell whose redirection
        // failed, which says so first with its own name.
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(
            matches!(ran.status.code(), Some(0 | 1)) && !said.contains("sh: "),
            "`{example}`, the example of `deduxit {named}`: {said}"
        );
        // The subcommands, in the order the help lists them, each taken
        // before the next.
        let listed: Vec<Vec<String>> = help
            .split_once("Commands:\n")
            .map(|(_, rest)| {
                rest.lines()
                    .take_while(|line| line.starts_with("  "))
                    .filter_map(|line| line.split_whitespace().next())
                    .filter(|&name| name != "help")
                    .map(|name| {
                        let mut inner = words.clone();
                        inner.push(name.to_owned());
                        inner
                    })
                    .collect()
            })
            .unwrap_or_default();
        commands.extend(listed.into_iter().rev());
    }
}

/// `grade --ill-syntax one-sided` reads an intuitionistic problem written
/// in the classical syntax, which the strict reading refuses.
#[test]
fn grade_reads_the_ill_syntax_it_is_given() {
    let (_, proof, _) = deduxit(
        &[
            "prove",
            "linear",
            "--mode",
            "intuitionistic",
            "--format",
            "json",
            "|- A -o A",
        ],
        "",
    );
    let problem = ["grade", "--mode", "intuitionistic", "|- ~A par A"];
    assert_eq!(deduxit(&problem, &proof).0, 2);
    let (status, out, err) = deduxit(
        &[&problem[..3], &["--ill-syntax", "one-sided", problem[3]]].concat(),
        &proof,
    );
    assert_eq!(status, 0, "{out}{err}");
}

/// `check --table-atoms N` reads a truth table within the bound `prove
/// --table-atoms` made it under: a table of two atoms is refused under one
/// and checked under two.
#[test]
fn check_takes_the_table_bound() {
    let (status, table, err) = deduxit(
        &[
            "prove",
            "ordinary",
            "--logic",
            "classical",
            "--method",
            "table",
            "--format",
            "json",
            "a |- b",
        ],
        "",
    );
    assert_eq!(status, 1, "{err}");
    let (status, _, err) = deduxit(&["check", "--table-atoms", "1"], &table);
    assert_eq!(status, 2, "{err}");
    assert!(
        err.contains("more than the limit of 1 atom allows"),
        "{err}"
    );
    let (status, out, err) = deduxit(&["check", "--table-atoms", "2"], &table);
    assert_eq!(status, 0, "{err}");
    assert!(out.starts_with("valid refutation of a ⊢ b"), "{out}");
}

/// `seq translate` prints the translation and both verdicts, which agree,
/// and refuses a target its translation does not reach; `interpolate`
/// prints a checked interpolant, exits 1 for a sequent that is not valid
/// and refuses a partition that is not one.
#[test]
fn transformations_answer_with_their_checks() {
    let (status, out, err) = deduxit(&["seq", "translate", "a \\/ ~a"], "");
    assert_eq!(status, 0, "{err}");
    assert!(
        out.starts_with("Kolmogorov's translation into minimal logic: ⊢ ¬¬(¬¬a ∨ ¬¬¬¬¬a)"),
        "{out}"
    );
    assert!(
        out.ends_with("The verdicts agree, as Kolmogorov's translation claims.\n"),
        "{out}"
    );
    let (status, out, err) = deduxit(
        &["seq", "translate", "--translation", "glivenko", "a |- b"],
        "",
    );
    assert_eq!(status, 1, "{err}");
    assert!(out.contains("intuitionistic logic: not valid"), "{out}");
    let (status, _, err) = deduxit(
        &[
            "seq",
            "translate",
            "--translation",
            "kuroda",
            "--to",
            "minimal",
            "a",
        ],
        "",
    );
    assert_eq!(status, 2);
    assert!(
        err.contains("does not carry classical logic into minimal logic"),
        "{err}"
    );

    let (status, out, err) = deduxit(&["interpolate", "a /\\ b |- b \\/ c"], "");
    assert_eq!(status, 0, "{err}");
    assert!(out.starts_with("interpolant: b\na ∧ b ⊢ b: valid"), "{out}");
    let (status, out, _) = deduxit(&["interpolate", "a |- b"], "");
    assert_eq!(status, 1);
    assert!(
        out.ends_with("A sequent that is not valid has no interpolant.\n"),
        "{out}"
    );
    let (status, _, err) = deduxit(
        &[
            "interpolate",
            "--logic",
            "minimal",
            "--first",
            "R0",
            "a |- a",
        ],
        "",
    );
    assert_eq!(status, 2);
    assert!(err.contains("belongs to the second half"), "{err}");
    // Valid by the SAT solver, with no derivation without cuts within the
    // work limit: unknown, and the line says what stopped.
    let (status, out, _) = deduxit(
        &[
            "interpolate",
            "--logic",
            "intuitionistic",
            "--work-limit",
            "400",
            "(a -> b) -> c, ~~(a -> b), c -> ~d, d |- false",
        ],
        "",
    );
    assert_eq!(status, 3, "{out}");
    assert!(
        out.contains("valid") && out.contains("No derivation without cuts"),
        "{out}"
    );
    let (status, _, err) = deduxit(&["interpolate", "--first", "X0", "a |- a"], "");
    assert_eq!(status, 2);
    assert!(err.contains("is no position"), "{err}");
}

/// `workspace check` answers for the checks alone: an outcome that is not
/// valid, whose check holds, exits 0 (`apply` exits 1 for its verdict),
/// and a run its bound stopped exits 3.
#[test]
fn workspace_check_answers_for_the_checks() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-workspace-check");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("w.json");
    let _ = std::fs::remove_file(&file);
    let file = file.to_str().unwrap();
    let run = |args: &[&str]| deduxit(args, "");
    let (status, _, err) = run(&["workspace", "new", file, "|- a", "--logic", "classical"]);
    assert_eq!(status, 0, "{err}");
    let (status, out, err) = run(&["workspace", "apply", file, "0", "ordinary.decide"]);
    assert_eq!(status, 1, "{out}{err}");
    let (status, out, err) = run(&["workspace", "check", file]);
    assert_eq!(status, 0, "{out}{err}");
    let peirce = "|- ((a -> b) -> a) -> a";
    let (status, _, err) = run(&["workspace", "add", file, peirce, "--logic", "classical"]);
    assert_eq!(status, 0, "{err}");
    let (status, out, err) = run(&[
        "workspace",
        "apply",
        file,
        "2",
        "ordinary.decide",
        "--set",
        "method=embedding",
        "--work-limit",
        "1",
    ]);
    assert_eq!(status, 3, "{out}{err}");
    let (status, out, err) = run(&["workspace", "check", file]);
    assert_eq!(status, 3, "{out}{err}");
}

/// `term reduce`, `term check` and `term infer` take the time limit, the
/// memory bound and the work bound as flags: a reduction with no bound on
/// steps ends at the time limit, unknown (exit status 3), where it ran
/// until it was killed.
#[test]
fn the_term_commands_take_the_limits() {
    let omega = r"(\x. x x) (\x. x x)";
    let start = std::time::Instant::now();
    let (status, out, err) = deduxit(
        &[
            "term",
            "reduce",
            "--steps",
            "none",
            "--timeout",
            "200ms",
            omega,
        ],
        "",
    );
    assert_eq!(status, 3, "{out}{err}");
    assert!(out.contains("the time limit"), "{out}");
    assert!(start.elapsed() < std::time::Duration::from_secs(30));
    for command in ["check", "infer"] {
        let (status, out, err) = deduxit(
            &[
                "term",
                command,
                "--calculus",
                "untyped",
                "--timeout",
                "5s",
                "--memory-limit",
                "64MiB",
                "--work-limit",
                "none",
                r"\x. x",
            ],
            "",
        );
        assert_eq!(status, 0, "{command}: {out}{err}");
    }
}

/// `eliminate` takes only the flags it reads: `check`'s document
/// selectors are unknown to it, and `--lambda` is refused, where they
/// once ran and were ignored, exit status 0.
#[test]
fn eliminate_takes_only_its_flags() {
    for flags in [
        &["--tableau"][..],
        &["--dimacs", "x.cnf"],
        &["--system", "S4"],
        &["--world", "0"],
        &["--layout", "fitch"],
        &["--lambda"],
        &["--lambda-types"],
        &["--lambda-notation", "ascii"],
    ] {
        let (status, _, err) = deduxit(&[&["eliminate"], flags, &["p.json"]].concat(), "");
        assert_eq!(status, 2, "{flags:?}: {err}");
    }
    let (_, out, _) = deduxit(&["eliminate", "--help"], "");
    for flag in [
        "--tableau",
        "--dimacs",
        "--system",
        "--sequent",
        "--calculus",
        "--layout",
        "--lambda",
        "--lambda-notation",
    ] {
        assert!(
            !out.lines().any(|line| line.trim_start().starts_with(flag)),
            "{flag} in eliminate --help"
        );
    }
}

/// A logic decides the mode by its translation, so the suites of
/// ordinary logic take no `--mode`, where `prove` and `interact` once ran
/// with a mode flag dropped beside `--logic`.
#[test]
fn ordinary_logic_takes_no_mode() {
    for command in ["prove", "interact"] {
        let (status, _, err) = deduxit(&[command, "ordinary", "--mode", "cyclic", "a |- a"], "");
        assert!(
            status == 2 && err.contains("unexpected argument '--mode'"),
            "{command}: {status} {err}"
        );
    }
}

/// `--output -` writes to standard output, as `--file -` reads standard
/// input, where it once made a file named `-`.
#[test]
fn a_dash_output_is_standard_output() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-dash-output");
    std::fs::create_dir_all(&dir).unwrap();
    let _ = std::fs::remove_file(dir.join("-"));
    for args in [
        &["prove", "linear", "-o", "-", "A |- A"][..],
        &["seq", "print", "linear", "--output", "-", "A |- A"],
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_deduxit"))
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success() && !text.is_empty(), "{args:?}: {text}");
        assert!(!dir.join("-").exists(), "{args:?} made a file named -");
    }
}

/// A workspace node exits as its kind's command does: resolution that
/// finds the clauses satisfiable and an interpolation of a sequent that
/// is not valid exit 1, as `resolve` and `interpolate` do.
#[test]
fn a_workspace_node_exits_as_its_command() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-workspace-status");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("w.json");
    let _ = std::fs::remove_file(&file);
    let file = file.to_str().unwrap();
    let run = |args: &[&str]| deduxit(args, "");
    let (status, _, err) = run(&["workspace", "new", file, "a |- b", "--logic", "classical"]);
    assert_eq!(status, 0, "{err}");
    for operation in ["ordinary.resolve", "ordinary.interpolate"] {
        let (status, out, err) = run(&["workspace", "apply", file, "0", operation]);
        assert_eq!(status, 1, "{operation}: {out}{err}");
    }
    let (status, _, err) = run(&["workspace", "add", file, "a |- a", "--logic", "classical"]);
    assert_eq!(status, 0, "{err}");
    for operation in ["ordinary.resolve", "ordinary.interpolate"] {
        let (status, out, err) = run(&["workspace", "apply", file, "3", operation]);
        assert_eq!(status, 0, "{operation}: {out}{err}");
    }
}

/// A first-order intuitionistic sequent that is not valid gets the model
/// search's refutation on one thread too, in a batch's entry as in `prove
/// --jobs 1`: the model search goes first within its grace, where the
/// embedding alone answered unknown.
#[test]
fn one_thread_asks_the_model_search_first() {
    // Outside grounding's classes, so the embedding is the default.
    let sequent = "|- (forall x. exists y. r(x, y)) \\/ ~(forall x. exists y. r(x, y))";
    let (code, out, _) = deduxit(
        &[
            "prove",
            "ordinary",
            "--logic",
            "intuitionistic",
            "--jobs",
            "1",
            sequent,
        ],
        "",
    );
    assert_eq!(code, 1, "{out}");
    assert!(
        out.starts_with("not valid (intuitionistic logic by the model search)"),
        "{out}"
    );
    let (code, out, _) = deduxit(
        &[
            "prove",
            "ordinary",
            "--logic",
            "intuitionistic",
            "--input-format",
            "lines",
        ],
        &format!("s: {sequent}\n"),
    );
    assert_eq!(code, 1, "{out}");
    assert!(
        out.starts_with("s: not valid (intuitionistic logic by the model search)"),
        "{out}"
    );
}
