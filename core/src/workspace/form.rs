// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! A workspace's JSON form, wire level 19, or 32 where its settings hold
//! the bounds of ordinary logic's methods under `ordinary`.
//!
//! `{"version": 19, "deduxit", "next", "values": [{"kind", "value"}],
//! "nodes": [...], "records": [...], "log": {"at", "entries"}}`. A value is
//! its kind's document as its writer wrote it, byte for byte. A node is
//! `id` with `value` (given), or `operation`, `from`, `parameters` and
//! `settings` and then `record` (made by its recipe), `value` and
//! `started` (a session), or `value` (a copy). A record is its key
//! (`operation`, `parameters`, `settings`, `inputs`), `end`, `output` and
//! `check`. Reading checks every value with its kind's reader, the numbers
//! and the order, the bounds, and runs every record of an instant operation
//! again (one that differs is dropped) and every instant check; a check
//! that needs a search is read as `recorded`. A document below level 32
//! has those bounds under `search`: reading it moves them where this
//! build's operations read them ([`upgrade`]).

use serde::de::{Deserialize, Deserializer};
use serde::ser::{Serialize, Serializer};
use serde_json::value::RawValue;

use super::{
    Body, End, Entry, Key, Node, NodeId, Recipe, Record, RecordId, Swap, ValueId, Workspace,
};
use crate::limits::Held;
use crate::protocol::{self, Check, Class, Cost, Registry, Status};
use crate::{Error, Limits, wire};

/// The document.
#[derive(serde::Serialize, serde::Deserialize)]
struct Form {
    /// The wire level.
    #[serde(deserialize_with = "wire::version")]
    version: Option<u32>,
    /// The build that wrote it.
    #[serde(default)]
    deduxit: Option<String>,
    /// The next node's number.
    next: u32,
    /// The values.
    values: Vec<ValueForm>,
    /// The nodes alive.
    nodes: Vec<NodeForm>,
    /// The records.
    #[serde(default)]
    records: Vec<RecordForm>,
    /// The log.
    #[serde(default)]
    log: LogForm,
}

/// A value.
#[derive(serde::Serialize, serde::Deserialize)]
struct ValueForm {
    /// Its kind.
    kind: String,
    /// Its JSON.
    value: Box<RawValue>,
}

/// A node.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct NodeForm {
    /// Its number.
    id: u32,
    /// Its value, for a given node, a session or a copy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    value: Option<u32>,
    /// Its recipe's operation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    operation: Option<String>,
    /// Its recipe's inputs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    from: Vec<u32>,
    /// Its recipe's parameters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parameters: Option<Box<RawValue>>,
    /// Its recipe's settings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    settings: Option<Box<RawValue>>,
    /// The record it shows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    record: Option<u32>,
    /// The inputs' values a session was started from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    started: Option<Vec<u32>>,
}

/// A record.
#[derive(serde::Serialize, serde::Deserialize)]
struct RecordForm {
    /// The operation.
    operation: String,
    /// The parameters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parameters: Option<Box<RawValue>>,
    /// The settings read.
    settings: Box<RawValue>,
    /// The inputs' values.
    inputs: Vec<u32>,
    /// How the run ended.
    end: EndForm,
    /// Its output.
    #[serde(default)]
    output: Option<u32>,
    /// The check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    check: Option<Check>,
    /// Whether another build of deduxit made it, where the document's own
    /// build did not: a file written again keeps another build's records
    /// out of date.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    foreign: bool,
}

/// How a run ended.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
enum EndForm {
    /// To its end.
    Done,
    /// At a bound.
    Limit {
        /// The library's name for it.
        reason: String,
        /// The settings key that lifts it.
        #[serde(default)]
        setting: Option<String>,
    },
    /// Refused, with the library's error.
    Refused(Box<RawValue>),
}

/// The log.
#[derive(Default, serde::Serialize, serde::Deserialize)]
struct LogForm {
    /// How many entries are applied.
    at: usize,
    /// The entries.
    entries: Vec<EntryForm>,
}

/// An entry of the log.
#[derive(serde::Serialize, serde::Deserialize)]
struct EntryForm {
    /// Its name.
    name: String,
    /// What it changed.
    swaps: Vec<SwapForm>,
    /// The records it pins.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pins: Vec<u32>,
}

/// A node before and after an edit.
#[derive(serde::Serialize, serde::Deserialize)]
struct SwapForm {
    /// The node.
    id: u32,
    /// Before.
    before: Option<NodeForm>,
    /// After.
    after: Option<NodeForm>,
}

