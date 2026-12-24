---
name: update-deps
description: >-
  Update every dependency of every deduxit repository, new major releases
  included, with the code adapted to their current best practice: the Rocq
  library, then deduxit (Cargo.lock, the majors and exact pins, flake.lock and
  with it the Rust toolchain, the fuzz workspace, the GitHub Actions), then
  its consumers (the web client `deduxit.github.io`: npm, its flake inputs,
  its actions). Any request to update or bump dependencies, crates, the lock
  files, nixpkgs, the flake inputs, the actions or the Rust toolchain means
  this whole update; there is no small one, except a fix for a security
  advisory between runs. Verifies each change, commits each on its own, and
  reports what it held back and why.
argument-hint: "[cargo|flake|actions|client]"
allowed-tools: Bash(cargo update *) Bash(nix flake update *) Bash(nix develop -c rustc --version) Bash(jj new) Bash(jj restore *) Bash(jj commit *)
---

# Updating every dependency

**Always the whole update** (the author, 2026-12-24: "I will most likely
never want a small dependency update; but always a comprehensive one").
However the request is worded, it covers every repository below and every
ecosystem in it, not only what `cargo update` takes, and it takes the new
major releases, with the code adapted to each one's current best practice,
not only made to compile: read its changelog and upgrade guide, then replace
what it deprecates or does better. A major is left out only for a blocker
checked again in this run, and the report names it. `$ARGUMENTS` narrows the
run only when the author names a part and says to do only that. The one other
exception is an advisory between runs ("When").

**The order: a library before its consumers** (the author, 2026-12-24), since
a consumer's lock can only name a commit that is on GitHub:

1. the Rocq library, `../rocq-deduxit` (its flake.lock, its pins of NanoYalla
   and Yalla, its actions): checked, `main` pushed;
2. deduxit (sections 0 to 5), its input `rocq-deduxit` at that push: checked,
   `main` pushed;
3. every consumer of deduxit, today the web client (section 6), its input
   `deduxit` at that push; a later one goes here too;
4. the placeholder `../linlog-prover-placeholder` (only the actions of
   `.github/workflows/pages.yml`), which depends on nothing.

A version moving is not the interesting part. What matters is whether the
workspace still builds, tests, lints and counts clean with it, and what moved.

## When

- **Once per Rust stable release** (every six weeks; the Rust blog's
  releases page has the dates), in the week after it, and before every
  release of the crates. The planning session schedules it.
- **Between runs nothing moves by itself.** CI's weekly run checks the
  RustSec advisories against `Cargo.lock` and the fuzz workspace's lock
  (`ci.yml`, job `advisories`), and Dependabot proposes the actions'
  bumps weekly. An advisory against a locked crate is met at once, not at
  the next run: `cargo update -p CRATE` to a fixed version, verified as
  step 1 is, or, where no fix exists, an ignore in `deny.toml` whose
  reason says what deduxit uses of the crate and when the ignore goes.
- **The MSRV** (`rust-version` in `[workspace.package]`) is the oldest
  stable that builds every crate with every feature, which the `msrv`
  check holds. It rises only with a new 0.y version, and then only to
  what a dependency or the code needs, and never to a Rust less than
  six months old. A raise past the Rust
  of a distribution that the installation chapter lists as enough moves
  that distribution to its list of those that are not, in the same
  commit, and `install.yml` with it. Resolver
  3, the workspace's, prefers dependency versions that build on it
  (`incompatible-rust-versions = "fallback"`): a crate it holds back
  shows in step 1's `Unchanged x (available: y)`, and a raise is then
  planned for the next 0.y version, with the changelog's line and the
  installation chapter's numbers. It is a preference: where no version
  that builds on it fits a requirement, it takes a newer one, and the
  `msrv` check fails; that crate is held back by hand (`cargo update
  --precise`) until the raise.

## Invariants

- **The age gate's temporary exception, until 2027-01-15** (the author,
  2026-12-03): every release made before 2027-01-01 may be taken at once,
  whatever its age and with no agreement per package, in every ecosystem
  below (crates, flake inputs and the toolchain, actions, npm); releases of
  2027 stay under the regular fourteen days. The client holds it as
  `before=2027-01-01T00:00:00Z` in its `.npmrc`. Dependabot keeps its
  cooldown, since it cannot tell a release's year; this skill takes what the
  cooldown holds back. Deliberate pins (Playwright, TypeScript 6, the
  krilla-bound crates, the exact pins) stay, and a major still needs its
  changelog and upgrade guide read first. On or after 2027-01-15 delete this
  bullet, the notes in sections 5 and 6 and the client's `before=` line and
  its notes (its dev shell warns), and commit that as restoring the regular
  gate.
