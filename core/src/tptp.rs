// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! What the readers of TPTP-style files share: the provability a file's
//! header claims ([`Status`]).
//!
//! Two readers take such files: [`lltp::read`](crate::linear::lltp::read)
//! reads a problem of linear logic from the LLTP library, and
//! [`ordinary::read_tptp`](crate::ordinary::read_tptp) a problem of
//! ordinary logic in TPTP's `fof` syntax, as the ILTP library writes
//! them. Each returns the status with the sequent.
//!
//! Needs the cargo feature `parse` (on by default).

use crate::Error;
use crate::errors::ParseError;

/// The character the clause reader puts for a `-` inside an atom name.
pub(crate) const HYPHEN: char = '‿';

/// The character the clause reader puts for a `.` inside an atom name.
pub(crate) const DOT: char = '·';

/// The provability a TPTP-style file's header claims: the first
/// `Status (intuit.)` or `Status (linear)` comment's, else the first plain
/// `Status` comment's. It is the file's claim, not a checked fact.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// `Theorem`: the sequent is provable.
    Theorem,
    /// `Non-Theorem` or `CounterSatisfiable`: the sequent is not provable.
    NonTheorem,
}

/// The clauses of a TPTP-style file: its text with the names made
/// readable, where each formula stands in that text, by role, and the
/// status its header claims.
pub(crate) struct Clauses {
    /// The file's text without comments, a `-` inside a name written as
    /// [`HYPHEN`] and a `.` as [`DOT`].
    pub(crate) code: String,
    /// The formulas of the clauses with the role `axiom`, `hypothesis`,
    /// `lemma` or `theorem`, and of `cnf` clauses with `negated_conjecture`,
    /// each with whether it is a `cnf` clause.
    pub(crate) hypotheses: Vec<(std::ops::Range<usize>, bool)>,
    /// The formula of the one clause with the role `conjecture`, if any.
    pub(crate) conjecture: Option<std::ops::Range<usize>>,
    /// The provability the header claims.
    pub(crate) status: Option<Status>,
}

impl Clauses {
    /// Returns the hypotheses' formulas, in the order of the file, each
    /// with whether it is a `cnf` clause, whose variables no quantifier
    /// binds.
    pub(crate) fn hypotheses(&self) -> impl Iterator<Item = (&str, bool)> {
        self.hypotheses
            .iter()
            .map(|(r, clausal)| (&self.code[r.clone()], *clausal))
    }

    /// Returns the clauses' text: the file's without comments, with the
    /// names made readable.
    pub(crate) fn code(&self) -> &str {
        &self.code
    }

    /// Returns the conjecture's formula, if the file has one.
    pub(crate) fn conjecture(&self) -> Option<&str> {
        self.conjecture.clone().map(|r| &self.code[r])
    }

    /// Returns the byte of `file`, the text these clauses were read from,
    /// that byte `at` of the clauses' text stands for. The clauses' text
    /// keeps the file's lines, and one character for each of the file's
    /// up to a comment, so a line and a character's place in it carry
    /// over.
    fn in_file(&self, file: &str, at: usize) -> usize {
        let before = &self.code[..at];
        let line = before.matches('\n').count();
        let column = before[before.rfind('\n').map_or(0, |n| n + 1)..]
            .chars()
            .count();
        let start: usize = file.split_inclusive('\n').take(line).map(str::len).sum();
        let rest = &file[start..];
        start
            + rest
                .char_indices()
                .nth(column)
                .map_or(rest.len(), |(i, _)| i)
    }

