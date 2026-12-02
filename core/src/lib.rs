// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

#![doc(
    html_logo_url = "https://deduxit.github.io/logo/square-dark.svg",
    html_favicon_url = "https://deduxit.github.io/logo/favicon-32.png"
)]
//! **dēdūxit** \[deːˈduːk.sɪt\] *Latin, verb*: \"it has derived\", the perfect of *dēdūcō*, to lead down, derive.
//!
//! A collection of logic suites, a module each: [`ordinary`] logic
//! (classical, intuitionistic and minimal, propositional and first-order),
//! [`linear`] logic, [`modal`] logic from K to S5, [`lambda`]-terms, and
//! [`rules`], calculi given as rule files. Every proof
//! it returns has passed the crate's checker, unless the caller turns the
//! check off, and every countermodel its own check. A proof prints as a
//! derivation, or exports to LaTeX, Typst, SVG, PNG, PDF or Rocq.
//!
//! A sequent of ordinary logic, in the logic the options name:
//!
#![cfg_attr(all(feature = "parse", feature = "search"), doc = "```")]
#![cfg_attr(not(all(feature = "parse", feature = "search")), doc = "```ignore")]
//! use deduxit::ordinary::{Counterexample, Logic, Options, Sequent, Verdict, decide};
//!
//! let sequent: Sequent = "a \\/ ~a".parse()?;
//! let outcome = decide(&sequent, &Options::new(Logic::Intuitionistic))?;
//! match &outcome.verdict() {
//!     Verdict::Valid(evidence) => println!("valid\n{}", evidence.derivation()?),
//!     Verdict::NotValid(found) => {
//!         println!("not valid");
//!         // The Kripke model that refutes it, checked.
//!         if let Some(Counterexample::Kripke(countermodel)) = found {
//!             println!("{countermodel}");
//!         }
//!     }
//!     _ => println!("unknown"),
//! }
//! # Ok::<(), deduxit::Error>(())
//! ```
//!
//! A sequent of linear logic:
//!
#![cfg_attr(all(feature = "parse", feature = "search"), doc = "```")]
#![cfg_attr(not(all(feature = "parse", feature = "search")), doc = "```ignore")]
//! use deduxit::linear::{Mode, Options, Sequent, Verdict, prove};
//!
//! let sequent: Sequent = "A, A -o B |- B".parse()?;
//! let outcome = prove(&sequent, Mode::CLASSICAL, &Options::default())?;
//! match outcome.verdict() {
//!     Verdict::Proved(proof) => println!("provable\n{}", proof.derivation()?),
//!     Verdict::Unprovable(disproof) => println!("unprovable: {disproof}"),
//!     Verdict::Unknown(reason) => println!("unknown: {reason}"),
//! }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! `{disproof}` prints why the sequent is unprovable, in the words of the
//! `deduxit` command; `{:?}` would print the whole data.
//!
//! A sequent of modal logic, in a system from K to S5:
//!
#![cfg_attr(all(feature = "parse", feature = "search"), doc = "```")]
#![cfg_attr(not(all(feature = "parse", feature = "search")), doc = "```ignore")]
//! use deduxit::modal::{Options, Sequent, System, Verdict, decide};
//!
//! let sequent: Sequent = "[]p |- p".parse()?;
//! // In T every world sees itself; in K a world need not.
//! let t = decide(&sequent, &Options::new(System::T))?;
//! assert!(matches!(t.verdict(), Verdict::Valid(_)));
//! let k = decide(&sequent, &Options::new(System::K))?;
//! let Verdict::NotValid(Some(countermodel)) = k.verdict() else {
//!     panic!("not valid in K");
//! };
//! // The Kripke model that refutes it, checked again.
//! countermodel.check(&deduxit::Limits::default(), |_| false)?;
//! # Ok::<(), deduxit::Error>(())
//! ```
//!
//! A lambda-term, checked and reduced (the examples below also use
//! `serde_json`):
//!
#![cfg_attr(feature = "parse", doc = "```")]
#![cfg_attr(not(feature = "parse"), doc = "```ignore")]
//! use deduxit::Limits;
//! use deduxit::lambda::{Calculus, ReduceOptions, Term};
//!
//! let limits = Limits::default();
//! let term = Term::parse(r"(\f:a -> a. f) (\x:a. x)", Calculus::Simple, &limits)?;
//! term.check(&limits, |_| false)?;
//! let reduced = term.reduce(&ReduceOptions::default(), &limits, |_| false, |_, _| {})?;
//! assert_eq!(reduced.term.to_string(), "λx. x");
//! # Ok::<(), deduxit::Error>(())
//! ```
//!
//! This is the library of [deduxit](https://github.com/deduxit/deduxit).
//! A guide to the library and the command for AI models is served beside
//! this documentation: its summary as
//! [`llms.txt`](https://deduxit.github.io/deduxit/llms.txt) and its full
//! reference as
//! [`llms-full.txt`](https://deduxit.github.io/deduxit/llms-full.txt).
//!
//! # What you can do
//!
//! In ordinary logic ([`ordinary`]):
//! - decide classical, intuitionistic or minimal logic, propositional or
//!   first-order, with a Kripke countermodel ([`kripke::Model`]) or a
//!   finite structure for what is not valid;
//! - translate a classical sequent into intuitionistic or minimal logic,
//!   or find a Craig interpolant, each checked: `ordinary::negative` and
//!   `ordinary::interpolant`;
//! - check a signed tableau written by hand, step by step:
//!   `ordinary::WrittenTableau` (features `parse`, `serde` and
//!   `interactive`);
//! - rewrite a classical sequent into a normal form, each step checked,
//!   and refute its clauses by resolution or DPLL with a checked
//!   refutation: `ordinary::normal` and `ordinary::resolution`; prove a
//!   first-order one by Herbrand's theorem: `ordinary::herbrand`.
//!
//! In linear logic ([`linear`]):
//! - decide a sequent: [`linear::prove`], as above. A
//!   [`Mode`](linear::Mode) is the rules a logic allows: classical or
//!   intuitionistic, with weakening (affine) or Mix, commutative or
//!   ordered;
//! - read intuitionistic linear input: parse it as an
//!   [`IllSequent`](linear::IllSequent) (below);
//! - check a linear proof, made here or read from a file:
//!   [`Proof::check`](linear::Proof::check);
//! - work with proof nets: [`ProofStructure`](linear::nets::ProofStructure).
//!
//! In modal logic ([`modal`]): decide a sequent in the systems from K to
//! S5, with a derivation in a labelled calculus or a checked Kripke
//! countermodel. Either becomes a Rocq certificate under `export::rocq`.
//!
//! With lambda-terms ([`lambda`]): read, check, reduce and type a term,
//! find and count the terms of a simple type, and read an intuitionistic
//! proof back as a term.
//!
//! In a calculus you give as a rule file ([`rules`]): check, build and
//! draw a derivation, natural deduction among the built-in calculi, as a
//! tree or as a Fitch proof (a rule file is JSON, read with the feature
//! `serde`).
//!
//! Across the suites:
//! - prove step by step: `ordinary::Interactive`, `linear::Interactive`
//!   and `rules::Interactive` (feature `interactive`);
//! - bound a call's time, memory and work: every long call takes
//!   [`Limits`] and a stop (below);
//! - get the answer the command gives: [`Settings`] (below);
//! - print or export any suite's derivation: [`export`];
//! - list what each suite makes and does, and run it over JSON: `protocol`
//!   (feature `protocol`);
//! - keep sequents and what was made from them, with undo and redo:
//!   `workspace` (feature `protocol`);
//! - run a search of your own for linear logic, its answers checked as
//!   the crate's own are: [`linear::search::prove_with`] (below).
//!
//! # Ordinary logic: a derivation and its check
//!
//! A valid sequent's derivation of LK or LJ passed the checker of its
//! calculus before it was returned; [`ordinary::Derivation::check`] runs
//! that check again, and `Display` draws it. Peirce's law is valid in
//! classical logic and not in intuitionistic logic:
//!
#![cfg_attr(all(feature = "parse", feature = "search"), doc = "```")]
#![cfg_attr(not(all(feature = "parse", feature = "search")), doc = "```ignore")]
//! use deduxit::Limits;
//! use deduxit::ordinary::{Logic, Options, Sequent, Verdict, decide};
//!
//! let peirce: Sequent = "((a -> b) -> a) -> a".parse()?;
//! let classical = decide(&peirce, &Options::new(Logic::Classical))?;
//! let Verdict::Valid(evidence) = classical.verdict() else {
//!     panic!("valid in classical logic");
//! };
//! let derivation = evidence.derivation()?;
//! derivation.check(&Limits::default(), |_| false)?;
//! println!("{derivation}");
//!
//! let intuitionistic = decide(&peirce, &Options::new(Logic::Intuitionistic))?;
//! assert!(matches!(intuitionistic.verdict(), Verdict::NotValid(_)));
//! # Ok::<(), deduxit::Error>(())
//! ```
//!
//! # Linear logic: a proof, its fragment and its JSON
//!
//! Parse a sequent, see which fragment of linear logic it lives in, prove
//! it, print the derivation, then write the proof as JSON, read it back
//! and check it:
//!
#![cfg_attr(
    all(feature = "parse", feature = "serde", feature = "search"),
    doc = "```"
)]
#![cfg_attr(
    not(all(feature = "parse", feature = "serde", feature = "search")),
    doc = "```ignore"
)]
//! use deduxit::linear::{Fragment, Mode, Options, Sequent, Verdict, prove};
//!
//! // Two-sided input becomes one-sided: ⊢ ~A, A ⊗ ~B, B.
//! let sequent: Sequent = "A, A -o B |- B".parse()?;
//! assert_eq!(sequent.fragment(), Fragment::MLL);
//!
//! let outcome = prove(&sequent, Mode::CLASSICAL, &Options::default())?;
//! let Verdict::Proved(proof) = outcome.verdict() else {
//!     panic!("the sequent is provable");
//! };
//! assert_eq!(
//!     proof.derivation()?.to_string(),
//!     "─────── ax   ─────── ax\n\
//!      ⊢ ~A, A      ⊢ ~B, B\n\
//!      ──────────────────── ⊗\n\
//!     \x20 ⊢ ~A, A ⊗ ~B, B"
//! );
//!
//! let json = serde_json::to_string(&proof)?;
//! let back: deduxit::linear::Proof = serde_json::from_str(&json)?;
//! back.check(Mode::CLASSICAL)?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! # Linear logic: intuitionistic input
//!
//! An [`IllSequent`](linear::IllSequent) reads a sequent of intuitionistic
//! linear logic as it is written, with its hypotheses left of `⊢`. Its
//! errors are in that logic's terms: `par` is refused with a hint to
//! write `A -o B`. A [`Sequent`](linear::Sequent) parsed from the same
//! text and proved in an intuitionistic mode would report a subformula
//! instead.
//!
#![cfg_attr(all(feature = "parse", feature = "search"), doc = "```")]
#![cfg_attr(not(all(feature = "parse", feature = "search")), doc = "```ignore")]
//! use deduxit::linear::{IllSequent, Mode, Options, Verdict, prove};
//!
//! let ill: IllSequent = "A -o B, B -o C |- A -o C".parse()?;
//! let outcome = prove(ill.sequent(), Mode::INTUITIONISTIC, &Options::default())?;
//! assert!(matches!(outcome.verdict(), Verdict::Proved(_)));
//!
//! let Err(error) = "A par B |- B".parse::<IllSequent>() else {
//!     panic!("par is not intuitionistic");
//! };
//! assert!(error.to_string().contains("write ~A par B as A -o B"));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! # Modal logic: an outcome read back and checked
//!
//! An outcome written as JSON reads back unchecked:
//! [`modal::Outcome::check`] checks its derivation or its countermodel
//! against its sequent and system again.
//!
#![cfg_attr(
    all(feature = "parse", feature = "serde", feature = "search"),
    doc = "```"
)]
#![cfg_attr(
    not(all(feature = "parse", feature = "serde", feature = "search")),
    doc = "```ignore"
)]
//! use deduxit::modal::{Options, Outcome, Sequent, System, decide};
//! use deduxit::{Limits, wire};
//!
//! let limits = Limits::default();
//! let sequent: Sequent = "[]p -> [][]p".parse()?;
//! let outcome = decide(&sequent, &Options::new(System::S4))?;
//! let json = serde_json::to_string(&outcome)?;
//! let back: Outcome = wire::upgrade(&mut serde_json::Deserializer::from_str(&json), &limits)?;
//! back.check(&limits, |_| false)?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! # Limits and stops
//!
//! Each suite has its `Options`, a call's settings with their defaults
//! ([`ordinary::Options`], [`linear::Options`], [`modal::Options`]).
//! [`Limits`] are the resources a call may use, in every suite. The crate
//! reads no clock, so a long call takes a *stop*: a closure that the call
//! asks from time to time and that ends the call when it returns true.
//! The call tells it the [`Progress`] made. `|_| false` never stops. A
//! call without them (`ordinary::decide`, `linear::prove`,
//! `modal::decide`) runs within the default limits and never stops early;
//! its `_within` form (`ordinary::decide_within`, `linear::prove_within`,
//! `modal::decide_within`) takes both. The [`limits`] module lists every
//! long call with its bounds and how often it asks its stop.
//!
//! Where there is no clock, as in a browser, a stop can count the `work`
//! done:
//!
#![cfg_attr(all(feature = "parse", feature = "search"), doc = "```")]
#![cfg_attr(not(all(feature = "parse", feature = "search")), doc = "```ignore")]
//! use deduxit::{Limits, linear::{Fragment, Mode, Options, Verdict, prove_within}};
//!
//! let mode = Mode::CLASSICAL.with_mix();
//! let options = Options::default().with_fragment(Some(Fragment::MALL));
//! let limits = Limits::default().with_memory_bytes(Some(64 << 20));
//! let mut budget: u64 = 10_000_000;
//! let sequent = "|- A par B, ~A, ~B".parse()?;
//! let outcome = prove_within(&sequent, mode, &options, &limits, |progress| {
//!     budget = budget.saturating_sub(progress.work);
//!     budget == 0
//! })?;
//! assert!(matches!(outcome.verdict(), Verdict::Proved(_)));
//! assert_eq!(outcome.fragment(), Fragment::MALL);
//! # Ok::<(), deduxit::Error>(())
//! ```
//!
//! # The command's answers
//!
//! [`Settings::default()`](Settings) holds the command's settings, every
//! suite's: [`Settings::ordinary_options`] gives ordinary logic's options
//! for a logic, `settings.linear.search` linear logic's, and
//! `settings.limits` the limits. The command has a clock, and
//! [`Settings::stop`] makes its stop from it: the stop fires at the time
//! limit, but lets linear logic's refutation after the search run, as the
//! command does. A call with these settings and that stop decides what
//! the command decides.
//!
//! The library's own defaults can answer differently. In linear logic
//! `linear::Options::default()` bounds the copies of a `?` formula at
//! three per branch, so that a call without a stop ends, where the
//! command searches without a copy bound until its time limit of two
//! seconds and adds a pool of the machine's other threads after a tenth
//! of a second. [`Settings::deterministic`] keeps the search on one
//! thread, as the command's `--deterministic` does:
//!
#![cfg_attr(all(feature = "parse", feature = "search"), doc = "```")]
#![cfg_attr(not(all(feature = "parse", feature = "search")), doc = "```ignore")]
//! use deduxit::{Settings, linear::{Mode, Verdict, prove_within}};
//! use std::time::Instant;
//!
//! let settings = Settings::default().deterministic();
//! let start = Instant::now();
//! let sequent = "!A |- !A * !A".parse()?;
//! let stop = settings.stop(|| start.elapsed());
//! let outcome = prove_within(&sequent, Mode::CLASSICAL, &settings.linear.search, &settings.limits, stop)?;
//! assert!(matches!(outcome.verdict(), Verdict::Proved(_)));
//! # Ok::<(), deduxit::Error>(())
//! ```
//!
//! # What each suite offers, over JSON
//!
//! [`protocol`] lists each suite's kinds of values and the operations
//! between them, and runs an operation on JSON values. Here a classical
//! sequent is translated into intuitionistic logic, and the translation's
//! promise, that both are valid together or not, is checked:
//!
#![cfg_attr(feature = "protocol", doc = "```")]
#![cfg_attr(not(feature = "protocol"), doc = "```ignore")]
//! use deduxit::{Settings, protocol};
//!
//! let settings = Settings::default().deterministic();
//! let sequent = r#"{"version": 8, "formulas": [{"V": 0}, {"¬": 0}, {"∨": [0, 1]}],
//!     "atoms": ["a"], "left": [], "right": [2], "logic": "classical"}"#;
//! let glivenko = r#"{"translation": "glivenko"}"#;
//! let translated =
//!     protocol::run("ordinary.translate", &[sequent], glivenko, &settings, |_| false)?;
//! let text = protocol::summary("ordinary.sequent", &translated.value, &settings.limits)?;
//! assert_eq!(text, "⊢ ¬¬(a ∨ ¬a)");
//! let check = protocol::check(
//!     "ordinary.translate", &[sequent], glivenko, &translated.value, &settings, |_| false,
//! )?;
//! assert_eq!(check.status, protocol::Status::Held);
//! # Ok::<(), deduxit::Error>(())
//! ```
//!
//! # Write your own engine
//!
//! Start from the manual's chapter [Write your own
//! engine](https://deduxit.github.io/deduxit/manual/own-engine.html),
//! which builds one step by step; the guide's reference has the same
//! under "Writing your own engine"
//! ([`llms-full.txt`](https://deduxit.github.io/deduxit/llms-full.txt)).
//! A search for linear logic written outside the crate implements
//! [`linear::search::Decide`] and runs through
//! [`linear::search::prove_with`], which does around it what the crate
//! does around its own engines: it refuses what no engine searches, counts
//! the engine's work against the limits, checks its proof with the crate's
//! checker and its refutation with [`linear::Disproof::check`]'s checks,
//! and refutes the goal itself where the engine cannot. The engine reads a
//! goal's occurrences ([`linear::Goal::occurrences`]) in its
//! forest, pairs literals with [`linear::Forest::dual_literals`] and builds
//! its proof with [`linear::Proof::build`]. This one searches MLL
//! backwards, on a sequent built without the parser
//! ([`linear::Formulas`]):
//!
//! ```
//! use deduxit::linear::search::{Decide, Found, prove_with};
//! use deduxit::linear::{
//!     Counter, Forest, Formulas, Fragment, Goal, Kind, Member, Mode, Node, NotTaken, OccId,
//!     Options, Proof, ProofNode, ProofNodeId, Refutation, Sequent, Statistics, Verdict,
//! };
//! use deduxit::{Error, Limits, Reason};
//!
//! /// A backward search for MLL in classical mode: a `⅋` first, then an
//! /// axiom, then every way to share the rest between the two sides of a `⊗`.
//! struct Mll;
//!
//! /// The caller's stop fired, or the work passed its bound.
//! struct Stopped;
//!
//! /// The search of one goal: the proof's nodes so far, and the stop.
//! struct Search<'a> {
//!     forest: &'a Forest,
//!     nodes: Vec<ProofNode>,
//!     tried: u64,
//!     stop: &'a mut dyn FnMut(u64) -> bool,
//! }
//!
//! impl Search<'_> {
//!     /// Returns the node that proves `goal`, `None` where it has no proof.
//!     fn prove(&mut self, goal: &[OccId]) -> Result<Option<ProofNodeId>, Stopped> {
//!         self.tried += 1;
//!         // One unit of work a goal, which the limits count.
//!         if (self.stop)(1) {
//!             return Err(Stopped);
//!         }
//!         let forest = self.forest;
//!         let without = |i: usize| {
//!             let mut rest = goal.to_vec();
//!             rest.remove(i);
//!             rest
//!         };
//!         if let Some(i) = goal.iter().position(|&o| forest.kind(o) == Kind::Par) {
//!             let mut premise = without(i);
//!             premise.extend(forest.left(goal[i]).into_iter().chain(forest.right(goal[i])));
//!             let found = self.prove(&premise)?;
//!             return Ok(found.map(|p| self.push(ProofNode::Par(Member::from(goal[i]), p))));
//!         }
//!         if let [a, b] = *goal
//!             && forest.dual_literals(a, b)
//!         {
//!             return Ok(Some(self.push(ProofNode::Ax(Member::from(a), Member::from(b)))));
//!         }
//!         for (i, &tensor) in goal.iter().enumerate() {
//!             let (Kind::Tensor, Some(left), Some(right)) =
//!                 (forest.kind(tensor), forest.left(tensor), forest.right(tensor))
//!             else {
//!                 continue;
//!             };
//!             let rest = without(i);
//!             for mask in 0..1_u32 << rest.len() {
//!                 let (mut first, mut second) = (vec![left], vec![right]);
//!                 for (j, &o) in rest.iter().enumerate() {
//!                     if mask >> j & 1 == 1 { first.push(o) } else { second.push(o) }
//!                 }
//!                 let (Some(l), Some(r)) = (self.prove(&first)?, self.prove(&second)?) else {
//!                     continue;
//!                 };
//!                 return Ok(Some(self.push(ProofNode::Tensor(Member::from(tensor), l, r))));
//!             }
//!         }
//!         Ok(None)
//!     }
//!
//!     /// Adds a node, after its premises, and returns its id.
//!     fn push(&mut self, node: ProofNode) -> ProofNodeId {
//!         self.nodes.push(node);
//!         ProofNodeId::new(u32::try_from(self.nodes.len() - 1).expect("a small proof"))
//!     }
//! }
//!
//! impl Decide for Mll {
//!     fn name(&self) -> &'static str {
//!         "mll"
//!     }
//!
//!     fn counters(&self) -> &'static [Counter] {
//!         const COUNTERS: &[Counter] =
//!             &[Counter::new("nodes", "goals tried", "the goals the search tried"), Counter::WORK];
//!         COUNTERS
//!     }
//!
//!     fn admits(&self, goal: Goal<'_>, mode: Mode) -> Result<(), NotTaken> {
//!         let forest = goal.forest();
//!         let fragment = forest.sequent().fragment();
//!         if !Fragment::MLL.contains(fragment) {
//!             return Err(NotTaken::fragment(Fragment::MLL, fragment));
//!         }
//!         if mode != Mode::CLASSICAL {
//!             return Err(NotTaken::mode(mode));
//!         }
//!         // The masks of a split hold 16 formulas at most.
//!         if forest.ids().filter(|&o| forest.atom(o).is_some()).count() > 16 {
//!             return Err(NotTaken::Shape);
//!         }
//!         Ok(())
//!     }
//!
//!     fn decide(
//!         &self,
//!         goal: Goal<'_>,
//!         _: Mode,
//!         _: &Options,
//!         limits: &Limits,
//!         statistics: &mut Statistics,
//!         stop: &mut dyn FnMut(u64) -> bool,
//!     ) -> Result<Found, Error> {
//!         let forest = goal.forest();
//!         let mut search = Search { forest, nodes: Vec::new(), tried: 0, stop };
//!         let found = search.prove(&goal.occurrences());
//!         statistics.nodes = search.tried;
//!         match found {
//!             Err(Stopped) => Ok(Found::Unknown(Reason::Stopped)),
//!             // The search tried every rule: the goal has no proof.
//!             Ok(None) => Ok(Found::Unprovable(None)),
//!             Ok(Some(root)) => {
//!                 let proof = Proof::build(forest.clone(), search.nodes, root, limits, |_| false)?;
//!                 Ok(Found::Proved(Box::new(proof)))
//!             }
//!         }
//!     }
//! }
//!
//! // A ⊗ B ⊢ B ⊗ A and A ⊗ B ⊢ A.
//! let sequent = |swapped: bool| {
//!     let mut formulas = Formulas::default();
//!     let (a, b) = (formulas.atom("A")?, formulas.atom("B")?);
//!     let both = formulas.add(Node::Tensor(a, b))?;
//!     let right = if swapped { formulas.add(Node::Tensor(b, a))? } else { a };
//!     Sequent::new(formulas, vec![both], vec![right])
//! };
//! let (options, limits) = (Options::default(), Limits::default());
//!
//! let forest = Forest::new(&sequent(true)?)?;
//! let goal = Goal::conclusion(&forest);
//! let outcome = prove_with(&Mll, goal, Mode::CLASSICAL, &options, &limits, |_| false)?;
//! assert!(matches!(outcome.verdict(), Verdict::Proved(_)));
//! assert!(outcome.is_checked());
//! assert_eq!(outcome.engine().name(), "mll");
//!
//! // The search finds no proof, and the front door says why: B is left over.
//! let forest = Forest::new(&sequent(false)?)?;
//! let goal = Goal::conclusion(&forest);
//! let outcome = prove_with(&Mll, goal, Mode::CLASSICAL, &options, &limits, |_| false)?;
//! let Verdict::Unprovable(disproof) = outcome.verdict() else {
//!     panic!("A ⊗ B ⊢ A has no proof");
//! };
//! assert!(matches!(disproof.refutation(), Refutation::Unbalanced(_)));
//!
//! // The engine does not take an intuitionistic goal.
//! let refused = prove_with(&Mll, goal, Mode::INTUITIONISTIC, &options, &limits, |_| false);
//! assert_eq!(refused.unwrap_err().code(), "engine_refused");
//! # Ok::<(), deduxit::Error>(())
//! ```
//!
//! A logic of your own needs no engine: write its rules as a rule file
//! ([`rules::Calculus`], read with the feature `serde`), build a derivation in them
//! ([`rules::Derivation`]), and [`rules::Derivation::check`] says whether
//! every node is an instance of the rule it names. The exports draw it as
//! any derivation ([`rules::Drawing`]). Here is Hilbert's calculus of
//! implication and its proof of `a → a`:
//!
#![cfg_attr(all(feature = "serde", feature = "export"), doc = "```")]
#![cfg_attr(not(all(feature = "serde", feature = "export")), doc = "```ignore")]
//! use deduxit::rules::{Calculus, Derivation, Drawing, Node, Step};
//! use deduxit::{Limits, export::latex, wire};
//!
//! // The axioms K and S, and modus ponens.
//! const HILBERT: &str = r#"{"version": 15, "name": "Hilbert",
//!   "connectives": [{"name": "→", "arity": 2, "associativity": "right"}],
//!   "sequent": [{"name": "formula", "discipline": "multiset", "least": 1, "most": 1}],
//!   "variables": {"formula": ["A", "B", "C"]},
//!   "rules": [
//!     {"name": "K", "conclusion": {"formula": [["→", "A", ["→", "B", "A"]]]}},
//!     {"name": "S", "conclusion": {"formula": [["→", ["→", "A", ["→", "B", "C"]],
//!                                               ["→", ["→", "A", "B"], ["→", "A", "C"]]]]}},
//!     {"name": "MP", "premises": [{"formula": [["→", "A", "B"]]}, {"formula": ["A"]}],
//!      "conclusion": {"formula": ["B"]}}]}"#;
//!
//! let limits = Limits::default();
//! let mut file = serde_json::Deserializer::from_str(HILBERT);
//! let hilbert: Calculus = wire::upgrade(&mut file, &limits)?;
//!
//! // ⊢ a → a from S, K and K.
//! let mut derivation = Derivation::of(&hilbert);
//! let terms = derivation.terms_mut();
//! let a = terms.atom("a", "formula")?;
//! let a_a = terms.apply("→", &[a, a])?;
//! let a_aa = terms.apply("→", &[a, a_a])?;
//! let aa_a = terms.apply("→", &[a_a, a])?;
//! let a_aa_a = terms.apply("→", &[a, aa_a])?;
//! let then = terms.apply("→", &[a_aa, a_a])?;
//! let s = terms.apply("→", &[a_aa_a, then])?;
//! let s = derivation.push(Node::new(&[vec![s]], Step::Rule("S")))?;
//! let k = derivation.push(Node::new(&[vec![a_aa_a]], Step::Rule("K")))?;
//! let first = derivation.push(Node::new(&[vec![then]], Step::Rule("MP")).premises(&[s, k]))?;
//! let k = derivation.push(Node::new(&[vec![a_aa]], Step::Rule("K")))?;
//! derivation.push(Node::new(&[vec![a_a]], Step::Rule("MP")).premises(&[first, k]))?;
//! derivation.check(&hilbert, &limits, |_| false)?;
//!
//! // `a` alone is no instance of K.
//! let mut wrong = Derivation::of(&hilbert);
//! let a = wrong.terms_mut().atom("a", "formula")?;
//! wrong.push(Node::new(&[vec![a]], Step::Rule("K")))?;
//! let error = wrong.check(&hilbert, &limits, |_| false).unwrap_err();
//! assert_eq!(error.code(), "invalid_derivation");
//!
//! let drawing = Drawing::new(&hilbert, &derivation, &limits)?;
//! let tex = latex::to_string(&drawing, &latex::Options::default())?;
//! assert!(tex.starts_with(r"\begin{prooftree}"));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! # Errors
//!
//! Every call that can fail, in every suite, returns an [`Error`], or a
//! more specific error that converts into one without loss. A checker's
//! fault names its place as data: [`Error::InvalidDerivation`] the node
//! of a derivation of LK or LJ, of a modal calculus or of a rule file,
//! [`Error::InvalidModel`] the world of a Kripke model,
//! [`Error::InvalidStructure`] the world and symbol of a finite structure;
//! [`Error::IllTyped`] says why a lambda-term has no type, and
//! [`Error::Step`] why a session refused a step. A `ParseError` is text
//! that the suite's reader cannot read. Linear logic adds types
//! of its own:
//! - a [`CheckError`](linear::CheckError) when a proof fails the checker
//!   ([`Invalid`](linear::CheckError::Invalid)) or its check was refused
//!   ([`Refused`](linear::CheckError::Refused));
//! - a [`NetError`](linear::nets::NetError) for a proof structure;
//! - a [`ShapeError`](linear::ShapeError) for a sequent with no
//!   intuitionistic reading.
//!
//! [`Error::kind`] says what sort of failure it is. A call that a bound or
//! the stop ended is a refusal ([`ErrorKind::is_refusal`], with the
//! [`Refusal`]), never a fault of its input. [`Error::code`] is a stable
//! name that a program can branch on.
//!
//! Linear logic's messages name occurrences by number. `describe`, given
//! the forest or other value that the numbers belong to (an [`Owner`]),
//! prints them as formulas ([`Described`]).
//!
//! # Syntax and JSON
//!
//! Each suite's sequent says how it is written: the text that
//! `"…".parse()` reads and `Display` writes, and its JSON
//! ([`ordinary::Sequent`], [`linear::Sequent`], [`modal::Sequent`]);
//! [`lambda::Term`] says the same of a term, and [`rules::Calculus`] of a
//! rule file. The JSON forms are the interchange format of the command,
//! of front ends and of files; each value's is described on its type, an
//! outcome's on each suite's `Outcome`, a proof's on
//! [`Proof`](linear::Proof), a session's on each `Interactive`.
//!
//! # Features
//!
//! On by default:
//! - `parse`: the text syntaxes, the LLTP reader `linear::lltp`, the
//!   reader of coverability problems `linear::mist` and the TPTP reader
//!   `ordinary::read_tptp` with
//!   `ordinary::tptp_text`, which decodes a file's bytes for it;
//! - `search`: the crate's searches, the engines of every suite and the
//!   calls that run them: `linear::prove`, `prove_within` and
//!   `prove_goal`, the batch's `run` and `prove`, `ordinary::decide` and
//!   its methods (`ljt`, `connection`, `resolution`, `normal::normalize`,
//!   `negative::compare`, `interpolant`), `modal::decide` and
//!   `lambda::inhabit` and `enumerate`. Without it the crate is the data
//!   model, the readers, the checkers of proofs, derivations,
//!   countermodels and refutations, and the exports: a program that
//!   brings its own engine runs it through [`linear::search::prove_with`],
//!   whose proofs and refutations the checkers judge, and builds about a
//!   third faster. Resolution and interpolation, which search as they
//!   check, and the reader of an outcome decided by LJT or the connection
//!   prover need it;
//! - `serde`: the JSON forms, through serde;
//! - `interactive`: `Interactive`, proving step by step (it needs
//!   `search`, whose engines close a goal);
//! - `export`: LaTeX, Typst and SVG under [`export`], and `rocq`: the
//!   Rocq certificates;
//! - `sat`: the SAT solver batsat, with which `ordinary::sat` decides
//!   classical, intuitionistic and minimal logic (it needs `search`);
//! - `protocol`: `protocol`, what each suite offers as data, run over JSON
//!   with `serde_json`, and `workspace`, values linked by its operations
//!   (it needs `serde`, `parse` and `interactive`).
//!
//! Off by default:
//! - `parallel`: the search on a pool of
//!   [`Options::jobs`](linear::Options::jobs) threads, and a pool kept
//!   across searches, `linear::search::Pool` (it needs `search`); never
//!   for WebAssembly;
//! - `png` and `pdf`: the SVG drawings rendered (each turns `export` on).
//!
//! An item that needs a feature says so. Every feature but `parallel`
//! builds for `wasm32-unknown-unknown`: without `parallel` the crate
//! starts no thread, it never reads a clock, and it takes its time limits
//! as a caller's stop. No feature is removed within a 0.y version.
//!
//! # Stability
//!
//! The API follows semantic versioning as Cargo reads it below 1.0: a
//! breaking change raises the second number.
//!
//! Every public enum, and every struct with public fields that may grow,
//! is `#[non_exhaustive]`. The enums of the calculus are closed on
//! purpose, so that a match over them stops compiling when the calculus
//! grows: `Node`, `Kind`, `ProofNode`, `Rule`, [`Verdict`](linear::Verdict),
//! `Branch`, `Sign`, `linear::Polarity`, `Position`, those of
//! [`ordinary`]'s derivations, a lambda-term's nodes and types, and
//! `Visit`, the stops of a walk.
//!
//! The JSON forms are promised by their wire level (the module `wire`,
//! feature `serde`), not by the crate's version. Display text, the
//! defaults' numbers and the engines' counters are not promised. The
//! repository's changelog lists what each release changed.

