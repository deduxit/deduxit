// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! Atom names: identifiers of the text syntax, in Unicode's composed
//! normal form (NFC), that are no keyword.
//!
//! The rules make a sequent written as text read back as itself, and make
//! a name mean one atom however its accents were encoded.

use crate::Error;
use std::borrow::Cow;
use unicode_normalization::{IsNormalized, UnicodeNormalization, is_nfc_quick};

/// The keywords of the linear syntax: `par` is a connective, `top` and
/// `bot` are constants.
pub(crate) const KEYWORDS: [&str; 3] = ["par", "top", "bot"];

/// The keywords of the ordinary syntax: its constants.
pub(crate) const ORDINARY_KEYWORDS: [&str; 2] = ["true", "false"];

/// The quantifiers' keywords, `forall x.` and `exists x.`. They name no
/// atom, variable or symbol in either syntax.
pub(crate) const RESERVED: [&str; 2] = ["forall", "exists"];

/// Returns the value of `all` whose name (`name_of`) is `name`, or
/// [`Error::UnknownName`] naming `what` and the names `known`: the reading
/// of an option's value by its name, which every such enum shares.
pub(crate) fn named<T: Copy>(
    all: &[T],
    name_of: impl Fn(T) -> &'static str,
    name: &str,
    what: &'static str,
    known: &'static [&'static str],
) -> Result<T, Error> {
    all.iter()
        .copied()
        .find(|&value| name_of(value) == name)
        .ok_or_else(|| Error::UnknownName {
            what,
            name: name.into(),
            known,
        })
}

/// Returns whether an identifier may start with `c`: `_` or a character
/// of `XID_Start`.
pub(crate) fn starts_identifier(c: char) -> bool {
    c == '_' || unicode_ident::is_xid_start(c)
}

/// Returns whether an identifier may go on with `c`: `_`, a character of
/// `XID_Continue`, or a digit or letter of Unicode's superscripts and
/// subscripts (`p₁`, `A²`, `xₙ`). Every reader of a name asks this, so
/// that the readers cannot drift apart. The table is asked first: a
/// character that goes on a name costs what it did, and the one that
/// ends it one compare more.
#[inline]
pub(crate) fn continues_identifier(c: char) -> bool {
    unicode_ident::is_xid_continue(c) || (!c.is_ascii() && is_script(c))
}

/// Returns how many bytes at the start of `text` go on an identifier, by
/// [`continues_identifier`]. ASCII is read a byte at a time, and the
/// Unicode tables are asked only from the first byte that is not ASCII,
/// so a name in ASCII pays nothing for the characters it lacks.
#[cfg(feature = "parse")]
#[inline]
pub(crate) fn continuation_len(text: &str) -> usize {
    let bytes = text.as_bytes();
    let ascii = bytes
        .iter()
        .position(|&b| !ASCII_CONTINUES[usize::from(b)])
        .unwrap_or(bytes.len());
    match bytes.get(ascii) {
        Some(b) if !b.is_ascii() => continued(text, ascii),
        _ => ascii,
    }
}

/// Per byte, whether it is an ASCII character that goes on an identifier:
/// `_`, a letter or a digit.
#[cfg(feature = "parse")]
const ASCII_CONTINUES: [bool; 256] = {
    let mut table = [false; 256];
    let mut b = 0;
    while b < 128 {
        #[expect(clippy::cast_possible_truncation, reason = "b is below 128")]
        let byte = b as u8;
        table[b] = byte == b'_' || byte.is_ascii_alphanumeric();
        b += 1;
    }
    table
};

/// Returns how many bytes of `text` go on an identifier from byte `from`,
/// where a character that is not ASCII stands.
#[cfg(feature = "parse")]
#[cold]
#[inline(never)]
fn continued(text: &str, from: usize) -> usize {
    let rest = &text[from..];
    from + rest
        .find(|c| !continues_identifier(c))
        .unwrap_or(rest.len())
}

/// Returns whether `c` is a digit or a letter of Unicode's superscripts
/// and subscripts: `¹`, `²`, `³` and the block from U+2070 to U+209F,
/// without its signs and brackets (`⁺`, `₍`). NFC keeps them, so `p₁` and
/// `p1` are two names.
const fn is_script(c: char) -> bool {
    matches!(
        c,
        '\u{b2}'
            | '\u{b3}'
            | '\u{b9}'
            | '\u{2070}'
            | '\u{2071}'
            | '\u{2074}'..='\u{2079}'
            | '\u{207f}'..='\u{2089}'
            | '\u{2090}'..='\u{209c}'
    )
}

