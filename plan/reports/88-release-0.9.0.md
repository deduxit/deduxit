# Step 88: the release of 0.9.0, prepared

Opus 5.5 at `high`, started by `deduxit-orchestrator-2` on 2026-12-03,
cores 4 to 15, in the jj workspace `../deduxit-wt-step-fixup-45-1f3d3d`,
begun on `main@origin` `ktvkkyso` ("Record 87z's finish", all of step 87
with 87y and 87z); rocq-deduxit in its own jj workspace
`../rocq-deduxit-wt-88` on its `main@origin` `kqtxomtx` ("flake.lock:
Update"). Nothing was tagged, released or pushed.

## Outcome

0.9.0 is ready to tag in both repositories, up to the author's acts.
Both releases are dated 2026-12-03.

- **rocq-deduxit 0.9.0** (`sqkxwynt`, "Date the release of 0.9.0"): the
  changelog's `[Unreleased]` became `## [0.9.0] - 2026-12-03` with a
  first paragraph and its link, and one sentence of its "Changed" that
  the renaming had made false (`KripkeCheck.mem` kept, the review's
  finding 5) now excepts the renamed names; the opam file's version and date;
  `CITATION.cff`'s version and date; README's install lines at `v0.9.0`
  and "What it covers" naming deduxit 0.9.0. The abstract, the opam
  description and the keywords stay: 87r1 to 87r5 renamed and shared
  proofs and added no notion. No `.v` file changed. Its `nix flake
  check` passed. The planning session pushes it; its tag goes first.
- **deduxit 0.9.0**: the chain below. Its last commit, `qrqtyzlt`,
  names rocq-deduxit 0.9.0 in `export::rocq::DEDUXIT`, and goes on top
  of the lock moved to rocq-deduxit's tagged commit, which comes after
  the author's tag; until then it fails the flake's evaluation (the
  assertion that `DEDUXIT` equals the pinned library's version), so the
  full check ran on the chain below it, and `qrqtyzlt` was checked
  against the local release commit with `--override-input`. The release
  notes, what a user can do now, the order of the acts and the author's
  checklist are in `plan/notes/release-0.9.0.md`.
- The planning session's own commits on `ktvkkyso` (`knmnspwm`,
  `tsvywoyy`, plan files) are beside this chain, not under it; the
  chain rebases onto them with nothing to merge.

## The break: `breaks 0.8.0` on the release's head

Run in full at `oksskmtk` (the code of the head; the commits above it
change plan files and `DEDUXIT`), cores 4 to 15:

- cargo-semver-checks: 229 checks, 207 pass, 22 fail (21 major, 1
  minor), 31 skip, "semver requires new major version".
- cargo-public-api's diff: 15 628 items removed, 297 changed, 10 171
  added (counted as `-pub`/`+pub`/`impl` lines; 87z counted every line
  of each section).

Both outputs are **identical to 87z's** (`target/audit/breaks.out`, run
at `tvkwmuwt`) but for the temporary paths and the version label: the
semver findings sorted and compared with the paths taken out, and the
API diff compared whole, with no line different. So 87z's check of the
changelog's "What breaks" and its table of moved and renamed items
against both outputs, both ways, holds for the release's head, with the
gaps it closed. The version raise changed no item.

**The error codes**: 0.8.0's 88 and 90 now. `step_refused` is gone
(`Error::StepRefused` became `Error::Step(RefusedStep::Calculus(_))`
with the code `step`), and `goal_below_quantifier`, `instance_table`
and `malformed_term` are new; the changelog says each (its bullets on
`RefusedStep`, `MalformedTerm`, `InstanceTable` and the goal below a
quantifier).

