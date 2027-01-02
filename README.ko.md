<p align="center">
  <img src="assets/icon.svg" width="96" alt="puwpet 아이콘">
</p>

<h1 align="center">puwpet</h1>

<p align="center"><b>Windows에서 마우스를 쫓아다니는 작은 3D 펫.</b></p>

<p align="center">
  고양이 네 마리와 강아지 두 마리가 마우스 옆에서 달리고, 구르고, 덮치고, 낮잠을 잡니다.<br>
  무료이며 설치 파일은 약 1 MB입니다.
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <b>한국어</b> · <a href="README.th.md">ไทย</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="https://github.com/erikpuw/puwpet/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/puwpet?label=최신%20버전" alt="최신 릴리스" valign="middle"></a></p>

<p align="center"><img src="assets/readme/tour.webp" width="100%" alt="샴고양이와 허스키가 포인터를 쫓아 달리고, 구르고, 덮치고, 어지러워 넘어지고, 앞발을 핥거나 몸을 긁은 뒤 잠드는 모습"></p>

<p align="center"><sub>왼쪽은 샴고양이, 오른쪽은 허스키입니다. 같은 마우스를 따라갑니다.</sub></p>

> **반드시 제작자의 저장소에서만 내려받으세요.** puwpet은 [github.com/erikpuw/puwpet](https://github.com/erikpuw/puwpet)에서만 배포합니다. 다른 사이트의 파일은 변경되었을 수 있습니다.

[설치](#설치) · [펫](#펫) · [직접 만든 엔진](#직접-만든-엔진) · [할 수 있는 일](#할-수-있는-일) · [설정](#설정) · [알아 두기](#알아-두기) · [직접 빌드](#직접-빌드)

## 설치

1. [최신 릴리스](https://github.com/erikpuw/puwpet/releases/latest)에서 `puwpet-setup-v*-x64.exe` 파일을 내려받아 엽니다.
2. 오른쪽 위에서 언어를 고릅니다.
3. 폴더, 바로 가기, Windows와 함께 시작할지를 고릅니다.
4. **설치**를 누른 다음 **마침**을 누릅니다.

64비트 Windows 10 또는 11이 필요합니다. 새 버전은 그대로 덮어 설치하면 되고 설정은 남습니다. 제거하려면 Windows 설정에서 앱 목록을 여세요.

<details>
<summary>Windows 경고가 나타나나요?</summary>

설치 파일에 디지털 서명이 없어 Windows가 먼저 물어볼 수 있습니다. "Windows의 PC 보호" 화면이 나오면 **추가 정보**를 누른 다음 **실행**을 누르세요.

</details>

## 펫

<p align="center"><img src="assets/readme/pets.png" width="720" alt="여섯 펫이 서기, 달리기, 앉기, 잠자기, 덮치기, 구르기, 어지러워하기를 하는 모습"></p>

모든 펫을 3D로 그려서 마우스가 가는 쪽으로 몸을 돌립니다. 샴고양이, 검은 고양이, 치즈 고양이, 턱시도 고양이, 웰시코기, 허스키 중에서 고르세요. 강아지는 앉으면 혀를 내밀고, 모든 펫은 소리를 낼 때 입을 벌립니다.

## 직접 만든 엔진

puwpet은 자체 개발한 puw3D-engine으로 모든 펫을 그립니다.

몸의 모양과 털빛, 부드러운 그림자, 흔들리는 꼬리까지 모두 이 엔진이 그립니다. puwpet에 들어 있어서 따로 설치할 것이 없습니다. 엔진의 소스 코드는 공개하지 않습니다.

## 할 수 있는 일

| 이렇게 하면 | 펫은 |
|---|---|
| 마우스를 움직이면 | 걷거나 달려서 따라온 뒤 옆에 멈춥니다 |
| 스크롤하면 | 몸을 말고 그 방향으로 구릅니다 |
| 마우스를 여러 번 돌리거나 세게 흔들면 | 어지러워 넘어지고 머리 위로 별이 돕니다 |
| 마우스를 살살 흔들면 | 기분 좋게 눈을 가늘게 뜨고 한 바퀴 돕니다 |
| 클릭하면 | 점에 앞발을 올리고 작은 선이 튑니다 |
| 왼쪽 버튼을 누른 채 끌면 | 포인터를 덮친 뒤 앞발로 잡고 뒷발로 달립니다 |
| 키보드를 치면 | 앉아서 작은 키보드를 꺼내 함께 칩니다 |
| Ctrl 키를 누르고 있으면 | 쓰다듬을 수 있게 가만히 있습니다 |
| Ctrl 키를 누른 채 마우스로 쓰다듬으면 | 머리를 비비고 하트가 떠오릅니다. 계속 쓰다듬으면 배를 보이며 눕습니다 |
| 마우스를 가만히 두면 | 앉아서 한 번 울고 주위를 둘러봅니다. 고양이는 앞발을 핥습니다. 개는 뒷발로 몸을 긁고 깡충깡충 빙글빙글 돕니다. 다시 주위를 둘러본 뒤 기지개를 켜고 잠이 듭니다 |

멈추면 꼬리를 흔듭니다. 꼬리와 귀, 수염은 움직임에 따라 살랑살랑 흔들립니다. 울음소리는 고른 언어로 작은 말풍선에 나옵니다. 마우스를 움직이면 언제든 바로 따라옵니다.

## 설정

시계 옆의 고양이 아이콘을 누르세요. 고르는 즉시 펫이 바뀝니다.

<p align="center"><img src="assets/readme/settings-ko.png" width="560" alt="puwpet 설정 창"></p>

크기는 세 가지입니다. 베트남어, 영어, 중국어 간체, 한국어, 일본어, 태국어, 러시아어, 스페인어, 포르투갈어, 독일어, 프랑스어 등 11개 언어를 지원합니다.

마우스 화살표는 작은 검은 점이 됩니다. 흰 화살표가 좋으면 "마우스 포인터를 점으로 바꾸기"를 끄세요. "평면 채색"을 켜면 만화 같은 모습이 됩니다.

맨 아래 "정보"에서 버전을 확인하고 버튼으로 GitHub 페이지를 열 수 있습니다.

## 알아 두기

- 펫 아래에 있는 것도 그대로 클릭할 수 있습니다.
- 전체 화면으로 게임이나 영상을 보면 펫이 숨고 화살표가 돌아옵니다.
- 종료하려면 시계 옆의 고양이 아이콘을 오른쪽 클릭하세요.
- puwpet은 인터넷을 쓰지 않습니다.
- 글자를 입력해도 펫은 키가 눌렸다는 것만 압니다. 어떤 키인지는 모릅니다.

## 직접 빌드

puw3D-engine은 비공개라서 여기 있는 코드만으로는 빌드할 수 없습니다. puwpet을 쓰려면 [설치 파일을 내려받으세요](https://github.com/erikpuw/puwpet/releases/latest).

## 라이선스

이 저장소의 코드는 [MIT](LICENSE)입니다. puw3D-engine은 포함되지 않습니다. 사용한 라이브러리는 [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md)에 있습니다.

## 감사의 말

마우스를 따라다니는 펫이라는 생각과 많은 동작은 [PetCursor](https://github.com/DivXPro/PetCursor)와 [cat-cursor](https://github.com/brocketdesign/cat-cursor)에서 얻었습니다. 그림과 코드는 puwpet의 것입니다. 두 프로젝트는 puwpet과 관련이 없습니다.
