<p align="center">
  <img src="assets/icon.svg" width="96" alt="puwpet のアイコン">
</p>

<h1 align="center">puwpet</h1>

<p align="center"><b>Windows でマウスを追いかける、小さな 3D ペット。</b></p>

<p align="center">
  猫 4 匹と犬 2 匹が、マウスのそばで走り、転がり、飛びつき、居眠りします。<br>
  無料です。インストーラーは約 1 MB です。
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh.md">简体中文</a> · <b>日本語</b> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="https://github.com/erikpuw/puwpet/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/puwpet?label=最新版" alt="最新リリース" valign="middle"></a></p>

<p align="center"><img src="assets/readme/tour.webp" width="100%" alt="シャム猫とハスキーがポインターを追いかけ、転がり、飛びつき、目を回して倒れ、前足をなめたり体をかいたりしてから眠る様子"></p>

<p align="center"><sub>左がシャム猫、右がハスキー。同じマウスを追いかけています。</sub></p>

> **必ず作者の配布元からダウンロードしてください。** puwpet の配布元は [github.com/erikpuw/puwpet](https://github.com/erikpuw/puwpet) だけです。ほかのサイトのものは改変されているおそれがあります。

[インストール](#インストール) · [ペット](#ペット) · [自作のエンジン](#自作のエンジン) · [できること](#できること) · [設定](#設定) · [知っておきたいこと](#知っておきたいこと) · [ビルド](#ビルド)

## インストール

1. [最新リリース](https://github.com/erikpuw/puwpet/releases/latest)から `puwpet-setup-v*-x64.exe` をダウンロードして開きます。
2. 右上で言語を選びます。
3. フォルダー、ショートカット、Windows と同時に起動するかを選びます。
4. **インストール**を押し、続けて**完了**を押します。

64 ビット版の Windows 10 または 11 が必要です。新しい版はそのまま上書きでき、設定も残ります。削除するときは、Windows の設定でアプリの一覧を開いてください。

<details>
<summary>Windows の警告が出たら</summary>

インストーラーにはデジタル署名がないため、Windows が確認を求めることがあります。「Windows によって PC が保護されました」と出たら、**詳細情報**、**実行**の順に押してください。

</details>

## ペット

<p align="center"><img src="assets/readme/pets.png" width="720" alt="6 匹のペットが立つ、走る、座る、眠る、飛びつく、転がる、目を回す様子"></p>

どのペットも 3D で描いたので、マウスが動いた方へ体ごと向きます。シャム猫、黒猫、茶トラ、タキシード猫、コーギー、ハスキーから選べます。犬は座ると舌を出します。鳴くときは、どのペットも口を開けます。

## 自作のエンジン

puwpet は、独自に開発した puw3D-engine でペットを描いています。

体の形、毛の色、やわらかい影、しっぽの揺れは、どれもこのエンジンが描いています。puwpet に入っているので、追加のインストールはいりません。エンジンのソースコードは公開していません。

## できること

| あなたの操作 | ペットの動き |
|---|---|
| マウスを動かす | 歩くか走って追いかけ、そばで止まる |
| スクロールする | 丸くなり、その向きに転がる |
| マウスを何度も回す、強く振る | 目を回して倒れ、頭のまわりを星が回る |
| マウスを軽く振る | うれしそうに目を細めて一回りする |
| クリックする | 点に前足を乗せ、小さな線が飛び散る |
| 左ボタンを押したまま動かす | ポインターに飛びつき、前足でつかんだまま後ろ足で走る |
| キーボードを打つ | 座って、小さなキーボードを一緒に打つ |
| Ctrl キーを押し続ける | その場で止まり、なでさせてくれる |
| Ctrl キーを押したままマウスでなでる | 頭をすり寄せ、ハートが浮かぶ。なで続けると、おなかを見せて寝転ぶ |
| マウスを止めておく | 座って一度鳴き、あたりを見回す。猫は前足をなめる。犬は後ろ足で体をかき、跳ねながらくるくる回る。もう一度見回すと、伸びをして眠る |

止まるとしっぽを揺らします。しっぽと耳とひげは、動きに合わせてふわりと揺れます。鳴き声は、選んだ言語で小さなふきだしに出ます。マウスを動かせば、いつでもすぐに追いかけてきます。

## 設定

時計のそばにある猫のアイコンを押します。選ぶとすぐペットが変わります。

<p align="center"><img src="assets/readme/settings-ja.png" width="420" alt="puwpet の設定画面"></p>

大きさは 3 種類。ベトナム語、英語、簡体字中国語、韓国語、日本語、タイ語、ロシア語、スペイン語、ポルトガル語、ドイツ語、フランス語の 11 言語で使えます。

マウスの矢印は小さな黒い点になります。白い矢印のままがよければ「マウスポインターを点にする」をオフにしてください。「フラット表示」をオンにすると、アニメのような見た目になります。

一番下の「情報」でバージョンを確認でき、ボタンから GitHub のページを開けます。

## 知っておきたいこと

- ペットの下にあるものも、そのままクリックできます。
- 全画面のゲームや動画の間はペットが隠れ、矢印が戻ります。
- 終了するには、時計のそばの猫のアイコンを右クリックします。
- puwpet はインターネットを使いません。
- 文字を打っても、ペットにわかるのはキーが押されたことだけです。どのキーかはわかりません。

## ビルド

puw3D-engine は非公開のため、ここにあるコードだけではビルドできません。puwpet を使うには[インストーラーをダウンロード](https://github.com/erikpuw/puwpet/releases/latest)してください。

## ライセンス

このリポジトリのコードは [MIT](LICENSE) です。puw3D-engine は含みません。使用しているライブラリは [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md) に記載しています。

## 謝辞

マウスを追うペットという発想と多くの動きは、[PetCursor](https://github.com/DivXPro/PetCursor) と [cat-cursor](https://github.com/brocketdesign/cat-cursor) から着想を得ました。絵とコードは puwpet 独自のものです。どちらのプロジェクトも puwpet とは関係ありません。
