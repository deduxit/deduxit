# deduxit: the reference

> **dēdūxit** [deːˈduːk.sɪt] *Latin, verb*: "it has derived", the perfect of *dēdūcō*, to lead down, derive.

deduxit is a collection of logic suites: it decides, checks and proves
sequents of ordinary logic (classical, intuitionistic and minimal,
propositional and first-order), of linear logic and of propositional
modal logic in the systems from K to S5, checks lambda-terms and finds
a type's terms, and checks derivations in calculi given as rule files.
This reference covers the `deduxit`
command (its flags, formats, JSON forms and exit statuses), then the
Rust library, the WebAssembly bindings and the Rocq library.

Every example is a real call with its real output; only the times vary.
`deduxit COMMAND -h` shows the common flags and `deduxit COMMAND --help`
every flag. A flag that sets a key of the settings file names the key in
parentheses there. The manual, <https://deduxit.github.io/deduxit/manual/>,
says the same at more length and has the benchmarks.

Contents:

1. Running it
2. Writing a sequent
3. Choosing the logic
4. Deciding a sequent: `prove linear`
5. Why unprovable, why unknown
6. Limits and the search
7. Output formats
8. JSON forms
9. Checking a proof: `check`
10. Step by step: `interact linear`
11. A sequent alone: `seq`
12. Many sequents in one call
13. Ordinary and modal logic
14. Cyclic linear logic and the Lambek calculus
15. Settings files and styles
16. The Rust library
17. The web bindings
18. Rocq certificates and the Rocq library
19. Mistakes to avoid

## 1. Running it

Install the command `deduxit` with `cargo install --locked deduxit-cli`,
or run it without installing with `nix run github:deduxit/deduxit -- ARGS`.
Each GitHub release also has it prebuilt for Linux (an archive, and
`.deb`, `.rpm` and Arch Linux packages), macOS and Windows; the manual's
installation chapter says how to install each.

The commands:

- `prove ordinary`, `prove linear` and `prove modal` decide a sequent
  (sections 4 to 7 and 13), or many (section 12);
- `check` checks a proof or a refutation (section 9);
- `eliminate` eliminates the cuts of a proof (section 10);
- `interact ordinary`, `interact linear` and `interact calculus` prove a
  sequent step by step (sections 10 and 13);
- `seq print` and `seq json`, each with its suite, and `seq fragment`
  show a sequent (section 11);
- `grade` grades an answer to a problem (section 9);
- `workspace` keeps a sequent and what is made from it (section 11);
- `seq translate`, `seq normalize`, `interpolate`, `herbrand` and
  `resolve` transform an ordinary sequent or refute its clauses
  (section 13);
- `term check`, `term inhabit` and `term enumerate` work with
  lambda-terms (section 4);
- `completions SHELL` writes a shell's completion script (bash, zsh,
  fish, elvish, powershell, nushell, or a carapace spec), and `man DIR`
  the man pages, a page per command and suite.

Every command's `--help` ends with an example that runs and the
manual's chapter on it. `--ill-syntax` is on the commands of linear
logic alone, and `--net`, `--lambda`, `--compact` and `--classical-sides`
where a proof of linear logic or a derivation of LJ is drawn, so not
under `prove modal`.

The exit status is the same for every command:

| status | `prove linear` | `check` | `interact linear` |
|---|---|---|---|
| 0 | provable (`valid` in ordinary and modal logic) | valid proof | the session ended with a checked proof |
| 1 | unprovable (`not valid`) | invalid proof | it ended without one |
| 2 | an error: bad input, a flag that does not apply, an engine forced on a sequent it cannot search | an error | the session could not start or read its input |
| 3 | unknown: a time limit, a bound, a limit or Ctrl-C ended the search | a limit gave the check up | |

A batch exits with its worst entry: an error (2) before unknown (3)
before unprovable (1) before proved (0). A reader that closes the pipe
early (`| head -1`) changes no status. The first Ctrl-C stops the
search, whose verdict is then unknown; a second one ends the command
with status 130.

```console
$ deduxit prove linear -q "A |- A"; echo "exit $?"
provable (MLL, classical, focus engine)
exit 0
$ deduxit prove linear --engine net "A & B |- A"; echo "exit $?"
error: proof nets exist for MLL without units only, not for ALL
exit 2
$ echo '{"version":1,"sequent":{"terms":[{"V":0},{"V":1}],"roots":[0,1],"atoms":["A","B"]},"nodes":[{"ax":[0,1]}]}' | deduxit check; echo "exit $?"
invalid proof of ⊢ A, B (classical): node 0 (ax on A, B): the literals are not an atom and its negation
exit 1
$ deduxit prove linear --format json "A * B |- B * A" | deduxit check --work-limit 1; echo "exit $?"
unknown: the proof of ⊢ ~A ⅋ ~B, B ⊗ A (classical) is not checked: the check stopped at node 1 without a verdict on the proof: the call did the most work allowed, 1 unit; raise it with --work-limit N
exit 3
$ echo quit | deduxit interact linear "A |- A"; echo "exit $?"
exit 1
```

## 2. Writing a sequent

A sequent is `A, B |- C, D` (or with `⊢`). Either side may be empty: a
formula alone is `|- A`. Quote the sequent for the shell.

| connective | ASCII | Unicode |
|---|---|---|
| tensor | `A * B` | `A ⊗ B` |
| par | `A par B`, `A \| B` | `A ⅋ B` |
| with | `A & B` | |
| plus | `A + B` | `A ⊕ B` |
| linear implication | `A -o B` | `A ⊸ B` |
| negation | `~A`, `A^` | |
| exponentials | `!A`, `?A` | |
| units | `1`, `bot`, `top`, `0` | `⊥`, `⊤` |
| quantifiers | `forall x. A`, `exists x. A`, `forall x y. A` | `∀x. A`, `∃x. A` |
| predicates | `p(x, f(a))` | |
| equality | `s = t`, `s != t` | `s ≠ t` |

Binding, tightest first: `A^`, then `~ ! ?`, then `*`, `|`, `&`, `+`,
and last `-o`, which groups to the right. A quantifier binds loosest and
reaches right as far as it can (to `)`, `,`, `|-` or the end), so
`forall x. p(x) -o q(x)` is `∀x. (p(x) ⊸ q(x))`.

### Atoms and quantifiers

An atom is an identifier, or a predicate applied to terms in brackets.
An identifier is a letter or `_`, then letters, digits, `_` and
superscript or subscript digits and letters (`p₁`, `A²`, `xᵢ`; `p₁` and
`p1` are two names). Any name may be written in double quotes,
`"alpha"`, which is the name `alpha`; a keyword (`par`, `top`, `bot`,
`forall`, `exists`, and `true`, `false` in ordinary logic) is refused
quoted too, and printing writes no quotes. In a lambda-term a subscript
digit after a variable's name (in System F, a type's name too) is the
digit: `x₁` is `x1`.

```console
$ deduxit seq print linear '"alpha", p₁ |- p₁ * A²'
⊢ ~alpha, ~p₁, p₁ ⊗ A²
```

Inside the brackets, an identifier that an enclosing quantifier binds is
its variable; any other identifier is a constant, or a function symbol
before a bracket. Each symbol has one arity throughout, a name is a
predicate or a function symbol but not both, and no variable is free.
`s = t` is the atom of the predicate `=`, written between its terms,
`s != t` its negation; in linear logic it has no axioms. A sequent with
arguments and no quantifier is propositional, and every engine decides
it.

What each command does with a sequent that has a quantifier:

- JSON reads and writes it at wire level 7 (section 8), and `check`
  checks its proofs (section 9).
- `prove linear` decides it in the classical modes (`mix` and `affine`
  too) with the focused engine, and in the intuitionistic ones with the
  two-sided engine. MLL1 and MALL1 are decided, and a
  sequent with `!` and `?` within the copy bound.
- The search leaves the witness of an `∃` open and fills it in by
  unification where an axiom matches two atoms. The proof names every
  witness.
- The memo and the loop check know a sequent by its instances, so a `!`
  hypothesis that leads back to where it started is refuted.
  `--memo-limit 0` switches both off.
- `--jobs` shares the choices nearest the root among threads, where no
  rule around them may ask for another witness.
- `--stats` adds the unifications tried and the metavariables bound (in
  JSON `unifications` and `bindings`, written only where not zero).
- `interact linear` proves it step by step with the quantifier rules (section
  10), and `--format rocq` certifies its proofs in the Rocq library's
  first-order development (section 18).
- The proof-net outputs (`--net`) refuse it with an error, exit status 2.

```console
$ deduxit seq print linear "forall x. p(x) -o q(x), p(a) |- exists y. q(y)"
⊢ ∃x. (p(x) ⊗ ~q(x)), ~p(a), ∃y. q(y)
$ deduxit seq fragment "forall x. p(x) |- p(a)"
MLL1
$ deduxit prove linear "forall x. p(x) |- p(a)"; echo "exit $?"
provable (MLL1, classical, focus engine)
  ───────────── ax
  ⊢ p(a), ~p(a)
───────────────── ∃
⊢ ∃x. ~p(x), p(a)
exit 0
$ deduxit prove linear -q "forall x. exists y. r(x, y) |- exists y. forall x. r(x, y)"; echo "exit $?"
unprovable (MLL1, classical, focus engine): the search was exhaustive
exit 1
$ deduxit prove linear --mode intuitionistic "forall x. p(x) |- p(a)"
provable (IMLL1, intuitionistic, two-sided engine)
  ─────────── ax
  p(a) ⊢ p(a)
─────────────── ∀L
∀x. p(x) ⊢ p(a)
```

### The one-sided sequent

The search works on the one-sided sequent: `Γ ⊢ Δ` becomes `⊢ ~Γ, Δ` in
negation normal form, and `A -o B` becomes `~A par B`. `seq print linear` shows
it:

```console
$ deduxit seq print linear "A * B -o C |- A -o B -o C"
⊢ (A ⊗ B) ⊗ ~C, ~A ⅋ (~B ⅋ C)
```

### Reading a file

`--file PATH` (or `-f`; `-` is standard input) reads the sequent from a
file. Its extension gives its kind, unless `--input-format` names
another:

- `.p`: a problem of the LLTP library (under `prove ordinary`, a TPTP
  problem);
- `.spec`: a coverability problem in the format of the Mist tool, always
  decided in affine mode;
- `.json`: a sequent in JSON (section 8);
- anything else: the text syntax, which may span lines.

Two limits refuse a sequent before anything unfolds it, with exit
status 2. By default a sequent has at most `--occurrence-limit 50000000`
subformula occurrences (`none` lifts it), and its atoms' arguments
unfold to at most `--term-limit 50000000` first-order terms.

## 3. Choosing the logic

`prove`, `interact`, `seq print` and `seq json` name the suite right
after the verb: `ordinary` or `modal` (section 13), `linear`, and for
`interact` also `calculus`, a calculus given as data (section 16). Each
suite names its member by one flag, with a default:

| suite and flag | logic |
|---|---|
| `ordinary --logic classical\|intuitionistic\|minimal` | ordinary logic, propositional and first-order, classical by default (section 13) |
| `linear --mode classical` | classical linear logic, the default |
| `linear --mode intuitionistic` | intuitionistic linear logic: hypotheses left of `⊢`, exactly one formula right of it, in its own syntax (`⊗ ⊸ & ⊕ !`, `1 ⊤ 0`); `~`, `^`, `par`, `\|`, `?` and `bot` are refused with what to write instead, unless `--ill-syntax one-sided` reads the classical syntax as the one-sided sequent it stands for |
| `linear --mode affine` | a hypothesis may go unused (weakening); `intuitionistic-affine` is intuitionistic affine logic |
| `linear --mode mix` | the Mix rule, which proves `⊢ Γ, Δ` from `⊢ Γ` and `⊢ Δ`; `affine-mix` with weakening too |
| `linear --mode cyclic` | cyclic linear logic, unit-free MLL in a fixed order (section 14) |
| `linear --mode lambek` | the Lambek calculus, `lambek-star` for L* (section 14) |
| `modal --system K` | modal logic in a system from K, the default, to S5 |

deduxit detects the fragment (MLL, MLL with units, ALL, MALL, MELL, LL,
and IMLL to ILL in intuitionistic mode), and the fragment picks the
engine. `seq fragment` names it:

```console
$ deduxit seq fragment "A & B |- 1"
MALL
$ deduxit seq fragment --mode intuitionistic "A & B |- 1"
IMALL
```

In intuitionistic mode, a classical symbol or a second formula right of
`|-` is an error that says what to write instead:

```console
$ deduxit prove linear --mode intuitionistic "|- ~A par B"
error: cannot parse the sequent
  |- ~A par B
     ^ unexpected "~"
  intuitionistic linear logic has no negation: write a negated formula on the other side of |- (A |- B, not |- ~A, B), and ~A par B as A -o B; --ill-syntax one-sided reads the classical syntax
$ deduxit prove linear --mode intuitionistic "A |- B, C"
error: not an intuitionistic sequent: an intuitionistic sequent has exactly one formula right of ⊢, not 2: write the hypotheses left of ⊢
```

Classical linear logic proves more than intuitionistic linear logic, for
example with `0`:

```console
$ deduxit prove linear -q "((A * top) & (B * top)) -o 0 |- (A -o C) + (B -o C)"
provable (MALL, classical, focus engine)
$ deduxit prove linear --mode intuitionistic -q "((A * top) & (B * top)) -o 0 |- (A -o C) + (B -o C)"
unprovable (IMALL, intuitionistic, two-sided engine): the search was exhaustive
```

## 4. Deciding a sequent: `prove linear`

`deduxit prove linear SEQUENT` prints the verdict line and, for a provable
sequent, a derivation. The proof checker, which shares no code with the
search, has passed every proof before it is printed. The verdict line is
`provable`, `unprovable` or `unknown`, then in parentheses the fragment,
the mode and the engine, and after a colon the reason.

```console
$ deduxit prove linear "A, A -o B |- B"
provable (MLL, classical, focus engine)
─────── ax   ─────── ax
⊢ ~A, A      ⊢ ~B, B
──────────────────── ⊗
  ⊢ ~A, A ⊗ ~B, B
$ deduxit prove linear --mode intuitionistic "A -o B -o C, A * B |- C"
provable (IMLL, intuitionistic, two-sided engine)
           ───── ax   ───── ax
           B ⊢ B      C ⊢ C
───── ax   ──────────────── ⊸L
A ⊢ A        B ⊸ C, B ⊢ C
───────────────────────── ⊸L
  A ⊸ (B ⊸ C), A, B ⊢ C
  ────────────────────── ⊗L
  A ⊸ (B ⊸ C), A ⊗ B ⊢ C
```

A classical derivation is one-sided. `--classical-sides two` draws it
two-sided, as the sequent was written: the rules are named by side
(`⊗L`, `⅋R`, …), and a step `~L` or `~R` moves a formula where a negation
was written. A first-order derivation then has `∀L`, `∀R`, `∃L` and `∃R`,
with its instances written out. Intuitionistic derivations are always
two-sided.

```console
$ deduxit prove linear --classical-sides two "A par B |- ~(~A * ~B)"
provable (MLL, classical, focus engine)
───── ax   ───── ax
A ⊢ A      B ⊢ B
──────────────── ⅋L
  A ⅋ B ⊢ A, B
  ───────────── ~L
  A ⅋ B, ~A ⊢ B
 ─────────────── ~L
 A ⅋ B, ~A, ~B ⊢
 ──────────────── ⊗L
 A ⅋ B, ~A ⊗ ~B ⊢
────────────────── ~R
A ⅋ B ⊢ ~(~A ⊗ ~B)
```

What `prove linear` prints:

- `-q` (`--quiet`) prints the verdict line alone.
- `--stats` adds the search's counters, a line each, and the time.
- `--no-check` reports a proof without running the checker. With the
  check, a proof the checker rejects is an error (exit status 2), never a
  verdict.
- On a terminal, the text tree is printed only if it fits the screen.
  `--tree always` prints it whatever its size, and `--tree never` leaves
  it out. Into a file or a pipe it is always written.

### Engines

`--engine NAME` picks the engine. The default is `--engine auto`, the
engine the fragment and the mode call for.

| engine | searches |
|---|---|
| `focus` | focused sequent search, every classical fragment, with or without units, Mix, exponentials and weakening |
| `two-sided` | the same for every intuitionistic fragment |
| `net` | proof-net search, MLL without units, with or without Mix, and IMLL without units by its embedding; the engine of the cyclic mode |
| `additive` | two additive-only formulas, in every mode |
| `horn` | the markings of a Petri net, for Horn programs (atoms, implications between tensors of atoms, such implications under `!`, one goal that is a tensor of atoms): reachability in linear mode, coverability in affine mode |
| `essential` | essential nets, IMLL without units; the engine of the Lambek calculus, elsewhere only when named |
| `inverse` | the focused inverse method, a forward search from the axioms, in every mode but the cyclic and Lambek ones; it runs by itself only when named |

`--engine auto` also gives the inverse method turns beside the default
engine, on intuitionistic goals with an exponential and under Mix. On
unit-free MLL without weakening whose atoms occur once with each sign,
an engine that stops at its recursion or memory limit hands the sequent
over: to the inverse method after the memory limit in classical mode
without Mix, to the net engine otherwise.

`--fragment NAME` (`mll`, `mll-with-units`, `all`, `mall`, `mell`, `ll`,
and `mll1` to `ll1` with quantifiers; the names the JSON writes, in kebab
case) searches in that fragment instead of the detected one. A sequent outside
it is an error.

### The lambda-term: `--lambda`

`--lambda` prints the program an intuitionistic proof is: its typing
judgement, on a line after the derivation.

- A proof in `--mode intuitionistic` is a term of the linear lambda
  calculus of Benton, Bierman, de Paiva and Hyland (Bierman's thesis,
  UCAM-CL-TR-346, chapter 3); in `intuitionistic-affine`, a term of its
  affine variant.
- A derivation of LJ (`prove ordinary --logic intuitionistic` or
  `minimal`) is a simply
  typed term, with `¬A` read as `A → ⊥`.
- A cut is a redex `(λx:A. N) M`.
- A proof with no term (classical, Mix, cyclic, Lambek, first-order, LK)
  gets `no lambda-term:` and the reason.

`--lambda-notation ascii` writes the term in ASCII, and `--lambda-types`
types every binder, and `inl`, `inr`, `false` and `abort` by a subscript
(`lambda.notation`, `lambda.types`). `check --lambda`
and the session command `lambda` print the same. LaTeX, Typst, SVG, PNG
and PDF write the judgement under the conclusion. JSON adds the key
`lambda`: the term's document (wire level 23: its nodes, types and
variables) with `text` and `judgement`, or `error`.

```console
$ deduxit prove linear --mode intuitionistic --lambda --tree never "|- a -o b -o a * b"
provable (IMLL, intuitionistic, two-sided engine)
lambda-term: ⊢ λx. λy. x ⊗ y : a ⊸ (b ⊸ (a ⊗ b))
$ deduxit prove ordinary --logic intuitionistic --lambda --tree never "|- (a -> b) -> (b -> c) -> a -> c"
valid (intuitionistic logic by the SAT solver)
lambda-term: ⊢ λf. λg. λx. g (f x) : (a → b) → ((b → c) → (a → c))
$ deduxit prove linear --mode intuitionistic --lambda --tree never "a & b |- b & a"
provable (IALL, intuitionistic, additive engine)
lambda-term: x : a & b ⊢ ⟨snd(x), fst(x)⟩ : b & a
```

### Terms you write: `term`