/// Returns JSON text as a raw value.
fn raw(text: &str) -> Result<Box<RawValue>, serde_json::Error> {
    RawValue::from_string(text.to_owned())
}

impl Workspace {
    /// Returns a node's form, its records by their numbers in `records`.
    fn node_form(
        &self,
        node: &Node,
        records: &[Option<u32>],
    ) -> Result<NodeForm, serde_json::Error> {
        let mut form = NodeForm {
            id: node.id.0,
            value: None,
            operation: None,
            from: Vec::new(),
            parameters: None,
            settings: None,
            record: None,
            started: None,
        };
        if let Some(recipe) = node.recipe() {
            form.operation = Some(recipe.operation.name.to_owned());
            form.from = recipe.from.iter().map(|id| id.0).collect();
            if !recipe.parameters.is_empty() {
                form.parameters = Some(raw(&recipe.parameters)?);
            }
            form.settings = Some(raw(&recipe.settings)?);
        }
        match &node.body {
            Body::Given(value) | Body::Copy { value, .. } => form.value = Some(value.0),
            Body::Work { value, started, .. } => {
                form.value = Some(value.0);
                form.started = Some(started.iter().map(|v| v.0).collect());
            }
            Body::Derived { record, .. } => {
                form.record = record.and_then(|r| records.get(r.0 as usize).copied().flatten());
            }
        }
        Ok(form)
    }
}

/// The bounds of ordinary logic's methods, which a workspace's settings
/// keep under `ordinary` from level [`wire::RELEASE_0_9`] and under
/// `search` below it.
const MOVED: [&str; 4] = [
    "path_length",
    "restricted_backtracking",
    "model_size",
    "model_worlds",
];

/// The settings keys 0.9.0 renamed, each before and after: the linear
/// suite's options went under `linear`, the output formats' under
/// `export` and the session's under `session`. A key that starts with
/// one, `styles.svg`, is renamed by its start.
const RENAMED: [(&str, &str); 6] = [
    ("search", "linear.search"),
    ("batch", "linear.batch"),
    ("input", "linear.input"),
    ("cut", "linear.cut"),
    ("styles", "export"),
    ("interactive", "session"),
];

/// Returns a settings key of a document below [`wire::RELEASE_0_9`] as
/// this build names it ([`RENAMED`]), or `None` where it kept its name.
fn renamed(key: &str) -> Option<String> {
    RENAMED.iter().find_map(|(old, new)| {
        let rest = key.strip_prefix(old)?;
        (rest.is_empty() || rest.starts_with('.')).then(|| format!("{new}{rest}"))
    })
}

/// Returns the settings a recipe or record of `operation` keeps, read
/// from a document below [`wire::RELEASE_0_9`]: the bounds of
/// [`MOVED`] taken out of `search` and put under `ordinary` where the
/// operation reads them now, then every key of [`RENAMED`] under its new
/// name. Other settings are kept as they are.
fn moved(settings: &RawValue, operation: &protocol::Operation) -> Result<Box<RawValue>, Error> {
    let mut keys: serde_json::Map<String, serde_json::Value> = serde_json::from_str(settings.get())
        .map_err(|_| malformed("a recipe's settings are no JSON object"))?;
    if let Some(serde_json::Value::Object(search)) = keys.get_mut("search") {
        let mut taken = Vec::new();
        for name in MOVED {
            if let Some(value) = search.remove(name) {
                taken.push((name, value));
            }
        }
        for (name, value) in taken {
            let key = format!("ordinary.{name}");
            if operation.reads.contains(&key.as_str()) {
                keys.insert(key, value);
            }
        }
    }
    let keys: serde_json::Map<String, serde_json::Value> = keys
        .into_iter()
        .map(|(key, value)| (renamed(&key).unwrap_or(key), value))
        .collect();
    raw(&serde_json::Value::Object(keys).to_string())
        .map_err(|_| malformed("a recipe's settings are no JSON object"))
}

