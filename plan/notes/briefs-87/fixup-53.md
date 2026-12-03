# fixup-53: the page on Solid 2.0, with astro 7.4.14

A client session (kind `client`): the web client `deduxit.github.io`
alone, in a jj workspace of its own (`jj workspace add --name fixup-53
../deduxit.github.io-fixup-53` from `../deduxit.github.io`, then `jj new
main@origin`, which holds deduxit 0.9.0's pin). Its report is a section
"Session fixup-53" of deduxit's `plan/reports/fixups.md`. The client's
`CLAUDE.md` and rules hold (`web.md`, `island.md`, `flake.md`,
`writing.md`). Opus 5.5 at `high`; `fresh-reviewer` on Opus at `high`
once. **Cores 4-15**, `MemoryMax=8G`; every `nix build` or `nix flake
check` under the machine lock.

## What

The author (2026-12-03): "I saw that solid 2.0 was just included in the
new astro version. Please upgrade to it, even though the release
doesn't pass the age gate yet." That is the author's agreement to pass
the age gate (`.npmrc`'s `min-release-age=14`, `flake.md`'s rule) for
these releases, all published 2026-12-01 or later:
- `astro` 7.4.14 (2026-12-01) and `@astrojs/solid-js` 8.0.0
  (2026-12-01), the integration on Solid 2.0;
- `solid-js` 2.0.4 (2026-11-25), ending `flake.md`'s pin "`solid-js`
  stays on 1.x until the port to Solid 2.0";
- `vite` 8.4.x, only if astro 7.4.14 still nests a second `rolldown`
  under it with vite 8.3 (`flake.md`, "astro moves with vite's
  rolldown"): then vite moves with it, past the gate too, and that
  rule's hold ends. Name it in the report if it was needed.

Each installed alone with `npm install --package-lock-only
--min-release-age=0 PACKAGE@VERSION`, as the rule says; no `npm update`
without names. Read Solid 2.0's and the integration's migration notes
from their current docs (the release notes, the Solid docs site), not
from memory, and port every island to it in the idiom Solid 2.0
recommends: what changed in signals, effects, stores, resources,
`createResource`/async, the control-flow components, `Show`/`For`
keys, events and refs, and what the integration changed in hydration
and `client:` directives. Behaviour stays as it is: every unit test,
the Playwright suite and the page as a visitor sees it (check the tabs
by hand in the built-in browser at a desktop and a phone width, light
and dark, a proof step by step in each suite).

Update the rules that name the old pins and holds (`flake.md`, and
`island.md` where it describes Solid's idioms), each change with its
reason. The client's whole `nix flake check` passes; the module's and
the page's bundle size before and after in the report. Push nothing.
The planning session is **deduxit-orchestrator-2**; end with
"fixup-53: done, client head …".