/// Returns whether `name` is an identifier: `_` or a character of
/// `XID_Start`, then characters that [`continues_identifier`] takes. An
/// ASCII name, as most are, is checked without the Unicode tables, since
/// every JSON reader asks this of every name.
pub(crate) fn is_identifier(name: &str) -> bool {
    if name.is_ascii() {
        let mut bytes = name.bytes();
        return bytes
            .next()
            .is_some_and(|b| b == b'_' || b.is_ascii_alphabetic())
            && bytes.all(|b| b == b'_' || b.is_ascii_alphanumeric());
    }
    let mut chars = name.chars();
    chars.next().is_some_and(starts_identifier) && chars.all(continues_identifier)
}

/// The hint for a keyword written in quotes (`"par"`), which reads as
/// no name.
#[cfg(feature = "parse")]
pub(crate) const QUOTED_KEYWORD: &str = "a keyword stays a keyword in quotes: choose another name";

/// Reads the quoted name whose `"` stands at byte `at` of `input`:
/// `"name"`, where `name` is an identifier. Returns the name without its
/// quotes and the byte after the closing quote. Quotes let a front end
/// that turns words into symbols as they are typed keep a word as it is;
/// they make no other text a name.
///
/// # Errors
///
/// A [`ParseError`](crate::errors::ParseError) at the first character
/// that cannot go on the quoted name (`""`, `"a b"`, a quote not closed),
/// or spanning the quoted name, quotes included, where `is_keyword` says
/// the name is a keyword of the reader's syntax.
#[cfg(feature = "parse")]
pub(crate) fn quoted(
    input: &str,
    at: usize,
    is_keyword: impl Fn(&str) -> bool,
) -> Result<(&str, usize), crate::errors::ParseError> {
    use crate::errors::ParseError;
    let start = at + 1;
    let rest = &input[start..];
    if !rest.chars().next().is_some_and(starts_identifier) {
        return Err(ParseError::new(input, start, &["a name"]));
    }
    let end = start + continuation_len(rest);
    if !input[end..].starts_with('"') {
        return Err(ParseError::new(input, end, &["the closing `\"`"]));
    }
    let name = &input[start..end];
    if is_keyword(name) {
        let error = ParseError::spanning(input, at..end + 1, &["a name"]);
        return Err(error.with_hint(QUOTED_KEYWORD));
    }
    Ok((name, end + 1))
}

/// Returns `name` in NFC, borrowed where it is in NFC already, as every
/// ASCII name is.
pub(crate) fn normalized(name: &str) -> Cow<'_, str> {
    if name.is_ascii() || is_nfc_quick(name.chars()) == IsNormalized::Yes {
        Cow::Borrowed(name)
    } else {
        Cow::Owned(name.nfc().collect())
    }
}

/// Checks that `name` can name an atom of a sequent: an identifier that is
/// no keyword of the linear syntax and no quantifier's keyword.
///
/// Returns [`Error::AtomName`] otherwise.
pub(crate) fn check(name: &str) -> Result<(), Error> {
    if is_identifier(name) && !KEYWORDS.contains(&name) && !RESERVED.contains(&name) {
        Ok(())
    } else {
        Err(Error::AtomName {
            name: name.to_owned(),
        })
    }
}

/// Checks that `name` can name an atom of an ordinary sequent: it passes
/// [`check`], since the atom keeps its name in the translations to linear
/// logic, and is no keyword of the ordinary syntax (`true`, `false`).
///
/// Returns [`Error::AtomName`] otherwise.
#[inline]
pub(crate) fn check_ordinary(name: &str) -> Result<(), Error> {
    check(name)?;
    if ORDINARY_KEYWORDS.contains(&name) {
        Err(Error::AtomName {
            name: name.to_owned(),
        })
    } else {
        Ok(())
    }
}

