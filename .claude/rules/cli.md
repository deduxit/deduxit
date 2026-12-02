---
paths:
  - "cli/**"
---

# deduxit-cli: the `deduxit` command

Loaded when a file under `cli/` is read or changed. The package is `deduxit-cli`, the
binary `deduxit` (`[[bin]]` in `cli/Cargo.toml`; `meta.mainProgram` in
`modules/workspace.nix` so that `nix run` finds it).

## Layout

- **The suite under the verb** (0.9.0, P1): `prove` takes `ordinary`,
  `linear` or `modal` (`ProveSuite`), `interact` takes `ordinary`,
  `linear` or `calculus` (`InteractSuite`), `seq print` and `seq json`
  take `ordinary`, `linear` or `modal` (`PrintSuite`, `JsonSuite`), each
  suite an `Args` struct of its own flattened from shared pieces
  (`ProveCommon`, `EngineArgs`, `SearchArgs`, `OrdinaryBounds`,
  `BatchArgs`, `PrintCommon`, `JsonCommon`), in the page's order, with
  its own syntax after its help (`ORDINARY`, `SYNTAX`, `MODAL`). The
  member is one flag with the command's default (the library has none):
  `--logic` classical (`OrdinaryArgs`), `--mode` classical (`ModeArgs`,
  an `Option<Mode>` read through `named::<Mode>`, `mode()` classical
  where none is named, `given()` for `check`, `eliminate` and `grade`,
  which take `--mode` without a suite), `--system` K. The code below the
  parser reads one value per verb as before: `ProveSuite::args` builds
  `ProveArgs` (now a plain struct with a `suite`), the flags a suite
  lacks at their defaults (`defaults::<T>()` parses no words into a
  piece), and `ProveArgs::settings` applies only the suite's flags, so
  `every_id_asked_is_an_argument` holds on every suite.
  `interact`'s session flags (`InteractCommon`) are global
  (`interact_flag`), so `interact --state FILE` resumes a saved session
  with no suite (the file names its own) and the flags still stand
  before or after a suite; `InteractCommand::args` refuses a suite beside
  `--state` and gives clap's missing-subcommand error with the suites as
  its tip. The one-suite verbs stay plain (`resolve`, `herbrand`,
  `interpolate`, `seq normalize|translate|fragment`, `eliminate`,
  `term`), and so do `check`, `grade`, `workspace` and the batch's
  records, which name their logic. The shorthand mode flags (`-i`, `-a`,
  `--mix`, `--cyclic`, `--lambek`, `--empty-antecedents`) and `prove
  --linear` (now `prove ordinary --image`) are gone with no alias.
  `seq print ordinary` and `seq print modal` print text alone: the
  library writes no LaTeX, Typst or SVG of an ordinary or modal sequent;
  `--image` prints the linear image in every format.
- **The flags a suite ignored or refused are not flattened into it**
  (0.9.0, 87k2; still offered where they do nothing: `--kernel` under
  `prove modal`, whose certificate is always deduxit's own, and
  `interact`'s global session flags, such as `--structural`, under every
  suite, since `--state FILE` takes them before it knows the suite): `--ill-syntax` is `IllSyntaxArgs`, on `prove linear`, `interact
  linear`, `seq print linear`, `seq json linear` and `grade` (which did
  not apply it before); `seq fragment` reads every text in the classical
  syntax and takes none. `--net`, `--compact` and `--classical-sides` are
  `ProofView`, flattened beside `OutputArgs` into `prove ordinary`, `prove
  linear` and `ProofArgs`, and `LambdaOutput` is the two prove suites'
  and `check`'s: `prove modal` takes neither. `ProveArgs` and
  `InteractArgs` hold the absent pieces at their defaults
  (`InteractArgs::ill` is `None` outside the linear session), and each
  `settings()` asks `Apply::set` about an id only where the command has
  it, since `every_id_asked_is_an_argument` holds every id asked to an
  argument of that command. `Show::new` takes `net` beside the output.
  The long help of a flag says what the manual does not and names the
  chapter that does; `--style` keeps every format's fields, since the
  export chapter defers to it (`the_style_help_names_every_option`).
