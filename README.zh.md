<p align="center">
  <img src="assets/icon.svg" width="96" alt="puwpet 图标">
</p>

<h1 align="center">puwpet</h1>

<p align="center"><b>在 Windows 上追着鼠标跑的 3D 小宠物。</b></p>

<p align="center">
  四只猫、两只狗，在鼠标旁边跑、打滚、扑抓、打盹。<br>
  免费，安装程序约 1 MB。
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.vi.md">Tiếng Việt</a> · <b>简体中文</b> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="README.ru.md">Русский</a> · <a href="README.es.md">Español</a> · <a href="README.pt.md">Português</a> · <a href="README.de.md">Deutsch</a> · <a href="README.fr.md">Français</a> · <a href="https://github.com/erikpuw/puwpet/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/puwpet?label=最新版" alt="最新版本" valign="middle"></a></p>

<p align="center"><img src="assets/readme/tour.webp" width="100%" alt="暹罗猫和哈士奇追着指针跑、打滚、扑抓、头晕摔倒、舔爪或挠痒，然后睡着"></p>

<p align="center"><sub>左边是暹罗猫，右边是哈士奇，跟着同一个鼠标。</sub></p>

> **请只从作者处下载。** puwpet 只在 [github.com/erikpuw/puwpet](https://github.com/erikpuw/puwpet) 发布。其他网站的副本可能被改动过。

[安装](#安装) · [宠物](#宠物) · [自己的引擎](#自己的引擎) · [它会做什么](#它会做什么) · [设置](#设置) · [须知](#须知) · [自行构建](#自行构建)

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

每只宠物都是我们用 3D 画的，鼠标往哪走，它就朝哪转。可以选暹罗猫、黑猫、橘猫、奶牛猫、柯基犬或哈士奇。两只狗坐下时会吐舌头，每只宠物叫的时候都会张嘴。

## 自己的引擎

puwpet 使用自主开发的 puw3D-engine 绘制每只宠物。

身形、毛色、柔和的阴影和摇摆的尾巴，都由它画出来。引擎已经包含在 puwpet 里，不用另外安装。引擎的源代码不公开。

## 它会做什么

| 当你 | 宠物会 |
|---|---|
| 移动鼠标 | 走着或跑着跟上，然后停在旁边 |
| 滚动滚轮 | 缩成一团，顺着滚动方向打滚 |
| 转几圈鼠标，或用力晃动 | 头晕摔倒，星星绕着头转 |
| 轻轻晃动鼠标 | 开心地眯起眼，转一圈 |
| 点击 | 把爪子按在圆点上，溅出几道小线 |
| 按住左键拖动 | 扑向指针，前爪抓住它，后腿跟着跑 |
| 敲键盘 | 坐下来，拿出小键盘跟着敲 |
| 按住 Ctrl | 站着不动，让你摸 |
| 按住 Ctrl，用鼠标抚摸它 | 蹭蹭你，冒出爱心。多摸一会儿，它会翻身露出肚皮 |
| 让鼠标不动 | 坐下，叫一声，四处看看。猫会舔爪子。狗会用后腿挠痒，再蹦跳着转圈。再看看四周，伸个懒腰，然后睡着 |

停下时，宠物会摇尾巴。尾巴、耳朵和胡须会随着动作轻轻晃动。叫声会用你选的语言写在小气泡里。只要一动鼠标，它就会马上跟过来。

## 设置

点击时钟旁的猫咪图标。选好后，宠物马上就变。

<p align="center"><img src="assets/readme/settings-zh.png" width="420" alt="puwpet 设置窗口"></p>

宠物有三种大小。界面支持 11 种语言：越南语、英语、简体中文、韩语、日语、泰语、俄语、西班牙语、葡萄牙语、德语和法语。

鼠标箭头会变成一个小黑点。想保留白色箭头，关掉“将鼠标指针变成圆点”即可。打开“平面上色”，宠物会更像卡通画。

底部的“关于”显示版本号，并有按钮可打开 GitHub 页面。

## 须知

- 宠物下面的东西照样可以点。
- 全屏玩游戏或看视频时，宠物会躲起来，鼠标箭头也会恢复。
- 要退出，右键点击时钟旁的猫咪图标。
- puwpet 不联网。
- 你打字时，宠物只知道有键被按下，不知道是哪个键。

## 自行构建

puw3D-engine 不公开，所以只用这里的代码无法构建。想使用 puwpet，请[下载安装程序](https://github.com/erikpuw/puwpet/releases/latest)。

## 许可证

本仓库中的代码采用 [MIT](LICENSE) 许可证，不包括 puw3D-engine。所用的库列在 [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md) 中。

## 致谢

宠物跟随鼠标的想法和许多动作来自 [PetCursor](https://github.com/DivXPro/PetCursor) 和 [cat-cursor](https://github.com/brocketdesign/cat-cursor)。puwpet 的图像和代码是自己的。这两个项目与 puwpet 没有关联。
