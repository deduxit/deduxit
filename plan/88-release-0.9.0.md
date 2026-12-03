# Step 88: the release of 0.9.0

You are working in deduxit (`deduxit/deduxit`, the checkout
`~/Projects/own/deduxit`) and the Rocq library rocq-deduxit
(`~/Projects/own/rocq-deduxit`). CLAUDE.md applies throughout; tagging
and publishing are the author's acts. This prompt was written on
2026-12-03 by the planning session (deduxit-orchestrator-2) while step
87z ran.

Read `plan/80-release-0.8.0.md` and its report (the last release, the
pattern), `.claude/rules/ci.md`, `CHANGELOG.md`, `plan/87-refactor.md`
and the reports of its part 2 (87g1 to 87k2, 87r5, 87y and 87z) and of
fixups 45 to 52 (`plan/reports/fixups.md`).

## Fixed now

0.9.0 is "the refactor" (step 87): part 1 kept the behaviour, part 2
changed the API, the command and the features as the signed proposal
says (`plan/notes/audit/api-proposal.md`). As the releases before it:
- `breaks 0.8.0` and every line it lists covered: 87z checked the
  changelog's migration table against it both ways; take its result,
  and run it once more on the release's head;
- the versions (the behaviour lock's workspace input blessed in the
  bump's commit, as 64, 69, 73 and 80 did); the compat crates `linlog`
  and `linlog-cli` stay at 0.3.0 and are not released;
- `status.md` true; the guide within its budget; README, the
  installation chapter (the completions and man pages since 87i2),
  `CITATION.cff`;
- the changelog's 0.9.0 section dated on the day the session finishes,
  every entry of `[Unreleased]` in it, its "What breaks" first and in
  the order an upgrading user meets it (87z read it so);
- `nix flake check`; the release workflow's dry run (its tag check, the
  crate selection, `cargo package`);
- the release notes; the author's checklist.

**rocq-deduxit releases too**: 87r1 to 87r5 renamed its lemmas to one
name and shape per notion (its changelog lists the renamings), with the
exporter moved in the same pairs of changes; its README names the suite
under the verb (87i1). Its version, its CHANGELOG dated, its README and
opam file as its own rules ask, its `nix flake check`; its tag goes
first (deduxit's `--kernel deduxit` certificates import it), then
deduxit's lock points at the tagged commit.

**The dataset is 2.0.0** (87i1's fix: the stored flags in 0.9.0's
form). Say in the release notes where it is published and whether a
new upload is the author's act.

Its report ends with the state of every item `plan/later.md` keeps for
after 0.8.0 or 0.9.0, those step 87 added (87j1's resolution and
interpolant checks behind `search`, 87k2's `--kernel` under `prove
modal` and `interact`'s global session flags, 87j2's unused bindings
`modal_model_drawing` and `ordinary_certificate`, 87y's held crates),
for the planning step after the release that re-surveys `later.md`.

One session on Opus 5.5 at `high`, `fresh-reviewer` on Opus at `high`
once. Deliverable: `plan/reports/88-release-0.9.0.md`.

## What step 87 left you

- **What 0.9.0 holds**: the layering (the shared items at the root, each
  suite's at its own), the builders, the engine interface (`Decide`,
  `prove_with`, every refutation checked), errors a front end acts on,
  one verb per notion and kebab case in what a user types, the protocol
  registry and the session over JSON, one path per type; the command
  with the suite under the verb, a settings table per suite, completions
  and man pages, the help with an example and a link; the features
  `export`, `serde` and `search`; the web module from the page's list.
- **The wire level 32** (`wire::RELEASE_0_9`) is new: the manual's JSON
  Schema of the wire forms holds it (the `wire-schema` check).
- **The ceilings moved** in commits of their own (the package budget
  186, the web module 2 860 000 bytes): the changelog says nothing of
  them unless a user sees it.
- **The client** (`deduxit.github.io`) follows `main` already (its pin
  moved with 87y); the web bindings are not published.
- **The tags are held for the author**. Prepare everything up to them:
  rocq-deduxit's first, then deduxit's, then the crates.io approval of
  the release workflow.
- **The opam submission** of rocq-deduxit: say in the checklist where it
  stands (step 80's report says what was decided at 0.8.0) and leave it
  to the author.

## The session

- **88**, when 87z has landed: everything but the tags and the publish.
