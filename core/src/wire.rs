// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The wire forms: how a value crosses a process boundary, as JSON or any
//! format serde writes, and the rule that keeps a stored document
//! readable by later releases. Needs the cargo feature `serde` (on by
//! default).
//!
//! # The level
//!
//! Every top-level document starts with `"version": n`, the lowest wire
//! level whose reader understands all of it. [`LEVEL`] is the highest
//! level this build reads and writes. The writer computes the level from
//! the content, so a value that a later release represents as this one
//! does keeps its bytes.
//!
//! | level | what it adds | what is written at it |
//! |---|---|---|
//! | 1 | the forms of 0.1.0 | every document that no row below names |
//! | 2 | the classical refutation, `{"kind": "classical", "assignment": […]}`; the ordered modes: `"mode": "cyclic"`, `"lambek"` and `"lambek-star"`, the rules of the Lambek calculus's divisions, and `"order": "cyclic"` in a proof structure | a disproof or unprovable outcome that holds a classical refutation; a document of an ordered mode |
//! | 3 | the refutation by a saturated set, `{"kind": "saturated", "positive": […], "sequents": […]}` | a disproof or unprovable outcome that holds one |
//! | 4 | the proof structure with boxes, whose `"vertices"` key makes its links name vertices, not occurrences | every such structure; the reader of a proof structure refuses a document with that key |
//! | 5 | the intuitionistic sequent, a form whose terms are the connectives of intuitionistic linear logic | every such sequent |
//! | 6 | the cut: a sequent's cut formulas, `"cuts": […]`, without which a proof's cut nodes would name occurrences past its forest, and the proof's tag `cut` | a document whose sequent holds a cut formula: a proof with a cut, the record of a cut elimination |
//! | 7 | the first-order sequent: `"symbols"`, `"fo"`, `"binders"`, an atom as `{"P": [symbol, [terms]]}`, the terms `∀` and `∃` | a document whose sequent is first-order |
//! | 8 | the forms of ordinary logic: a sequent, a derivation of LK or LJ, the outcome of deciding a sequent, a proof in progress | each of those |
//! | 9 | LJ's cut, `"rule": "cut"` | an ordinary derivation, outcome or proof in progress that holds a cut |
//! | 10 | a sequent valid by a clausal proof, `"clausal_proof": {…}` in place of the derivation | an ordinary outcome that holds one, before level 12 |
//! | 11 | the refutation by the basis of a backward search, `{"kind": "basis", "body": …, "classes": […], "markings": […]}` | a disproof or unprovable outcome that holds one |
//! | 12 | the ordinary outcome's search as an object tagged by its method, `"search": {"method": "embedding", "translation": …, "image": {…}}`, `{"method": "ljt", "statistics": {…}}` or `{"method": "sat", …}`, the image's whole outcome under the embedding; a valid outcome without `derivation` or `clausal_proof` rests on the image's proof | every ordinary outcome |
//! | 13 | the Kripke model, `{"worlds": [{"atoms": […], "falsity": true, "arrows": […]}, …], "world": n}`, a form of its own (an ordinary outcome holds one as `countermodel.model`, beside the sequent it refutes, a key a reader of level 12 ignores without misreading, so the outcome stays at 12) | a model |
//! | 14 | the truth table and the tableau of a classical sequent, documents of their own and the `search` of an ordinary outcome decided by `table` or `tableau` | a truth table, a tableau, an outcome of either method |
//! | 15 | a calculus given as data: the rule file, and the derivation in such a calculus | a rule file, a derivation of [`rules`](crate::rules) |
//! | 16 | a classical sequent's negative translations compared, and an interpolation, each holding ordinary outcomes nested without `version` and `deduxit`; written only | a comparison of translations, an interpolation |
//! | 17 | a session of step-by-step proving in a calculus given as data: the rule file, the terms, the scopes, the nodes from the conclusion up and the steps | a session of [`rules`](crate::rules) (feature `interactive`) |
//! | 18 | a session in a calculus given as data with lines a forward step derived: a node's `line`, and a goal's `cites` | a session of [`rules`](crate::rules) that holds such a line (feature `interactive`) |
//! | 19 | a workspace of linked values: the values, each its kind's document whole; the nodes, given or made by a recipe; the records of runs; the log of edits | a workspace (`workspace`, feature `protocol`) |
//! | 20 | the forms of modal logic: a sequent with the formulas `{"□": a}` and `{"◇": a}` beside those of ordinary logic, and the outcome of deciding one | a sequent of [`modal`](crate::modal) whose formulas, used or not, hold `□` or `◇` (one without is written at level 8, as the ordinary sequent it is); every modal outcome |
//! | 21 | a classical sequent's normal form with its steps and the claims of its promise decided, each outcome nested without `version` and `deduxit`; written only | a normal form |
//! | 22 | resolution: a set of clauses with the resolvents of a refutation, and a set decided by saturation or DPLL with its evidence and DPLL's trace (written only) | a refutation of [`ordinary::resolution`](crate::ordinary::resolution), a clause set decided |
//! | 23 | the lambda-term: its calculus, its atoms, types and variables, and its nodes, `{"calculus": "simple", "atoms": […], "types": […], "variables": [{"type": 0, "name": "x"}], "context": […], "goal": 1, "nodes": […], "root": 1}` | a term of [`lambda`](crate::lambda) |
//! | 24 | a type's terms listed and counted, and whether a type has a term (written only): `{"count": {"kind": "exactly", "count": 2}, "terms": [term, …]}` and `{"verdict": "inhabited", "term": term}` | [`lambda::Inhabitants`](crate::lambda::Inhabitants), [`lambda::Inhabitation`](crate::lambda::Inhabitation) |
//! | 25 | the first-order forms of ordinary logic: the formulas `{"∀": a}` and `{"∃": a}`, the names of their variables as `binders`, and the first-order sequent's `symbols`, `fo` and predicate atoms `{"P": [symbol, [terms]]}` | a sequent or derivation of [`ordinary`](crate::ordinary) whose formulas have a binder or a predicate with arguments |
//! | 26 | the finite model search: its search `{"method": "models", "statistics": {…}}`, its reason `{"kind": "model_size", "size": 6}`, and a finite structure's function tables, `"functions": [["f", [1, 0]]]`, each function symbol with arguments by name with the values of its argument tuples in lexicographic order | an ordinary outcome of that search, one unknown for that reason, and one whose structure interprets a function symbol with arguments |
//! | 27 | a Kripke model with growing domains, `"kripke_structure": {"sequent": {…}, "model": {"worlds": [{"size": 1, "functions": […], "predicates": […], "falsity": true, "arrows": [1]}], "constants": […], "world": 0}}`, and the reason `{"kind": "kripke_size", "worlds": 4, "size": 6}` | an ordinary outcome refuted by one, or unknown for that reason |
//! | 28 | Herbrand's theorem applied: the clausal form with its steps, the ground instances, the SAT solver's outcome on them and the derivation built from them, each outcome nested without `version` and `deduxit`; written only | [`ordinary::herbrand::Herbrand`](crate::ordinary::herbrand::Herbrand) (feature `sat`) |
//! | 29 | first-order resolution: a sequent's clausal form with its steps, its clauses as text, and the refutation's inferences (resolution, factor or paramodulation, the parents, the literals, the unifier as text, the clause made) with the derivation of LK read back from it; written only | [`ordinary::resolution::first_order::FirstOrder`](crate::ordinary::resolution::first_order::FirstOrder) (feature `sat`) |
//! | 30 | an untyped lambda-term, without `atoms`, `types`, `goal` and its variables' `type`, and a term's reduction by β: the term reached nested without `version`, each step's redex and how it ended; the reduction written only | [`lambda::Term`](crate::lambda::Term), [`lambda::Reduction`](crate::lambda::Reduction) |
//! | 31 | a term of System F: the types `forall` with the name it is printed with, `bound` by its index and `variable`, the nodes `type_lambda` and `type_apply`, and the term's `type_variables`; a reduction of one | [`lambda::Term`](crate::lambda::Term), [`lambda::Reduction`](crate::lambda::Reduction) |
//! | 32 | the forms 0.9.0 changed: the names `untyped-linear`, `untyped-affine`, `system-f`, `system-f-linear` and `system-f-affine` of a lambda-term's calculus and `normal-order` and `applicative-order` of a reduction's strategy, which the levels below spell with `_` and a reader reads in a document below 32; the bounds of ordinary logic's methods in a workspace's settings under `ordinary` (`ordinary.path_length`, `ordinary.restricted_backtracking`, `ordinary.model_size`, `ordinary.model_worlds`), which a workspace below it keeps under `search`, and a reader moves on reading; a workspace's settings keys by the tables of 0.9.0, the linear suite's under `linear` (`linear.search`, `linear.batch`, `linear.input`, `linear.cut`), the formats' under `export` and the session's under `session`, which a workspace below it names `search`, `batch`, `input`, `cut`, `styles` and `interactive`, and a reader renames on reading; first-order resolution's `not_read_back` as the error's form, `{"code", "kind", "message", "details"}`, where level 29 wrote its message as a string (written only); a refused run's error as 0.9.0 writes it, one code `step` for a refused step and a fault's place in its `details` | a workspace whose recipes or records read those bounds or a key so renamed: a decision, an interpolation or a resolution of ordinary logic, a search or a drawing of any suite; a workspace whose record holds a refusal; first-order resolution whose refutation was not read back; a lambda-term of a calculus whose name has a `-` (`untyped-linear`, `untyped-affine`, `system-f`, `system-f-linear`, `system-f-affine`), which the levels below spell with `_`, and every reduction, its strategy's name `normal-order` or `applicative-order` |
//!
//! A reader refuses a document above its level by name ([`Error::UnsupportedVersion`],
//! code `unsupported_version`). It does so before reading the other keys
//! when `version` comes first, as the writer puts it. A document without
//! `version` reads as level 1. Nested values carry no `version`.
//!
//! These raise the level: a new tag; a new value of an enumeration that a
//! reader refuses when it does not know it (a mode, a criterion, the kind
//! of a refutation or a reason); a key whose presence changes what the
//! other keys mean. A key that an older reader may ignore without
//! misreading (a counter, an error's detail) does not.
//!
//! # Reading
//!
//! [`upgrade`] is the one reader of every form. It reads a document of any
//! level up to [`LEVEL`] as a value of this release, and counts every
//! sequent's occurrences against `limits.occurrences` before anything
//! unfolds. An older level would be read through one step per level that
//! changed a form; no level has changed one, since each only added kinds,
//! modes, forms, keys, tags or a rule. [`Within`] does the same as a serde
//! seed, for a value nested in a document of the caller's. The plain
//! `Deserialize` impls read within the default [`Limits`].
//!
//! A data form (a sequent, a proof, a structure, a session) ignores the
//! keys it does not know, which lets an outcome be read as a proof. An
//! options form refuses them by name. The keys every level-1 value has
//! are required, so a document of another shape is refused naming the key
//! ([`Error::Json`]). Documents from before 0.1.0 (with the keys `ids`,
//! `var_dict` or `proof`, or a mode as an object of flags) are not read.
//!
//! # The forms
//!
//! Enumerations are written by name, never by number. Integers are exact
//! in JavaScript: a bound past 2⁵³ is written `null`, and a count that
//! saturates is written `u64::MAX`, meaning "at least". The examples use
//! `A, A -o B |- B`, which is `⊢ ~A, A ⊗ ~B, B` one-sided:
//!
//! - **Sequent**: `{"version": 1, "terms": [{"D": 0}, {"V": 0}, {"D": 1},
//!   {"⊗": [1, 2]}, {"V": 1}], "roots": [0, 3, 4], "atoms": ["A", "B"],
//!   "antecedents": 2}`, see [`Sequent`](crate::linear::Sequent).
//! - **Proof**: `{"version": 1, "sequent": {…}, "nodes": [{"ax": [0, 2]},
//!   {"ax": [3, 4]}, {"⊗": [1, 0, 1]}], "mode": "classical"}`, with `goal`
//!   for a proof of a goal off the roots, see [`Proof`](crate::linear::Proof). A
//!   proof with cuts is written at level 6: its sequent holds `"cuts": […]`
//!   and a cut node is `{"cut": [a, l, r]}`, `a` the occurrence of the cut
//!   formula. A proof of a first-order sequent is written at level 7, as
//!   its sequent is: the nodes `{"∀": [m, a, p]}` (a member, its
//!   eigenvariable, the premise) and `{"∃": [m, w, p]}` (a member, its
//!   witness, a term, the premise), and `"instances": {"members":
//!   [[occurrence, frame], …], "frames": [[parent, term], …], "terms":
//!   […]}`, the members past the forest, the frames with the innermost
//!   binder's term first and `null` past the outermost, and the proof's
//!   terms numbered on from the sequent's `fo`, an eigenvariable `{"E":
//!   k}`; see [`Instances`](crate::linear::Instances).
//! - **Disproof**: `{"version": 1, "sequent": {…}, "mode": "classical",
//!   "refutation": {"kind": "unbalanced", "atom": 0, "least": 2, "most":
//!   2}}`, with `goal` for a goal off the roots, see
//!   [`Disproof`](crate::linear::Disproof).
//! - **Proof structure**: `{"version": 1, "sequent": {…}, "mix": false,
//!   "links": [[0, 2], [3, 4]]}`, see
//!   [`ProofStructure`](crate::linear::nets::ProofStructure). A structure with cut
//!   links is written at level 6, its sequent holding the cut formulas:
//!   `"cuts": [[2, 5]]`, each cut link by its two vertices, a key written
//!   only where there are cut links, as in a structure with boxes.
//! - **Proof structure with boxes**: `{"version": 4, "sequent": {…},
//!   "mix": false, "vertices": [[3, 1, 1], …], "links": [[2, 3]],
//!   "weakenings": []}`: the roots are vertices `0` to `r − 1`, then each
//!   of `vertices` as `[occurrence, parent, box]`, `box` the `!` vertex of
//!   its innermost box or `null`; `links` and `weakenings` (a `?` vertex
//!   without copies and the literal it hangs on) name vertices; see
//!   [`MellStructure`](crate::linear::nets::MellStructure). With cut links it is
//!   written at level 6, an end of a cut link `[occurrence, null, box]`.
//! - **Intuitionistic sequent**: `{"version": 5, "terms": [{"V": 0},
//!   {"V": 1}, {"⊸": [0, 1]}], "atoms": ["A", "B"], "hypotheses": [2,
//!   0], "goal": 1}` for `A ⊸ B, A ⊢ B`: the terms `V`, `1`, `0`, `⊤`,
//!   `⊗`, `⊸` (the antecedent first), `&`, `⊕` and `!`, every operand
//!   before its term; see [`IllSequent`](crate::linear::IllSequent). With the
//!   quantifiers `∀` and `∃` and the first-order keys it is written at
//!   level 7, as the one-sided sequent is.
//! - **First-order sequent**: `{"version": 7, "terms": [{"D": 0}, {"∃":
//!   0}, {"V": 1}], "roots": [1, 2], "atoms": [{"P": [0, [0]]},
//!   {"P": [0, [1]]}], "symbols": [["p", 1], ["a", 0]], "fo": [{"B": 0},
//!   {"F": [1, []]}], "binders": ["x"], "antecedents": 1}` for `forall x.
//!   p(x) |- p(a)`: `symbols` each a name with its arity, `fo` the terms
//!   (`B` a bound variable, the innermost binder's `0`; `F` a symbol
//!   applied to terms of `fo`, each before its term), every atom a
//!   predicate applied to terms, a binder as `{"∀": body}` or `{"∃":
//!   body}`, and `binders` the variables' names, one per binder in the
//!   order of the terms.
//! - **Session**: `{"version": 1, "sequent": {…}, "mode":
//!   "intuitionistic", "inferences": […], "history": […]}`. A session
//!   started from a classical sequent as written
//!   (`Interactive::of_classical`, which the web bindings call for a
//!   typed sequent and the command never does), and one read from a
//!   document that has the key, also has `"written": {"inputs": […],
//!   "implications": […]}`, a key that raises no level, since a reader
//!   that ignores it reads the session as it is and draws it one-sided.
//!   A session of a first-order sequent is written at level 7 and has
//!   `"instances": {"members", "frames", "terms", "eigens"}`, as a proof's
//!   with the steps' open witnesses `{"M": k}` among the terms, and where
//!   they are not empty `metas` (the level each witness was made at),
//!   `constants`, `bindings` (`[witness, term, step]`) and `marks` (where
//!   the table stood before each step that added to it); see
//!   `Interactive` (feature `interactive`).
//! - **Ordinary sequent**: `{"version": 8, "formulas": [{"V": 0}, {"V":
//!   1}, {"→": [0, 1]}], "atoms": ["a", "b"], "left": [2, 0], "right": [1]}`
//!   for `a → b, a ⊢ b`: the formulas `V`, `⊤`, `⊥`, `¬`, `∧`, `∨`, `→`
//!   and `↔`, every operand before its formula, and the two sides as
//!   indices into them; see [`ordinary::Sequent`](crate::ordinary::Sequent).
//! - **Modal sequent**: `{"version": 20, "formulas": [{"V": 0}, {"□":
//!   0}, {"→": [1, 0]}], "atoms": ["p"], "left": [], "right": [2]}` for
//!   `⊢ □p → p`: an ordinary sequent's form with the formulas `□` and
//!   `◇`; see [`modal::Sequent`](crate::modal::Sequent). A system is its
//!   name, `"S4"`; see [`modal::System`](crate::modal::System).
//! - **Modal outcome**: `{"version": 20, "deduxit": "…", "verdict":
//!   "valid", "system": "S4", "statistics": {…}, "sequent": {…},
//!   "derivation": {…}}`, a derivation in the system's labelled calculus
//!   for `valid`, `"countermodel": {"model": {…}}` for `not_valid` where
//!   there is one; see [`modal::Outcome`](crate::modal::Outcome).
//! - **Ordinary derivation**: `{"version": 8, "logic": "intuitionistic",
//!   "sequent": {…}, "inferences": [{"left": [0], "right": [0], "rule":
//!   "ax"}, …, {"left": [2, 0], "right": [1], "rule": "→L", "principal":
//!   ["left", 0], "premises": [0, 1]}]}`: the sequent with every formula
//!   the inferences name, the inferences premises before conclusions and
//!   the root last, each its two sides, its rule's name, its principal
//!   formula's side and position and its premises; reading one checks its
//!   shape (a tree, its root last), and [`Derivation::check`] its rules;
//!   see [`ordinary::Derivation`](crate::ordinary::Derivation).
//!
//!   [`Derivation::check`]: crate::ordinary::Derivation::check
//! - **Ordinary outcome**: `{"version": 12, "deduxit": "0.9.0",
//!   "verdict": "valid", "logic": "classical", "search": {"method":
//!   "embedding", "translation": "affine", "image": {…}}, "derivation":
//!   {…}}`, `verdict` one of `valid`, `not_valid` and `unknown` (with a
//!   `reason` in an outcome's form), `search` tagged by `method`: the
//!   embedding with its translation and the image's outcome (an outcome's
//!   keys without `version` and `deduxit`), or `ljt` or `sat` with that
//!   method's `statistics`; see [`ordinary::Outcome`](crate::ordinary::Outcome).
//!   A valid outcome holds `derivation`, or, valid by a clausal proof (the
//!   SAT solver in classical logic), `"clausal_proof": {"variables": 7,
//!   "clauses": 12, "steps": 3}`, the counts of the proof this crate's
//!   checker accepted, or neither where the image's proof stands without a
//!   derivation. A not-valid outcome that found a Kripke model holds
//!   `"countermodel": {"sequent": {…}, "model": {…}}`, the sequent it
//!   refutes and the model, neither with a `version`. Reading one reads the derivation and the image's proof
//!   or disproof as their own readers do, and refuses an outcome below
//!   level 12 and one valid by a clausal proof, whose counts hold no proof.
//! - **Kripke model**: `{"version": 13, "worlds": [{"atoms": [],
//!   "arrows": [1, 2]}, {"atoms": ["a"]}, {"atoms": ["b"]}], "world": 0}`:
//!   each world's atoms by name, `"falsity": true` where it forces `⊥`,
//!   its arrows to the worlds directly above it by index, and the world
//!   the model is about; see [`kripke::Model`](crate::kripke::Model).
//!   Nested in an ordinary outcome as `countermodel.model` it has no
//!   `version`; the outcome stays at level 12.
//! - **Truth table**: `{"version": 14, "sequent": {…}, "rows": ["TFT…",
//!   …], "falsifying": [2]}`: a row per assignment, from every atom true
//!   to every atom false, each a `T` or `F` per formula of the sequent's
//!   form; reading one computes the table again and refuses rows that
//!   differ; see `ordinary::TruthTable`.
//! - **Tableau**: `{"version": 14, "sequent": {…}, "nodes": [{"lines":
//!   [["T", 0], ["F", 2]], "expands": [0, "∧L"], "children": [1]}, {"lines":
//!   […], "end": {"kind": "closed", "true_line": 3, "false_line": 5}}]}`,
//!   the nodes each before its children; reading one checks the tree's
//!   shape and every index, not the expansions; see `ordinary::Tableau`
//!   (feature `interactive`). An ordinary outcome decided by `table` or
//!   `tableau` holds one under `search` as `table` or `tableau`, without
//!   `version`, and is written at level 14.
//! - **Ordinary session**: `{"version": 8, "logic": "intuitionistic",
//!   "sequent": {…}, "inferences": […], "history": […]}`, the inferences in
//!   the state's own order, the root first, an open goal its two sides
//!   alone; reading one checks every inference by the checker's rules; see
//!   `ordinary::Interactive` (feature `interactive`).
//! - **Rule file**: `{"version": 15, "name": "LK", "connectives":
//!   [{"name": "∧", "arity": 2}], "sequent": [{"name": "left",
//!   "discipline": "multiset"}, {"name": "right", "discipline":
//!   "multiset", "mark": "⊢"}], "variables": {"formula": ["A", "B"]},
//!   "contexts": ["Γ", "Δ"], "rules": [{"name": "∧R", "premises": [{"left":
//!   ["Γ"], "right": ["A", "Δ"]}, {"left": ["Γ"], "right": ["B", "Δ"]}],
//!   "conclusion": {"left": ["Γ"], "right": [["∧", "A", "B"], "Δ"]}}]}`.
//!   It refuses a key it does not know, since it is written by hand;
//!   reading one checks that it is a calculus; see
//!   [`rules::Calculus`](crate::rules::Calculus).
//! - **Derivation in a calculus**: `{"version": 15, "calculus": "LK",
//!   "terms": ["a", "b", ["∧", 0, 1]], "nodes": [{"sequent": [[0], [0]],
//!   "rule": "ax"}, {"sequent": [[2], [0]], "rule": "∧L₁", "at": [0],
//!   "premises": [0]}]}`: the terms, every argument before its term, and
//!   the nodes, premises before conclusions, each its sequent as the
//!   term indices of every zone; reading one checks its indices, and
//!   `Derivation::check` its rules; see
//!   [`rules::Derivation`](crate::rules::Derivation).
//! - **Negative translation** (written only): `{"version": 16,
//!   "deduxit": "0.9.0", "translation": "kolmogorov", "target": "minimal",
//!   "agreement": "valid", "sequent": {…}, "translated": {…}, "classical":
//!   {…}, "decided": {…}}`: the classical sequent and its translation, in
//!   the form of an ordinary sequent, each decided, in the form of an
//!   ordinary outcome, none with a `version`; `agreement` is `valid`,
//!   `not_valid` or `unknown`; see
//!   [`ordinary::negative::Comparison`](crate::ordinary::negative::Comparison).
//! - **Interpolation** (written only): `{"version": 16, "deduxit": "0.9.0",
//!   "logic": "classical", "partition": {"left": [0], "right": []},
//!   "outcome": {…}, "interpolant": {"text": "b", "first": {"sequent": {…},
//!   "outcome": {…}}, "second": {…}}}`: the positions of the first half,
//!   the sequent decided, and where it is valid the interpolant with both
//!   halves decided, the interpolant last right of `⊢` in the first and
//!   first left of `⊢` in the second; see
//!   [`ordinary::interpolant::Interpolation`](crate::ordinary::interpolant::Interpolation).
//! - **Normal form** (written only): `{"version": 21, "deduxit": "0.9.0",
//!   "form": "cnf", "promise": "equivalent", "checked": true, "sequent":
//!   {…}, "result": {…}, "steps": [{"rule", "law", "before", "after",
//!   "left", "right", "added"}, …], "checks": [{"claim", "sequent",
//!   "outcome"}, …]}`, the steps' numbers indices of the result's
//!   `formulas`; see
//!   [`ordinary::normal::NormalForm`](crate::ordinary::normal::NormalForm).
//! - **Herbrand's theorem** (written only, feature `sat`): `{"version":
//!   28, "deduxit": "0.9.0", "verdict": "valid", "sequent": {…},
//!   "clausal": {"result": {…}, "steps": […]}, "depth": 1, "ground": {…},
//!   "instances": [{"clause": 0, "terms": [3], "formula": 12}, …],
//!   "refutation": {…}, "derivation": {…}, "statistics": {…}}`: the input,
//!   its clausal form (the steps as in a normal form), the depth of the
//!   last terms tried, the instances as a sequent with each instance's
//!   clause, terms (indices of `ground`'s `fo.terms`) and formula, the SAT
//!   solver's outcome on them, and for `valid` the derivation of LK built
//!   from them, or for `unknown` its `reason`; see
//!   [`ordinary::herbrand::Herbrand`](crate::ordinary::herbrand::Herbrand).
//! - **First-order resolution** (written only, feature `sat`):
//!   `{"version": 29, "deduxit": "0.9.0", "method": "saturation",
//!   "verdict": "unsatisfiable", "sequent": {…}, "clausal": {"result": {…},
//!   "steps": […]}, "clauses": ["¬p(X1) ∨ q(f(X1))", …], "inferences":
//!   [{"rule": "resolution", "first": 2, "second": 0, "first_literal": 0,
//!   "second_literal": 1, "unifier": ["X1 := f(Y1)"], "clause": "¬p(X1)"},
//!   …], "derivation": {…}, "statistics": {…}}`, a factor's step `{"rule":
//!   "factor", "parent", "first_literal", "second_literal"}`: the clauses the search
//!   started from as text, each clause's variables `X1`, `X2`, …; for
//!   `unsatisfiable` the refutation's inferences, each clause made after
//!   the given ones and numbered on from them, and the derivation of LK
//!   read back, or `not_read_back` with why, in an error's form (level
//!   32); `saturated` or `unknown` with
//!   the `bound`; see
//!   [`ordinary::resolution::first_order::FirstOrder`](crate::ordinary::resolution::first_order::FirstOrder).
//! - **Refutation**: `{"version": 22, "atoms": ["a", "b"], "clauses":
//!   [[1, 2], [-1], [-2]], "resolvents": [{"first": 0, "second": 1,
//!   "atom": 1, "clause": [2]}, …]}`, the literals as DIMACS writes them;
//!   see [`ordinary::resolution::Refutation`](crate::ordinary::resolution::Refutation).
//! - **Clause set decided** (written only): `{"version": 22, "deduxit":
//!   "0.9.0", "method": "dpll", "verdict": "unsatisfiable", "atoms", "clauses",
//!   "resolvents", "trace": [{"event": "unit", "literal": -1, "clause":
//!   1}, …], "statistics"}`; see
//!   [`ordinary::resolution::Resolution`](crate::ordinary::resolution::Resolution).
//! - **Lambda-term**: `{"version": 23, "calculus": "simple", "atoms":
//!   ["a"], "types": [{"kind": "atom", "atom": 0}, {"kind": "lollipop",
//!   "from": 0, "to": 0}], "variables": [{"type": 0, "name": "x"}],
//!   "context": [], "goal": 1, "nodes": [{"kind": "var", "variable": 0},
//!   {"kind": "lambda", "variable": 0, "body": 0}], "root": 1}` for
//!   `λx:a. x`: the types and the nodes each after what they name, a
//!   type and a node tagged by `kind`; reading one checks its indices,
//!   and [`Term::check`](crate::lambda::Term::check) its typing; see
//!   [`lambda::Term`](crate::lambda::Term).
//!   An untyped term is the same at level 30 without `atoms`, `types`,
//!   `goal` and its variables' `type`: `{"version": 30, "calculus":
//!   "untyped", "variables": [{"name": "x"}], "context": [], "nodes":
//!   [{"kind": "var", "variable": 0}, {"kind": "lambda", "variable": 0,
//!   "body": 0}], "root": 1}` for `λx. x`.
//!   A term of System F is at level 32 (31 before 0.9.0, its calculus
//!   then `system_f`), with `type_variables`, the names
//!   of its type variables, and the types `{"kind": "forall", "variable":
//!   0, "body": 1}` (the name it is printed with, its variable bound in
//!   `body` as `{"kind": "bound", "index": 0}`, counted from the nearest
//!   `forall`) and `{"kind": "variable", "variable": 0}` (bound by a
//!   `ΛX`), and the nodes `{"kind": "type_lambda", "variable": 0, "body":
//!   2}` and `{"kind": "type_apply", "term": 3, "argument": 0}`.
//! - **Reduction** (written only): `{"version": 32, "strategy":
//!   "normal-order", "term": {…}, "steps": [{"redex": 4}, …], "end":
//!   "normal_form"}`, the term reached without `version`, each step's
//!   redex a node of the term it was taken on, and `end` `steps` or
//!   `nodes` with the `limit`, or `refused` with the `reason`; see
//!   [`lambda::Reduction`](crate::lambda::Reduction).
//! - **Cut elimination** (written only): `{"version": 6, "proof": {…},
//!   "steps": [{"cut": 7, "formula": 9, "case": "tensor_par"}, …],
//!   "end": "cut_free"}`, or `"end": "refused"` with the `reason` in an
//!   error's form; see [`Elimination`](crate::linear::proofs::cut::Elimination).
//! - **Cut elimination on a net** (written only): `{"version": 6, "net":
//!   {…}, "steps": [{"cut": [5, 7], "case": "contraction", "above": 8},
//!   …], "end": "cut_free"}`: the net reached, a proof structure with or
//!   without boxes and without its own `version`, which is the record's
//!   (at least 6: its sequent keeps the cut formulas); each step's cut
//!   link by its two vertices, its case and, where there is one, the
//!   vertex it acted at besides the cut; and `end` as above; see
//!   [`nets::cut::Elimination`](crate::linear::nets::cut::Elimination).
//! - **Outcome**: `{"version": 1, "deduxit": "0.1.0",
//!   "verdict": "proved", "checked": true, "fragment": "MLL", "mode":
//!   "classical", "engine": "net", "statistics": {…}, "sequent": {…},
//!   "nodes": […]}`, a proof's keys for `proved` and a disproof's for
//!   `unprovable`, so that it reads back as a proof or as a disproof; see
//!   [`Outcome`](crate::linear::Outcome).

