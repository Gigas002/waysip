# Decisions

Why wayshot is the way it is. One entry per decision: dependencies above all
(ARCHITECTURE.md §10.2), but also layouts, formats and trade-offs a newcomer would
question. Newest last. When a decision is reversed, add a new entry and point the old one
to it; don't delete history.

Format:

```markdown
## <YYYY-MM-DD> <short title>

**Decision**: <what>. **Why**: <the reason, the constraint>. **Alternatives**: <what else
was considered, and why not>. **Cost**: <weight, binary size, lock-in>, if any.
```

---

## 2026-12-07 The rust template's rules, docs and gates

**Decision** (the user, through the QA selector): waysip takes the rust template's
architecture (ARCHITECTURE.md), crate rules (CRATES.md, checked by
`scripts/check_crates.py`), scripts and quality gates, and its agent docs. The crates stay
at the repository root. **Why**: the same rules and checks as the owner's other Rust
projects, and a structure where the overlay's logic is tested without a compositor.
**Alternatives**: keeping waysip's own layout (no layer rules, no crate gate). **Cost**: a
refactor (ARCHITECTURE.md §0, docs/PLAN.md).

## 2026-12-07 The target crates

**Decision** (the user): the domain (geometry, the selection, box parsing) moves into a new
headless `waysip-core`; the Wayland connection into a platform crate, `waysip-wayland`; the
drawing into a design system, `waysip-gui-ui`. `libwaysip` keeps its name and `WaySip` and
becomes the overlay as a library: the loop over the platform's ports and the selector
screen. Its public API may change; the version says so. **Why**: wayshot's `selector`
feature runs a selection through `libwaysip::WaySip`, so the overlay has to stay a library;
keeping the name keeps wayshot's dependency. **Alternatives**: a headless `libwaysip` and a
new overlay crate (wayshot and every other user would change crates); the template's
layers inside the existing two crates (no compiler-checked boundaries); keeping the API
with a facade (code kept only for compatibility).

## 2026-12-07 CI: the template's workflows in an Arch container

**Decision** (the user): the template's build, lint (fmt, crates, clippy), test (three
levels, then coverage), doc, typos and deny workflows replace waysip's check workflows;
`deploy_libwaysip.yml`, `deploy_waysip.yml` and the Nix flake stay (the Nix flake was
dropped on 2026-12-08; see below). Jobs that compile run in
`archlinux:latest`, as before, for cairo, pango and wayland (replaced by `fontconfig` in
the 2026-12-08 `vello_cpu`/`parley` switch below). **Why**: CI runs the same
commands as `scripts/gates.sh`, so a green gate locally means a green CI. **Alternatives**:
keeping the old workflows and adding the crates gate (CI and the gates would drift).

## 2026-12-07 `unsafe` denied, not forbidden

**Decision**: the workspace denies `unsafe_code` instead of forbidding it, and the one
`unsafe` block, mapping the overlay's shared-memory file, allows it in place with its
safety reason. **Why**: the compositor reads the overlay from that memory, and mapping a
file is `unsafe` in Rust. **Alternatives**: `forbid` (impossible with the mapping);
`std::fs::File` writes instead of a mapping (a copy of every frame).

## 2026-12-07 Live tests start their own headless sway

