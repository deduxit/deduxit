---
paths:
  - "core/src/export/**"
  - "core/src/linear/proofs/style.rs"
  - "core/src/view.rs"
  - "core/tests/export.rs"
  - "core/tests/snapshots/**"
---

# deduxit core: the exports

Loaded, beside `core.md`, when a file of the exports, the rule labels
or the export snapshots is read or changed. The text tree is the derivation
view's (`core-derivations.md`).

## Export

`export/` writes sequents and derivations as LaTeX (ebproof trees, cmll and
amssymb symbols) and Typst (curryst trees), draws them and proof
structures as SVG documents, and writes derivations as Rocq proof scripts
for NanoYalla. What the code relies on:
- **The entry points**: `latex`, `typst` and `svg` write
  `sequent(&sequent, mode, &options, &limits)`, one-sided or in
  intuitionistic mode two-sided by its reading (`Error::NotIntuitionistic`
  without one), refused past `limits.derivation_bytes` before anything is
  laid out (`export::printed`: `PER_OCCURRENCE` bytes, 32 for LaTeX and
  Typst and 128 for SVG, plus the longest atom name, per occurrence;
  `Refusal::Output { what: "sequent" }`), since a JSON sequent of a few
  hundred bytes can unfold to millions of occurrences and SVG took 310
  bytes each (F5); and each target's one `write(&derivation, &options,
  out, stop)` takes
  anything `export::Drawable` (an enum: a linear derivation, finished or
  with open goals, the two-sided view of a classical one, `TwoSided`, or
  one of LK or LJ, by `From`), as a fragment or a
  standalone document by `Options::form`; `svg` draws under a `Style` (the font
  and its advances, labels, the open goal's shape, ids per formula,
  sizes, gaps, colours) and also `net(&structure, &style, &limits,
  stop)` (`Refusal::Output { what: "drawing" }` past
  `limits.derivation_bytes`, the stop asked as the criterion asks it);
  `rocq::write` writes the lemma `Options::lemma`, or a file that starts
  with `Options::prelude`, for a linear derivation NanoYalla's script,
  refusing an open goal, Mix, affine weakening and a compact derivation
  with `Unsupported`, and for one of LK or LJ the term over `Prop`;
  `png::from_svg` and `pdf::from_svg` render a drawing. Beside each
  `write`, `latex`, `typst`, `svg` and `rocq` have `to_string(derivation,
  &options) -> Result<String, Error>`, the `write` into a `String` with a
  stop that never fires (the author's answer to the usability review: a
  printer without a stop, bounded as `Proof::derivation()` is, since the
  text is linear in a derivation made within its limits); no per-type
  `ordinary` functions: one `Drawable` takes either.
- **The docs lead with the calls**: `export`'s module doc opens with a
  table of what a caller gets from each format and the call that gives
  it (`to_string` for a proof, `svg::net` for a net, `png::from_svg` and
  `pdf::from_svg` of the SVG text), and each format's module doc with a
  table of its own calls, `to_string` first, its example calling it. A
  new format or entry point joins both tables, with the feature it
  needs. Rocq's table and `Options::prelude`'s list of preludes are held
  to the module's `pub fn`s and `*_PRELUDE` constants by
  `the_docs_list_every_writer_and_prelude`.
- **`export::Styles` holds every format's options in one value** (the
  command's `--style` keys and `Settings::styles` address it): a field per
  format, and for a format the build lacks a private `Absent` that reads
  any value and writes nothing, so one settings file reads on every
  build and a misspelt format is still refused.
- **A new export option is a field, never a constant.** Every output
  has one plain-data options value with `Default`, `Clone`, `PartialEq`
  and serde behind `serialize` (`serde(default, deny_unknown_fields)`,
  so a JSON with some fields is the defaults with those changed and a
  misspelt field is an error): `TextOptions` (`proofs/fmt.rs`),
  `latex::Options`, `typst::Options`, `svg::Style`, `png::Options`,
  `pdf::Options`, `rocq::Options`, each `#[non_exhaustive]` with public
  fields, so a caller outside the crate makes one from `default()` and
  sets the fields that differ (a struct literal is refused, and a later
  field breaks nobody), in a binding or through a `#[must_use]`
  `with_*` per field, which every one of them, `export::Styles`,
  `Settings` and `svg::Font` have (a new field gets its builder; a
  non-exhaustive variant with fields gets a constructor, as
  `Advances::table`). The
  `Form` is a field of the three that have one. Presets are named
  values (`Style::dark()`, `Style::monospace()`, `Font::monospace()`).
  The defaults reproduce the output the snapshots pin, so a new field's
  default is today's behaviour.
- **One signature writes a derivation**: `latex::write`, `typst::write`,
  `svg::write`, `rocq::write` and `Derivation::write_text` take the
  derivation, the options, any `fmt::Write` and a stop closure, and
  answer an `Error` (`Refusal::Stopped { phase: Write }`, `WriteFailed`,
  `Unsupported` for Rocq,
  which refuses before it writes anything). The emitters make one
  inference in a buffer and hand it on (`notation::flush`, which asks
  the stop after each), so they hold one inference's text; the SVG tree
  keeps a few numbers per inference and lays a conclusion out again
  when it writes it (a laid-out run per inference was 50 bytes per
  character of sequent). A `String` takes the whole with a stop that
  never fires. The command writes the verdict and then the
  derivation into its output as it is made (`cli/src/io.rs`, `Output`).
  A derivation of LK or LJ (`ordinary::Derivation`) goes through the same
  `write` of every target, and has `ordinary::Derivation::write_text`
  (with `text_size` and `Display`) and `write_steps`; Rocq's `write` certifies it by the
  term of `ordinary/rocq/mod.rs` (`core-ordinary.md`).
- **Every emitter is generic over the crate-private trait
  `export::Drawn`** (`export/drawn.rs`), implemented by
  `proofs::Derivation` (in `proofs/style.rs`), `TwoSided`, `ordinary::Derivation` (in
  `ordinary/derivation.rs`), `rules::Drawing` (in `rules/draw.rs`) and
  `lambda::Drawing` (in `lambda/draw.rs`):
  the root, the premises, a rule as a number below `rules()` (`open()`
  the open goal's, `bare()` the one drawn as its sequent alone, a
  hypothesis of natural deduction: `\hypo{…}` in LaTeX, a bare
  conclusion in curryst, premises `-1` in the own Typst layout, whose
  script then draws no line, no dots and no dash, no line in SVG, no bar
  in the text tree), `markup(rule, labels)`, `times` (1 for LK/LJ), `label` (the markup and `RUN` for a run), the sequent as the
  text tree writes it (`write_sequent`) and in a `Notation`
  (`sequent(out, notation, id, aligned, marks)`), and the SVG's
  `positions` for `Style::ids`. The text tree, the steps of `<desc>`,
  `notation::walk` and the LaTeX, Typst (both layouts) and SVG trees are
  each one generic function; the public `write` takes `impl
  Into<Drawable>` and matches the enum into the generic function, since a
  public function cannot name a crate-private bound (a sealed public
  trait, as `Owner` is, would do as well; the enum needs no
  `#[expect(unnameable_types)]`). The match is written once,
  `export::write_drawable`, for the three targets of the crate-private
  trait `export::Target` (`latex::Latex`, `typst::Typst`, `svg::Svg`:
  the options, the lambda-term's spelling, the tree emitter and the
  Fitch writer); the text targets add `export::Text` (the notation,
  `formed`, the first-order model's table, the propositional one's
  head, row and tail), over which `text_sequent`, `text_structure`,
  `text_kripke_structure`, `text_countermodel`,
  `text_modal_countermodel` (both through `kripke_table`) and
  `PER_OCCURRENCE` are written once. The tree emitters stay per format: ebproof's postfix
  order, curryst's nesting and Typst's own layout differ. `svg::write`
  still shims its stop into `&mut dyn` before the dispatch, so each
  layout is compiled once per output type. A new kind of
  derivation implements `Drawn` and adds a variant of `Drawable` with its
  `From`, and an arm in `write_drawable`. The list is closed to other
  crates (0.9.0, P9: `Drawn` stays private): a derivation of another
  logic, an outside engine's, is drawn as a `rules::Derivation` in a
  rule file of its calculus, which the exports' docs say; the per-rule label tables (the text
  tree's `bars`, the SVG's laid-out labels) are indexed by `rule`, plus
  `rules()` for a run. The rule count, the open rule and the labels are
  methods of the value, not constants of the type, because a calculus
  given as data has its rules at run time; a table is built once per
  drawing, so the per-inference cost is unchanged.
- **Rule labels are one table per convention** (`proofs/style.rs`:
  `UPRIGHT`, `SUBSCRIPT`, indexed by `Named::index` in the order of
  `Named::ALL`), written in a markup
  that each target sets its own way (`parts`: symbols `⊗⅋&⊕⊸!?⊤⊥01`
  and the ordinary `∧∨→¬↔`; the `~` of a two-sided classical view's
  `~L`/`~R` is text, which each target escapes, so the markup a user's
  table writes reads as it did,
  `_x`/`_{xy}` subscripts, `*` a superscript star where the target sets
  one (the mark of a run), other text upright; `latex::label`,
  `typst::label`, `svg::label`, `view::plain` for text; the markup's
  parser, `view::parts`, and its marks are `crate::view`'s, crate-private). The upright
  table read as plain text is `Rule::name` exactly, and
  `Named::from_str(rule.name())` is the rule, for every named rule
  (`names_round_trip`, in `style.rs` and `rule.rs`): the interactive JSON
  depends on both. A new rule is a new entry in `Rule::ALL`, its named
  forms in `Named::ALL`, both tables, `name`, the test's `WRITTEN` and,
  for an ASCII spelling, `from_str`'s match: `from_str` reads every name
  `Named::name` gives through `KNOWN`, which is made from it.
  The labels of LK and LJ are `ordinary::Rule::markup(subscript)`
  (`Upright` the upright one, `Subscript` with `subscript`, `Off` none),
  read off one table of the two conventions (`ordinary::derivation::
  LABELS`, in the order of `ordinary::Rule::ALL`, which `rule as usize`
  indexes), both of which read as `Rule::name` in plain text
  (`labels_are_the_names`, F72). A new ordinary rule is an entry in
  `ALL`, `LABELS` and `name`.
- **A user's `Labels::Table` is keyed by a rule's name as text**
  (`BTreeMap<String, String>`, 0.9.0; it was keyed by `Named`, so only
  linear drawings took it): each `Drawn::markup` looks up the name its
  own steps write (`Labels::given`): `Named::name`, then the last key in
  the table's order that `Named::spelled` reads as the rule (`Labels::linear`) (an ASCII
  spelling, `-oL`, which the old keys took; of `par` and `|` the last,
  as the map keyed by `Named` kept, and the name sorts after every
  spelling, so a linear drawing and a stored table read as before); `ordinary::Rule::name`; the typing rules' `NAMES` column;
  a rule file's rule name, a discharging rule's label being the
  user's label and then its marks (`Drawing::named`: the rule and where
  the marks start). `Drawn::markup` answers a `Cow` for that reason
  alone. The classical two-sided view (`TwoSided`) takes a table by
  `ClassicalRule::name` and the linear spellings of the names it shares
  (`Labels::linear`, which the linear rules' lookup is too; its open
  goal stays unlabelled): a user who labels `⊗L` means it there as well
  (the planning session's decision for 87g3, 2026-12-01; it left the
  table out until then). A key no rule has is kept and unused: a rule file's names
  are known only when it is read, so the reader cannot refuse one, and
  a refusal at the drawing would refuse a settings file whose table
  serves several suites. The JSON form is unchanged, `{"table":
  {RULE: LABEL}}`; `every_label`'s snapshots pin the linear drawings,
  and `a_label_table_reaches_*` (`core/tests/export.rs`) one per suite.