use crate::Error;
use crate::limits::Limits;
use serde::de::{DeserializeSeed, Deserializer};
use std::cell::RefCell;
use std::marker::PhantomData;

/// The highest wire level this build reads and writes: the last of the
/// levels below, which stand in their order.
pub const LEVEL: u32 = RELEASE_0_9;

/// The level of every document that no later level's feature raises.
pub(crate) const BASE: u32 = 1;

/// The level of a document in an ordered mode (cyclic, Lambek).
pub(crate) const ORDERED: u32 = 2;

/// The level of a disproof or an outcome refuted by a classical
/// assignment.
pub(crate) const CLASSICAL: u32 = 2;

/// The level of a disproof or an outcome refuted by a saturated set.
pub(crate) const SATURATED: u32 = 3;

/// The level of a proof structure with boxes.
pub(crate) const BOXES: u32 = 4;

/// The level of an intuitionistic sequent.
pub(crate) const ILL: u32 = 5;

/// The level of a sequent with cut formulas.
pub(crate) const CUTS: u32 = 6;

/// The level of a first-order sequent.
pub(crate) const TERMS: u32 = 7;

/// The level of the forms of ordinary logic.
pub(crate) const ORDINARY: u32 = 8;

/// The level of a form of ordinary logic that holds LJ's cut.
pub(crate) const ORDINARY_CUT: u32 = 9;