/// Moves the settings of a document below [`wire::RELEASE_0_9`]
/// where this build reads them ([`moved`]): every recipe's, the log's
/// included, every record's, and the setting a record's bound names.
fn upgrade(form: &mut Form, registry: &Registry) -> Result<(), Error> {
    let node = |node: &mut NodeForm| -> Result<(), Error> {
        if let (Some(name), Some(settings)) = (&node.operation, &node.settings) {
            let (_, operation) = registry.operation(name)?;
            node.settings = Some(moved(settings, operation)?);
        }
        Ok(())
    };
    for each in &mut form.nodes {
        node(each)?;
    }
    for entry in &mut form.log.entries {
        for swap in &mut entry.swaps {
            for each in [&mut swap.before, &mut swap.after].into_iter().flatten() {
                node(each)?;
            }
        }
    }
    for record in &mut form.records {
        let (_, operation) = registry.operation(&record.operation)?;
        record.settings = moved(&record.settings, operation)?;
        if let EndForm::Limit {
            setting: Some(setting),
            ..
        } = &mut record.end
        {
            if let Some(name) = setting.strip_prefix("search.")
                && MOVED.contains(&name)
            {
                *setting = format!("ordinary.{name}");
            } else if let Some(new) = renamed(setting) {
                *setting = new;
            }
        }
    }
    Ok(())
}

/// Returns whether a recipe's or record's parameters name a reduction's
/// strategy with a `-` (`normal-order`), which a reader below
/// [`wire::RELEASE_0_9`] spells with `_` and would refuse at a run.
fn holds_new_names(parameters: &str) -> bool {
    serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(parameters).is_ok_and(
        |keys| {
            keys.get("strategy")
                .and_then(serde_json::Value::as_str)
                .is_some_and(|name| name.contains('-'))
        },
    )
}

/// Returns whether a recipe's or record's settings hold a bound of
/// [`MOVED`] under `ordinary`, or a key by a name of [`RENAMED`], which
/// a reader below [`wire::RELEASE_0_9`] would refuse.
fn holds_moved(settings: &str) -> bool {
    serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(settings).is_ok_and(|keys| {
        MOVED
            .iter()
            .any(|name| keys.contains_key(&format!("ordinary.{name}")))
            || keys.keys().any(|key| {
                RENAMED.iter().any(|(_, new)| {
                    key.strip_prefix(new)
                        .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
                })
            })
    })
}

impl Serialize for Workspace {
    /// Writes the workspace's document at wire level 19, or at level 32
    /// where a recipe or a record reads a bound of ordinary logic's methods
    /// (the settings' `ordinary.path_length` and its kin) or a key 0.9.0
    /// renamed (`linear.search`, `export.svg` and the like), or names a
    /// reduction's strategy as 0.9.0 spells it (`normal-order`), or a
    /// record holds a refusal: an error's form is 0.9.0's, with its place
    /// as data and one code for a refused step.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let fail = |error: serde_json::Error| <S::Error as serde::ser::Error>::custom(error);
        // The records alive, numbered again in order.
        let mut numbers = vec![None; self.records.len()];
        let mut kept = Vec::new();
        for (at, record) in self.records.iter().enumerate() {
            if let Some(record) = record {
                numbers[at] = Some(
                    u32::try_from(kept.len()).map_err(<S::Error as serde::ser::Error>::custom)?,
                );
                kept.push(record);
            }
        }
        let values = self
            .values
            .iter()
            .map(|value| {
                Ok(ValueForm {
                    kind: value.kind.name.to_owned(),
                    value: raw(&value.text)?,
                })
            })
            .collect::<Result<Vec<_>, serde_json::Error>>()
            .map_err(fail)?;
        let nodes = self
            .nodes
            .iter()
            .map(|node| self.node_form(node, &numbers))
            .collect::<Result<Vec<_>, _>>()
            .map_err(fail)?;
        let records = kept
            .iter()
            .map(|record| {
                Ok(RecordForm {
                    operation: record.key.operation.to_owned(),
                    parameters: if record.key.parameters.is_empty() {
                        None
                    } else {
                        Some(raw(&record.key.parameters)?)
                    },
                    settings: raw(&record.key.settings)?,
                    inputs: record.key.inputs.iter().map(|v| v.0).collect(),
                    end: match &record.end {
                        End::Done => EndForm::Done,
                        End::Limit(limit) => EndForm::Limit {
                            reason: limit.reason.to_owned(),
                            setting: limit.setting.map(str::to_owned),
                        },
                        End::Refused(error) => EndForm::Refused(raw(error)?),
                    },
                    output: record.output.map(|v| v.0),
                    check: record.check.clone(),
                    foreign: record.foreign,
                })
            })
            .collect::<Result<Vec<_>, serde_json::Error>>()
            .map_err(fail)?;
        let entries = self
            .log
            .iter()
            .map(|entry| {
                Ok(EntryForm {
                    name: entry.name.to_string(),
                    swaps: entry
                        .swaps
                        .iter()
                        .map(|swap| {
                            Ok(SwapForm {
                                id: swap.id.0,
                                before: swap
                                    .before
                                    .as_ref()
                                    .map(|n| self.node_form(n, &numbers))
                                    .transpose()?,
                                after: swap
                                    .after
                                    .as_ref()
                                    .map(|n| self.node_form(n, &numbers))
                                    .transpose()?,
                            })
                        })
                        .collect::<Result<Vec<_>, serde_json::Error>>()?,
                    pins: entry
                        .pins
                        .iter()
                        .filter_map(|pin| numbers.get(pin.0 as usize).copied().flatten())
                        .collect(),
                })
            })
            .collect::<Result<Vec<_>, serde_json::Error>>()
            .map_err(fail)?;
        let moved = nodes
            .iter()
            .chain(entries.iter().flat_map(|entry| {
                entry
                    .swaps
                    .iter()
                    .flat_map(|swap| swap.before.iter().chain(&swap.after))
            }))
            .filter_map(|node| node.settings.as_deref())
            .chain(records.iter().map(|record| &*record.settings))
            .any(|settings| holds_moved(settings.get()));
        let renamed = nodes
            .iter()
            .chain(entries.iter().flat_map(|entry| {
                entry
                    .swaps
                    .iter()
                    .flat_map(|swap| swap.before.iter().chain(&swap.after))
            }))
            .filter_map(|node| node.parameters.as_deref())
            .chain(
                records
                    .iter()
                    .filter_map(|record| record.parameters.as_deref()),
            )
            .any(|parameters| holds_new_names(parameters.get()));
        let refused = kept
            .iter()
            .any(|record| matches!(record.end, End::Refused(_)));
        Form {
            version: Some(if moved || renamed || refused {
                wire::RELEASE_0_9
            } else {
                wire::WORKSPACE
            }),
            deduxit: Some(env!("CARGO_PKG_VERSION").to_owned()),
            next: self.next,
            values,
            nodes,
            records,
            log: LogForm {
                at: self.at,
                entries,
            },
        }
        .serialize(serializer)
    }
}

