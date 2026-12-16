# static-files-axum

Axum service for embedding `static-files` resources.

## Usage

```toml
[dependencies]
axum = "0.8"
static-files = "0.3.1"
static-files-axum = "0.8"

[build-dependencies]
static-files = "0.3.1"
```

```rust, ignore
use axum::Router;
use static_files_axum::ResourceFiles;

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

let app = Router::new().fallback_service(ResourceFiles::new("/", generate()));
```

## Version compatibility

- Crate version tracks the `axum` line (`0.8.x` for `axum` `0.8.x`).
- `static-files` API lines are separate Cargo features: default `static-files-03`, optional legacy `static-files-02`.
- Adding a new `static-files` compatibility line is an additive feature; changing the default or removing a line is a breaking version change.
- Supports `ResourceFiles::do_not_resolve_defaults()`, `resolve_not_found_to(...)`, and `resolve_not_found_to_root()` with ETag/conditional request handling.
