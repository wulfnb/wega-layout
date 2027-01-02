use image::ImageEncoder;
use wega_image::{RasterDecodeError, RasterImageData, SvgImageData, decode_raster};

fn png() -> Vec<u8> {
    let mut out = Vec::new();
    image::codecs::png::PngEncoder::new(&mut out)
        .write_image(&[255, 0, 0, 255], 1, 1, image::ExtendedColorType::Rgba8)
        .unwrap();
    out
}

#[test]
fn svg_broker_fonts_share_only_the_same_authorized_source_and_never_fall_back() {
    use std::sync::Arc;
    let source = Arc::new(vec![
        include_bytes!("fixtures/moz-bullet-font.otf").to_vec(),
    ]);
    let first = wega_image::fonts::database(Some(&source));
    let shared = wega_image::fonts::database(Some(&source));
    assert!(Arc::ptr_eq(&first, &shared));
    assert_eq!(first.faces().count(), 1);
    let empty_source = Arc::new(Vec::new());
    let empty = wega_image::fonts::database(Some(&empty_source));
    assert_eq!(
        empty.faces().count(),
        0,
        "an explicit empty broker source must never discover host fonts"
    );
    assert!(!Arc::ptr_eq(&first, &empty));
    assert!(Arc::ptr_eq(
        &empty,
        &wega_image::fonts::database(Some(&empty_source))
    ));
}

#[test]
fn raster_decoder_preserves_real_rgba_and_the_admitted_allocation_owner() {
    let decoded = decode_raster(&png()).unwrap();
    assert_eq!((decoded.width, decoded.height), (1, 1));
    assert_eq!(&*decoded.data, &[255, 0, 0, 255]);
    let weak = std::sync::Arc::downgrade(&decoded.data);
    let image = RasterImageData::new(decoded.width, decoded.height, decoded.data);
    assert!(weak.upgrade().is_some());
    let retained = image.clone();
    drop(image);
    assert!(weak.upgrade().is_some());
    drop(retained);
    assert!(weak.upgrade().is_none());
}

#[test]
fn raster_pixel_budget_rejects_header_before_expanding_invalid_pixel_data() {
    let mut data = png();
    // Rewrite only the fixture's IHDR size and CRC: the decoder must reject
    // 9M pixels from metadata before trying to expand the one-pixel payload.
    data[16..20].copy_from_slice(&3000u32.to_be_bytes());
    data[20..24].copy_from_slice(&3000u32.to_be_bytes());
    let mut crc = !0u32;
    for &byte in &data[12..29] {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb88320u32 & 0u32.wrapping_sub(crc & 1));
        }
    }
    data[29..33].copy_from_slice(&(!crc).to_be_bytes());
    assert!(matches!(
        decode_raster(&data),
        Err(RasterDecodeError::Rejected(_))
    ));
    assert!(
        decode_raster(&png()).is_ok(),
        "rejection must release admission"
    );
}

