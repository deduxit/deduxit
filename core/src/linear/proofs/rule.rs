// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

use crate::Error;
use crate::linear::occurrences::Position;
use std::fmt::{Display, Formatter, Result as FmtResult};
use std::str::FromStr;

/// A rule of the one-sided standard sequent calculus of linear logic, as
/// an inference of a derivation applies it. The enum is exhaustive, so
/// adding a rule is a breaking change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rule {
    /// `ax`
    Ax,
    /// `⊗`
    Tensor,
    /// `⅋`
    Par,
    /// `1`
    One,
    /// `⊥`
    Bot,
    /// `&`
    With,
    /// `⊕₁`, the left introduction of `⊕`.
    PlusLeft,
    /// `⊕₂`, the right introduction of `⊕`.
    PlusRight,
    /// `⊤`
    Top,
    /// `!`, promotion.
    Promotion,
    /// `?d`, dereliction.
    Dereliction,
    /// `?c`, contraction.
    Contraction,
    /// `?w`, weakening of a `?` formula.
    Weakening,
    /// `mix`
    Mix,
    /// `wk`, weakening of a formula that is not a `?`, in affine mode.
    AffineWeakening,
    /// `cut`
    Cut,
    /// `∀`, with an eigenvariable.
    Forall,
    /// `∃`, with a witness.
    Exists,
    /// An open goal of a proof in progress: a leaf without a rule, which
    /// only the derivation of an interactive state contains.
    Open,
}

impl Rule {
    /// Every rule, in declaration order.
    pub const ALL: [Self; 19] = {
        use Rule::*;
        [
            Ax,
            Tensor,
            Par,
            One,
            Bot,
            With,
            PlusLeft,
            PlusRight,
            Top,
            Promotion,
            Dereliction,
            Contraction,
            Weakening,
            Mix,
            AffineWeakening,
            Cut,
            Forall,
            Exists,
            Open,
        ]
    };

    /// Returns the rule's usual spelling.
    pub const fn name(self) -> &'static str {
        use Rule::*;
        match self {
            Ax => "ax",
            Tensor => "⊗",
            Par => "⅋",
            One => "1",
            Bot => "⊥",
            With => "&",
            PlusLeft => "⊕₁",
            PlusRight => "⊕₂",
            Top => "⊤",
            Promotion => "!",
            Dereliction => "?d",
            Contraction => "?c",
            Weakening => "?w",
            Mix => "mix",
            AffineWeakening => "wk",
            Cut => "cut",
            Forall => "∀",
            Exists => "∃",
            Open => "open",
        }
    }

    /// Returns whether the rule is structural: a weakening or a
    /// contraction. A compact view draws a run of such a rule as one
    /// inference.
    pub const fn is_structural(self) -> bool {
        matches!(
            self,
            Self::Contraction | Self::Weakening | Self::AffineWeakening
        )
    }

    /// Returns how many premises the rule has: none for the axiom, `1`,
    /// `⊤` and an open goal, two for `⊗`, `&`, Mix and the cut, one
    /// otherwise.
    pub const fn premises(self) -> u8 {
        use Rule::*;
        match self {
            Ax | One | Top | Open => 0,
            Tensor | With | Mix | Cut => 2,
            Par | Bot | PlusLeft | PlusRight | Promotion | Dereliction | Contraction
            | Weakening | AffineWeakening | Forall | Exists => 1,
        }
    }

    /// Returns whether the rule acts on one formula of its conclusion, its
    /// principal formula. This holds for every rule but the axiom, Mix, the
    /// cut and an open goal.
    pub const fn has_principal(self) -> bool {
        !matches!(self, Self::Ax | Self::Mix | Self::Cut | Self::Open)
    }

    /// Returns the rule as a two-sided derivation names it, applied to a
    /// formula on `side` of `⊢`. For example, `⊗` on a hypothesis is `⊸L`
    /// and on the goal `⊗R`. The axiom, Mix, affine weakening, the cut and
    /// an open goal keep their names, with no side.
    pub const fn on(self, side: Position) -> Named {
        Named::new(self, Some(side))
    }
}

impl Display for Rule {
    /// Writes the rule's [`name`](Self::name).
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.write_str(self.name())
    }
}

/// A rule as a derivation names it: the one-sided rule and, in a
/// two-sided derivation, the side of `⊢` its principal formula stands on.
/// For example, `⊸L` is `⊗` on the input side, and `⊗R` is `⊗` on the
/// output side.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Named {
    /// The one-sided rule.
    pub rule: Rule,
    /// The side of `⊢` the principal formula stands on, in a two-sided
    /// derivation. `None` in a one-sided derivation, and for a rule whose
    /// name has no side (the axiom, Mix, affine weakening, the cut, an open
    /// goal).
    pub side: Option<Position>,
    /// The division a rule of an implication acts on (`\L`, `\R`, `/L`,
    /// `/R`), in a two-sided derivation of the Lambek calculus. `None` for
    /// every other rule and in every other derivation, where the
    /// implication is `⊸`.
    pub division: Option<Division>,
}

