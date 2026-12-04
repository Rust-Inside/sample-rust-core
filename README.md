# Sample Rust API server

[한국어](README.ko.md)

The Swift, Kotlin, Dart and web clients use this Rust HTTP server to look up a profile or save a post report in SQLite. [Rust API](src/api.rs) · [Server entry point](src/main.rs) · [v0.4.0 server and OpenAPI contract](https://github.com/Rust-Inside/sample-rust-core/releases/tag/v0.4.0)

The apps and server share [one Rust report rule](https://github.com/Rust-Inside/rust-inside/blob/d0dd000209d99fd12e1fe47a28f4047884d81543/examples/rust-report/policy/src/lib.rs). Apps check IDs from `GET /v1/report-feed`. The server reads the current author from SQLite and returns HTTP 403 for your own post or 404 for a missing post. Each SDK bundles the compiled rule as `canReport`.

## Run the server

Build with stable Rust. The generated routes are in the repository.

```sh
git clone https://github.com/Rust-Inside/sample-rust-core.git
cd sample-rust-core
export SAMPLE_API_TOKEN="$(openssl rand -hex 24)"
cargo run --locked
```

`RUST_INSIDE_BIND` defaults to `127.0.0.1:8080` and `REPORT_DATABASE` to `reports.sqlite` in the working directory. Use the server’s token in a second terminal to call the API as `martin`.

```sh
curl -fsS -X POST http://127.0.0.1:8080/rpc/getMe -H "Authorization: Bearer $SAMPLE_API_TOKEN"
curl -fsS http://127.0.0.1:8080/rpc/report \
  -H "Authorization: Bearer $SAMPLE_API_TOKEN" -H 'Content-Type: application/json' \
  -d '{"target_id":"post-42","reason":"SPAM"}'
```

`getMe` returns `id`, `handle` and `display_name`. `report` saves the authenticated user as the reporter and returns `report_id`. The v0.2 route `GET /v1/me` uses `displayName`.

## Install a client

[Swift / iOS](https://github.com/Rust-Inside/sample-ios-sdk) · [Kotlin / Android](https://github.com/Rust-Inside/sample-android-sdk) · [Dart / Flutter](https://github.com/Rust-Inside/sample-flutter-sdk) · [Web](https://github.com/Rust-Inside/sample-web-sdk) · [Server guide](https://github.com/Rust-Inside/sample-server-sdk)

## Develop and release

Define operations in `src/api.rs`, authentication in `src/main.rs` and storage in `src/storage.rs`.

To regenerate the SDK locally, install the target with `rustup target add wasm32-unknown-unknown`. After an API change, run `scripts/sdk/generate-rpc.mjs` from the Rust Inside revision pinned in CI, passing `rust-inside.json` and an empty output directory. Copy `routes.rs` to `src/generated/routes.rs`. CI checks for stale routes and tests HTTP responses, authentication and storage. [CI workflow](.github/workflows/check.yml)

```sh
cargo test --locked
cargo build --locked
python3 scripts/check-http.py target/debug/sample-rust-core
```

In Actions, run "Release sample Rust server and SDKs" to build the Linux x86-64 executable, OpenAPI spec and four SDKs. To publish, select the matching version tag and turn off `dry_run`. Give `RUST_INSIDE_RELEASE_TOKEN` Contents write access to the SDK repositories. [Manifest](rust-inside.json) · [Release workflow](.github/workflows/release.yml) · [MIT](LICENSE)
