# What each suite offers

deduxit's suites (ordinary logic, linear logic, modal logic,
lambda-terms, calculi given as rule files) each make values and turn
values into others: a sequent becomes a
decision, a translation, a proof step by step, a drawing. The library
lists these as data, so that a program, a web page or the workspace of
linked tabs can offer every one of them without code of its own per
suite. This chapter is the reference of that list and of the values it
passes.

## In the library

The module `deduxit::protocol` (the crate's feature `protocol`, on by
default) holds the list and runs it. Every value is JSON text. Here a
classical sequent is translated into intuitionistic logic, and the
translation's promise, that both sequents are valid together or not, is
checked:

```rust
use deduxit::{Settings, protocol};

let settings = Settings::default().deterministic();
let sequent = r#"{"version": 8, "formulas": [{"V": 0}, {"¬": 0}, {"∨": [0, 1]}],
    "atoms": ["a"], "left": [], "right": [2], "logic": "classical"}"#;
let glivenko = r#"{"translation": "glivenko"}"#;
let translated =
    protocol::run("ordinary.translate", &[sequent], glivenko, &settings, |_| false)?;
let text = protocol::summary("ordinary.sequent", &translated.value, &settings.limits)?;
assert_eq!(text, "⊢ ¬¬(a ∨ ¬a)");
let check = protocol::check(
    "ordinary.translate", &[sequent], glivenko, &translated.value, &settings, |_| false,
)?;
assert_eq!(check.status, protocol::Status::Held);
```

`protocol::catalogue()` writes the whole list as JSON. The functions
above run this build's suites, `protocol::Registry::all()`, in the order
the tables below list them. Each suite is a value of the trait
`protocol::Suite`, so a suite from another crate can join them:
`Registry::new` makes a registry of any list of suites, which runs their
operations as the functions above do, and `Workspace::in_registry`
makes a workspace whose recipes run them. A suite of another crate
makes its kinds, operations and promises with their `new`
constructors.

A program that runs a few operations can offer those alone. Each suite
of this build is a module of `protocol` (`ordinary`, `linear`, `modal`,
`lambda`, `rules`) with a constant per operation, and its type's `only`
makes the suite with the operations listed and the kinds they take and
make: `static ORDINARY: ordinary::Ordinary =
ordinary::Ordinary::only(&[ordinary::DECIDE, ordinary::TRANSLATE]);`.
A registry of such suites refuses every other operation as unknown, and
the program links only the listed operations' code, as the web page's
module does. A check that runs another operation needs that one in the
registry too: the check of `ordinary.translate` decides both sequents
with `ordinary.decide`.

## Kinds of values

A kind says what a value is and how it is written. A statement is a
sequent with the calculus it is claimed in; a work kind holds the steps
someone took; evidence is what a run found; a rendering is a drawing or a
text, quick to make again.

| kind | what it is | written as |
|---|---|---|
| `ordinary.sequent` | a sequent of ordinary logic and its logic | the sequent's JSON with `logic` |
| `ordinary.session` | a proof in progress in LK or LJ | the session's JSON |
| `ordinary.outcome` | a sequent decided, with a derivation or a countermodel | the outcome's JSON |
| `ordinary.derivation` | a derivation of LK or LJ | the derivation's JSON |
| `ordinary.interpolant` | a Craig interpolant and its two halves | `{"logic", "partition", "outcome", "interpolant"}` |
| `ordinary.resolution` | the clauses of a sequent's negation decided: a refutation or a model | the document of `resolve --format json` |
| `ordinary.instances` | ground instances of a sequent's clauses that have no model, with the derivation of LK they give | the document of `herbrand --format json` |
| `linear.sequent` | a sequent of linear logic and its mode | the sequent's JSON with `mode` |
| `linear.session` | a proof in progress | the session's JSON |
| `linear.outcome` | a sequent decided | the outcome's JSON |
| `linear.proof` | a proof | the proof's JSON |
| `linear.net` | a proof net | the proof structure's JSON |
| `modal.sequent` | a sequent of modal logic and its system | the sequent's JSON with `system` |
| `modal.outcome` | a sequent decided, with a derivation or a countermodel | the outcome's JSON |
| `modal.model` | a Kripke model, each world's arrows the worlds it sees | the model's JSON |
| `modal.evaluation` | a model checked against a sequent | `{"system", "world", "frame", "holds", "failing", "values"}` |
| `lambda.term` | a lambda-term with its free variables' types, or an untyped one | the term's JSON, with `text` as typed |
| `lambda.typing` | a lambda-term checked | the term's JSON with `typing` and `judgement` |
| `lambda.inhabitation` | whether a type has a term | `{"verdict", …}`, with the term where it has one |
| `lambda.inhabitants` | a type's terms, listed and counted | `{"terms", "count"}` |
| `lambda.reduction` | a term reduced by β step by step | `{"strategy", "term", "steps", "end"}` |
| `rules.calculus` | a calculus | the rule file |
| `rules.sequent` | a sequent to derive in a calculus | `{"goal", "assumptions"}`, text the calculus reads |
| `rules.session` | a derivation in progress | the session's JSON |
| `rules.derivation` | a derivation | the derivation's JSON |
| `drawing` | a drawing | `{"svg"}` |
| `text` | a text in a format | `{"format", "text"}` |
| `certificate` | a certificate for Rocq | `{"text"}` |
| `term` | a lambda-term written out, a proof's read back or one given | `{"text", "judgement"}` |

