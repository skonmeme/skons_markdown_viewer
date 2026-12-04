# Versioning

## Request

> 원래 요청은 한국어이고 그대로 옮겼다.

버전 넘버링 부분이 이상하네. 버전 넘버링을 설정하는 명세 요청서를 만들자.

1. 각 PR을 만들기 전에 별다른 언급이 없으면 패치 버전 증가
2. 별도 언급이 있으면 minor, major 버전 증가 가능

이 정책을 반영해서 이번 버전을 0.2.0으로 만들자.

Claude는 지금 브랜치가 `develop`이라 요청서를 만들지 않았다고 답했다. 같은 답에서 0.2.0이 이미 릴리스된 번호라는 것을 알리고(Background) 다음을 물었으며, 나머지를 어떻게 읽었는지 밝혔다.

> 그래서 이번 버전을 새로 0.2.0으로 만들 수는 없습니다. 어느 쪽으로 할까요?
>
> 1. **0.3.0 (추천)**: minor를 올립니다(정책 2). minor를 올리시려던 거라면 지금 0.2.0에서는 0.3.0입니다.
> 2. **0.2.1**: 기본 규칙대로 patch를 올립니다(정책 1).
> 3. **0.2.0 다시 쓰기**: 지금의 v0.2.0 릴리스와 태그를 지우고, 지금 `develop`을 0.2.0으로 다시 릴리스합니다. 이미 배포한 0.2.0과 내용이 다른 0.2.0이 생기므로 권하지 않습니다.
>
> **나머지는 이렇게 이해했습니다.** 요청서에는 승인받지 않은 제 제안으로 적을 테니, 다르면 말씀해 주세요.
>
> - 버전은 `Cargo.toml`의 `[workspace.package] version` 하나입니다. About 창, pkg 파일 이름, 릴리스 태그가 모두 이 값을 씁니다.
> - "각 PR"은 작업 브랜치에서 `develop`으로 가는 PR입니다. PR을 만들라고 하시면 작업 브랜치에서 먼저 버전을 올려 커밋하고 PR을 만듭니다. `develop`에서는 작업하지 않으므로, `develop` → `main` PR은 `develop`에 있는 버전 그대로 릴리스합니다.
> - minor를 올리면 patch는 0이 되고, major를 올리면 minor와 patch가 0이 됩니다.

요청자는 이렇게 물었다.

> target/dist에는 0.1.0 버전밖에 없는데?

Claude는 `target/dist`에는 로컬에서 `cargo xtask dist`를 마지막으로 실행한 결과만 남는데 그것이 0.1.0 릴리스 직전이었고, 0.2.0 pkg는 GitHub 워크플로가 만들어 릴리스에 올렸다고 답했다(Background). 같은 답에서 0.3.0(추천, minor를 올림), 0.2.1(patch를 올림), 0.2.0 다시 쓰기 중에서 골라 달라고 다시 물었다. 요청자의 답은 다음과 같다.

> ok. 0.3.0으로 가자

Claude는 지금도 브랜치가 `develop`이라 요청서를 만들지 않았다고 답하고, 브랜치 이름으로 `feat/versioning`을 제안했다. 요청자의 지시는 다음과 같다.

> 브랜치 알아서 만들어서 작업 진행해줘

## Background

> 시각은 한국 시간(UTC+9)이다.