- **One table per target, one printer** (F82): `crate::notation`
  (always compiled) has `Notation`, the symbol table (connectives,
  units, the dual's marks before and after a name, turnstile, the
  alignment mark, the atom writer `Atoms`, and
  `ordinary`, the `ordinary::Symbols` of `¬ ∧ ∨ → ↔ ⊤ ⊥`: LaTeX's
  `\lnot ` keeps its space, since `¬` is written straight before its
  operand; Typst and SVG take `Symbols::UNICODE`), and its walks over
  any `fmt::Write`: `term`, `ill`, `one_sided`, `sequent`, `reading` and
  `ordinary` (a sequent of LK or LJ two-sided over `Formulas::write`,
  lined up at the turnstile as a two-sided linear sequent is). `TEXT` is
  the table of every `Display` (`Sequent`, `Formula`, `Reading`,
  `IllFormula`, the ordinary sequent) and of the text tree, `~a` for a
  negated atom, so the exports and the text cannot drift; a new
  connective is an arm of these walks and a spelling per table. A new
  target is a new table. `Notation::sequent`
  with `marks` puts `\u{2}`/`\u{3}` around every formula, which the SVG
  layout turns into a group per formula (`Style::ids`: `i<n>-<p>` for
  position `p` of inference `n`'s sequent, the position being the one
  `Interactive::apply` takes, in the drawn order hypotheses first; in a
  derivation of LK or LJ the hypotheses are `0..left.len()` and the
  formulas right of `⊢` follow, which is also the drawn order).
- **The walk keeps its own stack** (`notation::walk`, enter and exit
  events): exits are ebproof's postfix order, enter/exit brackets
  curryst's nesting. Nothing in the emitters recurses over the tree, so
  the output is linear in the inferences (each prints its whole sequent)
  and never as wide as the tree, unlike the text renderer. The formula
  printers do not recurse either: they are loops over `notation::Stops`,
  as `Display` is.
- **An open goal's shape is `OpenGoal`**: by default its sequent under
  vertical dots with no inference line (`\hypo{\vdots}` then
  `\infer[no rule]1{…}`; a curryst leaf that is a centred `grid` of
  `dots.v` over the sequent), bare in the text tree; `Bare`, `Mark` (a
  leaf rule labelled with the mark) and `Dashed` (ebproof's `dashed`
  style; in Typst a `grid.hline` over a grid of one column, since
  curryst 0.6.0 has one stroke per tree; a dash array in SVG; `╌` in
  text). Neither package has a per-inference dotted bar.
- **Typst symbols are Unicode characters, not names**: Typst 0.15
  removed `times.circle` and `plus.circle`, so names break across
  versions and characters do not. `&` is `class("binary", \&)`, `?` is
  `class("normal", ?)` (Typst spaces punctuation), letters in labels are
  `upright(L)` (a string in math keeps the space before it). Only the
  two-sided LaTeX tree aligns turnstiles (`&\vdash`); a one-sided
  sequent would align at its left edge, so it stays centred.
- **Limits of the packages, not of the emitters**: Typst 0.15.1 refuses
  a curryst 0.6.0 tree ("maximum show rule depth exceeded": curryst nests
  several layout elements per level) ten inferences high with a binary
  rule on the branch (nine compiles, measured on chains of `⊗` with a
  leaf on either side and on full binary trees), while chains of
  one-premise rules compile at thirteen; `typst::CURRYST_HEIGHT` is 9
  for that reason, and moves with the two versions. ebproof compiled a
  120-high tree; TeX fails with "Arithmetic overflow" on a sequent line
  wider than its largest dimension (about 5.7 m), which no layout fixes.
  Typst 0.15.1 refuses a formula nested 255 brackets deep ("maximum
  parsing depth exceeded": a chain of 256 atoms under `⅋`, every binary
  subformula being bracketed; 255 atoms compile), in either layout.
- **deduxit's own Typst layout** (`typst::Layout`, `Auto` by default:
  curryst up to `CURRYST_HEIGHT`, the own layout above; `LAYOUT`): the
  output lists the inferences in preorder as `(premises, label,
  conclusion)` (`none` premises for an open goal, drawn as `open` says)
  and then a fixed script in a `#context` block that measures every
  sequent and label, lays the tree out as `svg/tree.rs` does (widths
  bottom-up over the reversed preorder with a stack, positions top-down),
  and places every piece in one `box` with `place`. Nothing is nested
  per level, which is what makes any height compile (41 in the `high`
  snapshot). Rows share a baseline: a sequent's ascent is its measured
  height less its depth, and the depth is what a strut of `3em` placed
  before it adds to the height. Typst code joins the value of every
  expression statement into the output, so a `pop()` whose value is not
  wanted is `let _ = …pop()`, and a closure cannot change a captured
  variable (loops instead of `map`). The spacing fields (`premise_gap`,
  `label_gap`, `band`, `stroke`) are `typst::Length`s, a number and a
  unit checked when made or read (`InvalidOption`, key `typst`), so an
  option's value never reaches the output as other code (F38); `import`
  and `page` stay code by design, written verbatim. The defaults are
  curryst's.
- **Snapshots**: `core/tests/export.rs` pins standalone documents in
  `core/tests/snapshots/` (`BLESS=1` rewrites them; `ordinary.*` is an
  LJ derivation read back through the public API); the flake's `export`
  check compiles every file there, by a glob, plus two CLI outputs with pdfLaTeX
  and Typst, which is what catches output that matches its snapshot but
  does not compile. The crane source keeps that directory
  (`modules/workspace.nix`), since `commonCargoSources` alone drops it.
  `typst::CURRYST` and the nixpkgs curryst in `modules/export.nix` move
  together.
- **No font in LaTeX and Typst, a math font in SVG.** The LaTeX and Typst
  output never chooses a font, standalone or not: it is pasted into a
  document and takes that document's fonts. Only SVG names one
  (`svg::Font`, Euler Math by default). The export check runs Typst with
  `--ignore-system-fonts` (its embedded fonts serve) and resvg with
  `--skip-system-fonts` and one math font alone (Euler Math for the
  snapshots, each `--font` for the command's drawings in it, its own
  TeX Live directory), and fails on any output, so a font resvg cannot
  find, or a glyph it lacks (usvg's fallback warns), fails instead of
  falling back silently.
- **Five math fonts** (`svg::MathFont`: Euler Math 0.75, STIX Two Math
  2.12, Garamond-Math 2022-01-03, Asana Math 0.962, all OFL 1.1, and New
  Computer Modern Math 7.1.1 in its Book weight, the package's default,
  under the GUST Font License; all 1000 units per em), each setting every
  character of the table but some sub- and superscripts of names (`⅋`
  included: Latin Modern Math, Libertinus
  Math, the TeX Gyre fonts and Fira Math lack it, Fira Math `⊸ ⊢ ⊥ ⊤ ⋮`
  too). New Computer Modern came by the author's request: the GUST Font
  License is the LPPL 1.3c, whose clause 2 makes distributing one file of
  the package a modification, so `NewCMMath-Book-LICENSE.txt` meets
  clause 6 (the file unchanged, no support implied, where the complete
  Work is) before the GUST and LPPL texts, which must stay verbatim (no
  whitespace stripped). Its family name is `NewComputerModernMath`, which
  its Regular weight shares: give a renderer the Book file alone (the
  export check copies it apart). XITS Math is STIX's predecessor in the
  same design.
  `svg::Font` reads in JSON as a font's name (`"stix-two"`, a hand-written
  `Deserialize`: a string is a `MathFont`, a map the fields) and always
  writes the fields; `MathFont::font` is the preset, whose `family` is
  the file's family name then `serif` (Euler's keeps Neo Euler).
