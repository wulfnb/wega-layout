//! Relative, absolute and fixed positioning (css-position-3).
use super::check;

#[test]
fn a_relative_offset_moves_only_the_box_itself() {
    check(
        "div { height: 20px } #a { position: relative; top: 5px; left: 7px }
         #b { position: relative; bottom: 5px; right: 7px }",
        "<div id=a></div><div id=b></div><div id=c></div>",
        &[
            ("a", [7.0, 5.0, 600.0, 20.0]),
            ("b", [-7.0, 15.0, 600.0, 20.0]),
            ("c", [0.0, 40.0, 600.0, 20.0]),
        ],
    );
}

const PARENT: &str = "#p { position: relative; margin: 20px; width: 200px; height: 100px;
    border: 5px solid; padding: 10px } #a { position: absolute }";
const BODY: &str = "<div id=p><div><div id=a></div></div></div>";

/// The padding box of the parent is 220 x 120 at (25, 25).
#[track_caller]
fn absolute(css: &str, expected: [f64; 4]) {
    check(
        &format!("{PARENT} #a {{ {css} }}"),
        BODY,
        &[("a", expected)],
    );
}

#[test]
fn offsets_start_at_the_padding_box_of_the_positioned_ancestor() {
    let size = "width: 30px; height: 10px";
    absolute(
        &format!("{size}; top: 0; left: 0"),
        [25.0, 25.0, 30.0, 10.0],
    );
    absolute(
        &format!("{size}; bottom: 0; right: 0"),
        [215.0, 135.0, 30.0, 10.0],
    );
    absolute(
        &format!("{size}; top: 50%; left: 10%"),
        [47.0, 85.0, 30.0, 10.0],
    );
}

#[test]
fn opposite_offsets_give_the_size() {
    absolute(
        "left: 10px; right: 20px; top: 5px; bottom: 15px",
        [35.0, 30.0, 190.0, 100.0],
    );
    absolute(
        "left: 10px; right: 20px; top: 5px; bottom: 15px; margin: 2px; border: 1px solid",
        [37.0, 32.0, 186.0, 96.0],
    );
    // With a size too, `right` and `bottom` are ignored.
    absolute(
        "left: 10px; right: 20px; top: 5px; bottom: 15px; width: 30px; height: 10px",
        [35.0, 30.0, 30.0, 10.0],
    );
}

#[test]
fn auto_margins_center_between_offsets() {
    absolute(
        "inset: 0; margin: auto; width: 20px; height: 40px",
        [125.0, 65.0, 20.0, 40.0],
    );
}

#[test]
fn without_offsets_a_box_stays_where_it_would_have_been() {
    check(
        &format!("{PARENT} #b, #c {{ height: 15px }} #a {{ width: 30px; height: 10px }}"),
        "<div id=p><div id=b></div><div id=a></div><div id=c></div></div>",
        &[
            ("a", [35.0, 50.0, 30.0, 10.0]),
            ("c", [35.0, 50.0, 200.0, 15.0]),
        ],
    );
}

#[test]
fn an_auto_width_shrinks_to_the_content() {
    check(
        &format!("{PARENT} #a {{ right: 0; top: 0 }} #c {{ width: 40px; height: 10px }}"),
        "<div id=p><div id=a><div id=c></div></div></div>",
        &[("a", [205.0, 25.0, 40.0, 10.0])],
    );
}

#[test]
fn absolute_boxes_add_nothing_to_the_height_of_their_parent() {
    check(
        "#a { position: absolute; height: 50px } #b { height: 10px }",
        "<div id=p><div id=a></div></div><div id=b></div>",
        &[
            ("p", [0.0, 0.0, 600.0, 0.0]),
            ("b", [0.0, 0.0, 600.0, 10.0]),
        ],
    );
}

#[test]
fn without_a_positioned_ancestor_the_viewport_counts() {
    let css =
        "#p { margin: 20px; height: 1000px } #a { bottom: 0; right: 0; width: 30px; height: 10px }";
    let body = "<div id=p><div id=a></div></div>";
    check(
        &format!("{css} #a {{ position: absolute }}"),
        body,
        &[("a", [570.0, 390.0, 30.0, 10.0])],
    );
    check(
        &format!("{css} #a {{ position: fixed }} #p {{ position: relative }}"),
        body,
        &[("a", [570.0, 390.0, 30.0, 10.0])],
    );
}

#[test]
fn a_transformed_or_filtered_box_contains_its_fixed_descendants() {
    let css = "#t { margin: 20px; width: 200px; height: 100px; border: 5px solid }
        #r { position: relative; margin: 10px; height: 30px }
        #a { position: fixed; bottom: 0; right: 0; width: 50%; height: 10px }
        #s { position: fixed; width: 7px; height: 7px }";
    // #r is positioned, but only #t contains fixed boxes: its padding box is 200 x 100 at 25, 25.
    let body = "<div id=t><div id=r><div id=a></div><div id=s></div></div></div>";
    let inside = [
        ("a", [125.0, 115.0, 100.0, 10.0]),
        ("s", [35.0, 35.0, 7.0, 7.0]),
    ];
    for property in ["transform: translate(0)", "filter: opacity(1)"] {
        check(&format!("{css} #t {{ {property} }}"), body, &inside);
    }
    let outside = [("a", [300.0, 390.0, 300.0, 10.0])];
    check(css, body, &outside);
    check(
        &format!("{css} html {{ filter: opacity(1) }}"),
        body,
        &outside,
    );
}

#[test]
fn the_nearest_transformed_box_contains_a_fixed_one_in_every_layout() {
    for display in ["flex", "grid", "inline-block", "block; position: absolute"] {
        check(
            &format!(
                "#t, #u {{ transform: translate(0); width: 200px; height: 100px }}
                #u {{ display: {display}; width: 80px; height: 60px; overflow: hidden }}
                #a {{ position: fixed; inset: 10px 20px }}
                #b {{ position: fixed; left: 0; bottom: 0; width: 5px; height: 5px }}"
            ),
            "<div id=t><div id=b></div><div id=u><div><div id=a><div id=c></div></div></div></div></div>",
            &[
                ("a", [20.0, 10.0, 40.0, 40.0]),
                ("b", [0.0, 95.0, 5.0, 5.0]),
                ("c", [20.0, 10.0, 40.0, 0.0]),
            ],
        );
    }
}
