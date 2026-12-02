---
paths:
  - "core/src/workspace/**"
---

# deduxit core: the workspace

Loaded, beside `core.md`, when a file of `core/src/workspace/` is read
or changed: values linked by the protocol's operations, the records that
cache their runs, the states computed from them, the edit log with undo
and redo, the bounds and the JSON form. The design is
`plan/notes/63g-design.md` (sections 2 to 12); the protocol it runs is
`core-protocol.md`'s.

- **Layout.** `mod.rs`: the types (`NodeId`, `Node` with its `Body`:
  `Given`, `Derived` with a `Recipe`, `Work`, `Copy`; `Record`, `Key`,
  `End`, `Entry` of `Swap`s), `Workspace` with its reads (`state`,
  `nodes`, `value`, `layers`), the log (`edit`, `undo`, `redo`), the
  runs (`plan`, `compute`, `accept`, `run`), `settle`, `rebound`, `pack`
  and the private `collect`, and `Edit`, the only way to change a node.
  `form.rs`: the JSON form, written by `Serialize` and read through
  `wire::Readable`. `tests.rs`: the reference test and one test per
  bound. Behind the feature `protocol`, as the protocol is: no feature
  of its own (departs from the design, which named one).
- **A workspace holds its registry** (`Workspace::registry`, 0.9.0,
  P14): `new` and the two readers without `_in` take
  `Registry::all()`, `in_registry`, `read_in` and `read_trusted_in` the
  caller's; every lookup and run of a recipe, the reader's included, goes
  through it, so a recipe of an operation it lacks is refused as
  unknown. The JSON form does not name the registry: the reader is told.
  `State`, `Cause` and `End` have a `Serialize` written by hand
  (`form.rs`): the page's forms, `{"state", "cause", "node"}` with `node`
  `null` for `recipe` and `version` and `End::Refused`'s error as raw
  JSON, which a derive cannot write (F-8-11's verdict),
  `states_and_ends_write_the_forms_a_page_reads`.
- **A record's key is everything its run reads** (`Key`: the
  operation's name, its parameters as canonical JSON, the projection of
  the recipe's settings on the keys the operation's `reads` lists, on
  one thread, and the input values' ids). A run is then a function of
  its key, which is what makes a record shown current trustworthy and
  undo exact; a setting an operation reads and does not list would let
  a stale record show as current. A new operation lists its reads in its
  suite (`core-protocol.md`).
- **A run the caller's stop ended is refused, never kept** (`compute`
  watches the stop it passes on): the searches answer such a stop with
  an unknown outcome and a limit named `stopped`, which a record would
  keep under a key that holds no time, shown current for good. A bound
  of the recipe's own (`limits.work`, `linear.search.copies`) is in the key, so
  its unknown outcome is kept.
- **States are computed, never stored** (`state`): `Given`, `Current`
  (the record the node points at has the key the recipe gives now),
  `OutOfDate` with a `Cause` (an input changed, the recipe changed, the
  record is foreign, an input waits) or `NotRun`. Nothing caches a
  state, so no edit can forget to mark a node stale. `states` compares
  a record's key with the recipe in place (`Key::is`, no key built),
  and `run` computes the states once per node it runs: a key per node
  and two passes per node run took a chain of 1 000 nodes 1.26 billion
  instructions, 0.27 billion now. `state` of one node still computes
  every node's.
- **`settle` after every change** (`edit`, `undo`, `redo`, `accept`,
  reading a file): each node that is not current is pointed at a record
  of its key where one is kept, never at a foreign one. It runs
  nothing. The moves `settle` makes after an edit are swaps of that
  edit's entry (`settled`), so undo points those nodes back at what they
  showed: a node that was out of date and is settled by the edit onto
  another node's record would otherwise keep it after the undo. Undo and
  redo settle every node but those their entry changed, which show
  exactly their state before or after it; the others take up runs made
  since.
- **A proof or a copy is made from inputs ready within the edit**
  (`Edit::ready`, in `connect` and `restart`): each instant run its
  inputs need is made and its node pointed at the record by a swap of
  the edit, so "a translation and its proof" is one action and undo
  takes both back; a search is left to wait (`not_applicable` then).
- **An edit is one entry of the log, whole or not at all**: `edit`
  records each node's before and after (`Swap`) as `Edit` changes it;
  an `f` that fails puts every node back and keeps no entry. A new edit
  drops the entries past the current one (no redo after it), and past
  `limits.workspace.log` the oldest entry is forgotten. Running is no
  edit, nor is a step in a work node's session (`Workspace::work`),
  which keeps its own undo.
- **Each entry pins the records its nodes showed before it**
  (`Entry::pins`): collection and eviction never drop a pinned record,
  so undo finds it. A record is dropped only when no node shows it and
  no kept entry pins it, the oldest first (`Record::made`).
- **Every bound is a refusal, `Refusal::Workspace` with `Held`**
  (`workspace_limit`, its setting `limits.workspace.nodes`, `records`,
  `log` or `bytes`): an edit past the nodes or bytes is refused and
  taken back; a run past the records first drops unpinned records and
  is refused only when none can go; reading a file past any bound is
  refused. The log alone forgets instead of refusing. `tests.rs` has a
  test per bound; a new bound adds one.