- **One declaration per common flag** (0.9.0, P17): `--settings` is
  `SettingsArgs`, one wording on every command that reads settings
  (`path()`), flattened in where each command once declared its own; a
  command's own notes on its settings (the workspace's) go into its
  help. The time limit and the bounds are `LimitArgs` (87c9), whose
  words per command come by `mut_args`. `seq translate --translation`
  names the negative translation as the workspace's `ordinary.translate`
  does (it was `--by`); `prove ordinary --translation` is the embedding
  and says so. `--quiet` stays in the output group of `prove`, `check`
  and `eliminate`, the commands with a derivation to leave out (departs
  from the plan, which asked it on every command that runs something:
  the other commands' output has no verdict line of its own to keep).
- `argument_parsing.rs`: the clap tree. Doc comments are the `--help`
  text: the first paragraph is the short help (no trailing period, clap's
  style), later paragraphs the long help. The sequent syntax is one
  `SYNTAX` string shown after the help of every command that reads a
  sequent. `Cli::command().debug_assert()` in its tests catches
  inconsistent definitions.
- **Help headings and `-h`** (`argument_parsing.rs`): every flag of
  `prove`, `interact`, `check` and `eliminate` names one of the heading
  constants (`LOGIC`, `INPUT`, `OUTPUT`, `SEARCH`, `LIMITS`, `BATCH`) in
  its `#[arg(help_heading = …)]`; a flag without one lands under
  "Options" at the top. clap (4.6) orders the headings by the first
  argument that names each, hidden ones included, so `help::command`
  (`help.rs`, what `main` parses with and `completions` and `man` read)
  moves the arguments heading by heading with `mut_arg`, which pushes one
  last, into `ORDER` (Logic, Input, Output, Search, Limits, Batch; 0.9.0,
  F-7a-16): no command depends on declaration order for its headings.
  The same pass ends every command's `-h` and `--help` with its example
  and its chapter (`PAGES`, keyed by the words after `deduxit`;
  `every_command_has_an_example_and_a_chapter` wants an entry for every
  command a user can call, and `cli.rs`'s
  `every_help_ends_with_an_example_that_runs` runs each example with
  `sh`, in the help's order and in one folder, so the workspace's build
  on the file `workspace new` makes; a new command adds its row). It
  takes each subcommand with `mut_subcommand`, which also pushes it last,
  in turn, so their order stays. `Cli::command()` alone, which the tests
  and `hint.rs` re-parse with, has neither. The expert flags are `hide_short_help` (the
  search's tuning, the limits past `--timeout` and `--memory-limit`, the
  batch's flags for large runs), and each command that hides one ends
  `-h` with `every_option!()` ("--help shows every option.") through an
  `after_help`/`after_long_help` pair; `cli.rs`'s
  `short_help_keeps_to_the_common_flags` pins it. `readme.rs` checks the
  guide's flags against `--help`, so a flag hidden from `-h` still passes.
- `hint.rs`: the hints on a newcomer's first errors, outside the
  library's messages. `command_line` adds a clap `tip:` (`ContextKind::
  Suggested`): for an unknown subcommand with no similar one, `deduxit
  prove WORDS`; for an argument a command with a `sequent` does not take
  (not starting with `-`), the sequent quoted: the command line is
  parsed again without each refused word (bounded by the words), and the
  sequent is then the words of the command line as written from the
  first refused word or the sequent, whichever comes first, up to a flag
  (`-o` is the implication, which a re-parse reads as `--output`).
  `sequent_at` finds the word clap reads as the sequent by putting a
  mark in its place, since an equal word may stand before it.
  `parse` runs after a command failed with a parse error: a sequent
  argument whose text ended early while words follow it is shown quoted
  the same way, behind `|- ` where it has no turnstile and is linear;
  `prove` reading `NAME: SEQUENT` lines from a file or standard input as
  one sequent (an unexpected `:`, or a word at the start of a line past
  the first) names `--input-format lines`. Quoting is POSIX shell's:
  single quotes around `!` and the other characters special in double
  quotes.
- `lib.rs`: the package's library `deduxit_cli`, which holds everything
  behind one public `main` (the modules and their items are crate-private:
  the library is the binary's, not an API, and the published rustdoc shows
  `main` alone; the flake's `doc-private` check documents the rest):
  dispatch, the exit status, the Ctrl-C flag, and
  the parse error with a caret under the failing character
  (`parse_error`: the line of the input the character is in; of a long
  line the `CONTEXT` characters on either side, with `…` where it is
  cut, and then the character's number in the line, as the line's number
  when the input has several; the caret's indent is written as spaces,
  never as a format width, which panics above 65 535; a library hint is
  followed by the flag that reads the other syntax, matched by the
  hint's first words: `--ill-syntax one-sided` after "intuitionistic
  linear logic has no" here, `--logic classical` after "-> is ordinary
  logic's arrow" in `hint::parse`: `or run deduxit prove ordinary` (the
  command's ordinary suite, `Command::ordinary_beside`), or `--logic
  classical` for `grade`, so a reworded hint in core changes
  the match too). `main` parses the OS strings (a path need not be
  UTF-8) and gives the hints a lossy copy. `main.rs` is
  one call into it and is `doc = false`: the binary is named `deduxit` like
  the core crate, and documenting it would overwrite the library's docs.
- `io.rs`: input from the argument, `--file` (`-` is standard input) or
  standard input, refused when standard input is a terminal; output to
  `--output` or standard output. A file's kind is `--input-format`
  (`InputFormat`), else its extension's (`InputFormat::of`: `.p` an LLTP
  problem through `lltp::read`, or in ordinary logic a TPTP problem,
  `.spec` a coverability problem through `mist::read`, decided in
  affine mode whatever the flags say (`SequentInput::mode`,
  `io::affine_for`, in `prove`, the batch and `interact`: the question
  of coverability is affine mode's, and exact reachability answered a
  coverable target unprovable; no flag takes weakening away, so none is
  refused), `.json` a JSON sequent, else text), never
  guessed from the text (`A` is an atom and a file name alike);
  `sequent_in` reads the four formats of one sequent, `admit` applies
  `--occurrence-limit`. The formats of many (`lines`, `jsonl`,
  `problems`) are refused outside `prove`'s batch. The text goes to the
  parser as it was read, untrimmed, so that the line and character a
  parse error names are those of the file.
- `batch.rs`: `prove` over many sequents (`is_batch`: `--file` more than
  once or a directory, `--files-from`, a format of many). `Entries` reads
  the inputs lazily in order (a directory sorted, links followed, a
  canonical path walked once; a list line by line or by NUL; a file of
  lines as it is read), so a stream on standard input is answered line by
  line. A sequent given as the argument is refused beside a batch's
  input, exit 2 (clap's `conflicts_with` names `--file` alone: the other
  commands lack `--files-from`, and a format of many is a value); it was
  ignored, and the batch's own status answered for it. A JSON Lines line
  (`record`) is read member by member (`Members`, each value its raw
  text, serde_json's `raw_value`): a line with any of `name`, `mode`,
  `sequent` is a record, whose other keys, repeated keys and missing
  `sequent` are its error, and its JSON sequent goes to the reader of
  `--input-format json` as written; through `serde_json::Value` a line
  without `sequent` was read as a bare sequent in the flags' mode and a
  repeated key silently took the last value. Each entry is decided by `Shared::answer` on a worker of the
  library's `search::batch::run`, which keeps the order; the main thread
  writes and flushes each result. `--isolate` runs `deduxit` itself per
  entry with the command's whole command line and, right after the
  subcommand, the hidden `--entry-name`, `--entry-mode`,
  `--entry-format` and `--entry-file` (standard input when absent), as a
  batch of one whose line the parent relays; a child reads no input of
  the batch's and starts no child, so no flag is filtered out by its
  spelling (a filter by name missed `-qf DIR`, bundled short flags, and
  answered every entry with the directory's first). A child that
  outlives its time limit by `CHILD_GRACE` is killed; one still searching
  when Ctrl-C comes or the batch's limit passes is killed and its entry
  is unknown, as in this process (the child installs `catch_interrupt`
  too: it died by the signal, and its entry read as an error).
- `ordinary.rs`: ordinary logic under `prove ordinary` (`OrdinaryArgs`,
  `--logic` classical by default, and `--translation`; the suite has no
  `--mode`: the image's mode is the translation's). `SequentInput::image` reads the input as
  ordinary text, or as a TPTP problem (its `include('NAME').` lines
  inlined by `io::included`, from `$TPTP`, else the problem's directory
  and those above it, the working directory's for an argument; a stack,
  `INCLUDE_DEPTH` 32 and a name repeated in it refused, so a cycle ends;
  the batch inlines per entry with the entry's path; the problem and its
  includes read by `io::read_tptp`, through the library's
  `ordinary::tptp_text`, which takes a byte that is no UTF-8 in a `%`
  comment (the reader's only kind) as U+FFFD and refuses one
  elsewhere naming its line, since ILTP writes authors' names in
  Latin-1 and the harness's `text_of` reads files the same way) for `--input-format tptp` or a `.p`
  file in ordinary logic (`InputFormat::of(path, ordinary)`; without
  ordinary logic a `.p` file stays LLTP and `tptp` is refused), translates it
  and admits the image under `--occurrence-limit`. The verdict line is
  `valid`/`not valid`/`unknown` with the logic, the translation and its
  target (`ordinary::verdict_line`); the exit statuses are the image's,
  but an unprovable image of a first-order sequent is unknown, exit 3
  (`ordinary::incomplete`, `ordinary::status`, under `--image` the
  image's as before), and `--format rocq` writes no certificate for it
  (`prove.rs`, under `--image` too, since the line says unknown there
  as well): a certificate goes with a verdict, and the one written
  before, the image's classical assignment over `Prop`, bound the atoms
  by their identifiers and wrote them as `p(a)`, which Rocq refused.
  The library's `rocq::write_not_valid` still writes that text when it
  is handed a first-order image.
  The derivation shown is the read-back (`ordinary::derivation`: the
  linear derivation under the view's bounds, `read_back`, `check`, then
  the format's `ordinary` writer, Rocq's being the certificate over
  `Prop`), drawn with its weakenings and contractions as
  `view.structural` says (`--structural`, admissible by default, so the
  behaviour lock's `file-tptp` draws G3's axiom; Rocq always explicit,
  `ordinary::shown`), or with `--image` the linear proof as without
  ordinary logic. A
  read-back that fails its check is an error (exit 2), a defect. JSON is
  the ordinary outcome (`ordinary::write_json`), made from the image's
  outcome by the library's `Image::outcome` (a refused derivation is
  `Evidence::Image`, the verdict standing), so every method writes one
  shape at level 12; `--image` writes the image's outcome alone, as
  before; `--net --format json` the net. The batch does the same in its
  records and its JSON files (`write_native` writes the ordinary
  outcome). `check` reads it (`read_document` probes `logic`, `verdict`
  and `clausal_proof` first): `check_ordinary` checks a derivation by
  its calculus with the image's proof (`check_derivation`), the image's
  proof alone (`check_into`), the image's refutation of a propositional
  sequent (`check_disproof`); a clausal proof's counts, a "not valid" of
  LJT or the SAT solver, a first-order "not valid" by the image's
  refutation (a hand-edited file: `prove` writes it unknown, reason
  `incomplete`; the image's sequent counts as first-order with a
  quantifier as well as with first-order tables, since a JSON sequent
  without its tables reads with quantifiers and none; a structure or
  Kripke structure beside an image is not checked, since nothing ties
  its sequent to the image's), a propositional "not valid" whose image
  refutation does not stand for the outcome (`untied`: a translation
  that does not decide the outcome's logic; a refutation of a
  goal, or in another mode than `Translation::target().mode`; a
  structure or Kripke structure beside it; a countermodel, right or
  refused at a bound, whose sequent translated by the outcome's logic
  and translation prints otherwise than the image, which is safe since
  a countermodel is propositional; answering unknown for every refused
  countermodel would have made an honest outcome with a large
  countermodel unknown), a valid outcome whose image proof is not tied
  to it (`image_untied`, shared with `untied`: the translation, the
  goal, the mode, and an intuitionistic claim over an image holding the
  atom `ordinary::FALSE`, minimal logic's `⊥`, which no ordinary atom may
  be called; a derivation beside the proof whose sequent, translated as
  the outcome says, is not the proof's by `same_shape`, a walk of both
  JSON forms from the roots that leaves binder names out, since the
  translation reads a derivation's eigenvariables as constants and the
  printer then renames binders, `∀a_1`; a minimal claim proved by the
  image alone whose two-sided reading holds `0`, intuitionistic logic's
  `⊥`, `reads_zero`: in the one-sided sequent a `0` may be a
  hypothesis's `⊤`, so the term list does not tell; a minimal claim over
  an intuitionistic image's refutation stands, since not valid
  intuitionistically is not valid minimally), a derivation of a logic
  that proves nothing of the outcome's (`grade::proves_in`, shared: LK
  under an intuitionistic claim, with or without an image), a truth
  table's valid outcome outside classical logic, and an unknown are
  `unknown`, exit 3; `same_shape` visits each pair of indices once, since
  the terms are a DAG
  (`unchecked_into`; the linear `check` refuses an unknown linear
  outcome, exit 2, as before); a mode
  flag beside an ordinary file is refused; its `Checked` JSON has
  `logic` in place of `mode`. An outcome's countermodel is checked
  (`check_countermodel`, valid refutation exit 0, invalid 1, two
  formulas right of `⊢` outside classical logic invalid too), beside an
  embedding's refutation first: a wrong model is the answer, else the
  image's refutation is checked as before. The classical default's JSON
  takes the solver's model where the embedding's refutation gave none
  (`ordinary::solver_model`, in `prove` and the batch), and `prove`'s
  text prints it after the embedding's verdict line (the batch's lines
  do not). A Kripke
  model document (`read_document` probes `worlds`) is checked against
  `--sequent` in ordinary logic (`check_model`: `Model::forcing`, then
  `--world N` or every world (`Forcing::failing_anywhere`: a search per
  world was quadratic and asked no stop); exit 0 holds, 1 fails with the failing
  world's forcing per subformula as lines, or `failing` in JSON; a model
  of another logic, `Error::InvalidModel`, or two formulas right of `⊢`, is an
  error, exit 2); `--sequent` beside another
  document is refused, and `eliminate` refuses both flags. `prove`
  prints the countermodel after a "not valid" verdict line as text
  (`ordinary::Countermodel`'s `Display`, not under `-q` or `--tree never`; the
  drawn formats show none), and a model too large says so on the line.
  `--format svg|png|pdf` draws it and `latex|typst` writes its table
  (`show::model_drawn`, the drawing rendered as a net's is), in
  `write_native` (not under `--tree never`), in `check_countermodel`
  and `check_model` as the certificate is.
  A first-order model (`show::FirstOrderModel::of`: an outcome's
  `structure`, else its `kripke`) goes to `first_order_model_drawn`
  (svg, png, pdf, and LaTeX and Typst tables) and
  `first_order_certificate_into` (rocq), in `write_native` and in
  `check`'s `write_refuted`.
  `--format rocq` writes its certificate (`show::countermodel_into`,
  `rocq::write_countermodel` under the settings' limits, a refusal a
  `no certificate: …` line, the verdict standing), in `write_native`,
  in `check_countermodel` for a refutation that holds, and in
  `check_model` for the failing world (the model with that world as its
  own). A bare derivation of LK or LJ is checked
  the same way, and `--tree never` leaves its derivation out before any
  view of it is made (`check_derivation`: writing a deep formula's tree
  was most of a check's time). `read_proof`'s ordinary message is `eliminate`'s now. `seq print ordinary --image`
  prints the image (two-sided for ILL). In a batch the logic applies to
  every entry, `lines` being ordinary sequents, and JSON and LLTP inputs
  refused per entry.
  **The truth table and the tableau** (`--method table|tableau`,
  classical logic, through `decide_natively`, which calls
  `ordinary::decide_within` for them): `write_native` writes the table's
  or the tableau's text (the library's `Display`) in place of a
  derivation under `--format text` (not under `-q` or `--tree never`),
  the verdict line from `native_verdict_line` (`no row falsifies it`,
  `every branch closes, a checked derivation of LK`, `N of its M rows
  falsify it`, `an open branch gives a checked countermodel`), the
  countermodel after it; the drawn formats draw a closed tableau's
  derivation and refuse a table's (`NoDerivation`, a left-out line).
  `--table-atoms N|none` (`limits.table_atoms`, on `prove` and `check`) bounds the
  table; past it the error names the flag (`Refusal::Atoms`). A stop
  during either is an unknown line of its own: they ask the stop as
  they go, where LJT and the SAT solver ask it after their search.
  `check` of a table's valid outcome is `valid truth table …`
  (`checked_table`): the reader computed the table again.
  **The method** (`--method embedding|ljt|sat`, `ordinary.method`, on
  `prove` only; `settings::ordinary` sets the embedding where `--image`
  is given and no method, and `method_given` refuses `--translation` or
  `--image` beside an explicit LJT or SAT solver, exit 2; the classical
  default is the SAT solver keeping the embedding's evidence,
  `keeps_evidence`, below): `prove` reads the
  ordinary sequent first (`io::ordinary`), and where
  `Options::method_for(&sequent)` is not the embedding, or the sequent
  is first-order with no method given (the library's default, below),
  `natively` decides it by
  `decide_natively` (LJT, the SAT solver, or with no method given the
  library's `sat::decide_preferring_ljt`, as `ordinary::decide`'s
  default) on the large stack
  under the deadline and Ctrl-C and writes the verdict line
  (`native_verdict_line`, the method named by `by`: `valid (L logic by
  LJT)`, `not valid (…): the search was exhaustive`, for the SAT solver
  `not valid (…): a checked countermodel refutes it` (the model is not
  on `ordinary::Outcome`, so it is not printed), an unknown with
  `prove::advice`), the checked
  derivation through `show::shown` (none under `--tree never` or `-q`),
  `--lambda` from `Derivation::term`, `--stats` (`native_statistics`:
  LJT's four counters or the solver's seven, the labels the library's
  `ordinary::Search::counters`, as every method's since 0.9.0) or
  the ordinary outcome as JSON (version first: through a `Value` only
  with `--lambda`), and refuses `--net`. Every derivation it draws or
  reads as a term comes through `Evidence::derivation`, so an outcome
  valid by a clausal proof (the SAT solver in classical logic) gets its
  verdict line `valid (classical
  logic by the SAT solver): a checked clausal proof of …` and, in place
  of the derivation, the library's `NoDerivation` message as a left-out
  line (in a batch's directory, no file and that note); the lambda-term
  says the same. With no method given it returns
  `Native::GivesWay` where `ordinary::gives_way` says so, writing
  nothing, and the image path runs with the time left
  (`ordinary::translated`, the sequent read once, since standard input
  cannot be read twice). `prove`'s verdict line then ends `; METHOD gave
  no verdict: REASON, and the embedding took over` (`gave_way`: the
  unknown's reason or the error, such as the memory bound its
  derivation passed; nothing for `Incomplete`, which grounding answers
  outside its classes on every such sequent), so the user sees what a
  bound buys; the batch's lines and JSON say nothing of it.
  **The classical default** (`keeps_evidence`):
  `natively` returns `Native::Solved` with the solver's decided
  outcome, unwritten; `decide::decide` then runs the image path as
  before, translating and searching within `bounded`
  (`ordinary::EVIDENCE_WORK` occurrences and units of work, or a lower
  `--occurrence-limit` or `--work-limit`: an image past it is refused
  and the solver's answer written), and
  `ordinary::evidence` decides as the library's default does: a proof
  whose derivation reads back and checks under the settings' limits
  (drawn from that derivation, `derivation`'s `read`, not read back
  twice), or a refutation, keeps the embedding's output whole (verdict
  line, drawing, certificate, the image's JSON, `--stats` with the time
  since the solver began); a translation refused or stopped, a search
  error or unknown, or a refused read-back writes the solver's answer
  through `write_native` (`native_done` in the batch). `--net` skips the
  solver (`GivesWay`), since only the embedding draws a net. Where the
  default gave way and the time limit passes during the translation,
  the line is `untranslated`'s (the solver's reason, then that the
  embedding took over), not `unread`'s. Under
  `--method ljt` or `sat` a bound or the stop that ends the derivation
  or its check is an unknown outcome (exit 3, its JSON written; the
  library's `decide::ended`), and only another refusal (the tableau's
  steps past `--derivation-limit`, a first-order read-back past
  `--term-limit`) is exit 2 naming the limits and `--method embedding`.
  The batch writes the same answer by `native_done` and `write_native`
  (an entry is `Loaded::Ordinary` or `Loaded::Linear`, the forest
  boxed). `interact ordinary`'s `close` stays
  the embedding on a propositional goal (its steps take no cut), and a
  first-order goal's outcome is the method's that answered, its line
  `native_verdict_line` with the structure or Kripke model after it
  (`Session::close`).
- **One decision** (`decide.rs`): `prove` and a batch's entry read
  their sequent (`decide::Read`), call `decide::decide` and write its
  `Answer` (`Native`, `Stopped`, `Untranslated` or `Searched`, the last
  with its status, `Ended` and verdict line); the order of the methods
  is written there once. What differs between the two callers is a
  `Run`:
  - the batch's own limit (`beyond`, `stopped`);
  - the search on the calling thread for an entry on one thread
    (`threads: None`);
  - `own` for `prove` alone: the notices, Ctrl-C caught, the translation within the
    deadline (so only `prove` has `Untranslated`), and a native
    refusal said with its flag (the batch keeps the library's error,
    which its JSON record's `error` field needs);
  - `ready`, which `prove` answers by `output_can_be_made` and, before
    the linear search, by `Show::new`, at the points it did.

  `prove` runs the native step and the search on the large stack
  (`Run::stacked`), and writes what they found there too
  (`Answer::Native::on_stack`); the translation and its answers stay
  on the calling thread, so a stack
  that cannot be made fails only what needed it, as before.
  The session's `close` shares the linear search's call (`searched`),
  not the decision: a goal of a session is no sequent read (departs from
  the plan's "and a session's `close`").
- `calculus.rs`: `check` of a derivation in a calculus given as data
  (`read_document` probes the key `calculus` first: no other document
  has it). `--calculus CALCULUS` (a path, an input like the proof file,
  so no settings key) names a rule file, or a built-in calculus by name
  in any case (the library's `rules::BUILT_IN`, matched in any case
  here, `G3…` through `rules::built_in`: `LK`, `LJ`, `LM`, `LL`, `tableau`, and
  natural deduction's `NJ`, `NK`, `NM`, `NK-DNE`, `NK-LEM`,
  `NJ-defined`, `NK-defined`, `NM-defined`; a file of
  such a name is given as `./LK`); without it the derivation's own
  `calculus` must name a built-in one, else exit 2. A rule file is read
  by `io::read_configuration`, so never from standard input, which
  carries the derivation. The verdict line is `valid in the calculus
  given (NAME): SEQUENT, a derivation of N nodes[ from K assumptions]`,
  `invalid in the calculus given (NAME): REASON` (exit 1), or
  `unknown: …` at a limit (exit 3); then, for a valid one on text output
  and not under `-q` or `--tree never`, one line per node (`node_line`:
  number, two spaces per scope depth, the sequent within
  `--abbreviate`, the rule and premises; with `--abbreviate none` every
  sequent, the verdict's too, is cut at `--derivation-limit` characters
  (`bound`): a term shares its parts, and 1 KB of terms unfolded to
  2⁶⁰ characters, written with no stop past `--timeout`), refused as a whole past
  `--derivation-limit` at `LINE_BYTES` beyond each sequent. Lines are
  written apart without a last newline (`Lines`), which
  `Output::finish` adds. `--layout fitch` (`view::Layout`, `view.layout`)
  writes the Fitch proof's text in place of the list. `--format latex|
  typst|svg` (`drawing`) writes the verdict as the format's comment and
  the tree (`rules::Drawing`) or the Fitch proof (`rules::Fitch`), with
  the styles' options; `png` and `pdf` render the same drawing, the
  verdict on standard error; nothing to draw (an invalid derivation, `-q`,
  `--tree never`) or a drawing left out (`Error::NotFitch`, a bound,
  `left_out`) puts the verdict and the reason on standard error and
  writes nothing. `made` makes the certificate, the Fitch proof or the
  tree for both writers, `check`'s `drawing` and `prove modal`'s
  `shown`, and `list_past_limit` is the list's one estimate; each writer
  keeps its words. `--net`, `--lambda`, `--mode` or `--logic` beside
  such a file is exit 2. `Checked` has `calculus` for it; `eliminate`
  refuses the flag.
- `modal.rs`: modal logic under `prove modal --system SYSTEM`, K by
  default (`parse_system`, `System::from_str`: the fifteen names and K or
  D followed by axiom letters, any case), and `check --system`.
  No settings key holds the system: it names the logic of the input, as
  `--logic` does, and a front end passes it with the sequent (the
  protocol's `modal.sequent` carries `system`). `prove` hands over to
  `modal::prove` right after `Deadline::start`; the suite has no other
  suite's flags, nor `ProofView`'s and `LambdaOutput`'s (0.9.0: they were
  refused or ignored there, so clap refuses them now). The sequent is text or JSON (`sequent_in`, within
  `--occurrence-limit`), decided by `modal::decide_within` on the large
  stack under the deadline and Ctrl-C, with `Notice`. JSON is the
  library's outcome; text is the verdict line (`verdict_line`: `valid
  in S4: …, a checked derivation of N inferences in G3S4`, `not valid in
  K: a checked countermodel of N worlds refutes … at world W`, or the
  model too large to check, or `unknown in S4: ` and `prove::advice`),
  then the evidence (`evidence`): a derivation through `calculus::shown`
  (the node lines of `check --calculus`, a `rules::Drawing` in LaTeX,
  Typst and SVG, PNG and PDF rendered, Rocq the certificate of
  `rocq::write_labelled`), a countermodel as `modal::Countermodel`'s
  `Display` lines in text (`check_model`'s failing world through a
  countermodel of a copy of the model about that world)
  (`sees 1, 2`, `sees no world`; the drawn formats
  `svg::modal_countermodel`, Rocq `rocq::write_modal_countermodel`,
  LaTeX and Typst `modal_countermodel`'s table); `--stats` a counter per line (the library's
  `modal::Statistics::counters`) and `time: …` through
  `Show::after`. `check` reads a modal outcome by its `system` key
  (`read_document`, `Document::Modal`), refusing `--mode` and
  `--logic`, and checks it again (`check_outcome`: exit 0 when its
  evidence holds, 1 when not, 3 at a limit or for an outcome with no
  evidence; `--format rocq` writes the certificate of evidence that holds
  through the same `evidence`, and only the verdict on standard error
  otherwise); a Kripke model under `--system` with `--sequent`
  (`check_model`) is checked first for the system's frame conditions on
  its arrows as written (`Model::frame_fault`, exit 2 naming the
  condition), then `Model::truth` at `--world` or every world: exit 0
  holds, 1 fails with each compound subformula's value and the world
  that shows a false `□` or a true `◇`. `Checked` has `system` and, for
  a failing model, `failing`. `calculus.rs`'s `modal` reads a calculus
  name `G3` and a system's name (any case) as `modal::calculus`, in
  `calculus` (a derivation that names it) and `named` (`--calculus`).
  `workspace new|add --system` makes a `modal.sequent`
  (`protocol::statement("modal", …)`).
- `tableau.rs`: `check --tableau [FILE] [--sequent SEQ]`, a signed
  tableau written by hand as text (`ordinary::WrittenTableau`), reviewed
  against the built-in rule file `tableau` (`calculus::named`) and,
  with `--sequent`, against that ordinary sequent. It branches off at
  the start of `check`, before the JSON documents are probed: the file
  is text, so `read_document` never sees it. The verdict line is
  `{closed|open|unfinished|wrong} tableau of SEQUENT: MESSAGE`, the
  library's message, with `, so the sequent is (not) valid in classical
  logic` and, for an open one, the checked countermodel's lines; JSON
  is the library's review (level 14). Exit 0 for closed or open (right
  and finished), 1 for wrong or unfinished, 3 at a limit (the line
  names the flag), 2 for a text that is no tableau (`parse_error_in`,
  "cannot parse the tableau"). Mode flags, a format other than text or
  JSON, `--logic`, `--system`, `--calculus` and `--world` are refused.
- `grade.rs`: `grade SEQUENT [--answer FILE]`, one call that checks a
  model's or a student's answer to a problem and exits 0 correct, 1
  incorrect, 3 unknown, 2 for the problem's or the flags' faults (an
  answer that does not read is incorrect, never 2). The problem is
  linear (`--mode`), `--logic`, `--system` or `--calculus`
  (`--assume`); its sequent is read once as text (`text_of`) and handed
  on as the argument. The answer's kind is its shape (`graded`): JSON
  is `check`'s `read_document` (a proof, a disproof, an ordinary or
  modal outcome, a bare LK/LJ derivation, a Kripke model, a rules
  derivation), a first line starting with a digit is a tableau
  (`tableau::review`, classical logic only), anything else a session
  script. A document must be of the problem's sequent first: linear by
  `Display` and mode, ordinary by each side's formula texts as a
  multiset (outside classical logic `Γ ⊢` matches `Γ ⊢ ⊥`), modal by
  text and system, a rules derivation by its root's text in the
  calculus and its assumptions among `--assume`'s. Then `check`'s own
  function runs into a held output (`io::Sink::Held`, `kept`, on the
  large stack), its first line the message; a model is correct where it
  refutes (`refuted`: `check_model`'s exit 1). An ordinary outcome
  that says "not valid" is graded by `check_countermodel` on its
  countermodel, the evidence held to the problem, never by
  `check_ordinary`, which checks an image's refutation that nothing ties
  to the problem: a countermodel refused for its size once let the
  image of `a |- b` grade `a |- a` correct. A script runs through
  `interact::session` with `Input::Script` (`interact`'s defaults built
  by clap, `session_args`, the setting `session.invertible` off):
  `close`, `invertible`, `save` and `load` are refused
  (`BARRED`), the commands that only show are passed over (`SHOWING`),
  and the first failing line is kept (`Ran::failed`).
- `interact/rules.rs`: `interact --calculus CALCULUS SEQUENT
  [--assume SEQUENT…]`, a session over `rules::Interactive` (the
  calculus by `calculus::named`, the sequent the argument's text), or
  one `--state` or `load` reads (`load` probes the key `calculus`,
  `Saved::Rules`; the other two sessions refuse it by name, and `load`
  refuses a session whose calculus, sequent or assumptions differ,
  `statement`). It shares `mod.rs`'s loop and `opened`'s words; a goal
  line numbers the members across the zones (`0: a ∧ b ⊢ 1: b ∧ a`) and
  lists the lines in force as `lines: 1. a ∧ b; 2. b`; `apply G RULE
  [N…] [NAME=TEXT…]` reads numbers as positions and `NAME=TEXT` as
  given values; `derive G RULE L… [NAME=TEXT…]` reads numbers as lines
  and writes `line N: FORMULA`, and in a calculus that declares contexts
  (a sequent calculus, `Calculus::contexts`, the labelled modal ones
  among them) reads them as the goal's members and calls
  `Interactive::extend`, writing `opened goal …` and an `added N:
  MEMBER` line per member the step added; `assume G [L]` closes by line L
  (`cite`) or by the line equal to the goal; `undo` writes `reopened
  goal …` or `removed line N`; `rules G`
  writes `RULE at N…, needs …`; `proof` writes "valid in the calculus
  given (NAME): …" and the node list (`calculus::lines`), and `proof
  [--FORMAT] [FILE]` and `show [--FORMAT] [FILE]` read their words as
  the other sessions do (`proof_target`, `show_target`, `so_far`; 0.9.0,
  F-7b-06): JSON for `.json` and a FILE whose extension names no format,
  else the format it names (`.txt` text, the node list, which was JSON
  before), drawn by `calculus::made` in the session's `view.layout`, a
  tree or a Fitch proof (`show` of the derivation so far through
  `fitch_derivation`, which opens every subproof with its hypotheses;
  `proof` of `finished()`'s derivation, as `check --calculus --layout
  fitch` draws it), PNG and PDF rendered, the line "…; written to FILE" kept; `proof --rocq [FILE]` the certificate of
  a derivation in a modal system's calculus (`rocq::write_labelled`, the
  session's styles read as the linear session reads them, `style::read`).
  `check --calculus` takes `--format rocq` for such a derivation too.
  `--mode` and `--logic` are refused
  beside it. `close [G]` runs the library's `rules::Interactive::close`
  in a natural deduction calculus deduxit ships (another calculus is
  the library's `not_applicable` error), under the time limit and
  Ctrl-C (`Session::close`, `Deadline`), on one thread unless `--jobs`
  asks, the loop on the large stack (`on_large_stack`, the embedding's
  search recurses); its line is `valid in L logic: closed by N steps of
  NJ`, `not valid in L logic: the goal has no proof in NJ` or `unknown:
  REASON`.
- `interact/ordinary.rs`: `interact ordinary`, a session of LK or LJ over
  `ordinary::Interactive`, started from an ordinary sequent (read as
  `prove --logic` reads one, `SequentInput::ordinary`) or from a saved
  session that names a logic (`load` probes the file's `logic` key, so
  `--state` takes either kind and `load` refuses the other kind by
  name). It shares `mod.rs`'s loop (`run` over the `Commands` trait),
  `words`, `show_target`/`so_far` and `proof_target`/`proof_written`,
  and the driver both sessions implement (`Driven`: its steps, goals,
  invertible rules and the groups `undo` takes back together), over
  which `undo`, `invertible on|off`, `save`, `invert_all`, `stepped`,
  `goals` and `opened_line` are written once; an invertible run clears an
  earlier Ctrl-C first in the ordinary session alone
  (`Driven::CLEARS_STOP`), as each session did before they shared it. `close`, `show`, `proof` and `load` stay
  each session's (another verdict line, another derivation, another
  kind refused by name). A formula is `L0`/`R1` (`address`), because the
  library's refusals name a side and a position there, and a global
  numbering as the linear intuitionistic session prints it would have
  made those messages name other numbers than the user typed. Rule names
  are `ordinary::Rule::from_str` (names, symbols, words: `andR`, `->L`;
  the splitter takes `\` as an escape, so `/\R` needs quotes). `cut` is
  refused by name; the suite takes no `--mode`.
  `--invertible` and `invertible on|off` work as in the linear session
  (`Session::invert_all`, `stepped`, the `groups` that `undo` takes
  back together, cleared by `load`), over the library's
  `ordinary::Interactive::invert`. `close` runs the library's
  `Interactive::close` (through `ordinary::decide`), which has no race of
  one thread against a pool, so it searches on one thread unless
  `--jobs N` asks for a count from the start (`Threads::alone` is
  `None`): with the command's `jobs: auto` the library would otherwise
  take every core from the start. Its verdict line is `prove --logic`'s
  (`ordinary::verdict_line`, which takes the logic and the translation).
  `show` and `proof` draw with `view.structural` (`--structural`, on
  `prove` too), `proof --rocq` always explicit (`ordinary::shown`).
- `interact/mod.rs`: `interact`, a line-based session over `Interactive`:
  the state comes from the sequent argument or `--state FILE` (a session
  `save` wrote; the mode is then the file's), the commands from standard
  input (`goals`, `rules`, `apply`, `cut G C [P…]` (the cut formula's
  text read by `CutFormula::parse_within` in the session's mode and the
  settings' `input`, a parse error said as `cannot read the cut
  formula: …`; with `invertible` on, the invertible steps follow it as
  after `apply`, `stepped`), `undo`, `close`, `show [--FORMAT]
  [FILE]`, `proof [--FORMAT] [FILE]`, `save`, `load`, `help`, `quit`;
  `HELP` is the list; `show` prints or writes the partial derivation,
  open goals included, as text, LaTeX, Typst, SVG, PNG or PDF, `proof`
  the checked proof in any format, `--rocq` the certificate; PNG and
  PDF go into a FILE only; a format is a word with dashes so that it
  never reads as a file name, and a FILE without one is written in the
  format its extension names, else JSON for `proof` and text for `show`),
  every command's output or `error: …` goes to standard output and the
  session goes on, a rule that does not act on the formula named is said
  with the formula and `rules G P` (the library's `StepError::Rule`
  carries the formula's text and says it; `apply` adds the `rules`
  hint), an unknown rule's error lists the session's own rules
  ASCII spelling first (`linear_rules` by mode and binders,
  `LINEAR_ASCII`; `ordinary::ordinary_rules` and `ordinary::ascii` for
  LK and LJ, from the library's `Rule::STEPS` and the first of each
  rule's `Rule::spellings`, without the rules `shape` refuses in the
  logic), which
  `listed_rules_read_back` ties to the library's `FromStr` (a new rule
  or mode is added to these lists; it reads each shown spelling through
  the session's word splitter, which takes `\` as an escape, so the
  divisions' rules are shown as typed, `\\L`), a `⊗` or a Mix whose
  split `Interactive::split_passes_within` refutes (within the session's
  limits and until Ctrl-C) is applied with a warning line,
  and the whole loop runs inside `on_large_stack` so that `close` and the
  derivation drawing have the stack `prove` has. `goal_line` prints a goal
  with the position of every formula, two-sided under the reading.
  At a terminal (standard input one) every session starts with its
  goals and `HOW_TO_LEAVE` (`greeting`, 0.9.0, P19); a pipe or a script
  gets neither, so the lock and the session tests see no change.
- `settings.rs`: the one `deduxit::Settings` a command runs under (R183,
  the library's `Settings::default()` being the command's behaviour):
  the command's defaults (`defaults`: a batch's workers the machine's
  threads and its memory half the process's, which the library cannot
  know), the JSON of `--settings FILE` written over them key by key
  (`over`, so a key the file leaves out keeps the default and a
  misspelt one is refused by serde), then every flag given on the
  command line, each the spelling of one key (`Given::of` reads clap's
  `value_source`, so a flag's default never overrides the file; without
  a file every flag applies, its default being the command's). The
  file may be the library's whole `Settings` JSON, as a front end keeps
  it: its `linear.batch.mode` is a batch's mode unless `prove linear
  --mode` is given, `null` (the library's default since 0.9.0) leaving
  `BATCH_MODE` (`settings.rs`, classical, the one place the command
  names it), and `ordinary` applies under `prove ordinary`, whose
  `--logic` names the logic (the settings hold none since 0.9.0, so a file
  with `ordinary.logic` is refused as any unknown key; it was never read)
  and its `ordinary.translation` is read unless `--translation` is given
  (the four bounds under `ordinary` are read wherever an ordinary
  sequent is decided, `seq translate`, `seq normalize`, `interpolate`
  and `resolve` included, through `Settings::ordinary_options`)
  (`ordinary_applies_under_logic_alone`; refusing the two keys, a first
  fix, refused that JSON). `each_flag_overrides_its_key_in_a_file` pins
  every other key against its flag on each command, so a new flag that
  sets a key adds its case there. A boolean flag only turns its key one way (`--no-check`), so a file's value it would undo
  is changed in the file, not on the command line; that is the
  settings' design, not a fault. `--settings` and `--style-file` never read standard
  input, which carries the input (`io::read_configuration`, 16 MiB at
  most). Every other input is read within the memory limit: a file or
  standard input whole (`io::read`, judged before the text is decoded),
  a batch's line or `--files-from` entry one at a time
  (`io::until_within`: a longer one is skipped without being held and is
  that entry's error; 300 MB of one line once held 600 MB), and `seq
  json` and `seq fragment` take `--memory-limit` for it. The
  search flags are one struct, `SearchArgs`, flattened into `prove` and
  `interact` (`SearchArgs::apply`); `ProveArgs::settings`,
  `InteractArgs::settings`, `CheckArgs::settings` and `of_print` add
  their own. Every command then reads the settings, never the flags:
  `Threads::of`, `time_limit`, `most`, `ordinary`. A new flag that sets
  a key is applied in its command's `settings` under its argument's
  name; a value no key holds (the output's path, `--quiet`) stays a
  flag. `--deterministic` is the library's `Settings::deterministic()`:
  `linear.search.jobs` 1, `linear.search.schedule` `turns` and no pool, one place for
  the command and a program to agree on (the lock's counters are the same as under `auto`, which with
  one job happened to take turns as well).
- `seq.rs`: `seq print`, `seq json` and `seq fragment`.
- `terminal.rs`: `completions SHELL` and `man DIR` (0.9.0, P18), made by
  the binary from `help::command()` at run time, as jj and ripgrep make
  theirs, so a crates.io user needs no tool and the scripts never lag the
  flags. Every script and page is under the name `deduxit` (`command()`
  sets name, bin name and display name: the package is `deduxit-cli`).
  The shells are clap_complete's five, `clap_complete_nushell` and
  `carapace_spec_clap` (a carapace YAML spec, through `yaml_serde`).
  `man` writes a page per command that is not hidden, depth first, named
  by clap's display name (`deduxit-prove-linear.1`), with `help`
  subcommands off (clap adds one to every command: 151 pages for 48);
  the date is `SOURCE_DATE_EPOCH`'s (`civil`, no date crate), else
  today's, and `.br` beside a blank line is dropped, since `mandoc -T
  lint` warns of each. The flake installs both through
  `modules/_terminal/install.sh` and checks them in `terminal`
  (`flake.md`).
- `transform.rs`: `seq normalize` (`NormalizeArgs`: `--to` a form, cnf
  by default, and `--form-limit` for `limits.form_occurrences`, whose
  refusal names the flag and `--to tseitin`; `FormLimit`, flattened into
  `resolve` and `herbrand` too since 0.9.0, F-7b-18, each command's
  `settings()` its `FormLimit::settings`, so the key is applied once;
  its settings are `TransformArgs::settings` and that key; text is the form's title and
  result, a line per step (a rewrite with its law and the sequent after
  it, the left side with the clauses so far; `Negate` and `Define` as one
  line each, the clauses a definition adds), and a line per claim
  decided; JSON the library's level-21 document; exit 0 checked, 3 where
  a claim is unknown or a stop ended it, 2 an error; no exit 1, since a
  form has no verdict of its own), `seq translate` (`TranslateArgs`: `--translation`, `--to`) and
  `interpolate` (`InterpolateArgs`: `--logic`, classical by default, and
  `--first` positions `L0`/`R1`, the session's addresses, every
  hypothesis by default), sharing `TransformArgs` (the input, `--format
  text|json`, `--output`, `--timeout`, `--memory-limit`, `--work-limit`,
  `--settings`; `TransformArgs::settings`). They call the library's
  `negative::compare` and `interpolant::interpolate` on the large stack
  under the deadline and Ctrl-C, with the settings' search on one thread
  where it says `auto` (the library would take every thread from the
  start, as a session's `close` once did). Text is a line per sequent
  with its verdict and evidence (`verdict`: the calculus and the
  inferences, or the countermodel indented under it, `model`); JSON the
  library's level-16 document; a stop that ends a search before its
  verdict is `unknown: …` (on standard error beside JSON), exit 3. Exit
  statuses: 0 valid (both verdicts, or a checked interpolant), 1 not
  valid, 3 unknown, 2 an error, a disagreement or a failed check
  included (the library's `claim_fails`, a defect). Neither has a
  derivation drawing: the JSON holds the derivations.
- `transform.rs`'s `herbrand` (`HerbrandArgs`: `TransformArgs` and
  `--depth N|none`, an option of the call, so no settings key) through
  `ordinary::herbrand::herbrand` on the large stack: text is the clausal
  form's steps (`steps_text`, with no checks: the form is not checked
  there), the instances kept with their clause and bindings
  (`Herbrand::bindings`), and the verdict line naming `--depth` or
  `prove --logic classical` for an unknown; JSON the level-28 document.
  Exit 0 valid, 3 unknown (never 1: no countermodel is built), 2 an
  error. In both `seq normalize` and `herbrand` a memory or work refusal
  is unknown naming the flag, as `resolve` answers one, and the steps'
  lines (each a whole sequent, so their text grows with the square of the
  input) stop at the time limit, at Ctrl-C, or once the text passes
  `--memory-limit`, with a line `(the steps are cut short after K of N:
  …)`, the claims' lines and the verdict after it: they were built after
  the search, outside every bound (105 s under `--timeout 10s`).
- `resolve.rs`'s `first_order`: a first-order sequent (not `--dimacs`)
  goes to `resolution::first_order::resolve` before any propositional
  rewriting; `--method dpll` and `--clauses` other than `cnf` are exit 2.
  Text is the verdict line (the refutation's length and the derivation
  read back, or why not), the clauses with variables `X1`, …, and each
  inference `from I, J with X1 := …` or `factor of I with …`; exit 0
  refuted, 3 unknown or saturated (no model is built), 2 an error.
- `resolve.rs`: `resolve` (`ResolveArgs`: `TransformArgs` with
  `--dimacs FILE`, `--method`, `--clauses`, `--clause-limit`,
  `--step-limit`; the bounds are options of the call, so no settings
  key) through `resolution::clauses_of` and `decide` on the large stack;
  text is the verdict line, how a sequent's clauses were made, the
  clauses numbered from 1, DPLL's steps indented by their decisions,
  and the resolvents with their parents and atom; JSON the level-22
  document. Exit 0 unsatisfiable, 1 satisfiable, 3 unknown. `check`
  branches to `check_outside` for `--dimacs` (a DRAT or LRAT proof read
  as bytes within the memory limit, `--proof-format` or the extension
  `.lrat`) and to `check_refutation` for a JSON document with
  `resolvents` (`Document::Resolution`; `grade` names it and refuses
  it as an answer); both write text only.
- `term.rs`: `term check` (`TermCheckArgs`: the term as an argument,
  `--file` or standard input, `--calculus`, `--format`, `--output`,
  `--settings` for `lambda`, `limits` and `clock`, and `LimitArgs`'s
  `--timeout`, `--memory-limit` and `--work-limit`, which `term reduce`
  and `term infer` flatten in too: each starts a `Deadline` and asks
  `interrupted() || deadline.passed()`, and a refusal of the check, the
  reduction or the inference is `refused`'s `unknown:` line, exit 3 (a
  term past the bounds on reading stays an error, as in `term inhabit`);
  text `well typed` and the
  judgement with types on, so it reads back, or `ill typed: REASON`,
  exit 1; JSON the term's document flattened first, then `deduxit`,
  `verdict`, `typing`, `judgement`, so it reads back as the term),
  `term inhabit` (`InhabitArgs`, `TransformArgs`) through
  `lambda::inhabit` (`inhabited` and the judgement, or `empty` with the
  countermodel indented, exit 1) and `term enumerate` (`EnumerateArgs`:
  `--depth`, `--max-terms`, options of the call, so no settings key)
  through `lambda::enumerate`, the count's line then one term a line,
  types shown; exit 0 for a type with a term, 1 for none, 3 for "no term
  found within depth" and a stop. JSON is the library's level-24
  documents. A refusal at a bound after the reading is an `unknown:`
  line naming the flag, in all five subcommands.
  `--calculus` takes System F's calculi (`system-f`, `system-f-linear`,
  `system-f-affine`, `lambda::Calculus`); their records are at level 32
  (`term.rs`'s `level`), and `term reduce` prints a type β step after
  `β:` as any other.
- `workspace.rs`: `deduxit workspace …` over the library's `workspace`
  (`core-workspace.md`), its file read through `wire::upgrade` within
  `limits.workspace` and written whole (`io::write`, beside and
  renamed). `new` and `add` read a sequent by `protocol::statement`
  (`--logic` an ordinary one, else `--mode`, default `classical`);
  `apply NODE… OPERATION --set KEY=VALUE` connects and runs, a value
  that is no JSON taken as a string; `set` changes a given node's
  sequent, a node's parameters or, where a limit flag or `--settings` is
  given, its kept settings; `remove`, `undo`, `redo`, `log`, `show`,
  `operations`. Each edit names its log entry (the operation's name,
  `sequent`, `sequent change`, `parameters change`, `limits change`,
  `removal`). `apply` and `set` take `WorkspaceArgs` (the limits a node
  keeps, and the time limit); `run` and `check` take `RunArgs`, only the
  time limit and `--settings` for `limits.workspace`, since a node runs
  under the limits it keeps and a flag there would be ignored. A run
  (`running`) is on the large stack under the deadline and Ctrl-C; a
  stop keeps the nodes run before it and is exit 3. The exit status is
  the worst verdict run (`verdict_status`: the status the node's kind's
  command gives, read off its value's JSON by kind: an outcome's
  verdict, a resolution's `satisfiable` 1, an interpolant 0 only once the
  node's check held (the value has no halves' outcomes, and the protocol
  writes an interpolant whose half a search left undecided) and an
  outcome not valid 1, a Herbrand search's anything but valid 3, an
  inhabitation's `empty` and a count of exactly 0 1; a refused run or a
  failed check exit 2). The library states no verdict per kind, so a new
  kind with a verdict needs its arm here. The listing (`shown`) is a line
  per node, `N  KIND  SUMMARY`, then how it was made and its check
  (`none` left out), the bound that stopped it, and its state when not
  current. No command for a work node's steps, `rebound` or a restart
  (the library has them).
- `style.rs`: `read`, which makes the library's `export::Styles`, the
  options value of every format (`TextOptions`, `latex::Options`, `typst::Options`,
  `svg::Style`, `png::Options`, `pdf::Options`, `rocq::Options`) under a
  key per format, the settings' `styles` with `--style-file` read over
  them, then changed by `--style KEY=VALUE` (a key is dotted; a format's name is a prefix only before a
  dot, so `--style text=navy` is SVG's colour under `--format svg`; a
  value that is no JSON is a string), then `--lemma`, `--prelude`,
  `--kernel` (`rocq::Kernel`; absent leaves
  `export.rocq.kernel`, by default `None`, the mode's choice) and
  `--standalone`. `interact` and every command with several formats need
  the prefix. A new option is a field of the library's value, never a
  flag of its own here. A field that reads a name in place of its
  object (`svg.font=stix-two`, `svg.net_look=textbook`) becomes a string
  in the JSON being changed, so a later dotted key under it
  (`svg.net_look.premises=dashed`) is refused as "not an object": give
  the fields, or the name last.
- `prove.rs` is `prove` and what the batch and a session share with
  it (the search's thread, `searched`, `Stop`, the verdict line, the
  statistics); `check.rs` is `check` (`read_proof`, `check_into`, and
  for a disproof `read_document`, `check_disproof`: a file that is no
  proof but has a `refutation` key is read as a disproof, an unprovable
  outcome included, and checked by `Disproof::check_within` in the mode
  the file states (with no `--mode`; a `--mode` that names another mode
  is an error naming both, `ModeArgs::given`), as a proof is
  (`proof_mode`, which `eliminate` shares: a proof file without `mode`
  takes the flags'), under the time limit, Ctrl-C and the settings'
  limits (`--occurrence-limit`, `--work-limit`); exit 0 valid, 1
  invalid (kind invalid), 3 for an exhausted search (`uncertified`), a
  limit or the time limit; `--format rocq` writes the certificate of a
  refutation that holds, the other drawn formats the verdict alone;
  `eliminate` still refuses an outcome without a proof);
  `eliminate.rs` is `eliminate` (`EliminateArgs` flattens `ProofArgs`,
  the group `CheckArgs` flattens too: the proof file, the mode, the
  bounds, the output and the settings file, so its bounds, mode and
  output are `check`'s and `check`'s document selectors (`--tableau`,
  `--dimacs`, `--system`, `--layout`, …) are unknown to it, and so is
  `--lambda`, which `LambdaOutput` gives `prove` and `check` alone (it
  was in the output group, refused at run time), plus `--steps` and
  `--node-limit` for `linear.cut.steps` and `linear.cut.nodes`, and `--at NODE`, the
  first step's cut, `cut::eliminate`'s `at`: an input of the call like
  the file, so no settings key, and refused beside `--net`, whose cut
  links are no proof nodes): the verdict is a line
  per step and the end, as one multi-line note so that every format
  comments each line; exit 0 at `CutFree` or at a steps bound the user
  set (`--steps`, or a settings file's `linear.cut.steps` other than the
  default: `asked_steps`), 3 at the default steps bound with cuts left
  (exit 0 there read as done) and at any other refusal, 1 for an invalid
  proof, the record of the library with `--format json`. Each step's
  line names the formula cut in the proof the step was taken on
  (`cut_formula`, from `eliminate`'s callback): at first order the
  step's member is an instance numbered by that proof alone, so the
  proof reached cannot name it; an occurrence is written as before, by
  the command's reading. With `--net`
  (`eliminate_net`) it eliminates on the proof's net through `Net`
  (`net_of`, then `nets::cut::eliminate` with a callback that collects
  each step's line and, in a drawing format, its drawing,
  `Net::step_drawing`): the proof is checked first (`unchecked`, the
  same verdicts as the terms' path), the statuses are the same, a
  drawing format needs `--output FILE` (files `FILE-k` for step k's net,
  numbered like the lines, and `FILE` for the net reached, so that the
  README test finds the file `--output` names), each SVG file starts
  with a comment of its step's line, a drawing past the derivation limit
  is left out with a line on standard error, and `-q` writes no file.
  Each step's drawing is written in the callback as soon as it is made
  (the first write error stops the elimination through its stop and is
  returned): collecting them held every step's SVG at once, 7.7 GB for
  1 952 steps, past `--memory-limit` (the integers panel's finding);
  the steps' files take at most `linear.cut.drawn_bytes` together
  (`--drawings-limit`, 256 MiB by default, the supervisor's finding that
  the defaults allowed gigabytes from a small input): a drawing that
  would pass it is not written, nor any after it, the steps go on, a
  line on standard error says from which step, and `FILE` (the net
  reached, within `--derivation-limit`) is written anyway;
  `show.rs` is how a derivation, a net or a sequent is shown (`Show`,
  `Shown`, `derivation`, `shown`, `render`, `net_into`, the lines that
  say why one is left out). Together they hold `--net`'s refusal of
  sequents outside unit-free MLL and of affine mode (`nets_exist`), before
  the search runs; in intuitionistic mode the net printed is the one of
  the one-sided sequent. A sequent with exponentials gets its net with
  boxes (`MellStructure`, classical with or without Mix or
  intuitionistic, the one-sided sequent's; `nets_exist` takes
  `MellStructure::exist` there, so affine mode is refused before the
  search, and `--net -i --affine` says so in README), through one `Net` enum (`net_of`
  makes it from the library's `nets::Net::of`, which makes the choice
  of boxes, keeping a borrowed view so that the net engine's net and an
  elimination's steps are not copied; its `Display` and `Serialize` are
  the structures', `drawing` calls `svg::net` or `svg::mell_net`). `--net --format json` writes the
  net's document in place of the outcome (`net_json`, `prove` and
  `check`), and the outcome as always when no net is made (the line why
  on standard error) or the proof is not proved: JSON is always
  written. The format is `--format`, else the one the
  `--output` file's extension names (`Format::of_path`), else text
  (`OutputArgs::format`); `--net` writes the net in text, svg, png or
  pdf instead of the derivation. PNG and PDF (`Format::is_binary`) are
  the SVG drawing rendered by `render` with the math fonts the
  command embeds (`FONTS`, `cli/fonts/`, each licence beside it; the crane
  source keeps that directory): Euler Math and the font whose family
  `export.svg.font` names (`fonts`). `--font NAME` (`MathFont`, on every
  command with `StyleArgs`) is `export.svg.font = MathFont::font()`,
  applied after `--style`, as `--style svg.font=NAME` would; on a thread of its own
  (`limit::detached`) while the caller's stop is asked every 5 ms;
  `render(svg, format, &styles, &stop)` answers `Rendered::Bytes`,
  `Refused(line)` (a bound of the library's refused it before the
  parse) or `Stopped`, and is what a batch of drawings calls too.
  `show::drawn_into` is the one tail that writes a drawing as text or
  renders it and says why one is left out ("WHAT is not drawn: WHY"):
  the countermodels', the net's, the modal model's and a rules
  derivation's drawings call it, each passing what it says when the
  stop ends a render (the last two say "it was stopped").
  Binary outputs are never written to a terminal, their
  verdict and notes on standard error and their output without a
  closing newline. A PDF's date is `SOURCE_DATE_EPOCH` when it is set,
  else the clock (`made`); the tests set it, so their PDFs are byte for
  byte the same. An accessible PDF (`--style pdf.accessible=true`)
  prints a note on standard error that a screen reader reads the
  drawing's description, not the drawing. `--copies N|none` (`Count<u32>`, default `none`,
  on `prove` and `interact`) is `Options::copies`: by default the
  focused engine's deepening goes on until it decides or the time limit
  passes, and with a number it ends there with `unknown … the copy
  bound of N was reached after …`, exit status 3 like every other
  unknown. The library's own default stays a bound of 3, since a library
  call without a stop condition must end; the command has a time limit. `--bias auto|rarer|factors`
  (`Bias`, on `prove` and `interact`) is `Options::bias`: how the
  focused engines pick each atom's positive literal, never what is
  provable; `auto` on a sequent with exponentials runs a search under
  each rule, and `--forward-copies` (default
  `Options::DEFAULT_FORWARD_COPIES`, on both commands too) is
  `Options::forward_copies`, the forward search's own copy bound on
  Horn programs. A test that pins a copy bound's message sets both
  bounds, or names a bias. `--stats` prints, a line each, the counters
  the library lists for the engine that ran (`statistics` reads
  `Engine::counters` and each counter's key in the statistics' JSON
  form, with the library's label for the mode, `Counter::label_in`: the
  Horn engine's search runs backward in affine mode), leaving out `copy bound reached`
  where the fragment has no exponentials and the forward search's where
  it did not run; `units of work` (`Statistics::work`) is deterministic
  on one thread. `--net` prints the net the
  net engine found (`Outcome::net`) and otherwise the net read off the
  proof (`net_into`). The
  source formats (`latex`, `typst`, `svg`, `rocq`) write the verdict line
  and the statistics as comments of the target (`note`; an XML comment
  turns every `-` into `‐`, since it cannot hold `--` and the advice
  names flags; a Rocq comment writes `(*` as `( *`, `*)` as `* )` and
  doubles every `"`, since Rocq nests comments and lexes strings in
  them, and a JSON atom named `*) Lemma …` once closed the comment and
  ran the rest as vernacular, `rocq_notes_stay_comments`) and the derivation through the library's `write` under
  the format's options from `Styles`; `--standalone` makes the LaTeX,
  Typst or Rocq output a document and is refused, exit 2, for the
  others (`form`: an SVG is always a whole document). **An output is made only with
  something in it beyond the verdict** (`Show::holds`, `Show::open`,
  `Show::close`), since the exit status gives the verdict: a file of
  any format but JSON holds a derivation or a net, or is not made, the
  verdict and any note then on standard error; an SVG, on standard
  output too, is the drawing with its verdict comment before it or
  nothing (a comment alone is no XML document); PNG and PDF always put
  the verdict on standard error. JSON is always written: it is the
  outcome, refutation and statistics included. The held verdict is the
  derivation's prefix (`derivation(…, prefix, out)`). A derivation cut
  short by the time limit leaves no file; on standard output it stays
  as far as it came, with the reason after it. An earlier run's file at
  the path is left as it is. An `--output` that cannot be made (a missing
  directory, no permission, a path that is a directory) fails before
  the search: `prove` opens a file or a path not there yet once and
  drops it unfinished, which leaves the path as it was, refuses a
  directory, and leaves a pipe alone (opened and closed, it would end
  its reader). In intuitionistic mode the two-sided derivation
  goes to Rocq and is certified one-sided; a proof with Mix or affine
  weakening is exit 2 with the library's `Unsupported` message, after
  the search, and standard output stays empty. `seq print --format`
  (`SequentFormat`, with `svg`, `png`, `pdf`) prints through
  `sequent_in`, under the settings' limits: the library's sequent writers
  refuse a text estimated past `limits.derivation_bytes` before they lay
  anything out (a 451-byte JSON sequent once took 2.6 GB as SVG), and are
  linear after it, so they need no stop. There
  is no `net` subcommand: the CLI's nets are those of proofs, which
  `prove` and `check` draw.
- **The limits are declared once** (`LimitArgs`: `--timeout`,
  `--memory-limit`, `--work-limit`, one `apply`), flattened into the
  search's flags (`prove`, `interact`), `ProofArgs` (`check`,
  `eliminate`), `grade`'s, `TransformArgs`, the workspace's and the term
  commands'; a command whose words for one differ keeps them by
  `mut_args` on its variant (`search_helps`, `proof_helps`,
  `workspace_helps` over the `Help` constants). Not `mut_arg`: it removes
  the argument and pushes it last, which moves the heading, since clap
  orders headings by their first argument. `--settings` is one
  `SettingsArgs` since 0.9.0 (P17), with one wording. A new command with
  these flags flattens `LimitArgs` and `SettingsArgs`.
