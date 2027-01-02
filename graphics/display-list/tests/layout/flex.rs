//! Flexible boxes (css-flexbox-1 §8, §9).
use super::check;

const ROW: &str = "#p { display: flex; width: 300px; height: 100px } #p > * { flex: none }";

fn row(css: &str, body: &str, expected: &[(&str, [f64; 4])]) {
    check(&format!("{ROW} {css}"), body, expected);
}
const TWO: &str = "<div id=p><div id=a></div><div id=b></div></div>";

#[test]
fn free_space_is_shared_by_flex_grow() {
    row(
        "#a { flex: 1 0 50px } #b { flex: 3 0 50px }",
        TWO,
        &[
            ("a", [0.0, 0.0, 100.0, 100.0]),
            ("b", [100.0, 0.0, 200.0, 100.0]),
        ],
    );
    // A sum below 1 shares only that part of the free space.
    row(
        "#a { flex: 0.2 0 50px } #b { flex: 0.3 0 50px }",
        TWO,
        &[
            ("a", [0.0, 0.0, 90.0, 100.0]),
            ("b", [90.0, 0.0, 110.0, 100.0]),
        ],
    );
}

#[test]
fn items_shrink_in_proportion_to_their_size() {
    row(
        "#p { width: 240px } #a { flex: 0 1 200px } #b { flex: 0 1 100px }",
        TWO,
        &[
            ("a", [0.0, 0.0, 160.0, 100.0]),
            ("b", [160.0, 0.0, 80.0, 100.0]),
        ],
    );
    row(
        "#a { flex: 0 1 200px } #b { flex: 0 0 200px }",
        TWO,
        &[
            ("a", [0.0, 0.0, 100.0, 100.0]),
            ("b", [100.0, 0.0, 200.0, 100.0]),
        ],
    );
}

#[test]
fn an_item_is_not_smaller_than_its_content_unless_allowed() {
    let body = "<div id=p><div id=a><div style='width: 200px'></div></div><div id=b></div></div>";
    let css = "#a, #b { flex: 1 }";
    row(
        css,
        body,
        &[
            ("a", [0.0, 0.0, 200.0, 100.0]),
            ("b", [200.0, 0.0, 100.0, 100.0]),
        ],
    );
    row(
        &format!("{css} #a {{ min-width: 0 }}"),
        body,
        &[
            ("a", [0.0, 0.0, 150.0, 100.0]),
            ("b", [150.0, 0.0, 150.0, 100.0]),
        ],
    );
}

#[test]
fn space_refused_by_a_limited_item_goes_to_the_others() {
    row(
        "#p > * { flex: 1 } #a { max-width: 50px }",
        "<div id=p><div id=a></div><div id=b></div><div id=c></div></div>",
        &[
            ("a", [0.0, 0.0, 50.0, 100.0]),
            ("b", [50.0, 0.0, 125.0, 100.0]),
            ("c", [175.0, 0.0, 125.0, 100.0]),
        ],
    );
}

#[test]
fn justify_content_distributes_the_free_space() {
    for (value, a, b) in [
        ("flex-start", 0.0, 50.0),
        ("center", 150.0, 200.0),
        ("flex-end", 300.0, 350.0),
        ("space-between", 0.0, 350.0),
        ("space-around", 75.0, 275.0),
        ("space-evenly", 100.0, 250.0),
    ] {
        row(
            &format!("#p {{ width: 400px; justify-content: {value} }} #p > * {{ width: 50px }}"),
            TWO,
            &[("a", [a, 0.0, 50.0, 100.0]), ("b", [b, 0.0, 50.0, 100.0])],
        );
    }
}

#[test]
fn align_items_and_align_self_place_items_across() {
    for (value, y) in [("flex-start", 0.0), ("center", 40.0), ("flex-end", 80.0)] {
        row(
            &format!(
                "#p {{ align-items: {value} }} #p > * {{ width: 50px; height: 20px }}
                 #b {{ align-self: stretch; height: auto }}"
            ),
            TWO,
            &[("a", [0.0, y, 50.0, 20.0]), ("b", [50.0, 0.0, 50.0, 100.0])],
        );
    }
}

#[test]
fn auto_margins_take_the_free_space_first() {
    row(
        "#p { justify-content: center } #p > * { width: 50px; height: 20px }
         #b { margin-left: auto; margin-top: auto }",
        TWO,
        &[
            ("a", [0.0, 0.0, 50.0, 20.0]),
            ("b", [250.0, 80.0, 50.0, 20.0]),
        ],
    );
}