impl crate::sealed::Readable for Workspace {}

/// A workspace's form read and not built yet, for a reader that builds it
/// over a registry of its own ([`Workspace::read_in`]).
struct Unbuilt(Form);

impl crate::sealed::Readable for Unbuilt {}

impl wire::Readable for Unbuilt {
    const FORM: &'static str = "workspace";

    /// Reads the form alone.
    fn read<'de, D: Deserializer<'de>>(deserializer: D, _: &Limits) -> Result<Self, D::Error> {
        Form::deserialize(deserializer).map(Self)
    }
}

impl wire::Readable for Workspace {
    const FORM: &'static str = "workspace";

    /// Reads a workspace within `limits`: every value by its kind's
    /// reader, the bounds of `limits.workspace`, and each record of an
    /// instant operation and each instant check made again.
    fn read<'de, D: Deserializer<'de>>(deserializer: D, limits: &Limits) -> Result<Self, D::Error> {
        let form = Form::deserialize(deserializer)?;
        built(form, Registry::all(), limits, Trust::Claim).map_err(wire::fail)
    }
}

impl<'de> Deserialize<'de> for Workspace {
    /// Reads a workspace within the default limits.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        <Self as wire::Readable>::read(deserializer, &Limits::default())
    }
}

/// Returns the error of a document whose numbers do not fit.
fn malformed(message: &str) -> Error {
    Error::Json {
        form: "workspace",
        message: message.to_owned(),
    }
}

/// Refuses a count past a bound.
fn bounded(what: Held, count: usize, bound: Option<u64>) -> Result<(), Error> {
    match super::past(count, bound) {
        Some(limit) => Err(super::refused(what, count, limit)),
        None => Ok(()),
    }
}

/// How far a document's records are believed.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Trust {
    /// A document from elsewhere: each instant run and check is made again,
    /// and a search's check is `recorded`.
    Claim,
    /// A document this program wrote and kept itself: its records stand as
    /// written.
    Own,
}

impl Workspace {
    /// Reads a document this program wrote and kept itself, such as a
    /// page's between two calls, trusting its records: the numbers, the
    /// order, the log and the bounds are checked and every value is read
    /// by its kind's reader, as [`wire::upgrade`] does, but the runs and
    /// the checks stand as written (another build's records are still
    /// another build's).
    ///
    /// # Security
    ///
    /// A record read here answers a check's own runs, so a document that
    /// claims a check held makes it hold. A document from elsewhere, a
    /// link's, a file's or another program's, goes through
    /// [`wire::upgrade`], which makes each instant run again and reads a
    /// search's check as `recorded`.
    ///
    /// # Errors
    ///
    /// A document that is no workspace's, and what [`wire::upgrade`]
    /// refuses but the runs.
    pub fn read_trusted(document: &str, limits: &Limits) -> Result<Self, Error> {
        Self::read_trusted_in(document, Registry::all(), limits)
    }

