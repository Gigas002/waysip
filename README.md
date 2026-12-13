# waysip

Area selector for Wayland compositors, like slurp.

It builds on [waycapture](https://github.com/gigas002/waycapture), a git dependency
on its `master` branch.

## Crates

- [`waysip-core`](crates/waysip-core/README.md)
- [`waysip-gui-ui`](crates/waysip-gui-ui/README.md)
- [`waysip-wayland`](crates/waysip-wayland/README.md)
- `waysip-app`
- `waysip`

What each owns and may depend on: [crates/README.md](crates/README.md).

## Related repositories

- [waycapture](https://github.com/gigas002/waycapture): Screen capture for Wayland compositors: geometry, ext-image-copy-capture, KWin.
- [wayshot](https://github.com/gigas002/wayshot/tree/experimental/ng): Screenshot tool for Wayland compositors implementing ext-image-copy-capture-v1.
- [waypicker](https://github.com/gigas002/waypicker): Color picker for Wayland compositors implementing ext-image-copy-capture-v1.
- [waycast](https://github.com/gigas002/waycast): Screencast for Wayland compositors: raw frames or a PipeWire stream.
- [wayfreeze](https://github.com/gigas002/wayfreeze): Freezes the screen of a Wayland compositor while a command runs.
