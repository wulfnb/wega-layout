//! Positions and sizes of laid-out elements. Every expected number follows from the CSS
//! specifications; none is copied from the output.
//!
//! Boxes have fixed sizes. Where text matters it is made of bullets in the font of
//! `graphics/image/tests/fixtures`, whose advance widths are 574 (bullet) and 410 (space) of
//! 1024 units: 35.875 and 25.625 px at 64 px.
mod block;
mod flex;
mod floats;
mod grid;
mod inline;
mod positioned;
mod table;

use std::{cell::RefCell, rc::Rc, sync::Arc};
use wega_css_parser::StyleSheet;
use wega_display_list::DisplayList;
use wega_dom::{Document, DocumentView};
use wega_html::{HtmlDiagnostic, ParseReport, Parser, Step};
use wega_layout::{LayoutContext, build_box_tree, perform_layout};

struct Quiet;
impl ParseReport for Quiet {
    fn warning(&self, _: HtmlDiagnostic<'_>) {}
}

/// Lays out `body` in a 600 x 400 viewport without a body margin, and compares the border
/// boxes, `[x, y, width, height]`, of the elements with these ids.
#[track_caller]
fn check(css: &str, body: &str, expected: &[(&str, [f64; 4])]) {
    let font = include_bytes!("../../../image/tests/fixtures/moz-bullet-font.otf");
    wega_layout::text::configure_fonts(Some(Arc::new(vec![font.to_vec()])));
    let document = Rc::new(RefCell::new(Document::new(
        url::Url::parse("https://wega.test/").unwrap(),
    )));
    let html = format!("<!doctype html><body>{body}");
    let mut parser = Parser::new(document.clone(), &html, 30_000, Quiet);
    assert!(matches!(parser.step(), Step::Finished));
    let document = document.borrow();
    let sheet = StyleSheet::parse(&format!("body {{ margin: 0 }} {css}"));
    let mut tree = build_box_tree(&*document, document.root(), None, &[&sheet], None).unwrap();
    let context = LayoutContext {
        viewport_width: 600.0,
        viewport_height: 400.0,
        font_size_root: 16.0,
    };
    perform_layout(&mut tree, &context);
    let list = DisplayList::build(&tree, &[], 1.0);
    let mut wrong = String::new();
    for (id, expected) in expected {
        let key = document.element_by_id(id).expect("the element exists");
        let rects = list.node_rects(key);
        let actual = rects
            .first()
            .map(|r| [r.x, r.y, r.width, r.height].map(|n| n as f64));
        let near = |actual: [f64; 4]| {
            let pairs = actual.iter().zip(expected);
            rects.len() == 1 && pairs.into_iter().all(|(a, b)| (a - b).abs() < 0.02)
        };
        if !actual.is_some_and(near) {
            wrong += &format!("\n  #{id}: expected {expected:?}, got {rects:?}");
        }
    }
    assert!(wrong.is_empty(), "{css}\n{body}{wrong}");
}
