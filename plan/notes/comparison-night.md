# The fair comparison night

The author's ask of 2026-12-05: make the comparison with the other
provers fair, then run it, most likely overnight, when they say so.
The rationale and its sources are `bench/TOOLS.md`, "How the comparison
is fair"; this note is how to run it.

## The command

From the repository root at `main`, in a user unit so that it survives
the session (detached, resumable):

```sh
DAY=$(date +%F)
systemd-run --user --unit=deduxit-comparison --collect \
  --working-directory="$PWD" -p MemoryMax=56G -p MemorySwapMax=0 \
  nix develop -c bench/comparison.sh --out "bench/comparison/$DAY" \
    --cores 2,3,4,5,6,7,8,9,10,11,12 --default-cores 13,14
```

- 11 sequential streams on cores 2 to 12, deduxit's default on 13 and
  14, core 15 and the desktop's 0 and 1 left free. 12 streams at 4 GiB
  each are 48 GiB of the machine's 62.
- The limit is the script's default, 60 s: CPU time on one thread, wall
  time for deduxit's default. Every pass runs with `--stop-series`.
- Before: the machine idle (no other session's runs, `systemctl --user
  list-timers` and the system's `nix-gc`/`nix-optimise` outside the
  night, which the author stops), on mains. Turning turbo off
  (`/sys/devices/system/cpu/intel_pstate/no_turbo`, root, the author's)
  would make the times steadier; it is optional, since every tool of a
  problem runs on the same core.

## How long

Estimated from the 10 s run of 2026-10-15 and the first-order runs of
2026-11-21/22: about 6 100 runs still meet the limit after the series
rule (LLTP, qcover and the families about 3 100, ILTP's propositional
40, its first-order and equality problems about 3 000), so about 100
core-hours at 60 s, which is 9 to 11 hours on 11 streams, more where
the streams slow each other. deduxit's default stream may be the last
to finish (about 600 runs at its limit on one stream).

A night that ends early loses nothing: stop the unit
(`systemctl --user stop deduxit-comparison`) and run the same command
with the same `--out` the next night; each stream resumes its file and
the ended series from its rows. The passes run small sets, then LLTP's
intuitionistic library (Petri nets last), then ILTP.

## After

- `bench/comparison/$DAY/runs.csv`, `ranking.md`, `figures/` and
  `starts.txt` (the cores, the limit, the throttling) are written at the
  end; commit them with explicit paths.
- `bench/TOOLS.md`'s "Results" gets the new night beside the 10 s one:
  the ranking per group, and how many answers fell between 30 s and
  60 s per tool (whether the curves still rise at 60 s).
- The manual's results page for the comparison, as for earlier nights.