A sequent's JSON with `mode`, `logic` or `system` beside its keys reads as the
sequent wherever a sequent is read: the key is ignored there. `text`,
where present, is the sequent as it was typed.

## Operations

An operation takes values of the kinds it lists, in order, and makes one
value. Its parameters are a JSON object, `""` for every default. It
promises something of its output and says what checking that costs.

| operation | from | to | promise |
|---|---|---|---|
| `ordinary.decide` | `ordinary.sequent` | `ordinary.outcome` | decides |
| `ordinary.start` | `ordinary.sequent` | `ordinary.session` | exact |
| `ordinary.goal` | `ordinary.session` | `ordinary.sequent` | exact |
| `ordinary.derivation` | a session or an outcome | `ordinary.derivation` | proves |
| `ordinary.translate` | `ordinary.sequent` | `ordinary.sequent` | same verdict |
| `ordinary.interpolate` | `ordinary.sequent` | `ordinary.interpolant` | interpolates |
| `ordinary.half` | `ordinary.interpolant` | `ordinary.sequent` | exact |
| `ordinary.embed` | `ordinary.sequent` | `linear.sequent` | same verdict |
| `ordinary.nnf` | `ordinary.sequent` | `ordinary.sequent` | equivalent |
| `ordinary.cnf` | `ordinary.sequent` | `ordinary.sequent` | equivalent |
| `ordinary.dnf` | `ordinary.sequent` | `ordinary.sequent` | equivalent |
| `ordinary.tseitin` | `ordinary.sequent` | `ordinary.sequent` | equisatisfiable |
| `ordinary.plaisted_greenbaum` | `ordinary.sequent` | `ordinary.sequent` | equisatisfiable |
| `ordinary.prenex` | `ordinary.sequent` | `ordinary.sequent` | equivalent |
| `ordinary.miniscope` | `ordinary.sequent` | `ordinary.sequent` | equivalent |
| `ordinary.skolem` | `ordinary.sequent` | `ordinary.sequent` | equisatisfiable |
| `ordinary.herbrand` | `ordinary.sequent` | `ordinary.sequent` | equivalid |
| `ordinary.clausal` | `ordinary.sequent` | `ordinary.sequent` | equisatisfiable |
| `ordinary.resolve` | `ordinary.sequent` | `ordinary.resolution` | decides |
| `ordinary.instances` | `ordinary.sequent` | `ordinary.instances` | decides |
| `ordinary.term` | a session or a derivation | `term` | renders |
| `ordinary.draw` | a session, a derivation or an outcome | `drawing` | renders |
| `ordinary.export` | a session, a derivation or an outcome | `text` | renders |
| `ordinary.certificate` | a derivation or an outcome | `certificate` | certifies |
| `ordinary.duplicate` | `ordinary.sequent` | `ordinary.sequent` | exact |
| `linear.prove` | `linear.sequent` | `linear.outcome` | decides |
| `linear.start` | `linear.sequent` | `linear.session` | exact |
| `linear.goal` | `linear.session` | `linear.sequent` | exact |
| `linear.proof` | `linear.session` | `linear.proof` | proves |
| `linear.net` | `linear.proof` | `linear.net` | proves |
| `linear.eliminate` | `linear.proof` | `linear.proof` | proves |
| `linear.term` | a session or a proof | `term` | renders |
| `linear.draw` | a session, a proof or a net | `drawing` | renders |
| `linear.export` | a session or a proof | `text` | renders |
| `linear.certificate` | a proof or an outcome | `certificate` | certifies |
| `linear.duplicate` | `linear.sequent` | `linear.sequent` | exact |
| `modal.decide` | `modal.sequent` | `modal.outcome` | decides |
| `modal.countermodel` | `modal.outcome` | `modal.model` | exact |
| `modal.evaluate` | `modal.sequent`, `modal.model` | `modal.evaluation` | exact |
| `modal.derivation` | `modal.outcome` | `rules.derivation` | proves |
| `modal.calculus` | `modal.sequent` | `rules.calculus` | exact |
| `modal.draw` | `modal.outcome` | `drawing` | renders |
| `modal.export` | `modal.outcome` | `text` | renders |
| `modal.duplicate` | `modal.sequent` | `modal.sequent` | exact |
| `lambda.check` | `lambda.term` | `lambda.typing` | well typed |
| `lambda.reduce` | `lambda.term` | `lambda.reduction` | reduces |
| `lambda.infer` | `lambda.term` | `lambda.term` | principal |
| `lambda.render` | `lambda.term` | `term` | renders |
| `lambda.inhabit` | `ordinary.sequent` | `lambda.inhabitation` | decides |
| `lambda.enumerate` | `ordinary.sequent` | `lambda.inhabitants` | well typed |
| `lambda.draw` | `lambda.typing` | `drawing` | renders |
| `lambda.export` | `lambda.typing` | `text` | renders |
| `lambda.duplicate` | `lambda.term` | `lambda.term` | exact |
| `rules.start` | `rules.calculus`, `rules.sequent` | `rules.session` | exact |
| `rules.derivation` | `rules.session` | `rules.derivation` | proves |
| `rules.from_ordinary` | `ordinary.derivation` | `rules.derivation` | proves |
| `rules.draw` | `rules.session` | `drawing` | renders |
| `rules.export` | `rules.session` | `text` | renders |
| `rules.duplicate` | `rules.sequent` | `rules.sequent` | exact |