- 이 요청서는 브랜치 `feat/versioning`에 둔다. 요청자의 지시 "브랜치 알아서 만들어서 작업 진행해줘"에 따라 Claude가 `develop`(커밋 `f098451`)에서 만들었다. STANDARD §11.3 단계 1의 2는 Claude가 브랜치를 만들지 않는다고 정하지만, 이번에는 요청자가 명시적으로 지시했다. 브랜치 이름은 Claude가 앞서 제안한 대로 요청서의 제목을 따랐다.
- Claude는 "작업 진행해줘"를 브랜치와 이 요청서를 만드는 것(단계 1)으로 읽었다. STANDARD 갱신(단계 2)은 요청자가 명확히 지시할 때만 하고, Open questions가 남아 있으면 먼저 물어야 하므로(§11.3 단계 2의 1) 시작하지 않았다.
- 이어서 Claude가 D4의 해석(0.3.0으로 올리는 때)과 P1–P3을 묻고 "세 제안을 정해 주시고 STANDARD 업데이트를 지시해 주시면, 요청서를 커밋한 뒤 단계 2부터 진행하겠습니다."라고 하자, 요청자는 "제안대로 하고 진행해줘"라고 답했다. Claude는 이를 D4의 해석과 P1–P3의 승인(D5), 그리고 요청서를 커밋하고 STANDARD를 갱신하라는 지시로 읽었다.

### 버전의 이력

| 버전 | 버전을 정한 커밋 | 릴리스 |
|---|---|---|
| 0.1.0 | `9cbdf52` Implement STANDARD from request 001-initial-spec (2026-10-24) | PR #2(`develop` → `main`), `v0.1.0`, 2026-10-26 20:41 |
| 0.2.0 | `9648e7d` Raise the version to 0.2.0 (2026-10-28). 브랜치 `release/0.2.0`에서 PR #5로 `develop`에 머지 | PR #6(`develop` → `main`), `v0.2.0`, 2026-10-28 12:43. 지금 Latest |

- 0.1.0을 릴리스한 뒤 PR #3(요청서 005, 006)이 `develop`에 머지됐지만 버전은 0.1.0 그대로였다. 이를 `main`에 머지하려던 PR #4의 본문은 "지금 버전은 0.1.0이고 `v0.1.0`이 이미 있으므로, 버전을 올리지 않고 머지하면 여기서 멈추고 릴리스는 만들어지지 않습니다"라고 적었고, PR #4는 머지되지 않고 닫혔다. 이어서 버전만 올리는 브랜치 `release/0.2.0`을 PR #5로 `develop`에 머지하고, PR #6으로 0.2.0을 릴리스했다.
- 0.2.0을 릴리스한 뒤 PR #7(요청서 007, 2026-12-02)과 PR #8(요청서 008, 2026-12-04)이 `develop`에 머지됐지만 버전은 0.2.0 그대로다. 지금 `develop`의 0.2.0은 릴리스한 0.2.0과 내용이 다르다. 이대로 `develop`을 `main`에 머지하면 릴리스 워크플로가 "Release v0.2.0 already exists. Raise the version in Cargo.toml."로 멈춘다.
- `target/dist`에는 0.1.0 pkg 두 개만 있다(2026-10-26 19:53에 만듦). `cargo xtask dist`는 실행할 때마다 이 폴더를 지우고 다시 만들므로, 로컬에서 마지막으로 만든 pkg만 남는다. `target/`은 git이 추적하지 않는다. 0.2.0 pkg 두 개는 GitHub 워크플로가 만들어 릴리스 `v0.2.0`에 올렸다.
- 설치된 앱은 0.2.0이다. 설치 기록에 따르면 2026-10-28 12:46, 곧 `v0.2.0` 릴리스 3분 뒤에 0.2.0 pkg로 설치됐다.

## Current specification

STANDARD에는 버전 번호의 형식과 올리는 때를 정한 규칙이 없다. 버전은 다음에만 나온다.

- §10: "The app is installed with the installer package `MarkdownViewer-<version>.pkg`." / "The app is removed with the uninstaller package `MarkdownViewer-uninstaller-<version>.pkg`."
- §11.4: "When a pull request is merged into `main`, the GitHub workflow builds, signs and notarizes the app and both packages and publishes a release that contains the two packages (§10)."

§11.3 단계 4의 3은 "Pushing, merging into `develop` and pull requests to `main` happen only when the requester instructs them (§11.4)."라고 정한다. 단계 4의 커밋 메시지 표에는 버전을 올리는 커밋이 없다. 0.2.0으로 올린 커밋 `9648e7d`의 메시지는 "Raise the version to 0.2.0"이었다.