- **The tables are the files'**: `font.rs`'s `CHARACTERS` are the
  sorted characters and `ADVANCES` one table per `MathFont` (the order
  of `MathFont::ALL`, `column`) in their order, each the font's `hmtx`
  advance of the character (read with fontTools, `getBestCmap` and
  `hmtx`, Euler's unchanged). The characters are kept apart from the
  advances because rows of a character and four advances made the
  binary search walk wider entries: the `render-svg` journey counted
  2.1 % more, 0.4 % with the split; `every_table_is_its_font_s`
  reads each file in `cli/fonts/` with skrifa (a dev-dependency, the
  version krilla already locks) and fails on a missing glyph or an
  advance that differs, so a new font or a new character of a printer
  gets its column or row from the file, never by hand. A character
  outside the table takes `FALLBACK` (650) in every font; a viewer
  sets it in whatever font has it and `textLength` keeps the layout,
  and usvg sets it in another loaded font that has it (a warning) or
  draws the font's `.notdef`.
- **The sub- and superscripts of names are in the table** (fixup-49:
  `¹²³`, those of U+2070 to U+209F that `name::continues_identifier`
  takes, and `ᵢ`, `ⱼ`, which the web page writes for `_i`, `_j`): at
  650 each the line was too long and the viewer spread its letters
  (`p ₁`). Euler Math has none of them and the others some (STIX Two
  Math the digits and `ⁱ ⁿ`, Asana Math those and `ₐ` to `ₔ`, Garamond
  and New Computer Modern `¹²³`, Garamond `ⱼ`); where a font lacks one,
  its entry is the advance Chromium measures for `serif` (Times New
  Roman's metrics, Liberation Serif on Linux; the system's fallback
  for what Liberation lacks, Noto Sans here), the test's `SERIF`, which
  `every_table_is_its_font_s` takes in place of the file for exactly
  those. Measured in the built-in browser on 2026-12-02: a drawing with
  scripts is within 5 thousandths of an em of its natural length in
  every font, as one without them. The four that Unicode 17 added
  (U+208F, U+209D to U+209F) keep the fallback: no serif font sets
  them. No drawing of a name sets them since fixup-50 (the next
  bullet): the rows serve a caller's text laid out by the table (a rule
  file's upright symbol), and a viewer's `<title>`.
- **A name's scripts are each target's own** (`export/scripts.rs`, one
  split for every target): `pieces` cuts a name into its base and each
  maximal run of sub- or superscripts, the first character base
  whatever it is (`ⁿx₀` is the base `ⁿx`), `script` maps a character to
  its place and ASCII digit or letter (`¹²³`, the block's digits and
  letters but `ₔ`, which has no ASCII form, and `ᵢ ᵣ ᵤ ᵥ ⱼ`). LaTeX
  writes `p_{12}`, Typst `p_(12)` (`scripts::write`, cold, one loop over
  a target's `Marks`, from the name's start or from its first script).
  **The test for a script costs nothing measurable only inside the
  writer's own pass**: `is_ascii` before it cost `render-latex` 4 % and
  `render-typst` 6 % (about 19 instructions a name), a per-character
  test in a `chars()` loop as much (the journey writes some 130 000
  name characters). So LaTeX's `atom` reads bytes and copies runs of
  letters and digits whole, `escape` for the rest (8.6 % fewer than
  before: a call per character was most of it), and Typst's pushes each
  ASCII byte as it did each character (a run copied whole is a `memcpy`
  call per name, +3.7 %); both test `scripts::starts` only at a byte
  outside ASCII. `base` writes a piece the split hands back, as `atom`
  did before scripts. SVG's `italic` takes `is_ascii` first
  (`render-svg` moved under 1 %). A script whose kind the base already
  carries, and the end of a name that ends raised, write a base of
  nothing (`{}`, `""`), since `A^{2}^\bot` is a double superscript
  pdfLaTeX refuses and Typst draws `x_(1)^(2)_(3)` with its brackets;
  Typst puts a space between two characters of a script but two digits
  (`x_(i j)`: `ij` is an unknown variable; the space adds no width, and
  `a1` would be one too). SVG writes the run between `SUBSCRIPT` or
  `SUPERSCRIPT` marks, its letters math italic, which `lay` sets at
  `SCRIPT` size lowered or raised; so the default PNG and PDF set `p₁₂`
  in Euler Math (fixup-49 found `p□`). The net estimates count a script
  as two more pieces, as a raised `⊥` (`scripts::scripts`). The text,
  `PLAIN` and the `<title>` keep the Unicode. Snapshots `scripts.*`
  (`A²`'s dual, `x₁²₃`, `xᵢⱼ`, `foo₁bar`) and `net-scripts.svg`, which
  the `export` check compiles and renders with Euler Math alone.
- **Rocq reads a name's subscripts** (Rocq 9.1.1, tested 2026-12-02 one
  identifier at a time): `₀`–`₉`, `ₐ`–`ₜ` with `ₔ`, `ᵢ ᵣ ᵤ ᵥ ⱼ` and
  `ⁱ ⁿ` go on an identifier, and a name may start with a letter among
  them; the superscript digits `¹²³⁰⁴`–`⁹` are "Undefined token". So
  `rocq::identifier` keeps the first set as written (`p₁₂`), a name's
  first character too, but `ₔ`, which the split does not take (`script`
  is `None`: no ASCII letter) and which is escaped though Rocq reads it,
  and escapes the digits as any other character outside ASCII (`A²` is
  `A_b2_`). The split leaves a script that starts a name (`ⁿx₀`, `ᵢ`) and
  `ₔ` in the base as written, so LaTeX writes them raw (pdfLaTeX refuses
  them) and SVG sets them in the font, which may lack them (Euler Math
  does): neither the page nor the parser's users write them.
  deduxit's kernel writes atoms as strings, which take any UTF-8: its
  certificates are unchanged.
- **The vertical metrics stay Euler Math's for every font** (`HEIGHT`,
  `DEPTH`, `AXIS`, `SCRIPT`, `RAISE`, `LOWER`), measured against each
  file on 2026-10-22: the raised `⊥` reaches 875 (STIX), 752
  (Garamond), 805 (Asana), 879 (New Computer Modern) under `HEIGHT` 890;
  every comma is within `DEPTH` 210; the axis is 258, 250, 271 and 250
  against 250 (a fifth of a pixel at 16 px); the deepest descender of the
  table but the scripts of names is 235, 290, 286 and 250 (Euler's own `q` 243), inside `DEPTH` plus the margin (300).
  The sub- and superscripts (2026-12-02): every top under `HEIGHT`
  (STIX's `ⁱ` 803, Noto Serif's `²` 825, FreeSerif's `⁵` 858), the
  lowest subscripts STIX's `₆` 238, Asana's `ₐ` 277, Liberation's `₈`
  208 and Noto Serif's `ₚ` 240, as low as the descenders, so
  `Advances::depth` keeps its values (STIX's 235 against `₆`'s 238).
  Making them a font's would change Euler's output. One place takes a
  font's own depth: a net starts a premise edge under a written formula
  at `Advances::depth` (the deepest descender of the table but the
  scripts of names: 235, 290, 286, 250), not `DEPTH`, so that no edge runs into a `g`; Euler Math and
  a caller's font take `DEPTH`. Both drawings do, the compact one's
  literals included (`net_edges_clear_the_font_s_descenders` checks
  both): its edges once began a tenth of an em below the baseline,
  inside every font's descenders.
- **SVG** (`export/svg/`): a third table (`NOTATION`, with the atom
  letters as mathematical italic codepoints, which a math font sets as
  math italic, and `\u{1}` standing for the raised `⊥`; `PLAIN` for the
  `<title>`), and layouts of its own: `tree.rs` (a post-order pass over
  `walk`'s exits for box widths, a pre-order pass over its enters for
  positions; uniform rows of `line_height`), `net.rs` (literals in id
  order, which is left to right; connectives by height; links as
  half-ellipses whose height is proportional to their width up to
  `Style::link_cap` and to its square root beyond, so nested links never
  cross: `net::height` says why; the two drawings below). Widths are integer thousandths of an em from
  `font.rs`'s advance table of Euler Math 0.75 (a fixed fallback outside
  it); all coordinates are integers, so the output is byte-stable. The
  ordinary connectives `¬ ∧ ∨ → ↔` are in the table from the font's
  `hmtx` (`ttx -t cmap -t hmtx` of `cli/fonts/Euler-Math.otf`, which
  also gives `⊗` 668 as the table has it); a character added to a printer
  gets its advance the same way, or takes the fallback of 650.
- **A derivation in a calculus given as data** (`rules::Drawing`,
  `Drawable::Rules`, feature `serialize`): `Drawing::new(&calculus,
  &derivation, &limits)` unfolds the derivation from its last node into
  a tree (a node that is the premise of several is drawn once for each)
  and refuses past `limits.derivation_bytes` by an estimate counted as
  it unfolds (`INFERENCE` and `MEMBER` bytes), so a derivation whose
  sharing would unfold exponentially is refused, not drawn. Its rules
  are the derivation's rule names in their order, then a hypothesis
  (no label: it is `bare()`), then each rule that discharges with the
  marks of the scopes it discharges (`→I` with `view::RAISED` before a
  `{3}` group, `Part::Sup`, set as a superscript in every target: LaTeX
  `^{…}`, Typst `^(…)`, SVG between `svg::SUPERSCRIPT`'s marks, text in
  superscript digits), then the open goal; a premise in the node's
  scope or one around it is cited, and only one in a scope inside those
  is discharged (`fitch::Climb::inside`, counted against `limits.work`):
  counting every premise in another scope as discharged marked `∧I`
  with a `→I`'s number and bracketed assumptions (the review of 62c,
  `only_a_discharge_is_marked`); the marks number the
  discharged scopes in the drawing's order, from the leaves up, so a
  rule's label variant is a rule of its own and the per-rule tables
  need nothing per inference; a hypothesis of a discharged scope is
  written `[A]` and its mark raised (`Atoms::superscript`), an
  assumption bare. A name's subscript digits are lowered
  (`∧L₁` as `∧L_1`), and its `_` and `*` are kept as text by
  `view::LITERAL` (U+0007 before a character makes `parts` read it as
  text): unescaped, `_|_E` wrote a double subscript that pdfLaTeX and
  Typst refuse and an SVG element with two `font-size` attributes (the
  review of 61b). Sequents are the rule file's print forms through
  `rules::print::Spelling`: a connective whose symbol a notation knows
  (the linear and ordinary symbols, `⊢`) takes that notation's
  spelling, any other symbol is set upright (`Atoms::upright`: LaTeX
  `\mathrm{…}` escaped, Typst `upright("…") `, SVG as is), atoms as the
  notation's atoms; each sequent is cut at `Shown::LIMIT` characters
  whole pieces at a time (`Bounded::whole`: an atom or a symbol is one
  piece), since a term is a DAG, and a cut sequent still closes every
  bracket and member mark it opened (a bracket's closer is pushed only
  once its opener was written): cut in the middle, `\mathit{ab\dots`
  and `italic("abc dots` did not compile (the review of 61b). A rule
  file's names, symbols and marks hold no control character
  (`core-rules.md`), since the SVG layout takes U+0001 to U+0005 as its
  own marks: a symbol U+0002 panicked the drawing.
  pdfLaTeX sets only the characters `escape` spells: a rule file whose
  symbol is another non-ASCII character needs LuaLaTeX or XeLaTeX.
  Rocq refuses it (`Unsupported::Calculus`) and the lambda-term too
  (`NoTerm::Calculus`). Snapshots `rules.*` (LJ), `rules-tableau.*`
  (the tableau's signs set upright) and `natural.*` (NJ's `∨E` and `→I`
  with their marks), which the `export` check compiles.