/// The level of a disproof or an outcome refuted by the basis of a
/// backward search.
pub(crate) const BASIS: u32 = 11;

/// The level of an ordinary outcome: its search tagged by its method,
/// the image's outcome nested under the embedding.
pub(crate) const SEARCH: u32 = 12;

/// The level of a Kripke model.
pub(crate) const KRIPKE: u32 = 13;

/// The level of a truth table and a tableau, and of an ordinary outcome
/// decided by either.
pub(crate) const TABLES: u32 = 14;

/// The level of a rule file and of a derivation in a calculus given as
/// data.
pub(crate) const RULES: u32 = 15;

#[cfg(feature = "search")]
/// The level of a negative translation compared and of an interpolation,
/// which are written only.
pub(crate) const TRANSFORMS: u32 = 16;

/// The level of a session of step-by-step proving in a calculus given as
/// data.
#[cfg(all(feature = "interactive", feature = "parse"))]
pub(crate) const SESSION: u32 = 17;

/// The level of a session in a calculus given as data that holds a line
/// a forward step derived.
#[cfg(all(feature = "interactive", feature = "parse"))]
pub(crate) const FORWARD: u32 = 18;

/// The level of a workspace of linked values.
#[cfg(feature = "protocol")]
pub(crate) const WORKSPACE: u32 = 19;

