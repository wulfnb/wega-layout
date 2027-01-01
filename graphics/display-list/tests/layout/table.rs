//! Tables (CSS 2 §17, css-tables-3).
use super::check;

const PLAIN: &str =
    "table { border-spacing: 0 } td { padding: 0 } b { display: block; height: 10px }";

fn table(css: &str, rows: &str, expected: &[(&str, [f64; 4])]) {
    check(
        &format!("{PLAIN} {css}"),
        &format!("<table id=t>{rows}</table>"),
        expected,
    );
}

#[test]
fn a_table_is_as_wide_as_its_columns_need() {
    table(
        "",
        "<tr><td id=a><b style='width: 50px'></b><td id=b><b style='width: 20px'></b>
         <tr><td id=c><b style='width: 30px'></b><td id=d><b style='width: 100px; height: 40px'></b>",
        &[
            ("t", [0.0, 0.0, 150.0, 50.0]),
            ("a", [0.0, 0.0, 50.0, 10.0]),
            ("b", [50.0, 0.0, 100.0, 10.0]),
            ("c", [0.0, 10.0, 50.0, 40.0]),
            ("d", [50.0, 10.0, 100.0, 40.0]),
        ],
    );
}

#[test]
fn border_spacing_surrounds_every_cell() {
    table(
        "table { border-spacing: 10px 5px }",
        "<tr><td id=a><b style='width: 50px'></b><td id=b><b style='width: 100px'></b>
         <tr><td id=c><td>",
        &[
            ("t", [0.0, 0.0, 180.0, 25.0]),
            ("a", [10.0, 5.0, 50.0, 10.0]),
            ("b", [70.0, 5.0, 100.0, 10.0]),
            ("c", [10.0, 20.0, 50.0, 0.0]),
        ],
    );
}

#[test]
fn cells_span_columns_and_rows() {
    table(
        "td { width: 50px; height: 20px }",
        "<tr><td id=a colspan=2><td id=b rowspan=2><tr><td id=c><td id=d>",
        &[
            ("a", [0.0, 0.0, 100.0, 20.0]),
            ("b", [100.0, 0.0, 50.0, 40.0]),
            ("c", [0.0, 20.0, 50.0, 20.0]),
            ("d", [50.0, 20.0, 50.0, 20.0]),
        ],
    );
}

#[test]
fn a_fixed_table_uses_only_the_first_row() {
    table(
        "table { table-layout: fixed; width: 300px } #a { width: 100px }",
        "<tr><td id=a><b></b><td id=b><tr><td id=c><b style='width: 250px'></b><td id=d>",
        &[
            ("t", [0.0, 0.0, 300.0, 20.0]),
            ("a", [0.0, 0.0, 100.0, 10.0]),
            ("b", [100.0, 0.0, 200.0, 10.0]),
            ("d", [100.0, 10.0, 200.0, 10.0]),
        ],
    );
}

#[test]
fn cell_contents_align_vertically() {
    for (align, y) in [("top", 0.0), ("middle", 20.0), ("bottom", 40.0)] {
        table(
            &format!("#a {{ vertical-align: {align} }}"),
            "<tr><td id=a><b id=x style='width: 10px'></b><td><b style='height: 50px'></b>",
            &[("a", [0.0, 0.0, 10.0, 50.0]), ("x", [0.0, y, 10.0, 10.0])],
        );
    }
}

#[test]
fn collapsed_borders_are_shared() {
    table(
        "table { border-collapse: collapse } td { border: 2px solid }",
        "<tr><td><b style='width: 50px'></b><td><b id=x style='width: 50px'></b>",
        &[
            ("t", [0.0, 0.0, 106.0, 14.0]),
            ("x", [54.0, 2.0, 50.0, 10.0]),
        ],
    );
}

#[test]
fn captions_stand_above_or_below_the_grid() {
    let rows = "<caption id=k><b></b></caption><tr><td id=a><b style='width: 50px'></b>";
    table(
        "",
        rows,
        &[
            ("k", [0.0, 0.0, 50.0, 10.0]),
            ("a", [0.0, 10.0, 50.0, 10.0]),
        ],
    );
    table(
        "caption { caption-side: bottom }",
        rows,
        &[
            ("k", [0.0, 10.0, 50.0, 10.0]),
            ("a", [0.0, 0.0, 50.0, 10.0]),
        ],
    );
}

#[test]
fn header_and_footer_groups_move_to_the_edges() {
    table(
        "td { width: 50px; height: 10px }",
        "<tfoot><tr><td id=f></tfoot><tbody><tr><td id=b></tbody><thead><tr><td id=h></thead>",
        &[
            ("h", [0.0, 0.0, 50.0, 10.0]),
            ("b", [0.0, 10.0, 50.0, 10.0]),
            ("f", [0.0, 20.0, 50.0, 10.0]),
        ],
    );
}

#[test]
fn extra_width_goes_to_the_auto_columns() {
    table(
        "table { width: 300px } #a { width: 100px }",
        "<tr><td id=a><b></b><td id=b><b></b>",
        &[
            ("a", [0.0, 0.0, 100.0, 10.0]),
            ("b", [100.0, 0.0, 200.0, 10.0]),
        ],
    );
}