구현은 다음과 같다.

- 버전은 `Cargo.toml`의 `[workspace.package] version` 하나다. 세 크레이트 `markdown-viewer`, `smv-core`, `xtask`가 이 값을 물려받으므로, 버전을 올리면 `Cargo.lock`의 세 크레이트 버전도 바뀐다.
- `cargo xtask bundle`이 이 값을 `Info.plist`의 `CFBundleShortVersionString`과 `CFBundleVersion`에 넣는다. About 창이 이 값을 보여 준다.
- `cargo xtask dist`가 이 값을 pkg의 파일 이름과 버전에 쓴다.
- 릴리스 워크플로(`.github/workflows/release.yml`)는 `cargo xtask version`으로 이 값을 읽는다. `v<버전>` 릴리스가 이미 있으면 멈추고, 없으면 태그 `v<버전>`, 제목 "skon's Markdown Viewer <버전>"으로 릴리스를 만든다.

## Decisions

> 각 결정의 "근거"에는 요청자의 말을 그대로 옮겼다. 요청자가 쓴 "패치", "minor", "major"는 버전 `major.minor.patch`의 세 자리로 읽었다. P로 시작하는 항목은 Claude의 제안이다. 요청자가 승인한 것은 그 항목의 "승인" 줄에 적었다.

### D1. PR을 만들기 전에 patch를 1 올린다

- 내용: 작업 브랜치에서 PR을 만들기 전에, 요청자가 따로 말하지 않으면 버전의 patch를 1 올린다. 예를 들어 0.3.0은 0.3.1이 된다.
- 근거: "1. 각 PR을 만들기 전에 별다른 언급이 없으면 패치 버전 증가"
- 해석: `develop`과 `main`에서는 작업하지 않으므로(§11.3), 버전은 PR을 만들 작업 브랜치에서 올리고 커밋한다.
- 이유: "버전 넘버링 부분이 이상하네." 무엇이 이상한지는 밝히지 않았다. Background의 이력 참고.

### D2. 요청자가 말하면 minor나 major를 올린다

- 내용: 요청자가 따로 말하면 patch 대신 minor나 major를 올린다. 어느 자리를 올릴지는 요청자가 정한다.
- 근거: "2. 별도 언급이 있으면 minor, major 버전 증가 가능"
- 이유: 요청자가 밝히지 않았다.

### D3. 이번 버전은 0.2.0이다 (D4로 바뀜)

- 내용: 이번 버전을 0.2.0으로 한다.
- 근거: "이 정책을 반영해서 이번 버전을 0.2.0으로 만들자."
- 바뀜: 0.2.0은 이미 `v0.2.0`으로 릴리스된 번호다(Background). Claude가 이를 알리고 다른 번호를 묻자, 요청자는 0.3.0으로 정했다(D4).

### D4. 이번 버전은 0.3.0이다

- 내용: 이번 버전은 0.3.0이다. D2에 따라 minor를 올린 것이다(0.2.0 → 0.3.0).
- 근거: Claude가 0.3.0(추천, minor를 올림), 0.2.1(patch를 올림), 0.2.0 다시 쓰기(지금의 `v0.2.0` 릴리스와 태그를 지우고 다시 릴리스) 중에서 고르라고 하자 답한 말 "ok. 0.3.0으로 가자"
- 해석: "이번 버전"은 이 요청을 담은 브랜치 `feat/versioning`의 PR이 갖는 버전으로 읽었다. D1에 따라 그 PR을 만들기 전에 0.3.0으로 올린다. 그 뒤에 `develop`에 머지되는 다른 PR이 없으면 다음 릴리스는 `v0.3.0`이다. 이 해석은 Claude의 것이고, 요청자에게 아직 확인받지 않았다. 요청자는 D5로 이 해석을 승인했다.
- 이유: 0.2.0은 이미 릴리스된 번호다(D3).

### D5. D4의 해석과 P1–P3을 제안대로 한다

