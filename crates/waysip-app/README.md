# waysip-app

The selector as a library: `WaySip` shows a layer-shell overlay on every output and returns
the area, point or output the user picks (`AreaInfo`), or `None` when they cancel.
`waysip-core` decides what input selects, `waysip-gui-ui` draws the overlay,
`waysip-wayland` talks to the compositor; here, `ui` runs the loop over the compositor (a
port) and `screens::selector` holds the screen's state, view model and view.

```rust
use waysip_app::{SelectionType, WaySip};

let area = WaySip::new()
    .with_selection_type(SelectionType::Area)
    .get()?;
```

What it may depend on: [crates/README.md](../README.md).

License: MIT ([LICENSE](LICENSE)).
