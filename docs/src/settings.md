# The settings file

`--settings FILE` reads settings from a JSON file. Every command that
takes it lists it in its `--help`. The file holds the same settings the
flags set, in the form a front end keeps (the library's `Settings`).

## What the file holds

The file is a JSON object with any of these keys. The first five apply
to every suite; the others each hold one suite's options, in the order
ordinary logic, linear logic, lambda-terms.

| key | holds |
|---|---|
| `clock` | the time limits, and when a pool of threads joins the search |
| `limits` | the resources a call may use, such as memory and the sequent's size |
| `view` | how a derivation is shown |
| `export` | the options of every output format, as `--style-file` holds them |
| `session` | how a session takes steps of its own |
| `ordinary` | how ordinary logic is decided: the translation, the method, and the bounds of the connection prover and the model search |
| `linear` | the linear suite's options: `search`, the search's; `batch`, how a batch shares the machine and its entries' mode; `input`, how the input is read; `cut`, how cut elimination proceeds and when it stops |
| `lambda` | how a lambda-term is printed |

Each key holds the fields the flags set. A flag's `--help` names its
field in parentheses: `--copies` sets `linear.search.copies`, `--timeout` sets
`clock.time_limit_ms`, and `--memory-limit` sets `limits.memory_bytes`.
`null` lifts a bound, as `none` does on the command line:
`{"limits": {"memory_bytes": null}}`. A key or field deduxit does not
know is an error.

The file is read whole, up to 16 MiB, and never from standard input,
which carries the sequent.

A [workspace](workspace.md) has bounds of its own under
`limits.workspace`: `nodes` (1 024 by default), `records`, the runs it
keeps (4 096), `log`, the edits undo keeps (256), and `bytes`, the bytes
of its values (64 MiB). Past the edits kept, the oldest is forgotten;
past any other bound, the change is refused.

## How the file and the flags combine

- A field the file leaves out keeps the command's default.
- A flag given on the command line overrides the file. A flag that is
  not given leaves the file's value as it is.
- A flag that only switches something on one way (`--no-check`)
  cannot undo the file's value: change the file instead.
- `linear.batch.mode` is the mode of a batch's entries that name none,
  as `prove linear --mode` sets it, or `null` for none. `--mode` given on
  the command line overrides it; with neither, the mode is classical.
- The settings hold no logic: `prove ordinary --logic` names it,
  classical by default. The file's `ordinary.translation` and
  `ordinary.method` apply under `prove ordinary`, the translation unless
  `--translation` names one.
- The bounds `ordinary.path_length`, `ordinary.restricted_backtracking`,
  `ordinary.model_size` and `ordinary.model_worlds` are those of
  `--path-length`, `--restricted-backtracking`, `--model-size` and
  `--model-worlds`. They apply wherever an ordinary sequent is decided:
  under `prove ordinary`, and in `seq translate`, `seq normalize`,
  `interpolate` and `resolve`, which decide their sequents too.
- The search's own options under `linear.search` are also those of the
  embedding's search wherever an ordinary sequent is decided.
- The keys of 0.8.0 that moved in 0.9.0 (`search`, `batch`, `input` and
  `cut` under `linear`, `styles` as `export`, `interactive` as
  `session`) are refused as any unknown key is: move them in the file.

## Example

```console
$ echo '{"linear": {"search": {"copies": 0, "engine": "focus"}}}' > settings.json
$ deduxit prove linear --settings settings.json "|- ?(~a * ~a), a * a * a * a"
unknown (MELL, classical, focus engine): the copy bound of 0 was reached after 300.39µs; raise it with --copies N, or lift it with --copies none to deepen it while the time limit lasts
$ deduxit prove linear --settings settings.json --copies 3 "|- ?(~a * ~a), a * a * a * a"
unprovable (MELL, classical, focus engine): the search was exhaustive
```