- 내용: 버전을 0.3.0으로 올리는 때는 D4의 해석대로 이 요청의 PR을 만들기 직전이다. P1, P2, P3은 제안대로 한다.
- 근거: Claude가 "확인해 주실 것: 0.3.0으로 올리는 시점"에서 "이 요청서의 PR을 만들기 직전에 올리는 것으로 이해했습니다."라고 하고, P1–P3을 "미결 사항: 제 제안 세 가지"로 물은 뒤 "세 제안을 정해 주시고 STANDARD 업데이트를 지시해 주시면, 요청서를 커밋한 뒤 단계 2부터 진행하겠습니다."라고 하자 답한 말 "제안대로 하고 진행해줘"
- 해석: "제안대로"는 D4의 해석과 P1–P3을 함께 승인한 것으로 읽었다. "진행해줘"는 요청서를 커밋하고 STANDARD를 갱신하라는 지시로 읽었다.
- 이유: 요청자가 밝히지 않았다.

### P1. (Claude의 제안) "각 PR"은 작업 브랜치에서 `develop`으로 가는 PR이다

- 내용: 버전은 작업 브랜치에서 `develop`으로 가는 PR을 만들기 전에 올린다. `develop`에서 `main`으로 가는 PR에서는 올리지 않고, 릴리스는 `develop`에 있는 버전을 쓴다.
- 이유: `develop`에서는 작업하지 않으므로, `develop` → `main` PR 앞에서 버전을 올리려면 0.2.0 때의 `release/0.2.0`처럼 버전만 올리는 브랜치와 PR이 또 필요하다. 작업 브랜치의 PR마다 버전을 올리면, 마지막 릴리스 뒤에 `develop`에 머지된 PR이 있는 한 `develop`의 버전은 이미 릴리스한 버전보다 높으므로 그대로 릴리스할 수 있다.
- 승인(D5).

### P2. (Claude의 제안) 올린 자리의 아래 자리는 0이 된다

- 내용: minor를 올리면 patch가 0이 되고(예: 0.3.2 → 0.4.0), major를 올리면 minor와 patch가 0이 된다(예: 0.4.1 → 1.0.0).
- 이유: Semantic Versioning의 규칙이고, D4(0.2.0 → 0.3.0)와도 맞는다.
- 승인(D5).

### P3. (Claude의 제안) STANDARD에 넣을 자리, 커밋 메시지, 그림 4

- 내용:
  - 규칙은 §11.3 단계 4에 넣고, 버전이 있는 곳(`Cargo.toml`의 `[workspace.package] version`)을 함께 적는다.
  - 커밋 메시지 표에 버전을 올리는 커밋 `Raise the version to X.Y.Z`를 더한다. 0.2.0으로 올린 커밋 `9648e7d`의 메시지를 따랐다.
  - 그림 4에서 작업 브랜치에서 `develop`으로 가는 "merge on instruction"에, PR 전에 버전을 올린다는 것을 더한다.
- 이유: 버전 올리기는 PR을 만들 때마다 따라야 하는 작업 절차이므로, Claude가 세션마다 읽는 `CLAUDE.md`에 있어야 한다. `CLAUDE.md`는 §11.3을 되풀이하므로(§11.2) 규칙을 §11.3에 둔다. 요청서 004의 D1과 같은 이유다.
- 승인(D5).

## Resulting specification

> STANDARD가 갖게 될 내용이다. 단계 2에서 영어로 쓴다. [D…]는 요청자가 정한 것이고, [P…]는 요청자가 승인한 Claude의 제안이다(D5).

### §11.3 단계 4. Commits

1–3은 그대로 두고, 3 다음에 다음 항목을 더한다.

