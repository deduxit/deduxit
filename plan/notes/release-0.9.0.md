# The release of 0.9.0: notes, commands and checks

Written by session 88 (2026-12-03) for the planning session and the
author. Two repositories release: rocq-deduxit 0.9.0 first, since
deduxit 0.9.0's `export::rocq::DEDUXIT` names it and the flake asserts
that name equal to the pinned library's version, then deduxit 0.9.0.
The tags are the author's.

## What 0.9.0 is

"The refactor" (step 87): part 1 kept the behaviour, part 2 changed the
API, the command and the features as the signed proposal says
(`plan/notes/audit/api-proposal.md`), and steps 81 to 85 and fixups 26
to 52 landed beside it. The command names the suite after the verb,
with completions and man pages; the library has one path per item, the
builders, the engine interface (`Decide`, `prove_with`) and errors with
stable codes; the cargo features are `export`, `serde` and `search`;
the protocol is a registry with a session over JSON; the web module has
one set of session calls. New beside them: every candidate rule with
its reason (81), first-order goals closed or refuted in a session (82),
natural deduction proofs found from sequent proofs (83), untyped
lambda-terms with a β stepper and principal types (84), System F (85).

rocq-deduxit 0.9.0 is step 87r's: one name and shape per notion
(renamed lemmas, the table in its changelog), what the checkers share
proved once, and the certificates' interface listed and compiled. No
certificate uses a renamed name.

## The order of the tags and the publishing

1. **rocq-deduxit's release commit on its `main`**: `sqkxwynt` ("Date
   the release of 0.9.0", on `main@origin` `kqtxomtx`), pushed by the
   planning session with `plan/push-main.sh --rocq` (its `nix flake
   check` passed here on 2026-12-03). Its CI (`ci.yml` and `opam.yml`)
   green at that commit.
2. **rocq-deduxit's tag**: the signed tag object `v0.9.0` at that
   commit, message "rocq-deduxit 0.9.0", after the author's yes. Its
   release workflow checks the tag against the opam file, the citation
   file and the changelog, runs `nix flake check` and `opam.yml`, makes
   the GitHub release with the changelog's section and the source
   archive it uploads with its URL and SHA-512 (what the opam file
   needs), and publishes the documentation on Pages.
3. **deduxit's lock moves to the tagged commit**, in the release chain,
   just below the commit that names it:

   ```sh
   jj new rnxxvspw                 # the report's change, below qrqtyzlt
   nix flake update rocq-deduxit   # moves that input alone
   jj commit -m "flake.lock: Update" flake.lock
   jj rebase -s qrqtyzlt -d @-       # "Name rocq-deduxit 0.9.0 in the certificates" on top of it
   jj abandon @                    # the empty change jj commit left beside it
   ```

   `qrqtyzlt` sets `DEDUXIT` to "0.9.0" (with the Rocq chapter's versions
   and install lines, the guide's tag line and the changelog's line), and
   the flake asserts it equal to the pinned library's opam version, so
   before the lock moves that commit fails `rocq-deduxit` at evaluation;
   after, it passes (checked here against the release commit by
   `--override-input`; see the report).
4. **deduxit's chain on `main`**, with `plan/push-main.sh qrqtyzlt` (the
   head, which holds the lock's move; pushing the lock commit alone would
   leave `main` failing the same assertion), and `ci.yml` green there;
   `kani.yml`'s last run on `main` green (`gh run list --repo
   deduxit/deduxit --workflow kani.yml`, a read).
5. **deduxit's tag**: the signed tag object `v0.9.0`, message "deduxit
   0.9.0", after the author's yes.
6. **The release workflow**: `tag` (run locally on 2026-12-03: passed),
   `checks` (a lookup of what `main`'s run pushed), `packages` beside
   them, `publish` waiting for the author's approval in the environment
   `crates-io`, `release` after all three.
7. **After**: `install.yml` after the release, on the release's own
   files; the Zenodo check for both repositories; the web client's input
   `deduxit` moves to the tag at the client's next lock update (it
   follows `main` already).

## The GitHub release notes

The workflow's job `release` titles it `deduxit 0.9.0`; the notes are
`CHANGELOG.md`'s section `## [0.9.0] - 2026-12-03` (to the next `## [`),
then the line naming the manual's Installation chapter and `SHA256SUMS`.
Attached: `deduxit-0.9.0.crate` and `deduxit-cli-0.9.0.crate` from
static.crates.io, the archives and Linux packages of `packages.yml`
(the man pages and the completion scripts in each, since 87i2),
`wire.schema.json` (with levels 30 to 32) and `rules.schema.json`, all
in `SHA256SUMS`, each attested.

The section is long (about 1 400 lines): "What breaks" alone has 49
bullets and the table of moved and renamed items. GitHub's release
body takes 125 000 characters; the section the workflow's `awk` cuts
is 90 959 bytes (1 423 lines), so it fits. A change of the text is a change of the changelog
before the tag; after it, `gh release edit v0.9.0 --notes-file …` (an
administrative act, the author's yes first).

**The date.** Both changelogs, both `CITATION.cff` files and the opam
file say 2026-12-03. If a tag is made on another day, the planning
session moves that repository's dates to that day before tagging (the
workflows check only that the section is dated and the files state the
version).

## The dataset

