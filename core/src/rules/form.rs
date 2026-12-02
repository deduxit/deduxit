// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! The forms of a rule file: what a calculus is read from, and what
//! [`modal::calculus`](crate::modal::calculus) builds in code. Their JSON
//! form needs the cargo feature `serialize`.

#[cfg(feature = "serialize")]
use serde::de::{DeserializeSeed, MapAccess, SeqAccess, Visitor};
#[cfg(feature = "serialize")]
use serde::ser::{SerializeMap, SerializeSeq};
#[cfg(feature = "serialize")]
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;
#[cfg(feature = "serialize")]
use std::fmt::{Formatter, Result as FmtResult};

use super::{Associativity, Discipline, Fixity};
#[cfg(feature = "serialize")]
use crate::wire;

/// The deepest a pattern of a rule file is nested. No rule of a calculus
/// in use comes near it, and a reader that stops there recurses no deeper
/// whatever deserializer it is given.
#[cfg(feature = "serialize")]
pub(crate) const DEPTH: u32 = 64;

/// The serialized form of a calculus: a rule file.
#[derive(Clone, Debug)]
#[cfg_attr(
    feature = "serialize",
    derive(Serialize, Deserialize),
    serde(deny_unknown_fields)
)]
pub(crate) struct CalculusForm {
    /// The wire level, written only at the top of a document.
    #[cfg_attr(
        feature = "serialize",
        serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "wire::version"
        )
    )]
    #[cfg_attr(
        not(feature = "serialize"),
        expect(dead_code, reason = "only a rule file read from JSON has a level")
    )]
    pub(crate) version: Option<u32>,
    /// The calculus's name, which a derivation names.
    pub(crate) name: String,
    /// What the calculus is, for a reader.
    #[cfg_attr(
        feature = "serialize",
        serde(default, skip_serializing_if = "String::is_empty")
    )]
    pub(crate) description: String,
    /// The sorts beside `formula`.
    #[cfg_attr(
        feature = "serialize",
        serde(default, skip_serializing_if = "Vec::is_empty")
    )]
    pub(crate) sorts: Vec<String>,
    /// The connectives.
    pub(crate) connectives: Vec<ConnectiveForm>,
    /// The zones of a sequent, in the order written.
    pub(crate) sequent: Vec<ZoneForm>,
    /// The schematic variables, by sort.
    #[cfg_attr(
        feature = "serialize",
        serde(default, skip_serializing_if = "BTreeMap::is_empty")
    )]
    pub(crate) variables: BTreeMap<String, Vec<String>>,
    /// The context variables.
    #[cfg_attr(
        feature = "serialize",
        serde(default, skip_serializing_if = "Vec::is_empty")
    )]
    pub(crate) contexts: Vec<String>,
    /// The rules.
    pub(crate) rules: Vec<RuleForm>,
}

/// The serialized form of a connective.
#[derive(Clone, Debug)]
#[cfg_attr(
    feature = "serialize",
    derive(Serialize, Deserialize),
    serde(deny_unknown_fields)
)]
pub(crate) struct ConnectiveForm {
    /// Its name, which terms and patterns use.
    pub(crate) name: String,
    /// How many terms it takes.
    pub(crate) arity: u32,
    /// The sorts of its arguments, then of the term it makes; absent
    /// where all are `formula`.
    #[cfg_attr(
        feature = "serialize",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub(crate) sorts: Option<Vec<String>>,
    /// What is printed for it, where that is not its name.
    #[cfg_attr(
        feature = "serialize",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub(crate) symbol: Option<String>,
    /// Where it is printed among its arguments.
    #[cfg_attr(
        feature = "serialize",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub(crate) fixity: Option<Fixity>,
    /// How tightly it binds when printed: a higher number binds tighter.
    #[cfg_attr(
        feature = "serialize",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub(crate) precedence: Option<u32>,
    /// How a chain of it is read without brackets.
    #[cfg_attr(
        feature = "serialize",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub(crate) associativity: Option<Associativity>,
}