/// The level of a modal sequent that holds `□` or `◇`, and of a modal
/// outcome.
pub(crate) const MODAL: u32 = 20;

/// The level of a normal form with its steps, which is written only.
pub(crate) const FORMS: u32 = 21;

#[cfg(feature = "search")]
/// The level of a refutation by resolution and of a clause set decided.
pub(crate) const CLAUSES: u32 = 22;

/// The level of a lambda-term.
pub(crate) const LAMBDA: u32 = 23;

#[cfg(feature = "search")]
/// The level of a type's terms listed and counted, and of whether a type
/// has a term, which are written only.
pub(crate) const INHABITANTS: u32 = 24;

/// The level of a first-order form of ordinary logic.
pub(crate) const ORDINARY_TERMS: u32 = 25;

/// The level of the finite model search's forms, which a reader of level
/// 25 refuses: its outcome (`"method": "models"`), its unknown
/// (`model_size`), and a finite structure that interprets function
/// symbols (its `functions`).
pub(crate) const MODELS: u32 = 26;

/// The level of an ordinary outcome refuted by a Kripke model with
/// growing domains (its `kripke_structure`), or unknown at the bound on a
/// Kripke model's worlds (`kripke_size`), which a reader of level 26
/// refuses.
pub(crate) const KRIPKE_STRUCTURES: u32 = 27;