**Decision**: the tests that need a compositor are integration tests
(`libwaysip/tests/live.rs`, `waysip/tests/live.rs`) that start a private headless sway
each (pixman, their own runtime directory, at most one per two CPUs across test
processes) and drive it with a virtual pointer (`wayland-protocols-wlr`) and a virtual
keyboard (`wayland-protocols-misc`, a new test-only dependency from the same Smithay
project as `wayland-protocols`). They replace tests that connected to whatever compositor
`WAYLAND_DISPLAY` named, which on a desktop is the user's session; CI starts no
compositor of its own now and sets `WAYSIP_LIVE_TESTS=1` so missing tools fail instead of
skipping. **Why**: tests must never touch the user's session (ARCHITECTURE.md §7.3), and
real selections, Esc and the overlay leaving the screen are only proven against a real
compositor. **Alternatives**: keeping the tests on `WAYLAND_DISPLAY` (they would draw on
and screenshot the user's desktop); `#[ignore]` (CI would never run them). **Cost**: sway
and grim to run them; skipped without.

## 2026-12-07 The live tests' fake compositor is `waysip-wayland`'s `testing` feature

**Decision**: the private headless sway, the virtual pointer and keyboard and `grim`
(the tests' copies of `tests/common` in libwaysip and waysip) move to
`waysip_wayland::testing`, behind a `testing` feature that the crates' tests enable;
`wayland-protocols-misc` and `tempfile` become its optional dependencies.
**Why**: it is the fake for the platform's port, and a fake other crates' tests need is
public in the crate that owns the port (ARCHITECTURE.md §7.7); two copies of 360 lines
would drift. **Alternatives**: a separate test-support crate (one more crate for one
module); the copies. **Cost**: a feature that only tests use.

## 2026-12-07 Click or drag by the compositor's event times

**Decision**: with `-d -o` (`DimensionsOrOutput`), a press and release less than 250 ms
apart (and less than 5 px) is a click and selects the output; the time between them is
taken from the compositor's event timestamps (`waysip_core::Selection::button_released`),
not from waysip's clock when it reads the events. **Why**: the domain has no clock
(ARCHITECTURE.md §1.1), tests drive it with exact times, and a waysip busy drawing can no
longer turn a click into a drag; the golden sessions had to replace a press and release
with a single click for exactly that reason. **Alternatives**: an injected clock port
(still measures when waysip reads, not when the user clicked). **Cost**: none seen; the
thresholds are unchanged.

## 2026-12-07 `BackgroundProvider` takes plain pixels by output name

**Decision**: `WaySip::with_background_provider` takes `Fn(&str) -> Option<Image>`: an
output's name to a `waysip_core::Image` of premultiplied ARGB pixels. It took
`Fn(&WlOutput, &str) -> Option<cairo::ImageSurface>`. **Why**: callers (waysip's
`--freeze`, wayshot) shouldn't need cairo or wayland-client to hand over a screenshot, and
libwaysip no longer depends on either; the `WlOutput` was unused. **Alternatives**:
re-exporting cairo's surface type (ties the public API to cairo's version). **Cost**: a
breaking change of libwaysip's API, in the minor version bump planned (docs/PLAN.md).

## 2026-12-07 waysip has no config file

**Decision**: waysip's `settings/` resolves the flags over the built-in defaults; there is
no config file. **Why**: waysip never had one, slurp has none, and a selection tool is
called from scripts and keybindings that pass the flags they want; adding one is a
feature, not part of the refactor (docs/PLAN.md). **Alternatives**: the template's TOML
config. **Cost**: a user who wants other colours everywhere sets them in each binding.

## 2026-12-07 Bad flag values exit 2

**Decision**: a colour that isn't `#rrggbbaa`, a `-w` that isn't a number and a bad `-a`
exit 2, with the same messages; a canceled or failed selection still exits 1. **Why**:
they are usage errors, which exit 2 (ARCHITECTURE.md §4.3), as clap's own (an unknown or
conflicting flag) already did; a script can tell a typo from an Esc. **Alternatives**:
keeping 1. **Cost**: a script that compared the code to 1 for a bad value sees 2.

## 2026-12-08 Switch `waysip-gui-ui` from cairo/pango to `vello_cpu` and `parley`

**Decision** (the user): replace `cairo-rs`, `pango` and `pangocairo` in `waysip-gui-ui`
with pure-Rust `vello_cpu` (`0.5`, `std` + `text` + `u8_pipeline`, `#![forbid(unsafe_code)]`)
and `parley` (`0.14`, font discovery via `fontique`/`fontconfig`). `DrawError` becomes a
crate-owned enum instead of re-exporting `cairo::Error`; CI and Nix drop `cairo`, `pango`,
and `glib` in favour of `fontconfig` (plus `ttf-dejavu` in CI tests). **Why**: eliminates
the C/GObject/X11 shared-library stack (`ldd` drops from 41 `.so`s to 13 — no `libcairo`,
`libpango`, `libglib`, `libX11`, `libxcb`, `libpixman` or `libsystemd`), removes all FFI
from the design-system crate, and cuts CLI startup latency by 66 % (`5.99 → 2.03 ms`,
`--help` median, 30 interleaved runs) and peak RSS by 46 % (`9.0 → 4.9 MB`).
**Alternatives**: keeping cairo/pango (smaller binary, 1.88 MB, but 41 dynamic C libraries
and FFI); `tiny-skia` + `cosmic-text` (older stack, separate ecosystem from Linebender's
`kurbo`/`peniko`/`parley`/`vello_cpu`). **Cost**: stripped release binary grows from
1.88 MB to 5.33 MB because vector rasterization, shaping (`harfrust`), and Unicode tables
(`icu_*`) are statically linked, and `vello_cpu`/`parley` are still pre-1.0 (`0.5` / `0.14`).

## 2026-12-08 Drop Nix flake and packaging

**Decision** (the user): remove `flake.nix`, `flake.lock`, `nix/package.nix`, and
`nix/shell.nix`. **Why**: avoids maintaining Nix packaging and lockfiles in-repo alongside
upstream nixpkgs. **Alternatives**: keeping `nix/` in-repo. **Cost**: Nix users build from
nixpkgs or Cargo directly.

## 2026-12-08 The rust template's rules, docs, gates and target crates

