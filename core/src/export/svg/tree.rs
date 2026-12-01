// deduxit © Fabian Lukas Grubmüller 2026
// Licensed under the EUPL

//! Derivations as proof trees, with the root at the bottom. The premises
//! of an inference stand side by side, their conclusions centred over its
//! conclusion, under an inference line that spans both, with the rule's
//! name to its right. Every row is one line height above the row below it.
//!
//! The layout takes two passes over the tree, each with a stack of its
//! own: first the width of every subtree, each premise before its
//! conclusion, then every position, each conclusion before its premises.

use super::font::{AXIS, DEPTH, HEIGHT};
use super::{
    Escaping, NOTATION, PLAIN, Run, Style, backdrop, escaped, head, label, lay, run, run_into, text,
};
use crate::Error;
use crate::export::Drawn;
use crate::export::notation::{Step, flush, walk};
use crate::linear::proofs::fmt;
use crate::view::{InfId, OpenGoal, RUN};
use std::borrow::Cow;
use std::fmt::Write;

/// Where an inference and the subtree above it go, within the box that
/// holds the subtree and its rule names. A conclusion is laid out again
/// when it is written, so that the layout holds a few numbers per
/// inference and no text.
#[derive(Clone, Copy, Debug, Default)]
struct Place {
    /// The left end of the box, relative to the left end of the box of the
    /// inference below; 0 for the root.
    offset: i64,
    /// The width of the box.
    width: i64,
    /// The width of the conclusion.
    conclusion: i64,
    /// The left end of the conclusion within the box.
    left: i64,
    /// The ends of the inference line within the box, or none for an
    /// open goal drawn without one.
    bar: Option<(i64, i64)>,
}