The dataset is 2.0.0 (87i1): its problems and answers are 1.0.0's, and
its linear problems' `metadata.flags` name the mode with `--mode`, as
0.9.0's command reads it. It is published in deduxit's repository, in
`dataset/` (`problems.jsonl.gz`, `croissant.json`, its card
`README.md` and `SHA256SUMS`), so the tag `v0.9.0` carries it; the
release workflow attaches nothing of it, and it is uploaded to no hub.
An upload (Hugging Face, Zenodo or another hub) is the author's act, as
is ILTP's inclusion, whose problems state no licence.

## What a user can do now

For an announcement (each command run with this build on 2026-12-03):

- Name the suite after the verb: `deduxit prove ordinary 'a -> b, a |-
  b'`, `deduxit prove linear --mode affine 'A, B |- A'`, `deduxit prove
  modal --system S4 '[]p -> [][]p'`; `deduxit "A |- A"` says which
  command to run.
- Install the completions and man pages: `deduxit completions zsh`
  (bash, fish, elvish, PowerShell, Nushell, carapace), `deduxit man
  DIR`; the packages and Nix install both.
- Reduce an untyped lambda-term step by step: `deduxit term reduce
  '(λx. x x) (λy. y)'` reaches `λy. y` in two steps; `deduxit term infer
  'λf. λx. f (f x)'` gives its principal type `(a → a) → (a → a)`.
- Check a term of System F: `deduxit term check --calculus system-f
  'ΛX. λx:X. x'` prints `∀X. X → X`.
- Close a goal by search in natural deduction (`close` in `interact
  calculus --calculus NJ`) and a first-order goal in LK or LJ (`close`
  in `interact ordinary`).
- In the library: `Interactive::candidates` lists every rule of a goal
  with its refusal; an engine of your own runs through `Decide` and
  `prove_with`, its answers checked; `default-features = false` builds
  the data model, readers, checkers and exports without the engines;
  `protocol::Registry` and `protocol::Session` run the suites over JSON.

## Before the tags

- rocq-deduxit's release commit pushed and its CI green; the author's
  yes to its tag.
- `ci.yml` green on `main` at deduxit's commit to tag, which includes
  the lock's move and the naming commit; `kani.yml`'s last run on `main`
  green.
- The web module is 2 824 657 bytes at gzip under its ceiling of
  2 860 000, the package count 184 under 186 (the `budget` check on
  87y's tree, which this chain does not change; the full check here
  passed with it).

## After the tags

- The publish job asks the author's approval in the environment
  `crates-io`. `deduxit` and `deduxit-cli` exist on crates.io with their
  trusted publishers, so the job publishes both through Trusted
  Publishing; `linlog` and `linlog-cli` are skipped, since crates.io has
  their 0.3.0; no secret is used (the selection, run locally on
  2026-12-03: `new=` none, `existing=deduxit deduxit-cli`).
- The release job attaches `wire.schema.json` and `rules.schema.json`;
  check that the release lists both and that `SHA256SUMS` names them.
- `install.yml`'s run after the release: green, on the release's own
  files. The installation chapter's commands now name the man pages
  and completions; its downloads name 0.9.0's files.
- The Zenodo check, as for 0.3.0 (`plan/notes/release-0.3.0.md`, "After
  the tags: the Zenodo check"), with `v0.9.0` for deduxit (a record
  under 10.5281/zenodo.23448588) and for rocq-deduxit (under
  10.5281/zenodo.23899109).
- **The opam submission of rocq-deduxit** is still not sent (no record
  of it after 0.8.0; `~/Projects/own/rocq-opam` holds only its 0.3.0
  draft). It can go for 0.9.0. It needs: the tag `v0.9.0` and its
  GitHub release, whose notes carry the URL and SHA-512 of the source
  archive the release job uploads (since 87r1, in place of GitHub's
  generated archive); the package file
  `released/packages/rocq-deduxit/rocq-deduxit.0.9.0/opam` in a fork of
  `rocq-prover/opam` (the opam file at the tag with a `url { src: …
  checksum: "sha512=…" }` section added); `opam lint` and the install on
  every admitted Rocq (rocq-deduxit's `opam.yml` runs it in CI and in
  the release since 87r1; locally `nix develop .#opam -c
  scripts/opam-install.sh 9.0.1 9.1.1 9.2.0 9.3.0`, about an hour,
  network); and the pull request, which is the author's act from their
  account.

## The author's checklist

Before the tags:

- [ ] Nothing to set: the trusted publishers of `deduxit` and
  `deduxit-cli` name `deduxit`/`deduxit`/`release.yml`/`crates-io`, and
  no secret is needed. Confirm on crates.io that both still list theirs.
- [ ] Say yes to rocq-deduxit's tag `v0.9.0`, once its CI is green at
  the release commit.
- [ ] After the planning session has moved deduxit's lock to that tag
  and `ci.yml` is green on `main`, say yes to deduxit's tag `v0.9.0`.

After the tags (the planning session makes them, signed tag objects):

- [ ] Approve the job `cargo publish` in the environment `crates-io`.
- [ ] The Zenodo check above, if the planning session has not reported
  it.
- [ ] When you choose: the opam submission of rocq-deduxit (above).
- [ ] When you choose: an upload of the dataset 2.0.0 to a hub (above).