- **A typing derivation** (`lambda::Drawing`, `Drawable::Lambda`, no
  feature of its own): `Drawing::new(&term, &options, &limits, stop)`
  checks the term and unfolds its DAG from the root, a shared subterm
  drawn once per place, one inference per node, premises in the order
  the term writes them (`draw::premises`). Its rules are a fixed table
  of natural deduction's names (`LABELS`, `NAMES`, one column for the
  linear calculi and one for the simple; `Rule::of` per kind of node),
  so `markup` looks a `Labels::Table` up by `NAMES` and `open()` and
  `bare()` are `None`. A judgement is written by the term printer
  (`lambda::print::write_judgement_at`, the spelling chosen from the
  `Notation`'s `Atoms`: `Plain` Unicode, `Latex`, `Typst`, `Italic` the
  SVG's), with `Framing`'s marks around each declaration and the typed
  term (so `positions` is the context's length plus one) and the
  alignment before the turnstile. Contexts: the simple calculus passes
  the whole context and adds the binders; the linear ones split it by
  the premises' free variables (`split`: a variable in the group of the
  first premise that uses it, else the last group; a pair's components
  and a case's branches one group; a `promote`'s body only its own
  variables), which in the linear calculus is exactly each premise's
  free variables, since `check` holds every use to one. The estimate
  (`INFERENCE` per inference and `PER_BYTE` per byte of the Unicode
  judgement, from `print::lengths`) is checked once over the DAG's
  reachable nodes before the free variables are made (their sizes are
  below the texts), then as the tree unfolds, each judgement writing its
  whole subterm and context, so the text is quadratic in the term's
  depth; `Refusal::Output { what: "typing derivation" }`. The exports'
  `lambda` option writes nothing under it (`judgement` answers `None`:
  the root is the term's judgement); Rocq refuses it
  (`Unsupported::Typing`). Snapshots `typing.*` (the simple calculus,
  `→`, `∨`) and `typing-linear.*` (a `let`, `⊗`, `!`, the split).
- **A Fitch proof** (`rules::Fitch`, `Drawable::Fitch`, feature
  `serialize`; `core-rules.md` has the order of its lines): written by
  each target's own function, not through `Drawn`, since it is a list.
  LaTeX for the package `fitch` 1.0 (Selinger's, maintained by the Open
  Logic Project; TeX Live's `fitch`, which needs `kvoptions`): `$\begin{nd}`
  in math mode, `\open`/`\close` per subproof, `\hypo{n}{…}` and
  `\have{n}{…}` with the line's number as its label, `\by{$RULE$}{2-4,
  5}` (the package reads `-` as a range and `,` as a list and renders
  `RULE, 2–4, 5`), the options' notes upright. Typst for fitchcraft
  `typst::FITCHCRAFT` (1.0.1, chosen over derive-it, which draws no bar
  under an assumption): `#proof((open, $A$, assume, ($B$, [$RULE$
  2–4]), close, …))`; the package numbers the visible lines in order, as
  the citations do, and a standalone document imports it, not the
  options' `import` (curryst's). Every writer reads each line's flags
  (`Line::opens`, `closes`, `closes_hypotheses`), never all the blocks
  per line, which was quadratic (the review of 62c: 100 000 sibling
  subproofs took 14 to 18 s). SVG (`svg/fitch.rs`): numbers
  right-aligned at the label size, a vertical line per block from the
  top of its first row to the bottom of its last (`premise_gap / 2`
  apart), a short bar under a block's last hypothesis as wide as its
  widest hypothesis, the justifications in a column a `premise_gap`
  right of the widest formula, ids `l<n>` on each line's formula, and a
  `<desc>` that reads each line as a sentence (a hypothesis is called one
  only when it is: a subproof may open with a rule's or an open line) ("Line 6, b ∨ a: by ∨E
  from line 1, the subproof of lines 2 to 3 …"). The `export` check
  compiles `fitch.*`; `modules/export.nix` adds `fitch`, `kvoptions` and
  the fitchcraft that `FITCHCRAFT` names, read from the source as
  curryst's is.
- **No drawing is held twice** (F5): `document` takes a closure that
  writes the body into the document itself; the sequent's line is laid
  out twice by `lay` (its width for the head, then each piece written as
  it comes, `write_piece`), so no list of pieces is held; the net's
  groups are written from their five strings into the document. A
  sequent of 2.1 million occurrences peaked at 650 MB for 205 MB
  written, when the pieces, a body and the document's copy were held.
- **A line's text is laid out in one buffer** (`lay`): `emit` gets a
  borrowed `Piece` whose text the next piece reuses, so a caller that
  keeps pieces copies them (`run`), one that wants the width passes
  `|_| {}`, and the tree's second pass reuses one `Run` for every
  conclusion (`run_into`); `Escaping` writes the text between escaped
  characters as it is, `replacement` being `escape`'s one table. When
  every piece was a fresh `String` and the tree laid each conclusion out
  through `run` for its width, `render-svg` made 49 819 heap blocks; it
  makes 4 687.
- **A style's numbers have maxima** (`Style::check`, which `svg::write`,
  `sequent` and `net` call before anything is drawn, `InvalidOption`
  naming the key): lengths `MOST_LENGTH` (a thousand ems), `label_size`
  and every advance `MOST_SIZE` (ten ems), `font_size`
  `MOST_FONT_SIZE`. Under them a coordinate grows by at most a million
  thousandths per element, so `i64` holds every drawing the memory
  holds; the products with a size (`run`'s `scale`, `head`'s pixels)
  are taken in `i128`, and `decimal` writes a negative number with one
  sign. A style of huge numbers overflowed in debug and wrote
  `width="-96823495355.-824"` in release (F4). A new number of the
  style gets its maximum in `check`. `scale` multiplies in `i64` and
  goes to `i128` only when the product passes it: the division of an
  `i128` is a call, a sixth of the SVG journey's growth when every
  width took it.
- **An atom writer is a variant of `notation::Atoms`**, a
  closed set matched in one generic `write`, never a function pointer:
  through `&mut dyn Write` every character of a name was a virtual
  call, and the Typst journey counted 24 % more than with the writer
  compiled for its `String`. A new target's writer is a variant there,
  behind its feature, and a generic function in its module.
- **`escape` is the one place text enters a drawing**: it writes what
  XML 1.0 cannot carry (a control character but tab, line feed and
  carriage return, U+FFFE, U+FFFF) as `�`, whatever string a style or
  a label table holds (F39: a control character made the `<desc>`
  invalid XML, so PNG and PDF failed on a proved sequent). Atom names
  need nothing of their own: they are identifiers, which hold no
  control character, so none can pose as the layout's markers
  (`\u{1}` to `\u{5}`).
- **PNG and PDF render the SVG** (`export/png.rs` with resvg and the
  png encoder, `export/pdf.rs` with krilla and krilla-svg, features
  `png` and `pdf`, `export::parse` and `export::texts` shared):
  `from_svg(svg, fonts, &options)` takes the SVG text any drawing gives
  and the data of font files, and nothing else, so the bytes are a
  function of the arguments. What keeps them so: resvg without its
  default features (no `system-fonts`, no `memmap-fonts`: fontdb is
  built without file access), krilla's document id is a hash of the
  bytes, and **the crate reads no clock**: a PDF's date is
  `pdf::Options::date`, and without one `from_svg` answers
  `Error::NoDate` (every PDF/A part requires a date; the command
  takes `SOURCE_DATE_EPOCH` or the clock, `pdf::Date::from_unix`).
  Calling `load_system_fonts`, or turning those resvg features on, ends
  it. A text whose font is missing is dropped by usvg without an error,
  which is why the fonts are an argument and the command embeds the five
  math fonts (`cli/fonts/`, each with its licence, `show::FONTS`), giving a
  render Euler Math and the one whose family the style names, so the
  default render loads what it always did. `Costs::base` (32 MiB)
  covers the font data, at most two files of 0.4 and 0.8 MB. krilla-svg switches krilla's
  default features on, so none can be turned off there.
- **The PDF is always PDF/A** (the author's decision): PDF/A-4 (PDF 2.0)
  by default, PDF/A-2u (PDF 1.7) with `compatible`, PDF/A-2a with
  PDF/UA-1 (PDF 1.7) with `accessible`, whatever `compatible` says,
  until krilla has PDF/UA-2; then `accessible` alone moves to PDF/A-4
  with PDF/UA-2 and no caller changes. krilla validates on `finish`, the
  `export` check validates with veraPDF. The accessible document is
  tagged by hand around `draw_svg`, which tags nothing: one `Figure`
  whose alternative text is the drawing's `<desc>`, a one-entry outline
  (PDF/UA-1 in krilla requires one), the title and language in the
  metadata. Facts behind the default (2026-10): Typst 0.15 refuses a
  PDF 2.0 image without `--pdf-standard 2.0` (it takes the SVG), pdfTeX
  and LuaTeX warn about the version, Chromium shows no title from an
  XMP-only file, and the UK National Archives, KOST-CECO, ETH Library,
  the USPTO and the Bundesarchiv (without consultation) do not list
  PDF/A-4: that is what `compatible` is for.
- **A drawing is accessible SVG**: `role="img"` on the root, `<title>`
  its accessible name, and with `Style::description` a `<desc>` that
  reads it in order (numbered inferences, premises first, as
  `Derivation::write_steps` lists them, but each sequent in `PLAIN`, the
  title's notation: a negated atom `A⊥`, never the text tree's `~A`, so a
  screen reader hears one spelling; `proofs::fmt::write_steps` takes the
  sequent's writer for that; a net's in sentences, below), which the PNG carries as its
  `Description` and the accessible PDF as its figure's alternative
  text. No ids on the two, so that inlining several drawings in one
  page cannot collide (SVG-AAM takes them from the elements).
- **A net's description is short sentences** (`net::describe`,
  `mell::describe`, the helpers `net_conclusion`, `net_formula`,
  `net_link`, `net_verdict` in `svg/mod.rs`), one per line: `It
  concludes ⊢ Γ.`, a sentence per cut link and per axiom link (`An axiom
  link joins formula 1, A⊥, and formula 5, A.`, by the smaller end),
  per box by its `!` vertex, the drawing's `b<k>` (`Box 6 holds formula
  7, …, the premise of formula 6, …`), per `?` vertex its copies or the
  link its weakening hangs on, then the verdict (`It is a proof net: the
  correctness criterion holds.`; the web client's tests look for `proof
  net` in it). A formula is named by its vertex, the text form's number
  (in MLL the occurrence of the drawing's `o<n>`), and written in
  `PLAIN`. The verdict stated is always `is_correct`'s, as the text form
  stated it: under the reading the drawn one is `is_essential`'s, which
  does not test planarity, so a cyclic structure with crossing links
  would read as a planar net (`crossing_links_are_described_as_no_net`).
  The drawing's estimate leaves the description out and refuses before
  the criterion runs (`is_essential` is quadratic: an implication's
  search per implication); `described_bytes` counts the description
  after it, against what the bound leaves (`within`,
  `described_within`). A non-net's reason is `describe`'s, which writes
  `~A` in the text notation: `Described` has no notation of its own.
- **The PNG declares itself**: sRGB, a density of 96 dpi times the
  scale (so a viewer shows it at the drawing's size), `Title` and
  `Description` as iTXt. Its pixel bound (`png::Options::pixels`) is
  compared before the parse with the `width`/`height` the root declares
  (`declared_size`, plain or `px` numbers, rounded up as usvg does) and
  again after it, for a size the text did not give.
- **A render is bounded before usvg parses anything**
  (`from_svg(svg, fonts, &options, &limits)` within `limits.memory_bytes`,
  default 1 GiB, one bound under one name, F63; `Refusal::Memory { phase:
  Render }`,
  and `Refusal::Pixels` past the pixel bound): usvg sets
  every glyph as a path and strokes every arc to bound it inside one
  call, so nothing can be compared or polled once it runs. The estimate
  is `Measure::of` (bytes, elements, glyphs outside `<title>`/`<desc>`,
  and each arc's time by `arc_micros`, all read off the text in one
  pass) times a `Costs` per output (`PNG`, `PDF`, `PDF_OUTLINES`; the
  PNG adds its pixels and strokes arcs twice). Every coefficient is the
  larger of the memory and the time measured per unit, time counted at
  `BYTES_PER_MICROSECOND` (128 MiB/s), a quarter more: so the bound
  bounds memory and time at once, 1 GiB being at most 8 s of render on a
  slow core (measured on core 6 of the author's desktop; the measured
  peaks and times are 1.3 to 9 times below the estimate). The doc
  comments on `Costs` and `arc_micros` say what was measured; a new
  renderer version or an output with other elements is measured again
  the same way (peak RSS with `/usr/bin/time -v`, one core, capped).
  **Only what the drawings have is rendered**: `Measure::of` refuses
  (`Error::NotSvg`) an element outside `ELEMENTS` (`svg`, `title`,
  `desc`, `g`, `text`, `path`, `rect`, `circle`), any `href` and a
  document type, since `from_svg` takes any text and the estimate
  knows the cost of those alone (F37: six levels of `<use>` in 1 287
  bytes took 227 MB and 4.3 s under 64 MiB; entities expand likewise);
  `arcs` reads a `d` in either quote, and a tag ends at its first `>`
  outside a quoted value (`tag_end`: `<desc class=">"/>` hid the
  `<use>` after it), a `<title>` or `<desc>` at its end tag with any
  white space before the `>` (`through_end_tag`: `</desc >` did too). A new element of the SVG writer
  joins `ELEMENTS` with its cost measured.
- **usvg's cost of an arc is a precision fault, not its size**: it
  computes in `f32`, and an arc starting millions of units out (a net
  wider than a few thousand literals) is stroked in many pieces, up to
  35 ms each (50 to 200 million units), against microseconds near the
  origin; past a billion units it is cheap again. `arc_micros` is a line
  in the start's distance capped at 35 ms plus 1.4 ms for a wide arc. A
  link drawn in coordinates of its own (a `translate` on each arc) would
  avoid the fault; the drawing does not do it yet.
- **A net is drawn with its formulas by default** (`Style::net`,
  `NetDrawing::Formulas`; `Compact` the other value, `--style
  svg.net=compact`): every occurrence is its formula's text (`o<n>` on
  it), a connective's text placed with its own main connective under
  its link's joint, and each premise's subtree as far to its side of
  the joint as the premise stands in the text (half the connective, a
  space, and a bracket when the premise is binary). So a one-sided
  net's every subformula is exactly where it is in its conclusion's
  text, and since the subtrees of a link's two premises lie on either
  side of its joint and a layer is below all of its subtree, no edge
  crosses a formula, a long edge up to a literal included: that is the
  invariant the separation keeps, and a change of it (a gap that is not
  at least the text's) can put an edge through a formula, which no test
  but looking at the rendering catches. Rows are `line_height +
  node_radius + HEIGHT + DEPTH` apart; the joint is `1.5 · node_radius`
  above its text's top and the edges stop `node_radius` from it (the
  `⅋` glyph at `label_size` nearly fills that). A literal that is a
  conclusion stands on the bottom row and its link's path runs down to
  it (`M… V top A… V…`), so the conclusions are all at the bottom in
  the roots' order with no id written twice. Compact keeps the packing
  `literal_gap` apart and each circle halfway between its premises'
  anchors, and spaces the conclusions by their texts, written under the
  edges hanging from the bottom layer (no id on a compound
  conclusion's text: its circle has `o<n>`). The order at the bottom is
  the structure's, one-sided: in the Lambek calculus its hypotheses
  come reversed against the two-sided sequent, as the planar layout
  needs.
- **Cut links and the steps of an elimination** (`svg::net_step`,
  `svg::mell_net_step`, and `net`/`mell_net` for a net with cut links):
  a cut link is a bar `2·node_radius` under its two formulas, joined to
  them from below (Girard's drawing), id `c<x>-<y>` with its end in a cut
  formula's tree first, the order `nets::cut::Step::cut` names it in.
  Outside every box the two ends stand at the bottom after the
  conclusions, side by side (the MLL drawer's `tops`, its dead
  occurrences, those of a cut formula above every cut link, skipped);
  inside a box they are layout children of the box after its premise and
  boxed copies (keys `n + 2i`), on their own rows, which the box's `!`
  stands a row below. The drawing grows by the bar's room only when a
  cut link stands at the bottom. A step's marks (`Marks`, built from the
  step and the net it was taken on) are the cut link, the axiom links at
  its ends (axiom), the premise edges of its ends (`tensor_par`), the box
  of its `!` end (every exponential case), the box entered
  (`box_into_box`) and the wire to the copy acted on (dereliction,
  contraction), all in the highlight group. A net with cut links is
  drawn under the reading with `style.essential` as a cut-free one is
  (the cut formula's tree an output one, its dual's an input one, the
  cut bar joining them): otherwise an intuitionistic elimination's steps
  would write the one-sided net's classical symbols, which no
  intuitionistic output does (`an_intuitionistic_elimination_is_drawn_in_its_syntax`).
  Its highlight is still `is_essential`'s verdict, which for cut links
  is the switching criterion's. `cut_elimination_is_drawn` checks
  every step of three eliminations in both looks and both drawings, and
  pins `net-cut.svg` and `net-cut-boxes.svg`.
- **A net with boxes** (`svg::mell_net`, `export/svg/mell.rs`) is the
  multiplicative layout over a *layout tree*: a vertex's premises, a `!`
  vertex's box (node `n + b`), a `?` vertex's copies at its own depth,
  and a box's premise and its *boxed copies* (copies in the box of a `?`
  outside it), those of a `?` earlier in the formula trees' pre-order to
  the premise's left. So a box's contents are one subtree, its extent
  plus `node_radius` its rectangle, and the separation argument above
  keeps every premise edge out of every box and formula. Compact, that
  needs a `⊗`/`⅋` circle in the gap between its two subtrees' extents,
  not halfway between their anchors as the MLL compact drawing has it:
  there a box of one subtree reached over the circle and the edge to the
  other premise rose through it (the review's finding,
  `edges_keep_out_of_boxes`); and the copies of a `?` with several at its
  own depth on the row above it in both drawings. What it cannot
  keep: a door's wire goes from the box to a `?` vertex in another part
  of the trees, so it may cross edges (and in a crowded net a formula);
  it runs straight down from the door, along `2·node_radius` above its
  target's joint row, then into it, which keeps it off joints and
  circles. Rows are a longest path over what a vertex depends on (its
  layout children, a `!`'s box contents, the boxes a `?`'s wires leave
  last), so a `?` is always a row below its doors; roots go to the
  bottom, except a `!` with auxiliary doors, which stays at its row (its
  `?`s must be below it); the copies of a `?` with several at its own
  depth go to the row above it. A box's lid is its contents'
  arcs plus `node_radius`, a link over boxes of its depth rises by the
  highest lid it spans (a sparse table of the depth's boxes, which lie
  apart), so no arc enters a box it does not belong to. The bottom border
  is broken `node_radius` around the `!` joint and each door. Weakenings
  stand alone (the literal they hang on is in the description), so the
  doors drawn are those of copies (departs from `auxiliary_doors`, which
  counts a weakening's too). Ids: `o<n>` on the only vertex of occurrence
  `n`, `v<k>` where an occurrence has several, `l<x>-<y>` on links by
  vertex, `b<k>` on a box's outline; a switching cycle's pairs (a wire is
  the pair of its `?` and the copy or contracted box it comes from) are
  highlighted, a disconnection is not. Boxes take the `line` colour,
  wires and `?` edges the `par` colour and dash (under
  `Premises::Dashed`). The estimate counts per vertex (an occurrence under a `?` may
  have none or many), per door and per box, and the description.
- **A net's look is `Style::net_look`** (`svg::NetLook`, three fields,
  each a closed enum; `NetLook::DEDUXIT` the default, unchanged from
  before it existed, and `NetLook::TEXTBOOK` the preset, both constants
  of the type and `NetPreset` their names, which JSON reads in place of
  the fields as `Font` reads a `MathFont`'s). Each choice follows a figure
  read in the source itself (Laurent's proof-net slides as used in
  Faggian's LMFI 2025 course, slides 42 to 51; Straßburger, *Proof Nets
  and the Identity of Proofs*, INRIA RR 6013, Fig. 10 on p. 45; Guerrieri,
  Manara, Pellissier, Tortora de Falco and Vaux Auclair, TLLA 2021,
  Figs. 1 to 4; Chouquet and Vaux Auclair, LMCS 17:4, Fig. 1):
  - `premises`: `Dashed` (the edges into a `⅋` or `?` and the wires in
    the `par` colour and dashed) is deduxit's own, no source does it;
    `Plain` draws them as every other edge, as all four do (Laurent 42
    and 43, Straßburger Fig. 10, TLLA Figs. 1 and 2, Chouquet Fig. 1).
    Plain drops the dashed group altogether, so a plain drawing has no
    `stroke-dasharray` (a highlighted switched edge is not dashed
    either).
  - `conclusions`: `Raised` (a `!` with auxiliary doors written under its
    door, a row above the `?` nodes its wires reach) is deduxit's own;
    `Bottom` writes it on the bottom row under an edge down from its door,
    as Chouquet Fig. 1 (the `!` on the border, its wire down beside the
    `?`s' to one line), Laurent 43 (`!A` level with `?Γ`) and Straßburger
    Fig. 10 (`!A, ?B₁ … ?Bₙ` on one row) do; TLLA Fig. 2 ends its
    conclusions at several heights. Only the formulas drawing changes:
    the compact one and every MLL net have their conclusions at the
    bottom already (`net_looks` asserts the compact drawing equal).
  - `why_not`: `Node` (one `?` with every copy and wire a premise, a
    weakening one without) is TLLA Fig. 1 (a `?` vertex of any arity) and
    Chouquet Fig. 1 (one `?` collecting the copies' wires); `Rules` is
    Laurent 42 and Straßburger Fig. 10: `?d` under each copy, binary
    `?c`, `?w`. It is a faithful drawing of the generalised node because
    that node is the class of nets equal up to the associativity and
    commutativity of contraction and its commutation with box borders;
    the drawing picks one member: every dereliction at its copy (in the
    copy's box, on the row below it, which the layout reserves: a box's
    `!` is a row lower for a copy in it), every contraction at the `?`'s
    own depth, so a box has a door per copy, not per `?` (`Doors::of`
    keyed by copy), and the contractions a left comb in a column over
    the `?`'s formula, the copies at its depth first and then the wires,
    each nearest the column first. The doors have no symbol and break no
    border: a wire crosses it, as in Straßburger Fig. 10 and Chouquet
    Fig. 1 (Laurent's `?p` door node is not drawn). A lone wire is the
    conclusion itself and has no node (in the compact drawing no circle,
    so no element has that vertex's id). Edges into a `?c` are its
    switched premises (dashed under `Dashed`); a copy's edge into its
    `?d` and a `?`'s edge down to its formula are not.
- **The rules' rows and wires**: a `?` vertex takes `levels` rows of
  nodes (one for the derelictions at its depth, or with wires alone a
  landing row the first wire comes down through; one per contraction
  past the first premise; one for a weakening), all above its formula
  when written, all but the last when its circle is the last node; its
  layer adds them, so every node is below every box its wires leave.
  Nodes stand at the joint height of their row in the formulas drawing,
  so every wire's leg runs between two rows like the default's (level
  with a node it would pass through other `?`s' nodes on that row: the
  first attempt did). A side premise comes in along twice the radius
  above its contraction; the first wire, with wires alone, along twice
  the radius above the landing row and down the column, so the two
  premises of the first contraction never share a leg. Legs of several
  wires between the same two rows are staggered (`legs`, at most the
  radius apart, within the room below the circles above), the one whose
  door is further along its direction higher, so that where spans
  overlap one wire's way down does not cross the other's leg; and the
  rows are drawn apart enough (`line_height` raised, counted from each
  `?`'s premises before any height is fixed) that the most wires sharing
  a band stand half the radius apart at least: the uniform compact rows
  left six wires 60 units apart against a 40-unit stroke, one bar to the
  eye (the review's finding; `net_looks` measures six). The default
  look staggers the same way: its wires run along twice the radius above
  their `?`'s row, or above the row of the box whose door they go into
  (a wire from an inner box's door to an outer box's door), so a band is
  a row, and the rows are spaced by the most door wires ending on one
  row; before, two wires bound for different `?`s on one row shared a
  leg and read as one (`net-promotion.svg`, `!a, !b, !(c * d) ⊢ !((a ⊗
  a) ⊗ (d ⊗ c))`), and so did door-to-door wires (`!a, !b ⊢ !(!a ⊗ !b ⊗
  !a ⊗ !b)`, the integers panel's witness; `net_looks` measures both, in
  both looks where they apply). With formulas the default's legs keep
  within `line_height − 2.5·radius − stroke` above the band, below the
  text of the row above (the joint is 1.5 radii above its text's top);
  the rules' room there, `pitch − 3·radius`, reached into that text when
  first reused. What no test catches: a
  leg through another formula or a wire across an edge (accepted, as
  for the default's wires); look at the renderings.
- **The estimate under the rules** adds `2 · RULE` per copy (its `?d` and
  the `?c` it goes into) and `RULE` per `?` (its last node or weakening),
  `RULE` being a node's label, circle and edge; the default's slack
  (about 3.2 times the drawing on `net-promotion`) leaves little room, so
  `CONNECTIVE` per node broke the within-four-times bound.
- **An essential net is the proof net's layout with the reading drawn
  in** (`Style::essential`, off by default; `input` and `dominator` its
  colours): every edge an arrowhead halfway along it (half the node
  radius long, in the edge's group), the input occurrences, their texts
  and their edges in `input`, every formula written as the reading
  writes it (`Notation::ill`: literals as their atoms, `A ⊸ B`, `A \ B`),
  the links `⊸` (an output `⅋`, an input `⊗`, a division too: a `\` or
  `/` at a joint reads as a piece of an edge, and the text below tells
  the side) or `⊗`, the antecedent's edge dotted in `dominator` (no edge
  of the
  net: the implication must dominate it), each link's arrowhead at the
  top of its arc toward its output literal, and in the compact drawing
  the hypotheses' hanging edges pointing up and the goal's down (the
  drawing with its formulas has no hanging edges: the colours tell the
  hypotheses from the goal). The verdict drawn is
  `is_essential`'s (a directed cycle, or the path around an implication
  plus that implication's dotted line, highlighted); the title is the
  sequent two-sided and the description written under the reading, so
  an essential drawing has no classical
  symbol; the front ends set `essential` in an intuitionistic mode, since
  the plain drawing writes the one-sided formulas. A sequent without an intuitionistic
  reading is drawn as without the option, so one settings file serves
  classical and intuitionistic nets. The estimate adds an arrowhead's
  bytes per edge, root and link and a document's for the two extra
  groups.
- **An intuitionistic net with boxes under `Style::essential`** is the
  MELL layout with the reading drawn in as above (`svg::mell_net` passes
  the structure's reading): the reading's formulas (a hypothesis `!A` for
  the input `?A⊥`, written with `!` at its nodes and doors), input
  vertices, their circles, texts and edges, every wire and every node of
  the rules in `input`, an arrowhead on every edge toward the goal (into
  a `?`'s copies upward, along each wire toward its copy: on a wire's
  longer of its way down from the door and its leg, under the rules on
  its way down from the door), the edge into an output implication's
  antecedent dotted in `dominator`, the rules' labels `!d`, `!c`, `!w`;
  `dashed` is off, as in the MLL essential drawing. The highlight is the
  switching cycle of `is_correct`, which decides the structure: there is
  no essential criterion with boxes. The estimate adds an arrowhead's
  bytes per vertex, root, door, link and rule node, the input colour per
  text piece, no raised `⊥` pieces (the reading writes atoms plain), and
  the two groups by their size: a flat `DOCUMENT` for them broke the
  four-times bound of the textbook look, whose default estimate is
  already 3.75 times its drawing (`essential_nets`, five snapshots
  `essential-boxes*`).
- **The MELL drawing is a `Layout` built pass by pass**
  (`svg/mell.rs`): `View` reads the vertices (occurrence, kind, the
  formula as the look writes it, the id), `Layout::of` runs the layout
  passes in order (`build_tree`, `count_levels`, `place_rows`,
  `measure_extents`, `place_anchors`, `raise_links`,
  `raise_line_height`, `fix_heights`, `place_doors`, `find_cycle`),
  each filling its own fields, and `draw` calls the emitting passes
  (`vertices`, `rule_nodes`, `wires`, `legs`, `door_wires`, `boxes`,
  `links`, `cut_bars`) into `Groups`, the seven strings, in the order
  the bytes come in. A table is empty until its pass runs and nothing
  but `of`'s order checks it, so a new pass goes where its inputs are
  made; the snapshots of nets with boxes pin the bytes.
- **The two net drawings share their document** (`svg::net_document`
  over `NetGroups`, the lines, the reading's input and dominator edges,
  the dashed premises, the links, the highlight and the texts, in that
  order), and their emitters in `svg/mod.rs`: `cut_bar` a cut link's
  bar, `link_arc` an axiom link's arc and its arrowhead (the MELL
  drawing passes its arc's level raised over boxes), `net_text` an
  occurrence's formula, `net_links` the description's link sentences.
  The MLL drawing passes `dashed` when it has no reading and the look
  dashes premises, as the MELL drawing does; the room for cut bars and
  the description's text stay each drawing's. So do the layout (a
  formula's extent reads its drawing's own children and brackets) and
  the size estimate (`estimate`, per occurrence or per vertex), which
  move with the layout's struct.
- **A net's drawing has a size bound like a derivation's**: `svg::net`
  estimates its bytes from the structure (`net::estimate`: every written
  formula's text, counted bottom-up from its subformulas' with a
  `PIECE` per `<text>` (a negated literal's raised `⊥` adds two where
  the reading does not write the atom alone), fixed bytes per
  connective, conclusion and link, and the description counted by
  writing it into a counter that gives up past the limit) and refuses
  past `limit`; the estimate is at least the drawing
  (`net_limit` checks it within four times, on a small net and a chain
  twelve deep, in each drawing). A formula is written once per
  subformula, so the drawing with formulas grows with the conclusions'
  size times their depth, quadratically for a chain: the bound refuses
  it where the compact drawing still fits.
- The SVG tree asks `stop` after laying out each inference in its first
  pass too (before the head is written), not only while it writes.
- **Dependency versions**: krilla-svg pins usvg 0.47, so resvg stays at
  0.47 with it: one usvg tree serves both, and `deny.toml` ignores the
  unmaintained rustybuzz and ttf-parser beneath them until krilla moves
  on.
- **A superscript or subscript is its own `<text>`**, never a `<tspan>`
  with `dy`: resvg (which Typst uses to draw SVG images) spreads
  `textLength` wrongly across such a tspan, while every renderer agrees
  on separate positioned texts. Spaces separate pieces instead of
  starting or ending one. Euler Math has no `₁`/`₂`, so rule names'
  subscripts are lowered digits, and so are a name's scripts.
- The text bounds are `font::HEIGHT` (a raised `⊥`) above and
  `font::DEPTH` (a comma) below every baseline; the layouts reserve
  them for every line, and the structural test in `core/tests/export.rs`
  checks every element against the view box with the same bounds.
- **The values named after the program are `deduxit`, read from
  `linlog` too**: `Kernel::Deduxit`, `typst::Layout::Deduxit` and
  `svg::NetPreset::Deduxit` serialize as `"deduxit"` and take
  `"linlog"`, their name up to 0.2.0, as a serde `alias`, so a settings
  file of 0.2.0 still loads (`what_0_2_0_wrote_is_read`). The command's
  flags take the new names only. Keep the aliases: settings files of
  0.2.0 are in users' hands and in Zenodo's archive.
- **Rocq's two kernels** (`export/rocq/mod.rs`, `rocq::Kernel`):
  `Options::kernel` names one, `None` (the default) lets the mode
  choose in `linear`: a recorded mode that is intuitionistic, affine or
  Mix goes to deduxit's library (`Deduxit`), a classical one to NanoYalla
  unless the derivation uses Mix or affine `wk` (a proof checked in
  another mode than it claims), and a proof that records no mode
  (`Derivation::mode`, set from `Proof::mode` and by `Interactive`) goes
  to deduxit's library when its derivation is two-sided or uses those
  rules; a derivation with a cut goes to deduxit's library whatever its
  mode, and an explicit `NanoYalla` refuses it (`Unsupported::Cut`:
  NanoYalla's cut is an axiom or Yalla's theorem, no rule of its
  kernel). So a classical proof with no kernel named is written for
  NanoYalla exactly as before, which the NanoYalla snapshots pin (they
  name the kernel, since by default `ill.v` and `labels_ill.v` would go
  to the library), and an explicit `NanoYalla` keeps every refusal.
- **deduxit's kernel** (`export/rocq/deduxit.rs`, the library
  `rocq-deduxit` in its own repository, `deduxit/rocq-deduxit`, whose
  rules `rocq.md` hold its invariants, taken as the pinned flake input
  `rocq-deduxit`): a one-sided derivation is written as the library's dyadic
  `proof`, a two-sided one as its `iproof`, under a lemma over `ll` or
  `ill` with `(atom := string)` and the atoms as Rocq strings (`"`
  doubled), so no atom is renamed. The one-sided term moves every `?`
  formula into the unrestricted zone with a `Quest` where it first
  appears (the root's members, and a premise's members that are children
  of the rule's principal formula): then a dereliction is `Copy`, a
  contraction and a `?` weakening write nothing, a promotion's `?`
  context is in the zone as `Bang` requires, and an affine `wk` of a `?`
  formula writes nothing either. The checker accepts that term although
  it is not the Rust proof's own term (the Rocq checker accepts every
  term that keeps its zones consistent, `rocq.md`). The statement's
  calculus is what the mode allows and what the derivation uses together
  (`deduxit::Calculus`, `cut` among its fields, set by a cut inference),
  so a certificate never claims less than the proof needs (a proof with
  a cut states the calculus with `cut := true`, through `soundness` with
  the record literal); a cut's premises get a `Quest` for a `?` cut
  formula (the first) or a `?` dual (the second), as a principal
  formula's children do; one-sided the cut is `Cut A`, `A` as the first
  premise holds it, two-sided `ICut A`, `A` as the premise that proves it
  holds it, the premises in the derivation's order (the library's arm
  takes either order); `soundness_classical`, `soundness_mix`, `soundness_affine`
  or `soundness` with the record for Mix and weakening together. The
  two-sided term writes each formula by its occurrence's position under
  the reading (`Reading::position`): a `top` in output position is `⊤`
  (`itop`), in input position `0` (`izero`), and so on; `⊤R` names its
  context and `0L` its context and goal from the inference's sequent,
  which the derivation view has instantiated. The lemma's goal is the
  reading's goal (by id for roots built from `⊤` and `0` alone). Open
  goals and compact runs are refused as for NanoYalla; nothing else is.
  The core tests pin this kernel's certificates in
  `core/tests/snapshots/deduxit/`, which the flake's `rocq-deduxit` check
  compiles against the pinned library, and `rocq::DEDUXIT` is asserted
  equal to the pinned package's version (its opam file's); the check
  `rocq-deduxit-library` (the library's own check, re-exported) verifies
  at every pin that the theorems the certificates rest on are closed
  under the global context. A change of
  the library's statements or terms is made and pushed in its repository
  first; then `nix flake update rocq-deduxit` moves the pin here, with the
  exporter's change in the same commit.
- **The kernel's term binds the formulas it names twice**
  (`export/rocq/shared.rs`): the term names formulas, not occurrences,
  so a formula deep in a sequent was written again at every rule above
  it, and `!A ⊢ A ⊗ … ⊗ A` (256 copies) made 570 KB of text. A first
  walk of the term (`Writer::collect`) hash-conses every formula it
  names into pieces (a leaf's whole text, or a constructor over its
  operands' pieces, keyed per instance, its open binders and whether it
  is read two-sided), so equal text is one piece whatever the reading or
  the frame. A piece is written once per name the term gives it and,
  per operand place in a piece above it, once if that piece is bound and
  as often as it is written otherwise (`Shared::writes`). **A `let` is
  not free**: `apply` elaborates every constructor in a context holding
  every `let` around it, so Rocq's time is about the constructors
  written times (1 + `let`s/100), and its stack overflows between 3 000
  and 5 000 nested `let`s (the argument panel's witness: a balanced `⊗`
  tree of 4 096 leaves, 8 188 `let`s, compiled by the base in 85 s and
  refused with "Stack overflow" bound; at 1 024 leaves 7 s against 78 s).
  So `Shared::bind` takes the compound pieces written twice even when all
  are bound, largest first (by their whole text's constructors), and of
  the first 0, 1, 2, 4, … and all of them, at most `MOST_LETS` (1 024),
  binds the number whose estimate (`cost`) is least. A chain such as
  `!A ⊢ A^n` binds all up to about a thousand copies (the text shrinks
  twentyfold), a balanced tree a few dozen (the text shrinks by its
  height's factor only). Past the cap a chain binds none: of 1 500
  copies the largest 1 024 leave the smaller 475 written over and over,
  and the estimate is above the base's, so the text is the base's (the
  argument panel's note). A spread choice (every few pieces of a chain)
  would bind it cheaply; the choice is never worse than the base, which
  is what it must keep. The
  constant `LETS_PER_COPY` is the measured hundredth; a change of Rocq
  that moves it moves the choice, not the soundness. The second walk
  writes `(let f'1 := … in` per bound piece, operands first, then the
  term with the names. The statement is written out (the certificate is read against
  the calculus alone, the audit's verdict), and the `let`s are inside
  the term handed to the theorem, which `vm_compute` reduces. `f'` names
  clash with no constructor (an identifier of the library has no `'`).
  Leaves are never bound (`var "A"` is shorter than a `let`).
- **The names of deduxit's Rocq library are in one table**
  (`export/rocq/library.rs`, crate-private, feature `rocq`): per module
  of the library, the formulas' constructors of linear logic (one- and
  two-sided, `formula`, `iformula`), its terms (`BOUND`, `EIGEN`,
  `TAPP`), its proof terms (`proof`, `iproof`, `QUEST`, `LEFT`, `RIGHT`),
  ordinary logic's formulas (`ordinary`, `top`, `neg` and `equiv` being
  the library's definitions) and modal logic's (`modal_node` over the
  arena, `modal` over a rule file's connectives, `modal_proof`, and the
  labelled items `LAB`, `REL`; the modal ones behind `serialize` too, as
  their one user is). Every
  certificate writer (`deduxit.rs`, `ordinary/rocq/mod.rs`,
  `ordinary/rocq/models.rs`, `modal/rocq.rs`) takes its constructors
  from there, and no other place of the crate names one: the modal
  writer's `head` matches on the calculus's rule names, and a
  first-order literal's arguments are what follows the first space of
  its formula, whatever the constructor is called; rocq-deduxit's
  `tests/Interface/` pins the same names at the types a certificate
  needs, so a rename is made in both repositories together. The
  theorems' names, the records' fields and the preludes stay where they
  are written. The table's names carry no space: a writer adds the space
  before an argument (none after `one`, `top`, `ione`, …). The module
  also holds what the writers share: `string` (a name as a Rocq string,
  `"` doubled), `stopped` (the stop's refusal at `Phase::Write`) and
  `Bounded` (a text refused past `limits.derivation_bytes`, which the
  model writer wraps to count its numbers). `Bounded` compares the bound
  after each push, and the refusal names the length there, so a name
  and its space go in one `push_all`, as they went in one push when the
  writers spelled `"var "`: pushed apart, the refusal named a length up
  to five bytes shorter for the same bound (the argument panel's
  witness, a finite structure's certificate at `derivation_bytes` 59).
- **Certificates of non-derivability** (`rocq::write_disproof`,
  `deduxit::disproof`): for deduxit's library whatever the mode
  (`Unsupported::Disproof` where the options name NanoYalla), the lemma
  `~ ll (atom := string) R [Γ]`, or `~ ill … R [Γ] C` in intuitionistic
  mode with the reading's goal as for proofs, `R` the mode's rules alone
  (a disproof records no rules used), proved by `apply
  (THEOREM …). vm_compute. reflexivity.` with `classical_refutation _
  (fun a => existsb (String.eqb a) [true atoms])`,
  `unbalanced_refutation String.eqb "a" _`, `equation_refutation _`, or
  for a one-sided count and a state equation the weighted count of the
  library's `Weights.v` (`i…` two-sided): `weighted_refutation
  (weight_of String.eqb [("a", W); …]) (fun a => existsb (String.eqb a)
  [DEAD]) P _`, `affine_refutation` in affine mode. A one-sided count
  weighs its atom `1%Z` (copies of `a`) or `(-1)%Z` (copies of `~a`),
  nothing dead, `P = true`. A state equation writes its atoms' weights,
  negated where the goal reads as a Horn program with negative bodies,
  `P` the bodies' sign, and as `DEAD` the goal's atoms that no firing
  reaches, all three from `search::weighted::state_equation`, the
  check's own reading (the ticket weights and the dropped clauses are
  not written: the test sums each clause's own literals). A sequent
  with a quantifier is stated over the first-order calculi (`Fo`, no
  framing) with `DEDUXIT_FIRST_ORDER_REFUTATION_PRELUDE`, and its counts
  (`Unbalanced`, `OneSided`, the `_symbol` kinds) are
  `FirstOrderWeights.weighted_refutation FIXED TABLE WEIGHT _`: `FIXED`
  the predicates none of whose atoms is open (`Fo::fixed`), a count of
  one closed atom a `TABLE` matching its terms with
  `TermsCheck.terms_eqb`, a predicate's count the unit on its name in
  both functions (the test reads `TABLE` for a fixed predicate and
  `WEIGHT` for an open one). Its count equation has no theorem
  (`Unsupported::Quantifiers`). A propositional sequent's
  `_symbol` refutation (planted only: the search counts atoms alone
  without a binder) weighs every atom of the predicate. Both preludes
  import `ZArith` for `%Z`, the first-order one `Bool` for `&&`; the
  propositional one imports `Weights`, which exports `Refutations`, so
  every refutation certificate needs the library at 0.3.0. A saturated
  set (`Unsupported::Saturated`), the basis of a backward search
  (`Unsupported::Basis`, its lemma in `later.md`) and an exhausted search
  (`Unsupported::Exhausted`) are refused first: no theorem states
  them. Then it runs `Disproof::check` and returns its error, so a
  refutation that does not hold has no certificate: the library's tests
  and the Rust check accept the same refutations under the same
  conditions (the weighted arms run the library's own test), and a
  certificate is written exactly when it compiles. The formula printers
  (`atom`, and `formula`, one walk one-sided or under a reading, which
  asserts that no binder reaches it: a sequent with a binder is `Fo`'s)
  are free functions over the forest that the proof writer calls too. The goal of a disproof off the roots
  is its members. The command writes one for `--format rocq` on an
  unprovable verdict and on `check` of a refutation that holds
  (`disproof_into` in `cli/src/show.rs`), and a line `no certificate:
  …` on standard error where there is none, the verdict unchanged.
  Snapshots `core/tests/snapshots/deduxit/refuted_*.v` (twenty); the
  `rocq-deduxit` check compiles them and nine the command writes, and
  refuses one with a planted wrong weight.
- **Not valid over `Prop`** (`rocq::write_not_valid`,
  `ordinary::rocq::not_valid`): from an ordinary sequent's image and its
  disproof with `Refutation::Classical`, the atoms valued by name in the
  image (an atom it lacks is false) and the ordinary sequent evaluated
  over its arena in order (each node after its subformulas): only an
  assignment that makes every hypothesis true and every formula right of
  `⊢` false is written, as `~ (forall a b : Prop, Γ -> Δ)` with `Γ` and
  `Δ` as the positive certificate states them, proved by `intro H.
  specialize (H True False …).` and `exact` of `H` applied to the
  hypotheses' proofs under the right side's refutation, names of a module
  written before the lemma (`refuted`, the module `{lemma}'`). Each
  subformula the sequent reaches is named once there, in the arena's
  order, by a definition of its closed `Prop` (`p'N`) and one of its
  proof (`t'N : p'N`) or refutation (`f'N : ~ p'N`), built from its
  operands' names with every implicit argument given (`@conj`, `@or_ind`,
  `@proj1`, `@False_ind`); a right side of several formulas is named from
  its last disjunction out (`r'J`, `g'J`). The proof refers to them by
  the module's name, so nothing is imported or shadowed, and the atoms are
  bound only inside `H`'s type. So every type Rocq checks is a name or a
  connective over names, and only the application of `H` compares the
  statement's text, once: Rocq's time grows with the text (2.7 s at
  3 000 formulas, 18.6 s for 24 576), where the tactic per subformula
  before it grew faster (each step worked on a hypothesis holding the
  rest of its formula: a 3 000-deep implication took over two minutes)
  and `tauto` before that ran out of 8 GB on sequents of five atoms and
  about fifty connectives. Definitions, not the `let`s of one term: a
  term nests its `let`s, Rocq's parser ran out of its stack at 6 000 in
  one `exact` and its `Qed` at some 44 000 (the panel's witness, 3.9 MB,
  inside the 64 MiB default). A formula is numbered from the arena's end,
  so the names fall as they are defined: Rocq took 187 s over a module of
  54 000 names numbered upwards (the counterexamples member's witness) and
  35 s over the same numbered downwards. `falsified` counts the module and
  the proof term exactly before it writes anything (`refuted` into a
  `Counted` writer, linear in the arena), and `falsified_bytes` adds that
  count to the statement's estimate: a charge of 400 bytes a formula was
  three times the text and refused, under the 64 MiB default, a
  certificate of 23 MB that the tactic script before wrote in 5.
  `a_not_valid_certificate_keeps_to_its_estimate` holds the estimate
  between the text and twice it, at names of six digits. In LK and LJ alike; otherwise `Unsupported::NotValid`. Snapshots `not_valid_lk.v` and
  `not_valid_lj.v` (compiled by the `rocq` check, beside two the
  command writes).
- **A Kripke countermodel's drawing** (`svg::countermodel`,
  `svg/kripke.rs`): checked first (`Countermodel::check`), then drawn
  from the `kripke::Model` alone, so the modal suite's models take the
  same `kripke::draw` with their own title and last sentence. Rows by
  Kahn's order over the arrows (deduplicated), a world one row above the
  highest world with an arrow to it, so every arrow points up; within a
  row by the mean place of the worlds below, then by number (one sweep,
  no crossing minimisation beyond it). A world is a `<rect id="wN">`
  with its atoms (italic, `⊥` for `falsity`) centred, at least `LEAST`
  wide so an empty world has a box, its number `wₙ` at the label size to
  its left; the model's world in the highlight colour at twice the
  stroke. An arrow runs from the middle of the lower box's top to the
  middle of the upper box's bottom with `net::arrowhead` at its tip; one
  past a row is a quadratic curve whose middle stands `reach` (half the
  widest box and half a gap) right of its ends, the document that much
  wider: straight, it ran through the box between and its head lay on
  the short arrow's (the reviewer's finding). The
  estimate (per world, per atom byte, per arrow, and the sequent's text
  bottom up, saturating, before `Display` writes it) is refused past
  `limits.derivation_bytes` before anything is laid out. The
  description reads the size, then a sentence per world (what it forces,
  the worlds directly above it), then why the sequent fails there.
  Snapshots `kripke_independence.svg` and `kripke_minimal.svg`, which
  the `export` check renders. LaTeX and Typst draw no graph: neither has
  a standard package that lays out one without hand placement (TikZ
  needs coordinates, which would duplicate this layout in TeX). They
  write the model as a table instead, as the first-order models.
- **A propositional or modal model's table** (`latex::countermodel`,
  `modal_countermodel`, the same in `typst`; `export::kripke_table` over
  `Text::kripke_head`, `kripke_row`, `KRIPKE_TAIL`): checked first, then
  a row per world (world, `above` or `sees`, `forces`), the arrows
  sorted and once each as the drawing reads them, the atoms in the
  model's order, `⊥` last, the model's world bold as the first-order
  table marks it (the SVG's highlight). The columns are three in both
  readings: a modal relation's loops and arrows both ways are a list of
  the worlds seen, which needs no layout. Estimated before anything is
  written (24 bytes a name's byte, LaTeX's longest escape, 32 an atom's
  markup and an arrow, 64 a row, 1 KiB the default preamble; a
  caller's own preamble is outside the bound, as in every text target's
  document) and refused past `limits.derivation_bytes` as a `drawing`,
  as the first-order tables;
  the stop asked once per world. Snapshots `kripke_independence`,
  `kripke_minimal` and `kripke_modal` in `.tex` and `.typ`, which the
  `export` check compiles; the command writes them after a "not valid"
  (`show::model_drawn`, `modal.rs`'s `countermodel_shown`).
- **A modal model's drawing** (`svg::modal_countermodel`,
  `kripke::draw` with `Arrows::Relation`; the ordinary drawing passes
  `Arrows::Order`): a modal relation may have loops, cycles and arrows
  both ways, so rows are distances from the model's world (breadth
  first, the model's world on top), not Kahn's order, which needs no
  cycle. A loop is a cubic curl on the box's right; an arrow within a
  row a quadratic curve above (to the right) or below (to the left); an
  arrow between rows straight, set aside by a sixth of the box's width
  where two worlds see each other, and bowed by `reach` past a row; the
  layout adds a line height above and below the rows and a box's
  height of width for the curls. The description says "sees" ("it sees
  itself, world 1 and world 2"). Snapshot `kripke_modal.svg`, an S5
  model of three worlds that all see each other. `□` and `◇` are
  `Notation::necessary` and `possible` (LaTeX `\Box `, `\Diamond `;
  Typst and SVG the characters, whose advances are in `font.rs` from
  each font file) and label symbols (`view::symbol`), so `L□` is
  `\mathrm{L}\Box` in LaTeX; snapshot `modal.*`, a derivation of
  G3S4, compiled by the `export` check.
- **A Kripke countermodel** (`rocq::write_countermodel`,
  `ordinary::rocq::countermodel`) is checked first
  (`Countermodel::check` under the caller's `&Limits` and stop), then
  written for the library's `Deduxit.Intuitionistic` in intuitionistic
  and minimal logic: `~ lj (atom := string) R [Γ] C`, `R`
  `intuitionistic` or `minimal`, `C` `bot` for an empty right side,
  formulas in its constructors (`var`, `bot`, `wedge`, `vee`, `imp`;
  `⊤`, `¬`, `↔` as its definitions `top`, `neg`, `equiv`, which keeps
  the trusted calculus to five constructors), proved by `apply
  (kripke_refutation String.eqb String.eqb_spec R {| later := …; atoms
  := …; absurd := … |} W). vm_compute. reflexivity.` with
  `DEDUXIT_KRIPKE_PRELUDE`. `later` is each world's worlds strictly
  above it, the closure of the arrows, since the library's `refutes`
  asks a transitive relation and adds the world itself (`Closure`: a
  search per world with a fresh mark each, counted against
  `limits.work`; a mark reused across the two passes once dropped every
  world an earlier search had reached). The text is estimated first
  (formulas bottom up over the arena, saturating, so a shared DAG cannot
  run away; the closure's entries) and refused past
  `limits.derivation_bytes` before anything is written. Every atom the
  model's worlds force is written, those the sequent lacks too: the
  library checks their growth as the Rust check does. Classical logic,
  whose model is one world, gets the certificate over `Prop` of that
  world's assignment (`falsified`, which `write_not_valid` shares): the
  library has no LK. Its statement writes every formula out (no `let`:
  a statement is read as it stands), so a formula that shares its
  subformulas doubles the text per level; `falsified_bytes` estimates it
  the same way, bottom up and saturating, and the countermodel's
  certificate is refused past `limits.derivation_bytes` before anything
  is written, and under any limit past `isize::MAX`, which no text holds
  (a doubling of sixty levels saturates the estimate at `u64::MAX`; with
  `derivation_bytes` `None` nothing is bounded, the caller's choice)
  (`a_classical_countermodel_keeps_to_the_bound`: sixty levels, under
  1 MiB and under `u64::MAX`; unbounded, a test of forty levels was
  killed at its memory cap).
  `write_not_valid` takes no limits and holds to the default
  `derivation_bytes` (a printer without limits keeps to the defaults,
  core.md's decisions); the command's `--derivation-limit` does not reach
  it until it has a bounded form (an addition, part 2). The kernel option is ignored, as for every ordinary
  certificate. Snapshots `deduxit/countermodel_*.v` and
  `not_valid_kripke_lk.v`; the `rocq-deduxit` check compiles four the
  command writes (two by `prove`, one by `check` of an outcome, one of a
  model given) and refuses one with a valuation that shrinks.
- **First-order countermodels' certificates** (`rocq::write_structure`,
  `write_kripke_structure`, `ordinary/rocq/models.rs`): checked first
  (`FiniteCountermodel::check`, `KripkeCountermodel::check`), then
  written for rocq-deduxit's first-order `Deduxit.Intuitionistic`
  (`DEDUXIT_FIRST_ORDER_MODEL_PRELUDE`, `FirstOrderCheck`): classical
  logic `~ lk (symbol := string) true [Γ] [Δ]` by
  `fo_classical_refutation` from `{| size; functions; predicates |}`
  (a Kripke model of one world goes the same way), intuitionistic and
  minimal `~ lj (symbol := string) {| Calculus.explosion := …;
  Calculus.cut := true |} [Γ] C` by `fo_kripke_refutation` from `{|
  later; sizes; tables; facts; absurd |}` and the world (a structure as
  its one world). **The statements name the calculi with cut**: the
  theorems hold for every choice, and deduxit's checker takes `Cut` and
  an empty right side's `WR` in LJ, which the cut-free `lj` derives
  only by cut elimination, unproved in the library (the argument
  panel's point; the propositional certificate still states the
  cut-free calculus). **A symbol listed twice has its last table**, as
  the checks read it (`map.insert`). **A model too large for Rocq is
  `Unsupported::LargeModel`** (`Bounded::number`, `Bounded::entries`):
  a domain past `rocq::MOST_DOMAIN` (4 096; Rocq warns of a number
  from 5 000 on, and a certificate compiles in silence), a list past
  `rocq::MOST_ENTRIES` (8 192: a table's values, a world's facts or
  tables, a tuple, the worlds), or numbers adding up past `MOST_WEIGHT`
  (2²⁰, each counted as its value plus one). The Rust check takes any
  `u32` size where no quantifier ranges over it and any table it can
  hold, but Rocq's numbers are unary (2³² took 8 GB; a table of 20 000
  values of 19 999 took 7.4 GB, one of 8 192 values of 500 3.2 GB) and its reader of a list literal
  recursive (a stack overflow at 24 000 entries). The stop is asked
  once per world in each loop. Within those bounds Rocq's work follows
  the Rust check's but for its list lookups (a table or a fact is found
  by a scan), so a sequent of thousands of function symbols compiles
  slowly. A table is
  `("f", arity, values)`, a constant `("a", 0, [e])` at every world;
  **only the symbols the sequent applies get a table** (`applied`): the
  library compares every table it is given along the order, the Rust
  check only those, so an unused table that disagrees would make a
  certificate Rocq refuses. Facts are every predicate's tuples (the Rust
  check checks every predicate's growth), and where the sequent has `=`
  each world's `("=", [e; e])` (`facts`' `identity`): the checks read
  `=` as identity and no model lists it, while the library reads it as
  a predicate, so until fixup-31 a structure refuting a sequent with
  the equality axioms made reflexivity false in Rocq, and every such
  certificate failed to compile (`structure_equality.v`,
  `countermodel_fo_equality.v`). The text is built in a
  `Bounded` buffer (refused past `limits.derivation_bytes` before `out`
  sees a byte); terms on a stack of their own (`terms`, `Piece`). The
  closure of the arrows is `ordinary::rocq::Closure`, now over a slice
  of arrow lists. Snapshots `deduxit/countermodel_fo_*.v` and
  `deduxit/structure_*.v`; the `rocq-deduxit` check compiles three the
  command writes and refuses a model whose facts shrink.
- **First-order countermodels' drawings** (`export/models.rs`, `Laid`;
  its `last` sentence and `sequent_bytes` estimate serve the
  propositional `svg::countermodel` too): one layout for every target, checked first, each world with its
  domain, values (constants, then each function's table read back to
  tuples by the sequent's arities) and facts, at most `models::SHOWN`
  (16) of each and the rest counted, refused past
  `limits.derivation_bytes` by an estimate charged as each piece is
  laid out and before the sequent is printed; the stop asked per
  world. What the integers panel found, all answered there: a symbol of
  more than `SHOWN` arguments is counted, not shown (its arity is the
  sequent's word, and `vec![0; arity]` took 8 GB), a tuple is cut at
  `SHOWN` elements, a domain is never listed in full (`domain`, and the
  SVG's words say `0 to N`), lookups are by map (a scan per table was
  quadratic: 48 s at a 1 s limit), and a table is shown only where
  its length is `size^arity` (the sequent's arity, or for a symbol the
  sequent does not name the one the length gives; the check does not
  hold such a table to a shape, and read as unary it showed `h(0)`
  twice). SVG (`svg::structure`, `svg::kripke_structure`) is
  `kripke::draw` with `Contents` (each box's markup and the
  description's words, a header in place of the propositional one);
  `{`, `}`, `=` and `(` are in every font's table, `…` is not, so the
  domain's cut is `...`. LaTeX and Typst (`latex::structure`,
  `kripke_structure`, the same in `typst`) write a table, a row per
  world (world, above, domain, functions, facts; a structure without the
  first two), the model's world bold; Typst puts a space between a
  multi-letter name's `italic("…")` and its `(`. Snapshots
  `kripke_fo_*` and `structure_*` in `.svg`, `.tex`, `.typ`, which the
  `export` check renders and compiles.
- **Modal certificates** (`rocq::write_labelled`, `write_modal_countermodel`,
  `modal/rocq.rs`; features `rocq` and `serialize`), for the library's
  `Deduxit.Modal` whatever the kernel option: the derivation is checked
  in its system's calculus first (the system from the calculus's name,
  `G3S4`; another calculus `Unsupported::Calculus`, an open goal or an
  assumption `Unsupported::Open`), then stated as `valid (atom := string)
  C [Γ] [Δ]` with `modal_soundness … C "x" term` where the root is every
  formula at one label `x`, else `lvalid C [items] [items]` with
  `labelled_soundness`; `C` is the record of `System::conditions()`
  written out (convertible with the library's `System.S4`). The term has
  one constructor per rule, its labels and the principal formula's
  parts read from the node's positions (`shape`: which zone, or the first
  premise's left zone for a new edge, each position points into, in the
  rule compiler's order), every node in brackets (a leaf unbracketed ran
  into its parent's arguments), the derivation unfolded into a tree: the
  library's checker walks a shared node once per use, so a `let` hid
  work exponential in the text (a chain of 20 shared `L∨` nodes took 42 s
  in Rocq, the review of 66c), and unfolded the text's bound is the
  check's. `write_modal_outcome` states a valid outcome as its sequent is
  written (the root, a set, holds a repeated formula once; the review of
  66c), after `Outcome::check`; an assumption is
  `Unsupported::Assumption`. A countermodel is checked, then `modal_refutation String.eqb {|
  arrows; atoms |} C w` with the arrows as the model holds them. Both
  write into a text that refuses past `limits.derivation_bytes`
  (`Bounded`), ask the stop per node and world, and walk formulas and
  terms on `Stops` and a stack, never by recursion. The flake's
  `rocq-deduxit` check compiles the snapshots `deduxit/modal_*.v` and
  certificates the command writes; `Print Assumptions` is closed, the
  library's models being those with stable forcing (no axiom).
- **NanoYalla** (`export/rocq/mod.rs`): the kernel is NanoYalla `NANOYALLA`
  (Click & coLLecT's `nanoyalla/`: `nanoll.v` is the trusted `ll`
  inductive over list sequents, `macroll.v` the derived rules), and the
  script relies on its `_ext` lemmas exactly as stated there: every rule
  takes the list `l1` of formulas before its principal one and infers the
  rest by unification, `oc_r_ext l1 (A) l2` needs both contexts without
  their `?`, `tens_r_ext l1 A B l2 : ll (l1 ++ A :: nil) -> ll (B :: l2)
  -> ll (l1 ++ tens A B :: l2)` needs the left premise's context before
  the `⊗` and the right one's after it, `ax_expansion` closes `[dual A;
  A]` and `[A; dual A]` for any formula `A` (atoms are `formula`
  binders of the lemma, so the lemma is schematic), and `ex_perm_r p l`
  proves the goal whose position `i` holds `l[p[i]]` from `ll l`. So the
  exporter tracks the goal list of every inference (`Script::goals`, set
  when the conclusion is written; the root is the sequent in id order)
  and emits one `ex_perm_r` only before a `⊗` whose goal is not already
  split around it; every other rule acts in place, and a contraction
  leaves its two copies adjacent. Equal ids are equal formulas, so the
  first matching position serves for a repeated occurrence. The
  certificate is classical: a two-sided derivation goes through the
  one-sided `Rule` of every `Named` rule, and the checked sequent is the
  one-sided one. Mix,
  affine `wk` and `Rule::Open` are refused before anything is written
  (`Unsupported`), since the kernel has no such rule; a derivation or a
  disproof of an ordered mode is refused by both kernels
  (`Unsupported::Ordered`): their calculi are commutative, and a
  commutative certificate would state another sequent's derivability
  (a cyclic proof is a commutative one, but the certificate would not say
  the order was kept). The cyclic snapshots (`cyclic.tex`, `.typ`,
  `.svg`, the planar net `planar.svg`) are drawn as any other: the view
  has the cyclic order, and the net SVG puts the conclusions in their
  order with links above, so a planar net is drawn without a crossing.
  The Lambek snapshots (`lambek.tex`, `.typ`, `.svg`, and the planar
  essential net `lambek-net.svg`) are two-sided with the divisions:
  every notation has `under` and `over` (LaTeX `\mathbin{\backslash}`
  and `\mathbin{/}`, Typst `class("binary", backslash)` and `slash`,
  since a bare `/` is a fraction there, text and SVG `\` and `/`), and
  `\` and `/` are label symbols (`\L`, `/R`), set `\backslash` and `/`
  in LaTeX, `backslash` and `slash` in Typst; a user's label with either
  character sets it as a symbol now;
  atom names are
  escaped to identifiers (but the scripts Rocq reads, above) and made distinct from `RESERVED` (keywords and
  every kernel name a script mentions), the lemma's name and each other,
  in one pass: the first clash of an identifier gets `'`, the later ones
  `'2`, `'3` (a counter per identifier; escaping is not injective, `ä`
  and `_e4_` are one identifier, and a prime more per clash made 2¹⁴
  such names take two minutes, F3).
  `Options` (D15: `form`, `lemma`, `prelude`, non-exhaustive with
  `with_*`) is the configuration; no other choice is a constant.
  `lemma` is an `Identifier`, checked for its lexical form (an ASCII
  letter or `_`, then letters, digits, `_`, `'`) and against Rocq's
  `KEYWORDS` when it is made or read (`Error::InvalidOption`, key
  `rocq.lemma`, F38); the names a kernel uses (`KERNEL`) only keep atoms
  apart, so a lemma's name stays valid whatever kernel a later release
  adds. `prelude` is `None` for each certificate's own
  (`NANOYALLA_PRELUDE` for a linear one, `CLASSICAL_PRELUDE` for a
  classical one over `Prop`, nothing for LJ) and a given text for every
  kind (F15). The snapshots' `.v` files are compiled by the
  flake's `rocq` check against the kernel built from the `nanoyalla`
  input; the kernel needs Rocq 9 with `rocq-stdlib` (its `From Coq
  Require Import Lia`, deprecated but accepted) and nothing of Yalla.

- **The lambda-term under the conclusion** (`lambda: Option<lambda::Options>`
  on `latex::Options`, `typst::Options` and `svg::Style`, `None` by
  default; `core-lambda.md`): `export::judgement` reads the drawable's
  term back and writes its typing judgement in the target's `Spelling`
  before anything of the tree is written, so a refusal (`Error::NoTerm`
  for a classical drawable, the term's output bound) leaves the output
  empty. LaTeX writes it as `\infer[no rule]1{…}` under the root, which
  ebproof centres (a statement without `&` is one box); Typst wraps the
  tree, curryst's or the own layout's (`#` left off its call), in
  `#stack(spacing: 0.8em, align(center, …), align(center, $…$))`; SVG
  adds a row a line height under the root, centred under the
  conclusion, the tree moved right where the row reaches past it, with
  the id `term`. The snapshots `term*`, which the `export` check
  compiles, pin all three with binders typed. Typst's keywords are
  strings (`"let"`), its spaces `space`, which its math mode reads.

## Quantifier rules (step 42b)

- `Rule::Forall` and `Rule::Exists` follow `Cut` in `Rule::ALL` (the
  one-sided rules keep `index() == rule as usize`, which `Named::index`
  now takes directly), and `Named::ALL` gains them and `∀R`, `∃L`, `∃R`,
  `∀L` before `open`; the label tables follow. The LaTeX and Typst label
  symbols map `∀` and `∃`. `every_label` pins the first-order
  derivations `first_order_swap` (one-sided) and `first_order_swap_ill`
  (two-sided), read from `core/tests/first-order/`.
- The classical two-sided view has its own `∀L`, `∀R`, `∃L`, `∃R` in its
  tables (`ClassicalRule`, core-derivations.md); `every_label` pins them
  in the snapshots `first_order_classical.*` (`pin` takes anything that
  is a `Drawable`).
- **The Rocq export of first-order proofs** (`export/rocq/deduxit.rs`,
  `Fo`): a forest with a binder goes to deduxit's library (the default
  kernel; an explicit NanoYalla answers `Unsupported::Quantifiers`, as
  the disproof writer does for the count equation of a sequent with a
  binder), stated over
  the first-order development (`rocq.md`) with
  `DEDUXIT_FIRST_ORDER_PRELUDE` or `DEDUXIT_FIRST_ORDER_TWO_SIDED_PRELUDE`,
  `(symbol := string)` and the optional rules by module
  (`Calculus.classical`, `qualified`'s record, `Intuitionistic.affine`).
  A forest without a binder, a ground first-order one included, keeps
  the propositional writer byte for byte (atoms by their canonical
  text).
- **Every formula written is an instance**: `Writer::parts` turns a
  member into its occurrence and frame, and `Fo::write_formula` writes
  the occurrence with a bound variable below the binders it entered as
  `bound i` and the others as its frame's terms (innermost first, as the
  de Bruijn index counts); a frame holds closed terms, so a substituted
  term needs no shift. `Fo::write_term` walks a term on its own stack
  (a search's witness nests as deep as its bindings). Children of a
  principal instance share its frame; a `∀`/`∃` step names the body of
  its principal formula written at depth 1 (its bound variable `0`) and
  the term its body is opened with, the innermost of the body member's
  frame, which `body` finds as the one member of the premise the
  conclusion lacks (both sorted). An eigenvariable is written by its
  number (`Eigen::get`), the same in every node, so a renamed copy of
  cut elimination keeps its own. Members are compared as members, not
  occurrences, where instances of one occurrence differ (the contexts of
  `⊤R` and `0L`, the quests).
- `first_order_certificates` (`core/tests/export.rs`) pins a certificate
  of every committed first-order proof the checker accepts as
  `deduxit/first_order_*.v`, which the `rocq-deduxit` check compiles.

