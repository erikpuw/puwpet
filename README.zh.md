<p align="center">
  <img src="assets/icon.svg" width="96" alt="puwpet 图标">
</p>

<h1 align="center">puwpet</h1>

<p align="center"><b>在 Windows 上追着鼠标跑的小宠物。</b></p>

<p align="center">
  四只猫和两只狗，会在指针旁奔跑、打滚、扑抓、坐下和睡觉。<br>
  免费开源，用 Rust 编写。安装程序约 1 MB。
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.vi.md">Tiếng Việt</a> · <b>简体中文</b> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="https://github.com/erikpuw/puwpet/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/puwpet?label=最新版" alt="最新版本" valign="middle"></a></p>

<p align="center"><img src="assets/readme/tour.webp" width="100%" alt="暹罗猫和哈士奇追着指针跑、打滚、扑抓、头晕摔倒，然后坐下睡着"></p>

<p align="center"><sub>左边是暹罗猫，右边是哈士奇，跟着同一个鼠标。</sub></p>

> **请只从作者处下载。** puwpet 只在 [github.com/erikpuw/puwpet](https://github.com/erikpuw/puwpet) 发布。其他网站的副本可能被改动过。

[安装](#安装) · [宠物](#宠物) · [它会做什么](#它会做什么) · [设置](#设置) · [须知](#须知) · [自行构建](#自行构建)

## 安装

1. 从[最新版本](https://github.com/erikpuw/puwpet/releases/latest)下载 `puwpet-setup-v*-x64.exe` 并打开。
2. 在右上角选择语言。
3. 选择文件夹、快捷方式，以及是否随 Windows 启动。
4. 点击**安装**，然后点击**完成**。

需要 64 位 Windows 10 或 11。新版本可以直接覆盖安装，设置会保留。要卸载，请打开 Windows 设置中的应用列表。

<details>
<summary>Windows 显示警告？</summary>

安装程序没有数字签名，Windows 可能会先询问。如果看到“Windows 已保护你的电脑”，点击**更多信息**，再点击**仍要运行**。

</details>

## 宠物

<p align="center"><img src="assets/readme/pets.png" width="720" alt="六只宠物站立、奔跑、坐下、睡觉、扑抓、打滚和头晕的样子"></p>

可选暹罗猫、黑猫、橘猫、奶牛猫、柯基犬或哈士奇。它们会的动作都一样，两只狗还会吐舌头。

## 它会做什么

| 当你 | 宠物会 |
|---|---|
| **移动鼠标** | 走着或跑着跟上，然后停在旁边 |
| **滚动滚轮** | 缩成一团，顺着滚动方向打滚 |
| **转几圈鼠标，或用力晃动** | 头晕摔倒 |
| **轻轻晃动鼠标** | 开心地眯起眼，转一圈 |
| **点击** | 把爪子按在圆点上，溅出几道小线 |
| **按住左键拖动** | 扑向指针，前爪抓住它，后腿跟着跑 |
| **让鼠标不动** | 坐下，伸懒腰，然后睡着 |
| **等待电脑忙完** | 坐下陪你一起等 |

停下时，宠物会摇尾巴。坐下后，猫会收起尾巴，狗会继续摇。坐一会儿，它会用文字叫几声，写法随所选语言而变。

## 设置

点击时钟旁的猫咪图标打开设置。选好后，宠物立即变化。

<p align="center"><img src="assets/readme/settings-en.png" width="420" alt="puwpet 设置窗口"></p>

- **宠物和大小：** 六只宠物，小、中、大三种尺寸。
- **语言：** 越南语、英语、简体中文、韩语、日语或泰语。
- **将鼠标指针变成圆点：** 默认开启。白色箭头会变成小黑点。关闭此项或退出 puwpet，箭头就会恢复。
- **平面上色：** 让宠物看起来像平面图画。
- **开机时启动：** 每次登录都能看到它。

## 须知

- 宠物不会挡住点击，它下面的东西照常可用。
- 全屏玩游戏、看视频或放幻灯片时，宠物会隐藏，原来的指针会恢复。
- 要退出，请右键点击时钟旁的猫咪图标。
- puwpet 不使用网络。

## 自行构建

需要 [Rust](https://rustup.rs)。以下命令会把安装程序放到 `dist`：

```powershell
powershell -ExecutionPolicy Bypass -File scripts/package.ps1
```

想不安装直接试用，请运行 `cargo run --release`。

## 许可证

[MIT](LICENSE)。所用的库列在 [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md) 中。

## 致谢

宠物跟随鼠标的想法和许多动作来自 [PetCursor](https://github.com/DivXPro/PetCursor) 和 [cat-cursor](https://github.com/brocketdesign/cat-cursor)。puwpet 的图像和代码是自己的。这两个项目与 puwpet 没有关联。
