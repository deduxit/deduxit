// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! A name's sub- and superscripts (`p₁`, `A²`, `xᵢ`), split off so that
//! each export writes them as its own scripts: `p_{1}` in LaTeX, `p_(1)`
//! in Typst, a lowered or raised text in SVG. A math font then sets the
//! script with its digits and letters, which every math font has, where
//! few have the Unicode characters.

/// Where a piece of a name stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    /// On the line.
    #[cfg_attr(
        not(any(feature = "latex", feature = "typst", feature = "svg")),
        expect(dead_code, reason = "Rocq asks only of the scripts")
    )]
    Base,
    /// Below the line.
    Sub,
    /// Above the line.
    Sup,
}

/// Returns where `c` stands when it goes on a name, and the ASCII digit or
/// letter it is: a subscript or superscript digit or letter that has one
/// (`₁` is a subscript `1`, `ⁿ` a superscript `n`). Any other character,
/// `ₔ` (a schwa) among them, is `None`: it stays in the base as written.
pub(crate) const fn script(c: char) -> Option<(Place, char)> {
    use Place::{Sub, Sup};
    Some(match c {
        '¹' => (Sup, '1'),
        '²' => (Sup, '2'),
        '³' => (Sup, '3'),
        '⁰' => (Sup, '0'),
        'ⁱ' => (Sup, 'i'),
        '⁴'..='⁹' => (Sup, digit(c as u32 - '⁰' as u32)),
        'ⁿ' => (Sup, 'n'),
        '₀'..='₉' => (Sub, digit(c as u32 - '₀' as u32)),
        'ₐ' => (Sub, 'a'),
        'ₑ' => (Sub, 'e'),
        'ₒ' => (Sub, 'o'),
        'ₓ' => (Sub, 'x'),
        'ₕ' => (Sub, 'h'),
        'ₖ' => (Sub, 'k'),
        'ₗ' => (Sub, 'l'),
        'ₘ' => (Sub, 'm'),
        'ₙ' => (Sub, 'n'),
        'ₚ' => (Sub, 'p'),
        'ₛ' => (Sub, 's'),
        'ₜ' => (Sub, 't'),
        // Subscript letters outside the block of U+2070 to U+209F: the web
        // page writes `ᵢ` and `ⱼ` for `_i` and `_j`.
        'ᵢ' => (Sub, 'i'),
        'ᵣ' => (Sub, 'r'),
        'ᵤ' => (Sub, 'u'),
        'ᵥ' => (Sub, 'v'),
        'ⱼ' => (Sub, 'j'),
        _ => return None,
    })
}

/// Returns the ASCII digit `d`, which is below ten.
const fn digit(d: u32) -> char {
    #[expect(clippy::cast_possible_truncation, reason = "d is below ten")]
    let d = d as u8;
    (b'0' + d) as char
}

#[cfg(any(feature = "latex", feature = "typst", feature = "svg"))]
/// Returns where `c` stands in a name after its first character.
const fn place(c: char) -> Place {
    match script(c) {
        Some((place, _)) => place,
        None => Place::Base,
    }
}

#[cfg(any(feature = "latex", feature = "typst", feature = "svg"))]
/// Returns the ASCII digit or letter a script character is, and any other
/// character as it is.
pub(crate) const fn ascii(c: char) -> char {
    match script(c) {
        Some((_, a)) => a,
        None => c,
    }
}

#[cfg(any(feature = "svg", all(test, any(feature = "latex", feature = "typst"))))]
/// Returns the pieces of a name in order: the base, then each maximal run
/// of subscripts or superscripts, then any base after them, and so on
/// (`x₁²` is `x`, the subscript `₁`, the superscript `²`). The first
/// character is base whatever it is, so a name never starts with a script.
/// A piece keeps the name's characters: [`ascii`] reads a script's.
pub(crate) const fn pieces(name: &str) -> Pieces<'_> {
    Pieces {
        rest: name,
        first: true,
    }
}

/// Returns how many pieces of a name are scripts: none for a name in
/// ASCII, which has no script.
#[cfg(feature = "svg")]
pub(crate) fn scripts(name: &str) -> u64 {
    if name.is_ascii() {
        return 0;
    }
    pieces(name)
        .filter(|&(place, _)| place != Place::Base)
        .count() as u64
}

#[cfg(any(feature = "latex", feature = "typst", feature = "svg"))]
/// The pieces of a name, from [`pieces`].
pub(crate) struct Pieces<'a> {
    /// What is left of the name.
    rest: &'a str,
    /// Whether the next piece starts the name.
    first: bool,
}