`deduxit term check TERM` reads a term of the simply typed lambda
calculus (`--calculus linear` or `affine` for the others), written as
`--lambda-types` prints one, every `λ` with its variable's type, and
prints `well typed` and the judgement, or `ill typed:` and why (exit 1).
`deduxit term inhabit TYPE` takes a formula of ordinary logic as the type
(formulas left of `⊢` are free variables), decides it in intuitionistic
logic and prints a checked term, or `empty` with the countermodel (exit
1). `deduxit term enumerate TYPE` lists the type's terms up to
βη-equality, as long normal forms, and counts them: `exactly N`,
`infinitely many`, or `at least N` when `--depth N` (8) or a limit cut the
search;
`--max-terms N` (32) bounds the list. It refuses a type with `\/`,
`false` or `~`. `--format json` writes the term's document with
`typing`, or a document at wire level 24.

An untyped term has variables, `λ` and application alone (`\x. x x`;
names no `λ` binds are free variables): `--calculus untyped`,
`untyped-linear` or `untyped-affine`, where `term check` prints `well
formed` or `ill formed:` and why. `deduxit term reduce TERM` (untyped by
default) reduces a term by β step by step and prints each term with its
redex after `β:`, then `normal form after N steps`, or `not finished
after N steps` at `--steps N` (1000) or `--node-limit N` (100000):
an untyped term need not have a normal form. `--strategy
applicative-order` takes the leftmost innermost redex in place of the
leftmost outermost. `--timeout`, `--memory-limit` and `--work-limit`
bound `term reduce`, `term check` and `term infer` as they bound a
search. Exit 0 at the normal form or a `--steps` given, 3 at the default
bound or a limit. `deduxit term infer TERM` prints an untyped term's
principal simple type, the term with every `λ` typed, or `no simple
type:` and the equation that cannot hold (exit 1).

System F: `--calculus system-f` (over the simple calculus),
`system-f-linear` or `system-f-affine` adds types `forall X. A` (`∀X.
A`), the type abstraction `/\X. M` (`ΛX. M`) and the type application
`M [A]`. Every type abstraction and application is written and every
`λ` typed: `term check` checks and infers nothing (type inference is
undecidable there), and a `λ` without its type is an error (exit 2). A
name in a type is the nearest `forall` or `/\` variable of its name,
else an atom; types equal up to bound names are one, and a `∀` whose
name would capture another variable is printed with an index (`∀Y₁`).
`ΛX. M` is refused where a variable bound outside it has `X` in its
type. `term reduce --calculus system-f` reduces `(/\X. M) [A]` too.
JSON terms of System F are at wire level 32: the types `forall`
(`variable`, `body`), `bound` (`index`) and `variable`, the nodes
`type_lambda` and `type_apply`, and `type_variables`.

```console
$ deduxit term check '\x:a. \y:b. x'
well typed
⊢ λx:a. λy:b. x : a → (b → a)
$ deduxit term inhabit 'a /\ b -> b /\ a'
inhabited
⊢ λx:(a ∧ b). ⟨snd(x), fst(x)⟩ : (a ∧ b) → (b ∧ a)
$ deduxit term enumerate 'a -> a -> a'
exactly 2 terms
λx:a. λy:a. x
λx:a. λy:a. y
$ deduxit term reduce '(\x. \y. x) a b'
(λx. λy. x) a b
  β: (λx. λy. x) a
(λy. a) b
  β: (λy. a) b
a
normal form after 2 steps
$ deduxit term infer '\f. \x. f (f x)'
principal type
⊢ λf:(a → a). λx:a. f (f x) : (a → a) → (a → a)
$ deduxit term check --calculus system-f '/\X. \x:X. x'
well typed
⊢ ΛX. λx:X. x : ∀X. X → X
$ deduxit term reduce --calculus system-f 'y:a |- (/\X. \x:X. x) [a] y'
(ΛX. λx. x) [a] y
  β: (ΛX. λx. x) [a]
(λx. x) y
  β: (λx. x) y
y
normal form after 2 steps
```

## 5. Why unprovable, why unknown

### Unprovable

An unprovable verdict gives its reason. The JSON `refutation` holds the
same, tagged by `kind`:

| `kind` | the verdict line says |
|---|---|
| `unbalanced` | an atom's literals cannot all meet their duals in axioms |
| `one_sided` | the same, counted outside the exponentials |
| `unbalanced_symbol`, `one_sided_symbol` | the same for a predicate with a bound variable in one of its atoms, every atom of it counted together (`"symbol"` its index) |
| `equation` | the count equation of the multiplicatives fails |
| `state_equation` | a Horn program's state equation has no solution: weights for the atoms that no clause raises and the goal needs raised |
| `classical` | the sequent is false read classically, with the atoms' values: no provable sequent is |
| `saturated` | the inverse method's saturated set, closed under the rules, lacks the goal |
| `basis` | in affine mode, the Horn engine's backward search saturated: no marking of its basis (`"markings"`, atoms and classes of clauses used once with counts) is at most the initial one |
| `exhausted` | the search was exhaustive |

For a sequent written with formulas left of `⊢`, the counts speak of its
sides; a negated formula or an implication's antecedent counts on the
other side. Where a hypothesis is the atom left over and nothing is
missing on the right, the line adds that `--mode affine` lets a
hypothesis go unused.

```console
$ deduxit prove linear -q "A, B |- A"
unprovable (MLL, classical, focus engine): B on the left has no B on the right to meet in an axiom; with --mode affine, an unused hypothesis is allowed
$ deduxit prove linear "|- A par B, ~A, ~B"
unprovable (MLL, classical, focus engine): the count equation fails: a provable one-sided sequent of MLL has exactly #⊗ − #⅋ − #1 + #⊥ + 2 formulas, here 0 − 1 − 0 + 0 + 2 = 1, and this one has 3
$ deduxit prove linear -q "!(A -o A * A), !(A -o B), !(B * B -o C), A |- C * ?D"
unprovable (MELL, classical, focus engine): the classical reading is false where A, B and C are true and every other atom false (! and ? erased, ⊗ and & as and, ⅋ and ⊕ as or, 1 and ⊤ true, ⊥ and 0 false), and every provable sequent reads as a tautology
$ deduxit prove linear -q "!(a -o a * a), !(b * b -o c), a, b |- c"
unprovable (MELL, classical, horn engine): the state equation of the Petri net has no solution, so no firing of its clauses yields the goal's atoms: weighting each a by −2, b by 1 and c by 2, no clause that can fire raises the weighted count of the atoms, and the goal asks it raised
```

The classical refutation runs after a search that did not prove the
sequent, within `--classical-work N` formulas evaluated. The default is
`--classical-work 67108864`, and `0` switches it off. It runs past the
time limit, within that bound. It can turn an unknown search into
unprovable, and it never changes a verdict the search gave.

### Unknown

Unknown means a limit ended the search before it decided. It is not
unprovable. MELL has no known decision procedure and full linear logic
is undecidable, so with `!` or `?` the search deepens a bound on how
often a `?` formula is copied on one branch.

The line says which limit ended the search, after how long, at which
copy bound, and which flag raises the limit. The JSON `reason` is tagged
by `kind`: `stopped`, `copy_bound`, `memory_limit`, `work_limit`,
`recursion_limit`, `index_limit`, `unchecked`, and for a first-order
search `witness_depth`, `instances` and `incomplete` (an ordinary
first-order sequent whose image has no proof: the embedding may miss
proofs there; or one the connection prover searched to the end with
variables in it), the connection prover's `path_length` (raise it
with `--path-length N`), and the model search's `model_size` and
`kripke_size` (raise them with `--model-size N` and `--model-worlds N`).

```console
$ deduxit prove linear -q --copies 1 "!(A & B) |- A * B"
unknown (LL, classical, focus engine): the copy bound of 1 was reached after 3.56ms; raise it with --copies N, or lift it with --copies none to deepen it while the time limit lasts
$ deduxit prove linear --memory-limit 100 "|- (a & b) + (a & c), ~a par (~b & ~c)"
unknown (MALL, classical, focus engine): the memory limit of 100 B was reached after 32.28µs; raise it with --memory-limit SIZE
```

A time limit's line says at which copy bound the search was:

<!-- readme-check: machine -->
```console
$ deduxit prove linear -q --timeout 1s --classical-work 0 "!(A -o A * A), !(A -o B), !(B * B -o C), A |- C * ?D"; echo "exit $?"
unknown (MELL, classical, focus engine): the time limit of 1s was reached at a copy bound of 46; --timeout DURATION gives the search longer
exit 3
```

## 6. Limits and the search

A search that reaches a limit on its time, copies, memory, work,
recursion, witnesses or instances is unknown (exit status 3).

| flag | default | what it bounds |
|---|---|---|
| `--timeout DURATION` | `2s` | the whole command, reading included (`500ms`, `10s`, `2m`, `1h`, `none`) |
| `--copies N` | `none` | how often a `?` formula may be copied on one branch; by default the bound deepens until the search decides or the time is up |
| `--forward-copies N` | `30` | the forward search's copy bound on a Horn program, under `--copies` |
| `--memory-limit SIZE` | `1GiB` | the search's memory (`512MiB`, `4GiB`, `none`) |
| `--work-limit N` | `none` | units of work: the same verdict on every machine |
| `--recursion-limit N` | `2048` | the nesting of rules on one branch |
| `--memo-limit N` | `1048576` | the decided sequents remembered at once; a full memo is emptied, which never changes a verdict |
| `--classical-work N` | `67108864` | the classical refutation after the search (section 5) |
| `--witness-depth N` | `64` | the deepest term a first-order search fills a witness in with |
| `--instances N` | `65536` | the instances of quantified formulas a first-order search holds at once |
| `--path-length N` | `none` | the longest active path the connection prover searches with; `none` deepens while the time limit lasts |
| `--model-size N` | `none` | the most elements of a structure the model search tries; `none` tries larger ones while the time limit lasts |
| `--model-worlds N` | `none` | the most worlds of a Kripke model the model search tries in intuitionistic and minimal logic; `none` tries more while the time limit lasts |
| `--derivation-limit SIZE` | `64MiB` | the derivation drawn: a linear proof's is not built above it, and a derivation of LK or LJ is built and checked within `--memory-limit` and not drawn above it (the tableau method builds its tableau within it); the verdict stands either way |
| `--occurrence-limit N` | `50000000` | the sequent's subformula occurrences; a larger sequent is refused, exit status 2 |
| `--term-limit N` | `50000000` | the first-order terms the sequent's atoms unfold to, and a proof's instance table; past it, refused |

### Threads

One thread searches first. The default is `--pool-after 100ms`: after
that, the machine's other threads join it. `-j N` (`--jobs`) uses N
threads from the start. `--deterministic` runs one thread throughout.

For the same verdict on every machine, bound the search with `--work-limit
N` or `--copies N` and lift the time limit with `--timeout none`.
`--deterministic` also makes the proof and `--stats` the same on every run.

```console
$ deduxit prove linear -q --deterministic --stats "!(a * a -o b), !(b * b -o c), !(c * c -o d), a, a, a, a, a, a, a, a |- d"
provable (MELL, classical, horn engine)
markings reached: 7
markings met again: 0
markings kept: 7
units of work: 6
time: 45.06µs
```

### Bias

`--bias auto|rarer|factors` chooses how the focused engines pick each
atom's positive literal. It changes the search, never what is provable.

## 7. Output formats

`--format text|json|latex|typst|svg|png|pdf|rocq` names the format
(`--format tex` is read as `latex`). Without it, `--output FILE` (`-o`)
takes the format its extension names: `.txt`, `.json`, `.tex`, `.typ`,
`.svg`, `.png`, `.pdf` or `.v`. `-o -` is standard output.

A file is made only when it holds a derivation or a net, and in JSON
always. For an unprovable sequent the verdict goes to standard error and
no file is made. PNG and PDF are never written to a terminal.

- `latex`: the verdict as a comment, then a proof tree for the ebproof
  package, with the connectives of cmll and amssymb.
- `typst`: a proof tree for the curryst package, or, for a high tree,
  in deduxit's own layout (`--style layout=deduxit` asks for it always).
- `svg`, `png`, `pdf`: the derivation drawn, set in Euler Math unless
  `--font stix-two|garamond|asana|new-computer-modern` names another.
- `rocq`: a certificate (section 18).

Three flags change any format:

- `--standalone` writes a document that compiles on its own (latex,
  typst, rocq).
- `--no-verdict` leaves the verdict line out.
- `--compact always|auto|never` draws a run of one structural rule as
  one inference with a starred label (`?w*`).

```console
$ deduxit prove linear --mode intuitionistic --format latex "A, A -o B |- B"
% provable (IMLL, intuitionistic, two-sided engine)
\begin{prooftree}
\infer0[$\mathrm{ax}$]{A &\vdash A}
\infer0[$\mathrm{ax}$]{B &\vdash B}
\infer2[$\multimap\mathrm{L}$]{A, A \multimap B &\vdash B}
\end{prooftree}
$ deduxit prove linear --output proof.svg "A, A -o B |- B"
$ deduxit prove linear --mode intuitionistic --output proof.pdf "1, A & B, B -o C |- C"
provable (IMALL, intuitionistic, two-sided engine)
```

### Proof nets: `--net`

`--net` writes the proof net instead of the derivation. It takes MLL
without units (with or without Mix), and MELL without units with
`!`-boxes, classical or intuitionistic.

- As text: the sequent, the axiom links as pairs of literals with their
  positions, and the correctness criterion's verdict.
- As `json`: the net's document.
- As `svg`, `png` or `pdf`: the net drawn.

```console
$ deduxit prove linear --net "|- A * B, C * (~A par ~B), ~C"
provable (MLL, classical, focus engine)
⊢ A ⊗ B, C ⊗ (~A ⅋ ~B), ~C
A[1] — ~A[6]
B[2] — ~B[7]
C[4] — ~C[8]
proof net (the correctness criterion holds)
$ deduxit prove linear --engine net "A & B |- A"
error: proof nets exist for MLL without units only, not for ALL
```

## 8. JSON forms

### Sequents

Every document carries `version`, its wire level. A sequent in JSON has
these keys:

- `atoms`: the atoms' names. Terms refer to an atom by its index.
- `terms`: `{"V": i}` is atom `i` and `{"D": i}` its dual. Every other
  term is an object of one key that names earlier terms by index
  (`{"⊗": [0, 1]}`, `⅋`, `&`, `⊕`, `{"!": 2}`, `{"?": 2}`). A unit is
  its symbol (`"1"`, `"⊥"`, `"⊤"`, `"0"`).
- `roots`: the formulas, in order.
- `antecedents`: how many of the roots stood left of `⊢`.

`seq json linear --mode intuitionistic` writes the intuitionistic form, with `hypotheses` and
`goal` in place of `roots`.

```console
$ deduxit seq json linear "A |- A"
{"version":1,"terms":[{"D":0},{"V":0}],"roots":[0,1],"atoms":["A"],"antecedents":1}
$ deduxit seq json linear --mode intuitionistic "A * B -o C |- A -o B -o C"
{"version":5,"terms":[{"V":0},{"V":1},{"⊗":[0,1]},{"V":2},{"⊸":[2,3]},{"⊸":[1,3]},{"⊸":[0,5]}],"atoms":["A","B","C"],"hypotheses":[4],"goal":6}
```

### Outcomes and proofs

`prove linear --format json` writes the outcome, with these keys:

- `verdict`: `proved`, `unprovable` or `unknown`;
- `checked`, for a proof: whether the checker passed it;
- `refutation` for an unprovable sequent, `reason` for an unknown one
  (section 5);
- `fragment`, `mode`, `engine`, and `statistics` (the counters by name);
- for a proof, its `sequent` and `nodes`, so that `check` reads the
  outcome as a proof.

A node is one rule instance. Premises come before conclusions, and the
root is last. `{"ax": [x, y]}` is an axiom on two literals, `{"⊗": [o,
l, r]}` a rule on occurrence `o` with its two premises' indices, and
`{"⅋": [o, p]}` one with one premise. An occurrence is a subformula's
number in the sequent's numbering.

A proof with a cut (from `interact linear`'s `cut`) is at wire level 6. Its
sequent's `cuts` name the cut formulas, numbered after the sequent's
own, and a cut is `{"cut": [a, l, r]}`.

```console
$ deduxit prove linear --format json "A |- A"
{"version":1,"deduxit":"…","verdict":"proved","checked":true,"fragment":"MLL","mode":"classical","engine":"focus","statistics":{"nodes":1,"memo_hits":0,"memo_entries":1,"splits":0,"links":0,"tests":0,"copies":0,"forward_copies":0,"work":16},"sequent":{"terms":[{"D":0},{"V":0}],"roots":[0,1],"atoms":["A"],"antecedents":1},"nodes":[{"ax":[0,1]}]}
$ deduxit prove linear --format json "A |- B"
{"version":1,"deduxit":"…","verdict":"unprovable","refutation":{"kind":"unbalanced","atom":0,"least":-1,"most":-1},"fragment":"MLL","mode":"classical","engine":"focus","statistics":{"nodes":1,"memo_hits":0,"memo_entries":1,"splits":0,"links":0,"tests":0,"copies":0,"forward_copies":0,"work":16},"sequent":{"terms":[{"D":0},{"V":1}],"roots":[0,1],"atoms":["A","B"],"antecedents":1}}
```

### Errors

An error of the library, in a batch record, in `check`'s JSON or from
the web bindings, is `{"code", "kind", "message", "setting", "details"}`.
`code` is the stable reason to branch on. `setting` is the settings key
of the bound that refused the call, where a bound did. A refused step
has the code `step` in every session, and its `details` say why as
fields: `kind` for the step's error, and for a
witness that is no term, an axiom that cannot fill a witness
(`binding`) and a step of a calculus given as data or of a refutation
by hand, `fault` and the fault's own fields, such as `{"fault":
"unknown_symbol", "name": "g"}`. A linear session's split and
eigenvariable refusals add `cause`: `twice` or `principal` for a split,
`out_of_scope` or `after_witness` for an eigenvariable.

## 9. Checking a proof: `check`

`deduxit check FILE` (or `--file FILE`, or standard input) reads a proof
as `prove linear --format json` writes it. The checker shares no code with the
search.

- The mode is the one the file's `"mode"` states, or `--mode`'s for a
  file that states none. A `--mode` that names another mode is an error
  that names both, exit status 2.
- `--format json` writes `{"version", "verdict", "mode"}`, with
  `"logic"` in place of `"mode"` for an outcome or derivation of ordinary
  logic (section 13). The verdict is `valid`, `invalid` or `unknown`, with
  the library's `error` for the last two.
- The default time limit is `--timeout 2s`. `--work-limit` and
  `--memory-limit` bound the check too. A check that a limit gives up is
  unknown, exit status 3.
- It takes `prove linear`'s output formats and `--net`.

```console
$ deduxit prove linear --format json "A |- A" | deduxit check --quiet
valid proof of ⊢ ~A, A (classical)
$ deduxit prove linear --format json "A |- A" | deduxit check --format json
{"version":1,"verdict":"valid","mode":"classical"}
```

### Refutations

`check` also checks an unprovable outcome (or a disproof document, which
has the same keys): its refutation (section 5), without the search, in
the mode the file states. The exit status is:

- 0 for a refutation that holds;
- 1 for one that does not (error code `invalid_refutation`);
- 3 for `exhausted`, which only the search vouches for (code
  `uncertified`), and at the time limit.

Every other kind has a check. With `--format rocq`, a refutation that
holds is written as its certificate (section 18).

```console
$ deduxit prove linear --mode intuitionistic --format json "a, a -o b, !(b -o b * c), !(b -o d) |- b * d" | deduxit check --format json
{"version":1,"verdict":"valid","mode":"intuitionistic"}
$ deduxit prove linear --format json "A & B |- A * B" | deduxit check; echo "exit $?"
unknown: the refutation of A & B ⊢ A ⊗ B (classical) is not checked: a refutation of kind `exhausted` rests on the search and has no check
exit 3
```

### Grading an answer: `grade`

`deduxit grade SEQUENT` checks an answer to the problem SEQUENT, read
from `--answer FILE` or standard input. The logic is classical linear
logic by default, or the one `--mode`, `--logic`, `--system` or
`--calculus` names, as `prove` and `interact` name them. The answer's
kind is read from its shape:

- a JSON document: a proof or an outcome as `prove linear --format json` or a
  session's `proof FILE` writes it, a Kripke model that refutes the
  sequent (`prove linear`'s `countermodel`, its `model` for modal logic), or a
  derivation in a calculus given as data;
- a signed tableau (section 13) for `--logic classical`, its first line
  starting with a number;
- otherwise a session script (section 10). It must finish the proof by
  its own steps: `close`, `invertible`, `save` and `load` are refused,
  and `goals`,
  `rules`, `show`, `proof`, `lambda`, `help`, blank lines, `#` comments
  and a Markdown code block's fences are passed over.

