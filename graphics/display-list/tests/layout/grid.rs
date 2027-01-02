//! Grids (css-grid-2 §7, §8, §10-12).
use super::check;

fn grid(css: &str, body: &str, expected: &[(&str, [f64; 4])]) {
    check(
        &format!("#p {{ display: grid; width: 400px }} #p > * {{ min-height: 10px }} {css}"),
        &format!("<div id=p>{body}</div>"),
        expected,
    );
}
const THREE: &str = "<div id=a></div><div id=b></div><div id=c></div>";

#[test]
fn fractions_share_what_fixed_tracks_and_gaps_leave() {
    grid(
        "#p { grid-template-columns: 100px 1fr 2fr }",
        THREE,
        &[
            ("a", [0.0, 0.0, 100.0, 10.0]),
            ("b", [100.0, 0.0, 100.0, 10.0]),
            ("c", [200.0, 0.0, 200.0, 10.0]),
        ],
    );
    grid(
        "#p { width: 330px; grid-template-columns: repeat(3, 1fr); gap: 15px }",
        THREE,
        &[
            ("a", [0.0, 0.0, 100.0, 10.0]),
            ("b", [115.0, 0.0, 100.0, 10.0]),
            ("c", [230.0, 0.0, 100.0, 10.0]),
        ],
    );
}

#[test]
fn a_fraction_is_not_smaller_than_its_content_unless_allowed() {
    let body = "<div id=a><div style='width: 300px'></div></div><div id=b></div>";
    grid(
        "#p { grid-template-columns: 1fr 1fr }",
        body,
        &[
            ("a", [0.0, 0.0, 300.0, 10.0]),
            ("b", [300.0, 0.0, 100.0, 10.0]),
        ],
    );
    grid(
        "#p { grid-template-columns: minmax(0, 1fr) minmax(0, 1fr) }",
        body,
        &[
            ("a", [0.0, 0.0, 200.0, 10.0]),
            ("b", [200.0, 0.0, 200.0, 10.0]),
        ],
    );
}

#[test]
fn auto_fill_repeats_as_many_tracks_as_fit() {
    grid(
        "#p { width: 360px; grid-template-columns: repeat(auto-fill, minmax(100px, 1fr)) }",
        "<div id=a></div><div id=b></div><div></div><div id=d></div>",
        &[
            ("a", [0.0, 0.0, 120.0, 10.0]),
            ("b", [120.0, 0.0, 120.0, 10.0]),
            ("d", [0.0, 10.0, 120.0, 10.0]),
        ],
    );
}

#[test]
fn items_are_placed_by_line_span_and_then_automatically() {
    grid(
        "#p { grid-template-columns: repeat(4, 100px); grid-auto-rows: 30px }
         #a { grid-column: 2 / 4 } #b { grid-column: span 2 } #c { grid-area: 1 / 1 }",
        THREE,
        &[
            ("a", [100.0, 0.0, 200.0, 30.0]),
            ("b", [0.0, 30.0, 200.0, 30.0]),
            ("c", [0.0, 0.0, 100.0, 30.0]),
        ],
    );
    // Negative lines count from the end.
    grid(
        "#p { grid-template-columns: repeat(4, 100px) } #a { grid-column: -2 / -1 }",
        "<div id=a></div>",
        &[("a", [300.0, 0.0, 100.0, 10.0])],
    );
}

#[test]
fn dense_packing_fills_earlier_holes() {
    let css = "#p { grid-template-columns: 200px 200px; grid-auto-rows: 30px }
        #b { grid-column: span 2 }";
    grid(css, THREE, &[("c", [0.0, 60.0, 200.0, 30.0])]);
    grid(
        &format!("{css} #p {{ grid-auto-flow: dense }}"),
        THREE,
        &[("c", [200.0, 0.0, 200.0, 30.0])],
    );
    grid(
        "#p { grid-template-rows: 30px 30px; grid-auto-flow: column; grid-auto-columns: 50px }",
        THREE,
        &[
            ("b", [0.0, 30.0, 50.0, 30.0]),
            ("c", [50.0, 0.0, 50.0, 30.0]),
        ],
    );
}

#[test]
fn named_areas_place_items() {
    grid(
        "#p { grid-template: 'head head' 20px 'side main' 50px / 100px 1fr }
         #a { grid-area: main } #b { grid-area: head } #c { grid-area: side }",
        THREE,
        &[
            ("a", [100.0, 20.0, 300.0, 50.0]),
            ("b", [0.0, 0.0, 400.0, 20.0]),
            ("c", [0.0, 20.0, 100.0, 50.0]),
        ],
    );
}

#[test]
fn rows_are_as_high_as_their_highest_item() {
    grid(
        "#p { grid-template-columns: 200px 200px } #a { height: 40px }",
        THREE,
        &[
            ("p", [0.0, 0.0, 400.0, 50.0]),
            ("b", [200.0, 0.0, 200.0, 40.0]),
            ("c", [0.0, 40.0, 200.0, 10.0]),
        ],
    );
}

#[test]
fn items_align_in_their_area() {
    for (value, x, y) in [
        ("start", 0.0, 0.0),
        ("center", 90.0, 20.0),
        ("end", 180.0, 40.0),
    ] {
        grid(
            &format!(
                "#p {{ grid-template: 50px / 200px 200px; place-items: {value} }}
                 #a {{ width: 20px }} #b {{ place-self: stretch }}"
            ),
            "<div id=a></div><div id=b></div>",
            &[("a", [x, y, 20.0, 10.0]), ("b", [200.0, 0.0, 200.0, 50.0])],
        );
    }
}

#[test]
fn tracks_align_in_the_container() {
    for (value, a, b) in [
        ("start", 0.0, 50.0),
        ("center", 150.0, 200.0),
        ("end", 300.0, 350.0),
        ("space-between", 0.0, 350.0),
    ] {
        grid(
            &format!("#p {{ grid-template-columns: 50px 50px; justify-content: {value} }}"),
            "<div id=a></div><div id=b></div>",
            &[("a", [a, 0.0, 50.0, 10.0]), ("b", [b, 0.0, 50.0, 10.0])],
        );
    }
}

#[test]
fn safe_alignment_keeps_an_item_larger_than_its_area_at_the_start() {
    let css =
        "#p { display: grid; width: 200px; grid: 50px / 100px 50px; justify-content: safe end }
        #a { width: 150px; height: 70px } #b { width: 30px; height: 10px }
        #a, #b { justify-self: safe center; align-self: safe end }";
    check(
        css,
        "<div id=p><div id=a></div><div id=b></div></div>",
        &[
            ("a", [50.0, 0.0, 150.0, 70.0]),
            ("b", [160.0, 40.0, 30.0, 10.0]),
        ],
    );
}