    /// [`read_trusted`](Self::read_trusted) for a workspace whose recipes
    /// run `registry`'s operations: a recipe of an operation it lacks is
    /// refused.
    ///
    /// # Errors
    ///
    /// Those of [`read_trusted`](Self::read_trusted), and
    /// [`Error::UnknownName`] for an operation or a kind `registry` lacks.
    pub fn read_trusted_in(
        document: &str,
        registry: &Registry,
        limits: &Limits,
    ) -> Result<Self, Error> {
        let form: Form = serde_json::from_str(document).map_err(|error| Error::Json {
            form: "workspace",
            message: error.to_string(),
        })?;
        built(form, registry, limits, Trust::Own)
    }

    /// Reads a workspace's document from elsewhere, a link's or a file's,
    /// as [`wire::read`] reads it (a claim: each instant run is made
    /// again), for a workspace whose recipes run `registry`'s operations.
    ///
    /// # Errors
    ///
    /// Those of [`wire::read`], and [`Error::UnknownName`] for an
    /// operation or a kind `registry` lacks.
    pub fn read_in(document: &str, registry: &Registry, limits: &Limits) -> Result<Self, Error> {
        let Unbuilt(form) = wire::read(document, limits)?;
        built(form, registry, limits, Trust::Claim)
    }

    /// [`read_trusted`](Self::read_trusted), under its earlier name.
    ///
    /// # Errors
    ///
    /// Those of [`read_trusted`](Self::read_trusted).
    #[deprecated(
        since = "0.9.0",
        note = "named `read_trusted`, which says that it trusts the document's records"
    )]
    pub fn read_own(document: &str, limits: &Limits) -> Result<Self, Error> {
        Self::read_trusted(document, limits)
    }
}