- **A refusal's advice names its flag one way** (`settings::raise(setting,
  offered)` over `RAISED_BY`: "; raise it with --memory-limit SIZE",
  "--work-limit N", "--occurrence-limit N", "--term-limit N",
  "--derivation-limit SIZE", "--node-limit N"), `offered` being the keys
  the command has a flag for, so that no line names a flag its command
  lacks (`LIMITS` is the common pair). Every refusal line calls it,
  `prove modal`'s evidence and `interact`'s `load` among them.
  `prove`'s advice by `Reason`, an ordinary method's refusal
  (`ordinary::natively`, which offers `--method embedding` beside the
  limits), the readers' fixed lines (`io.rs`) and resolution's own
  bounds are other mappings and stay.
- **A flag that names a value reads the library's names** (0.9.0,
  F-7a-03): `named::<T>(T::NAMES, HELP)` in `argument_parsing.rs`, a
  `PossibleValuesParser` over the type's `NAMES` mapped through its
  `FromStr`, with the command's words for each name in `HELP` in the
  library's order (a `debug_assert` holds the lengths equal, and
  `Cli::command().debug_assert()` builds every parser). No mirror enum
  of a library type is left; a new value is a name in the library and a
  line in its `HELP`. `--fragment` (`fragment_name`) reads
  `Fragment::NAMES` in kebab case (`FRAGMENT_VALUES`, `mll-with-units`),
  in any case, the library's spelling and `mll-units` as aliases. The
  value enums left (`Format`, `SequentFormat`, `InputFormat`,
  `CoresArg`, `Tree`, `ClausesArg`, `ProofFormatArg`, `AnswerFormat`)
  name the command's own choices, which no library type holds.
- **`check` reads a JSON document in one call** (`check.rs`'s `whole`,
  0.9.0, F-7a-17): the library's `wire::read`, which refuses text after
  the document, its refusal at a limit given its flag (`limit_advice`);
  `read_proof` reads a proof the same way. Text after a document is the
  library's `json` error ("not a … of deduxit's wire form: trailing
  characters …"). The other readers of the command (`io.rs`'s sequents,
  `calculus.rs`'s rule files, `interact`'s `load`, the workspace file)
  keep their own words for it.
- **Shared small writers**: `show::counted` writes a count with its noun
  (`1 step`, `3 steps`) for every command; `check::Checked::new(word)`
  or `Checked::of(status)` (`valid`, `unknown`, else `invalid`) with
  `with_mode`, `with_logic`, `with_calculus`, `with_system`,
  `with_error`, `with_message`, `with_lambda`, `with_failing` (each takes
  a value or an `Option`) builds `check`'s JSON record wherever a
  command writes one. The suite is still named by which of the four
  optional keys is set: one tagged key would be a change of the wire
  form, which the proposal for all wire forms decides.

## Invariants

- **A static musl build allocates with mimalloc** (`src/main.rs`'s
  `#[global_allocator]` under `cfg(target_env = "musl")`, the dependency
  in `[target.'cfg(target_env = "musl")'.dependencies]`): with musl's own
  allocator the search ran 1.3 to 1.8 times slower than the glibc build
  on one thread and 3.7 times with four (`witness-fo` #3 at 10, cores
  4–7, 2026-11-02); with mimalloc 1.26 to 1.45 times on one and four
  threads alike, the rest being musl's libc, which no allocator changes.
  Every other build keeps the system's allocator. The installation
  chapter states these numbers and recommends `cargo install` or Nix
  (glibc) for long searches; a glibc-linked prebuilt binary is a
  follow-up.
