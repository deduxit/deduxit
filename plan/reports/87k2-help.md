# 87k2: the help and the manual's commands

Step 87k2 of `plan/87-refactor.md` (wave K, after 87i1 and 87i2): theme
F4 as it concerns the command, F-7a-06 and F-7a-16 above all. Opus 5.5
at high, cores 4-9. Chain on `zmrutvoo` (87i2 with the brief):

| change | what |
|---|---|
| `xukvwwxq` | Shape every command's help alike and move flags off the suites that ignored them |
| `vxlovxso` | Show every suite's subcommand where the manual proves, steps and prints |
| `qroklnrt` | Rebless the behaviour lock for the help's new shape and the flags moved |

## What landed

- **One order of headings on every command** (F-7a-16): Logic, Input,
  Output, Search, Limits, Batch, after clap's Options (`-h`, `--help`,
  `--settings`). clap orders headings by each one's first argument,
  hidden ones included, so `cli/src/help.rs`'s `help::command()` moves
  the arguments heading by heading with `mut_arg` (which pushes one
  last). Before, `check` showed Limits, Input, Logic, Output, `grade`
  Input, Logic, Output, Limits, `interpolate` Input, Output, Limits,
  Logic. `seq print`'s suites have headings since 87i1.
- **Every command's and suite's help ends with an example and its
  chapter** (F-7a-06): `Example:` with one invocation and `Manual:` with
  the chapter's URL under `deduxit.github.io/deduxit/manual/`, in `-h`
  and `--help`, 48 commands (`help::PAGES`). `main`, `completions` and
  `man` read `help::command()`, so the man pages end the same way. A
  unit test wants an entry for every command a user can call and each
  chapter in `docs/src`; `cli.rs`'s
  `every_help_ends_with_an_example_that_runs` walks the help from the
  binary and runs every example with `sh` in one folder, in the help's
  order, so the workspace's examples build on the file `workspace new`
  makes.
- **The long help cut to what the manual does not say** (F-7a-06):
  `--method` (686 words with its values, now 280), `--engine`, `--mode`,
  `--memory-limit` of `prove` and `interact`, `--derivation-limit`,
  `--stats`, `--format`'s JSON and Rocq values, the input formats,
  `--classical-work`, `--cores`, each naming the chapter that says the
  rest. `--style` keeps every format's fields: the export chapter defers
  to it, and `the_style_help_names_every_option` holds it so.

  | help | lines before | after | words before | after |
  |---|---|---|---|---|
  | `prove ordinary --help` | 504 | 499 | 6631 | 5485 |
  | `prove linear --help` | 440 | 446 | 5573 | 4855 |
  | `prove modal --help` | 254 | 206 | 3320 | 2315 |
  | `interact linear --help` | 295 | 301 | 3514 | 3214 |
  | `check --help` | 285 | 291 | 3642 | 3398 |

  Lines measure paragraphs, not length: clap prints a paragraph as one
  line (the crate has no `wrap_help`), and the example and the link add
  six lines to every help. The audit's 538 lines of `prove --help` were
  one command for every suite; 87i1's suites took most of that.