/// Builds a workspace from its form.
fn built(
    mut form: Form,
    registry: &Registry,
    limits: &Limits,
    trust: Trust,
) -> Result<Workspace, Error> {
    if form.version.unwrap_or(wire::BASE) < wire::RELEASE_0_9 {
        upgrade(&mut form, registry)?;
    }
    let bounds = &limits.workspace;
    bounded(Held::Nodes, form.nodes.len(), bounds.nodes)?;
    bounded(Held::Records, form.records.len(), bounds.records)?;
    bounded(Held::Log, form.log.entries.len(), bounds.log)?;
    let bytes: usize = form.values.iter().map(|v| v.value.get().len()).sum();
    bounded(Held::Bytes, bytes, bounds.bytes)?;
    let foreign = form.deduxit.as_deref() != Some(env!("CARGO_PKG_VERSION"));
    let mut workspace = Workspace::in_registry(registry.clone());
    let unbounded = Limits {
        workspace: crate::limits::WorkspaceLimits::UNBOUNDED,
        ..*limits
    };
    // The values, each read by its kind's reader; equal ones become one.
    let mut values = Vec::with_capacity(form.values.len());
    for value in &form.values {
        let (_, kind) = registry.kind(&value.kind)?;
        let text = value.value.get();
        registry.read(kind.name, text, limits)?;
        values.push(workspace.intern(kind, text, &unbounded)?);
    }
    let value = |index: u32| -> Result<ValueId, Error> {
        values
            .get(index as usize)
            .copied()
            .ok_or_else(|| malformed("a value's number is past the values"))
    };
    // The records, their keys read against the operations.
    let mut records = Vec::with_capacity(form.records.len());
    for record in &form.records {
        let (_, operation) = registry.operation(&record.operation)?;
        let inputs = record
            .inputs
            .iter()
            .map(|&i| value(i))
            .collect::<Result<Vec<_>, _>>()?;
        if inputs.len() != operation.from.len() {
            return Err(malformed(
                "a record has another number of inputs than its operation",
            ));
        }
        let end = match &record.end {
            EndForm::Done => End::Done,
            EndForm::Limit { reason, setting } => {
                End::Limit(super::limit_named(reason, setting.as_deref()))
            }
            EndForm::Refused(error) => End::Refused(error.get().into()),
        };
        let output = record.output.map(value).transpose()?;
        if output.is_none() && !matches!(end, End::Refused(_)) {
            return Err(malformed("a record that was not refused has no output"));
        }
        records.push(Some(Record {
            key: Key {
                operation: operation.name,
                parameters: super::canonical(record.parameters.as_ref().map_or("", |p| p.get()))?,
                settings: super::canonical(record.settings.get())?,
                inputs,
            },
            end,
            output,
            check: record.check.clone(),
            foreign: foreign || record.foreign,
            trusted: trust == Trust::Own && !(foreign || record.foreign),
            made: 0,
        }));
    }
    workspace.records = records;
    let record = |index: u32| -> Result<RecordId, Error> {
        if (index as usize) < form.records.len() {
            Ok(RecordId(index))
        } else {
            Err(malformed("a record's number is past the records"))
        }
    };
    // A node of the log is checked against the nodes of its own time when
    // the log is replayed, below; here only its inputs' numbers.
    let node = |form: &NodeForm, alive: Option<&[NodeId]>| -> Result<Node, Error> {
        let id = NodeId(form.id);
        let body = match &form.operation {
            None => Body::Given(value(
                form.value
                    .ok_or_else(|| malformed("a given node has no value"))?,
            )?),
            Some(name) => {
                let (_, operation) = registry.operation(name)?;
                let from: Vec<NodeId> = form.from.iter().map(|&i| NodeId(i)).collect();
                if from.len() != operation.from.len()
                    || from.iter().any(|input| {
                        *input >= id
                            || alive.is_some_and(|alive| alive.binary_search(input).is_err())
                    })
                {
                    return Err(malformed("a recipe names a node that is not before it"));
                }
                let recipe = Recipe {
                    operation,
                    from,
                    parameters: super::canonical(form.parameters.as_ref().map_or("", |p| p.get()))?,
                    settings: super::canonical(form.settings.as_ref().map_or("{}", |s| s.get()))?,
                };
                match (operation.class, form.value, &form.started) {
                    (Class::Derived, None, None) => Body::Derived {
                        recipe,
                        record: form.record.map(record).transpose()?,
                    },
                    (Class::Work, Some(v), Some(started)) => Body::Work {
                        recipe,
                        value: value(v)?,
                        started: started
                            .iter()
                            .map(|&i| value(i))
                            .collect::<Result<_, _>>()?,
                    },
                    (Class::Copy, Some(v), None) => Body::Copy {
                        recipe,
                        value: value(v)?,
                    },
                    _ => return Err(malformed("a node's keys do not fit its operation")),
                }
            }
        };
        Ok(Node { id, body })
    };
    // The nodes alive, in order, each made from nodes before it.
    let mut alive: Vec<NodeId> = Vec::with_capacity(form.nodes.len());
    for found in &form.nodes {
        let id = NodeId(found.id);
        if alive.last().is_some_and(|&last| last >= id) || found.id >= form.next {
            return Err(malformed(
                "the nodes are not in order, or a number is past `next`",
            ));
        }
        let built = node(found, Some(&alive))?;
        workspace.nodes.push(built);
        alive.push(id);
    }
    fits(&workspace, limits)?;
    workspace.next = form.next;
    // The log: its nodes are read whole; a removed node's inputs need not
    // stand any more.
    if form.log.at > form.log.entries.len() {
        return Err(malformed("the log applies more entries than it has"));
    }
    for entry in &form.log.entries {
        let mut swaps = Vec::with_capacity(entry.swaps.len());
        for swap in &entry.swaps {
            let before = swap.before.as_ref().map(|n| node(n, None)).transpose()?;
            let after = swap.after.as_ref().map(|n| node(n, None)).transpose()?;
            if swap.id >= form.next
                || [&before, &after]
                    .into_iter()
                    .flatten()
                    .any(|n| n.id.0 != swap.id)
            {
                return Err(malformed(
                    "a change of the log names another node than its own, or one past `next`",
                ));
            }
            swaps.push(Swap {
                id: NodeId(swap.id),
                before,
                after,
            });
        }
        workspace.log.push(Entry {
            name: entry.name.as_str().into(),
            swaps,
            pins: entry
                .pins
                .iter()
                .map(|&p| record(p))
                .collect::<Result<_, _>>()?,
        });
    }
    workspace.at = form.log.at;
    replayed(&mut workspace, limits)?;
    workspace.reindex();
    if trust == Trust::Claim {
        verify(&mut workspace)?;
    }
    workspace.settle();
    Ok(workspace)
}

