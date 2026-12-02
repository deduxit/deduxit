// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! Reads the problems of the LLTP library (`github.com/meta-logic/lltp`),
//! the benchmark collection of linear logic provers.
//!
//! An LLTP file is a list of TPTP-style clauses `fof(name, role,
//! formula).`. [`read`] turns it into the sequent `axioms ⊢ conjecture`
//! and the provability the file's header claims ([`Status`]). The
//! formulas use this crate's text syntax (`*`, `|`, `&`, `+`, `-o`, `!`,
//! `?`, postfix `^`, `1`, `0`, `bot`, `top`) with the same precedences,
//! so the reader joins them into one sequent and parses that.
//!
//! The file does not say whether its problem is classical or
//! intuitionistic. The library keeps its intuitionistic problems under
//! `ILL/` and its classical ones under `CLL/`: pick the
//! [`Mode`](crate::linear::Mode) by that.
//!
//! # Examples
//!
//! Read a problem from `ILL/` and prove it:
//!
//! ```
//! use deduxit::Limits;
//! use deduxit::linear::Mode;
//! use deduxit::linear::lltp::read;
//! use deduxit::linear::search::{Options, prove};
//! use deduxit::tptp::Status;
//!
//! // A file's text, as `std::fs::read_to_string` returns it.
//! let text = "% Status (intuit.) : Theorem\n\
//!             fof(ax1, axiom, !(a -o b)).\n\
//!             fof(ax2, axiom, a).\n\
//!             fof(con, conjecture, b * 1).\n";
//! let problem = read(text, &Limits::default())?;
//! assert_eq!(problem.sequent, "!(a -o b), a |- b * 1".parse()?);
//! assert_eq!(problem.status, Some(Status::Theorem));
//!
//! let outcome = prove(&problem.sequent, Mode::INTUITIONISTIC, &Options::default())?;
//! assert!(outcome.verdict().proof().is_some());
//! # Ok::<(), deduxit::Error>(())
//! ```
//!
//! Needs the cargo feature `parse` (on by default).

use crate::Limits;
use crate::tptp::{Status, clauses};
use crate::{Error, linear::Sequent};

/// The character [`read`] puts for a `-` inside an atom name.
///
/// The library's Petri nets name places like `P-start_1_1`. This crate's
/// names cannot hold a `-`, which starts the operator `-o`. `‿` joins
/// words in a Unicode identifier, so `P‿start_1_1` is a name.
pub const HYPHEN: char = crate::tptp::HYPHEN;

/// The character [`read`] puts for a `.` inside an atom name.
///
/// Some of the library's Petri nets name places like
/// `merge.s00001061.input`. In the file a `.` ends a clause, and this
/// crate's names cannot hold one. `·` can stand in a Unicode identifier,
/// so `merge·s00001061·input` is a name.
pub const DOT: char = crate::tptp::DOT;

/// A problem read from an LLTP file by [`read`].
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Problem {
    /// The problem's sequent: the axioms and hypotheses left of `⊢`, in
    /// the order of the file, and the conjecture right of it.
    pub sequent: Sequent,
    /// The provability the file's header claims, or `None` if it has no
    /// `Status` line this reader understands. It is the library's claim,
    /// not a checked fact.
    pub status: Option<Status>,
}