A proof or an outcome must be of the problem's sequent, in its logic;
an ordinary outcome that says "not valid" is graded by its countermodel
of the problem's sequent alone, and one too large to check is unknown.
The verdict is `correct` (exit 0), `incorrect` (exit 1, also for an
answer that does not read; for a script, the first line that failed) or
`unknown` (exit 3, a limit stopped the check, or the answer holds
nothing to check, such as a refutation only the search vouches for).
Exit 2 is an error of the
problem or the flags. `--format json` writes `{"version", "verdict",
"answer", "message"}`, `answer` the kind read, and `line` for a script.

```console
$ printf 'apply 0 2 * 0\napply 1 1 ax\napply 2 1 ax\n' | deduxit grade "A, B |- A * B"
correct: the script's 3 commands finish the proof, which checks
$ printf 'apply 0 2 * 0\nclose\n' | deduxit grade "A, B |- A * B"; echo "exit $?"
incorrect: the script's 1 command leaves the proof unfinished; the first that failed: `close` is not part of an answer: every step must be the answer's own, and an answer reads and writes no file (line 2)
exit 1
$ deduxit prove ordinary --logic intuitionistic --format json "~~a -> a" | deduxit grade --logic intuitionistic "~~a -> a"
correct: valid refutation of ⊢ ¬¬a → a (intuitionistic logic): a Kripke model of 4 worlds refutes it at world 0
```

### First-order proofs

A proof of a first-order sequent (wire level 7) adds the steps
`{"∀": [member, eigenvariable, premise]}` and `{"∃": [member, term,
premise]}`, and the key `instances`:

- `members`: each `[occurrence, frame]`, for a member past the
  sequent's occurrences (an occurrence under quantifiers, with the terms
  they were opened with);
- `frames`: each `[parent, term]`, the innermost quantifier's term
  first, `null` past the outermost;
- `terms`: the proof's own terms after the sequent's `fo`, an
  eigenvariable written `{"E": k}`.

`check` holds such a proof to the eigenvariable condition. An
eigenvariable that a `∀` step introduces is introduced by that step
alone, and only witnesses above that step name it. An eigenvariable that
no step introduces is a constant outside the signature. The error names
the eigenvariable that breaks the condition (`eigenvariable a occurs
outside the ∀ step that introduces it`).

```console
$ echo '{"version":7,"sequent":{"terms":[{"D":0},{"∃":0},{"V":1}],"roots":[1,2],"atoms":[{"P":[0,[0]]},{"P":[0,[2]]}],"symbols":[["p",1],["a",0],["f",1]],"fo":[{"B":0},{"F":[1,[]]},{"F":[2,[1]]}],"binders":["x"],"antecedents":1},"nodes":[{"ax":[3,2]},{"∃":[0,2,0]}],"instances":{"members":[[1,0]],"frames":[[null,2]],"terms":[]}}' | deduxit check --quiet
valid proof of ⊢ ∃x. ~p(x), p(f(a)) (classical)
```

## 10. Step by step: `interact linear`

`deduxit interact linear SEQUENT` (or `--file`) starts a session with the
sequent as goal 0. It reads one command per line from standard input.

- A formula is named by its position in its goal, from 0, as `goals`
  lists them.
- A step closes its goal and opens its premises as new goals, with new
  numbers. Each new goal is listed with its own positions (`opened goal
  1: ⊢ 0: ~A, 1: A`); a premise the step closes at once is `closed`.
- In `apply G P RULE [P…]` every position is one of goal G before the
  step. For `⊗`, the further positions are G's other formulas that go to
  the left premise; the rest go to the right. `ax` takes either of its
  two literals.
- A command that fails prints `error: …`, and the session goes on. A
  script that misnumbers a goal therefore goes on failing: read the
  numbers from the output before you write the next step.
- The session exits with 0 when it ends with a checked proof, and with 1
  otherwise.
- At a terminal the session starts by printing its goals and the line
  ``type `help` for the commands, and `quit` to end``; a pipe
  or a script, as a model sends, gets the answers to its commands alone.

| session command | what it does |
|---|---|
| `goals` | the open goals, with the positions of their formulas |
| `rules G P` | the rules that act on formula P of goal G |
| `apply G P RULE [P…]` | applies a rule; for `⊗` or Mix the further positions go to the left premise |
| `apply G P RULE [T]` | `∃R` or `∀L` (`exists` one-sided) with the witness T, or open without one |
| `cut G C [P…]` | cuts goal G on the formula C (quoted if it has blanks): the positions P go to the first premise, which proves C, the others to the second, which uses it |
| `undo` | retracts the last step |
| `invertible on\|off` | applies every invertible rule by itself, or stops doing so |
| `close [G]` | lets the search close goal G, or every open goal |
| `show [--FORMAT] [FILE]` | the derivation so far, open goals included: text, or `--latex`, `--typst`, `--svg`, `--png`, `--pdf` (these two need a FILE) |
| `proof [--FORMAT] [FILE]` | checks the finished proof and prints it or writes it: text, `--json`, `--latex`, `--typst`, `--svg`, `--png`, `--pdf` or `--rocq`; a FILE without a format takes its extension's, else JSON |
| `lambda` | the finished proof's lambda-term, as `--lambda` prints it, or why it has none |
| `save FILE` | writes the session as JSON, which `load` and `--state` read and `check` does not |
| `load FILE` | resumes a session of the same sequent and mode |
| `help` | the list |
| `quit` | ends the session |

### Rules

A RULE is its usual name or its ASCII spelling:

- one-sided: `ax`, `1`, `bot`, `top`, `*`, `par`, `&`, `+1`, `+2`, `?d`,
  `?c`, `?w`, `!`, `mix`, `wk`;
- intuitionistic: `-oL`, `-oR`, `*L`, `*R`, `&L1`, `&L2`, `&R`, `+L`,
  `+R1`, `+R2`, `1L`, `1R`, `0L`, `topR`, `!L`, `!R`, `!c`, `!w`;
- quantifiers: `forall` and `exists` one-sided, and `forallR`,
  `existsL`, `existsR`, `forallL` two-sided.

`rules` prints the names it applies. An unknown name's error lists the
session's own rules, the ASCII spelling first. A split that leaves a
premise without a proof (the atoms' counts show it) is made with a
warning, and `undo` takes it back:

```console
$ printf 'apply 0 2 *\nundo\napply 0 2 tensor 0\n' | deduxit interact linear "A, B |- A * B"
opened goal 1: ⊢ 0: A
opened goal 2: ⊢ 0: ~A, 1: ~B, 2: B
warning: one premise has no proof, so this split cannot be closed; `undo` takes it back
reopened goal 0: ⊢ 0: ~A, 1: ~B, 2: A ⊗ B
error: unknown rule `tensor`; the rules here are ax, * (⊗), par (⅋), 1, bot (⊥), &, +1 (⊕₁), +2 (⊕₂), top (⊤), !, ?d, ?c and ?w
```

`--state FILE` resumes a saved session; the mode is then the file's.
`--invertible` applies the invertible rules from the start. The search
flags of `prove linear` apply to `close`.

### Quantifiers

- `∀R` and `∃L` (`forall` one-sided) open the formula with a fresh
  eigenvariable, written `a`, `b`, … (a letter that no symbol takes).
- `∃R` and `∀L` (`exists` one-sided) take the witness after the rule's
  name. It is a term of the sequent's function symbols and of the
  eigenvariables of the `∀R` and `∃L` steps below the goal.
- Without a witness, it stays open, written `$1`, `$2`, …. An axiom
  fills it by unification, or `close` by the search.
- An open witness never takes an eigenvariable made after it (the
  eigenvariable condition): `error: the eigenvariable b cannot be used
  here: …`.
- `undo` of the step that filled a witness opens it again.
- `save` keeps the witnesses (the session's `instances`, wire level 7)
  with each step's mark, so `undo` after `--state` drops what the step
  made.
- `cut` takes a formula of the sequent's symbols, quantifiers among
  them, and of the eigenvariables of the `∀R` and `∃L` steps below the
  goal: `cut 1 "p(a)" 1` after `∀R` made `a` cuts on the instance of
  `∀a. p(a)`'s body. It refuses a name the sequent lacks or has with
  another arity (`error: the cut formula names r, …`), and an
  eigenvariable of another branch (`error: the eigenvariable a cannot be
  used here: …`).

```console
$ printf 'apply 0 0 forallL\napply 1 1 ax\nproof\n' | deduxit interact linear --mode intuitionistic "forall x. p(x) |- p(f(a))"
opened goal 1: 1: p($1) ⊢ 0: p(f(a))
closed; no goal is open: `proof` checks the proof
valid proof (intuitionistic)
───────────────── ax
p(f(a)) ⊢ p(f(a))
────────────────── ∀L
∀x. p(x) ⊢ p(f(a))
```

### Cuts

`cut G C [P…]` is the one step that does not act on a formula of the
goal. C is written as the mode writes formulas (intuitionistic in
intuitionistic mode, as the sequent is). Of a goal `Γ, Δ ⊢ D` it leaves `Γ ⊢ C` (the
formulas at P) and `Δ, C ⊢ D`. `undo` takes it back with its formula.
The search never makes a cut: `close` proves each premise without one.
The finished proof keeps the cut; its JSON is at wire level 6, which
`check` reads.

```console
$ printf 'goals\nrules 0 2\napply 0 2 * 0\nclose\nproof\n' | deduxit interact linear "A, B |- A * B"
goal 0: ⊢ 0: ~A, 1: ~B, 2: A ⊗ B
⊗ (with a split)
opened goal 1: ⊢ 0: ~A, 1: A
opened goal 2: ⊢ 0: ~B, 1: B
goal 1: provable (MLL, classical, focus engine)
goal 2: provable (MLL, classical, focus engine)
no goal is open: `proof` checks the proof
valid proof (classical)
─────── ax   ─────── ax
⊢ ~A, A      ⊢ ~B, B
──────────────────── ⊗
  ⊢ ~A, ~B, A ⊗ B
$ printf 'apply 0 1 -oL 0\napply 1 0 ax\napply 2 0 ax\nproof --json p.json\n' | deduxit interact linear --mode intuitionistic "A, A -o B |- B"
opened goal 1: 0: A ⊢ 1: A
opened goal 2: 0: B ⊢ 1: B
closed
closed; no goal is open: `proof` checks the proof
valid proof written to p.json
$ deduxit check --mode intuitionistic -q p.json
valid proof of A, A ⊸ B ⊢ B (intuitionistic)
$ printf 'cut 0 B 0 1\nclose\n' | deduxit interact linear --mode intuitionistic "A, A -o B, B -o C |- C"
opened goal 1: 0: A, 1: A ⊸ B ⊢ 2: B
opened goal 2: 0: B ⊸ C, 2: B ⊢ 1: C
goal 1: provable (IMLL, intuitionistic, two-sided engine)
goal 2: provable (IMLL, intuitionistic, two-sided engine)
no goal is open: `proof` checks the proof
```

### Eliminating cuts: `eliminate`

`deduxit eliminate FILE` eliminates the cuts of a proof file step by
step. It checks the proof in its file's mode first; it takes `check`'s
flags and formats.

- Each step reduces the first cut with no cut above it. `--at NODE`
  takes the first step on the cut at that index of the file's `nodes`
  instead.
- Each step prints its case (`the axiom case`, `the key case of ⊗ and
  ⅋`, `of 1 and ⊥`, `of & and ⊕`, `of ∀ and ∃`, `a commutative case`,
  `weakening`, `dereliction`, `contraction`, `a box entering a box`) and
  the cut formula.
- Every proof reached is checked, and the last one is drawn.
- A first-order proof is eliminated alike, its cuts on quantified
  formulas or on instances. The key case of ∀ and ∃ puts the ∃ step's
  witness for the ∀ step's eigenvariable throughout the ∀ premise. Where
  another cut still reads that premise, it is copied: the copy's own ∀
  steps get fresh eigenvariables, and the copy counts against
  `--node-limit` before it is made. Each step's line writes the instance
  it cut.

Two bounds keep a call finite, and at either the proof reached is
printed with its cuts. `--steps N` (`linear.cut.steps`) bounds the steps; the
default is `--steps 10000`. `--node-limit N` (`linear.cut.nodes`) bounds the
nodes of a proof a step makes; the default is `--node-limit 100000`.
`--steps 1` takes one step.

The exit status is 0 when no cut is left or the steps asked for with
`--steps` were taken, and 1 for an invalid proof. It is 3 when the
default bound on steps, another bound or the time limit stopped the
elimination with cuts left.

`--format json` writes `{"version", "proof", "steps": [{"cut",
"formula", "case", "above"}], "end"}`, at its proof's wire level (6 with
cuts, 7 at first order). `end` is `cut_free`, or `refused` with a
`reason`.

`--net` eliminates on the proof's net instead, for the sequents `--net`
takes:

- The cuts are cut links. Each step reduces the first cut link: `the
  axiom case`, `the key case of ⊗ and ⅋`, and on boxes `weakening`,
  `dereliction`, `contraction` and `a box entering a box`. There is no
  commutative case.
- Every net reached passes the correctness criterion. The net reached
  is printed as text, a cut link as `cut A[x] — A⊥[y]`.
- `--node-limit` counts a net's vertices.
- `--format svg|png|pdf --output FILE` writes `FILE-k`, the net step k
  was taken on with its cut link and what it acts on highlighted, and
  `FILE`, the net reached. Each drawing is held to `--derivation-limit`.
  The default is `--drawings-limit 256MiB` (`linear.cut.drawn_bytes`) for the
  steps' files together; past it the steps go on undrawn, and standard
  error says from which step.
- `--format json` writes `{"version", "net", "steps": [{"cut": [x, y],
  "case", "above"}], "end"}`.

```console
$ printf 'cut 0 !a 0\nclose\nproof c.json\n' | deduxit interact linear --mode intuitionistic "!a |- a * a" > /dev/null
$ deduxit eliminate -q --mode intuitionistic --steps 2 c.json
1. contraction on the cut of !a
2. dereliction on the cut of !a
proof of !a ⊢ a ⊗ a (intuitionistic) with 2 cuts left after 2 steps: the elimination took the most steps allowed, 2; --steps N allows more
$ deduxit eliminate -q --mode intuitionistic c.json
1. contraction on the cut of !a
2. dereliction on the cut of !a
3. a commutative case on the cut of a
4. the axiom case on the cut of a
5. a commutative case on the cut of a
6. the axiom case on the cut of a
cut-free proof of !a ⊢ a ⊗ a (intuitionistic) after 6 steps
$ deduxit eliminate -q --mode intuitionistic --net c.json
1. contraction on the cut of !a
2. dereliction on the cut of !a
3. the axiom case on the cut of a
4. dereliction on the cut of !a
5. the axiom case on the cut of a
cut-free proof net of !a ⊢ a ⊗ a (intuitionistic) after 5 steps
$ echo '{"version":7,"sequent":{"terms":[{"D":0},{"∃":0},{"V":1},{"V":0},{"∀":3}],"roots":[1,2],"atoms":[{"P":[0,[0]]},{"P":[0,[1]]}],"symbols":[["p",1],["a",0]],"fo":[{"B":0},{"F":[1,[]]}],"binders":["x","x"],"antecedents":1,"cuts":[4]},"nodes":[{"ax":[7,8]},{"∃":[0,2,0]},{"∀":[3,0,1]},{"ax":[9,2]},{"∃":[5,1,3]},{"cut":[3,2,4]}],"instances":{"members":[[1,0],[4,0],[6,1]],"frames":[[null,2],[null,1]],"terms":[{"E":0}]}}' > cut.json
$ deduxit eliminate -q --mode intuitionistic cut.json
1. the key case of ∀ and ∃ on the cut of ∀x. p(x)
2. the axiom case on the cut of p(a)
cut-free proof of ∀x. p(x) ⊢ p(a) (intuitionistic) after 2 steps
```

## 11. A sequent alone: `seq`

- `seq print linear` prints the sequent one-sided, in negation normal
  form. In `--mode intuitionistic` it prints it two-sided, as
  intuitionistic linear logic reads it. `--format
  text|latex|typst|svg|png|pdf` picks the format.
- `seq print ordinary` and `seq print modal` print the sequent as text;
  `seq print ordinary --image` prints the sequent ordinary logic's
  translation makes (section 13), in every format.
- `seq json ordinary|linear|modal` writes the sequent's JSON (section 8),
  in `--mode intuitionistic` the intuitionistic form. `seq json linear
  --optimize` merges equal subformulas of a JSON input.
- `seq fragment` names the sequent's fragment.

```console
$ deduxit seq print linear --mode intuitionistic "A * B -o C |- A -o B -o C"
(A ⊗ B) ⊸ C ⊢ A ⊸ (B ⊸ C)
$ deduxit seq print linear --format typst "A * B -o C |- A -o B -o C"
$⊢ (A ⊗ B) ⊗ C^⊥, A^⊥ ⅋ (B^⊥ ⅋ C)$
```

### What is made from a sequent: `workspace`

A workspace is a JSON file that keeps sequents and what deduxit made
from them, each node with its operation, parameters and limits.

- `workspace new FILE SEQUENT` makes the file; `--logic` names an
  ordinary logic, `--system` a modal system (`modal.decide`,
  `modal.derivation`, `modal.draw`), else `--mode` a linear mode
  (`classical` by default).
  `workspace add FILE SEQUENT` adds another sequent.
- `workspace apply FILE NODE… OPERATION --set KEY=VALUE` makes a node
  by one of the operations `workspace operations KIND` lists
  (`ordinary.translate`, `ordinary.decide`, `linear.prove`, …) and runs
  it; `--no-run` leaves it to run later.
- `workspace set FILE NODE SEQUENT` changes a sequent, and `--set`,
  `--work-limit`, `--memory-limit` or `--settings` a node's parameters
  or limits. What was made from it is out of date until `workspace run`.
- `workspace run FILE [NODE…]` makes again what is out of date, each
  node under the limits it keeps, the whole run within `--timeout`;
  `--checks` makes each node's check too (`held`, `failed`; one that
  needs a search reads back from the file as `recorded`).
- `workspace undo`, `redo` and `log` take back and bring back whole
  edits; `workspace remove FILE NODE` removes a node and what was made
  from it.