- **Every package of the command carries its licences**: `LICENSE`, the
  fonts' (`cli/fonts/*.txt`) and `THIRD-PARTY-NOTICES.txt`, the crates
  it contains, by cargo-about from `cli/about.toml` (every target a
  release builds, so one file serves all) and `cli/about.hbs`: a new
  dependency under a licence `deny.toml` allows but `about.toml` does
  not accept fails the flake's `notices`, so the two lists move
  together.
- **Exit status**: 0 proved, valid or done; 1 unprovable or invalid; 2 an
  error, the same status clap uses for bad arguments; 3 unknown; 130 at a
  second Ctrl-C (the first one stops the search). Scripts depend on it,
  and `cli/tests/cli.rs` pins it. **A closed standard output keeps it**
  (`io::Stdout`, which every write to standard output goes through: a
  write into a closed pipe is dropped and sets `io::closed`, a batch then
  stops answering and a session ends as at the end of its input); it once
  turned `prove … | head -1` into exit 2. Rust ignores `SIGPIPE`, so the
  closed pipe is an error of the write, and restoring the signal's default
  would end the command with 141 and lose the verdict.
- **A batch's results are those of single calls**, verdict for verdict:
  an entry runs what `prove` runs (the read and parse under its own
  `Deadline::within`, the same `Options`, `searched` (the library's
  `search::race`) within the cores
  and the sequential engines across them, as `--deterministic` does),
  and its line is `NAME: ` and `verdict_line` (the name's control
  characters escaped, `shown`), or a JSON Lines record
  whose first keys are the wire level and the name and the rest
  `Outcome`'s JSON (`seconds` with `--stats`; `record_json`, which drops
  the outcome's own `version`); an entry's error is `"verdict":
  "error"` with its `message` and, where the chain holds the library's
  error, that `error` as the library writes it (`Shared::error`; a
  line the command writes in place of the library's own, a parse
  error with its caret or an occurrence refusal naming the flag, is an
  `Explained` that keeps the error, `Explained::of` finds it; the keys
  are written in order, verdict first, since `serde_json::Value` would
  sort them), and an entry the
  batch stopped unread is `"verdict": "unknown"` with the reason
  `stopped` and a `message` (`Shared::unknown`): every record has a name
  and a verdict. Two entries whose files in `--output DIR` would be one
  are refused, the second an error before it is searched (`Shared::files`). Its exit status is the worst (`Status::worse`: error,
  unknown, unprovable, proved), and a batch that holds no entry is an
  error, exit 2 (the worst once started at proved, so an input of
  comments, or a directory of files its format does not take, exited 0); `Status::Error` is an entry's error,
  printed as its line, never an `error:` of the command. A drawn format
  needs `--output DIR`; a file per proved sequent is
  `file_for(DIR, name)`, the name's path with `..` as `__` and the
  format's extension added (for `--format rocq` each part of it a Rocq
  identifier, `rocq_name`, since Rocq takes a file's name as its
  module's and refuses `modus ponens.v`; every lemma stays
  `certificate`, which the module qualifies); a line's name without a component but a root
  or `.` (empty, `.`, `/`) is no name (`names_a_file`), so the entry is
  named by its place and its file lies inside DIR (a `.` once wrote
  `DIR.json` beside it, over a file the user had there). Defaults: `--workers` the machine's threads,
  `--cores auto` (`Within` on a stream from standard input, which cannot
  be read ahead of, whether standard input is the default or named `-`
  in `--file` or `--files-from`), `--batch-memory` half of `/proc/meminfo`'s
  `MemTotal` or of the least `memory.max` of the process's control
  groups, whichever is less (`machine_memory`: a batch in an 8 GiB scope
  on a machine of 62 GB was killed for its memory when it read
  `MemTotal` alone), else the library's 4 GiB,
  `--batch-timeout none`.
  **Why the default goes across the cores** (measured at the review of
  step 24, on the LLTP library, four cores): across, a sequent gets one
  thread for its time limit, so the batch answered 2 335 problems in 19
  minutes where single calls (the race) answered 2 391 on eight cores in
  37. Of the 57 the batch missed, one thread decided 29 at 4 s and 43 at
  8 s, the race's own core-time, and `--cores within` all 57 at 2 s in
  64 s: the pool's search differs, it is not only more time. A longer
  default per sequent would multiply the time of every hopeless
  sequent, most of the library; so the default stays, and `--cores`'
  help and README give the second pass with `--cores within`. The first Ctrl-C stops the running searches
  and ends the input, and the batch's status is then unknown at best
  (`interrupted: the rest of the input was not read` on standard error):
  the entries never read are not answered, and a producer that the same
  Ctrl-C ends closes the pipe as if the input were whole; the batch's own limit answers the entries not yet
  begun as unknown without reading them. A load thread left behind by a
  time limit lives on in a batch until its read and parse end (linear in
  the input).
