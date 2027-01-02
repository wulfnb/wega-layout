//! Lines: inline blocks, wrapping, alignment and text (CSS 2 §9.4.2, §10.8; css-text-3).
use super::check;

/// Inline blocks of 40 x 10 px. Without a font size, spaces and the strut take no room.
const ITEMS: &str = "#p { width: 100px; font-size: 0; line-height: 0 }
    i { display: inline-block; width: 40px; height: 10px }";

#[test]
fn items_wrap_when_the_line_is_full() {
    let body = "<div id=p><i id=a></i> <i id=b></i> <i id=c></i></div>";
    check(
        ITEMS,
        body,
        &[
            ("p", [0.0, 0.0, 100.0, 20.0]),
            ("b", [40.0, 0.0, 40.0, 10.0]),
            ("c", [0.0, 10.0, 40.0, 10.0]),
        ],
    );
    check(
        &format!("{ITEMS} #p {{ white-space: nowrap }}"),
        body,
        &[
            ("p", [0.0, 0.0, 100.0, 10.0]),
            ("c", [80.0, 0.0, 40.0, 10.0]),
        ],
    );
}

#[test]
fn a_line_break_starts_a_new_line() {
    check(
        ITEMS,
        "<div id=p><i id=a></i><br><i id=b></i></div>",
        &[
            ("a", [0.0, 0.0, 40.0, 10.0]),
            ("b", [0.0, 10.0, 40.0, 10.0]),
        ],
    );
}

#[test]
fn text_align_places_each_line() {
    for (align, x, last) in [
        ("left", 0.0, 0.0),
        ("center", 10.0, 30.0),
        ("right", 20.0, 60.0),
    ] {
        check(
            &format!("{ITEMS} #p {{ text-align: {align} }}"),
            "<div id=p><i id=a></i> <i id=b></i> <i id=c></i></div>",
            &[
                ("a", [x, 0.0, 40.0, 10.0]),
                ("b", [x + 40.0, 0.0, 40.0, 10.0]),
                ("c", [last, 10.0, 40.0, 10.0]),
            ],
        );
    }
}

#[test]
fn margins_of_inline_blocks_count_in_the_line() {
    check(
        &format!("{ITEMS} i {{ margin: 3px 5px }}"),
        "<div id=p><i id=a></i> <i id=b></i> <i id=c></i></div>",
        &[
            ("p", [0.0, 0.0, 100.0, 32.0]),
            ("a", [5.0, 3.0, 40.0, 10.0]),
            ("b", [55.0, 3.0, 40.0, 10.0]),
            ("c", [5.0, 19.0, 40.0, 10.0]),
        ],
    );
}

#[test]
fn vertical_align_moves_an_item_within_its_line() {
    // An empty inline block stands on the baseline with its bottom margin edge.
    for (align, y, height) in [
        ("baseline", 20.0, 30.0),
        ("top", 0.0, 30.0),
        ("bottom", 20.0, 30.0),
        ("5px", 15.0, 30.0),
        ("-5px", 25.0, 35.0),
        // The middle is on the baseline: half an x-height is 0 here.
        ("middle", 25.0, 35.0),
    ] {
        check(
            &format!("{ITEMS} #b {{ height: 30px }} #a {{ vertical-align: {align} }}"),
            "<div id=p><i id=a></i><i id=b></i></div>",
            &[
                ("p", [0.0, 0.0, 100.0, height]),
                ("a", [0.0, y, 40.0, 10.0]),
                ("b", [40.0, 0.0, 40.0, 30.0]),
            ],
        );
    }
}

const TEXT: &str = "div { font: 64px/80px Bullet }";
const BULLET: f64 = 35.875;
const SPACE: f64 = 25.625;

#[test]
fn a_shrink_to_fit_box_is_as_wide_as_its_text() {
    let css = format!("{TEXT} div div {{ float: left; clear: left }}");
    check(
        &css,
        "<div><div id=a>••</div><div id=b>  •   •  </div><div id=c>•<br>•••</div></div>",
        &[
            ("a", [0.0, 0.0, 2.0 * BULLET, 80.0]),
            ("b", [0.0, 80.0, 2.0 * BULLET + SPACE, 80.0]),
            ("c", [0.0, 160.0, 3.0 * BULLET, 160.0]),
        ],
    );
}

#[test]
fn text_wraps_between_words_and_not_within_them() {
    // Two words are 2 * 71.75 + 25.625 = 169.125 px wide.
    for (width, white_space, lines) in [
        (170, "normal", 1.0),
        (169, "normal", 2.0),
        (50, "normal", 2.0),
        (50, "nowrap", 1.0),
    ] {
        check(
            &format!("{TEXT} #p {{ width: {width}px; white-space: {white_space} }}"),
            "<div id=p>•• ••</div>",
            &[("p", [0.0, 0.0, f64::from(width), lines * 80.0])],
        );
    }
}

#[test]
fn preserved_spaces_and_newlines() {
    let css = format!("{TEXT} #p {{ float: left; white-space: pre }}");
    check(
        &css,
        "<div id=p>•  •\n•</div>",
        &[("p", [0.0, 0.0, 2.0 * BULLET + 2.0 * SPACE, 160.0])],
    );
}

#[test]
fn spacing_is_added_to_characters_and_words() {
    let css = format!("{TEXT} #p {{ float: left }}");
    check(
        &format!("{css} #p {{ letter-spacing: 10px }}"),
        "<div id=p>••</div>",
        &[("p", [0.0, 0.0, 2.0 * BULLET + 20.0, 80.0])],
    );
    check(
        &format!("{css} #p {{ word-spacing: 10px }}"),
        "<div id=p>• •</div>",
        &[("p", [0.0, 0.0, 2.0 * BULLET + SPACE + 10.0, 80.0])],
    );
}

#[test]
fn a_block_splits_the_inline_box_around_it() {
    check(
        &format!("{TEXT} #b {{ height: 10px }}"),
        "<div id=p><span>•<div id=b></div>•</span></div>",
        &[
            ("p", [0.0, 0.0, 600.0, 170.0]),
            ("b", [0.0, 80.0, 600.0, 10.0]),
        ],
    );
}

#[test]
fn many_inline_boxes_in_one_block_are_placed_quickly() {
    // Comparing every box with the text of every line took many minutes here.
    let start = std::time::Instant::now();
    // Ten bullets of 35.875 px fit on a line of 600 px with the nine spaces of 25.625 px.
    let body = "<span>\u{2022}</span> ".repeat(8_000);
    check(
        "#p { font-size: 64px; line-height: 64px }",
        &format!("<div id=p>{body}</div>"),
        &[("p", [0.0, 0.0, 600.0, 800.0 * 64.0])],
    );
    let taken = start.elapsed();
    assert!(taken.as_secs() < 20, "{taken:?}");
}

#[test]
fn an_inline_element_has_one_rectangle_on_a_line() {
    // `check` asks for a single rectangle; the text in it has its own. The font is 819 above
    // and 41 below the baseline of 1024 units: 51 + 3 px, in the middle of the line.
    check(
        "#p { font-size: 64px; line-height: 100px }",
        "<div id=p>\u{2022}<b id=b>\u{2022}\u{2022}</b></div>",
        &[
            ("p", [0.0, 0.0, 600.0, 100.0]),
            ("b", [35.875, 23.0, 71.75, 54.0]),
        ],
    );
}