/// The hash-consed arena of formulas that ordinary and modal logic share.
mod arena;
/// The error types of this crate.
mod errors;
pub mod export;
/// The walks over a proof in progress as a tree of inferences, for the
/// interactive sessions.
#[cfg(feature = "interactive")]
mod goal_tree;
/// The hash tables of this crate.
mod hash;
pub mod kripke;
pub mod lambda;
pub mod limits;
pub mod linear;
/// The count of the bytes a long call holds, against its memory bound.
mod memory;
pub mod modal;
/// Atom names: identifiers of the text syntax that no keyword takes.
mod name;
pub mod notation;
pub mod ordinary;
#[cfg(feature = "protocol")]
pub mod protocol;
pub mod rules;
/// Reading a witness term typed as text, for the interactive sessions.
#[cfg(feature = "interactive")]
mod witness;
/// The supertraits that keep the crate's public traits to its own types.
mod sealed {
    /// Seals [`Owner`](crate::Owner): only the crate's types own the
    /// occurrences its errors name.
    #[expect(
        unnameable_types,
        reason = "a sealing supertrait is public, so that it may bound a public trait, and unnameable, so that no other crate implements it"
    )]
    pub trait Owner {
        /// Returns the occurrence of every vertex the owner's errors name,
        /// where its vertices are no occurrences: a structure with boxes.
        fn vertices(&self) -> Option<&[crate::linear::occurrences::OccId]> {
            None
        }

        /// Returns the mode the owner records, whose reading writes the
        /// formulas of its errors.
        fn mode(&self) -> Option<crate::linear::Mode> {
            None
        }

        /// Returns the instance table of the members past the forest
        /// that the owner's errors name.
        fn instances(&self) -> Option<&crate::linear::Instances> {
            None
        }
    }

    /// Seals [`Readable`](crate::wire::Readable): only the crate's forms
    /// are read at a wire level.
    #[cfg(feature = "serde")]
    #[expect(
        unnameable_types,
        reason = "a sealing supertrait is public, so that it may bound a public trait, and unnameable, so that no other crate implements it"
    )]
    pub trait Readable {}

    /// Seals [`Net`](crate::linear::nets::cut::Net): only the crate's structures
    /// have their cuts eliminated, by the steps this trait takes.
    #[expect(
        unnameable_types,
        reason = "a sealing supertrait is public, so that it may bound a public trait, and unnameable, so that no other crate implements it"
    )]
    pub trait Net: Sized {
        /// Returns the cut links, each from its end in a cut formula's
        /// tree.
        fn cut_links(&self) -> &[(crate::linear::nets::VertexId, crate::linear::nets::VertexId)];

        /// Decides whether the structure is a proof net.
        fn check(
            &self,
            stop: &mut dyn FnMut(crate::limits::Progress) -> bool,
        ) -> Result<(), crate::linear::nets::NetError>;

        /// Reduces the cut link `cut` of a proof net and returns the
        /// structure made, unchecked, and the step, within the bound of
        /// `options` on vertices and `limits.memory_bytes`.
        fn reduce(
            &self,
            cut: (crate::linear::nets::VertexId, crate::linear::nets::VertexId),
            options: &crate::linear::proofs::cut::Options,
            limits: &crate::Limits,
        ) -> Result<(Self, crate::linear::nets::cut::Step), crate::Error>;
    }
}
/// Serde support for the crate's data.
#[cfg(feature = "serde")]
mod serialize;
#[cfg(feature = "interactive")]
pub mod session;
pub mod settings;
pub mod terms;
#[cfg(feature = "parse")]
pub mod tptp;
/// Unification of first-order terms with metavariables, for the
/// interactive sessions and first-order resolution.
#[cfg(any(feature = "interactive", feature = "sat"))]
mod unify;
pub mod view;
#[cfg(feature = "serde")]
pub mod wire;
#[cfg(feature = "protocol")]
pub mod workspace;

#[cfg(feature = "parse")]
pub use errors::ParseError;

#[cfg(feature = "interactive")]
pub use errors::WitnessFault;
pub use errors::{Backwards, Described, Error, ErrorKind, Owner, RefusedStep, StepFault};
pub use limits::progress::{Phase, Progress};
pub use limits::reason::Reason;
pub use limits::refusal::Refusal;
pub use limits::resources::Limits;
pub use settings::clock::Clock;
pub use settings::values::Settings;