/// The serialized form of a zone of a sequent.
#[derive(Clone, Debug)]
#[cfg_attr(
    feature = "serialize",
    derive(Serialize, Deserialize),
    serde(deny_unknown_fields)
)]
pub(crate) struct ZoneForm {
    /// Its name, which a rule's sequents use as a key.
    pub(crate) name: String,
    /// The sort of its members; `formula` where absent.
    #[cfg_attr(
        feature = "serialize",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub(crate) sort: Option<String>,
    /// Whether its members are a set, a multiset or a sequence.
    pub(crate) discipline: Discipline,
    /// What is written before it, as `⊢`.
    #[cfg_attr(
        feature = "serialize",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub(crate) mark: Option<String>,
    /// The fewest members it holds.
    #[cfg_attr(
        feature = "serialize",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub(crate) least: Option<u32>,
    /// The most members it holds.
    #[cfg_attr(
        feature = "serialize",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub(crate) most: Option<u32>,
}

/// The serialized form of a rule.
#[derive(Clone, Debug)]
#[cfg_attr(
    feature = "serialize",
    derive(Serialize, Deserialize),
    serde(deny_unknown_fields)
)]
pub(crate) struct RuleForm {
    /// Its name, which a derivation's nodes use.
    pub(crate) name: String,
    /// Its premises, in order.
    #[cfg_attr(
        feature = "serialize",
        serde(default, skip_serializing_if = "Vec::is_empty")
    )]
    pub(crate) premises: Vec<PremiseForm>,
    /// Its conclusion.
    #[cfg_attr(feature = "serialize", serde(deserialize_with = "once"))]
    pub(crate) conclusion: SequentForm,
    /// The variables matched by atoms new to the conclusion.
    #[cfg_attr(
        feature = "serialize",
        serde(default, skip_serializing_if = "Vec::is_empty")
    )]
    pub(crate) fresh: Vec<String>,
    /// The variables matched by atoms.
    #[cfg_attr(
        feature = "serialize",
        serde(default, skip_serializing_if = "Vec::is_empty")
    )]
    pub(crate) atomic: Vec<String>,
}

/// The serialized form of a schematic sequent: the entries of each zone,
/// by the zone's name. An absent zone is empty.
pub(crate) type SequentForm = BTreeMap<String, Vec<PatternForm>>;

/// The serialized form of a premise: a schematic sequent, and under
/// `discharges` the hypotheses it discharges.
#[derive(Clone, Debug, Default)]
pub(crate) struct PremiseForm {
    /// The sequent.
    pub(crate) sequent: SequentForm,
    /// The hypotheses the premise discharges, each a sequent of written
    /// members.
    pub(crate) discharges: Vec<SequentForm>,
}

/// The key of a premise that holds what it discharges. No zone has this
/// name.
pub(crate) const DISCHARGES: &str = "discharges";

#[cfg(feature = "serialize")]
impl Serialize for PremiseForm {
    /// Writes the zones, then `discharges` where there are any.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        for (zone, entries) in &self.sequent {
            map.serialize_entry(zone, entries)?;
        }
        if !self.discharges.is_empty() {
            map.serialize_entry(DISCHARGES, &self.discharges)?;
        }
        map.end()
    }
}

#[cfg(feature = "serialize")]
impl<'de> Deserialize<'de> for PremiseForm {
    /// Reads the zones and `discharges`, refusing a key written twice.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        /// Reads a premise's map.
        struct Keys;
        impl<'de> Visitor<'de> for Keys {
            type Value = PremiseForm;

            fn expecting(&self, f: &mut Formatter<'_>) -> FmtResult {
                f.write_str("a premise: its zones, and what it discharges")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<PremiseForm, A::Error> {
                let mut premise = PremiseForm::default();
                let mut discharges = false;
                while let Some(key) = map.next_key::<String>()? {
                    let twice = if key == DISCHARGES {
                        let hypotheses: Vec<Once> = map.next_value()?;
                        premise.discharges = hypotheses.into_iter().map(|h| h.0).collect();
                        std::mem::replace(&mut discharges, true)
                    } else {
                        let entries = map.next_value()?;
                        premise.sequent.insert(key.clone(), entries).is_some()
                    };
                    if twice {
                        return Err(serde::de::Error::custom(format!(
                            "the key {key:?} is written twice"
                        )));
                    }
                }
                Ok(premise)
            }
        }
        deserializer.deserialize_map(Keys)
    }
}