#[cfg(any(feature = "latex", feature = "typst", feature = "svg"))]
impl<'a> Iterator for Pieces<'a> {
    type Item = (Place, &'a str);

    fn next(&mut self) -> Option<Self::Item> {
        let mut chars = self.rest.char_indices();
        let (_, c) = chars.next()?;
        let here = if self.first { Place::Base } else { place(c) };
        self.first = false;
        let end = chars
            .find(|&(_, c)| place(c) != here)
            .map_or(self.rest.len(), |(i, _)| i);
        let (piece, rest) = self.rest.split_at(end);
        self.rest = rest;
        Some((here, piece))
    }
}

/// Returns whether `c` is a script when it goes on a name after its
/// first character: a test that a character in ASCII passes at once, so
/// that a writer asks it of every character it writes anyway.
#[cfg(any(feature = "latex", feature = "typst"))]
#[inline(always)]
pub(crate) const fn starts(c: char) -> bool {
    !c.is_ascii() && script(c).is_some()
}

/// Writes a name, or the rest of one whose base is written (`from_base`
/// false: `rest` starts with a script), as a target's math writes it:
/// each base piece by `base`, each script in `sub` or `sup`'s brackets
/// with its ASCII characters, `between` written between two characters
/// of a script where the second one asks it. A script whose kind the base
/// already carries starts on `empty`, a base of nothing, and so does what
/// follows a name that ends raised, so that a superscript written after
/// it (the dual's `⊥`) finds a base without one.
#[cfg(any(feature = "latex", feature = "typst"))]
#[cold]
#[inline(never)]
pub(crate) fn write<W: std::fmt::Write + ?Sized>(
    out: &mut W,
    rest: &str,
    from_base: bool,
    marks: &Marks,
    mut base: impl FnMut(&mut W, &str) -> std::fmt::Result,
) -> std::fmt::Result {
    // Whether the current base carries a subscript and a superscript.
    let mut carried = [false; 2];
    let pieces = Pieces {
        rest,
        first: from_base,
    };
    for (place, text) in pieces {
        let (slot, open) = match place {
            Place::Base => {
                base(out, text)?;
                carried = [false; 2];
                continue;
            }
            Place::Sub => (0, marks.sub),
            Place::Sup => (1, marks.sup),
        };
        if carried[slot] {
            out.write_str(marks.empty)?;
            carried = [false; 2];
        }
        carried[slot] = true;
        out.write_str(open)?;
        let mut last = None;
        for c in text.chars().map(ascii) {
            if let Some(before) = last
                && (marks.between)(before, c)
            {
                out.write_char(' ')?;
            }
            out.write_char(c)?;
            last = Some(c);
        }
        out.write_str(marks.close)?;
    }
    if carried[1] {
        out.write_str(marks.empty)?;
    }
    Ok(())
}

/// How a target's math writes a name's scripts, for [`write()`].
#[cfg(any(feature = "latex", feature = "typst"))]
pub(crate) struct Marks {
    /// What opens a subscript.
    pub(crate) sub: &'static str,
    /// What opens a superscript.
    pub(crate) sup: &'static str,
    /// What closes either.
    pub(crate) close: &'static str,
    /// A base of nothing.
    pub(crate) empty: &'static str,
    /// Whether a space goes between two characters of a script.
    pub(crate) between: fn(char, char) -> bool,
}

#[cfg(all(test, any(feature = "latex", feature = "typst", feature = "svg")))]
mod tests {
    use super::{Place, ascii, pieces, script};

    /// Returns a name's pieces with their scripts in ASCII.
    fn split(name: &str) -> Vec<(Place, String)> {
        pieces(name)
            .map(|(place, text)| match place {
                Place::Base => (place, text.to_owned()),
                Place::Sub | Place::Sup => (place, text.chars().map(ascii).collect()),
            })
            .collect()
    }

    /// A name splits into its base and each run of scripts; its first
    /// character is base, and a character without an ASCII form stays in
    /// the base.
    #[test]
    fn names_split_into_base_and_scripts() {
        use Place::{Base, Sub, Sup};
        let cases: [(&str, &[(Place, &str)]); 9] = [
            ("p", &[(Base, "p")]),
            ("p₁₂", &[(Base, "p"), (Sub, "12")]),
            ("x₁²", &[(Base, "x"), (Sub, "1"), (Sup, "2")]),
            ("A²", &[(Base, "A"), (Sup, "2")]),
            ("xᵢⱼ", &[(Base, "x"), (Sub, "ij")]),
            ("foo₁bar", &[(Base, "foo"), (Sub, "1"), (Base, "bar")]),
            ("ⁿx₀", &[(Base, "ⁿx"), (Sub, "0")]),
            ("xₔ", &[(Base, "xₔ")]),
            ("α³ⁿ", &[(Base, "α"), (Sup, "3n")]),
        ];
        for (name, expected) in cases {
            let expected: Vec<(Place, String)> = expected
                .iter()
                .map(|&(place, text)| (place, text.to_owned()))
                .collect();
            assert_eq!(split(name), expected, "{name}");
        }
    }

    /// Every character a name takes as a script digit or letter has its
    /// ASCII form, and every such form is a digit or a letter.
    #[test]
    fn every_script_a_name_holds_has_its_ascii_form() {
        for c in (0..=0x2FFF).filter_map(char::from_u32) {
            if let Some((_, a)) = script(c) {
                assert!(a.is_ascii_alphanumeric(), "{c}");
                assert!(crate::name::is_identifier(&format!("x{c}")), "{c}");
            }
        }
        let scripts = "¹²³⁰ⁱ⁴⁵⁶⁷⁸⁹ⁿ₀₁₂₃₄₅₆₇₈₉ₐₑₒₓₕₖₗₘₙₚₛₜᵢⱼ";
        assert!(scripts.chars().all(|c| script(c).is_some()));
    }
}