- `workspace show FILE` lists the nodes; `workspace show FILE NODE
  --format json` writes one node's value, which `check` or `interact
  --state` read. `workspace check FILE` makes every check again.

`apply` and `run` exit as `prove linear` does: 0 valid, 1 not valid, 3 not
decided, 2 an error or a check that failed. `workspace check` answers
for the checks alone: 1 where one fails, 3 where one could not be made. A node keeps the limits it was made under;
the file's own bounds are the settings under `limits.workspace`: its
nodes, the runs it keeps, the edits undo keeps and the bytes of its
values.

```console
$ deduxit workspace new lem.json '|- a \/ ~a' --logic classical
0  ordinary.sequent  ⊢ a ∨ ¬a (classical)
$ deduxit workspace apply lem.json 0 ordinary.translate --set translation=glivenko
1  ordinary.sequent  ⊢ ¬¬(a ∨ ¬a) (intuitionistic)
   from 0 by ordinary.translate translation=glivenko; check: held
$ deduxit workspace apply lem.json 1 ordinary.decide; echo "exit $?"
2  ordinary.outcome  Valid
   from 1 by ordinary.decide; check: held
exit 0
```

## 12. Many sequents in one call

`prove linear` decides a batch when it is given any of these:

- `--file` more than once;
- a directory, walked in sorted order for `.p` and `.json` files;
- `--files-from LIST`: one path per line (`--null` for NUL-separated
  paths, `-` for standard input);
- an input format of many sequents, below.

The input formats of many sequents:

- `--input-format lines`: `NAME: SEQUENT` or `SEQUENT` per line; blank
  lines and everything from `#` on are skipped;
- `jsonl`: a sequent as `seq json linear` writes it, or `{"name", "mode",
  "sequent"}` with the sequent as JSON or text, per line;
- `problems`: `NAME; MODE; EXPECTED; COPIES; SEQUENT` per line.

Every sequent gets one line, `NAME: VERDICT`, in input order, as soon as
it is decided. Its name is its path, its line's name, or `FILE:LINE`.

- With `--format json` each line is a JSON record: `version` and `name`
  first, then the outcome's keys, or `"verdict": "error"` with a
  `message`.
- A drawn format writes a file per proved sequent into `--output DIR`.
  A Rocq certificate's file is named by a Rocq identifier: `modus
  ponens` becomes `modus_ponens.v`.
- The exit status is the worst of the entries (section 1).
- On standard input the batch is a stream, answered line by line.

```console
$ printf 'identity: A |- A\nmp: A, A -o B |- B\nA |- B\n' > sequents.txt
$ deduxit prove linear --input-format lines --file sequents.txt
identity: provable (MLL, classical, focus engine)
mp: provable (MLL, classical, focus engine)
sequents.txt:3: unprovable (MLL, classical, focus engine): A on the left has no A on the right to meet in an axiom
$ echo '{"name": "pair", "mode": "intuitionistic", "sequent": "A, B |- A * B"}' | deduxit prove linear --input-format jsonl --format json
{"version":1,"name":"pair","deduxit":"…","verdict":"proved","checked":true,"fragment":"IMLL","mode":"intuitionistic","engine":"two-sided","statistics":{"nodes":1,"memo_hits":0,"memo_entries":1,"splits":1,"links":0,"tests":0,"copies":0,"forward_copies":0,"work":16},"sequent":{"terms":[{"D":0},{"D":1},{"V":0},{"V":1},{"⊗":[2,3]}],"roots":[0,1,4],"atoms":["A","B"],"antecedents":2},"nodes":[{"ax":[3,0]},{"ax":[4,1]},{"⊗":[2,0,1]}]}
```

A record or a problem names its mode as one of `classical`, `mix`,
`affine`, `affine-mix`, `intuitionistic`, `intuitionistic-affine`,
`cyclic`, `lambek` or `lambek-star`.

### Running a batch

- `--timeout` is each sequent's limit, and `--batch-timeout` the whole
  batch's.
- `--workers N` decides N sequents at once, and `--batch-memory SIZE`
  bounds the memory of all searches together.
- `--isolate` decides each sequent in a child process of its own.
- `--cores across` gives each sequent one thread; `--cores within` gives
  each sequent every thread, one sequent at a time. The default is
  `--cores auto`: across when the batch has at least as many sequents as
  workers, else within, and within on a stream from standard input.

What a batch across the cores leaves unknown is worth a second pass
with `--cores within` or a longer `--timeout`.

## 13. Ordinary and modal logic

`--logic classical`, `intuitionistic` or `minimal` reads a formula or a
sequent of ordinary logic, propositional or first-order ("First-order
sequents in LK or LJ" below). The connectives are `->`/`→`, `/\`/`∧`,
`\/`/`∨`, `~`/`¬`, `<->`/`↔`, and the constants `true`/`⊤` and
`false`/`⊥`. `~` binds tightest, then `/\`, `\/`, `->`, and last `<->`;
`->` and `<->` group to the right. A `.p` file is a TPTP problem.

The verdict is `valid`, `not valid` or `unknown`. The proof is drawn as
a derivation of LK or LJ, which the checker of that calculus passes
before it is shown.

### How the sequent is decided: `--method`

`--method` (`ordinary.method`) chooses how a sequent is decided.

The default is `sat`, the SAT solver below, for every logic. In
intuitionistic and minimal logic it takes LJT's derivation where LJT
finds one within 16 384 sequents whose drawing fits `--derivation-limit`
(`--stats` then ends with `derivation by LJT: N sequents expanded`). In classical logic the embedding then searches for at most
2²⁰ units of work on an image of at most 2²⁰ occurrences (a median of
16 ms on ILTP, at most 0.1 s; a lower `--work-limit` or
`--occurrence-limit` lowers the bound it names): where it
decides, the output is the
embedding's, with its derivation of LK, refutation and certificate;
otherwise the solver's answer stands. Where another bound
than the time limit stops it (the memory, the work), the default hands
the sequent to the embedding, and the
verdict line names the translation, then adds `; the SAT solver gave no
verdict: REASON, and the embedding took over`. A method named reports
that bound instead, as an unknown (exit status 3) whose JSON outcome has
the `reason` and the search's `statistics`, also where the bound or the
time limit ended the derivation's read-back or check after the search
decided.

`ljt` is Dyckhoff's calculus LJT:

- Its search always ends, so it answers `unknown` only at the time limit
  or at a bound. It refuses classical logic (exit status 2).
- `--stats` prints `sequents expanded`, `memo hits`, `memo entries` and
  `refuted by an earlier failure`.
- Its derivations use LJ's cut, so their JSON is at wire level 9, their
  lambda-terms may hold redexes and their certificates `let`s.

`embedding` searches the sequent's image in linear logic (the translated sequent) and reads the
proof back.

- Classical logic goes into affine MALL, with no copy bound.
- Intuitionistic and minimal logic go into ILL by `--translation cbn`
  (the default), `cbv` or `01`, under the time limit, so they may be
  answered unknown.
- `--translation` or `--image` (show the linear proof of the image)
  alone chooses the embedding.
- `seq print ordinary --image --logic` prints the image.

`sat` is a SAT solver, for all three logics; its search always ends.
Named, it reads its derivation of LJ off its search, which holds more
cuts than LJT's.

- `not valid` comes with a checked countermodel: a Kripke model in
  intuitionistic and minimal logic, an assignment in classical logic.
  The line says `a checked countermodel refutes it`.
- `valid` comes with a derivation of LJ in intuitionistic and minimal
  logic. In classical logic it comes with a checked clausal proof
  (`valid (classical logic by the SAT solver): a checked clausal proof
  of N steps against the M clauses of the sequent's negation`), which is
  no derivation: no drawing, certificate or `--lambda` term; a line on
  standard error names `--method embedding`, which gives the derivation
  of LK.
- `--stats` prints `solver calls`, `conflicts`, `lemmas`, `worlds`,
  `facts derived`, `clauses` and `proof steps`.

`connection` is a non-clausal connection prover (nanoCoP's calculus),
for classical and intuitionistic logic (exit status 2 for minimal
logic), first-order sequents included; it is the default of a
first-order classical sequent. Intuitionistically it is nanoCoP-i's
prefixed calculus: `valid` comes with a checked derivation of LJ, and
every other answer is `unknown`, without quantifiers too.

- `valid` comes with a checked derivation of LK.
- `not valid` comes only where no quantifier needs a witness term (every
  `forall` one to prove, every `exists` one to assume, negations and
  implications taken into account): its search then ends. Otherwise a failed search is
  `unknown`: at `--path-length N` (by default none: it deepens while the
  time limit lasts) or with the reason `incomplete`; by default the
  embedding then decides in its place.
- `--restricted-backtracking` keeps each literal's first solution: often
  faster, never `not valid`.
- `--stats` prints `steps`, `extension steps`, `reduction steps`,
  `literals closed by a lemma` and `bound on the active path`.

`grounding` decides the first-order sequents of two decidable classes,
in every logic, and is their default: no function symbols, and either no
`forall` under an `exists` (negations pushed inward, the hypotheses
negated, quantifiers moved inward as far as they go) or no predicate of
two or more arguments. Outside them it is `unknown`, and the default
goes on to the connection prover (classical) or the embedding.

- `valid` (classical logic only) comes with the SAT solver's checked
  clausal proof of the ground sequent; by default the connection
  prover's derivation of LK replaces it where that prover finds one
  quickly. In intuitionistic and minimal logic a classically valid
  sequent is `unknown` to grounding.
- `not valid` comes with a finite structure, checked against the sequent
  and printed after the verdict line (`domain: {0, 1}`, `a = 0`, `p:
  {0}`, `r: {(0, 1)}`, `q: true`); it refutes the sequent in every
  logic. In JSON it is `"structure": {"sequent": …, "structure":
  {"size", "constants", "predicates"}}`, which `check` evaluates again.

`models` searches for a finite structure that refutes a first-order
sequent, in every logic, by trying structures of 1, 2, … elements with
the SAT solver (`--model-size N` bounds them; by default it goes on
while the time limit lasts).

- `not valid` comes with the structure, checked and printed as
  grounding's, function symbols with their tables (`f: 0 ↦ 1, 1 ↦ 0`,
  `g: (0, 0) ↦ 1, …`, `f: always 0`); JSON adds `"functions": [["f", [1,
  0]]]` to the structure (the values in lexicographic order of the
  arguments).
- In intuitionistic and minimal logic it also tries Kripke models with
  growing domains (`--model-worlds N`): `not valid` then comes with a
  checked model, printed a line per world (`world 0 (the model's world):
  domain {0}; below 1`, `world 1: domain {0, 1}; p: {0}`, `⊥` where a
  world forces it in minimal logic); JSON `"kripke_structure":
  {"sequent": …, "model": {"worlds": [{"size", "functions",
  "predicates", "falsity", "arrows"}], "constants", "world"}}`, which
  `check` checks again.
- It never answers `valid`: past the bound the sequent is `unknown` with
  the reason `model_size` (classical) or `kripke_size` (the others), at
  the time limit `stopped`. In intuitionistic logic a finite model never
  refutes `¬¬A` for a classically valid `A` (in minimal logic it may).
- `--format svg`, `png` and `pdf` draw the structure or the Kripke model
  (a box per world with its domain, values and facts), `latex` and
  `typst` write it as a table, and `rocq` writes a certificate for
  deduxit's Rocq library: `~ lk (symbol := string) true [Γ] [Δ]` by
  `fo_classical_refutation` in classical logic, `~ lj (symbol := string)
  {| Calculus.explosion := true; Calculus.cut := true |} [Γ] C`
  (`explosion := false` in minimal logic) by `fo_kripke_refutation` in
  the others, each the calculus with cut. `check` writes the same for an
  outcome. In the library: `export::svg::structure`,
  `export::svg::kripke_structure`, `export::latex::structure`,
  `export::typst::structure` (and their `kripke_structure`),
  `export::rocq::write_structure` and
  `export::rocq::write_kripke_structure`, each `(&countermodel, logic,
  &options, &limits, …, stop)`.
- `--stats` prints `largest structure tried, elements`, `worlds of the
  last Kripke model tried` (where it tried one), `atoms`, `formulas`,
  `solver calls` and `conflicts`.
- `--stats` prints `elements`, `ground atoms`, `formulas of the ground
  sequent`, `solver calls`, `conflicts` and `proof steps`.

`table` and `tableau` decide classical logic only (exit status 2 for
another), and print the table or the tableau in place of a derivation:

- `table` evaluates every row, from all atoms true to all false; a row
  that falsifies the sequent ends with `×`, and the first is the
  countermodel. More atoms than `--table-atoms` (10 by default,
  `limits.table_atoms`, `none` lifts it) are refused, exit status 2;
  `check --table-atoms N` checks a table made under a raised bound.
  `--stats` prints `rows` and `falsifying rows`.
- `tableau` builds a signed tableau (`T` true, `F` false) step by step,
  each step checked as a rule of LK: a line per signed formula, numbered
  from 1, with the rule and the line it expands; `├─` and `└─` start the
  two branches of a split, `× i, j` closes a branch by a formula true at
  line `i` and false at line `j`, `open` marks a branch with nothing left
  to expand. A closed tableau is a checked derivation of LK, which the
  drawn formats draw; an open branch gives a checked countermodel.
  `--stats` prints `lines` and `branches`.

```console
$ deduxit prove ordinary --logic classical --method tableau 'a /\ b |- b /\ a'
valid (classical logic by a tableau): every branch closes, a checked derivation of LK
1  T a ∧ b
2  F b ∧ a
3  T a      ∧L 1
4  T b      ∧L 1
├─ 5  F b   ∧R 2
│  × 4, 5
└─ 6  F a   ∧R 2
   × 3, 6
```

`check --tableau [FILE]` checks a signed tableau written by hand, as
text: a line is a number, `T` or `F`, a formula and at its end the
number of the line it expands (a rule's name may precede it, `T∧ 1` or
`∧L 1`); the first lines, which expand no line, are the sequent's; a
branch starts with `-` (or `├─`, `└─`) under the lines it goes on
from, its lines indented after it; `× i, j` closes a branch, `open`
leaves it open. The tableau `--method tableau` prints reads back. It
prints `closed`, `open`, `unfinished` or `wrong tableau of SEQUENT:`
and what it found, naming the first wrong step by its line; exit 0
for a closed or open tableau that is right and finished, 1 for a wrong
or unfinished one, 2 for text that is no tableau. `--sequent SEQUENT`
names the sequent it must start from; `--format json` writes `{"version":
14, "standing", "sequent", "text_line", "line", "message",
"countermodel"}`.

```console
$ deduxit check --tableau; echo "exit $?"
> 1 T p /\ q
> 2 F q
> 3 T p 1
> 4 T r 1
wrong tableau of p ∧ q ⊢ q: line 4: T∧ on line 1 (T p ∧ q) adds T p and T q, not T r
exit 1
```

### JSON

