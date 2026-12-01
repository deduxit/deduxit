# fixup-44: the rocq-deduxit check's generation within a generous time limit

A small fixup: report in `plan/reports/fixups.md` (a section
"fixup-44"). Read `/tmp/linlog-handoff/start-87-common.md`.

## The defect

On 2026-11-28 CI's `rocq-deduxit` check (`modules/rocq-deduxit.nix`)
failed once on a timing flake: one of the certificates it generates with
`deduxit prove … --format rocq` reached the command's default 2 s time
limit on GitHub's runner (an intuitionistic sequent by the cbn
translation, "the time limit of 2s was reached at a copy bound of 434"),
though the same code had passed that job before and passed its rerun.
Every `deduxit prove` the flake's checks run to make a file (in
`modules/rocq-deduxit.nix`, `modules/rocq.nix`, `modules/export.nix`,
`modules/schema.nix`'s `_schema/documents.sh`, `check-certificate`'s
test, the dataset check if it proves) should not depend on a runner's
speed: pass `--timeout` generously (say 60s) where the expected answer
is a decided verdict, or a work limit (`--work-limit`, deterministic)
where that is the better tool, and keep the cases that expect unknown
(those with `|| [ $? -eq 3 ]` or a tight bound on purpose) as they are.

## What to do

Change each such invocation, and build each changed check under the
machine lock on your cores (`nix build
.#checks.x86_64-linux.rocq-deduxit` and the others you touched). No
output changes. The reviewer on Opus at `high` (a light one). "fixup-44:
done, head …" at the end.

## Where you work

Your workspace from fixup-42: `jj new tzxvowun` (fixup-42, rebased onto
main, in CI soon). **Your cores: 4-6.** Beside you: 87d3b, 87d3c,
fixup-43 (none in `modules/`).