#[cfg(feature = "serialize")]
/// A schematic sequent read with every zone's key once. A plain map keeps
/// the last of two equal keys, and a rule whose conclusion wrote `"s"`
/// twice would read as the second alone.
struct Once(SequentForm);

#[cfg(feature = "serialize")]
impl<'de> Deserialize<'de> for Once {
    /// Reads the zones, refusing a key written twice.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        /// Reads a sequent's map.
        struct Keys;
        impl<'de> Visitor<'de> for Keys {
            type Value = Once;

            fn expecting(&self, f: &mut Formatter<'_>) -> FmtResult {
                f.write_str("a sequent: the entries of each zone, by the zone's name")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Once, A::Error> {
                let mut sequent = SequentForm::new();
                while let Some(key) = map.next_key::<String>()? {
                    let entries = map.next_value()?;
                    if sequent.insert(key.clone(), entries).is_some() {
                        return Err(serde::de::Error::custom(format!(
                            "the key {key:?} is written twice"
                        )));
                    }
                }
                Ok(Once(sequent))
            }
        }
        deserializer.deserialize_map(Keys)
    }
}

#[cfg(feature = "serialize")]
/// Reads a schematic sequent with every zone's key once.
fn once<'de, D: Deserializer<'de>>(deserializer: D) -> Result<SequentForm, D::Error> {
    Once::deserialize(deserializer).map(|once| once.0)
}

/// The serialized form of a pattern: a name, or a connective's name
/// followed by the patterns it is applied to, as an array.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PatternForm {
    /// A variable, a context or a connective without arguments.
    Name(String),
    /// A connective applied to patterns.
    Apply(String, Vec<PatternForm>),
}

#[cfg(feature = "serialize")]
impl Serialize for PatternForm {
    /// Writes a name as a string and an application as an array. A
    /// pattern is nested [`DEPTH`] deep at most, so this recursion is
    /// bounded.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Name(name) => serializer.serialize_str(name),
            Self::Apply(connective, arguments) => {
                let mut seq = serializer.serialize_seq(Some(arguments.len() + 1))?;
                seq.serialize_element(connective)?;
                for argument in arguments {
                    seq.serialize_element(argument)?;
                }
                seq.end()
            }
        }
    }
}

#[cfg(feature = "serialize")]
/// Reads a pattern that lies this deep in another.
struct Nested(u32);

#[cfg(feature = "serialize")]
impl<'de> DeserializeSeed<'de> for Nested {
    type Value = PatternForm;

    /// Reads a string or an array, refusing an array past [`DEPTH`].
    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<PatternForm, D::Error> {
        deserializer.deserialize_any(self)
    }
}

#[cfg(feature = "serialize")]
impl<'de> Visitor<'de> for Nested {
    type Value = PatternForm;

    fn expecting(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.write_str("a name, or an array of a connective's name and its arguments")
    }

    fn visit_str<E: serde::de::Error>(self, name: &str) -> Result<PatternForm, E> {
        Ok(PatternForm::Name(name.to_owned()))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<PatternForm, A::Error> {
        if self.0 >= DEPTH {
            return Err(serde::de::Error::custom(format!(
                "a pattern is nested deeper than {DEPTH}"
            )));
        }
        let connective: String = seq
            .next_element()?
            .ok_or_else(|| serde::de::Error::custom("an empty array names no connective"))?;
        let mut arguments = Vec::new();
        while let Some(argument) = seq.next_element_seed(Nested(self.0 + 1))? {
            arguments.push(argument);
        }
        Ok(PatternForm::Apply(connective, arguments))
    }
}

#[cfg(feature = "serialize")]
impl<'de> Deserialize<'de> for PatternForm {
    /// Reads a pattern nested [`DEPTH`] deep at most.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Nested(0).deserialize(deserializer)
    }
}