/// The level of Herbrand's theorem applied, which is written only.
#[cfg(feature = "sat")]
pub(crate) const HERBRAND: u32 = 28;

/// The level of a sequent's clauses decided by first-order resolution,
/// which is written only.
#[cfg(feature = "sat")]
pub(crate) const FIRST_ORDER_CLAUSES: u32 = 29;

/// The level of an untyped lambda-term of the unrestricted calculus.
/// 0.8.0 wrote the other untyped calculi and a reduction here too, and a
/// term of System F at 31, which nothing writes since 0.9.0: their names
/// have a `-` now, at 32.
pub(crate) const UNTYPED: u32 = 30;

/// The level of the forms 0.9.0 changed: a workspace whose settings hold
/// the bounds of ordinary logic's methods under `ordinary`, where those
/// below kept them under `search`, or whose record holds a refusal, an
/// error's form as 0.9.0 writes it (one code, `step`, for a refused step,
/// and a fault's world, node or rule in its `details`); first-order
/// resolution's read-back error as an error's form, where those below
/// wrote its message; an ordinary outcome made of evidence a caller gave,
/// whose search is `{"method": "given"}`; a lambda-term of a calculus,
/// or a reduction by a strategy, whose name 0.9.0 spells with `-` where
/// those below wrote `_` (`system-f`, `normal-order`), which a reader of
/// this level also reads in a document below it.
pub(crate) const RELEASE_0_9: u32 = 32;

