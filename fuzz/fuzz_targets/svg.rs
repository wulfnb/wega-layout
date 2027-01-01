//! SVG images from the network.
#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Some(graphic) = wega_image::decode_svg(data) {
        graphic.transform(100.0, 50.0);
    }
});