**Decision** (the user, through the QA selector): wayshot adopts the rust template's
architecture (`docs/ARCHITECTURE.md`), crate rules (`docs/CRATES.md`, checked by
`scripts/check_crates.py`), scripts, quality gates and agent docs. The crates stay at the
repository root: headless domain logic (`wayshot-core`, BSD-2-Clause), Wayland screen
capture platform (`libwayshot`, BSD-2-Clause, depending on `wayshot-core`, with a
`testing` feature for private headless sway live tests), and the CLI frontend (`wayshot`,
GPL-3.0-or-later). **Why**: compiler-enforced boundary between pure geometry/transform/pixel
logic and Wayland IO, matching `waysip` and the owner's other Rust projects, while keeping
`libwayshot`'s name and role for downstream callers. **Alternatives**: splitting out an
additional `wayshot-wayland` crate (heavy boilerplate around tightly coupled SHM/dmabuf/EGL
frame lifecycles); keeping only two crates (no compiler-enforced domain boundary).
**Cost**: publishing `wayshot-core` before `libwayshot`.

## 2026-12-08 Keep `libwaysip` on crates.io `0.7`

**Decision** (the user, through the QA selector): `wayshot`'s `selector` feature stays on
crates.io `libwaysip = "0.7"` until `libwaysip` 0.8 is published. **Why**: keeps `wayshot`
standalone, CI-reproducible, publishable, and `cargo deny` clean (`unknown-git = deny`).
**Alternatives**: temporary local path dependency on `../waysip/libwaysip`. **Cost**:
adopting `libwaysip` 0.8's API waits for a follow-up bump after 0.8 is published.

## 2026-12-08 CLI conventions, PNG default level 3, and default Cargo features

**Decision** (the user, through the QA selector): adopt template CLI conventions (exit code
2 for bad usage and bad config files; add `--no-config`), keep default PNG compression
level 3 (3.5–4.3× faster on photos for ~3 % larger files), and keep `wayshot`'s existing
default Cargo features (all formats + `selector`, `clipboard`, `color_picker`,
`completions`, `logger`, `notifications`) while passing all three gate levels.
**Why**: consistency with `waysip` and ARCHITECTURE.md §3.3/§4.3 without breaking packagers
or `cargo install wayshot` users. **Alternatives**: dropping `avif`/`jxl` from default
features; keeping exit code 1 for bad config. **Cost**: default builds still include `avif`
(`rav1e`, which requires the `paste` RUSTSEC-2024-0436 ignore in `deny.toml`) and `jxl`.

## 2026-12-08 Drop Nix flake, packaging, and CI workflow

**Decision** (the user): remove `flake.nix`, `flake.lock`, `nix/` (`package.nix`,
`shell.nix`, `module.nix`, `INSTALL.md`), and `.github/workflows/nix.yml`. **Why**: avoids
maintaining Nix packaging, modules, and CI checks in-repo alongside upstream nixpkgs.
**Alternatives**: keeping `nix/` and `nix.yml` in-repo. **Cost**: Nix users build from
nixpkgs or Cargo directly.

## 2026-12-12 Import waysip into the wayshot workspace

**Decision** (the user): waysip's crate folders (`waysip`, `libwaysip`, `waysip-core`,
`waysip-gui-ui`, `waysip-wayland`) come in with their history through an `ours` merge of
waysip's `experimental/audit` and `git read-tree --prefix`, at the repository root beside
wayshot's crates. They keep their own version (`0.9.0`), license (MIT), authors, repository
and keywords, set in each manifest; `edition` and lints come from the workspace. The
workspace adds `waysip-core`, `waysip-gui-ui`, `waysip-wayland`, `parley`, `vello_cpu` and
`wayland-protocols-misc`. Dependencies whose waysip spelling differs from the workspace's
stay in the crate's own manifest: `libwaysip` (wayshot still uses crates.io 0.7),
`libwayshot` (waysip's `--freeze` uses crates.io 0.10), `tracing` without default features,
`wayland-protocols` and `wayland-protocols-wlr` without default features. `waysip` and
`libwaysip` lose `readme` (waysip's root README isn't imported). **Why**: one workspace
for the shared capture and selection code (crates/README.md, later). **Alternatives**: a
plain copy without history; git subtree (same result, extra tool). **Cost**: two crates
named `libwaysip` and two named `libwayshot` in `Cargo.lock` until wayshot and waysip stop
using the crates.io releases.

## 2026-12-12 wayshot selects nothing

**Decision** (the user): wayshot only captures. Interactive selection (`-g`, the selector
colours, `--no-freeze`, the `selector` and `color_picker` features, `--color`, libwaysip) and
the config keys that served it (`[base] freeze`, `[base] geometry_*_color`, `[geometry]`)
leave it; a config that still has them exits 2 naming the key. A region comes from
`wayshot -G "$(waysip)"`. **Why**: one program per job, combined through the shell
(crates/README.md, later); waysip is now in this workspace. **Alternatives**: keeping
`-g` as a wrapper around libwaysip (two ways to do one thing, and wayshot keeps a GUI
dependency). **Cost**: users of `-g` and `--color` change their bindings.

## 2026-12-12 Smaller default features

**Decision** (the user): wayshot builds `jpeg`, `webp`, `jxl` and `logger` by default;
`pnm`, `qoi`, `avif`, `completions` and `notifications` are opt-in. waysip builds `logger`
by default; `completions` is opt-in. **Why**: the formats people use and logging are what
a default build needs; AVIF (rav1e), notifications (D-Bus) and completions add build time
and dependencies most users don't need. **Alternatives**: everything on by default (the
old behaviour: slow builds, large binary). **Cost**: packagers who want the rest enable it.