/// Reads the text of an LLTP file into its sequent and the status its
/// header claims.
///
/// - Every clause with the role `axiom`, `hypothesis`, `lemma` or
///   `theorem` is a formula left of `⊢`, in the order of the file. The one clause with the role
///   `conjecture` is the formula right of it.
/// - From `%` to the end of a line is a comment.
/// - The status is the first `Status (intuit.)` or `Status (linear)`
///   comment's, else the first plain `Status` comment's. The library's
///   translations of intuitionistic problems carry the classical source's
///   status first.
/// - A `-` or `.` between two name characters (ASCII letters, digits and
///   `_`) is part of the name, and becomes [`HYPHEN`] or [`DOT`]. A `-o`
///   there is the connective when the character after it cannot be in a
///   name: `a-o b` is `a ⊸ b`. `a-ob` reads both ways and is refused.
///
/// The sequent is bounded by `limits` as [`Sequent::parse_within`] bounds
/// it.
///
/// # Errors
///
/// - [`Error::Lltp`] for text that is not a list of `fof(name, role,
///   formula).` clauses: an annotation after a formula, an empty
///   formula, a role other than `axiom`, `hypothesis`, `lemma`, `theorem`
///   or `conjecture`, no conjecture, or `-o` between two characters of a
///   name;
/// - [`Error::SeveralConjectures`] for a second conjecture, which it
///   names: no convention fixes what several conjectures mean in linear
///   logic;
/// - [`Error::Parse`] for a formula this crate's parser refuses, placed
///   at its line and column in the file;
/// - [`Error::Refused`] for a sequent past `limits`, as
///   [`Sequent::parse_within`] refuses it.
pub fn read(text: &str, limits: &Limits) -> Result<Problem, Error> {
    let clauses = clauses(text, |message| Error::Lltp { message }, false)?;
    let Some(conjecture) = &clauses.conjecture else {
        return Err(Error::Lltp {
            message: "no conjecture".to_owned(),
        });
    };
    // The sequent as text, and where each formula of the file starts in it.
    let mut sequent = String::new();
    let mut pieces = Vec::new();
    let ranges = clauses
        .hypotheses
        .iter()
        .map(|(r, _)| r)
        .chain([conjecture]);
    for (i, range) in ranges.enumerate() {
        sequent.push_str(match i {
            0 => "",
            _ if i == clauses.hypotheses.len() => " |- ",
            _ => ", ",
        });
        pieces.push((sequent.len(), range.clone()));
        sequent.push_str(&clauses.code[range.clone()]);
    }
    if clauses.hypotheses.is_empty() {
        sequent.insert_str(0, "|- ");
        pieces[0].0 += 3;
    }
    let sequent = super::parse::unquoted(&sequent, limits).map_err(|error| match error {
        Error::Parse(error) => {
            // Maps a byte of the sequent to its byte in the clauses' text,
            // and says whether it lies at or past its formula's end; a byte
            // past the end maps to the end.
            let at = |byte: usize| {
                let (start, range) = pieces
                    .iter()
                    .rev()
                    .find(|(start, _)| *start <= byte)
                    .unwrap_or(&pieces[0]);
                let offset = byte.saturating_sub(*start);
                (range.start + offset.min(range.len()), offset >= range.len())
            };
            Error::Parse(Box::new(clauses.located(text, &error, at)))
        }
        other => other,
    })?;
    Ok(Problem {
        sequent,
        status: clauses.status,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file with clauses over several lines, comments between and after
    /// them, a `hypothesis` role, uppercase atoms, names with `-` and `.`,
    /// postfix negation and every unit reads into the sequent the parser
    /// gives for the same formulas. The intuitionistic status wins over
    /// the plain one before it, and malformed files are refused.
    #[test]
    fn reads_problems() {
        let text = "%---\n% Status   : Theorem\n% Status (intuit.) : Non-Theorem\n%---\n\
                    fof(ax1, axiom, !( (P-a_1) -o\n  (Q.b * Q.b) ) ).   % a transition\n\
                    fof(h, hypothesis, bot | top^).\n\
                    fof(con, conjecture, (Q.b * Q.b) + 0 & 1).\n";
        let problem = read(text, &Limits::default()).unwrap();
        assert_eq!(problem.status, Some(Status::NonTheorem));
        let expected: Sequent = "!(P‿a_1 -o Q·b * Q·b), bot | top^ |- (Q·b * Q·b) + 0 & 1"
            .parse()
            .unwrap();
        assert_eq!(problem.sequent, expected);

        for bad in [
            "fof(a, axiom, a).",
            "fof(a, axiom, a). fof(c, conjecture, a",
            "fof(c, conjecture, a) fof(d, axiom, b).",
            "fof(c, definition, a).",
            "fof(c, conjecture, a, unknown).",
            "cnf(c, conjecture, a).",
            "fof(h, axiom, bot). fof(c, conjecture, ).",
            "fof(h, axiom, ). fof(c, conjecture, a).",
        ] {
            assert!(
                matches!(read(bad, &Limits::default()), Err(Error::Lltp { .. })),
                "{bad:?}"
            );
        }
        // `a-ob` is a name of the library's kind and `a -o b` in this
        // crate's syntax; `a-o b` and `a -ob` are the connective.
        assert!(matches!(
            read("fof(c, conjecture, x * a-ob).", &Limits::default()),
            Err(Error::Lltp { message }) if message.starts_with("`a-ob` reads as one name")
        ));
        for text in ["fof(c, conjecture, a-o b).", "fof(c, conjecture, a -ob)."] {
            let problem = read(text, &Limits::default()).unwrap();
            assert_eq!(problem.sequent, "|- a -o b".parse().unwrap(), "{text}");
        }
        // A hyphen or a dot between name characters is part of the name,
        // a `-o` after a name's last character the connective.
        for (formula, sequent) in [
            ("p.q", "|- p·q"),
            ("a-b-o c", "|- a‿b -o c"),
            ("(a)-o(b)", "|- a -o b"),
            ("a-1 * b.c.d", "|- a‿1 * b·c·d"),
        ] {
            let text = format!("fof(c, conjecture, {formula}).");
            let problem = read(&text, &Limits::default()).unwrap();
            assert_eq!(problem.sequent, sequent.parse().unwrap(), "{formula}");
        }
        // The messages say what is wrong, and where.
        for (text, message) in [
            ("fof(a, axiom, a).", "no conjecture"),
            (
                "cnf(c, conjecture, a).",
                "expected `fof(` at `cnf(c, conjecture, a).`",
            ),
            (
                "fof(c, definition, a).",
                "clause `c` has the role `definition`, not axiom, hypothesis, lemma, theorem or \
                 conjecture",
            ),
        ] {
            match read(text, &Limits::default()) {
                Err(Error::Lltp { message: m }) => assert_eq!(m, message, "{text}"),
                other => panic!("{text}: {other:?}"),
            }
        }
    }

    /// A formula that does not parse is reported at its place in the
    /// file, not in the sequent assembled from the clauses: a formula cut
    /// short where its clause closes, and a binder cut short after a
    /// comment and a name with a hyphen.
    #[test]
    fn parse_errors_are_placed_in_the_file() {
        let place = |text: &str| match read(text, &Limits::default()) {
            Err(Error::Parse(e)) => (e.line, e.column, e.found.clone(), e.reserved),
            other => panic!("{other:?}"),
        };
        let text = "fof(a1, axiom, a).\nfof(a2, axiom, b * ).\nfof(c, conjecture, a).";
        assert_eq!(place(text), (2, 20, Some(")".to_owned()), false));
        let text =
            "% a comment\nfof(a1, axiom, P-a % and one more\n * forall).\nfof(c, conjecture, a).";
        assert_eq!(place(text), (3, 10, Some(")".to_owned()), false));
        assert_eq!(
            place("fof(c, conjecture, a * )."),
            (1, 24, Some(")".to_owned()), false)
        );
        // Without hypotheses, inside the conjecture, and after the white
        // space that ends it.
        assert_eq!(
            place("fof(c, conjecture, a * * b)."),
            (1, 24, Some("*".to_owned()), false)
        );
        assert_eq!(
            place("fof(c, conjecture, a *   )."),
            (1, 26, Some(")".to_owned()), false)
        );
        // The text syntax's quoted names are not LLTP's.
        assert_eq!(
            place("fof(c, conjecture, \"a\")."),
            (1, 20, Some("\"".to_owned()), false)
        );
    }

    /// A second conjecture is refused by name: joined right of `⊢`, the
    /// two would be read as their par, and `⊢ a, ~a` is provable where
    /// neither `⊢ a` nor `⊢ ~a` is.
    #[test]
    fn refuses_several_conjectures() {
        let text = "fof(c1, conjecture, a). fof(c2, conjecture, a^).";
        assert!(matches!(
            read(text, &Limits::default()),
            Err(Error::SeveralConjectures { second }) if second == "c2"
        ));
    }
}
