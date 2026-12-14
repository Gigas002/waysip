# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- waysip reads `font` and `font_size` from `$XDG_CONFIG_HOME/waysip/config.toml`
  (`~/.config/waysip/config.toml`); `-F` and `-S` win over it. An unknown key or a bad value
  exits 2 naming it.

### Changed

- Dependency requirements name only the major version (`clap = "4"`, not `"4.6"`).

## [0.1.1] - 2026-12-13

### Fixed

- Every crate takes `repository` (which named the old upstream repository) and `homepage` from the workspace, and the binary's crate its description; the unused `authors` and `keywords` left the workspace, so Cargo no longer warns about unused `workspace.package` fields.

## [0.1.0] - 2026-12-13

### Added

- waysip `-F` takes a font file's path (a name with a `/`) as well as a family: that file is
  the only font loaded, instead of finding every system font (first label 31.7 to 4.9 ms).
  A path that isn't a file is an error naming it. Without `-F` path, the system's fonts
  are still found only when the first label is drawn.
- waysip draws at the compositor's preferred fractional scale (`wp_fractional_scale_v1`,
  when there): a 1.5 output gets a buffer of its own pixels instead of one at scale 2
  scaled down. `Overlay::show`'s canvas maker and `Canvas` take the scale as `f64`, and
  `Event::Redraw` says a canvas was made again.
- waysip-wayland: `Overlay::present_scene` shows a `Scene` (solid rectangles on single-pixel
  buffers and small images, each on a subsurface) instead of the canvas. The overlay now
  needs `wl_subcompositor`, `wp_viewporter` and `wp_single_pixel_buffer_manager_v1`, and
  shows buffers through a viewport; `Overlay::present` takes `&mut self`.
- waysip-gui-ui: `sprite::label` and `sprite::handle` draw the size label and a corner
  handle into images of their own (`Sprite`); `Canvas::bytes`.
- waysip-core: `paint`, solid rectangles painted in order (each replacing what is under it)
  as rectangles that don't overlap, and `Rect`.

- `waypicker`, a new binary: `waypicker [-f plain|hex|hexalpha|rgb|rgba|hsl] [X,Y]` prints
  the color of the pixel at a point, taken from the argument or from stdin
  (`waysip -p | waypicker -f hex`); it replaces wayshot's removed `--color`.

- Imported waysip (`waysip`, `libwaysip`, `waysip-core`, `waysip-gui-ui`, `waysip-wayland`)
  with its history into the workspace; its crates keep their own version, license and authors.
- Every crate ships its own `LICENSE` (BSD-2-Clause for `waycapture-*`, GPL-3.0-or-later for
  `wayshot`, MIT for `waysip-*`) and sets its license in its own `Cargo.toml`.

### Changed

- waysip has its own repository, split from wayshot's monorepo branch
  (`experimental/monorepo`, 598cf66).
- waysip starts faster: canvases start blank instead of painted (the first frame shows the
  backdrop as a scene), `Event::Redraw` also comes when a surface first shows, and frame
  callbacks go on a part of the scene the compositor shows. Two 1080p outputs: 17.2 to
  11.6 ms to the first frame, peak memory 20.9 to 5.4 MB.
- waysip shows a frame of the selection as solid rectangles on subsurfaces with the label
  and handles as small images, instead of repainting it on the CPU: a move costs about
  0.6 ms whatever the selection's size (a near-full selection on a 4K output took 11.5 ms).
- Every crate is version 0.1.0, wayshot and the waysip crates included (they share the
  workspace's version).

- The wayshot binary depends on wayshot-app only, which re-exports what it needs
  (`parse_slurp_geometry`, `LogicalRegion`, `CaptureError`, wayshot-core's encoding and
  file names); it no longer depends on `image`.

- waycapture-core: `Position` is generic (`Position<f64>` for a pointer between pixels;
  `i32` stays the default) and `Size` converts from a tuple. waysip-core uses both instead
  of its own `Position` and `Size`, whose `T` defaulted to `i32` (`Size` now defaults to
  `u32`).
- waysip: outputs are `waycapture-core`'s `OutputInfo` (described by `waycapture-wayland`'s
  `output::info`): `ScreenInfo` and waysip-wayland's `OutputInfo { screen, scale }` are
  gone; logical and mode sizes are `u32`.