/// A form that [`upgrade`] and [`Within`] read, counting its sequents
/// against the caller's limits. It is sealed: only the crate's data forms
/// implement it.
pub trait Readable: Sized + crate::sealed::Readable {
    /// The form's name, as an error names it: `sequent`, `proof`, …
    const FORM: &'static str;

    /// Reads a value of the form from `deserializer`, every sequent within
    /// `limits.occurrences`.
    ///
    /// # Errors
    ///
    /// The deserializer's error for a document of another shape, or for a
    /// value that the form's checks refuse.
    fn read<'de, D: Deserializer<'de>>(deserializer: D, limits: &Limits) -> Result<Self, D::Error>;
}

/// Reads a value of the form `T` within limits, as a serde seed. It is
/// for a value nested in a document of the caller's, where [`upgrade`]
/// reads a whole document.
///
/// Its error is the deserializer's, which holds text only: a refusal at
/// a bound, a version too new or an index out of range is described
/// there, not given as the library's [`Error`] with its
/// kind and code. To tell those apart, read the whole document with
/// [`upgrade`].
#[derive(Clone, Copy, Debug)]
pub struct Within<'a, T> {
    /// The limits.
    limits: &'a Limits,
    /// The form read.
    form: PhantomData<fn() -> T>,
}

impl<'a, T> Within<'a, T> {
    /// Returns the seed that reads within `limits`.
    pub const fn new(limits: &'a Limits) -> Self {
        Self {
            limits,
            form: PhantomData,
        }
    }
}

