<!-- coderabbit-ai-generated:v1 -->

# FTTS website

The website is a static site. Browser interactions are written in Rust and compiled to WebAssembly. HTML and CSS provide the page content and styling; `pkg/` contains the generated browser bindings and WebAssembly used by the site.

## Develop

Install Rust and the WebAssembly target, then install the matching `wasm-bindgen-cli` version:

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.105 --locked
```

After editing Rust, rebuild the files in `pkg/`:

```sh
cargo build --locked --release --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir pkg target/wasm32-unknown-unknown/release/ftts_website.wasm
```

Keep the generated files in `pkg/` in sync with the Rust source when publishing. Serve the repository with a static HTTP server, for example `python3 -m http.server 4173`, and open `http://localhost:4173/`. Serve `.wasm` files as `application/wasm` where possible. Opening the page directly as a file will not load the WebAssembly module.

## Contact form

Set `WHATSAPP_NUMBER` in `src/lib.rs` to the international phone number with digits only, then rebuild. Until a valid number is configured, the form stays disabled and displays the existing setup message.
