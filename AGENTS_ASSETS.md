# 디아블로 IV 에셋 목록

디아블로 IV의 전체 파일 목록이 어디에서 오고, 이 도구가 어떤 순서로 만드는지 정리한 문서입니다.
수치는 빌드 `3.3.1.74542` 기준이며 패치마다 달라집니다.

## 요약

- 에셋을 받지 않아도 **전체 파일 약 168만 개의 목록**을 만들 수 있습니다. 목록에 필요한 데이터만 먼저 받습니다.
- 게임 내부 경로는 이름이 아니라 **숫자 ID(SNO ID)** 입니다. 예: `base/meta/2000157`
- 이름과 종류는 `base/CoreTOC.dat`에 따로 있습니다. 경로의 ID로 두 정보를 연결합니다.
- 에셋을 구별하는 기준은 **SNO ID**입니다. 이름은 알아보기 위한 것이고, 해시키는 데이터를 찾고 확인하는 데 씁니다.
- `d4-downloader list`를 실행하면 전체 목록이 `.cache/<버전>/file.csv`에 저장됩니다.

```
빌드 설정 ─→ VFS 매니페스트 ─→ 경로, 크기, 키 ─┬─ SNO ID로 연결 ─→ 이름, 종류 ─┐
                                               │                              ├─→ file.csv
CDN 설정 ──→ 아카이브 인덱스 ──────────────────┴─ 키로 연결 ─→ 아카이브, 오프셋 ┘
```

## 목록 파일

UTF-8 CSV이고 첫 줄은 열 이름입니다. 보기 좋도록 쉼표 앞뒤에 공백을 하나씩 넣으므로, 프로그램으로 읽을 때는 각 값의 앞뒤 공백을 지웁니다.
쉼표나 따옴표가 든 값은 큰따옴표로 감싸는데, 이 빌드에는 그런 값이 없습니다. 해당하지 않는 열은 비어 있습니다.
에셋이 아닌 파일이 먼저 나오고, 그다음은 ID 순서입니다.

| 열 | 내용 | 예 |
|---|---|---|
| `id` | SNO ID | `2000157` |
| `full_name` | 이름으로 만든 전체 경로 | `base/DRLG/Spawner/DRLG_Spawner_Zone_Naha.cnd` |
| `type` | 에셋 종류 | `Condition` |
| `payload_from` | 다른 에셋의 데이터를 쓰면 그 에셋의 ID | (비어 있음) |
| `path` | 데이터가 있는 게임 내부 경로 | `base/meta/2000157` |
| `size` | 압축을 푼 크기 (바이트) | `144` |
| `key` | 압축된 데이터의 키 (16바이트) | `b2c7f5def33d5d0398fab3259a6625a6` |
| `archive` | 데이터가 들어 있는 CDN 아카이브 | `929c4485d583089f1db035b8fb87dcff` |
| `offset` | 아카이브 안의 시작 위치 (바이트) | `243532192` |
| `packed` | 아카이브에서 차지하는 크기 (바이트) | `90` |

`list`에 패턴이나 `--name`, `--type`을 주어도 `file.csv`에는 항상 전체가 저장됩니다. 조건은 화면 출력에만 적용됩니다.
파일이 약 363MB, 173만 줄이라 엑셀로는 전체를 열 수 없습니다.

```sh
d4-downloader list                                            # 전체 출력 및 저장
d4-downloader list --type texture --name "*barb*"             # 종류와 이름으로 찾기
d4-downloader get "base/payload/*" --type texture --dry-run   # 받을 용량 확인
d4-downloader get --name "*barb*" --type texture              # 이름으로 저장 (숫자로 저장하려면 --ids)
```

`--type`에는 종류 이름, 번호, `*`와 `?`를 쓸 수 있고 대소문자는 가리지 않습니다.
패턴은 `full_name`이 아니라 `path`의 숫자 경로와 비교합니다. 이름은 `--name`으로 찾습니다.

### 전체 이름

```
<최상위 폴더>/<묶음 폴더>/<이름>.<확장자>[.<구분>[.<조각 번호>]]
```

| 게임 내부 경로 | 전체 이름 |
|---|---|
| `base/payload/1000070` | `base/fxKit/damaging/burstLine/fxKit_damaging_burstLine_cold_Color.tex.payload` |
| `base/child/2203532-0` | `base/World/Ambience/Skovos/World_Ambience_Skovos_Global_OneShots.wsb.child.0` |
| 이름이 암호화된 에셋 | `base/_encrypted/<종류>/_encrypted_<ID>.<확장자>[.<구분>]` |
| `Diablo IV.exe` | 그대로 |

`meta`는 `이름.확장자`이고, 나머지는 그 뒤에 `.payload`, `.paylow`, `.child.번호`가 붙습니다. 한 에셋의 정의와 데이터가 같은 폴더에 나란히 놓입니다.