Every method's `--format json` is the outcome of the ordinary sequent,
at wire level 12 (14 for `table` and `tableau`): `{"version": 12, "deduxit": …, "verdict":
"valid"|"not_valid"|"unknown", "reason": …, "logic": …, "search": {…},
"derivation": …}`. `search` is tagged by `method`: `{"method": "ljt",
"statistics": {"sequents", "memo_hits", "memo_entries", "subsumed"}}`,
`{"method": "sat", "statistics": {"calls", "conflicts", "lemmas",
"worlds", "facts", "clauses", "proof_steps", "ljt"}}`, `{"method":
"table", "table": {"sequent", "rows": ["TFT…"], "falsifying": [row]}}`
(a `T` or `F` per formula of the sequent's form), `{"method": "tableau",
"tableau": {"sequent", "nodes": [{"lines": [["T", formula]], "expands":
[line, rule], "children": [node]} | {"lines", "end": {"kind":
"closed", "true_line", "false_line"} | {"kind": "open"} | …}]}}`, or
`{"method": "embedding", "translation": …, "image": {…}}`, the image's outcome as
`prove linear` writes it (no `version` of its own). A valid
sequent has its `derivation`; a classical one valid by the SAT solver
`"clausal_proof": {"variables", "clauses", "steps"}` in its place; one
whose image the embedding proved without a derivation (a bound or the
time limit refused it) neither. `--image` writes the image's outcome
alone. `check` reads every such file and a derivation of LK or LJ: it
checks the derivation by its calculus and the image's proof or
refutation, and a countermodel against its sequent; a clausal proof's
counts, a "not valid" of LJT, a first-order "not valid" by the image's
refutation (the translation may lose first-order proofs), and
an unknown hold nothing to check (exit status 3), as does a "not valid"
whose image's refutation is of a goal or in another mode than the
translation's, or whose countermodel, right or too large to check, is
of another sequent than its image. So does evidence that does not show
the claim in the outcome's own logic: a derivation of a stronger logic,
a truth table outside classical logic, a minimal image's refutation for
an intuitionistic claim or an intuitionistic image's proof for a minimal
one (`⊥` is the atom `false` in minimal images, `0` in intuitionistic
ones), or a derivation beside an image proof of another sequent.

### Countermodels

A "not valid" of the SAT solver comes with a Kripke model, printed after
the verdict line a world per line (`world 0 (the model's world): forces
nothing; below 1`) and in JSON under `"countermodel": {"sequent": …,
"model": {"worlds": [{"atoms": […], "falsity": true, "arrows": […]}],
"world": n}}` (the model's own document is at wire level 13). Each world forces its atoms and what
every world below it forces; its arrows go to the worlds directly above
it; the model's world forces every formula left of `|-` and not the one
right of it. Classically the model has one world, the assignment (also
from the embedding's refutation); `falsity` is minimal logic's. LJT gives
no model. A model past a size bound is reported as too large to show.
`--format svg|png|pdf` draws the model (worlds as boxes with their
atoms, arrows up, the model's world outlined), and `latex|typst` writes
it as a table (a row per world: the worlds directly above it, its
atoms, the model's world in bold);
`--format rocq` writes the model as a certificate for the Rocq library
(`~ lj (atom := string) intuitionistic [Γ] C`, or `minimal`, proved by
`kripke_refutation` from the model as data); a classical one-world
model, the certificate over `Prop`. `check --format rocq` writes it for
an outcome's countermodel, and for a model of your own at the world
where it fails.

`check --logic L --sequent SEQUENT FILE` checks a model in that JSON
form (`{"worlds": […]}`) against a sequent: first that it is a model of
the logic, then whether the sequent holds at `--world N`, or at every
world; where it fails it names the world and what it forces of each
subformula (exit status 0 holds, 1 fails, 2 no model of the logic or a
key the form does not know):

```console
$ echo '{"worlds": [{"atoms": [], "arrows": [1]}, {"atoms": ["a"]}]}' > model.json
$ deduxit check --logic intuitionistic --sequent 'a \/ ~a' --world 1 model.json
the model satisfies ⊢ a ∨ ¬a at world 1
```

In the library, the verdict holds it:
`Verdict::NotValid(Some(Counterexample::Kripke(countermodel)))`, an
`ordinary::Countermodel` (the sequent and a `kripke::Model`; a
first-order sequent's is `Counterexample::Structure` or
`KripkeStructure`, and `counterexample.check(logic, &limits, stop)`
checks any kind); a countermodel built or read is unchecked until
`check` accepts it. `model.forcing(&sequent, logic, &limits, stop)`
checks a model and answers what each world forces (`kripke::Forcing`:
`holds`, `failing`, `failing_anywhere`, `at`), and
`model.refutes(&sequent, logic, &limits, stop)` whether its world
refutes the sequent, within `kripke::MODEL_CELLS` cells and
`limits.memory_bytes`;
`export::rocq::write_countermodel(&countermodel, logic, &options,
&limits, &mut out, stop)` writes its certificate and
`export::svg::countermodel(&countermodel, logic, &style, &limits, stop)`
its drawing, and `export::latex::countermodel` and
`export::typst::countermodel` (the same arguments, the format's
`Options` for the style) its table.

### Examples

```console
$ deduxit prove ordinary --logic intuitionistic 'a \/ b -> b \/ a'
valid (intuitionistic logic by the SAT solver)
  ───── ax        ───── ax
  a ⊢ a           b ⊢ b
───────── ∨R₂   ───────── ∨R₁
a ⊢ b ∨ a       b ⊢ b ∨ a
───────────────────────── ∨L
      a ∨ b ⊢ b ∨ a
   ─────────────────── →R
   ⊢ (a ∨ b) → (b ∨ a)
$ deduxit prove ordinary --logic classical -q '((a -> b) -> a) -> a'
valid (classical logic by the affine translation into affine MALL, focus engine)
$ deduxit seq print ordinary --image --logic intuitionistic --translation cbv 'a, a -> b |- b'
!a, !(!a ⊸ !b) ⊢ !b
$ deduxit prove ordinary --logic minimal --method embedding -q 'a, a -> b |- b'
valid (minimal logic by the cbn translation into ILL, two-sided engine)
```

`prove ordinary` takes no `--mode`: the translation decides the mode.

The checker checks a derivation of LK or LJ with every weakening and
contraction. The drawing leaves each one out where it is admissible
(G3's axiom with a context). `--structural explicit` (`view.structural`)
draws every one, and `--format rocq` always names them.

### Translations and interpolants

`deduxit seq translate SEQUENT` translates a classical sequent by a
negative translation, decides the sequent in classical logic and its
translation in the target logic, and prints both verdicts, which must
agree. `--translation kolmogorov` (the default) or `godel-gentzen` reach minimal
logic, `kuroda` or `glivenko` intuitionistic logic. `--to
intuitionistic|minimal` names the target, and a target a translation
does not reach is an error. The exit status is 0 where both verdicts
are valid, 1 where neither is, 3 for unknown. At first order Kuroda's
puts `¬¬` after every `∀` and Gödel and Gentzen's writes `∃x. A` as
`¬∀x. ¬A`; `glivenko` refuses a first-order sequent (exit 2, code
`glivenko_first_order`), since its theorem fails there: `⊢ ¬¬∀x. (p(x)
∨ ¬p(x))` and the double-negation shift are not valid intuitionistically,
their countermodel is infinite (world n with the elements 0 to n, `p(k)`
true from world k + 1 on), deduxit's searches answer unknown on them,
and rocq-deduxit proves the refutation (`chain_excluded_middle`,
`chain_double_negation_shift` in `Deduxit.Intuitionistic.FirstOrderKripke`).

`deduxit interpolate SEQUENT` finds a Craig interpolant of a valid
sequent and checks it: `Γ₁ ⊢ Δ₁, I` and `I, Γ₂ ⊢ Δ₂` are decided again,
and every atom of `I` must be in both halves. The first half is every
formula left of `⊢`, or the positions `--first L0,R1` names; `--logic`
is classical by default, and outside classical logic the formula right
of `⊢` stays in the second half. At first order a term of one half
alone is bound in the interpolant (`∃` for the first half's, `∀` for the
second's), and the check compares predicates, functions and constants.
Exit 0 for a checked interpolant, 1 for a sequent that is not valid, 3
for unknown.

```console
$ deduxit interpolate 'a /\ b |- b \/ c'
interpolant: b
a ∧ b ⊢ b: valid, a checked derivation of LK (3 inferences)
b ⊢ b ∨ c: valid, a checked derivation of LK (3 inferences)
$ deduxit seq translate --translation glivenko '~~a -> a'
Glivenko's translation into intuitionistic logic: ⊢ ¬¬(¬¬a → a)
classical logic: valid, a checked derivation of LK (4 inferences)
intuitionistic logic: valid, a checked derivation of LJ (16 inferences)
The verdicts agree, as Glivenko's translation claims.
```

Both take `--format json`, a document at wire level 16: `{"version",
"deduxit", "translation", "target", "agreement", "sequent", "translated",
"classical", "decided"}` from `seq translate` and `{"version", "deduxit",
"logic", "partition", "outcome", "interpolant"}` from `interpolate`, every
outcome an ordinary outcome without its own `version` and `deduxit`.

### Normal forms

`deduxit seq normalize SEQUENT` rewrites each formula of a classical
sequent into a normal form, one law per step, prints each step with its
law and the sequent after it, then checks the result with the SAT
solver. `--to cnf` (the default) is conjunctive normal form, `dnf`
disjunctive, `nnf` negation normal form, each formula equivalent to its
form. `--to tseitin` and `--to plaisted-greenbaum` give clauses of the
sequent's negation, a new atom (`t1`, `t2`, …) for each compound
subformula: the result `C1, …, Cn ⊢` is valid exactly when the input is,
and the check decides that the clauses hold wherever the sequent is
false (the new atoms as defined) and that the sequent is false wherever
the clauses hold. `--form-limit N|none` (`limits.form_occurrences`,
10000 by default; on `resolve` and `herbrand` too, for their clausal
form) refuses a form or a step past N occurrences, exit status 2. Exit 0 where the check holds, 3 where a limit stopped it. At
first order `--to nnf`, `prenex` (every quantifier in front),
`miniscope` (every quantifier as far in as it goes), `skolem` (the
negation's `∃`s replaced by terms of new symbols `sk1`, …), `herbrand`
(the sequent's strong quantifiers replaced) and `clausal` (the Skolem
form's clauses, each closed by `∀`s) apply; each equivalence step's law
is checked by its own derivation (of LJ where it holds there), and a
Skolem term's symbol is checked new and applied to exactly the free
variables of its quantifier.

```console
$ deduxit seq normalize --to dnf '(a \/ b) /\ ~c'
Disjunctive normal form: ⊢ (a ∧ ¬c) ∨ (b ∧ ¬c)
1. A ∧ (B ∨ C) ≡ (A ∧ B) ∨ (A ∧ C), at (a ∨ b) ∧ ¬c:
   ⊢ (a ∧ ¬c) ∨ (b ∧ ¬c)
every formula is equivalent to its normal form: valid, a checked clausal proof
```

`--format json` writes a document at wire level 21 (25 at first order):
`{"version", "deduxit", "form", "promise", "checked", "sequent",
"result", "steps", "checks"}`, each step's `before` and `after` numbers
of the result's `formulas`, a Skolem step's `term` a number of its
terms, a law's check with its `step`.

### Herbrand's theorem

`deduxit herbrand SEQUENT` proves a first-order sequent of classical
logic from ground instances of the clauses of its negation (the clausal
form above): closed terms up to `--depth N` (3 by default, `none` for no
bound; a constant is of depth 0) go in for the clauses' variables, the
SAT solver refutes the instances, and the instances it needs are kept.
From them a derivation of LK of the sequent as written is built (each
Skolem term an eigenvariable again) and checked. Exit 0 for valid, 3 for
unknown: a sequent that is not valid never gets instances that refute
it, so the search ends at the depth; `prove ordinary --logic classical` refutes
it where it can.

```console
$ deduxit herbrand 'forall x. p(x) |- p(f(a))'
Clausal normal form: ∀x. p(x), ¬p(f(a)) ⊢
1. p(f(a)) moves left of ⊢ as ¬p(f(a))
Instances of terms up to depth 1 (2 terms), 2 of 3 kept:
  p(f(a))   clause 1, x := f(a)
  ¬p(f(a))  clause 2
They have no model: the SAT solver's clausal proof is checked.
valid (classical logic by Herbrand's theorem): a checked derivation of LK (3 inferences) built from the instances
```

`--format json` writes a document at wire level 28: `{"version",
"deduxit", "verdict", "sequent", "clausal", "depth", "ground",
"instances", "refutation", "derivation", "statistics"}`, each instance
its `clause`, `terms` (numbers of `ground`'s terms) and `formula`, and
for `valid` the derivation of LK.

### Resolution and DPLL

`deduxit resolve SEQUENT` turns a classical sequent's negation into
clauses (`--clauses cnf`, the default, `tseitin` or `plaisted-greenbaum`)
and refutes them by resolution; `--dimacs FILE` reads clauses in the
DIMACS CNF format instead (the variable k is the atom xk). `--method
dpll` prints DPLL's steps (unit, pure, decide, conflict, backtrack) and
reads the refutation off them. Every refutation is checked step by
step, every model clause by clause. `--clause-limit N` (2000) and
`--step-limit N` (100000) bound the search, `none` lifts them. Exit 0
for unsatisfiable clauses (a valid sequent), 1 for satisfiable ones, 3
for unknown.

A first-order sequent's negation becomes its clausal form, each clause's
variables `X1`, `X2`, …; resolution unifies two literals' atoms (the
unifier shown on each step, the first parent's variables `X1`, … and the
second's `Y1`, …, a binding's term cut after 4 096 bytes with `…`), and factoring unifies two literals of one clause. The
refutation is checked step by step and read back as a checked derivation
of LK where it reaches. No model is built there: a sequent that is not
valid ends unknown, exit 3. `--method dpll` and `--clauses` other than
`cnf` are refused at first order; the JSON is at wire level 29, or 32
where the refutation was not read back: `not_read_back` is then the
error that stopped the read-back, in the error's form (`code`, `kind`,
`message`, `details`). In the library, `Answer::Refuted`'s
`derivation` is a `Result` with that error. With
`=`, `--equality paramodulation` (the default) adds reflexivity alone
as a clause and rewrites a subterm by an equation
as a step of its own (JSON `{"rule": "paramodulation", "from",
"from_literal", "into", "into_literal", "position", "reverse"}`, the
position counted over the literal's subterms left to right, each before
its arguments, from 0; never a variable's), checked but not read back as
LK. With `--equality axioms` every equality axiom is a clause instead,
and a refutation reads back where it reaches.

```console
$ deduxit resolve 'a -> b, b -> c |- a -> c'
valid in classical logic: the clauses of its negation are unsatisfiable, a checked refutation of 3 resolutions
clauses of its negation by conjunctive normal form, checked:
1. ¬a ∨ b
2. ¬b ∨ c
3. a
4. ¬c
resolution:
5. b  from 3, 1 on a
6. ¬b  from 2, 4 on c
7. □  from 5, 6 on b
```

`--format json` writes a document at wire level 22: `{"version",
"deduxit", "method", "verdict", "atoms", "clauses", "resolvents",
"true_atoms", "bound", "trace", "statistics"}`, literals as DIMACS writes
them and clauses numbered from 0. `deduxit check FILE` checks a
refutation `{"version": 22, "atoms", "clauses", "resolvents": [{"first",
"second", "atom", "clause"}]}`; `deduxit check --dimacs FILE PROOF`
checks an outside SAT solver's DRAT (text or binary) or LRAT proof; a
file ending in `.lrat` is LRAT, and `--proof-format` names the format
otherwise. Exit 0
for a refutation that holds, 1 for one that does not.

### Step by step in LK or LJ

`deduxit interact ordinary --logic LOGIC SEQUENT` proves an ordinary sequent step
by step by the rules of LK or LJ. It has the linear session's commands
(`goals`, `rules`, `apply`, `undo`, `close`, `show`, `proof`, `lambda`,
`save`, `load`, `help`, `quit`, and `invertible`, which in LJ leaves
`→L`, `¬L` and `∨R₁`, `∨R₂` to the user), but no `cut`.

- A formula is named by its side and position: `L0`, `L1`, … left of
  `⊢`, and `R0`, … right of it, as `goals` shows them.
- A rule is its name or an ASCII spelling: `ax`, `WL`, `WR`, `CL`, `CR`,
  `andL`, `andL1`, `andL2`, `andR`, `orL`, `orR`, `orR1`, `orR2`, `impL`
  or `->L`, `impR` or `->R`, `notL` or `~L`, `notR` or `~R`, `iffL`,
  `iffL1`, `iffL2`, `iffR`, `falseL`, `falseR`, `trueL`, `trueR`, and at
  first order `forallL`, `forallR`, `existsL`, `existsR`.
- The axiom closes a goal that has its formula on both sides, whatever
  else it holds.
- At first order, `∀R` and `∃L` (`forallR`, `existsL`) name a fresh
  eigenvariable, and `∀L` and `∃R` (`forallL`, `existsR`) take a witness
  term after the rule's name, or none to leave it open as `$1`, `$2`, ….
  The axiom then fills open witnesses by unification and prints `filled
  $1 with TERM`; one still open at the end is a fresh constant.
- A rule with two premises shares the whole context, unless formulas
  named after the rule go to the first premise (`apply G L1 ->L L0`).
- In intuitionistic and minimal logic every goal keeps exactly one
  formula right of `⊢`: `Γ ⊢` starts as `Γ ⊢ ⊥`, and `WR`, `CR`, `⊥R`
  and `∨R` are refused. Minimal logic has no `⊥L`.
- `close [G]` decides a goal through the embedding, whose derivations
  have no cut, and grafts the derivation. A goal it cannot decide stays
  open, with the reason.
- `proof` writes the checked derivation in any format of `prove linear`.
  `save FILE` writes the session, and `--state FILE` resumes it.
- The session exits with 0 for a finished derivation, and 1 otherwise.

```console
$ printf 'apply 0 R0 ->R\napply 1 R0 andR\nclose\nproof\n' | deduxit interact ordinary --logic intuitionistic '|- a /\ b -> b /\ a'
opened goal 1: L0: a ∧ b ⊢ R0: b ∧ a
opened goal 2: L0: a ∧ b ⊢ R0: b
opened goal 3: L0: a ∧ b ⊢ R0: a
goal 2: valid (intuitionistic logic by the cbn translation into ILL, two-sided engine)
goal 3: valid (intuitionistic logic by the cbn translation into ILL, two-sided engine)
no goal is open: `proof` checks the proof
valid proof in LJ (intuitionistic logic)
  ───── ax        ───── ax
  b ⊢ b           a ⊢ a
───────── ∧L₂   ───────── ∧L₁
a ∧ b ⊢ b       a ∧ b ⊢ a
───────────────────────── ∧R
      a ∧ b ⊢ b ∧ a
   ─────────────────── →R
   ⊢ (a ∧ b) → (b ∧ a)
```

### First-order sequents in LK or LJ

An ordinary formula may apply predicates to terms and bind variables
(`forall x. p(x) -> q(x)`, `exists x. p(x)`, `∀x.`, `∃x.`; TPTP's `! [X]
:` and `? [X] :`). `s = t` is equality, `s != t` or `s ≠ t` its
negation (TPTP's `=` and `!=` alike): a sequent with `=` is decided
with the equality axioms of its symbols (reflexivity, symmetry,
transitivity, and for each function and predicate symbol that equal
arguments give equal values or the same truth) appended to its
hypotheses, so a valid one's derivation has them as its last hypotheses
(the verdict line counts them), `grade` accepts a derivation that holds
any of them beside the problem's own, and "not valid" comes only with a
checked finite structure, which reads `=` as identity. A TPTP file may
hold `cnf(NAME, ROLE, CLAUSE).` clauses, each the universal closure of
its disjunction, `negated_conjecture` a hypothesis. `prove ordinary
--logic L --szs` ends its text output with `% SZS status STATUS for NAME`
(`Theorem`, `CounterSatisfiable`, without a conjecture `Unsatisfiable`,
`Satisfiable`; `Timeout`, `GaveUp`, `User`, `SyntaxError`, `MemoryOut`,
`ResourceOut`, `Error`). A
TPTP file's
`include('NAME').` is read from `$TPTP`, else the problem's directory or
one above it, and a TPTP name this syntax keeps for itself is renamed
(`par` as `par_`, a function symbol named like a predicate as `name_f`).
A byte that is not UTF-8 is read in a comment and refused in a formula. `prove linear` decides a first-order
sequent of the decidable classes by grounding (`--method grounding`,
above), another classical one by the connection prover (`--method
connection`) and another intuitionistic or minimal one through the
embedding: valid with a checked derivation (or grounding's clausal
proof); not valid from grounding with a checked finite structure, or
from the connection prover where no quantifier needs a witness term
(every `forall` one to prove, every `exists` one to assume); otherwise
unknown (exit 3). Grounding (where it applies), the connection prover
(classical logic) and the embedding each get a first attempt within a
fixed amount of work, then the model search (`models`, above) its turn,
then the attempts that ran out of work go on; the amounts are counted,
not timed. An unprovable image is unknown (reason
`incomplete`), since the translation may lose first-order proofs. The
other methods refuse a first-order sequent, naming themselves (exit
2). A session proves one with the quantifier rules:
- `forallR` and `existsL` (`∀R`, `∃L`) name a fresh eigenvariable, `a`,
  `b`, … past the sequent's own names.
- `forallL` and `existsR` (`∀L`, `∃R`) take a witness term after the
  rule's name, of the sequent's function symbols and the eigenvariables
  introduced below the goal: `apply 1 R0 existsR a`. The witness is
  typed; one left open for an axiom to fill comes later, so a sequent
  with no constant, such as `∀x. p(x) ⊢ ∃x. p(x)`, has no proof yet.
- `close` searches a first-order goal for a proof, its eigenvariables
  constants there, and grafts the derivation, checked; else it looks
  for a finite countermodel and prints it. `check` checks the derivation
  `proof FILE` writes, whose quantifier inferences hold `"term": k` (an
  index of the sequent's `fo`, an eigenvariable there `{"E": n}`, wire
  level 25).

```console
$ printf 'apply 0 L0 existsL\napply 1 R0 existsR a\napply 2 R0 orR1\napply 3 R0 ax\nproof\n' | deduxit interact ordinary --logic intuitionistic 'exists x. p(x) |- exists y. (p(y) \/ q)'
opened goal 1: L0: p(a) ⊢ R0: ∃y. (p(y) ∨ q)
opened goal 2: L0: p(a) ⊢ R0: p(a) ∨ q
opened goal 3: L0: p(a) ⊢ R0: p(a)
closed; no goal is open: `proof` checks the proof
valid proof in LJ (intuitionistic logic)
       ─────────── ax
       p(a) ⊢ p(a)
     ─────────────── ∨R₁
     p(a) ⊢ p(a) ∨ q
  ───────────────────── ∃R
  p(a) ⊢ ∃y. (p(y) ∨ q)
───────────────────────── ∃L
∃x. p(x) ⊢ ∃y. (p(y) ∨ q)
```

### Modal logic: `--system`

`--system K`, `D`, `T`, `KB`, `KDB`, `B`, `K4`, `KD4`, `S4`, `K5`, `KD5`,
`K45`, `KD45`, `KB5` or `S5` (any case; also K followed by the axioms'
letters D, T, B, 4, 5, as `KT4` for S4) reads a sequent of modal logic:
ordinary logic's syntax with the prefixes `[]`/`□` (necessarily) and
`<>`/`◇` (possibly), which bind as tightly as `~`. It is decided in that
system: `valid` with a derivation in the system's labelled calculus
(`G3S4`: each formula at a world, `w0 : □p`, and `w0 R w1` for "world 0
sees world 1"), or `not valid` with a checked Kripke countermodel,
each world with the atoms it forces and the worlds it sees.

```console
$ deduxit prove modal --system S4 -q "[]p -> [][]p"
valid in S4: ⊢ □p → □□p, a checked derivation of 6 inferences in G3S4
$ deduxit prove modal --system K "[]p -> [][]p"; echo "exit $?"
not valid in K: a checked countermodel of 3 worlds refutes ⊢ □p → □□p at world 0
world 0 (where the sequent fails): forces nothing; sees 1
world 1: forces p; sees 2
world 2: forces nothing; sees no world
exit 1
```

`--format json` writes the modal outcome (`verdict`, `system`,
`statistics`, `sequent`, and `derivation` or `countermodel` with its
`model`), which `check` checks again; a bare derivation (`"calculus":
"G3S4"`) is checked by its calculus. `check --system SYSTEM --sequent
SEQUENT MODEL` checks a Kripke model you write against a sequent, at
every world or at `--world N`: first the system's conditions on the
arrows as written (a model of S4 lists every world's arrow to itself;
one that fails them is exit 2), then exit 0 where the sequent holds and
1 where it fails, with each formula's value at the failing world.
`--format latex|typst|svg|png|pdf` draws the derivation; `svg`, `png`
and `pdf` draw a countermodel, and `latex` and `typst` write it as a
table (a row per world: the worlds it sees, the atoms true there).
`export::svg::modal_countermodel`, `export::latex::modal_countermodel`
and `export::typst::modal_countermodel` (`&countermodel, &options,
&limits, stop`) do the same in the library. `--format rocq` writes a certificate for
deduxit's Rocq library (`From Deduxit.Modal`) of either verdict:
`valid C [Γ] [Δ]` over the system's frames, `C` the record of its frame
conditions, proved by `modal_soundness` from the labelled derivation as
a term, or `~ valid C [Γ] [Δ]` by `modal_refutation` from the
countermodel; `check --format rocq` writes one for an outcome or a
derivation in a `G3…` calculus. `--stats` counts worlds made, splits,
worlds blocked, units of work and inferences.

`deduxit interact calculus --calculus G3S4 "w0 : []p |- w0 : [][]p"` (any
system's calculus, `G3` and its name) proves a labelled sequent step by
step: `apply` backwards, and `derive G RULE N…` forwards on members of
goal G, where `L□`, `L∧`, `L◇` and the conditions' rules (`Ref`, `Ser`,
`Sym`, `Trans`, `Eucl`) add what they derive before `⊢` (`x=w0` gives a
label the members leave open). A rule that acts on a member after `⊢`
(every right rule), adds after it (`L¬`), splits the goal or closes it
is refused forwards with the reason. `proof --rocq [FILE]` writes the
finished derivation's certificate, stated as `lvalid` (`labelled_soundness`)
for a root that is not every formula at one world.

```console
$ deduxit prove modal --system K --format json --output outcome.json "[]p -> [][]p"; echo "exit $?"
exit 1
$ deduxit check outcome.json
not valid in K: ⊢ □p → □□p, its countermodel checked
$ echo '{"worlds": [{"atoms": ["p"], "arrows": [0, 1]}, {"atoms": ["p"], "arrows": [1]}]}' > model.json
$ deduxit check --system S4 --sequent "[]p |- [][]p" model.json
holds in S4 at every world: □p ⊢ □□p
$ deduxit prove modal --system K --format latex "[]p -> [][]p"
% not valid in K: a checked countermodel of 3 worlds refutes ⊢ □p → □□p at world 0
\begin{tabular}{lll}
world & sees & forces \\
\hline
$\mathbf{w_{0}}$ & $w_{1}$ &  \\
$w_{1}$ & $w_{2}$ & $p$ \\
$w_{2}$ &  &  \\
\end{tabular}
```

## 14. Cyclic linear logic and the Lambek calculus

`prove linear --mode cyclic` decides unit-free MLL whose formulas keep their order, up to
rotation. `~(A * B)` is `~B par ~A`, and the formulas left of `|-` come
in the reverse order, each negated. So `A, A -o B |- B` holds and
`A -o B, A |- B` does not.

`--mode lambek` decides the Lambek calculus: intuitionistic, in the
order written, with `A \ B` and `B / A` beside `*`. Every sequent of a
proof has a hypothesis; `--mode lambek-star` allows none (the calculus
L*).

Both modes refuse units, additives, exponentials, Mix, weakening and
Rocq certificates.

```console
$ deduxit prove linear --mode cyclic "a * b |- b * a"
unprovable (MLL, cyclic, net engine): the search was exhaustive
$ deduxit prove linear --mode lambek -q "c / b, a, a \ b |- c"
provable (IMLL, Lambek, essential engine)
```

## 15. Settings files and styles

`--settings FILE` reads the settings from one JSON object. The flags set
the same settings, and each flag's help names its key in parentheses:
`--copies` is `linear.search.copies`, `--timeout` is `clock.time_limit_ms`, and
`--memory-limit` is `limits.memory_bytes`.

- The object's keys are any of `clock`, `limits`, `view`, `export` and
  `session`, which every suite reads, and `ordinary`, `linear` and
  `lambda`, each one suite's. `linear` holds `search`, `batch`, `input`
  and `cut`.
- A key left out keeps the command's default, and a misspelt key is an
  error.
- A flag given beside the file overrides the file.

```console
$ echo '{"linear": {"search": {"copies": 0, "engine": "focus"}}}' > settings.json
$ deduxit prove linear --settings settings.json --copies 3 "|- ?(~a * ~a), a * a * a * a"
unprovable (MELL, classical, focus engine): the search was exhaustive
```

### Styles

`--style KEY=VALUE` sets one option of an output format, and may be
given more than once.

- KEY names an option of `--format`'s format. Another format's option
  takes its prefix: `text.`, `latex.`, `typst.`, `svg.`, `png.`, `pdf.`
  or `rocq.`.
- A dotted key reaches into an option: `labels.table.⊸L=⊸_L` relabels
  one rule and leaves the others upright. The key is the rule's name
  as the derivation writes it, in every suite (`→R` of LJ, `→I` of a
  typing derivation, a rule file's own).
- `--style-file FILE` reads every option as JSON, an object per format.
- `prove linear --help`, and each suite's, lists every option.

```console
$ deduxit prove linear --style gap=6 --style bar="=" "A * B |- A * B"
provable (MLL, classical, focus engine)
======= ax      ======= ax
⊢ ~A, A         ⊢ ~B, B
======================= ⊗
    ⊢ ~A, ~B, A ⊗ B
    ================ ⅋
    ⊢ ~A ⅋ ~B, A ⊗ B
```

## 16. The Rust library

The crate `deduxit` on crates.io holds all of it. Its default features
are `parse`, `search`, `serde`, `interactive`, `export`, `rocq`, `sat`
and `protocol` (`search` holds the engines: without it the crate checks
but does not search); `parallel`, `png` and `pdf` are off. Its documentation is at
<https://deduxit.github.io/deduxit/deduxit/> for `main`, and on docs.rs
for the releases:

- the text syntax on `Sequent`;
- every JSON form on its type: `Sequent`, `Proof`, `Outcome`,
  `ProofStructure` and `Interactive`, and ordinary logic's
  `ordinary::Sequent`, `ordinary::Derivation`, `ordinary::Outcome` and
  `ordinary::Interactive` at wire level 8 (level 9 where a derivation
  holds LJ's `cut`, level 10 for an outcome valid by a clausal proof);
- each engine on `Engine`;
- what each suite offers as data, on `protocol`: the kinds of values,
  the operations between them (`ordinary.translate`, `linear.prove`, …)
  with their parameters, the settings each reads and what each promises,
  run and checked over JSON by `protocol::run` and `protocol::check`,
  which are `protocol::Registry::all()`'s (`Registry::new` makes one of
  any list of suites: a suite of another crate, or one of this build
  with some of its operations, `protocol::ordinary::Ordinary::only(&[ordinary::DECIDE])`
  and its kin in `protocol::linear`, `modal`, `lambda` and `rules`,
  whose constants are the operations);
  the manual's chapter "What each suite offers" lists them, and its
  `wire.schema.json` is the JSON Schema of every form;
- the workspace of the command `workspace`, on `protocol`:
  `workspace::Workspace` keeps values and the nodes made from them,
  changed by `Workspace::edit` and taken back by `undo` and `redo`;
  `Workspace::run` makes what is out of date, or `compute` and `accept`
  apart where the run happens elsewhere (a worker of a web page). Its
  JSON is wire level 19, or 32 where a node decides, interpolates or
  resolves an ordinary sequent or a run kept was refused, and reading it
  checks every value again.

### Deciding a sequent

The shortest program parses a sequent, proves it, draws the derivation
and reads the proof back from JSON:

```rust
use deduxit::linear::{Fragment, Mode, Options, Sequent, Verdict, prove};

// Two-sided input becomes one-sided: ⊢ ~A, A ⊗ ~B, B.
let sequent: Sequent = "A, A -o B |- B".parse()?;
assert_eq!(sequent.fragment(), Fragment::MLL);

let outcome = prove(&sequent, Mode::CLASSICAL, &Options::default())?;
let Verdict::Proved(proof) = outcome.verdict() else {
    panic!("the sequent is provable");
};
assert_eq!(
    proof.derivation()?.to_string(),
    "─────── ax   ─────── ax\n\
     ⊢ ~A, A      ⊢ ~B, B\n\
     ──────────────────── ⊗\n\
    \x20 ⊢ ~A, A ⊗ ~B, B"
);

let json = serde_json::to_string(&proof)?;
let back: deduxit::linear::Proof = serde_json::from_str(&json)?;
back.check(Mode::CLASSICAL)?;
```

`Options::default()` bounds the copies of a `?` formula at 3: a library
call without a stop must end. The command has a time limit instead, and
deepens the copy bound until the search decides or the time is up.

### Time limits and the command's settings

The crate reads no clock. A long call takes `Limits` and a stop closure
that the caller writes.

- `prove_within(&sequent, mode, &options, &limits, stop)` searches
  within `limits` until `stop` returns true. The stop is told the work
  done at each poll, so a caller without a clock can bound the work.
- `Settings::default()` is the command's settings as data: its search
  options (no copy bound), its limits and its clock.
- `settings.stop(|| start.elapsed())` (`Settings::stop`) is the
  command's stop. It is given the time since the caller started, and
  fires at `clock.time_limit_ms` in every phase but the classical
  refutation after the search, which runs on within its own work bound.
- To decide as `deduxit prove linear --deterministic` does, take
  `Settings::default().deterministic()` (one thread throughout) and
  call `prove_within` with its `search`, its `limits` and its stop.

### Errors

Every error is `deduxit::Error`. Its `code()` is the stable reason to
branch on. In an intuitionistic mode, a sequent with no intuitionistic
reading is `Error::NotIntuitionistic`; its message names the subformula
that has no reading. An error made without the forest names
occurrences by id, and `describe(&forest)` names them by formula.

### JSON, printing and exports

- `serde_json::from_str::<Outcome>(&json)` reads back the outcome that
  `prove linear --format json` writes, with its proof or disproof. An engine
  name this version does not know keeps its name
  (`outcome.engine().name()`, `built_in()` `None`).
- A `lambda::Term` prints with `Display`, in the default notation and
  within the default limits, so `term.to_string()` is its text.
- `lambda::Term::parse(text, calculus, &limits)` reads a term from the
  text that `--lambda-types` prints (`\x:a. x`, `f : a -> b, x : a |- f x : b`;
  every `λ` with its variable's type, since no type is inferred), and
  `term.check(&limits, |_| false)` type-checks it in its calculus
  (`Calculus::Simple`, `Linear` or `Affine`) and returns the type of
  every subterm. An ill-typed term is `Error::IllTyped` (code
  `ill_typed`) with the reason. A term is also a JSON document (wire
  level 23) that `wire::upgrade::<lambda::Term, _>` reads.
- In an untyped calculus (`Calculus::Untyped`, `UntypedLinear`,
  `UntypedAffine`) a term has no types: `Variable::ty`, `Term::goal` and
  `Typing::ty` are `None`, and its JSON is at level 30 (32 for
  `untyped-linear` and `untyped-affine`).
  `term.reduce(&ReduceOptions::default(), &limits, |_| false, |before,
  step| …)` reduces a term by β (`Strategy::NormalOrder` by default)
  and returns a `Reduction`: the term reached, the steps (each its
  `redex`, a node of the term it was taken on) and the `End`
  (`NormalForm`, or `Steps`/`Nodes` at a bound, not finished);
  `term.write_marked(&mut text, step.redex, &options, &limits, |_|
  false)` returns the redex's byte range in the text.
  `term.principal_type(&limits, |_| false)` returns the untyped term
  typed at its principal simple type, in `Calculus::Simple` and checked,
  or `Error::IllTyped` where it has none.
- A term is built without text from `lambda::Parts::new(calculus)`:
  `atom`, `ty`, `variable`, `type_variable` and `node` add a part and
  return its id, the last node the whole term, and
  `Term::from_parts(parts, &limits)` checks the shape
  (`Error::MalformedTerm` where it is no term; then `check` the types). `Node::operands` and `Node::variables` walk a node,
  `Type::operands` a type, and `term.show_type(ty)` prints a type
  (`Display`).
- `lambda::Drawing::new(&term, &lambda::Options::default(), &limits,
  |_| false)` checks a term and lays out its typing derivation, which
  `export::latex::to_string`, `typst::to_string` and `svg::to_string`
  draw as a proof tree of judgements `Γ ⊢ M : A` under the rules of
  natural deduction (`→I`, `→E`, `ax`, …).
- `export::latex::to_string(&derivation, &options)` returns a derivation
  as LaTeX in one string, with no stop to write: the text is linear in
  the derivation. A derivation of LK or LJ is built within the memory
  bound whatever its drawn size: compare its `drawn_bytes()` with the
  limit before drawing it. `typst::to_string`,
  `svg::to_string` and `rocq::to_string` do the same for their formats.
- Each export's `write` takes any `fmt::Write` and a stop, for a
  derivation written under a time limit.

### Cut elimination

- `proofs::cut::step(&proof, mode, at, &options, &limits, stop)` reduces
  one cut: the node `at`, or with `None` the one the strategy picks. It
  returns the checked proof and the `Step` (`cut`, `formula`, `case`).
- `proofs::cut::eliminate(&proof, mode, at, &options, &limits, stop,
  each)` runs to the end within `cut::Options`, its first step on the
  node `at` where one is given. `each` sees every step and the proof it
  was taken on. It returns the proof reached, the steps and the `End`.
- At first order, a `Step`'s `formula` is a member of the proof the step
  was taken on; that proof's `Proof::formula` writes it as the instance
  it is.
- On nets, `nets::cut::step(&net, at, &options, &limits, stop)` reduces
  one cut link of a `ProofStructure` or a `MellStructure` (`at` a vertex
  of a cut link), and `nets::cut::eliminate(&net, &options, &limits,
  stop, each)` runs to the end; `each` sees every step and the net it
  was taken on.
- `svg::net_step` and `svg::mell_net_step` draw a step; the cut link's
  id is `c<x>-<y>`.

### Ordinary logic

- A sequent is built without text: `ordinary::Formulas::default()`,
  then `atom(name)`, `add(Node::And(a, b))`, and at first order
  `function(name, &args)`, `variable(index)` (the bound variable by de
  Bruijn index, 0 the innermost), `predicate(name, &args)`,
  `equality(s, t)`, `forall(name, body)` and `exists(name, body)`; then
  `ordinary::Sequent::new(formulas, left, right)`, which refuses a free
  variable. A derivation of LK or LJ is `Inference::new(left, right,
  rule)` with `with_principal(side, position)`, `with_premises(ids)`
  and `with_term(t)`, and `Derivation::new(logic, formulas, left, right,
  inferences)`, unchecked until `check`. `Rule::STEPS` lists the rules
  a step takes and `rule.spellings()` their ASCII spellings.
- `ordinary::read_tptp(&text, &limits)` reads a TPTP problem into a
  `Problem` (its sequent and status); `ordinary::tptp_text(&bytes)`
  gives a file's text first, reading a byte that is not UTF-8 in a `%`
  comment and refusing one elsewhere (`Error::Tptp`). Includes are the
  caller's to inline, file by file.
- `ordinary::Options::new(logic)` names the logic; the library has no
  default logic, mode or system. The options also hold the connection
  prover's and the model search's bounds (`path_length`, `model_size`,
  `model_worlds`) and the embedding's linear search options
  (`embedding`), and every call of ordinary logic takes them alone.
- `ordinary::decide(&sequent, &options)` decides within the default
  limits; `ordinary::decide_within(&sequent, &options, &limits, stop)`
  takes the bounds and a stop. Both
  decide by `options.method_for(&sequent)`. `ordinary::Options::method` is `None` by
  default, which means the SAT solver (`ordinary::Method::Sat`): through
  `ordinary::sat::decide_preferring_ljt` for intuitionistic and minimal
  logic, and in classical logic followed by the embedding within
  `ordinary::EVIDENCE_WORK` units of work, on an image of at most as
  many occurrences, whose outcome replaces the
  solver's where it decides. The embedding decides where a translation
  is given or where the SAT solver gives way (`ordinary::gives_way`).
- The `ordinary::Outcome` says which method ran, in `search`:
  `ordinary::Search::Embedding` with the image's outcome,
  `ordinary::Search::Ljt` with LJT's statistics, or
  `ordinary::Search::Sat` with the solver's. It is written and read back
  (`wire::upgrade::<ordinary::Outcome, _>`), its derivation and the
  image's proof unchecked until `Derivation::check` and `Proof::check`.
- `image.outcome(linear, &limits, stop)` (an `ordinary::Image`) turns the
  outcome of a search of the image that the caller ran into the ordinary
  outcome, the derivation read back and checked, or
  `ordinary::Evidence::Image` where a bound refused it.
- `ordinary::ljt::decide(&sequent, logic, &limits, stop)` is LJT alone.
  Its search always ends: it has no copy bound, so it answers `unknown`
  only at a bound or the stop. Its derivation is LJ's with cuts, checked
  like any other.
- A valid verdict holds its evidence, `ordinary::Verdict::Valid(evidence)`:
  `ordinary::Evidence::Derivation`, a checked derivation of LK or LJ,
  `ordinary::Evidence::Clausal`, a checked clausal proof, or
  `ordinary::Evidence::Table`, a truth table no row of which falsifies
  the sequent. `evidence.derivation()` returns the derivation an export
  or a lambda-term needs, or `Error::NoDerivation` (code
  `no_derivation`) for a clausal proof or a table and `Error::NotBuilt` (code `not_built`) for
  `ordinary::Evidence::Image`, the image's proof alone.
- `ordinary::Method::Table` and `ordinary::Method::Tableau` decide
  classical logic. `ordinary::truth_table(&sequent, &limits, stop)`
  makes the `ordinary::TruthTable` (its `rows`, each formula's `value`,
  the `falsifying` rows), refused past `limits.table_atoms` with
  `Refusal::Atoms` (code `too_many_atoms`); a valid sequent's evidence is
  `ordinary::Evidence::Table`. `ordinary::Tableau::of(&derivation,
  stop)` reads a derivation of LK as a signed tableau (its `nodes`, each
  with its `lines`, `expands`, `children` and `end`); the method builds
  one in the goal state, so a closed tableau's evidence is its checked
  derivation, and an open branch gives the countermodel. Both are in
  `outcome.search()` (`ordinary::Search::Table`,
  `ordinary::Search::Tableau`).
- `ordinary::sat::decide(&sequent, logic, &limits, stop)` (feature
  `sat`, `ordinary::Method::Sat`) decides by a SAT solver. In classical
  logic a valid sequent's evidence is the solver's clausal proof
  (`ordinary::sat::ClausalProof`: its variables, clauses and steps),
  which deduxit's own checker accepted; it has no derivation, which the
  embedding gives. In JSON it is
  `"clausal_proof": {"variables", "clauses", "steps"}` in place of
  `derivation`. A sequent that is not valid comes with a checked Kripke
  model, in the verdict (`outcome.verdict.counterexample()`).
- `ordinary::Interactive` proves an LK or LJ sequent step by step:
  `rules`, `apply`, `undo`, `close` and `hint`, the last two through
  `ordinary::decide_within`. Its finished derivation passes
  `Derivation::check`. `candidates(goal, side, position)` gives every
  rule of the logic that acts on the formula with its `Status`:
  `Applies`, `NeedsInput` (a context or a witness), or `Refused` with
  the `StepError` that `apply` returns. `opened_term(goal)` writes a
  quantifier step's term as text that `witness` reads back (`$1` for a
  witness left open), so a program that keeps only the steps can take
  them again. The linear `Interactive` and `rules::Interactive` have
  `candidates` too. The three sessions share their names: `goals()`
  iterates over the open goals, `goal(id)` answers a `Result`,
  `is_finished()` says whether none is open, `finished(…)` returns the
  checked proof or derivation and `derivation_ids()` the goal of each
  drawn inference.
- `ordinary::Rule` reads from its name or an ASCII spelling
  (`"impL".parse::<ordinary::Rule>()`), as the command's `apply` does.
- `deduxit::view` sets how a derivation of any suite is drawn
  (`ViewOptions`, `TextOptions`, `Labels`, `OpenGoal`); `deduxit::session`
  holds what the step-by-step sessions share (`GoalId`, `Inverted`, the
  session's `Options`).
- `view::ViewOptions::structural` draws a derivation of LK or LJ with its
  weakenings and contractions `explicit` or `admissible`.
- `Derivation::term` reads the lambda-term of a checked derivation, or
  of a view of one.
- `ordinary::negative::compare_within(&sequent, &options, &deciding, &limits,
  stop)` translates a classical sequent (`ordinary::negative::Options`:
  the `translation` and the `target` logic), decides both, each in its
  own logic under the bounds and the embedding of `deciding` (an
  `ordinary::Options`), and returns an
  `ordinary::negative::Comparison` with both outcomes and the
  `agreement`; verdicts that differ are `Error::ClaimFails` (code
  `claim_fails`). `ordinary::negative::translate` returns the translated
  sequent alone.
- `ordinary::normal::normalize_within(&sequent, &options, &deciding, &limits,
  stop)` rewrites into the form `ordinary::normal::Options` names
  (`ordinary::normal::Form`: `Nnf`, `Cnf`, `Dnf`, `Tseitin`,
  `PlaistedGreenbaum`) and checks its promise, its claims decided in
  classical logic under the bounds and the embedding of `deciding`; the
  `ordinary::normal::NormalForm` gives the `steps()` (`rule`, `before`,
  `after` in the result's arena), the `result()` and the `checks()`, and
  `is_checked()`. `ordinary::normal::rewrite` makes the steps without
  the check, and `NormalForm::unchecked(form, sequent, steps, result)`
  takes a normal form made elsewhere, which `check` then decides. Past `limits.form_occurrences` it is `Refusal::Form` (code
  `form_too_large`); a promise found false is `Error::ClaimFails`.
- `ordinary::resolution::decide(&clauses, &options, &limits, stop)`
  decides a `Clauses` set (`Clauses::from_dimacs`, or
  `resolution::clauses_of(&sequent, form, &deciding, &limits, stop)` for a
  sequent's negation) by `resolution::Options` (`method`: `Saturation` or
  `Dpll`, `clauses`, `steps`) and returns a `Resolution` whose `verdict`
  is `Refuted` with a checked `Refutation`, `Satisfiable` with a checked
  model's `true_atoms`, or `Unknown`; `trace` holds DPLL's `Event`s.
  `Refutation::new(clauses)` and `resolve(first, second, atom)` build one
  by hand, `check(&limits, stop)` checks one (`Error::InvalidClauseRefutation`);
  `resolution::check_proof(&clauses, bytes, format, &limits, stop)` (feature
  `sat`) checks a DRAT or LRAT proof.
- `ordinary::interpolant::interpolate_within(&sequent, &options, &partition,
  &limits, stop)` decides the sequent as `options` say and returns an
  `ordinary::interpolant::Interpolation` whose `interpolant` gives both
  halves decided (`first()`, `first_outcome()`, `second()`,
  `second_outcome()`); `ordinary::interpolant::Partition` lists the positions
  of the first half. `ordinary::interpolant::interpolant` reads one off a
  derivation you give, refusing one with a cut (`Error::NotCutFree`).

### Modal logic

`deduxit::modal` decides propositional modal logic (the command's
`--system`, section 13).
`"[]p -> [][]p".parse::<modal::Sequent>()` reads the
syntax of ordinary logic with the prefixes `[]` or `□` and `<>` or `◇`.
`modal::System` is one of the fifteen normal systems from K to S5
(`System::S4`, or `"KD45".parse()`); `system.has(Condition::Transitive)`
asks for a condition its frames meet. `modal::decide(&sequent,
&modal::Options::new(System::S4))` answers
`Verdict::Valid(Evidence::Derivation(_))`, a `rules::Derivation` in the
system's labelled calculus (`modal::calculus(system, &limits)`) that the
checker accepted, or `Verdict::NotValid(Some(Counterexample::Kripke(countermodel)))`
with a checked `modal::Countermodel` whose model's arrows are the
accessibility relation itself (`None` where the model is too large to
check). `model.truth(&sequent, system, &limits, stop)` checks a model
you give (the first failing frame condition is `model.frame_fault`).
JSON forms: a sequent as an ordinary sequent with the formulas
`{"□": a}` and `{"◇": a}`, a system as its name, an outcome as
`{"verdict", "system", "sequent", "derivation" | "countermodel", …}`.

### Writing your own engine

A search for linear logic written outside the crate runs through
`linear::search::prove_with(&engine, goal, mode, &options, &limits,
stop)`, which answers an `Outcome` as `prove_goal` does. The engine
implements `linear::search::Decide`: `name` (what `outcome.engine()`
names), `counters` (the fields of `Statistics` it fills, each a
`Counter::new(key, label, meaning)`; by default `Counter::WORK_ONLY`),
`admits` (by default every goal; else `NotTaken::fragment(decides,
goal)`, `NotTaken::mode(mode)`, `NotTaken::Goal` or `NotTaken::Shape`,
which the call answers as `Error::EngineRefused`) and `decide(goal,
mode, &options, &limits, &mut statistics, stop)`, which answers a
`Found`: `Proved(Box<Proof>)`, `Unprovable(Option<Refutation>)` or
`Unknown(Reason)`. The engine reads `goal.occurrences()` in
`goal.forest()`, pairs literals with `forest.dual_literals(a, b)`,
builds its proof over a clone of the forest with `Proof::build(forest,
nodes, root, &limits, stop)`, and asks `stop` with the units of work done
since its last ask; after `stop` answered true it answers
`Unknown(Reason::Stopped)`.

What the call does around it, as around the crate's own engines:
- it checks the proof with the crate's checker, unless
  `Options::check` is off (`outcome.is_checked()` says which); a proof
  the checker refuses is `Error::Rejected`, never a verdict;
- it checks a refutation with the checks of `Disproof::check`; one that
  does not hold is `Error::Refutation`. Every kind but `Exhausted` has a
  constructor (`Unbalanced::new`, `OneSided::new`, `Equation::new`,
  `StateEquation::new`, `Classical::new`, the `_symbol` forms;
  `Saturated::new`, `Basis::new`), and `Disproof::of_goal` makes a
  disproof of a goal within the sequent;
- after `Unprovable(None)` it refutes the goal by the counts of its
  literals or a classical assignment where it can, after `Unknown` by an
  assignment;
- it counts the units against `limits.work` (`Reason::WorkLimit`) and
  tells the caller's stop the search's `Progress`. The memory the
  engine holds is its own to bound.

Every verdict of a search, an outside one too, keeps to one rule: a
proof in `Verdict::Proved` passed the checker where
`outcome.is_checked()` is true, and a refutation in
`Verdict::Unprovable` other than `Exhausted` passed the checks of
`Disproof::check`, unless `Options::check` is off.

This engine searches MLL backwards, on sequents built with
`linear::Formulas` and `Sequent::new(formulas, left, right)`:

```rust
use deduxit::linear::search::{Decide, Found, prove_with};
use deduxit::linear::{
    Counter, Forest, Formulas, Fragment, Goal, Kind, Member, Mode, Node, NotTaken, OccId,
    Options, Proof, ProofNode, ProofNodeId, Refutation, Sequent, Statistics, Verdict,
};
use deduxit::{Error, Limits, Reason};

/// A backward search for MLL in classical mode: a `⅋` first, then an
/// axiom, then every way to share the rest between the two sides of a `⊗`.
struct Mll;

/// The caller's stop fired, or the work passed its bound.
struct Stopped;

/// The search of one goal: the proof's nodes so far, and the stop.
struct Search<'a> {
    forest: &'a Forest,
    nodes: Vec<ProofNode>,
    tried: u64,
    stop: &'a mut dyn FnMut(u64) -> bool,
}

impl Search<'_> {
    /// Returns the node that proves `goal`, `None` where it has no proof.
    fn prove(&mut self, goal: &[OccId]) -> Result<Option<ProofNodeId>, Stopped> {
        self.tried += 1;
        // One unit of work a goal, which the limits count.
        if (self.stop)(1) {
            return Err(Stopped);
        }
        let forest = self.forest;
        let without = |i: usize| {
            let mut rest = goal.to_vec();
            rest.remove(i);
            rest
        };
        if let Some(i) = goal.iter().position(|&o| forest.kind(o) == Kind::Par) {
            let mut premise = without(i);
            premise.extend(forest.left(goal[i]).into_iter().chain(forest.right(goal[i])));
            let found = self.prove(&premise)?;
            return Ok(found.map(|p| self.push(ProofNode::Par(Member::from(goal[i]), p))));
        }
        if let [a, b] = *goal
            && forest.dual_literals(a, b)
        {
            return Ok(Some(self.push(ProofNode::Ax(Member::from(a), Member::from(b)))));
        }
        for (i, &tensor) in goal.iter().enumerate() {
            let (Kind::Tensor, Some(left), Some(right)) =
                (forest.kind(tensor), forest.left(tensor), forest.right(tensor))
            else {
                continue;
            };
            let rest = without(i);
            for mask in 0..1_u32 << rest.len() {
                let (mut first, mut second) = (vec![left], vec![right]);
                for (j, &o) in rest.iter().enumerate() {
                    if mask >> j & 1 == 1 { first.push(o) } else { second.push(o) }
                }
                let (Some(l), Some(r)) = (self.prove(&first)?, self.prove(&second)?) else {
                    continue;
                };
                return Ok(Some(self.push(ProofNode::Tensor(Member::from(tensor), l, r))));
            }
        }
        Ok(None)
    }

    /// Adds a node, after its premises, and returns its id.
    fn push(&mut self, node: ProofNode) -> ProofNodeId {
        self.nodes.push(node);
        ProofNodeId::new(u32::try_from(self.nodes.len() - 1).expect("a small proof"))
    }
}

