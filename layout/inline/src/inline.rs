//! Inline formatting context.
use crate::*;
use std::collections::HashMap;
use wega_dom::NodeKey;
pub use wega_layout_text::{FloatArea, InlineFloat, InlineLayout, StaticPoint, normal_line_height};

pub fn layout_inline_formatting_context(
    children: &mut [LayoutBox],
    avail_w: f64,
    style: &ComputedStyle,
    area: &FloatArea<'_>,
) -> InlineLayout {
    wega_layout_text::shape_inline_beside_floats(
        children,
        avail_w,
        style.text_align,
        Some(style),
        Some(area),
    )
}

// ---------------------------------------------------------------------------
// FLEXBOX ENGINE
// ---------------------------------------------------------------------------

/// Where the text and the boxes of each node are, so that an inline box need not search every
/// line of its block.
struct Index<'a> {
    lines: &'a [LineBox],
    /// Line and position in the line of each node's text runs.
    runs: HashMap<NodeKey, Vec<(usize, usize)>>,
    boxes: HashMap<u64, Rect>,
}

impl<'a> Index<'a> {
    fn new(lines: &'a [LineBox]) -> Self {
        let mut runs: HashMap<_, Vec<_>> = HashMap::new();
        let mut boxes = HashMap::new();
        for (at, line) in lines.iter().enumerate() {
            for (position, run) in line.text_runs.iter().enumerate() {
                if let Some(key) = run.node {
                    runs.entry(key).or_default().push((at, position));
                }
            }
            for inline_box in &line.inline_boxes {
                boxes.entry(inline_box.id).or_insert(inline_box.rect);
            }
        }
        Self { lines, runs, boxes }
    }

    /// The parts of an inline box, one for each line that has text of it.
    fn fragments(&self, b: &LayoutBox) -> Vec<Rect> {
        fn collect(index: &Index, b: &LayoutBox, out: &mut Vec<(usize, usize)>) {
            out.extend(
                b.node
                    .and_then(|key| index.runs.get(&key))
                    .into_iter()
                    .flatten(),
            );
            for child in &b.children {
                collect(index, child, out);
            }
        }
        let mut runs = Vec::new();
        collect(self, b, &mut runs);
        runs.sort_unstable();
        runs.chunk_by(|a, b| a.0 == b.0)
            .map(|runs| {
                let runs = runs
                    .iter()
                    .map(|(line, at)| &self.lines[*line].text_runs[*at]);
                line_fragment(runs, b.node)
            })
            .collect()
    }
}

/// One rectangle around all `runs` of an inline box on a line, as high as the box's own text
/// if the line has any (a larger descendant does not enlarge it).
fn line_fragment<'a>(
    runs: impl Iterator<Item = &'a GlyphRun> + Clone,
    own: Option<NodeKey>,
) -> Rect {
    let vertical = runs
        .clone()
        .find(|r| r.node == own)
        .or_else(|| runs.clone().next());
    let (top, height) = vertical.map_or((0.0, 0.0), |r| {
        (r.rect.y + r.content_area.0, r.content_area.1)
    });
    let left = runs.clone().map(|r| r.rect.x).fold(f64::INFINITY, f64::min);
    let right = runs.map(|r| r.rect.right()).fold(left, f64::max);
    Rect {
        x: left,
        width: right - left,
        y: top,
        height,
    }
}

pub fn assign_inline_geometry(children: &mut [LayoutBox], lines: &[LineBox], x: f64, y: f64) {
    assign(children, &Index::new(lines), x, y);
}

fn assign(children: &mut [LayoutBox], index: &Index, x: f64, y: f64) {
    for child in children {
        if child.is_out_of_flow() || child.is_floating() {
            continue;
        }
        if child.is_atomic_inline() || child.form_state.is_some() || child.replaced_size().is_some()
        {
            if let Some(rect) = index.boxes.get(&child.inline_id()) {
                let target_x = x + rect.x + child.margin.left;
                let target_y = y + rect.y + child.margin.top;
                let dx = target_x - child.border_box.x;
                let dy = target_y - child.border_box.y;
                translate_tree(child, dx, dy);
                child.fragments = vec![child.border_box];
            }
        } else {
            let mut frags = index.fragments(child);
            for fragment in &mut frags {
                fragment.x += x;
                fragment.y += y;
            }
            if child.box_type == BoxType::Inline && !frags.is_empty() {
                let pad_l = child.padding.left + child.border.left;
                let pad_r = child.padding.right + child.border.right;
                let pad_t = child.padding.top + child.border.top;
                let pad_b = child.padding.bottom + child.border.bottom;
                let len = frags.len();
                for (idx, f) in frags.iter_mut().enumerate() {
                    f.y -= pad_t;
                    f.height += pad_t + pad_b;
                    if idx == 0 {
                        f.x -= pad_l;
                        f.width += pad_l;
                    }
                    if idx == len - 1 {
                        f.width += pad_r;
                    }
                }
            }
            child.fragments = frags;
            if let Some(first) = child.fragments.first().copied() {
                child.border_box = child.fragments.iter().fold(first, |a, b| {
                    let left = a.x.min(b.x);
                    let top = a.y.min(b.y);
                    Rect {
                        x: left,
                        y: top,
                        width: a.right().max(b.right()) - left,
                        height: a.bottom().max(b.bottom()) - top,
                    }
                });
            }
            assign(&mut child.children, index, x, y);
        }
    }
}