impl<'de, T: Readable> DeserializeSeed<'de> for Within<'_, T> {
    type Value = T;

    /// Reads the value within the seed's limits.
    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<T, D::Error> {
        T::read(deserializer, self.limits)
    }
}

/// Reads a document of any level up to [`LEVEL`] and returns it as a
/// value of this release, every sequent within `limits.occurrences`.
///
/// It reads one value and leaves the deserializer after it. A caller
/// whose input is that one document ends the deserializer (`end()` in
/// serde_json), which refuses anything that follows; [`read`] does both
/// for JSON text.
///
/// # Errors
///
/// - [`Error::UnsupportedVersion`] for a document above [`LEVEL`];
/// - the error of the form's checks for a value they refuse: an index out
///   of bounds, a sequent past the bound, links that are no links;
/// - [`Error::Json`] for a document of another shape, naming what is
///   missing or wrong.
///
/// # Examples
///
#[cfg_attr(feature = "parse", doc = "```")]
#[cfg_attr(not(feature = "parse"), doc = "```ignore")]
/// use deduxit::{Error, Limits, wire, linear::Sequent};
///
/// let json = r#"{"version": 1, "terms": [{"V": 0}], "roots": [0], "atoms": ["A"]}"#;
/// let mut document = serde_json::Deserializer::from_str(json);
/// let sequent: Sequent = wire::upgrade(&mut document, &Limits::default())?;
/// document.end().expect("one document and nothing after it");
/// assert_eq!(sequent.to_string(), "⊢ A");
///
/// let newer = format!(r#"{{"version": {}, "terms": []}}"#, wire::LEVEL + 1);
/// let mut document = serde_json::Deserializer::from_str(&newer);
/// let error = wire::upgrade::<Sequent, _>(&mut document, &Limits::default()).unwrap_err();
/// assert!(matches!(error, Error::UnsupportedVersion { found, .. } if found == u64::from(wire::LEVEL) + 1));
/// # Ok::<(), Error>(())
/// ```
pub fn upgrade<'de, T: Readable, D: Deserializer<'de>>(
    document: D,
    limits: &Limits,
) -> Result<T, Error> {
    CAUSE.with_borrow_mut(|cause| *cause = None);
    let read = T::read(document, limits);
    let cause = CAUSE.with_borrow_mut(Option::take);
    read.map_err(|error| match cause {
        // The key names no form; the caller's is the one read.
        Some(Error::UnsupportedVersion {
            found, supported, ..
        }) => Error::UnsupportedVersion {
            form: T::FORM,
            found,
            supported,
        },
        Some(cause) => cause,
        None => Error::Json {
            form: T::FORM,
            message: error.to_string(),
        },
    })
}

