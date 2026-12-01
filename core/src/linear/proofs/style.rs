// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The labels of the linear suite's rules, and what the outputs read
//! from a linear derivation to draw it.

use super::derivation::Derivation;

use super::{Named, Rule};
use crate::export::Drawn;
use crate::view::{InfId, Labels};
use std::borrow::Cow;
use std::fmt::Write;

/// How many rules the label tables hold: [`Named::ALL`], then the
/// divisions of the Lambek calculus.
const LABELLED: usize = Named::ALL.len() + Named::DIVISIONS.len();

/// The labels of the upright convention, by rule in the order of
/// [`Named::ALL`], then `\L`, `\R`, `/L` and `/R`.
const UPRIGHT: [&str; LABELLED] = [
    "ax", "⊗", "⅋", "1", "⊥", "&", "⊕_1", "⊕_2", "⊤", "!", "?d", "?c", "?w", "mix", "wk", "cut",
    "∀", "∃", "⊸L", "⊸R", "⊗L", "⊗R", "&L_1", "&L_2", "&R", "⊕L", "⊕R_1", "⊕R_2", "1L", "1R", "0L",
    "⊤R", "!L", "!R", "!c", "!w", "∀R", "∃L", "∃R", "∀L", "", "\\L", "\\R", "/L", "/R",
];

/// The labels of the subscript convention, in the order of [`UPRIGHT`].
const SUBSCRIPT: [&str; LABELLED] = [
    "ax", "⊗", "⅋", "1", "⊥", "&", "⊕_1", "⊕_2", "⊤", "!", "?_d", "?_c", "?_w", "mix", "wk", "cut",
    "∀", "∃", "⊸_L", "⊸_R", "⊗_L", "⊗_R", "&_{L1}", "&_{L2}", "&_R", "⊕_L", "⊕_{R1}", "⊕_{R2}",
    "1_L", "1_R", "0_L", "⊤_R", "!_L", "!_R", "!_c", "!_w", "∀_R", "∃_L", "∃_R", "∀_L", "", "\\_L",
    "\\_R", "/_L", "/_R",
];

impl Labels {
    /// Returns the label of a rule in the [label
    /// markup](crate::view), or `None` where the rule has
    /// none: an open goal, or every rule when labels are off.
    pub fn markup(&self, rule: Named) -> Option<&str> {
        let index = rule.index();
        let label = match self {
            Self::Upright => UPRIGHT[index],
            Self::Subscript => SUBSCRIPT[index],
            Self::Off => return None,
            Self::Table(_) => self.linear(rule.name()).unwrap_or(UPRIGHT[index]),
        };
        (rule.rule != Rule::Open && !label.is_empty()).then_some(label)
    }

    /// Returns the label a [`Table`](Self::Table) gives the linear rule
    /// named `name`: by the name, else by the last key in the table's
    /// order that is an ASCII spelling of it (`par` and `|` spell one
    /// rule), as a table keyed by the rules kept the last such key it
    /// read. The name sorts after every spelling, so it wins over them
    /// alike.
    pub(crate) fn linear(&self, name: &str) -> Option<&str> {
        let Self::Table(table) = self else {
            return None;
        };
        table
            .get(name)
            .or_else(|| {
                table
                    .iter()
                    .rev()
                    .find(|(key, _)| Named::spelled(key).is_some_and(|rule| rule.name() == name))
                    .map(|(_, label)| label)
            })
            .map(String::as_str)
    }
}

impl Drawn for Derivation<'_> {
    fn rules(&self) -> usize {
        LABELLED
    }

    fn open(&self) -> Option<usize> {
        Some(Named::new(Rule::Open, None).index())
    }

    fn markup<'a>(&'a self, rule: usize, labels: &'a Labels) -> Option<Cow<'a, str>> {
        labels.markup(Named::at(rule)).map(Cow::Borrowed)
    }

    fn len(&self) -> usize {
        self.inferences().len()
    }

    fn root(&self) -> InfId {
        Derivation::root(self)
    }

    fn premises(&self, id: InfId) -> &[InfId] {
        &self.inference(id).premises
    }

    fn rule(&self, id: InfId) -> usize {
        self.inference(id).rule.index()
    }

    fn name(&self, id: InfId) -> &'static str {
        self.inference(id).rule.name()
    }

    fn times(&self, id: InfId) -> u32 {
        self.inference(id).times
    }

    fn write_sequent(&self, out: &mut impl Write, id: InfId) -> std::fmt::Result {
        super::fmt::write_sequent(
            out,
            self.forest(),
            self.reading(),
            self.framing(),
            &self.inference(id).sequent,
        )
    }

    #[cfg(any(feature = "latex", feature = "typst", feature = "svg"))]
    fn sequent(
        &self,
        out: &mut String,
        notation: &crate::notation::Notation,
        id: InfId,
        aligned: bool,
        marks: bool,
    ) {
        let sequent = &self.inference(id).sequent;
        notation
            .sequent(
                out,
                self.forest(),
                self.reading(),
                self.framing(),
                sequent,
                aligned,
                marks,
            )
            .unwrap();
    }

    #[cfg(feature = "svg")]
    fn positions(&self, id: InfId) -> Vec<usize> {
        let sequent = &self.inference(id).sequent;
        match (self.reading(), self.framing()) {
            // An instance's side is its occurrence's.
            (Some(reading), Some(framing)) => reading
                .written_by(sequent, |m| framing.occurrence(m))
                .collect(),
            (Some(reading), None) => reading.written(sequent).collect(),
            (None, _) => (0..sequent.len()).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::plain;

    /// Every rule's name parses back to the rule, and each upright label,
    /// written as plain text, is the rule's name.
    #[test]
    fn names_round_trip() {
        for rule in Named::ALL.into_iter().chain(Named::DIVISIONS) {
            assert_eq!(rule.name().parse::<Named>().unwrap(), rule, "{rule:?}");
            if rule.rule != Rule::Open {
                let label = Labels::Upright.markup(rule).unwrap();
                assert_eq!(plain(label), rule.name(), "{rule:?}");
            }
        }
    }
}
