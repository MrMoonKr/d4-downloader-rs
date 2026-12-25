# d4-downloader-rs

블리자드 CDN에서 디아블로 IV 파일을 받는 도구입니다.  
원하는 에셋만 압축을 푼 상태로 추출 및 저장합니다.  
게임을 실행할 수 있는 설치본을 만드는 도구는 아닙니다.  
프로그래밍 언어 및 방법을 익히기 위한 프로젝트로 작성되었습니다.  

## 빌드

Rust 1.98 이상이 필요합니다.  
Windows11 + Rust + MSVC + VS Code + rust-analyzer ( VS Code Extension ) 환경에서 빌드 및 테스트 되었습니다.  

```sh
cargo build --release      # target/release/d4-downloader
```

## 사용법

```sh
d4-downloader init                                        # 설정 파일 config.ini 만들기 (선택)
d4-downloader info                                        # 현재 빌드와 부분별 용량
d4-downloader list "base/meta/*" --name "*barbarian*"     # 크기, 경로, 에셋 이름, 종류
d4-downloader get base/CoreTOC.dat "koKR_Text/*"
d4-downloader get "base/pay*" --name "barb_*" --dry-run   # 받을 용량만 확인
d4-downloader get --all -o "D:/D4"                        # 전체 (수백 GB)
d4-downloader scenes                                      # 씬마다 필요한 에셋 목록 만들기
```

빌드하지 않고 실행하려면 `cargo run --release -- info`처럼 씁니다.