/// Checks the nodes alive: within the bound on nodes, and each recipe's
/// inputs alive, before it and of kinds its operation takes.
fn fits(workspace: &Workspace, limits: &Limits) -> Result<(), Error> {
    bounded(Held::Nodes, workspace.nodes.len(), limits.workspace.nodes)?;
    for found in &workspace.nodes {
        if let Some(recipe) = found.recipe() {
            for (input, kinds) in recipe.from.iter().zip(recipe.operation.from) {
                let input = workspace
                    .node(*input)
                    .filter(|input| input.id < found.id)
                    .ok_or_else(|| no_input(found.id))?;
                if !kinds.contains(&workspace.kind_of(input)) {
                    return Err(no_input(found.id));
                }
            }
        }
    }
    Ok(())
}

/// Returns a node as the log compares it: without the record it shows,
/// which runs change, and without a session's state, which its steps
/// change; the log holds neither.
fn placed(node: Option<&Node>) -> Option<Node> {
    node.cloned().map(|mut node| {
        match &mut node.body {
            Body::Derived { record, .. } => *record = None,
            Body::Work { value, .. } => *value = ValueId(u32::MAX),
            Body::Given(_) | Body::Copy { .. } => {}
        }
        node
    })
}

/// Puts one change of the log, `to` in place of `from`, after checking that
/// `from` is what stands there now.
fn swapped(
    workspace: &mut Workspace,
    id: NodeId,
    from: Option<&Node>,
    to: Option<Node>,
) -> Result<(), Error> {
    if placed(workspace.node(id)) != placed(from) {
        return Err(malformed(
            "the log does not lead to the nodes it stands beside",
        ));
    }
    workspace.put(id, to);
    Ok(())
}

/// Replays the log from the nodes alive: every edit taken back to the
/// first, brought back to the last and taken back again to where the
/// document stands, each change checked against the node it replaces and
/// each state with [`fits`]. Undo and redo then reach no other states.
fn replayed(workspace: &mut Workspace, limits: &Limits) -> Result<(), Error> {
    let log = std::mem::take(&mut workspace.log);
    // The log's nodes hold no record shown; the nodes as read come back.
    let alive = workspace.nodes.clone();
    let back = |workspace: &mut Workspace, entry: &Entry| -> Result<(), Error> {
        for swap in entry.swaps.iter().rev() {
            swapped(workspace, swap.id, swap.after.as_ref(), swap.before.clone())?;
        }
        fits(workspace, limits)
    };
    let forth = |workspace: &mut Workspace, entry: &Entry| -> Result<(), Error> {
        for swap in &entry.swaps {
            swapped(workspace, swap.id, swap.before.as_ref(), swap.after.clone())?;
        }
        fits(workspace, limits)
    };
    let done = (|| {
        for entry in log[..workspace.at].iter().rev() {
            back(workspace, entry)?;
        }
        for entry in &log {
            forth(workspace, entry)?;
        }
        for entry in log[workspace.at..].iter().rev() {
            back(workspace, entry)?;
        }
        Ok(())
    })();
    workspace.log = log;
    workspace.nodes = alive;
    done
}

/// Returns the error of a recipe whose input is of a kind it does not take.
fn no_input(node: NodeId) -> Error {
    Error::NotApplicable {
        operation: "read".into(),
        reason: format!("node {node} is made from a node of a kind its operation does not take"),
    }
}