- One slurp geometry tokenizer for both families: waycapture-core's `split_slurp_geometry`
  (with `SlurpParts`). wayshot's `-G` still takes whole pixels and no label; waysip's boxes
  still take floats and ignore a label. waysip-core's `BoxInfoError::InvalidBoxCoordsString`
  and `InvalidBoxSizeString` are now `BoxInfoError::Syntax`, so a malformed `waysip -b`
  line reads like `Invalid box: invalid geometry: expected 'x,y', got 'not'`.
- waycapture-wayland (no features needed): `shm::Layout` and `shm::Pool` make shared memory
  for `wl_buffer`s, and `connect` / `globals::missing` reach the compositor; waycapture's
  owned frame pools and waysip-wayland's surface buffers and connection use them. A frame
  whose byte size doesn't fit wl_shm's `i32` is now `Error::BufferTooSmall` up front.
- waysip-wayland `testing` runs on waycapture-wayland's headless sway: its own `Sway` is gone
  (re-exported from `waycapture_wayland::testing`), `testing::start` adds the `grim` check,
  and `screenshot`, `wait_for_change` and `input` come from the `SwayExt` trait. The shared
  harness requires sway when `WAYSHOT_LIVE_TESTS=1` or `WAYSIP_LIVE_TESTS=1`
  (`testing::live_tests_required`).
- waycapture-core and waycapture-wayland are `BSD-2-Clause AND MIT`, shipping both texts in
  their `LICENSE`, now that they hold waysip's shared geometry and Wayland code.
- waysip-wayland: outputs come from smithay-client-toolkit's `OutputState`. An output
  unplugged while the overlay shows keeps its index and last description. `Overlay::close`
  no longer destroys the xdg-outputs: they stay bound, with the outputs, until the
  connection closes.
- waysip-wayland: a surface's pixels are a smithay-client-toolkit `RawPool` instead of its
  own memfd and mapping; `memmap2` is no longer a dependency, and `rustix` only of the
  `testing` feature.
- waysip-wayland: surfaces, frame callbacks and layer surfaces are smithay-client-toolkit's
  (`CompositorState`, `LayerShell`); a layer surface's configure is now acked as it arrives
  rather than when the caller takes it.
- waysip-wayland: the seat, pointer and cursor shape are smithay-client-toolkit's
  (`SeatState`, `PointerHandler`, `CursorShapeManager`); the keyboard stays hand-written,
  reading evdev codes without xkbcommon.
- Every crate moved into `crates/`.
- `libwaysip` is renamed `waysip-app` (`use waysip_app::…`).
- The crate rules moved from `docs/CRATES.md` to `crates/README.md`.
- `crates/README.md` is the crate spec for every family (`waycapture`, `wayshot`, `waypicker`,
  `waycast`, `wayfreeze`, `waysip`); `crates/EXCEPTIONS.toml` lists where the code doesn't
  follow it yet, and the `crates` gate accepts exactly those.
- waysip's default features are `logger`; `completions` is opt-in.

### Removed

- The `completions` feature (`--completions <SHELL>`) of wayshot and waysip, with
  `clap_complete` and `clap_complete_nushell`; `--completions` is now an unknown flag (exit 2).
- CONTRIBUTING.md, CODE_OF_CONDUCT.md and `.envrc` (direnv for a Nix flake that is gone),
  left from the old repository.
- The Makefile: build with cargo; the README shows how to install the `.desktop` files that
  `kwin` builds need.
- waysip-gui-ui: `Frame`, `Label` and `Canvas::draw_frame`, the CPU-drawn frame of the
  selection, with `tokens::border_margin` and drawing over a canvas's earlier pixels.

- The frozen backdrop under waysip's overlay: waysip-core's `Image`, waysip-app's
  `BackgroundProvider` and `WaySip::with_background_provider`, and the backdrop argument
  of waysip-gui-ui's `Canvas::new` and `atoms::backdrop` (with `atoms::screenshot`).

