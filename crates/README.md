# The crates

Every crate, what it owns and what it may depend on. This is a rule: a change to it needs a
reason and the user's agreement, and lands here first. `scripts/check_crates.py` (the
`crates` gate) checks every manifest against it. The layers and why they exist:
[ARCHITECTURE.md](../docs/ARCHITECTURE.md) §1 and §14.

## Names

A crate is named `<family>-<layer>`; a bare `<family>` is a binary. No `lib` prefix. Each
crate sits in `crates/<name>/`.

| Suffix | Layer |
| ------ | ----- |
| `-core` | Domain: types, rules and ports; no IO |
| `-wayland`, `-kwin`, `-egl`, `-vulkan`, `-pipewire` | Platform: one system interface each |
| `-gui-ui` | Design system: drawing from plain values |
| `-app` | Use case: the library other programs embed |
| *(none)* | Binary: command line, config, output |

A family has a crate for a layer only when it has code for that layer.

## Dependency rules

1. Inside a family, dependencies point down: binary → `-app` → `-gui-ui` and platform
   crates → `-core`. A binary depends on its `-app` only.
2. Code is never duplicated. Across families, a crate may use the `waycapture` crates,
   which hold everything the families share; nothing else.
3. Everything optional sits behind a Cargo feature, and a crate depends on another with
   `default-features = false` and only the features it needs: `waysip` uses `waycapture-*`
   without any capture code.
4. Binaries never depend on each other; they combine through the shell:
   `wayshot -G "$(waysip)"`, `wayfreeze -- sh -c 'wayshot -G "$(waysip)"'`,
   `waypicker "$(waysip -p)"`.
5. Ports, the traits platform crates implement, live in the family's `-core`.
6. Wayland: standard protocols (`wayland`, `wp`, `xdg`, `ext`) only, with no wlr
   fallback. A wlr protocol is used only where no standard one exists: layer-shell
   (`wayfreeze-wayland`, `waysip-wayland`); in tests only, wlr virtual-pointer and
   virtual-keyboard-v1 from `wayland-protocols-misc` (`waysip-wayland`'s `testing`).
7. A compositor's own API is used only where it offers no standard one, behind a feature
   named after it: KDE's `kwin` (`waycapture-kwin`, and `zkde_screencast` in
   `waycast-wayland`).

## The graph

Arrows point from a crate to what it may depend on.

```mermaid
flowchart TD
    waysip --> waysip_app
    waysip_app --> waysip_core
    waysip_app --> waysip_gui_ui
    waysip_app --> waysip_wayland
    waysip_gui_ui --> waysip_core
    waysip_wayland --> waysip_core
    waysip_wayland --> waycapture_wayland
    waysip_core --> waycapture_core
```

## Who owns what

| Crate | Owns | Never |
| ----- | ---- | ----- |
| `waysip-core` | Colours and the style, the selection's state machine, parsing boxes, over `waycapture-core`'s geometry | IO, Wayland, drawing |
| `waysip-gui-ui` | The overlay's look, drawn with `vello_cpu` and `parley` from plain values | Wayland, the selection's rules |
| `waysip-wayland` | One overlay surface per output, the cursor, input as plain events, over `waycapture-wayland`'s connection, outputs and shm pools; with `testing`, virtual-pointer input on `waycapture-wayland`'s headless sway | Drawing, the selection's rules |
| `waysip-app` | The selector as a library (`WaySip`) over the platform's ports | Wayland protocol code, drawing |
| `waysip` | CLI; prints the selected region | Freezing |

The `waycapture-*` crates live in their own repository, https://github.com/gigas002/waycapture, and come in as a git
dependency on its `master` branch (pinned by `Cargo.lock`): the graph and the table
name them, and the `crates` gate checks their use like a workspace crate's.


## Licenses

Each crate has its own license, set in its `Cargo.toml` (never inherited from the
workspace) and shipped as `LICENSE` in its folder, so it can move to its own repository.

- A crate takes the license of the code it came from: libwayshot's BSD-2-Clause, wayshot's
  GPL-3.0-or-later, waysip's MIT.
- Code under different permissive licenses in one crate: all of them, as an SPDX `AND`
  expression (`BSD-2-Clause AND MIT`), with every text shipped.
- Copyleft wins: a crate containing GPL code, or depending on a GPL library, is
  GPL-3.0-or-later.
- New code takes its family's license.

| Crate | License | From |
| ----- | ------- | ---- |
| `waysip-*` | MIT | waysip |

## The rules

<!-- crates:begin -->
| Crate | Depends on | Tests also use | Restricted dependencies |
| ----- | ---------- | -------------- | ----------------------- |
| `waysip-core` | `waycapture-core` |  |  |
| `waysip-gui-ui` | `waysip-core` |  | `parley`, `vello_cpu` |
| `waysip-wayland` | `waysip-core`, `waycapture-wayland` | `waysip-wayland`, `waycapture-wayland` | `smithay-client-toolkit`, `wayland-client`, `wayland-protocols`, `wayland-protocols-misc`, `wayland-protocols-wlr` |
| `waysip-app` | `waysip-core`, `waysip-gui-ui`, `waysip-wayland` | `waysip-wayland` |  |
| `waysip` | `waysip-app` | `waysip-wayland` | `clap`, `toml`, `tracing-subscriber` |
<!-- crates:end -->

- **Depends on**: the workspace crates a crate may use. **Tests also use**: what its
  `[dev-dependencies]` may add. Anything else is an error.
- **Restricted dependencies** decide a display protocol, a GPU API, a command line, a file
  format or a backend; each may appear only in the crates that list it. Every other library
  is free to use by the rules of ARCHITECTURE.md §10. The restricted libraries:
  <!-- restricted:begin -->
  `ash`, `clap`, `dialoguer`, `dirs`, `drm`, `gbm`, `gl`, `image`, `jpegxl-rs`, `jxl-encoder`, `notify-rust`, `parley`, `pipewire`, `r-egl`, `r-egl-wayland`, `serde_json`, `smithay-client-toolkit`, `toml`, `tracing-subscriber`, `vello_cpu`, `wayland-backend`, `wayland-client`, `wayland-protocols`, `wayland-protocols-misc`, `wayland-protocols-plasma`, `wayland-protocols-wlr`, `zbus`
  <!-- restricted:end -->
- The table lists what is allowed, not what is used.
- [EXCEPTIONS.toml](EXCEPTIONS.toml) lists where the code doesn't follow these rules yet;
  the gate accepts exactly those entries and fails on any it no longer needs.

**Headless first**: everything runs without a desktop session in unit tests, through pure
domain logic and ports with hand-written fakes.

