//! Normal flow: widths, margins and margin collapsing (CSS 2 §8.3.1, §10.3.3, §10.4-10.7).
use super::check;

#[test]
fn padding_and_border_add_to_the_width_unless_included() {
    let css = "#p { width: 400px; padding: 10px; border: 5px solid } #c { height: 20px }";
    let body = "<div id=p><div id=c></div></div>";
    check(
        css,
        body,
        &[
            ("p", [0.0, 0.0, 430.0, 50.0]),
            ("c", [15.0, 15.0, 400.0, 20.0]),
        ],
    );
    check(
        &format!("{css} #p {{ box-sizing: border-box }}"),
        body,
        &[
            ("p", [0.0, 0.0, 400.0, 50.0]),
            ("c", [15.0, 15.0, 370.0, 20.0]),
        ],
    );
}

#[test]
fn percentages_refer_to_the_width_of_the_containing_block_even_vertically() {
    check(
        "#p { width: 400px } #c { width: 50%; margin-left: 10%; padding-top: 10%; height: 5px }",
        "<div id=p><div id=c></div></div>",
        &[("c", [40.0, 0.0, 200.0, 45.0])],
    );
}

#[test]
fn percentage_heights_need_a_definite_height() {
    let css = "#c { height: 50% }";
    let body = "<div id=p><div id=c></div></div>";
    check(
        &format!("#p {{ height: 200px }} {css}"),
        body,
        &[("c", [0.0, 0.0, 600.0, 100.0])],
    );
    check(css, body, &[("c", [0.0, 0.0, 600.0, 0.0])]);
}

#[test]
fn auto_margins_share_the_free_width() {
    let css = "div { width: 200px; height: 10px }";
    check(
        css,
        "<div id=a style='margin: 0 auto'></div>
         <div id=b style='margin: 0 50px 0 auto'></div>
         <div id=c style='margin: 0 auto; width: 700px'></div>",
        &[
            ("a", [200.0, 0.0, 200.0, 10.0]),
            ("b", [350.0, 10.0, 200.0, 10.0]),
            ("c", [0.0, 20.0, 700.0, 10.0]),
        ],
    );
}

#[test]
fn minimum_sizes_beat_maximum_sizes() {
    check(
        "div { height: 10px }",
        "<div id=a style='max-width: 100px'></div>
         <div id=b style='width: 120px; min-width: 150px; max-width: 100px'></div>
         <div id=c style='min-height: 30px; max-height: 20px'></div>",
        &[
            ("a", [0.0, 0.0, 100.0, 10.0]),
            ("b", [0.0, 10.0, 150.0, 10.0]),
            ("c", [0.0, 20.0, 600.0, 30.0]),
        ],
    );
}

#[test]
fn an_aspect_ratio_gives_the_missing_size() {
    check(
        "div { aspect-ratio: 2 / 1 }",
        "<div id=a style='width: 100px'></div><div id=b style='height: 30px; width: auto; float: left'></div>",
        &[
            ("a", [0.0, 0.0, 100.0, 50.0]),
            ("b", [0.0, 50.0, 60.0, 30.0]),
        ],
    );
}

#[test]
fn margins_of_siblings_collapse() {
    for (above, below, gap) in [
        (30, 20, 30.0),
        (20, 30, 30.0),
        (30, -10, 20.0),
        (-10, -20, -20.0),
    ] {
        check(
            &format!(
                "div {{ height: 50px }} #a {{ margin-bottom: {above}px }} #b {{ margin-top: {below}px }}"
            ),
            "<div id=a></div><div id=b></div>",
            &[("b", [0.0, 50.0 + gap, 600.0, 50.0])],
        );
    }
}

#[test]
fn the_margin_of_the_first_child_collapses_with_its_parent() {
    let css = "#c { height: 10px; margin-top: 20px }";
    let body = "<div id=p><div id=c></div></div>";
    check(
        css,
        body,
        &[
            ("p", [0.0, 20.0, 600.0, 10.0]),
            ("c", [0.0, 20.0, 600.0, 10.0]),
        ],
    );
    check(
        &format!("{css} #p {{ margin-top: 30px }}"),
        body,
        &[("c", [0.0, 30.0, 600.0, 10.0])],
    );
}