- `waysip --freeze` and waysip's `freeze` feature, with its crates.io `libwayshot` 0.10 and
  `image` dependencies: freeze with `wayfreeze -- waysip` instead.

- waysip-wayland: `OutputInfo::logical_name` and `logical_description`, xdg-output's copies
  of `screen.name` and `screen.description` (deprecated since xdg-output v3); output panels
  show `screen.name` and `screen.description`.
- waysip, libwaysip: the `frame-limit` feature, which did nothing (redraws follow the
  compositor's frame callbacks).
- waysip, libwaysip, waysip-core: the `benchmark` feature with `--bench`, `WaySip::with_bench`,
  `Selection::with_bench` / `frame_shown` and `AreaInfo::timestamps_total`; `app::run` no
  longer takes a diagnostics writer.
- wayshot: `-g`/`--geometry`, `--geometry-foreground-color`, `--geometry-background-color`,
  the `selector` feature and libwaysip, `[base] geometry_*_color` and `[geometry]` (a config
  with them exits 2 naming the key). Select a region with `wayshot -G "$(waysip)"`.

### Fixed

- On a compositor without ext-image-copy-capture (KDE, GNOME), every binary said "bind
  error: the requested global was not found in the registry": it now names the protocol
  (`Cannot find required wayland protocol: ext_image_copy_capture_manager_v1`).
- waysip: a surface configured to a new size while the compositor held its buffer kept
  the old buffer; the new one is made at once and the old destroyed when released.

## [0.9.0] - 2026-12-09

### Removed

- Dropped legacy `wayland-cursor` fallback in `waysip-wayland`; `wp-cursor-shape-v1` is now required.

### Changed

- Never run deploy workflows on `experimental/*` branches.

## [0.8.0] - 2026-12-08

### waysip-core, waysip-gui-ui, waysip-wayland

#### Added

- Three new crates, split out of libwaysip: `waysip-core` (geometry, colours, outputs as
  plain values, the selection's state machine; no IO), `waysip-gui-ui` (the overlay drawn
  with `vello_cpu` and `parley` from plain values, `#![forbid(unsafe_code)]`) and
  `waysip-wayland` (the connection, outputs, overlay surfaces, buffers, the cursor and input
  as plain events; with `testing`, a private headless sway for live tests).

### libwaysip

#### Changed

- Split into `waysip-core` (the selection's rules, geometry, colours), `waysip-gui-ui`
  (the drawing) and `waysip-wayland` (the compositor); libwaysip runs the overlay on them
  and re-exports their types. It no longer depends on cairo, pango or the wayland crates.
- Breaking: `WaySip::with_background_provider` takes `Fn(&str) -> Option<Image>` (an
  output's name to premultiplied ARGB pixels), not a `WlOutput` and a cairo surface.
- Breaking: `ScreenInfo` no longer holds the `WlOutput`; the `state` module is gone.
- Breaking: `WaySipError` is `Wayland(..)` or `Draw(..)`, and its messages name the cause
  ("cannot connect to the compositor: ..."), not "Failed to initialize app state".
- `-d -o` tells a click from a drag by the compositor's event times, so a busy waysip no
  longer turns a click into a drag.
- Redraws follow the display: at most one frame callback is outstanding and it draws the
  latest state (a 1 s drag of 1,000 motions: 1,002 redraws before, 68 at 60 Hz).
  `frame-limit` has no effect and is kept so builds that enable it keep working.
- The cursor theme is loaded only when the compositor lacks cursor-shape.
- Startup binds initial outputs from the first registry list instead of listing the
  registry twice (2 roundtrips instead of 3).

#### Fixed

- An output hot-plugged during a selection now gets an overlay surface and can be
  selected on.
- Dropping `Overlay` without calling `close()` (including on early errors) now cleans up
  its Wayland objects instead of leaving them on a caller-kept connection.

- With several outputs, the output panel (`-o`, `-i`) named the last output instead of the
  one under the pointer.
- `-a W:H` held only while dragging: the result was the raw drag (a 100x100 drag with
  `-a 16:9` printed 100x100), and dragging left or up flipped the box.
- With `-a` and `-e`, dragging a corner handle while editing now keeps the aspect ratio.
- Predefined boxes were drawn at the wrong size (height from `end_x`; off on an output
  not at 0,0).
- With `-r`, a click without moving the pointer first canceled instead of picking the box
  under it.
- `AreaInfo::size_f` swapped the width and height.
- The size label showed the drag's start corner and a signed size, and was drawn off the
  surface near its bottom-right edge; it shows what waysip prints and stays on screen.
- A selection left its pools, outputs, pointer and keyboard on the connection, and the
  overlay mapped until the caller's next flush when the caller kept the connection.
- On a scaled (HiDPI) output the overlay was drawn at half resolution and stretched.

### waysip

#### Changed

- Release binaries are stripped of debug symbols and no longer link `cairo`, `pango`,
  `glib`, or X11 libraries (`ldd` drops from 41 to 13 shared libraries; only `fontconfig`
  remains beyond libc/libm/libgcc_s). Startup latency (`--help`) drops from 5.99 ms to
  2.03 ms (-66.2 %) and peak RSS from 9.0 MB to 4.9 MB (-45.6 %); stripped release binary
  is 5.33 MB (up from 1.88 MB with dynamic cairo/pango).
- `--freeze` converts the screenshot 4-5x faster (9.4 -> 2.2 ms at 1080p), byte for byte
  the same.
- A bad flag value (a colour, `-w`, `-a`) exits 2, like an unknown flag, not 1; the
  messages are unchanged.

#### Fixed

- Plain `waysip` (and `-a`, `-e` or `-f` without a mode) did nothing and exited 0; it
  selects an area, as with `-d` and as slurp does.
- `-c` (border and text) and `-s` (selection fill) set each other's colour.
- Esc exited 0, so `waysip && grim -g ...` went on with an empty geometry; it exits 1, as
  slurp does.
- `-a` with a zero, negative or infinite side divided by zero; it is rejected.
- `-w` with a negative or non-finite value (`NaN`, `inf`) and `-S` with a zero, negative
  or overflowing font size now exit 2 with a message instead of breaking drawing or
  overflowing pango's font scale.
- `-r` failed on slurp's box format: a label after the size, or a blank line.
- `-r` accepted non-finite (`NaN`, `inf`) coordinates or negative sizes, and `--bench`
  panicked on non-monotonic frame timestamps; both are now handled cleanly.
- `-i`'s output didn't end with a newline.
- `-r` with stdin that isn't UTF-8 panicked (exit 101); it exits 1 with
  "cannot read the boxes from stdin: ...".
- A closed stdout (`waysip | head -c0`) panicked; it is ignored.

### All crates

#### Changed

- One version for all five crates, `[workspace.package]`'s, from 0.8.0 (libwaysip was
  0.7.1, waysip 0.7.0). A `v*-libwaysip` tag publishes waysip-core, waysip-gui-ui,
  waysip-wayland and libwaysip, in that order.

#### Removed

- Removed the in-repo Nix flake (`flake.nix`, `flake.lock`) and `nix/` packaging files.

## [0.7.1-libwaysip] - 2026-11-07

### libwaysip

#### Fixed
- Fix: ensure shm buffer is in-memory by @saghen
- Fix: switch to exclusive keyboard interactivity by @saghen

[0.7.1-libwaysip]: https://github.com/waycrate/waysip/compare/v0.7.1-libwaysip...v0.7.0

## [0.7.0] - 2026-08-06

### libwaysip

#### Added

- optional **`benchmark`** feature for profiling the render/dispatch loop by [@id3v1669](https://github.com/id3v1669) in [#120](https://github.com/waycrate/waysip/pull/120).
- unit test suite covering `dispatch`, `state`, `render`, `utils` and the crate root, bringing coverage to ~80% by [@Gigas002](https://github.com/Gigas002) in [#128](https://github.com/waycrate/waysip/pull/128).

#### Changed

- redraw only the surface that actually changed instead of every output on each frame by [@id3v1669](https://github.com/id3v1669) in [#114](https://github.com/waycrate/waysip/pull/114).

### waysip

#### Added

- optional **`freeze`** feature and **`--freeze`** flag: freezes the screen while a selection is in progress by [@Gigas002](https://github.com/Gigas002) in [#123](https://github.com/waycrate/waysip/pull/123).
- **`--edit-selection`** / **`-e`** flag: after making an area/dimensions selection, shows draggable handles on the 4 corners so the rectangle can be adjusted before confirming with a hotkey (Enter by default, configurable with **`--edit-selection-key <keycode>`**); the whole rectangle can also be dragged from its interior to move it by [@Gigas002](https://github.com/Gigas002) in [#124](https://github.com/waycrate/waysip/pull/124).
- optional **`logger`** feature exposing a **`--log-level`** flag, and optional **`completions`** feature exposing **`--completions <SHELL>`** for shell completion generation by [@Gigas002](https://github.com/Gigas002) in [#116](https://github.com/waycrate/waysip/pull/116).
- unit test suite for `cli`, `freeze`, `settings` and `utils`, plus a `cli_integration` test binary, bringing coverage to ~80% by [@Gigas002](https://github.com/Gigas002) in [#128](https://github.com/waycrate/waysip/pull/128).

#### Changed

- CLI implementation refactored out of `main.rs` into focused modules (`cli`, `settings`, `utils`), and `Args` renamed to `Cli` to line up with wayshot's CLI style by [@Gigas002](https://github.com/Gigas002) in [#116](https://github.com/waycrate/waysip/pull/116).
- CI reworked: `rust.yml` replaced by a `deploy.yml` build pipeline, plus new `cargo deny` and `fmt`/`clippy` jobs by [@Gigas002](https://github.com/Gigas002) in [#116](https://github.com/waycrate/waysip/pull/116).

#### Fixed

- <kbd>Esc</kbd> now cancels an in-progress edit-selection drag instead of confirming it by [@Gigas002](https://github.com/Gigas002) in [#126](https://github.com/waycrate/waysip/pull/126).

### Infra

- new `test-coverage` CI workflow that runs the test suite against a headless `sway` session by [@Gigas002](https://github.com/Gigas002) in [#128](https://github.com/waycrate/waysip/pull/128).

[0.7.0]: https://github.com/waycrate/waysip/compare/v0.6.1...v0.7.0

## [0.6.1] - 2026-03-24

### libwaysip

#### Fixed

- `-g`/dimensions-or-output selection spinning the CPU at low frame rates by [@id3v1669](https://github.com/id3v1669) in [#113](https://github.com/waycrate/waysip/pull/113).
- selection now only reacts to input on the currently active surface, instead of every output by [@Decodetalkers](https://github.com/Decodetalkers) in [`eb99ccf`](https://github.com/waycrate/waysip/commit/eb99ccfc71c001519038d97168a7591aebb35de3).

[0.6.1]: https://github.com/waycrate/waysip/compare/v0.6.0...v0.6.1

## [0.6.0] - 2025-12-18

### libwaysip

#### Fixed

- panic when a "dimensions or output" selection didn't play the output's role correctly by [@Decodetalkers](https://github.com/Decodetalkers) in [`f2a8e9e`](https://github.com/waycrate/waysip/commit/f2a8e9e66baa5a4a0746be0c276e8a6cf6cf24c5).

#### Changed

- namespace of the layer-shell surface set to `osk` by [@Decodetalkers](https://github.com/Decodetalkers) in [`55cdf6e`](https://github.com/waycrate/waysip/commit/55cdf6e8173c2bb65981b39c1b8033d42da63408).
- "output and dimensions" mode now also renders the dimensions text overlay, matching the other selection modes by [@Decodetalkers](https://github.com/Decodetalkers) in [`07a8ecc`](https://github.com/waycrate/waysip/commit/07a8ecc075b89c309a9946c67fd7dfd817294d52).

[0.6.0]: https://github.com/waycrate/waysip/compare/v0.5.0...v0.6.0

## [0.5.0] - 2025-09-19

### libwaysip

#### Added

- slurp-style combined `-d`/`-o` mode: pick an output, then draw a region confined to it, in one interaction by [@cyrinux](https://github.com/cyrinux) in [#80](https://github.com/waycrate/waysip/pull/80).
- `-f`/aspect-ratio-locked selection support by [@id3v1669](https://github.com/id3v1669) in [#65](https://github.com/waycrate/waysip/pull/65).
- `-r` flag for selecting one of several predefined boxes/regions by [@id3v1669](https://github.com/id3v1669) in [#65](https://github.com/waycrate/waysip/pull/65).
- colors configurable for the option boxes drawn by `-r`, and a background plate behind the dimensions text so it stays readable over any wallpaper by [@id3v1669](https://github.com/id3v1669) in [#65](https://github.com/waycrate/waysip/pull/65).
- Nix dev shell for building/packaging with a nightly toolchain by [@id3v1669](https://github.com/id3v1669) in [#62](https://github.com/waycrate/waysip/pull/62).

#### Changed

- font and text layout are now cached instead of being rebuilt on every render, cutting per-frame overhead by [@id3v1669](https://github.com/id3v1669) in [#64](https://github.com/waycrate/waysip/pull/64).
- `dimensions` selection performance workaround, and `Color` changed from `Clone` to `Copy` by [@id3v1669](https://github.com/id3v1669) in [#63](https://github.com/waycrate/waysip/pull/63) and [#64](https://github.com/waycrate/waysip/pull/64).
- internal event loop timeout tuned to 8ms as the most responsive value that doesn't waste CPU by [@id3v1669](https://github.com/id3v1669) in [#65](https://github.com/waycrate/waysip/pull/65).
- `PassingData` renamed to `Style`, with a proper `Default` impl and a `hex_to_color` helper on `Color`; internal `OnceLock` globals moved onto `LayerSurfaceInfo` by [@id3v1669](https://github.com/id3v1669) in [#64](https://github.com/waycrate/waysip/pull/64).
- error handling switched from boxed errors to `thiserror` by [@id3v1669](https://github.com/id3v1669) in [#64](https://github.com/waycrate/waysip/pull/64).

#### Breaking Changes

- the global/singleton style state removed from the public API by [@Decodetalkers](https://github.com/Decodetalkers) in [`17c84d1`](https://github.com/waycrate/waysip/commit/17c84d1add5450d88dbd424067bb8336330d0a24).
  - **Migration:** pass state explicitly instead of relying on the removed globals; see `libwaysip/examples/base.rs`.
- selection API reshaped to accommodate the new modes (`-r`, `-f`, combined `-d`/`-o`) by [@Decodetalkers](https://github.com/Decodetalkers) in [`c139f55`](https://github.com/waycrate/waysip/commit/c139f556c3069118eced5e4809e4fa408d1d85ec).
  - **Migration:** update call sites to the current signatures in `libwaysip/src/lib.rs` and `waysip/src/main.rs`.

### waysip

#### Added

- `-d`/`-o` combined mode, `-f` aspect ratio, `-r` predefined boxes, and box colors exposed on the CLI by [@cyrinux](https://github.com/cyrinux) in [#80](https://github.com/waycrate/waysip/pull/80) and [@id3v1669](https://github.com/id3v1669) in [#65](https://github.com/waycrate/waysip/pull/65).

#### Fixed

- dependency on the unmaintained `atty` crate removed by [@Decodetalkers](https://github.com/Decodetalkers) in [`e2f869b`](https://github.com/waycrate/waysip/commit/e2f869bcd0fe807eca3d28ccaff0fb7c77043e62).

[0.5.0]: https://github.com/waycrate/waysip/compare/v0.4.0...v0.5.0

## [0.4.0] - 2025-05-10

Promotes `0.4.0-rc1` (below) to a stable release; no further code changes.

[0.4.0]: https://github.com/waycrate/waysip/compare/v0.4.0-rc1...v0.4.0

## [0.4.0-rc1] - 2025-05-10

### libwaysip

#### Changed

- public API tidied up across `dispatch`, `lib`, `render` and `state` ahead of the 0.4 release by [@Decodetalkers](https://github.com/Decodetalkers) in [`3acdac9`](https://github.com/waycrate/waysip/commit/3acdac9b87ff9d399e13c457df2d4b02f2055d65).

[0.4.0-rc1]: https://github.com/waycrate/waysip/compare/v0.3.0...v0.4.0-rc1

## [0.3.0] - 2025-03-24

### libwaysip

#### Changed

- edition bumped to Rust 2024 by [@Decodetalkers](https://github.com/Decodetalkers) in [`7ce9073`](https://github.com/waycrate/waysip/commit/7ce9073447b0d80d48e2b2de0ddb4a86782ac322).
- buffer/style release tracking reworked around the flash fix below by [@Decodetalkers](https://github.com/Decodetalkers) in [`00bbf19`](https://github.com/waycrate/waysip/commit/00bbf196a051e2f23fa75eaccc44715770ae7052).
- `std::mem::take` used instead of `ManuallyDrop` when releasing buffers by [@Decodetalkers](https://github.com/Decodetalkers) in [`8b50236`](https://github.com/waycrate/waysip/commit/8b5023614db4b275f708965bcbe7dde52e60d6fe).

#### Fixed

- a flashing/flicker problem during selection by [@Decodetalkers](https://github.com/Decodetalkers) in [`4163430`](https://github.com/waycrate/waysip/commit/41634307a6adcd281b43405058de956a3d0bb461).
- a just-released buffer was still considered busy, delaying the next redraw by [@Decodetalkers](https://github.com/Decodetalkers) in [`d5ce2a7`](https://github.com/waycrate/waysip/commit/d5ce2a71022796ba24ac52edf4e28e81e77cdf03).

[0.3.0]: https://github.com/waycrate/waysip/compare/v0.2.7...v0.3.0

## [0.2.7] - 2025-02-10

### libwaysip

#### Fixed

- `wl_surface` handles were never destroyed, leaking a surface per run; tightened up in two follow-up fixes by [@Decodetalkers](https://github.com/Decodetalkers) in [`6efc146`](https://github.com/waycrate/waysip/commit/6efc146b259612e1626f53de775ed5fe7707b2d2) and [#49](https://github.com/waycrate/waysip/pull/49).

[0.2.7]: https://github.com/waycrate/waysip/compare/v0.2.6...v0.2.7

## [0.2.6] - 2025-02-10

### libwaysip

#### Fixed

- the layer-shell surface was not destroyed on drop by [@Decodetalkers](https://github.com/Decodetalkers) in [`a42b724`](https://github.com/waycrate/waysip/commit/a42b724b1b31943903ffaef924cba759413d124f).

[0.2.6]: https://github.com/waycrate/waysip/compare/v0.2.5...v0.2.6

## [0.2.5] - 2025-02-10

### Changed

- dependencies updated by [@Decodetalkers](https://github.com/Decodetalkers).

[0.2.5]: https://github.com/waycrate/waysip/compare/v0.2.4...v0.2.5

## [0.2.4] - 2025-02-10

### libwaysip

#### Changed

- selection rendering performance improved by [@Decodetalkers](https://github.com/Decodetalkers) in [`0a65869`](https://github.com/waycrate/waysip/commit/0a65869ed9e3cf4bfbeca29c5d7d03e8c369ab7d).

[0.2.4]: https://github.com/waycrate/waysip/compare/v0.2.3...v0.2.4

## [0.2.3] - 2024-06-19

### libwaysip

#### Added

- support for a client-supplied Wayland connection and global list, instead of always connecting internally by [@Shinyzenith](https://github.com/Shinyzenith) in [#9](https://github.com/waycrate/waysip/pull/9).
- state and dispatch logic split into their own files for readability by [@Shinyzenith](https://github.com/Shinyzenith) in [#7](https://github.com/waycrate/waysip/pull/7).
- `SelectionType` re-exported at the crate root by [@Shinyzenith](https://github.com/Shinyzenith) in [#7](https://github.com/waycrate/waysip/pull/7).

#### Changed

- redundant application state structs removed, and the ambiguous `WaySipKind` struct renamed by [@Shinyzenith](https://github.com/Shinyzenith) in [#7](https://github.com/waycrate/waysip/pull/7).
- Cargo/CI dependencies bumped, including `actions/checkout`, `cachix/install-nix-action` and `crate-ci/typos` by [@Decodetalkers](https://github.com/Decodetalkers).

#### Fixed

- a misspelling of "dimensions" in the public API by [@Shinyzenith](https://github.com/Shinyzenith) in [`6256101`](https://github.com/waycrate/waysip/commit/625610187041dc8fb6a3abaa44927aab58882a6c).

### waysip

#### Changed

- the display name is now shown while choosing a screen by [@Decodetalkers](https://github.com/Decodetalkers) in [`83598ff`](https://github.com/waycrate/waysip/commit/83598ff90dcb40f3bf8dfc7cd7f8507783beac85).

[0.2.3]: https://github.com/waycrate/waysip/compare/v0.2.2...v0.2.3

## [0.2.2] - 2023-12-19

### libwaysip

#### Changed

- the internal `wl_output` handle is no longer exposed on the public output info, since it wasn't actionable for consumers by [@Decodetalkers](https://github.com/Decodetalkers) in [`3959636`](https://github.com/waycrate/waysip/commit/395963680c1d06bc16e7c6c0336debc5a383e74e).

[0.2.2]: https://github.com/waycrate/waysip/compare/v0.2.1...v0.2.2

## [0.2.1] - 2023-12-19

### libwaysip

#### Added

- output info now records the underlying `wl_output` handle by [@Decodetalkers](https://github.com/Decodetalkers) in [`ca430c5`](https://github.com/waycrate/waysip/commit/ca430c5729ed4dee823e0808bff592ec34fcc706).

[0.2.1]: https://github.com/waycrate/waysip/compare/v0.2.0...v0.2.1

## [0.2.0] - 2023-12-19

### libwaysip

#### Added

- point selection mode, alongside area/region selection by [@Decodetalkers](https://github.com/Decodetalkers) in [`753a905`](https://github.com/waycrate/waysip/commit/753a90526b475aec83b5397cb4c1714295331789).
- an interactive screen/output chooser by [@Decodetalkers](https://github.com/Decodetalkers) in [`f796b3f`](https://github.com/waycrate/waysip/commit/f796b3f2565076cfc454526f7b78d76f388c6c8d).
- point and width/height now returned as `i32`, matching Wayland's coordinate types by [@Decodetalkers](https://github.com/Decodetalkers) in [`615b5ff`](https://github.com/waycrate/waysip/commit/615b5ff36828206e54c84a8023c3e150c4327e82).

### waysip

#### Added

- `-o`/output-only selection mode exposed on the CLI by [@Decodetalkers](https://github.com/Decodetalkers) in [`cbf9c45`](https://github.com/waycrate/waysip/commit/cbf9c4550f06795c530701fa6be27ed58ddd64f9).

[0.2.0]: https://github.com/waycrate/waysip/compare/v0.1.1...v0.2.0

## [0.1.1] - 2023-12-18

Initial release.

### libwaysip

#### Added

- Wayland-native region and area selection built on `wlr-layer-shell`, drawn with `cairo`, as a `slurp` alternative that doesn't need a compositor-specific protocol shim.
- cursor theming via `wp-cursor-shape-manager`, falling back to a client-side cursor otherwise, by [@Decodetalkers](https://github.com/Decodetalkers) in [#3](https://github.com/waycrate/waysip/pull/3).
- selection color configurable via environment variable, with a sensible default theme when unset by [@Decodetalkers](https://github.com/Decodetalkers) in [`7ea1fab`](https://github.com/waycrate/waysip/commit/7ea1fab16a21996c4811727ca5693a3765072d6b).

### waysip

#### Added

- CLI front-end printing the selected region/point/output for use in scripts (e.g. piping into a screenshot tool).

### Infra

- CI (GitHub Actions) and a Nix development flake for building the workspace by [@Shinyzenith](https://github.com/Shinyzenith) in [`d2db6b9`](https://github.com/waycrate/waysip/commit/d2db6b9f77024a51afc50d3ea2d125ef1290722b) and [`960abd7`](https://github.com/waycrate/waysip/commit/960abd7fc1154e607c784f9d8c2dc94cfb3531ea).

[0.1.1]: https://github.com/waycrate/waysip/releases/tag/v0.1.1
[Unreleased]: https://github.com/waycrate/waysip/compare/v0.7.0...HEAD