/// Returns what is wrong with an atom name that [`check`] or
/// [`check_ordinary`] refused, as a phrase.
pub(crate) fn fault(name: &str) -> &'static str {
    if RESERVED.contains(&name) || KEYWORDS.contains(&name) || ORDINARY_KEYWORDS.contains(&name) {
        "is a keyword of the syntax"
    } else {
        "is no identifier of the syntax"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Identifiers pass, and keywords, reserved words and other text are
    /// refused, each with its reason; `true` and `false` are keywords of
    /// the ordinary syntax only.
    #[test]
    fn names_are_identifiers_but_no_keywords() {
        for name in [
            "A",
            "_",
            "a1",
            "x_y",
            "é",
            "P‿start_1",
            "merge·s1",
            "parity",
        ] {
            assert!(check_ordinary(name).is_ok(), "{name}");
        }
        assert!(check("false").is_ok());
        assert!(check_ordinary("false").is_err());
        assert_eq!(fault("true"), "is a keyword of the syntax");
        for (name, why) in [
            ("par", "is a keyword of the syntax"),
            ("top", "is a keyword of the syntax"),
            ("forall", "is a keyword of the syntax"),
            ("exists", "is a keyword of the syntax"),
            ("", "is no identifier of the syntax"),
            ("1a", "is no identifier of the syntax"),
            ("a b", "is no identifier of the syntax"),
            ("a\u{7}", "is no identifier of the syntax"),
        ] {
            for checked in [check(name), check_ordinary(name)] {
                assert!(
                    matches!(checked, Err(Error::AtomName { name: n }) if n == name),
                    "{name}"
                );
            }
            assert_eq!(fault(name), why, "{name}");
        }
    }

    /// The digits and letters of the superscripts and subscripts go on a
    /// name, the signs and brackets among them do not, and none starts
    /// one. The modifier letters (`ⁱ`, `ⁿ`, `ₐ`, `ᵢ`) were identifier
    /// characters already; the digits were not. NFC keeps them all.
    #[test]
    fn superscripts_and_subscripts_go_on_a_name() {
        for c in [
            '¹', '²', '³', '⁰', '⁴', '⁹', 'ⁱ', 'ⁿ', '₀', '₉', 'ₐ', 'ₜ', 'ᵢ',
        ] {
            assert!(continues_identifier(c), "{c}");
            assert!(
                !starts_identifier(c) || matches!(c, 'ⁱ' | 'ⁿ' | 'ₐ' | 'ₜ' | 'ᵢ'),
                "{c}"
            );
        }
        for c in ['ⁱ', 'ⁿ', 'ₐ', 'ₜ', 'ᵢ'] {
            assert!(unicode_ident::is_xid_continue(c), "{c}");
        }
        for c in ['¹', '²', '⁰', '₀', '₉'] {
            assert!(!unicode_ident::is_xid_continue(c), "{c}");
        }
        for c in ['⁺', '⁻', '⁼', '⁽', '⁾', '₊', '₋', '₌', '₍', '₎', ' ', '^'] {
            assert!(!continues_identifier(c), "{c}");
        }
        for name in ["p₁", "A²", "xᵢ", "x²₁", "aⁿ"] {
            assert!(check_ordinary(name).is_ok(), "{name}");
            assert_eq!(normalized(name), name);
        }
        for name in ["₁p", "²", "p⁺"] {
            assert!(check(name).is_err(), "{name}");
        }
    }

    /// A quoted name is its identifier; an empty, open or spaced one is
    /// refused at the character that cannot go on, a keyword over the
    /// whole quoted name.
    #[cfg(feature = "parse")]
    #[test]
    fn a_quoted_name_is_its_identifier() {
        let keyword = |name: &str| check(name).is_err();
        assert_eq!(quoted("\"alpha\" x", 0, keyword).unwrap(), ("alpha", 7));
        assert_eq!(quoted("~\"p₁\"", 1, keyword).unwrap(), ("p₁", 7));
        for (text, span, expected) in [
            ("\"\"", 1..2, "a name"),
            ("\"", 1..1, "a name"),
            ("\"₁p\"", 1..4, "a name"),
            ("\"ab", 3..3, "the closing `\"`"),
            ("\"a b\"", 2..3, "the closing `\"`"),
            ("\"par\"", 0..5, "a name"),
            ("\"forall\"", 0..8, "a name"),
        ] {
            let error = quoted(text, 0, keyword).unwrap_err();
            assert_eq!(error.span, span, "{text}");
            assert_eq!(error.expected, [expected], "{text}");
        }
        assert_eq!(
            quoted("\"top\"", 0, keyword).unwrap_err().hint,
            Some(QUOTED_KEYWORD)
        );
    }

    /// A name is composed: `é` written as `e` and a combining acute becomes
    /// the `é` of one code point, and a name already composed is borrowed.
    #[test]
    fn names_are_composed() {
        assert_eq!(normalized("e\u{301}x"), "\u{e9}x");
        assert!(matches!(normalized("\u{e9}x"), Cow::Borrowed(_)));
        assert!(matches!(normalized("Ax"), Cow::Borrowed(_)));
    }
}
