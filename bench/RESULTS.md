# Benchmark results

The baseline of 2026-11-28 on an Intel(R) Core(TM) Ultra X9 388H
(16 cores, 62 GB), release build, from
`bench/baseline.sh`, which writes this file, the CSV files beside it
(`bench/results/2026-11-28/`, one row per run) and a copy of this file as
`bench/RESULTS.md`, the latest baseline's. It started (once more for
every resumption), with the commit it measured, the LLTP problems of its
later stages chosen from `bench/results/2026-09-30/` and its reruns from
`bench/reruns.txt`:

- 2026-11-28 20:11, commit 5e054d5cfdd0 (Name a certificate's definitions without the abbreviation typos reads as a misspelling), load average 1.28, sequential streams on CPUs 1 0 2 3

Its last part took 2 h 23 min, and the scheduled jobs that ran
meanwhile were: none. The package throttled
58864 times for 464 s in that part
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
summary bench/results/2026-11-28/*.csv` prints the tables again.

## Solved within the time limit

Sequential problems that waited for a CPU for over 1 % of their time (another process slowed them down; `†` in the tables below): 209.

| family | configuration | engines | problems | solved | proved | refuted | late | timeout | bound | other | mismatch | median solved | total solved |
|---|---|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| partition-yes | engines: classical focus j1 | focus | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 147 µs | 436.8 ms |
| partition-yes | engines: classical net j1 | net | 5 | 3 | 3 | 0 | 0 | 2 | 0 | 0 | 0 | 28.6 ms | 573.1 ms |
| partition-no | engines: classical focus j1 | focus | 4 | 4 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 81.3 ms | 3.69 s |
| partition-no | engines: classical net j1 | net | 4 | 2 | 0 | 2 | 0 | 2 | 0 | 0 | 0 | 10.3 ms | 11.9 ms |
| 3-partition-mll-yes | engines: classical focus j1 | focus | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 63 µs | 248 µs |
| 3-partition-mll-yes | engines: classical net j1 | net | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 136 µs | 537 µs |
| 3-partition-mll-no | engines: classical focus j1 | focus | 4 | 4 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 52 µs | 208 µs |
| 3-partition-mll-no | engines: classical net j1 | net | 4 | 4 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 1.3 ms | 5.4 ms |
| wide-m1 | engines: classical focus j1 | focus | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 129 µs | 217.6 ms |
| wide-m1 | engines: classical net j1 | net | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 219 µs | 609.4 ms |
| wide-m2 | engines: classical focus j1 | focus | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 117 µs | 207.3 ms |
| wide-m2 | engines: classical net j1 | net | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 230 µs | 603.8 ms |
| wide-m3 | engines: classical focus j1 | focus | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 109 µs | 184.3 ms |
| wide-m3 | engines: classical net j1 | net | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 224 µs | 629.6 ms |
| wide-m4 | engines: classical focus j1 | focus | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 105 µs | 170.9 ms |
| wide-m4 | engines: classical net j1 | net | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 293 µs | 655.7 ms |
| additive | engines: classical focus j1 | focus | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 341.3 ms | 5.83 s |
| partition-table | engines: classical focus j1 | focus | 13 | 13 | 7 | 6 | 0 | 0 | 0 | 0 | 0 | 83 µs | 2.3 ms |
| partition-table | engines: classical net j1 | net | 13 | 13 | 7 | 6 | 0 | 0 | 0 | 0 | 0 | 1.4 ms | 5.47 s |
| cancellation | engines: classical focus j1 | focus | 1 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 287 µs | 287 µs |
| 3-partition-yes | families: classical auto j1 | focus | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 73 µs | 293 µs |
| 3-partition-no | families: classical auto j1 | focus | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 334 µs | 624 µs |
| 3-partition-mll-yes | families: classical auto j1 | focus | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 69 µs | 262 µs |
| 3-partition-mll-no | families: classical auto j1 | focus | 4 | 4 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 59 µs | 226 µs |
| partition-yes | families: classical auto j1 | focus | 9 | 8 | 8 | 0 | 0 | 1 | 0 | 0 | 0 | 12.5 ms | 71.29 s |
| partition-no | families: classical auto j1 | focus | 7 | 5 | 0 | 5 | 0 | 2 | 0 | 0 | 0 | 451 µs | 3.60 s |
| qbf | families: classical auto j1 | focus | 36 | 34 | 6 | 28 | 0 | 0 | 0 | 2 | 0 | 31.7 ms | 701.86 s |
| wide-m1 | families: classical auto j1 | focus | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 130 µs | 206.4 ms |
| wide-m2 | families: classical auto j1 | focus | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 113 µs | 189.5 ms |
| wide-m3 | families: classical auto j1 | focus | 7 | 7 | 7 | 0 | 0 | 0 | 0 | 0 | 0 | 124 µs | 205.2 ms |
| wide-m4 | families: classical auto j1 | focus | 8 | 8 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 122 µs | 192.1 ms |
| mix | families: mix auto j1 | focus, inverse | 6 | 6 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 254.6 ms | 1.04 s |
| counter | families: classical auto j1 | horn | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 37 µs | 231 µs |
| counter-over | families: classical auto j1 | horn | 6 | 6 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 44 µs | 242 µs |
| growing | families: classical auto j1 | focus | 4 | 4 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 18.2 ms | 130.9 ms |
| chain | families: classical auto j1 | focus | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 33.3 ms | 307.9 ms |
| additive | families: classical auto j1 | additive | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 58.4 ms | 251.4 ms |
| lambek-fo | families: intuitionistic auto j1 | two-sided | 20 | 18 | 10 | 8 | 0 | 0 | 0 | 2 | 0 | 4.2 ms | 549.0 ms |
| chain-fo | families: classical auto j1 | focus | 8 | 3 | 3 | 0 | 0 | 0 | 3 | 2 | 0 | 7.3 ms | 314.2 ms |
| witness-fo | families: intuitionistic auto j1 | two-sided | 16 | 15 | 8 | 7 | 0 | 1 | 0 | 0 | 0 | 72 µs | 2.54 s |
| contraction | families: intuitionistic auto j1 | inverse, two-sided | 6 | 4 | 3 | 1 | 0 | 0 | 2 | 0 | 0 | 64.7 ms | 137.7 ms |
| pigeonhole | families: intuitionistic-affine auto j1 | two-sided | 6 | 6 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 290 µs | 39.2 ms |
| euler | families: intuitionistic auto j1 | two-sided | 6 | 6 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 159 µs | 2.3 ms |
| duplicate | families: intuitionistic auto j1 | horn | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 32 µs | 100 µs |
| duplicate | families: classical auto j1 | horn | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 30 µs | 89 µs |
| reach-fo | families: intuitionistic auto j1 | two-sided | 4 | 2 | 2 | 0 | 0 | 0 | 2 | 0 | 0 | 1.1 ms | 1.2 ms |
| Problems/LCL | iltp-classical: classical embedding j1 | focus | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 70 µs | 136 µs |
| Problems/LCL | iltp-classical: classical sat j1 | sat | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 50 µs | 93 µs |
| Problems/LCL | iltp-classical: classical auto j1 | focus | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 142 µs | 276 µs |
| Problems/LCL | iltp-classical: classical table j1 | table | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 19 µs | 36 µs |
| Problems/LCL | iltp-classical: classical tableau j1 | tableau | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 68 µs | 120 µs |
| Problems/SYJ | iltp-classical: classical embedding j1 | focus | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 53 µs | 255 µs |
| Problems/SYJ | iltp-classical: classical sat j1 | sat | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 32 µs | 157 µs |
| Problems/SYJ | iltp-classical: classical auto j1 | focus | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 96 µs | 533 µs |
| Problems/SYJ | iltp-classical: classical table j1 | table | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 15 µs | 79 µs |
| Problems/SYJ | iltp-classical: classical tableau j1 | tableau | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 43 µs | 218 µs |
| SYJ105 | iltp-classical: classical embedding j1 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 42 µs | 130 µs |
| SYJ105 | iltp-classical: classical sat j1 | sat | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 31 µs | 98 µs |
| SYJ105 | iltp-classical: classical auto j1 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 93 µs | 305 µs |
| SYJ105 | iltp-classical: classical table j1 | table | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 14 µs | 43 µs |
| SYJ105 | iltp-classical: classical tableau j1 | tableau | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 47 µs | 136 µs |
| SYJ107 | iltp-classical: classical embedding j1 | focus | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 186 µs | 1.6 ms |
| SYJ107 | iltp-classical: classical sat j1 | sat | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 38 µs | 142 µs |
| SYJ107 | iltp-classical: classical auto j1 | focus | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 1.5 ms | 15.9 ms |
| SYJ107 | iltp-classical: classical table j1 | table | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 22 µs | 103 µs |
| SYJ107 | iltp-classical: classical tableau j1 | tableau | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 361 µs | 2.2 ms |
| SYJ201 | iltp-classical: classical embedding j1 | focus | 20 | 4 | 4 | 0 | 0 | 3 | 0 | 13 | 0 | 13.7 ms | 245.6 ms |
| SYJ201 | iltp-classical: classical sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 81 µs | 1.5 ms |
| SYJ201 | iltp-classical: classical auto j1 | focus, sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 17.7 ms | 327.4 ms |
| SYJ201 | iltp-classical: classical table j1 | table | 20 | 4 | 4 | 0 | 0 | 0 | 0 | 16 | 0 | 32 µs | 138 µs |
| SYJ201 | iltp-classical: classical tableau j1 | tableau | 20 | 12 | 12 | 0 | 0 | 0 | 0 | 8 | 0 | 6.4 ms | 117.5 ms |
| SYJ202 | iltp-classical: classical embedding j1 | focus | 20 | 2 | 2 | 0 | 0 | 2 | 0 | 16 | 0 | 273 µs | 316 µs |
| SYJ202 | iltp-classical: classical sat j1 | sat | 20 | 10 | 10 | 0 | 0 | 10 | 0 | 0 | 0 | 2.2 ms | 1.54 s |
| SYJ202 | iltp-classical: classical auto j1 | focus, sat | 20 | 10 | 10 | 0 | 0 | 10 | 0 | 0 | 0 | 41.8 ms | 2.36 s |
| SYJ202 | iltp-classical: classical table j1 | table | 20 | 2 | 2 | 0 | 0 | 0 | 0 | 18 | 0 | 24 µs | 38 µs |
| SYJ202 | iltp-classical: classical tableau j1 | tableau | 20 | 2 | 2 | 0 | 0 | 0 | 0 | 18 | 0 | 311 µs | 340 µs |
| SYJ203 | iltp-classical: classical embedding j1 | focus | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 68 µs | 1.3 ms |
| SYJ203 | iltp-classical: classical sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 46 µs | 905 µs |
| SYJ203 | iltp-classical: classical auto j1 | focus | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 342 µs | 7.8 ms |
| SYJ203 | iltp-classical: classical table j1 | table | 20 | 9 | 9 | 0 | 0 | 0 | 0 | 11 | 0 | 18 µs | 341 µs |
| SYJ203 | iltp-classical: classical tableau j1 | tableau | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 254 µs | 5.9 ms |
| SYJ204 | iltp-classical: classical embedding j1 | focus | 20 | 13 | 13 | 0 | 0 | 0 | 0 | 7 | 0 | 749 µs | 1.45 s |
| SYJ204 | iltp-classical: classical sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 46 µs | 834 µs |
| SYJ204 | iltp-classical: classical auto j1 | focus, sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 14.9 ms | 226.7 ms |
| SYJ204 | iltp-classical: classical table j1 | table | 20 | 9 | 9 | 0 | 0 | 0 | 0 | 11 | 0 | 16 µs | 258 µs |
| SYJ204 | iltp-classical: classical tableau j1 | tableau | 20 | 12 | 12 | 0 | 0 | 0 | 0 | 8 | 0 | 1.2 ms | 126.7 ms |
| SYJ205 | iltp-classical: classical embedding j1 | focus | 20 | 17 | 17 | 0 | 0 | 0 | 0 | 3 | 0 | 2.5 ms | 2.42 s |
| SYJ205 | iltp-classical: classical sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 79 µs | 1.5 ms |
| SYJ205 | iltp-classical: classical auto j1 | focus, sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 14.9 ms | 230.4 ms |
| SYJ205 | iltp-classical: classical table j1 | table | 20 | 3 | 3 | 0 | 0 | 0 | 0 | 17 | 0 | 22 µs | 93 µs |
| SYJ205 | iltp-classical: classical tableau j1 | tableau | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 1.5 ms | 39.9 ms |
| SYJ206 | iltp-classical: classical embedding j1 | focus | 20 | 5 | 5 | 0 | 0 | 8 | 0 | 7 | 0 | 131 µs | 500.0 ms |
| SYJ206 | iltp-classical: classical sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 285 µs | 5.2 ms |
| SYJ206 | iltp-classical: classical auto j1 | focus, sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 7.5 ms | 270.5 ms |
| SYJ206 | iltp-classical: classical table j1 | table | 20 | 10 | 10 | 0 | 0 | 0 | 0 | 10 | 0 | 19 µs | 249 µs |
| SYJ206 | iltp-classical: classical tableau j1 | tableau | 20 | 6 | 6 | 0 | 0 | 0 | 0 | 14 | 0 | 927 µs | 30.3 ms |
| SYJ207 | iltp-classical: classical embedding j1 | focus | 20 | 5 | 5 | 0 | 0 | 3 | 0 | 12 | 0 | 3.6 ms | 1.05 s |
| SYJ207 | iltp-classical: classical sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 75 µs | 1.4 ms |
| SYJ207 | iltp-classical: classical auto j1 | focus, sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 17.7 ms | 312.4 ms |
| SYJ207 | iltp-classical: classical table j1 | table | 20 | 4 | 4 | 0 | 0 | 0 | 0 | 16 | 0 | 29 µs | 135 µs |
| SYJ207 | iltp-classical: classical tableau j1 | tableau | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 62 µs | 1.2 ms |
| SYJ208 | iltp-classical: classical embedding j1 | focus | 20 | 2 | 2 | 0 | 0 | 2 | 0 | 16 | 0 | 272 µs | 310 µs |
| SYJ208 | iltp-classical: classical sat j1 | sat | 20 | 10 | 10 | 0 | 0 | 10 | 0 | 0 | 0 | 2.3 ms | 1.67 s |
| SYJ208 | iltp-classical: classical auto j1 | focus, sat | 20 | 10 | 10 | 0 | 0 | 10 | 0 | 0 | 0 | 42.5 ms | 2.39 s |
| SYJ208 | iltp-classical: classical table j1 | table | 20 | 2 | 2 | 0 | 0 | 0 | 0 | 18 | 0 | 20 µs | 34 µs |
| SYJ208 | iltp-classical: classical tableau j1 | tableau | 20 | 2 | 2 | 0 | 0 | 0 | 0 | 18 | 0 | 329 µs | 367 µs |
| SYJ209 | iltp-classical: classical embedding j1 | focus | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 67 µs | 1.4 ms |
| SYJ209 | iltp-classical: classical sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 51 µs | 976 µs |
| SYJ209 | iltp-classical: classical auto j1 | focus | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 338 µs | 8.1 ms |
| SYJ209 | iltp-classical: classical table j1 | table | 20 | 9 | 9 | 0 | 0 | 0 | 0 | 11 | 0 | 18 µs | 364 µs |
| SYJ209 | iltp-classical: classical tableau j1 | tableau | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 254 µs | 6.1 ms |
| SYJ210 | iltp-classical: classical embedding j1 | focus | 20 | 13 | 13 | 0 | 0 | 0 | 0 | 7 | 0 | 783 µs | 1.46 s |
| SYJ210 | iltp-classical: classical sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 45 µs | 871 µs |
| SYJ210 | iltp-classical: classical auto j1 | focus, sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 15.1 ms | 230.1 ms |
| SYJ210 | iltp-classical: classical table j1 | table | 20 | 9 | 9 | 0 | 0 | 0 | 0 | 11 | 0 | 18 µs | 284 µs |
| SYJ210 | iltp-classical: classical tableau j1 | tableau | 20 | 12 | 12 | 0 | 0 | 0 | 0 | 8 | 0 | 1.2 ms | 127.9 ms |
| SYJ211 | iltp-classical: classical embedding j1 | focus | 20 | 18 | 18 | 0 | 0 | 0 | 0 | 2 | 0 | 2.5 ms | 2.00 s |
| SYJ211 | iltp-classical: classical sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 60 µs | 1.2 ms |
| SYJ211 | iltp-classical: classical auto j1 | focus, sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 15.5 ms | 230.1 ms |
| SYJ211 | iltp-classical: classical table j1 | table | 20 | 3 | 3 | 0 | 0 | 0 | 0 | 17 | 0 | 21 µs | 83 µs |
| SYJ211 | iltp-classical: classical tableau j1 | tableau | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 301 µs | 6.6 ms |
| SYJ212 | iltp-classical: classical embedding j1 | focus | 20 | 5 | 5 | 0 | 0 | 8 | 0 | 7 | 0 | 125 µs | 508.7 ms |
| SYJ212 | iltp-classical: classical sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 248 µs | 5.3 ms |
| SYJ212 | iltp-classical: classical auto j1 | focus, sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 7.3 ms | 274.8 ms |
| SYJ212 | iltp-classical: classical table j1 | table | 20 | 10 | 10 | 0 | 0 | 0 | 0 | 10 | 0 | 20 µs | 259 µs |
| SYJ212 | iltp-classical: classical tableau j1 | tableau | 20 | 6 | 6 | 0 | 0 | 0 | 0 | 14 | 0 | 1.1 ms | 32.1 ms |
| Problems/SYN | iltp-classical: classical embedding j1 | focus | 19 | 19 | 18 | 1 | 0 | 0 | 0 | 0 | 0 | 49 µs | 1.0 ms |
| Problems/SYN | iltp-classical: classical sat j1 | sat | 19 | 19 | 18 | 1 | 0 | 0 | 0 | 0 | 0 | 33 µs | 686 µs |
| Problems/SYN | iltp-classical: classical auto j1 | focus | 19 | 19 | 18 | 1 | 0 | 0 | 0 | 0 | 0 | 116 µs | 2.8 ms |
| Problems/SYN | iltp-classical: classical table j1 | table | 19 | 19 | 18 | 1 | 0 | 0 | 0 | 0 | 0 | 16 µs | 304 µs |
| Problems/SYN | iltp-classical: classical tableau j1 | tableau | 19 | 19 | 18 | 1 | 0 | 0 | 0 | 0 | 0 | 44 µs | 1.2 ms |
| SYN007 | iltp-classical: classical embedding j1 |  | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | – | – |
| SYN007 | iltp-classical: classical sat j1 | sat | 1 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 626 µs | 626 µs |
| SYN007 | iltp-classical: classical auto j1 | sat | 1 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 670 µs | 670 µs |
| SYN007 | iltp-classical: classical table j1 | table | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | – | – |
| SYN007 | iltp-classical: classical tableau j1 | tableau | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | – | – |
| Problems/LCL | iltp: intuitionistic embedding j1 | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 114 µs | 203 µs |
| Problems/LCL | iltp: intuitionistic ljt j1 | ljt | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 23 µs | 46 µs |
| Problems/LCL | iltp: intuitionistic sat j1 | sat | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 50 µs | 98 µs |
| Problems/LCL | iltp: intuitionistic auto j1 | sat | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 52 µs | 96 µs |
| Problems/LCL | iltp: minimal embedding j1 | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 144 µs | 221 µs |
| Problems/LCL | iltp: minimal ljt j1 | ljt | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 22 µs | 43 µs |
| Problems/LCL | iltp: minimal sat j1 | sat | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 54 µs | 100 µs |
| Problems/LCL | iltp: minimal auto j1 | sat | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 54 µs | 100 µs |
| Problems/SYJ | iltp: intuitionistic embedding j1 | horn, two-sided | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 88 µs | 437 µs |
| Problems/SYJ | iltp: intuitionistic ljt j1 | ljt | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 26 µs | 144 µs |
| Problems/SYJ | iltp: intuitionistic sat j1 | sat | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 32 µs | 197 µs |
| Problems/SYJ | iltp: intuitionistic auto j1 | sat | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 47 µs | 285 µs |
| Problems/SYJ | iltp: minimal embedding j1 | horn, two-sided | 5 | 5 | 4 | 1 | 0 | 0 | 0 | 0 | 0 | 123 µs | 558 µs |
| Problems/SYJ | iltp: minimal ljt j1 | ljt | 5 | 5 | 4 | 1 | 0 | 0 | 0 | 0 | 0 | 25 µs | 126 µs |
| Problems/SYJ | iltp: minimal sat j1 | sat | 5 | 5 | 4 | 1 | 0 | 0 | 0 | 0 | 0 | 34 µs | 177 µs |
| Problems/SYJ | iltp: minimal auto j1 | sat | 5 | 5 | 4 | 1 | 0 | 0 | 0 | 0 | 0 | 45 µs | 221 µs |
| SYJ105 | iltp: intuitionistic embedding j1 | two-sided | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 89 µs | 310 µs |
| SYJ105 | iltp: intuitionistic ljt j1 | ljt | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 46 µs | 139 µs |
| SYJ105 | iltp: intuitionistic sat j1 | sat | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 71 µs | 224 µs |
| SYJ105 | iltp: intuitionistic auto j1 | sat | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 113 µs | 338 µs |
| SYJ105 | iltp: minimal embedding j1 | two-sided | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 99 µs | 313 µs |
| SYJ105 | iltp: minimal ljt j1 | ljt | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 53 µs | 151 µs |
| SYJ105 | iltp: minimal sat j1 | sat | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 72 µs | 226 µs |
| SYJ105 | iltp: minimal auto j1 | sat | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 117 µs | 344 µs |
| SYJ107 | iltp: intuitionistic embedding j1 | two-sided | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 2.4 ms | 25.1 ms |
| SYJ107 | iltp: intuitionistic ljt j1 | ljt | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 82 µs | 340 µs |
| SYJ107 | iltp: intuitionistic sat j1 | sat | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 105 µs | 374 µs |
| SYJ107 | iltp: intuitionistic auto j1 | sat | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 183 µs | 688 µs |
| SYJ107 | iltp: minimal embedding j1 | two-sided | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 2.4 ms | 25.3 ms |
| SYJ107 | iltp: minimal ljt j1 | ljt | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 77 µs | 324 µs |
| SYJ107 | iltp: minimal sat j1 | sat | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 108 µs | 388 µs |
| SYJ107 | iltp: minimal auto j1 | sat | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 177 µs | 692 µs |
| SYJ201 | iltp: intuitionistic embedding j1 | two-sided | 20 | 5 | 5 | 0 | 0 | 15 | 0 | 0 | 0 | 5.5 ms | 879.9 ms |
| SYJ201 | iltp: intuitionistic ljt j1 | ljt | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 77.0 ms | 3.13 s |
| SYJ201 | iltp: intuitionistic sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 906 µs | 20.7 ms |
| SYJ201 | iltp: intuitionistic auto j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 5.8 ms | 152.2 ms |
| SYJ201 | iltp: minimal embedding j1 | two-sided | 20 | 5 | 5 | 0 | 0 | 15 | 0 | 0 | 0 | 5.5 ms | 899.8 ms |
| SYJ201 | iltp: minimal ljt j1 | ljt | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 77.1 ms | 3.13 s |
| SYJ201 | iltp: minimal sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 887 µs | 20.6 ms |
| SYJ201 | iltp: minimal auto j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 5.8 ms | 152.4 ms |
| SYJ202 | iltp: intuitionistic embedding j1 | two-sided | 20 | 3 | 3 | 0 | 0 | 6 | 0 | 11 | 0 | 397 µs | 84.7 ms |
| SYJ202 | iltp: intuitionistic ljt j1 | ljt | 20 | 4 | 4 | 0 | 0 | 3 | 0 | 13 | 0 | 820 µs | 41.1 ms |
| SYJ202 | iltp: intuitionistic sat j1 | sat | 20 | 6 | 6 | 0 | 0 | 14 | 0 | 0 | 0 | 2.2 ms | 325.5 ms |
| SYJ202 | iltp: intuitionistic auto j1 | sat | 20 | 6 | 6 | 0 | 0 | 14 | 0 | 0 | 0 | 11.0 ms | 362.0 ms |
| SYJ202 | iltp: minimal embedding j1 | two-sided | 20 | 3 | 3 | 0 | 0 | 6 | 0 | 11 | 0 | 426 µs | 85.8 ms |
| SYJ202 | iltp: minimal ljt j1 | ljt | 20 | 4 | 4 | 0 | 0 | 3 | 0 | 13 | 0 | 851 µs | 41.3 ms |
| SYJ202 | iltp: minimal sat j1 | sat | 20 | 6 | 6 | 0 | 0 | 14 | 0 | 0 | 0 | 2.3 ms | 325.2 ms |
| SYJ202 | iltp: minimal auto j1 | sat | 20 | 6 | 6 | 0 | 0 | 14 | 0 | 0 | 0 | 11.0 ms | 358.7 ms |
| SYJ203 | iltp: intuitionistic embedding j1 | inverse, two-sided | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 135.2 ms | 1.81 s |
| SYJ203 | iltp: intuitionistic ljt j1 | ljt | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 223 µs | 4.7 ms |
| SYJ203 | iltp: intuitionistic sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 207 µs | 4.2 ms |
| SYJ203 | iltp: intuitionistic auto j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 426 µs | 9.2 ms |
| SYJ203 | iltp: minimal embedding j1 | inverse, two-sided | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 136.6 ms | 1.84 s |
| SYJ203 | iltp: minimal ljt j1 | ljt | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 231 µs | 4.6 ms |
| SYJ203 | iltp: minimal sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 222 µs | 4.5 ms |
| SYJ203 | iltp: minimal auto j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 461 µs | 9.4 ms |
| SYJ204 | iltp: intuitionistic embedding j1 | two-sided | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 220 µs | 6.5 ms |
| SYJ204 | iltp: intuitionistic ljt j1 | ljt | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 64 µs | 1.2 ms |
| SYJ204 | iltp: intuitionistic sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 61 µs | 1.1 ms |
| SYJ204 | iltp: intuitionistic auto j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 107 µs | 2.1 ms |
| SYJ204 | iltp: minimal embedding j1 | two-sided | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 245 µs | 6.5 ms |
| SYJ204 | iltp: minimal ljt j1 | ljt | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 64 µs | 1.2 ms |
| SYJ204 | iltp: minimal sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 55 µs | 1.1 ms |
| SYJ204 | iltp: minimal auto j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 110 µs | 2.1 ms |
| SYJ205 | iltp: intuitionistic embedding j1 | inverse, two-sided | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 119.7 ms | 1.69 s |
| SYJ205 | iltp: intuitionistic ljt j1 | ljt | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 435 µs | 9.9 ms |
| SYJ205 | iltp: intuitionistic sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 141 µs | 2.8 ms |
| SYJ205 | iltp: intuitionistic auto j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 602 µs | 13.4 ms |
| SYJ205 | iltp: minimal embedding j1 | inverse, two-sided | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 121.5 ms | 1.68 s |
| SYJ205 | iltp: minimal ljt j1 | ljt | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 433 µs | 9.9 ms |
| SYJ205 | iltp: minimal sat j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 140 µs | 2.8 ms |
| SYJ205 | iltp: minimal auto j1 | sat | 20 | 20 | 20 | 0 | 0 | 0 | 0 | 0 | 0 | 598 µs | 13.5 ms |
| SYJ206 | iltp: intuitionistic embedding j1 | two-sided | 20 | 7 | 7 | 0 | 0 | 12 | 0 | 1 | 0 | 327 µs | 589.7 ms |
| SYJ206 | iltp: intuitionistic ljt j1 | ljt | 20 | 16 | 16 | 0 | 0 | 0 | 0 | 4 | 0 | 5.9 ms | 2.80 s |
| SYJ206 | iltp: intuitionistic sat j1 | sat | 20 | 15 | 15 | 0 | 0 | 5 | 0 | 0 | 0 | 6.1 ms | 2.47 s |
| SYJ206 | iltp: intuitionistic auto j1 | sat | 20 | 15 | 15 | 0 | 0 | 5 | 0 | 0 | 0 | 9.7 ms | 2.56 s |
| SYJ206 | iltp: minimal embedding j1 | two-sided | 20 | 7 | 7 | 0 | 0 | 12 | 0 | 1 | 0 | 320 µs | 579.9 ms |
| SYJ206 | iltp: minimal ljt j1 | ljt | 20 | 16 | 16 | 0 | 0 | 0 | 0 | 4 | 0 | 5.8 ms | 2.81 s |
| SYJ206 | iltp: minimal sat j1 | sat | 20 | 15 | 15 | 0 | 0 | 5 | 0 | 0 | 0 | 7.0 ms | 2.05 s |
| SYJ206 | iltp: minimal auto j1 | sat | 20 | 15 | 15 | 0 | 0 | 5 | 0 | 0 | 0 | 10.7 ms | 2.15 s |
| SYJ207 | iltp: intuitionistic embedding j1 | two-sided | 20 | 3 | 0 | 3 | 0 | 17 | 0 | 0 | 0 | 5.1 ms | 482.1 ms |
| SYJ207 | iltp: intuitionistic ljt j1 | ljt | 20 | 5 | 0 | 5 | 0 | 15 | 0 | 0 | 0 | 2.6 ms | 651.5 ms |
| SYJ207 | iltp: intuitionistic sat j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 200 µs | 4.2 ms |
| SYJ207 | iltp: intuitionistic auto j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 192 µs | 4.1 ms |
| SYJ207 | iltp: minimal embedding j1 | two-sided | 20 | 3 | 0 | 3 | 0 | 17 | 0 | 0 | 0 | 5.2 ms | 482.6 ms |
| SYJ207 | iltp: minimal ljt j1 | ljt | 20 | 5 | 0 | 5 | 0 | 15 | 0 | 0 | 0 | 2.6 ms | 651.6 ms |
| SYJ207 | iltp: minimal sat j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 210 µs | 4.2 ms |
| SYJ207 | iltp: minimal auto j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 206 µs | 4.2 ms |
| SYJ208 | iltp: intuitionistic embedding j1 | two-sided | 20 | 3 | 0 | 3 | 0 | 6 | 0 | 11 | 0 | 1.3 ms | 347.0 ms |
| SYJ208 | iltp: intuitionistic ljt j1 | ljt | 20 | 6 | 0 | 6 | 0 | 1 | 0 | 13 | 0 | 627 µs | 394.3 ms |
| SYJ208 | iltp: intuitionistic sat j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 815 µs | 30.6 ms |
| SYJ208 | iltp: intuitionistic auto j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 808 µs | 31.1 ms |
| SYJ208 | iltp: minimal embedding j1 | inverse, two-sided | 20 | 3 | 0 | 3 | 3 | 3 | 0 | 11 | 0 | 2.5 ms | 511.1 ms |
| SYJ208 | iltp: minimal ljt j1 | ljt | 20 | 6 | 0 | 6 | 0 | 1 | 0 | 13 | 0 | 579 µs | 345.0 ms |
| SYJ208 | iltp: minimal sat j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 810 µs | 30.8 ms |
| SYJ208 | iltp: minimal auto j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 807 µs | 30.9 ms |
| SYJ209 | iltp: intuitionistic embedding j1 | inverse, two-sided | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 123.5 ms | 1.84 s |
| SYJ209 | iltp: intuitionistic ljt j1 | ljt | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 115 µs | 2.7 ms |
| SYJ209 | iltp: intuitionistic sat j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 102 µs | 2.1 ms |
| SYJ209 | iltp: intuitionistic auto j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 102 µs | 2.1 ms |
| SYJ209 | iltp: minimal embedding j1 | inverse, two-sided | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 135.4 ms | 2.00 s |
| SYJ209 | iltp: minimal ljt j1 | ljt | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 107 µs | 2.5 ms |
| SYJ209 | iltp: minimal sat j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 102 µs | 2.1 ms |
| SYJ209 | iltp: minimal auto j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 100 µs | 2.1 ms |
| SYJ210 | iltp: intuitionistic embedding j1 | two-sided | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 408 µs | 21.8 ms |
| SYJ210 | iltp: intuitionistic ljt j1 | ljt | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 34 µs | 672 µs |
| SYJ210 | iltp: intuitionistic sat j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 53 µs | 1.0 ms |
| SYJ210 | iltp: intuitionistic auto j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 52 µs | 1.0 ms |
| SYJ210 | iltp: minimal embedding j1 | two-sided | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 413 µs | 15.0 ms |
| SYJ210 | iltp: minimal ljt j1 | ljt | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 20 µs | 397 µs |
| SYJ210 | iltp: minimal sat j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 54 µs | 1.0 ms |
| SYJ210 | iltp: minimal auto j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 51 µs | 1.0 ms |
| SYJ211 | iltp: intuitionistic embedding j1 | inverse, two-sided | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 93.1 ms | 1.75 s |
| SYJ211 | iltp: intuitionistic ljt j1 | ljt | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 4.8 ms | 272.3 ms |
| SYJ211 | iltp: intuitionistic sat j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 137 µs | 2.8 ms |
| SYJ211 | iltp: intuitionistic auto j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 129 µs | 2.7 ms |
| SYJ211 | iltp: minimal embedding j1 | inverse, two-sided | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 97.5 ms | 1.78 s |
| SYJ211 | iltp: minimal ljt j1 | ljt | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 4.3 ms | 247.7 ms |
| SYJ211 | iltp: minimal sat j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 137 µs | 2.9 ms |
| SYJ211 | iltp: minimal auto j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 134 µs | 2.8 ms |
| SYJ212 | iltp: intuitionistic embedding j1 | two-sided | 20 | 14 | 0 | 14 | 0 | 5 | 0 | 1 | 0 | 4.4 ms | 2.49 s |
| SYJ212 | iltp: intuitionistic ljt j1 | ljt | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 106 µs | 2.1 ms |
| SYJ212 | iltp: intuitionistic sat j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 337 µs | 115.7 ms |
| SYJ212 | iltp: intuitionistic auto j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 341 µs | 115.6 ms |
| SYJ212 | iltp: minimal embedding j1 | two-sided | 20 | 14 | 0 | 14 | 2 | 3 | 0 | 1 | 0 | 4.0 ms | 2.30 s |
| SYJ212 | iltp: minimal ljt j1 | ljt | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 70 µs | 1.4 ms |
| SYJ212 | iltp: minimal sat j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 157 µs | 3.3 ms |
| SYJ212 | iltp: minimal auto j1 | sat | 20 | 20 | 0 | 20 | 0 | 0 | 0 | 0 | 0 | 166 µs | 3.3 ms |
| Problems/SYN | iltp: intuitionistic embedding j1 | two-sided | 19 | 19 | 7 | 12 | 0 | 0 | 0 | 0 | 0 | 74 µs | 1.8 ms |
| Problems/SYN | iltp: intuitionistic ljt j1 | ljt | 19 | 19 | 7 | 12 | 0 | 0 | 0 | 0 | 0 | 23 µs | 523 µs |
| Problems/SYN | iltp: intuitionistic sat j1 | sat | 19 | 19 | 7 | 12 | 0 | 0 | 0 | 0 | 0 | 46 µs | 1.0 ms |
| Problems/SYN | iltp: intuitionistic auto j1 | sat | 19 | 19 | 7 | 12 | 0 | 0 | 0 | 0 | 0 | 46 µs | 1.1 ms |
| Problems/SYN | iltp: minimal embedding j1 | two-sided | 19 | 19 | 6 | 13 | 0 | 0 | 0 | 0 | 0 | 111 µs | 2.0 ms |
| Problems/SYN | iltp: minimal ljt j1 | ljt | 19 | 19 | 6 | 13 | 0 | 0 | 0 | 0 | 0 | 21 µs | 481 µs |
| Problems/SYN | iltp: minimal sat j1 | sat | 19 | 19 | 6 | 13 | 0 | 0 | 0 | 0 | 0 | 44 µs | 953 µs |
| Problems/SYN | iltp: minimal auto j1 | sat | 19 | 19 | 6 | 13 | 0 | 0 | 0 | 0 | 0 | 48 µs | 1.1 ms |
| SYN007 | iltp: intuitionistic embedding j1 |  | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | – | – |
| SYN007 | iltp: intuitionistic ljt j1 | ljt | 1 | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 193 µs | 193 µs |
| SYN007 | iltp: intuitionistic sat j1 | sat | 1 | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 380 µs | 380 µs |
| SYN007 | iltp: intuitionistic auto j1 | sat | 1 | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 362 µs | 362 µs |
| SYN007 | iltp: minimal embedding j1 |  | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | – | – |
| SYN007 | iltp: minimal ljt j1 | ljt | 1 | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 209 µs | 209 µs |
| SYN007 | iltp: minimal sat j1 | sat | 1 | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 373 µs | 373 µs |
| SYN007 | iltp: minimal auto j1 | sat | 1 | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 373 µs | 373 µs |
| counter | intuitionistic: intuitionistic auto j1 | horn | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 50 µs | 317 µs |
| counter-over | intuitionistic: intuitionistic auto j1 | horn | 6 | 6 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 48 µs | 276 µs |
| chain | intuitionistic: intuitionistic auto j1 | inverse, two-sided | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 38.5 ms | 304.6 ms |
| 3-partition-yes | intuitionistic: intuitionistic auto j1 | two-sided | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 84 µs | 330 µs |
| 3-partition-no | intuitionistic: intuitionistic auto j1 | two-sided | 1 | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 313 µs | 313 µs |
| ILL/ILLTP-SYJ-01 | lltp-all-cores: intuitionistic auto j16 | two-sided | 31 | 0 | 0 | 0 | 0 | 0 | 15 | 16 | 0 | – | – |
| ILL/ILLTP-SYJ-cbn | lltp-all-cores: intuitionistic auto j16 | two-sided | 31 | 0 | 0 | 0 | 0 | 0 | 16 | 15 | 0 | – | – |
| ILL/ILLTP-SYJ-cbv | lltp-all-cores: intuitionistic auto j16 | two-sided | 31 | 2 | 2 | 0 | 0 | 2 | 6 | 21 | 0 | 2.92 s | 3.02 s |
| ILL/petri-nets/MCC | lltp-all-cores: intuitionistic auto j16 | horn | 1009 | 991 | 991 | 0 | 0 | 17 | 0 | 1 | 0 | 259 µs | 13.03 s |
| ILL/ILLTP-SYJ-01 | lltp-all-cores-generous: intuitionistic auto j16 | two-sided | 5 | 0 | 0 | 0 | 0 | 0 | 1 | 4 | 0 | – | – |
| ILL/ILLTP-SYJ-cbn | lltp-all-cores-generous: intuitionistic auto j16 | two-sided | 4 | 0 | 0 | 0 | 0 | 0 | 2 | 2 | 0 | – | – |
| ILL/ILLTP-SYJ-cbv | lltp-all-cores-generous: intuitionistic auto j16 | two-sided | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 0 | – | – |
| ILL/petri-nets/MCC | lltp-classical: classical auto j1 | horn | 3137 | 3071 | 3071 | 0 | 0 | 58 | 0 | 8 | 0 | 388 µs | 39.67 s |
| ILL/misc | lltp-classical: classical auto j1 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 66 µs | 269 µs |
| ILL/Non-theorems | lltp-classical: classical auto j1 | focus | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | – | – |
| ILL/KLE-cbv | lltp-classical: classical auto j1 | focus | 88 | 75 | 64 | 11 | 0 | 0 | 13 | 0 | 0 | 62 µs | 4.8 ms |
| ILL/KLE-cbn | lltp-classical: classical auto j1 | focus | 88 | 76 | 66 | 10 | 0 | 0 | 12 | 0 | 0 | 91 µs | 6.4 ms |
| ILL/KLE-IMP-CONJ/NON-THEOREMS | lltp-classical: classical auto j1 | focus | 22 | 22 | 0 | 22 | 0 | 0 | 0 | 0 | 0 | 37 µs | 889 µs |
| ILL/KLE-IMP-CONJ | lltp-classical: classical auto j1 | focus | 222 | 162 | 162 | 0 | 0 | 0 | 60 | 0 | 0 | 54 µs | 10.1 ms |
| ILL/KLE-IMP-CONJ/ALT | lltp-classical: classical auto j1 | focus | 27 | 27 | 27 | 0 | 0 | 0 | 0 | 0 | 0 | 48 µs | 1.5 ms |
| ILL/KLE-01 | lltp-classical: classical auto j1 | focus | 88 | 58 | 48 | 10 | 0 | 0 | 30 | 0 | 0 | 60 µs | 3.7 ms |
| ILL/ILLTP-SYN-cbv | lltp-classical: classical auto j1 | focus | 19 | 18 | 7 | 11 | 0 | 0 | 1 | 0 | 0 | 54 µs | 952 µs |
| ILL/ILLTP-SYN-cbn | lltp-classical: classical auto j1 | focus | 19 | 18 | 6 | 12 | 0 | 0 | 1 | 0 | 0 | 83 µs | 1.3 ms |
| ILL/ILLTP-SYN-01 | lltp-classical: classical auto j1 | focus | 19 | 14 | 4 | 10 | 0 | 0 | 5 | 0 | 0 | 50 µs | 726 µs |
| ILL/ILLTP-SYJ-cbv | lltp-classical: classical auto j1 | focus | 252 | 43 | 19 | 24 | 0 | 22 | 175 | 12 | 0 | 81 µs | 3.60 s |
| ILL/ILLTP-SYJ-cbn | lltp-classical: classical auto j1 | focus, horn | 252 | 38 | 13 | 25 | 0 | 3 | 187 | 24 | 0 | 120 µs | 4.3 ms |
| ILL/ILLTP-SYJ-01 | lltp-classical: classical auto j1 | focus, horn | 252 | 34 | 10 | 24 | 0 | 2 | 192 | 24 | 0 | 92 µs | 3.7 ms |
| ILL/ILLTP-LCL-cbv | lltp-classical: classical auto j1 | focus | 2 | 1 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 72 µs | 72 µs |
| ILL/ILLTP-LCL-cbn | lltp-classical: classical auto j1 | focus | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 136 µs | 203 µs |
| ILL/ILLTP-LCL-01 | lltp-classical: classical auto j1 | focus | 2 | 1 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 73 µs | 73 µs |
| CLL/misc | lltp-classical: classical auto j1 | focus | 14 | 8 | 8 | 0 | 0 | 0 | 6 | 0 | 0 | 51 µs | 467 µs |
| CLL/Non-theorems | lltp-classical: classical auto j1 | focus | 3 | 3 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 56 µs | 188 µs |
| ILL/ILLTP-SYJ-01 | lltp-classical-generous: classical auto j1 | focus | 4 | 0 | 0 | 0 | 0 | 1 | 1 | 2 | 0 | – | – |
| ILL/ILLTP-SYJ-cbn | lltp-classical-generous: classical auto j1 | focus | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | – | – |
| ILL/ILLTP-SYJ-cbv | lltp-classical-generous: classical auto j1 | focus | 3 | 0 | 0 | 0 | 0 | 1 | 0 | 2 | 0 | – | – |
| ILL/petri-nets/MCC | lltp-classical-generous: classical auto j1 | horn | 25 | 25 | 25 | 0 | 0 | 0 | 0 | 0 | 0 | 254 µs | 40.8 ms |
| ILL/ILLTP-LCL-01 | lltp-copies-10: intuitionistic auto j1 | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 158 µs | 247 µs |
| ILL/ILLTP-LCL-cbn | lltp-copies-10: intuitionistic auto j1 | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 178 µs | 256 µs |
| ILL/ILLTP-LCL-cbv | lltp-copies-10: intuitionistic auto j1 | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 92 µs | 181 µs |
| ILL/ILLTP-SYJ-01 | lltp-copies-10: intuitionistic auto j1 | inverse, two-sided | 209 | 94 | 52 | 42 | 0 | 61 | 54 | 0 | 4 | 1.8 ms | 6.02 s |
| ILL/ILLTP-SYJ-cbn | lltp-copies-10: intuitionistic auto j1 | inverse, two-sided | 209 | 124 | 64 | 60 | 0 | 49 | 36 | 0 | 4 | 1.3 ms | 15.22 s |
| ILL/ILLTP-SYJ-cbv | lltp-copies-10: intuitionistic auto j1 | inverse, two-sided | 209 | 123 | 76 | 47 | 0 | 56 | 30 | 0 | 4 | 4.4 ms | 51.31 s |
| ILL/ILLTP-SYN-01 | lltp-copies-10: intuitionistic auto j1 | two-sided | 8 | 7 | 3 | 4 | 0 | 0 | 1 | 0 | 0 | 108 µs | 939 µs |
| ILL/ILLTP-SYN-cbn | lltp-copies-10: intuitionistic auto j1 | two-sided | 8 | 8 | 3 | 5 | 0 | 0 | 0 | 0 | 0 | 115 µs | 843 µs |
| ILL/ILLTP-SYN-cbv | lltp-copies-10: intuitionistic auto j1 | two-sided | 8 | 8 | 3 | 5 | 0 | 0 | 0 | 0 | 0 | 58 µs | 610 µs |
| ILL/KLE-01 | lltp-copies-10: intuitionistic auto j1 | two-sided | 38 | 37 | 28 | 9 | 0 | 0 | 1 | 0 | 8 | 142 µs | 38.8 ms |
| ILL/KLE-IMP-CONJ | lltp-copies-10: intuitionistic auto j1 | two-sided | 60 | 60 | 60 | 0 | 0 | 0 | 0 | 0 | 0 | 116 µs | 7.9 ms |
| ILL/KLE-cbn | lltp-copies-10: intuitionistic auto j1 | two-sided | 38 | 38 | 28 | 10 | 0 | 0 | 0 | 0 | 9 | 109 µs | 9.5 ms |
| ILL/KLE-cbv | lltp-copies-10: intuitionistic auto j1 | two-sided | 38 | 37 | 28 | 9 | 0 | 0 | 1 | 0 | 8 | 73 µs | 10.3 ms |
| ILL/Non-theorems | lltp-copies-10: intuitionistic auto j1 | two-sided | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | – | – |
| ILL/petri-nets/MCC | lltp-copies-10: intuitionistic auto j1 | horn | 171 | 171 | 171 | 0 | 0 | 0 | 0 | 0 | 0 | 180 µs | 1.81 s |
| ILL/ILLTP-LCL-01 | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 255 µs | 393 µs |
| ILL/ILLTP-LCL-cbn | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 162 µs | 293 µs |
| ILL/ILLTP-LCL-cbv | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 172 µs | 331 µs |
| ILL/ILLTP-SYJ-01 | lltp-default: intuitionistic auto j16 pool after 0.1s | horn, inverse, two-sided | 252 | 136 | 67 | 69 | 0 | 88 | 0 | 28 | 4 | 18.5 ms | 18.82 s |
| ILL/ILLTP-SYJ-cbn | lltp-default: intuitionistic auto j16 pool after 0.1s | horn, inverse, two-sided | 252 | 165 | 85 | 80 | 0 | 61 | 0 | 26 | 4 | 825 µs | 9.79 s |
| ILL/ILLTP-SYJ-cbv | lltp-default: intuitionistic auto j16 pool after 0.1s | inverse, two-sided | 252 | 153 | 81 | 72 | 0 | 84 | 0 | 15 | 4 | 7.3 ms | 32.36 s |
| ILL/ILLTP-SYN-01 | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 19 | 19 | 7 | 12 | 0 | 0 | 0 | 0 | 2 | 134 µs | 6.3 ms |
| ILL/ILLTP-SYN-cbn | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 19 | 19 | 6 | 13 | 0 | 0 | 0 | 0 | 3 | 137 µs | 2.5 ms |
| ILL/ILLTP-SYN-cbv | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 19 | 19 | 7 | 12 | 0 | 0 | 0 | 0 | 2 | 118 µs | 2.4 ms |
| ILL/KLE-01 | lltp-default: intuitionistic auto j16 pool after 0.1s | inverse, two-sided | 88 | 87 | 76 | 11 | 1 | 0 | 0 | 0 | 11 | 135 µs | 684.9 ms |
| ILL/KLE-IMP-CONJ/ALT | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 27 | 27 | 27 | 0 | 0 | 0 | 0 | 0 | 0 | 101 µs | 2.9 ms |
| ILL/KLE-IMP-CONJ | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 222 | 222 | 222 | 0 | 0 | 0 | 0 | 0 | 0 | 119 µs | 31.0 ms |
| ILL/KLE-IMP-CONJ/NON-THEOREMS | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 22 | 22 | 0 | 22 | 0 | 0 | 0 | 0 | 0 | 86 µs | 2.1 ms |
| ILL/KLE-cbn | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 88 | 88 | 76 | 12 | 0 | 0 | 0 | 0 | 11 | 136 µs | 163.3 ms |
| ILL/KLE-cbv | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 88 | 88 | 76 | 12 | 0 | 0 | 0 | 0 | 11 | 115 µs | 225.3 ms |
| ILL/Non-theorems | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 1 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | – | – |
| ILL/misc | lltp-default: intuitionistic auto j16 pool after 0.1s | two-sided | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 109 µs | 419 µs |
| ILL/petri-nets/MCC | lltp-default: intuitionistic auto j16 pool after 0.1s | horn | 3137 | 3069 | 3069 | 0 | 0 | 67 | 0 | 1 | 0 | 634 µs | 36.30 s |
| ILL/ILLTP-LCL-01 | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 142 µs | 230 µs |
| ILL/ILLTP-LCL-cbn | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 69 µs | 133 µs |
| ILL/ILLTP-LCL-cbv | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 105 µs | 200 µs |
| ILL/ILLTP-SYJ-01 | lltp-forward: intuitionistic auto j1 bias factors | horn, inverse, two-sided | 252 | 139 | 69 | 70 | 0 | 87 | 1 | 25 | 4 | 12.1 ms | 32.09 s |
| ILL/ILLTP-SYJ-cbn | lltp-forward: intuitionistic auto j1 bias factors | horn, inverse, two-sided | 252 | 170 | 86 | 84 | 0 | 59 | 0 | 23 | 4 | 465 µs | 16.92 s |
| ILL/ILLTP-SYJ-cbv | lltp-forward: intuitionistic auto j1 bias factors | inverse, two-sided | 252 | 162 | 86 | 76 | 0 | 78 | 0 | 12 | 4 | 13.4 ms | 80.96 s |
| ILL/ILLTP-SYN-01 | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 19 | 19 | 7 | 12 | 0 | 0 | 0 | 0 | 2 | 56 µs | 4.3 ms |
| ILL/ILLTP-SYN-cbn | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 19 | 19 | 6 | 13 | 0 | 0 | 0 | 0 | 3 | 46 µs | 1.1 ms |
| ILL/ILLTP-SYN-cbv | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 19 | 19 | 7 | 12 | 0 | 0 | 0 | 0 | 2 | 57 µs | 1.2 ms |
| ILL/KLE-01 | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 88 | 87 | 76 | 11 | 0 | 0 | 1 | 0 | 10 | 71 µs | 1.05 s |
| ILL/KLE-IMP-CONJ/ALT | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 27 | 27 | 27 | 0 | 0 | 0 | 0 | 0 | 0 | 52 µs | 1.4 ms |
| ILL/KLE-IMP-CONJ | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 222 | 222 | 222 | 0 | 0 | 0 | 0 | 0 | 0 | 60 µs | 17.4 ms |
| ILL/KLE-IMP-CONJ/NON-THEOREMS | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 22 | 22 | 0 | 22 | 0 | 0 | 0 | 0 | 0 | 39 µs | 945 µs |
| ILL/KLE-cbn | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 88 | 88 | 76 | 12 | 0 | 0 | 0 | 0 | 11 | 55 µs | 41.5 ms |
| ILL/KLE-cbv | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 88 | 87 | 76 | 11 | 0 | 0 | 1 | 0 | 10 | 67 µs | 88.3 ms |
| ILL/Non-theorems | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | – | – |
| ILL/misc | lltp-forward: intuitionistic auto j1 bias factors | two-sided | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 52 µs | 166 µs |
| ILL/petri-nets/MCC | lltp-forward: intuitionistic auto j1 bias factors | horn | 3137 | 3071 | 3071 | 0 | 0 | 57 | 0 | 9 | 0 | 405 µs | 37.79 s |
| ILL/ILLTP-LCL-01 | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 2 | 1 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 92 µs | 92 µs |
| ILL/ILLTP-LCL-cbn | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 147 µs | 240 µs |
| ILL/ILLTP-LCL-cbv | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 2 | 1 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 80 µs | 80 µs |
| ILL/ILLTP-SYJ-01 | lltp-intuitionistic: intuitionistic auto j1 | horn, two-sided | 252 | 34 | 10 | 24 | 0 | 4 | 189 | 25 | 3 | 96 µs | 3.9 ms |
| ILL/ILLTP-SYJ-cbn | lltp-intuitionistic: intuitionistic auto j1 | horn, two-sided | 252 | 38 | 13 | 25 | 0 | 4 | 186 | 24 | 4 | 167 µs | 5.8 ms |
| ILL/ILLTP-SYJ-cbv | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 252 | 43 | 19 | 24 | 0 | 23 | 174 | 12 | 3 | 85 µs | 3.87 s |
| ILL/ILLTP-SYN-01 | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 19 | 14 | 4 | 10 | 0 | 0 | 5 | 0 | 2 | 59 µs | 897 µs |
| ILL/ILLTP-SYN-cbn | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 19 | 18 | 6 | 12 | 0 | 0 | 1 | 0 | 3 | 102 µs | 1.7 ms |
| ILL/ILLTP-SYN-cbv | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 19 | 18 | 7 | 11 | 0 | 0 | 1 | 0 | 2 | 75 µs | 1.3 ms |
| ILL/KLE-01 | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 88 | 58 | 48 | 10 | 0 | 0 | 30 | 0 | 10 | 74 µs | 4.4 ms |
| ILL/KLE-IMP-CONJ/ALT | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 27 | 27 | 27 | 0 | 0 | 0 | 0 | 0 | 0 | 52 µs | 1.8 ms |
| ILL/KLE-IMP-CONJ | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 222 | 162 | 162 | 0 | 0 | 0 | 60 | 0 | 0 | 64 µs | 12.0 ms |
| ILL/KLE-IMP-CONJ/NON-THEOREMS | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 22 | 22 | 0 | 22 | 0 | 0 | 0 | 0 | 0 | 51 µs | 1.2 ms |
| ILL/KLE-cbn | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 88 | 76 | 66 | 10 | 0 | 0 | 12 | 0 | 10 | 99 µs | 7.9 ms |
| ILL/KLE-cbv | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 88 | 75 | 64 | 11 | 0 | 0 | 13 | 0 | 10 | 72 µs | 5.6 ms |
| ILL/Non-theorems | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | – | – |
| ILL/misc | lltp-intuitionistic: intuitionistic auto j1 | two-sided | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 73 µs | 301 µs |
| ILL/petri-nets/MCC | lltp-intuitionistic: intuitionistic auto j1 | horn | 3137 | 3071 | 3071 | 0 | 0 | 58 | 0 | 8 | 0 | 422 µs | 40.71 s |
| ILL/ILLTP-SYJ-01 | lltp-intuitionistic-generous: intuitionistic auto j1 | two-sided | 4 | 0 | 0 | 0 | 0 | 1 | 0 | 3 | 0 | – | – |
| ILL/ILLTP-SYJ-cbn | lltp-intuitionistic-generous: intuitionistic auto j1 | two-sided | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | – | – |
| ILL/ILLTP-SYJ-cbv | lltp-intuitionistic-generous: intuitionistic auto j1 | two-sided | 3 | 0 | 0 | 0 | 0 | 1 | 0 | 2 | 0 | – | – |
| ILL/petri-nets/MCC | lltp-intuitionistic-generous: intuitionistic auto j1 | horn | 19 | 19 | 19 | 0 | 0 | 0 | 0 | 0 | 0 | 286 µs | 40.1 ms |
| ILL/ILLTP-LCL-01 | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 2 | 1 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 91 µs | 91 µs |
| ILL/ILLTP-LCL-cbn | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 76 µs | 134 µs |
| ILL/ILLTP-LCL-cbv | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 2 | 1 | 0 | 1 | 0 | 0 | 1 | 0 | 0 | 72 µs | 72 µs |
| ILL/ILLTP-SYJ-01 | lltp-rarer: intuitionistic auto j1 bias rarer | horn, two-sided | 252 | 34 | 10 | 24 | 0 | 4 | 189 | 25 | 3 | 92 µs | 3.8 ms |
| ILL/ILLTP-SYJ-cbn | lltp-rarer: intuitionistic auto j1 bias rarer | horn, two-sided | 252 | 37 | 13 | 24 | 0 | 5 | 187 | 23 | 4 | 77 µs | 2.8 ms |
| ILL/ILLTP-SYJ-cbv | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 252 | 43 | 19 | 24 | 0 | 23 | 174 | 12 | 3 | 82 µs | 3.83 s |
| ILL/ILLTP-SYN-01 | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 19 | 14 | 4 | 10 | 0 | 0 | 5 | 0 | 2 | 52 µs | 802 µs |
| ILL/ILLTP-SYN-cbn | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 19 | 18 | 6 | 12 | 0 | 0 | 1 | 0 | 3 | 44 µs | 919 µs |
| ILL/ILLTP-SYN-cbv | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 19 | 18 | 7 | 11 | 0 | 0 | 1 | 0 | 2 | 59 µs | 1.1 ms |
| ILL/KLE-01 | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 88 | 58 | 48 | 10 | 0 | 0 | 30 | 0 | 10 | 65 µs | 3.9 ms |
| ILL/KLE-IMP-CONJ/ALT | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 27 | 27 | 27 | 0 | 0 | 0 | 0 | 0 | 0 | 50 µs | 1.4 ms |
| ILL/KLE-IMP-CONJ | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 222 | 162 | 162 | 0 | 0 | 0 | 60 | 0 | 0 | 56 µs | 9.4 ms |
| ILL/KLE-IMP-CONJ/NON-THEOREMS | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 22 | 22 | 0 | 22 | 0 | 0 | 0 | 0 | 0 | 43 µs | 1.0 ms |
| ILL/KLE-cbn | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 88 | 76 | 66 | 10 | 0 | 0 | 12 | 0 | 10 | 57 µs | 4.7 ms |
| ILL/KLE-cbv | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 88 | 75 | 64 | 11 | 0 | 0 | 13 | 0 | 10 | 63 µs | 5.0 ms |
| ILL/Non-theorems | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | – | – |
| ILL/misc | lltp-rarer: intuitionistic auto j1 bias rarer | two-sided | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 65 µs | 199 µs |
| ILL/petri-nets/MCC | lltp-rarer: intuitionistic auto j1 bias rarer | horn | 3137 | 3071 | 3071 | 0 | 0 | 58 | 0 | 8 | 0 | 421 µs | 40.74 s |
| ILL/ILLTP-SYJ-01 | lltp-recursion: intuitionistic auto j1 | two-sided | 22 | 0 | 0 | 0 | 0 | 20 | 0 | 2 | 0 | – | – |
| ILL/ILLTP-SYJ-cbn | lltp-recursion: intuitionistic auto j1 | two-sided | 22 | 0 | 0 | 0 | 0 | 20 | 0 | 2 | 0 | – | – |
| ILL/ILLTP-SYJ-cbv | lltp-recursion: intuitionistic auto j1 | two-sided | 22 | 0 | 0 | 0 | 0 | 22 | 0 | 0 | 0 | – | – |
| ILL/petri-nets/MCC | lltp-recursion: intuitionistic auto j1 | horn | 929 | 895 | 895 | 0 | 0 | 32 | 0 | 2 | 0 | 3.5 ms | 18.27 s |
| ILL/petri-nets/MCC | lltp-recursion-generous: intuitionistic auto j1 | horn | 9 | 9 | 9 | 0 | 0 | 0 | 0 | 0 | 0 | 2.6 ms | 31.8 ms |
| 3-partition-no | long-1: classical auto j1 | focus | 1 | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 443 µs | 443 µs |
| partition-no | long-1: classical auto j1 | focus | 2 | 1 | 0 | 1 | 0 | 1 | 0 | 0 | 0 | 441 µs | 441 µs |
| partition-yes | long-1: classical auto j1 | focus | 2 | 1 | 1 | 0 | 0 | 1 | 0 | 0 | 0 | 215 µs | 215 µs |
| counter | long-1: classical auto j1 | horn | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 62 µs | 118 µs |
| mix | long-2: mix auto j1 | inverse | 1 | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 273.0 ms | 273.0 ms |
| wide-m3 | long-2: classical auto j1 | focus | 1 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 149 µs | 149 µs |
| wide-m4 | long-2: classical auto j1 | focus | 1 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 136 µs | 136 µs |
| qbf | long-2: classical auto j1 | focus | 2 | 1 | 0 | 1 | 0 | 0 | 0 | 1 | 0 | 90.5 ms | 90.5 ms |
| 3-partition-yes | parallel: classical auto j1 | focus | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 105 µs | 408 µs |
| 3-partition-yes | parallel: classical auto j2 | focus | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 254 µs | 970 µs |
| 3-partition-yes | parallel: classical auto j4 | focus | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 297 µs | 1.1 ms |
| 3-partition-yes | parallel: classical auto j8 | focus | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 378 µs | 1.5 ms |
| 3-partition-yes | parallel: classical auto j16 | focus | 4 | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 607 µs | 2.4 ms |
| 3-partition-no | parallel: classical auto j1 | focus | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 428 µs | 814 µs |
| 3-partition-no | parallel: classical auto j2 | focus | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 559 µs | 1.1 ms |
| 3-partition-no | parallel: classical auto j4 | focus | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 493 µs | 923 µs |
| 3-partition-no | parallel: classical auto j8 | focus | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 543 µs | 1.1 ms |
| 3-partition-no | parallel: classical auto j16 | focus | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 684 µs | 1.3 ms |
| partition-yes | parallel: classical auto j1 | focus | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 281 µs | 62.82 s |
| partition-yes | parallel: classical auto j2 | focus | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 603 µs | 68.12 s |
| partition-yes | parallel: classical auto j4 | focus | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 585 µs | 72.33 s |
| partition-yes | parallel: classical auto j8 | focus | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 473 µs | 76.79 s |
| partition-yes | parallel: classical auto j16 | focus | 5 | 5 | 5 | 0 | 0 | 0 | 0 | 0 | 0 | 794 µs | 83.19 s |
| partition-no | parallel: classical auto j1 | focus | 4 | 3 | 0 | 3 | 0 | 1 | 0 | 0 | 0 | 577 µs | 3.62 s |
| partition-no | parallel: classical auto j2 | focus | 4 | 3 | 0 | 3 | 0 | 1 | 0 | 0 | 0 | 766 µs | 2.08 s |
| partition-no | parallel: classical auto j4 | focus | 4 | 3 | 0 | 3 | 0 | 1 | 0 | 0 | 0 | 573 µs | 1.21 s |
| partition-no | parallel: classical auto j8 | focus | 4 | 3 | 0 | 3 | 0 | 1 | 0 | 0 | 0 | 592 µs | 776.6 ms |
| partition-no | parallel: classical auto j16 | focus | 4 | 3 | 0 | 3 | 0 | 1 | 0 | 0 | 0 | 824 µs | 578.0 ms |
| qbf | parallel: classical auto j1 | focus | 20 | 19 | 3 | 16 | 0 | 0 | 0 | 1 | 0 | 42.2 ms | 212.64 s |
| qbf | parallel: classical auto j2 | focus | 20 | 14 | 3 | 11 | 0 | 0 | 0 | 6 | 0 | 23.9 ms | 13.93 s |
| qbf | parallel: classical auto j4 | focus | 20 | 14 | 3 | 11 | 0 | 0 | 0 | 6 | 0 | 22.3 ms | 13.93 s |
| qbf | parallel: classical auto j8 | focus | 20 | 14 | 3 | 11 | 0 | 0 | 0 | 6 | 0 | 24.0 ms | 13.93 s |
| qbf | parallel: classical auto j16 | focus | 20 | 14 | 3 | 11 | 0 | 0 | 0 | 6 | 0 | 22.1 ms | 13.93 s |
| mix | parallel: mix auto j1 | inverse | 4 | 4 | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 291.7 ms | 1.17 s |
| mix | parallel: mix auto j2 | focus | 4 | 3 | 0 | 3 | 1 | 0 | 0 | 0 | 0 | 6.28 s | 80.26 s |
| mix | parallel: mix auto j4 | focus | 4 | 3 | 0 | 3 | 1 | 0 | 0 | 0 | 0 | 6.73 s | 85.88 s |
| mix | parallel: mix auto j8 | focus | 4 | 3 | 0 | 3 | 1 | 0 | 0 | 0 | 0 | 8.42 s | 101.88 s |
| mix | parallel: mix auto j16 | focus | 4 | 3 | 0 | 3 | 1 | 0 | 0 | 0 | 0 | 10.48 s | 128.47 s |
| counter | parallel: classical auto j1 | horn | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 71 µs | 413 µs |
| counter | parallel: classical auto j2 | horn | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 103 µs | 622 µs |
| counter | parallel: classical auto j4 | horn | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 99 µs | 573 µs |
| counter | parallel: classical auto j8 | horn | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 99 µs | 614 µs |
| counter | parallel: classical auto j16 | horn | 6 | 6 | 6 | 0 | 0 | 0 | 0 | 0 | 0 | 110 µs | 609 µs |
| counter-over | parallel: classical auto j1 | horn | 6 | 6 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 82 µs | 485 µs |
| counter-over | parallel: classical auto j2 | horn | 6 | 6 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 118 µs | 647 µs |
| counter-over | parallel: classical auto j4 | horn | 6 | 6 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 105 µs | 602 µs |
| counter-over | parallel: classical auto j8 | horn | 6 | 6 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 101 µs | 611 µs |
| counter-over | parallel: classical auto j16 | horn | 6 | 6 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 111 µs | 637 µs |
| wide-m3 | parallel: classical auto j1 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 155 µs | 481 µs |
| wide-m3 | parallel: classical auto j2 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 360 µs | 1.0 ms |
| wide-m3 | parallel: classical auto j4 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 342 µs | 1.0 ms |
| wide-m3 | parallel: classical auto j8 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 458 µs | 1.5 ms |
| wide-m3 | parallel: classical auto j16 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 622 µs | 1.8 ms |
| wide-m4 | parallel: classical auto j1 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 163 µs | 479 µs |
| wide-m4 | parallel: classical auto j2 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 315 µs | 1.0 ms |
| wide-m4 | parallel: classical auto j4 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 383 µs | 1.2 ms |
| wide-m4 | parallel: classical auto j8 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 508 µs | 1.6 ms |
| wide-m4 | parallel: classical auto j16 | focus | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 714 µs | 2.1 ms |
| 3-partition-mll-no | parallel-net: classical net j1 | net | 3 | 3 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 1.0 ms | 3.1 ms |
| 3-partition-mll-no | parallel-net: classical net j2 | net | 3 | 3 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 1.1 ms | 2.9 ms |
| 3-partition-mll-no | parallel-net: classical net j4 | net | 3 | 3 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 1.1 ms | 3.5 ms |
| 3-partition-mll-no | parallel-net: classical net j8 | net | 3 | 3 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 1.3 ms | 3.9 ms |
| 3-partition-mll-no | parallel-net: classical net j16 | net | 3 | 3 | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 1.4 ms | 4.3 ms |
| partition-table | parallel-net: classical net j1 | net | 13 | 13 | 7 | 6 | 0 | 0 | 0 | 0 | 0 | 1.8 ms | 5.34 s |
| partition-table | parallel-net: classical net j2 | net | 13 | 13 | 7 | 6 | 0 | 0 | 0 | 0 | 0 | 1.2 ms | 1.66 s |
| partition-table | parallel-net: classical net j4 | net | 13 | 13 | 7 | 6 | 0 | 0 | 0 | 0 | 0 | 1.5 ms | 1.38 s |
| partition-table | parallel-net: classical net j8 | net | 13 | 13 | 7 | 6 | 0 | 0 | 0 | 0 | 0 | 2.2 ms | 99.7 ms |
| partition-table | parallel-net: classical net j16 | net | 13 | 13 | 7 | 6 | 0 | 0 | 0 | 0 | 0 | 3.2 ms | 53.1 ms |
| wide-m1 | period-16: classical net j1 period 16 | net | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 428.9 ms | 435.4 ms |
| wide-m2 | period-16: classical net j1 period 16 | net | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 421.7 ms | 428.3 ms |
| 3-partition-mll-no | period-16: classical net j1 period 16 | net | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 1.2 ms | 1.5 ms |
| partition-yes | period-16: classical net j1 period 16 | net | 1 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 2.8 ms | 2.8 ms |
| partition-no | period-16: classical net j1 period 16 | net | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 24.0 ms | 26.3 ms |
| wide-m1 | period-1: classical net j1 period 1 | net | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 1.27 s | 1.29 s |
| wide-m2 | period-1: classical net j1 period 1 | net | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 1.27 s | 1.29 s |
| 3-partition-mll-no | period-1: classical net j1 period 1 | net | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 720 µs | 1.0 ms |
| partition-yes | period-1: classical net j1 period 1 | net | 1 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1.8 ms | 1.8 ms |
| partition-no | period-1: classical net j1 period 1 | net | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 10.2 ms | 11.9 ms |
| wide-m1 | period-2: classical net j1 period 2 | net | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 818.4 ms | 831.3 ms |
| wide-m2 | period-2: classical net j1 period 2 | net | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 817.7 ms | 830.2 ms |
| 3-partition-mll-no | period-2: classical net j1 period 2 | net | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 741 µs | 985 µs |
| partition-yes | period-2: classical net j1 period 2 | net | 1 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 1.5 ms | 1.5 ms |
| partition-no | period-2: classical net j1 period 2 | net | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 8.4 ms | 9.7 ms |
| wide-m1 | period-8: classical net j1 period 8 | net | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 488.9 ms | 496.7 ms |
| wide-m2 | period-8: classical net j1 period 8 | net | 2 | 2 | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 483.1 ms | 490.3 ms |
| 3-partition-mll-no | period-8: classical net j1 period 8 | net | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 757 µs | 1.0 ms |
| partition-yes | period-8: classical net j1 period 8 | net | 1 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 5.6 ms | 5.6 ms |
| partition-no | period-8: classical net j1 period 8 | net | 2 | 2 | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 24.7 ms | 26.3 ms |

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
| ILL/ILLTP-SYJ-cbv | lltp-all-cores: intuitionistic auto j16 | 2 | 13451221 | 11663046 | 7995795 | 1281552 | 0 | 0 |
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
| ILL/ILLTP-SYJ-01 | lltp-default: intuitionistic auto j16 pool after 0.1s | 136 | 105419302 | 64764728 | 88985036 | 8149536 | 0 | 0 |
| ILL/ILLTP-SYJ-cbn | lltp-default: intuitionistic auto j16 pool after 0.1s | 165 | 37753834 | 15420257 | 26824001 | 6175044 | 0 | 0 |
| ILL/ILLTP-SYJ-cbv | lltp-default: intuitionistic auto j16 pool after 0.1s | 153 | 279036100 | 213031138 | 234976499 | 16520990 | 0 | 0 |
| ILL/ILLTP-SYN-01 | lltp-default: intuitionistic auto j16 pool after 0.1s | 19 | 27766 | 9512 | 16890 | 1189 | 0 | 0 |
| ILL/ILLTP-SYN-cbn | lltp-default: intuitionistic auto j16 pool after 0.1s | 19 | 595 | 248 | 189 | 228 | 0 | 0 |
| ILL/ILLTP-SYN-cbv | lltp-default: intuitionistic auto j16 pool after 0.1s | 19 | 934 | 807 | 352 | 257 | 0 | 0 |
| ILL/KLE-01 | lltp-default: intuitionistic auto j16 pool after 0.1s | 87 | 5818590 | 2782164 | 4894102 | 51243 | 0 | 0 |
| ILL/KLE-IMP-CONJ/ALT | lltp-default: intuitionistic auto j16 pool after 0.1s | 27 | 122 | 145 | 0 | 98 | 0 | 0 |
| ILL/KLE-IMP-CONJ | lltp-default: intuitionistic auto j16 pool after 0.1s | 222 | 26036 | 13152 | 12564 | 6583 | 0 | 0 |
| ILL/KLE-IMP-CONJ/NON-THEOREMS | lltp-default: intuitionistic auto j16 pool after 0.1s | 22 | 36 | 34 | 0 | 36 | 0 | 0 |
| ILL/KLE-cbn | lltp-default: intuitionistic auto j16 pool after 0.1s | 88 | 1388864 | 914173 | 1175354 | 9304 | 0 | 0 |
| ILL/KLE-cbv | lltp-default: intuitionistic auto j16 pool after 0.1s | 88 | 1486534 | 1526701 | 1259721 | 10429 | 0 | 0 |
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
| 3-partition-yes | parallel: classical auto j2 | 4 | 52 | 296 | 0 | 52 | 0 | 0 |
| 3-partition-yes | parallel: classical auto j4 | 4 | 99 | 558 | 0 | 62 | 0 | 0 |
| 3-partition-yes | parallel: classical auto j8 | 4 | 186 | 951 | 16 | 115 | 0 | 0 |
| 3-partition-yes | parallel: classical auto j16 | 4 | 328 | 1812 | 41 | 199 | 0 | 0 |
| 3-partition-no | parallel: classical auto j1 | 2 | 1894 | 6088 | 1446 | 448 | 0 | 0 |
| 3-partition-no | parallel: classical auto j2 | 2 | 1914 | 6150 | 1462 | 448 | 0 | 0 |
| 3-partition-no | parallel: classical auto j4 | 2 | 2281 | 7449 | 1716 | 448 | 0 | 0 |
| 3-partition-no | parallel: classical auto j8 | 2 | 2528 | 8190 | 1920 | 448 | 0 | 0 |
| 3-partition-no | parallel: classical auto j16 | 2 | 2746 | 8738 | 2121 | 448 | 0 | 0 |
| partition-yes | parallel: classical auto j1 | 5 | 38546799 | 387076933 | 33786817 | 1098638 | 0 | 0 |
| partition-yes | parallel: classical auto j2 | 5 | 76947047 | 771910867 | 67452136 | 1098642 | 0 | 0 |
| partition-yes | parallel: classical auto j4 | 5 | 152290625 | 1521181011 | 133551600 | 1098722 | 0 | 0 |
| partition-yes | parallel: classical auto j8 | 5 | 275427048 | 2594056971 | 242791079 | 1098794 | 0 | 0 |
| partition-yes | parallel: classical auto j16 | 5 | 442697033 | 3972197720 | 391933692 | 1108651 | 0 | 0 |
| partition-no | parallel: classical auto j1 | 3 | 4252557 | 27627908 | 3720792 | 531765 | 0 | 0 |
| partition-no | parallel: classical auto j2 | 3 | 4634135 | 30224690 | 4046822 | 531765 | 0 | 0 |
| partition-no | parallel: classical auto j4 | 3 | 5123077 | 33264513 | 4469301 | 531765 | 0 | 0 |
| partition-no | parallel: classical auto j8 | 3 | 5249411 | 33569266 | 4588135 | 531765 | 0 | 0 |
| partition-no | parallel: classical auto j16 | 3 | 5960695 | 37348611 | 5220101 | 531765 | 0 | 0 |
| qbf | parallel: classical auto j1 | 19 | 258912034 | 1596527780 | 28181763 | 7813436 | 0 | 0 |
| qbf | parallel: classical auto j2 | 14 | 27118941 | 148801396 | 2702176 | 2635113 | 0 | 0 |
| qbf | parallel: classical auto j4 | 14 | 27115602 | 148796326 | 2702178 | 2631774 | 0 | 0 |
| qbf | parallel: classical auto j8 | 14 | 27117543 | 148799287 | 2702177 | 2633715 | 0 | 0 |
| qbf | parallel: classical auto j16 | 14 | 27117478 | 148799186 | 2702175 | 2633650 | 0 | 0 |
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
| partition-table | parallel-net: classical net j2 | 13 | 1292756 | 0 | 0 | 0 | 1399900 | 460255 |
| partition-table | parallel-net: classical net j4 | 13 | 2011630 | 0 | 0 | 0 | 2213034 | 670263 |
| partition-table | parallel-net: classical net j8 | 13 | 70102 | 0 | 0 | 0 | 141248 | 90638 |
| partition-table | parallel-net: classical net j16 | 13 | 28470 | 0 | 0 | 0 | 111249 | 44511 |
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
| partition-yes/4 | 82 µs ✓ | 1.9 ms ✓ | 77 µs ✓ |  |  |  |  |  |  | 2.8 ms ✓ | 1.8 ms ✓ | 1.5 ms ✓ | 5.6 ms ✓ |
| partition-yes/5 | 112 µs ✓ | 28.6 ms ✓ | 95 µs ✓ |  | 133 µs ✓ | 309 µs ✓ | 318 µs ✓ | 420 µs ✓ | 668 µs ✓ |  |  |  |  |
| partition-yes/6 | 147 µs ✓ | 542.6 ms ✓ | 138 µs ✓ |  | 190 µs ✓ | 410 µs ✓ | 378 µs ✓ | 395 µs ✓ | 703 µs ✓ |  |  |  |  |
| partition-yes/12 | 13.0 ms ✓ | > 60 s | 12.5 ms ✓ |  |  |  |  |  |  |  |  |  |  |
| partition-yes/20 | 423.5 ms ✓ | > 60 s | 411.0 ms ✓ |  | 387.5 ms ✓ | 404.2 ms ✓ | 424.6 ms ✓ | 417.6 ms ✓ | 255.2 ms ✓ |  |  |  |  |
| partition-yes/7 |  |  | 207 µs ✓ | 215 µs ✓ | 281 µs ✓ | 603 µs ✓ | 585 µs ✓ | 473 µs ✓ | 794 µs ✓ |  |  |  |  |
| partition-yes/16 |  |  | 134.6 ms ✓ |  |  |  |  |  |  |  |  |  |  |
| partition-yes/24 |  |  | 70.73 s ✓ |  | 62.43 s ✓ | 67.72 s ✓ | 71.91 s ✓ | 76.37 s ✓ | 82.94 s ✓ |  |  |  |  |
| partition-yes/28 |  |  | > 300 s | > 1200 s |  |  |  |  |  |  |  |  |  |

## partition-no

| problem | engines: classical focus j1 | engines: classical net j1 | families: classical auto j1 | long-1: classical auto j1 | parallel: classical auto j1 | parallel: classical auto j2 | parallel: classical auto j4 | parallel: classical auto j8 | parallel: classical auto j16 | period-16: classical net j1 period 16 | period-1: classical net j1 period 1 | period-2: classical net j1 period 2 | period-8: classical net j1 period 8 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| partition-no/3 | 89 µs ✗ | 1.6 ms ✗ | 111 µs ✗ |  |  |  |  |  |  | 2.3 ms ✗ | 1.6 ms ✗ | 1.3 ms ✗ | 1.6 ms ✗ |
| partition-no/4 | 154 µs ✗ | 10.3 ms ✗ | 163 µs ✗ |  | 226 µs ✗ | 397 µs ✗ | 350 µs ✗ | 468 µs ✗ | 705 µs ✗ | 24.0 ms ✗ | 10.2 ms ✗ | 8.4 ms ✗ | 24.7 ms ✗ |
| partition-no/9 | 81.3 ms ✗ | > 60 s | 78.7 ms ✗ |  |  |  |  |  |  |  |  |  |  |
| partition-no/12 | 3.60 s ✗ | > 60 s | 3.52 s ✗ |  | 3.62 s ✗ | 2.08 s ✗ | 1.21 s ✗ | 775.5 ms ✗ | 576.5 ms ✗ |  |  |  |  |
| partition-no/5 |  |  | 451 µs ✗ | 441 µs ✗ | 577 µs ✗ | 766 µs ✗ | 573 µs ✗ | 592 µs ✗ | 824 µs ✗ |  |  |  |  |
| partition-no/14 |  |  | > 300 s |  | > 120 s | > 120 s | > 120 s | > 120 s | > 120 s |  |  |  |  |
| partition-no/15 |  |  | > 300 s | > 1200 s |  |  |  |  |  |  |  |  |  |

## 3-partition-mll-yes

| problem | engines: classical focus j1 | engines: classical net j1 | families: classical auto j1 |
|---|--:|--:|--:|
| 3-partition-mll-yes/4 | 64 µs ✓ | 75 µs ✓ | 58 µs ✓ |
| 3-partition-mll-yes/6 | 61 µs ✓ | 105 µs ✓ | 64 µs ✓ |
| 3-partition-mll-yes/8 | 63 µs ✓ | 136 µs ✓ | 69 µs ✓ |
| 3-partition-mll-yes/12 | 60 µs ✓ | 221 µs ✓ | 71 µs ✓ |

## 3-partition-mll-no

| problem | engines: classical focus j1 | engines: classical net j1 | families: classical auto j1 | parallel-net: classical net j1 | parallel-net: classical net j2 | parallel-net: classical net j4 | parallel-net: classical net j8 | parallel-net: classical net j16 | period-16: classical net j1 period 16 | period-1: classical net j1 period 1 | period-2: classical net j1 period 2 | period-8: classical net j1 period 8 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 3-partition-mll-no/4 | 51 µs ✗ | 262 µs ✗ | 59 µs ✗ | 368 µs ✗ | 476 µs ✗ | 480 µs ✗ | 664 µs ✗ | 729 µs ✗ | 271 µs ✗ | 290 µs ✗ | 244 µs ✗ | 243 µs ✗ |
| 3-partition-mll-no/5 | 51 µs ✗ | 736 µs ✗ | 61 µs ✗ | 1.0 ms ✗ | 1.1 ms ✗ | 1.1 ms ✗ | 1.3 ms ✗ | 1.4 ms ✗ | 1.2 ms ✗ | 720 µs ✗ | 741 µs ✗ | 757 µs ✗ |
| 3-partition-mll-no/6 | 54 µs ✗ | 1.3 ms ✗ | 55 µs ✗ | 1.7 ms ✗ | 1.3 ms ✗ | 1.9 ms ✗ | 2.0 ms ✗ | 2.2 ms ✗ |  |  |  |  |
| 3-partition-mll-no/8 | 52 µs ✗ | 3.1 ms ✗ | 51 µs ✗ |  |  |  |  |  |  |  |  |  |

## wide-m1

| problem | engines: classical focus j1 | engines: classical net j1 | families: classical auto j1 | period-16: classical net j1 period 16 | period-1: classical net j1 period 1 | period-2: classical net j1 period 2 | period-8: classical net j1 period 8 |
|---|--:|--:|--:|--:|--:|--:|--:|
| wide-m1/8 | 56 µs ✓ | 63 µs ✓ | 60 µs ✓ |  |  |  |  |
| wide-m1/16 | 75 µs ✓ | 121 µs ✓ | 74 µs ✓ |  |  |  |  |
| wide-m1/24 | 97 µs ✓ | 219 µs ✓ | 96 µs ✓ |  |  |  |  |
| wide-m1/32 | 129 µs ✓ | 203 µs ✓ | 130 µs ✓ |  |  |  |  |
| wide-m1/256 | 3.5 ms ✓ | 9.2 ms ✓ | 3.2 ms ✓ | 6.5 ms ✓ | 19.7 ms ✓ | 12.9 ms ✓ | 7.8 ms ✓ |
| wide-m1/2048 | 213.7 ms ✓ | 599.6 ms ✓ | 202.9 ms ✓ | 428.9 ms ✓ | 1.27 s ✓ | 818.4 ms ✓ | 488.9 ms ✓ |

## wide-m2

| problem | engines: classical focus j1 | engines: classical net j1 | families: classical auto j1 | period-16: classical net j1 period 16 | period-1: classical net j1 period 1 | period-2: classical net j1 period 2 | period-8: classical net j1 period 8 |
|---|--:|--:|--:|--:|--:|--:|--:|
| wide-m2/8 | 67 µs ✓ | 64 µs ✓ | 57 µs ✓ |  |  |  |  |
| wide-m2/16 | 70 µs ✓ | 122 µs ✓ | 70 µs ✓ |  |  |  |  |
| wide-m2/24 | 93 µs ✓ | 230 µs ✓ | 93 µs ✓ |  |  |  |  |
| wide-m2/32 | 117 µs ✓ | 193 µs ✓ | 113 µs ✓ |  |  |  |  |
| wide-m2/256 | 2.9 ms ✓ | 9.2 ms ✓ | 2.7 ms ✓ | 6.5 ms ✓ | 19.4 ms ✓ | 12.4 ms ✓ | 7.3 ms ✓ |
| wide-m2/2048 | 204.1 ms ✓ | 594.0 ms ✓ | 186.5 ms ✓ | 421.7 ms ✓ | 1.27 s ✓ | 817.7 ms ✓ | 483.1 ms ✓ |

## wide-m3

| problem | engines: classical focus j1 | engines: classical net j1 | families: classical auto j1 | long-2: classical auto j1 | parallel: classical auto j1 | parallel: classical auto j2 | parallel: classical auto j4 | parallel: classical auto j8 | parallel: classical auto j16 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| wide-m3/12 | 67 µs ✓ | 93 µs ✓ | 63 µs ✓ |  |  |  |  |  |  |
| wide-m3/24 | 91 µs ✓ | 224 µs ✓ | 86 µs ✓ |  | 142 µs ✓ | 267 µs ✓ | 281 µs ✓ | 458 µs ✓ | 567 µs ✓ |
| wide-m3/30 | 109 µs ✓ | 190 µs ✓ | 99 µs ✓ |  | 155 µs ✓ | 410 µs ✓ | 342 µs ✓ | 421 µs ✓ | 622 µs ✓ |
| wide-m3/256 | 2.5 ms ✓ | 9.5 ms ✓ | 2.3 ms ✓ |  |  |  |  |  |  |
| wide-m3/2048 | 181.5 ms ✓ | 619.6 ms ✓ | 163.1 ms ✓ |  |  |  |  |  |  |
| wide-m3/36 |  |  | 124 µs ✓ | 149 µs ✓ | 184 µs ✓ | 360 µs ✓ | 379 µs ✓ | 609 µs ✓ | 655 µs ✓ |
| wide-m3/1024 |  |  | 39.4 ms ✓ |  |  |  |  |  |  |

## wide-m4

| problem | engines: classical focus j1 | engines: classical net j1 | families: classical auto j1 | long-2: classical auto j1 | parallel: classical auto j1 | parallel: classical auto j2 | parallel: classical auto j4 | parallel: classical auto j8 | parallel: classical auto j16 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| wide-m4/12 | 72 µs ✓ | 104 µs ✓ | 63 µs ✓ |  |  |  |  |  |  |
| wide-m4/24 | 91 µs ✓ | 235 µs ✓ | 88 µs ✓ |  |  |  |  |  |  |
| wide-m4/28 | 105 µs ✓ | 293 µs ✓ | 98 µs ✓ |  | 140 µs ✓ | 284 µs ✓ | 370 µs ✓ | 500 µs ✓ | 714 µs ✓ |
| wide-m4/256 | 2.4 ms ✓ | 9.8 ms ✓ | 2.2 ms ✓ |  |  |  |  |  |  |
| wide-m4/2048 | 168.3 ms ✓ | 645.3 ms ✓ | 152.4 ms ✓ |  |  |  |  |  |  |
| wide-m4/32 |  |  | 108 µs ✓ |  | 163 µs ✓ | 315 µs ✓ | 383 µs ✓ | 508 µs ✓ | 596 µs ✓ |
| wide-m4/36 |  |  | 122 µs ✓ | 136 µs ✓ | 176 µs ✓ | 417 µs ✓ | 423 µs ✓ | 542 µs ✓ | 753 µs ✓ |
| wide-m4/1024 |  |  | 37.0 ms ✓ |  |  |  |  |  |  |

## additive

| problem | engines: classical focus j1 | families: classical auto j1 |
|---|--:|--:|
| additive/8 | 717 µs ✓ | 356 µs ✓ |
| additive/12 | 32.3 ms ✓ | 11.2 ms ✓ |
| additive/14 | 341.3 ms ✓ | 58.4 ms ✓ |
| additive/16 | 5.45 s ✓ | 181.4 ms ✓ |

## partition-table

| problem | engines: classical focus j1 | engines: classical net j1 | parallel-net: classical net j1 | parallel-net: classical net j2 | parallel-net: classical net j4 | parallel-net: classical net j8 | parallel-net: classical net j16 |
|---|--:|--:|--:|--:|--:|--:|--:|
| partition-table/1-1 | 56 µs ✓ | 52 µs ✓ | 90 µs ✓ | 221 µs ✓ | 277 µs ✓ | 303 µs ✓ | 416 µs ✓ |
| partition-table/1-3 | 60 µs ✗ | 119 µs ✗ | 172 µs ✗ | 307 µs ✗ | 323 µs ✗ | 445 µs ✗ | 509 µs ✗ |
| partition-table/2-1-1 | 68 µs ✓ | 191 µs ✓ | 265 µs ✓ | 473 µs ✓ | 501 µs ✓ | 606 µs ✓ | 717 µs ✓ |
| partition-table/1-1-4 | 81 µs ✗ | 554 µs ✗ | 766 µs ✗ | 881 µs ✗ | 902 µs ✗ | 980 µs ✗ | 1.2 ms ✗ |
| partition-table/2-2-1-1 | 83 µs ✓ | 941 µs ✓ | 1.4 ms ✓ | 1.1 ms ✓ | 1.3 ms ✓ | 2.2 ms ✓ | 2.4 ms ✓ |
| partition-table/1-2-5 | 87 µs ✗ | 1.4 ms ✗ | 1.8 ms ✗ | 1.2 ms ✗ | 1.9 ms ✗ | 2.0 ms ✗ | 2.2 ms ✗ |
| partition-table/1-1-2-4 | 73 µs ✓ | 955 µs ✓ | 1.3 ms ✓ | 1.2 ms ✓ | 826 µs ✓ | 2.5 ms ✓ | 6.2 ms ✓ |
| partition-table/1-1-1-5 | 142 µs ✗ | 3.2 ms ✗ | 4.3 ms ✗ | 2.6 ms ✗ | 1.8 ms ✗ | 2.9 ms ✗ | 4.7 ms ✗ |
| partition-table/2-3-2-1 | 82 µs ✓ | 2.6 ms ✓ | 3.5 ms ✓ | 2.1 ms ✓ | 1.5 ms ✓ | 2.4 ms ✓ | 5.2 ms ✓ |
| partition-table/3-3-3-1 | 146 µs ✗ | 8.4 ms ✗ | 10.9 ms ✗ | 5.6 ms ✗ | 3.6 ms ✗ | 4.8 ms ✗ | 4.6 ms ✗ |
| partition-table/1-2-3-4-5-5 | 93 µs ✓ | 1.10 s ✓ | 1.11 s ✓ | 131.8 ms ✓ | 1.7 ms ✓ | 56.9 ms ✓ | 7.5 ms ✓ |
| partition-table/1-1-1-1-1-7 | 1.1 ms ✗ | 109.5 ms ✗ | 122.4 ms ✗ | 65.2 ms ✗ | 36.5 ms ✗ | 21.9 ms ✗ | 14.2 ms ✗ |
| partition-table/2-2-2-2-2-2-9-1 | 141 µs ✓ | 4.24 s ✓ | 4.09 s ✓ | 1.45 s ✓ | 1.33 s ✓ | 1.6 ms ✓ | 3.2 ms ✓ |

## cancellation

| problem | engines: classical focus j1 |
|---|--:|
| cancellation/3-partition-4 | 287 µs ✓ |

## 3-partition-yes

| problem | families: classical auto j1 | intuitionistic: intuitionistic auto j1 | parallel: classical auto j1 | parallel: classical auto j2 | parallel: classical auto j4 | parallel: classical auto j8 | parallel: classical auto j16 |
|---|--:|--:|--:|--:|--:|--:|--:|
| 3-partition-yes/4 | 72 µs ✓ | 74 µs ✓ | 105 µs ✓ | 209 µs ✓ | 266 µs ✓ | 378 µs ✓ | 649 µs ✓ |
| 3-partition-yes/6 | 67 µs ✓ | 80 µs ✓ | 105 µs ✓ | 253 µs ✓ | 298 µs ✓ | 342 µs ✓ | 531 µs ✓ |
| 3-partition-yes/8 | 73 µs ✓ | 84 µs ✓ | 101 µs ✓ | 254 µs ✓ | 297 µs ✓ | 422 µs ✓ | 589 µs ✓ |
| 3-partition-yes/12 | 81 µs ✓ | 92 µs ✓ | 97 µs ✓ | 254 µs ✓ | 252 µs ✓ | 344 µs ✓ | 607 µs ✓ |

## 3-partition-no

| problem | families: classical auto j1 | intuitionistic: intuitionistic auto j1 | long-1: classical auto j1 | parallel: classical auto j1 | parallel: classical auto j2 | parallel: classical auto j4 | parallel: classical auto j8 | parallel: classical auto j16 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| 3-partition-no/4 | 290 µs ✗ | 313 µs ✗ |  | 386 µs ✗ | 497 µs ✗ | 493 µs ✗ | 543 µs ✗ | 684 µs ✗ |
| 3-partition-no/5 | 334 µs ✗ |  | 443 µs ✗ | 428 µs ✗ | 559 µs ✗ | 430 µs ✗ | 518 µs ✗ | 655 µs ✗ |

## qbf

| problem | families: classical auto j1 | long-2: classical auto j1 | parallel: classical auto j1 | parallel: classical auto j2 | parallel: classical auto j4 | parallel: classical auto j8 | parallel: classical auto j16 |
|---|--:|--:|--:|--:|--:|--:|--:|
| qbf/8#0 | 139 µs ✗ |  |  |  |  |  |  |
| qbf/8#1 | 153 µs ✗ |  |  |  |  |  |  |
| qbf/8#2 | 154 µs ✓ |  |  |  |  |  |  |
| qbf/8#3 | 144 µs ✗ |  |  |  |  |  |  |
| qbf/12#0 | 1.2 ms ✓ |  |  |  |  |  |  |
| qbf/12#1 | 371 µs ✗ |  |  |  |  |  |  |
| qbf/12#2 | 578 µs ✓ |  |  |  |  |  |  |
| qbf/12#3 | 296 µs ✗ |  |  |  |  |  |  |
| qbf/16#0 | 5.4 ms ✓ |  | 7.5 ms ✓ | 7.6 ms ✓ | 8.0 ms ✓ | 8.2 ms ✓ | 8.5 ms ✓ |
| qbf/16#1 | 1.1 ms ✗ |  | 1.5 ms ✗ | 1.4 ms ✗ | 1.4 ms ✗ | 1.6 ms ✗ | 1.8 ms ✗ |
| qbf/16#2 | 1.5 ms ✗ |  | 2.2 ms ✗ | 2.1 ms ✗ | 2.2 ms ✗ | 2.3 ms ✗ | 2.5 ms ✗ |
| qbf/16#3 | 4.8 ms ✓ |  | 6.7 ms ✓ | 7.0 ms ✓ | 7.3 ms ✓ | 7.3 ms ✓ | 7.6 ms ✓ |
| qbf/20#0 | 4.9 ms ✗ |  | 6.9 ms ✗ | 4.9 ms ✗ | 5.1 ms ✗ | 5.3 ms ✗ | 5.4 ms ✗ |
| qbf/20#1 | 7.7 ms ✗ |  | 10.4 ms ✗ | 8.0 ms ✗ | 8.5 ms ✗ | 8.3 ms ✗ | 9.1 ms ✗ |
| qbf/20#2 | 27.4 ms ✓ |  | 37.8 ms ✓ | 55.4 ms ✓ | 48.0 ms ✓ | 47.2 ms ✓ | 48.8 ms ✓ |
| qbf/20#3 | 4.7 ms ✗ |  | 6.5 ms ✗ | 4.6 ms ✗ | 5.0 ms ✗ | 6.1 ms ✗ | 4.6 ms ✗ |
| qbf/24#0 | 88.6 ms ✗ | 90.5 ms ✗ | 106.1 ms ✗ | 98.8 ms ✗ | 99.0 ms ✗ | 95.4 ms ✗ | 100.6 ms ✗ |
| qbf/24#1 | 32.7 ms ✗ |  | 42.2 ms ✗ | 29.7 ms ✗ | 27.4 ms ✗ | 31.5 ms ✗ | 28.4 ms ✗ |
| qbf/24#2 | 22.8 ms ✗ |  | 32.0 ms ✗ | 23.9 ms ✗ | 22.3 ms ✗ | 24.0 ms ✗ | 22.1 ms ✗ |
| qbf/24#3 | 31.7 ms ✗ |  | 43.8 ms ✗ | 29.4 ms ✗ | 29.4 ms ✗ | 29.8 ms ✗ | 30.6 ms ✗ |
| qbf/32#0 | 480.2 ms ✗ |  |  |  |  |  |  |
| qbf/32#1 | 534.8 ms ✗ |  |  |  |  |  |  |
| qbf/32#2 | 987.2 ms ✗ |  |  |  |  |  |  |
| qbf/32#3 | 424.8 ms ✗ |  |  |  |  |  |  |
| qbf/40#0 | 10.35 s ✗ |  | 10.97 s ✗ | 6.59 s ✗ | 6.60 s ✗ | 6.54 s ✗ | 6.60 s ✗ |
| qbf/40#1 | 11.96 s ✗ |  | 12.04 s ✗ | 5.65 s ? memory | 5.58 s ? memory | 5.55 s ? memory | 5.55 s ? memory |
| qbf/40#2 | 13.62 s ✗ |  | 13.77 s ✗ | 5.55 s ? memory | 5.66 s ? memory | 5.63 s ? memory | 5.45 s ? memory |
| qbf/40#3 | 10.75 s ✗ |  | 10.87 s ✗ | 7.06 s ✗ | 7.06 s ✗ | 7.12 s ✗ | 7.06 s ✗ |
| qbf/44#0 | 44.91 s ✗ |  | 46.53 s ✗ | 8.23 s ? memory | 8.25 s ? memory | 8.28 s ? memory | 8.16 s ? memory |
| qbf/44#1 | 45.06 s ✗ |  | 47.64 s ✗ | 7.00 s ? memory | 6.94 s ? memory | 6.98 s ? memory | 7.07 s ? memory |
| qbf/44#2 | 65.14 s ✗ |  | 70.52 s ✗ | 4.95 s ? memory | 4.89 s ? memory | 4.94 s ? memory | 4.98 s ? memory |
| qbf/44#3 | 23.10 s ? memory |  | 25.06 s ? memory | 8.36 s ? memory | 8.32 s ? memory | 8.35 s ? memory | 8.35 s ? memory |
| qbf/48#0 | 70.50 s ? memory | 75.88 s ? memory |  |  |  |  |  |
| qbf/48#1 | 167.95 s ✗ |  |  |  |  |  |  |
| qbf/48#2 | 141.44 s ✗ |  |  |  |  |  |  |
| qbf/48#3 | 188.01 s ✗ |  |  |  |  |  |  |

## mix

| problem | families: mix auto j1 | long-2: mix auto j1 | parallel: mix auto j1 | parallel: mix auto j2 | parallel: mix auto j4 | parallel: mix auto j8 | parallel: mix auto j16 |
|---|--:|--:|--:|--:|--:|--:|--:|
| mix/4 | 315 µs ✗ |  |  |  |  |  |  |
| mix/6 | 11.0 ms ✗ |  |  |  |  |  |  |
| mix/8 | 252.7 ms ✗ |  | 280.7 ms ✗ | 842.1 ms ✗ | 925.5 ms ✗ | 1.16 s ✗ | 1.51 s ✗ |
| mix/9 | 254.6 ms ✗ |  | 289.9 ms ✗ | 6.28 s ✗ | 6.73 s ✗ | 8.42 s ✗ | 10.48 s ✗ |
| mix/10 | 258.6 ms ✗ |  | 291.7 ms ✗ | 73.14 s ✗ | 78.22 s ✗ | 92.30 s ✗ | 116.48 s ✗ |
| mix/11 | 266.7 ms ✗ | 273.0 ms ✗ | 309.8 ms ✗ | 120.00 s ✗ | 120.00 s ✗ | 120.00 s ✗ | 120.00 s ✗ |

## counter

| problem | families: classical auto j1 | intuitionistic: intuitionistic auto j1 | long-1: classical auto j1 | parallel: classical auto j1 | parallel: classical auto j2 | parallel: classical auto j4 | parallel: classical auto j8 | parallel: classical auto j16 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| counter/2 | 28 µs ✓ | 39 µs ✓ |  | 66 µs ✓ | 100 µs ✓ | 93 µs ✓ | 85 µs ✓ | 88 µs ✓ |
| counter/4 | 31 µs ✓ | 47 µs ✓ |  | 46 µs ✓ | 80 µs ✓ | 75 µs ✓ | 73 µs ✓ | 71 µs ✓ |
| counter/8 | 35 µs ✓ | 47 µs ✓ |  | 49 µs ✓ | 87 µs ✓ | 84 µs ✓ | 99 µs ✓ | 126 µs ✓ |
| counter/16 | 37 µs ✓ | 50 µs ✓ | 56 µs ✓ | 90 µs ✓ | 125 µs ✓ | 99 µs ✓ | 130 µs ✓ | 104 µs ✓ |
| counter/32 | 44 µs ✓ | 61 µs ✓ |  | 71 µs ✓ | 103 µs ✓ | 102 µs ✓ | 99 µs ✓ | 110 µs ✓ |
| counter/64 | 56 µs ✓ | 73 µs ✓ | 62 µs ✓ | 91 µs ✓ | 127 µs ✓ | 120 µs ✓ | 128 µs ✓ | 110 µs ✓ |

## counter-over

| problem | families: classical auto j1 | intuitionistic: intuitionistic auto j1 | parallel: classical auto j1 | parallel: classical auto j2 | parallel: classical auto j4 | parallel: classical auto j8 | parallel: classical auto j16 |
|---|--:|--:|--:|--:|--:|--:|--:|
| counter-over/2 | 31 µs ✗ | 35 µs ✗ | 68 µs ✗ | 87 µs ✗ | 81 µs ✗ | 91 µs ✗ | 111 µs ✗ |
| counter-over/4 | 34 µs ✗ | 41 µs ✗ | 77 µs ✗ | 118 µs ✗ | 112 µs ✗ | 95 µs ✗ | 117 µs ✗ |
| counter-over/8 | 37 µs ✗ | 44 µs ✗ | 92 µs ✗ | 90 µs ✗ | 94 µs ✗ | 89 µs ✗ | 83 µs ✗ |
| counter-over/16 | 44 µs ✗ | 48 µs ✗ | 66 µs ✗ | 109 µs ✗ | 98 µs ✗ | 112 µs ✗ | 94 µs ✗ |
| counter-over/32 | 47 µs ✗ | 52 µs ✗ | 82 µs ✗ | 119 µs ✗ | 112 µs ✗ | 123 µs ✗ | 129 µs ✗ |
| counter-over/64 | 49 µs ✗ | 56 µs ✗ | 100 µs ✗ | 124 µs ✗ | 105 µs ✗ | 101 µs ✗ | 103 µs ✗ |

## growing

| problem | families: classical auto j1 |
|---|--:|
| growing/16 | 235 µs ✗ |
| growing/64 | 801 µs ✗ |
| growing/256 | 18.2 ms ✗ |
| growing/1024 | 111.6 ms ✗ |

## chain

| problem | families: classical auto j1 | intuitionistic: intuitionistic auto j1 |
|---|--:|--:|
| chain/16 | 157 µs ✓ | 167 µs ✓ |
| chain/64 | 4.3 ms ✓ | 4.9 ms ✓ |
| chain/128 | 33.3 ms ✓ | 38.5 ms ✓ |
| chain/256 | 270.1 ms ✓ | 261.1 ms ✓ |

## lambek-fo

| problem | families: intuitionistic auto j1 |
|---|--:|
| lambek-fo/16#0 | 126 µs ✓ |
| lambek-fo/16#1 | 85 µs ✗ |
| lambek-fo/16#2 | 257 µs ✓ |
| lambek-fo/16#3 | 96 µs ✓ |
| lambek-fo/16#4 | 92 µs ✗ |
| lambek-fo/64#0 | 528 µs ✓ |
| lambek-fo/64#1 | 556 µs ✗ |
| lambek-fo/64#2 | 6.7 ms ✓ |
| lambek-fo/64#3 | 412 µs ✓ |
| lambek-fo/64#4 | 422 µs ✗ |
| lambek-fo/256#0 | 4.2 ms ✓ |
| lambek-fo/256#1 | 9.7 ms ✗ |
| lambek-fo/256#2 | 429.6 ms ✓ |
| lambek-fo/256#3 | 4.3 ms ✓ |
| lambek-fo/256#4 | 5.3 ms ✗ |
| lambek-fo/512#0 | 13.0 ms ? depth |
| lambek-fo/512#1 | 45.7 ms ✗ |
| lambek-fo/512#2 | 3.85 s ? depth |
| lambek-fo/512#3 | 17.5 ms ✓ |
| lambek-fo/512#4 | 23.4 ms ✗ † |

## chain-fo

| problem | families: classical auto j1 |
|---|--:|
| chain-fo/16#0 | 413 µs ✓ |
| chain-fo/16#1 | 372 µs ? bound |
| chain-fo/64#0 | 7.3 ms ✓ |
| chain-fo/64#1 | 6.8 ms ? bound |
| chain-fo/256#0 | 306.4 ms ✓ |
| chain-fo/256#1 | 273.4 ms ? bound |
| chain-fo/512#0 | 1.18 s ? depth |
| chain-fo/512#1 | 1.03 s ? depth |

## witness-fo

| problem | families: intuitionistic auto j1 |
|---|--:|
| witness-fo/4#0 | 67 µs ✓ |
| witness-fo/4#1 | 58 µs ✗ |
| witness-fo/4#2 | 59 µs ✓ |
| witness-fo/4#3 | 72 µs ✗ |
| witness-fo/8#0 | 73 µs ✓ |
| witness-fo/8#1 | 66 µs ✗ |
| witness-fo/8#2 | 65 µs ✓ |
| witness-fo/8#3 | 28.0 ms ✗ |
| witness-fo/10#0 | 74 µs ✓ |
| witness-fo/10#1 | 59 µs ✗ |
| witness-fo/10#2 | 72 µs ✓ |
| witness-fo/10#3 | 2.51 s ✗ |
| witness-fo/12#0 | 78 µs ✓ |
| witness-fo/12#1 | 66 µs ✗ |
| witness-fo/12#2 | 74 µs ✓ |
| witness-fo/12#3 | > 300 s |

## contraction

| problem | families: intuitionistic auto j1 |
|---|--:|
| contraction/2#0 | 61 µs ✓ |
| contraction/2#1 | 78 µs ? bound |
| contraction/4#0 | 156 µs ✓ |
| contraction/4#1 | 475 µs ? bound |
| contraction/8#0 | 64.7 ms ✓ |
| contraction/8#1 | 72.7 ms ✗ |

## pigeonhole

| problem | families: intuitionistic-affine auto j1 |
|---|--:|
| pigeonhole/2#0 | 83 µs ✓ |
| pigeonhole/2#1 | 47 µs ✗ |
| pigeonhole/3#0 | 939 µs ✓ |
| pigeonhole/3#1 | 88 µs ✗ |
| pigeonhole/4#0 | 37.8 ms ✓ |
| pigeonhole/4#1 | 290 µs ✗ |

## euler

| problem | families: intuitionistic auto j1 |
|---|--:|
| euler/5#0 | 64 µs ✓ |
| euler/5#1 | 159 µs ✗ |
| euler/6#0 | 71 µs ✓ |
| euler/6#1 | 314 µs ✗ |
| euler/8#0 | 77 µs ✓ |
| euler/8#1 | 1.6 ms ✗ |

## duplicate

| problem | families: intuitionistic auto j1 | families: classical auto j1 |
|---|--:|--:|
| duplicate/2#0 | 32 µs ✓ |  |
| duplicate/4#0 | 32 µs ✓ |  |
| duplicate/8#0 | 36 µs ✓ |  |
| duplicate/2#1 |  | 26 µs ✓ |
| duplicate/4#1 |  | 30 µs ✓ |
| duplicate/8#1 |  | 33 µs ✓ |

## reach-fo

| problem | families: intuitionistic auto j1 |
|---|--:|
| reach-fo/2#0 | 122 µs ✓ |
| reach-fo/2#1 | 136 µs ? bound |
| reach-fo/4#0 | 1.1 ms ✓ |
| reach-fo/4#1 | 1.5 ms ? bound |

## Problems/LCL

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| LCL181+1.p | 66 µs ✓ | 50 µs ✓ | 142 µs ✓ | 19 µs ✓ | 68 µs ✓ | 114 µs ✗ | 23 µs ✗ | 50 µs ✗ | 52 µs ✗ | 144 µs ✗ | 21 µs ✗ | 54 µs ✗ | 54 µs ✗ |
| LCL230+1.p | 70 µs ✓ | 43 µs ✓ | 134 µs ✓ | 17 µs ✓ | 52 µs ✓ | 89 µs ✗ | 23 µs ✗ | 48 µs ✗ | 44 µs ✗ | 77 µs ✗ | 22 µs ✗ | 46 µs ✗ | 46 µs ✗ |

## Problems/SYJ

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ101+1.p | 45 µs ✓ | 30 µs ✓ | 96 µs ✓ | 18 µs ✓ | 31 µs ✓ | 30 µs ✓ | 20 µs ✓ | 24 µs ✓ | 35 µs ✓ | 29 µs ✓ | 18 µs ✓ | 27 µs ✓ | 35 µs ✓ |
| SYJ102+1.p | 59 µs ✓ | 32 µs ✓ | 107 µs ✓ | 19 µs ✓ | 43 µs ✓ | 51 µs ✓ | 26 µs ✓ | 32 µs ✓ | 47 µs ✓ | 123 µs ✓ | 25 µs ✓ | 34 µs ✓ | 45 µs ✓ |
| SYJ103+1.p | 53 µs ✓ | 33 µs ✓ | 91 µs ✓ | 14 µs ✓ | 43 µs ✓ | 88 µs ✓ | 28 µs ✓ | 34 µs ✓ | 49 µs ✓ | 133 µs ✓ | 26 µs ✓ | 34 µs ✓ | 52 µs ✓ |
| SYJ104+1.p | 40 µs ✓ | 27 µs ✓ | 90 µs ✓ | 13 µs ✓ | 27 µs ✓ | 106 µs ✓ | 22 µs ✓ | 27 µs ✓ | 37 µs ✓ | 118 µs ✓ | 22 µs ✓ | 26 µs ✓ | 35 µs ✓ |
| SYJ106+1.p | 58 µs ✓ | 35 µs ✓ | 149 µs ✓ | 15 µs ✓ | 74 µs ✓ | 162 µs ✓ | 48 µs ✓ | 80 µs ✓ | 117 µs ✓ | 155 µs ✗ | 35 µs ✗ | 56 µs ✗ | 54 µs ✗ |

## SYJ105

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ105+1.002.p | 41 µs ✓ | 29 µs ✓ | 82 µs ✓ | 13 µs ✓ | 31 µs ✓ | 56 µs ✓ | 30 µs ✓ | 43 µs ✓ | 65 µs ✓ | 66 µs ✓ | 29 µs ✓ | 45 µs ✓ | 65 µs ✓ |
| SYJ105+1.003.p | 42 µs ✓ | 31 µs ✓ | 93 µs ✓ | 14 µs ✓ | 47 µs ✓ | 89 µs ✓ | 46 µs ✓ | 71 µs ✓ | 113 µs ✓ | 99 µs ✓ | 53 µs ✓ | 72 µs ✓ | 117 µs ✓ |
| SYJ105+1.004.p | 47 µs ✓ | 38 µs ✓ | 130 µs ✓ | 16 µs ✓ | 58 µs ✓ | 165 µs ✓ | 63 µs ✓ | 110 µs ✓ | 160 µs ✓ | 148 µs ✓ | 69 µs ✓ | 109 µs ✓ | 162 µs ✓ |

## SYJ107

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ107+1.001.p | 42 µs ✓ | 26 µs ✓ | 98 µs ✓ | 14 µs ✓ | 49 µs ✓ | 85 µs ✓ | 34 µs ✓ | 43 µs ✓ | 68 µs ✓ | 79 µs ✓ | 40 µs ✓ | 49 µs ✓ | 72 µs ✓ |
| SYJ107+1.002.p | 64 µs ✓ | 32 µs ✓ | 249 µs ✓ | 14 µs ✓ | 108 µs ✓ | 324 µs ✓ | 61 µs ✓ | 69 µs ✓ | 107 µs ✓ | 315 µs ✓ | 50 µs ✓ | 67 µs ✓ | 104 µs ✓ |
| SYJ107+1.003.p | 186 µs ✓ | 38 µs ✓ | 1.5 ms ✓ | 22 µs ✓ | 361 µs ✓ | 2.4 ms ✓ | 82 µs ✓ | 105 µs ✓ | 183 µs ✓ | 2.4 ms ✓ | 77 µs ✓ | 108 µs ✓ | 177 µs ✓ |
| SYJ107+1.004.p | 1.3 ms ✓ | 46 µs ✓ | 14.1 ms ✓ | 53 µs ✓ | 1.7 ms ✓ | 22.3 ms ✓ | 163 µs ✓ | 157 µs ✓ | 330 µs ✓ | 22.5 ms ✓ | 157 µs ✓ | 164 µs ✓ | 339 µs ✓ |

## SYJ201

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ201+1.001.p | 86 µs ✓ | 34 µs ✓ | 433 µs ✓ | 14 µs ✓ | 110 µs ✓ | 168 µs ✓ | 215 µs ✓ | 97 µs ✓ | 312 µs ✓ | 158 µs ✓ | 216 µs ✓ | 97 µs ✓ | 314 µs ✓ |
| SYJ201+1.002.p | 781 µs ✓ | 44 µs ✓ | 9.4 ms ✓ | 21 µs ✓ | 326 µs ✓ | 1.3 ms ✓ | 682 µs ✓ | 158 µs ✓ | 914 µs ✓ | 1.3 ms ✓ | 714 µs ✓ | 155 µs ✓ | 905 µs ✓ |
| SYJ201+1.003.p | 13.7 ms ✓ | 50 µs ✓ | 17.7 ms ✓ | 32 µs ✓ | 779 µs ✓ | 5.5 ms ✓ | 1.8 ms ✓ | 206 µs ✓ | 2.2 ms ✓ | 5.5 ms ✓ | 1.9 ms ✓ | 210 µs ✓ | 2.2 ms ✓ |
| SYJ201+1.004.p | 231.0 ms ✓ | 50 µs ✓ | 17.5 ms ✓ | 71 µs ✓ | 1.5 ms ✓ | 184.4 ms ✓ | 3.6 ms ✓ | 289 µs ✓ | 3.6 ms ✓ | 177.2 ms ✓ | 3.5 ms ✓ | 299 µs ✓ | 3.5 ms ✓ |
| SYJ201+1.005.p | 1.56 s ? memory | 67 µs ✓ | 19.2 ms ✓ | 18 µs unknown | 2.7 ms ✓ | 688.5 ms ✓ | 6.4 ms ✓ | 344 µs ✓ | 3.1 ms ✓ | 715.6 ms ✓ | 6.7 ms ✓ | 342 µs ✓ | 3.3 ms ✓ |
| SYJ201+1.006.p | 1.70 s ? memory | 58 µs ✓ | 18.2 ms ✓ | 13 µs unknown | 4.1 ms ✓ | > 2 s | 10.9 ms ✓ | 427 µs ✓ | 2.9 ms ✓ | > 2 s | 11.3 ms ✓ | 441 µs ✓ | 2.8 ms ✓ |
| SYJ201+1.007.p | > 2 s | 63 µs ✓ | 18.9 ms ✓ | 16 µs unknown | 6.4 ms ✓ | > 2 s | 17.5 ms ✓ | 524 µs ✓ | 3.1 ms ✓ | > 2 s | 17.5 ms ✓ | 527 µs ✓ | 3.1 ms ✓ |
| SYJ201+1.008.p | 1.07 s ? memory | 74 µs ✓ | 17.7 ms ✓ | 15 µs unknown | 9.5 ms ✓ | > 2 s | 27.1 ms ✓ | 628 µs ✓ | 3.5 ms ✓ | > 2 s | 26.8 ms ✓ | 648 µs ✓ | 3.5 ms ✓ |
| SYJ201+1.009.p | 1.16 s ? memory | 81 µs ✓ | 18.0 ms ✓ | 15 µs unknown | 13.9 ms ✓ | > 2 s | 39.5 ms ✓ | 750 µs ✓ | 4.1 ms ✓ | > 2 s | 39.9 ms ✓ | 748 µs ✓ | 4.1 ms ✓ |
| SYJ201+1.010.p | 1.26 s ? memory | 79 µs ✓ | 17.8 ms ✓ | 15 µs unknown | 18.8 ms ✓ | > 2 s | 56.1 ms ✓ | 844 µs ✓ | 5.0 ms ✓ | > 2 s | 55.3 ms ✓ | 773 µs ✓ | 4.9 ms ✓ |
| SYJ201+1.011.p | 1.50 s ? memory | 77 µs ✓ | 17.5 ms ✓ | 14 µs unknown | 25.3 ms ✓ | > 2 s | 77.0 ms ✓ | 906 µs ✓ | 5.8 ms ✓ | > 2 s | 77.1 ms ✓ | 887 µs ✓ | 5.8 ms ✓ |
| SYJ201+1.012.p | 1.57 s ? memory | 82 µs ✓ | 17.5 ms ✓ | 14 µs unknown | 34.1 ms ✓ | > 2 s | 103.6 ms ✓ | 1.1 ms ✓ | 6.8 ms ✓ | > 2 s | 103.8 ms ✓ | 1.1 ms ✓ | 6.9 ms ✓ |
| SYJ201+1.013.p | 1.77 s ? memory † | 83 µs ✓ | 17.8 ms ✓ | 15 µs unknown | 22.1 ms unknown † | > 2 s | 137.6 ms ✓ | 1.3 ms ✓ | 8.2 ms ✓ | > 2 s | 138.4 ms ✓ | 1.3 ms ✓ | 8.4 ms ✓ |
| SYJ201+1.014.p | > 2 s | 88 µs ✓ | 17.8 ms ✓ | 14 µs unknown | 24.7 ms unknown | > 2 s | 176.8 ms ✓ | 1.4 ms ✓ | 9.2 ms ✓ | > 2 s | 176.5 ms ✓ | 1.4 ms ✓ | 9.2 ms ✓ |
| SYJ201+1.015.p | > 2 s | 88 µs ✓ | 18.5 ms ✓ | 16 µs unknown | 30.5 ms unknown | > 2 s | 226.4 ms ✓ | 1.5 ms ✓ | 10.4 ms ✓ | > 2 s | 225.3 ms ✓ | 1.5 ms ✓ | 10.2 ms ✓ |
| SYJ201+1.016.p | 969.3 ms ? memory | 97 µs ✓ | 16.6 ms ✓ | 14 µs unknown | 37.0 ms unknown | > 2 s | 284.0 ms ✓ | 1.6 ms ✓ | 11.9 ms ✓ | > 2 s | 285.2 ms ✓ | 1.7 ms ✓ | 12.1 ms ✓ |
| SYJ201+1.017.p | 1.02 s ? memory | 97 µs ✓ | 16.9 ms ✓ | 15 µs unknown | 45.2 ms unknown | > 2 s | 352.1 ms ✓ | 1.8 ms ✓ | 14.2 ms ✓ | > 2 s | 352.9 ms ✓ | 1.8 ms ✓ | 14.1 ms ✓ |
| SYJ201+1.018.p | 1.09 s ? memory | 105 µs ✓ | 17.3 ms ✓ | 17 µs unknown | 53.8 ms unknown | > 2 s | 438.7 ms ✓ | 2.0 ms ✓ | 16.1 ms ✓ | > 2 s | 437.5 ms ✓ | 2.0 ms ✓ | 16.2 ms ✓ |
| SYJ201+1.019.p | 1.15 s ? memory | 107 µs ✓ | 16.6 ms ✓ | 14 µs unknown | 63.9 ms unknown | > 2 s | 528.1 ms ✓ | 2.2 ms ✓ | 18.9 ms ✓ | > 2 s | 531.3 ms ✓ † | 2.2 ms ✓ | 18.8 ms ✓ |
| SYJ201+1.020.p | 1.21 s ? memory | 119 µs ✓ | 16.1 ms ✓ | 13 µs unknown | 73.5 ms unknown | > 2 s | 639.7 ms ✓ | 2.5 ms ✓ | 21.9 ms ✓ | > 2 s | 639.6 ms ✓ | 2.5 ms ✓ | 21.9 ms ✓ |

## SYJ202

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ202+1.001.p | 43 µs ✓ | 27 µs ✓ | 85 µs ✓ | 14 µs ✓ | 29 µs ✓ | 52 µs ✓ | 32 µs ✓ | 45 µs ✓ | 45 µs ✓ | 51 µs ✓ | 26 µs ✓ | 38 µs ✓ | 46 µs ✓ |
| SYJ202+1.002.p | 273 µs ✓ | 45 µs ✓ | 2.4 ms ✓ | 24 µs ✓ | 311 µs ✓ | 397 µs ✓ | 74 µs ✓ | 68 µs ✓ | 125 µs ✓ | 426 µs ✓ | 69 µs ✓ | 65 µs ✓ | 128 µs ✓ |
| SYJ202+1.003.p | 1.94 s ? memory | 68 µs ✓ | 16.4 ms ✓ | 17 µs unknown | 251.8 ms unknown | 84.3 ms ✓ | 820 µs ✓ | 257 µs ✓ | 1.1 ms ✓ | 85.3 ms ✓ | 851 µs ✓ | 278 µs ✓ | 1.1 ms ✓ |
| SYJ202+1.004.p | 1.57 s ? memory | 163 µs ✓ | 18.2 ms ✓ | 17 µs unknown | 119.8 ms ? memory | > 2 s | 40.2 ms ✓ | 2.2 ms ✓ | 11.0 ms ✓ | > 2 s | 40.3 ms ✓ | 2.3 ms ✓ | 11.0 ms ✓ |
| SYJ202+1.005.p | 1.37 s ? memory | 670 µs ✓ | 21.2 ms ✓ | 14 µs unknown | 67.7 ms ? memory | > 2 s | > 2 s | 25.4 ms ✓ | 35.0 ms ✓ | > 2 s | > 2 s | 25.2 ms ✓ | 34.9 ms ✓ |
| SYJ202+1.006.p | 1.09 s ? memory | 2.2 ms ✓ | 41.8 ms ✓ | 16 µs unknown | 27.1 ms ? memory | > 2 s | > 2 s | 297.5 ms ✓ | 314.9 ms ✓ | > 2 s | > 2 s | 297.2 ms ✓ | 311.5 ms ✓ |
| SYJ202+1.007.p | 1.75 s ? memory | 9.1 ms ✓ | 189.9 ms ✓ | 18 µs unknown | 18.9 ms ? memory | > 2 s | > 2 s | > 2 s | > 2 s | > 2 s | > 2 s | > 2 s | > 2 s |
| SYJ202+1.008.p | 1.18 s ? memory | 43.8 ms ✓ | 214.9 ms ✓ | 17 µs unknown | 14.2 ms ? memory | > 2 s | 1.61 s ? memory | > 2 s | > 2 s | > 2 s | 1.62 s ? memory † | > 2 s | > 2 s |
| SYJ202+1.009.p | 1.74 s ? memory | 183.6 ms ✓ | 353.0 ms ✓ | 18 µs unknown | 9.6 ms ? memory | > 2 s | 1.58 s ? memory | > 2 s | > 2 s | > 2 s | 1.62 s ? memory | > 2 s | > 2 s |
| SYJ202+1.010.p | 1.13 s ? memory | 1.30 s ✓ | 1.50 s ✓ † | 15 µs unknown | 9.1 ms ? memory | 113.4 ms ? depth | 1.73 s ? memory | > 2 s | > 2 s | 114.3 ms ? depth | 1.62 s ? memory | > 2 s | > 2 s |
| SYJ202+1.011.p | 1.45 s ? memory | > 2 s | > 2 s | 15 µs unknown | 7.3 ms ? memory | 118.6 ms ? depth | 1.60 s ? memory | > 2 s | > 2 s | 119.1 ms ? depth | 1.57 s ? memory | > 2 s | > 2 s |
| SYJ202+1.012.p | > 2 s | > 2 s | > 2 s | 15 µs unknown | 7.8 ms ? memory | 115.3 ms ? depth | 1.54 s ? memory | > 2 s | > 2 s | 114.6 ms ? depth | 1.54 s ? memory | > 2 s | > 2 s |
| SYJ202+1.013.p | 1.23 s ? memory | > 2 s | > 2 s | 14 µs unknown | 9.3 ms ? memory | 110.3 ms ? depth | 1.51 s ? memory | > 2 s | > 2 s | 109.6 ms ? depth | 1.66 s ? memory † | > 2 s | > 2 s |
| SYJ202+1.014.p | 1.47 s ? memory | > 2 s | > 2 s | 16 µs unknown | 11.8 ms ? memory | 106.1 ms ? depth | 1.50 s ? memory | > 2 s | > 2 s | 106.4 ms ? depth | 1.50 s ? memory | > 2 s | > 2 s |
| SYJ202+1.015.p | > 2 s | > 2 s | > 2 s | 19 µs unknown | 16.1 ms ? memory | 104.0 ms ? depth | 1.45 s ? memory | > 2 s | > 2 s | 104.2 ms ? depth | 1.48 s ? memory | > 2 s | > 2 s |
| SYJ202+1.016.p | 117.3 ms ? depth | > 2 s | > 2 s | 16 µs unknown | 22.4 ms ? memory | 102.4 ms ? depth | 1.49 s ? memory | > 2 s | > 2 s | 102.1 ms ? depth | 1.50 s ? memory | > 2 s | > 2 s |
| SYJ202+1.017.p | 113.3 ms ? depth | > 2 s | > 2 s | 18 µs unknown | 33.5 ms ? memory | 100.8 ms ? depth | 1.51 s ? memory | > 2 s | > 2 s | 101.5 ms ? depth | 1.50 s ? memory | > 2 s | > 2 s |
| SYJ202+1.018.p | 114.1 ms ? depth | > 2 s | > 2 s | 14 µs unknown | 44.1 ms ? memory | 100.2 ms ? depth | 1.57 s ? memory | > 2 s | > 2 s | 100.3 ms ? depth | 1.55 s ? memory | > 2 s | > 2 s |
| SYJ202+1.019.p | 112.1 ms ? depth | > 2 s | > 2 s | 16 µs unknown | 61.4 ms ? memory | 100.2 ms ? depth | 1.77 s ? memory † | > 2 s | > 2 s | 101.5 ms ? depth | 1.56 s ? memory | > 2 s | > 2 s |
| SYJ202+1.020.p | 111.2 ms ? depth | > 2 s | > 2 s | 17 µs unknown | 85.4 ms ? memory | 105.3 ms ? depth | 1.51 s ? memory | > 2 s | > 2 s | 104.6 ms ? depth | 1.46 s ? memory | > 2 s | > 2 s |

## SYJ203

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ203+1.001.p | 52 µs ✓ | 27 µs ✓ | 106 µs ✓ | 16 µs ✓ | 46 µs ✓ | 66 µs ✓ | 33 µs ✓ | 41 µs ✓ | 58 µs ✓ | 66 µs ✓ | 32 µs ✓ | 36 µs ✓ | 56 µs ✓ |
| SYJ203+1.002.p | 51 µs ✓ | 32 µs ✓ | 103 µs ✓ | 14 µs ✓ | 49 µs ✓ | 92 µs ✓ | 46 µs ✓ | 51 µs ✓ | 84 µs ✓ | 89 µs ✓ | 50 µs ✓ | 60 µs ✓ | 94 µs ✓ |
| SYJ203+1.003.p | 44 µs ✓ | 29 µs ✓ | 116 µs ✓ | 14 µs ✓ | 58 µs ✓ | 144 µs ✓ | 58 µs ✓ | 61 µs ✓ | 116 µs ✓ | 150 µs ✓ | 60 µs ✓ | 62 µs ✓ | 114 µs ✓ |
| SYJ203+1.004.p | 44 µs ✓ | 33 µs ✓ | 132 µs ✓ | 15 µs ✓ | 71 µs ✓ | 348 µs ✓ | 76 µs ✓ | 73 µs ✓ | 145 µs ✓ | 343 µs ✓ | 78 µs ✓ | 80 µs ✓ | 146 µs ✓ |
| SYJ203+1.005.p | 45 µs ✓ | 37 µs ✓ | 148 µs ✓ | 18 µs ✓ | 88 µs ✓ | 1.0 ms ✓ | 86 µs ✓ | 95 µs ✓ | 167 µs ✓ | 1.0 ms ✓ | 85 µs ✓ | 91 µs ✓ | 174 µs ✓ |
| SYJ203+1.006.p | 59 µs ✓ | 42 µs ✓ | 205 µs ✓ | 26 µs ✓ | 116 µs ✓ | 3.7 ms ✓ | 108 µs ✓ | 102 µs ✓ | 207 µs ✓ | 3.7 ms ✓ | 112 µs ✓ | 114 µs ✓ | 215 µs ✓ |
| SYJ203+1.007.p | 54 µs ✓ | 41 µs ✓ | 222 µs ✓ | 39 µs ✓ | 133 µs ✓ | 14.1 ms ✓ | 126 µs ✓ | 110 µs ✓ | 236 µs ✓ | 14.1 ms ✓ | 125 µs ✓ | 118 µs ✓ | 249 µs ✓ |
| SYJ203+1.008.p | 62 µs ✓ | 39 µs ✓ | 229 µs ✓ | 67 µs ✓ | 153 µs ✓ | 54.3 ms ✓ | 156 µs ✓ | 147 µs ✓ | 313 µs ✓ | 54.1 ms ✓ | 148 µs ✓ | 159 µs ✓ | 290 µs ✓ |
| SYJ203+1.009.p | 60 µs ✓ | 45 µs ✓ | 268 µs ✓ | 132 µs ✓ | 183 µs ✓ | 128.0 ms ✓ | 160 µs ✓ | 155 µs ✓ | 318 µs ✓ | 132.5 ms ✓ | 186 µs ✓ | 165 µs ✓ | 333 µs ✓ |
| SYJ203+1.010.p | 62 µs ✓ | 41 µs ✓ | 299 µs ✓ | 11 µs unknown | 213 µs ✓ | 128.8 ms ✓ | 204 µs ✓ | 164 µs ✓ | 384 µs ✓ | 128.4 ms ✓ | 203 µs ✓ | 181 µs ✓ | 396 µs ✓ |
| SYJ203+1.011.p | 68 µs ✓ | 46 µs ✓ | 342 µs ✓ | 12 µs unknown | 254 µs ✓ | 135.2 ms ✓ | 223 µs ✓ | 207 µs ✓ | 426 µs ✓ | 136.6 ms ✓ | 231 µs ✓ | 222 µs ✓ | 461 µs ✓ |
| SYJ203+1.012.p | 70 µs ✓ | 52 µs ✓ | 397 µs ✓ | 12 µs unknown | 295 µs ✓ | 139.7 ms ✓ | 244 µs ✓ | 216 µs ✓ | 489 µs ✓ | 140.1 ms ✓ | 253 µs ✓ | 242 µs ✓ | 511 µs ✓ |
| SYJ203+1.013.p | 71 µs ✓ | 48 µs ✓ | 443 µs ✓ | 12 µs unknown | 329 µs ✓ | 144.8 ms ✓ | 263 µs ✓ | 249 µs ✓ | 554 µs ✓ | 146.4 ms ✓ | 258 µs ✓ | 246 µs ✓ | 540 µs ✓ |
| SYJ203+1.014.p | 71 µs ✓ | 52 µs ✓ | 512 µs ✓ | 11 µs unknown | 380 µs ✓ | 143.8 ms ✓ | 302 µs ✓ | 260 µs ✓ | 599 µs ✓ | 153.2 ms ✓ | 276 µs ✓ | 282 µs ✓ | 590 µs ✓ |
| SYJ203+1.015.p | 71 µs ✓ | 51 µs ✓ | 534 µs ✓ | 11 µs unknown | 425 µs ✓ | 145.6 ms ✓ | 318 µs ✓ | 315 µs ✓ | 638 µs ✓ | 140.5 ms ✓ | 311 µs ✓ | 305 µs ✓ | 665 µs ✓ |
| SYJ203+1.016.p | 72 µs ✓ | 54 µs ✓ | 636 µs ✓ | 11 µs unknown | 489 µs ✓ | 147.9 ms ✓ | 384 µs ✓ | 326 µs ✓ | 743 µs ✓ | 147.4 ms ✓ | 375 µs ✓ | 347 µs ✓ | 789 µs ✓ |
| SYJ203+1.017.p | 91 µs ✓ | 57 µs ✓ | 696 µs ✓ | 11 µs unknown | 560 µs ✓ | 159.6 ms ✓ | 447 µs ✓ | 354 µs ✓ | 838 µs ✓ | 165.1 ms ✓ | 403 µs ✓ | 382 µs ✓ | 819 µs ✓ |
| SYJ203+1.018.p | 91 µs ✓ | 59 µs ✓ | 754 µs ✓ | 10 µs unknown | 632 µs ✓ | 152.5 ms ✓ | 430 µs ✓ | 393 µs ✓ | 879 µs ✓ | 154.3 ms ✓ | 438 µs ✓ | 421 µs ✓ | 920 µs ✓ |
| SYJ203+1.019.p | 104 µs ✓ | 60 µs ✓ | 806 µs ✓ | 12 µs unknown | 699 µs ✓ | 151.8 ms ✓ | 533 µs ✓ | 425 µs ✓ | 951 µs ✓ | 158.4 ms ✓ † | 458 µs ✓ | 464 µs ✓ | 985 µs ✓ |
| SYJ203+1.020.p | 98 µs ✓ | 60 µs ✓ | 884 µs ✓ | 12 µs unknown | 768 µs ✓ | 155.1 ms ✓ | 539 µs ✓ | 465 µs ✓ | 1.1 ms ✓ | 161.2 ms ✓ | 500 µs ✓ | 485 µs ✓ | 1.1 ms ✓ |

## SYJ204

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ204+1.001.p | 37 µs ✓ | 21 µs ✓ | 82 µs ✓ | 13 µs ✓ | 31 µs ✓ | 121 µs ✓ | 28 µs ✓ | 31 µs ✓ | 48 µs ✓ | 108 µs ✓ | 26 µs ✓ | 33 µs ✓ | 44 µs ✓ |
| SYJ204+1.002.p | 44 µs ✓ | 23 µs ✓ | 105 µs ✓ | 12 µs ✓ | 48 µs ✓ | 111 µs ✓ | 31 µs ✓ | 35 µs ✓ | 53 µs ✓ | 125 µs ✓ | 29 µs ✓ | 32 µs ✓ | 54 µs ✓ |
| SYJ204+1.003.p | 49 µs ✓ | 27 µs ✓ | 153 µs ✓ | 14 µs ✓ | 71 µs ✓ | 122 µs ✓ | 32 µs ✓ | 37 µs ✓ | 62 µs ✓ | 139 µs ✓ | 33 µs ✓ | 36 µs ✓ | 59 µs ✓ |
| SYJ204+1.004.p | 66 µs ✓ | 29 µs ✓ | 316 µs ✓ | 15 µs ✓ | 125 µs ✓ | 142 µs ✓ | 36 µs ✓ | 36 µs ✓ | 67 µs ✓ | 148 µs ✓ | 35 µs ✓ | 41 µs ✓ | 68 µs ✓ |
| SYJ204+1.005.p | 122 µs ✓ | 33 µs ✓ | 832 µs ✓ | 16 µs ✓ | 252 µs ✓ | 151 µs ✓ | 41 µs ✓ | 51 µs ✓ | 72 µs ✓ | 136 µs ✓ | 39 µs ✓ | 43 µs ✓ | 74 µs ✓ |
| SYJ204+1.006.p | 271 µs ✓ | 34 µs ✓ | 2.6 ms ✓ | 20 µs ✓ | 527 µs ✓ | 138 µs ✓ | 42 µs ✓ | 48 µs ✓ | 77 µs ✓ | 143 µs ✓ | 45 µs ✓ | 51 µs ✓ | 76 µs ✓ |
| SYJ204+1.007.p | 749 µs ✓ | 40 µs ✓ | 8.6 ms ✓ | 30 µs ✓ | 1.2 ms ✓ | 170 µs ✓ | 45 µs ✓ | 48 µs ✓ | 86 µs ✓ | 169 µs ✓ | 43 µs ✓ | 50 µs ✓ | 85 µs ✓ |
| SYJ204+1.008.p | 2.4 ms ✓ | 40 µs ✓ | 31.0 ms ✓ | 50 µs ✓ | 2.6 ms ✓ | 163 µs ✓ | 47 µs ✓ | 49 µs ✓ | 87 µs ✓ | 181 µs ✓ | 47 µs ✓ | 52 µs ✓ | 89 µs ✓ |
| SYJ204+1.009.p | 8.0 ms ✓ | 40 µs ✓ | 14.9 ms ✓ | 88 µs ✓ | 5.8 ms ✓ | 180 µs ✓ | 51 µs ✓ | 52 µs ✓ | 105 µs ✓ | 187 µs ✓ | 56 µs ✓ | 55 µs ✓ | 105 µs ✓ |
| SYJ204+1.010.p | 25.8 ms ✓ | 42 µs ✓ | 14.3 ms ✓ | 13 µs unknown | 14.0 ms ✓ | 219 µs ✓ | 64 µs ✓ | 62 µs ✓ | 104 µs ✓ | 245 µs ✓ | 64 µs ✓ | 55 µs ✓ | 110 µs ✓ |
| SYJ204+1.011.p | 88.3 ms ✓ | 46 µs ✓ | 15.4 ms ✓ | 16 µs unknown | 31.2 ms ✓ | 220 µs ✓ | 62 µs ✓ | 61 µs ✓ | 107 µs ✓ | 226 µs ✓ | 59 µs ✓ | 55 µs ✓ | 106 µs ✓ |
| SYJ204+1.012.p | 293.6 ms ✓ | 46 µs ✓ | 14.8 ms ✓ | 15 µs unknown | 70.8 ms ✓ | 255 µs ✓ | 65 µs ✓ | 60 µs ✓ | 122 µs ✓ | 290 µs ✓ | 76 µs ✓ | 63 µs ✓ | 125 µs ✓ |
| SYJ204+1.013.p | 1.03 s ✓ † | 52 µs ✓ | 15.6 ms ✓ | 13 µs unknown | 79.4 ms unknown | 301 µs ✓ | 70 µs ✓ | 63 µs ✓ | 122 µs ✓ | 274 µs ✓ | 69 µs ✓ | 62 µs ✓ | 123 µs ✓ |
| SYJ204+1.014.p | 1.82 s ? memory | 48 µs ✓ | 15.3 ms ✓ | 13 µs unknown | 170.8 ms unknown | 314 µs ✓ | 65 µs ✓ | 65 µs ✓ | 114 µs ✓ | 311 µs ✓ | 65 µs ✓ | 59 µs ✓ | 122 µs ✓ |
| SYJ204+1.015.p | 1.50 s ? memory | 49 µs ✓ | 16.4 ms ✓ | 13 µs unknown | 367.2 ms unknown | 338 µs ✓ | 71 µs ✓ | 68 µs ✓ | 119 µs ✓ | 340 µs ✓ | 69 µs ✓ | 64 µs ✓ | 120 µs ✓ |
| SYJ204+1.016.p | 1.55 s ? memory | 46 µs ✓ | 14.3 ms ✓ | 13 µs unknown | 781.7 ms unknown | 365 µs ✓ | 75 µs ✓ | 64 µs ✓ | 134 µs ✓ | 384 µs ✓ | 74 µs ✓ | 65 µs ✓ | 126 µs ✓ |
| SYJ204+1.017.p | 1.63 s ? memory | 56 µs ✓ | 15.4 ms ✓ | 14 µs unknown | 188.1 ms ? memory | 726 µs ✓ | 86 µs ✓ | 71 µs ✓ | 132 µs ✓ | 714 µs ✓ | 80 µs ✓ | 69 µs ✓ | 134 µs ✓ |
| SYJ204+1.018.p | 1.68 s ? memory | 53 µs ✓ | 15.2 ms ✓ | 16 µs unknown | 179.5 ms ? memory | 752 µs ✓ | 81 µs ✓ | 70 µs ✓ | 139 µs ✓ | 725 µs ✓ | 81 µs ✓ | 66 µs ✓ | 149 µs ✓ |
| SYJ204+1.019.p | 1.80 s ? memory | 57 µs ✓ | 15.7 ms ✓ | 14 µs unknown | 174.0 ms ? memory | 811 µs ✓ | 93 µs ✓ | 66 µs ✓ | 151 µs ✓ | 785 µs ✓ | 93 µs ✓ | 71 µs ✓ | 149 µs ✓ |
| SYJ204+1.020.p | 1.81 s ? memory | 52 µs ✓ | 15.6 ms ✓ | 13 µs unknown | 164.3 ms ? memory | 859 µs ✓ | 95 µs ✓ | 70 µs ✓ | 159 µs ✓ | 877 µs ✓ | 94 µs ✓ | 68 µs ✓ | 162 µs ✓ |

## SYJ205

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ205+1.001.p | 63 µs ✓ | 42 µs ✓ | 170 µs ✓ | 18 µs ✓ | 82 µs ✓ | 160 µs ✓ | 55 µs ✓ | 69 µs ✓ | 110 µs ✓ | 139 µs ✓ | 55 µs ✓ | 66 µs ✓ | 109 µs ✓ |
| SYJ205+1.002.p | 65 µs ✓ | 45 µs ✓ | 254 µs ✓ | 22 µs ✓ | 113 µs ✓ | 207 µs ✓ | 75 µs ✓ | 68 µs ✓ | 135 µs ✓ | 199 µs ✓ | 73 µs ✓ | 69 µs ✓ | 141 µs ✓ |
| SYJ205+1.003.p | 83 µs ✓ | 51 µs ✓ | 414 µs ✓ | 53 µs ✓ | 168 µs ✓ | 330 µs ✓ | 90 µs ✓ | 80 µs ✓ | 159 µs ✓ | 336 µs ✓ | 88 µs ✓ | 81 µs ✓ | 161 µs ✓ |
| SYJ205+1.004.p | 121 µs ✓ | 53 µs ✓ | 726 µs ✓ | 12 µs unknown | 237 µs ✓ | 1.7 ms ✓ | 125 µs ✓ | 97 µs ✓ | 218 µs ✓ | 1.7 ms ✓ | 119 µs ✓ | 89 µs ✓ | 204 µs ✓ |
| SYJ205+1.005.p | 179 µs ✓ | 64 µs ✓ | 1.6 ms ✓ | 14 µs unknown | 342 µs ✓ | 4.6 ms ✓ | 141 µs ✓ | 95 µs ✓ | 236 µs ✓ | 4.6 ms ✓ | 141 µs ✓ | 93 µs ✓ | 230 µs ✓ |
| SYJ205+1.006.p | 330 µs ✓ | 60 µs ✓ | 3.1 ms ✓ | 12 µs unknown | 439 µs ✓ | 15.2 ms ✓ | 169 µs ✓ | 102 µs ✓ | 268 µs ✓ | 15.3 ms ✓ | 168 µs ✓ | 99 µs ✓ | 271 µs ✓ |
| SYJ205+1.007.p | 620 µs ✓ | 67 µs ✓ | 6.9 ms ✓ | 13 µs unknown | 564 µs ✓ | 45.3 ms ✓ | 232 µs ✓ | 109 µs ✓ | 326 µs ✓ | 45.2 ms ✓ † | 223 µs ✓ | 114 µs ✓ | 331 µs ✓ |
| SYJ205+1.008.p | 1.2 ms ✓ | 70 µs ✓ | 16.8 ms ✓ | 15 µs unknown | 747 µs ✓ | 118.1 ms ✓ † | 263 µs ✓ | 120 µs ✓ | 377 µs ✓ | 118.4 ms ✓ † | 266 µs ✓ | 127 µs ✓ | 400 µs ✓ |
| SYJ205+1.009.p | 2.5 ms ✓ | 70 µs ✓ | 36.8 ms ✓ | 15 µs unknown | 918 µs ✓ | 117.9 ms ✓ † | 311 µs ✓ | 135 µs ✓ | 449 µs ✓ | 117.9 ms ✓ † | 302 µs ✓ | 135 µs ✓ | 444 µs ✓ |
| SYJ205+1.010.p | 5.4 ms ✓ | 79 µs ✓ | 9.1 ms ✓ | 13 µs unknown | 1.1 ms ✓ | 113.9 ms ✓ † | 343 µs ✓ | 137 µs ✓ | 495 µs ✓ | 114.3 ms ✓ † | 346 µs ✓ | 137 µs ✓ | 503 µs ✓ |
| SYJ205+1.011.p | 11.6 ms ✓ | 80 µs ✓ | 16.4 ms ✓ | 15 µs unknown | 1.5 ms ✓ | 119.7 ms ✓ † | 435 µs ✓ | 141 µs ✓ | 602 µs ✓ | 121.5 ms ✓ † | 433 µs ✓ | 140 µs ✓ | 598 µs ✓ |
| SYJ205+1.012.p | 24.8 ms ✓ | 77 µs ✓ | 16.7 ms ✓ | 14 µs unknown | 1.8 ms ✓ | 124.3 ms ✓ † | 493 µs ✓ | 147 µs ✓ | 673 µs ✓ | 123.2 ms ✓ † | 492 µs ✓ | 149 µs ✓ | 679 µs ✓ |
| SYJ205+1.013.p | 54.1 ms ✓ | 81 µs ✓ | 15.9 ms ✓ | 15 µs unknown | 2.2 ms ✓ | 124.8 ms ✓ † | 558 µs ✓ | 161 µs ✓ | 736 µs ✓ | 123.9 ms ✓ † | 565 µs ✓ | 155 µs ✓ | 735 µs ✓ |
| SYJ205+1.014.p | 118.4 ms ✓ | 81 µs ✓ | 15.9 ms ✓ | 16 µs unknown | 2.6 ms ✓ | 127.7 ms ✓ † | 651 µs ✓ | 166 µs ✓ | 818 µs ✓ | 125.5 ms ✓ † | 627 µs ✓ | 170 µs ✓ | 828 µs ✓ |
| SYJ205+1.015.p | 261.6 ms ✓ | 86 µs ✓ | 14.5 ms ✓ | 15 µs unknown | 3.0 ms ✓ | 125.1 ms ✓ † | 711 µs ✓ | 180 µs ✓ | 935 µs ✓ | 125.7 ms ✓ † | 757 µs ✓ | 181 µs ✓ | 943 µs ✓ |
| SYJ205+1.016.p | 557.0 ms ✓ | 93 µs ✓ | 14.8 ms ✓ | 14 µs unknown | 3.5 ms ✓ | 129.0 ms ✓ † | 803 µs ✓ | 181 µs ✓ | 1.1 ms ✓ | 128.0 ms ✓ † | 867 µs ✓ | 187 µs ✓ | 1.1 ms ✓ |
| SYJ205+1.017.p | 1.38 s ✓ † | 98 µs ✓ | 15.1 ms ✓ | 14 µs unknown | 4.1 ms ✓ | 125.2 ms ✓ † | 916 µs ✓ | 191 µs ✓ | 1.2 ms ✓ | 127.9 ms ✓ † | 922 µs ✓ | 192 µs ✓ | 1.3 ms ✓ |
| SYJ205+1.018.p | 1.52 s ? memory | 93 µs ✓ | 15.5 ms ✓ | 14 µs unknown | 4.8 ms ✓ | 127.2 ms ✓ † | 1.0 ms ✓ | 205 µs ✓ | 1.4 ms ✓ | 129.0 ms ✓ † | 1.1 ms ✓ | 198 µs ✓ | 1.4 ms ✓ |
| SYJ205+1.019.p | 1.51 s ? memory | 93 µs ✓ | 15.0 ms ✓ | 14 µs unknown | 5.4 ms ✓ | 131.6 ms ✓ † | 1.2 ms ✓ | 211 µs ✓ | 1.5 ms ✓ | 128.9 ms ✓ † | 1.2 ms ✓ | 215 µs ✓ | 1.5 ms ✓ |
| SYJ205+1.020.p | 1.54 s ? memory | 106 µs ✓ | 14.9 ms ✓ | 13 µs unknown | 6.3 ms ✓ | 133.2 ms ✓ † | 1.3 ms ✓ | 231 µs ✓ | 1.6 ms ✓ | 131.0 ms ✓ † | 1.3 ms ✓ | 230 µs ✓ | 1.6 ms ✓ |

## SYJ206

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ206+1.001.p | 44 µs ✓ | 24 µs ✓ | 75 µs ✓ | 11 µs ✓ | 35 µs ✓ | 42 µs ✓ | 25 µs ✓ | 32 µs ✓ | 50 µs ✓ | 47 µs ✓ | 26 µs ✓ | 35 µs ✓ | 48 µs ✓ |
| SYJ206+1.002.p | 49 µs ✓ | 31 µs ✓ | 142 µs ✓ | 12 µs ✓ | 76 µs ✓ | 122 µs ✓ | 32 µs ✓ | 50 µs ✓ | 71 µs ✓ | 139 µs ✓ | 33 µs ✓ | 49 µs ✓ | 72 µs ✓ |
| SYJ206+1.003.p | 131 µs ✓ | 39 µs ✓ | 722 µs ✓ | 14 µs ✓ | 231 µs ✓ | 176 µs ✓ | 61 µs ✓ | 126 µs ✓ | 181 µs ✓ | 154 µs ✓ | 62 µs ✓ | 123 µs ✓ | 173 µs ✓ |
| SYJ206+1.004.p | 2.4 ms ✓ | 58 µs ✓ | 25.6 ms ✓ | 16 µs ✓ | 927 µs ✓ | 327 µs ✓ | 136 µs ✓ | 344 µs ✓ | 488 µs ✓ | 320 µs ✓ | 140 µs ✓ | 410 µs ✓ | 529 µs ✓ |
| SYJ206+1.005.p | 497.4 ms ✓ | 80 µs ✓ | 16.6 ms ✓ | 19 µs ✓ | 4.6 ms ✓ | 3.6 ms ✓ | 278 µs ✓ | 869 µs ✓ | 1.2 ms ✓ | 3.6 ms ✓ | 279 µs ✓ | 562 µs ✓ | 855 µs ✓ |
| SYJ206+1.006.p | 1.89 s ? memory | 98 µs ✓ | 16.0 ms ✓ | 18 µs ✓ | 24.5 ms ✓ | 34.4 ms ✓ † | 595 µs ✓ | 2.0 ms ✓ | 2.7 ms ✓ | 34.8 ms ✓ | 615 µs ✓ | 1.2 ms ✓ | 1.8 ms ✓ |
| SYJ206+1.007.p | 1.83 s ? memory | 135 µs ✓ | 13.0 ms ✓ | 20 µs ✓ | 77.9 ms unknown | 551.0 ms ✓ † | 1.3 ms ✓ | 3.9 ms ✓ | 5.7 ms ✓ | 540.8 ms ✓ † | 1.4 ms ✓ | 4.2 ms ✓ | 5.8 ms ✓ |
| SYJ206+1.008.p | 1.35 s ? memory | 158 µs ✓ | 10.6 ms ✓ | 28 µs ✓ | 511.8 ms unknown | > 2 s | 2.8 ms ✓ | 6.1 ms ✓ | 9.7 ms ✓ | > 2 s | 2.8 ms ✓ | 7.0 ms ✓ | 10.7 ms ✓ |
| SYJ206+1.009.p | 1.54 s ? memory | 180 µs ✓ | 7.5 ms ✓ | 44 µs ✓ | 353.6 ms ? memory | > 2 s | 5.9 ms ✓ | 8.1 ms ✓ | 15.5 ms ✓ | > 2 s | 5.8 ms ✓ | 13.7 ms ✓ | 21.7 ms ✓ |
| SYJ206+1.010.p | 1.68 s ? memory | 219 µs ✓ | 5.2 ms ✓ | 67 µs ✓ | 315.5 ms ? memory | > 2 s | 13.5 ms ✓ | 27.4 ms ✓ | 36.3 ms ✓ | > 2 s | 13.0 ms ✓ | 39.0 ms ✓ | 47.7 ms ✓ |
| SYJ206+1.011.p | 1.86 s ? memory | 300 µs ✓ | 4.6 ms ✓ | 12 µs unknown | 295.1 ms ? memory | > 2 s | 29.5 ms ✓ | 39.2 ms ✓ | 51.3 ms ✓ | > 2 s | 29.9 ms ✓ | 41.5 ms ✓ | 53.7 ms ✓ |
| SYJ206+1.012.p | 2.05 s ? memory | 285 µs ✓ | 6.1 ms ✓ | 17 µs unknown | 275.4 ms ? memory | > 2 s | 65.9 ms ✓ | 118.6 ms ✓ | 130.9 ms ✓ | > 2 s | 66.0 ms ✓ | 128.9 ms ✓ | 141.5 ms ✓ |
| SYJ206+1.013.p | > 2 s | 293 µs ✓ | 10.4 ms ✓ | 14 µs unknown | 265.2 ms ? memory | > 2 s | 144.4 ms ✓ | 273.4 ms ✓ | 286.2 ms ✓ | > 2 s | 143.6 ms ✓ | 219.6 ms ✓ | 234.1 ms ✓ |
| SYJ206+1.014.p | > 2 s | 480 µs ✓ | 22.3 ms ✓ | 15 µs unknown | 248.7 ms ? memory | > 2 s | 318.4 ms ✓ | 210.3 ms ✓ | 225.1 ms ✓ | > 2 s | 318.8 ms ✓ | 543.6 ms ✓ | 560.7 ms ✓ † |
| SYJ206+1.015.p | > 2 s | 433 µs ✓ | 43.3 ms ✓ | 17 µs unknown | 242.1 ms ? memory | > 2 s | 709.8 ms ✓ | 1.78 s ✓ | 1.80 s ✓ | > 2 s | 706.4 ms ✓ | 1.05 s ✓ | 1.07 s ✓ |
| SYJ206+1.016.p | > 2 s | 422 µs ✓ | 86.2 ms ✓ | 17 µs unknown | 223.5 ms ? memory | > 2 s | 1.51 s ✓ | > 2 s | > 2 s | > 2 s | 1.52 s ✓ | > 2 s | > 2 s |
| SYJ206+1.017.p | > 2 s | 538 µs ✓ | 574 µs ✓ | 14 µs unknown | 222.2 ms ? memory | > 2 s | 1.50 s ? memory | > 2 s | > 2 s | > 2 s | 1.50 s ? memory | > 2 s | > 2 s |
| SYJ206+1.018.p | > 2 s | 449 µs ✓ | 498 µs ✓ | 12 µs unknown | 203.5 ms ? memory | > 2 s | 2.05 s ? memory | > 2 s | > 2 s | > 2 s | 2.04 s ? memory | > 2 s | > 2 s |
| SYJ206+1.019.p | > 2 s | 500 µs ✓ | 534 µs ✓ | 11 µs unknown | 206.6 ms ? memory | > 2 s | 2.23 s ? memory | > 2 s | > 2 s | > 2 s | 2.17 s ? memory | > 2 s | > 2 s |
| SYJ206+1.020.p | > 2 s | 491 µs ✓ | 525 µs ✓ | 14 µs unknown | 189.0 ms ? memory | 912.0 ms ? memory | 2.18 s ? memory | > 2 s | > 2 s | 925.2 ms ? memory | 2.17 s ? memory | > 2 s | > 2 s |

## SYJ207

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ207+1.001.p | 61 µs ✓ | 32 µs ✓ | 176 µs ✓ | 17 µs ✓ | 33 µs ✓ | 139 µs ✗ | 56 µs ✗ | 62 µs ✗ | 53 µs ✗ | 127 µs ✗ | 55 µs ✗ | 51 µs ✗ | 50 µs ✗ |
| SYJ207+1.002.p | 246 µs ✓ | 40 µs ✓ | 2.2 ms ✓ | 18 µs ✓ | 40 µs ✓ | 5.1 ms ✗ | 278 µs ✗ | 65 µs ✗ | 64 µs ✗ | 5.2 ms ✗ | 272 µs ✗ | 67 µs ✗ | 67 µs ✗ |
| SYJ207+1.003.p | 3.6 ms ✓ | 42 µs ✓ | 6.4 ms ✓ | 29 µs ✓ | 47 µs ✓ | 476.9 ms ✗ | 2.6 ms ✗ | 79 µs ✗ | 77 µs ✗ | 477.3 ms ✗ | 2.6 ms ✗ | 93 µs ✗ | 83 µs ✗ |
| SYJ207+1.004.p | 61.6 ms ✓ | 50 µs ✓ | 18.8 ms ✓ | 71 µs ✓ | 55 µs ✓ | > 2 s | 33.8 ms ✗ | 89 µs ✗ | 85 µs ✗ | > 2 s | 33.8 ms ✗ | 92 µs ✗ | 87 µs ✗ |
| SYJ207+1.005.p | 989.2 ms ✓ | 50 µs ✓ | 18.3 ms ✓ | 16 µs unknown | 48 µs ✓ | > 2 s | 614.8 ms ✗ | 110 µs ✗ | 104 µs ✗ | > 2 s | 614.9 ms ✗ | 104 µs ✗ | 97 µs ✗ |
| SYJ207+1.006.p | 1.75 s ? memory | 55 µs ✓ | 18.7 ms ✓ | 15 µs unknown | 51 µs ✓ | > 2 s | > 2 s | 116 µs ✗ | 112 µs ✗ | > 2 s | > 2 s | 134 µs ✗ | 113 µs ✗ |
| SYJ207+1.007.p | > 2 s | 58 µs ✓ | 18.6 ms ✓ | 14 µs unknown | 49 µs ✓ | > 2 s | > 2 s | 130 µs ✗ | 131 µs ✗ | > 2 s | > 2 s | 144 µs ✗ | 139 µs ✗ |
| SYJ207+1.008.p | 1.08 s ? memory | 68 µs ✓ | 17.7 ms ✓ | 15 µs unknown | 53 µs ✓ | > 2 s | > 2 s | 145 µs ✗ | 144 µs ✗ | > 2 s | > 2 s | 140 µs ✗ | 140 µs ✗ |
| SYJ207+1.009.p | 1.18 s ? memory | 74 µs ✓ | 18.1 ms ✓ | 14 µs unknown | 62 µs ✓ | > 2 s | > 2 s | 169 µs ✗ | 165 µs ✗ | > 2 s | > 2 s | 155 µs ✗ | 156 µs ✗ |
| SYJ207+1.010.p | 1.30 s ? memory | 75 µs ✓ | 17.6 ms ✓ | 14 µs unknown | 61 µs ✓ | > 2 s | > 2 s | 176 µs ✗ | 190 µs ✗ | > 2 s | > 2 s | 185 µs ✗ | 186 µs ✗ |
| SYJ207+1.011.p | 1.51 s ? memory | 75 µs ✓ | 17.9 ms ✓ | 17 µs unknown | 56 µs ✓ | > 2 s | > 2 s | 200 µs ✗ | 192 µs ✗ | > 2 s | > 2 s | 210 µs ✗ | 206 µs ✗ |
| SYJ207+1.012.p | 1.57 s ? memory | 77 µs ✓ | 18.4 ms ✓ | 15 µs unknown | 72 µs ✓ | > 2 s | > 2 s | 211 µs ✗ | 209 µs ✗ | > 2 s | > 2 s | 214 µs ✗ | 216 µs ✗ |
| SYJ207+1.013.p | 1.78 s ? memory † | 80 µs ✓ | 17.7 ms ✓ | 16 µs unknown | 77 µs ✓ | > 2 s | > 2 s | 244 µs ✗ | 238 µs ✗ | > 2 s | > 2 s | 260 µs ✗ | 239 µs ✗ |
| SYJ207+1.014.p | > 2 s | 83 µs ✓ | 17.9 ms ✓ | 15 µs unknown | 65 µs ✓ | > 2 s | > 2 s | 280 µs ✗ | 263 µs ✗ | > 2 s | > 2 s | 271 µs ✗ | 265 µs ✗ |
| SYJ207+1.015.p | > 2 s | 89 µs ✓ | 17.8 ms ✓ | 14 µs unknown | 66 µs ✓ | > 2 s | > 2 s | 280 µs ✗ | 289 µs ✗ | > 2 s | > 2 s | 299 µs ✗ | 304 µs ✗ |
| SYJ207+1.016.p | 985.4 ms ? memory | 90 µs ✓ | 17.0 ms ✓ | 14 µs unknown | 70 µs ✓ | > 2 s | > 2 s | 306 µs ✗ | 309 µs ✗ | > 2 s | > 2 s | 307 µs ✗ | 309 µs ✗ |
| SYJ207+1.017.p | 1.05 s ? memory | 95 µs ✓ | 17.6 ms ✓ | 16 µs unknown | 69 µs ✓ | > 2 s | > 2 s | 341 µs ✗ | 329 µs ✗ | > 2 s | > 2 s | 325 µs ✗ | 338 µs ✗ |
| SYJ207+1.018.p | 1.11 s ? memory | 99 µs ✓ | 17.4 ms ✓ | 13 µs unknown | 74 µs ✓ | > 2 s | > 2 s | 363 µs ✗ | 358 µs ✗ | > 2 s | > 2 s | 364 µs ✗ | 374 µs ✗ |
| SYJ207+1.019.p | 1.15 s ? memory | 107 µs ✓ | 17.0 ms ✓ | 14 µs unknown | 78 µs ✓ | > 2 s | > 2 s | 401 µs ✗ | 403 µs ✗ | > 2 s | > 2 s | 403 µs ✗ | 420 µs ✗ |
| SYJ207+1.020.p | 1.22 s ? memory | 107 µs ✓ | 16.8 ms ✓ | 14 µs unknown | 83 µs ✓ | > 2 s | > 2 s | 422 µs ✗ | 428 µs ✗ | > 2 s | > 2 s | 425 µs ✗ | 427 µs ✗ |

## SYJ208

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ208+1.001.p | 38 µs ✓ | 28 µs ✓ | 109 µs ✓ | 14 µs ✓ | 38 µs ✓ | 99 µs ✗ | 29 µs ✗ | 44 µs ✗ | 46 µs ✗ | 159 µs ✗ | 26 µs ✗ | 48 µs ✗ | 44 µs ✗ |
| SYJ208+1.002.p | 272 µs ✓ | 46 µs ✓ | 2.2 ms ✓ | 20 µs ✓ | 329 µs ✓ | 1.3 ms ✗ | 48 µs ✗ | 54 µs ✗ | 61 µs ✗ | 2.5 ms ✗ | 50 µs ✗ | 67 µs ✗ | 65 µs ✗ |
| SYJ208+1.003.p | 1.98 s ? memory | 76 µs ✓ | 17.1 ms ✓ | 15 µs unknown | 252.7 ms unknown | 345.6 ms ✗ | 122 µs ✗ | 76 µs ✗ | 75 µs ✗ | 508.4 ms ✗ | 121 µs ✗ | 73 µs ✗ | 73 µs ✗ |
| SYJ208+1.004.p | 1.56 s ? memory | 203 µs ✓ | 18.3 ms ✓ | 15 µs unknown | 122.5 ms ? memory | > 2 s | 627 µs ✗ | 98 µs ✗ | 103 µs ✗ | 2.00 s ✗ † | 579 µs ✗ | 91 µs ✗ | 88 µs ✗ |
| SYJ208+1.005.p | 1.39 s ? memory | 860 µs ✓ | 21.9 ms ✓ | 14 µs unknown | 68.9 ms ? memory | > 2 s | 7.4 ms ✗ | 129 µs ✗ | 129 µs ✗ | 2.01 s ✗ | 7.1 ms ✗ | 131 µs ✗ | 128 µs ✗ |
| SYJ208+1.006.p | 1.08 s ? memory | 2.3 ms ✓ | 42.5 ms ✓ | 14 µs unknown | 31.8 ms ? memory | > 2 s | 386.0 ms ✗ | 185 µs ✗ | 179 µs ✗ | 2.04 s ✗ | 337.1 ms ✗ | 180 µs ✗ | 174 µs ✗ |
| SYJ208+1.007.p | 1.70 s ? memory | 7.7 ms ✓ | 190.9 ms ✓ | 15 µs unknown | 20.7 ms ? memory | > 2 s | > 2 s | 271 µs ✗ | 248 µs ✗ | > 2 s | > 2 s | 247 µs ✗ | 244 µs ✗ |
| SYJ208+1.008.p | 1.16 s ? memory | 38.2 ms ✓ | 209.8 ms ✓ | 13 µs unknown | 14.6 ms ? memory | > 2 s | 2.23 s ? memory | 343 µs ✗ | 338 µs ✗ | > 2 s | 2.20 s ? memory | 353 µs ✗ | 344 µs ✗ |
| SYJ208+1.009.p | 1.70 s ? memory | 191.0 ms ✓ | 352.6 ms ✓ | 14 µs unknown | 10.5 ms ? memory | > 2 s | 2.17 s ? memory | 465 µs ✗ | 459 µs ✗ | > 2 s | 2.10 s ? memory | 481 µs ✗ | 462 µs ✗ |
| SYJ208+1.010.p | 1.09 s ? memory | 1.43 s ✓ | 1.53 s ✓ | 14 µs unknown | 8.7 ms ? memory | 107.8 ms ? depth | 2.10 s ? memory | 644 µs ✗ | 629 µs ✗ | 108.1 ms ? depth † | 2.10 s ? memory | 635 µs ✗ | 623 µs ✗ |
| SYJ208+1.011.p | 1.42 s ? memory | > 2 s | > 2 s | 17 µs unknown | 7.9 ms ? memory | 112.4 ms ? depth | 2.09 s ? memory | 815 µs ✗ | 808 µs ✗ | 113.4 ms ? depth † | 2.04 s ? memory | 810 µs ✗ | 807 µs ✗ |
| SYJ208+1.012.p | > 2 s | > 2 s | > 2 s | 14 µs unknown | 7.9 ms ? memory | 106.4 ms ? depth | 2.03 s ? memory | 1.1 ms ✗ | 1.1 ms ✗ | 108.2 ms ? depth † | 2.06 s ? memory | 1.1 ms ✗ | 1.1 ms ✗ |
| SYJ208+1.013.p | 1.20 s ? memory | > 2 s | > 2 s | 14 µs unknown | 9.7 ms ? memory | 102.1 ms ? depth | 1.93 s ? memory | 1.4 ms ✗ | 1.4 ms ✗ | 103.3 ms ? depth † | 1.95 s ? memory | 1.4 ms ✗ | 1.4 ms ✗ |
| SYJ208+1.014.p | 1.46 s ? memory | > 2 s | > 2 s | 15 µs unknown | 11.8 ms ? memory | 99.5 ms ? depth | 1.80 s ? memory | 1.8 ms ✗ | 1.8 ms ✗ | 101.5 ms ? depth | 1.80 s ? memory | 1.7 ms ✗ | 1.8 ms ✗ |
| SYJ208+1.015.p | > 2 s | > 2 s | > 2 s | 15 µs unknown | 16.0 ms ? memory | 96.5 ms ? depth | 1.75 s ? memory | 2.1 ms ✗ | 2.2 ms ✗ | 98.1 ms ? depth | 1.78 s ? memory | 2.2 ms ✗ | 2.2 ms ✗ |
| SYJ208+1.016.p | 116.3 ms ? depth | > 2 s | > 2 s | 24 µs unknown | 22.8 ms ? memory | 95.0 ms ? depth | 1.85 s ? memory | 2.8 ms ✗ | 2.8 ms ✗ | 97.8 ms ? depth | 1.83 s ? memory | 2.8 ms ✗ | 2.8 ms ✗ |
| SYJ208+1.017.p | 117.0 ms ? depth | > 2 s | > 2 s | 15 µs unknown | 31.4 ms ? memory | 93.5 ms ? depth | 1.76 s ? memory | 3.4 ms ✗ | 3.4 ms ✗ | 95.4 ms ? depth | 1.80 s ? memory | 3.4 ms ✗ | 3.4 ms ✗ |
| SYJ208+1.018.p | 113.5 ms ? depth | > 2 s | > 2 s | 16 µs unknown | 44.2 ms ? memory | 93.8 ms ? depth | 1.89 s ? memory | 4.1 ms ✗ | 4.2 ms ✗ | 95.2 ms ? depth | 1.88 s ? memory | 4.2 ms ✗ | 4.1 ms ✗ |
| SYJ208+1.019.p | 114.1 ms ? depth | > 2 s | > 2 s | 19 µs unknown | 62.0 ms ? memory | 93.7 ms ? depth | 1.85 s ? memory | 4.9 ms ✗ | 5.0 ms ✗ | 96.7 ms ? depth | 1.84 s ? memory | 4.9 ms ✗ | 5.0 ms ✗ |
| SYJ208+1.020.p | 112.2 ms ? depth | > 2 s | > 2 s | 15 µs unknown | 84.4 ms ? memory | 96.5 ms ? depth | 1.77 s ? memory | 6.0 ms ✗ | 6.2 ms ✗ | 98.8 ms ? depth | 1.78 s ? memory | 6.0 ms ✗ | 6.1 ms ✗ |

## SYJ209

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ209+1.001.p | 44 µs ✓ | 29 µs ✓ | 116 µs ✓ | 18 µs ✓ | 42 µs ✓ | 77 µs ✗ | 23 µs ✗ | 41 µs ✗ | 43 µs ✗ | 146 µs ✗ | 21 µs ✗ | 45 µs ✗ | 43 µs ✗ |
| SYJ209+1.002.p | 42 µs ✓ | 31 µs ✓ | 131 µs ✓ | 14 µs ✓ | 63 µs ✓ | 161 µs ✗ | 32 µs ✗ | 52 µs ✗ | 44 µs ✗ | 204 µs ✗ | 30 µs ✗ | 47 µs ✗ | 47 µs ✗ |
| SYJ209+1.003.p | 49 µs ✓ | 37 µs ✓ | 123 µs ✓ | 15 µs ✓ | 65 µs ✓ | 392 µs ✗ | 38 µs ✗ | 55 µs ✗ | 55 µs ✗ | 464 µs ✗ | 39 µs ✗ | 63 µs ✗ | 61 µs ✗ |
| SYJ209+1.004.p | 49 µs ✓ | 38 µs ✓ | 142 µs ✓ | 15 µs ✓ | 75 µs ✓ | 1.4 ms ✗ | 47 µs ✗ | 64 µs ✗ | 62 µs ✗ | 2.5 ms ✗ | 40 µs ✗ | 62 µs ✗ | 61 µs ✗ |
| SYJ209+1.005.p | 53 µs ✓ | 41 µs ✓ | 158 µs ✓ | 18 µs ✓ | 94 µs ✓ | 5.5 ms ✗ | 52 µs ✗ | 66 µs ✗ | 71 µs ✗ | 9.1 ms ✗ † | 47 µs ✗ | 67 µs ✗ | 65 µs ✗ |
| SYJ209+1.006.p | 52 µs ✓ | 37 µs ✓ | 179 µs ✓ | 25 µs ✓ | 117 µs ✓ | 23.2 ms ✗ | 61 µs ✗ | 74 µs ✗ | 75 µs ✗ | 36.4 ms ✗ † | 51 µs ✗ | 72 µs ✗ | 70 µs ✗ |
| SYJ209+1.007.p | 63 µs ✓ | 47 µs ✓ | 201 µs ✓ | 40 µs ✓ | 130 µs ✓ | 96.1 ms ✗ | 71 µs ✗ | 83 µs ✗ | 77 µs ✗ | 119.1 ms ✗ † | 62 µs ✗ | 78 µs ✗ | 78 µs ✗ |
| SYJ209+1.008.p | 53 µs ✓ | 46 µs ✓ | 235 µs ✓ | 69 µs ✓ | 159 µs ✓ | 112.6 ms ✗ | 86 µs ✗ | 86 µs ✗ | 85 µs ✗ | 120.1 ms ✗ † | 73 µs ✗ | 85 µs ✗ | 82 µs ✗ |
| SYJ209+1.009.p | 56 µs ✓ | 46 µs ✓ | 296 µs ✓ | 150 µs ✓ | 202 µs ✓ | 119.5 ms ✗ | 97 µs ✗ | 89 µs ✗ | 88 µs ✗ | 128.8 ms ✗ † | 88 µs ✗ | 93 µs ✗ | 94 µs ✗ |
| SYJ209+1.010.p | 78 µs ✓ | 47 µs ✓ | 321 µs ✓ | 12 µs unknown | 231 µs ✓ | 120.2 ms ✗ | 106 µs ✗ | 97 µs ✗ | 94 µs ✗ | 129.2 ms ✗ † | 94 µs ✗ | 98 µs ✗ | 100 µs ✗ |
| SYJ209+1.011.p | 65 µs ✓ | 52 µs ✓ | 338 µs ✓ | 12 µs unknown | 254 µs ✓ | 123.5 ms ✗ | 115 µs ✗ | 102 µs ✗ | 102 µs ✗ | 135.7 ms ✗ † | 107 µs ✗ | 102 µs ✗ | 100 µs ✗ |
| SYJ209+1.012.p | 67 µs ✓ | 51 µs ✓ | 413 µs ✓ | 12 µs unknown | 301 µs ✓ | 129.8 ms ✗ | 133 µs ✗ | 113 µs ✗ | 109 µs ✗ | 138.5 ms ✗ † | 122 µs ✗ | 121 µs ✗ | 111 µs ✗ |
| SYJ209+1.013.p | 73 µs ✓ | 52 µs ✓ | 457 µs ✓ | 11 µs unknown | 336 µs ✓ | 136.0 ms ✗ | 142 µs ✗ | 118 µs ✗ | 114 µs ✗ | 136.8 ms ✗ † | 124 µs ✗ | 117 µs ✗ | 117 µs ✗ |
| SYJ209+1.014.p | 76 µs ✓ | 54 µs ✓ | 497 µs ✓ | 11 µs unknown | 378 µs ✓ | 130.1 ms ✗ | 156 µs ✗ | 127 µs ✗ | 123 µs ✗ | 135.4 ms ✗ † | 145 µs ✗ | 121 µs ✗ | 120 µs ✗ |
| SYJ209+1.015.p | 69 µs ✓ | 54 µs ✓ | 550 µs ✓ | 12 µs unknown | 445 µs ✓ | 130.9 ms ✗ | 200 µs ✗ | 132 µs ✗ | 131 µs ✗ | 140.4 ms ✗ † | 174 µs ✗ | 146 µs ✗ | 135 µs ✗ |
| SYJ209+1.016.p | 79 µs ✓ | 60 µs ✓ | 662 µs ✓ | 14 µs unknown | 496 µs ✓ | 134.3 ms ✗ | 212 µs ✗ | 141 µs ✗ | 145 µs ✗ | 146.2 ms ✗ † | 197 µs ✗ | 141 µs ✗ | 142 µs ✗ |
| SYJ209+1.017.p | 88 µs ✓ | 58 µs ✓ | 731 µs ✓ | 11 µs unknown | 555 µs ✓ | 135.5 ms ✗ | 249 µs ✗ | 152 µs ✗ | 148 µs ✗ | 148.2 ms ✗ † | 214 µs ✗ | 148 µs ✗ | 150 µs ✗ |
| SYJ209+1.018.p | 94 µs ✓ | 63 µs ✓ | 766 µs ✓ | 11 µs unknown | 642 µs ✓ | 139.6 ms ✗ | 272 µs ✗ | 161 µs ✗ | 163 µs ✗ | 162.8 ms ✗ † | 246 µs ✗ | 166 µs ✗ | 162 µs ✗ |
| SYJ209+1.019.p | 101 µs ✓ | 68 µs ✓ | 832 µs ✓ | 12 µs unknown | 721 µs ✓ | 153.1 ms ✗ | 301 µs ✗ | 171 µs ✗ | 170 µs ✗ | 154.6 ms ✗ † | 276 µs ✗ | 170 µs ✗ | 169 µs ✗ |
| SYJ209+1.020.p | 100 µs ✓ | 65 µs ✓ | 930 µs ✓ | 12 µs unknown | 796 µs ✓ | 144.3 ms ✗ | 326 µs ✗ | 178 µs ✗ | 177 µs ✗ | 153.8 ms ✗ † | 308 µs ✗ | 187 µs ✗ | 176 µs ✗ |

## SYJ210

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ210+1.001.p | 44 µs ✓ | 30 µs ✓ | 98 µs ✓ | 15 µs ✓ | 42 µs ✓ | 118 µs ✗ | 20 µs ✗ | 35 µs ✗ | 37 µs ✗ | 114 µs ✗ | 17 µs ✗ | 38 µs ✗ | 38 µs ✗ |
| SYJ210+1.002.p | 52 µs ✓ | 33 µs ✓ | 112 µs ✓ | 14 µs ✓ | 52 µs ✓ | 125 µs ✗ | 21 µs ✗ | 40 µs ✗ | 40 µs ✗ | 146 µs ✗ | 18 µs ✗ | 40 µs ✗ | 41 µs ✗ |
| SYJ210+1.003.p | 54 µs ✓ | 33 µs ✓ | 191 µs ✓ | 16 µs ✓ | 76 µs ✓ | 139 µs ✗ | 21 µs ✗ | 39 µs ✗ | 42 µs ✗ | 153 µs ✗ | 21 µs ✗ | 44 µs ✗ | 42 µs ✗ |
| SYJ210+1.004.p | 74 µs ✓ | 34 µs ✓ | 326 µs ✓ | 15 µs ✓ | 134 µs ✓ | 175 µs ✗ | 23 µs ✗ | 42 µs ✗ | 42 µs ✗ | 165 µs ✗ | 18 µs ✗ | 43 µs ✗ | 42 µs ✗ |
| SYJ210+1.005.p | 130 µs ✓ | 37 µs ✓ | 856 µs ✓ | 18 µs ✓ | 263 µs ✓ | 185 µs ✗ | 23 µs ✗ | 44 µs ✗ | 43 µs ✗ | 176 µs ✗ | 17 µs ✗ | 53 µs ✗ | 55 µs ✗ |
| SYJ210+1.006.p | 286 µs ✓ | 38 µs ✓ | 2.8 ms ✓ | 22 µs ✓ | 545 µs ✓ | 216 µs ✗ | 28 µs ✗ | 44 µs ✗ | 45 µs ✗ | 219 µs ✗ | 18 µs ✗ | 47 µs ✗ | 47 µs ✗ |
| SYJ210+1.007.p | 783 µs ✓ | 42 µs ✓ | 9.2 ms ✓ | 35 µs ✓ | 1.2 ms ✓ | 224 µs ✗ | 31 µs ✗ | 56 µs ✗ | 55 µs ✗ | 259 µs ✗ | 28 µs ✗ | 59 µs ✗ | 49 µs ✗ |
| SYJ210+1.008.p | 2.4 ms ✓ | 43 µs ✓ | 32.3 ms ✓ | 54 µs ✓ | 2.6 ms ✓ | 289 µs ✗ | 34 µs ✗ | 52 µs ✗ | 50 µs ✗ | 264 µs ✗ | 19 µs ✗ | 46 µs ✗ | 46 µs ✗ |
| SYJ210+1.009.p | 8.1 ms ✓ | 45 µs ✓ | 15.0 ms ✓ | 95 µs ✓ | 6.3 ms ✓ | 332 µs ✗ | 31 µs ✗ | 49 µs ✗ | 52 µs ✗ | 325 µs ✗ | 21 µs ✗ | 54 µs ✗ | 53 µs ✗ |
| SYJ210+1.010.p | 26.5 ms ✓ | 44 µs ✓ | 15.1 ms ✓ | 13 µs unknown | 14.1 ms ✓ | 370 µs ✗ | 32 µs ✗ | 54 µs ✗ | 63 µs ✗ | 379 µs ✗ | 21 µs ✗ | 56 µs ✗ | 51 µs ✗ |
| SYJ210+1.011.p | 89.1 ms ✓ | 46 µs ✓ | 15.0 ms ✓ | 15 µs unknown | 31.8 ms ✓ | 408 µs ✗ | 31 µs ✗ | 52 µs ✗ | 50 µs ✗ | 413 µs ✗ | 18 µs ✗ | 54 µs ✗ | 52 µs ✗ |
| SYJ210+1.012.p | 297.3 ms ✓ | 46 µs ✓ | 15.2 ms ✓ | 15 µs unknown | 70.9 ms ✓ | 1.1 ms ✗ | 39 µs ✗ | 53 µs ✗ | 58 µs ✗ | 800 µs ✗ | 21 µs ✗ | 62 µs ✗ | 51 µs ✗ |
| SYJ210+1.013.p | 1.04 s ✓ † | 51 µs ✓ | 15.2 ms ✓ | 14 µs unknown | 80.2 ms unknown | 1.2 ms ✗ | 36 µs ✗ | 53 µs ✗ | 52 µs ✗ | 829 µs ✗ | 18 µs ✗ | 54 µs ✗ | 58 µs ✗ |
| SYJ210+1.014.p | 1.88 s ? memory | 50 µs ✓ | 16.2 ms ✓ | 15 µs unknown | 173.7 ms unknown | 1.2 ms ✗ | 38 µs ✗ | 54 µs ✗ | 55 µs ✗ | 917 µs ✗ | 22 µs ✗ | 59 µs ✗ | 58 µs ✗ |
| SYJ210+1.015.p | 1.49 s ? memory | 45 µs ✓ | 16.0 ms ✓ | 15 µs unknown | 368.3 ms unknown | 2.0 ms ✗ | 45 µs ✗ | 72 µs ✗ | 59 µs ✗ | 1.3 ms ✗ | 20 µs ✗ | 53 µs ✗ | 50 µs ✗ |
| SYJ210+1.016.p | 1.58 s ? memory | 46 µs ✓ | 15.1 ms ✓ | 14 µs unknown | 785.4 ms unknown | 1.9 ms ✗ | 43 µs ✗ | 57 µs ✗ | 60 µs ✗ | 1.3 ms ✗ | 23 µs ✗ | 63 µs ✗ | 58 µs ✗ |
| SYJ210+1.017.p | 1.67 s ? memory | 51 µs ✓ | 15.1 ms ✓ | 14 µs unknown | 190.0 ms ? memory | 2.1 ms ✗ | 46 µs ✗ | 63 µs ✗ | 64 µs ✗ | 1.5 ms ✗ | 20 µs ✗ | 55 µs ✗ | 51 µs ✗ |
| SYJ210+1.018.p | 1.69 s ? memory | 51 µs ✓ | 15.2 ms ✓ | 15 µs unknown | 179.9 ms ? memory | 2.7 ms ✗ | 41 µs ✗ | 55 µs ✗ | 55 µs ✗ | 1.6 ms ✗ | 20 µs ✗ | 57 µs ✗ | 54 µs ✗ |
| SYJ210+1.019.p | 1.79 s ? memory | 51 µs ✓ | 15.6 ms ✓ | 15 µs unknown | 174.5 ms ? memory | 3.4 ms ✗ | 44 µs ✗ | 54 µs ✗ | 52 µs ✗ | 2.0 ms ✗ | 19 µs ✗ | 55 µs ✗ | 52 µs ✗ |
| SYJ210+1.020.p | 1.80 s ? memory | 55 µs ✓ | 15.6 ms ✓ | 16 µs unknown | 167.0 ms ? memory | 3.5 ms ✗ † | 45 µs ✗ | 57 µs ✗ | 53 µs ✗ | 2.2 ms ✗ | 18 µs ✗ | 55 µs ✗ | 54 µs ✗ |

## SYJ211

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ211+1.001.p | 51 µs ✓ | 32 µs ✓ | 124 µs ✓ | 16 µs ✓ | 61 µs ✓ | 527 µs ✗ | 39 µs ✗ | 50 µs ✗ | 49 µs ✗ | 344 µs ✗ | 33 µs ✗ | 50 µs ✗ | 53 µs ✗ |
| SYJ211+1.002.p | 54 µs ✓ | 38 µs ✓ | 172 µs ✓ | 21 µs ✓ | 73 µs ✓ | 39.4 ms ✗ | 69 µs ✗ | 63 µs ✗ | 60 µs ✗ | 10.3 ms ✗ | 58 µs ✗ | 59 µs ✗ | 58 µs ✗ |
| SYJ211+1.003.p | 70 µs ✓ | 37 µs ✓ | 250 µs ✓ | 46 µs ✓ | 101 µs ✓ | 107.6 ms ✗ | 123 µs ✗ | 70 µs ✗ | 63 µs ✗ | 106.5 ms ✗ † | 104 µs ✗ | 65 µs ✗ | 65 µs ✗ |
| SYJ211+1.004.p | 81 µs ✓ | 40 µs ✓ | 431 µs ✓ | 11 µs unknown | 119 µs ✓ | 107.8 ms ✗ | 209 µs ✗ | 74 µs ✗ | 70 µs ✗ | 110.8 ms ✗ † | 191 µs ✗ | 74 µs ✗ | 71 µs ✗ |
| SYJ211+1.005.p | 125 µs ✓ | 45 µs ✓ | 777 µs ✓ | 12 µs unknown | 124 µs ✓ | 104.5 ms ✗ | 357 µs ✗ | 81 µs ✗ | 75 µs ✗ | 108.1 ms ✗ | 324 µs ✗ | 86 µs ✗ | 84 µs ✗ |
| SYJ211+1.006.p | 184 µs ✓ | 45 µs ✓ | 1.7 ms ✓ | 14 µs unknown | 145 µs ✓ | 102.3 ms ✗ | 604 µs ✗ | 87 µs ✗ | 85 µs ✗ | 106.2 ms ✗ | 527 µs ✗ | 92 µs ✗ | 94 µs ✗ |
| SYJ211+1.007.p | 347 µs ✓ | 51 µs ✓ | 3.5 ms ✓ | 12 µs unknown | 181 µs ✓ | 101.8 ms ✗ | 921 µs ✗ | 109 µs ✗ | 98 µs ✗ | 106.9 ms ✗ | 859 µs ✗ | 108 µs ✗ | 102 µs ✗ |
| SYJ211+1.008.p | 578 µs ✓ | 52 µs ✓ | 8.2 ms ✓ | 15 µs unknown | 193 µs ✓ | 96.3 ms ✗ | 1.6 ms ✗ | 108 µs ✗ | 106 µs ✗ | 102.8 ms ✗ † | 1.4 ms ✗ | 114 µs ✗ | 114 µs ✗ |
| SYJ211+1.009.p | 1.1 ms ✓ | 56 µs ✓ | 18.6 ms ✓ | 13 µs unknown | 227 µs ✓ | 94.8 ms ✗ | 2.3 ms ✗ | 112 µs ✗ | 112 µs ✗ | 102.0 ms ✗ † | 2.0 ms ✗ | 125 µs ✗ | 120 µs ✗ |
| SYJ211+1.010.p | 2.5 ms ✓ | 57 µs ✓ | 42.0 ms ✓ | 15 µs unknown | 265 µs ✓ | 94.9 ms ✗ † | 3.4 ms ✗ | 133 µs ✗ | 129 µs ✗ | 98.7 ms ✗ | 3.0 ms ✗ | 124 µs ✗ | 124 µs ✗ |
| SYJ211+1.011.p | 5.2 ms ✓ | 64 µs ✓ | 8.7 ms ✓ | 15 µs unknown | 301 µs ✓ | 91.8 ms ✗ | 4.8 ms ✗ | 137 µs ✗ | 129 µs ✗ | 99.7 ms ✗ † | 4.3 ms ✗ | 137 µs ✗ | 134 µs ✗ |
| SYJ211+1.012.p | 11.6 ms ✓ | 60 µs ✓ | 15.3 ms ✓ | 14 µs unknown | 325 µs ✓ | 92.1 ms ✗ † | 6.6 ms ✗ | 152 µs ✗ | 140 µs ✗ | 95.3 ms ✗ | 6.0 ms ✗ | 156 µs ✗ | 144 µs ✗ |
| SYJ211+1.013.p | 23.6 ms ✓ | 72 µs ✓ | 17.0 ms ✓ | 13 µs unknown | 392 µs ✓ | 94.6 ms ✗ † | 9.2 ms ✗ | 160 µs ✗ | 152 µs ✗ | 97.5 ms ✗ † | 8.4 ms ✗ | 168 µs ✗ | 155 µs ✗ |
| SYJ211+1.014.p | 52.4 ms ✓ | 76 µs ✓ | 16.9 ms ✓ | 14 µs unknown | 441 µs ✓ | 93.1 ms ✗ † | 12.3 ms ✗ | 173 µs ✗ | 164 µs ✗ | 96.0 ms ✗ † | 11.8 ms ✗ | 170 µs ✗ | 165 µs ✗ |
| SYJ211+1.015.p | 108.9 ms ✓ | 65 µs ✓ | 15.6 ms ✓ | 15 µs unknown | 483 µs ✓ | 91.8 ms ✗ † | 16.3 ms ✗ | 187 µs ✗ | 175 µs ✗ | 94.3 ms ✗ † | 15.6 ms ✗ | 182 µs ✗ | 178 µs ✗ |
| SYJ211+1.016.p | 229.0 ms ✓ | 69 µs ✓ | 15.5 ms ✓ | 14 µs unknown | 496 µs ✓ | 89.5 ms ✗ † | 22.4 ms ✗ | 192 µs ✗ | 189 µs ✗ | 91.7 ms ✗ † | 21.0 ms ✗ | 200 µs ✗ | 191 µs ✗ |
| SYJ211+1.017.p | 500.2 ms ✓ | 72 µs ✓ | 16.2 ms ✓ | 13 µs unknown | 598 µs ✓ | 87.1 ms ✗ † | 32.0 ms ✗ † | 214 µs ✗ | 205 µs ✗ | 89.1 ms ✗ † | 27.6 ms ✗ | 211 µs ✗ | 210 µs ✗ |
| SYJ211+1.018.p | 1.07 s ✓ | 74 µs ✓ | 15.8 ms ✓ | 14 µs unknown | 609 µs ✓ | 87.5 ms ✗ | 40.2 ms ✗ | 225 µs ✗ | 215 µs ✗ | 87.7 ms ✗ † | 35.9 ms ✗ | 228 µs ✗ | 224 µs ✗ |
| SYJ211+1.019.p | 1.49 s ? memory | 84 µs ✓ | 16.2 ms ✓ | 13 µs unknown | 717 µs ✓ | 84.0 ms ✗ † | 52.3 ms ✗ | 238 µs ✗ | 230 µs ✗ | 87.0 ms ✗ | 48.0 ms ✗ | 247 µs ✗ | 236 µs ✗ |
| SYJ211+1.020.p | 1.61 s ? memory † | 85 µs ✓ | 17.3 ms ✓ † | 15 µs unknown | 761 µs ✓ | 84.4 ms ✗ † | 66.8 ms ✗ | 266 µs ✗ | 254 µs ✗ | 86.1 ms ✗ † | 60.7 ms ✗ | 281 µs ✗ | 253 µs ✗ |

## SYJ212

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYJ212+1.001.p | 42 µs ✓ | 29 µs ✓ | 85 µs ✓ | 13 µs ✓ | 43 µs ✓ | 60 µs ✗ | 21 µs ✗ | 48 µs ✗ | 48 µs ✗ | 134 µs ✗ | 22 µs ✗ | 46 µs ✗ | 45 µs ✗ |
| SYJ212+1.002.p | 53 µs ✓ | 35 µs ✓ | 149 µs ✓ | 12 µs ✓ | 82 µs ✓ | 140 µs ✗ | 26 µs ✗ | 59 µs ✗ | 57 µs ✗ | 141 µs ✗ | 24 µs ✗ | 57 µs ✗ | 60 µs ✗ |
| SYJ212+1.003.p | 125 µs ✓ | 45 µs ✓ | 740 µs ✓ | 13 µs ✓ | 263 µs ✓ | 215 µs ✗ | 31 µs ✗ | 86 µs ✗ | 87 µs ✗ | 180 µs ✗ | 26 µs ✗ | 74 µs ✗ | 74 µs ✗ |
| SYJ212+1.004.p | 2.5 ms ✓ | 67 µs ✓ | 26.9 ms ✓ | 17 µs ✓ | 1.1 ms ✓ | 262 µs ✗ | 40 µs ✗ | 117 µs ✗ | 120 µs ✗ | 257 µs ✗ | 36 µs ✗ | 86 µs ✗ | 82 µs ✗ |
| SYJ212+1.005.p | 506.0 ms ✓ | 83 µs ✓ | 16.3 ms ✓ | 20 µs ✓ | 4.9 ms ✓ | 395 µs ✗ | 47 µs ✗ | 272 µs ✗ | 274 µs ✗ | 402 µs ✗ | 38 µs ✗ | 93 µs ✗ | 91 µs ✗ |
| SYJ212+1.006.p | 1.88 s ? memory | 105 µs ✓ | 16.7 ms ✓ | 18 µs ✓ | 25.8 ms ✓ | 677 µs ✗ | 56 µs ✗ | 681 µs ✗ | 683 µs ✗ | 634 µs ✗ | 44 µs ✗ | 98 µs ✗ | 106 µs ✗ |
| SYJ212+1.007.p | 1.83 s ? memory | 130 µs ✓ | 14.1 ms ✓ | 24 µs ✓ | 81.9 ms unknown | 2.2 ms ✗ | 64 µs ✗ | 309 µs ✗ | 312 µs ✗ | 2.0 ms ✗ | 46 µs ✗ | 109 µs ✗ | 115 µs ✗ |
| SYJ212+1.008.p | 1.37 s ? memory | 158 µs ✓ | 11.1 ms ✓ | 28 µs ✓ | 524.2 ms unknown | 4.4 ms ✗ | 73 µs ✗ | 249 µs ✗ | 256 µs ✗ | 4.0 ms ✗ | 51 µs ✗ | 126 µs ✗ | 126 µs ✗ |
| SYJ212+1.009.p | 1.52 s ? memory | 182 µs ✓ | 7.3 ms ✓ | 39 µs ✓ | 381.0 ms ? memory | 9.0 ms ✗ | 82 µs ✗ | 268 µs ✗ | 265 µs ✗ | 8.0 ms ✗ | 60 µs ✗ | 135 µs ✗ | 133 µs ✗ |
| SYJ212+1.010.p | 1.67 s ? memory | 230 µs ✓ | 5.4 ms ✓ | 75 µs ✓ | 335.1 ms ? memory | 22.1 ms ✗ † | 88 µs ✗ | 278 µs ✗ | 291 µs ✗ | 19.3 ms ✗ † | 66 µs ✗ | 148 µs ✗ | 145 µs ✗ |
| SYJ212+1.011.p | 1.85 s ? memory | 248 µs ✓ | 4.6 ms ✓ | 14 µs unknown | 315.7 ms ? memory | 67.5 ms ✗ | 106 µs ✗ | 305 µs ✗ | 309 µs ✗ | 61.3 ms ✗ | 70 µs ✗ | 157 µs ✗ | 166 µs ✗ |
| SYJ212+1.012.p | 1.99 s ? memory | 267 µs ✓ | 6.1 ms ✓ | 13 µs unknown | 295.7 ms ? memory | 252.2 ms ✗ | 117 µs ✗ | 346 µs ✗ | 351 µs ✗ | 234.2 ms ✗ | 79 µs ✗ | 173 µs ✗ | 172 µs ✗ |
| SYJ212+1.013.p | > 2 s | 344 µs ✓ | 10.7 ms ✓ | 13 µs unknown | 284.4 ms ? memory | 639.6 ms ✗ | 126 µs ✗ | 337 µs ✗ | 341 µs ✗ | 594.8 ms ✗ † | 83 µs ✗ | 188 µs ✗ | 189 µs ✗ |
| SYJ212+1.014.p | > 2 s | 356 µs ✓ | 22.9 ms ✓ † | 14 µs unknown | 266.6 ms ? memory | 1.49 s ✗ | 135 µs ✗ | 400 µs ✗ | 413 µs ✗ | 1.38 s ✗ | 89 µs ✗ | 197 µs ✗ | 201 µs ✗ |
| SYJ212+1.015.p | > 2 s | 527 µs ✓ | 43.6 ms ✓ | 13 µs unknown | 261.8 ms ? memory | > 2 s | 145 µs ✗ | 425 µs ✗ | 416 µs ✗ | 2.05 s ✗ | 95 µs ✗ | 217 µs ✗ | 214 µs ✗ |
| SYJ212+1.016.p | > 2 s | 477 µs ✓ | 86.0 ms ✓ | 12 µs unknown | 247.4 ms ? memory † | > 2 s | 158 µs ✗ | 109.6 ms ✗ | 109.5 ms ✗ | 2.09 s ✗ | 113 µs ✗ | 243 µs ✗ | 230 µs ✗ |
| SYJ212+1.017.p | > 2 s | 426 µs ✓ | 485 µs ✓ | 15 µs unknown | 239.5 ms ? memory | > 2 s | 176 µs ✗ | 420 µs ✗ | 439 µs ✗ | > 2 s | 112 µs ✗ | 245 µs ✗ | 252 µs ✗ |
| SYJ212+1.018.p | > 2 s | 434 µs ✓ | 484 µs ✓ | 13 µs unknown | 218.8 ms ? memory | > 2 s | 189 µs ✗ | 459 µs ✗ | 459 µs ✗ | > 2 s | 121 µs ✗ | 258 µs ✗ | 264 µs ✗ |
| SYJ212+1.019.p | > 2 s | 624 µs ✓ | 685 µs ✓ | 12 µs unknown | 222.2 ms ? memory | > 2 s | 207 µs ✗ | 479 µs ✗ | 506 µs ✗ | > 2 s | 128 µs ✗ | 290 µs ✗ | 284 µs ✗ |
| SYJ212+1.020.p | > 2 s | 580 µs ✓ | 612 µs ✓ | 13 µs unknown | 201.6 ms ? memory | 633.4 ms ? memory | 230 µs ✗ | 503 µs ✗ | 496 µs ✗ | 636.7 ms ? memory | 141 µs ✗ | 337 µs ✗ | 336 µs ✗ |

## Problems/SYN

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYN001+1.p | 55 µs ✓ | 39 µs ✓ | 116 µs ✓ | 18 µs ✓ | 47 µs ✓ | 74 µs ✗ | 25 µs ✗ | 47 µs ✗ | 45 µs ✗ | 112 µs ✗ | 17 µs ✗ | 44 µs ✗ | 48 µs ✗ |
| SYN040+1.p | 49 µs ✓ | 39 µs ✓ | 127 µs ✓ | 19 µs ✓ | 62 µs ✓ | 126 µs ✗ | 27 µs ✗ | 55 µs ✗ | 51 µs ✗ | 137 µs ✗ | 23 µs ✗ | 52 µs ✗ | 56 µs ✗ |
| SYN041+1.p | 52 µs ✓ | 32 µs ✓ | 112 µs ✓ | 17 µs ✓ | 38 µs ✓ | 60 µs ✓ | 38 µs ✓ | 46 µs ✓ | 67 µs ✓ | 121 µs ✗ | 19 µs ✗ | 45 µs ✗ | 45 µs ✗ |
| SYN044+1.p | 71 µs ✓ | 42 µs ✓ | 198 µs ✓ | 16 µs ✓ | 90 µs ✓ | 144 µs ✓ | 43 µs ✓ | 56 µs ✓ | 81 µs ✓ | 150 µs ✓ | 42 µs ✓ | 51 µs ✓ | 85 µs ✓ |
| SYN045+1.p | 56 µs ✓ | 56 µs ✓ | 147 µs ✓ | 17 µs ✓ | 70 µs ✓ | 99 µs ✓ | 49 µs ✓ | 68 µs ✓ | 98 µs ✓ | 95 µs ✓ | 48 µs ✓ | 66 µs ✓ | 100 µs ✓ |
| SYN046+1.p | 54 µs ✓ | 38 µs ✓ | 119 µs ✓ | 18 µs ✓ | 55 µs ✓ | 128 µs ✗ | 21 µs ✗ | 50 µs ✗ | 46 µs ✗ | 124 µs ✗ | 21 µs ✗ | 62 µs ✗ | 54 µs ✗ |
| SYN047+1.p | 65 µs ✓ | 49 µs ✓ | 214 µs ✓ | 16 µs ✓ | 97 µs ✓ | 138 µs ✗ | 24 µs ✗ | 77 µs ✗ | 72 µs ✗ | 153 µs ✗ | 21 µs ✗ | 58 µs ✗ | 60 µs ✗ |
| SYN387+1.p | 47 µs ✓ | 29 µs ✓ | 80 µs ✓ | 15 µs ✓ | 30 µs ✓ | 42 µs ✗ | 17 µs ✗ | 38 µs ✗ | 38 µs ✗ | 44 µs ✗ | 17 µs ✗ | 38 µs ✗ | 39 µs ✗ |
| SYN388+1.p | 44 µs ✓ | 28 µs ✓ | 79 µs ✓ | 14 µs ✓ | 38 µs ✓ | 58 µs ✗ | 21 µs ✗ | 39 µs ✗ | 41 µs ✗ | 57 µs ✗ | 22 µs ✗ | 42 µs ✗ | 40 µs ✗ |
| SYN389+1.p | 44 µs ✓ | 29 µs ✓ | 101 µs ✓ | 15 µs ✓ | 37 µs ✓ | 105 µs ✗ | 23 µs ✗ | 44 µs ✗ | 42 µs ✗ | 111 µs ✗ | 21 µs ✗ | 40 µs ✗ | 40 µs ✗ |
| SYN390+1.p | 42 µs ✓ | 32 µs ✓ | 85 µs ✓ | 15 µs ✓ | 37 µs ✓ | 47 µs ✓ | 22 µs ✓ | 34 µs ✓ | 46 µs ✓ | 43 µs ✓ | 22 µs ✓ | 34 µs ✓ | 46 µs ✓ |
| SYN391+1.p | 57 µs ✓ | 37 µs ✓ | 138 µs ✓ | 15 µs ✓ | 73 µs ✓ | 273 µs ✓ | 50 µs ✓ | 63 µs ✓ | 104 µs ✓ | 329 µs ✓ | 51 µs ✓ | 64 µs ✓ | 108 µs ✓ |
| SYN392+1.p | 59 µs ✓ | 42 µs ✓ | 160 µs ✓ | 14 µs ✓ | 91 µs ✓ | 128 µs ✗ | 21 µs ✗ | 76 µs ✗ | 72 µs ✗ | 132 µs ✗ | 21 µs ✗ | 53 µs ✗ | 56 µs ✗ |
| SYN393+1.p | 124 µs ✓ | 45 µs ✓ | 719 µs ✓ | 16 µs ✓ | 233 µs ✓ | 162 µs ✗ | 36 µs ✗ | 130 µs ✗ | 126 µs ✗ | 180 µs ✗ | 36 µs ✗ | 113 µs ✗ | 113 µs ✗ |
| SYN416+1.p | 43 µs ✓ | 29 µs ✓ | 82 µs ✓ | 13 µs ✓ | 31 µs ✓ | 53 µs ✗ | 18 µs ✗ | 43 µs ✗ | 41 µs ✗ | 57 µs ✗ | 17 µs ✗ | 44 µs ✗ | 43 µs ✗ |
| SYN915+1.p | 29 µs ✓ | 27 µs ✓ | 65 µs ✓ | 11 µs ✓ | 23 µs ✓ | 32 µs ✓ | 21 µs ✓ | 26 µs ✓ | 34 µs ✓ | 29 µs ✓ | 18 µs ✓ | 26 µs ✓ | 34 µs ✓ |
| SYN916+1.p | 38 µs ✗ | 31 µs ✗ | 66 µs ✗ | 26 µs ✗ | 34 µs ✗ | 41 µs ✗ | 16 µs ✗ | 34 µs ✗ | 37 µs ✗ | 45 µs ✗ | 15 µs ✗ | 33 µs ✗ | 33 µs ✗ |
| SYN977+1.p | 46 µs ✓ | 33 µs ✓ | 129 µs ✓ | 16 µs ✓ | 44 µs ✓ | 54 µs ✗ | 21 µs ✗ | 44 µs ✗ | 42 µs ✗ | 54 µs ✗ | 21 µs ✗ | 44 µs ✗ | 43 µs ✗ |
| SYN978+1.p | 43 µs ✓ | 29 µs ✓ | 92 µs ✓ | 13 µs ✓ | 44 µs ✓ | 50 µs ✓ | 30 µs ✓ | 39 µs ✓ | 59 µs ✓ | 51 µs ✓ | 29 µs ✓ | 44 µs ✓ | 65 µs ✓ |

## SYN007

| problem | iltp-classical: classical embedding j1 | iltp-classical: classical sat j1 | iltp-classical: classical auto j1 | iltp-classical: classical table j1 | iltp-classical: classical tableau j1 | iltp: intuitionistic embedding j1 | iltp: intuitionistic ljt j1 | iltp: intuitionistic sat j1 | iltp: intuitionistic auto j1 | iltp: minimal embedding j1 | iltp: minimal ljt j1 | iltp: minimal sat j1 | iltp: minimal auto j1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| SYN007+1.014.p | 0 µs error | 626 µs ✓ | 670 µs ✓ | 14 µs unknown | 217.2 ms ? memory | 0 µs error | 193 µs ✗ | 380 µs ✗ | 362 µs ✗ | 0 µs error | 209 µs ✗ | 373 µs ✗ | 373 µs ✗ |