## 2026-12-12 waysip without `frame-limit` and `benchmark`

**Decision** (the user): remove waysip's `frame-limit` feature (it did nothing: redraws
follow the compositor's frame callbacks) and the `benchmark` feature with `--bench`,
`src/bench`, `WaySip::with_bench`, `Selection::with_bench` / `frame_shown`,
`AreaInfo::timestamps_total` and `app::run`'s diagnostics writer. **Why**: dead or
developer-only code in the public API; startup and frame times are measured with
`scripts/measure.py` instead. **Alternatives**: keeping `benchmark` off by default (still
API surface behind a feature). **Cost**: none for users; `AreaInfo` loses a field.

## 2026-12-12 Crates in `crates/`, renamed for the families

**Decision** (the user): every crate moves into `crates/`; `wayshot-core` becomes
`waycapture-core`, `libwayshot` becomes `waycapture-wayland` and `libwaysip` becomes
`waysip-app`; `docs/CRATES.md` becomes `crates/README.md`; `deploy_libwayshot.yml` becomes
`deploy_waycapture.yml`, run by `v*-waycapture` tags. waysip's `--freeze` keeps crates.io
`libwayshot` 0.10 under its old name. **Why**: crates are named `<family>-<layer>`
(crates/README.md); `waycapture` is the family every tool shares. **Alternatives**:
keeping the old names (they say "wayshot" for code waysip and others use). **Cost**: new
crate names on crates.io; dependents change their `use` lines.

## 2026-12-12 A license per crate

**Decision** (the user): each crate sets its license in its own `Cargo.toml`, never
inherited, and ships it as `LICENSE` in its folder: BSD text from `LICENSE-BSD`, GPL from
`LICENSE-GPL`, MIT from waysip's `LICENSE`. The rules are in crates/README.md's Licenses
section. `waycapture-core` and `waycapture-wayland` hold only libwayshot's and wayshot-core's
code today, so they stay `BSD-2-Clause`; they become `BSD-2-Clause AND MIT`, shipping both
texts, in the commit that moves waysip's shared code into them. **Why**: each family moves
to its own repository later and must carry its license. **Alternatives**: one license at
the root (wrong once crates are published or split). **Cost**: a license file per crate.

## 2026-12-12 smithay-client-toolkit for the Wayland crates

**Decision** (the user, crates/README.md Next 1): `smithay-client-toolkit = { version =
"0.21", default-features = false }` (released 2026-07-23, MIT) under the `*-wayland`
crates, replacing hand-written registry, output and shm code; no sctk features added.
Settled with the user: `waycapture-wayland` first (connection → outputs → shm pools →
capture), then `waysip-wayland`; breaking public API changes are allowed; acceptance is
the existing live tests plus new output-hotplug live tests. The freeze (layer-shell) code
was left to my judgment: it stays on raw wayland-client, since Next 2 moves it out of
`waycapture-wayland` into `wayfreeze-wayland`, where it is rewritten anyway.
**Why**: sctk keeps outputs current (hotplug), and removes protocol bookkeeping we would
otherwise keep and test ourselves. **Alternatives**: keep raw wayland-client (more code,
no hotplug). **Cost**: one dependency tree (with no features, sctk still pulls
wayland-cursor, wayland-csd-frame, cursor-icon, xkeysym, log and
wayland-protocols-experimental).

## 2026-12-12 sctk in waysip-wayland: outputs, and what stays hand-written