- **Nothing unverified enters history.** Update, verify, then commit. Never
  `nix flake update --commit-lock-file`: it commits through git, before
  anything is checked, and a hook blocks it.
- **One change per kind of bump**: a lock change holds its lock file and
  nothing else (`jj commit <lock file> -m …`); a crate's major bump, an exact
  pin, the fuzz nightly, the actions and a fix a bump forces (a new lint, a
  ceiling) are changes of their own on top. A fix that changes behaviour or
  a check's tolerance waits for the author's word.
- **jj only.** Commits are signed by jj itself.
- **The pushes of the Rocq library's and deduxit's `main` are part of this**
  (the author's standing yes to fast-forward pushes, and the order above):
  only after the full check passed, with `plan/push-main.sh` (`--rocq` for the
  library). The client's `main` deploys the site and its CLAUDE.md wants the
  author's word in the session: check it, then ask.
- **A release from an unexpected place is read before anything builds it**:
  a new publisher, repository, build script or version scheme. Compare its
  sources with the upstream tag (mimalloc 3.7.3, 2026-12-23: the crate moved
  to microsoft/mimalloc and its author, which looked like a takeover).

`$S` below is the session's scratchpad directory: outside the tree, and it
survives a context compaction. Builds run in capped scopes on the cores the
session has; every `nix flake check` and `nix build` under
`flock /tmp/linlog-machine.lock`, detached when it runs long.

## 0. Baseline

```sh
jj st
jj op log --limit 1 --no-graph -T 'id.short(16)'
nix flake check
```

`@` must be empty and undescribed. If it holds work, ask before going on, and
if the user agrees, `jj new` so the bumps start from a clean change. Keep the
operation id: `jj op restore <id>` puts the lock files *and* history back as
they were, whatever happens below.

Note every check that already fails. A failure present before a bump is not
the bump's, and one absent before it is.

## 1. Cargo.lock

```sh
cargo update --dry-run --verbose    # "Unchanged x (available: y)": a major release or an exact pin
cargo update
nix flake check
cargo deny check advisories         # online; the flake check cannot fetch the database
jj commit Cargo.lock -m "Cargo update"
```

If anything newly fails, back out with `jj restore Cargo.lock` and report the
failure and the crate that caused it.

## 2. flake.lock and the toolchain

The toolchain is `stable` of the locked rust-overlay (`rust-toolchain.toml`,
`modules/toolchain.nix`), so it moves with flake.lock; `nanoyalla` is pinned
to a commit in `flake.nix` (compare it with its upstream head). The Rocq
library's input `rocq-deduxit` moves to its repository's `main`, and the check
`rocq-deduxit` then compiles the exporter's certificates against that library;
its own `yalla` is pinned in its `flake.nix` and moves with its own lock
there (`../rocq-deduxit`, "flake.lock: Update", verified by its `nix flake
check`).

```sh
nix develop -c rustc --version      # before
nix flake update 2> "$S/flake-update.txt"; cat "$S/flake-update.txt"
nix develop -c rustc --version      # after
nix flake check
jj commit flake.lock -m "$(printf 'flake.lock: Update\n\nFlake lock file updates:\n\n'; awk '/^•/{p=1} p' "$S/flake-update.txt")"
```

What a new toolchain breaks, and how each was met (2026-10-22, 1.98 → 1.99):

- **New lints**: fix them at their sites as a change on top (clippy's
  suggestion where it is one, `#[expect]` with a reason where it is not). A
  rustdoc warning without a span: `cargo doc --message-format=json` names
  the item whose docs it is in (the first line of its outer docs).
- **The ratchet** (`bench/ceilings.csv`): codegen moves the journeys' counts
  both ways. Find what moved before touching a ceiling: build `deduxit-bench`
  at the commit before the bump in a workspace of its own (`jj workspace add
  ../deduxit-deps-old -r REV`) and after it, `ratchet --jobs 1 --keep DIR` in
  each, then compare callgrind's self counts per function (`callgrind_annotate`
  on both files), and time the journeys that moved, pinned to one core,
  alternating the two binaries (`journey NAME --repeat N`). A clean change of
  deduxit's code that wins the counts back is a commit of its own, verified as
  its area demands (a search's layout: the target sets equal to the latest
  label, `bench/TARGETS.md`); a ceiling raised for what no clean change wins
  back is a commit of its own, on the author's word, giving the functions and
  the times.
