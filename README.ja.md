<p align="center">
  <img src="assets/icon.svg" width="96" alt="puwpet のアイコン">
</p>

<h1 align="center">puwpet</h1>

<p align="center"><b>Windows でマウスを追いかける小さなペット。</b></p>

<p align="center">
  猫 4 匹と犬 2 匹が、ポインターのそばで走り、転がり、飛びつき、座って眠ります。<br>
  無料のオープンソースで、Rust 製です。インストーラーは約 1 MB です。
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh.md">简体中文</a> · <b>日本語</b> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="https://github.com/erikpuw/puwpet/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/puwpet?label=最新版" alt="最新リリース" valign="middle"></a></p>

<p align="center"><img src="assets/readme/tour.webp" width="100%" alt="シャム猫とハスキーがポインターを追いかけ、転がり、飛びつき、目を回して倒れ、座って眠る様子"></p>

<p align="center"><sub>左がシャム猫、右がハスキー。同じマウスを追いかけています。</sub></p>

> **必ず作者の配布元からダウンロードしてください。** puwpet の配布元は [github.com/erikpuw/puwpet](https://github.com/erikpuw/puwpet) だけです。ほかのサイトのものは改変されているおそれがあります。

[インストール](#インストール) · [ペット](#ペット) · [できること](#できること) · [設定](#設定) · [知っておきたいこと](#知っておきたいこと) · [ビルド](#ビルド)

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

シャム猫、黒猫、茶トラ、タキシード猫、コーギー、ハスキーから選べます。どのペットも同じ動きができます。犬は舌も出します。

## できること

| あなたの操作 | ペットの動き |
|---|---|
| **マウスを動かす** | 歩くか走って追いかけ、そばで止まる |
| **スクロールする** | 丸くなり、その向きに転がる |
| **マウスを何度も回す、強く振る** | 目を回して倒れる |
| **マウスを軽く振る** | うれしそうに目を細めて一回りする |
| **クリックする** | 点に前足を乗せ、小さな線が飛び散る |
| **左ボタンを押したまま動かす** | ポインターに飛びつき、前足でつかんだまま後ろ足で走る |
| **マウスを止めておく** | 座って伸びをし、やがて眠る |
| **パソコンの処理を待つ** | 座って一緒に待つ |

止まるとしっぽを揺らします。座ると、猫はしっぽをたたみ、犬は振り続けます。しばらくすると文字で鳴きます。鳴き声は選んだ言語で表示されます。

## 設定

時計のそばにある猫のアイコンを押すと設定が開きます。選ぶとすぐにペットが変わります。

<p align="center"><img src="assets/readme/settings-en.png" width="420" alt="puwpet の設定画面"></p>

- **ペットと大きさ：** 6 匹。大きさは小、中、大です。
- **言語：** ベトナム語、英語、簡体字中国語、韓国語、日本語、タイ語。
- **マウスポインターを点にする：** 最初からオンです。白い矢印が小さな黒い点になります。オフにするか puwpet を終了すると矢印に戻ります。
- **フラット表示：** 平面の絵のような見た目になります。
- **Windows 起動時に実行：** ログインするたびにペットが現れます。

## 知っておきたいこと

- ペットはクリックの邪魔をしません。下にあるものもそのまま使えます。
- ゲーム、動画、スライドを全画面にすると、ペットは隠れ、元のポインターに戻ります。
- 終了するには、時計のそばの猫のアイコンを右クリックします。
- puwpet はインターネットを使いません。

## ビルド

[Rust](https://rustup.rs) が必要です。次のコマンドで `dist` にインストーラーができます。

```powershell
powershell -ExecutionPolicy Bypass -File scripts/package.ps1
```

インストールせずに試すには `cargo run --release` を実行します。

## ライセンス

[MIT](LICENSE)。使用しているライブラリは [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md) に記載しています。

## 謝辞

マウスを追うペットという発想と多くの動きは、[PetCursor](https://github.com/DivXPro/PetCursor) と [cat-cursor](https://github.com/brocketdesign/cat-cursor) から着想を得ました。絵とコードは puwpet 独自のものです。どちらのプロジェクトも puwpet とは関係ありません。
