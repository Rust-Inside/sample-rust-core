# 샘플 Rust API 서버

[English](README.md)

Rust API 서버 하나에서 로그인한 사용자의 프로필을 조회하고 게시물 신고를 SQLite에 저장합니다. Swift·Kotlin·Dart·웹 SDK는 같은 서버를 HTTP로 호출합니다. [Rust API](src/api.rs) · [서버 엔트리포인트](src/main.rs) · [v0.3.0 실행 파일과 OpenAPI 명세](https://github.com/Rust-Inside/sample-rust-core/releases/tag/v0.3.0)

## 서버 실행

안정 버전 Rust가 설치된 환경에서 아래 명령을 실행하세요. 생성된 라우트를 소스에 포함하므로 로컬 실행에는 Cargo만 필요합니다.

```sh
git clone --branch v0.3.0 https://github.com/Rust-Inside/sample-rust-core.git
cd sample-rust-core
export SAMPLE_API_TOKEN="$(openssl rand -hex 24)"
cargo run --locked
```

기본 주소는 `http://127.0.0.1:8080`, DB는 현재 디렉터리의 `reports.sqlite`입니다. 각각 `RUST_INSIDE_BIND`와 `REPORT_DATABASE`로 변경할 수 있습니다. 샘플 토큰은 테스트 사용자 `martin`에 대응합니다. 다른 터미널에서 호출하려면 서버와 같은 토큰을 설정하세요.

```sh
curl -fsS -X POST http://127.0.0.1:8080/rpc/getMe -H "Authorization: Bearer $SAMPLE_API_TOKEN"
curl -fsS http://127.0.0.1:8080/rpc/report \
  -H "Authorization: Bearer $SAMPLE_API_TOKEN" -H 'Content-Type: application/json' \
  -d '{"target_id":"post-42","reason":"SPAM"}'
```

`getMe`는 `id`, `handle`, `display_name`을 반환합니다. `report`는 인증 정보에서 신고자를 결정하고 신고를 저장한 뒤 `report_id`를 반환합니다. v0.2 클라이언트의 `GET /v1/me`도 지원하며 이 응답의 필드 이름은 `displayName`입니다.

## SDK 설치와 예제

[Swift / iOS](https://github.com/Rust-Inside/sample-ios-sdk/blob/main/README.ko.md) · [Kotlin / Android](https://github.com/Rust-Inside/sample-android-sdk/blob/main/README.ko.md) · [Dart / Flutter](https://github.com/Rust-Inside/sample-flutter-sdk/blob/main/README.ko.md) · [웹](https://github.com/Rust-Inside/sample-web-sdk/blob/main/README.ko.md) · [서버 실행 가이드](https://github.com/Rust-Inside/sample-server-sdk/blob/main/README.ko.md)

## 개발과 릴리스

`src/api.rs`에 공개 함수를 작성하고 인증은 `src/main.rs`, 저장은 `src/storage.rs`에서 처리합니다. API를 변경하면 CI에 고정된 Rust Inside 커밋의 `scripts/sdk/generate-rpc.mjs`에 `rust-inside.json`과 빈 출력 디렉터리를 넘겨 실행하고 생성된 `routes.rs`를 `src/generated/routes.rs`에 복사하세요. CI는 두 파일을 비교하고 실제 HTTP 응답, 인증 실패 및 DB 저장을 검사합니다. [검증 워크플로](.github/workflows/check.yml)

```sh
cargo test --locked
cargo build --locked
python3 scripts/check-http.py target/debug/sample-rust-core
```

**Actions → Release sample Rust server and SDKs**에서 시험 빌드를 실행하면 Linux x86-64 실행 파일, OpenAPI 명세와 네 SDK가 담긴 아티팩트를 받습니다. 게시하려면 일치하는 버전 태그에서 워크플로를 선택하고 `dry_run`을 끕니다. 대상 SDK 저장소에 Contents 쓰기 권한을 가진 `RUST_INSIDE_RELEASE_TOKEN`이 필요합니다. [배포 대상](rust-inside.json) · [릴리스 워크플로](.github/workflows/release.yml) · [MIT](LICENSE)
