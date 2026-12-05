# Benchmark results

The baseline of 2026-12-05 on an Intel(R) Core(TM) Ultra X9 388H
(16 cores, 62 GB), release build, from
`bench/baseline.sh`, which writes this file, the CSV files beside it
(`bench/results/2026-12-05/`, one row per run) and a copy of this file as
`bench/RESULTS.md`, the latest baseline's. It started (once more for
every resumption), with the commit it measured, the LLTP problems of its
later stages chosen from `bench/results/2026-09-30/` and its reruns from
`bench/reruns.txt`:

- 2026-12-05 01:36, commit 45186ad744e4 (Record the cache's move to the Cachix organization and its organization-wide token), load average 0.70, sequential streams on CPUs 1 0 2 3
- 2026-12-05 04:18, commit 7836fa36c981 (Plan: the seventh baseline started), load average 0.10, sequential streams on CPUs 1 0 2 3

Its last part took 0 h 27 min, and the scheduled jobs that ran
meanwhile were: none. The package throttled
9742 times for 56 s in that part
(platform profile performance, governor powersave, energy preference balance_performance, turbo on).
The journal of `deduxit-baseline` says every ten minutes what else used
a CPU. The sequential runs went in four
streams at once, each pinned to a CPU of its own (CPUs 1 0 2 3),
which other processes could share (the user's slices could not be kept off them: no cpuset controller); the parallel runs came after them with no stream of the run
beside them, on every core of the machine. A time is the median of up to
three runs; `✓` is proved, `✗` refuted, `?` unknown (`bound`: the copy
bound, `wide`: a context too wide to split, `depth`: the recursion
limit), `>` a time limit reached, `MISMATCH` a verdict against the
problem's known one (for LLTP, the one its header claims; for ILTP, its
intuitionistic status, which also settles a classical theorem and a
minimal non-theorem). `deduxit-bench
summary bench/results/2026-12-05/*.csv` prints the tables again.

## Solved within the time limit

Sequential problems that waited for a CPU for over 1 % of their time (another process slowed them down; `†` in the tables below): 742.

| family | configuration | engines | problems | solved | proved | refuted | late | timeout | bound | other | mismatch | median solved | total solved |
|---|---|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| partition-yes | engines: classical focus j1 | focus | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 185 µs | 482.6 ms |
| partition-yes | engines: classical net j1 | net | 5 | 3 | 3 | 0 | 0 | 2 | 0 | 0 | 0 | 33.0 ms | 559.8 ms |
| partition-no | engines: classical focus j1 | focus | 4 | 4 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 83.2 ms | 4.06 s |
| partition-no | engines: classical net j1 | net | 4 | 2 | 0 | 2 | 0 | 2 | 0 | 0 | 0 | 10.5 ms | 12.2 ms |
| 3-partition-mll-yes | engines: classical focus j1 | focus | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 92 µs | 364 µs |
| 3-partition-mll-yes | engines: classical net j1 | net | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 174 µs | 670 µs |
| 3-partition-mll-no | engines: classical focus j1 | focus | 4 | 4 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 79 µs | 306 µs |
| 3-partition-mll-no | engines: classical net j1 | net | 4 | 4 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 2.5 ms | 9.2 ms |
| wide-m1 | engines: classical focus j1 | focus | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 169 µs | 231.7 ms |
| wide-m1 | engines: classical net j1 | net | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 252 µs | 691.3 ms |
| wide-m2 | engines: classical focus j1 | focus | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 155 µs | 240.9 ms |
| wide-m2 | engines: classical net j1 | net | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 248 µs | 687.0 ms |
| wide-m3 | engines: classical focus j1 | focus | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 157 µs | 203.9 ms |
| wide-m3 | engines: classical net j1 | net | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 282 µs | 697.5 ms |
| wide-m4 | engines: classical focus j1 | focus | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 138 µs | 193.9 ms |
| wide-m4 | engines: classical net j1 | net | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 341 µs | 720.5 ms |
| additive | engines: classical focus j1 | focus | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 392.5 ms | 6.35 s |
| partition-table | engines: classical focus j1 | focus | 13 | 13 | 7 | 6 | 0 | 0 | 0 | 0 | 0 | 117 µs | 2.7 ms |
| partition-table | engines: classical net j1 | net | 13 | 13 | 7 | 6 | 0 | 0 | 0 | 0 | 0 | 2.5 ms | 6.03 s |
| cancellation | engines: classical focus j1 | focus | 1 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 336 µs | 336 µs |
| 3-partition-yes | families: classical auto j1 | focus | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 92 µs | 353 µs |
| 3-partition-no | families: classical auto j1 | focus | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 392 µs | 735 µs |
| 3-partition-mll-yes | families: classical auto j1 | focus | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 82 µs | 324 µs |
| 3-partition-mll-no | families: classical auto j1 | focus | 4 | 4 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 75 µs | 293 µs |
| partition-yes | families: classical auto j1 | focus | 9 | 8 | 8 | 0 | 0 | 1 | 0 | 0 | 0 | 14.9 ms | 79.65 s |
| partition-no | families: classical auto j1 | focus | 7 | 5 | 0 | 5 | 0 | 2 | 0 | 0 | 0 | 471 µs | 4.05 s |
| qbf | families: classical auto j1 | focus | 36 | 34 | 6 | 28 | 0 | 0 | 0 | 2 | 0 | 34.1 ms | 733.81 s |
| wide-m1 | families: classical auto j1 | focus | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 128 µs | 207.4 ms |
| wide-m2 | families: classical auto j1 | focus | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 122 µs | 190.6 ms |
| wide-m3 | families: classical auto j1 | focus | 7 | 7 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 121 µs | 206.9 ms |
| wide-m4 | families: classical auto j1 | focus | 8 | 8 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 124 µs | 193.0 ms |
| mix | families: mix auto j1 | focus, inverse | 6 | 6 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 256.9 ms | 1.05 s |
| counter | families: classical auto j1 | horn | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 43 µs | 263 µs |
| counter-over | families: classical auto j1 | horn | 6 | 6 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 46 µs | 270 µs |
| growing | families: classical auto j1 | focus | 4 | 4 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 18.9 ms | 136.4 ms |
| chain | families: classical auto j1 | focus | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 33.6 ms | 308.7 ms |
| additive | families: classical auto j1 | additive | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 59.7 ms | 252.8 ms |
| lambek-fo | families: intuitionistic auto j1 | two-sided | 20 | 18 | 10 | 8 | 0 | 0 | 0 | 2 | 0 | 4.2 ms | 547.0 ms |
| chain-fo | families: classical auto j1 | focus | 8 | 3 | 3 | 0 | 0 | 0 | 3 | 2 | 0 | 7.4 ms | 314.5 ms |
| witness-fo | families: intuitionistic auto j1 | two-sided | 16 | 15 | 8 | 7 | 0 | 1 | 0 | 0 | 0 | 74 µs | 2.65 s |
| contraction | families: intuitionistic auto j1 | inverse, two-sided | 6 | 4 | 3 | 1 | 0 | 0 | 2 | 0 | 0 | 65.8 ms | 140.8 ms |
| pigeonhole | families: intuitionistic-affine auto j1 | two-sided | 6 | 6 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 286 µs | 40.2 ms |
| euler | families: intuitionistic auto j1 | two-sided | 6 | 6 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 153 µs | 2.3 ms |
| duplicate | families: intuitionistic auto j1 | horn | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 35 µs | 106 µs |
| duplicate | families: classical auto j1 | horn | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 33 µs | 98 µs |
| reach-fo | families: intuitionistic auto j1 | two-sided | 4 | 2 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 1.1 ms | 1.3 ms |
| Problems/LCL | iltp-classical: classical embedding j1 | focus | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 69 µs | 135 µs |
| Problems/LCL | iltp-classical: classical sat j1 | sat | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 44 µs | 83 µs |
| Problems/LCL | iltp-classical: classical auto j1 | focus | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 161 µs | 304 µs |
| Problems/LCL | iltp-classical: classical table j1 | table | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 21 µs | 41 µs |
| Problems/LCL | iltp-classical: classical tableau j1 | tableau | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 68 µs | 133 µs |
| Problems/SYJ | iltp-classical: classical embedding j1 | focus | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 60 µs | 317 µs |
| Problems/SYJ | iltp-classical: classical sat j1 | sat | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 34 µs | 186 µs |
| Problems/SYJ | iltp-classical: classical auto j1 | focus | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 112 µs | 681 µs |
| Problems/SYJ | iltp-classical: classical table j1 | table | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 18 µs | 96 µs |
| Problems/SYJ | iltp-classical: classical tableau j1 | tableau | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 44 µs | 288 µs |
| SYJ105 | iltp-classical: classical embedding j1 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 61 µs | 188 µs |
| SYJ105 | iltp-classical: classical sat j1 | sat | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 45 µs | 135 µs |
| SYJ105 | iltp-classical: classical auto j1 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 140 µs | 436 µs |
| SYJ105 | iltp-classical: classical table j1 | table | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 19 µs | 57 µs |
| SYJ105 | iltp-classical: classical tableau j1 | tableau | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 75 µs | 208 µs |
| SYJ107 | iltp-classical: classical embedding j1 | focus | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 216 µs | 3.8 ms |
| SYJ107 | iltp-classical: classical sat j1 | sat | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 50 µs | 201 µs |
| SYJ107 | iltp-classical: classical auto j1 | focus | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 1.9 ms | 21.7 ms |
| SYJ107 | iltp-classical: classical table j1 | table | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 26 µs | 129 µs |
| SYJ107 | iltp-classical: classical tableau j1 | tableau | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 436 µs | 4.2 ms |
| SYJ201 | iltp-classical: classical embedding j1 | focus | 20 | 4 | 4 | 0 | 0 | 3 | 0 | 13 | 0 | 15.5 ms | 266.6 ms |
| SYJ201 | iltp-classical: classical sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 91 µs | 1.8 ms |
| SYJ201 | iltp-classical: classical auto j1 | focus, sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 20.3 ms | 409.2 ms |
| SYJ201 | iltp-classical: classical table j1 | table | 20 | 4 | 4 | 0 | 0 | 0 | 0 | 16 | 0 | 31 µs | 153 µs |
| SYJ201 | iltp-classical: classical tableau j1 | tableau | 20 | 12 | 12 | 0 | 0 | 0 | 0 | 8 | 0 | 7.4 ms | 152.0 ms |
| SYJ202 | iltp-classical: classical embedding j1 | focus | 20 | 2 | 2 | 0 | 0 | 2 | 0 | 16 | 0 | 319 µs | 369 µs |
| SYJ202 | iltp-classical: classical sat j1 | sat | 20 | 10 | 10 | 0 | 0 | 10 | 0 | 0 | 0 | 2.5 ms | 1.75 s |
| SYJ202 | iltp-classical: classical auto j1 | focus, sat | 20 | 10 | 10 | 0 | 0 | 10 | 0 | 0 | 0 | 46.0 ms | 2.64 s |
| SYJ202 | iltp-classical: classical table j1 | table | 20 | 2 | 2 | 0 | 0 | 0 | 0 | 18 | 0 | 21 µs | 35 µs |
| SYJ202 | iltp-classical: classical tableau j1 | tableau | 20 | 2 | 2 | 0 | 0 | 0 | 0 | 18 | 0 | 346 µs | 387 µs |
| SYJ203 | iltp-classical: classical embedding j1 | focus | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 80 µs | 1.7 ms |
| SYJ203 | iltp-classical: classical sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 62 µs | 1.2 ms |
| SYJ203 | iltp-classical: classical auto j1 | focus | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 423 µs | 9.8 ms |
| SYJ203 | iltp-classical: classical table j1 | table | 20 | 9 | 9 | 0 | 0 | 0 | 0 | 11 | 0 | 23 µs | 396 µs |
| SYJ203 | iltp-classical: classical tableau j1 | tableau | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 314 µs | 7.2 ms |
| SYJ204 | iltp-classical: classical embedding j1 | focus | 20 | 13 | 13 | 0 | 0 | 0 | 0 | 7 | 0 | 875 µs | 1.60 s |
| SYJ204 | iltp-classical: classical sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 51 µs | 989 µs |
| SYJ204 | iltp-classical: classical auto j1 | focus, sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 17.0 ms | 270.2 ms |
| SYJ204 | iltp-classical: classical table j1 | table | 20 | 9 | 9 | 0 | 0 | 0 | 0 | 11 | 0 | 24 µs | 307 µs |
| SYJ204 | iltp-classical: classical tableau j1 | tableau | 20 | 12 | 12 | 0 | 0 | 0 | 0 | 8 | 0 | 3.0 ms | 144.9 ms |
| SYJ205 | iltp-classical: classical embedding j1 | focus | 20 | 17 | 17 | 0 | 0 | 0 | 0 | 3 | 0 | 3.6 ms | 2.70 s |
| SYJ205 | iltp-classical: classical sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 84 µs | 1.7 ms |
| SYJ205 | iltp-classical: classical auto j1 | focus, sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 18.6 ms | 304.0 ms |
| SYJ205 | iltp-classical: classical table j1 | table | 20 | 3 | 3 | 0 | 0 | 0 | 0 | 17 | 0 | 24 µs | 97 µs |
| SYJ205 | iltp-classical: classical tableau j1 | tableau | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 2.5 ms | 55.3 ms |
| SYJ206 | iltp-classical: classical embedding j1 | focus | 20 | 5 | 5 | 0 | 0 | 10 | 0 | 5 | 0 | 160 µs | 1.04 s |
| SYJ206 | iltp-classical: classical sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 321 µs | 6.1 ms |
| SYJ206 | iltp-classical: classical auto j1 | focus, sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 9.1 ms | 352.5 ms |
| SYJ206 | iltp-classical: classical table j1 | table | 20 | 10 | 10 | 0 | 0 | 0 | 0 | 10 | 0 | 28 µs | 339 µs |
| SYJ206 | iltp-classical: classical tableau j1 | tableau | 20 | 6 | 6 | 0 | 0 | 0 | 0 | 14 | 0 | 1.2 ms | 40.0 ms |
| SYJ207 | iltp-classical: classical embedding j1 | focus | 20 | 5 | 5 | 0 | 0 | 3 | 0 | 12 | 0 | 4.2 ms | 1.18 s |
| SYJ207 | iltp-classical: classical sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 84 µs | 1.7 ms |
| SYJ207 | iltp-classical: classical auto j1 | focus, sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 21.1 ms | 383.8 ms |
| SYJ207 | iltp-classical: classical table j1 | table | 20 | 4 | 4 | 0 | 0 | 0 | 0 | 16 | 0 | 26 µs | 151 µs |
| SYJ207 | iltp-classical: classical tableau j1 | tableau | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 73 µs | 1.5 ms |
| SYJ208 | iltp-classical: classical embedding j1 | focus | 20 | 2 | 2 | 0 | 0 | 2 | 0 | 16 | 0 | 336 µs | 399 µs |
| SYJ208 | iltp-classical: classical sat j1 | sat | 20 | 10 | 10 | 0 | 0 | 10 | 0 | 0 | 0 | 2.8 ms | 1.90 s |
| SYJ208 | iltp-classical: classical auto j1 | focus, sat | 20 | 10 | 10 | 0 | 0 | 10 | 0 | 0 | 0 | 54.0 ms | 2.82 s |
| SYJ208 | iltp-classical: classical table j1 | table | 20 | 2 | 2 | 0 | 0 | 0 | 0 | 18 | 0 | 24 µs | 47 µs |
| SYJ208 | iltp-classical: classical tableau j1 | tableau | 20 | 2 | 2 | 0 | 0 | 0 | 0 | 18 | 0 | 404 µs | 459 µs |
| SYJ209 | iltp-classical: classical embedding j1 | focus | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 84 µs | 1.8 ms |
| SYJ209 | iltp-classical: classical sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 64 µs | 1.3 ms |
| SYJ209 | iltp-classical: classical auto j1 | focus | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 399 µs | 10.3 ms |
| SYJ209 | iltp-classical: classical table j1 | table | 20 | 9 | 9 | 0 | 0 | 0 | 0 | 11 | 0 | 22 µs | 389 µs |
| SYJ209 | iltp-classical: classical tableau j1 | tableau | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 303 µs | 7.3 ms |
| SYJ210 | iltp-classical: classical embedding j1 | focus | 20 | 13 | 13 | 0 | 0 | 0 | 0 | 7 | 0 | 885 µs | 1.62 s |
| SYJ210 | iltp-classical: classical sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 55 µs | 1.1 ms |
| SYJ210 | iltp-classical: classical auto j1 | focus, sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 17.2 ms | 286.3 ms |
| SYJ210 | iltp-classical: classical table j1 | table | 20 | 9 | 9 | 0 | 0 | 0 | 0 | 11 | 0 | 23 µs | 329 µs |
| SYJ210 | iltp-classical: classical tableau j1 | tableau | 20 | 12 | 12 | 0 | 0 | 0 | 0 | 8 | 0 | 1.4 ms | 143.5 ms |
| SYJ211 | iltp-classical: classical embedding j1 | focus | 20 | 18 | 18 | 0 | 0 | 0 | 0 | 2 | 0 | 2.7 ms | 2.14 s |
| SYJ211 | iltp-classical: classical sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 67 µs | 1.3 ms |
| SYJ211 | iltp-classical: classical auto j1 | focus, sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 17.2 ms | 264.6 ms |
| SYJ211 | iltp-classical: classical table j1 | table | 20 | 3 | 3 | 0 | 0 | 0 | 0 | 17 | 0 | 21 µs | 84 µs |
| SYJ211 | iltp-classical: classical tableau j1 | tableau | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 335 µs | 7.0 ms |
| SYJ212 | iltp-classical: classical embedding j1 | focus | 20 | 5 | 5 | 0 | 0 | 8 | 0 | 7 | 0 | 161 µs | 579.8 ms |
| SYJ212 | iltp-classical: classical sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 261 µs | 5.7 ms |
| SYJ212 | iltp-classical: classical auto j1 | focus, sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 9.3 ms | 300.8 ms |
| SYJ212 | iltp-classical: classical table j1 | table | 20 | 10 | 10 | 0 | 0 | 0 | 0 | 10 | 0 | 23 µs | 308 µs |
| SYJ212 | iltp-classical: classical tableau j1 | tableau | 20 | 6 | 6 | 0 | 0 | 0 | 0 | 14 | 0 | 1.2 ms | 38.3 ms |
| Problems/SYN | iltp-classical: classical embedding j1 | focus | 19 | 19 | 18 | 1 | 0 | 0 | 0 | 0 | 0 | 53 µs | 1.1 ms |
| Problems/SYN | iltp-classical: classical sat j1 | sat | 19 | 19 | 18 | 1 | 0 | 0 | 0 | 0 | 0 | 37 µs | 736 µs |
| Problems/SYN | iltp-classical: classical auto j1 | focus | 19 | 19 | 18 | 1 | 0 | 0 | 0 | 0 | 0 | 136 µs | 3.2 ms |
| Problems/SYN | iltp-classical: classical table j1 | table | 19 | 19 | 18 | 1 | 0 | 0 | 0 | 0 | 0 | 19 µs | 370 µs |
| Problems/SYN | iltp-classical: classical tableau j1 | tableau | 19 | 19 | 18 | 1 | 0 | 0 | 0 | 0 | 0 | 64 µs | 1.4 ms |
| SYN007 | iltp-classical: classical embedding j1 |  | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | – | – |
| SYN007 | iltp-classical: classical sat j1 | sat | 1 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 693 µs | 693 µs |
| SYN007 | iltp-classical: classical auto j1 | sat | 1 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 704 µs | 704 µs |
| SYN007 | iltp-classical: classical table j1 | table | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | – | – |
| SYN007 | iltp-classical: classical tableau j1 | tableau | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | – | – |
| Problems/LCL | iltp: intuitionistic embedding j1 | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 191 µs | 287 µs |
| Problems/LCL | iltp: intuitionistic ljt j1 | ljt | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 35 µs | 69 µs |
| Problems/LCL | iltp: intuitionistic sat j1 | sat | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 65 µs | 128 µs |
| Problems/LCL | iltp: intuitionistic auto j1 | sat | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 65 µs | 121 µs |
| Problems/LCL | iltp: minimal embedding j1 | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 142 µs | 227 µs |
| Problems/LCL | iltp: minimal ljt j1 | ljt | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 34 µs | 66 µs |
| Problems/LCL | iltp: minimal sat j1 | sat | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 66 µs | 129 µs |
| Problems/LCL | iltp: minimal auto j1 | sat | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 84 µs | 138 µs |
| Problems/SYJ | iltp: intuitionistic embedding j1 | horn, two-sided | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 88 µs | 504 µs |
| Problems/SYJ | iltp: intuitionistic ljt j1 | ljt | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 36 µs | 200 µs |
| Problems/SYJ | iltp: intuitionistic sat j1 | sat | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 45 µs | 274 µs |
| Problems/SYJ | iltp: intuitionistic auto j1 | sat | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 67 µs | 381 µs |
| Problems/SYJ | iltp: minimal embedding j1 | horn, two-sided | 5 | 5 | 4 | 1 | 0 | 0 | 0 | 0 | 0 | 144 µs | 660 µs |
| Problems/SYJ | iltp: minimal ljt j1 | ljt | 5 | 5 | 4 | 1 | 0 | 0 | 0 | 0 | 0 | 36 µs | 180 µs |
| Problems/SYJ | iltp: minimal sat j1 | sat | 5 | 5 | 4 | 1 | 0 | 0 | 0 | 0 | 0 | 50 µs | 251 µs |
| Problems/SYJ | iltp: minimal auto j1 | sat | 5 | 5 | 4 | 1 | 0 | 0 | 0 | 0 | 0 | 60 µs | 300 µs |
| SYJ105 | iltp: intuitionistic embedding j1 | two-sided | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 123 µs | 355 µs |
| SYJ105 | iltp: intuitionistic ljt j1 | ljt | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 61 µs | 168 µs |
| SYJ105 | iltp: intuitionistic sat j1 | sat | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 86 µs | 273 µs |
| SYJ105 | iltp: intuitionistic auto j1 | sat | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 137 µs | 425 µs |
| SYJ105 | iltp: minimal embedding j1 | two-sided | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 120 µs | 362 µs |
| SYJ105 | iltp: minimal ljt j1 | ljt | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 63 µs | 187 µs |
| SYJ105 | iltp: minimal sat j1 | sat | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 95 µs | 291 µs |
| SYJ105 | iltp: minimal auto j1 | sat | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 136 µs | 430 µs |
| SYJ107 | iltp: intuitionistic embedding j1 | two-sided | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 2.8 ms | 30.7 ms |
| SYJ107 | iltp: intuitionistic ljt j1 | ljt | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 97 µs | 410 µs |
| SYJ107 | iltp: intuitionistic sat j1 | sat | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 123 µs | 470 µs |
| SYJ107 | iltp: intuitionistic auto j1 | sat | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 209 µs | 846 µs |
| SYJ107 | iltp: minimal embedding j1 | two-sided | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 3.6 ms | 30.0 ms |
| SYJ107 | iltp: minimal ljt j1 | ljt | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 91 µs | 386 µs |
| SYJ107 | iltp: minimal sat j1 | sat | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 124 µs | 456 µs |
| SYJ107 | iltp: minimal auto j1 | sat | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 202 µs | 804 µs |
| SYJ201 | iltp: intuitionistic embedding j1 | two-sided | 20 | 5 | 5 | 0 | 0 | 15 | 0 | 0 | 0 | 6.3 ms | 1.05 s |
| SYJ201 | iltp: intuitionistic ljt j1 | ljt | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 84.4 ms | 3.42 s |
| SYJ201 | iltp: intuitionistic sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 1.0 ms | 24.9 ms |
| SYJ201 | iltp: intuitionistic auto j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 6.5 ms | 172.2 ms |
| SYJ201 | iltp: minimal embedding j1 | two-sided | 20 | 5 | 5 | 0 | 0 | 15 | 0 | 0 | 0 | 6.4 ms | 1.09 s |
| SYJ201 | iltp: minimal ljt j1 | ljt | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 82.5 ms | 3.37 s |
| SYJ201 | iltp: minimal sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 942 µs | 24.4 ms |
| SYJ201 | iltp: minimal auto j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 7.4 ms | 181.7 ms |
| SYJ202 | iltp: intuitionistic embedding j1 | two-sided | 20 | 3 | 3 | 0 | 0 | 6 | 0 | 11 | 0 | 408 µs | 92.4 ms |
| SYJ202 | iltp: intuitionistic ljt j1 | ljt | 20 | 4 | 4 | 0 | 0 | 3 | 0 | 13 | 0 | 838 µs | 44.1 ms |
| SYJ202 | iltp: intuitionistic sat j1 | sat | 20 | 6 | 6 | 0 | 0 | 14 | 0 | 0 | 0 | 4.1 ms | 381.6 ms |
| SYJ202 | iltp: intuitionistic auto j1 | sat | 20 | 6 | 6 | 0 | 0 | 14 | 0 | 0 | 0 | 17.4 ms | 380.6 ms |
| SYJ202 | iltp: minimal embedding j1 | two-sided | 20 | 3 | 3 | 0 | 0 | 6 | 0 | 11 | 0 | 428 µs | 100.8 ms |
| SYJ202 | iltp: minimal ljt j1 | ljt | 20 | 4 | 4 | 0 | 0 | 3 | 0 | 13 | 0 | 884 µs | 43.7 ms |
| SYJ202 | iltp: minimal sat j1 | sat | 20 | 6 | 6 | 0 | 0 | 14 | 0 | 0 | 0 | 2.6 ms | 387.2 ms |
| SYJ202 | iltp: minimal auto j1 | sat | 20 | 6 | 6 | 0 | 0 | 14 | 0 | 0 | 0 | 11.4 ms | 381.2 ms |
| SYJ203 | iltp: intuitionistic embedding j1 | inverse, two-sided | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 159.9 ms | 2.25 s |
| SYJ203 | iltp: intuitionistic ljt j1 | ljt | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 266 µs | 5.3 ms |
| SYJ203 | iltp: intuitionistic sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 260 µs | 5.2 ms |
| SYJ203 | iltp: intuitionistic auto j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 505 µs | 10.8 ms |
| SYJ203 | iltp: minimal embedding j1 | inverse, two-sided | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 162.4 ms | 2.28 s |
| SYJ203 | iltp: minimal ljt j1 | ljt | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 255 µs | 5.3 ms |
| SYJ203 | iltp: minimal sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 262 µs | 5.4 ms |
| SYJ203 | iltp: minimal auto j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 512 µs | 11.2 ms |
| SYJ204 | iltp: intuitionistic embedding j1 | two-sided | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 248 µs | 7.4 ms |
| SYJ204 | iltp: intuitionistic ljt j1 | ljt | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 78 µs | 1.6 ms |
| SYJ204 | iltp: intuitionistic sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 78 µs | 1.5 ms |
| SYJ204 | iltp: intuitionistic auto j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 147 µs | 2.8 ms |
| SYJ204 | iltp: minimal embedding j1 | two-sided | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 317 µs | 9.7 ms |
| SYJ204 | iltp: minimal ljt j1 | ljt | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 76 µs | 1.6 ms |
| SYJ204 | iltp: minimal sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 77 µs | 1.6 ms |
| SYJ204 | iltp: minimal auto j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 141 µs | 2.7 ms |
| SYJ205 | iltp: intuitionistic embedding j1 | inverse, two-sided | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 139.7 ms | 2.13 s |
| SYJ205 | iltp: intuitionistic ljt j1 | ljt | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 503 µs | 11.4 ms |
| SYJ205 | iltp: intuitionistic sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 158 µs | 3.4 ms |
| SYJ205 | iltp: intuitionistic auto j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 670 µs | 20.5 ms |
| SYJ205 | iltp: minimal embedding j1 | inverse, two-sided | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 144.8 ms | 2.07 s |
| SYJ205 | iltp: minimal ljt j1 | ljt | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 500 µs | 13.5 ms |
| SYJ205 | iltp: minimal sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 181 µs | 3.3 ms |
| SYJ205 | iltp: minimal auto j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 709 µs | 18.2 ms |
| SYJ206 | iltp: intuitionistic embedding j1 | two-sided | 20 | 7 | 7 | 0 | 0 | 12 | 0 | 1 | 0 | 1.3 ms | 671.8 ms |
| SYJ206 | iltp: intuitionistic ljt j1 | ljt | 20 | 16 | 16 | 0 | 0 | 2 | 0 | 2 | 0 | 6.5 ms | 3.04 s |
| SYJ206 | iltp: intuitionistic sat j1 | sat | 20 | 15 | 15 | 0 | 0 | 5 | 0 | 0 | 0 | 9.0 ms | 2.71 s |
| SYJ206 | iltp: intuitionistic auto j1 | sat | 20 | 15 | 15 | 0 | 0 | 5 | 0 | 0 | 0 | 10.9 ms | 2.81 s |
| SYJ206 | iltp: minimal embedding j1 | two-sided | 20 | 7 | 7 | 0 | 0 | 12 | 0 | 1 | 0 | 493 µs | 659.1 ms |
| SYJ206 | iltp: minimal ljt j1 | ljt | 20 | 16 | 16 | 0 | 0 | 1 | 0 | 3 | 0 | 8.7 ms | 3.08 s |
| SYJ206 | iltp: minimal sat j1 | sat | 20 | 15 | 15 | 0 | 0 | 5 | 0 | 0 | 0 | 10.0 ms | 2.23 s |
| SYJ206 | iltp: minimal auto j1 | sat | 20 | 15 | 15 | 0 | 0 | 5 | 0 | 0 | 0 | 12.5 ms | 2.35 s |
| SYJ207 | iltp: intuitionistic embedding j1 | two-sided | 20 | 3 | 0 | 3 | 0 | 17 | 0 | 0 | 0 | 6.0 ms | 532.9 ms |
| SYJ207 | iltp: intuitionistic ljt j1 | ljt | 20 | 5 | 0 | 5 | 0 | 15 | 0 | 0 | 0 | 5.6 ms | 736.8 ms |
| SYJ207 | iltp: intuitionistic sat j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 209 µs | 4.6 ms |
| SYJ207 | iltp: intuitionistic auto j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 216 µs | 4.6 ms |
| SYJ207 | iltp: minimal embedding j1 | two-sided | 20 | 3 | 0 | 3 | 0 | 17 | 0 | 0 | 0 | 6.0 ms | 531.1 ms |
| SYJ207 | iltp: minimal ljt j1 | ljt | 20 | 5 | 0 | 5 | 0 | 15 | 0 | 0 | 0 | 2.7 ms | 754.4 ms |
| SYJ207 | iltp: minimal sat j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 209 µs | 4.6 ms |
| SYJ207 | iltp: minimal auto j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 203 µs | 4.7 ms |
| SYJ208 | iltp: intuitionistic embedding j1 | two-sided | 20 | 3 | 0 | 3 | 0 | 6 | 0 | 11 | 0 | 1.4 ms | 402.0 ms |
| SYJ208 | iltp: intuitionistic ljt j1 | ljt | 20 | 6 | 0 | 6 | 0 | 1 | 0 | 13 | 0 | 666 µs | 416.6 ms |
| SYJ208 | iltp: intuitionistic sat j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 920 µs | 34.8 ms |
| SYJ208 | iltp: intuitionistic auto j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 1.2 ms | 39.7 ms |
| SYJ208 | iltp: minimal embedding j1 | inverse, two-sided | 20 | 3 | 0 | 3 | 3 | 3 | 0 | 11 | 0 | 2.5 ms | 559.8 ms |
| SYJ208 | iltp: minimal ljt j1 | ljt | 20 | 6 | 0 | 6 | 0 | 1 | 0 | 13 | 0 | 604 µs | 361.4 ms |
| SYJ208 | iltp: minimal sat j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 845 µs | 33.7 ms |
| SYJ208 | iltp: minimal auto j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 831 µs | 34.5 ms |
| SYJ209 | iltp: intuitionistic embedding j1 | inverse, two-sided | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 137.9 ms | 1.97 s |
| SYJ209 | iltp: intuitionistic ljt j1 | ljt | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 132 µs | 2.9 ms |
| SYJ209 | iltp: intuitionistic sat j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 108 µs | 2.2 ms |
| SYJ209 | iltp: intuitionistic auto j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 113 µs | 2.2 ms |
| SYJ209 | iltp: minimal embedding j1 | inverse, two-sided | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 143.2 ms | 2.15 s |
| SYJ209 | iltp: minimal ljt j1 | ljt | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 117 µs | 2.6 ms |
| SYJ209 | iltp: minimal sat j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 109 µs | 2.2 ms |
| SYJ209 | iltp: minimal auto j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 112 µs | 2.2 ms |
| SYJ210 | iltp: intuitionistic embedding j1 | two-sided | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 407 µs | 22.1 ms |
| SYJ210 | iltp: intuitionistic ljt j1 | ljt | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 33 µs | 683 µs |
| SYJ210 | iltp: intuitionistic sat j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 48 µs | 943 µs |
| SYJ210 | iltp: intuitionistic auto j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 47 µs | 917 µs |
| SYJ210 | iltp: minimal embedding j1 | two-sided | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 395 µs | 15.1 ms |
| SYJ210 | iltp: minimal ljt j1 | ljt | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 20 µs | 403 µs |
| SYJ210 | iltp: minimal sat j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 47 µs | 932 µs |
| SYJ210 | iltp: minimal auto j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 46 µs | 910 µs |
| SYJ211 | iltp: intuitionistic embedding j1 | inverse, two-sided | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 98.9 ms | 1.83 s |
| SYJ211 | iltp: intuitionistic ljt j1 | ljt | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 5.0 ms | 285.6 ms |
| SYJ211 | iltp: intuitionistic sat j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 138 µs | 2.7 ms |
| SYJ211 | iltp: intuitionistic auto j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 137 µs | 2.7 ms |
| SYJ211 | iltp: minimal embedding j1 | inverse, two-sided | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 102.0 ms | 1.87 s |
| SYJ211 | iltp: minimal ljt j1 | ljt | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 4.5 ms | 271.8 ms |
| SYJ211 | iltp: minimal sat j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 149 µs | 2.8 ms |
| SYJ211 | iltp: minimal auto j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 137 µs | 2.8 ms |
| SYJ212 | iltp: intuitionistic embedding j1 | two-sided | 20 | 14 | 0 | 14 | 0 | 5 | 0 | 1 | 0 | 4.6 ms | 2.63 s |
| SYJ212 | iltp: intuitionistic ljt j1 | ljt | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 108 µs | 2.3 ms |
| SYJ212 | iltp: intuitionistic sat j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 357 µs | 122.5 ms |
| SYJ212 | iltp: intuitionistic auto j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 350 µs | 125.2 ms |
| SYJ212 | iltp: minimal embedding j1 | two-sided | 20 | 14 | 0 | 14 | 2 | 3 | 0 | 1 | 0 | 4.3 ms | 2.49 s |
| SYJ212 | iltp: minimal ljt j1 | ljt | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 69 µs | 1.6 ms |
| SYJ212 | iltp: minimal sat j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 152 µs | 3.4 ms |
| SYJ212 | iltp: minimal auto j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 156 µs | 3.3 ms |
| Problems/SYN | iltp: intuitionistic embedding j1 | two-sided | 19 | 19 | 7 | 12 | 0 | 0 | 0 | 0 | 0 | 65 µs | 1.9 ms |
| Problems/SYN | iltp: intuitionistic ljt j1 | ljt | 19 | 19 | 7 | 12 | 0 | 0 | 0 | 0 | 0 | 28 µs | 581 µs |
| Problems/SYN | iltp: intuitionistic sat j1 | sat | 19 | 19 | 7 | 12 | 0 | 0 | 0 | 0 | 0 | 54 µs | 1.1 ms |
| Problems/SYN | iltp: intuitionistic auto j1 | sat | 19 | 19 | 7 | 12 | 0 | 0 | 0 | 0 | 0 | 49 µs | 1.2 ms |
| Problems/SYN | iltp: minimal embedding j1 | two-sided | 19 | 19 | 6 | 13 | 0 | 0 | 0 | 0 | 0 | 105 µs | 2.1 ms |
| Problems/SYN | iltp: minimal ljt j1 | ljt | 19 | 19 | 6 | 13 | 0 | 0 | 0 | 0 | 0 | 28 µs | 600 µs |
| Problems/SYN | iltp: minimal sat j1 | sat | 19 | 19 | 6 | 13 | 0 | 0 | 0 | 0 | 0 | 50 µs | 1.0 ms |
| Problems/SYN | iltp: minimal auto j1 | sat | 19 | 19 | 6 | 13 | 0 | 0 | 0 | 0 | 0 | 54 µs | 1.1 ms |
| SYN007 | iltp: intuitionistic embedding j1 |  | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | – | – |
| SYN007 | iltp: intuitionistic ljt j1 | ljt | 1 | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 205 µs | 205 µs |
| SYN007 | iltp: intuitionistic sat j1 | sat | 1 | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 400 µs | 400 µs |
| SYN007 | iltp: intuitionistic auto j1 | sat | 1 | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 377 µs | 377 µs |
| SYN007 | iltp: minimal embedding j1 |  | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | – | – |
| SYN007 | iltp: minimal ljt j1 | ljt | 1 | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 218 µs | 218 µs |
| SYN007 | iltp: minimal sat j1 | sat | 1 | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 402 µs | 402 µs |
| SYN007 | iltp: minimal auto j1 | sat | 1 | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 398 µs | 398 µs |
| counter | intuitionistic: intuitionistic auto j1 | horn | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 56 µs | 339 µs |
| counter-over | intuitionistic: intuitionistic auto j1 | horn | 6 | 6 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 72 µs | 391 µs |
| chain | intuitionistic: intuitionistic auto j1 | inverse, two-sided | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 54.4 ms | 349.3 ms |
| 3-partition-yes | intuitionistic: intuitionistic auto j1 | two-sided | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 86 µs | 348 µs |
| 3-partition-no | intuitionistic: intuitionistic auto j1 | two-sided | 1 | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 344 µs | 344 µs |
| ILL/ILLTP-SYJ-01 | lltp-all-cores: intuitionistic auto j16 | two-sided | 31 | 0 | 0 | 0 | 0 | 0 | 15 | 16 | 0 | – | – |
| ILL/ILLTP-SYJ-cbn | lltp-all-cores: intuitionistic auto j16 | two-sided | 31 | 0 | 0 | 0 | 0 | 0 | 16 | 15 | 0 | – | – |
| ILL/ILLTP-SYJ-cbv | lltp-all-cores: intuitionistic auto j16 | two-sided | 31 | 2 | 2 | 0 | 0 | 2 | 6 | 21 | 0 | 2.44 s | 2.54 s |
| ILL/petri-nets/MCC | lltp-all-cores: intuitionistic auto j16 | horn | 1009 | 991 | 991 | 0 | 0 | 17 | 0 | 1 | 0 | 261 µs | 12.17 s |
| ILL/ILLTP-SYJ-01 | lltp-all-cores-generous: intuitionistic auto j16 | two-sided | 5 | 0 | 0 | 0 | 0 | 0 | 1 | 4 | 0 | – | – |
| ILL/ILLTP-SYJ-cbn | lltp-all-cores-generous: intuitionistic auto j16 | two-sided | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 | – | – |
| ILL/ILLTP-SYJ-cbv | lltp-all-cores-generous: intuitionistic auto j16 | two-sided | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | – | – |
| ILL/petri-nets/MCC | lltp-classical: classical auto j1 | horn | 3137 | 3071 | 3071 | 0 | 0 | 58 | 0 | 8 | 0 | 388 µs | 39.55 s |
| ILL/misc | lltp-classical: classical auto j1 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 70 µs | 303 µs |
| ILL/Non-theorems | lltp-classical: classical auto j1 | focus | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | – | – |
| ILL/KLE-cbv | lltp-classical: classical auto j1 | focus | 88 | 75 | 64 | 11 | 0 | 0 | 13 | 0 | 0 | 57 µs | 4.6 ms |
| ILL/KLE-cbn | lltp-classical: classical auto j1 | focus | 88 | 76 | 66 | 10 | 0 | 0 | 12 | 0 | 0 | 92 µs | 6.7 ms |
| ILL/KLE-IMP-CONJ/NON-THEOREMS | lltp-classical: classical auto j1 | focus | 22 | 22 | 0 | 22 | 0 | 0 | 0 | 0 | 0 | 38 µs | 910 µs |
| ILL/KLE-IMP-CONJ | lltp-classical: classical auto j1 | focus | 222 | 162 | 162 | 0 | 0 | 0 | 60 | 0 | 0 | 56 µs | 10.7 ms |
| ILL/KLE-IMP-CONJ/ALT | lltp-classical: classical auto j1 | focus | 27 | 27 | 27 | 0 | 0 | 0 | 0 | 0 | 0 | 46 µs | 1.6 ms |
| ILL/KLE-01 | lltp-classical: classical auto j1 | focus | 88 | 58 | 48 | 10 | 0 | 0 | 30 | 0 | 0 | 62 µs | 3.8 ms |
| ILL/ILLTP-SYN-cbv | lltp-classical: classical auto j1 | focus | 19 | 18 | 7 | 11 | 0 | 0 | 1 | 0 | 0 | 58 µs | 1.0 ms |
| ILL/ILLTP-SYN-cbn | lltp-classical: classical auto j1 | focus | 19 | 18 | 6 | 12 | 0 | 0 | 1 | 0 | 0 | 80 µs | 1.3 ms |
| ILL/ILLTP-SYN-01 | lltp-classical: classical auto j1 | focus | 19 | 14 | 4 | 10 | 0 | 0 | 5 | 0 | 0 | 52 µs | 747 µs |
| ILL/ILLTP-SYJ-cbv | lltp-classical: classical auto j1 | focus | 252 | 43 | 19 | 24 | 0 | 22 | 175 | 12 | 0 | 73 µs | 3.60 s |
| ILL/ILLTP-SYJ-cbn | lltp-classical: classical auto j1 | focus, horn | 252 | 38 | 13 | 25 | 0 | 3 | 187 | 24 | 0 | 125 µs | 4.4 ms |
| ILL/ILLTP-SYJ-01 | lltp-classical: classical auto j1 | focus, horn | 252 | 34 | 10 | 24 | 0 | 2 | 192 | 24 | 0 | 86 µs | 3.6 ms |
| ILL/ILLTP-LCL-cbv | lltp-classical: classical auto j1 | focus | 2 | 1 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 70 µs | 70 µs |
| ILL/ILLTP-LCL-cbn | lltp-classical: classical auto j1 | focus | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 116 µs | 185 µs |
| ILL/ILLTP-LCL-01 | lltp-classical: classical auto j1 | focus | 2 | 1 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 75 µs | 75 µs |
| CLL/misc | lltp-classical: classical auto j1 | focus | 14 | 8 | 8 | 0 | 0 | 0 | 6 | 0 | 0 | 43 µs | 415 µs |
| CLL/Non-theorems | lltp-classical: classical auto j1 | focus | 3 | 3 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 50 µs | 177 µs |
| ILL/ILLTP-SYJ-01 | lltp-classical-generous: classical auto j1 | focus | 4 | 0 | 0 | 0 | 0 | 1 | 1 | 2 | 0 | – | – |
| ILL/ILLTP-SYJ-cbn | lltp-classical-generous: classical auto j1 | focus | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | – | – |
| ILL/ILLTP-SYJ-cbv | lltp-classical-generous: classical auto j1 | focus | 3 | 0 | 0 | 0 | 0 | 1 | 0 | 2 | 0 | – | – |
| ILL/petri-nets/MCC | lltp-classical-generous: classical auto j1 | horn | 25 | 25 | 25 | 0 | 0 | 0 | 0 | 0 | 0 | 240 µs | 37.4 ms |
| ILL/ILLTP-LCL-01 | lltp-copies-10: intuitionistic auto j1 | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 131 µs | 229 µs |
| ILL/ILLTP-LCL-cbn | lltp-copies-10: intuitionistic auto j1 | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 143 µs | 216 µs |
| ILL/ILLTP-LCL-cbv | lltp-copies-10: intuitionistic auto j1 | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 93 µs | 175 µs |
| ILL/ILLTP-SYJ-01 | lltp-copies-10: intuitionistic auto j1 | inverse, two-sided | 209 | 94 | 52 | 42 | 0 | 61 | 54 | 0 | 4 | 1.8 ms | 6.46 s |
| ILL/ILLTP-SYJ-cbn | lltp-copies-10: intuitionistic auto j1 | inverse, two-sided | 209 | 124 | 64 | 60 | 0 | 49 | 36 | 0 | 4 | 1.3 ms | 15.25 s |
| ILL/ILLTP-SYJ-cbv | lltp-copies-10: intuitionistic auto j1 | inverse, two-sided | 209 | 123 | 76 | 47 | 0 | 56 | 30 | 0 | 4 | 4.4 ms | 51.07 s |
| ILL/ILLTP-SYN-01 | lltp-copies-10: intuitionistic auto j1 | two-sided | 8 | 7 | 3 | 4 | 0 | 0 | 1 | 0 | 0 | 99 µs | 914 µs |
| ILL/ILLTP-SYN-cbn | lltp-copies-10: intuitionistic auto j1 | two-sided | 8 | 8 | 3 | 5 | 0 | 0 | 0 | 0 | 0 | 108 µs | 798 µs |
| ILL/ILLTP-SYN-cbv | lltp-copies-10: intuitionistic auto j1 | two-sided | 8 | 8 | 3 | 5 | 0 | 0 | 0 | 0 | 0 | 61 µs | 607 µs |
| ILL/KLE-01 | lltp-copies-10: intuitionistic auto j1 | two-sided | 38 | 37 | 28 | 9 | 0 | 0 | 1 | 0 | 8 | 141 µs | 38.7 ms |
| ILL/KLE-IMP-CONJ | lltp-copies-10: intuitionistic auto j1 | two-sided | 60 | 60 | 60 | 0 | 0 | 0 | 0 | 0 | 0 | 116 µs | 7.8 ms |
| ILL/KLE-cbn | lltp-copies-10: intuitionistic auto j1 | two-sided | 38 | 38 | 28 | 10 | 0 | 0 | 0 | 0 | 9 | 110 µs | 9.5 ms |
| ILL/KLE-cbv | lltp-copies-10: intuitionistic auto j1 | two-sided | 38 | 37 | 28 | 9 | 0 | 0 | 1 | 0 | 8 | 69 µs | 10.3 ms |
| ILL/Non-theorems | lltp-copies-10: intuitionistic auto j1 | two-sided | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | – | – |
| ILL/petri-nets/MCC | lltp-copies-10: intuitionistic auto j1 | horn | 171 | 171 | 171 | 0 | 0 | 0 | 0 | 0 | 0 | 185 µs | 1.81 s |
| ILL/ILLTP-LCL-01 | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 155 µs | 282 µs |
| ILL/ILLTP-LCL-cbn | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 143 µs | 253 µs |
| ILL/ILLTP-LCL-cbv | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 156 µs | 276 µs |
| ILL/ILLTP-SYJ-01 | lltp-default: intuitionistic auto j16 pool after 0.1s | horn, inverse, two-sided | 252 | 137 | 67 | 70 | 0 | 87 | 0 | 28 | 4 | 17.2 ms | 18.23 s |
| ILL/ILLTP-SYJ-cbn | lltp-default: intuitionistic auto j16 pool after 0.1s | horn, inverse, two-sided | 252 | 164 | 85 | 79 | 0 | 61 | 0 | 27 | 4 | 780 µs | 8.13 s |
| ILL/ILLTP-SYJ-cbv | lltp-default: intuitionistic auto j16 pool after 0.1s | inverse, two-sided | 252 | 154 | 81 | 73 | 0 | 76 | 0 | 22 | 4 | 11.7 ms | 29.19 s |
| ILL/ILLTP-SYN-01 | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 19 | 19 | 7 | 12 | 0 | 0 | 0 | 0 | 2 | 111 µs | 6.4 ms |
| ILL/ILLTP-SYN-cbn | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 19 | 19 | 6 | 13 | 0 | 0 | 0 | 0 | 3 | 110 µs | 2.2 ms |
| ILL/ILLTP-SYN-cbv | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 19 | 19 | 7 | 12 | 0 | 0 | 0 | 0 | 2 | 124 µs | 2.6 ms |
| ILL/KLE-01 | lltp-default: intuitionistic auto j16 pool after 0.1s | inverse, two-sided | 88 | 87 | 76 | 11 | 1 | 0 | 0 | 0 | 11 | 133 µs | 628.2 ms |
| ILL/KLE-IMP-CONJ/ALT | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 27 | 27 | 27 | 0 | 0 | 0 | 0 | 0 | 0 | 92 µs | 2.8 ms |
| ILL/KLE-IMP-CONJ | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 222 | 222 | 222 | 0 | 0 | 0 | 0 | 0 | 0 | 124 µs | 30.9 ms |
| ILL/KLE-IMP-CONJ/NON-THEOREMS | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 22 | 22 | 0 | 22 | 0 | 0 | 0 | 0 | 0 | 85 µs | 1.9 ms |
| ILL/KLE-cbn | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 88 | 88 | 76 | 12 | 0 | 0 | 0 | 0 | 11 | 134 µs | 159.9 ms |
| ILL/KLE-cbv | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 88 | 88 | 76 | 12 | 0 | 0 | 0 | 0 | 11 | 113 µs | 206.1 ms |
| ILL/Non-theorems | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 1 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | – | – |
| ILL/misc | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 106 µs | 375 µs |
| ILL/petri-nets/MCC | lltp-default: intuitionistic auto j16 pool after 0.1s | horn | 3137 | 3069 | 3069 | 0 | 0 | 66 | 0 | 2 | 0 | 592 µs | 32.32 s |
| ILL/ILLTP-LCL-01 | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 135 µs | 216 µs |
| ILL/ILLTP-LCL-cbn | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 82 µs | 150 µs |
| ILL/ILLTP-LCL-cbv | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 108 µs | 205 µs |
| ILL/ILLTP-SYJ-01 | lltp-forward: intuitionistic auto j1 bias factors | horn, inverse, two-sided | 252 | 139 | 69 | 70 | 0 | 87 | 1 | 25 | 4 | 12.0 ms | 31.66 s |
| ILL/ILLTP-SYJ-cbn | lltp-forward: intuitionistic auto j1 bias factors | horn, inverse, two-sided | 252 | 170 | 86 | 84 | 0 | 59 | 0 | 23 | 4 | 451 µs | 16.07 s |
| ILL/ILLTP-SYJ-cbv | lltp-forward: intuitionistic auto j1 bias factors | inverse, two-sided | 252 | 162 | 86 | 76 | 0 | 78 | 0 | 12 | 4 | 12.1 ms | 68.68 s |
| ILL/ILLTP-SYN-01 | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 19 | 19 | 7 | 12 | 0 | 0 | 0 | 0 | 2 | 55 µs | 4.1 ms |
| ILL/ILLTP-SYN-cbn | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 19 | 19 | 6 | 13 | 0 | 0 | 0 | 0 | 3 | 45 µs | 963 µs |
| ILL/ILLTP-SYN-cbv | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 19 | 19 | 7 | 12 | 0 | 0 | 0 | 0 | 2 | 51 µs | 1.1 ms |
| ILL/KLE-01 | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 88 | 87 | 76 | 11 | 0 | 0 | 1 | 0 | 10 | 66 µs | 944.6 ms |
| ILL/KLE-IMP-CONJ/ALT | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 27 | 27 | 27 | 0 | 0 | 0 | 0 | 0 | 0 | 43 µs | 1.2 ms |
| ILL/KLE-IMP-CONJ | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 222 | 222 | 222 | 0 | 0 | 0 | 0 | 0 | 0 | 54 µs | 15.5 ms |
| ILL/KLE-IMP-CONJ/NON-THEOREMS | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 22 | 22 | 0 | 22 | 0 | 0 | 0 | 0 | 0 | 36 µs | 863 µs |
| ILL/KLE-cbn | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 88 | 88 | 76 | 12 | 0 | 0 | 0 | 0 | 11 | 48 µs | 37.9 ms |
| ILL/KLE-cbv | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 88 | 87 | 76 | 11 | 0 | 0 | 1 | 0 | 10 | 55 µs | 79.0 ms |
| ILL/Non-theorems | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | – | – |
| ILL/misc | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 52 µs | 161 µs |
| ILL/petri-nets/MCC | lltp-forward: intuitionistic auto j1 bias factors | horn | 3137 | 3071 | 3071 | 0 | 0 | 57 | 0 | 9 | 0 | 398 µs | 35.82 s |
| ILL/ILLTP-LCL-01 | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 2 | 1 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 109 µs | 109 µs |
| ILL/ILLTP-LCL-cbn | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 164 µs | 238 µs |
| ILL/ILLTP-LCL-cbv | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 2 | 1 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 81 µs | 81 µs |
| ILL/ILLTP-SYJ-01 | lltp-intuitionistic: intuitionistic auto j1 | horn, two-sided | 252 | 34 | 10 | 24 | 0 | 4 | 189 | 25 | 3 | 90 µs | 3.7 ms |
| ILL/ILLTP-SYJ-cbn | lltp-intuitionistic: intuitionistic auto j1 | horn, two-sided | 252 | 38 | 13 | 25 | 0 | 4 | 186 | 24 | 4 | 163 µs | 5.7 ms |
| ILL/ILLTP-SYJ-cbv | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 252 | 43 | 19 | 24 | 0 | 23 | 174 | 12 | 3 | 91 µs | 3.82 s |
| ILL/ILLTP-SYN-01 | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 19 | 14 | 4 | 10 | 0 | 0 | 5 | 0 | 2 | 55 µs | 841 µs |
| ILL/ILLTP-SYN-cbn | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 19 | 18 | 6 | 12 | 0 | 0 | 1 | 0 | 3 | 88 µs | 1.5 ms |
| ILL/ILLTP-SYN-cbv | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 19 | 18 | 7 | 11 | 0 | 0 | 1 | 0 | 2 | 60 µs | 1.1 ms |
| ILL/KLE-01 | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 88 | 58 | 48 | 10 | 0 | 0 | 30 | 0 | 10 | 68 µs | 4.2 ms |
| ILL/KLE-IMP-CONJ/ALT | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 27 | 27 | 27 | 0 | 0 | 0 | 0 | 0 | 0 | 55 µs | 1.8 ms |
| ILL/KLE-IMP-CONJ | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 222 | 162 | 162 | 0 | 0 | 0 | 60 | 0 | 0 | 66 µs | 12.3 ms |
| ILL/KLE-IMP-CONJ/NON-THEOREMS | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 22 | 22 | 0 | 22 | 0 | 0 | 0 | 0 | 0 | 43 µs | 1.0 ms |
| ILL/KLE-cbn | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 88 | 76 | 66 | 10 | 0 | 0 | 12 | 0 | 10 | 96 µs | 7.2 ms |
| ILL/KLE-cbv | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 88 | 75 | 64 | 11 | 0 | 0 | 13 | 0 | 10 | 65 µs | 5.0 ms |
| ILL/Non-theorems | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | – | – |
| ILL/misc | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 65 µs | 246 µs |
| ILL/petri-nets/MCC | lltp-intuitionistic: intuitionistic auto j1 | horn | 3137 | 3071 | 3071 | 0 | 0 | 58 | 0 | 8 | 0 | 424 µs | 40.46 s |
| ILL/ILLTP-SYJ-01 | lltp-intuitionistic-generous: intuitionistic auto j1 | two-sided | 4 | 0 | 0 | 0 | 0 | 1 | 0 | 3 | 0 | – | – |
| ILL/ILLTP-SYJ-cbn | lltp-intuitionistic-generous: intuitionistic auto j1 | two-sided | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | – | – |
| ILL/ILLTP-SYJ-cbv | lltp-intuitionistic-generous: intuitionistic auto j1 | two-sided | 3 | 0 | 0 | 0 | 0 | 1 | 0 | 2 | 0 | – | – |
| ILL/petri-nets/MCC | lltp-intuitionistic-generous: intuitionistic auto j1 | horn | 19 | 19 | 19 | 0 | 0 | 0 | 0 | 0 | 0 | 272 µs | 36.5 ms |
| ILL/ILLTP-LCL-01 | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 2 | 1 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 107 µs | 107 µs |
| ILL/ILLTP-LCL-cbn | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 87 µs | 154 µs |
| ILL/ILLTP-LCL-cbv | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 2 | 1 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 75 µs | 75 µs |
| ILL/ILLTP-SYJ-01 | lltp-rarer: intuitionistic auto j1 bias rarer | horn, two-sided | 252 | 34 | 10 | 24 | 0 | 4 | 189 | 25 | 3 | 92 µs | 3.7 ms |
| ILL/ILLTP-SYJ-cbn | lltp-rarer: intuitionistic auto j1 bias rarer | horn, two-sided | 252 | 37 | 13 | 24 | 0 | 5 | 187 | 23 | 4 | 69 µs | 2.9 ms |
| ILL/ILLTP-SYJ-cbv | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 252 | 43 | 19 | 24 | 0 | 23 | 174 | 12 | 3 | 79 µs | 3.80 s |
| ILL/ILLTP-SYN-01 | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 19 | 14 | 4 | 10 | 0 | 0 | 5 | 0 | 2 | 51 µs | 765 µs |
| ILL/ILLTP-SYN-cbn | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 19 | 18 | 6 | 12 | 0 | 0 | 1 | 0 | 3 | 46 µs | 944 µs |
| ILL/ILLTP-SYN-cbv | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 19 | 18 | 7 | 11 | 0 | 0 | 1 | 0 | 2 | 53 µs | 964 µs |
| ILL/KLE-01 | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 88 | 58 | 48 | 10 | 0 | 0 | 30 | 0 | 10 | 60 µs | 3.7 ms |
| ILL/KLE-IMP-CONJ/ALT | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 27 | 27 | 27 | 0 | 0 | 0 | 0 | 0 | 0 | 48 µs | 1.3 ms |
| ILL/KLE-IMP-CONJ | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 222 | 162 | 162 | 0 | 0 | 0 | 60 | 0 | 0 | 52 µs | 8.7 ms |
| ILL/KLE-IMP-CONJ/NON-THEOREMS | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 22 | 22 | 0 | 22 | 0 | 0 | 0 | 0 | 0 | 35 µs | 934 µs |
| ILL/KLE-cbn | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 88 | 76 | 66 | 10 | 0 | 0 | 12 | 0 | 10 | 52 µs | 4.2 ms |
| ILL/KLE-cbv | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 88 | 75 | 64 | 11 | 0 | 0 | 13 | 0 | 10 | 56 µs | 4.4 ms |
| ILL/Non-theorems | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | – | – |
| ILL/misc | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 56 µs | 172 µs |
| ILL/petri-nets/MCC | lltp-rarer: intuitionistic auto j1 bias rarer | horn | 3137 | 3071 | 3071 | 0 | 0 | 58 | 0 | 8 | 0 | 424 µs | 40.50 s |
| ILL/ILLTP-SYJ-01 | lltp-recursion: intuitionistic auto j1 | two-sided | 22 | 0 | 0 | 0 | 0 | 20 | 0 | 2 | 0 | – | – |
| ILL/ILLTP-SYJ-cbn | lltp-recursion: intuitionistic auto j1 | two-sided | 22 | 0 | 0 | 0 | 0 | 20 | 0 | 2 | 0 | – | – |
| ILL/ILLTP-SYJ-cbv | lltp-recursion: intuitionistic auto j1 | two-sided | 22 | 0 | 0 | 0 | 0 | 22 | 0 | 0 | 0 | – | – |
| ILL/petri-nets/MCC | lltp-recursion: intuitionistic auto j1 | horn | 929 | 895 | 895 | 0 | 0 | 32 | 0 | 2 | 0 | 3.5 ms | 18.32 s |
| ILL/petri-nets/MCC | lltp-recursion-generous: intuitionistic auto j1 | horn | 9 | 9 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 2.4 ms | 29.3 ms |
| 3-partition-no | long-1: classical auto j1 | focus | 1 | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 374 µs | 374 µs |
| partition-no | long-1: classical auto j1 | focus | 2 | 1 | 0 | 1 | 0 | 1 | 0 | 0 | 0 | 454 µs | 454 µs |
| partition-yes | long-1: classical auto j1 | focus | 2 | 1 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | 226 µs | 226 µs |
| counter | long-1: classical auto j1 | horn | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 62 µs | 123 µs |
| mix | long-2: mix auto j1 | inverse | 1 | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 277.9 ms | 277.9 ms |
| wide-m3 | long-2: classical auto j1 | focus | 1 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 156 µs | 156 µs |
| wide-m4 | long-2: classical auto j1 | focus | 1 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 133 µs | 133 µs |
| qbf | long-2: classical auto j1 | focus | 2 | 1 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 88.4 ms | 88.4 ms |
| 3-partition-yes | parallel: classical auto j1 | focus | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 102 µs | 418 µs |
| 3-partition-yes | parallel: classical auto j2 | focus | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 246 µs | 1.0 ms |
| 3-partition-yes | parallel: classical auto j4 | focus | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 270 µs | 1.1 ms |
| 3-partition-yes | parallel: classical auto j8 | focus | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 380 µs | 1.5 ms |
| 3-partition-yes | parallel: classical auto j16 | focus | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 591 µs | 2.5 ms |
| 3-partition-no | parallel: classical auto j1 | focus | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 454 µs | 836 µs |
| 3-partition-no | parallel: classical auto j2 | focus | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 530 µs | 1.0 ms |
| 3-partition-no | parallel: classical auto j4 | focus | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 512 µs | 1.0 ms |
| 3-partition-no | parallel: classical auto j8 | focus | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 576 µs | 1.1 ms |
| 3-partition-no | parallel: classical auto j16 | focus | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 680 µs | 1.3 ms |
| partition-yes | parallel: classical auto j1 | focus | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 283 µs | 63.97 s |
| partition-yes | parallel: classical auto j2 | focus | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 620 µs | 69.02 s |
| partition-yes | parallel: classical auto j4 | focus | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 566 µs | 73.24 s |
| partition-yes | parallel: classical auto j8 | focus | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 553 µs | 77.19 s |
| partition-yes | parallel: classical auto j16 | focus | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 843 µs | 15.48 s |
| partition-no | parallel: classical auto j1 | focus | 4 | 3 | 0 | 3 | 0 | 1 | 0 | 0 | 0 | 576 µs | 3.44 s |
| partition-no | parallel: classical auto j2 | focus | 4 | 3 | 0 | 3 | 0 | 1 | 0 | 0 | 0 | 750 µs | 1.99 s |
| partition-no | parallel: classical auto j4 | focus | 4 | 3 | 0 | 3 | 0 | 1 | 0 | 0 | 0 | 579 µs | 1.17 s |
| partition-no | parallel: classical auto j8 | focus | 4 | 3 | 0 | 3 | 0 | 1 | 0 | 0 | 0 | 606 µs | 786.5 ms |
| partition-no | parallel: classical auto j16 | focus | 4 | 3 | 0 | 3 | 0 | 1 | 0 | 0 | 0 | 802 µs | 544.3 ms |
| qbf | parallel: classical auto j1 | focus | 20 | 19 | 3 | 16 | 0 | 0 | 0 | 1 | 0 | 43.0 ms | 199.50 s |
| qbf | parallel: classical auto j2 | focus | 20 | 14 | 3 | 11 | 0 | 0 | 0 | 6 | 0 | 24.8 ms | 13.41 s |
| qbf | parallel: classical auto j4 | focus | 20 | 14 | 3 | 11 | 0 | 0 | 0 | 6 | 0 | 21.2 ms | 13.29 s |
| qbf | parallel: classical auto j8 | focus | 20 | 14 | 3 | 11 | 0 | 0 | 0 | 6 | 0 | 24.8 ms | 13.27 s |
| qbf | parallel: classical auto j16 | focus | 20 | 14 | 3 | 11 | 0 | 0 | 0 | 6 | 0 | 24.4 ms | 13.43 s |
| mix | parallel: mix auto j1 | inverse | 4 | 4 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 274.8 ms | 1.10 s |
| mix | parallel: mix auto j2 | focus | 4 | 3 | 0 | 3 | 1 | 0 | 0 | 0 | 0 | 5.80 s | 75.51 s |
| mix | parallel: mix auto j4 | focus | 4 | 3 | 0 | 3 | 1 | 0 | 0 | 0 | 0 | 6.34 s | 78.50 s |
| mix | parallel: mix auto j8 | focus | 4 | 3 | 0 | 3 | 1 | 0 | 0 | 0 | 0 | 7.87 s | 93.70 s |
| mix | parallel: mix auto j16 | focus | 4 | 3 | 0 | 3 | 1 | 0 | 0 | 0 | 0 | 9.68 s | 120.31 s |
| counter | parallel: classical auto j1 | horn | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 90 µs | 488 µs |
| counter | parallel: classical auto j2 | horn | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 123 µs | 734 µs |
| counter | parallel: classical auto j4 | horn | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 111 µs | 649 µs |
| counter | parallel: classical auto j8 | horn | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 114 µs | 684 µs |
| counter | parallel: classical auto j16 | horn | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 117 µs | 694 µs |
| counter-over | parallel: classical auto j1 | horn | 6 | 6 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 83 µs | 489 µs |
| counter-over | parallel: classical auto j2 | horn | 6 | 6 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 117 µs | 693 µs |
| counter-over | parallel: classical auto j4 | horn | 6 | 6 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 123 µs | 725 µs |
| counter-over | parallel: classical auto j8 | horn | 6 | 6 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 108 µs | 669 µs |
| counter-over | parallel: classical auto j16 | horn | 6 | 6 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 118 µs | 706 µs |
| wide-m3 | parallel: classical auto j1 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 171 µs | 502 µs |
| wide-m3 | parallel: classical auto j2 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 398 µs | 1.1 ms |
| wide-m3 | parallel: classical auto j4 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 350 µs | 1.1 ms |
| wide-m3 | parallel: classical auto j8 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 471 µs | 1.4 ms |
| wide-m3 | parallel: classical auto j16 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 719 µs | 2.1 ms |
| wide-m4 | parallel: classical auto j1 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 153 µs | 478 µs |
| wide-m4 | parallel: classical auto j2 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 319 µs | 1.1 ms |
| wide-m4 | parallel: classical auto j4 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 377 µs | 1.1 ms |
| wide-m4 | parallel: classical auto j8 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 496 µs | 1.5 ms |
| wide-m4 | parallel: classical auto j16 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 698 µs | 2.0 ms |
| 3-partition-mll-no | parallel-net: classical net j1 | net | 3 | 3 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 997 µs | 3.1 ms |
| 3-partition-mll-no | parallel-net: classical net j2 | net | 3 | 3 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 1.1 ms | 2.9 ms |
| 3-partition-mll-no | parallel-net: classical net j4 | net | 3 | 3 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 1.1 ms | 3.5 ms |
| 3-partition-mll-no | parallel-net: classical net j8 | net | 3 | 3 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 1.2 ms | 3.7 ms |
| 3-partition-mll-no | parallel-net: classical net j16 | net | 3 | 3 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 1.3 ms | 4.4 ms |
| partition-table | parallel-net: classical net j1 | net | 13 | 13 | 7 | 6 | 0 | 0 | 0 | 0 | 0 | 1.7 ms | 4.98 s |
| partition-table | parallel-net: classical net j2 | net | 13 | 13 | 7 | 6 | 0 | 0 | 0 | 0 | 0 | 1.2 ms | 1.55 s |
| partition-table | parallel-net: classical net j4 | net | 13 | 13 | 7 | 6 | 0 | 0 | 0 | 0 | 0 | 1.4 ms | 1.25 s |
| partition-table | parallel-net: classical net j8 | net | 13 | 13 | 7 | 6 | 0 | 0 | 0 | 0 | 0 | 2.1 ms | 94.3 ms |
| partition-table | parallel-net: classical net j16 | net | 13 | 13 | 7 | 6 | 0 | 0 | 0 | 0 | 0 | 2.9 ms | 50.8 ms |
| wide-m1 | period-16: classical net j1 period 16 | net | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 477.6 ms | 488.2 ms |
| wide-m2 | period-16: classical net j1 period 16 | net | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 479.6 ms | 486.7 ms |
| 3-partition-mll-no | period-16: classical net j1 period 16 | net | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 1.4 ms | 1.7 ms |
| partition-yes | period-16: classical net j1 period 16 | net | 1 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 3.2 ms | 3.2 ms |
| partition-no | period-16: classical net j1 period 16 | net | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 27.5 ms | 30.1 ms |
| wide-m1 | period-1: classical net j1 period 1 | net | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 1.41 s | 1.43 s |
| wide-m2 | period-1: classical net j1 period 1 | net | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 1.40 s | 1.42 s |
| 3-partition-mll-no | period-1: classical net j1 period 1 | net | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 780 µs | 1.1 ms |
| partition-yes | period-1: classical net j1 period 1 | net | 1 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 2.0 ms | 2.0 ms |
| partition-no | period-1: classical net j1 period 1 | net | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 11.2 ms | 12.9 ms |
| wide-m1 | period-2: classical net j1 period 2 | net | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 914.7 ms | 928.6 ms |
| wide-m2 | period-2: classical net j1 period 2 | net | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 896.1 ms | 909.7 ms |
| 3-partition-mll-no | period-2: classical net j1 period 2 | net | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 883 µs | 1.2 ms |
| partition-yes | period-2: classical net j1 period 2 | net | 1 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 2.3 ms | 2.3 ms |
| partition-no | period-2: classical net j1 period 2 | net | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 12.2 ms | 14.9 ms |
| wide-m1 | period-8: classical net j1 period 8 | net | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 530.3 ms | 538.9 ms |
| wide-m2 | period-8: classical net j1 period 8 | net | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 542.0 ms | 551.1 ms |
| 3-partition-mll-no | period-8: classical net j1 period 8 | net | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 887 µs | 1.2 ms |
| partition-yes | period-8: classical net j1 period 8 | net | 1 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 9.1 ms | 9.1 ms |
| partition-no | period-8: classical net j1 period 8 | net | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 32.9 ms | 34.6 ms |

## Counters of the decided problems

| family | configuration | decided | nodes | splits | memo_hits | memo_entries | links | tests |
|---|---|--:|--:|--:|--:|--:|--:|--:|
| partition-yes | engines: classical focus j1 | 5 | 330930 | 2909630 | 277975 | 52955 | 0 | 0 |
| partition-yes | engines: classical net j1 | 3 | 98810 | 0 | 0 | 0 | 118133 | 118133 |
| partition-no | engines: classical focus j1 | 4 | 4369900 | 28361297 | 3818668 | 551232 | 0 | 0 |
| partition-no | engines: classical net j1 | 2 | 2486 | 0 | 0 | 0 | 3890 | 3890 |
| 3-partition-mll-yes | engines: classical focus j1 | 4 | 36 | 176 | 0 | 36 | 0 | 0 |
| 3-partition-mll-yes | engines: classical net j1 | 4 | 84 | 0 | 0 | 0 | 84 | 84 |
| 3-partition-mll-no | engines: classical focus j1 | 4 | 4 | 96 | 0 | 4 | 0 | 0 |
| 3-partition-mll-no | engines: classical net j1 | 4 | 1394 | 0 | 0 | 0 | 2615 | 2615 |
| wide-m1 | engines: classical focus j1 | 6 | 2390 | 4268900 | 0 | 2390 | 0 | 0 |
| wide-m1 | engines: classical net j1 | 6 | 4768 | 0 | 0 | 0 | 4768 | 1264 |
| wide-m2 | engines: classical focus j1 | 6 | 2390 | 3203460 | 0 | 2390 | 0 | 0 |
| wide-m2 | engines: classical net j1 | 6 | 4768 | 0 | 0 | 0 | 4768 | 1264 |
| wide-m3 | engines: classical focus j1 | 5 | 2375 | 2848074 | 0 | 2375 | 0 | 0 |
| wide-m3 | engines: classical net j1 | 5 | 4740 | 0 | 0 | 0 | 4740 | 1239 |
| wide-m4 | engines: classical focus j1 | 5 | 2373 | 2670434 | 0 | 2373 | 0 | 0 |
| wide-m4 | engines: classical net j1 | 5 | 4736 | 0 | 0 | 0 | 4736 | 1280 |
| additive | engines: classical focus j1 | 4 | 3036271 | 0 | 869899 | 1487175 | 0 | 0 |
| partition-table | engines: classical focus j1 | 13 | 3629 | 13830 | 2550 | 1079 | 0 | 0 |
| partition-table | engines: classical net j1 | 13 | 2080512 | 0 | 0 | 0 | 2203635 | 804647 |
| cancellation | engines: classical focus j1 | 1 | 925 | 2794 | 713 | 212 | 0 | 0 |
| 3-partition-yes | families: classical auto j1 | 4 | 28 | 140 | 0 | 28 | 0 | 0 |
| 3-partition-no | families: classical auto j1 | 2 | 1894 | 6088 | 1446 | 448 | 0 | 0 |
| 3-partition-mll-yes | families: classical auto j1 | 4 | 36 | 176 | 0 | 36 | 0 | 0 |
| 3-partition-mll-no | families: classical auto j1 | 4 | 4 | 96 | 0 | 4 | 0 | 0 |
| partition-yes | families: classical auto j1 | 8 | 38671826 | 388163209 | 33889921 | 1120561 | 0 | 0 |
| partition-no | families: classical auto j1 | 5 | 4370711 | 28365458 | 3819236 | 551475 | 0 | 0 |
| qbf | families: classical auto j1 | 34 | 825287750 | 5425130223 | 90299364 | 13899059 | 0 | 0 |
| wide-m1 | families: classical auto j1 | 6 | 2390 | 4268900 | 0 | 2390 | 0 | 0 |
| wide-m2 | families: classical auto j1 | 6 | 2390 | 3203460 | 0 | 2390 | 0 | 0 |
| wide-m3 | families: classical auto j1 | 7 | 3437 | 3551165 | 0 | 3437 | 0 | 0 |
| wide-m4 | families: classical auto j1 | 8 | 3468 | 3330514 | 0 | 3468 | 0 | 0 |
| mix | families: mix auto j1 | 6 | 25582 | 439720 | 21232 | 4350 | 0 | 0 |
| counter | families: classical auto j1 | 6 | 120 | 0 | 0 | 120 | 0 | 0 |
| counter-over | families: classical auto j1 | 6 | 171 | 0 | 23 | 148 | 0 | 0 |
| growing | families: classical auto j1 | 4 | 333891 | 166769 | 165396 | 1726 | 0 | 0 |
| chain | families: classical auto j1 | 4 | 86060 | 9484732 | 42220 | 928 | 0 | 0 |
| additive | families: classical auto j1 | 4 | 14404893 | 0 | 3788841 | 2442270 | 0 | 0 |
| lambek-fo | families: intuitionistic auto j1 | 18 | 684 | 13129420 | 0 | 8 | 0 | 0 |
| chain-fo | families: classical auto j1 | 3 | 35451 | 244782 | 0 | 336 | 0 | 0 |
| witness-fo | families: intuitionistic auto j1 | 15 | 83 | 56174203 | 0 | 71 | 0 | 0 |
| contraction | families: intuitionistic auto j1 | 4 | 432903 | 150221 | 310089 | 71663 | 0 | 0 |
| pigeonhole | families: intuitionistic-affine auto j1 | 6 | 547985 | 1002173 | 512974 | 35011 | 0 | 0 |
| euler | families: intuitionistic auto j1 | 6 | 4315 | 31118 | 1893 | 2422 | 0 | 0 |
| duplicate | families: intuitionistic auto j1 | 3 | 11 | 0 | 0 | 11 | 0 | 0 |
| duplicate | families: classical auto j1 | 3 | 11 | 0 | 0 | 11 | 0 | 0 |
| reach-fo | families: intuitionistic auto j1 | 2 | 378 | 4652 | 188 | 100 | 0 | 0 |
| Problems/LCL | iltp-classical: classical embedding j1 | 2 | 7 | 0 | 0 | 7 | 0 | 0 |
| Problems/LCL | iltp-classical: classical sat j1 | 2 | 4 | 0 | 0 | 0 | 0 | 0 |
| Problems/LCL | iltp-classical: classical auto j1 | 2 | 7 | 0 | 0 | 7 | 0 | 0 |
| Problems/LCL | iltp-classical: classical table j1 | 2 | 12 | 0 | 0 | 0 | 0 | 0 |
| Problems/LCL | iltp-classical: classical tableau j1 | 2 | 24 | 0 | 0 | 0 | 0 | 0 |
| Problems/SYJ | iltp-classical: classical embedding j1 | 5 | 24 | 0 | 0 | 24 | 0 | 0 |
| Problems/SYJ | iltp-classical: classical sat j1 | 5 | 2 | 0 | 0 | 0 | 0 | 0 |
| Problems/SYJ | iltp-classical: classical auto j1 | 5 | 24 | 0 | 0 | 24 | 0 | 0 |
| Problems/SYJ | iltp-classical: classical table j1 | 5 | 44 | 0 | 0 | 0 | 0 | 0 |
| Problems/SYJ | iltp-classical: classical tableau j1 | 5 | 47 | 0 | 0 | 0 | 0 | 0 |
| SYJ105 | iltp-classical: classical embedding j1 | 3 | 6 | 0 | 0 | 6 | 0 | 0 |
| SYJ105 | iltp-classical: classical sat j1 | 3 | 3 | 0 | 0 | 0 | 0 | 0 |
| SYJ105 | iltp-classical: classical auto j1 | 3 | 6 | 0 | 0 | 6 | 0 | 0 |
| SYJ105 | iltp-classical: classical table j1 | 3 | 14 | 0 | 0 | 0 | 0 | 0 |
| SYJ105 | iltp-classical: classical tableau j1 | 3 | 27 | 0 | 0 | 0 | 0 | 0 |
| SYJ107 | iltp-classical: classical embedding j1 | 4 | 3510 | 0 | 0 | 3510 | 0 | 0 |
| SYJ107 | iltp-classical: classical sat j1 | 4 | 10 | 0 | 0 | 0 | 0 | 0 |
| SYJ107 | iltp-classical: classical auto j1 | 4 | 3510 | 0 | 0 | 3510 | 0 | 0 |
| SYJ107 | iltp-classical: classical table j1 | 4 | 680 | 0 | 0 | 0 | 0 | 0 |
| SYJ107 | iltp-classical: classical tableau j1 | 4 | 832 | 0 | 0 | 0 | 0 | 0 |
| SYJ201 | iltp-classical: classical embedding j1 | 4 | 193752 | 0 | 0 | 193752 | 0 | 0 |
| SYJ201 | iltp-classical: classical sat j1 | 20 | 40 | 0 | 0 | 0 | 0 | 0 |
| SYJ201 | iltp-classical: classical auto j1 | 20 | 1332 | 0 | 0 | 1296 | 0 | 0 |
| SYJ201 | iltp-classical: classical table j1 | 4 | 680 | 0 | 0 | 0 | 0 | 0 |
| SYJ201 | iltp-classical: classical tableau j1 | 12 | 17244 | 0 | 0 | 0 | 0 | 0 |
| SYJ202 | iltp-classical: classical embedding j1 | 2 | 513 | 0 | 0 | 513 | 0 | 0 |
| SYJ202 | iltp-classical: classical sat j1 | 10 | 140543 | 0 | 0 | 0 | 0 | 0 |
| SYJ202 | iltp-classical: classical auto j1 | 10 | 141054 | 0 | 0 | 513 | 0 | 0 |
| SYJ202 | iltp-classical: classical table j1 | 2 | 68 | 0 | 0 | 0 | 0 | 0 |
| SYJ202 | iltp-classical: classical tableau j1 | 2 | 114 | 0 | 0 | 0 | 0 | 0 |
| SYJ203 | iltp-classical: classical embedding j1 | 20 | 230 | 0 | 0 | 230 | 0 | 0 |
| SYJ203 | iltp-classical: classical sat j1 | 20 | 20 | 0 | 0 | 0 | 0 | 0 |
| SYJ203 | iltp-classical: classical auto j1 | 20 | 230 | 0 | 0 | 230 | 0 | 0 |
| SYJ203 | iltp-classical: classical table j1 | 9 | 2044 | 0 | 0 | 0 | 0 | 0 |
| SYJ203 | iltp-classical: classical tableau j1 | 20 | 860 | 0 | 0 | 0 | 0 | 0 |
| SYJ204 | iltp-classical: classical embedding j1 | 13 | 2391483 | 0 | 0 | 1845736 | 0 | 0 |
| SYJ204 | iltp-classical: classical sat j1 | 20 | 19 | 0 | 0 | 0 | 0 | 0 |
| SYJ204 | iltp-classical: classical auto j1 | 20 | 9852 | 0 | 0 | 9840 | 0 | 0 |
| SYJ204 | iltp-classical: classical table j1 | 9 | 2044 | 0 | 0 | 0 | 0 | 0 |
| SYJ204 | iltp-classical: classical tableau j1 | 12 | 32724 | 0 | 0 | 0 | 0 | 0 |
| SYJ205 | iltp-classical: classical embedding j1 | 17 | 2097136 | 0 | 0 | 2097136 | 0 | 0 |
| SYJ205 | iltp-classical: classical sat j1 | 20 | 87 | 0 | 0 | 0 | 0 | 0 |
| SYJ205 | iltp-classical: classical auto j1 | 20 | 8221 | 0 | 0 | 8176 | 0 | 0 |
| SYJ205 | iltp-classical: classical table j1 | 3 | 672 | 0 | 0 | 0 | 0 | 0 |
| SYJ205 | iltp-classical: classical tableau j1 | 20 | 7120 | 0 | 0 | 0 | 0 | 0 |
| SYJ206 | iltp-classical: classical embedding j1 | 5 | 666178 | 0 | 0 | 666178 | 0 | 0 |
| SYJ206 | iltp-classical: classical sat j1 | 20 | 2318 | 0 | 0 | 0 | 0 | 0 |
| SYJ206 | iltp-classical: classical auto j1 | 20 | 7192 | 0 | 0 | 4902 | 0 | 0 |
| SYJ206 | iltp-classical: classical table j1 | 10 | 2046 | 0 | 0 | 0 | 0 | 0 |
| SYJ206 | iltp-classical: classical tableau j1 | 6 | 11195 | 0 | 0 | 0 | 0 | 0 |
| SYJ207 | iltp-classical: classical embedding j1 | 5 | 647694 | 0 | 0 | 647694 | 0 | 0 |
| SYJ207 | iltp-classical: classical sat j1 | 20 | 20 | 0 | 0 | 0 | 0 | 0 |
| SYJ207 | iltp-classical: classical auto j1 | 20 | 360 | 0 | 0 | 342 | 0 | 0 |
| SYJ207 | iltp-classical: classical table j1 | 4 | 680 | 0 | 0 | 0 | 0 | 0 |
| SYJ207 | iltp-classical: classical tableau j1 | 20 | 80 | 0 | 0 | 0 | 0 | 0 |
| SYJ208 | iltp-classical: classical embedding j1 | 2 | 513 | 0 | 0 | 513 | 0 | 0 |
| SYJ208 | iltp-classical: classical sat j1 | 10 | 146967 | 0 | 0 | 0 | 0 | 0 |
| SYJ208 | iltp-classical: classical auto j1 | 10 | 147477 | 0 | 0 | 513 | 0 | 0 |
| SYJ208 | iltp-classical: classical table j1 | 2 | 68 | 0 | 0 | 0 | 0 | 0 |
| SYJ208 | iltp-classical: classical tableau j1 | 2 | 131 | 0 | 0 | 0 | 0 | 0 |
| SYJ209 | iltp-classical: classical embedding j1 | 20 | 230 | 0 | 0 | 230 | 0 | 0 |
| SYJ209 | iltp-classical: classical sat j1 | 20 | 20 | 0 | 0 | 0 | 0 | 0 |
| SYJ209 | iltp-classical: classical auto j1 | 20 | 230 | 0 | 0 | 230 | 0 | 0 |
| SYJ209 | iltp-classical: classical table j1 | 9 | 2044 | 0 | 0 | 0 | 0 | 0 |
| SYJ209 | iltp-classical: classical tableau j1 | 20 | 900 | 0 | 0 | 0 | 0 | 0 |
| SYJ210 | iltp-classical: classical embedding j1 | 13 | 2391483 | 0 | 0 | 1845736 | 0 | 0 |
| SYJ210 | iltp-classical: classical sat j1 | 20 | 20 | 0 | 0 | 0 | 0 | 0 |
| SYJ210 | iltp-classical: classical auto j1 | 20 | 9852 | 0 | 0 | 9840 | 0 | 0 |
| SYJ210 | iltp-classical: classical table j1 | 9 | 2044 | 0 | 0 | 0 | 0 | 0 |
| SYJ210 | iltp-classical: classical tableau j1 | 12 | 32748 | 0 | 0 | 0 | 0 | 0 |
| SYJ211 | iltp-classical: classical embedding j1 | 18 | 2097144 | 0 | 0 | 2097144 | 0 | 0 |
| SYJ211 | iltp-classical: classical sat j1 | 20 | 20 | 0 | 0 | 0 | 0 | 0 |
| SYJ211 | iltp-classical: classical auto j1 | 20 | 8194 | 0 | 0 | 8184 | 0 | 0 |
| SYJ211 | iltp-classical: classical table j1 | 3 | 672 | 0 | 0 | 0 | 0 | 0 |
| SYJ211 | iltp-classical: classical tableau j1 | 20 | 1270 | 0 | 0 | 0 | 0 | 0 |
| SYJ212 | iltp-classical: classical embedding j1 | 5 | 666178 | 0 | 0 | 666178 | 0 | 0 |
| SYJ212 | iltp-classical: classical sat j1 | 20 | 2325 | 0 | 0 | 0 | 0 | 0 |
| SYJ212 | iltp-classical: classical auto j1 | 20 | 7197 | 0 | 0 | 4902 | 0 | 0 |
| SYJ212 | iltp-classical: classical table j1 | 10 | 2046 | 0 | 0 | 0 | 0 | 0 |
| SYJ212 | iltp-classical: classical tableau j1 | 6 | 12759 | 0 | 0 | 0 | 0 | 0 |
| Problems/SYN | iltp-classical: classical embedding j1 | 19 | 295 | 0 | 0 | 295 | 0 | 0 |
| Problems/SYN | iltp-classical: classical sat j1 | 19 | 38 | 0 | 0 | 0 | 0 | 0 |
| Problems/SYN | iltp-classical: classical auto j1 | 19 | 295 | 0 | 0 | 295 | 0 | 0 |
| Problems/SYN | iltp-classical: classical table j1 | 19 | 86 | 0 | 0 | 0 | 0 | 0 |
| Problems/SYN | iltp-classical: classical tableau j1 | 19 | 383 | 0 | 0 | 0 | 0 | 0 |
| SYN007 | iltp-classical: classical embedding j1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYN007 | iltp-classical: classical sat j1 | 1 | 292 | 0 | 0 | 0 | 0 | 0 |
| SYN007 | iltp-classical: classical auto j1 | 1 | 292 | 0 | 0 | 0 | 0 | 0 |
| SYN007 | iltp-classical: classical table j1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYN007 | iltp-classical: classical tableau j1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Problems/LCL | iltp: intuitionistic embedding j1 | 2 | 72 | 33 | 24 | 20 | 0 | 0 |
| Problems/LCL | iltp: intuitionistic ljt j1 | 2 | 18 | 0 | 0 | 18 | 0 | 0 |
| Problems/LCL | iltp: intuitionistic sat j1 | 2 | 0 | 0 | 0 | 0 | 0 | 0 |
| Problems/LCL | iltp: intuitionistic auto j1 | 2 | 0 | 0 | 0 | 0 | 0 | 0 |
| Problems/LCL | iltp: minimal embedding j1 | 2 | 72 | 33 | 24 | 20 | 0 | 0 |
| Problems/LCL | iltp: minimal ljt j1 | 2 | 16 | 0 | 0 | 16 | 0 | 0 |
| Problems/LCL | iltp: minimal sat j1 | 2 | 0 | 0 | 0 | 0 | 0 | 0 |
| Problems/LCL | iltp: minimal auto j1 | 2 | 0 | 0 | 0 | 0 | 0 | 0 |
| Problems/SYJ | iltp: intuitionistic embedding j1 | 5 | 240 | 141 | 102 | 68 | 0 | 0 |
| Problems/SYJ | iltp: intuitionistic ljt j1 | 5 | 25 | 0 | 1 | 25 | 0 | 0 |
| Problems/SYJ | iltp: intuitionistic sat j1 | 5 | 1 | 0 | 0 | 0 | 0 | 0 |
| Problems/SYJ | iltp: intuitionistic auto j1 | 5 | 1 | 0 | 0 | 0 | 0 | 0 |
| Problems/SYJ | iltp: minimal embedding j1 | 5 | 176 | 99 | 66 | 46 | 0 | 0 |
| Problems/SYJ | iltp: minimal ljt j1 | 5 | 34 | 0 | 0 | 34 | 0 | 0 |
| Problems/SYJ | iltp: minimal sat j1 | 5 | 1 | 0 | 0 | 0 | 0 | 0 |
| Problems/SYJ | iltp: minimal auto j1 | 5 | 1 | 0 | 0 | 0 | 0 | 0 |
| SYJ105 | iltp: intuitionistic embedding j1 | 3 | 488 | 153 | 160 | 156 | 0 | 0 |
| SYJ105 | iltp: intuitionistic ljt j1 | 3 | 30 | 0 | 0 | 30 | 0 | 0 |
| SYJ105 | iltp: intuitionistic sat j1 | 3 | 7 | 0 | 0 | 0 | 0 | 0 |
| SYJ105 | iltp: intuitionistic auto j1 | 3 | 7 | 0 | 0 | 0 | 0 | 0 |
| SYJ105 | iltp: minimal embedding j1 | 3 | 488 | 153 | 160 | 156 | 0 | 0 |
| SYJ105 | iltp: minimal ljt j1 | 3 | 30 | 0 | 0 | 30 | 0 | 0 |
| SYJ105 | iltp: minimal sat j1 | 3 | 4 | 0 | 0 | 0 | 0 | 0 |
| SYJ105 | iltp: minimal auto j1 | 3 | 4 | 0 | 0 | 0 | 0 | 0 |
| SYJ107 | iltp: intuitionistic embedding j1 | 4 | 185936 | 50904 | 108490 | 29779 | 0 | 0 |
| SYJ107 | iltp: intuitionistic ljt j1 | 4 | 130 | 0 | 10 | 130 | 0 | 0 |
| SYJ107 | iltp: intuitionistic sat j1 | 4 | 10 | 0 | 0 | 0 | 0 | 0 |
| SYJ107 | iltp: intuitionistic auto j1 | 4 | 10 | 0 | 0 | 0 | 0 | 0 |
| SYJ107 | iltp: minimal embedding j1 | 4 | 185936 | 50904 | 108490 | 29779 | 0 | 0 |
| SYJ107 | iltp: minimal ljt j1 | 4 | 130 | 0 | 10 | 130 | 0 | 0 |
| SYJ107 | iltp: minimal sat j1 | 4 | 10 | 0 | 0 | 0 | 0 | 0 |
| SYJ107 | iltp: minimal auto j1 | 4 | 10 | 0 | 0 | 0 | 0 | 0 |
| SYJ201 | iltp: intuitionistic embedding j1 | 5 | 4780088 | 1133939 | 3456735 | 1230227 | 0 | 0 |
| SYJ201 | iltp: intuitionistic ljt j1 | 20 | 34420 | 0 | 840 | 34420 | 0 | 0 |
| SYJ201 | iltp: intuitionistic sat j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ201 | iltp: intuitionistic auto j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ201 | iltp: minimal embedding j1 | 5 | 4780088 | 1133939 | 3456735 | 1230227 | 0 | 0 |
| SYJ201 | iltp: minimal ljt j1 | 20 | 34420 | 0 | 840 | 34420 | 0 | 0 |
| SYJ201 | iltp: minimal sat j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ201 | iltp: minimal auto j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ202 | iltp: intuitionistic embedding j1 | 3 | 558958 | 0 | 378783 | 74853 | 0 | 0 |
| SYJ202 | iltp: intuitionistic ljt j1 | 4 | 44086 | 0 | 11013 | 44086 | 0 | 0 |
| SYJ202 | iltp: intuitionistic sat j1 | 6 | 988 | 0 | 0 | 0 | 0 | 0 |
| SYJ202 | iltp: intuitionistic auto j1 | 6 | 988 | 0 | 0 | 0 | 0 | 0 |
| SYJ202 | iltp: minimal embedding j1 | 3 | 558958 | 0 | 378783 | 74853 | 0 | 0 |
| SYJ202 | iltp: minimal ljt j1 | 4 | 44086 | 0 | 11013 | 44086 | 0 | 0 |
| SYJ202 | iltp: minimal sat j1 | 6 | 988 | 0 | 0 | 0 | 0 | 0 |
| SYJ202 | iltp: minimal auto j1 | 6 | 988 | 0 | 0 | 0 | 0 | 0 |
| SYJ203 | iltp: intuitionistic embedding j1 | 20 | 495273 | 129992 | 280187 | 87782 | 0 | 0 |
| SYJ203 | iltp: intuitionistic ljt j1 | 20 | 1200 | 0 | 0 | 1200 | 0 | 0 |
| SYJ203 | iltp: intuitionistic sat j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ203 | iltp: intuitionistic auto j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ203 | iltp: minimal embedding j1 | 20 | 495273 | 129992 | 280187 | 87782 | 0 | 0 |
| SYJ203 | iltp: minimal ljt j1 | 20 | 1200 | 0 | 0 | 1200 | 0 | 0 |
| SYJ203 | iltp: minimal sat j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ203 | iltp: minimal auto j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ204 | iltp: intuitionistic embedding j1 | 20 | 45477 | 45169 | 42502 | 566 | 0 | 0 |
| SYJ204 | iltp: intuitionistic ljt j1 | 20 | 440 | 0 | 0 | 440 | 0 | 0 |
| SYJ204 | iltp: intuitionistic sat j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ204 | iltp: intuitionistic auto j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ204 | iltp: minimal embedding j1 | 20 | 45477 | 45169 | 42502 | 566 | 0 | 0 |
| SYJ204 | iltp: minimal ljt j1 | 20 | 440 | 0 | 0 | 440 | 0 | 0 |
| SYJ204 | iltp: minimal sat j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ204 | iltp: minimal auto j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ205 | iltp: intuitionistic embedding j1 | 20 | 527313 | 337656 | 403089 | 90750 | 0 | 0 |
| SYJ205 | iltp: intuitionistic ljt j1 | 20 | 1250 | 0 | 20 | 1250 | 0 | 0 |
| SYJ205 | iltp: intuitionistic sat j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ205 | iltp: intuitionistic auto j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ205 | iltp: minimal embedding j1 | 20 | 527313 | 337656 | 403089 | 90750 | 0 | 0 |
| SYJ205 | iltp: minimal ljt j1 | 20 | 1250 | 0 | 20 | 1250 | 0 | 0 |
| SYJ205 | iltp: minimal sat j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ205 | iltp: minimal auto j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ206 | iltp: intuitionistic embedding j1 | 7 | 2228635 | 1290587 | 1621217 | 456167 | 0 | 0 |
| SYJ206 | iltp: intuitionistic ljt j1 | 16 | 884465 | 0 | 5 | 884465 | 0 | 0 |
| SYJ206 | iltp: intuitionistic sat j1 | 15 | 16928 | 0 | 0 | 0 | 0 | 0 |
| SYJ206 | iltp: intuitionistic auto j1 | 15 | 16928 | 0 | 0 | 0 | 0 | 0 |
| SYJ206 | iltp: minimal embedding j1 | 7 | 2228635 | 1290587 | 1621217 | 456167 | 0 | 0 |
| SYJ206 | iltp: minimal ljt j1 | 16 | 884465 | 0 | 5 | 884465 | 0 | 0 |
| SYJ206 | iltp: minimal sat j1 | 15 | 16920 | 0 | 0 | 0 | 0 | 0 |
| SYJ206 | iltp: minimal auto j1 | 15 | 16920 | 0 | 0 | 0 | 0 | 0 |
| SYJ207 | iltp: intuitionistic embedding j1 | 3 | 3679703 | 2054523 | 3103416 | 10892 | 0 | 0 |
| SYJ207 | iltp: intuitionistic ljt j1 | 5 | 186083 | 0 | 35158 | 186083 | 0 | 0 |
| SYJ207 | iltp: intuitionistic sat j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ207 | iltp: intuitionistic auto j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ207 | iltp: minimal embedding j1 | 3 | 3679703 | 2054523 | 3103416 | 10892 | 0 | 0 |
| SYJ207 | iltp: minimal ljt j1 | 5 | 186083 | 0 | 35158 | 186083 | 0 | 0 |
| SYJ207 | iltp: minimal sat j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ207 | iltp: minimal auto j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ208 | iltp: intuitionistic embedding j1 | 3 | 2321659 | 235035 | 1920446 | 82907 | 0 | 0 |
| SYJ208 | iltp: intuitionistic ljt j1 | 6 | 170694 | 0 | 43507 | 170694 | 0 | 0 |
| SYJ208 | iltp: intuitionistic sat j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ208 | iltp: intuitionistic auto j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ208 | iltp: minimal embedding j1 | 3 | 16104 | 3337 | 28543 | 1471 | 0 | 0 |
| SYJ208 | iltp: minimal ljt j1 | 6 | 161951 | 0 | 36845 | 161951 | 0 | 0 |
| SYJ208 | iltp: minimal sat j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ208 | iltp: minimal auto j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ209 | iltp: intuitionistic embedding j1 | 20 | 985920 | 407499 | 653489 | 48669 | 0 | 0 |
| SYJ209 | iltp: intuitionistic ljt j1 | 20 | 4380 | 0 | 0 | 4380 | 0 | 0 |
| SYJ209 | iltp: intuitionistic sat j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ209 | iltp: intuitionistic auto j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ209 | iltp: minimal embedding j1 | 20 | 361608 | 157724 | 226478 | 29830 | 0 | 0 |
| SYJ209 | iltp: minimal ljt j1 | 20 | 3749 | 0 | 0 | 3749 | 0 | 0 |
| SYJ209 | iltp: minimal sat j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ209 | iltp: minimal auto j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ210 | iltp: intuitionistic embedding j1 | 20 | 232421 | 230538 | 217861 | 1328 | 0 | 0 |
| SYJ210 | iltp: intuitionistic ljt j1 | 20 | 500 | 0 | 0 | 500 | 0 | 0 |
| SYJ210 | iltp: intuitionistic sat j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ210 | iltp: intuitionistic auto j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ210 | iltp: minimal embedding j1 | 20 | 152458 | 152007 | 141130 | 1089 | 0 | 0 |
| SYJ210 | iltp: minimal ljt j1 | 20 | 40 | 0 | 0 | 40 | 0 | 0 |
| SYJ210 | iltp: minimal sat j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ210 | iltp: minimal auto j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ211 | iltp: intuitionistic embedding j1 | 20 | 325839 | 219756 | 269952 | 14881 | 0 | 0 |
| SYJ211 | iltp: intuitionistic ljt j1 | 20 | 143315 | 0 | 14840 | 143315 | 0 | 0 |
| SYJ211 | iltp: intuitionistic sat j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ211 | iltp: intuitionistic auto j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ211 | iltp: minimal embedding j1 | 20 | 89569 | 57160 | 69366 | 9007 | 0 | 0 |
| SYJ211 | iltp: minimal ljt j1 | 20 | 186071 | 0 | 9216 | 186071 | 0 | 0 |
| SYJ211 | iltp: minimal sat j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ211 | iltp: minimal auto j1 | 20 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYJ212 | iltp: intuitionistic embedding j1 | 14 | 374018 | 116574 | 277939 | 89841 | 0 | 0 |
| SYJ212 | iltp: intuitionistic ljt j1 | 20 | 2330 | 0 | 0 | 2330 | 0 | 0 |
| SYJ212 | iltp: intuitionistic sat j1 | 20 | 1526 | 0 | 0 | 0 | 0 | 0 |
| SYJ212 | iltp: intuitionistic auto j1 | 20 | 1526 | 0 | 0 | 0 | 0 | 0 |
| SYJ212 | iltp: minimal embedding j1 | 14 | 373978 | 116572 | 278199 | 89603 | 0 | 0 |
| SYJ212 | iltp: minimal ljt j1 | 20 | 1372 | 0 | 0 | 1372 | 0 | 0 |
| SYJ212 | iltp: minimal sat j1 | 20 | 18 | 0 | 0 | 0 | 0 | 0 |
| SYJ212 | iltp: minimal auto j1 | 20 | 18 | 0 | 0 | 0 | 0 | 0 |
| Problems/SYN | iltp: intuitionistic embedding j1 | 19 | 1705 | 401 | 695 | 586 | 0 | 0 |
| Problems/SYN | iltp: intuitionistic ljt j1 | 19 | 195 | 0 | 10 | 195 | 0 | 0 |
| Problems/SYN | iltp: intuitionistic sat j1 | 19 | 17 | 0 | 0 | 0 | 0 | 0 |
| Problems/SYN | iltp: intuitionistic auto j1 | 19 | 17 | 0 | 0 | 0 | 0 | 0 |
| Problems/SYN | iltp: minimal embedding j1 | 19 | 1565 | 408 | 580 | 558 | 0 | 0 |
| Problems/SYN | iltp: minimal ljt j1 | 19 | 189 | 0 | 10 | 189 | 0 | 0 |
| Problems/SYN | iltp: minimal sat j1 | 19 | 14 | 0 | 0 | 0 | 0 | 0 |
| Problems/SYN | iltp: minimal auto j1 | 19 | 14 | 0 | 0 | 0 | 0 | 0 |
| SYN007 | iltp: intuitionistic embedding j1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYN007 | iltp: intuitionistic ljt j1 | 1 | 402 | 0 | 11 | 402 | 0 | 0 |
| SYN007 | iltp: intuitionistic sat j1 | 1 | 7 | 0 | 0 | 0 | 0 | 0 |
| SYN007 | iltp: intuitionistic auto j1 | 1 | 7 | 0 | 0 | 0 | 0 | 0 |
| SYN007 | iltp: minimal embedding j1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| SYN007 | iltp: minimal ljt j1 | 1 | 402 | 0 | 11 | 402 | 0 | 0 |
| SYN007 | iltp: minimal sat j1 | 1 | 9 | 0 | 0 | 0 | 0 | 0 |
| SYN007 | iltp: minimal auto j1 | 1 | 9 | 0 | 0 | 0 | 0 | 0 |
| counter | intuitionistic: intuitionistic auto j1 | 6 | 120 | 0 | 0 | 120 | 0 | 0 |
| counter-over | intuitionistic: intuitionistic auto j1 | 6 | 171 | 0 | 23 | 148 | 0 | 0 |
| chain | intuitionistic: intuitionistic auto j1 | 4 | 21155 | 1161275 | 10465 | 927 | 0 | 0 |
| 3-partition-yes | intuitionistic: intuitionistic auto j1 | 4 | 28 | 140 | 0 | 28 | 0 | 0 |
| 3-partition-no | intuitionistic: intuitionistic auto j1 | 1 | 923 | 2794 | 713 | 210 | 0 | 0 |
| ILL/ILLTP-SYJ-01 | lltp-all-cores: intuitionistic auto j16 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ILL/ILLTP-SYJ-cbn | lltp-all-cores: intuitionistic auto j16 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ILL/ILLTP-SYJ-cbv | lltp-all-cores: intuitionistic auto j16 | 2 | 13451222 | 11663047 | 7995796 | 1281538 | 0 | 0 |
| ILL/petri-nets/MCC | lltp-all-cores: intuitionistic auto j16 | 991 | 23708490 | 0 | 16669051 | 7039439 | 0 | 0 |
| ILL/ILLTP-SYJ-01 | lltp-all-cores-generous: intuitionistic auto j16 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ILL/ILLTP-SYJ-cbn | lltp-all-cores-generous: intuitionistic auto j16 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ILL/ILLTP-SYJ-cbv | lltp-all-cores-generous: intuitionistic auto j16 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ILL/petri-nets/MCC | lltp-classical: classical auto j1 | 3071 | 36664493 | 0 | 25351462 | 11313031 | 0 | 0 |
| ILL/misc | lltp-classical: classical auto j1 | 3 | 46 | 74 | 16 | 22 | 0 | 0 |
| ILL/Non-theorems | lltp-classical: classical auto j1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ILL/KLE-cbv | lltp-classical: classical auto j1 | 75 | 2896 | 1748 | 848 | 1200 | 0 | 0 |
| ILL/KLE-cbn | lltp-classical: classical auto j1 | 76 | 2515 | 1122 | 806 | 1036 | 0 | 0 |
| ILL/KLE-IMP-CONJ/NON-THEOREMS | lltp-classical: classical auto j1 | 22 | 36 | 34 | 0 | 36 | 0 | 0 |
| ILL/KLE-IMP-CONJ | lltp-classical: classical auto j1 | 162 | 3736 | 1839 | 876 | 1677 | 0 | 0 |
| ILL/KLE-IMP-CONJ/ALT | lltp-classical: classical auto j1 | 27 | 128 | 186 | 0 | 103 | 0 | 0 |
| ILL/KLE-01 | lltp-classical: classical auto j1 | 58 | 3194 | 756 | 965 | 1277 | 0 | 0 |
| ILL/ILLTP-SYN-cbv | lltp-classical: classical auto j1 | 18 | 380 | 251 | 92 | 170 | 0 | 0 |
| ILL/ILLTP-SYN-cbn | lltp-classical: classical auto j1 | 18 | 436 | 104 | 121 | 209 | 0 | 0 |
| ILL/ILLTP-SYN-01 | lltp-classical: classical auto j1 | 14 | 326 | 59 | 112 | 103 | 0 | 0 |
| ILL/ILLTP-SYJ-cbv | lltp-classical: classical auto j1 | 43 | 13475998 | 11682066 | 8006996 | 1295014 | 0 | 0 |
| ILL/ILLTP-SYJ-cbn | lltp-classical: classical auto j1 | 38 | 1311 | 968 | 630 | 450 | 0 | 0 |
| ILL/ILLTP-SYJ-01 | lltp-classical: classical auto j1 | 34 | 13726 | 12007 | 11496 | 739 | 0 | 0 |
| ILL/ILLTP-LCL-cbv | lltp-classical: classical auto j1 | 1 | 60 | 37 | 22 | 14 | 0 | 0 |
| ILL/ILLTP-LCL-cbn | lltp-classical: classical auto j1 | 2 | 72 | 33 | 24 | 21 | 0 | 0 |
| ILL/ILLTP-LCL-01 | lltp-classical: classical auto j1 | 1 | 66 | 33 | 22 | 17 | 0 | 0 |
| CLL/misc | lltp-classical: classical auto j1 | 8 | 58 | 68 | 7 | 43 | 0 | 0 |
| CLL/Non-theorems | lltp-classical: classical auto j1 | 3 | 104 | 223 | 45 | 59 | 0 | 0 |
| ILL/ILLTP-SYJ-01 | lltp-classical-generous: classical auto j1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ILL/ILLTP-SYJ-cbn | lltp-classical-generous: classical auto j1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ILL/ILLTP-SYJ-cbv | lltp-classical-generous: classical auto j1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ILL/petri-nets/MCC | lltp-classical-generous: classical auto j1 | 25 | 76194 | 0 | 52744 | 23450 | 0 | 0 |
| ILL/ILLTP-LCL-01 | lltp-copies-10: intuitionistic auto j1 | 2 | 271 | 133 | 94 | 42 | 0 | 0 |
| ILL/ILLTP-LCL-cbn | lltp-copies-10: intuitionistic auto j1 | 2 | 72 | 33 | 24 | 21 | 0 | 0 |
| ILL/ILLTP-LCL-cbv | lltp-copies-10: intuitionistic auto j1 | 2 | 239 | 125 | 103 | 38 | 0 | 0 |
| ILL/ILLTP-SYJ-01 | lltp-copies-10: intuitionistic auto j1 | 94 | 6801753 | 3096319 | 5174044 | 842062 | 0 | 0 |
| ILL/ILLTP-SYJ-cbn | lltp-copies-10: intuitionistic auto j1 | 124 | 27038419 | 6789155 | 17928460 | 3117512 | 0 | 0 |
| ILL/ILLTP-SYJ-cbv | lltp-copies-10: intuitionistic auto j1 | 123 | 47906887 | 44198089 | 33700893 | 8690262 | 0 | 0 |
| ILL/ILLTP-SYN-01 | lltp-copies-10: intuitionistic auto j1 | 7 | 3069 | 529 | 1692 | 685 | 0 | 0 |
| ILL/ILLTP-SYN-cbn | lltp-copies-10: intuitionistic auto j1 | 8 | 556 | 246 | 188 | 200 | 0 | 0 |
| ILL/ILLTP-SYN-cbv | lltp-copies-10: intuitionistic auto j1 | 8 | 849 | 779 | 344 | 211 | 0 | 0 |
| ILL/KLE-01 | lltp-copies-10: intuitionistic auto j1 | 37 | 272568 | 112694 | 194385 | 40849 | 0 | 0 |
| ILL/KLE-IMP-CONJ | lltp-copies-10: intuitionistic auto j1 | 60 | 22321 | 11382 | 11709 | 4906 | 0 | 0 |
| ILL/KLE-cbn | lltp-copies-10: intuitionistic auto j1 | 38 | 44242 | 31072 | 33734 | 4101 | 0 | 0 |
| ILL/KLE-cbv | lltp-copies-10: intuitionistic auto j1 | 37 | 50783 | 45451 | 35069 | 7825 | 0 | 0 |
| ILL/Non-theorems | lltp-copies-10: intuitionistic auto j1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ILL/petri-nets/MCC | lltp-copies-10: intuitionistic auto j1 | 171 | 5129049 | 0 | 3887187 | 1241862 | 0 | 0 |
| ILL/ILLTP-LCL-01 | lltp-default: intuitionistic auto j16 pool after 0.1s | 2 | 271 | 133 | 94 | 42 | 0 | 0 |
| ILL/ILLTP-LCL-cbn | lltp-default: intuitionistic auto j16 pool after 0.1s | 2 | 72 | 33 | 24 | 21 | 0 | 0 |
| ILL/ILLTP-LCL-cbv | lltp-default: intuitionistic auto j16 pool after 0.1s | 2 | 239 | 125 | 103 | 38 | 0 | 0 |
| ILL/ILLTP-SYJ-01 | lltp-default: intuitionistic auto j16 pool after 0.1s | 137 | 114673043 | 75261241 | 98496395 | 8052620 | 0 | 0 |
| ILL/ILLTP-SYJ-cbn | lltp-default: intuitionistic auto j16 pool after 0.1s | 164 | 32478841 | 13108803 | 23089083 | 5389332 | 0 | 0 |
| ILL/ILLTP-SYJ-cbv | lltp-default: intuitionistic auto j16 pool after 0.1s | 154 | 321697779 | 254536388 | 276336703 | 17200393 | 0 | 0 |
| ILL/ILLTP-SYN-01 | lltp-default: intuitionistic auto j16 pool after 0.1s | 19 | 27766 | 9512 | 16890 | 1189 | 0 | 0 |
| ILL/ILLTP-SYN-cbn | lltp-default: intuitionistic auto j16 pool after 0.1s | 19 | 595 | 248 | 189 | 228 | 0 | 0 |
| ILL/ILLTP-SYN-cbv | lltp-default: intuitionistic auto j16 pool after 0.1s | 19 | 934 | 807 | 352 | 257 | 0 | 0 |
| ILL/KLE-01 | lltp-default: intuitionistic auto j16 pool after 0.1s | 87 | 5463264 | 2612672 | 4606506 | 51240 | 0 | 0 |
| ILL/KLE-IMP-CONJ/ALT | lltp-default: intuitionistic auto j16 pool after 0.1s | 27 | 122 | 145 | 0 | 98 | 0 | 0 |
| ILL/KLE-IMP-CONJ | lltp-default: intuitionistic auto j16 pool after 0.1s | 222 | 26036 | 13152 | 12564 | 6583 | 0 | 0 |
| ILL/KLE-IMP-CONJ/NON-THEOREMS | lltp-default: intuitionistic auto j16 pool after 0.1s | 22 | 36 | 34 | 0 | 36 | 0 | 0 |
| ILL/KLE-cbn | lltp-default: intuitionistic auto j16 pool after 0.1s | 88 | 1373993 | 904306 | 1162012 | 9210 | 0 | 0 |
| ILL/KLE-cbv | lltp-default: intuitionistic auto j16 pool after 0.1s | 88 | 1413485 | 1446919 | 1196104 | 10429 | 0 | 0 |
| ILL/Non-theorems | lltp-default: intuitionistic auto j16 pool after 0.1s | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ILL/misc | lltp-default: intuitionistic auto j16 pool after 0.1s | 3 | 46 | 74 | 16 | 22 | 0 | 0 |
| ILL/petri-nets/MCC | lltp-default: intuitionistic auto j16 pool after 0.1s | 3069 | 33140643 | 0 | 23242718 | 9897925 | 0 | 0 |
| ILL/ILLTP-LCL-01 | lltp-forward: intuitionistic auto j1 bias factors | 2 | 271 | 133 | 94 | 42 | 0 | 0 |
| ILL/ILLTP-LCL-cbn | lltp-forward: intuitionistic auto j1 bias factors | 2 | 72 | 33 | 24 | 21 | 0 | 0 |
| ILL/ILLTP-LCL-cbv | lltp-forward: intuitionistic auto j1 bias factors | 2 | 239 | 125 | 103 | 38 | 0 | 0 |
| ILL/ILLTP-SYJ-01 | lltp-forward: intuitionistic auto j1 bias factors | 139 | 64136622 | 15199912 | 56590488 | 3733428 | 0 | 0 |
| ILL/ILLTP-SYJ-cbn | lltp-forward: intuitionistic auto j1 bias factors | 170 | 31611880 | 8535059 | 21761380 | 2930075 | 0 | 0 |
| ILL/ILLTP-SYJ-cbv | lltp-forward: intuitionistic auto j1 bias factors | 162 | 81453132 | 121632038 | 66637796 | 9219748 | 0 | 0 |
| ILL/ILLTP-SYN-01 | lltp-forward: intuitionistic auto j1 bias factors | 19 | 27766 | 9512 | 16890 | 1189 | 0 | 0 |
| ILL/ILLTP-SYN-cbn | lltp-forward: intuitionistic auto j1 bias factors | 19 | 595 | 248 | 189 | 228 | 0 | 0 |
| ILL/ILLTP-SYN-cbv | lltp-forward: intuitionistic auto j1 bias factors | 19 | 934 | 807 | 352 | 257 | 0 | 0 |
| ILL/KLE-01 | lltp-forward: intuitionistic auto j1 bias factors | 87 | 8405547 | 3610815 | 7263138 | 50822 | 0 | 0 |
| ILL/KLE-IMP-CONJ/ALT | lltp-forward: intuitionistic auto j1 bias factors | 27 | 122 | 145 | 0 | 98 | 0 | 0 |
| ILL/KLE-IMP-CONJ | lltp-forward: intuitionistic auto j1 bias factors | 222 | 26036 | 13152 | 12564 | 6583 | 0 | 0 |
| ILL/KLE-IMP-CONJ/NON-THEOREMS | lltp-forward: intuitionistic auto j1 bias factors | 22 | 36 | 34 | 0 | 36 | 0 | 0 |
| ILL/KLE-cbn | lltp-forward: intuitionistic auto j1 bias factors | 88 | 301782 | 220722 | 239422 | 3368 | 0 | 0 |
| ILL/KLE-cbv | lltp-forward: intuitionistic auto j1 bias factors | 87 | 656195 | 743358 | 546957 | 8534 | 0 | 0 |
| ILL/Non-theorems | lltp-forward: intuitionistic auto j1 bias factors | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ILL/misc | lltp-forward: intuitionistic auto j1 bias factors | 3 | 46 | 74 | 16 | 22 | 0 | 0 |
| ILL/petri-nets/MCC | lltp-forward: intuitionistic auto j1 bias factors | 3071 | 36664493 | 0 | 25351462 | 11313031 | 0 | 0 |
| ILL/ILLTP-LCL-01 | lltp-intuitionistic: intuitionistic auto j1 | 1 | 66 | 33 | 22 | 17 | 0 | 0 |
| ILL/ILLTP-LCL-cbn | lltp-intuitionistic: intuitionistic auto j1 | 2 | 72 | 33 | 24 | 21 | 0 | 0 |
| ILL/ILLTP-LCL-cbv | lltp-intuitionistic: intuitionistic auto j1 | 1 | 60 | 37 | 22 | 14 | 0 | 0 |
| ILL/ILLTP-SYJ-01 | lltp-intuitionistic: intuitionistic auto j1 | 34 | 13726 | 12007 | 11496 | 739 | 0 | 0 |
| ILL/ILLTP-SYJ-cbn | lltp-intuitionistic: intuitionistic auto j1 | 38 | 1311 | 968 | 630 | 450 | 0 | 0 |
| ILL/ILLTP-SYJ-cbv | lltp-intuitionistic: intuitionistic auto j1 | 43 | 13475910 | 11681716 | 8006923 | 1295014 | 0 | 0 |
| ILL/ILLTP-SYN-01 | lltp-intuitionistic: intuitionistic auto j1 | 14 | 326 | 59 | 112 | 103 | 0 | 0 |
| ILL/ILLTP-SYN-cbn | lltp-intuitionistic: intuitionistic auto j1 | 18 | 436 | 104 | 121 | 209 | 0 | 0 |
| ILL/ILLTP-SYN-cbv | lltp-intuitionistic: intuitionistic auto j1 | 18 | 376 | 192 | 88 | 170 | 0 | 0 |
| ILL/KLE-01 | lltp-intuitionistic: intuitionistic auto j1 | 58 | 3194 | 756 | 965 | 1277 | 0 | 0 |
| ILL/KLE-IMP-CONJ/ALT | lltp-intuitionistic: intuitionistic auto j1 | 27 | 122 | 145 | 0 | 98 | 0 | 0 |
| ILL/KLE-IMP-CONJ | lltp-intuitionistic: intuitionistic auto j1 | 162 | 3715 | 1770 | 855 | 1677 | 0 | 0 |
| ILL/KLE-IMP-CONJ/NON-THEOREMS | lltp-intuitionistic: intuitionistic auto j1 | 22 | 36 | 34 | 0 | 36 | 0 | 0 |
| ILL/KLE-cbn | lltp-intuitionistic: intuitionistic auto j1 | 76 | 2515 | 1122 | 806 | 1036 | 0 | 0 |
| ILL/KLE-cbv | lltp-intuitionistic: intuitionistic auto j1 | 75 | 2853 | 1498 | 805 | 1200 | 0 | 0 |
| ILL/Non-theorems | lltp-intuitionistic: intuitionistic auto j1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ILL/misc | lltp-intuitionistic: intuitionistic auto j1 | 3 | 46 | 74 | 16 | 22 | 0 | 0 |
| ILL/petri-nets/MCC | lltp-intuitionistic: intuitionistic auto j1 | 3071 | 36664493 | 0 | 25351462 | 11313031 | 0 | 0 |
| ILL/ILLTP-SYJ-01 | lltp-intuitionistic-generous: intuitionistic auto j1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ILL/ILLTP-SYJ-cbn | lltp-intuitionistic-generous: intuitionistic auto j1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ILL/ILLTP-SYJ-cbv | lltp-intuitionistic-generous: intuitionistic auto j1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ILL/petri-nets/MCC | lltp-intuitionistic-generous: intuitionistic auto j1 | 19 | 76039 | 0 | 52719 | 23320 | 0 | 0 |
| ILL/ILLTP-LCL-01 | lltp-rarer: intuitionistic auto j1 bias rarer | 1 | 66 | 33 | 22 | 17 | 0 | 0 |
| ILL/ILLTP-LCL-cbn | lltp-rarer: intuitionistic auto j1 bias rarer | 2 | 77 | 35 | 26 | 22 | 0 | 0 |
| ILL/ILLTP-LCL-cbv | lltp-rarer: intuitionistic auto j1 bias rarer | 1 | 60 | 37 | 22 | 14 | 0 | 0 |
| ILL/ILLTP-SYJ-01 | lltp-rarer: intuitionistic auto j1 bias rarer | 34 | 13726 | 12007 | 11496 | 739 | 0 | 0 |
| ILL/ILLTP-SYJ-cbn | lltp-rarer: intuitionistic auto j1 bias rarer | 37 | 1392 | 989 | 658 | 507 | 0 | 0 |
| ILL/ILLTP-SYJ-cbv | lltp-rarer: intuitionistic auto j1 bias rarer | 43 | 13475910 | 11681716 | 8006923 | 1295014 | 0 | 0 |
| ILL/ILLTP-SYN-01 | lltp-rarer: intuitionistic auto j1 bias rarer | 14 | 326 | 59 | 112 | 103 | 0 | 0 |
| ILL/ILLTP-SYN-cbn | lltp-rarer: intuitionistic auto j1 bias rarer | 18 | 439 | 104 | 121 | 212 | 0 | 0 |
| ILL/ILLTP-SYN-cbv | lltp-rarer: intuitionistic auto j1 bias rarer | 18 | 376 | 192 | 88 | 170 | 0 | 0 |
| ILL/KLE-01 | lltp-rarer: intuitionistic auto j1 bias rarer | 58 | 3194 | 756 | 965 | 1277 | 0 | 0 |
| ILL/KLE-IMP-CONJ/ALT | lltp-rarer: intuitionistic auto j1 bias rarer | 27 | 148 | 205 | 0 | 124 | 0 | 0 |
| ILL/KLE-IMP-CONJ | lltp-rarer: intuitionistic auto j1 bias rarer | 162 | 3988 | 1919 | 929 | 1870 | 0 | 0 |
| ILL/KLE-IMP-CONJ/NON-THEOREMS | lltp-rarer: intuitionistic auto j1 bias rarer | 22 | 40 | 53 | 0 | 40 | 0 | 0 |
| ILL/KLE-cbn | lltp-rarer: intuitionistic auto j1 bias rarer | 76 | 2553 | 1006 | 791 | 1128 | 0 | 0 |
| ILL/KLE-cbv | lltp-rarer: intuitionistic auto j1 bias rarer | 75 | 2853 | 1498 | 805 | 1200 | 0 | 0 |
| ILL/Non-theorems | lltp-rarer: intuitionistic auto j1 bias rarer | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ILL/misc | lltp-rarer: intuitionistic auto j1 bias rarer | 3 | 79 | 81 | 29 | 45 | 0 | 0 |
| ILL/petri-nets/MCC | lltp-rarer: intuitionistic auto j1 bias rarer | 3071 | 36664493 | 0 | 25351462 | 11313031 | 0 | 0 |
| ILL/ILLTP-SYJ-01 | lltp-recursion: intuitionistic auto j1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ILL/ILLTP-SYJ-cbn | lltp-recursion: intuitionistic auto j1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ILL/ILLTP-SYJ-cbv | lltp-recursion: intuitionistic auto j1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ILL/petri-nets/MCC | lltp-recursion: intuitionistic auto j1 | 895 | 1959911 | 0 | 1041264 | 918647 | 0 | 0 |
| ILL/petri-nets/MCC | lltp-recursion-generous: intuitionistic auto j1 | 9 | 3856 | 0 | 1169 | 2687 | 0 | 0 |
| 3-partition-no | long-1: classical auto j1 | 1 | 971 | 3294 | 733 | 238 | 0 | 0 |
| partition-no | long-1: classical auto j1 | 1 | 811 | 4161 | 568 | 243 | 0 | 0 |
| partition-yes | long-1: classical auto j1 | 1 | 178 | 1097 | 97 | 81 | 0 | 0 |
| counter | long-1: classical auto j1 | 2 | 78 | 0 | 0 | 78 | 0 | 0 |
| mix | long-2: mix auto j1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| wide-m3 | long-2: classical auto j1 | 1 | 37 | 970 | 0 | 37 | 0 | 0 |
| wide-m4 | long-2: classical auto j1 | 1 | 37 | 916 | 0 | 37 | 0 | 0 |
| qbf | long-2: classical auto j1 | 1 | 172882 | 511289 | 10646 | 162236 | 0 | 0 |
| 3-partition-yes | parallel: classical auto j1 | 4 | 28 | 140 | 0 | 28 | 0 | 0 |
| 3-partition-yes | parallel: classical auto j2 | 4 | 50 | 280 | 0 | 46 | 0 | 0 |
| 3-partition-yes | parallel: classical auto j4 | 4 | 87 | 488 | 2 | 60 | 0 | 0 |
| 3-partition-yes | parallel: classical auto j8 | 4 | 311 | 1809 | 51 | 197 | 0 | 0 |
| 3-partition-yes | parallel: classical auto j16 | 4 | 317 | 1737 | 39 | 200 | 0 | 0 |
| 3-partition-no | parallel: classical auto j1 | 2 | 1894 | 6088 | 1446 | 448 | 0 | 0 |
| 3-partition-no | parallel: classical auto j2 | 2 | 1923 | 6171 | 1469 | 448 | 0 | 0 |
| 3-partition-no | parallel: classical auto j4 | 2 | 2257 | 7293 | 1713 | 448 | 0 | 0 |
| 3-partition-no | parallel: classical auto j8 | 2 | 2617 | 8449 | 1990 | 448 | 0 | 0 |
| 3-partition-no | parallel: classical auto j16 | 2 | 2968 | 9553 | 2278 | 448 | 0 | 0 |
| partition-yes | parallel: classical auto j1 | 5 | 38546799 | 387076933 | 33786817 | 1098638 | 0 | 0 |
| partition-yes | parallel: classical auto j2 | 5 | 76895049 | 770563025 | 67412915 | 1098642 | 0 | 0 |
| partition-yes | parallel: classical auto j4 | 5 | 152558281 | 1523801295 | 133788792 | 1098735 | 0 | 0 |
| partition-yes | parallel: classical auto j8 | 5 | 280313970 | 2657408360 | 247002690 | 1098912 | 0 | 0 |
| partition-yes | parallel: classical auto j16 | 5 | 84809747 | 762349751 | 74911988 | 1100648 | 0 | 0 |
| partition-no | parallel: classical auto j1 | 3 | 4252557 | 27627908 | 3720792 | 531765 | 0 | 0 |
| partition-no | parallel: classical auto j2 | 3 | 4634127 | 30216797 | 4046909 | 531765 | 0 | 0 |
| partition-no | parallel: classical auto j4 | 3 | 5001393 | 32373334 | 4364721 | 531765 | 0 | 0 |
| partition-no | parallel: classical auto j8 | 3 | 5712505 | 36105539 | 5004258 | 531765 | 0 | 0 |
| partition-no | parallel: classical auto j16 | 3 | 5609433 | 35337407 | 4915585 | 531765 | 0 | 0 |
| qbf | parallel: classical auto j1 | 19 | 258912034 | 1596527780 | 28181763 | 7813436 | 0 | 0 |
| qbf | parallel: classical auto j2 | 14 | 27116707 | 148798020 | 2702176 | 2632879 | 0 | 0 |
| qbf | parallel: classical auto j4 | 14 | 27110052 | 148787880 | 2702177 | 2626224 | 0 | 0 |
| qbf | parallel: classical auto j8 | 14 | 27102527 | 148776118 | 2702177 | 2618699 | 0 | 0 |
| qbf | parallel: classical auto j16 | 14 | 27118078 | 148800093 | 2702175 | 2634250 | 0 | 0 |
| mix | parallel: mix auto j1 | 4 | 0 | 0 | 0 | 0 | 0 | 0 |
| mix | parallel: mix auto j2 | 3 | 19231650 | 4434558676 | 17257885 | 1373331 | 0 | 0 |
| mix | parallel: mix auto j4 | 3 | 19231650 | 4434558676 | 17257885 | 1373331 | 0 | 0 |
| mix | parallel: mix auto j8 | 3 | 19231650 | 4434558676 | 17257885 | 1373331 | 0 | 0 |
| mix | parallel: mix auto j16 | 3 | 19231650 | 4434558676 | 17257885 | 1373331 | 0 | 0 |
| counter | parallel: classical auto j1 | 6 | 120 | 0 | 0 | 120 | 0 | 0 |
| counter | parallel: classical auto j2 | 6 | 120 | 0 | 0 | 120 | 0 | 0 |
| counter | parallel: classical auto j4 | 6 | 120 | 0 | 0 | 120 | 0 | 0 |
| counter | parallel: classical auto j8 | 6 | 120 | 0 | 0 | 120 | 0 | 0 |
| counter | parallel: classical auto j16 | 6 | 120 | 0 | 0 | 120 | 0 | 0 |
| counter-over | parallel: classical auto j1 | 6 | 171 | 0 | 23 | 148 | 0 | 0 |
| counter-over | parallel: classical auto j2 | 6 | 171 | 0 | 23 | 148 | 0 | 0 |
| counter-over | parallel: classical auto j4 | 6 | 171 | 0 | 23 | 148 | 0 | 0 |
| counter-over | parallel: classical auto j8 | 6 | 171 | 0 | 23 | 148 | 0 | 0 |
| counter-over | parallel: classical auto j16 | 6 | 171 | 0 | 23 | 148 | 0 | 0 |
| wide-m3 | parallel: classical auto j1 | 3 | 93 | 2112 | 0 | 93 | 0 | 0 |
| wide-m3 | parallel: classical auto j2 | 3 | 93 | 2109 | 0 | 93 | 0 | 0 |
| wide-m3 | parallel: classical auto j4 | 3 | 93 | 2109 | 0 | 93 | 0 | 0 |
| wide-m3 | parallel: classical auto j8 | 3 | 93 | 2115 | 0 | 93 | 0 | 0 |
| wide-m3 | parallel: classical auto j16 | 3 | 93 | 2124 | 0 | 93 | 0 | 0 |
| wide-m4 | parallel: classical auto j1 | 3 | 99 | 2222 | 0 | 99 | 0 | 0 |
| wide-m4 | parallel: classical auto j2 | 3 | 99 | 2219 | 0 | 99 | 0 | 0 |
| wide-m4 | parallel: classical auto j4 | 3 | 99 | 2219 | 0 | 99 | 0 | 0 |
| wide-m4 | parallel: classical auto j8 | 3 | 99 | 2219 | 0 | 99 | 0 | 0 |
| wide-m4 | parallel: classical auto j16 | 3 | 99 | 2228 | 0 | 99 | 0 | 0 |
| 3-partition-mll-no | parallel-net: classical net j1 | 3 | 665 | 0 | 0 | 0 | 1247 | 1247 |
| 3-partition-mll-no | parallel-net: classical net j2 | 3 | 665 | 0 | 0 | 0 | 4132 | 1247 |
| 3-partition-mll-no | parallel-net: classical net j4 | 3 | 665 | 0 | 0 | 0 | 6882 | 1247 |
| 3-partition-mll-no | parallel-net: classical net j8 | 3 | 665 | 0 | 0 | 0 | 6882 | 1247 |
| 3-partition-mll-no | parallel-net: classical net j16 | 3 | 665 | 0 | 0 | 0 | 6882 | 1247 |
| partition-table | parallel-net: classical net j1 | 13 | 2080512 | 0 | 0 | 0 | 2203635 | 804647 |
| partition-table | parallel-net: classical net j2 | 13 | 1287411 | 0 | 0 | 0 | 1394448 | 459839 |
| partition-table | parallel-net: classical net j4 | 13 | 2012421 | 0 | 0 | 0 | 2214065 | 670800 |
| partition-table | parallel-net: classical net j8 | 13 | 79812 | 0 | 0 | 0 | 151963 | 101343 |
| partition-table | parallel-net: classical net j16 | 13 | 28490 | 0 | 0 | 0 | 111311 | 44388 |
| wide-m1 | period-16: classical net j1 period 16 | 2 | 4608 | 0 | 0 | 0 | 4608 | 288 |
| wide-m2 | period-16: classical net j1 period 16 | 2 | 4608 | 0 | 0 | 0 | 4608 | 288 |
| 3-partition-mll-no | period-16: classical net j1 period 16 | 2 | 6609 | 0 | 0 | 0 | 6851 | 244 |
| partition-yes | period-16: classical net j1 period 16 | 1 | 6253 | 0 | 0 | 0 | 6656 | 474 |
| partition-no | period-16: classical net j1 period 16 | 2 | 46371 | 0 | 0 | 0 | 50650 | 4700 |
| wide-m1 | period-1: classical net j1 period 1 | 2 | 4608 | 0 | 0 | 0 | 4608 | 4608 |
| wide-m2 | period-1: classical net j1 period 1 | 2 | 4608 | 0 | 0 | 0 | 4608 | 4608 |
| 3-partition-mll-no | period-1: classical net j1 period 1 | 2 | 313 | 0 | 0 | 0 | 582 | 582 |
| partition-yes | period-1: classical net j1 period 1 | 1 | 485 | 0 | 0 | 0 | 711 | 711 |
| partition-no | period-1: classical net j1 period 1 | 2 | 2486 | 0 | 0 | 0 | 3890 | 3890 |
| wide-m1 | period-2: classical net j1 period 2 | 2 | 4608 | 0 | 0 | 0 | 4608 | 2304 |
| wide-m2 | period-2: classical net j1 period 2 | 2 | 4608 | 0 | 0 | 0 | 4608 | 2304 |
| 3-partition-mll-no | period-2: classical net j1 period 2 | 2 | 449 | 0 | 0 | 0 | 808 | 513 |
| partition-yes | period-2: classical net j1 period 2 | 1 | 513 | 0 | 0 | 0 | 765 | 511 |
| partition-no | period-2: classical net j1 period 2 | 2 | 2933 | 0 | 0 | 0 | 4462 | 2806 |
| wide-m1 | period-8: classical net j1 period 8 | 2 | 4608 | 0 | 0 | 0 | 4608 | 576 |
| wide-m2 | period-8: classical net j1 period 8 | 2 | 4608 | 0 | 0 | 0 | 4608 | 576 |
| 3-partition-mll-no | period-8: classical net j1 period 8 | 2 | 2689 | 0 | 0 | 0 | 2926 | 284 |
| partition-yes | period-8: classical net j1 period 8 | 1 | 5231 | 0 | 0 | 0 | 6307 | 1152 |
| partition-no | period-8: classical net j1 period 8 | 2 | 13140 | 0 | 0 | 0 | 18556 | 5885 |

## Verdicts that disagree

None: every problem decided in a mode has one verdict.

## partition-yes

| problem | engines: classical focus j1 | engines: classical net j1 | families: classical auto j1 | long-1: classical auto j1 | parallel: classical auto j1 | parallel: classical auto j2 | parallel: classical auto j4 | parallel: classical auto j8 | parallel: classical auto j16 | period-16: classical net j1 period 16 | period-1: classical net j1 period 1 | period-2: classical net j1 period 2 | period-8: classical net j1 period 8 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| partition-yes/4 | 97 µs ✓ | 3.6 ms ✓ † | 105 µs ✓ |  |  |  |  |  |  | 3.2 ms ✓ | 2.0 ms ✓ | 2.3 ms ✓ † | 9.1 ms ✓ † |
| partition-yes/5 | 129 µs ✓ | 33.0 ms ✓ † | 121 µs ✓ |  | 144 µs ✓ | 289 µs ✓ | 311 µs ✓ | 434 µs ✓ | 651 µs ✓ |  |  |  |  |
| partition-yes/6 | 185 µs ✓ | 523.3 ms ✓ | 180 µs ✓ |  | 187 µs ✓ | 441 µs ✓ | 353 µs ✓ | 483 µs ✓ | 734 µs ✓ |  |  |  |  |
| partition-yes/12 | 16.6 ms ✓ † | > 60 s | 14.9 ms ✓ |  |  |  |  |  |  |  |  |  |  |
| partition-yes/20 | 465.6 ms ✓ | > 60 s | 492.1 ms ✓ |  | 388.9 ms ✓ | 404.7 ms ✓ | 417.6 ms ✓ | 432.5 ms ✓ | 438.9 ms ✓ |  |  |  |  |
| partition-yes/7 |  |  | 265 µs ✓ | 226 µs ✓ | 283 µs ✓ | 620 µs ✓ | 566 µs ✓ | 553 µs ✓ | 843 µs ✓ |  |  |  |  |
| partition-yes/16 |  |  | 156.8 ms ✓ |  |  |  |  |  |  |  |  |  |  |
| partition-yes/24 |  |  | 78.98 s ✓ |  | 63.58 s ✓ | 68.62 s ✓ | 72.82 s ✓ | 76.76 s ✓ | 15.04 s ✓ |  |  |  |  |
| partition-yes/28 |  |  | > 300 s | > 1200 s |  |  |  |  |  |  |  |  |  |

## partition-no

| problem | engines: classical focus j1 | engines: classical net j1 | families: classical auto j1 | long-1: classical auto j1 | parallel: classical auto j1 | parallel: classical auto j2 | parallel: classical auto j4 | parallel: classical auto j8 | parallel: classical auto j16 | period-16: classical net j1 period 16 | period-1: classical net j1 period 1 | period-2: classical net j1 period 2 | period-8: classical net j1 period 8 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| partition-no/3 | 87 µs ✗ | 1.6 ms ✗ | 110 µs ✗ |  |  |  |  |  |  | 2.6 ms ✗ | 1.7 ms ✗ | 2.7 ms ✗ † | 1.7 ms ✗ |
| partition-no/4 | 157 µs ✗ | 10.5 ms ✗ | 177 µs ✗ |  | 217 µs ✗ | 415 µs ✗ | 365 µs ✗ | 447 µs ✗ | 669 µs ✗ | 27.5 ms ✗ | 11.2 ms ✗ † | 12.2 ms ✗ † | 32.9 ms ✗ † |
| partition-no/9 | 83.2 ms ✗ | > 60 s | 88.1 ms ✗ † |  |  |  |  |  |  |  |  |  |  |
| partition-no/12 | 3.98 s ✗ | > 60 s | 3.97 s ✗ † |  | 3.44 s ✗ | 1.99 s ✗ | 1.17 s ✗ | 785.4 ms ✗ | 542.9 ms ✗ |  |  |  |  |
| partition-no/5 |  |  | 471 µs ✗ † | 454 µs ✗ | 576 µs ✗ | 750 µs ✗ | 579 µs ✗ | 606 µs ✗ | 802 µs ✗ |  |  |  |  |
| partition-no/14 |  |  | > 300 s |  | > 120 s | > 120 s | > 120 s | > 120 s | > 120 s |  |  |  |  |
| partition-no/15 |  |  | > 300 s | > 1200 s |  |  |  |  |  |  |  |  |  |

## 3-partition-mll-yes

| problem | engines: classical focus j1 | engines: classical net j1 | families: classical auto j1 |
|---|--:|--:|--:|
| 3-partition-mll-yes/4 | 95 µs ✓ | 97 µs ✓ | 77 µs ✓ |
| 3-partition-mll-yes/6 | 88 µs ✓ | 143 µs ✓ | 82 µs ✓ |
| 3-partition-mll-yes/8 | 92 µs ✓ | 174 µs ✓ | 79 µs ✓ |
| 3-partition-mll-yes/12 | 89 µs ✓ | 256 µs ✓ | 86 µs ✓ |

## 3-partition-mll-no

| problem | engines: classical focus j1 | engines: classical net j1 | families: classical auto j1 | parallel-net: classical net j1 | parallel-net: classical net j2 | parallel-net: classical net j4 | parallel-net: classical net j8 | parallel-net: classical net j16 | period-16: classical net j1 period 16 | period-1: classical net j1 period 1 | period-2: classical net j1 period 2 | period-8: classical net j1 period 8 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 3-partition-mll-no/4 | 69 µs ✗ | 322 µs ✗ | 66 µs ✗ | 370 µs ✗ | 490 µs ✗ | 522 µs ✗ | 572 µs ✗ | 864 µs ✗ | 294 µs ✗ | 290 µs ✗ | 280 µs ✗ | 283 µs ✗ |
| 3-partition-mll-no/5 | 79 µs ✗ | 873 µs ✗ | 75 µs ✗ | 997 µs ✗ | 1.1 ms ✗ | 1.1 ms ✗ | 1.2 ms ✗ | 1.3 ms ✗ | 1.4 ms ✗ | 780 µs ✗ | 883 µs ✗ | 887 µs ✗ |
| 3-partition-mll-no/6 | 80 µs ✗ | 2.5 ms ✗ † | 71 µs ✗ | 1.7 ms ✗ | 1.2 ms ✗ | 1.8 ms ✗ | 2.0 ms ✗ | 2.2 ms ✗ |  |  |  |  |
| 3-partition-mll-no/8 | 78 µs ✗ | 5.5 ms ✗ † | 81 µs ✗ |  |  |  |  |  |  |  |  |  |

## wide-m1

| problem | engines: classical focus j1 | engines: classical net j1 | families: classical auto j1 | period-16: classical net j1 period 16 | period-1: classical net j1 period 1 | period-2: classical net j1 period 2 | period-8: classical net j1 period 8 |
|---|--:|--:|--:|--:|--:|--:|--:|
| wide-m1/8 | 81 µs ✓ | 88 µs ✓ | 58 µs ✓ |  |  |  |  |
| wide-m1/16 | 109 µs ✓ | 157 µs ✓ | 74 µs ✓ |  |  |  |  |
| wide-m1/24 | 112 µs ✓ | 252 µs ✓ | 101 µs ✓ |  |  |  |  |
| wide-m1/32 | 169 µs ✓ | 227 µs ✓ | 128 µs ✓ |  |  |  |  |
| wide-m1/256 | 5.6 ms ✓ † | 12.0 ms ✓ † | 3.1 ms ✓ | 10.7 ms ✓ † | 25.4 ms ✓ † | 13.9 ms ✓ | 8.6 ms ✓ † |
| wide-m1/2048 | 225.6 ms ✓ † | 678.6 ms ✓ † | 203.9 ms ✓ | 477.6 ms ✓ † | 1.41 s ✓ † | 914.7 ms ✓ † | 530.3 ms ✓ † |

## wide-m2

| problem | engines: classical focus j1 | engines: classical net j1 | families: classical auto j1 | period-16: classical net j1 period 16 | period-1: classical net j1 period 1 | period-2: classical net j1 period 2 | period-8: classical net j1 period 8 |
|---|--:|--:|--:|--:|--:|--:|--:|
| wide-m2/8 | 88 µs ✓ | 86 µs ✓ | 59 µs ✓ |  |  |  |  |
| wide-m2/16 | 97 µs ✓ | 152 µs ✓ | 73 µs ✓ |  |  |  |  |
| wide-m2/24 | 106 µs ✓ | 248 µs ✓ | 92 µs ✓ |  |  |  |  |
| wide-m2/32 | 155 µs ✓ | 225 µs ✓ | 122 µs ✓ |  |  |  |  |
| wide-m2/256 | 4.1 ms ✓ † | 12.4 ms ✓ † | 2.7 ms ✓ | 7.1 ms ✓ | 21.0 ms ✓ | 13.6 ms ✓ | 9.1 ms ✓ † |
| wide-m2/2048 | 236.4 ms ✓ † | 673.9 ms ✓ † | 187.5 ms ✓ | 479.6 ms ✓ † | 1.40 s ✓ † | 896.1 ms ✓ | 542.0 ms ✓ † |

## wide-m3

| problem | engines: classical focus j1 | engines: classical net j1 | families: classical auto j1 | long-2: classical auto j1 | parallel: classical auto j1 | parallel: classical auto j2 | parallel: classical auto j4 | parallel: classical auto j8 | parallel: classical auto j16 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| wide-m3/12 | 94 µs ✓ | 112 µs ✓ | 65 µs ✓ |  |  |  |  |  |  |
| wide-m3/24 | 127 µs ✓ | 282 µs ✓ | 88 µs ✓ |  | 171 µs ✓ | 295 µs ✓ | 294 µs ✓ | 383 µs ✓ | 785 µs ✓ |
| wide-m3/30 | 157 µs ✓ | 220 µs ✓ | 111 µs ✓ |  | 149 µs ✓ | 398 µs ✓ | 350 µs ✓ | 471 µs ✓ | 632 µs ✓ |
| wide-m3/256 | 3.2 ms ✓ | 13.2 ms ✓ † | 2.4 ms ✓ |  |  |  |  |  |  |
| wide-m3/2048 | 200.3 ms ✓ † | 683.6 ms ✓ | 163.9 ms ✓ |  |  |  |  |  |  |
| wide-m3/36 |  |  | 121 µs ✓ | 156 µs ✓ | 182 µs ✓ | 416 µs ✓ | 442 µs ✓ | 589 µs ✓ | 719 µs ✓ |
| wide-m3/1024 |  |  | 40.2 ms ✓ |  |  |  |  |  |  |

## wide-m4

| problem | engines: classical focus j1 | engines: classical net j1 | families: classical auto j1 | long-2: classical auto j1 | parallel: classical auto j1 | parallel: classical auto j2 | parallel: classical auto j4 | parallel: classical auto j8 | parallel: classical auto j16 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| wide-m4/12 | 96 µs ✓ | 116 µs ✓ | 69 µs ✓ |  |  |  |  |  |  |
| wide-m4/24 | 126 µs ✓ | 273 µs ✓ | 90 µs ✓ |  |  |  |  |  |  |
| wide-m4/28 | 138 µs ✓ | 341 µs ✓ | 95 µs ✓ |  | 142 µs ✓ | 319 µs ✓ | 407 µs ✓ | 420 µs ✓ | 585 µs ✓ |
| wide-m4/256 | 4.4 ms ✓ † | 11.1 ms ✓ † | 2.2 ms ✓ |  |  |  |  |  |  |
| wide-m4/2048 | 189.2 ms ✓ † | 708.7 ms ✓ † | 152.6 ms ✓ |  |  |  |  |  |  |
| wide-m4/32 |  |  | 120 µs ✓ |  | 153 µs ✓ | 319 µs ✓ | 349 µs ✓ | 496 µs ✓ | 698 µs ✓ |
| wide-m4/36 |  |  | 124 µs ✓ | 133 µs ✓ | 183 µs ✓ | 435 µs ✓ | 377 µs ✓ | 543 µs ✓ | 714 µs ✓ |
| wide-m4/1024 |  |  | 37.6 ms ✓ |  |  |  |  |  |  |

## additive

| problem | engines: classical focus j1 | families: classical auto j1 |
|---|--:|--:|
| additive/8 | 913 µs ✓ † | 352 µs ✓ |
| additive/12 | 42.6 ms ✓ † | 10.9 ms ✓ |
| additive/14 | 392.5 ms ✓ † | 59.7 ms ✓ |
| additive/16 | 5.92 s ✓ | 181.9 ms ✓ |

## partition-table

| problem | engines: classical focus j1 | engines: classical net j1 | parallel-net: classical net j1 | parallel-net: classical net j2 | parallel-net: classical net j4 | parallel-net: classical net j8 | parallel-net: classical net j16 |
|---|--:|--:|--:|--:|--:|--:|--:|
| partition-table/1-1 | 90 µs ✓ | 74 µs ✓ | 86 µs ✓ | 196 µs ✓ | 234 µs ✓ | 361 µs ✓ | 541 µs ✓ |
| partition-table/1-3 | 89 µs ✗ | 145 µs ✗ | 171 µs ✗ | 285 µs ✗ | 327 µs ✗ | 370 µs ✗ | 611 µs ✗ |
| partition-table/2-1-1 | 86 µs ✓ | 226 µs ✓ | 262 µs ✓ | 478 µs ✓ | 464 µs ✓ | 550 µs ✓ | 721 µs ✓ |
| partition-table/1-1-4 | 103 µs ✗ | 627 µs ✗ | 778 µs ✗ | 902 µs ✗ | 907 µs ✗ | 961 µs ✗ | 1.1 ms ✗ |
| partition-table/2-2-1-1 | 111 µs ✓ | 1.1 ms ✓ | 1.3 ms ✓ | 999 µs ✓ | 1.2 ms ✓ | 2.1 ms ✓ | 2.4 ms ✓ |
| partition-table/1-2-5 | 126 µs ✗ | 2.5 ms ✗ † | 1.7 ms ✗ | 1.2 ms ✗ | 1.8 ms ✗ | 2.0 ms ✗ | 2.1 ms ✗ |
| partition-table/1-1-2-4 | 98 µs ✓ | 1.1 ms ✓ | 1.3 ms ✓ | 1.2 ms ✓ | 844 µs ✓ | 2.5 ms ✓ | 5.9 ms ✓ |
| partition-table/1-1-1-5 | 170 µs ✗ | 4.9 ms ✗ † | 4.4 ms ✗ | 2.6 ms ✗ | 1.8 ms ✗ | 2.8 ms ✗ | 4.6 ms ✗ |
| partition-table/2-3-2-1 | 117 µs ✓ | 3.2 ms ✓ † | 3.4 ms ✓ | 2.1 ms ✓ | 1.4 ms ✓ | 2.4 ms ✓ | 5.4 ms ✓ |
| partition-table/3-3-3-1 | 186 µs ✗ | 10.0 ms ✗ | 10.5 ms ✗ | 6.0 ms ✗ | 3.5 ms ✗ | 4.8 ms ✗ | 4.5 ms ✗ |
| partition-table/1-2-3-4-5-5 | 148 µs ✓ | 1.28 s ✓ | 1.03 s ✓ | 125.3 ms ✓ | 1.6 ms ✓ | 52.9 ms ✓ | 7.1 ms ✓ |
| partition-table/1-1-1-1-1-7 | 1.2 ms ✗ | 131.4 ms ✗ † | 113.8 ms ✗ | 63.0 ms ✗ | 33.7 ms ✗ | 20.9 ms ✗ | 12.9 ms ✗ |
| partition-table/2-2-2-2-2-2-9-1 | 152 µs ✓ | 4.59 s ✓ | 3.81 s ✓ | 1.35 s ✓ | 1.21 s ✓ | 1.6 ms ✓ | 2.9 ms ✓ |

## cancellation

| problem | engines: classical focus j1 |
|---|--:|
| cancellation/3-partition-4 | 336 µs ✓ |

## 3-partition-yes

| problem | families: classical auto j1 | intuitionistic: intuitionistic auto j1 | parallel: classical auto j1 | parallel: classical auto j2 | parallel: classical auto j4 | parallel: classical auto j8 | parallel: classical auto j16 |
|---|--:|--:|--:|--:|--:|--:|--:|
| 3-partition-yes/4 | 96 µs ✓ | 86 µs ✓ | 120 µs ✓ | 292 µs ✓ | 264 µs ✓ | 343 µs ✓ | 738 µs ✓ |
| 3-partition-yes/6 | 92 µs ✓ | 96 µs ✓ | 102 µs ✓ | 230 µs ✓ | 305 µs ✓ | 426 µs ✓ | 591 µs ✓ |
| 3-partition-yes/8 | 87 µs ✓ | 84 µs ✓ | 99 µs ✓ | 238 µs ✓ | 270 µs ✓ | 380 µs ✓ | 561 µs ✓ |
| 3-partition-yes/12 | 78 µs ✓ | 82 µs ✓ | 97 µs ✓ | 246 µs ✓ | 265 µs ✓ | 372 µs ✓ | 581 µs ✓ |

## 3-partition-no

| problem | families: classical auto j1 | intuitionistic: intuitionistic auto j1 | long-1: classical auto j1 | parallel: classical auto j1 | parallel: classical auto j2 | parallel: classical auto j4 | parallel: classical auto j8 | parallel: classical auto j16 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| 3-partition-no/4 | 343 µs ✗ | 344 µs ✗ |  | 382 µs ✗ | 478 µs ✗ | 508 µs ✗ | 576 µs ✗ | 662 µs ✗ |
| 3-partition-no/5 | 392 µs ✗ |  | 374 µs ✗ | 454 µs ✗ | 530 µs ✗ | 512 µs ✗ | 500 µs ✗ | 680 µs ✗ |

## qbf

| problem | families: classical auto j1 | long-2: classical auto j1 | parallel: classical auto j1 | parallel: classical auto j2 | parallel: classical auto j4 | parallel: classical auto j8 | parallel: classical auto j16 |
|---|--:|--:|--:|--:|--:|--:|--:|
| qbf/8#0 | 148 µs ✗ |  |  |  |  |  |  |
| qbf/8#1 | 164 µs ✗ |  |  |  |  |  |  |
| qbf/8#2 | 171 µs ✓ |  |  |  |  |  |  |
| qbf/8#3 | 159 µs ✗ |  |  |  |  |  |  |
| qbf/12#0 | 1.2 ms ✓ |  |  |  |  |  |  |
| qbf/12#1 | 401 µs ✗ |  |  |  |  |  |  |
| qbf/12#2 | 641 µs ✓ |  |  |  |  |  |  |
| qbf/12#3 | 317 µs ✗ |  |  |  |  |  |  |
| qbf/16#0 | 5.9 ms ✓ |  | 8.3 ms ✓ | 7.7 ms ✓ | 7.6 ms ✓ | 7.9 ms ✓ | 8.4 ms ✓ |
| qbf/16#1 | 1.1 ms ✗ |  | 1.5 ms ✗ | 1.5 ms ✗ | 1.2 ms ✗ | 1.7 ms ✗ | 1.6 ms ✗ |
| qbf/16#2 | 1.6 ms ✗ |  | 2.2 ms ✗ | 2.2 ms ✗ | 2.2 ms ✗ | 2.4 ms ✗ | 2.3 ms ✗ |
| qbf/16#3 | 5.1 ms ✓ |  | 6.6 ms ✓ | 7.2 ms ✓ | 7.3 ms ✓ | 7.2 ms ✓ | 7.3 ms ✓ |
| qbf/20#0 | 5.3 ms ✗ |  | 6.7 ms ✗ | 5.1 ms ✗ | 5.0 ms ✗ | 5.6 ms ✗ | 5.9 ms ✗ |
| qbf/20#1 | 8.1 ms ✗ |  | 10.6 ms ✗ | 8.5 ms ✗ | 8.4 ms ✗ | 8.2 ms ✗ | 8.7 ms ✗ |
| qbf/20#2 | 29.8 ms ✓ |  | 38.6 ms ✓ | 54.2 ms ✓ | 47.1 ms ✓ | 46.0 ms ✓ | 53.0 ms ✓ |
| qbf/20#3 | 5.2 ms ✗ |  | 6.5 ms ✗ | 4.9 ms ✗ | 4.8 ms ✗ | 4.5 ms ✗ | 5.0 ms ✗ |
| qbf/24#0 | 95.4 ms ✗ | 88.4 ms ✗ | 104.6 ms ✗ | 100.5 ms ✗ | 96.3 ms ✗ | 96.5 ms ✗ | 98.6 ms ✗ |
| qbf/24#1 | 35.3 ms ✗ |  | 44.8 ms ✗ | 30.6 ms ✗ | 34.8 ms ✗ | 26.5 ms ✗ | 31.3 ms ✗ |
| qbf/24#2 | 24.6 ms ✗ |  | 31.4 ms ✗ | 24.8 ms ✗ | 21.2 ms ✗ | 24.8 ms ✗ | 24.4 ms ✗ |
| qbf/24#3 | 34.1 ms ✗ |  | 43.0 ms ✗ | 29.8 ms ✗ | 30.0 ms ✗ | 30.9 ms ✗ | 31.5 ms ✗ |
| qbf/32#0 | 535.0 ms ✗ |  |  |  |  |  |  |
| qbf/32#1 | 581.3 ms ✗ |  |  |  |  |  |  |
| qbf/32#2 | 1.05 s ✗ |  |  |  |  |  |  |
| qbf/32#3 | 452.1 ms ✗ |  |  |  |  |  |  |
| qbf/40#0 | 10.85 s ✗ |  | 10.52 s ✗ | 6.43 s ✗ | 6.34 s ✗ | 6.35 s ✗ | 6.38 s ✗ |
| qbf/40#1 | 12.17 s ✗ |  | 11.40 s ✗ | 5.43 s ? memory | 4.86 s ? memory | 5.45 s ? memory | 5.42 s ? memory |
| qbf/40#2 | 14.19 s ✗ |  | 13.38 s ✗ | 5.17 s ? memory | 5.16 s ? memory | 5.21 s ? memory | 5.14 s ? memory |
| qbf/40#3 | 11.17 s ✗ |  | 10.46 s ✗ | 6.71 s ✗ | 6.69 s ✗ | 6.66 s ✗ | 6.77 s ✗ |
| qbf/44#0 | 51.49 s ✗ † |  | 44.01 s ✗ | 7.73 s ? memory | 7.79 s ? memory | 7.73 s ? memory | 7.80 s ? memory |
| qbf/44#1 | 50.34 s ✗ |  | 44.48 s ✗ | 6.64 s ? memory | 6.59 s ? memory | 6.60 s ? memory | 6.62 s ? memory |
| qbf/44#2 | 73.81 s ✗ |  | 64.94 s ✗ | 4.63 s ? memory | 4.63 s ? memory | 4.61 s ? memory | 4.60 s ? memory |
| qbf/44#3 | 26.03 s ? memory |  | 23.05 s ? memory | 7.70 s ? memory | 7.76 s ? memory | 7.89 s ? memory | 7.76 s ? memory |
| qbf/48#0 | 74.70 s ? memory | 78.39 s ? memory |  |  |  |  |  |
| qbf/48#1 | 177.43 s ✗ |  |  |  |  |  |  |
| qbf/48#2 | 141.46 s ✗ |  |  |  |  |  |  |
| qbf/48#3 | 188.02 s ✗ |  |  |  |  |  |  |

## mix

| problem | families: mix auto j1 | long-2: mix auto j1 | parallel: mix auto j1 | parallel: mix auto j2 | parallel: mix auto j4 | parallel: mix auto j8 | parallel: mix auto j16 |
|---|--:|--:|--:|--:|--:|--:|--:|
| mix/4 | 338 µs ✗ |  |  |  |  |  |  |
| mix/6 | 11.1 ms ✗ |  |  |  |  |  |  |
| mix/8 | 253.5 ms ✗ |  | 267.0 ms ✗ | 809.0 ms ✗ | 890.1 ms ✗ | 1.21 s ✗ | 1.42 s ✗ |
| mix/9 | 256.9 ms ✗ |  | 269.6 ms ✗ | 5.80 s ✗ | 6.34 s ✗ | 7.87 s ✗ | 9.68 s ✗ |
| mix/10 | 258.0 ms ✗ |  | 274.8 ms ✗ | 68.91 s ✗ | 71.27 s ✗ | 84.63 s ✗ | 109.21 s ✗ |
| mix/11 | 269.6 ms ✗ | 277.9 ms ✗ | 292.1 ms ✗ | 120.01 s ✗ | 120.00 s ✗ | 120.01 s ✗ | 120.00 s ✗ |

## counter

| problem | families: classical auto j1 | intuitionistic: intuitionistic auto j1 | long-1: classical auto j1 | parallel: classical auto j1 | parallel: classical auto j2 | parallel: classical auto j4 | parallel: classical auto j8 | parallel: classical auto j16 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| counter/2 | 35 µs ✓ | 46 µs ✓ |  | 59 µs ✓ | 123 µs ✓ | 89 µs ✓ | 88 µs ✓ | 92 µs ✓ |
| counter/4 | 36 µs ✓ | 49 µs ✓ |  | 55 µs ✓ | 104 µs ✓ | 100 µs ✓ | 114 µs ✓ | 104 µs ✓ |
| counter/8 | 40 µs ✓ | 54 µs ✓ |  | 93 µs ✓ | 118 µs ✓ | 97 µs ✓ | 108 µs ✓ | 132 µs ✓ |
| counter/16 | 43 µs ✓ | 56 µs ✓ | 62 µs ✓ | 85 µs ✓ | 122 µs ✓ | 117 µs ✓ | 107 µs ✓ | 117 µs ✓ |
| counter/32 | 51 µs ✓ | 63 µs ✓ |  | 90 µs ✓ | 124 µs ✓ | 135 µs ✓ | 116 µs ✓ | 111 µs ✓ |
| counter/64 | 58 µs ✓ | 71 µs ✓ | 61 µs ✓ | 106 µs ✓ | 143 µs ✓ | 111 µs ✓ | 151 µs ✓ | 138 µs ✓ |

## counter-over

| problem | families: classical auto j1 | intuitionistic: intuitionistic auto j1 | parallel: classical auto j1 | parallel: classical auto j2 | parallel: classical auto j4 | parallel: classical auto j8 | parallel: classical auto j16 |
|---|--:|--:|--:|--:|--:|--:|--:|
| counter-over/2 | 34 µs ✗ | 42 µs ✗ | 86 µs ✗ | 126 µs ✗ | 125 µs ✗ | 98 µs ✗ | 98 µs ✗ |
| counter-over/4 | 37 µs ✗ | 55 µs ✗ | 75 µs ✗ | 91 µs ✗ | 118 µs ✗ | 98 µs ✗ | 126 µs ✗ |
| counter-over/8 | 43 µs ✗ | 72 µs ✗ | 83 µs ✗ | 117 µs ✗ | 101 µs ✗ | 108 µs ✗ | 106 µs ✗ |
| counter-over/16 | 46 µs ✗ | 68 µs ✗ | 81 µs ✗ | 114 µs ✗ | 123 µs ✗ | 96 µs ✗ | 118 µs ✗ |
| counter-over/32 | 49 µs ✗ | 72 µs ✗ | 76 µs ✗ | 128 µs ✗ | 118 µs ✗ | 121 µs ✗ | 113 µs ✗ |
| counter-over/64 | 61 µs ✗ | 82 µs ✗ | 88 µs ✗ | 117 µs ✗ | 140 µs ✗ | 148 µs ✗ | 145 µs ✗ |

## growing

| problem | families: classical auto j1 |
|---|--:|
| growing/16 | 261 µs ✗ |
| growing/64 | 848 µs ✗ |
| growing/256 | 18.9 ms ✗ |
| growing/1024 | 116.3 ms ✗ † |

## chain

| problem | families: classical auto j1 | intuitionistic: intuitionistic auto j1 |
|---|--:|--:|
| chain/16 | 165 µs ✓ | 209 µs ✓ |
| chain/64 | 4.3 ms ✓ | 7.7 ms ✓ † |
| chain/128 | 33.6 ms ✓ | 54.4 ms ✓ † |
| chain/256 | 270.7 ms ✓ | 287.0 ms ✓ † |

## lambek-fo

| problem | families: intuitionistic auto j1 |
|---|--:|
| lambek-fo/16#0 | 131 µs ✓ |
| lambek-fo/16#1 | 92 µs ✗ |
| lambek-fo/16#2 | 256 µs ✓ |
| lambek-fo/16#3 | 101 µs ✓ |
| lambek-fo/16#4 | 91 µs ✗ |
| lambek-fo/64#0 | 510 µs ✓ |
| lambek-fo/64#1 | 558 µs ✗ |
| lambek-fo/64#2 | 6.7 ms ✓ |
| lambek-fo/64#3 | 493 µs ✓ |
| lambek-fo/64#4 | 444 µs ✗ |
| lambek-fo/256#0 | 4.2 ms ✓ |
| lambek-fo/256#1 | 9.9 ms ✗ |
| lambek-fo/256#2 | 426.5 ms ✓ |
| lambek-fo/256#3 | 4.3 ms ✓ |
| lambek-fo/256#4 | 5.3 ms ✗ |
| lambek-fo/512#0 | 13.1 ms ? depth |
| lambek-fo/512#1 | 46.1 ms ✗ |
| lambek-fo/512#2 | 3.89 s ? depth |
| lambek-fo/512#3 | 18.4 ms ✓ |
| lambek-fo/512#4 | 23.1 ms ✗ |

## chain-fo

| problem | families: classical auto j1 |
|---|--:|
| chain-fo/16#0 | 386 µs ✓ |
| chain-fo/16#1 | 351 µs ? bound |
| chain-fo/64#0 | 7.4 ms ✓ |
| chain-fo/64#1 | 6.8 ms ? bound |
| chain-fo/256#0 | 306.7 ms ✓ |
| chain-fo/256#1 | 274.0 ms ? bound |
| chain-fo/512#0 | 1.18 s ? depth |
| chain-fo/512#1 | 1.05 s ? depth |

## witness-fo

| problem | families: intuitionistic auto j1 |
|---|--:|
| witness-fo/4#0 | 75 µs ✓ |
| witness-fo/4#1 | 65 µs ✗ |
| witness-fo/4#2 | 59 µs ✓ |
| witness-fo/4#3 | 80 µs ✗ |
| witness-fo/8#0 | 72 µs ✓ |
| witness-fo/8#1 | 65 µs ✗ |
| witness-fo/8#2 | 66 µs ✓ |
| witness-fo/8#3 | 29.7 ms ✗ |
| witness-fo/10#0 | 90 µs ✓ |
| witness-fo/10#1 | 78 µs ✗ |
| witness-fo/10#2 | 74 µs ✓ |
| witness-fo/10#3 | 2.62 s ✗ |
| witness-fo/12#0 | 76 µs ✓ |
| witness-fo/12#1 | 70 µs ✗ |
| witness-fo/12#2 | 74 µs ✓ |
| witness-fo/12#3 | > 300 s |

## contraction

| problem | families: intuitionistic auto j1 |
|---|--:|
| contraction/2#0 | 66 µs ✓ |
| contraction/2#1 | 81 µs ? bound |
| contraction/4#0 | 157 µs ✓ |
| contraction/4#1 | 494 µs ? bound |
| contraction/8#0 | 65.8 ms ✓ |
| contraction/8#1 | 74.7 ms ✗ |

## pigeonhole

| problem | families: intuitionistic-affine auto j1 |
|---|--:|
| pigeonhole/2#0 | 83 µs ✓ |
| pigeonhole/2#1 | 47 µs ✗ |
| pigeonhole/3#0 | 936 µs ✓ |
| pigeonhole/3#1 | 86 µs ✗ |
| pigeonhole/4#0 | 38.8 ms ✓ |
| pigeonhole/4#1 | 286 µs ✗ |

## euler

| problem | families: intuitionistic auto j1 |
|---|--:|
| euler/5#0 | 63 µs ✓ |
| euler/5#1 | 153 µs ✗ |
| euler/6#0 | 73 µs ✓ |
| euler/6#1 | 323 µs ✗ |
| euler/8#0 | 80 µs ✓ |
| euler/8#1 | 1.6 ms ✗ |

## duplicate

| problem | families: intuitionistic auto j1 | families: classical auto j1 |
|---|--:|--:|
| duplicate/2#0 | 35 µs ✓ |  |
| duplicate/4#0 | 35 µs ✓ |  |
| duplicate/8#0 | 36 µs ✓ |  |
| duplicate/2#1 |  | 29 µs ✓ |
| duplicate/4#1 |  | 33 µs ✓ |
| duplicate/8#1 |  | 36 µs ✓ |

## reach-fo

| problem | families: intuitionistic auto j1 |
|---|--:|
| reach-fo/2#0 | 125 µs ✓ |
| reach-fo/2#1 | 137 µs ? bound |
| reach-fo/4#0 | 1.1 ms ✓ |
| reach-fo/4#1 | 1.6 ms ? bound |

## Problems/LCL

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| LCL181+1.p | 69 µs ✓ | 44 µs ✓ | 161 µs ✓ | 21 µs ✓ | 65 µs ✓ | 191 µs ✗ | 34 µs ✗ | 65 µs ✗ | 56 µs ✗ | 142 µs ✗ | 32 µs ✗ | 66 µs ✗ | 84 µs ✗ |
| LCL230+1.p | 66 µs ✓ | 39 µs ✓ | 143 µs ✓ | 20 µs ✓ | 68 µs ✓ | 96 µs ✗ | 35 µs ✗ | 63 µs ✗ | 65 µs ✗ | 85 µs ✗ | 34 µs ✗ | 63 µs ✗ | 54 µs ✗ |

## Problems/SYJ

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ101+1.p | 60 µs ✓ | 34 µs ✓ | 112 µs ✓ | 18 µs ✓ | 44 µs ✓ | 45 µs ✓ | 35 µs ✓ | 41 µs ✓ | 58 µs ✓ | 45 µs ✓ | 36 µs ✓ | 41 µs ✓ | 51 µs ✓ |
| SYJ102+1.p | 60 µs ✓ | 34 µs ✓ | 103 µs ✓ | 18 µs ✓ | 39 µs ✓ | 62 µs ✓ | 36 µs ✓ | 45 µs ✓ | 67 µs ✓ | 144 µs ✓ | 32 µs ✓ | 50 µs ✓ | 60 µs ✓ |
| SYJ103+1.p | 57 µs ✓ | 31 µs ✓ | 111 µs ✓ | 18 µs ✓ | 51 µs ✓ | 88 µs ✓ | 36 µs ✓ | 54 µs ✓ | 69 µs ✓ | 185 µs ✓ | 43 µs ✓ | 51 µs ✓ | 73 µs ✓ |
| SYJ104+1.p | 55 µs ✓ | 31 µs ✓ | 124 µs ✓ | 19 µs ✓ | 30 µs ✓ | 116 µs ✓ | 34 µs ✓ | 41 µs ✓ | 51 µs ✓ | 128 µs ✓ | 26 µs ✓ | 42 µs ✓ | 51 µs ✓ |
| SYJ106+1.p | 85 µs ✓ | 56 µs ✓ | 231 µs ✓ | 23 µs ✓ | 124 µs ✓ | 193 µs ✓ | 59 µs ✓ | 93 µs ✓ | 136 µs ✓ | 158 µs ✗ | 43 µs ✗ | 67 µs ✗ | 65 µs ✗ |

## SYJ105

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ105+1.002.p | 61 µs ✓ | 42 µs ✓ | 140 µs ✓ | 19 µs ✓ | 43 µs ✓ | 77 µs ✓ | 39 µs ✓ | 68 µs ✓ | 99 µs ✓ | 82 µs ✓ | 45 µs ✓ | 62 µs ✓ | 95 µs ✓ |
| SYJ105+1.003.p | 69 µs ✓ | 48 µs ✓ | 129 µs ✓ † | 16 µs ✓ | 75 µs ✓ | 123 µs ✓ | 61 µs ✓ | 86 µs ✓ | 137 µs ✓ | 120 µs ✓ | 63 µs ✓ | 95 µs ✓ | 136 µs ✓ |
| SYJ105+1.004.p | 58 µs ✓ | 45 µs ✓ | 167 µs ✓ | 22 µs ✓ | 90 µs ✓ | 155 µs ✓ | 68 µs ✓ | 119 µs ✓ | 189 µs ✓ | 160 µs ✓ | 79 µs ✓ | 134 µs ✓ † | 199 µs ✓ |

## SYJ107

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ107+1.001.p | 67 µs ✓ | 44 µs ✓ | 148 µs ✓ | 21 µs ✓ | 68 µs ✓ | 96 µs ✓ | 48 µs ✓ | 53 µs ✓ | 82 µs ✓ | 90 µs ✓ | 43 µs ✓ | 51 µs ✓ | 84 µs ✓ |
| SYJ107+1.002.p | 81 µs ✓ | 45 µs ✓ | 316 µs ✓ | 23 µs ✓ | 130 µs ✓ | 360 µs ✓ | 64 µs ✓ | 82 µs ✓ † | 124 µs ✓ | 367 µs ✓ | 57 µs ✓ | 79 µs ✓ | 125 µs ✓ |
| SYJ107+1.003.p | 216 µs ✓ | 50 µs ✓ | 1.9 ms ✓ † | 26 µs ✓ | 436 µs ✓ | 2.8 ms ✓ | 97 µs ✓ | 123 µs ✓ | 209 µs ✓ | 3.6 ms ✓ † | 91 µs ✓ | 124 µs ✓ | 202 µs ✓ |
| SYJ107+1.004.p | 3.4 ms ✓ † | 62 µs ✓ | 19.4 ms ✓ † | 59 µs ✓ | 3.6 ms ✓ † | 27.4 ms ✓ † | 201 µs ✓ | 212 µs ✓ | 431 µs ✓ | 25.9 ms ✓ † | 195 µs ✓ | 202 µs ✓ | 393 µs ✓ |

## SYJ201

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ201+1.001.p | 109 µs ✓ | 47 µs ✓ | 517 µs ✓ | 21 µs ✓ | 149 µs ✓ | 192 µs ✓ | 260 µs ✓ | 112 µs ✓ | 368 µs ✓ | 190 µs ✓ | 279 µs ✓ | 113 µs ✓ | 406 µs ✓ |
| SYJ201+1.002.p | 853 µs ✓ † | 56 µs ✓ | 10.5 ms ✓ † | 23 µs ✓ | 375 µs ✓ | 1.5 ms ✓ | 798 µs ✓ | 181 µs ✓ | 1.1 ms ✓ | 1.5 ms ✓ | 837 µs ✓ | 189 µs ✓ | 1.1 ms ✓ |
| SYJ201+1.003.p | 15.5 ms ✓ † | 51 µs ✓ | 20.3 ms ✓ † | 31 µs ✓ | 873 µs ✓ | 6.3 ms ✓ | 2.1 ms ✓ | 239 µs ✓ | 2.5 ms ✓ | 6.4 ms ✓ | 3.6 ms ✓ † | 254 µs ✓ | 4.1 ms ✓ † |
| SYJ201+1.004.p | 250.1 ms ✓ | 64 µs ✓ | 19.7 ms ✓ † | 78 µs ✓ | 2.0 ms ✓ † | 214.2 ms ✓ † | 5.5 ms ✓ † | 344 µs ✓ | 5.0 ms ✓ † | 206.9 ms ✓ † | 5.9 ms ✓ † | 342 µs ✓ | 4.7 ms ✓ † |
| SYJ201+1.005.p | 1.70 s ? memory † | 66 µs ✓ | 23.8 ms ✓ † | 19 µs unknown | 3.4 ms ✓ † | 823.5 ms ✓ † | 7.4 ms ✓ † | 398 µs ✓ | 3.8 ms ✓ | 876.2 ms ✓ | 7.5 ms ✓ | 406 µs ✓ | 3.9 ms ✓ |
| SYJ201+1.006.p | 1.88 s ? memory † | 66 µs ✓ | 27.2 ms ✓ † | 19 µs unknown | 6.8 ms ✓ † | > 2 s | 12.7 ms ✓ † | 514 µs ✓ | 3.4 ms ✓ † | > 2 s | 17.3 ms ✓ † | 519 µs ✓ | 3.2 ms ✓ |
| SYJ201+1.007.p | > 2 s | 80 µs ✓ | 20.8 ms ✓ | 18 µs unknown | 7.4 ms ✓ † | > 2 s | 25.1 ms ✓ † | 695 µs ✓ | 4.4 ms ✓ † | > 2 s | 19.4 ms ✓ | 626 µs ✓ | 4.0 ms ✓ † |
| SYJ201+1.008.p | 1.13 s ? memory | 82 µs ✓ | 20.0 ms ✓ | 23 µs unknown | 13.5 ms ✓ † | > 2 s | 33.0 ms ✓ † | 719 µs ✓ | 4.0 ms ✓ † | > 2 s | 29.3 ms ✓ † | 721 µs ✓ | 3.9 ms ✓ |
| SYJ201+1.009.p | 1.26 s ? memory | 82 µs ✓ | 20.0 ms ✓ | 15 µs unknown | 15.0 ms ✓ † | > 2 s | 44.2 ms ✓ | 840 µs ✓ | 4.7 ms ✓ | > 2 s | 44.9 ms ✓ † | 832 µs ✓ | 7.9 ms ✓ † |
| SYJ201+1.010.p | 1.36 s ? memory | 89 µs ✓ | 20.2 ms ✓ | 16 µs unknown | 21.9 ms ✓ | > 2 s | 66.1 ms ✓ † | 929 µs ✓ | 5.4 ms ✓ | > 2 s | 61.1 ms ✓ † | 907 µs ✓ | 5.4 ms ✓ |
| SYJ201+1.011.p | 1.65 s ? memory | 91 µs ✓ | 24.7 ms ✓ † | 19 µs unknown | 33.6 ms ✓ † | > 2 s | 84.4 ms ✓ | 1.0 ms ✓ | 6.5 ms ✓ | > 2 s | 82.5 ms ✓ | 942 µs ✓ | 6.1 ms ✓ |
| SYJ201+1.012.p | 1.66 s ? memory | 94 µs ✓ | 25.0 ms ✓ † | 17 µs unknown | 47.1 ms ✓ † | > 2 s | 114.0 ms ✓ † | 1.2 ms ✓ | 7.5 ms ✓ | > 2 s | 109.6 ms ✓ | 1.3 ms ✓ | 7.4 ms ✓ |
| SYJ201+1.013.p | 1.83 s ? memory † | 99 µs ✓ | 25.1 ms ✓ † | 19 µs unknown | 28.2 ms unknown † | > 2 s | 155.6 ms ✓ † | 1.4 ms ✓ | 8.9 ms ✓ | > 2 s | 147.4 ms ✓ † | 1.4 ms ✓ | 9.5 ms ✓ † |
| SYJ201+1.014.p | > 2 s | 106 µs ✓ | 27.0 ms ✓ † | 16 µs unknown | 34.8 ms unknown † | > 2 s | 188.6 ms ✓ † | 1.4 ms ✓ | 9.7 ms ✓ | > 2 s | 191.7 ms ✓ † | 1.6 ms ✓ † | 10.4 ms ✓ |
| SYJ201+1.015.p | > 2 s | 105 µs ✓ | 21.5 ms ✓ † | 20 µs unknown | 34.2 ms unknown | > 2 s | 236.3 ms ✓ | 1.6 ms ✓ | 10.9 ms ✓ | > 2 s | 242.2 ms ✓ † | 1.7 ms ✓ † | 15.7 ms ✓ † |
| SYJ201+1.016.p | 1.07 s ? memory | 111 µs ✓ | 26.0 ms ✓ † | 19 µs unknown | 41.9 ms unknown † | > 2 s | 305.6 ms ✓ † | 3.8 ms ✓ † | 16.1 ms ✓ † | > 2 s | 304.2 ms ✓ † | 1.8 ms ✓ | 14.0 ms ✓ † |
| SYJ201+1.017.p | 1.12 s ? memory | 107 µs ✓ | 19.1 ms ✓ | 17 µs unknown | 49.1 ms unknown † | > 2 s | 401.7 ms ✓ † | 2.0 ms ✓ | 16.4 ms ✓ † | > 2 s | 376.9 ms ✓ † | 1.9 ms ✓ | 15.0 ms ✓ |
| SYJ201+1.018.p | 1.24 s ? memory | 125 µs ✓ | 19.5 ms ✓ † | 15 µs unknown | 64.2 ms unknown † | > 2 s | 475.0 ms ✓ † | 2.4 ms ✓ † | 18.1 ms ✓ † | > 2 s | 466.7 ms ✓ † | 4.0 ms ✓ † | 22.2 ms ✓ † |
| SYJ201+1.019.p | 1.29 s ? memory † | 128 µs ✓ | 19.1 ms ✓ † | 17 µs unknown | 70.9 ms unknown † | > 2 s | 576.7 ms ✓ † | 2.5 ms ✓ | 20.4 ms ✓ † | > 2 s | 570.1 ms ✓ † | 2.4 ms ✓ | 19.8 ms ✓ |
| SYJ201+1.020.p | 1.35 s ? memory | 128 µs ✓ | 19.1 ms ✓ † | 16 µs unknown | 81.3 ms unknown † | > 2 s | 687.3 ms ✓ † | 2.6 ms ✓ | 23.1 ms ✓ | > 2 s | 685.3 ms ✓ | 2.6 ms ✓ | 22.8 ms ✓ |

## SYJ202

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ202+1.001.p | 50 µs ✓ | 30 µs ✓ | 96 µs ✓ | 14 µs ✓ | 41 µs ✓ | 56 µs ✓ | 29 µs ✓ | 39 µs ✓ | 50 µs ✓ | 57 µs ✓ | 29 µs ✓ | 35 µs ✓ | 53 µs ✓ |
| SYJ202+1.002.p | 319 µs ✓ | 42 µs ✓ | 4.5 ms ✓ † | 21 µs ✓ | 346 µs ✓ | 408 µs ✓ | 71 µs ✓ | 70 µs ✓ | 127 µs ✓ | 428 µs ✓ | 77 µs ✓ | 73 µs ✓ | 131 µs ✓ |
| SYJ202+1.003.p | 2.11 s ? memory | 80 µs ✓ | 24.6 ms ✓ † | 15 µs unknown | 273.6 ms unknown † | 92.0 ms ✓ † | 838 µs ✓ | 322 µs ✓ | 1.2 ms ✓ | 100.3 ms ✓ † | 884 µs ✓ | 341 µs ✓ | 1.1 ms ✓ |
| SYJ202+1.004.p | 1.73 s ? memory | 170 µs ✓ | 21.1 ms ✓ | 16 µs unknown | 165.6 ms ? memory † | > 2 s | 43.2 ms ✓ | 4.1 ms ✓ † | 17.4 ms ✓ † | > 2 s | 42.7 ms ✓ | 2.6 ms ✓ | 11.4 ms ✓ |
| SYJ202+1.005.p | 1.48 s ? memory | 725 µs ✓ | 26.1 ms ✓ † | 14 µs unknown | 73.9 ms ? memory † | > 2 s | > 2 s | 28.9 ms ✓ | 36.2 ms ✓ | > 2 s | > 2 s | 32.8 ms ✓ † | 38.4 ms ✓ † |
| SYJ202+1.006.p | 1.14 s ? memory | 2.5 ms ✓ | 46.0 ms ✓ | 14 µs unknown | 29.6 ms ? memory | > 2 s | > 2 s | 348.1 ms ✓ † | 325.6 ms ✓ † | > 2 s | > 2 s | 351.3 ms ✓ † | 330.0 ms ✓ † |
| SYJ202+1.007.p | 1.78 s ? memory | 10.2 ms ✓ | 209.7 ms ✓ † | 17 µs unknown | 20.9 ms ? memory | > 2 s | > 2 s | > 2 s | > 2 s | > 2 s | > 2 s | > 2 s | > 2 s |
| SYJ202+1.008.p | 1.25 s ? memory | 50.0 ms ✓ | 239.7 ms ✓ † | 17 µs unknown | 16.0 ms ? memory † | > 2 s | 1.76 s ? memory | > 2 s | > 2 s | > 2 s | 1.91 s ? memory | > 2 s | > 2 s |
| SYJ202+1.009.p | 1.84 s ? memory | 211.2 ms ✓ † | 389.9 ms ✓ | 21 µs unknown | 10.9 ms ? memory † | > 2 s | 1.92 s ? memory † | > 2 s | > 2 s | > 2 s | 2.06 s ? memory † | > 2 s | > 2 s |
| SYJ202+1.010.p | 1.21 s ? memory | 1.48 s ✓ | 1.68 s ✓ | 18 µs unknown | 9.6 ms ? memory | 127.4 ms ? depth † | 1.74 s ? memory | > 2 s | > 2 s | 140.9 ms ? depth † | 1.74 s ? memory † | > 2 s | > 2 s |
| SYJ202+1.011.p | 1.58 s ? memory | > 2 s | > 2 s | 27 µs unknown | 9.0 ms ? memory † | 126.0 ms ? depth | 1.61 s ? memory | > 2 s | > 2 s | 125.9 ms ? depth | 1.60 s ? memory | > 2 s | > 2 s |
| SYJ202+1.012.p | > 2 s | > 2 s | > 2 s | 18 µs unknown | 8.4 ms ? memory | 128.5 ms ? depth † | 1.61 s ? memory | > 2 s | > 2 s | 125.9 ms ? depth † | 1.80 s ? memory † | > 2 s | > 2 s |
| SYJ202+1.013.p | 1.31 s ? memory | > 2 s | > 2 s | 20 µs unknown | 11.4 ms ? memory | 129.1 ms ? depth † | 1.68 s ? memory | > 2 s | > 2 s | 125.5 ms ? depth † | 1.67 s ? memory | > 2 s | > 2 s |
| SYJ202+1.014.p | 1.64 s ? memory † | > 2 s | > 2 s | 21 µs unknown | 12.3 ms ? memory | 115.3 ms ? depth | 1.64 s ? memory | > 2 s | > 2 s | 121.4 ms ? depth † | 1.83 s ? memory † | > 2 s | > 2 s |
| SYJ202+1.015.p | > 2 s | > 2 s | > 2 s | 21 µs unknown | 17.2 ms ? memory † | 115.4 ms ? depth † | 1.60 s ? memory | > 2 s | > 2 s | 119.1 ms ? depth † | 1.58 s ? memory | > 2 s | > 2 s |
| SYJ202+1.016.p | 131.6 ms ? depth | > 2 s | > 2 s | 16 µs unknown | 24.0 ms ? memory † | 111.3 ms ? depth † | 1.58 s ? memory | > 2 s | > 2 s | 115.0 ms ? depth † | 1.60 s ? memory | > 2 s | > 2 s |
| SYJ202+1.017.p | 124.6 ms ? depth | > 2 s | > 2 s | 21 µs unknown | 32.4 ms ? memory | 110.0 ms ? depth † | 1.60 s ? memory | > 2 s | > 2 s | 115.3 ms ? depth † | 1.61 s ? memory | > 2 s | > 2 s |
| SYJ202+1.018.p | 124.8 ms ? depth | > 2 s | > 2 s | 38 µs unknown † | 56.7 ms ? memory † | 108.6 ms ? depth † | 1.64 s ? memory | > 2 s | > 2 s | 111.1 ms ? depth † | 1.64 s ? memory | > 2 s | > 2 s |
| SYJ202+1.019.p | 128.2 ms ? depth † | > 2 s | > 2 s | 26 µs unknown | 64.9 ms ? memory | 109.9 ms ? depth † | 1.68 s ? memory | > 2 s | > 2 s | 114.3 ms ? depth † | 1.68 s ? memory † | > 2 s | > 2 s |
| SYJ202+1.020.p | 126.9 ms ? depth | > 2 s | > 2 s | 18 µs unknown | 90.8 ms ? memory † | 119.9 ms ? depth † | 1.62 s ? memory † | > 2 s | > 2 s | 116.7 ms ? depth | 1.65 s ? memory | > 2 s | > 2 s |

## SYJ203

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ203+1.001.p | 59 µs ✓ | 38 µs ✓ | 153 µs ✓ | 17 µs ✓ | 46 µs ✓ | 67 µs ✓ | 42 µs ✓ | 46 µs ✓ | 72 µs ✓ | 72 µs ✓ | 36 µs ✓ | 48 µs ✓ | 67 µs ✓ |
| SYJ203+1.002.p | 62 µs ✓ | 44 µs ✓ | 128 µs ✓ | 18 µs ✓ | 65 µs ✓ | 89 µs ✓ | 54 µs ✓ | 63 µs ✓ | 99 µs ✓ | 102 µs ✓ | 52 µs ✓ | 61 µs ✓ | 110 µs ✓ |
| SYJ203+1.003.p | 57 µs ✓ | 36 µs ✓ | 139 µs ✓ | 15 µs ✓ | 68 µs ✓ | 171 µs ✓ | 69 µs ✓ | 86 µs ✓ | 134 µs ✓ | 166 µs ✓ | 73 µs ✓ | 81 µs ✓ | 142 µs ✓ |
| SYJ203+1.004.p | 70 µs ✓ | 47 µs ✓ | 199 µs ✓ | 21 µs ✓ | 95 µs ✓ | 388 µs ✓ | 97 µs ✓ | 110 µs ✓ | 165 µs ✓ | 380 µs ✓ | 86 µs ✓ | 102 µs ✓ | 163 µs ✓ |
| SYJ203+1.005.p | 62 µs ✓ | 42 µs ✓ | 222 µs ✓ | 23 µs ✓ | 121 µs ✓ | 1.1 ms ✓ | 101 µs ✓ | 101 µs ✓ | 197 µs ✓ | 1.1 ms ✓ | 108 µs ✓ | 117 µs ✓ | 211 µs ✓ |
| SYJ203+1.006.p | 74 µs ✓ | 48 µs ✓ | 236 µs ✓ | 29 µs ✓ | 129 µs ✓ | 4.2 ms ✓ † | 121 µs ✓ | 119 µs ✓ | 246 µs ✓ | 4.2 ms ✓ | 121 µs ✓ | 130 µs ✓ | 229 µs ✓ |
| SYJ203+1.007.p | 75 µs ✓ | 52 µs ✓ | 268 µs ✓ | 50 µs ✓ | 151 µs ✓ | 16.0 ms ✓ | 141 µs ✓ | 142 µs ✓ | 275 µs ✓ | 15.8 ms ✓ † | 152 µs ✓ | 166 µs ✓ † | 304 µs ✓ |
| SYJ203+1.008.p | 66 µs ✓ | 57 µs ✓ | 324 µs ✓ | 78 µs ✓ | 196 µs ✓ | 58.9 ms ✓ | 187 µs ✓ | 163 µs ✓ | 323 µs ✓ | 59.0 ms ✓ | 161 µs ✓ | 172 µs ✓ | 357 µs ✓ |
| SYJ203+1.009.p | 80 µs ✓ | 59 µs ✓ | 332 µs ✓ | 145 µs ✓ | 231 µs ✓ | 148.0 ms ✓ † | 178 µs ✓ | 185 µs ✓ | 378 µs ✓ | 147.1 ms ✓ † | 170 µs ✓ | 192 µs ✓ | 357 µs ✓ |
| SYJ203+1.010.p | 79 µs ✓ | 63 µs ✓ | 392 µs ✓ | 14 µs unknown | 264 µs ✓ | 150.5 ms ✓ | 246 µs ✓ | 217 µs ✓ | 505 µs ✓ | 150.9 ms ✓ | 218 µs ✓ | 230 µs ✓ | 459 µs ✓ |
| SYJ203+1.011.p | 89 µs ✓ | 62 µs ✓ | 423 µs ✓ | 16 µs unknown | 314 µs ✓ | 159.9 ms ✓ | 266 µs ✓ | 260 µs ✓ | 487 µs ✓ | 162.4 ms ✓ | 255 µs ✓ | 262 µs ✓ | 512 µs ✓ |
| SYJ203+1.012.p | 79 µs ✓ | 65 µs ✓ | 517 µs ✓ | 17 µs unknown | 344 µs ✓ | 165.2 ms ✓ | 284 µs ✓ | 268 µs ✓ | 529 µs ✓ | 164.2 ms ✓ | 294 µs ✓ | 281 µs ✓ | 543 µs ✓ |
| SYJ203+1.013.p | 84 µs ✓ | 61 µs ✓ | 543 µs ✓ | 14 µs unknown | 406 µs ✓ | 176.6 ms ✓ † | 316 µs ✓ | 299 µs ✓ | 661 µs ✓ | 182.2 ms ✓ | 330 µs ✓ | 320 µs ✓ | 623 µs ✓ |
| SYJ203+1.014.p | 90 µs ✓ | 65 µs ✓ | 623 µs ✓ † | 18 µs unknown | 497 µs ✓ | 178.0 ms ✓ † | 305 µs ✓ | 329 µs ✓ | 675 µs ✓ | 180.7 ms ✓ † | 350 µs ✓ | 339 µs ✓ | 669 µs ✓ |
| SYJ203+1.015.p | 112 µs ✓ | 69 µs ✓ | 689 µs ✓ | 14 µs unknown | 551 µs ✓ | 177.7 ms ✓ † | 379 µs ✓ | 373 µs ✓ | 756 µs ✓ | 188.0 ms ✓ † | 377 µs ✓ | 371 µs ✓ | 912 µs ✓ |
| SYJ203+1.016.p | 97 µs ✓ | 72 µs ✓ | 828 µs ✓ | 17 µs unknown | 615 µs ✓ | 203.6 ms ✓ † | 457 µs ✓ | 422 µs ✓ | 879 µs ✓ | 194.8 ms ✓ † | 431 µs ✓ | 410 µs ✓ | 889 µs ✓ |
| SYJ203+1.017.p | 116 µs ✓ | 77 µs ✓ | 948 µs ✓ | 16 µs unknown | 687 µs ✓ | 191.2 ms ✓ † | 487 µs ✓ | 413 µs ✓ | 946 µs ✓ | 191.7 ms ✓ † | 461 µs ✓ | 454 µs ✓ | 963 µs ✓ |
| SYJ203+1.018.p | 110 µs ✓ | 69 µs ✓ | 930 µs ✓ | 20 µs unknown | 708 µs ✓ | 197.0 ms ✓ † | 496 µs ✓ | 533 µs ✓ | 1.2 ms ✓ † | 219.8 ms ✓ † | 502 µs ✓ | 540 µs ✓ | 1.2 ms ✓ † |
| SYJ203+1.019.p | 110 µs ✓ | 70 µs ✓ | 878 µs ✓ | 17 µs unknown | 743 µs ✓ | 204.0 ms ✓ † | 528 µs ✓ | 529 µs ✓ | 1.1 ms ✓ | 204.5 ms ✓ † | 596 µs ✓ | 577 µs ✓ | 1.2 ms ✓ † |
| SYJ203+1.020.p | 115 µs ✓ | 73 µs ✓ | 1.0 ms ✓ | 16 µs unknown | 919 µs ✓ | 219.4 ms ✓ † | 540 µs ✓ | 572 µs ✓ | 1.2 ms ✓ | 208.7 ms ✓ † | 569 µs ✓ | 585 µs ✓ | 1.3 ms ✓ |

## SYJ204

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ204+1.001.p | 57 µs ✓ | 34 µs ✓ | 119 µs ✓ | 19 µs ✓ | 48 µs ✓ | 137 µs ✓ | 41 µs ✓ | 55 µs ✓ | 74 µs ✓ | 148 µs ✓ | 47 µs ✓ | 44 µs ✓ | 75 µs ✓ |
| SYJ204+1.002.p | 59 µs ✓ | 36 µs ✓ | 165 µs ✓ | 17 µs ✓ | 63 µs ✓ | 139 µs ✓ | 48 µs ✓ | 58 µs ✓ | 84 µs ✓ | 149 µs ✓ | 42 µs ✓ | 47 µs ✓ | 92 µs ✓ |
| SYJ204+1.003.p | 70 µs ✓ | 39 µs ✓ | 220 µs ✓ | 16 µs ✓ | 97 µs ✓ | 164 µs ✓ | 48 µs ✓ | 56 µs ✓ | 75 µs ✓ | 156 µs ✓ | 43 µs ✓ | 70 µs ✓ | 89 µs ✓ |
| SYJ204+1.004.p | 98 µs ✓ | 48 µs ✓ | 368 µs ✓ | 24 µs ✓ | 163 µs ✓ | 161 µs ✓ | 53 µs ✓ | 69 µs ✓ | 104 µs ✓ | 169 µs ✓ | 57 µs ✓ | 71 µs ✓ | 106 µs ✓ |
| SYJ204+1.005.p | 153 µs ✓ | 36 µs ✓ | 856 µs ✓ | 19 µs ✓ | 275 µs ✓ | 199 µs ✓ | 61 µs ✓ | 68 µs ✓ | 122 µs ✓ | 1.7 ms ✓ † | 67 µs ✓ | 73 µs ✓ | 123 µs ✓ |
| SYJ204+1.006.p | 300 µs ✓ | 39 µs ✓ | 5.7 ms ✓ † | 24 µs ✓ | 615 µs ✓ | 196 µs ✓ | 68 µs ✓ | 71 µs ✓ | 142 µs ✓ | 219 µs ✓ | 67 µs ✓ | 76 µs ✓ | 111 µs ✓ |
| SYJ204+1.007.p | 875 µs ✓ | 46 µs ✓ | 11.1 ms ✓ † | 41 µs ✓ | 3.0 ms ✓ † | 208 µs ✓ | 63 µs ✓ | 73 µs ✓ | 127 µs ✓ | 194 µs ✓ | 66 µs ✓ | 71 µs ✓ | 107 µs ✓ |
| SYJ204+1.008.p | 4.3 ms ✓ † | 56 µs ✓ | 33.9 ms ✓ | 54 µs ✓ | 3.0 ms ✓ | 223 µs ✓ † | 74 µs ✓ | 65 µs ✓ | 117 µs ✓ | 176 µs ✓ | 60 µs ✓ | 70 µs ✓ | 100 µs ✓ |
| SYJ204+1.009.p | 9.1 ms ✓ | 53 µs ✓ | 16.8 ms ✓ † | 93 µs ✓ | 6.8 ms ✓ | 204 µs ✓ | 71 µs ✓ | 71 µs ✓ | 120 µs ✓ | 203 µs ✓ | 66 µs ✓ | 78 µs ✓ | 123 µs ✓ |
| SYJ204+1.010.p | 35.9 ms ✓ † | 47 µs ✓ | 17.0 ms ✓ | 18 µs unknown | 15.8 ms ✓ | 223 µs ✓ | 78 µs ✓ | 71 µs ✓ | 137 µs ✓ | 226 µs ✓ | 75 µs ✓ | 72 µs ✓ | 141 µs ✓ |
| SYJ204+1.011.p | 98.0 ms ✓ † | 65 µs ✓ | 22.4 ms ✓ † | 21 µs unknown | 38.4 ms ✓ † | 248 µs ✓ | 78 µs ✓ | 82 µs ✓ | 147 µs ✓ | 263 µs ✓ | 88 µs ✓ | 77 µs ✓ | 155 µs ✓ |
| SYJ204+1.012.p | 375.0 ms ✓ † | 51 µs ✓ | 17.8 ms ✓ † | 19 µs unknown | 76.6 ms ✓ | 300 µs ✓ | 87 µs ✓ | 89 µs ✓ | 153 µs ✓ | 796 µs ✓ | 88 µs ✓ | 76 µs ✓ | 139 µs ✓ |
| SYJ204+1.013.p | 1.08 s ✓ | 47 µs ✓ | 16.6 ms ✓ | 14 µs unknown | 85.5 ms unknown † | 321 µs ✓ | 94 µs ✓ | 78 µs ✓ | 153 µs ✓ | 317 µs ✓ | 76 µs ✓ | 83 µs ✓ | 145 µs ✓ |
| SYJ204+1.014.p | 1.94 s ? memory | 55 µs ✓ | 17.4 ms ✓ | 18 µs unknown | 179.7 ms unknown | 356 µs ✓ | 89 µs ✓ | 85 µs ✓ | 165 µs ✓ | 357 µs ✓ | 83 µs ✓ | 85 µs ✓ | 155 µs ✓ |
| SYJ204+1.015.p | 1.56 s ? memory | 47 µs ✓ | 16.7 ms ✓ | 14 µs unknown | 379.2 ms unknown | 396 µs ✓ | 87 µs ✓ | 87 µs ✓ | 164 µs ✓ | 413 µs ✓ | 90 µs ✓ | 95 µs ✓ | 159 µs ✓ |
| SYJ204+1.016.p | 1.64 s ? memory | 53 µs ✓ | 18.3 ms ✓ † | 18 µs unknown | 809.6 ms unknown † | 422 µs ✓ † | 96 µs ✓ | 86 µs ✓ | 172 µs ✓ | 437 µs ✓ | 112 µs ✓ | 105 µs ✓ | 183 µs ✓ |
| SYJ204+1.017.p | 1.72 s ? memory | 57 µs ✓ | 20.4 ms ✓ † | 15 µs unknown | 204.2 ms ? memory | 842 µs ✓ | 106 µs ✓ | 98 µs ✓ | 171 µs ✓ | 790 µs ✓ | 110 µs ✓ | 98 µs ✓ | 185 µs ✓ |
| SYJ204+1.018.p | 1.84 s ? memory | 56 µs ✓ | 17.5 ms ✓ | 17 µs unknown | 202.6 ms ? memory † | 877 µs ✓ | 101 µs ✓ | 93 µs ✓ | 185 µs ✓ | 857 µs ✓ | 93 µs ✓ | 96 µs ✓ | 166 µs ✓ |
| SYJ204+1.019.p | 2.23 s ? memory † | 55 µs ✓ | 18.5 ms ✓ | 17 µs unknown | 200.5 ms ? memory † | 870 µs ✓ | 117 µs ✓ | 91 µs ✓ | 175 µs ✓ | 1.2 ms ✓ | 116 µs ✓ | 105 µs ✓ | 201 µs ✓ |
| SYJ204+1.020.p | 2.02 s ? memory | 69 µs ✓ | 18.5 ms ✓ | 19 µs unknown | 189.5 ms ? memory † | 924 µs ✓ | 114 µs ✓ | 98 µs ✓ | 196 µs ✓ | 1.0 ms ✓ | 120 µs ✓ | 92 µs ✓ | 187 µs ✓ |

## SYJ205

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ205+1.001.p | 70 µs ✓ | 51 µs ✓ | 188 µs ✓ | 19 µs ✓ | 105 µs ✓ | 168 µs ✓ | 64 µs ✓ | 71 µs ✓ | 139 µs ✓ | 184 µs ✓ | 69 µs ✓ | 83 µs ✓ | 126 µs ✓ |
| SYJ205+1.002.p | 94 µs ✓ | 50 µs ✓ | 284 µs ✓ | 24 µs ✓ | 127 µs ✓ | 214 µs ✓ | 85 µs ✓ | 97 µs ✓ | 185 µs ✓ | 440 µs ✓ | 85 µs ✓ | 95 µs ✓ | 167 µs ✓ |
| SYJ205+1.003.p | 94 µs ✓ | 56 µs ✓ | 491 µs ✓ | 54 µs ✓ | 198 µs ✓ | 386 µs ✓ | 119 µs ✓ | 93 µs ✓ | 190 µs ✓ | 319 µs ✓ | 113 µs ✓ | 99 µs ✓ | 182 µs ✓ |
| SYJ205+1.004.p | 133 µs ✓ | 66 µs ✓ | 1.0 ms ✓ | 13 µs unknown | 289 µs ✓ | 1.9 ms ✓ | 138 µs ✓ | 118 µs ✓ | 258 µs ✓ | 1.9 ms ✓ † | 152 µs ✓ | 109 µs ✓ | 235 µs ✓ |
| SYJ205+1.005.p | 212 µs ✓ | 76 µs ✓ | 4.1 ms ✓ † | 14 µs unknown | 398 µs ✓ † | 5.7 ms ✓ † | 182 µs ✓ | 137 µs ✓ | 302 µs ✓ | 8.3 ms ✓ † | 181 µs ✓ | 124 µs ✓ | 295 µs ✓ |
| SYJ205+1.006.p | 376 µs ✓ | 73 µs ✓ | 4.9 ms ✓ † | 16 µs unknown | 561 µs ✓ | 23.8 ms ✓ † | 217 µs ✓ | 135 µs ✓ | 332 µs ✓ | 25.7 ms ✓ † | 206 µs ✓ | 120 µs ✓ | 322 µs ✓ |
| SYJ205+1.007.p | 725 µs ✓ | 82 µs ✓ | 11.3 ms ✓ † | 24 µs unknown | 656 µs ✓ | 51.0 ms ✓ † | 272 µs ✓ | 136 µs ✓ | 370 µs ✓ | 50.7 ms ✓ † | 246 µs ✓ | 124 µs ✓ | 394 µs ✓ |
| SYJ205+1.008.p | 1.5 ms ✓ † | 84 µs ✓ | 25.2 ms ✓ † | 17 µs unknown | 2.5 ms ✓ † | 129.4 ms ✓ † | 286 µs ✓ | 142 µs ✓ | 451 µs ✓ | 128.3 ms ✓ † | 324 µs ✓ | 133 µs ✓ | 418 µs ✓ |
| SYJ205+1.009.p | 3.6 ms ✓ † | 83 µs ✓ | 42.7 ms ✓ | 19 µs unknown | 1.2 ms ✓ | 139.0 ms ✓ † | 334 µs ✓ | 158 µs ✓ | 486 µs ✓ | 130.2 ms ✓ † | 338 µs ✓ | 145 µs ✓ | 462 µs ✓ |
| SYJ205+1.010.p | 6.2 ms ✓ † | 84 µs ✓ | 10.4 ms ✓ † | 16 µs unknown | 1.4 ms ✓ | 133.6 ms ✓ † | 396 µs ✓ | 150 µs ✓ | 574 µs ✓ | 131.8 ms ✓ † | 378 µs ✓ | 155 µs ✓ | 556 µs ✓ |
| SYJ205+1.011.p | 13.5 ms ✓ | 96 µs ✓ | 17.7 ms ✓ | 17 µs unknown | 1.8 ms ✓ | 139.7 ms ✓ † | 503 µs ✓ | 193 µs ✓ | 670 µs ✓ | 144.8 ms ✓ † | 500 µs ✓ | 181 µs ✓ | 709 µs ✓ |
| SYJ205+1.012.p | 29.2 ms ✓ † | 86 µs ✓ | 23.7 ms ✓ † | 21 µs unknown | 4.2 ms ✓ † | 147.6 ms ✓ † | 521 µs ✓ | 158 µs ✓ | 707 µs ✓ | 164.9 ms ✓ † | 870 µs ✓ | 182 µs ✓ | 774 µs ✓ |
| SYJ205+1.013.p | 62.5 ms ✓ † | 83 µs ✓ | 20.3 ms ✓ † | 18 µs unknown | 3.3 ms ✓ † | 159.2 ms ✓ † | 666 µs ✓ | 185 µs ✓ | 834 µs ✓ | 145.4 ms ✓ † | 609 µs ✓ | 185 µs ✓ | 898 µs ✓ † |
| SYJ205+1.014.p | 134.2 ms ✓ † | 94 µs ✓ | 19.1 ms ✓ | 18 µs unknown | 3.6 ms ✓ † | 150.8 ms ✓ † | 713 µs ✓ | 179 µs ✓ | 897 µs ✓ | 165.3 ms ✓ † | 715 µs ✓ | 199 µs ✓ | 1.0 ms ✓ |
| SYJ205+1.015.p | 348.1 ms ✓ † | 91 µs ✓ | 22.4 ms ✓ † | 16 µs unknown | 3.5 ms ✓ † | 157.6 ms ✓ † | 865 µs ✓ | 230 µs ✓ | 1.2 ms ✓ | 157.4 ms ✓ † | 871 µs ✓ | 216 µs ✓ | 1.2 ms ✓ |
| SYJ205+1.016.p | 635.3 ms ✓ | 113 µs ✓ | 20.8 ms ✓ † | 20 µs unknown | 5.6 ms ✓ † | 157.4 ms ✓ † | 989 µs ✓ | 236 µs ✓ | 3.4 ms ✓ † | 155.2 ms ✓ † | 909 µs ✓ | 237 µs ✓ | 1.3 ms ✓ † |
| SYJ205+1.017.p | 1.46 s ✓ † | 108 µs ✓ | 18.1 ms ✓ | 16 µs unknown | 4.9 ms ✓ | 233.0 ms ✓ † | 1.1 ms ✓ | 230 µs ✓ | 3.9 ms ✓ † | 161.3 ms ✓ † | 1.1 ms ✓ | 212 µs ✓ | 1.7 ms ✓ |
| SYJ205+1.018.p | 1.79 s ? memory † | 116 µs ✓ | 21.2 ms ✓ † | 21 µs unknown | 6.2 ms ✓ † | 158.3 ms ✓ † | 1.2 ms ✓ | 237 µs ✓ | 1.8 ms ✓ † | 166.2 ms ✓ † | 1.2 ms ✓ | 239 µs ✓ | 1.7 ms ✓ |
| SYJ205+1.019.p | 1.75 s ? memory | 116 µs ✓ | 18.6 ms ✓ † | 20 µs unknown | 6.9 ms ✓ | 166.6 ms ✓ † | 1.2 ms ✓ † | 242 µs ✓ | 1.7 ms ✓ † | 160.1 ms ✓ † | 3.2 ms ✓ † | 235 µs ✓ | 1.8 ms ✓ |
| SYJ205+1.020.p | 2.18 s ? memory † | 130 µs ✓ | 21.5 ms ✓ † | 20 µs unknown | 8.0 ms ✓ † | 174.1 ms ✓ † | 1.5 ms ✓ † | 259 µs ✓ | 2.0 ms ✓ † | 168.9 ms ✓ † | 1.4 ms ✓ | 275 µs ✓ | 4.0 ms ✓ † |

## SYJ206

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ206+1.001.p | 65 µs ✓ | 40 µs ✓ | 158 µs ✓ | 22 µs ✓ | 55 µs ✓ | 69 µs ✓ | 43 µs ✓ | 59 µs ✓ | 81 µs ✓ | 63 µs ✓ | 40 µs ✓ | 51 µs ✓ | 74 µs ✓ |
| SYJ206+1.002.p | 85 µs ✓ | 45 µs ✓ | 234 µs ✓ | 22 µs ✓ | 97 µs ✓ | 140 µs ✓ | 46 µs ✓ | 69 µs ✓ | 103 µs ✓ | 151 µs ✓ | 41 µs ✓ | 61 µs ✓ | 84 µs ✓ |
| SYJ206+1.003.p | 160 µs ✓ | 56 µs ✓ | 906 µs ✓ | 23 µs ✓ | 277 µs ✓ | 165 µs ✓ | 73 µs ✓ | 142 µs ✓ | 214 µs ✓ | 201 µs ✓ | 79 µs ✓ | 148 µs ✓ | 212 µs ✓ |
| SYJ206+1.004.p | 4.7 ms ✓ † | 81 µs ✓ | 35.1 ms ✓ † | 24 µs ✓ | 1.2 ms ✓ † | 1.3 ms ✓ | 157 µs ✓ | 419 µs ✓ † | 578 µs ✓ | 493 µs ✓ | 177 µs ✓ | 444 µs ✓ | 618 µs ✓ |
| SYJ206+1.005.p | 1.04 s ✓ † | 106 µs ✓ | 26.1 ms ✓ † | 34 µs ✓ | 7.2 ms ✓ † | 5.4 ms ✓ † | 340 µs ✓ | 1.0 ms ✓ | 2.2 ms ✓ † | 6.2 ms ✓ † | 347 µs ✓ | 661 µs ✓ | 1.0 ms ✓ |
| SYJ206+1.006.p | 2.36 s ? memory † | 116 µs ✓ | 20.7 ms ✓ | 24 µs ✓ | 31.2 ms ✓ † | 44.8 ms ✓ † | 687 µs ✓ | 3.7 ms ✓ † | 3.8 ms ✓ † | 42.6 ms ✓ † | 705 µs ✓ | 4.2 ms ✓ † | 2.1 ms ✓ † |
| SYJ206+1.007.p | > 2 s | 148 µs ✓ | 19.3 ms ✓ † | 28 µs ✓ | 96.1 ms unknown † | 619.8 ms ✓ † | 3.3 ms ✓ † | 5.6 ms ✓ † | 8.9 ms ✓ † | 609.4 ms ✓ † | 1.4 ms ✓ | 4.6 ms ✓ | 6.5 ms ✓ |
| SYJ206+1.008.p | 1.63 s ? memory | 186 µs ✓ | 13.6 ms ✓ | 34 µs ✓ | 606.8 ms unknown | > 2 s | 4.3 ms ✓ † | 10.0 ms ✓ † | 10.9 ms ✓ † | > 2 s | 4.4 ms ✓ † | 10.0 ms ✓ † | 12.5 ms ✓ † |
| SYJ206+1.009.p | 1.81 s ? memory | 220 µs ✓ | 9.1 ms ✓ | 52 µs ✓ | 423.1 ms ? memory | > 2 s | 6.5 ms ✓ † | 9.0 ms ✓ † | 16.7 ms ✓ † | > 2 s | 8.7 ms ✓ † | 15.3 ms ✓ † | 24.4 ms ✓ † |
| SYJ206+1.010.p | 2.01 s ? memory † | 254 µs ✓ | 6.5 ms ✓ | 76 µs ✓ | 385.1 ms ? memory † | > 2 s | 14.1 ms ✓ | 30.5 ms ✓ † | 39.7 ms ✓ | > 2 s | 14.8 ms ✓ | 42.7 ms ✓ | 59.6 ms ✓ † |
| SYJ206+1.011.p | > 2 s | 375 µs ✓ | 5.7 ms ✓ | 16 µs unknown | 343.2 ms ? memory † | > 2 s | 35.1 ms ✓ † | 43.2 ms ✓ † | 56.2 ms ✓ | > 2 s | 44.8 ms ✓ † | 49.7 ms ✓ † | 65.1 ms ✓ † |
| SYJ206+1.012.p | 2.28 s ? memory | 321 µs ✓ | 7.2 ms ✓ † | 19 µs unknown | 321.7 ms ? memory | > 2 s | 72.8 ms ✓ | 133.6 ms ✓ † | 156.0 ms ✓ † | > 2 s | 72.1 ms ✓ † | 140.6 ms ✓ † | 152.1 ms ✓ |
| SYJ206+1.013.p | > 2 s | 346 µs ✓ | 17.9 ms ✓ † | 20 µs unknown | 305.2 ms ? memory † | > 2 s | 155.7 ms ✓ † | 302.0 ms ✓ † | 309.7 ms ✓ | > 2 s | 163.0 ms ✓ † | 245.6 ms ✓ † | 269.9 ms ✓ † |
| SYJ206+1.014.p | > 2 s | 541 µs ✓ | 26.1 ms ✓ | 19 µs unknown | 279.0 ms ? memory † | > 2 s | 342.4 ms ✓ † | 229.5 ms ✓ † | 240.5 ms ✓ | > 2 s | 336.0 ms ✓ | 577.7 ms ✓ | 593.8 ms ✓ † |
| SYJ206+1.015.p | > 2 s | 480 µs ✓ | 49.4 ms ✓ † | 20 µs unknown | 277.0 ms ? memory † | > 2 s | 738.4 ms ✓ | 1.94 s ✓ | 1.97 s ✓ | > 2 s | 757.2 ms ✓ | 1.14 s ✓ | 1.16 s ✓ |
| SYJ206+1.016.p | > 2 s | 506 µs ✓ | 111.7 ms ✓ † | 26 µs unknown | 292.2 ms ? memory † | > 2 s | 1.66 s ✓ | > 2 s | > 2 s | > 2 s | 1.68 s ✓ † | > 2 s | > 2 s |
| SYJ206+1.017.p | > 2 s | 622 µs ✓ | 692 µs ✓ | 19 µs unknown | 262.4 ms ? memory † | > 2 s | 2.47 s ? memory † | > 2 s | > 2 s | > 2 s | 1.75 s ? memory † | > 2 s | > 2 s |
| SYJ206+1.018.p | > 2 s | 526 µs ✓ | 611 µs ✓ | 13 µs unknown | 234.7 ms ? memory | > 2 s | > 2 s | > 2 s | > 2 s | > 2 s | 2.32 s ? memory † | > 2 s | > 2 s |
| SYJ206+1.019.p | > 2 s | 573 µs ✓ | 664 µs ✓ | 17 µs unknown | 239.8 ms ? memory | > 2 s | > 2 s | > 2 s | > 2 s | > 2 s | > 2 s | > 2 s | > 2 s |
| SYJ206+1.020.p | > 2 s | 544 µs ✓ | 607 µs ✓ | 17 µs unknown | 211.3 ms ? memory | 997.0 ms ? memory † | 2.36 s ? memory | > 2 s | > 2 s | 1.00 s ? memory | 2.35 s ? memory | > 2 s | > 2 s |

## SYJ207

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ207+1.001.p | 70 µs ✓ | 41 µs ✓ | 231 µs ✓ | 19 µs ✓ | 48 µs ✓ | 153 µs ✗ | 65 µs ✗ | 64 µs ✗ | 69 µs ✗ | 143 µs ✗ | 70 µs ✗ | 71 µs ✗ | 71 µs ✗ |
| SYJ207+1.002.p | 304 µs ✓ | 47 µs ✓ | 2.5 ms ✓ † | 26 µs ✓ | 49 µs ✓ | 6.0 ms ✗ † | 329 µs ✗ | 80 µs ✗ | 84 µs ✗ | 6.0 ms ✗ † | 314 µs ✗ | 79 µs ✗ | 90 µs ✗ |
| SYJ207+1.003.p | 4.2 ms ✓ † | 52 µs ✓ | 7.0 ms ✓ | 26 µs ✓ | 50 µs ✓ | 526.8 ms ✗ † | 5.6 ms ✗ † | 95 µs ✗ | 95 µs ✗ | 525.0 ms ✗ † | 2.7 ms ✗ † | 86 µs ✗ | 80 µs ✗ |
| SYJ207+1.004.p | 70.7 ms ✓ † | 58 µs ✓ | 23.9 ms ✓ † | 80 µs ✓ | 64 µs ✓ | > 2 s | 37.1 ms ✗ | 108 µs ✗ | 91 µs ✗ | > 2 s | 44.0 ms ✗ † | 94 µs ✗ | 94 µs ✗ |
| SYJ207+1.005.p | 1.11 s ✓ | 65 µs ✓ | 21.4 ms ✓ | 16 µs unknown | 59 µs ✓ | > 2 s | 693.7 ms ✗ | 116 µs ✗ | 113 µs ✗ | > 2 s | 707.3 ms ✗ | 110 µs ✗ | 110 µs ✗ |
| SYJ207+1.006.p | 2.07 s ? memory † | 56 µs ✓ | 20.1 ms ✓ | 18 µs unknown | 52 µs ✓ | > 2 s | > 2 s | 128 µs ✗ | 132 µs ✗ | > 2 s | > 2 s | 129 µs ✗ | 132 µs ✗ |
| SYJ207+1.007.p | > 2 s | 66 µs ✓ | 21.1 ms ✓ | 13 µs unknown | 52 µs ✓ | > 2 s | > 2 s | 163 µs ✗ | 143 µs ✗ | > 2 s | > 2 s | 143 µs ✗ | 144 µs ✗ |
| SYJ207+1.008.p | 1.17 s ? memory | 71 µs ✓ | 19.9 ms ✓ | 14 µs unknown | 60 µs ✓ | > 2 s | > 2 s | 164 µs ✗ | 163 µs ✗ | > 2 s | > 2 s | 176 µs ✗ | 167 µs ✗ |
| SYJ207+1.009.p | 1.30 s ? memory | 84 µs ✓ | 20.3 ms ✓ | 17 µs unknown | 70 µs ✓ | > 2 s | > 2 s | 166 µs ✗ | 175 µs ✗ | > 2 s | > 2 s | 169 µs ✗ | 172 µs ✗ |
| SYJ207+1.010.p | 1.43 s ? memory | 82 µs ✓ | 21.6 ms ✓ † | 17 µs unknown | 73 µs ✓ | > 2 s | > 2 s | 201 µs ✗ | 199 µs ✗ | > 2 s | > 2 s | 209 µs ✗ | 199 µs ✗ |
| SYJ207+1.011.p | 1.69 s ? memory | 89 µs ✓ | 25.5 ms ✓ † | 19 µs unknown | 73 µs ✓ | > 2 s | > 2 s | 209 µs ✗ | 216 µs ✗ | > 2 s | > 2 s | 200 µs ✗ | 203 µs ✗ |
| SYJ207+1.012.p | 1.75 s ? memory † | 89 µs ✓ | 21.1 ms ✓ | 22 µs unknown | 76 µs ✓ | > 2 s | > 2 s | 233 µs ✗ | 222 µs ✗ | > 2 s | > 2 s | 232 µs ✗ | 232 µs ✗ |
| SYJ207+1.013.p | 1.88 s ? memory | 82 µs ✓ | 21.8 ms ✓ † | 18 µs unknown | 77 µs ✓ | > 2 s | > 2 s | 254 µs ✗ | 242 µs ✗ | > 2 s | > 2 s | 284 µs ✗ | 262 µs ✗ |
| SYJ207+1.014.p | > 2 s | 96 µs ✓ | 28.5 ms ✓ † | 18 µs unknown | 91 µs ✓ | > 2 s | > 2 s | 305 µs ✗ | 313 µs ✗ | > 2 s | > 2 s | 281 µs ✗ | 280 µs ✗ |
| SYJ207+1.015.p | > 2 s | 101 µs ✓ | 25.5 ms ✓ † | 21 µs unknown | 94 µs ✓ | > 2 s | > 2 s | 323 µs ✗ | 322 µs ✗ | > 2 s | > 2 s | 329 µs ✗ | 330 µs ✗ |
| SYJ207+1.016.p | 1.10 s ? memory † | 112 µs ✓ | 23.9 ms ✓ † | 20 µs unknown | 94 µs ✓ | > 2 s | > 2 s | 362 µs ✗ | 356 µs ✗ | > 2 s | > 2 s | 350 µs ✗ | 358 µs ✗ |
| SYJ207+1.017.p | 1.17 s ? memory | 112 µs ✓ | 19.4 ms ✓ † | 18 µs unknown | 74 µs ✓ | > 2 s | > 2 s | 374 µs ✗ | 374 µs ✗ | > 2 s | > 2 s | 407 µs ✗ | 413 µs ✗ |
| SYJ207+1.018.p | 1.22 s ? memory | 114 µs ✓ | 19.6 ms ✓ | 18 µs unknown | 89 µs ✓ | > 2 s | > 2 s | 384 µs ✗ | 400 µs ✗ | > 2 s | > 2 s | 403 µs ✗ | 428 µs ✗ |
| SYJ207+1.019.p | 1.29 s ? memory | 132 µs ✓ | 19.7 ms ✓ † | 22 µs unknown | 117 µs ✓ | > 2 s | > 2 s | 411 µs ✗ | 403 µs ✗ | > 2 s | > 2 s | 446 µs ✗ | 451 µs ✗ |
| SYJ207+1.020.p | 1.35 s ? memory | 136 µs ✓ | 20.8 ms ✓ † | 23 µs unknown | 115 µs ✓ | > 2 s | > 2 s | 480 µs ✗ | 489 µs ✗ | > 2 s | > 2 s | 445 µs ✗ | 436 µs ✗ |

## SYJ208

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ208+1.001.p | 63 µs ✓ | 43 µs ✓ | 138 µs ✓ | 23 µs ✓ | 55 µs ✓ | 97 µs ✗ | 33 µs ✗ | 40 µs ✗ | 38 µs ✗ | 180 µs ✗ | 30 µs ✗ | 39 µs ✗ | 42 µs ✗ |
| SYJ208+1.002.p | 336 µs ✓ | 54 µs ✓ | 4.8 ms ✓ † | 24 µs ✓ † | 404 µs ✓ | 1.4 ms ✗ | 47 µs ✗ | 55 µs ✗ | 54 µs ✗ | 2.5 ms ✗ | 49 µs ✗ | 54 µs ✗ | 53 µs ✗ |
| SYJ208+1.003.p | 2.25 s ? memory | 80 µs ✓ | 20.3 ms ✓ † | 17 µs unknown | 282.1 ms unknown † | 400.5 ms ✗ † | 161 µs ✗ | 113 µs ✗ | 113 µs ✗ † | 557.0 ms ✗ † | 138 µs ✗ | 79 µs ✗ | 82 µs ✗ |
| SYJ208+1.004.p | 1.74 s ? memory | 222 µs ✓ | 22.6 ms ✓ † | 20 µs unknown | 156.0 ms ? memory † | > 2 s | 666 µs ✗ | 101 µs ✗ | 100 µs ✗ | 2.00 s ✗ † | 604 µs ✗ | 95 µs ✗ | 93 µs ✗ |
| SYJ208+1.005.p | 1.55 s ? memory † | 995 µs ✓ | 32.6 ms ✓ † | 18 µs unknown | 86.0 ms ? memory † | > 2 s | 10.7 ms ✗ † | 150 µs ✗ | 143 µs ✗ | 2.01 s ✗ † | 7.5 ms ✗ | 152 µs ✗ | 158 µs ✗ |
| SYJ208+1.006.p | 1.21 s ? memory | 2.8 ms ✓ † | 54.0 ms ✓ † | 17 µs unknown | 35.3 ms ? memory | > 2 s | 405.0 ms ✗ | 180 µs ✗ | 176 µs ✗ | 2.04 s ✗ | 353.1 ms ✗ | 182 µs ✗ | 179 µs ✗ |
| SYJ208+1.007.p | 2.05 s ? memory † | 9.0 ms ✓ † | 215.5 ms ✓ † | 22 µs unknown | 23.2 ms ? memory † | > 2 s | > 2 s | 257 µs ✗ | 255 µs ✗ | > 2 s | > 2 s | 242 µs ✗ | 242 µs ✗ |
| SYJ208+1.008.p | 1.29 s ? memory | 44.7 ms ✓ | 237.5 ms ✓ | 17 µs unknown | 16.3 ms ? memory | > 2 s | 2.31 s ? memory | 383 µs ✗ | 372 µs ✗ | > 2 s | 2.27 s ? memory | 386 µs ✗ | 389 µs ✗ |
| SYJ208+1.009.p | 1.88 s ? memory | 222.3 ms ✓ † | 413.0 ms ✓ † | 23 µs unknown | 13.4 ms ? memory † | > 2 s | 2.27 s ? memory | 456 µs ✗ | 476 µs ✗ | > 2 s | 2.41 s ? memory | 496 µs ✗ | 507 µs ✗ |
| SYJ208+1.010.p | 1.25 s ? memory † | 1.62 s ✓ | 1.82 s ✓ | 33 µs unknown | 13.2 ms ? memory † | 119.3 ms ? depth | 2.15 s ? memory | 678 µs ✗ | 725 µs ✗ | 120.8 ms ? depth † | 2.21 s ? memory | 671 µs ✗ | 679 µs ✗ |
| SYJ208+1.011.p | 1.58 s ? memory | > 2 s | > 2 s | 21 µs unknown | 8.6 ms ? memory | 125.9 ms ? depth | 2.32 s ? memory † | 920 µs ✗ † | 3.0 ms ✗ † | 124.8 ms ? depth † | 2.12 s ? memory | 845 µs ✗ | 831 µs ✗ |
| SYJ208+1.012.p | > 2 s | > 2 s | > 2 s | 18 µs unknown | 8.6 ms ? memory | 118.6 ms ? depth | 2.09 s ? memory | 1.1 ms ✗ | 1.2 ms ✗ | 114.8 ms ? depth † | 2.03 s ? memory | 1.2 ms ✗ | 1.2 ms ✗ |
| SYJ208+1.013.p | 1.37 s ? memory | > 2 s | > 2 s | 16 µs unknown | 10.1 ms ? memory | 109.9 ms ? depth | 2.06 s ? memory | 1.4 ms ✗ | 1.4 ms ✗ | 110.2 ms ? depth † | 2.07 s ? memory | 1.5 ms ✗ | 1.5 ms ✗ |
| SYJ208+1.014.p | 1.60 s ? memory | > 2 s | > 2 s | 18 µs unknown | 18.9 ms ? memory † | 107.1 ms ? depth | 1.93 s ? memory | 1.9 ms ✗ | 1.9 ms ✗ | 110.0 ms ? depth † | 1.91 s ? memory | 1.9 ms ✗ | 1.9 ms ✗ |
| SYJ208+1.015.p | > 2 s | > 2 s | > 2 s | 20 µs unknown | 22.6 ms ? memory † | 106.3 ms ? depth | 1.95 s ? memory | 2.3 ms ✗ | 2.2 ms ✗ | 105.0 ms ? depth | 1.88 s ? memory | 2.4 ms ✗ † | 2.5 ms ✗ |
| SYJ208+1.016.p | 137.3 ms ? depth † | > 2 s | > 2 s | 20 µs unknown | 23.5 ms ? memory † | 104.6 ms ? depth | 1.96 s ? memory | 2.9 ms ✗ | 3.0 ms ✗ | 103.5 ms ? depth | 1.90 s ? memory | 2.9 ms ✗ | 2.9 ms ✗ |
| SYJ208+1.017.p | 127.3 ms ? depth | > 2 s | > 2 s | 19 µs unknown | 38.0 ms ? memory † | 98.7 ms ? depth | 1.92 s ? memory | 3.5 ms ✗ | 3.6 ms ✗ | 104.4 ms ? depth | 1.93 s ? memory | 3.8 ms ✗ | 3.9 ms ✗ |
| SYJ208+1.018.p | 127.3 ms ? depth † | > 2 s | > 2 s | 39 µs unknown † | 45.8 ms ? memory | 102.9 ms ? depth | 2.07 s ? memory | 4.5 ms ✗ | 4.6 ms ✗ † | 107.4 ms ? depth | 2.07 s ? memory | 4.6 ms ✗ | 4.7 ms ✗ |
| SYJ208+1.019.p | 128.0 ms ? depth | > 2 s | > 2 s | 25 µs unknown | 63.9 ms ? memory † | 105.6 ms ? depth † | 2.08 s ? memory | 7.2 ms ✗ † | 9.4 ms ✗ † | 107.5 ms ? depth † | 1.93 s ? memory | 5.4 ms ✗ | 5.5 ms ✗ |
| SYJ208+1.020.p | 126.6 ms ? depth | > 2 s | > 2 s | 21 µs unknown | 87.9 ms ? memory † | 108.7 ms ? depth | 1.92 s ? memory | 6.5 ms ✗ | 6.8 ms ✗ † | 112.1 ms ? depth † | 1.96 s ? memory | 6.7 ms ✗ | 7.0 ms ✗ |

## SYJ209

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ209+1.001.p | 68 µs ✓ | 41 µs ✓ | 148 µs ✓ | 18 µs ✓ | 66 µs ✓ | 101 µs ✗ | 35 µs ✗ | 60 µs ✗ | 59 µs ✗ | 205 µs ✗ | 41 µs ✗ | 52 µs ✗ | 61 µs ✗ |
| SYJ209+1.002.p | 70 µs ✓ | 45 µs ✓ | 185 µs ✓ | 21 µs ✓ | 80 µs ✓ | 194 µs ✗ | 57 µs ✗ | 73 µs ✗ | 67 µs ✗ | 255 µs ✗ | 39 µs ✗ | 63 µs ✗ | 62 µs ✗ |
| SYJ209+1.003.p | 70 µs ✓ | 55 µs ✓ | 197 µs ✓ | 21 µs ✓ | 95 µs ✓ | 438 µs ✗ | 49 µs ✗ | 71 µs ✗ | 73 µs ✗ | 573 µs ✗ | 48 µs ✗ | 76 µs ✗ | 86 µs ✗ |
| SYJ209+1.004.p | 70 µs ✓ | 44 µs ✓ | 237 µs ✓ | 21 µs ✓ | 90 µs ✓ | 1.5 ms ✗ | 58 µs ✗ | 77 µs ✗ | 75 µs ✗ | 2.7 ms ✗ | 50 µs ✗ | 79 µs ✗ | 80 µs ✗ |
| SYJ209+1.005.p | 79 µs ✓ | 60 µs ✓ | 224 µs ✓ | 22 µs ✓ | 113 µs ✓ | 6.3 ms ✗ | 59 µs ✗ | 70 µs ✗ | 66 µs ✗ | 12.3 ms ✗ † | 64 µs ✗ | 83 µs ✗ | 77 µs ✗ |
| SYJ209+1.006.p | 61 µs ✓ | 47 µs ✓ | 251 µs ✓ | 31 µs ✓ | 149 µs ✓ | 25.0 ms ✗ | 68 µs ✗ | 78 µs ✗ | 74 µs ✗ | 38.3 ms ✗ † | 52 µs ✗ | 75 µs ✗ | 71 µs ✗ |
| SYJ209+1.007.p | 79 µs ✓ | 51 µs ✓ | 242 µs ✓ | 41 µs ✓ | 149 µs ✓ | 102.4 ms ✗ | 76 µs ✗ | 80 µs ✗ | 81 µs ✗ | 126.0 ms ✗ † | 64 µs ✗ | 75 µs ✗ | 80 µs ✗ |
| SYJ209+1.008.p | 72 µs ✓ | 59 µs ✓ | 310 µs ✓ | 74 µs ✓ | 187 µs ✓ | 121.5 ms ✗ | 87 µs ✗ | 88 µs ✗ | 97 µs ✗ | 131.2 ms ✗ † | 87 µs ✗ | 99 µs ✗ | 99 µs ✗ |
| SYJ209+1.009.p | 76 µs ✓ | 57 µs ✓ | 334 µs ✓ | 140 µs ✓ | 238 µs ✓ | 132.2 ms ✗ † | 113 µs ✗ | 108 µs ✗ | 105 µs ✗ | 139.8 ms ✗ † | 86 µs ✗ | 99 µs ✗ | 104 µs ✗ |
| SYJ209+1.010.p | 84 µs ✓ | 64 µs ✓ | 382 µs ✓ | 16 µs unknown | 266 µs ✓ | 133.8 ms ✗ † | 132 µs ✗ | 99 µs ✗ | 118 µs ✗ | 144.5 ms ✗ † | 103 µs ✗ | 105 µs ✗ | 104 µs ✗ |
| SYJ209+1.011.p | 72 µs ✓ | 56 µs ✓ | 399 µs ✓ | 14 µs unknown | 303 µs ✓ | 140.6 ms ✗ | 118 µs ✗ | 106 µs ✗ | 100 µs ✗ | 159.9 ms ✗ † | 117 µs ✗ | 109 µs ✗ | 113 µs ✗ |
| SYJ209+1.012.p | 86 µs ✓ | 68 µs ✓ | 516 µs ✓ | 19 µs unknown | 351 µs ✓ | 152.0 ms ✗ † | 157 µs ✗ | 113 µs ✗ | 113 µs ✗ | 165.2 ms ✗ † | 127 µs ✗ | 117 µs ✗ | 112 µs ✗ |
| SYJ209+1.013.p | 92 µs ✓ | 69 µs ✓ | 548 µs ✓ | 15 µs unknown | 387 µs ✓ | 157.5 ms ✗ | 146 µs ✗ | 120 µs ✗ | 124 µs ✗ | 164.2 ms ✗ † | 133 µs ✗ | 116 µs ✗ | 122 µs ✗ |
| SYJ209+1.014.p | 91 µs ✓ | 71 µs ✓ | 662 µs ✓ | 16 µs unknown | 458 µs ✓ | 139.2 ms ✗ | 157 µs ✗ | 119 µs ✗ | 123 µs ✗ | 139.7 ms ✗ † | 140 µs ✗ | 122 µs ✗ | 117 µs ✗ |
| SYJ209+1.015.p | 116 µs ✓ | 69 µs ✓ | 654 µs ✓ | 15 µs unknown | 488 µs ✓ | 137.9 ms ✗ | 189 µs ✗ | 122 µs ✗ | 126 µs ✗ | 143.2 ms ✗ † | 175 µs ✗ | 128 µs ✗ | 131 µs ✗ |
| SYJ209+1.016.p | 96 µs ✓ | 77 µs ✓ | 748 µs ✓ | 16 µs unknown | 620 µs ✓ | 138.6 ms ✗ | 212 µs ✗ | 140 µs ✗ | 141 µs ✗ | 150.9 ms ✗ † | 201 µs ✗ | 140 µs ✗ | 140 µs ✗ |
| SYJ209+1.017.p | 133 µs ✓ | 83 µs ✓ | 988 µs ✓ | 21 µs unknown | 708 µs ✓ | 141.3 ms ✗ | 241 µs ✗ | 152 µs ✗ | 151 µs ✗ | 154.6 ms ✗ † | 214 µs ✗ | 161 µs ✗ | 147 µs ✗ |
| SYJ209+1.018.p | 122 µs ✓ | 83 µs ✓ | 1.0 ms ✓ | 19 µs unknown | 767 µs ✓ | 142.4 ms ✗ | 273 µs ✗ | 152 µs ✗ | 157 µs ✗ | 156.7 ms ✗ † | 242 µs ✗ | 160 µs ✗ | 159 µs ✗ |
| SYJ209+1.019.p | 132 µs ✓ | 96 µs ✓ | 1.2 ms ✓ | 16 µs unknown | 874 µs ✓ | 146.4 ms ✗ | 308 µs ✗ | 165 µs ✗ | 164 µs ✗ | 158.5 ms ✗ † | 273 µs ✗ | 162 µs ✗ | 170 µs ✗ |
| SYJ209+1.020.p | 136 µs ✓ | 92 µs ✓ | 1.2 ms ✓ † | 16 µs unknown | 933 µs ✓ | 149.8 ms ✗ | 348 µs ✗ | 174 µs ✗ | 172 µs ✗ | 159.9 ms ✗ † | 315 µs ✗ | 183 µs ✗ | 177 µs ✗ |

## SYJ210

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ210+1.001.p | 50 µs ✓ | 35 µs ✓ | 126 µs ✓ | 20 µs ✓ | 50 µs ✓ | 114 µs ✗ | 22 µs ✗ | 40 µs ✗ | 35 µs ✗ | 115 µs ✗ | 20 µs ✗ | 34 µs ✗ | 35 µs ✗ |
| SYJ210+1.002.p | 74 µs ✓ | 38 µs ✓ | 169 µs ✓ | 19 µs ✓ | 74 µs ✓ | 130 µs ✗ | 22 µs ✗ | 42 µs ✗ | 38 µs ✗ | 132 µs ✗ | 18 µs ✗ | 36 µs ✗ | 40 µs ✗ |
| SYJ210+1.003.p | 71 µs ✓ | 44 µs ✓ | 196 µs ✓ | 18 µs ✓ | 85 µs ✓ | 151 µs ✗ | 24 µs ✗ | 41 µs ✗ | 38 µs ✗ | 140 µs ✗ | 20 µs ✗ | 40 µs ✗ | 40 µs ✗ |
| SYJ210+1.004.p | 94 µs ✓ | 46 µs ✓ | 421 µs ✓ | 23 µs ✓ | 162 µs ✓ | 157 µs ✗ | 26 µs ✗ | 41 µs ✗ | 39 µs ✗ | 163 µs ✗ | 19 µs ✗ | 41 µs ✗ | 39 µs ✗ |
| SYJ210+1.005.p | 168 µs ✓ | 44 µs ✓ | 1.2 ms ✓ | 23 µs ✓ | 307 µs ✓ | 175 µs ✗ | 28 µs ✗ | 49 µs ✗ | 51 µs ✗ | 200 µs ✗ | 24 µs ✗ | 47 µs ✗ | 46 µs ✗ |
| SYJ210+1.006.p | 334 µs ✓ | 45 µs ✓ | 3.3 ms ✓ | 28 µs ✓ | 618 µs ✓ | 192 µs ✗ | 28 µs ✗ | 47 µs ✗ | 44 µs ✗ | 198 µs ✗ | 19 µs ✗ | 47 µs ✗ | 45 µs ✗ |
| SYJ210+1.007.p | 885 µs ✓ | 53 µs ✓ | 10.6 ms ✓ | 38 µs ✓ | 1.4 ms ✓ | 240 µs ✗ | 32 µs ✗ | 45 µs ✗ | 45 µs ✗ | 225 µs ✗ | 20 µs ✗ | 46 µs ✗ | 42 µs ✗ |
| SYJ210+1.008.p | 2.8 ms ✓ † | 55 µs ✓ | 40.0 ms ✓ † | 58 µs ✓ | 3.1 ms ✓ | 258 µs ✗ | 31 µs ✗ | 43 µs ✗ | 42 µs ✗ | 268 µs ✗ | 18 µs ✗ | 43 µs ✗ | 44 µs ✗ |
| SYJ210+1.009.p | 9.3 ms ✓ | 56 µs ✓ | 17.2 ms ✓ | 102 µs ✓ | 6.9 ms ✓ | 303 µs ✗ | 33 µs ✗ | 47 µs ✗ | 44 µs ✗ | 315 µs ✗ | 19 µs ✗ | 44 µs ✗ | 44 µs ✗ |
| SYJ210+1.010.p | 30.6 ms ✓ | 54 µs ✓ | 17.0 ms ✓ | 16 µs unknown | 16.1 ms ✓ | 393 µs ✗ | 32 µs ✗ | 48 µs ✗ | 47 µs ✗ | 356 µs ✗ | 18 µs ✗ | 49 µs ✗ | 46 µs ✗ |
| SYJ210+1.011.p | 98.1 ms ✓ † | 54 µs ✓ | 17.0 ms ✓ | 16 µs unknown | 35.4 ms ✓ | 407 µs ✗ | 34 µs ✗ | 47 µs ✗ | 47 µs ✗ | 395 µs ✗ | 19 µs ✗ | 48 µs ✗ | 48 µs ✗ |
| SYJ210+1.012.p | 343.7 ms ✓ | 57 µs ✓ | 20.8 ms ✓ † | 16 µs unknown | 79.3 ms ✓ † | 1.2 ms ✗ | 33 µs ✗ | 51 µs ✗ | 46 µs ✗ | 786 µs ✗ | 19 µs ✗ | 47 µs ✗ | 44 µs ✗ |
| SYJ210+1.013.p | 1.13 s ✓ | 64 µs ✓ | 21.4 ms ✓ † | 16 µs unknown | 90.2 ms unknown † | 1.2 ms ✗ | 34 µs ✗ | 47 µs ✗ | 48 µs ✗ | 839 µs ✗ | 21 µs ✗ | 47 µs ✗ | 49 µs ✗ |
| SYJ210+1.014.p | 2.05 s ? memory † | 55 µs ✓ | 18.3 ms ✓ | 17 µs unknown | 188.7 ms unknown † | 1.2 ms ✗ | 33 µs ✗ | 49 µs ✗ | 48 µs ✗ | 927 µs ✗ | 20 µs ✗ | 52 µs ✗ | 47 µs ✗ |
| SYJ210+1.015.p | 1.66 s ? memory | 55 µs ✓ | 18.3 ms ✓ | 17 µs unknown | 394.2 ms unknown | 1.9 ms ✗ | 40 µs ✗ | 51 µs ✗ | 49 µs ✗ | 1.3 ms ✗ | 22 µs ✗ | 47 µs ✗ | 49 µs ✗ |
| SYJ210+1.016.p | 1.73 s ? memory | 60 µs ✓ | 17.2 ms ✓ | 18 µs unknown | 854.5 ms unknown | 1.9 ms ✗ | 43 µs ✗ | 50 µs ✗ | 54 µs ✗ | 1.4 ms ✗ | 21 µs ✗ | 55 µs ✗ | 50 µs ✗ |
| SYJ210+1.017.p | 1.87 s ? memory | 58 µs ✓ | 17.7 ms ✓ | 19 µs unknown | 211.0 ms ? memory | 2.1 ms ✗ | 44 µs ✗ | 53 µs ✗ | 52 µs ✗ | 1.5 ms ✗ | 20 µs ✗ | 49 µs ✗ | 51 µs ✗ |
| SYJ210+1.018.p | 1.90 s ? memory | 60 µs ✓ | 20.9 ms ✓ † | 13 µs unknown | 210.7 ms ? memory † | 2.8 ms ✗ | 47 µs ✗ | 51 µs ✗ | 50 µs ✗ | 1.7 ms ✗ | 21 µs ✗ | 53 µs ✗ | 50 µs ✗ |
| SYJ210+1.019.p | 2.06 s ? memory † | 68 µs ✓ | 24.8 ms ✓ † | 30 µs unknown | 207.7 ms ? memory † | 3.6 ms ✗ | 47 µs ✗ | 50 µs ✗ | 50 µs ✗ | 2.0 ms ✗ | 25 µs ✗ | 51 µs ✗ | 50 µs ✗ |
| SYJ210+1.020.p | 2.09 s ? memory | 60 µs ✓ | 19.7 ms ✓ † | 16 µs unknown | 184.1 ms ? memory | 3.7 ms ✗ † | 50 µs ✗ | 51 µs ✗ | 50 µs ✗ | 2.2 ms ✗ | 20 µs ✗ | 56 µs ✗ | 51 µs ✗ |

## SYJ211

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ211+1.001.p | 48 µs ✓ | 30 µs ✓ | 128 µs ✓ | 17 µs ✓ | 67 µs ✓ | 514 µs ✗ | 39 µs ✗ | 48 µs ✗ | 45 µs ✗ | 354 µs ✗ | 33 µs ✗ | 51 µs ✗ | 50 µs ✗ |
| SYJ211+1.002.p | 56 µs ✓ | 44 µs ✓ | 189 µs ✓ | 21 µs ✓ | 75 µs ✓ | 41.1 ms ✗ † | 73 µs ✗ | 58 µs ✗ | 57 µs ✗ | 10.8 ms ✗ | 64 µs ✗ | 60 µs ✗ | 52 µs ✗ |
| SYJ211+1.003.p | 72 µs ✓ | 39 µs ✓ | 259 µs ✓ | 46 µs ✓ | 94 µs ✓ | 111.9 ms ✗ | 123 µs ✗ | 63 µs ✗ | 63 µs ✗ | 111.0 ms ✗ † | 112 µs ✗ | 64 µs ✗ | 64 µs ✗ |
| SYJ211+1.004.p | 84 µs ✓ | 48 µs ✓ | 535 µs ✓ | 14 µs unknown | 114 µs ✓ | 111.5 ms ✗ | 213 µs ✗ | 77 µs ✗ | 70 µs ✗ | 114.1 ms ✗ † | 185 µs ✗ | 67 µs ✗ | 69 µs ✗ |
| SYJ211+1.005.p | 117 µs ✓ | 47 µs ✓ | 883 µs ✓ | 14 µs unknown | 136 µs ✓ | 107.0 ms ✗ † | 355 µs ✗ | 72 µs ✗ | 82 µs ✗ | 110.7 ms ✗ † | 314 µs ✗ | 77 µs ✗ | 75 µs ✗ |
| SYJ211+1.006.p | 200 µs ✓ | 51 µs ✓ | 4.4 ms ✓ † | 13 µs unknown | 165 µs ✓ | 105.0 ms ✗ | 613 µs ✗ | 89 µs ✗ | 78 µs ✗ | 110.0 ms ✗ † | 518 µs ✗ | 83 µs ✗ | 83 µs ✗ |
| SYJ211+1.007.p | 365 µs ✓ † | 56 µs ✓ | 6.1 ms ✓ † | 13 µs unknown | 183 µs ✓ | 106.0 ms ✗ | 987 µs ✗ | 94 µs ✗ | 89 µs ✗ | 111.3 ms ✗ | 877 µs ✗ | 103 µs ✗ | 95 µs ✗ |
| SYJ211+1.008.p | 636 µs ✓ | 56 µs ✓ | 10.9 ms ✓ † | 13 µs unknown | 239 µs ✓ | 100.6 ms ✗ | 1.5 ms ✗ | 102 µs ✗ | 95 µs ✗ | 106.5 ms ✗ † | 1.5 ms ✗ | 106 µs ✗ | 102 µs ✗ |
| SYJ211+1.009.p | 1.4 ms ✓ † | 66 µs ✓ | 22.6 ms ✓ † | 15 µs unknown | 269 µs ✓ | 98.9 ms ✗ † | 2.3 ms ✗ | 111 µs ✗ | 110 µs ✗ | 108.0 ms ✗ † | 3.9 ms ✗ † | 130 µs ✗ | 124 µs ✗ |
| SYJ211+1.010.p | 2.7 ms ✓ | 62 µs ✓ | 47.3 ms ✓ † | 16 µs unknown | 290 µs ✓ | 103.4 ms ✗ † | 3.4 ms ✗ | 131 µs ✗ | 120 µs ✗ | 109.8 ms ✗ † | 3.3 ms ✗ | 136 µs ✗ | 134 µs ✗ |
| SYJ211+1.011.p | 5.9 ms ✓ † | 75 µs ✓ | 9.9 ms ✓ | 17 µs unknown | 335 µs ✓ | 99.7 ms ✗ † | 5.0 ms ✗ | 138 µs ✗ | 137 µs ✗ | 106.1 ms ✗ † | 4.5 ms ✗ | 152 µs ✗ | 137 µs ✗ |
| SYJ211+1.012.p | 12.7 ms ✓ | 67 µs ✓ | 17.8 ms ✓ † | 15 µs unknown | 346 µs ✓ | 98.9 ms ✗ † | 6.8 ms ✗ | 145 µs ✗ | 158 µs ✗ | 99.1 ms ✗ † | 6.3 ms ✗ † | 149 µs ✗ | 151 µs ✗ |
| SYJ211+1.013.p | 28.4 ms ✓ † | 79 µs ✓ | 17.9 ms ✓ | 18 µs unknown | 381 µs ✓ | 98.3 ms ✗ † | 9.5 ms ✗ | 153 µs ✗ | 145 µs ✗ | 102.0 ms ✗ † | 8.9 ms ✗ | 161 µs ✗ | 165 µs ✗ |
| SYJ211+1.014.p | 57.0 ms ✓ | 69 µs ✓ | 18.3 ms ✓ | 14 µs unknown | 456 µs ✓ | 98.4 ms ✗ † | 20.9 ms ✗ † | 165 µs ✗ | 169 µs ✗ | 99.8 ms ✗ † | 12.0 ms ✗ | 174 µs ✗ | 164 µs ✗ |
| SYJ211+1.015.p | 119.7 ms ✓ | 81 µs ✓ | 20.1 ms ✓ † | 14 µs unknown | 482 µs ✓ | 96.6 ms ✗ | 17.0 ms ✗ | 180 µs ✗ | 181 µs ✗ | 99.0 ms ✗ † | 16.4 ms ✗ | 177 µs ✗ | 172 µs ✗ |
| SYJ211+1.016.p | 247.9 ms ✓ | 68 µs ✓ | 17.2 ms ✓ | 14 µs unknown | 519 µs ✓ | 93.4 ms ✗ † | 22.8 ms ✗ | 182 µs ✗ | 190 µs ✗ | 96.0 ms ✗ † | 21.8 ms ✗ | 191 µs ✗ | 192 µs ✗ |
| SYJ211+1.017.p | 525.7 ms ✓ | 73 µs ✓ | 16.7 ms ✓ | 14 µs unknown | 591 µs ✓ | 89.7 ms ✗ | 31.6 ms ✗ | 216 µs ✗ | 210 µs ✗ | 94.3 ms ✗ † | 29.3 ms ✗ | 222 µs ✗ | 204 µs ✗ |
| SYJ211+1.018.p | 1.14 s ✓ | 75 µs ✓ | 17.2 ms ✓ | 13 µs unknown | 661 µs ✓ | 89.4 ms ✗ | 41.0 ms ✗ | 221 µs ✗ | 215 µs ✗ | 90.9 ms ✗ | 38.7 ms ✗ | 221 µs ✗ | 224 µs ✗ |
| SYJ211+1.019.p | 1.62 s ? memory | 84 µs ✓ | 18.4 ms ✓ | 22 µs unknown | 769 µs ✓ | 90.1 ms ✗ † | 53.2 ms ✗ | 244 µs ✗ | 239 µs ✗ | 96.5 ms ✗ † | 49.9 ms ✗ | 243 µs ✗ | 256 µs ✗ |
| SYJ211+1.020.p | 1.68 s ? memory | 96 µs ✓ | 17.8 ms ✓ | 16 µs unknown | 846 µs ✓ | 85.4 ms ✗ † | 68.1 ms ✗ † | 251 µs ✗ | 254 µs ✗ | 89.9 ms ✗ † | 73.3 ms ✗ † | 262 µs ✗ | 256 µs ✗ |

## SYJ212

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ212+1.001.p | 44 µs ✓ | 38 µs ✓ | 119 µs ✓ | 16 µs ✓ | 45 µs ✓ | 60 µs ✗ | 26 µs ✗ | 49 µs ✗ | 47 µs ✗ | 151 µs ✗ | 28 µs ✗ | 61 µs ✗ | 48 µs ✗ |
| SYJ212+1.002.p | 63 µs ✓ | 41 µs ✓ | 209 µs ✓ | 23 µs ✓ | 120 µs ✓ | 165 µs ✗ | 37 µs ✗ | 58 µs ✗ | 58 µs ✗ | 158 µs ✗ | 27 µs ✗ | 63 µs ✗ | 61 µs ✗ |
| SYJ212+1.003.p | 161 µs ✓ | 59 µs ✓ | 854 µs ✓ | 17 µs ✓ | 319 µs ✓ | 181 µs ✗ | 33 µs ✗ | 84 µs ✗ | 86 µs ✗ | 191 µs ✗ | 34 µs ✗ | 71 µs ✗ | 72 µs ✗ |
| SYJ212+1.004.p | 6.8 ms ✓ † | 82 µs ✓ | 30.7 ms ✓ † | 32 µs ✓ | 1.2 ms ✓ | 277 µs ✗ | 46 µs ✗ | 125 µs ✗ | 120 µs ✗ | 260 µs ✗ | 36 µs ✗ | 80 µs ✗ | 82 µs ✗ |
| SYJ212+1.005.p | 572.8 ms ✓ † | 91 µs ✓ | 19.8 ms ✓ † | 23 µs ✓ | 5.4 ms ✓ † | 409 µs ✗ | 45 µs ✗ | 280 µs ✗ | 287 µs ✗ | 420 µs ✗ | 45 µs ✗ | 95 µs ✗ | 100 µs ✗ |
| SYJ212+1.006.p | 2.07 s ? memory | 113 µs ✓ | 18.2 ms ✓ † | 23 µs ✓ | 31.2 ms ✓ † | 780 µs ✗ † | 66 µs ✗ | 827 µs ✗ † | 715 µs ✗ † | 709 µs ✗ † | 49 µs ✗ | 114 µs ✗ | 104 µs ✗ |
| SYJ212+1.007.p | 2.00 s ? memory | 130 µs ✓ | 14.3 ms ✓ | 23 µs ✓ | 86.1 ms unknown | 2.3 ms ✗ | 66 µs ✗ | 324 µs ✗ | 318 µs ✗ | 2.3 ms ✗ | 57 µs ✗ | 115 µs ✗ | 119 µs ✗ |
| SYJ212+1.008.p | 1.60 s ? memory † | 198 µs ✓ | 14.9 ms ✓ † | 32 µs ✓ | 561.2 ms unknown † | 4.6 ms ✗ | 84 µs ✗ | 261 µs ✗ | 264 µs ✗ | 4.3 ms ✗ | 59 µs ✗ | 135 µs ✗ | 130 µs ✗ |
| SYJ212+1.009.p | 1.66 s ? memory | 191 µs ✓ | 8.2 ms ✓ † | 42 µs ✓ | 398.2 ms ? memory | 9.4 ms ✗ | 80 µs ✗ | 296 µs ✗ | 267 µs ✗ | 8.3 ms ✗ | 64 µs ✗ | 140 µs ✗ | 139 µs ✗ |
| SYJ212+1.010.p | 1.80 s ? memory | 246 µs ✓ | 7.8 ms ✓ † | 77 µs ✓ | 353.9 ms ? memory † | 22.7 ms ✗ † | 97 µs ✗ | 284 µs ✗ | 289 µs ✗ | 19.3 ms ✗ | 69 µs ✗ | 147 µs ✗ | 142 µs ✗ |
| SYJ212+1.011.p | 1.99 s ? memory | 261 µs ✓ | 9.3 ms ✓ † | 13 µs unknown | 325.3 ms ? memory | 67.6 ms ✗ | 108 µs ✗ | 332 µs ✗ | 307 µs ✗ | 60.9 ms ✗ † | 69 µs ✗ | 152 µs ✗ | 156 µs ✗ |
| SYJ212+1.012.p | 2.13 s ? memory | 295 µs ✓ | 6.4 ms ✓ | 13 µs unknown | 305.5 ms ? memory | 248.9 ms ✗ † | 119 µs ✗ | 357 µs ✗ | 350 µs ✗ | 243.4 ms ✗ † | 106 µs ✗ | 192 µs ✗ | 207 µs ✗ |
| SYJ212+1.013.p | > 2 s | 338 µs ✓ | 11.0 ms ✓ | 15 µs unknown | 293.5 ms ? memory | 655.8 ms ✗ † | 163 µs ✗ | 378 µs ✗ | 417 µs ✗ | 669.3 ms ✗ † | 103 µs ✗ | 216 µs ✗ | 200 µs ✗ |
| SYJ212+1.014.p | > 2 s | 358 µs ✓ | 23.3 ms ✓ | 15 µs unknown | 275.4 ms ? memory | 1.62 s ✗ | 154 µs ✗ | 465 µs ✗ | 467 µs ✗ | 1.48 s ✗ | 102 µs ✗ | 226 µs ✗ | 224 µs ✗ |
| SYJ212+1.015.p | > 2 s | 549 µs ✓ | 45.1 ms ✓ | 15 µs unknown | 267.8 ms ? memory | > 2 s | 174 µs ✗ | 481 µs ✗ | 451 µs ✗ | 2.06 s ✗ | 105 µs ✗ | 211 µs ✗ | 212 µs ✗ |
| SYJ212+1.016.p | > 2 s | 479 µs ✓ | 88.3 ms ✓ | 14 µs unknown | 247.2 ms ? memory | > 2 s | 161 µs ✗ | 116.0 ms ✗ | 118.9 ms ✗ | 2.09 s ✗ | 108 µs ✗ | 233 µs ✗ | 235 µs ✗ |
| SYJ212+1.017.p | > 2 s | 469 µs ✓ | 502 µs ✓ | 14 µs unknown | 248.5 ms ? memory † | > 2 s | 192 µs ✗ | 426 µs ✗ | 438 µs ✗ | > 2 s | 122 µs ✗ | 255 µs ✗ | 245 µs ✗ |
| SYJ212+1.018.p | > 2 s | 447 µs ✓ | 501 µs ✓ | 19 µs unknown | 233.4 ms ? memory † | > 2 s | 187 µs ✗ | 460 µs ✗ | 462 µs ✗ | > 2 s | 126 µs ✗ | 270 µs ✗ | 254 µs ✗ |
| SYJ212+1.019.p | > 2 s | 638 µs ✓ | 680 µs ✓ | 12 µs unknown | 234.7 ms ? memory † | > 2 s | 220 µs ✗ | 478 µs ✗ | 488 µs ✗ | > 2 s | 129 µs ✗ | 276 µs ✗ | 277 µs ✗ |
| SYJ212+1.020.p | > 2 s | 630 µs ✓ | 671 µs ✓ | 12 µs unknown | 212.3 ms ? memory | 641.8 ms ? memory | 242 µs ✗ | 489 µs ✗ | 499 µs ✗ | 650.2 ms ? memory | 155 µs ✗ | 336 µs ✗ | 328 µs ✗ |

## Problems/SYN

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYN001+1.p | 44 µs ✓ | 31 µs ✓ | 121 µs ✓ | 23 µs ✓ | 65 µs ✓ | 63 µs ✗ | 30 µs ✗ | 53 µs ✗ | 45 µs ✗ | 124 µs ✗ | 22 µs ✗ | 41 µs ✗ | 41 µs ✗ |
| SYN040+1.p | 57 µs ✓ | 41 µs ✓ | 136 µs ✓ | 20 µs ✓ | 76 µs ✓ | 157 µs ✗ | 26 µs ✗ | 56 µs ✗ | 53 µs ✗ | 130 µs ✗ | 30 µs ✗ | 56 µs ✗ | 56 µs ✗ |
| SYN041+1.p | 54 µs ✓ | 34 µs ✓ | 155 µs ✓ | 23 µs ✓ | 54 µs ✓ | 65 µs ✓ | 37 µs ✓ | 57 µs ✓ | 83 µs ✓ | 121 µs ✗ | 28 µs ✗ | 54 µs ✗ | 42 µs ✗ |
| SYN044+1.p | 70 µs ✓ | 45 µs ✓ | 228 µs ✓ | 21 µs ✓ | 109 µs ✓ | 142 µs ✓ | 42 µs ✓ | 54 µs ✓ | 80 µs ✓ | 134 µs ✓ | 41 µs ✓ | 55 µs ✓ | 78 µs ✓ |
| SYN045+1.p | 59 µs ✓ | 60 µs ✓ | 182 µs ✓ | 26 µs ✓ | 97 µs ✓ | 96 µs ✓ | 44 µs ✓ | 59 µs ✓ | 93 µs ✓ | 98 µs ✓ | 45 µs ✓ | 60 µs ✓ | 93 µs ✓ |
| SYN046+1.p | 77 µs ✓ | 41 µs ✓ | 154 µs ✓ | 22 µs ✓ | 78 µs ✓ | 106 µs ✗ | 20 µs ✗ | 41 µs ✗ | 41 µs ✗ | 121 µs ✗ | 26 µs ✗ | 49 µs ✗ | 60 µs ✗ |
| SYN047+1.p | 70 µs ✓ | 47 µs ✓ | 206 µs ✓ | 23 µs ✓ | 98 µs ✓ | 119 µs ✗ | 28 µs ✗ | 91 µs ✗ | 73 µs ✗ | 155 µs ✗ | 25 µs ✗ | 60 µs ✗ | 56 µs ✗ |
| SYN387+1.p | 44 µs ✓ | 43 µs ✓ | 133 µs ✓ | 17 µs ✓ | 40 µs ✓ | 58 µs ✗ | 23 µs ✗ | 41 µs ✗ | 38 µs ✗ | 61 µs ✗ | 27 µs ✗ | 43 µs ✗ | 37 µs ✗ |
| SYN388+1.p | 53 µs ✓ | 42 µs ✓ | 108 µs ✓ | 17 µs ✓ | 57 µs ✓ | 63 µs ✗ | 28 µs ✗ | 45 µs ✗ | 48 µs ✗ | 63 µs ✗ | 24 µs ✗ | 35 µs ✗ | 38 µs ✗ |
| SYN389+1.p | 64 µs ✓ | 36 µs ✓ | 145 µs ✓ | 27 µs ✓ | 55 µs ✓ | 102 µs ✗ | 20 µs ✗ | 38 µs ✗ | 38 µs ✗ | 105 µs ✗ | 24 µs ✗ | 46 µs ✗ | 44 µs ✗ |
| SYN390+1.p | 53 µs ✓ | 29 µs ✓ | 109 µs ✓ | 19 µs ✓ | 64 µs ✓ | 45 µs ✓ | 24 µs ✓ | 34 µs ✓ | 49 µs ✓ | 45 µs ✓ | 27 µs ✓ | 38 µs ✓ | 51 µs ✓ |
| SYN391+1.p | 63 µs ✓ | 37 µs ✓ | 147 µs ✓ | 16 µs ✓ | 73 µs ✓ | 304 µs ✓ | 55 µs ✓ | 68 µs ✓ | 112 µs ✓ | 306 µs ✓ | 55 µs ✓ | 70 µs ✓ | 119 µs ✓ |
| SYN392+1.p | 53 µs ✓ | 43 µs ✓ | 158 µs ✓ | 18 µs ✓ | 86 µs ✓ | 141 µs ✗ | 26 µs ✗ | 86 µs ✗ | 75 µs ✗ | 145 µs ✗ | 28 µs ✗ | 60 µs ✗ | 54 µs ✗ |
| SYN393+1.p | 139 µs ✓ | 48 µs ✓ | 760 µs ✓ | 16 µs ✓ | 228 µs ✓ | 178 µs ✗ | 42 µs ✗ | 128 µs ✗ | 122 µs ✗ | 164 µs ✗ | 50 µs ✗ | 124 µs ✗ | 113 µs ✗ |
| SYN416+1.p | 48 µs ✓ | 31 µs ✓ | 114 µs ✓ | 14 µs ✓ | 38 µs ✓ | 60 µs ✗ | 23 µs ✗ | 45 µs ✗ | 44 µs ✗ | 72 µs ✗ | 28 µs ✗ | 42 µs ✗ | 54 µs ✗ |
| SYN915+1.p | 39 µs ✓ | 28 µs ✓ | 69 µs ✓ | 14 µs ✓ | 33 µs ✓ | 39 µs ✓ | 31 µs ✓ | 36 µs ✓ | 48 µs ✓ | 33 µs ✓ | 28 µs ✓ | 36 µs ✓ | 51 µs ✓ |
| SYN916+1.p | 45 µs ✗ | 34 µs ✗ | 69 µs ✗ | 25 µs ✗ | 33 µs ✗ | 62 µs ✗ | 20 µs ✗ | 37 µs ✗ | 37 µs ✗ | 43 µs ✗ | 23 µs ✗ | 36 µs ✗ | 33 µs ✗ |
| SYN977+1.p | 52 µs ✓ | 30 µs ✓ | 100 µs ✓ | 15 µs ✓ | 47 µs ✓ | 60 µs ✗ | 27 µs ✗ | 55 µs ✗ | 48 µs ✗ | 71 µs ✗ | 31 µs ✗ | 50 µs ✗ | 47 µs ✗ |
| SYN978+1.p | 45 µs ✓ | 36 µs ✓ | 113 µs ✓ | 14 µs ✓ | 49 µs ✓ | 58 µs ✓ | 35 µs ✓ | 58 µs ✓ | 74 µs ✓ | 65 µs ✓ | 38 µs ✓ | 50 µs ✓ | 76 µs ✓ |

## SYN007

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYN007+1.014.p | 0 µs error | 693 µs ✓ | 704 µs ✓ | 20 µs unknown | 227.4 ms ? memory | 0 µs error | 205 µs ✗ | 400 µs ✗ | 377 µs ✗ | 0 µs error | 218 µs ✗ | 402 µs ✗ | 398 µs ✗ |