/// Writes a derivation as an SVG document of its proof tree into `out`,
/// titled with its conclusion in plain text. A `judgement` stands on a
/// row of its own under the conclusion. Asks `stop` after laying out each
/// inference, and again after writing its elements.
pub(super) fn draw<T: Drawn>(
    derivation: &T,
    style: &Style,
    judgement: Option<&str>,
    out: &mut impl Write,
    mut stop: impl FnMut() -> bool,
) -> Result<(), Error> {
    let font = &style.font;
    let line_height = i64::from(style.line_height);
    let label_size = i64::from(style.label_size);
    let (gap, label_gap) = (i64::from(style.premise_gap), i64::from(style.label_gap));
    let (margin, stroke) = (i64::from(style.margin), i64::from(style.stroke_width));
    // An inference line lies halfway between the lowest reach of the
    // premises' text and the highest reach of the conclusion's; a rule's
    // name has its math axis on the line; the dots over an open goal stand
    // where its premises would.
    let rise = (line_height + HEIGHT - DEPTH) / 2;
    let dots = run("⋮", 1000, font);
    let dots_rise = line_height - DEPTH;
    // Every rule's label laid out ahead, an open goal's being its mark
    // under `OpenGoal::Mark`; then every rule's label for a run of it.
    let rules = derivation.rules();
    let runs = (0..rules).map(|rule| {
        derivation
            .markup(rule, &style.labels)
            .map(|m| format!("{m}{RUN}"))
    });
    let labels: Vec<Option<Run>> = (0..rules)
        .map(|rule| match &style.open {
            OpenGoal::Mark(mark) if derivation.open() == Some(rule) => Some(mark.clone()),
            OpenGoal::Dots | OpenGoal::Bare | OpenGoal::Mark(_) | OpenGoal::Dashed => {
                derivation.markup(rule, &style.labels).map(Cow::into_owned)
            }
        })
        .chain(runs)
        .map(|markup| markup.map(|m| run(&label(&m), label_size, font)))
        .collect();
    let empty = Run::default();
    let label_of = |id: InfId| {
        let run = if derivation.times(id) > 1 { rules } else { 0 };
        labels[derivation.rule(id) + run].as_ref().unwrap_or(&empty)
    };
    let bare = matches!(style.open, OpenGoal::Bare);
    let dotted = matches!(style.open, OpenGoal::Dots);
    let marks = style.ids;
    // A conclusion's width alone, which keeps no text; its pieces are laid
    // out again where it is written.
    let conclusion_width = |sequent: &mut String, id| {
        sequent.clear();
        derivation.sequent(sequent, &NOTATION, id, false, marks);
        lay(sequent, 1000, font, |_| {})
    };

    // From the leaves to the root: sizes, the premises' offsets, and the
    // highest point of the drawing relative to the root's baseline.
    let mut places = vec![Place::default(); derivation.len()];
    let mut top = -HEIGHT;
    let mut sequent = String::new();
    walk(derivation, |step| {
        let Step::Exit(id, depth) = step else {
            return Ok::<_, Error>(());
        };
        if stop() {
            return Err(Error::Refused(crate::limits::Refusal::stopped(
                crate::limits::Phase::Write,
            )));
        }
        let width = conclusion_width(&mut sequent, id);
        let baseline = -(depth as i64) * line_height;
        top = top.min(baseline - HEIGHT);
        let alone = derivation.is_bare(id);
        if alone || (derivation.is_open(id) && (bare || dotted)) {
            let dotted = dotted && !alone;
            if dotted {
                top = top.min(baseline - dots_rise - HEIGHT);
            }
            let reach = if dotted { dots.width } else { 0 };
            places[id.index()] = Place {
                width: width.max(reach),
                conclusion: width,
                left: (reach - width).max(0) / 2,
                ..Place::default()
            };
            return Ok(());
        }
        let label = label_of(id);
        top = top.min(baseline - rise - stroke / 2);
        if !label.pieces.is_empty() {
            top = top.min(baseline - rise + (AXIS - HEIGHT) * label_size / 1000);
        }

        // The premises side by side from 0, and the span of their
        // conclusions.
        let (mut x, mut span) = (0, None);
        for &p in derivation.premises(id) {
            let place = &mut places[p.index()];
            place.offset = x;
            let (start, end) = (x + place.left, x + place.left + place.conclusion);
            span = Some(span.map_or((start, end), |(s, _)| (s, end)));
            x += place.width + gap;
        }
        let row = (x - gap).max(0);
        let (left, bar) = match span {
            Some((start, end)) => {
                let left = start.midpoint(end) - width / 2;
                (left, (start.min(left), end.max(left + width)))
            }
            None => (0, (0, width)),
        };
        let shift = -left.min(0);
        for &p in derivation.premises(id) {
            places[p.index()].offset += shift;
        }
        let named = if label.pieces.is_empty() {
            0
        } else {
            label_gap + label.width
        };
        let right = row.max(bar.1 + named);
        places[id.index()] = Place {
            offset: 0,
            width: right + shift,
            conclusion: width,
            left: left + shift,
            bar: Some((bar.0 + shift, bar.1 + shift)),
        };
        Ok(())
    })?;

    // The judgement, centred under the conclusion, the tree moved right
    // where the judgement reaches past its left end.
    let root_place = places[derivation.root().index()];
    let below = judgement.map(|j| run(j, 1000, font));
    let (shift, reach) = match &below {
        Some(line) => {
            let left = root_place.left + root_place.conclusion / 2 - line.width / 2;
            (-left.min(0), left.max(0) + line.width)
        }
        None => (0, 0),
    };

    // From the root to the leaves: every box at its place.
    let mut xs = vec![0; places.len()];
    xs[derivation.root().index()] = margin + shift;
    walk(derivation, |step| {
        if let Step::Enter(id, _) = step {
            for &p in derivation.premises(id) {
                xs[p.index()] = xs[id.index()] + places[p.index()].offset;
            }
        }
        Ok::<_, Error>(())
    })?;
    let y = |depth: usize| margin - top - depth as i64 * line_height;

    let root = derivation.root();
    let mut title = String::new();
    derivation.sequent(&mut title, &PLAIN, root, false, false);
    let rows = if below.is_some() { line_height } else { 0 };
    let width = (places[root.index()].width + shift).max(reach) + 2 * margin;
    let size = (width, DEPTH - top + rows + 2 * margin);
    head(out, style, &title, size)?;
    if style.description {
        // In the title's notation, so that a screen reader hears one
        // spelling of each formula: `A⊥`, never the text tree's `~A`.
        out.write_str("<desc>")?;
        let mut line = String::new();
        fmt::write_steps(derivation, &mut Escaping(out), &mut stop, |out, id| {
            line.clear();
            derivation.sequent(&mut line, &PLAIN, id, false, false);
            out.write_str(&line)
        })?;
        out.write_str("</desc>\n")?;
    }
    backdrop(out, style, size)?;

    // The lines, then the texts, each in the order of the walk.
    writeln!(
        out,
        "<g fill=\"none\" stroke=\"{}\" stroke-width=\"{stroke}\">",
        escaped(&style.line)
    )?;
    let mut buffer = String::new();
    let dashed = matches!(style.open, OpenGoal::Dashed);
    walk(derivation, |step| {
        let Step::Enter(id, depth) = step else {
            return Ok(());
        };
        let (place, x) = (&places[id.index()], xs[id.index()]);
        if let Some((start, end)) = place.bar {
            let y = y(depth) - rise;
            write!(buffer, r#"<path d="M{} {y}H{}""#, x + start, x + end)?;
            if dashed && derivation.is_open(id) {
                write!(buffer, r#" stroke-dasharray="{0} {0}""#, 3 * stroke)?;
            }
            buffer.push_str("/>\n");
        }
        flush(out, &mut buffer, &mut stop)
    })?;
    out.write_str("</g>\n")?;
    let size = format!(r#" font-size="{label_size}""#);
    let mut positions = Vec::new();
    let mut line = Run::default();
    walk(derivation, |step| {
        let Step::Enter(id, depth) = step else {
            return Ok(());
        };
        let (place, x, y) = (&places[id.index()], xs[id.index()], y(depth));
        let attributes = format!(r#" id="i{}""#, id.get());
        let ids = marks.then(|| {
            positions = derivation.positions(id);
            (id.get(), positions.as_slice())
        });
        sequent.clear();
        derivation.sequent(&mut sequent, &NOTATION, id, false, marks);
        run_into(&mut line, &sequent, 1000, font);
        text(&mut buffer, x + place.left, y, &line, &attributes, ids);
        match place.bar {
            None if dotted && derivation.is_open(id) => {
                let dots_x = x + (place.width - dots.width) / 2;
                text(&mut buffer, dots_x, y - dots_rise, &dots, "", None);
            }
            None => {}
            Some((_, end)) => {
                let label = label_of(id);
                if !label.pieces.is_empty() {
                    let baseline = y - rise + AXIS * label_size / 1000;
                    text(
                        &mut buffer,
                        x + end + label_gap,
                        baseline,
                        label,
                        &size,
                        None,
                    );
                }
            }
        }
        flush(out, &mut buffer, &mut stop)
    })?;
    if let Some(line) = &below {
        let x = margin + shift + root_place.left + root_place.conclusion / 2 - line.width / 2;
        text(
            &mut buffer,
            x,
            y(0) + line_height,
            line,
            r#" id="term""#,
            None,
        );
        flush(out, &mut buffer, &mut stop)?;
    }
    out.write_str("</svg>")?;
    Ok(())
}