/// Makes each record of an instant operation again and drops one whose
/// output differs, makes each instant check again, and reads a check that
/// needs a search as `recorded`: a document from elsewhere is a claim.
fn verify(workspace: &mut Workspace) -> Result<(), Error> {
    let registry = workspace.registry.clone();
    for at in 0..workspace.records.len() {
        let Some(record) = &workspace.records[at] else {
            continue;
        };
        let foreign = record.foreign;
        let (suite, operation) = registry.operation(record.key.operation)?;
        let texts: Vec<String> = record
            .key
            .inputs
            .iter()
            .map(|&v| workspace.text(v).to_owned())
            .collect();
        let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
        let settings = super::settings_of(&record.key.settings)?;
        let output = record.output.map(|v| workspace.text(v).to_owned());
        let mut keep = true;
        if operation.cost == Cost::Instant && !foreign {
            let made = registry.run(
                operation.name,
                &texts,
                &record.key.parameters,
                &settings,
                |_| false,
            );
            keep = match (&made, &output) {
                (Ok(made), Some(output)) => made.value == *output,
                (Err(_), None) => true,
                _ => false,
            };
        }
        let check = match (&record.check, &output) {
            (Some(stored), Some(output)) if keep => Some(match operation.promise.check {
                Some(Cost::Instant) => {
                    let call =
                        protocol::Call::new(operation, &texts, &record.key.parameters, &settings);
                    let mut ask = |name: &str, inputs: &[&str], parameters: &str| {
                        registry
                            .run(name, inputs, parameters, &settings, |_| false)
                            .map(|p| p.value)
                    };
                    suite.check(&call, output, &mut ask, &mut |_| false)?
                }
                // A held check is a claim until made again; a failed one
                // keeps what follows from it held back.
                Some(Cost::Search) => Check {
                    status: if stored.status == Status::Held {
                        Status::Recorded
                    } else {
                        stored.status
                    },
                    ..stored.clone()
                },
                _ => stored.clone(),
            }),
            _ => None,
        };
        if keep {
            let made_again = operation.cost == Cost::Instant && !foreign;
            if let Some(Some(record)) = workspace.records.get_mut(at) {
                record.check = check;
                record.trusted = made_again;
            }
        } else {
            workspace.records[at] = None;
            for node in &mut workspace.nodes {
                if let Body::Derived { record, .. } = &mut node.body
                    && *record == Some(RecordId(u32::try_from(at).unwrap_or(u32::MAX)))
                {
                    *record = None;
                }
            }
        }
    }
    workspace.reindex();
    Ok(())
}

impl Serialize for super::State {
    /// Writes the state as a front end reads it: `{"state": "given"}`,
    /// `current` or `not_run`, and for one out of date `{"state":
    /// "out_of_date", "cause", "node"}` as its [`Cause`](super::Cause)
    /// writes them.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(None)?;
        match self {
            Self::Given => map.serialize_entry("state", "given")?,
            Self::Current => map.serialize_entry("state", "current")?,
            Self::NotRun => map.serialize_entry("state", "not_run")?,
            Self::OutOfDate(cause) => {
                map.serialize_entry("state", "out_of_date")?;
                let (name, node) = cause.parts();
                map.serialize_entry("cause", name)?;
                map.serialize_entry("node", &node)?;
            }
        }
        map.end()
    }
}

impl super::Cause {
    /// Returns the cause's name and the input it names, where it names
    /// one.
    const fn parts(self) -> (&'static str, Option<NodeId>) {
        match self {
            Self::Input(node) => ("input", Some(node)),
            Self::Recipe => ("recipe", None),
            Self::Version => ("version", None),
            Self::Waits(node) => ("waits", Some(node)),
        }
    }
}

impl Serialize for super::Cause {
    /// Writes the cause as `{"cause", "node"}`: `input` or `waits` with the
    /// input's number, `recipe` or `version` with `null`.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let (name, node) = self.parts();
        let mut map = serializer.serialize_map(Some(2))?;
        map.serialize_entry("cause", name)?;
        map.serialize_entry("node", &node)?;
        map.end()
    }
}

impl Serialize for End {
    /// Writes how a run ended as a front end reads it: `{"end": "done"}`,
    /// `{"end": "limit", "reason", "setting"}` with the bound's names, or
    /// `{"end": "refused", "error"}` with the error's JSON as the
    /// library wrote it (`null` where it is no JSON).
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(None)?;
        match self {
            Self::Done => map.serialize_entry("end", "done")?,
            Self::Limit(limit) => {
                map.serialize_entry("end", "limit")?;
                map.serialize_entry("reason", limit.reason)?;
                map.serialize_entry("setting", &limit.setting)?;
            }
            Self::Refused(error) => {
                map.serialize_entry("end", "refused")?;
                map.serialize_entry("error", &RawValue::from_string(error.to_string()).ok())?;
            }
        }
        map.end()
    }
}

#[cfg(test)]
mod tests {
    /// A key of 0.8.0 is renamed by its start, and a key that only
    /// begins with the same letters keeps its name.
    #[test]
    fn a_key_of_0_8_0_takes_its_new_name() {
        let renamed = |key| super::renamed(key);
        assert_eq!(renamed("search").as_deref(), Some("linear.search"));
        assert_eq!(renamed("cut.steps").as_deref(), Some("linear.cut.steps"));
        assert_eq!(renamed("styles.svg").as_deref(), Some("export.svg"));
        assert_eq!(renamed("interactive").as_deref(), Some("session"));
        assert_eq!(renamed("limits.work"), None);
        assert_eq!(renamed("inputs"), None);
    }
}