**Decision** (mine, within the user's Next 1): `waysip-wayland`'s outputs come from sctk's
`OutputState`. Its xdg-outputs belong to sctk, which has no way to destroy them, so
`Overlay::close` leaves them bound until the connection closes (as it already left the
outputs and the seat); the overlay itself still goes off screen at once. An output
unplugged mid-selection keeps its index and last description, so surface indices stay
valid. The keyboard stays hand-written: sctk's keyboard module needs its `xkbcommon`
feature, and Next 1 adds no sctk features; waysip only needs evdev key codes.
`OutputInfo::logical_name` and `logical_description` are gone: xdg-output's name and
description are deprecated since v3 and equal `wl_output`'s, and sctk keeps one of each.
**Why**: the same output bookkeeping as waycapture-wayland, from one library.
**Alternatives**: keep the hand-written registry and xdg-output code (more code to test).
**Cost**: two xdg-output objects per output outlive the overlay on a kept connection.

## 2026-12-12 waysip-wayland's layer surfaces on sctk: configures acked on arrival

**Decision** (mine, within Next 1): `waysip-wayland`'s surfaces and layer surfaces are
sctk's, and sctk acks a layer surface's configure when it dispatches it, before the caller
takes the event. waysip made every request when the caller took the event; acks are now the
one exception, documented in the crate. **Why**: the ack only promises that the next commit
applies that configure; waysip already committed its old buffer after an ack while the
compositor held the new one, so the window where an older-size buffer can follow an ack
merely starts earlier. The live tests (configure, resize, hot-plug, unplug) pass unchanged.
**Alternatives**: keep the hand-written layer-shell code to keep the strict order.
**Cost**: the order guarantee has an exception.

## 2026-12-12 Next 2 (split to the spec): what the user settled

**Decision** (the user, QA selector, crates/README.md Next 2):
- Next 2 ends with three `EXCEPTIONS.toml` entries left, each naming the step that removes
  it: `waycapture-kwin` missing (Next 5), `gl` and `r-egl-wayland` in the EGL code (Next 4)
  and `waycast-vulkan` missing (added only if needed).
- `waypicker [-f plain|hex|hexalpha|rgb|rgba|hsl] [X,Y]`: the old `wayshot --color`
  formats; the point comes from the argument, or from stdin without one
  (`waysip -p | waypicker`).
- `waycast-pipewire` passes dmabufs through untouched and, when the compositor offers only
  shm, publishes the shm frames as PipeWire memfd buffers, never converted.
- waypicker, wayfreeze and waycast get a README and `--help`; no man pages or completions.
- Every crate is version 0.1.0, wayshot and waysip included, although crates.io has
  wayshot 1.7.1 and waysip 0.7.0: publishing isn't planned for now.
- The family keeps the name `waycast` though crates.io's `waycast` is an unrelated crate.
- The deploy workflows are left as they are (the repository is split later), though
  `deploy_wayshot.yml` publishes only `wayshot`.
**Why**: the user's answers.
**Cost**: `cargo install wayshot` / `waysip` keep installing the published 1.7.1 / 0.7.0;
`deploy_wayshot.yml` can't release until it publishes `wayshot-core` and `wayshot-app`
first; waycast needs another crates.io name before it is ever published.

## 2026-12-12 One headless sway harness, either family's live-test variable

**Decision** (mine, within Next 2): waysip-wayland's `testing` keeps only what waysip adds
(output layouts, `grim`, virtual input, as the `SwayExt` trait) over
`waycapture_wayland::testing::Sway`. The shared harness treats sway as required when
`WAYSHOT_LIVE_TESTS=1` or `WAYSIP_LIVE_TESTS=1`. **Why**: one harness, as the spec asks,
without changing the variables CI and each crate's docs already use. **Alternatives**: one
new family-neutral variable (CI, docs and habits change for no gain). **Cost**: a family
added later appends its variable to `live_tests_required`.

## 2026-12-13 wayfreeze prints `ready` only when it runs no command

**Decision** (the user, QA selector, step D of Next 2): `wayfreeze -- cmd` freezes, runs
`cmd` and prints nothing of its own; plain `wayfreeze` freezes until it is killed or its
stdin closes, and prints `ready` on stdout once frozen. **Why**: the child inherits
stdout, so a `ready` line would corrupt its output (`wayshot --stdout`, waysip's geometry);
with a command, its start is the signal. Non-error output never goes to stderr.
**Alternatives**: `ready` on stderr (non-error output on stderr); never print it (nothing
for a script that isn't wayfreeze's child); always on stdout (corrupts the child's
output). **Cost**: one more mode to build and test.

## 2026-12-13 At most two GPU-rendered sways run at once in live tests

**Decision** (the user's, QA selector): the test harness serializes GPU sways through
machine-wide lock files (`GPU_SLOTS` = 2), on top of the one-sway-per-two-CPUs slots.
**Why**: a stress run starting about 100 GPU sways at once crashed the NVIDIA GPU
(`NV_ERR_RESET_REQUIRED`, a reboot to recover). **Alternatives**: stress without GPU tests
(no flakiness check for them); no change (the crash can recur). **Cost**: GPU tests queue,
so stress runs take a few minutes longer.

## 2026-12-13 The rest of the plan: order, fonts, Vulkan, a JPEG XL benchmark, an audit

**Decision** (the user's, QA selector and their message): the `gbm` fork (now Next 5)
comes before KDE (now Next 6); a full audit (Next 7) ends the work before the split.
waysip gets a `font` config key (a family name or a path) that loads only that font;
without it the default font is found lazily. `waycast-vulkan` is built on `ash` from git
(Next 4), although EGL already reads back GPU frames. `jxl-encoder` and `jpegxl-rs` are
benchmarked; the numbers are recorded and the default encoder stays. **Why**: the user's
priorities. **Alternatives** asked: font config only / lazy loading only; leaving
`waycast-vulkan` missing; switching the JPEG XL default on the numbers. **Cost**: a git
dependency (`waycast-vulkan` can't be published until an `ash` release).

## 2026-12-13 Capturing all outputs at once: measured, not adopted

**Decision** (mine, Next 3): `capture_frames` keeps capturing one output after another.
**Why**: a version with one event queue per output (every session asked for its
constraints, then every frame captured, then all awaited) made no difference on a
private headless sway, 1920x1080 outputs, `screenshot_all` (`scripts/measure.py`):
1 output 78.3 → 78.2 ms (5 shots), 4 outputs pixman 121.1 → 120.4 ms, 4 outputs GPU
104.9 → 103.4 ms; per shot 24.8 → 24.4 ms. The time is the compositor copying pixels on
its one thread, which overlapping requests can't shorten. **Alternatives**: keep it for
compositors that hold a capture until the output's next vblank (not measurable here).
**Cost**: none; it can come back with numbers from such a compositor.

## 2026-12-13 waysip's overlay needs viewporter, single-pixel buffers and subsurfaces

**Decision** (mine, Next 3): the overlay binds `wl_subcompositor`, `wp_viewporter` and
`wp_single_pixel_buffer_manager_v1`, and fails to start without them, as it does without
layer shell. Buffers are shown at the output's logical size by a viewport (no
`wl_surface.set_buffer_scale`), and a frame of the selection is solid rectangles on
subsurfaces plus small images (label, handles). **Why**: moving a selection then moves
subsurfaces instead of repainting it on the CPU (10.7 ms a move for a near-full 4K
selection before). Every compositor with wlr-layer-shell that waysip runs on (wlroots
0.16+, KWin, Hyprland, niri, COSMIC) has all three. **Alternatives**: keep the CPU path as
a fallback (two ways to draw a frame to test and keep alike). **Cost**: a compositor with
layer shell but without them can't run waysip.

## 2026-12-13 waysip's fractional scale, and scenes in whole logical pixels

**Decision** (mine, Next 3): the overlay binds `wp_fractional_scale_manager_v1` when the
compositor has it and draws each canvas at the surface's preferred scale (buffer size =
logical size x scale, rounded, shown by the viewport); without it, the output's integer
scale. A canvas made again (new size or scale) is made at once, the old buffer destroyed
when the compositor releases it, and `Event::Redraw` asks the caller to draw again. A
scene's rectangles are rounded to whole logical pixels (subsurface positions and viewport
destinations are integers), and the handles are sprites drawn over the scene, so a
translucent border colour now shows under a handle instead of being replaced by it.
**Why**: the plan's Next 3 item; integer scale 2 on a 1.5 output drew 78 % more pixels
and was scaled down blurry. **Alternatives**: wait for the old buffer's release before
making a new one (the compositor keeps an attached buffer, so that never came: the
resize case had that bug). **Cost**: a selection edge sits on a logical pixel, so at
scale 1.5 it moves in steps of 1.5 output pixels.

## 2026-12-13 waysip's "font config key" is `-F`, which takes a path

**Decision** (mine, applying the user's QA answer "config font + lazy default"): waysip
has no config file, so the font key is its existing `-F` option (and
`WaySip::with_font_name`): a family name as before, or a font file's path, told apart by
a `/`. A path loads that file alone into its own font collection (no system font
discovery); a path that isn't a file is a usage error naming it, and a file that can't
be parsed falls back to the system's sans-serif. Without a path the system's fonts are
found when the first label is drawn (as before: they were already lazy). **Why**: the
plan's Next 3 item; finding the system's fonts is the slowest part of waysip's start
(31.7 ms for the first label here, 1494 fonts; 4.9 ms from one file). **Alternatives**:
add a config file to waysip for one key (a new file format to document and load);
a separate `--font-file` flag (two flags for one setting). **Cost**: a family name with a
`/` in it can't be named (none is known).

## 2026-12-13 waysip's roundtrips: measured, none cut

**Decision** (mine, Next 3): waysip's start keeps its roundtrips. **Why**: connecting
takes three (`wl_display.sync`: the registry, the outputs, and the queue's first) and
0.2 ms on a local sway; showing the overlay and the first frame took the rest, and that is
what was cut (canvases start blank: 17.2 to 11.6 ms on two outputs; a font file instead of
the system's fonts: 31.7 to 4.9 ms for the first label). **Alternatives**: binding the
globals without the registry roundtrip (not possible: their names come from it).
**Cost**: none.

## 2026-12-13 libjxl by default, lossy effort 3; the old repository's leftovers go

**Decisions** (the user's, in a QA):

- **JPEG XL defaults to libjxl** (jpegxl-rs): the default features list `jxl-libjxl`
  instead of `jxl`, and with both on, libjxl is used. The feature names stay. This
  supersedes "keep defaults" in the JPEG XL benchmark entry above. **Why**: in the
  benchmark (now in docs/AUDIT.md), libjxl is several times faster at every lossy effort.
  Cost: a default build needs the system libjxl (`pkg-config`); the deploy workflow
  installs it.
- **The JPEG XL default is lossy at effort 3**, distance 1.0: 188 ms and 525 KiB for three
  1080p screenshots with libjxl, against 593 ms and 502 KiB at effort 7.
- **The man pages go**, with scdoc and `build.rs`: no reference beyond `--help` and
  `examples/config.toml`.
- **The Makefile goes**; the README gives the manual install of the `.desktop` files that
  the `kwin` builds need.
- **CONTRIBUTING.md, CODE_OF_CONDUCT.md and `.envrc` go**, and so do the README's packaging
  badges, portal integration, installation, support and thanks sections, and the
  `completions` feature in wayshot and waysip.

**Decision** (mine): the gates' `libjxl` level becomes `jxl-encoder`
(`--no-default-features --features wayshot/jxl`), in CI too. **Why**: with libjxl the
default, the default level covers it; the extra level must now cover the encoder that is
no longer on by default, or jxl-encoder would go untested.

## 2026-12-13 Its own repository

**Decisions** (the user's, in a QA): each family moved from the monorepo (wayshot's
`experimental/monorepo`, 598cf66) to its own repository under github.com/gigas002:
waycapture, waycast, wayfreeze and waypicker on `master`, wayshot and waysip on
`experimental/ng`. Each starts with one import commit; the history stays in the monorepo
branch, which is kept. The other families use waycapture as a git dependency on its
`master` branch, pinned by `Cargo.lock`, until it is on crates.io. Each repository has its
own copy of the tooling and agent docs, adapted to its crates; CHANGELOG, DECISIONS and
AUDIT were split by family (an entry naming no family went to every repository), and
older entries stay as they were written. This repository's own
entries from `experimental/audit`, which the monorepo didn't carry, are kept, and its
CHANGELOG keeps waysip's releases (0.9.0 and older) below the split's Unreleased section. The deploy workflows moved as they were
(wayshot's and waycapture's) and are not fixed yet.

**Decision** (mine): `scripts/check_crates.py` checks the use of crates the rules table
names but another repository holds (the waycapture crates) like a member's, so the
dependency rules still hold across repositories.

## 2026-12-14 Review fixes: a config file for the font, major-only versions, changelog

**Decisions** (the user's, from their review and a QA): waysip reads
`$XDG_CONFIG_HOME/waysip/config.toml` (`$HOME/.config` without it) for `font` and
`font_size`; flags win over it, a missing file is fine, an unknown key is an error naming
it (exit 2). There is no `--config` or `--no-config` (the user chose against them), unlike
ARCHITECTURE.md §3.3. Dependencies name only their major version; the changelog keeps only
waysip's own releases from 0.1.0; waycapture 0.2's names are followed.
**Decision** (mine): the path is read from `XDG_CONFIG_HOME` and `HOME` through a lookup
the tests fake, not through `dirs` (one less dependency; same locations on Linux).
`serde` and `toml` come in for the file, as in wayshot. **Why**: the user's review.
**Supersedes**: 2026-12-13's "waysip has no config file, `-F` is the key".

## 2026-12-21 Quick gate per commit, all gates before a push

**Decision**: every commit passes `scripts/gates.sh quick` (formatting, clippy and tests at
the default level); the full `scripts/gates.sh` runs once, before a push and before an
agent reports a job done (AGENTS.md rule 1, ARCHITECTURE.md §11). **Why**: the full run
builds clippy and the tests three times, too slow for small commits; the quick gate still
keeps each commit building and passing its tests, so commits can be cherry-picked and
bisected. **Alternatives**: the full gates on every commit (slow, and it pushes towards
bigger commits); only `cargo check` and fmt per commit (a commit with a failing test can
land). **Cost**: a failure at another feature level, in the docs or in `cargo deny` shows
up at the end of a job instead of at the commit that caused it.

## 2026-12-21 `cargo update` at the start of every job

**Decision**: every job starts with `cargo update`; a changed `Cargo.lock` passes the quick
gate and is committed on its own, `chore: bump deps`, before any other change (AGENTS.md
rule 7, WORKFLOW.md phase 0). **Why**: the work is built and tested against current
dependencies, and the bump can be cherry-picked or reverted apart from the work.
**Alternatives**: updating once before a push (the work was tested against stale
dependencies; a break shows up late); folding the lock into the first change (unrelated
churn in that commit). **Cost**: one more commit in most jobs.

## 2026-12-21 Manual upgrades weighed, never silent

**Decision**: after `cargo update`, agents check what it could not apply (new majors) and
new APIs of updated crates; each that would improve the project goes to the user in the QA
selector with its pros, cons and price, and is done only if picked (AGENTS.md rule 7,
WORKFLOW.md phase 0). **Why**: a major upgrade can remove code or speed things up, but it
can also break an interface or raise the MSRV; the user decides with the trade-off in
front of them. **Alternatives**: waiting for dependabot's weekly pull request (no
assessment of what the upgrade buys); upgrading majors without asking (surprise breakage).
**Cost**: one more question in jobs where an upgrade is worth it.

## 2026-12-21 Smallest commits, one changelog commit per job

**Decision**: each commit is the smallest change that stands on its own (builds, passes the
quick gate, carries its tests and the docs it makes true); CHANGELOG lines are written
together in one `docs: update changelog` commit before a push (AGENTS.md rule 2,
WORKFLOW.md § Commits). **Why**: small commits can be cherry-picked onto other branches and
reverted alone; a CHANGELOG line in each commit makes nearly every cherry-pick conflict on
`CHANGELOG.md`. **Alternatives**: the changelog line in each commit (complete commits, but
conflicting cherry-picks); tests, code and docs in separate commits (a fix could be picked
without its regression test, and a test-only commit fails on its own). **Cost**: a
cherry-picked change needs its changelog line picked or written by hand.

## 2026-12-21 The user picks the branch

**Decision**: agents always ask, in the QA selector, which branch a change goes into (a new
branch, the current one, or another), even when nothing else is open (AGENTS.md rule 9).
**Why**: where a change lands (a pull request, a release branch, straight onto the default
branch) is the user's decision, and a wrong guess means moving commits around.
**Alternatives**: always a new `feat/`/`fix/` branch (wrong when the user works on one
branch, or wants the change on an existing one). **Cost**: one question in every job.

## 2026-12-21 Skills in `.agents/skills`, linked for Claude Code

**Decision**: the skills live in `.agents/skills/`, which Codex and Antigravity read; the
symbolic link `.claude/skills` points there for Claude Code, which reads only
`.claude/skills/`. **Why**: one copy of each skill for every agent; the vendor-neutral path
is read by two of the three without help. **Alternatives**: a copy per agent (they drift
apart); `.claude/skills` as the real directory and `.agents/skills` as the link (the same,
with the link on the side of the agents that read the shared path). **Cost**: a Windows
clone without symbolic links enabled (`core.symlinks`) gets a text file instead of the
link, and Claude Code finds no skills there.

## 2026-12-21 One `AGENTS.md` for every coding agent

**Decision**: `AGENTS.md` holds the instructions for every agent, with a table of what
each one reads, where its skills are and which tool is its QA selector (Claude Code
`AskUserQuestion`, Codex `request_user_input`, Antigravity `ask_question`), and how to
ask without one. `CLAUDE.md` only imports it (`@AGENTS.md`), because Claude Code reads
`AGENTS.md` itself only when there is no `CLAUDE.md`. **Why**: Codex, Antigravity and most
other agents read `AGENTS.md`; one file means no two agents follow different rules
(AGENTS.md rule 12). Procedures stay in `docs/agents/` and the skills, so `AGENTS.md`
stays short, well under Codex's 32 KiB and Antigravity's 24 KB per-file limits.
**Alternatives**: a file per agent (`CLAUDE.md`, `GEMINI.md`, ...) with copied rules
(they drift apart); a symbolic link `CLAUDE.md` → `AGENTS.md` (no place for lines only
Claude Code needs, and Claude Code's editing tools refuse to write through it).

## 2026-12-22 Requirements name the major only

**Decision** (the user): dependency requirements in the `Cargo.toml` files name the major
only: `"1.2.3"` and `"1.2"` become `"1"`; before 1.0 the minor (`"0.32"`); `0.0.z`
requirements and those with an operator (`=`, `~`, ranges) are unchanged. **Why**: the
user's choice: an update within a major changes only `Cargo.lock`, which keeps the exact
versions; the manifests change for a new major. **Alternatives**: full `x.y.z`
requirements (every update edits the manifests). **Cost**: the manifests no longer state
the lowest version the code works with; a minimal-versions resolution could pick a release
without an API the code uses.