- **An exact pin** that waits for nixpkgs: `wasm-bindgen = "=…"` must equal a
  `wasm-bindgen-cli_X_Y_Z` the locked nixpkgs has (`modules/web.nix` fails at
  evaluation otherwise); after the flake update, list them and move the pin
  and `wasm-bindgen-test`'s with it.
- **Kani** is pinned by its release tag in `flake.nix` (`nix flake update`
  keeps it): move the tag to the latest release when nixpkgs has the CBMC
  its `kani-dependencies` names (`modules/kani.nix` asserts it), then
  `nix flake lock` and `nix build .#kani-harnesses`. The build patches
  Kani's manifests (`postPatch`), so a release can break it before any
  harness runs.
- **Rocq** moves with nixpkgs, and a new one can refuse a proof of the
  pinned NanoYalla (2026-12-24, 9.1 → 9.3: one step of `macroll.v`, which
  `modules/check-certificate.nix` now rewrites). Correct a derived rule
  there, never the kernel `nanoll.v`; drop the correction once upstream
  has it, and keep the manual's Rocq chapter to the versions that work.
- **treefmt's formatters** move too: run `nix fmt` after the lock and
  commit what it changes on its own.
- **mimalloc** is linked into the static musl binary alone, which no flake
  check builds: `nix build .#deduxit-static`, run it, and time it against
  the build before when mimalloc or musl moved (the installation chapter
  and `cli.md` give the figures).

## 3. Major releases

Each `Unchanged x (available: y)` of step 1 that is not an exact pin: read the
release's changes (fetch it into the registry with a scratch crate's `cargo
fetch`, then diff the sources), make the `Cargo.toml` change and what the code
needs, as a commit per crate. Hold one back, and say why, when another
dependency still needs the old one across an API (`resvg` waits for
`krilla-svg` to move to the same `usvg`), or when it moves a search: a crate
under the engines (a hasher, a container) is taken only if the target sets
(`bench/targets.sh`, `bench/net-targets.sh`) keep every decided row's verdict
and counters and pinned time is not worse.

Held on 2026-12-24; look at each again:

- `resvg`, `usvg` 0.47 and `skrifa` 0.42: `krilla-svg` 0.8.1 and krilla
  0.8.2 are on them.
- `minicov` 0.3.8: `wasm-bindgen-test` pins it exactly.
- `zune-jpeg` 0.5.15: from 0.5.17 on it adds 60 to 70 KB at gzip to the
  renderers' module, past its ceiling in `modules/budget.nix`. `cargo
  update` moves it, so set it back with `cargo update -p zune-jpeg
  --precise 0.5.15`. Taking it needs a higher ceiling, on the author's
  word: without the default feature `scaled`, which 0.5.19 made optional,
  the module still grows by 55 KB.

## 4. The fuzz workspace

`fuzz/` has its own lock and a nightly pinned by date in `modules/fuzz.nix`:
move the date to a recent nightly the locked rust-overlay has, then

```sh
nix develop .#fuzz -c cargo update --manifest-path fuzz/Cargo.toml
nix develop .#fuzz -c cargo check --manifest-path fuzz/Cargo.toml --bins
```

## 5. GitHub Actions

Every `uses:` is pinned to a commit SHA with the release as a comment
(`.claude/rules/ci.md`). Take each action's latest release that is at least
fourteen days old (the client's age gate, applied to both repositories;
until 2027-01-15 any release of 2026, by the exception under "Invariants"),
resolve its tag with `nix flake prefetch --json github:OWNER/REPO/TAG`
(`locked.rev`), and diff its `action.yml` against the pinned one for inputs
that changed.

## 6. The web client

`/home/tux/Projects/own/deduxit.github.io`, in a jj workspace of its own
when a session works there. Its CLAUDE.md and `.claude/rules/flake.md` hold
its procedure: every ecosystem at its latest release at least fourteen days
old (`.npmrc`'s `min-release-age=14`; until 2027-01-15 its `before=` line
lets in any release of 2026), each lock a commit of its own,
verified by its `nix flake check`. Its nixpkgs follows deduxit's, and its lock
names only a deduxit commit on GitHub, so its flake update comes after
deduxit's update is pushed and moves Node.js and Playwright with it.
`@playwright/test` must equal nixpkgs' `playwright-driver`: a version
younger than the gate passes it only with the author's word, noted in its
rules. Its other deliberate hold (TypeScript 6) stays; solid-js is on 2.x since
2026-12-03.

## 7. Report

- per change: committed or backed out, and the change id
- what moved, as `name old -> new`, crates deduxit depends on directly first
- what was held back and why: major releases, actions younger than the gate,
  the client's holds
- the rustc version before → after, and every count or time a bump moved
- every failure a bump introduced, and what fixing it took or would take