/// One of the two divisions of the Lambek calculus: the implications of
/// its ordered reading ([`Reading::of_mode`](crate::linear::Reading::of_mode)).
/// The enum is exhaustive, as the calculus has no other division.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Division {
    /// `A \ B`, whose antecedent `A` is written first: `A, A \ B ⊢ B`.
    Under,
    /// `B / A`, whose antecedent `A` is written second: `B / A, A ⊢ B`.
    Over,
}

impl Named {
    /// Every named rule: the one-sided ones in the order of
    /// [`Rule::ALL`] but an open goal, then the two-sided ones, then an
    /// open goal last.
    pub const ALL: [Self; 41] = {
        use Position::{Input, Output};
        use Rule::*;
        [
            one_sided(Ax),
            one_sided(Tensor),
            one_sided(Par),
            one_sided(One),
            one_sided(Bot),
            one_sided(With),
            one_sided(PlusLeft),
            one_sided(PlusRight),
            one_sided(Top),
            one_sided(Promotion),
            one_sided(Dereliction),
            one_sided(Contraction),
            one_sided(Weakening),
            one_sided(Mix),
            one_sided(AffineWeakening),
            one_sided(Cut),
            one_sided(Forall),
            one_sided(Exists),
            two_sided(Tensor, Input),
            two_sided(Par, Output),
            two_sided(Par, Input),
            two_sided(Tensor, Output),
            two_sided(PlusLeft, Input),
            two_sided(PlusRight, Input),
            two_sided(With, Output),
            two_sided(With, Input),
            two_sided(PlusLeft, Output),
            two_sided(PlusRight, Output),
            two_sided(Bot, Input),
            two_sided(One, Output),
            two_sided(Top, Input),
            two_sided(Top, Output),
            two_sided(Dereliction, Input),
            two_sided(Promotion, Output),
            two_sided(Contraction, Input),
            two_sided(Weakening, Input),
            two_sided(Forall, Output),
            two_sided(Forall, Input),
            two_sided(Exists, Output),
            two_sided(Exists, Input),
            one_sided(Open),
        ]
    };

    /// Returns the rule named on `side`. It is one-sided for `None` and for
    /// a rule whose name has no side. `1`, `⊥` and the exponential rules
    /// have one two-sided name each, which either side gives.
    pub const fn new(rule: Rule, side: Option<Position>) -> Self {
        use Position::{Input, Output};
        use Rule::*;
        let side = match (rule, side) {
            (Ax | Mix | AffineWeakening | Cut | Open, _) | (_, None) => None,
            (Bot | Dereliction | Contraction | Weakening, Some(_)) => Some(Input),
            (One | Promotion, Some(_)) => Some(Output),
            (_, side) => side,
        };
        Self {
            rule,
            side,
            division: None,
        }
    }

    /// The rules of the two divisions, `\L`, `\R`, `/L` and `/R`. They
    /// follow [`ALL`](Self::ALL) in the label tables.
    pub(crate) const DIVISIONS: [Self; 4] = [
        divided(Rule::Tensor, Position::Input, Division::Under),
        divided(Rule::Par, Position::Output, Division::Under),
        divided(Rule::Tensor, Position::Input, Division::Over),
        divided(Rule::Par, Position::Output, Division::Over),
    ];

    /// Returns `rule` applied to `o`, named as a derivation under `reading`
    /// names it: on the side of `⊢` the formula stands on, and in the
    /// Lambek calculus's ordered reading with the division it is. Without
    /// a reading the rule is named one-sided.
    pub(crate) fn applied(
        rule: Rule,
        reading: Option<&crate::linear::Reading<'_>>,
        o: crate::linear::OccId,
    ) -> Self {
        use crate::linear::occurrences::IllConnective as C;
        let named = Self::new(rule, reading.map(|reading| reading.position(o)));
        let division = match reading.map(|reading| reading.connective(o)) {
            Some(C::Under) => Division::Under,
            Some(C::Over) => Division::Over,
            _ => return named,
        };
        match (named.rule, named.side) {
            (Rule::Tensor, Some(Position::Input)) | (Rule::Par, Some(Position::Output)) => Self {
                division: Some(division),
                ..named
            },
            _ => named,
        }
    }