The catalogue gives each operation's parameters with their values and
defaults, its plain name, how its output relates to its inputs once made
(`derived`, `work` or `copy`), and whether a run is `instant` or a
`search` that may end at a bound.

## Promises and their checks

| promise | what it claims | what checking it costs |
|---|---|---|
| exact | the output is read off the input | nothing to check |
| decides | the verdict has evidence deduxit's checker accepts, of the input's sequent | instant |
| proves | the proof or derivation proves its sequent | instant |
| same verdict | input and output are valid together or not | two searches |
| interpolates | the interpolant's atoms occur in both parts, and both halves are valid | two searches |
| equivalent | each formula of the output is equivalent to the input's in its place | one search |
| equisatisfiable | the output's clauses can be satisfied exactly when the input can be false | two searches |
| equivalid | the output is valid exactly when the input is, its sides kept | one search |
| well typed | each term is well typed, of the type asked | instant |
| reduces | each step reduces the redex its strategy picks, and every term reached is checked | the reduction made again |
| principal | the output is the input typed at its principal type | the type inferred again |
| renders | the drawing or text shows its input | nothing to check |
| certifies | Rocq accepts the certificate | Rocq checks it |

A check ends `held`, `failed` (a fault of deduxit), `open` (a part was
not decided within the bounds), `recorded` (it held when the output was
made, and the output keeps nothing to check it by again, as a clausal
proof's counts), `outside` (another program checks it) or `none`.

## What a run depends on

Each operation lists the settings keys its output depends on, besides its
inputs and parameters: `limits.work`, `linear.search`, `view`, `export.svg` and
so on, from [the settings file](settings.md). On one thread
(`--deterministic` in the command, `Settings::deterministic` in the
library) the same inputs, parameters and settings give the same output,
so a program may keep it. A run that a bound ended says which: its
output says "unknown", and the run names the reason and the settings
key that lifts it, `limits.work` for the budget of work.

## In the web page's module

The WebAssembly module of the web page (the crate `deduxit-web`) runs
the session calls for every suite that proves step by step, the suite's
name their first argument: `start`, `view`, `candidates`, `apply`,
`undo`, `close` and `hint`. They are the library's
`protocol::Session`, which `Registry::all().session("linear")` gives a
program too:

| call | what it does | arguments after the suite |
|---|---|---|
| `start` | starts a proof step by step | the statement, its logic, mode or calculus |
| `view` | what the page shows of a proof | the session |
| `candidates` | every rule at a place of a goal, each legal or refused with the reason | the session, the goal, the place |
| `apply` | takes a step | the session, the goal, the step |
| `undo` | takes the last step back | the session |
| `close` | closes a goal by the search | the session, the goal |
| `hint` | the next steps of the goal's proof | the session, the goal |

The suites are `ordinary`, `linear` and `rules`; `about` marks them with
`session`. A place is `{"side", "position"}` in ordinary logic,
`{"position"}` in linear logic and `""` in a rule file; a rule file's
statement is its goal, or `{"goal", "assumptions"}`. Each suite's other
calls have its prefix: none for linear logic, `ordinary_` and `rules_`.

Each call takes JSON text and the page's settings, and keeps nothing
between calls: the documents it takes and gives carry their `version`.
Every `view` says in `layout` where the page draws the proof (`tree` for
a derivation, `list` for a Fitch proof) and in `finished` whether no
goal is open.

## The schema of the JSON forms

[`wire.schema.json`](wire.schema.json) is a JSON Schema of every
document deduxit writes and reads, with the level each form appeared at,
and of the values above. A rule file has a schema of its own,
`deduxit::rules::SCHEMA` ([Check a derivation in your own
rules](rules.md)). Each
[release](https://github.com/deduxit/deduxit/releases) carries both
schemas of its version, `wire.schema.json` and `rules.schema.json`.