- **README's examples are a test** (`cli/tests/readme.rs`): every
  command of every `console` block of `README.md` runs through `sh`, in a
  directory of its block's own with the binary under test first on the
  path, and its standard output and error together are compared with
  the block, `> ` lines being its standard input and every time after
  "after " or "time: " read as `…`. A comment on the line before a block
  says how much is the machine's: `<!-- readme-check: machine -->`
  compares the shape (every number as `#`: a copy bound reached under a
  time limit, a thread count), `terminal` the first line only (the tree
  heuristic needs a terminal), `skip, why` nothing. A file a command
  writes must exist and be of the kind its extension names
  (`not_of_its_kind`), never compared byte for byte. Programs other than
  `deduxit`, `cat` and `echo` are skipped by name (`OTHER_PROGRAMS`: the
  harness, pdfLaTeX, Rocq, which flake checks of their own cover); an
  unknown one fails the test. A file an example reads and the README
  does not make is written by `fixtures`. A change of output is a
  README change in the same commit; an example whose output a fast
  machine could change gets `machine`, and a pinned one names
  `--deterministic`, `--copies` or `--timeout` as it needs. A machine block drops the
  note a machine of fewer threads than an example's `-j` writes, so the
  test passes on one of any size. The crane source keeps `README.md` for it
  (`modules/workspace.nix`).