#[test]
fn padding_border_and_formatting_contexts_keep_the_child_margin_inside() {
    let css = "#c { height: 10px; margin-top: 20px }";
    let body = "<div id=p><div id=c></div></div>";
    for (separator, top) in [
        ("padding-top: 1px", 1.0),
        ("border-top: 1px solid", 1.0),
        ("overflow: hidden", 0.0),
        ("display: flow-root", 0.0),
    ] {
        check(
            &format!("{css} #p {{ {separator} }}"),
            body,
            &[
                ("p", [0.0, 0.0, 600.0, top + 30.0]),
                ("c", [0.0, top + 20.0, 600.0, 10.0]),
            ],
        );
    }
}

#[test]
fn the_margin_of_the_last_child_collapses_only_with_an_auto_height() {
    let css = "#c { height: 10px; margin-bottom: 20px } #n { height: 5px }";
    let body = "<div id=p><div id=c></div></div><div id=n></div>";
    check(
        css,
        body,
        &[
            ("p", [0.0, 0.0, 600.0, 10.0]),
            ("n", [0.0, 30.0, 600.0, 5.0]),
        ],
    );
    check(
        &format!("{css} #p {{ height: 15px }}"),
        body,
        &[
            ("p", [0.0, 0.0, 600.0, 15.0]),
            ("n", [0.0, 15.0, 600.0, 5.0]),
        ],
    );
}

#[test]
fn margins_collapse_through_an_empty_block() {
    check(
        "#a { height: 10px; margin-bottom: 10px } #e { margin: 20px 0 30px } #b { height: 5px }",
        "<div id=a></div><div id=e></div><div id=b></div>",
        &[("b", [0.0, 40.0, 600.0, 5.0])],
    );
}

#[test]
fn elements_without_a_box_take_no_space() {
    check(
        "div div { height: 10px }",
        "<div><div style='display: none'></div>
         <div style='display: contents'><div id=a></div></div><div id=b></div></div>",
        &[
            ("a", [0.0, 0.0, 600.0, 10.0]),
            ("b", [0.0, 10.0, 600.0, 10.0]),
        ],
    );
}

#[test]
fn a_control_of_automatic_width_fits_its_content_whatever_its_display() {
    let css = "button { border: 0; padding: 0 10px; margin: 0; height: 20px }
        i { display: block; width: 50px; height: 5px }";
    for display in ["block", "flex", "grid"] {
        check(
            &format!(
                "{css} #a, #b {{ display: {display} }} #b {{ position: absolute; inset: 40px 0 auto }}"
            ),
            "<button id=a><i></i></button><button id=b><i></i></button>",
            &[
                ("a", [0.0, 0.0, 70.0, 20.0]),
                ("b", [0.0, 40.0, 70.0, 20.0]),
            ],
        );
    }
    // Stretched items are not automatic.
    check(
        &format!("{css} #p {{ display: flex; flex-direction: column; width: 300px }}"),
        "<div id=p><button id=a><i></i></button></div>",
        &[("a", [0.0, 0.0, 300.0, 20.0])],
    );
    // Content wider than the line still wraps to it.
    check(
        &format!(
            "{css} #p {{ width: 90px }} #a {{ display: block }} i {{ display: inline-block }}"
        ),
        "<div id=p><button id=a><i></i><i></i></button></div>",
        &[("a", [0.0, 0.0, 90.0, 20.0])],
    );
}

/// A closed list shows the chosen option, wherever it is in the list.
#[test]
fn a_select_shows_its_option_from_a_group() {
    use wega_dom::{Document, DocumentView, NodeKey};
    let shown = |html: &str| {
        let url = url::Url::parse("https://wega.test/").unwrap();
        let document = std::rc::Rc::new(std::cell::RefCell::new(Document::new(url)));
        let mut parser = wega_html::Parser::new(document.clone(), html, 1000, super::Quiet);
        assert!(matches!(parser.step(), wega_html::Step::Finished));
        let document = document.borrow();
        let select = document.element_by_id("s").unwrap();
        let tree = wega_layout::build_box_tree(&*document, document.root(), None, &[], None);
        fn find(b: &wega_layout::LayoutBox, key: NodeKey) -> Option<&wega_layout::LayoutBox> {
            let here = (b.node == Some(key)).then_some(b);
            here.or_else(|| b.children.iter().find_map(|child| find(child, key)))
        }
        let tree = tree.unwrap();
        let text = find(&tree, select).unwrap().children.first();
        text.and_then(|text| text.text_content.clone())
    };
    let grouped =
        "<select id=s><optgroup label=g><option>One  <b>more</b></optgroup><option>Two</select>";
    assert_eq!(shown(grouped).as_deref(), Some("One more"));
    assert_eq!(shown("<select id=s><option></select>"), None);
}
