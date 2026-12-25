# iced_tiny_skia 0.14.1, mended

The software renderer of [iced](https://github.com/iced-rs/iced) (MIT, Héctor Ramón Jiménez), as published on crates.io, with these changes. `[patch.crates-io]` in `native/Cargo.toml` puts it in the place of the original.

As it came, one scrolled frame of Prune took 230 to 880 ms to paint. With the changes it takes 2 to 6 (`cargo test --release -p prune-app --test painting -- --ignored --nocapture`).

- **A region is painted in a buffer of its own size** (`lib.rs`, `clip.rs`). Before, everything that touched a region was painted at full size through a mask as large as the window, once per region.
- **Regions that overlap become one** (`clip::regions`), so nothing is painted two or three times over.
- **A mask is made only for what needs one**, and kept until another is needed.
- **An opaque image drawn pixel by pixel is copied** (`raster::copy`): Prune's background covers the window.
- **Letters, icons and shadows are laid over directly** (`clip::lay_over`), and one glyph rasteriser serves every string instead of one each.
- **A shadow counts as part of what changed, and is cut like everything else.** It was painted outside of the region, again and again.
- **A turned SVG turns about its own middle.** It was drawn along a line towards the window's corner, outside of what was repainted, and stayed there.

`crates/prune-app/tests/painting.rs` checks that what is painted piece by piece is what painting the whole window gives. When iced is updated: take the new release's source, and see whether each of these is still needed.