- **The manual's examples are README's test too**: README is a front
  page, and the reference is the mdBook manual under `docs/src/`
  (`SUMMARY.md` its table of contents, a chapter per area, the results
  under `results/`), published under `manual/` of the Pages site.
  `readme_examples` runs README and every chapter `SUMMARY.md` lists,
  read from `docs/src` at run time (the crane source of the CLI's tests
  keeps it), and fails on a Markdown file there that `SUMMARY.md` does
  not list. `readme_names_what_exists` holds README and the chapters to
  the names the guide is held to (`names_that_do_not_exist`), with one
  difference: a settings key passes when the settings file can hold it
  (`settings_know`: the command, given a file with the key set to
  `null`, does not call it an unknown field), where the guide's key
  must be in a flag's help. In `HARNESS_CHAPTERS` (`benchmarks.md`,
  `results/`) only the calls of `deduxit` are checked here; the
  harness's subcommands and flags and its scripts' flags are checked by
  `bench/tests/manual.rs` against `deduxit-bench`'s help and the scripts'
  text. A command, flag or format a step adds goes into its chapter with
  a real invocation, as it went into README's usage section.
- **The guide for AI models is a test too** (`skills/deduxit/`, in
  `cli/tests/readme.rs`): `guide_examples` runs the `console` blocks of
  `SKILL.md` and `reference.md` as README's (`printf` beside `cat` and
  `echo`, for a session's script on a pipe);
  `guide_names_what_exists` reads every command line and inline code
  span and fails on a flag after `deduxit COMMAND` that the command's
  `--help` lacks, any other `--flag` or `-x` that no command's help or a
  session's `help` names (quoted text, a sequent or a script, left out;
  a span starting with `cargo`, `nix` or `rocq`, `TOOLS`, is another
  program's), a `deduxit` subcommand that does not exist, a session
  command (the first column of the table under `| session command`, the
  spans of the summary's `**Step by step.**` paragraph, where a span
  may also name a command of `deduxit`; a rule's name or an output goes
  in another paragraph) that `help` does not list, and a settings key (`linear.search.copies`) no help names;
  `guide_states_the_defaults` holds every default the guide states to
  the flag's own section of a command's `--help` (`[default: V]`,
  `default is V` or `V (by default)`): each row of the reference's table
  under `| flag | default |`, and each span `--flag VALUE` (a literal
  value) in a sentence that says "default", so a sentence that says
  "default" names no other value of a flag; the batch's order of exit
  statuses is held to `prove --help`'s sentence, and every "bounds the
  copies … at N" to `deduxit::Options::default().copies`. The exit
  statuses are shown by examples that print them (`; echo "exit $?"`).
  A number the guide states in no such form is not tested: write it in
  one, or leave it out.
  `rust_examples_are_doctests` holds each `rust` block of the guide and
  of the manual (`docs/src/library.md`) to a crate-level doctest of
  `core/src/lib.rs`, which the library's tests run, so a doctest
  reworded there changes those blocks too;
  `the_summary_keeps_its_budget` holds the skill's front matter
  (`name` the directory's, `description` at most 1 024 characters, the
  Agent Skills limit) and its body (fewer than 100 lines and 8 000
  bytes). A value of a flag (`--engine NAME`) is not checked by name,
  only where an example runs it. The crane source of the CLI's tests and
  of the rustdoc site keeps `skills/` (`modules/workspace.nix`, the part
  `guide`), and the site serves the body as `llms.txt` and the reference
  as `llms-full.txt` and `reference.md`.
- **The behaviour lock** (`cli/tests/lock.rs`) pins what the command
  prints and its exit status on a fixed corpus: every command, every
  output format (PNG and PDF by length and an FNV-1a hash), every
  fragment and mode, ordinary logic, the problem files of
  `cli/tests/lock/inputs` (written for it: the LLTP library is GPL and
  stays out of the tree), the batch, `check`, a session and the errors,
  one file per call under `cli/tests/lock/out`. A call whose output
  carries counters names `--deterministic`; times are `…`. A change of
  behaviour is a commit of its own that says why and reblesses with
  `BLESS=1 cargo test -p deduxit-cli --test lock`; a new command, format
  or flag adds its calls. The crane source keeps the directory
  (`modules/workspace.nix`).
- **The search runs on its own thread** (`on_large_stack`) with the stack
  core's `Limits::stack_bytes` computes for the recursion depth: twice
  the engine's measured cost per level (13 KiB unoptimized, 3 KiB
  optimized, with the margin), at least 8 MiB, because the derivation builder and its
  renderer, which also recurse to the proof's height, run on the same
  thread. A 1000-level `⊗` chain renders on it without overflow in a
  debug build. The parallel search sizes its pool's threads by the same
  function, so the CLI computes no stack size of its own.
- **The time limit is a flag, and it counts from the start of the
  command** (`limit.rs`: `Deadline`). `Deadline::start(limit, start)`
  starts a thread that sleeps until the limit has passed and raises an
  `AtomicBool`; the stop of a search (`halting`, which `searched` and
  the batch call) is `interrupted()` or the library's
  `Settings::stop` under the deadline's limit, its elapsed time read off
  the flag (none before, `Duration::MAX` after; the limit in
  milliseconds rounded up, so one below a millisecond is not zero): two
  loads at every poll, but for the refutation after the search, which
  `Settings::stop` lets run and asks `interrupted()` alone, so the
  classical refutation answers a search
  the time limit ended, past it by at most its bound of work
  (`--classical-work`, `linear.search.classical_work`). No poll looks at a clock: a closure that looked every 1 024
  polls on one thread would be exact where the engine polls millions of
  times a second and half a minute late where a poll takes 30 ms (a
  forest of millions of occurrences, a Petri net whose stable sequents
  are large; `--timeout 1s` on the library's largest file ended the
  search after 32.8 s). Dropping the `Deadline` ends its thread, so a
  session starts one per `close`. `prove` counts the limit from its
  first line: the sequent is read, parsed and laid out as a forest by
  `Deadline::within`, on a thread of a main thread's stack that the
  command stops waiting for when the limit passes (the parser cannot be
  stopped from inside; the thread ends with the process), and the answer
  is then `unknown: the time limit of 1s was reached while the sequent
  was read` (`unread`: the output in every format but JSON, where it
  goes to standard error and standard output stays empty), exit status
  3. Without a limit the load runs on the main thread as before. The
  search is `prove_goal` on that forest's roots, which is what
  `prove_within` does after building the forest itself. A session's
  sequent is read outside any limit: its `--timeout` is a `close`'s.
  The CLI knows why the search stopped (`Stop`), so the verdict line
  says "the time limit of 10s was reached" or "interrupted" instead of
  `Reason::Stopped`'s generic phrase. A session's `close` records its
  `Stop` the same way. In ordinary logic the native path's stop closure
  also notes whether a poll outside `Phase::Search` came (the read-back
  or a check began; LJT and the SAT solver only, whose read-back follows
  the search, and where `by_ljt` runs LJT's search after it the stop
  fires in `Phase::Search` all the same: `Ended::after_search`), and
  `advice` then says "the search ended, but
  the time limit … before its answer was checked": the library answers
  that stop as `Unknown(Stopped)` with the statistics (fixup-21), so the
  JSON writes its outcome; only the table and the tableau, stopped while
  built, still return `Refusal::Stopped`, and the line goes alone. `cli/tests/cli.rs::timeout` pins
  the line and the status on one thread, on a pool and during the read.
