# fixup-33: a first-order "unknown" writes a classical certificate Rocq refuses

A fixup: report in `plan/reports/fixups.md` (a section "fixup-33").
Read `/tmp/linlog-handoff/start-87-common.md` for the net and the
records. It touches a certificate, so **the panel** (the argument member
on what the certificate states; the counterexamples member compiling
certificates), and the reviewer at the end on Opus at `high`.

## The defect

87d4's counterexamples member found it, outside that step and on `main`
too (`plan/reports/87d4-shared-certificates.md`, "The panel"): when a
first-order ordinary sequent's embedding ends "unknown", `prove --format
rocq` writes a classical certificate that Rocq refuses. A certificate is
written only for what was decided: an unknown should write no
certificate, or one whose statement Rocq accepts (say which, from the
code's intent and the manual's Rocq chapter).

## What to do

Find the smallest input that shows it (the member's scratchpad from
87d4 may still hold one: `ls /tmp/claude-1000/*/*/scratchpad` for the
87d4 session), find the path that writes the certificate for an
unknown, and fix it with a test that fails before. The `rocq` and
`check-certificate` nix checks, and `rocq-deduxit` if the deduxit
kernel's certificates are on the path, each under the machine lock. If
the command's output for that input changes, the manual, the guide and
the changelog change with it.

## Where you work

Your workspace from 87e3: `jj new nvwqyuvr` (87e3, in CI now). **Your
cores: 7-9.** Beside you: fixup-34 (`decide_within` and the command's
first-order decision: if the fix belongs in the same function, tell me
before editing it), 87e6 (the nets, the MELL drawing) and 87d1 (the
checker, SVG strings, lltp, mist). "fixup-33: done, head …" at the end.
