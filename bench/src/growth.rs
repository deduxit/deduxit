// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

use anyhow::{Result, bail};
use std::collections::HashMap;
use std::path::Path;

/// The verdict of a row for a size that was not run, since its series
/// ended at a smaller size. Such a row is no run: the summaries drop it.
pub const SKIPPED: &str = "skipped";

/// The columns of `run`'s rows that name a series: one shape of a family
/// under one configuration.
pub const ENGINE_SERIES: [&str; 5] = ["family", "index", "mode", "engine_requested", "jobs"];

/// The series of the growing sets that a run has ended, each with the
/// reason its larger sizes are skipped.
///
/// A skipped size is not run in that configuration. Every growing set is
/// a constructed family whose larger instance of a shape is no easier, and
/// a configuration that refuses a shape refuses it at every size.
#[derive(Debug, Default)]
pub struct Ended(HashMap<String, String>);

impl Ended {
    /// Returns the series that the family rows of a CSV file ended, read
    /// by the columns' names, so a resumed run skips what the first run
    /// would have. None for a file that does not exist yet.
    pub fn read(path: &Path, series: &[&str]) -> Result<Self> {
        let Ok(text) = std::fs::read_to_string(path) else {
            return Ok(Self::default());
        };
        let mut lines = text.lines();
        let columns: Vec<&str> = lines.next().unwrap_or("").split(',').collect();
        let at = |name: &str| columns.iter().position(|c| *c == name);
        let (
            Some(key),
            Some(source),
            Some(size),
            Some(verdict),
            Some(reason),
            Some(time),
            Some(timeout),
        ) = (
            series
                .iter()
                .map(|name| at(name))
                .collect::<Option<Vec<usize>>>(),
            at("source"),
            at("size"),
            at("verdict"),
            at("reason"),
            at("time_ms"),
            at("timeout_s"),
        )
        else {
            bail!("{} is not a CSV file of `run`", path.display());
        };
        // A row's time in the clock its limit counted (`run::measured_ms`).
        let (cpu, clock) = (at("cpu_ms"), at("limit_clock"));
        let mut ended = Self::default();
        for line in lines {
            let fields: Vec<&str> = line.split(',').collect();
            let field = |i: usize| fields.get(i).copied().unwrap_or("");
            let optional = |i: Option<usize>| i.map_or("", field);
            let time = crate::run::measured_ms(optional(clock), field(time), optional(cpu));
            if field(source) != "family" {
                continue;
            }
            let values: Vec<&str> = key.iter().map(|&i| field(i)).collect();
            ended.record(
                &values,
                field(size),
                field(verdict),
                field(reason),
                time,
                field(timeout).parse().unwrap_or(f64::INFINITY),
            );
        }
        Ok(ended)
    }

    /// Returns the series that the rows of a CSV file of `run --tools`
    /// ended, each named by `tool_series`, so a resumed run skips what the
    /// first run would have. None for a file that does not exist yet.
    pub fn read_tools(path: &Path) -> Result<Self> {
        let Ok(text) = std::fs::read_to_string(path) else {
            return Ok(Self::default());
        };
        let mut lines = text.lines();
        let columns: Vec<&str> = lines.next().unwrap_or("").split(',').collect();
        let at = |name: &str| columns.iter().position(|c| *c == name);
        let mut ended = Self::default();
        for line in lines {
            let fields: Vec<&str> = line.split(',').collect();
            let get = |name: &str| at(name).and_then(|i| fields.get(i)).copied().unwrap_or("");
            let Some((series, size)) = crate::problems::series_of(
                get("source"),
                get("family"),
                get("problem"),
                get("index").parse().ok(),
                get("size").parse().ok(),
            ) else {
                continue;
            };
            ended.record_tool(
                &tool_series(&series, get("mode"), get("tool")),
                get("source"),
                &size.to_string(),
                get("verdict"),
                get("reason"),
                crate::run::measured_ms(get("limit_clock"), get("time_ms"), get("cpu_ms")),
                get("timeout_s").parse().unwrap_or(f64::INFINITY),
            );
        }
        Ok(ended)
    }

    /// Ends a tool's series if its run ended it, as `record` does, but for
    /// a library's series a refusal: a tool refuses a library's problem for
    /// what that problem holds, so its other sizes still run.
    #[expect(clippy::too_many_arguments, reason = "the columns of one row")]
    pub fn record_tool(
        &mut self,
        series: &[&str],
        source: &str,
        size: &str,
        verdict: &str,
        reason: &str,
        time_ms: f64,
        timeout_s: f64,
    ) {
        if verdict == "refused" && source != "family" {
            return;
        }
        self.record(series, size, verdict, reason, time_ms, timeout_s);
    }

    /// Returns the reason for the skipped rows of a series that a run
    /// ended: the size the series was refused at, or went past its limit
    /// at. `None` while the series goes on.
    pub fn skipped(&self, series: &[&str]) -> Option<String> {
        self.0.get(&series.join(",")).cloned()
    }

    /// Ends the series if the run ended it. The first run that ends a
    /// series names the reason.
    ///
    /// A run ends its series when it is refused (the engine or tool does
    /// not take the shape at any size), or not decided within its time
    /// limit: decided late, or ended at the time limit or the memory bound,
    /// killed or crashed.
    /// A run that ended at a bound of the search's own (copies, recursion,
    /// witness depth) ends nothing. Such a run is fast, and a family whose
    /// unprovable shape is searched to a bound ends there at every size.
    pub fn record(
        &mut self,
        series: &[&str],
        size: &str,
        verdict: &str,
        reason: &str,
        time_ms: f64,
        timeout_s: f64,
    ) {
        if verdict == SKIPPED {
            return;
        }
        let limited = matches!(
            reason,
            "timeout" | "killed" | "killed while loading" | "memory_limit" | "out_of_memory"
        ) || reason.starts_with("crash");
        let late = time_ms >= timeout_s * 1000.0;
        let reason = if verdict == "refused" {
            format!("refused at size {size}")
        } else if (verdict == "unknown" && limited) || late {
            format!("past the limit at size {size}")
        } else {
            return;
        };
        self.0.entry(series.join(",")).or_insert(reason);
    }
}

/// Returns the key of a tool's series in `Ended`: the problem's series
/// (`problems::series_of`), the mode or logic, and the tool.
pub fn tool_series<'a>(series: &'a str, mode: &'a str, tool: &'a str) -> [&'a str; 3] {
    [series, mode, tool]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A refusal, a run at the time limit and a late verdict end their
    /// series at their size, and a skipped row does not move that size; a
    /// run at a bound of the search's own ends nothing.
    #[test]
    fn what_ends_a_series() {
        let mut ended = Ended::default();
        for (series, verdict, reason, time) in [
            ("refused", "refused", "fragment", 0.0),
            ("timeout", "unknown", "timeout", 60_000.0),
            ("late", "unprovable", "", 60_200.0),
            ("bound", "unknown", "copy_bound", 10.0),
            ("decided", "proved", "", 5.0),
        ] {
            ended.record(&[series], "8", verdict, reason, time, 60.0);
        }
        ended.record(&["timeout"], "16", SKIPPED, "", 0.0, 60.0);
        assert_eq!(
            ended.skipped(&["refused"]).as_deref(),
            Some("refused at size 8")
        );
        for series in ["timeout", "late"] {
            assert_eq!(
                ended.skipped(&[series]).as_deref(),
                Some("past the limit at size 8")
            );
        }
        assert!(ended.skipped(&["bound"]).is_none() && ended.skipped(&["decided"]).is_none());
    }
}
