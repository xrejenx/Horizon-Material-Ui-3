# dayz-horizon-m3

A Material 3 Expressive launcher for Horizon (Minecraft Rust Edition), written in Rust.

This is an **independent implementation**. It contains **no source code from the Horizon project** and is not affiliated with Mojang, Microsoft, or the Horizon project.

## Layout

Everything lives under `source/` so the git root stays clean.

- `source/src/` — binary crate `dayz-horizon-m3` (the launcher)
- `source/lib/` — library crate `horizon_m3` (Material 3 Expressive widgets)

## Build

```bash
cd source
cargo build
cargo run -p dayz-horizon-m3
```

Or from the repo root:

```bash
cargo --manifest-path source/Cargo.toml build
```

## License

This project is licensed under the **GNU General Public License v3.0 or later**
(GPL-3.0-or-later). See the repository [`LICENSE`](../LICENSE) file for the full text.

You are free to use, modify, and redistribute this software under the terms
of the GPLv3. This project is an independent implementation and does **not**
grant any rights to Minecraft assets, Mojang code, or Horizon code.
