# development

Run the [backend](https://github.com/chimitheque/chimitheque_back) with `BYPASS_AUTH=true` (see its README), then:

```bash
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
./run_devel.sh
```

This compiles the crate to wasm, serves it on <http://127.0.0.1:8080>, and rebuilds it when the sources change.
Set `PORT` and `BACKEND_URL` to change the port of the page and the URL of the backend (default `http://127.0.0.1:8083`).
The options are passed to `trunk serve`, e.g. `./run_devel.sh --release --open`.

The web page and its wasm entry point are in the `devel` directory.

# principle

```mermaid
flowchart TD
    A[main.rs] -->|run eframe| B[ui/app.rs]
    B -->|setup fonts and style, get connected user| C[ui/pages/main/ui.rs]
    C -->|render main page and route| D{Click?}
    D --> E[ui/pages/product/*.rs]
    D --> F[ui/pages/storelocation/*.rs]
```

# egui themes

Style: Root config for visuals, spacing, fonts Global or per-Ui
Visuals: Colors, shadows, widget states (hovered, active) Global or per-Ui
Spacing: Margins, padding, widget dimensions Global or per-Ui
TextStyle: Font mappings for labels, headers, etc. Global or per-Ui

# layout tutorial

<https://hackmd.io/@Hamze/Sys9nvF6Jl>

# third party crates

https://github.com/lucasmerlin/hello_egui/tree/main/crates/egui_form
https://github.com/amPerl/egui-phosphor