impl Decide for Mll {
    fn name(&self) -> &'static str {
        "mll"
    }

    fn counters(&self) -> &'static [Counter] {
        const COUNTERS: &[Counter] =
            &[Counter::new("nodes", "goals tried", "the goals the search tried"), Counter::WORK];
        COUNTERS
    }

    fn admits(&self, goal: Goal<'_>, mode: Mode) -> Result<(), NotTaken> {
        let forest = goal.forest();
        let fragment = forest.sequent().fragment();
        if !Fragment::MLL.contains(fragment) {
            return Err(NotTaken::fragment(Fragment::MLL, fragment));
        }
        if mode != Mode::CLASSICAL {
            return Err(NotTaken::mode(mode));
        }
        // The masks of a split hold 16 formulas at most.
        if forest.ids().filter(|&o| forest.atom(o).is_some()).count() > 16 {
            return Err(NotTaken::Shape);
        }
        Ok(())
    }

    fn decide(
        &self,
        goal: Goal<'_>,
        _: Mode,
        _: &Options,
        limits: &Limits,
        statistics: &mut Statistics,
        stop: &mut dyn FnMut(u64) -> bool,
    ) -> Result<Found, Error> {
        let forest = goal.forest();
        let mut search = Search { forest, nodes: Vec::new(), tried: 0, stop };
        let found = search.prove(&goal.occurrences());
        statistics.nodes = search.tried;
        match found {
            Err(Stopped) => Ok(Found::Unknown(Reason::Stopped)),
            // The search tried every rule: the goal has no proof.
            Ok(None) => Ok(Found::Unprovable(None)),
            Ok(Some(root)) => {
                let proof = Proof::build(forest.clone(), search.nodes, root, limits, |_| false)?;
                Ok(Found::Proved(Box::new(proof)))
            }
        }
    }
}