- 패턴은 전체 경로와 비교하며 대소문자를 가리지 않습니다. `*`는 폴더 경계도 넘고, `?`는 한 글자입니다.
- `--name`은 경로 대신 에셋 이름과 비교합니다. 패턴과 함께 쓰면 둘 다 맞는 파일만 고릅니다.
- `--type`은 `texture`, `movie` 같은 에셋 종류로 고릅니다.
- `list`는 전체 목록을 `<cache>/<버전>/file.csv`에도 저장합니다. 자세한 내용은 [AGENTS_ASSETS.md](AGENTS_ASSETS.md)에 있습니다.
- `scenes`는 모든 씬과 씬에 필요한 에셋을 `<cache>/<버전>/scene.json`에 저장합니다. 형식은 [AGENTS_ASSETS.md](AGENTS_ASSETS.md#씬-목록)에 있습니다.
- `get`은 `base/meta/<id>`를 `base/AhBulan/AhBulan_Boss.acr`처럼 에셋 이름으로 저장하고, 이름 앞부분이 같은 에셋을 한 폴더에 모읍니다. 숫자 그대로 저장하려면 `--ids`를 씁니다.
- 같은 명령을 다시 실행하면 이어 받습니다. 크기가 맞는 파일은 건너뜁니다.

| 옵션 | 기본값 | 설명 |
|---|---|---|
| `-o DIR` | `<cache>/<버전>/named` | 저장할 폴더 |
| `--cache DIR` | `.cache` | 인덱스와 매니페스트를 보관할 폴더 |
| `--region us\|eu\|kr` | `us` | 빌드 정보와 CDN을 고를 지역 |
| `--jobs N` | `8` | 동시 요청 수 |
| `--keys FILE` | 없음 | 복호화 키 파일 |
| `--ids` | | `get`에서 에셋 이름 대신 숫자(SNO ID)로 저장. 기본 폴더는 `<cache>/<버전>/files` |
| `--dry-run` | | 받지 않고 용량만 표시 |

### 설정 파일

`d4-downloader init`은 현재 폴더에 `config.ini`를 만듭니다. 이미 있으면 덮어쓰지 않습니다.
설정마다 설명과 가능한 값이 주석으로 적혀 있습니다. 내용은 [config.example.ini](config.example.ini)와 같습니다.

```ini
[download]
region = kr
out = D:/D4
patterns = base/CoreTOC.dat; koKR_Text/*
```

- 위 표의 기본값을 바꿉니다. 명령줄 옵션을 함께 쓰면 명령줄이 우선합니다.
- `patterns`와 `names`는 `get`만 실행했을 때 받을 파일입니다. 명령줄에 패턴, `--name`, `--type`, `--all`이 있으면 둘 다 쓰지 않습니다.
- 명령을 실행하는 폴더의 `config.ini`만 읽습니다. 파일이 없으면 기본값을 씁니다.
- Python판은 `config.ini`를 읽지 않습니다.

### 경로

| 경로 | 내용 |
|---|---|
| `Diablo IV.exe` 등 | 실행 파일과 DLL |
| `base/CoreTOC.dat` 등 | 테이블. `CoreTOC.dat`에 에셋 이름이 있습니다 |
| `base/meta/<id>` | 에셋 정의 (`<id>`는 SNO ID) |
| `base/payload/<id>` | 에셋의 전체 데이터 (텍스처, 메시, 소리) |
| `base/paylow/<id>` | 저해상도 데이터 |
| `base/child/<id>-<n>` | 에셋의 하위 조각 |
| `koKR_Text/`, `koKR_Speech/` 등 | 언어별 파일 |

최상위에 파일 `Base`와 폴더 `base`가 함께 있어, Windows에서 겹치지 않도록 파일은 `Base.bin`으로 저장합니다.

### 암호화된 파일

키가 없는 파일은 건너뛰고, 필요한 키 이름과 파일 수를 표시합니다.
키 파일에는 한 줄에 하나씩 `<키 이름> <키>`를 16진수로 적습니다.
키 이름은 이 도구가 표시하는 순서와 바이트가 뒤집힌 순서를 모두 받습니다.

## 테스트

```sh
cargo test                                               # 오프라인
cargo test --test real_data -- --ignored --nocapture     # 실제 CDN 사용
```

실제 CDN 테스트도 `config.ini`를 따릅니다. `get_real_data`는 `patterns`와 `names`에 맞는 파일을 받고,
둘 다 비어 있으면 `base/CoreTOC.dat`와 `koKR_Text/*`만 받습니다.

## 구조

코딩 규약은 [CLAUDE.md](CLAUDE.md)에 있습니다.

| 파일 | 역할 |
|---|---|
| `src/cli.rs`, `src/main.rs` | 명령줄 |
| `src/config.rs`, `config.example.ini` | 설정 파일 읽기와 만들기, `init`이 쓰는 원본 |
| `src/game.rs` | 현재 빌드 열기, 파일 고르기, 받기 |
| `src/cdn.rs`, `src/http.rs` | 패치 서버와 CDN 요청, 캐시, 재시도 |
| `src/file.rs` | 파일 한 개의 경로, 키, 크기 |
| `src/vfs.rs` | VFS 매니페스트에서 파일 목록 읽기 |
| `src/archives.rs` | 아카이브 인덱스에서 위치 찾기, 가까운 파일을 한 요청으로 묶기 |
| `src/blte.rs` | 체크섬 확인, 압축 해제, 복호화 |
| `src/keys.rs` | 복호화 키 파일 읽기 |
| `src/names.rs` | 에셋 이름, 종류, 공유 데이터 읽기와 전체 이름 만들기 |
| `src/asset_type.rs` | 에셋 종류의 이름과 확장자 |
| `src/list.rs` | 전체 목록 `file.csv` 만들기 |
| `src/layout.rs` | 이름으로 저장할 폴더 정하기 |
| `src/download.rs` | 병렬 다운로드 |
| `src/tally.rs` | 진행 상황과 실패 집계 |
| `src/util.rs` | 스레드, 파일 쓰기, 패턴, 16진수 공용 함수 |
| `scripts/d4_downloader.py` | Python판. 같은 `.cache`를 쓰며, `--type`, 이름으로 저장, `file.csv`는 지원하지 않습니다 |

BLTE 해제와 복호화, VFS 헤더 읽기는 [cascette-rs](https://github.com/wowemulation-dev/cascette-rs)를 씁니다.
cascette-rs의 VFS 경로 해석은 쓰지 않습니다. 이름 조각을 항상 `/`로 이어서 `CoreTOC.dat`를 `Co/reTOC/.dat`로 읽기 때문입니다.