    /// Returns the rule at `index` of the label tables: of
    /// [`ALL`](Self::ALL), then of the divisions.
    pub(crate) const fn at(index: usize) -> Self {
        if index < Self::ALL.len() {
            Self::ALL[index]
        } else {
            Self::DIVISIONS[index - Self::ALL.len()]
        }
    }

    /// Returns the name: the one-sided rule's, or two-sided `⊸L`, `⊸R`,
    /// `⊗L`, `⊗R`, `&L₁`, `&L₂`, `&R`, `⊕L`, `⊕R₁`, `⊕R₂`, `1L`, `1R`, `0L`,
    /// `⊤R`, `!L`, `!R`, `!c`, `!w`, `∀R`, `∃L`, `∃R` or `∀L`, and in the
    /// Lambek calculus `\L`, `\R`, `/L` or `/R`.
    pub const fn name(self) -> &'static str {
        use Position::{Input, Output};
        use Rule::*;
        match (self.rule, self.side, self.division) {
            (Tensor, Some(Input), Some(Division::Under)) => return "\\L",
            (Par, Some(Output), Some(Division::Under)) => return "\\R",
            (Tensor, Some(Input), Some(Division::Over)) => return "/L",
            (Par, Some(Output), Some(Division::Over)) => return "/R",
            _ => {}
        }
        match (self.rule, self.side) {
            (Tensor, Some(Input)) => "⊸L",
            (Par, Some(Output)) => "⊸R",
            (Par, Some(Input)) => "⊗L",
            (Tensor, Some(Output)) => "⊗R",
            (PlusLeft, Some(Input)) => "&L₁",
            (PlusRight, Some(Input)) => "&L₂",
            (With, Some(Output)) => "&R",
            (With, Some(Input)) => "⊕L",
            (PlusLeft, Some(Output)) => "⊕R₁",
            (PlusRight, Some(Output)) => "⊕R₂",
            (Bot, Some(_)) => "1L",
            (One, Some(_)) => "1R",
            (Top, Some(Input)) => "0L",
            (Top, Some(Output)) => "⊤R",
            (Dereliction, Some(_)) => "!L",
            (Promotion, Some(_)) => "!R",
            (Contraction, Some(_)) => "!c",
            (Weakening, Some(_)) => "!w",
            (Forall, Some(Output)) => "∀R",
            (Forall, Some(Input)) => "∃L",
            (Exists, Some(Output)) => "∃R",
            (Exists, Some(Input)) => "∀L",
            (rule, _) => rule.name(),
        }
    }

    /// Returns whether the rule is structural: see [`Rule::is_structural`].
    pub const fn is_structural(self) -> bool {
        self.rule.is_structural()
    }

    /// Returns the rule's index in [`ALL`](Self::ALL), or past its end
    /// among the divisions: the index of the label tables.
    pub(crate) const fn index(self) -> usize {
        if let Some(division) = self.division {
            let left = matches!(self.rule, Rule::Tensor);
            return Self::ALL.len() + 2 * (division as usize) + if left { 0 } else { 1 };
        }
        // The one-sided rules but an open goal open the list, in their
        // declaration order.
        if self.side.is_none() && !matches!(self.rule, Rule::Open) {
            return self.rule as usize;
        }
        let mut i = 0;
        while i < Self::ALL.len() {
            let named = Self::ALL[i];
            if named.rule as u8 == self.rule as u8 && same_side(named.side, self.side) {
                return i;
            }
            i += 1;
        }
        // Every value `new` makes is in the list. A value built by hand
        // with a side the rule's name lacks reads as the one-sided rule.
        self.rule as usize
    }
}

/// Returns the rule named one-sided, for [`Named::ALL`].
const fn one_sided(rule: Rule) -> Named {
    Named {
        rule,
        side: None,
        division: None,
    }
}

/// Returns the rule named on `side`, for [`Named::ALL`].
const fn two_sided(rule: Rule, side: Position) -> Named {
    Named {
        rule,
        side: Some(side),
        division: None,
    }
}

/// Returns the rule of a division named on `side`, for
/// [`Named::DIVISIONS`].
const fn divided(rule: Rule, side: Position, division: Division) -> Named {
    Named {
        rule,
        side: Some(side),
        division: Some(division),
    }
}

/// Returns whether two sides are equal, in a form a `const fn` can call.
const fn same_side(a: Option<Position>, b: Option<Position>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => a as u8 == b as u8,
        _ => false,
    }
}

impl From<Rule> for Named {
    /// The rule named one-sided.
    fn from(rule: Rule) -> Self {
        one_sided(rule)
    }
}

impl Display for Named {
    /// Writes the rule's [`name`](Self::name).
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.write_str(self.name())
    }
}

impl FromStr for Named {
    type Err = Error;