묶음 폴더는 이름을 글자와 숫자가 아닌 곳에서 나눈 단어로 만듭니다(`Layout`, `src/layout.rs`).

1. 최상위 폴더에 파일이 1,000개를 넘으면 첫 단어로 폴더를 만듭니다. 넘지 않으면 나누지 않습니다.
2. 그 폴더도 1,000개를 넘으면 다음 단어로 다시 나눕니다. 대소문자는 구별하지 않습니다.
3. 파일이 20개보다 적은 묶음은 폴더를 만들지 않고 상위 폴더에 둡니다. 첫 단어부터 그러면 `_misc/<첫 글자>`에 둡니다.

- 일부만 받아도 전체 파일을 기준으로 정하므로, 같은 버전과 같은 키를 쓰면 위치가 항상 같습니다. 버전이나 키가 바뀌면 일부 위치가 달라질 수 있습니다.
- 폴더는 약 15,700개이고 폴더당 파일은 보통 57개, 가장 많은 곳이 4,004개입니다.
- 확장자가 종류마다 달라서 종류 폴더가 없어도 이름이 겹치지 않습니다. 대소문자를 무시해도 마찬가지입니다.
- 확장자를 모르는 종류는 번호를 세 자리로 붙입니다. 예: `.169`
- `get`은 이 이름으로 저장합니다. 기본 폴더는 `.cache/<버전>/named`이고, `get --ids`가 숫자 경로로 저장하는 `files`와 섞이지 않습니다.

### 목록만으로 데이터 꺼내기

1. `http://<CDN 호스트>/tpr/fenris/data/<archive 1~2번째 글자>/<3~4번째 글자>/<archive>`에서 `offset`부터 `packed`바이트를 받습니다(HTTP Range 요청).
2. `BLTE`로 시작하는지 봅니다. 다음 4바이트(빅 엔디언)가 헤더 크기이며, 헤더의 MD5가 `key`와 같아야 합니다. 헤더 크기가 0이면 전체의 MD5를 비교합니다.
3. BLTE 압축을 풀면 `size`바이트가 됩니다. 암호화된 데이터는 키가 필요합니다.

`archive`와 `key`가 같고 `offset`이 0인 행은 아카이브에 묶이지 않은 낱개 객체입니다.
CDN 주소는 패치 서버의 `cdns`에서 확인합니다.

## 목록을 만드는 순서

| 순서 | 하는 일 | 얻는 것 | 코드 |
|---|---|---|---|
| 1 | 패치 서버에서 `versions`, `cdns`를 조회합니다. 디아블로 IV의 제품 코드는 `fenris`입니다. | 버전, 빌드 설정 키, CDN 설정 키, CDN 주소 | `Cdn::open` (`src/cdn.rs`) |
| 2 | CDN에서 빌드 설정과 CDN 설정을 받습니다. | 매니페스트 키, 아카이브 이름 | `Cdn::config` (`src/cdn.rs`) |
| 3 | 빌드 설정의 `vfs-root` 매니페스트를 받아 체크섬을 확인하고 압축을 풉니다. | 최상위 파일 목록 | `Vfs::load_manifest` (`src/vfs.rs`) |
| 4 | 매니페스트의 경로 조각을 이어 전체 경로를 만듭니다. | 경로, 크기, 키 | `Vfs::read_paths`, `Vfs::parse` (`src/vfs.rs`) |
| 5 | 항목의 키가 다른 매니페스트(`vfs-1`, `vfs-2` …)의 키와 같으면 그 매니페스트를 열어 하위 폴더로 넣고 3~4를 반복합니다. | 전체 파일 목록 | `Vfs::load_manifest` (`src/vfs.rs`) |
| 6 | 최상위 파일 `Base`의 이름을 `Base.bin`으로 바꿉니다. Windows에서 폴더 `base`와 겹치기 때문입니다. | Windows에 저장할 수 있는 경로 | `Vfs::rename_clashes` (`src/vfs.rs`) |
| 7 | 목록에서 이름과 관련된 테이블을 찾아 받습니다. `CoreTOC.dat`, `CoreTOCSharedPayloadsMapping.dat`, 가진 키로 열 수 있는 `EncryptedNameDict-*.dat`입니다. | 압축된 테이블 | `Names::load` (`src/names.rs`), `Archives::cached_blobs` (`src/archives.rs`) |
| 8 | `CoreTOC.dat`를 읽습니다. | SNO ID → 이름, 종류 번호 | `Names::add_core_toc` (`src/names.rs`) |
| 9 | 공백으로 된 이름을 `EncryptedNameDict`의 이름으로 채웁니다. | 암호화된 에셋의 이름 | `Names::add_encrypted_names` (`src/names.rs`) |
| 10 | 다른 에셋의 데이터를 쓰는 에셋을 찾아 행을 추가합니다. | 공유 데이터의 행 | `Names::add_shared`, `Names::shared_files` (`src/names.rs`) |
| 11 | 경로의 SNO ID를 이름, 종류와 연결하고 묶음 폴더를 정해 전체 이름을 만듭니다. | `full_name`, `type` | `Layout::new`, `Layout::full_name` (`src/layout.rs`), `AssetType::name`, `AssetType::extension` (`src/asset_type.rs`) |
| 12 | 모든 아카이브 인덱스에서 키를 찾습니다. | 16바이트 키, 아카이브, 오프셋, 크기 | `Archives::locate` (`src/archives.rs`) |
| 13 | ID 순서로 정렬해 저장합니다. | `file.csv` | `List::save` (`src/list.rs`) |