- **The defaults of a call without flags**, on `prove` and on a
  session's `close` alike: no copy bound, the time limit
  `DEFAULT_TIMEOUT` (2 s; `--timeout DURATION|none`, `Time`), and one
  thread first (`Threads::of` in `settings.rs` reads them from the
  settings:
  without `--jobs` every thread the machine runs at once after
  `DEFAULT_POOL_AFTER`, 100 ms; `--jobs N` from the start unless
  `--pool-after` is given; `--deterministic` one thread throughout; a
  `--jobs` above what the machine runs at once, or above
  `Options::MAX_JOBS`, is taken as that many with a note on standard
  error).
  `searched` in `prove.rs` (for `prove`, a batch's entry within the
  cores and a session's `close`) runs `prove_goal` with the threads
  from the start, or the library's `search::race` with `Threads::alone`
  as its `add_pool` (asked at the single search's polls, `start.elapsed()
  >= alone`): the single search on the calling thread, which
  `on_large_stack` sized, and once `add_pool` says so, where the engine
  searches on a pool at all (`Engine::parallel`: the additive and the
  Horn engine run on one thread, and a pool beside them was the same
  search again), a pool of the other `jobs − 1` threads beside it;
  below three threads there is no single thread (two search on a pool
  from the start: `--jobs 2` ran three threads before). Both draw on
  one memory account (`Account::part_of`, so together they hold at most
  `--memory-limit`; each held the whole bound before, 2.05 GB in one
  call; a halved bound per search starved the memo of a wide sequent,
  `SYJ212+1.013` in `cbn`, which one account does not, since whichever
  search needs the memory takes it) and one work count, and the first
  to decide stops the other; the outcome adds the other's counters
  (`Statistics::add`). The race's code lives once, in the library; the
  harness's `--pool-after` calls it too. The
  single thread is not stopped when the pool starts, because a pool can
  search worse than one thread: on two cores, restarting the search on
  the pool at the switch lost three LLTP problems that one thread proves
  in two seconds (`SYJ204+1.014` in the `01` translation: 15.7 million
  stable sequents on one thread, none decided in 66 million on a pool of
  two). A session's `close` runs the same race over `prove_goal` on the
  goal's occurrences and grafts the proof with `Interactive::close_with`
  under the command's own stop, so the switch never stops a graft. The
  sequential engines are what a pinned output (a test's `--stats`
  counts, a proof compared across runs) needs, since a parallel run's counts add every thread's
  and its proof is the first found; a test that pins such output names
  `--deterministic`, and one whose verdict could depend on the
  machine's speed names `--copies` or `--timeout`. The CLI enables
  core's `parallel` feature in `cli/Cargo.toml`.
- **A wait is never silent on a terminal** (`limit.rs`: `Notice`): when
  standard error is a terminal and the search runs longer than
  `NOTICE_AFTER` (half a second), a thread writes one line there (how
  long the search may run, whether it deepens its bound, the flag that
  changes it, `notice_line`) and takes it back with `\r` and a clear of
  the line when the search ends; the notice is dropped, and its thread
  joined, before anything else is written. Nothing is written into a
  pipe or a file.
- **What "unknown" says** (`unknown`, in `verdict_line`, which `prove`, a batch's entry and a
  session's `close` print alike, with `Ended`: the command's `Stop` and the time the
  search took; the recursion limit is the reason's `depth`): for every `Reason` the bound or
  limit with its value, after how long (except at the time limit, which
  says it), at which copy bound where the engine deepened one (the
  fragment has exponentials, the engine is `focus` or `two-sided`), and
  the flag to try. The tests compare such lines through `timeless` in
  `cli/tests/cli.rs`, which writes every time after "after " as `…`.
  An "unprovable" prints the library's `Disproof` (the refutation with
  atoms by name).
- **Every proof reported has passed the checker**: the library checks it
  before `prove_goal` returns (`Options::check`), so `--quiet` and
  `--format json` are checked like the drawn formats; `--no-check`
  switches it off. A proof the checker rejects is `Error::Rejected`, exit
  status 2: a defect to report, not a verdict; one whose check a bound
  gives up is unknown, exit 3 (`Reason::Unchecked`, which names
  `--memory-limit`).
- **A derivation is written by `shown` and nowhere else**: the linear
  one (`show::derivation`) and the one read back as LK or LJ
  (`ordinary::derivation`) are each built and then handed to `shown`
  through the `Written` trait (the exports' `Drawable`, the text tree's
  size and writer), which fits it to the terminal, renders PNG and PDF,
  or writes the format; the two once were copies that had drifted. A PNG
  or PDF's SVG is written into `Bounded`, a string that refuses text past
  the memory bound, so the drawing is never held whole beyond it (80 MB
  were held under `--memory-limit 34MiB` before the render's estimate
  refused it); past it the drawing is left out with a line naming
  `--memory-limit`.
- **A derivation is made by `derivation(proof, mode, &show, halt, why,
  out)` and nowhere else** (`show.rs`; `Show` is what the output
  arguments ask for and where the output goes, `Shown` what became of
  the derivation: `Written` into `out`, `Rendered(bytes)` for a binary
  format, `LeftOut(line)` or `Nothing`). The output is `io::Output`: the
  verdict line goes in first and the derivation after it as the library
  writes it, so no second copy is held; a file is written under another
  name and renamed when whole, and an output dropped unfinished (an
  error) drops its buffer. A refused certificate (`Error::NoCertificate`
  from `rocq::write`, raised before it writes anything) is
  `Shown::LeftOut("no certificate: …")`, as a disproof's is: the verdict
  and its exit status stand, the line on standard error; a session's
  `proof FILE` makes no file for a left-out proof and prints the line as
  its error (`proof_written`). `--derivation-limit`
  (`Bytes`, default the library's `Limits::DEFAULT_DERIVATION_BYTES`, `none`
  lifts it) is `Limits::derivation_bytes`, on `prove`, `check` and `interact`.
  A derivation past it is not built: the verdict line stands, the exit
  status is the verdict's, and one line says how large the derivation is
  and names `--format json` and the flag (`too_large`; where the compact
  view was tried and is smaller, its lower bound from the refusal's
  `least_bytes` too). That line follows
  the verdict when the output is a terminal and goes to standard error
  otherwise (`Show::left_out`), so that a file or a pipe holds what it
  would hold for a small proof minus the tree. In a session the line is
  the command's output, and a `close` whose graft is refused leaves the
  goal open. **A derivation of LK or LJ is built whatever its size**
  (within `--memory-limit`, `core-ordinary.md`) and checked, so the
  verdict is the checked one; `shown` leaves out its drawing past the
  limit (`Written::drawn_bytes`, which only the ordinary derivation
  answers, a linear one being held to the limit as it is built;
  `too_large_to_draw`), and JSON writes it at any size.
- **`--compact`** (`Compact`, onto `ViewOptions::compact`, on `prove`
  and `check`) draws a run of one structural rule as one starred
  inference: `auto` (the default) where the whole derivation is over
  `--derivation-limit` or the memory bound, or, as a text tree on a
  terminal, where the whole tree's `Size` does not fit (`derivation`
  then builds with `Compact::Always` and the second fit test decides on
  the compact tree). Rocq's derivation is always built with
  `Compact::Never`, since a certificate names every formula it weakens.
  The session has no flag: its grafts are never compact.
- **`--classical-sides one|two`** (`ClassicalSides`, onto
  `ViewOptions::classical`, on `prove`, a batch included, and `check`):
  `two` draws a derivation of a commutative classical mode two-sided as
  its sequent was written (`Show::as_written`; never for rocq, whose
  certificate is the one-sided proof's). The record is kept only then:
  `io::written_in` reads the text of such a mode with
  `ClassicalSequent::parse_within` when asked (`keep`), so the default
  path parses as before; `show::derivation` takes it as `writing`, and
  where there is none (JSON, LLTP, `.spec`, `check`, a session) reads
  the proof's sequent one-sided. The fit test before building uses the
  one-sided `Size`; `shown` measures the view's own tree after.
- **A text tree that does not fit the terminal is not printed** (`--tree
  auto`, the default; `Show::fit`): when standard output is a terminal,
  there is no `--output` and the format is `text`, the tree is printed
  only if its widest line fits the terminal's columns and its lines
  `--screens` (`SCREENS`, 3, or `none`) times the terminal's rows. Otherwise the verdict is
  followed by one line with the tree's inferences, columns and lines and
  the ways to get it (`unfit`: `--tree always`, `--output FILE`,
  `--format json`). The decision is made twice: from the proof's `Size`
  before anything is built (its width is a lower bound, its lines are
  exact), and from `Derivation::text_size` once the derivation exists,
  which is exact. `--tree always` prints whatever the size, under the
  limit; `--tree never` leaves the derivation out of every format
  without a line; into a file or a pipe `auto` is `always`, so a script
  gets the same output whatever the terminal. `--quiet` is what it was.
  The terminal's size is that of standard output alone:
  `terminal_size::terminal_size_of(stdout)`, never the crate's
  `terminal_size()`, which falls back to standard error and standard
  input and would report a size while the output goes to a pipe; 80 by
  24 where the terminal does not say.
- **The time limit and Ctrl-C hold after the search** (`prove`): the same
  two flags are polled every `STEPS_PER_CLOCK` (256) inferences
  built and pieces of text written (`halt`, which every exporter's
  `write` asks between two inferences). A derivation stopped while it is
  built is left out with the reason (`why`); one stopped while it is
  written stays written as far as it came, followed by a line in the
  format's comment syntax that says it is cut short; an SVG on standard
  output, which is a drawing or nothing, is not finished, so what was
  flushed of it stays and the line goes to standard error. Into a file,
  no file is made. The verdict stands. A PNG or PDF render is waited
  for on its own thread and left out with the reason when the stop
  fires; the renderers cannot be stopped from inside, so the thread
  finishes or ends with the process, within the memory bound that its
  estimate kept (in a batch it lives on, at most about 8 s at the
  default bound). `halt` looks at the flags once in `STEPS_PER_CLOCK`
  calls, so the derivation's render calls it that many times per poll.
- **Shortened lines**: `check`'s verdict line abbreviates the sequent
  and its error report every formula list (`--abbreviate`, `ABBREVIATE`
  200 characters, `none`), through `abbreviated` and the library's
  `Described::abbreviated`. `--no-verdict` leaves the verdict line out.
- **The two limits on size** are the library's, with its defaults.
  `--memory-limit SIZE|none` (`Bytes`, default
  `Limits::DEFAULT_MEMORY_BYTES`; on `prove` and `interact`) is
  `Limits::memory_bytes`: a search that passes it answers `unknown …
  the memory limit of 1 GiB was reached; raise it with --memory-limit`,
  exit status 3. It is also the bound of a PNG or PDF render (`render`'s
  `memory`, from `Show::limits`, the session's limits and `seq print`,
  which has the flag for that alone): the library's renders take their
  bound from `Limits`, and the style has no key of its own for it. A
  render the bound or the pixel bound refuses is a
  left-out line (`Shown::LeftOut`, as past `--derivation-limit`, naming
  `--memory-limit` or `--style png.pixels`), in a session the command's
  output; in `seq print`, whose drawing is all its output, an error,
  exit 2. `--derivation-limit` is also the bound of a net's drawing
  (`svg::net`'s limits; `net_too_large`'s line names the flag).
  `--occurrence-limit N|none` (`Count<u64>`, default
  `Limits::DEFAULT_OCCURRENCES`) is on `SequentInput`, so on every command
  that reads a sequent (`limits.occurrences`, so a settings file sets it
  too): text and LLTP are parsed within it, and in ordinary logic
  ordinary text and TPTP are parsed and translated within it
  (`ordinary::sequent_in`, `ordinary::image`), refused at the first
  occurrence past it before anything of that size is built (a 30 MB
  text refused at a limit of 1 000 took 2.86 GB when the limit came
  after the parse), `.spec` likewise; a JSON sequent, whose arena is as
  small as its file, is read whole within the settings' `limits.terms`
  and `limits.memory_bytes` (`Most::memory_bytes`; its atoms' keys are
  written out as it is read: with the library's defaults there,
  `--term-limit` and `--memory-limit` did nothing) and `admit` compares
  `Sequent::occurrences()` with the limit, refusing with exit status 2
  before anything unfolds, prints or lays out the sequent (a JSON
  sequent of 438 bytes can stand for 67 million occurrences);
  `SequentInput::forest` then builds the forest within the same limit,
  and `sequent_in` and `describe`, which see a sequent that was
  admitted, build theirs without one. A proof file (`check`'s
  `--occurrence-limit`) and a session's state (`--state`, `load`, under
  `interact`'s) are read through the library's `wire::upgrade`, their
  sequents within the limit (a 457-byte proof file once took 1.48 GB
  under the default whatever the flag said).
- **Ctrl-C** (`ctrlc`, whose handler runs on a thread of its own once per
  signal): the first sets a flag the search, the derivation and the
  render's wait poll, so the outcome is unknown and `--stats` still
  prints; the second removes every file an output is being written to
  (`io::remove_partial_files`: `io::partial` registers each
  `FILE.PID.partial` that `Output::open` and `io::write` make, and
  `settled` forgets it once renamed or removed) and exits with 130. The
  handler is installed by `catch_interrupt`, which `prove` and
  `interact` call; `check` and `seq print` run no search and install
  `exit_on_interrupt`, which removes those files and exits with 130 at
  the first. A session's `show` and `proof` clear the flag first, as
  `close` does.
- **JSON output is core's `Outcome` serialization**, unchanged; `check`
  reads it as a `Proof` because the proof's keys are flattened into it.
  The time is not in the JSON (core has no clock, and the output stays
  reproducible); `--stats` prints it as text.
- `check` and `eliminate` take the mode from the file's `mode` key, the
  flags' only where the file has none; a flag that names another mode is
  an error, exit 2, so a test that checks a proof in a stricter mode
  drops the key first (`without_mode` in `cli/tests/cli.rs`).
- `check` and `eliminate` refuse a mode no calculus has (`Mode::check`:
  intuitionistic with Mix, an ordered mode with weakening or Mix), exit 2,
  before reading the file, as the search does; the checker itself takes
  any `Mode` it is handed.
- **`check` has a time limit and a work limit** (`--timeout`, default the
  command's 2 s, and `--work-limit`, through `Settings`): a proof file
  can make its check quadratic (a shared subproof read by a chain of `&`
  nodes: 8.6 MB took 83 s), and the check, the derivation drawn after it
  and its render poll the deadline; the file is read and parsed under
  `Deadline::within`, as `prove` reads its sequent, and a limit that
  passes there is `unknown: the time limit of … was reached while the
  proof was read`, exit 3. A check a limit gives up is
  **unknown, exit 3** (`unknown: the proof of … is not checked: …`, the
  flag that raises the limit named), never an error and never invalid.
  Its JSON is `{"version", "verdict": "valid"|"invalid"|"unknown",
  "mode", "error"}`, `error` the library's written error and `message` its
  text with formulas. A file that is an outcome without a proof is
  refused as such (`read_proof`), not by the key it lacks.
- **The invertible rules in a session** (`--invertible`, the key
  `session.invertible`, and the command `invertible on|off`): `on`
  applies them at once to every open goal (`Session::invert_all`, also
  run before the first command under the flag, its line `applied N
  invertible steps`), and with them on, `apply` calls
  `Interactive::invert` on each goal the step opened and lists the goals
  left open after `then N invertible steps`. `undo` retracts a step with
  the invertible steps after it: `Session::groups` holds the session's
  step counts before and after each such run (an `apply` with its
  invertible steps, an `invertible on`), and `undo` takes back the last
  group whole when it ends at the current count, else one step, so a
  `close` or a step taken with them off is undone alone and nothing
  depends on the commands that fail half-way. `load` clears the groups:
  a loaded session's steps are undone one at a time. `load` and `close`
  apply nothing.
- **`load` in a session refuses a file of another sequent or mode**
  (`Interactive::sequent` and `mode` compared), as `--state` refuses a
  file beside a sequent: the exit status answers for the session's own
  question, and a finished session of another loaded into `|- 1, 1`
  exited 0.
- **`interact` needs the sequent as an argument or `--file`**: standard
  input carries the commands, so the fallback to standard input that
  `SequentInput` gives the other commands is refused with a message, and
  so is `--file -`. A command line is split into words as a shell splits
  it (`words`: quotes keep blanks in a word, a backslash takes the next
  character), so `save "my file.json"` names one file; `save` and `load`
  refuse more than one word (`save my file.json` once wrote `my`). A
  command line is read by `io::line`, within `LINE_BYTES` (1 MiB): a
  longer one ends the session with an error (half a gigabyte without a
  line break once took 3 GB). Its exit status is 0 only when the session ends with a finished proof that
  checks (`Interactive::finished`), 1 otherwise; a refused command is not an
  error of the session. Rule names on the command line are what
  `Rule::from_str` accepts: the usual spellings and ASCII ones (`*`,
  `par`, `+1`, `-oL`, `&L1`, …). `close` clears the Ctrl-C flag first
  (`clear_interrupt`), since a stopped search must not stop the next one.
- **Intuitionistic mode is a matter of presentation in the CLI**: the
  verdict line and the JSON name the fragment through
  `Fragment::name_in(mode)` (`IMLL`, `ILL`, …); `prove linear --mode intuitionistic` and `check --mode intuitionistic`
  print the two-sided derivation (a view with `Sides::Two`) and
  `check --mode intuitionistic` the sequent two-sided (`sequent_text`); `seq print linear --mode intuitionistic` and
  `seq fragment --mode intuitionistic` do the same for a bare sequent. A sequent with no
  intuitionistic reading is exit 2 with core's `ShapeError` described with
  formulas (`describe` in `prove.rs`, which rebuilds the forest for that);
  a classical proof file checked with `-i` is an invalid proof, exit 1.
- **An intuitionistic sequent's text is read in ILL's syntax**
  (`io::sequent_in`, which takes the mode and `InputOptions`): in a
  commutative intuitionistic mode, text (the argument, a file, a batch's
  line or problem row) goes through `IllSequent::parse_within` unless
  `--ill-syntax one-sided` (`linear.input.intuitionistic`, a flag of
  `SequentInput`, so of `prove`, `interact` and every `seq` command)
  asks for the classical parser; JSON is either form, told by the
  `hypotheses` key; LLTP and `.spec` problems are one-sided readers and
  stay so. A refusal's hint is printed under the caret with the flag
  named (`parse_error`). `seq json linear --mode intuitionistic` writes the intuitionistic form.
- **No intuitionistic output is one-sided**: the net's text is
  `written_in(mode)`, the drawing forces `svg.essential` in an
  intuitionistic mode (`Net::drawing`), a refused proof is described
  `in_mode(mode)`, and the refutation's phrase is the `Disproof`'s, which
  reads its mode. `no_intuitionistic_output_writes_a_classical_symbol` in
  `cli/tests/cli.rs` runs every format, the net, `seq print` and a session
  over random sequents; a new output of a sequent joins it.
- **The cyclic mode is a matter of reading in the CLI** (`--mode
  cyclic`; `seq print linear --mode cyclic`, `seq json linear --mode
  cyclic`): the order of a mode decides how text is parsed
  (`io::sequent_in` takes it, `Sequent::parse_ordered`), for one sequent
  and for a batch entry whose mode is `cyclic`; an LLTP or `.spec`
  problem is refused in the mode (their readers are commutative). No
  mode name joins an order with Mix or weakening, so the command never
  asks the library's `OrderedMode` refusal. The derivation prints
  one-sided as ever.
- **The Lambek calculus** (`--mode lambek`, `lambek-star` for `L*`;
  `seq print linear --mode lambek` prints two-sided under the ordered
  reading with empty antecedents allowed): read in the cyclic order as
  cyclic mode reads it,
  and printed two-sided with the divisions. `check` draws a net (`--net`)
  only after the checker passed the proof in the mode, so no net of a
  proof needing an empty antecedent is called correct in `L`
  (`check_keeps_the_lambek_calculus_s_antecedents`). The fragment on the
  verdict line is `IMLL` (`Fragment::name_in`).

- **`--lambda`** (`OutputArgs`, so `prove` and `check`; the session
  command `lambda` in both `interact`s): the proof's lambda-term
  (`core-lambda.md`), read back by `show::linear_term` (the derivation
  two-sided in an intuitionistic mode, one-sided otherwise, so a
  classical proof gets `NoTerm::Classical`) or in ordinary logic by
  `ordinary::term` (the read-back LJ derivation; `--image` takes the
  linear proof). Text writes `lambda-term: <judgement>` or `no
  lambda-term: <reason>` after the derivation through `Show::after`, as
  `--stats` does; latex, typst, svg, png and pdf get it under the
  conclusion through the styles' `lambda` field, which `Show::new` sets
  from `settings.lambda`; JSON adds the key `lambda` (the term's form
  with `text` and `judgement`, or `{"error": …}`), to the outcome for
  `prove` and to `Checked` for `check`. Refused beside `--net`, `--format
  rocq` and a batch, exit 2. `--lambda-notation` and `--lambda-types`
  set `settings.lambda` (`LambdaArgs::apply`, on `prove`, `check` and
  `interact`). The flag is `--lambda`, not `--term`: `--term-limit`
  already names the first-order terms.

## Extension points

- **An engine**: its name reaches `--engine` from `Engine::NAMES`
  (`engine_name`, and the harness's `EngineChoice::parser`), so the
  command needs only a sentence in `--engine`'s long help. The verdict
  line prints `Engine`'s `Display`; `--stats` prints the counters its
  `Engine::counters` lists, so the command needs nothing for them.
- **`interact` with quantifiers**: `apply G P RULE [TERM]` takes the
  words after an `∃` rule's name as its witness
  (`Interactive::witness`), none leaving it open; `close` on a session
  with binders calls `Interactive::close`, which writes the goal as a
  sequent of its own (instances cannot go to `Goal::new`), not the
  race of `searched`; the goal lines print members by
  `Interactive::formula`, instances with their terms. `load` compares
  the saved sequent with the session's by their JSON forms: a
  first-order sequent read from JSON numbers its argument lists apart
  from the parsed one, so `==` called a text-started session's own file
  another sequent's.
- **The connection prover** (`--method connection`, the default of a
  first-order classical sequent): `natively` asks
  `Options::method_for(sequent)`, `decide_natively`
  takes the options `settings::ordinary` made (`Settings::ordinary_options`)
  for `--path-length` and `--restricted-backtracking` (`SearchArgs`, keys
  `ordinary.path_length` and `ordinary.restricted_backtracking`), with
  the run's search options as the embedding's (`with_embedding`, since a
  batch's plan runs one job), `native_statistics` prints its
  five counters, and an unknown at its bound names `--path-length`
  (`advice`). As the default it is the library's (below).
- **Grounding** (`--method grounding`, the default of a first-order
  sequent of the Bernays–Schönfinkel or the monadic class in every
  logic): `decide_natively` runs it through `ordinary::decide_within`
  with the method named; as the default it is the library's (below).
  Its "not valid" prints `a checked finite
  structure of N elements refutes it` and the structure after the line
  (`Structure`'s `Display`, not under `-q` or `--tree never`), or `…,
  too large to check` where the check was refused at a bound; its
  unknowns say why (`native_verdict_line`: outside the classes, told by
  the statistics' `domain` 0, or valid classically alone).
  `native_statistics` prints six counters. `check` of an outcome with a
  structure is `check_structure` (`FiniteCountermodel::check`, exit 0
  valid refutation, 1 invalid, 3 at a limit).
- **Equality**: `ordinary::with_equality` appends the equality axioms
  (`ordinary::equality::with_axioms`, within `--occurrence-limit`) to a
  sequent with `=` right after `prove`, the batch, `interact ordinary` and
  `grade` read it, so every path decides, proves or grades the one
  sequent with them. `ordinary::sequent_in` itself reads the sequent as
  written, which `seq print ordinary --image`, the transformations and `resolve`
  take (when it added the axioms, `seq normalize` and `resolve` worked
  on them too, and paramodulation was drowned by them). `grade` takes an
  answer whose hypotheses are the problem's own with any of the axioms
  (`own_and_some`) and says so when it refuses one. A valid
  verdict line ends `, its last N
  hypotheses the equality axioms` (`axioms_note`: `image_axioms` on the
  image path, `outcome_axioms` from the derivation on the native one,
  nothing for a clausal proof); a session's `close` passes 0.
- **`--szs`** (`prove`, `requires = "logic"`, no settings key: it
  changes only what is printed): `prove` wraps `proved` and writes `%
  SZS status STATUS for NAME` as the last line of standard output
  (`szs_status`, `szs_name`), after the output, not first as the SZS
  page recommends, since the status is known only once the output is
  written (departs from the design's "first line"). The conjecture's
  presence is the `CONJECTURE` static `proved` sets from the sequent
  read; `Timeout` is an unknown after the time limit counted from the
  wrapper's start, `User` one after Ctrl-C, `GaveUp` any other (a memory
  bound included: the status sees the exit status, not the reason); an
  error's status is `SyntaxError` where `Explained::of` finds
  `Error::Parse` or `Error::Tptp`, `MemoryOut` for a memory refusal,
  `ResourceOut` for another refusal, else `Error`, the error itself
  still written to standard error. Refused beside a batch and a format
  other than text. `CONJECTURE` is a process-wide `OnceLock`: one
  `prove` per process, which is the binary's use.
- **The library's default of a first-order sequent** (`by_library`,
  `by_default` in `ordinary.rs`): with no method and no translation
  given (`--translation` names the embedding, as `--help` says) and no
  `--net`,
  `natively` hands the sequent to `ordinary::decide_within` whole, in
  `prove` and the batch alike, with the settings' search and limits and
  the stop `run.halted()`; its order is the library's (grounding, a
  first attempt by the connection prover and the embedding, the model
  search, the long attempts; core-ordinary.md), so the command, the page
  and a program take one path; the command's own order under the clock
  (time shares, the model search raced beside the provers) went when the
  library's budgets gave the model search a turn under any stop. What the
  library decided through the embedding (`Search::Embedding`) is written
  by `write_native` with the embedding's verdict line
  (`native_verdict_line` calls `verdict_line`) and the linear search's
  statistics (`native_statistics` calls `prove::statistics`). Its search
  runs with the settings' jobs from the start: the race of one thread
  against a pool after `--pool-after` is the command's own linear search
  and does not reach the library (departs from the race the command ran
  before; `--jobs 1` and `--deterministic` are one thread as before). A
  refusal (a read-back past the memory bound, say) is `prove`'s unknown
  line naming the flag (`Native::Stopped`), and the batch's error.
- **The model search** (`--method models`, `--model-size N|none`, key
  `ordinary.model_size`, none by default: it deepens while the time limit
  lasts): `decide_natively` runs `ordinary::models::decide`.
  `--model-worlds N|none` (key `ordinary.model_worlds`); an unknown at
  `kripke_size` names both flags (`advice`); `check` of an outcome with
  a Kripke model is `check_kripke_structure` (`write_refuted`, shared
  with `check_structure`). Its
  "not valid" is `not_valid`'s structure line, the structure (function
  tables among it) printed after it; an unknown at its bound names
  `--model-size` (`advice`); `native_statistics` prints six counters,
  the worlds only where a Kripke model was tried.
- **`interact ordinary` with quantifiers**: `apply G F RULE TERM…` reads
  the words after `∀L` or `∃R` as the witness
  (`ordinary::Interactive::witness`), none leaving it open (`$1`), and
  after an `apply` prints `filled $k with TERM` for each binding the
  step made (`ordinary::Interactive::bindings`, by witness number,
  compared by name before and after: a step that fills an earlier
  witness adds one in the middle); `ordinary_rules` lists the
  quantifier rules only for a sequent with a binder (`binders`), so a
  propositional session's messages are as before; `close` proves or
  refutes a first-order goal by the library's first-order methods.
- **An `interact` command**: an arm in `Session::answer` (linear) or
  `ordinary::Session::command` (LK and LJ), a line in that module's
  `HELP`, and the session test in `cli/tests/cli.rs`
  (`interactive_session`, `ordinary_session`), which pins the exact
  output of a scripted session. A command one kind of session lacks is
  refused there by name, never as unknown. The answers all three give
  are written once in `interact/mod.rs` (`goal_number`, `NO_RULE`,
  `unknown_command`, `another_kind`, `another_question`), so a session never words one of
  them its own way (`the_sessions_word_their_shared_answers_alike`).
- **An output format** (`lean`, say): a variant of `Format` (its
  extension in `Format::extension`, its key in `Format::style_key` and `Styles`),
  its arm in `shown`'s `match show.format` calling the library's
  `write`, and in `note` for its comment syntax, so that a source file
  still compiles with the verdict in it. A format with a document form
  takes `--standalone` (`Format::has_document` lists which formats have one); one that
  draws nets gets an arm in `net_into` and `--net`'s list in
  `Show::new`; a binary one is `is_binary` and has its arm in `render`;
  one that cannot show a run of a structural rule as one inference is
  built with `Compact::Never` in `Show::new`, as Rocq is. The matches with a
  wildcard (`Show::fit`, that compact choice) take a new format
  silently: read them.
- **A new `Reason`**: its arm in `unknown` (`prove.rs`), which turns a
  generic phrase into advice (`RecursionLimit`, `CopyBound` and
  `MemoryLimit` name the flag to raise); the default arm prints
  `Reason`'s `Display` with the time, as for `IndexLimit`, which no flag
  raises. A new `Refutation` needs nothing here: its disproof's `Display` is the
  line, followed by `affine_note` (`prove.rs`) for `Unbalanced` and
  `UnbalancedSymbol` alone: "with --mode affine, an unused hypothesis is
  allowed" where the sequent was refuted as a whole outside affine and
  ordered modes, a hypothesis is the atom (or an atom of the predicate)
  left over, and no atom is in excess right of `⊢` (`right_surplus`, a
  walk of the roots, both sides of an additive counted). Without that
  last test the front page's `A |- B` named `-a`, which does not prove
  it; the note can still name `-a` where weakening is not enough
  (`A par B |- A`): it says what `-a` allows, not that it proves.
- Stay out of `core`'s way: no clap types or exit statuses in `core`, and
  the CLI never re-implements what `core` computes (fragment names, the
  mode's words, the JSON form).

## Decisions

The author's answers for the release (`plan/notes/api.md` §14), which
the fixes implement and later rounds judge against. Where a bullet above
still describes code that a decision changes, the decision holds, and
the commit that lands it rewrites that bullet.

- **`load` in a session refuses a file whose sequent or mode differs**
  from the session's, as `--state` refuses a file beside a sequent.
- **The command's behaviour is `Settings::default()`**, and every flag
  sets one of its keys. A `--mode` that contradicts a `.spec` file is
  refused (`core-inputs.md`).
