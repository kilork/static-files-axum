# static-files-axum

[Axum](https://docs.rs/axum/0.8/axum/) [`Service`](https://docs.rs/tower-service/latest/tower_service/trait.Service.html) integration for embedding and serving [`static-files`](https://docs.rs/static-files/0.3.3/static_files/) resources.

## Features

- Embeds static assets at compile time via `static-files` and `build.rs`.
- Serves resources directly as an [Axum](https://docs.rs/axum/0.8/axum/) fallback service.
- ETag generation with `If-None-Match` (`304`) and `If-Match` (`412`) support.
- `GET`/`HEAD` handling, `index.html` resolution, path normalization, and SPA fallback.
- `static-files` compatibility features for the 0.2 and 0.3 API lines.

## Installation

```toml
[dependencies]
axum = "0.8"
static-files = "0.3.3"
static-files-axum = "0.8"

[build-dependencies]
static-files = "0.3.3"
```

For the legacy `static-files` 0.2 API:

```toml
static-files-axum = { version = "0.8", default-features = false, features = ["static-files-02"] }
```

## Quick start

Create `static/index.html` (and any other assets), then add `build.rs`:

```rust, no_run
use static_files::resource_dir;

fn main() -> std::io::Result<()> {
    resource_dir("./static").build()
}
```

Serve the generated map from `src/main.rs`:

```rust, ignore
use axum::Router;
use static_files_axum::ResourceFiles;

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = Router::new()
        .fallback_service(ResourceFiles::new("/", generate()).resolve_not_found_to_root());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
```

## Runnable example

The repository includes a complete example in [`examples/demo`](https://github.com/kilork/static-files-axum/tree/main/examples/demo):

```bash
cd examples/demo
cargo run
```

The demo listens on `http://127.0.0.1:8080` (`BIND` overrides the address):

```bash
curl -i http://127.0.0.1:8080/
curl -i http://127.0.0.1:8080/app.js
curl -i http://127.0.0.1:8080/missing-page   # returns index.html
curl -i -X POST http://127.0.0.1:8080/       # 405 Method Not Allowed
```

## Configuration

`ResourceFiles::new(path, generate())` mounts resources under `path` (for example `/` or `/static`).

- `.do_not_resolve_defaults()` disables resolving `.../` to `.../index.html`.
- `.resolve_not_found_to("app.html")` serves a specific fallback resource.
- `.resolve_not_found_to_root()` serves `index.html` for missing paths (SPA routing).
- Responses include `ETag` and `Content-Type`; conditional requests return `304`/`412`.
- Requests with unsupported methods return `405` with `Allow: GET, HEAD`.

## Version compatibility

- Crate version tracks the [`axum`](https://docs.rs/axum/0.8/axum/) line (`0.8.x` for [`axum`](https://docs.rs/axum/0.8/axum/) `0.8.x`).
- Default feature: `static-files-03`. Optional legacy feature: `static-files-02`.
- Adding a new incompatible `static-files` line is an additive feature; changing the default or removing a supported line is a breaking crate version change.

## License

Dual-licensed under `MIT` or the [Unlicense](http://unlicense.org/).