#[test]
fn svg_limits_and_gzip_expansion_preserve_admission_after_rejection() {
    use std::io::Write;
    let parse = |bytes: &[u8]| SvgImageData::from_data(bytes, &Default::default());
    assert!(
        parse(br#"<svg xmlns="http://www.w3.org/2000/svg" width="9000" height="20"/>"#).is_err()
    );
    let nodes = format!(
        "<svg xmlns='http://www.w3.org/2000/svg'>{}</svg>",
        "<g/>".repeat(17000)
    );
    assert!(parse(nodes.as_bytes()).is_err());
    let mut gzip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    gzip.write_all(&vec![b' '; 8 * 1024 * 1024 + 1]).unwrap();
    assert!(parse(&gzip.finish().unwrap()).is_err());
    let svg = parse(
        br#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10" viewBox="0 0 40 20"/>"#,
    )
    .unwrap();
    assert_eq!(svg.intrinsic_size(), (20.0, 10.0));
}

#[test]
fn svg_ignores_injected_external_resolvers_and_preserves_intrinsic_viewbox_rules() {
    let mut options = usvg::Options::default();
    options.image_href_resolver.resolve_string =
        Box::new(|_, _| panic!("external resolver invoked"));
    let svg = SvgImageData::from_data(br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 100"><image href="file:///must-not-open.png" width="20" height="10"/><image href="https://must-not-fetch.test/image.png" width="20" height="10"/></svg>"#, &options).unwrap();
    assert_eq!(svg.intrinsic_width(), None);
    assert_eq!(svg.intrinsic_height(), None);
    assert_eq!(svg.intrinsic_size(), (300.0, 150.0));
    assert!(svg.tree.root().children().is_empty());
    let hidden = SvgImageData::from_data(
        br#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10" viewBox="0 0 0 10"/>"#,
        &Default::default(),
    )
    .unwrap();
    assert!(hidden.intrinsic_dimensions.degenerate_view_box);
}

#[test]
fn shapes_of_absurd_size_are_refused_before_they_become_curves() {
    let svg = |shape: &str| {
        let text = format!(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 60 10'><defs>{shape}</defs></svg>"
        );
        wega_image::decode_svg(text.as_bytes()).is_some()
    };
    let huge = "9".repeat(56);
    for shape in [
        format!("<path d='M0 0L3 {huge}A1 2 30 0 1 9 9Z'/>"),
        format!("<path d='M0 0A1 2 30 0 1 9-{huge}'/>"),
        "<path d='M0 0A1e55 2 30 0 1 9 9'/>".into(),
        "<path d='M0 0a1 2 30 0 1 9 .5E+56'/>".into(),
        "<circle r='3e38'/>".into(),
        "<ellipse rx='1' ry='3e38'/>".into(),
        "<rect width='3e38' height='9' rx='2e38'/>".into(),
        "<symbol viewBox='0 0 3e38 1'/>".into(),
    ] {
        assert!(!svg(&shape), "{shape} was accepted");
    }
    for shape in [
        "<path d='M0 0A1 2 30 0 1 9 9Z'/>",
        "<path d='M1e3-1E3a5.5.3-4 010-.1'/>",
        "<path d='M0 0A1000000 1000000 0 0 1 999999 1'/>",
        "<circle r='2em'/>",
        "<rect width='50%' height='1e-60' rx='1ex'/>",
        "<path id='99999999999999999999' d='M0 0L1 1'/>",
    ] {
        assert!(svg(shape), "{shape} was refused");
    }
}

#[test]
fn shapes_of_absurd_size_are_refused_when_a_font_makes_them_large() {
    let svg = |content: &str| {
        let text =
            format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 60 10'>{content}</svg>");
        wega_image::decode_svg(text.as_bytes()).is_some()
    };
    let nested = |size: &str, levels: usize| {
        let open = format!("<g font-size='{size}'>").repeat(levels);
        format!("{open}<circle r='1em'/>{}", "</g>".repeat(levels))
    };
    for content in [
        "<circle style='font-size:1e38px' r='1em'/>",
        "<circle style='FONT : bold 1e38px/2 serif' r='1EX'/>",
        "<style>circle{font-size/*;*/:/*}*/1e38px}</style><circle r='1em'/>",
        "<style>g{font-size:10em}</style><g><g><g><g><g><g><g><g><g><g><circle r='1em'/></g></g></g></g></g></g></g></g></g></g>",
        "<g id='a' font-size='9999em'><circle r='1em'/></g><g id='b' font-size='9999em'><use href='#a'/></g><use href='#b' font-size='9999em'/>",
        &nested("1000em", 4),
        &nested("100000%", 4),
        &nested("x-large", 99),
    ] {
        assert!(!svg(content), "{content} was accepted");
    }
    for content in [
        "<style>circle{fill:#1e5000;font:bold 12px/1.5 serif}</style><circle r='1em'/>",
        "<circle style='font-size:1e38px' r='1'/>",
        &nested("1.2em", 20),
        &nested("120%", 20),
        &nested("large", 5),
    ] {
        assert!(svg(content), "{content} was refused");
    }
}
