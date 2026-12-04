# Sample Rust API server

[한국어](README.ko.md)

The Swift, Kotlin, Dart and web clients use this Rust HTTP server to look up a profile or save a post report in SQLite. [Rust API](src/api.rs) · [Server entry point](src/main.rs) · [v0.5.0 server and OpenAPI contract](https://github.com/Rust-Inside/sample-rust-core/releases/tag/v0.5.0)

The apps and server share [one Rust report rule](https://github.com/Rust-Inside/rust-inside/blob/22c1da246cc5cfcbde77439ee079cfae30704dbb/examples/rust-report/policy/src/lib.rs). Apps check IDs from `GET /v1/report-feed`. The server reads the current author from SQLite and returns HTTP 403 for your own post or 404 for a missing post. Each SDK bundles the compiled rule as `canReport`.

## Run the server

With stable Rust installed, copy the configuration template once.

```sh
git clone https://github.com/Rust-Inside/sample-rust-core.git
cd sample-rust-core
cp .env.example .env
```

Set the SQLite file URL and `SAMPLE_API_TOKEN` in `.env`. The example uses `sqlite://./reports.sqlite`. Generate a token with `openssl rand -hex 32`, save it in the file and start the server.

```sh
cargo run --locked
```

The first run creates the SQLite file, tables and sample posts, then listens on `http://127.0.0.1:8080`. Restarting with the same database keeps existing reports. The sample token identifies the demo user `martin`.

Set the same `SAMPLE_API_TOKEN` in a second terminal to try the requests below. Set `RUST_INSIDE_BIND` to change the listener address.

```sh
curl -fsS -X POST http://127.0.0.1:8080/rpc/getMe -H "Authorization: Bearer $SAMPLE_API_TOKEN"
curl -fsS http://127.0.0.1:8080/rpc/report \
  -H "Authorization: Bearer $SAMPLE_API_TOKEN" -H 'Content-Type: application/json' \
  -d '{"target_id":"post-42","reason":"SPAM"}'
```

`getMe` returns `id`, `handle` and `display_name`. `report` saves the authenticated user as the reporter and returns `report_id`. The v0.2 route `GET /v1/me` uses `displayName`.

## Attach photos and videos to a report

Set the allowed file extensions in the server’s `.env` and restart the server. Clients fetch the policy again before the next upload.

```dotenv
REPORT_IMAGE_EXTENSIONS=jpg,jpeg,png
REPORT_VIDEO_EXTENSIONS=mp4
```

Choose from `jpg`, `jpeg`, `png`, `webp` for photos and `mp4`, `mov` for videos. An empty list disables that kind of attachment. Each file can be up to 16 MiB. The server decodes images, checks the video container and video track, and stores the original bytes against a report owned by the authenticated user.

Apps can call `uploadPolicy()` on the v0.5.0 SDK for picker settings, then pass the report ID and file to `uploadAttachment`.

Authenticated clients fetch both lists and `max_bytes` from `GET /v1/upload-policy`. After submitting a report, send the file as the body of the following request. Success returns HTTP 201 and an `attachment_id`.

```sh
curl -fsS -H "Authorization: Bearer $SAMPLE_API_TOKEN" -H 'Content-Type: application/octet-stream' \
  --data-binary @photo.jpg "http://127.0.0.1:8080/v1/reports/$REPORT_ID/attachments?filename=photo.jpg"
```

## Install a client

[Swift / iOS](https://github.com/Rust-Inside/sample-ios-sdk) · [Kotlin / Android](https://github.com/Rust-Inside/sample-android-sdk) · [Dart / Flutter](https://github.com/Rust-Inside/sample-flutter-sdk) · [Web](https://github.com/Rust-Inside/sample-web-sdk) · [Server guide](https://github.com/Rust-Inside/sample-server-sdk)

## Develop and release

Define operations in `src/api.rs`, authentication in `src/server.rs` and storage in `src/storage.rs`.

To regenerate the SDK locally, install the target with `rustup target add wasm32-unknown-unknown`. After an API change, run `scripts/sdk/generate-rpc.mjs` from the Rust Inside revision pinned in CI, passing `rust-inside.json` and an empty output directory. Copy `routes.rs` to `src/generated/routes.rs`. CI checks for stale routes and tests HTTP responses, authentication and storage. [CI workflow](.github/workflows/check.yml)

```sh
cargo test --locked
cargo build --locked
python3 scripts/check-http.py target/debug/sample-rust-core
```

In Actions, run "Release sample Rust server and SDKs" to build the Linux x86-64 executable, OpenAPI spec and four SDKs. To publish, select the matching version tag and turn off `dry_run`. Give `RUST_INSIDE_RELEASE_TOKEN` Contents write access to the SDK repositories. [Manifest](rust-inside.json) · [Release workflow](.github/workflows/release.yml) · [MIT](LICENSE)
