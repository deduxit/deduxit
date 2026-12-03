# 87y: every dependency, before 0.9.0

## Outcome

Every dependency of deduxit, of the Rocq library and of the web client
is at its latest release that the age gates, the MSRV and the other
crates allow. Rust moves from 1.100.0 to 1.100.1, a patch release. It
changes no verdict and no counter of either target set, and three
ratchet counts by a few hundred instructions at most. No bump forced a
change of code, of a ceiling or of a check.

deduxit, on `main` (`uvurrvyp`, "Write the brief of 87z"):

| change | what |
|---|---|
| `uxyslsry` Cargo update | Cargo.lock: 14 crates, none a direct dependency |
| `kqsumtzq` flake.lock: Update | crane, flake-parts, nixpkgs, rocq-deduxit, rust-overlay (rustc 1.100.1), treefmt-nix |
| `pwrvuzsn` Cargo update of the fuzz workspace | fuzz/Cargo.lock: cc, find-msvc-tools |
| `quropsxr` Move the fuzz nightly to 2026-12-01 | `modules/fuzz.nix` |
| `qpnyktxr` Bench: target sets at 87y (Rust 1.100.1), equal to 86's | `bench/targets/87y.csv`, `net-87y.csv` |
| this report | |

The Rocq library, in its workspace `../rocq-deduxit-wt-87y`, on its
`main` (`ptqynkup`):

| change | what |
|---|---|
| `kqtxomtx` flake.lock: Update | flake-parts, nixpkgs, treefmt-nix |

The web client, in its workspace `../deduxit.github.io-87y`, on its
`main` (`yvqmpvkl`):

| change | what |
|---|---|
| `qkttzozu` Move astro to 7.4.12, @astrojs/solid-js to 7.1.6, fast-check to 4.10.3 and vitest to 5.1.1 | package.json, package-lock.json |
| `wpmnomyu` Note the astro and npm update holds | `.claude/rules/flake.md` |

The client's deduxit pin is left to the planning session (below).

## Cargo.lock