- **Each flag where it acts**: `--ill-syntax` is `IllSyntaxArgs`, on
  `prove linear`, `interact linear`, `seq print linear`, `seq json
  linear` and `grade`. Sixteen commands showed it and ignored it:
  `prove ordinary`, `prove modal`, `interact ordinary`, `interact
  calculus`, `seq print ordinary|modal`, `seq json ordinary|modal`, `seq
  fragment` (which reads every text in the classical syntax), `seq
  normalize`, `seq translate`, `interpolate`, `resolve`, `herbrand`, `term
  inhabit`, `term enumerate`. `prove modal` drops `--net` and `--lambda`,
  which `modal::flags` refused (that function is gone), and
  `--lambda-notation`, `--lambda-types`, `--compact` and
  `--classical-sides`, which nothing read for a modal derivation
  (`view.compact` and `view.classical` are the linear derivation's; the
  modal derivation is a `rules::Drawing`). `--net`, `--compact` and
  `--classical-sides` are `ProofView`, flattened beside `OutputArgs` into
  `prove ordinary` (the image's proof), `prove linear`, `check` and
  `eliminate`. A changelog line under "What breaks" names them.
- **A fault found on the way** (departs from the plan: the brief moves a
  flag that does nothing off its command, and keeps behaviour otherwise;
  `grade` is a command of linear logic, where the flag belongs, so it now
  applies it): `grade` showed `--ill-syntax` and never
  applied it (its `settings()` did not ask for it), so `grade --mode
  intuitionistic --ill-syntax one-sided '|- ~A par A'` was refused as a
  parse error. It applies it now; `cli.rs`'s
  `grade_reads_the_ill_syntax_it_is_given`, and a line under Fixed.
- **The manual**: "Decide a sequent" opens with `prove ordinary`, `prove
  linear` and `prove modal` in that order, its verdict table names both
  pairs of words, "Read why a sequent is not valid" shows an ordinary and
  a modal countermodel beside two linear reasons, and "Choose the logic"
  gives `--logic`, `--mode` and `--system` with an example each. "Prove
  step by step" opens with a whole session of `interact ordinary`,
  `interact linear` and `interact calculus` (NJ), says how each numbers
  its formulas, and its closing section says what each suite adds (its
  old line said the ordinary session lacks `invertible`, which it has).
  The export chapter's section on `seq` shows `seq print` and `seq json`
  of each suite and `seq fragment`, in the page's order. Every block runs
  under `cli/tests/readme.rs`.
- **The guide**: the reference's list of commands names each suite in
  the page's order, and says where the moved flags are and that every
  `--help` ends with an example; `SKILL.md` says so in one line, within
  its budget (7 987 bytes of 8 000).
- **Headings for the flags that had none**: `seq print`'s and `seq
  json`'s `--format`, `--standalone`, `--output`, `--optimize` and
  `--memory-limit`, `check`'s and `eliminate`'s `--file`, `eliminate`'s
  `--steps`, `--node-limit`, `--drawings-limit` and `--at`, `seq
  fragment`'s `--memory-limit`, the session's `--invertible` and the
  workspace's `--logic`, `--system` and `--mode` (F-7a-16's verdict:
  every flag under a heading).
- **The sequent's own help** no longer gives a linear example on every
  suite ("such as `A, A -o B |- B`", which `prove ordinary` and `prove
  modal` refuse), and `seq print` and `seq json` no longer end with
  `prove`'s three examples.
- **Records**: `.claude/rules/cli.md` (the help's pass and `PAGES`, the
  split structs and why each `settings()` asks only its own ids, `prove
  modal`'s flags), the changelog's What breaks, Added, Changed and Fixed.

## Decisions, and why

- **One pass over the built command, not declaration order**: the
  headings' order followed the order the structs flatten, which differs
  per command and broke whenever a piece was added. `mut_arg` moving an
  argument last is clap's documented behaviour (`cli.md` already warned
  of it for `mut_args`); taking each subcommand in turn keeps their
  order, and clap fixed each argument's place within its heading when it
  was added.
- **The example and the link in `after_help`**, as clap's own examples
  and `gh` do (an `EXAMPLES` and a `LEARN MORE` section), styled as
  clap's headings. A command that had no long text gets none, so `-h`
  does not claim that `--help` shows more.
- **Splitting the shared structs over hiding the flags**: clap cannot
  remove a flattened argument from one subcommand, and a hidden flag is
  still accepted, which the brief rules out ("changes what a suite
  accepts"). `ProveArgs` and `InteractArgs` keep a default of the pieces
  a suite lacks, as they did for the other suites' flags.
- **Lambda-terms in the help's examples are written with `λ`**: roff
  takes `\f` as a font escape, and `mandoc -T lint` warned on the
  backslash clap_mangen wrote.

## Departures

- The help's shape and the flags' moves are one commit, since both
  rewrite `argument_parsing.rs` and `settings.rs` (departs from one theme
  per commit).
- `interact`'s session flags (`InteractCommon`) stay global under
  `interact`, so every suite shows them, `--structural` (LK and LJ alone)
  among them: `interact --state FILE` takes them before it knows the
  suite from the file. Splitting them per suite would change what
  `--state` accepts; left as they are (departs from the plan in part).
- 87k1 has no brief yet; this step rewrote the openings of the proving
  and sessions chapters, which 87k1's "the manual's chapter on proving
  step by step" will build on.

## The net

On the final chain, cores 4-9, 8 GiB:
- `gate` passed: Clippy (the workspace, then the core crate without
  `parallel`), the workspace's tests (the lock, README's, the manual's
  and the guide's examples, and every help example), both `cargo hack`
  runs, the ratchet within its ceilings (it notes cache-miss moves on
  search-chain-128, ordinary-ljt, search-chain-fo-32 and session-rules,
  never a failure; the search is not touched).
- nix, under the lock: `treefmt`, `conventions`, `typos`, `manual`,
  `manual-links`, `doc-private` and `terminal` (48 pages lint clean with
  the new endings, every shell loading its script) built.
- The lock: the help files of `prove`, `check`, `grade`, `interact` and
  `seq print` and the command list change as described, three new calls
  (`error-ill-syntax-outside-linear`, `error-net-in-modal`,
  `help-prove-modal`); no other output moved.
- No target sets: no search changed.

## Review

`fresh-reviewer` on Opus at high, once, asked to read the help and the
chapters as a user. It walked all 48 helps, ran every example, and found
the headings in one order, every chapter linked, `--method` cut and the
moved flags refused. Its eight points:

1. The example test passed an example whose shell redirection failed:
   `sh` exits 1 then too, and `completions`' example wrote into a folder
   that need not exist. Fixed: the example makes the folder first, and
   the test fails on a line of the shell's own (`sh: `).
2. "A flag is offered only where it does something" overstated: `--kernel`
   does nothing under `prove modal` (its certificate is always deduxit's
   own) and `interact`'s global `--structural` nothing in the linear
   session. Fixed in wording (changelog, guide, rules), and both are left
   open below.
3. "Decide a sequent" said every not-valid ordinary sequent gets a Kripke
   model; the classical default gives a reason, and first order a finite
   structure. Fixed.
4. It said ordinary logic always ends; a first-order sequent can end
   unknown. Fixed: propositional ordinary logic's default ends,
   first-order may not.
5. `--mode`'s new help named `--ill-syntax` on commands without it, and
   said "in its own syntax" where `seq fragment` reads the classical one.
   Fixed.
6. `grade`'s fix changes a verdict the brief keeps and was not marked.
   Marked as a departure above.
7. Parts of F-7a-16 and F-7a-06 left: flags with no heading, the
   sequent's linear example on every suite, `seq`'s borrowed tips.
   Fixed, as listed above.
8. "Get the outcome as JSON" named linear logic's fields alone. Fixed:
   the section says what every suite's outcome holds.

## Left open

- `--kernel` under `prove modal` does nothing (a modal certificate is
  always for deduxit's library); `RocqArgs` is one piece with `--lemma`
  and `--prelude`, which act there.
- `interact`'s session flags stay global, so every suite shows them.
- "Show the derivation" and "Get the outcome as JSON" in "Decide a
  sequent" show `prove linear` alone; the suites' own chapters show
  theirs.

## What the next steps must know

- A new command adds its row to `help::PAGES` (an example that runs in
  the help's order, in one folder), or two tests fail.
- A new flag of one suite goes into that suite's struct, and its
  `settings()` asks for its id only there.
- The manual's chapters on proving, sessions and `seq` open with every
  suite in the page's order; a new suite joins each opening.
