# 샘플 Rust API 서버

[English](README.md)

Swift·Kotlin·Dart·웹 클라이언트가 이 Rust 서버를 HTTP로 호출합니다. 서버는 로그인한 사용자의 프로필을 반환하고 게시물 신고를 SQLite에 저장합니다. [Rust API](src/api.rs) · [서버 엔트리포인트](src/main.rs) · [v0.5.0 실행 파일과 OpenAPI 명세](https://github.com/Rust-Inside/sample-rust-core/releases/tag/v0.5.0)

앱과 서버는 같은 [Rust 신고 규칙](https://github.com/Rust-Inside/rust-inside/blob/22c1da246cc5cfcbde77439ee079cfae30704dbb/examples/rust-report/policy/src/lib.rs)을 씁니다. 앱은 `GET /v1/report-feed`에서 받은 ID로 판단합니다. 서버는 신고 시점의 작성자를 SQLite에서 읽어 본인 글이면 HTTP 403, 없는 글이면 404를 반환합니다. SDK에는 컴파일된 규칙이 들어 있어 `canReport`를 바로 호출할 수 있습니다.

## 서버 실행

Rust 안정 버전이 설치된 환경에서 처음 한 번만 설정 파일을 복사하세요.

```sh
git clone https://github.com/Rust-Inside/sample-rust-core.git
cd sample-rust-core
cp .env.example .env
```

`.env`에 SQLite 파일 주소와 `SAMPLE_API_TOKEN`을 입력하세요. 기본 주소는 `sqlite://./reports.sqlite`입니다. 토큰은 `openssl rand -hex 32`로 만들 수 있습니다. 값을 저장한 뒤 서버를 실행하세요.

```sh
cargo run --locked
```

첫 실행이 DB 파일, 테이블, 예제 게시물을 만들고 `http://127.0.0.1:8080`에서 요청을 받습니다. 다시 실행해도 저장된 신고는 유지됩니다. 샘플 토큰 한 개는 사용자 `martin`과 연결됩니다.

다른 터미널에 같은 `SAMPLE_API_TOKEN`을 설정하면 아래 명령으로 확인할 수 있습니다. 주소를 바꾸려면 서버에 `RUST_INSIDE_BIND`를 설정하세요.

```sh
curl -fsS -X POST http://127.0.0.1:8080/rpc/getMe -H "Authorization: Bearer $SAMPLE_API_TOKEN"
curl -fsS http://127.0.0.1:8080/rpc/report \
  -H "Authorization: Bearer $SAMPLE_API_TOKEN" -H 'Content-Type: application/json' \
  -d '{"target_id":"post-42","reason":"SPAM"}'
```

`getMe`는 `id`, `handle`, `display_name`을 반환합니다. `report`는 로그인한 사용자를 신고자로 기록하고 `report_id`를 돌려줍니다. v0.2 경로 `GET /v1/me`는 `displayName`을 씁니다.

## 신고에 사진·동영상 첨부

서버의 `.env`에서 허용할 확장자를 지정하고 서버를 재시작하세요. 연결된 앱은 다음 첨부 시 서버 설정을 다시 조회합니다.

```dotenv
REPORT_IMAGE_EXTENSIONS=jpg,jpeg,png
REPORT_VIDEO_EXTENSIONS=mp4
```

사진은 `jpg`, `jpeg`, `png`, `webp`, 동영상은 `mp4`, `mov` 중에서 선택합니다. 값을 비우면 해당 종류의 첨부가 꺼집니다. 파일 한도는 16 MiB입니다. 서버는 사진을 디코딩하고 동영상의 컨테이너와 영상 트랙을 검사한 뒤, 본인의 신고 접수번호에 원본을 저장합니다.

앱에서는 v0.5.0 SDK의 `uploadPolicy()`로 허용 형식을 조회하고, `uploadAttachment`에 신고 접수번호와 파일을 넘깁니다.

인증된 `GET /v1/upload-policy`가 두 목록과 `max_bytes`를 반환합니다. 신고 접수 후 아래처럼 파일을 보낼 수 있습니다. 성공하면 HTTP 201과 `attachment_id`를 받습니다.

```sh
curl -fsS -H "Authorization: Bearer $SAMPLE_API_TOKEN" -H 'Content-Type: application/octet-stream' \
  --data-binary @photo.jpg "http://127.0.0.1:8080/v1/reports/$REPORT_ID/attachments?filename=photo.jpg"
```

## SDK 설치와 예제

[Swift / iOS](https://github.com/Rust-Inside/sample-ios-sdk/blob/main/README.ko.md) · [Kotlin / Android](https://github.com/Rust-Inside/sample-android-sdk/blob/main/README.ko.md) · [Dart / Flutter](https://github.com/Rust-Inside/sample-flutter-sdk/blob/main/README.ko.md) · [웹](https://github.com/Rust-Inside/sample-web-sdk/blob/main/README.ko.md) · [서버 실행 가이드](https://github.com/Rust-Inside/sample-server-sdk/blob/main/README.ko.md)

## 개발과 릴리스

API 함수는 `src/api.rs`, 인증은 `src/server.rs`, 저장은 `src/storage.rs`에 작성합니다.

로컬에서 SDK를 생성하려면 `rustup target add wasm32-unknown-unknown`을 실행하세요. API를 바꾸면 CI에 고정된 Rust Inside 버전의 `scripts/sdk/generate-rpc.mjs`에 `rust-inside.json`과 빈 출력 디렉터리를 넘기세요. 생성된 `routes.rs`를 `src/generated/routes.rs`에 복사합니다. CI는 라우트가 최신인지 확인하고 HTTP 응답, 인증, DB 저장을 검사합니다. [검증 워크플로](.github/workflows/check.yml)

```sh
cargo test --locked
cargo build --locked
python3 scripts/check-http.py target/debug/sample-rust-core
```

Actions에서 Release sample Rust server and SDKs를 실행해 Linux x86-64 실행 파일, OpenAPI 명세와 SDK 4개를 빌드하세요. 게시할 때는 해당 버전 태그를 선택하고 `dry_run`을 끄세요. `RUST_INSIDE_RELEASE_TOKEN`에는 대상 SDK 저장소의 Contents 쓰기 권한이 필요합니다. [배포 대상](rust-inside.json) · [릴리스 워크플로](.github/workflows/release.yml) · [MIT](LICENSE)