    /// Returns `error`, a parse error in text assembled from the clauses'
    /// formulas, placed in `file`, the text the clauses were read from.
    ///
    /// `at` maps a byte of the parsed text to a byte of the clauses' text,
    /// and says whether it lies at or past a formula's end. An error
    /// there is placed at the file's next character that is not white
    /// space, where the formula should have gone on.
    pub(crate) fn located(
        &self,
        file: &str,
        error: &ParseError,
        at: impl Fn(usize) -> (usize, bool),
    ) -> ParseError {
        let (byte, ended) = at(error.span.start);
        let mut start = self.in_file(file, byte);
        if ended {
            let rest = &file[start..];
            start += rest.len() - rest.trim_start().len();
        }
        // An error that spans a word, or carries a hint, keeps both.
        if error.hint.is_some() || error.span.len() > 1 {
            let end = self.in_file(file, at(error.span.end).0);
            let mut placed = ParseError::spanning(file, start..end.max(start), error.expected);
            if let Some(hint) = error.hint {
                placed = placed.with_hint(hint);
            }
            return placed;
        }
        ParseError::new(file, start, error.expected)
    }
}

/// Splits a file of `fof(name, role, formula).` clauses as
/// [`lltp::read`](crate::linear::lltp::read) describes, and checks that no formula is empty and that there is
/// at most one conjecture. Where `cnf` is set it takes TPTP's `cnf(name,
/// role, clause).` too, its role `negated_conjecture` a hypothesis and
/// `conjecture` refused.
///
/// `error` makes the error for a file of the wrong form from its message;
/// a second conjecture is [`Error::SeveralConjectures`] whatever `error`
/// makes.
pub(crate) fn clauses(text: &str, error: fn(String) -> Error, cnf: bool) -> Result<Clauses, Error> {
    // The first status for the problem's logic, `(intuit.)` or `(linear)`,
    // and the first plain one. A status for the logic that says neither
    // `Theorem` nor `Non-Theorem` (`Open`, `Unsolved`) is no claim, and
    // the plain one, a classical claim, does not stand in for it.
    let (mut status, mut plain): (Option<Option<Status>>, Option<Option<Status>>) = (None, None);
    let mut code = String::with_capacity(text.len());
    for line in text.lines() {
        let (before, comment) = line.split_once('%').unwrap_or((line, ""));
        if let Some((key, word)) = comment
            .split_once("Status")
            .and_then(|(_, r)| r.rsplit_once(':'))
        {
            let word = word.trim();
            let value = if word.starts_with("Theorem") {
                Some(Status::Theorem)
            } else if word.starts_with("Non-Theorem") || word.starts_with("CounterSatisfiable") {
                Some(Status::NonTheorem)
            } else {
                None
            };
            let slot = if key.contains("(intuit") || key.contains("(linear") {
                &mut status
            } else {
                &mut plain
            };
            if slot.is_none() {
                *slot = Some(value);
            }
        }
        // The lookahead reads bytes: every character it tests is ASCII, and
        // no byte of a longer character is an ASCII name character.
        let bytes = before.as_bytes();
        let name = |j: usize| bytes.get(j).is_some_and(|&b| is_name_byte(b));
        for (i, c) in before.char_indices() {
            // A `-` or `.` between two characters of a name belongs to the
            // name, unless the `-` starts the operator `-o`. A `-o` with a
            // name character on both sides reads both ways and is refused.
            let inner = i > 0 && name(i - 1) && name(i + 1);
            let o = bytes.get(i + 1) == Some(&b'o');
            code.push(match c {
                '-' if inner && !(o && !name(i + 2)) => {
                    if o {
                        return Err(error(glued(before, i)));
                    }
                    HYPHEN
                }
                '.' if inner => DOT,
                c => c,
            });
        }
        code.push('\n');
    }

    let mut hypotheses = Vec::new();
    let mut conjecture = None;
    let mut rest = code.trim_start();
    while !rest.is_empty() {
        let (clausal, after) = match rest.strip_prefix("fof") {
            Some(after) => (false, Some(after)),
            None if cnf => (true, rest.strip_prefix("cnf")),
            None => (false, None),
        };
        let body = after
            .map(str::trim_start)
            .and_then(|r| r.strip_prefix('('))
            .ok_or_else(|| {
                let expected = if cnf { "`fof(` or `cnf(`" } else { "`fof(`" };
                error(format!("expected {expected} at `{}`", excerpt(rest)))
            })?;
        let (name, body) = body
            .split_once(',')
            .ok_or_else(|| error(format!("a clause without a role at `{}`", excerpt(rest))))?;
        let name = name.trim();
        let (role, body) = body
            .split_once(',')
            .ok_or_else(|| error(format!("clause `{name}` has no formula")))?;
        // The formula runs to the parenthesis that closes `fof(`; a comma
        // outside its parentheses and a quantifier's brackets starts an
        // annotation.
        let mut depth = 1usize;
        let end = body
            .char_indices()
            .find(|&(_, c)| {
                match c {
                    '(' | '[' => depth += 1,
                    // An unmatched `]` ends the formula early, and the
                    // clause is refused, since `).` does not follow.
                    ')' | ']' => depth = depth.saturating_sub(1),
                    _ => {}
                }
                depth == 0 || (depth == 1 && c == ',')
            })
            .ok_or_else(|| error(format!("clause `{name}` is not closed")))?;
        if end.1 == ',' {
            return Err(error(format!(
                "clause `{name}` has an annotation, which this reader does not take"
            )));
        }
        let end = end.0;
        let formula = body[..end].trim();
        if formula.is_empty() {
            return Err(error(format!("clause `{name}` has an empty formula")));
        }
        let start = formula.as_ptr() as usize - code.as_ptr() as usize;
        let range = start..start + formula.len();
        match role.trim() {
            // A lemma and a theorem are claimed true, as an axiom is.
            "axiom" | "hypothesis" | "lemma" | "theorem" => hypotheses.push((range, clausal)),
            // A clause of the conjecture's negation is one more to refute.
            "negated_conjecture" if clausal => hypotheses.push((range, clausal)),
            "conjecture" if clausal => {
                return Err(error(format!(
                    "clause `{name}` is a `cnf` clause with the role `conjecture`, which TPTP \
                     gives no meaning: a clause of the negated conjecture has the role \
                     `negated_conjecture`"
                )));
            }
            "conjecture" if conjecture.is_some() => {
                return Err(Error::SeveralConjectures {
                    second: name.to_owned(),
                });
            }
            "conjecture" => conjecture = Some(range),
            other => {
                return Err(error(format!(
                    "clause `{name}` has the role `{other}`, not axiom, hypothesis, lemma, theorem or \
                     conjecture"
                )));
            }
        }
        rest = body[end + 1..]
            .trim_start()
            .strip_prefix('.')
            .ok_or_else(|| error(format!("clause `{name}` does not end with `).`")))?
            .trim_start();
    }
    Ok(Clauses {
        code,
        hypotheses,
        conjecture,
        status: status.unwrap_or_else(|| plain.flatten()),
    })
}

/// Returns whether a byte is an ASCII name character: a letter, a digit
/// or `_`.
const fn is_name_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Returns the message for a `-o` at byte `at` of a `line` with a name
/// character on both sides, which reads both as one name and as two
/// names joined by the connective.
#[cold]
fn glued(line: &str, at: usize) -> String {
    let bytes = line.as_bytes();
    // Both ends sit next to ASCII name bytes, so both are character
    // boundaries.
    let start = bytes[..at]
        .iter()
        .rposition(|&b| !is_name_byte(b))
        .map_or(0, |n| n + 1);
    let end = bytes[at + 2..]
        .iter()
        .position(|&b| !is_name_byte(b))
        .map_or(bytes.len(), |n| at + 2 + n);
    let word = &line[start..end];
    format!(
        "`{word}` reads as one name and as two joined by `-o`: write a space before `-o` for \
         the connective"
    )
}

/// Returns the first line of `text`, cut after 24 characters, for an
/// error message.
fn excerpt(text: &str) -> &str {
    let line = text.lines().next().unwrap_or_default();
    let end = line.char_indices().nth(24).map_or(line.len(), |(i, _)| i);
    &line[..end]
}