**The two lists of types**, against the head's rustdoc JSON with every
feature (built as `breaks` builds it), by a script over every public
enum and struct with a public field by its defining path: 264 marked
types (120 enums and 144 structs; 240 at 0.8.0), every one named in
`core.md`'s list, and the nineteen closed enums, exactly `core.md`'s
list. Nine marked structs have no public field: 0.8.0's four (`Mode`,
the two `Inference`s, `workspace::Computed`) and five whose fields part
2 made private (the linear, ordinary and modal `Outcome`,
`Interpolant`, `NormalForm`); outside the count, as before. `core.md`
gives the counts at 0.9.0 (`oksskmtk`; my first count read every field
as private, the reviewer's finding 1).

## What was prepared

- **The version** (`ywkspxzx`) is 0.9.0 in the manifests and both locks
  (`cargo metadata`; `cargo update --offline -p deduxit` in `fuzz/`),
  `CITATION.cff` (2026-12-03), the dependency lines of README, the
  library chapter and the installation chapter, the installation
  chapter's file names, the JSON examples of the docs (`wire.rs`,
  `ordinary/decide.rs`, `negative.rs`, `interpolant.rs`,
  `normal/mod.rs`, `resolution/mod.rs`) and the manual (`terms.md`,
  `ordinary-logic.md`), and the behaviour lock's inputs
  (`cli/tests/lock/inputs/workspace.json`, both of its version keys,
  and `MODAL_OUTCOME`, `STRUCTURE` and `WRONG_STRUCTURE` in
  `cli/tests/lock.rs`) in the bump's own commit: the same 17 files as
  0.8.0's bump. Not changed: the compat crates' 0.3.0, and every
  mention of 0.8.0 as history (the hints for 0.8.0's flags, the settings
  keys and wire spellings 0.8.0 wrote, forged documents in tests).
- **The bless** (`qwzpnpyn`): the JSON lock's 18 outcomes, the
  serialize test's five, the six `check` outputs of the command's lock
  that echo the input's version, and `core/tests/wire/level-32.txt`,
  written by builds before any release and first written by 0.9.0 (as
  80 did for levels 26 and 27; its two nested version keys too). 33
  lines out and 33 in, equal with the version masked (checked by a
  script). The locks', stability and serialize tests pass after it.