- 작업 브랜치에서 `develop`으로 가는 PR을 만들기 전에, 그 브랜치에서 버전을 올려 커밋한다 [D1, P1]. 버전은 `major.minor.patch`이고, `Cargo.toml`의 `[workspace.package] version`에 있다 [P3].
  - 요청자가 따로 말하지 않으면 patch를 1 올린다 [D1].
  - 요청자가 말하면 minor나 major를 올린다 [D2]. minor를 올리면 patch가 0이 되고, major를 올리면 minor와 patch가 0이 된다 [P2].
  - `develop`에서 `main`으로 가는 PR에서는 버전을 올리지 않는다. 릴리스는 `develop`에 있는 버전을 쓴다 [P1].

커밋 메시지 표에 다음 행을 더한다 [P3].

| 작업 | 커밋 메시지 |
|---|---|
| 버전 올리기 | `Raise the version to X.Y.Z` |

### 그림 4 (`spec/STANDARD/process.svg`)

- 작업 브랜치에서 `develop`으로 가는 "merge on instruction"에 PR 전에 버전을 올린다는 것을 더한다 [P3].

### 그 밖의 절

- §10과 §11.4는 바뀌지 않는다.
- 이번 버전 0.3.0(D4)은 STANDARD에 적지 않는다. 버전은 PR마다 바뀌므로 `Cargo.toml`에만 둔다.

## Impact

### 사용자에게 보이는 변화

- 다음 릴리스는 0.3.0이다 [D4]. 릴리스 `v0.3.0`, 설치 pkg `MarkdownViewer-0.3.0.pkg`, 제거 pkg `MarkdownViewer-uninstaller-0.3.0.pkg`이고, About 창에 0.3.0이 보인다. 이 요청의 PR 뒤에 다른 PR이 `develop`에 머지되면 그만큼 patch가 더 오른다 [D1].
- 그 뒤로는 PR마다 버전이 오른다. `develop`에서 만든 앱은 이미 릴리스한 앱과 버전이 겹치지 않고, `develop`을 `main`에 머지할 때 "Release vX.Y.Z already exists"로 멈추지 않는다. 0.2.0 때처럼 버전만 올리는 브랜치와 PR도 필요 없다 [D1, P1].
- 앱의 동작은 바뀌지 않는다.

### 바꿀 STANDARD 절과 그림

| 절·그림 | 바꿀 내용 |
|---|---|
| §11.3 단계 4 | 버전을 올리는 항목과 커밋 메시지 표의 행 [D1, D2, P1, P2, P3] |
| 그림 4 (`spec/STANDARD/process.svg`) | 작업 브랜치에서 `develop`으로 가는 화살표에 버전 올리기 [P3] |

### 바꿀 소스 코드와 테스트

- 단계 3에서 바꿀 소스 코드와 테스트는 없다. 버전을 읽어 쓰는 `xtask`, `packaging/Info.plist`, 릴리스 워크플로는 그대로다. 워크플로의 버전 검사(`v<버전>` 릴리스가 이미 있으면 멈춤)도 그대로 둔다.
- 이 요청의 PR을 만들기 전에, 곧 단계 3이 아니라 PR을 만들라는 지시를 받았을 때, `Cargo.toml`의 `[workspace.package] version`을 0.2.0에서 0.3.0으로 올리고 `Cargo.lock`의 세 크레이트 버전을 맞춘다. 커밋 메시지는 `Raise the version to 0.3.0`이다 [D1, D4, P3].

### 바꿀 문서

| 문서 | 바꿀 내용 |
|---|---|
| `CLAUDE.md` | §11.3이 바뀌므로 같게 고친다(§11.3 단계 3의 4) |
| `doc/ARCHITECTURE.md` §15 | 개발 절차의 "4. 커밋"에 PR 전 버전 올리기를 더한다 |

README는 버전을 `<버전>`으로만 쓰고 Help는 버전을 쓰지 않으므로 바뀌지 않는다. `doc/ARCHITECTURE.md` §13(`cargo xtask version`)과 §14(릴리스 워크플로의 버전 검사)는 지금 동작 그대로이므로 바뀌지 않는다. `doc/DEVELOPMENT/`에 더하거나 지울 주제는 없다.

## Open questions

> 처음 목록의 1–3(P1–P3)은 D5로 정해졌다.

없음.
