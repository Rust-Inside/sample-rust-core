# Sample Rust API server

[한국어](README.ko.md)

One Rust server returns the signed-in user's profile and saves post reports in SQLite. The Swift, Kotlin, Dart and web SDKs call it over HTTP. [Rust API](src/api.rs) · [Server entry point](src/main.rs) · [v0.3.0 server and OpenAPI contract](https://github.com/Rust-Inside/sample-rust-core/releases/tag/v0.3.0)

## Run the server

With stable Rust installed, run:

```sh
git clone --branch v0.3.0 https://github.com/Rust-Inside/sample-rust-core.git
cd sample-rust-core
export SAMPLE_API_TOKEN="$(openssl rand -hex 24)"
cargo run --locked
```

The generated routes are included. The server listens on `127.0.0.1:8080` and stores reports in `reports.sqlite`. Override these with `RUST_INSIDE_BIND` and `REPORT_DATABASE`. The sample token authenticates the demo account `martin`. In another terminal, set the same token before calling the server.

```sh
curl -fsS -X POST http://127.0.0.1:8080/rpc/getMe -H "Authorization: Bearer $SAMPLE_API_TOKEN"
curl -fsS http://127.0.0.1:8080/rpc/report \
  -H "Authorization: Bearer $SAMPLE_API_TOKEN" -H 'Content-Type: application/json' \
  -d '{"target_id":"post-42","reason":"SPAM"}'
```

`getMe` returns `id`, `handle` and `display_name`. `report` takes the reporter from the authenticated request, saves the row and returns its `report_id`. The v0.2 client route `GET /v1/me` remains available with its original `displayName` field.

## Install a client

[Swift / iOS](https://github.com/Rust-Inside/sample-ios-sdk) · [Kotlin / Android](https://github.com/Rust-Inside/sample-android-sdk) · [Dart / Flutter](https://github.com/Rust-Inside/sample-flutter-sdk) · [Web](https://github.com/Rust-Inside/sample-web-sdk) · [Server guide](https://github.com/Rust-Inside/sample-server-sdk)

## Develop and release

Write public operations in `src/api.rs`, authentication in `src/main.rs` and persistence in `src/storage.rs`. After changing the contract, use the Rust Inside commit pinned in CI to run `scripts/sdk/generate-rpc.mjs` with `rust-inside.json` and an empty output directory. Copy the generated `routes.rs` to `src/generated/routes.rs`. CI compares the two files and checks HTTP responses, authentication and persistence. [CI workflow](.github/workflows/check.yml)

```sh
cargo test --locked
cargo build --locked
python3 scripts/check-http.py target/debug/sample-rust-core
```

Run **Actions → Release sample Rust server and SDKs** for a dry run. The artifact contains the Linux x86-64 executable, OpenAPI contract and four client packages. To publish, select the corresponding version tag and disable `dry_run`. Publishing client packages requires a `RUST_INSIDE_RELEASE_TOKEN` with Contents write access to the destination repositories. [Manifest](rust-inside.json) · [Release workflow](.github/workflows/release.yml) · [MIT](LICENSE)