- **Values are documents with their `version`** where the kind's form
  is a wire form (as the protocol's), interned by kind and text: equal
  values are one id, which is what makes a key's inputs comparable.
  Each text is held once, in `values`: `interned` maps the hash of kind
  and text to the first value of that hash and a lookup compares the
  text there (a scan finds a later value of the same hash), and `held`
  keeps the bytes the bound reads. A map keyed by the text held every
  text twice, so the bound covered half of what was held. An
  input's kind must be one the operation takes (`connect` refuses
  otherwise, `not_applicable`), and a given node's value is set only on
  a given node (`not_given`).
- **The level is 19, or 32 where a record holds a refusal (an
  error's form is 0.9.0's: one code for a refused step, a fault's place
  in its `details`; the error's text is kept as written, never upgraded),
  or where a recipe's or record's settings hold
  a bound of ordinary logic's methods under `ordinary` or a key by its
  0.9.0 name (`linear.search`, `linear.cut`, `export.svg`, …), or its
  parameters a strategy spelt with `-` (`holds_new_names`)**
  (`wire::RELEASE_0_9`, `holds_moved`): those keys were `search`,
  `cut`, `styles.svg` and so on up to 0.8.0, and a reader below 32
  would refuse them at a run. So nearly every workspace with a search
  or a drawing is written at 32. A document below 32 is upgraded as it
  is read (`upgrade`, every recipe of the nodes and the log, every
  record and its bound's setting): the four keys (`MOVED`) leave
  `search` and go under `ordinary` where the operation reads them now,
  then every key of `RENAMED` (`search`, `batch`, `input`, `cut` under
  `linear`, `styles` as `export`, `interactive` as `session`) takes its
  new name by its start (`renamed`), so its records keep their keys and
  stay current
  (`the_json_form_reads_back_as_written` reads such a document back to
  this build's bytes). A later move of a settings key does the same.
- **The JSON form re-checks what it can** (`form.rs`,
  `wire::WORKSPACE`): every value is read by its kind's reader within
  the limits; each record of an instant operation is run again and
  dropped where its output differs; each instant check is made again;
  a check that needs a search reads back as `Status::Recorded`, which
  `workspace check` makes again (`run` with `What::Check` makes again a
  check that is `recorded`, `failed` or `open`, any of which a file can
  claim; a failed one read back stays failed, holding back what follows
  from it). Running instant records again on reading goes past the
  design, which made only their checks again. A record written by
  another version of deduxit is foreign: the document's `deduxit`, or the
  record's own `foreign`, which the writer keeps, so a file written again
  by this build does not make another build's records its own. A foreign
  record is shown out of date, never settled to, and a run of its key
  replaces it in place (`accept`).
- **Only a trusted record answers a check's own runs** (`Record::trusted`,
  `asked`): one this build made, or an instant one made again on
  reading. A file can claim any output for a search; such a record is
  the cache a node shows, never the verdict a check compares with.
- **The log is replayed on reading** (`form.rs`, `replayed`): from the
  nodes as read, every entry taken back to the first, brought back to
  the last and taken back to the document's `at`, each swap checked to
  name its own node below `next` and to stand where the node it
  replaces stands (`placed`, which leaves out the record shown and a
  session's state, which runs and steps change outside the log), each
  state within the bound on nodes and with its inputs before it and of
  kinds that fit (`fits`). Undo and redo then reach no state the reader
  did not check; without it a file's log made undo panic or pass the
  bound on nodes.
- **`rebound` reaches the log's recipes too**, so undo and redo bring
  back no recipe outside the caller's bounds.
- **Two readers**: `wire::upgrade` reads a document from elsewhere as a
  claim (above); `Workspace::read_trusted` (named so in 0.9.0, with a
  `# Security` section, for what it trusts; `read_own`, its name in 0.8.0,
  stays as a deprecated wrapper until the API's part 2) reads one the
  program wrote and
  kept itself, a page's between two stateless calls, with the same
  checks of numbers, order, log, bounds and values but its runs and
  checks as written, this build's records trusted. Read through the
  claim reader on every call, a page's searches would turn `recorded`
  after each call and run again; a link or a file still comes in
  through the claim reader (the bindings' `workspace_open`).
- **`pack`** keeps the nodes asked for and what they are made from, no
  record and no log: what a link of the web page holds.
- **`compute` and `accept` are the run split in two**, for a front end
  that runs on a worker: `compute` reads the workspace and returns a
  `Computed` (its key's parts as text, the output or the refusal);
  `accept` puts it in only if the node's recipe on its inputs' values
  still asks for exactly that key, reading the output by its kind's
  reader first. A computed value from outside is never trusted.
- **The reference test** (`tests.rs`,
  `a_random_walk_keeps_current_nodes_fresh_and_undo_exact`): random edits,
  runs, undos and redos over a few seeds; after each step every node
  shown current equals its recipe run afresh on one thread, an undo
  restores exactly the views before the edit and a redo those after.
  A change to the model keeps it passing; a new kind of edit joins its
  moves.
