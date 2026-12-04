---
paths:
  - ".github/**"
---

# CI: the GitHub workflows

Loaded when a file under `.github/` is read or changed.

GitHub Actions runs `.github/workflows/ci.yml` on every push to `main` or
to a branch `ci/NAME`, on every pull request and weekly: the flake's
checks as a matrix of groups (`checks.yml`, below), the online
`cargo deny check advisories` in the devshell, against `Cargo.lock` and
the fuzz workspace's `fuzz/Cargo.lock` (whose crates the root's check
never reads; the root's `deny.toml` serves both, and the ignores it lists
for the renderers match nothing there, which cargo-deny only notes), and
on `main`, once every check passed, the deployment of the site to GitHub
Pages. The
weekly run is the advisory check between `update-deps` runs; what an
advisory asks of a session is that skill's "When". A workflow installs nothing
but Nix, so CI checks with exactly the tools flake.lock pins.
`.github/workflows/release.yml`
releases a version tag `vX.Y.Z` (below). `.github/workflows/kani.yml`
runs Kani's harnesses, which `nix flake check` leaves out (below).

- **Every tool comes from the flake.** A job installs Nix and runs
  `nix flake check`, `nix build` or `nix develop --command …`. No
  `setup-rust`, `apt` or `cargo install`: they would check with other versions
  than the devshell does. A new check goes into the flake
  (`modules/checks.nix`), not into a workflow step. Two exceptions, each
  for what Nix cannot make: `packages.yml` builds the macOS and Windows
  binaries with rustup on their runners (a Nix-built macOS binary links
  the store's libraries, and Windows has no Nix), at the compiler version
  the flake pins, which its first job reads with `nix develop`; and
  `install.yml` runs the installation chapter's commands as users run
  them, with each system's own tools, which is what it tests.
- **Every action is pinned to a full commit SHA**, with the release as
  a comment: `uses: owner/repo@<sha> # vX.Y.Z`. The organisation
  `deduxit` requires it of all actions, GitHub's own included
  (its Actions policy, as `linlog-prover`'s since 2026-10-03): a `uses:` with a tag or a
  branch fails the run. Resolve a tag with
  `gh api repos/<owner>/<repo>/commits/<tag> --jq .sha`, or without `gh`
  by `nix flake prefetch --json github:<owner>/<repo>/<tag>` (its
  `locked.rev`; `flake metadata` fails on a repository without a
  `flake.nix`), and read that commit's `action.yml` for its inputs. Dependabot proposes the bumps, weekly,
  as one pull request. The pin of `cachix/install-nix-action` also fixes the
  Nix version CI runs.
- **Least privilege**: `permissions: contents: read` at the top, anything more
  per job; `actions/checkout` with `persist-credentials: false`.
- `install-nix-action` gets `github_access_token: ${{ github.token }}`: without
  it, fetching the flake's `github:` inputs from shared runners hits the
  anonymous rate limit.
- **The checks run as a matrix** (`checks.yml`, a reusable workflow
  that `ci.yml` and `release.yml` call). Its job `matrix` reads
  `nix eval --json .#githubActions.matrix` (`modules/ci.nix`), and one
  job per group runs `nix build --keep-going` of the group's
  `checks.x86_64-linux.NAME`, `fail-fast: false`, so one run reports
  every failure; the job `evaluate` runs `nix flake check --no-build`
  beside them, which evaluates every other output (the packages no check
  builds, the assertions at evaluation) as the full check does. Together
  they are exactly `nix flake check`. On one runner it took 40 to 60
  minutes when the core crate changed, four builds sharing four cores
  (`plan/reports/ci-speed.md` has the times). A group holds the checks that build one package (the command and what
  runs it, the harness, the web module, the site), so that no two
  runners build one derivation, or one heavy check alone; `ci.nix`
  puts every check it does not name into the group `rest` and fails
  evaluation on a name that is no check or is named twice. A new heavy
  check gets a group there; a light one needs nothing. The groups share
  only the dependencies' builds, through the cache: on a lock or
  toolchain bump each runner that needs them builds them itself, in
  parallel. The output's name and entry shape (`name`, `system`, `os`)
  are nix-community/nix-github-actions' (`nix flake check` warns of an
  unknown output `githubActions`, which is expected), written in
  `ci.nix` without that input: its library makes one job per check, and
  the grouping is the point.
- **A branch `ci/NAME`** is checked as `main` is and uploads to the
  cache, so the planning session checks a chain on GitHub's runners
  instead of the machine, and `main`'s run after `main` moves to it
  fetches every result. Pages deploys from `main` alone.
- **No workflow runs locally.** `nix flake check` runs actionlint, with
  shellcheck on the `run:` scripts, over `.github/workflows/`: it catches
  syntax, unknown runner labels, bad expressions and shell mistakes, not
  behaviour on GitHub. Read run results with `gh run list` and
  `gh run view --log-failed`.
- **The cache: Cachix `deduxit`** (public,
  https://deduxit.cachix.org, key
  `deduxit.cachix.org-1:lmDetRhVfKUBvhBRlkLv1Qp7ABrtHxZe8hOoIQ36Oek=`,
  signed by Cachix). Since 2026-12-04 it belongs to the Cachix
  organization `deduxit` (moved by the cache's Transfer, in its
  settings' Danger Zone: the name, the contents and the key stayed),
  and its write token is a per-cache token held once, as the GitHub
  organization's secret `CACHIX_AUTH_TOKEN` for the three repositories
  (no repository keeps one of its own, which would override it). The
  free plan's 5 GiB are the organization's, counted over all its
  caches. Until 2026-11-20 it was `linlog-prover`
  (key `linlog-prover.cachix.org-1:6K+DDVwwELnSYtfflwUdsHdYuolC7hprdD/r2/KOQZU=`):
  Cachix cannot rename a cache, so a new one was made with a new write
  token in each repository's secret. CI does not read the old cache:
  `cachix-action` hands Nix its token for every `*.cachix.org` host, and
  a cache refuses another cache's token with HTTP 401, which fails the
  job (both `extraPullNames` and `extra_nix_config` did, 2026-11-20). A
  second cache read beside `deduxit` needs a token that covers both, or
  none. `cachix/cachix-action` follows `install-nix-action`
  in every job of every workflow that installs Nix, with the
  repository secret `CACHIX_AUTH_TOKEN` (a write token) and `skipPush`
  for a pull request (`release.yml` only reads it, `checks.yml`'s input
  `push` says which): pushes to `main` and to `ci/` branches, the weekly
  run and a dispatch upload, a pull request only downloads. A pull request from a fork gets
  no secret, and the action then only says that pushing is disabled. It
  pushes in daemon mode what the job realised and no upstream cache
  (cache.nixos.org) holds: the toolchain, the dependencies' builds, the
  packages, the documentation and each check's empty result (the
  flake inputs' sources, NanoYalla's among them, are fetched, not
  uploaded: none is in the cache, checked 2026-10-18), so a check whose
  derivation did not change is fetched, not rerun. Whatever a job builds
  goes into the public cache, which is redistribution: a check must not
  build the other provers or the problem libraries. How narrow those derivations are is the
  flake's (`flake.md`): a change to `cli/` leaves the core crate's checks
  as they were. A download is a realised path too: `pushFilter:
  '\.tar\.xz$'` keeps the toolchain's tarballs out (183 MiB of the first
  925 MiB upload, 2026-10-17), and the toolchain's `minimal` profile
  leaves out the manual `rust-docs` (81 MiB). The rest of that upload:
  the unpacked toolchain about 350 MiB, the dependencies' two builds
  (plain and with debug assertions) 323 MiB, deduxit's own 14 MiB. A
  push of code adds about the last; a lock or toolchain bump adds a new
  set of the others, and Cachix evicts the least recently used paths
  past the plan's storage.