`cargo update` moved 14 packages, all patch releases of indirect
dependencies:
- anstream 1.0.0 -> 1.0.1, anstyle 1.0.14 -> 1.0.15, anstyle-parse
  1.0.0 -> 1.0.1, anstyle-query 1.1.5 -> 1.1.6, anstyle-wincon 3.0.11 ->
  3.0.12, colorchoice 1.0.5 -> 1.0.6 (clap's terminal styling);
- arrayvec 0.7.8 -> 0.7.9, image-webp 0.2.4 -> 0.2.5, zune-core 0.5.3
  -> 0.5.4 (under resvg);
- cc 1.11.3 -> 1.12.0, find-msvc-tools 0.1.15 -> 0.1.16 (build
  scripts), pin-project-lite 0.2.18 -> 0.2.19;
- windows-sys 0.101.0 and windows-link 0.101.0 added.

**A second windows-sys.** anstyle-query 1.1.6 takes windows-sys 0.101,
while ctrlc, errno, rustix and terminal_size stay on 0.61.2. Both are
Windows-only: no Linux or wasm build compiles either. The lock goes from
182 to 184 packages, under the budget's 186. It is upstream's split and
goes away when the others move to 0.101. 87z counts duplicates and
should expect this one.

Held, as before:
- resvg 0.47.0 (0.50.0 out) and skrifa 0.42.1 (0.50.0 out): krilla
  0.8.2 and krilla-svg 0.8.1, still their latest, need usvg 0.47 and
  skrifa 0.42 (`core-export.md`).
- minicov 0.3.8 (0.3.9 out): wasm-bindgen-test 0.3.80 pins `=0.3.8`.

The exact pins `wasm-bindgen = "=0.2.130"` and `wasm-bindgen-test =
"=0.3.80"` are the latest releases, and the new nixpkgs still has
`wasm-bindgen-cli_0_2_130` (the `web-bindgen` check passes).

No crate needed a newer Rust than the MSRV 1.92: resolver 3 held none
back (the dry run's "Unchanged" lines are the three above, for the
reasons above), and the `msrv` check passes. The MSRV stays at 1.92.

`cargo deny check` (advisories online, bans, licences, sources): ok.

## flake.lock and the toolchain

- nixpkgs 26.11pre1126808.619c39f6eac5 (2026-11-22) ->
  27.05pre1133810.478c8314389e (2026-12-01): the channel branched off
  26.11. Rocq stays 9.1.1, Node.js 24.22.3, playwright-driver 1.64.1,
  CBMC 6.11.0.
- rust-overlay 67021b27 (2026-11-25) -> 5543c39b (2026-12-01): rustc
  1.100.0 -> 1.100.1.
- rocq-deduxit 27d5191a (2026-11-28) -> ac0b15a3 (2026-12-02), its
  `main@origin`. The input follows deduxit's nixpkgs, so the library's
  own lock change (below) does not change what deduxit builds; when it
  is pushed, the next `nix flake update rocq-deduxit` takes it.
- crane 95e62def -> 5b11710b, flake-parts ea2630b7 -> 63bf28d1,
  treefmt-nix b7b56d3c -> 36bb2486.
- Unchanged: nanoyalla (6b1c25ff) is Click & coLLecT's head, and Kani's
  tag kani-0.68.0 is its latest release, with nixpkgs' CBMC 6.11.0 the
  version it names.

What Rust 1.100.1 changed:
- **No new lint and no warning**: the gate's two Clippy runs and both
  cargo hack runs pass; `doc`, `doc-private` and `wasm` pass.
- **The ratchet**: 42 of 45 counts are identical between the gate on
  1.100.0 (after the Cargo update) and on 1.100.1.
  - ordinary-models: 600 709 -> 600 705
  - search-chain-fo-32: 24 850 773 -> 24 850 212
  - refute-classical: 3 341 968 -> 3 341 959
  - The blocks are identical. The closest count to its ceiling is
    lambda-check at +1.74 %, the same in both runs, so it is `main`'s
    level, not the update's: 87z should know it is near the 2 %
    tolerance.
  - The ratchet notes cache misses moved by more than 5 % on
    search-chain-128, ordinary-ljt and session-rules, in both runs
    alike. So they come from `main`'s record in `bench/misses.csv`, not
    from the toolchain.
- **The target sets**, on cores 2-3 given by the planning session:
  - `summary --against bench/targets/86.csv bench/targets/87y.csv
    --counters`: no verdict differs, and none of the 145 rows both
    decide alike on one thread differs in a counter.
  - `net-87y.csv` against `net-86.csv`: no verdict differs, and none of
    the 64 decided rows differs in a counter.

## The fuzz workspace

- The nightly: 2026-11-25 -> 2026-12-01 (rustc 1.102.0-nightly
  75a3786af 2026-11-30), the newest the locked rust-overlay has.
- The lock: cc 1.11.3 -> 1.12.0, find-msvc-tools 0.1.15 -> 0.1.16.
- `nix develop .#fuzz -c cargo check --locked --manifest-path
  fuzz/Cargo.toml --bins` builds. `cargo deny check advisories` on its
  lock: ok.

## GitHub Actions

Every pin in the three repositories is at the latest release that is
at least fourteen days old, so nothing changed. The one newer release
is cachix/install-nix-action v32.0.0 (2026-11-20) and v32.1.0
(2026-11-23), both under fourteen days old on 2026-12-03, so v31.11.5
stays in all three repositories. v32 passes the gate on 2026-12-04 and
2026-12-07; it is a major release, so its `action.yml` needs a diff
before the move. The client's nix-community/cache-nix-action v7.0.2 is
its latest.

## The Rocq library

`kqtxomtx` (signed as 4becf3f7a21c): nixpkgs 26.11pre1126808 ->
27.05pre1133810, flake-parts ea2630b7 -> 63bf28d1, treefmt-nix b7b56d3c
-> 36bb2486, all the same commits deduxit's lock now names. NanoYalla
and Yalla are pinned in its `flake.nix` at their upstream heads
(6b1c25ff, 2025-04-07; a1384376, 2026-04-13). Its `nix flake check
--max-jobs 2 --cores 6` passes: every admitted Rocq (9.0 to 9.3), the
bridges, treefmt, conventions, typos, deadnix, actionlint.

## The web client

- **npm**, each at its latest release past the fourteen-day gate:
  - astro 7.4.11 -> 7.4.12
  - @astrojs/solid-js 7.1.5 -> 7.1.6
  - fast-check 4.10.2 -> 4.10.3
  - vitest 5.1.0 -> 5.1.1
  - 21 transitive packages within their ranges, by name (axe-core
    4.14.0 -> 4.14.1, postcss 8.5.32 -> 8.5.33, prettier 3.10.0 ->
    3.10.1, update-browserslist-db 1.3.4 -> 1.4.0 and others).
  - `npm audit`: 0 vulnerabilities.
- **Held**:
  - astro 7.4.13 (2026-11-18), which passes the gate, wants rolldown
    ~1.3. vite 8.3.8, the newest vite past the gate, pins ~1.2, so npm
    nested a second rolldown under astro. astro stays on 7.4.12, which
    shares vite's, until vite 8.4.0 (2026-11-26, rolldown ~1.3) passes
    the gate on 2026-12-10.
  - A plain `npm update` hoisted playwright-core 1.65.1 beside
    @playwright/test's own 1.64.1, and split the
    vscode-languageserver packages into two copies. Those are left out:
    the transitive packages moved by name. Both notes are now in the
    client's `flake.md`.
  - @playwright/test stays 1.64.1, equal to the new nixpkgs'
    playwright-driver.
  - @types/node 24.19.2: 24.19.3 and 24.19.4 (2026-11-25) are under the
    gate. It stays on 24, the Node.js major.
  - typescript on 6, solid-js on 1.x, as the client's rules say.
- **Its flake.lock**: every input but `deduxit` follows deduxit's, so
  its whole update is the deduxit pin. That waits for this chain's push,
  and moving it is the planning session's: `nix flake update deduxit`,
  then its `nix flake check`.
- **The Biome override stays**: the new nixpkgs' Biome is not on
  cache.nixos.org (`nix path-info --store https://cache.nixos.org
  --inputs-from . nixpkgs#biome` answers 404).
- Verified: its `nix flake check --override-input deduxit
  git+file://…/deduxit-wt-step-fixup-45-1f3d3d` with both changes
  passed ("all checks passed!"); its flake.lock was not written
  (`--no-write-lock-file`).

## Checks

- **The gate**, capped on cores 10-15 with six jobs, both passed:
  - after the Cargo update: "gate: passed";
  - after the flake update on Rust 1.100.1: "gate: passed".
- **The target sets**: equal to 86 (above).
- **The nix checks a nixpkgs move can break**, on the head
  (`qpnyktxr`), under the machine lock, all passed:
  - rocq-deduxit, rocq-deduxit-library, rocq, check-certificate,
    export, terminal and wire-schema;
  - web-wasm-tests, web-package, web-features, web-bindgen and budget
    (184 packages; the module 2 824 657 bytes, where 87j2's package had
    2 824 372; the renderers 1 657 931);
  - msrv, wasm, doc, doc-private, manual and manual-links;
  - deny, shear, dataset, treefmt, typos, deadnix, actionlint and
    conventions.
- **Not run here**: the remaining flake checks (the per-crate `clippy-*`,
  `test-*`, `test-debug-assertions-*`, `features`, `features-tests`,
  `package`, `bench`, `ratchet`, `web-core-wasm32`, `web-clippy-wasm32`,
  `build`, `clippy-core-default`) are for the planning session's
  `plan/push-ci.sh` (no local `nix flake check`, the common rules). The
  gate covers their cargo parts on this machine's toolchain.
- **`breaks 0.8.0`** on the head: 22 of cargo-semver-checks' 229 lints
  fail, all from the API changes already on `main`. Neither its output
  nor cargo-public-api's diff names any crate this update moved.
- **The rebase**: the chain was made on `rqulnyum` and rebased onto
  `uvurrvyp` (87k1's docs and 87z's brief). The gates ran before the
  rebase; the target sets, the nix checks and `breaks` ran after it.
  87k1 touched no Rust source.

## What the next steps must know

- The planning session pushes:
  - rocq-deduxit's `kqtxomtx` to its `main`;
  - then deduxit's chain;
  - then `nix flake update rocq-deduxit` in deduxit if wanted (the same
    derivation, since the input follows deduxit's nixpkgs);
  - then the client's deduxit pin and its two changes here.
- 87z's baselines:
  - the duplicate windows-sys is new (Windows-only, from anstyle-query);
  - lambda-check sits at +1.74 % of its ceiling on `main` and here;
  - the misses of search-chain-128, ordinary-ljt and session-rules
    differ from `bench/misses.csv` by more than the notice.
- After 2026-12-10, astro 7.4.13 and vite 8.4 can move together. After
  2026-12-07, cachix/install-nix-action v32.1.0 passes the gate in all
  three repositories.
- No changelog line: nothing a user sees changed, and the MSRV stays.