매니페스트, 설정, 인덱스, 7번 테이블의 압축 원본은 `.cache/data/`에 보관하고 다음 실행에서 다시 씁니다.
1번의 조회는 실행할 때마다 합니다.

### CoreTOC.dat의 구조

정수는 모두 4바이트 리틀 엔디언입니다. `N`은 종류 번호의 개수(182)이며, 비어 있는 번호도 포함합니다.

| 위치 | 내용 |
|---|---|
| `0` | 식별값 `0xBCDE6611` |
| `4` | `N` |
| `8` | 종류별 에셋 수 × `N` |
| `8 + 4N` | 종류별 데이터 위치 × `N` (헤더 끝 기준) |
| `8 + 8N` | 이 도구가 쓰지 않는 배열 2개와 정수 1개 |
| `12 + 16N` | 헤더 끝. 종류별 데이터 시작 |

종류별 데이터는 `[종류 번호, SNO ID, 이름 위치]` 12바이트가 에셋 수만큼 이어지고, 그 뒤에 0으로 끝나는 이름들이 옵니다.
이름 위치는 이름들이 시작하는 곳이 기준입니다. SNO ID는 종류가 달라도 겹치지 않습니다.

### EncryptedNameDict-0x<키 이름>.dat의 구조

파일 이름에 적힌 키로 암호화되어 있습니다. 그 키가 있어야 열 수 있습니다.

| 위치 | 내용 |
|---|---|
| `0` | 식별값 `0xABCD4567` |
| `4` | 개수 `N` |
| `8` | `[종류 번호, SNO ID]` × `N` |
| `8 + 8N` | 0으로 끝나는 이름 × `N`. 위와 같은 순서 |

### CoreTOCSharedPayloadsMapping.dat의 구조

자기 데이터가 없는 에셋이 어느 에셋의 데이터를 쓰는지 알려 줍니다.

| 위치 | 내용 |
|---|---|
| `0` | 식별값 `0xABBA0003` |
| `4` | 개수 `N` (37,267) |
| `8` | `[SNO ID, 데이터가 있는 SNO ID]` × `N`. `payload`와 `paylow`에 적용 |
| `8 + 8N` | 개수 `M` (7,320) |
| `12 + 8N` | `[SNO ID, 조각 번호, 데이터가 있는 SNO ID, 조각 번호]` × `M`. `child`에 적용 |

두 번째 표의 의미는 이 빌드에서 확인한 것입니다. 7,320개 모두 앞쪽 조각은 파일이 없고 뒤쪽 조각은 있습니다.

### DependencyTable.dat의 구조

에셋마다 직접 쓰는 에셋을 알려 줍니다. 값은 모두 리틀 엔디언 u32이고, 식별값 없이 바로 시작합니다.

| 위치 | 내용 |
|---|---|
| `0` | 에셋 수 `N` (582,876) |
| `4` | `[종류 번호, SNO ID, 쓰는 에셋 수, 아래 표에서의 시작 번호]` × `N` |
| `4 + 16N` | 개수 `M` (5,625,452) |
| `8 + 16N` | `[종류 번호, SNO ID]` × `M` |

언어별 파일(`DependencyTable_enUS.dat` 등)도 시작 부분의 형태가 같습니다. 도구는 `base/DependencyTable.dat`만 씁니다.
쓰는 에셋이 똑같은 에셋들은 아래 표의 같은 구간을 함께 가리킵니다. 종류별로 집계한 결과는 [AGENTS_RELATIONS.md](AGENTS_RELATIONS.md)에 있습니다.

## 씬 목록

`d4-downloader scenes`는 `DependencyTable.dat`을 `.cache/<버전>/files/base/`에 받고, 씬에서 시작해 쓰는 에셋을 끝까지 따라간 결과를
`.cache/<버전>/scene.json`에 저장합니다(약 133MB). 씬과 에셋이 한 줄에 하나씩입니다.