    /// Reads a rule from its [`name`](Self::name) or an ASCII spelling of
    /// it: `*` for `⊗`, `par` or `|` for `⅋`, `+1` and `+2` for `⊕₁` and
    /// `⊕₂`, `bot` and `top` for `⊥` and `⊤`, `-oL` for `⊸L`, `*L` for
    /// `⊗L`, `&L1` for `&L₁`, `+L` for `⊕L`, `+R1` for `⊕R₁`, `topR` for
    /// `⊤R`, and so on.
    fn from_str(text: &str) -> Result<Self, Error> {
        Self::spelled(text).ok_or_else(|| Error::UnknownName {
            what: "rule",
            name: text.into(),
            known: KNOWN,
        })
    }
}

impl Named {
    /// Returns the rule a name or an ASCII spelling of it names, as
    /// `from_str` reads it, or `None`.
    pub(crate) fn spelled(text: &str) -> Option<Self> {
        use Position::{Input, Output};
        use Rule::*;
        if let Some(index) = KNOWN.iter().position(|&name| name == text) {
            return Some(Self::at(index));
        }
        // The ASCII spellings of the names that have another.
        let (rule, side) = match text {
            "*" => (Tensor, None),
            "par" | "|" => (Par, None),
            "bot" => (Bot, None),
            "+1" => (PlusLeft, None),
            "+2" => (PlusRight, None),
            "top" => (Top, None),
            "forall" => (Forall, None),
            "exists" => (Exists, None),
            "-oL" => (Tensor, Some(Input)),
            "-oR" => (Par, Some(Output)),
            "*L" => (Par, Some(Input)),
            "*R" => (Tensor, Some(Output)),
            "&L1" => (PlusLeft, Some(Input)),
            "&L2" => (PlusRight, Some(Input)),
            "+L" => (With, Some(Input)),
            "+R1" => (PlusLeft, Some(Output)),
            "+R2" => (PlusRight, Some(Output)),
            "topR" => (Top, Some(Output)),
            "forallR" => (Forall, Some(Output)),
            "existsL" => (Forall, Some(Input)),
            "existsR" => (Exists, Some(Output)),
            "forallL" => (Exists, Some(Input)),
            _ => return None,
        };
        Some(Self::new(rule, side))
    }
}

/// The names of [`Named::ALL`], in its order, then those of the
/// divisions, as written: what the label tables and a session's file name.
#[cfg(test)]
const WRITTEN: &[&str] = &[
    "ax", "⊗", "⅋", "1", "⊥", "&", "⊕₁", "⊕₂", "⊤", "!", "?d", "?c", "?w", "mix", "wk", "cut", "∀",
    "∃", "⊸L", "⊸R", "⊗L", "⊗R", "&L₁", "&L₂", "&R", "⊕L", "⊕R₁", "⊕R₂", "1L", "1R", "0L", "⊤R",
    "!L", "!R", "!c", "!w", "∀R", "∃L", "∃R", "∀L", "open", "\\L", "\\R", "/L", "/R",
];

/// The names of [`Named::ALL`], in its order, then those of the
/// divisions: each one's [`Named::name`].
const KNOWN: &[&str] = &{
    const LEN: usize = Named::ALL.len() + Named::DIVISIONS.len();
    let mut names = [""; LEN];
    let mut i = 0;
    while i < LEN {
        names[i] = Named::at(i).name();
        i += 1;
    }
    names
};

#[cfg(test)]
mod tests {
    use super::*;

    /// Every named rule reads back from its name, which [`WRITTEN`] lists
    /// in the order of [`Named::ALL`], and its index is its place there.
    /// `new` gives every rule on every side a name of the list.
    #[test]
    fn names_round_trip() {
        assert_eq!(KNOWN, WRITTEN);
        for (i, named) in Named::ALL.into_iter().enumerate() {
            assert_eq!(named.name(), WRITTEN[i]);
            assert_eq!(named.name().parse::<Named>().unwrap(), named, "{named:?}");
            assert_eq!(named.index(), i);
        }
        for rule in Rule::ALL {
            for side in [None, Some(Position::Input), Some(Position::Output)] {
                let named = Named::new(rule, side);
                assert_eq!(Named::ALL[named.index()], named, "{named:?}");
            }
        }
        for (i, named) in Named::DIVISIONS.into_iter().enumerate() {
            let index = Named::ALL.len() + i;
            assert_eq!(named.name(), WRITTEN[index]);
            assert_eq!(named.name().parse::<Named>().unwrap(), named, "{named:?}");
            assert_eq!((named.index(), Named::at(index)), (index, named));
        }
        assert!("?x".parse::<Named>().is_err());
    }
}
