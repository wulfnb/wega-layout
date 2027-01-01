//! Floats (CSS 2 §9.5, §10.6.7).
use super::check;

fn floats(css: &str, body: &str, expected: &[(&str, [f64; 4])]) {
    check(
        &format!(
            "#p {{ width: 300px }} .l {{ float: left }} .r {{ float: right }}
             .l, .r {{ width: 100px; height: 20px }} {css}"
        ),
        &format!("<div id=p>{body}</div>"),
        expected,
    );
}

#[test]
fn floats_stack_along_the_line_and_wrap() {
    floats(
        "#c { width: 150px }",
        "<div id=a class=l></div><div id=b class=l></div><div id=c class=l></div>",
        &[
            ("a", [0.0, 0.0, 100.0, 20.0]),
            ("b", [100.0, 0.0, 100.0, 20.0]),
            ("c", [0.0, 20.0, 150.0, 20.0]),
        ],
    );
    floats(
        "",
        "<div id=a class=r></div><div id=b class=r></div>",
        &[
            ("a", [200.0, 0.0, 100.0, 20.0]),
            ("b", [100.0, 0.0, 100.0, 20.0]),
        ],
    );
}

#[test]
fn a_float_without_room_moves_down_but_stays_on_its_side() {
    floats(
        "#a { width: 200px } #b { width: 150px }",
        "<div id=a class=l></div><div id=b class=r></div>",
        &[("b", [150.0, 20.0, 150.0, 20.0])],
    );
    // The third float catches on the higher first one.
    floats(
        "#a { height: 50px } #b { width: 200px } #c { width: 150px }",
        "<div id=a class=l></div><div id=b class=l></div><div id=c class=l></div>",
        &[("c", [100.0, 20.0, 150.0, 20.0])],
    );
}

#[test]
fn a_float_is_not_higher_than_an_earlier_one() {
    floats(
        "#a { width: 250px } #c { width: 50px }",
        "<div id=a class=l></div><div id=b class=l></div><div id=c class=r></div>",
        &[
            ("b", [0.0, 20.0, 100.0, 20.0]),
            ("c", [250.0, 20.0, 50.0, 20.0]),
        ],
    );
}

#[test]
fn blocks_ignore_floats_but_formatting_contexts_avoid_them() {
    floats(
        "#b { height: 10px }",
        "<div class=l></div><div id=b></div>",
        &[("b", [0.0, 0.0, 300.0, 10.0])],
    );
    floats(
        "#b { height: 10px; overflow: hidden }",
        "<div class=l></div><div id=b></div>",
        &[("b", [100.0, 0.0, 200.0, 10.0])],
    );
}

#[test]
fn lines_get_shorter_beside_a_float() {
    floats(
        "#p { font-size: 0; line-height: 0 } i { display: inline-block; width: 90px; height: 15px }",
        "<div class=l></div><i id=a></i><i id=b></i><i id=c></i><i id=d></i><i id=e></i>",
        &[
            ("a", [100.0, 0.0, 90.0, 15.0]),
            ("b", [190.0, 0.0, 90.0, 15.0]),
            ("c", [100.0, 15.0, 90.0, 15.0]),
            ("e", [0.0, 30.0, 90.0, 15.0]),
        ],
    );
}

#[test]
fn clear_moves_below_the_floats_of_that_side() {
    let body = "<div class=l></div><div id=r class=r></div><div id=b></div>";
    for (clear, y) in [
        ("none", 0.0),
        ("left", 20.0),
        ("right", 50.0),
        ("both", 50.0),
    ] {
        floats(
            &format!("#r {{ height: 50px }} #b {{ height: 10px; clear: {clear} }}"),
            body,
            &[("b", [0.0, y, 300.0, 10.0])],
        );
    }
    // Clearance takes the place of a margin that is too small.
    floats(
        "#b { height: 10px; margin-top: 15px; clear: left }",
        "<div class=l></div><div id=b></div>",
        &[("b", [0.0, 20.0, 300.0, 10.0])],
    );
}

#[test]
fn only_formatting_contexts_contain_their_floats() {
    let body = "<div id=b><div class=l></div></div><div id=n></div>";
    floats("", body, &[("b", [0.0, 0.0, 300.0, 0.0])]);
    for value in ["overflow: hidden", "display: flow-root"] {
        floats(
            &format!("#b {{ {value} }} #n {{ height: 5px }}"),
            body,
            &[
                ("b", [0.0, 0.0, 300.0, 20.0]),
                ("n", [0.0, 20.0, 300.0, 5.0]),
            ],
        );
    }
}