```json
{
"version": "3.3.1.74542",
"scenes": [
{"id": 315706, "name": "PaperDoll_Barbarian", "assets": {"Appearance": [315699, ...], "MarkerSet": [...]}}
],
"assets": {
"315699": {"type": "Appearance", "name": "PaperDoll_Barbarian", "files": ["base/PaperDoll/PaperDoll_Barbarian.app", ...]}
}
}
```

- `scenes`의 `assets`는 종류별 SNO ID입니다. 이름과 파일은 아래쪽 `assets`에서 ID로 찾습니다. `files`는 `get`이 저장하는 경로와 같습니다.
- 화면에 보이는 종류만 따라갑니다(`SEEN`, `src/scene_list.rs`). 소리, 스킬, 퀘스트와 씬에서 생성되는 몬스터는 없습니다.
- `base`의 파일만 넣습니다. `zhHM_Base` 같은 언어별 파일은 빠집니다.
- 게임의 표에 빠진 연결이 드물게 있습니다. 예: `Cave_GiantSnake_02_Fused_AP.app`이 쓰는 재질 `1001962`

## 경로 읽는 법

| 경로 | 뜻 |
|---|---|
| `base/meta/<id>` | 에셋 정의 |
| `base/payload/<id>` | 전체 데이터 |
| `base/paylow/<id>` | 저해상도 데이터 |
| `base/child/<id>-<n>` | 하위 조각 |
| `koKR_Speech/child/<id>-<n>` | 언어별 파일. 폴더 이름은 `<언어>_Base`, `<언어>_Speech`, `<언어>_Text` |

ID가 같으면 같은 에셋입니다. `base/meta/123`과 `base/payload/123`은 한 에셋의 정의와 데이터입니다.

## 규모

전체 1,681,138개, 압축을 풀면 343.6GB입니다. 이 가운데 ID로 된 에셋 파일은 1,678,330개, 서로 다른 ID는 804,036개입니다.
나머지 2,808개는 실행 파일과 테이블처럼 원래 이름이 있는 파일입니다.

용량이 큰 종류는 다음과 같습니다.

| 종류 | 내용 | 파일 수 | 크기 |
|---|---|---|---|
| `Texture` | 텍스처 | 279,058 | 185.0GB |
| `Appearance` | 모델 외형 | 142,896 | 61.2GB |
| `wWiseSoundBank` | 소리 | 584,999 | 55.9GB |
| `MarkerSet` | 배치 정보 | 102,286 | 21.9GB |
| `Movie` | 동영상 | 117 | 7.6GB |

## 주의할 점

- **이름을 알 수 없는 에셋이 있습니다.** `CoreTOC.dat`에는 암호화된 에셋(`base/EncryptedSNOs.dat`에 등록)의 이름이 공백으로 되어 있습니다.
  파일이 있는 ID 가운데 6,064개가 해당합니다. `--keys`로 키를 주면 그 키가 필요한 이름이 채워지고, 나머지는 `_encrypted_<ID>`로 표시합니다.
  키가 늘어나면 이름이 바뀌므로 기준은 항상 ID로 삼아야 합니다.
- **`CoreTOC.dat`에 있어도 파일이 없을 수 있습니다.** 이름은 886,443개지만 목록에 파일이 있는 ID는 804,036개입니다.
- **텍스처와 문자열에는 낱개 `meta` 파일이 없습니다.** `base/Texture-*.dat`, `base/StringList-Text-*.dat`에 묶여 있는 것으로 보입니다.
  그래서 `get "base/meta/*" --type texture`는 아무것도 찾지 못합니다.
- **`payload_from`이 있는 행은 게임에 실제로 있는 파일이 아닙니다.** 다른 에셋의 데이터를 쓰는 에셋을 찾을 수 있도록 추가한 49,015개 행입니다.
  크기를 합산할 때는 빼야 합니다. `list`의 화면 출력과 `get --ids`에는 나오지 않습니다.
- **종류 이름과 확장자는 게임 파일에 없습니다.** [CASCExplorer](https://github.com/WoW-Tools/CASCExplorer)를 따르고, 거기에 없는 종류 이름은
  [D4AssetBrowser](https://github.com/trappuss/D4AssetBrowser)(원본은 d4data의 `snoGroups.json`)를 따릅니다.
- **`key`로 빌드를 비교할 때 주의하세요.** `path`가 같고 `key`도 같으면 같은 데이터입니다.
  `key`가 다르면 대부분 내용이 바뀐 것이지만, 압축이나 암호화 방식만 바뀌었을 수도 있습니다.
- **받은 파일은 게임 고유 형식입니다.** PNG나 WAV로 변환하지 않습니다.
- **CASC 설치본이 아닙니다.** `.build.info`와 `data.000` 등을 만들지 않으므로 CascView에서 로컬 저장소로 열 수 없습니다.
- **Python판은 `file.csv`, `--type`, 이름으로 저장을 지원하지 않습니다.**
