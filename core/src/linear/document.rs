// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! Which document of the linear suite a JSON text is, told by its keys.

use serde::Deserialize;
use serde::de::IgnoredAny;

use crate::linear::nets::{MellStructure, Net, ProofStructure};
use crate::linear::{Disproof, IllSequent, Interactive, Outcome, Proof, Sequent};
use crate::{Error, Limits, wire};

/// A document of the linear suite, read from JSON text by
/// [`Document::read`], which tells what it is by its keys
/// ([`Document::form_of`]). Needs the cargo feature `protocol` (on by
/// default), which brings the JSON reader.
#[non_exhaustive]
#[derive(Clone, Debug)]
pub enum Document {
    /// A one-sided sequent.
    Sequent(Box<Sequent>),
    /// An intuitionistic sequent.
    IllSequent(Box<IllSequent>),
    /// A proof.
    Proof(Box<Proof>),
    /// The outcome of a search.
    Outcome(Box<Outcome>),
    /// A refutation of a sequent.
    Disproof(Box<Disproof>),
    /// A session of step-by-step proving.
    Session(Box<Interactive>),
    /// A proof net, with or without boxes.
    Net(Box<Net>),
}

/// Which document of the linear suite a JSON text is, as
/// [`Document::form_of`] tells it by the keys, before it is read. Needs
/// the cargo feature `protocol` (on by default).
///
/// The keys are tried in this order, the first found deciding:
///
/// | key | form |
/// |---|---|
/// | `history` | a session ([`Interactive`]) |
/// | `links` | a proof net, with boxes where it has `vertices` too ([`Net`]) |
/// | `verdict` | an outcome ([`Outcome`]), which holds a proof's keys when it is proved |
/// | `refutation` | a disproof ([`Disproof`]) |
/// | `nodes` | a proof ([`Proof`]) |
/// | `hypotheses` | an intuitionistic sequent ([`IllSequent`]) |
/// | none of them | a sequent ([`Sequent`]) |
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentForm {
    /// A one-sided sequent.
    Sequent,
    /// An intuitionistic sequent.
    IllSequent,
    /// A proof.
    Proof,
    /// The outcome of a search.
    Outcome,
    /// A refutation of a sequent.
    Disproof,
    /// A session of step-by-step proving.
    Session,
    /// A proof net without boxes.
    Net,
    /// A proof net with boxes.
    NetWithBoxes,
}

/// The keys that tell the documents apart. Serde skips every other key
/// without holding it.
#[derive(Deserialize)]
struct Keys {
    /// A session's history.
    history: Option<IgnoredAny>,
    /// A net's links.
    links: Option<IgnoredAny>,
    /// A structure with boxes' vertices.
    vertices: Option<IgnoredAny>,
    /// An outcome's verdict.
    verdict: Option<IgnoredAny>,
    /// A disproof's refutation.
    refutation: Option<IgnoredAny>,
    /// A proof's nodes.
    nodes: Option<IgnoredAny>,
    /// An intuitionistic sequent's hypotheses.
    hypotheses: Option<IgnoredAny>,
}

impl Document {
    /// Returns which document of the linear suite a JSON text is, told by
    /// its keys ([`DocumentForm`]'s table), without reading it. A caller
    /// that takes some forms alone reads the others as one of its own, so
    /// that its reader says what the text lacks.
    ///
    /// # Errors
    ///
    /// [`Error::Json`] (form `linear document`) for text that is no JSON
    /// object.
    pub fn form_of(text: &str) -> Result<DocumentForm, Error> {
        let keys: Keys = serde_json::from_str(text).map_err(|error| Error::Json {
            form: "linear document",
            message: error.to_string(),
        })?;
        Ok(if keys.history.is_some() {
            DocumentForm::Session
        } else if keys.links.is_some() {
            if keys.vertices.is_some() {
                DocumentForm::NetWithBoxes
            } else {
                DocumentForm::Net
            }
        } else if keys.verdict.is_some() {
            DocumentForm::Outcome
        } else if keys.refutation.is_some() {
            DocumentForm::Disproof
        } else if keys.nodes.is_some() {
            DocumentForm::Proof
        } else if keys.hypotheses.is_some() {
            DocumentForm::IllSequent
        } else {
            DocumentForm::Sequent
        })
    }