- **No new stability file**: levels 30 to 32 have theirs.
- **The status chapter** (`tlsylsow`, with the review's two fixes): the command's list says that
  `prove`, `interact` and `seq` name the suite after the verb, and names
  `completions` and `man`; the hint for `->` in linear logic names
  `prove ordinary` (as the command prints it) where it named `--logic
  classical`; modal logic is decided and checked with `prove modal` and
  `check --system`; the web page proves at first order too (steps 79
  and 82); the translated sequent is `seq print ordinary --image`'s; the
latest baseline is 2026-11-28's; "Planned" lost its bullet "After 0.8.0: first-order logic on
  the web page …", which steps 79 and 82 built, and keeps the two items
  not yet placed in a release. Each claim tried with this build.
- **The descriptions** (`ntutrvwu`): README's lambda-terms bullet and
  `CITATION.cff`'s abstract name the untyped calculi, System F, the β
  stepper and principal types (steps 84 and 85). The crates'
  descriptions and the crate docs needed nothing.
- **The changelog** (`musmprwu`): `## [0.9.0] - 2026-12-03` under an
  empty `## [Unreleased]`, a first paragraph of what 0.9.0 is (the
  command and the library reshaped, five new things), the link
  `[0.9.0]`. Every entry of `[Unreleased]` is in the section as 87z left
  it: "What breaks" first, in the order an upgrade meets it (the
  command, the library with its table, the cargo features, the JSON
  forms and the web module, the dataset), then "Added", "Changed",
  "Deprecated", "Fixed". The wire levels are in "What breaks" (30 to 32,
  `wire::LEVEL` 32), so the section has no "Wire forms" heading of its
  own. `qrqtyzlt` adds one line under "Changed": `DEDUXIT` names
  rocq-deduxit 0.9.0.
- **The rules** (`oksskmtk`): `core.md`'s counts at 0.9.0.
- **The release notes** (`yusppqxk`): `plan/notes/release-0.9.0.md`,
  the order of the acts, the release's notes, the dataset, what a user
  can do now (each command run with this build), and the author's
  checklist with what the opam submission needs.
- **`qrqtyzlt`**: `DEDUXIT` "0.9.0"; the Rocq chapter's pinned version,
  its paragraph on the library's version and its install lines; the
  guide's tag line; the changelog's line.
- **The guide** is within its budget: the summary is unchanged;
  `reference.md`'s tag line changes in `qrqtyzlt`; README's test runs
  its examples and checks its names (in the full check's `test-cli`).
- **README, the installation chapter and `CITATION.cff`**: the
  installation chapter already names the completions and man pages
  (87i2) and its files are 0.9.0's; README's install section names
  them too.
- **The release workflow's dry run**:
  - its tag check, the job's three tests run as written on the tree with
    `TAG=v0.9.0`: the manifests' 0.9.0 equals the tag, the changelog's
    section is dated, `CITATION.cff` states it;
  - its crate selection against crates.io's API: `linlog 0.3.0` and
    `linlog-cli 0.3.0` "on crates.io already", `new=` none,
    `existing=deduxit deduxit-cli`, so the job publishes both through
    Trusted Publishing and uses no secret;
  - its `cargo package --locked --package=deduxit --package=deduxit-cli`
    at the head: both packaged (655 and 304 files) and verified at
    0.9.0;
  - the notes it will write: its `awk` over the changelog gives 1 423
    lines, 90 959 bytes, under GitHub's 125 000 characters for a
    release body;
  - `cargo publish --dry-run` is denied to this session, as before.

## The checks

Every build and test ran in a capped scope on cores 4 to 15
(`MemoryMax=8G`); every nix build under `flock
/tmp/linlog-machine.lock`.

- **rocq-deduxit's `nix flake check`** at `sqkxwynt` (`--max-jobs 2
  --cores 6`, ended 11:29): "all checks passed!", the library built
  with Rocq 9.0 to 9.3 among them.
- **`breaks 0.8.0`**, the error codes and the lists of types: above.
- **The locks after the bless**: `cargo test -p deduxit --test lock
  --test stability --test serialize` and `-p deduxit-cli --test lock`
  passed.
- **`nix flake check --keep-going`** at `yusppqxk` (the chain below
  `qrqtyzlt`, 11:29 to 12:18): "all checks passed!", the gate's six
  parts among them (`budget` too: the package count and the module's
  bytes under their ceilings). It ran before the review; the review's
  fixes changed text alone (the status chapter, `core.md`, the notes,
  rocq-deduxit's changelog), and the checks that read it ran again on
  the fixed tree (`rnxxvspw`, 12:30 to 12:36): `manual`,
  `manual-links`, `test-cli` (README's, the manual's and the guide's
  examples and names), `typos`, `treefmt` and `conventions` built;
  rocq-deduxit's `typos`, `treefmt` and `conventions` at `dd1300fb`
  built. `qrqtyzlt` changed after it by one changelog sentence (the
  certificates compile against 0.8.0 too), which no check but `typos`
  and `treefmt` reads; both built on `qrqtyzlt`'s tree (with the
  release commit as its input).
- **`qrqtyzlt` against rocq-deduxit 0.9.0**: `nix build
  .#checks.x86_64-linux.rocq-deduxit
  .#checks.x86_64-linux.rocq-deduxit-library` of `qrqtyzlt`'s tree with
  `--override-input rocq-deduxit
  git+file:///home/tux/Projects/own/rocq-deduxit?rev=da73dcd7…` (the
  release commit, before the review's one-sentence changelog fix):
  built, so the assertion holds and every certificate compiles against
  it.
- **The chain below against rocq-deduxit 0.8.0**: the same check of
  `yusppqxk`'s tree (`DEDUXIT` still 0.8.0) against `v0.8.0`'s commit
  `e3eecb30…`: built. So deduxit 0.9.0's certificates compile against
  rocq-deduxit 0.8.0 too, which `qrqtyzlt`'s changelog line says.
- **`cargo package`**, the tag check and the crate selection: above.

## The reviewer

`fresh-reviewer` (Opus, high) read both chains, the notes and this
report against the brief and 80's pattern, beside the checks (it built
nothing with nix). Six findings, all confirmed:

1. **`core.md`'s counts were wrong**: "120 at 0.9.0, every one an
   enum" and 153 marked structs without a public field. My script
   looked fields up by integer id in an index keyed by strings, so it
   read every field as private. The recount: 264 (120 enums, 144
   structs), 9 without a public field (`oksskmtk`, and the section
   above).
2. **The status chapter named 2026-11-16's baseline as the latest**;
   it is 2026-11-28's (`tlsylsow`).
3. **The status chapter said `seq print` prints the translated
   sequent**; at 0.9.0 that is `seq print ordinary --image`
   (`tlsylsow`).
4. **The notes said the release body was "about 95 000 (counted
   below)"**; it is 90 959 bytes, counted nowhere below (`yusppqxk`).
5. **rocq-deduxit's dated section said every name keeps its
   statement, `KripkeCheck.mem` among them**, which its own table
   renames (a sentence of 2026-11-27 that a later rename made false):
   fixed in `sqkxwynt`.
6. **Outside the chain, code of step 87: the tip for 0.8.0's `seq print
   --logic L` names `deduxit seq print ordinary --logic L "…"`, which
   exits 2** ("the following required arguments were not provided:
   --image"); the changelog's migration names `--image`. Not fixed here,
   since the release changes no code after the full check: a fixup
   for the planning session, before deduxit's tag or after it
   (`cli/src/hint.rs`, the mapping of `seq print`'s old flags).

It confirmed the rest: the raise touches 0.8.0's 17 files and leaves
history alone; the bless changes 33 lines, each its version; the
changelog's section, its first paragraph's every claim and its 49
bullets of "What breaks"; README and `CITATION.cff`; the status
chapter's other claims tried with the build; the error codes, the
package file counts, the dataset's version; the notes' commands and
their jj and nix sequence; rocq-deduxit's versions, dates and install
lines.

## Departures

- **`qrqtyzlt` comes last and fails until the lock moves**, as 0.8.0's
  `zpxsuouq` did: the brief moves the lock after the author's tag, and
  `DEDUXIT` must equal the pinned version.
- **rocq-deduxit's abstract, opam description and keywords are
  unchanged** (departs from 0.8.0's pattern, which added what 0.8.0
  brought): 0.9.0 adds no notion, only names, shared proofs and the
  certificates' interface, which the changelog says.
- **The status chapter's "Planned" names no next release**: no step
  after 88 is planned yet, so it lists only what is not yet placed.

## What is left open

- The tags and the publishing, in the order of
  `plan/notes/release-0.9.0.md`, with the author's checklist there and
  below.
- The tip for 0.8.0's `seq print --logic` (the review's finding 6), a
  fixup of `cli/src/hint.rs` for the planning session; with it before
  the tag, the chain rebases onto it.
- The opam submission of rocq-deduxit, the author's when they choose.
- An upload of the dataset 2.0.0 to a hub, the author's act.
- The two compile-time rows 87z marked for a quiet rerun (the release
  build +12 %, the core crate's dev build +18 %): not taken here; the
  release changes no code.
- Rocq certificates of valid first-order derivations, and the
  comparison on the libraries with 0.2.0's engines: still "not yet
  placed in a release" in the status chapter.

## The commits

deduxit, on `main@origin` `ktvkkyso`, oldest first:

- `ywkspxzx` Raise the version to 0.9.0
- `qwzpnpyn` Bless the behaviour lock: an outcome states version 0.9.0
- `tlsylsow` Keep the status chapter true for 0.9.0
- `ntutrvwu` Describe 0.9.0's lambda calculi in README and the citation
- `musmprwu` Date 0.9.0's section of the changelog, with what 0.9.0 is
- `oksskmtk` Rules: count the marked types at 0.9.0
- `yusppqxk` Plan: the release notes of 0.9.0 and the author's checklist
- `rnxxvspw` Report 88: the release of 0.9.0, prepared
- `qrqtyzlt` Name rocq-deduxit 0.9.0 in the certificates (after the lock
  moves; see above)

rocq-deduxit, on `main@origin` `kqtxomtx`: `sqkxwynt` Date the release
of 0.9.0 (commit `dd1300fb` after the review's fix).

## The state of what later.md keeps for after 0.8.0 and 0.9.0

Read for this section: `plan/later.md` (its two redesign sections, lines 2779 to 2872, and its tables for lambda-calculi-4 to -6 and natural-deduction-2/-3/-5), step 80's survey as the base (`plan/reports/80-release-0.8.0.md`), the reports of steps 81 to 87 (81 to 86 by their outcome and "left open" parts; 87's by their "left open", "departures", "next steps" and "for the planning session" parts, 87j1, 87j2, 87k2, 87y, 87z, 87i1, 87i2, 87k1 and 87r1 to 87r5 in full where they bear on the items), `plan/reports/fixups.md` from fixup-26 to fixup-52, the status log of `plan/README.md` from 2026-11-23 to 2026-12-02, `docs/src/status.md` and the client's `main@origin`. Head: `ktvkkyso` ("Record 87z's finish"). No report of steps 81 to 87 or of fixups 26 to 52 edits `plan/later.md`: it still ends at the 2026-11-26 note on steps 84 and 85, and its tables still say "kept" for lambda-calculi-4, -5 and -6 and natural-deduction-2. Every "taken" below is a state recorded in a report, not in `later.md`.

### The two entries `later.md` marks for after 0.8.0

- **Every candidate rule with why it is refused** (the redesign, 2026-11-25). Taken by step 81 (`plan/reports/81-interactive-api.md`): one call per formula returning every candidate rule as applies, needs input or refused with the step's refusal, in the linear suite, the ordinary suite and rule-file sessions, and through the bindings (`rules_candidates`); the steps' terms written out too. `later.md`'s entry does not say so; its "until it exists" paragraph is stale. Left open by 81: natural deduction's panel (`Natural.tsx`) does not grey the rules that do not apply (a small client change, the author's wish); the calculus checker's own faults (`StepFault::Check`, `rules::Derivation::check`) are still sentences, not fields (a change of the checker); a rule asking positions of more than `RULE_CHOICES` (4 096) members is left out of `candidates`.
- **Untyped lambda calculi as a second axis** (the redesign, 2026-11-25). Taken, and `later.md` says so ("Taken, 2026-11-26"): the untyped, untyped-linear and untyped-affine calculi, a β stepper (`Term::reduce`, bounded, never "no normal form") and principal types (`Term::principal_type`) by step 84 (`puwpslqt`, `wqlzxzlw`, client `sytpwtzu`); System F by step 85 (`kvtrwrrz` library, `oqlwslow` command, `pvyqxqlq` bindings; Church-style checking only, as the author decided). So lambda-calculi-4 (principal types), lambda-calculi-5 (a β stepper, for the untyped terms; below) and lambda-calculi-6 (System F, checking) are taken; their rows in `later.md` still read "kept".
  - Left by 84: other detours are not reduced (a pair taken apart, `case` of an injection, the linear calculus's `let` of a pair, `derelict` of a `promote`), so the stepper does not reach cut elimination's normal forms for every connective; the page cannot step again from a reduction's `term` (nested without its `version`).
  - Left by 85: no export snapshot pins a System F drawing, so the `export` check compiles none; the parser is quadratic in `n` nested `ΛX` over one long arrow; type names print as the first equal type the term made.

### Added by step 87

- **87j1: resolution's refutation check, the interpolant read off a derivation and the reader of an outcome of LJT or the connection prover are behind `search`** (`uuupwnzy`), since each module holds its search too: resolution's clauses come through the normal forms' claims (`NormalForm::check`, `normalize`), which decide. Source: 87j1's departures and its reviewer's finding 5. Recorded in the report and in the docs (crate docs, manual, changelog, `core.md`). It would take splitting each module into its check (kept without `search`) and its search, and the normal forms' claims likewise; that adds to the builds without `search` and breaks nothing. Same report: no check builds the docs or the doc tests without `search`, and the unit-test modules that search are gated whole.
- **87k2: `--kernel` under `prove modal` does nothing** (a modal certificate is always for deduxit's library), because `RocqArgs` is one piece with `--lemma` and `--prelude`, which do act there. It would take splitting `RocqArgs` in `cli/src/argument_parsing.rs` and `settings.rs`, a reblessed behaviour lock and help text. Open, in the report only. Same report: **`interact`'s session flags (`InteractCommon`) stay global under `interact`**, so every suite shows them, `--structural` (LK and LJ alone) among them, because `interact --state FILE` takes them before it knows the suite from the file; splitting them per suite changes what `--state` accepts. 87i1 records the same kind of residue: `--net` and `--ill-syntax` show under `prove ordinary` and `prove modal`, where they do nothing or are refused (`OutputArgs`, `SequentInput` shared by every suite).
- **87j2: the bindings export `modal_model_drawing` and `ordinary_certificate`**, which the client's worker does not call. Open, in the report only. Either the page calls them (a modal countermodel's drawing, an ordinary Rocq certificate) or they leave `web/` and the module (smaller, and a change of the bindings' API, which is unpublished but is what the client takes); the author's or the page's call.
- **87y's held crates and pins** (`plan/reports/87y-dependencies.md`): resvg 0.47.0 (0.50.0 out) and skrifa 0.42.1 (0.50.0 out) wait for krilla 0.8.2 and krilla-svg 0.8.1, still their latest, which need usvg 0.47 and skrifa 0.42; minicov 0.3.8 (0.3.9 out) waits for wasm-bindgen-test, which pins `=0.3.8`; the exact pins `wasm-bindgen =0.2.130` and `wasm-bindgen-test =0.3.80` are the latest; the lock holds a second windows-sys (0.101 beside 0.61.2, Windows-only, from anstyle-query 1.1.6; 184 packages under the budget's 186), gone when the others move to 0.101; the MSRV stays 1.92. Waiting for a date: cachix/install-nix-action v32.1.0 passes the 14-day gate on 2026-12-04 and 2026-12-07 in all three repositories (a major release, so its `action.yml` wants a diff); in the client astro 7.4.13 and vite 8.4.0 together after 2026-12-10; @types/node stays on 24, typescript on 6, solid-js on 1.x, @playwright/test on 1.64.1 (nixpkgs' driver).
- **87z**: of the consumer test's thirteen obstacles four stand or partly go (an unchecked `Disproof` reads as a verdict, documented; `ordinary::Options` keeps public fields beside its builder; `ordinary::Node::Atom` holds a bare `u32` and a Kripke world is a `u32`; two calls check a countermodel). `lambda-check` sits at +1.74 % of its ceiling; `bench/misses.csv` is behind on `ordinary-ljt`, `session-rules` and two journeys; two compile-time rows (the release build +12 %, the core crate's dev build +18 %) wait for a quiet rerun.
- **87r**: 87r4's question whether the exporter binds a `⊗` node's formulas with `let` (every such certificate's text changes) is not started; 87r1's README `console` example of rocq-deduxit runs in no check of either repository.
- **87i1**: `--quiet` stays on `prove`, `check` and `eliminate` (the others need a decision of what `--quiet` keeps); `seq print ordinary` and `seq print modal` write text alone (the library has no LaTeX, Typst or SVG writer of an ordinary or modal sequent); no `modal` or `rules` settings table until a suite has an option to keep; old settings keys are refused, not read.
- **87h4 to 87h7**: each checker's faults stay text with the place as data; the front ends' own wording of a refused reader stays; the bindings' `describe` table keeps its own order; `ordinary::decide::CONNECTION_WORK` is an unreachable `pub`; the session trait has seven calls, and `cut`, `fill`, `close_all`, `invert_all`, `derive`, `cite`, `assume` are methods of the types; the client keeps its lambda calculus names in snake case and converts at the boundary.
- **87b2, 87d3a to 87d4, fixup-42, 87e5**: `FirstOrder::atom_key` is 95 % of the doubling family's read-back; a bounded `write_not_valid`; `falsified` has no door for a first-order arena; the refuter's work unit changed, so bounds set by hand from old measurements need a look; `ArenaSize::ATOM`'s doc still says an atom's key is held twice; 87e5 held the move of `ordinary/rocq.rs` to `ordinary/rocq/mod.rs` until fixup-33, which has landed, and no report says the move was made.

### Items fixups 26 to 52 and steps 81 to 85 changed, in the order of step 80's lists

- Kept, no report touches them: a native SAT tier, the connection provers' strategies, a native equality rule, the intuitionistic connection prover beside the embedding with `=`, Kripke models with `=`, Herbrand's unknown for a sequent that is not valid, a saturated clause set's unknown, the definitional forms at first order, the model search's encoding, the Horn and inverse engines' lists, LinearOne and copy-bound deepening.
- `--method connection`'s matrix build asking no stop (78c): taken by fixup-26 (a congruence of 3 000 arguments from 20 s and 2.5 GB to 2.1 s and 164 MB). The connection prover's bound counting steps, not work (fixup-23): stands.
- The clausal normal form past its bounds (77a): taken by fixup-25. Left, in the status log only: the clausal form's claims decided through Herbrand's instances (300 hypotheses: 54 s by the connection prover, 0.4 s by `herbrand`).
- The default's model search under a clock: taken by fixup-34. Left: batsat's stop hook sees no propagations; the model search returns 0.4 to 1.5 s after its stop on SYJ001+1.020 and SYJ003+1.013; a theorem the first attempts miss waits for the model search.
- Soundness and `check` (fixups 31, 38 to 41): taken. Left: `grade` compares an ordinary answer's sides by text (`same_sides`), so an honest derivation whose binder an eigenvariable's name takes grades "incorrect", safe but wrong; a fix needs a public comparison of sequents across arenas, an API change for the author (fixup-39); an image of one logic claimed in another that its translation also decides (fixup-40); `Error::Structure` says "the finite structure is wrong" for a Kripke model (fixup-31).
- Rocq certificates of countermodels: fixups 33, 37 and 43. Left from fixup-43: a statement of some 9 000 atoms in one chain overflows Rocq's parser; a balanced input of 170 000 leaves gives a 23.8 MB certificate in 85 s; `check-certificate`'s hint to write with `--standalone` shows for a standalone certificate over `Prop` too. **Rocq certificates of valid first-order derivations of LK, LJ and LM**: still not built; `docs/src/status.md` lists them as not yet placed in a release.
- First-order goals of the session, `close` and `hint`: taken by step 82, with 83's follow-up. Left by 82: a goal with an open witness is closed only where the derivation takes no term holding it; the library decides a first-order goal in its own order (the command races them); a propositional goal of a first-order session that is not valid gets no Kripke model in the bindings. Left by 83: a hint on a deep goal searches from the root; `Derivation::natural` given an LJ derivation with cuts may leave a detour.
- natural-deduction-2: built in substance by step 83 (`Derivation::natural`, LK, LJ and LM into the eight shipped rule sets, propositional), though no report names the item or its lambda-term half. natural-deduction-3 and -5 untouched.
- The web client items of step 80's list: the page's first-order calls, the normal forms, resolution, countermodels, the witness box and the lambda tab's values were built by steps 79a to 79e, 81 to 85 and fixups 28, 29 and 45 to 52 (the redesign, approved and deployed on 2026-11-26). The client's own left-open lists (79a to 79e, fixups 28, 29 and 46, 87h7) stay with the client.
- fixup-30 (texts): the reference's sections 2 to 12 and the manual's how-to order still give linear logic the most room, and `docs/src/syntax.md` is linear logic's syntax; evening them out is a restructuring of its own.
- The four ILTP problems the TPTP reader refuses (fixup-35): kept refusing, decided unattended on 2026-11-28.

### The author's own items

- **The opam submission of rocq-deduxit**: possible since 0.8.0; no status-log entry records it sent, and `~/Projects/own/rocq-opam` holds only `Add rocq-deduxit.0.3.0`. Open with the author; 0.9.0's notes say what it needs.
- **Zenodo**: both `v0.8.0` releases joined their concepts (status log, 2026-11-24); a Zenodo community is open with the author.
- **nixpkgs**: kept at the author's word (2026-11-03).
- **The LLTP header report**: open with the author (`plan/notes/lltp-headers.md`); no record that it was sent.
- **The dataset**: 2.0.0 (87i1), in this repository (`dataset/`), uploaded to no hub; ILTP's inclusion and its licence stay with the author.
- **The baseline night**: done on 2026-11-28. The comparison on the libraries with 0.2.0's engines is still "not yet placed in a release".
- Install channels, code signing, Discussions, an announcement, cosign, a glibc binary, an MCP server, treefmt-nix's Biome module, the client's judgement calls and Safari's pinch, whether a model document should refuse an unknown key, an `EVIDENCE_WORK` settings key: kept or open; no report touches them. The organisation's profile README, the client's `llms.txt`, the page's About and the repositories' descriptions: a release check.

### Could not place

- The client's Biome override: the client's `main@origin` has no `modules/biome.nix` (dropped by `tsvunosw` on 2026-11-26), yet 87y's report says "The Biome override stays", and the checkout `~/Projects/own/deduxit.github.io` still holds the file.
- Whether the signed proposal's "part 2" items that 87b2, 87d4 and 87h4 to 87h7 name open (P13's `Result` for session ids, a bounded `write_not_valid`, the wire form carrying the ordinary sequent for fixup-40's tie) were taken by later sessions of 87: the reports name the part, not the step.
- Whether 87e5's Rocq module move and 87r4's `let` question were taken after their reports.
- lambda-calculi-5's exact reading: step 84 built the stepper for untyped terms (and System F's type β); `later.md` tied it to typed terms and cut elimination, which 84 leaves open. Whether it counts as taken is the re-survey's call.

## The author's checklist

Before the tags:

- [ ] Nothing to set: the trusted publishers of `deduxit` and
  `deduxit-cli` name `deduxit`/`deduxit`/`release.yml`/`crates-io`, and
  no secret is needed. Confirm on crates.io that both still list theirs.
- [ ] Say yes to rocq-deduxit's tag `v0.9.0` at `sqkxwynt`, once the
  planning session has pushed it and its CI (`ci.yml`, `opam.yml`) is
  green there.
- [ ] After the planning session has moved deduxit's lock to that tag,
  put `qrqtyzlt` on top and pushed, and `ci.yml` is green on `main`,
  say yes to deduxit's tag `v0.9.0`.
- [ ] If either tag is made after 2026-12-03, the planning session
  first moves that repository's dates (changelog, `CITATION.cff`, the
  opam file).

After the tags (the planning session makes them, signed tag objects):

- [ ] Approve the job `cargo publish` in the environment `crates-io`.
- [ ] The Zenodo check for both releases, if the planning session has
  not reported it.
- [ ] When you choose: the opam submission of rocq-deduxit 0.9.0
  (`plan/notes/release-0.9.0.md` says what it needs; nothing was sent
  for 0.8.0).
- [ ] When you choose: an upload of the dataset 2.0.0 (`dataset/`,
  in the repository at the tag, attached to no release) to a hub.
