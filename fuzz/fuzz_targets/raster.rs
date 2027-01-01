//! PNG, JPEG, GIF and WebP bytes from the network.
#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = wega_image::decode_raster(data);
});