/// Reads one document of the form `T` from JSON text, as [`upgrade`]
/// reads it, and refuses any text after it but white space. Needs the
/// cargo feature `protocol` (on by default), which brings the JSON
/// reader.
///
/// # Errors
///
/// As [`upgrade`], and [`Error::Json`] for text after the document.
///
/// # Examples
///
#[cfg_attr(feature = "parse", doc = "```")]
#[cfg_attr(not(feature = "parse"), doc = "```ignore")]
/// use deduxit::{Limits, wire, linear::Sequent};
///
/// let json = r#"{"version": 1, "terms": [{"V": 0}], "roots": [0], "atoms": ["A"]}"#;
/// let sequent: Sequent = wire::read(json, &Limits::default())?;
/// assert_eq!(sequent.to_string(), "⊢ A");
/// assert!(wire::read::<Sequent>(&format!("{json} {json}"), &Limits::default()).is_err());
/// # Ok::<(), deduxit::Error>(())
/// ```
#[cfg(feature = "protocol")]
pub fn read<T: Readable>(text: &str, limits: &Limits) -> Result<T, Error> {
    let mut json = serde_json::Deserializer::from_str(text);
    let value = upgrade(&mut json, limits)?;
    json.end().map_err(|error| Error::Json {
        form: T::FORM,
        message: error.to_string(),
    })?;
    Ok(value)
}

thread_local! {
    /// The library's own error that ended the read [`upgrade`] runs on
    /// this thread. A deserializer's error carries it as text only.
    static CAUSE: RefCell<Option<Error>> = const { RefCell::new(None) };
}

/// Returns a deserializer's error for one of the library's own, and
/// keeps the library's error for [`upgrade`] to answer in place of
/// [`Error::Json`].
pub(crate) fn fail<E: serde::de::Error>(error: Error) -> E {
    let message = error.to_string();
    CAUSE.with_borrow_mut(|cause| *cause = Some(error));
    E::custom(message)
}

/// Reads a `version` key: a level up to [`LEVEL`], refused above it.
pub(crate) fn version<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<u32>, D::Error> {
    let found = <u64 as serde::Deserialize>::deserialize(deserializer)?;
    match u32::try_from(found) {
        Ok(level) if level <= LEVEL => Ok(Some(level)),
        _ => Err(fail(Error::UnsupportedVersion {
            form: "document",
            found,
            supported: LEVEL,
        })),
    }
}

/// The level of a document that holds `sequent`: 25 where it names
/// equality (an image of an ordinary sequent with `=`, which the readers
/// before that level refuse by its name), 7 where it is first-order, 6
/// where it has cut formulas, else 1.
pub(crate) fn level_of_sequent(sequent: &crate::linear::Sequent) -> u32 {
    if sequent.is_first_order() {
        let equality = sequent
            .fo
            .symbols
            .iter()
            .any(|(name, _)| name == crate::terms::EQUALS);
        if equality { ORDINARY_TERMS } else { TERMS }
    } else if sequent.cuts().is_empty() {
        BASE
    } else {
        CUTS
    }
}

/// The level of a document of `mode`, or of no mode: 2 for an ordered
/// mode, else 1.
pub(crate) const fn level_in(mode: Option<crate::linear::Mode>) -> u32 {
    match mode {
        Some(mode) if mode.is_ordered() => ORDERED,
        _ => BASE,
    }
}

/// The level of a disproof with `refutation` in `mode`: 11 for a basis,
/// 3 for a saturated set, 2 for a classical refutation or an ordered
/// mode, else 1.
pub(crate) const fn level_of(
    refutation: &crate::linear::search::Refutation,
    mode: crate::linear::Mode,
) -> u32 {
    match refutation {
        crate::linear::search::Refutation::Basis(_) => BASIS,
        crate::linear::search::Refutation::Saturated(_) => SATURATED,
        crate::linear::search::Refutation::Classical(_) => CLASSICAL,
        _ => level_in(Some(mode)),
    }
}