    /// Reads a document of the linear suite from JSON text within
    /// `limits`, its kind told by its keys ([`form_of`](Self::form_of)),
    /// and nothing after it.
    ///
    /// # Errors
    ///
    /// [`Error::Json`] for text that is no JSON object, and the error of
    /// the reader of the kind its keys tell, as [`wire::read`] answers
    /// it.
    ///
    /// # Examples
    ///
    #[cfg_attr(feature = "parse", doc = "```")]
    #[cfg_attr(not(feature = "parse"), doc = "```ignore")]
    /// use deduxit::{Limits, linear::Document};
    ///
    /// let json = r#"{"version": 1, "terms": [{"V": 0}], "roots": [0], "atoms": ["A"]}"#;
    /// let Document::Sequent(sequent) = Document::read(json, &Limits::default())? else {
    ///     panic!("a sequent");
    /// };
    /// assert_eq!(sequent.to_string(), "⊢ A");
    /// # Ok::<(), deduxit::Error>(())
    /// ```
    pub fn read(text: &str, limits: &Limits) -> Result<Self, Error> {
        Ok(match Self::form_of(text)? {
            DocumentForm::Session => Self::Session(Box::new(wire::read(text, limits)?)),
            DocumentForm::NetWithBoxes => {
                Self::Net(Box::new(Net::Boxes(wire::read::<MellStructure>(
                    text, limits,
                )?)))
            }
            DocumentForm::Net => Self::Net(Box::new(Net::Plain(wire::read::<ProofStructure>(
                text, limits,
            )?))),
            DocumentForm::Outcome => Self::Outcome(Box::new(wire::read(text, limits)?)),
            DocumentForm::Disproof => Self::Disproof(Box::new(wire::read(text, limits)?)),
            DocumentForm::Proof => Self::Proof(Box::new(wire::read(text, limits)?)),
            DocumentForm::IllSequent => Self::IllSequent(Box::new(wire::read(text, limits)?)),
            DocumentForm::Sequent => Self::Sequent(Box::new(wire::read(text, limits)?)),
        })
    }

    /// Returns the protocol's name of the document's kind:
    /// `linear.sequent` for either sequent, `linear.proof`,
    /// `linear.outcome`, `linear.session`, `linear.net`, and
    /// `linear.disproof`, which no protocol operation takes.
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::Sequent(_) | Self::IllSequent(_) => "linear.sequent",
            Self::Proof(_) => "linear.proof",
            Self::Outcome(_) => "linear.outcome",
            Self::Disproof(_) => "linear.disproof",
            Self::Session(_) => "linear.session",
            Self::Net(_) => "linear.net",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Document;
    use crate::Limits;
    use crate::linear::nets::Net;
    use crate::linear::{IllSequent, Interactive, Mode, Options, Sequent, Verdict, prove};

    /// Returns what `Document::read` tells the JSON of `value` to be.
    fn kind_of(value: &impl serde::Serialize) -> &'static str {
        let text = serde_json::to_string(value).expect("a value of the crate writes");
        Document::read(&text, &Limits::default())
            .expect("a document of the crate reads")
            .kind()
    }

    /// Every form of the linear suite is told by its keys, in the order
    /// the table of `Document` gives, so an outcome, which holds a
    /// proof's keys, is no proof, and a net with boxes is a net.
    #[test]
    fn every_form_is_told_by_its_keys() {
        let limits = Limits::default();
        let sequent: Sequent = "|- a * b, ~a, ~b".parse().unwrap();
        let proved = prove(&sequent, Mode::CLASSICAL, &Options::default()).unwrap();
        let proof = proved.verdict().proof().unwrap().clone();
        let unprovable: Sequent = "|- a, a".parse().unwrap();
        let refuted = prove(&unprovable, Mode::CLASSICAL, &Options::default()).unwrap();
        let Verdict::Unprovable(disproof) = refuted.verdict() else {
            panic!("refuted");
        };
        let exponentials: Sequent = "|- ?~a, !a".parse().unwrap();
        let boxed = prove(&exponentials, Mode::CLASSICAL, &Options::default()).unwrap();
        let ill = IllSequent::parse_within("a |- a", &limits).unwrap();
        let session = Interactive::within(&sequent, Mode::CLASSICAL, &limits).unwrap();
        let plain = Net::of(&proof, Mode::CLASSICAL, &limits, |_| false).unwrap();
        let boxes = Net::of(
            boxed.verdict().proof().unwrap(),
            Mode::CLASSICAL,
            &limits,
            |_| false,
        )
        .unwrap();
        assert!(matches!(boxes, Net::Boxes(_)));
        assert_eq!(kind_of(&sequent), "linear.sequent");
        assert_eq!(kind_of(&ill), "linear.sequent");
        assert_eq!(kind_of(&proof), "linear.proof");
        assert_eq!(kind_of(&proved), "linear.outcome");
        assert_eq!(kind_of(&refuted), "linear.outcome");
        assert_eq!(kind_of(disproof), "linear.disproof");
        assert_eq!(kind_of(&session), "linear.session");
        assert_eq!(kind_of(&plain), "linear.net");
        let text = serde_json::to_string(&boxes).unwrap();
        assert!(matches!(
            Document::read(&text, &limits),
            Ok(Document::Net(net)) if matches!(*net, Net::Boxes(_))
        ));
        let ill_text = serde_json::to_string(&ill).unwrap();
        assert!(matches!(
            Document::read(&ill_text, &limits),
            Ok(Document::IllSequent(_))
        ));
    }

    /// Text after a document is refused, as `wire::read` refuses it.
    #[test]
    fn text_after_a_document_is_refused() {
        let text = r#"{"version": 1, "terms": [{"V": 0}], "roots": [0], "atoms": ["A"]} {}"#;
        let error = Document::read(text, &Limits::default()).unwrap_err();
        assert_eq!(error.code(), "json");
    }
}