// A ⊗ B ⊢ B ⊗ A and A ⊗ B ⊢ A.
let sequent = |swapped: bool| {
    let mut formulas = Formulas::default();
    let (a, b) = (formulas.atom("A")?, formulas.atom("B")?);
    let both = formulas.add(Node::Tensor(a, b))?;
    let right = if swapped { formulas.add(Node::Tensor(b, a))? } else { a };
    Sequent::new(formulas, vec![both], vec![right])
};
let (options, limits) = (Options::default(), Limits::default());

let forest = Forest::new(&sequent(true)?)?;
let goal = Goal::conclusion(&forest);
let outcome = prove_with(&Mll, goal, Mode::CLASSICAL, &options, &limits, |_| false)?;
assert!(matches!(outcome.verdict(), Verdict::Proved(_)));
assert!(outcome.is_checked());
assert_eq!(outcome.engine().name(), "mll");

// The search finds no proof, and the front door says why: B is left over.
let forest = Forest::new(&sequent(false)?)?;
let goal = Goal::conclusion(&forest);
let outcome = prove_with(&Mll, goal, Mode::CLASSICAL, &options, &limits, |_| false)?;
let Verdict::Unprovable(disproof) = outcome.verdict() else {
    panic!("A ⊗ B ⊢ A has no proof");
};
assert!(matches!(disproof.refutation(), Refutation::Unbalanced(_)));

// The engine does not take an intuitionistic goal.
let refused = prove_with(&Mll, goal, Mode::INTUITIONISTIC, &options, &limits, |_| false);
assert_eq!(refused.unwrap_err().code(), "engine_refused");
```

A logic of your own needs no engine: its rules as a rule file
(`rules::Calculus`), a derivation in them (`rules::Derivation`), and
`Derivation::check`; the exports draw it through `rules::Drawing` as any
derivation. Hilbert's calculus of implication and its proof of `a → a`:

```rust
use deduxit::rules::{Calculus, Derivation, Drawing, Node, Step};
use deduxit::{Limits, export::latex, wire};

// The axioms K and S, and modus ponens.
const HILBERT: &str = r#"{"version": 15, "name": "Hilbert",
  "connectives": [{"name": "→", "arity": 2, "associativity": "right"}],
  "sequent": [{"name": "formula", "discipline": "multiset", "least": 1, "most": 1}],
  "variables": {"formula": ["A", "B", "C"]},
  "rules": [
    {"name": "K", "conclusion": {"formula": [["→", "A", ["→", "B", "A"]]]}},
    {"name": "S", "conclusion": {"formula": [["→", ["→", "A", ["→", "B", "C"]],
                                              ["→", ["→", "A", "B"], ["→", "A", "C"]]]]}},
    {"name": "MP", "premises": [{"formula": [["→", "A", "B"]]}, {"formula": ["A"]}],
     "conclusion": {"formula": ["B"]}}]}"#;

let limits = Limits::default();
let mut file = serde_json::Deserializer::from_str(HILBERT);
let hilbert: Calculus = wire::upgrade(&mut file, &limits)?;

// ⊢ a → a from S, K and K.
let mut derivation = Derivation::of(&hilbert);
let terms = derivation.terms_mut();
let a = terms.atom("a", "formula")?;
let a_a = terms.apply("→", &[a, a])?;
let a_aa = terms.apply("→", &[a, a_a])?;
let aa_a = terms.apply("→", &[a_a, a])?;
let a_aa_a = terms.apply("→", &[a, aa_a])?;
let then = terms.apply("→", &[a_aa, a_a])?;
let s = terms.apply("→", &[a_aa_a, then])?;
let s = derivation.push(Node::new(&[vec![s]], Step::Rule("S")))?;
let k = derivation.push(Node::new(&[vec![a_aa_a]], Step::Rule("K")))?;
let first = derivation.push(Node::new(&[vec![then]], Step::Rule("MP")).premises(&[s, k]))?;
let k = derivation.push(Node::new(&[vec![a_aa]], Step::Rule("K")))?;
derivation.push(Node::new(&[vec![a_a]], Step::Rule("MP")).premises(&[first, k]))?;
derivation.check(&hilbert, &limits, |_| false)?;

// `a` alone is no instance of K.
let mut wrong = Derivation::of(&hilbert);
let a = wrong.terms_mut().atom("a", "formula")?;
wrong.push(Node::new(&[vec![a]], Step::Rule("K")))?;
let error = wrong.check(&hilbert, &limits, |_| false).unwrap_err();
assert_eq!(error.code(), "invalid_derivation");

