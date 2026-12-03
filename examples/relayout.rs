//! A photo grid like the benchmark's photos-10000, whose header grows and shrinks, in a loop: for a
//! profiler. `cargo run --release --example relayout`.

use nitro_ui_taffy_layout::{
    NL_OVERFLOW_SCROLL, NL_POINT, NL_ROW, NL_WRAP, NLAppendChild, NLCreate, NLSetFlexDirection, NLSetFlexGrow,
    NLSetFlexWrap, NLSetHeight, NLSetOverflow, NLSetWidth, NLSolve,
};

fn main() {
    unsafe {
        let root = NLCreate(3.0);
        let header = NLCreate(3.0);
        NLSetHeight(header, 56.0, NL_POINT);
        NLAppendChild(root, header);
        let list = NLCreate(3.0);
        NLSetFlexGrow(list, 1.0);
        NLSetOverflow(list, NL_OVERFLOW_SCROLL);
        NLSetFlexDirection(list, NL_ROW);
        NLSetFlexWrap(list, NL_WRAP);
        NLAppendChild(root, list);
        for _ in 0..10_000 {
            let tile = NLCreate(3.0);
            NLSetWidth(tile, 94.0, NL_POINT);
            NLSetHeight(tile, 94.0, NL_POINT);
            NLAppendChild(list, tile);
        }
        NLSolve(root, 390.0, 844.0);
        let runs = std::env::args()
            .nth(1)
            .and_then(|runs| runs.parse().ok())
            .unwrap_or(3000);
        let started = std::time::Instant::now();
        for run in 0..runs {
            NLSetHeight(
                header,
                56.0 + f32::from(u8::try_from(run % 40).unwrap()) + 1.0,
                NL_POINT,
            );
            NLSolve(root, 390.0, 844.0);
        }
        println!(
            "{:.1} µs a solve",
            started.elapsed().as_secs_f64() * 1e6 / f64::from(runs)
        );
    }
}