- **Docs**: the matrix group that holds the check `doc` uploads its
  `share/doc` as the Pages artifact (`checks.yml`'s input `pages`, on
  `main`), and `ci.yml`'s job `pages` deploys it with GitHub's own Pages
  actions once every group passed, the only job with `pages: write`,
  so the site is built once and only a checked `main` is published. A
  newer push cancels the
  run, a deployment under way included (Pages keeps the site it had);
  the newer run deploys. The repository's Pages source must be "GitHub
  Actions".
  The site is `main`'s alone: `deploy-pages` replaces it whole at every
  deployment, so a released version's manual is the `docs/` of its tag
  (and its API docs.rs), not a directory of the site; keeping one per
  release would mean building every tag's manual at every push. The
  manual's links are checked by the flake check `manual-links`, one of
  the checks the deployment waits for.
- **Kani** (`kani.yml`): `nix build .#kani-harnesses`, the checker's
  integer harnesses one at a time, weekly (Monday 07:17 UTC), by
  dispatch, and on pushes to `main` and pull requests that touch
  `core/src/linear/proofs/check/`, `core/src/linear/proofs/mod.rs`
  (`Proof::reach`), `modules/kani.nix` or the workflow. A harness takes
  up to 8 GB and, on `ubuntu-latest` (4 cores, 16 GB), up to 25 minutes.
  Until 2026-11-15 they were the flake check `kani`, two at a time
  beside the other checks' builds: three CI runs died with "The runner
  has received a shutdown signal" (exit 143; the job's annotation says
  the runner was starved of CPU or memory), one of them before its log
  was uploaded. That is why the harnesses are a package, not a check,
  and why the job builds nothing else. It pushes to the cache like
  `ci.yml`, so an unchanged derivation is fetched, not rerun: the weekly
  run catches what the paths miss (a lock bump, the core crate's other
  sources, `Cargo.toml`'s `[workspace.metadata.kani]`, the Kani tag). A harness added or made heavier is timed alone first: the
  job's `timeout-minutes` is 240.
- **Comparison** (`comparison.yml`, `workflow_dispatch` only, inputs
  `timeout` and `quick`) runs `bench/comparison.sh` in ten shards, one
  job each (two sequential streams on cores 0 and 1, deduxit's default on
  2–3), uploads each shard's rows and records, and a last job joins
  them, writes `ranking.md` and the figures, puts the ranking in the
  run's summary and uploads it all as the artifact `comparison`; it
  commits nothing. BenchExec needs a cgroup from the user's systemd, so
  the job enables lingering for the runner's user first and exports its
  bus. It only downloads from the cache (`skipPush: true`, no token):
  it builds the other provers and the LLTP library, and their licences
  do not all let this project redistribute them (APLL and the Maude LL
  prover state none; LLTP is GPL-3.0, and `bench.nix` repairs one of
  its files). It has never run: the first run is the author's.
- **Packages** (`packages.yml`, `workflow_call` only, called by the
  release and the install test): the Linux files from `nix build .#dist`
  on `ubuntu-24.04` and `ubuntu-24.04-arm` (the static musl binary in a
  `.tar.gz`, a `.deb`, an `.rpm` and an Arch Linux package), the macOS
  `.tar.gz` on `macos-26` (aarch64) and `macos-26-intel` (x86_64) and the
  Windows `.zip` on `windows-2025` and `windows-11-arm` (the C runtime
  linked in, `+crt-static`, so that no Visual C++ redistributable is
  needed; the notices come from the first job's `nix build
  .#notices`, the artifact `notices`), each with the
  binary, README, `LICENSE`, the fonts' licences and
  `THIRD-PARTY-NOTICES.txt`, uploaded as artifacts `dist-NAME`. Nothing
  is signed (Apple's notarisation and a Windows certificate are the
  author's decision); the installation chapter says what a user sees.
  No `.msi` and no macOS `.pkg`: WiX's current toolset asks its user to
  accept a EULA with a maintenance fee for revenue above a threshold,
  which is the author's to accept, and an unsigned `.pkg` meets
  Gatekeeper where a `curl`-downloaded archive does not.
- **Install** (`install.yml`): the installation chapter's commands on
  pushes to `main` that touch packaging or the chapter, weekly, after
  each Release run and by dispatch: the packages of the commit installed,
  run and removed in Debian 13, Ubuntu 24.04 and 26.04, Fedora 44 and
  Arch containers (Debian and Fedora also on arm64), the archives on
  macOS and Windows runners, the flake by `nix run` and `nix profile`,
  `cargo install` with Fedora's, Arch's and Ubuntu 26.04's Rust, with
  rustup on Debian 13 and on the macOS and Windows runners, and (not on
  a push) the chapter's downloads from the latest release, skipped while
  it carries no `SHA256SUMS`. After a Release run (`workflow_run`) it
  builds nothing: `packages` is skipped and the install jobs download
  the release run's own artifacts (`download-artifact`'s `run-id`, with
  `actions: read`), so they test the files published; after a release
  that failed they are skipped. A chapter's command that changes changes
  this workflow in the same commit.
- **Release** (`release.yml`, on a tag `vX.Y.Z` only), five jobs. `tag`:
  the tag equals `[workspace.package]`'s version, CITATION.cff states it,
  CHANGELOG.md has a dated section `## [X.Y.Z] - YYYY-MM-DD` (a
  section headed `- unreleased` fails it), and the release has its notes,
  `.github/release-notes/X.Y.Z.md`. `checks`: `checks.yml`, which
  on a tag of `main`'s commit fetches every result `main`'s CI uploaded,
  and builds only what a tag pushed before that run ended finds missing.
  `packages` runs beside `checks`: it publishes nothing.
  `publish` (skipped for `v0.1.0`, which the author published by hand,
  since crates.io's Trusted Publishing works only for a crate that
  exists): in the environment `crates-io`, which the trusted publishers
  on crates.io name and whose protection rules ask for the author's
  approval, with `id-token: write`. Its first step lists the crates
  due: `deduxit` and `deduxit-cli` at the tag's version, then `linlog`
  and `linlog-cli` at 0.3.0 (the old names' last release, `compat/`),
  each skipped when crates.io has that version, so the old names
  publish once and never again, and a rerun after a failure finishes
  what is left. It packages the due crates before any token, then
  publishes the crates crates.io lacks with the environment secret
  `CRATES_IO_FIRST_PUBLISH_TOKEN` (scoped to `deduxit` and
  `deduxit-cli` for their first version, removed once they have their
  trusted publishers), and only if a crate crates.io has is due asks
  `rust-lang/crates-io-auth-action` (pinned by commit; one token for
  every crate whose trusted publisher names `deduxit`/`deduxit`,
  `release.yml` and `crates-io`, revoked at the job's end) and publishes
  those. New crates go first: they are the library and the command the
  old names depend on. crates.io finds a trusted publisher by the
  owner's and the repository's names (case-insensitive), then checks
  the owner's id, the workflow and the environment, so a renamed
  repository needs a new entry on every crate (the `linlog-prover`/`linlog`
  entries matched nothing after the move). `release` (`contents:
  write`, after `publish` succeeded or was skipped, never after it
  failed): `gh release create` with the version's notes (then a link to
  the changelog's section and a line naming the installation chapter), the two `.crate` files
  downloaded from static.crates.io, the ones published, and the
  `packages` job's files and the version's two JSON Schemas
  (`wire.schema.json`, and `rules.schema.json` copied from
  `core/src/rules/calculus.schema.json`, from 0.5.0 on) with their
  `SHA256SUMS` and a build provenance
  attestation of each (`actions/attest`, `id-token: write`,
  `attestations: write`), which `gh attestation verify FILE --repo
  deduxit/deduxit` checks; it waits for `packages` too. The cache is only read (`skipPush`): a tag's builds are
  `main`'s. Nothing of it can run before the author's first publication
  and tag; actionlint is all that checks it.
- **A release's notes** are `.github/release-notes/X.Y.Z.md`, written
  in the release commit beside the changelog's section and much shorter
  than it: the changelog is the complete record, the notes what a user
  reads on the release page. A sentence or two on what the release
  gives a user, then `### New`, `### Changed`, `### Fixed` and
  `### Upgrading` (what a user of the previous release must change, old
  and new names side by side), each only if it has content, a few
  bullets each, internal work left out, written by `writing.md`. Every
  paragraph and bullet is one line: GitHub shows each newline of a
  release's notes as a line break, so a wrapped paragraph reads ragged
  on every screen (the flake check `release-notes`). The workflow adds
  the footer; the notes of every release from 0.1.0 on are there, as
  published (2026-12-03, when they replaced the changelog's sections).