#[test]
fn directions_and_order() {
    let size = "#p > * { width: 50px; height: 20px }";
    row(
        &format!("{size} #p {{ flex-direction: row-reverse }}"),
        TWO,
        &[
            ("a", [250.0, 0.0, 50.0, 20.0]),
            ("b", [200.0, 0.0, 50.0, 20.0]),
        ],
    );
    row(
        &format!("{size} #p {{ flex-direction: column }}"),
        TWO,
        &[("b", [0.0, 20.0, 50.0, 20.0])],
    );
    row(
        &format!("{size} #p {{ flex-direction: column-reverse }}"),
        TWO,
        &[
            ("a", [0.0, 80.0, 50.0, 20.0]),
            ("b", [0.0, 60.0, 50.0, 20.0]),
        ],
    );
    row(
        &format!("{size} #b {{ order: -1 }}"),
        TWO,
        &[
            ("a", [50.0, 0.0, 50.0, 20.0]),
            ("b", [0.0, 0.0, 50.0, 20.0]),
        ],
    );
}

#[test]
fn a_column_grows_along_its_height() {
    row(
        "#p { flex-direction: column } #a { flex: 1 0 0 } #b { height: 30px }",
        TWO,
        &[
            ("a", [0.0, 0.0, 300.0, 70.0]),
            ("b", [0.0, 70.0, 300.0, 30.0]),
        ],
    );
}

#[test]
fn lines_wrap_and_gaps_separate_them() {
    let body = "<div id=p><div id=a></div><div id=b></div><div id=c></div></div>";
    row(
        "#p { flex-wrap: wrap; gap: 10px 20px; height: auto } #p > * { width: 120px; height: 20px }",
        body,
        &[
            ("p", [0.0, 0.0, 300.0, 50.0]),
            ("b", [140.0, 0.0, 120.0, 20.0]),
            ("c", [0.0, 30.0, 120.0, 20.0]),
        ],
    );
}

#[test]
fn align_content_places_the_lines() {
    let body = "<div id=p><div id=a></div><div id=b></div></div>";
    for (value, a, b) in [
        ("normal", 0.0, 50.0),
        ("flex-start", 0.0, 20.0),
        ("center", 30.0, 50.0),
        ("flex-end", 60.0, 80.0),
        ("space-between", 0.0, 80.0),
    ] {
        row(
            &format!(
                "#p {{ flex-wrap: wrap; align-content: {value} }}
                 #p > * {{ width: 200px; height: 20px }}"
            ),
            body,
            &[("a", [0.0, a, 200.0, 20.0]), ("b", [0.0, b, 200.0, 20.0])],
        );
    }
}

#[test]
fn safe_alignment_keeps_what_does_not_fit_at_the_start() {
    let css = "#p { width: 100px; height: 100px } #a { width: 150px; height: 120px; flex: none }
        #b { width: 50px; height: 20px; flex: none }";
    let body = "<div id=p><div id=a></div></div>";
    for (rest, expected) in [
        ("justify-content: center; align-items: end", [-25.0, -20.0]),
        (
            "justify-content: safe center; align-items: safe end",
            [0.0, 0.0],
        ),
        (
            "justify-content: safe end; align-items: safe center",
            [0.0, 0.0],
        ),
        (
            "flex-direction: row-reverse; justify-content: safe center",
            [0.0, 0.0],
        ),
    ] {
        let [x, y] = expected;
        check(
            &format!("{css} #p {{ display: flex; {rest} }}"),
            body,
            &[("a", [x, y, 150.0, 120.0])],
        );
    }
    // What fits is aligned as asked.
    check(
        &format!(
            "{css} #p {{ display: flex; justify-content: safe center; align-items: safe end }}"
        ),
        "<div id=p><div id=b></div></div>",
        &[("b", [25.0, 80.0, 50.0, 20.0])],
    );
}

#[test]
fn deeply_nested_columns_take_no_time_to_measure() {
    // Measuring each level twice doubles the time with every level.
    let start = std::time::Instant::now();
    let depth = 60;
    let open = "<div class=c>".repeat(depth);
    let close = "</div>".repeat(depth);
    check(
        ".c { display: flex; flex-direction: column; padding-top: 1px } i { height: 10px }",
        &format!("<div id=p>{open}<i id=i></i>{close}</div>"),
        &[
            ("p", [0.0, 0.0, 600.0, 70.0]),
            ("i", [0.0, 60.0, 600.0, 10.0]),
        ],
    );
    let taken = start.elapsed();
    assert!(taken.as_secs() < 20, "{taken:?}");
}

#[test]
fn a_percentage_height_follows_the_column_that_is_measured_again() {
    // The item is half as high as its container, also after the container was measured.
    check(
        "#p { display: flex; flex-direction: column; height: 200px }
         #c { display: flex; flex-direction: column; flex: 1 }
         #i { height: 50%; flex: none }",
        "<div id=p><div id=c><div id=i></div></div></div>",
        &[
            ("c", [0.0, 0.0, 600.0, 200.0]),
            ("i", [0.0, 0.0, 600.0, 100.0]),
        ],
    );
}