let drawing = Drawing::new(&hilbert, &derivation, &limits)?;
let tex = latex::to_string(&drawing, &latex::Options::default())?;
assert!(tex.starts_with(r"\begin{prooftree}"));
```

For ordinary logic, a search of your own answers with
`ordinary::Outcome::of_derivation(derivation, &limits, stop)` (valid,
once `Derivation::check` passed), `Outcome::of_countermodel(found,
logic, &limits, stop)` (not valid, once `Counterexample::check` passed)
or `Outcome::unknown(logic, reason)`. Its `search` is `Search::Given`,
written `{"method": "given"}` at wire level 32, and `method()` is
`None`.

### A calculus given as data

`deduxit::rules` checks a derivation against rules you give, and
`deduxit check` runs it (the manual's chapter "Check a derivation in
your own rules").

- A rule file is JSON, read with `wire::read::<rules::Calculus>(text,
  &limits)`, and a built-in one by name with `rules::built_in(name,
  &limits)` (`rules::NAMES`, and `G3S4` for a modal system's calculus):
  `connectives` (`name`, `arity`), `sequent` (the zones, each with a
  `discipline`: `set`, `multiset` or `sequence`), `variables` by sort,
  `contexts`, and `rules`, each a `name`, `premises` and a `conclusion`.
  A sequent is an object keyed by zone; a pattern is a declared name or
  an array `["∧", "A", "B"]`. `rules::LK`, `LJ`, `LM`, `LL`,
  `TABLEAU`, `NJ`, `NK`, `NM` and the variants `NK_DNE`, `NK_LEM`,
  `NJ_DEFINED`, `NK_DEFINED`, `NM_DEFINED` are complete files to copy
  from, and `rules::SCHEMA` is the format's JSON Schema.
- Natural deduction (the manual's chapter "Check a proof in natural
  deduction"): a judgement is one formula, a hypothesis a node of its
  own, and `→I`, `∨E`, `¬I`, `↔I` and the classical `RAA` discharge
  hypotheses by scope; every elimination takes its main premise first
  (`→E`: `A → B`, then `A`). `NK` is `NJ` with `RAA`, `NM` is `NJ`
  without ex falso `⊥E`; a `-defined` file has no `¬` (write `A → ⊥`).
  Each derives exactly what `prove ordinary --logic` calls valid in its logic.
- A derivation is JSON too (`rules::Derivation`): `calculus`, `terms`
  (an atom's name, or `["∧", 0, 1]` over earlier terms) and `nodes`,
  premises first, each with its `sequent` (per zone, indices of terms),
  its `rule`, its `premises` and, under `at`, the positions of the
  formulas the rule acts on (`Calculus::positions` says how many and
  in what order: the conclusion's members first, zone by zone, then each
  premise's; a member whose place its zone fixes takes none). In Rust,
  `rules::Derivation::of(&calculus)` starts one, and `push(Node::new(
  &sequent, Step::Rule(name)).premises(&[id]).positions(&[0]))` adds a
  node, `id` a node `push` returned before.
- `derivation.check(&calculus, &limits, stop)` answers `Ok` for "valid
  in the calculus given" and `Error::InvalidDerivation` with the first
  step that fails. It says nothing about whether the rules are sound.
- A node with `"hypothesis": true` is a hypothesis of its `scope`. A
  premise with `discharges` closes a scope, as natural deduction's `→I`
  does.
- `deduxit check FILE` checks a derivation that names a built-in
  calculus (`LK`, `LJ`, `LM`, `LL`, `tableau`, and natural deduction's
  `NJ`, `NK`, `NM`, `NK-DNE`, `NK-LEM`, `NJ-defined`, `NK-defined`,
  `NM-defined`); `--calculus FILE` gives a rule file. The verdict line starts `valid in the calculus given`;
  exit 0 valid, 1 invalid, 3 a limit, 2 a rule file that is no
  calculus. Text lists the nodes; `--format latex|typst|svg|png|pdf`
  draws the derivation as a tree (natural deduction's hypotheses bare at the
  leaves, the discharged ones `[A]¹` with the rule `→I¹`), and
  `--layout fitch` (`view.layout`) writes a Fitch proof in every format:
  numbered lines, each `RULE 1, 2–4` citing lines and subproofs, the
  package `fitch` in LaTeX and `fitchcraft` in Typst.
- `deduxit interact calculus --calculus CALCULUS "SEQUENT"` builds a derivation
  step by step, the sequent written with the calculus's connectives
  (`->`, `/\`, `[]`, `<>`, `|-` read as `→`, `∧`, `□`, `◇`, `⊢` where
  it has them);
  `--assume SEQUENT` adds a hypothesis. Its commands: `goals`, `rules
  G` (each rule with the member numbers it acts on and what it
  `needs`), `apply G RULE [N…] [NAME=TEXT…]` (backwards; `NAME=TEXT`
  gives a variable or context the goal leaves open), `derive G RULE
  L… [NAME=TEXT…]` (forwards from the lines L… in force at goal G, its
  conclusion a new line; in a calculus with contexts, a sequent
  calculus, from members L… of goal G before `⊢`, a rule whose one
  premise only adds members there, which join the goal), `assume G [L]` (closes goal G by line L, or
  by the line in force equal to it), `close [G]` (in the natural
  deduction calculi deduxit ships, NJ, NK, NM and their variants: the
  search proves goal G, or every open goal, from the lines in force, in
  LJ, LK or LM through the embedding, and takes the proof rewritten
  into the calculus step by step, normal and checked; a goal with no
  proof stays open, `not valid in … logic`), `undo`, `show [--FORMAT]
  [FILE]` and `proof [--FORMAT] [FILE]` (as in the other sessions: a
  line per node, `--json`, `--latex`, `--typst`, `--svg`, `--png`,
  `--pdf`, or the format a FILE's extension names, JSON for another),
  `save FILE`, `load FILE`. Each goal lists the lines in force,
  numbered from 1 for good; a rule that discharges a hypothesis applies
  backwards and opens its subproof. Every step is checked by the
  calculus's checker. In the library this is `rules::Interactive`
  (`within`, `rules`, `candidates`, `apply` with an `rules::Apply`, `derive` with a
  `rules::Derive`, `extend` with an `Apply` in a sequent calculus,
  `lines`, `assume`, `cite`, `close` and `hint` in natural deduction
  (`ordinary::natural::Closed`, `Hint`, its steps `Hinted`), `undo`,
  `finished`); `rules::Derivation::natural(&derivation, &calculus,
  &limits, stop)` rewrites a checked derivation of LK, LJ or LM into a
  normal one of a natural deduction calculus, checked; a
  session's JSON is at wire level 17, or 18 once it holds a derived
  line. `rules::Drawing::new(&calculus, &derivation, &limits)`
  lays a derivation out for the exports: `export::svg::to_string`,
  `latex` and `typst` draw it as they draw LK's.
  `rules::Fitch::new(&calculus, &derivation, &FitchOptions::default(),
  &limits)` makes its Fitch proof (`Display` writes it as text, the
  exports draw it), or `Error::NotFitch` with the reason where no order
  of the lines keeps every subproof together.

## 17. The web bindings

An agent with a shell uses the command instead; this section is for a
program in a browser.

The page at <https://deduxit.github.io/> is the prover in a browser, for
people: a sequent proved step by step with the mouse. Its engine is the
unpublished crate `deduxit-web` (`web/` in the repository).
`nix build github:deduxit/deduxit#deduxit-web` builds the WebAssembly
module and its JavaScript, and beside them the renderers' module
(`deduxit_web_render.js`, the crate `deduxit-web-render`), whose one
call is `render`.

- Every call takes JSON text and answers JSON, SVG or bytes. No call
  keeps anything for the next.
- Every call but `about` and `defaults` takes the page's settings: the
  JSON of the library's `Settings`, laid over a browser tab's defaults
  (which `defaults` returns).
- A failed call throws the error's JSON (section 8).

The session calls are one set for every suite that proves step by step:
`start(suite, statement, parameter, settings)`, `view(suite, session,
settings)`, `candidates(suite, session, goal, place, settings)`,
`apply(suite, session, goal, step, settings)`, `undo(suite, session,
settings)`, `close(suite, session, goal, settings)` and `hint(suite,
session, goal, settings)`, `suite` being `ordinary`, `linear` or `rules`.
They are the library's `protocol::Session` (`Registry::all().session(suite)`):
a call that changes the session answers `{"session", "view", …}`, and
every view says `finished`, whether no goal is open.

The calls of linear logic, `suite` `linear` (its parameter the mode):

- reading: `about`, `defaults`, `read`, `read_as`;
- a session: the session calls, and `rules`, `split_passes`, `cut`,
  `invert_all`, `fill`, `close_all`, `proof`, `term` (the lambda-term);
- one call: `prove linear`, `draw`, `draw_net`, `export`, `certificate`, and
  `render` in the renderers' module;
- cut elimination step by step and to the end, on terms and on nets:
  `cuts`, `cut_step`, `eliminate`, `net_cuts`, `net_cut_step`,
  `net_eliminate`.

A sequent with quantifiers is typed as for the command. A step's JSON
is `{"position", "rule", "left", "witness"}`: `witness` is the witness
of `∃R` or `∀L` as text, and left out it stays open (`$1`). `rules`
marks such a rule `"witness": true`. `candidates`, its place
`{"position"}`, answers every rule of the formula as `{"rule",
"status"}`: `applies`, `needs_input` with `needs` (`split` or
`witness`), or `refused` with `refusal`, the error `apply` would throw
for the step. `hint` on a goal of instances
closes it in a copy of the session. The first-order bounds are the
settings `linear.search.witness_depth`, `linear.search.instances` and `limits.terms`.

An ordinary tab (LK and LJ) has the session calls with `ordinary` (its
parameter the logic) and calls of its own, its session the library's
`ordinary::Interactive` at wire level 8:

- `ordinary_draw`, `ordinary_term`, `ordinary_invert_all`;
- `ordinary_rules(session, goal, side, position, settings)`, and
  `candidates` with the place `{"side", "position"}`, every rule
  (`needs` `context` or `witness`);
- the view's `opened` lists each quantifier step's `inference` and the
  `term` it took as text (`null` for a witness left open), which a
  replay gives `apply` as the step's `witness`;
- `apply`, which takes a step `{"side": "left"|"right",
  "position", "rule": "→L", "split": {"left": [..], "right": [..]}}`;
  with `split` left out, the premises share the context; `"witness":
  "TEXT"` gives `∀L` and `∃R` their term, and `ordinary_rules` marks
  those rules `"witness": true`;
- `hint`, whose `steps` are the weakenings and contractions at the root
  of the derivation found and the rule above them, which `apply` takes
  in turn (a `∀L` or `∃R` with its `witness` as text where the goal
  holds the term);
- `close` and `hint` decide a first-order goal as the
  session's `close` does: a proof grafted, checked, or a finite
  countermodel in the outcome's `structure`;
- `ordinary_export`, in `text`, `latex`, `typst`, `svg` or `rocq`.
- `ordinary_translate(sequent, options, settings)`, `options` being
  `{"translation": "kuroda", "target": "intuitionistic"}` or `""`, and
  `ordinary_interpolate(sequent, logic, partition, settings)`,
  `partition` being `{"left": [0], "right": []}` or `""`, answer the
  documents `seq translate` and `interpolate` write as JSON.
- `ordinary_normalize(sequent, options, settings)`, `options` being
  `{"form": "cnf"}` or `""`, and `ordinary_resolve(sequent, options,
  settings)`, `options` being `{"form": "cnf", "method": "dpll",
  "clauses": 2000, "steps": 100000}` (every key optional) or `""`,
  answer the documents `seq normalize` and `resolve` write as JSON.
- A refutation by hand: `ordinary_clauses(sequent, form, settings)`
  starts one from the clauses of the sequent's negation,
  `ordinary_resolve_step(refutation, first, second, atom, settings)`
  adds the resolvent of clauses `first` and `second` (from 0) on the
  atom `atom` (from 1), answering `{"refutation", "added", "finished"}`,
  and `ordinary_refutation_check(refutation, settings)` checks every
  step, answering `{"finished"}`; a step the clauses do not allow is
  refused (`step`).
- `ordinary_tableau_review(text, sequent, settings)` checks a tableau
  written by hand, as `check --tableau` does (`sequent` `""` for none),
  and answers the review `check --tableau --format json` writes.

A tab in a calculus given as data has the session calls with `rules`
and the calls `rules_…`, its session the library's `rules::Interactive`
at wire level 17 (18 once it holds a line a forward step derived),
which holds the rule file:

- `rules_calculus(name)` gives a built-in rule file, by the names
  `check --calculus` takes; `rules_read(calculus, settings)` reads one, or a
  name, and answers its `name`, `description`, `zones` and `rules`;
- `start("rules", statement, calculus, settings)`, the statement the
  goal in the calculus's own syntax, or `{"goal", "assumptions"}` with
  hypotheses;
- `view`, which reads a saved session and checks every step again;
- `rules_rules(session, goal, settings)`, each step `{"rule", "at",
  "needs"}`, and `candidates` with the place `""`, every rule with its
  `status`, one refused with `at` empty and `refusal`;
- `apply`, which takes a step `{"rule", "at": [members],
  "given": {"Γ′": "a, b"}}`, `step_needs` naming what must be given;
- `rules_derive(session, goal, step, settings)`, a forward step
  `{"rule", "lines": [2, 3], "given": {}}` from lines in force to a new
  line, answering its number `line`; `rules_cite(session, goal, line,
  settings)`, which closes a goal by a line equal to it; each goal of
  the view lists its `lines` in force, `{"line", "fitch", "sequent"}`,
  `line` the number the calls take and `fitch` the number the Fitch
  drawing shows;
- `rules_assume(session, goal, settings)`, `undo` (`reopened`, or for a
  forward step `removed`, the line's number);
- `close` and `hint` in a natural
  deduction calculus deduxit ships: the ordinary outcome of the goal
  (`outcome`, the lines in force its hypotheses), `close` taking the
  proof found step by step (`refused` the refusal of a bound, or
  `null`), `hint` its first step as `steps: [{"rule", "given"}]`, which
  `apply` takes as it is (`rule` `null`: close the goal by
  `rules_assume`); another calculus is refused with `not_applicable`;
- `rules_check`, the finished derivation's verdict, "valid in the
  calculus given";
- `rules_draw` and `rules_export` in `latex`, `typst` or `svg`, a
  Fitch proof with the settings' `view.layout` `fitch` (`not_fitch` with
  the reason where none writes the session).

`about` lists the suites in the page's order, each with `session`
(whether the session calls take it), the prefix of its other calls, the
parameter its statement takes (`logic`, `mode`, `system`, `calculus`),
every value and a default where it has one.

## 18. Rocq certificates and the Rocq library

`--format rocq` writes a certificate: a Rocq file that states the
sequent's derivability, or its non-derivability, and proves it.
`--standalone` adds the imports, and `--lemma NAME` names the lemma.

### Checking a certificate

With Nix (and flakes on), one command checks a certificate written with
`--standalone`: `nix run github:deduxit/deduxit#check-certificate --
proof.v`. It compiles the file against the kernel its import lines
name, at the versions the flake pins, then asks Rocq which axioms each
lemma rests on. It exits with:

- 0 when the certificate holds;
- 1 when Rocq refuses the file, or a lemma rests on an axiom (a
  classical certificate over `Prop` may use the excluded middle);
- 2 when the file cannot be read.

Without Nix, compile the certificate with the kernel on the load path:
`rocq compile -R path/to/nanoyalla NanoYalla proof.v`, or for the kernel
`deduxit` `rocq compile -Q path/to/rocq-deduxit/theories Deduxit proof.v`.
Rocq prints nothing for a certificate it accepts. `rocq-deduxit` is not
yet in opam's archive: build it from its repository, or pin it with opam
at the tag of the version `deduxit::export::rocq::DEDUXIT` names
(`v0.9.0` for deduxit 0.9.0, `v0.8.0` for 0.8.0, `v0.6.0` for 0.6.0
and 0.7.0).

### Kernels

`--kernel` names the kernel a certificate is written for.

- `nanoyalla` is the default for classical linear logic: NanoYalla, the
  kernel of Click & coLLecT, at the version `prove linear --help` names. Its
  certificate is a proof script checked rule by rule. It refuses Mix and
  affine weakening; a refused certificate leaves the verdict and its
  exit status, with the reason on standard error.
- `deduxit` is the default for Mix, affine and intuitionistic logic and
  for a sequent with a quantifier: the Rocq library `rocq-deduxit`, in
  its own repository (`github.com/deduxit/rocq-deduxit`). Its
  certificate is a proof term that the library's checker accepts. A
  compound formula the term names at several places may be bound once,
  `let f'1 := … in`, inside the term (the largest ones, as many as make
  Rocq's check faster); the statement writes every formula out.

A first-order proof is stated in the library's first-order development
(`ll (symbol := string) Calculus.classical`,
`ill (symbol := string) Intuitionistic.intuitionistic`, …). Predicates
apply to terms, `bound 0` is the innermost quantifier's variable and
`eigen 0` an eigenvariable. A `∀` step names its body and its
eigenvariable, and a `∃` step its witness.

### Unprovable sequents

An unprovable sequent gets a certificate that the calculus does not
derive it, for every refutation kind but `exhausted`, `saturated`,
`basis` and, with a quantifier, `equation`. The library's weighted count
(`weighted_refutation`, `affine_refutation`: weights per atom, the
atoms that no firing reaches declared dead) proves `one_sided`, the
`_symbol` kinds and `state_equation`. The other kinds have theorems of
their own.

```console
$ deduxit prove linear --format rocq "A * B |- B * A"
(* provable (MLL, classical, focus engine) *)
Lemma certificate (A B : formula) : ll [parr (dual A) (dual B); tens B A].
Proof.
apply (parr_r_ext []); cbn_sequent.
apply (ex_perm_r [2; 0; 1] [dual B; tens B A; dual A]).
apply (tens_r_ext [dual B]); cbn_sequent.
{
  ax_expansion.
}
{
  ax_expansion.
}
Qed.
$ deduxit prove linear --format rocq "forall x. p(x) |- exists y. p(y)"
(* provable (MLL1, classical, focus engine) *)
Lemma certificate : ll (symbol := string) Calculus.classical [fex (covar "p" [bound 0]); fex (var "p" [bound 0])].
Proof.
  apply (soundness_classical String.eqb String.eqb_spec
    (Exists (covar "p" [bound 0]) (eigen 0) (Exists (var "p" [bound 0]) (eigen 0) (Ax "p" [eigen 0])))).
  vm_compute. reflexivity.
Qed.
$ deduxit prove linear --mode intuitionistic --format rocq "!d, !(c * d * d -o 1) |- c * c"
(* unprovable (IMELL, intuitionistic, horn engine): c occurs 2 more times on the right than on the left outside the exponentials, and every occurrence of it below one, which copies add, is on the right, so they cannot all meet in axioms (an implication's antecedent counts on the other side) *)
Lemma certificate : ~ ill (atom := string) intuitionistic [ioc (ivar "d"); ioc (ilmap (itens (itens (ivar "c") (ivar "d")) (ivar "d")) ione)] (itens (ivar "c") (ivar "c")).
Proof.
  apply (iweighted_refutation (weight_of String.eqb [("c", 1%Z)])
    (fun a => existsb (String.eqb a) []) true _).
  vm_compute. reflexivity.
Qed.
$ deduxit prove linear --format rocq "A & B |- A * B"
no certificate: an exhausted search states no invariant, so only the search rules the proofs out and Rocq has nothing to check
(* unprovable (MALL, classical, focus engine): the search was exhaustive *)
```

## 19. Mistakes to avoid

Each mistake, its fix, and the hint the command prints where it prints
one.

### A sequent without `prove linear`

`deduxit "A |- A"` is no command. Write `deduxit prove linear "A |- A"`; the
error suggests it.

```console
$ deduxit "A |- A"; echo "exit $?"
error: unrecognized subcommand 'A |- A'

  tip: to decide a sequent, run deduxit prove linear "A |- A"

Usage: deduxit <COMMAND>

For more information, try '--help'.
exit 2
```

### An unquoted sequent

`*`, `|`, `&`, `!` and `?` mean something to the shell, and an unquoted
`-o` reads as `--output`. Quote the sequent; the error shows it quoted.

```console
$ deduxit prove linear A, A -o B ⊢ B; echo "exit $?"
error: unexpected argument 'A' found

  tip: quote the sequent: deduxit prove linear "A, A -o B ⊢ B"

Usage: deduxit prove linear [OPTIONS] [SEQUENT]

For more information, try '--help'.
exit 2
```

### `->` in linear logic

`->` is ordinary logic's arrow. Write `-o` for the linear implication,
or add `--logic classical` (or another logic) for ordinary logic; the
error says both.

```console
$ deduxit prove linear "A, A -> B |- B"
error: cannot parse the sequent
  A, A -> B |- B
        ^ unexpected ">", expected the `o` of `-o`
  -> is ordinary logic's arrow: write -o, or run deduxit prove ordinary
```

### A file of `NAME: SEQUENT` lines without `--input-format lines`

Without the flag the file is one sequent, and the parse fails at the
first `:`. Add `--input-format lines`; the error suggests it.

```console
$ printf 'identity: A |- A\nmp: A, A -o B |- B\n' > sequents.txt
$ deduxit prove linear --file sequents.txt
error: cannot parse the sequent
  identity: A |- A
          ^ unexpected ":" at line 1, character 9, expected a connective, `,` or `|-`
  to read one sequent per line, add --input-format lines
```

### Reading unknown as unprovable

Unknown (exit status 3) means a limit ended the search. Raise the limit
the line names, or name a bound (`--copies N`, `--work-limit N`) to get
a definite answer within it.

### The classical syntax in intuitionistic mode

Intuitionistic linear logic has no negation: `~`, `par`, `|`, `?` and
`bot` are refused, and so is a second formula right of `|-`. Put the
hypotheses left of `|-` and write `A -o B`; the error says what to write
instead (section 3). `--ill-syntax one-sided` reads the classical syntax
as the one-sided sequent it stands for.

### A mode on `check`

`check` takes the mode its file states, so a proof of `prove linear
--mode intuitionistic` needs no `--mode`. A `--mode` that names another
mode is an error, exit status 2, and the error says to name the mode the
proof was found in, or none.

### Reading a one-sided derivation as two-sided

A classical derivation is one-sided unless `--classical-sides two` is
given: `⊢ ~A, A` is the axiom `A ⊢ A`.

### An unused hypothesis

Linear logic uses every hypothesis exactly once, so `A, B |- A` is
unprovable. Where an unused hypothesis is the problem, the verdict line
names `--mode affine`, which lets a hypothesis go unused (section 5).
