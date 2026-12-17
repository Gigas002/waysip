# waysip

The binary: area selector for Wayland compositors, like slurp. It parses the command line
and `~/.config/waysip/config.toml` into a `waysip-app` request and prints the selected
region in the `-f` format (`%x,%y %wx%h` by default); `waysip --help` lists the flags. A
cancelled selection exits 1 with nothing on stdout.

```bash
wayshot -G "$(waysip)"
waypicker "$(waysip -p)"
```

| Feature  | Default | What                                                         |
|----------|---------|--------------------------------------------------------------|
| `logger` | yes     | The tracing subscriber and `--log-level` (tracing-subscriber) |

What it may depend on: [crates/README.md](../README.md).

License: MIT ([LICENSE](LICENSE)).
