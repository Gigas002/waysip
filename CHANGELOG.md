# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0] - 2026-12-14

### Added

- waysip reads `font` and `font_size` from `$XDG_CONFIG_HOME/waysip/config.toml`
  (`~/.config/waysip/config.toml`); `-F` and `-S` win over it. An unknown key or a bad value
  exits 2 naming it.

### Changed

- Dependency requirements name only the major version (`clap = "4"`, not `"4.6"`).
- On waycapture 0.2, whose API names no consumer (`CaptureConnection`, …). Live tests run
  when `WAYCAPTURE_LIVE_TESTS=1` (was `WAYSHOT_LIVE_TESTS` or `WAYSIP_LIVE_TESTS`).

## [0.1.1] - 2026-12-13

### Fixed

- Every crate takes `repository` (which named the old upstream repository) and `homepage` from the workspace, and the binary's crate its description; the unused `authors` and `keywords` left the workspace, so Cargo no longer warns about unused `workspace.package` fields.

## [0.1.0] - 2026-12-13

First release of this waysip, split from wayshot's monorepo (`experimental/monorepo`,
598cf66). It continues waysip 0.9 over [waycapture](https://github.com/gigas002/waycapture)
and smithay-client-toolkit.

### Added

- `-F` takes a font file's path as well as a family: that file is the only font loaded
  (first label 31.7 to 4.9 ms).
- Drawing at the compositor's fractional scale (`wp_fractional_scale_v1`).

### Changed

- The selection is shown as solid rectangles on subsurfaces, with the label and handles as
  small images, instead of repainted on the CPU: a move costs about 0.6 ms at any size.
- Faster start: two 1080p outputs 17.2 to 11.6 ms to the first frame, peak memory 20.9 to
  5.4 MB.
- `libwaysip` is renamed `waysip-app`; outputs and geometry are waycapture-core's.
- Default features: `logger`.

### Removed

- `--freeze` and the frozen backdrop: use `wayfreeze -- waysip`.
- `--completions`, `--bench`, the `frame-limit` feature, CONTRIBUTING.md and
  CODE_OF_CONDUCT.md.

### Fixed

- Errors name a missing protocol.
- A surface configured to a new size while the compositor held its buffer kept the old
  buffer.
