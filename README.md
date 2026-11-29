# KitKat

一只趴在键盘上的桌面猫：你打字它伸爪按键，动鼠标它扭头看；摸摸头会眯眼，没人理就睡着，被烦到了会用尾巴捶桌。

> 本项目是从 KeyCat 的历史 GPL-3.0 源码快照 fork 而来，由 `lanzhihongjp` 独立修改和维护。
> 与 ElloboDK 及官方 KeyCat 没有任何关联。项目名 “KitKat” 也与任何食品品牌无关。

![KitKat](assets/kitkat-tour.gif)

## 下载与安装

安装包发布在本仓库的 [Releases](https://github.com/lanzhihongjp/KitKat/releases)。目前支持：

- **macOS 12+**（Intel / Apple Silicon 通用二进制；已在 12.7.6 + Xcode CLT 14.2 验证）
- **Windows 10 / 11**（x64，WebView2）

macOS 也可以从终端安装：

```sh
curl -L -o /tmp/KitKat-macOS.zip \
  https://github.com/lanzhihongjp/KitKat/releases/latest/download/KitKat-macOS.zip \
  && unzip -qo /tmp/KitKat-macOS.zip -d /Applications \
  && open /Applications/KitKat.app
```

首次打开时，到「系统设置 → 隐私与安全性 → 输入监控」里允许 KitKat，再重新打开它。浏览器下载后提示「已损坏」时，可执行：

```sh
xattr -dr com.apple.quarantine /Applications/KitKat.app
```

Windows 下载 `KitKat-Windows-Setup.exe` 运行即可。SmartScreen 拦截时点「更多信息 → 仍要运行」。

**这个 fork 不含自动更新。** 新版本需要自己到 Releases 下载并手动替换。

## 和它相处

猫住在 mac 的菜单栏、Windows 的托盘里。右键猫或点图标打开菜单，按住猫身体可以拖动它。

- 你按哪个键，它就按哪个键；小鼠标跟着你的鼠标走，按键和滚轮会亮。
- 鼠标按在猫头上是摸头，摸久了会呼噜、踩奶；双击猫头是慢眨眼。
- 闲着会推桌上的杯子，被撞见就僵住；没人理会睡着，睡久了趴到键盘上。
- 认得快捷键：连按退格冒汗，保存点头，复制举起东西，粘贴放下。
- 连续工作约 50 分钟会趴上键盘提醒休息；深夜催你睡觉。菜单里可以开番茄钟。
- 节日和纪念日会换装，几天没见会生闷气。
- 「今日小结…」记录按键次数、摸头次数、睡眠时长和关系等级；「拍一张动图」录 3 秒 GIF。

## 隐私

外壳只把「哪个键按下 / 抬起」传给页面，用来驱动动画；只保存次数和时长，不记录你输入的具体内容。

本 fork 不含自动更新逻辑，也不会检查更新或联网下载。

## 本地构建

macOS 原生 App 需要 **macOS 12+** 和 Xcode 命令行工具：

```sh
python3 tools/serve.py   # 只看猫：http://127.0.0.1:8765/index.html?dev
sh mac/build.sh          # → build/KitKat.app
sh mac/package.sh        # → dist/KitKat-macOS.zip + .sha256
```

Windows 端需要 Node.js 22+ 和 Rust；安装包要在 Windows 上打：

```sh
cd win
npm ci
npm start
npm run dist
```

下载页：

```sh
node tools/site/build.js
```

## 目录

```text
web/     两端共用场景：猫、键盘、动作、声音、今日小结
mac/     macOS 外壳（Swift）：浮窗、菜单、键鼠监听、构建脚本
win/     Windows 外壳（Tauri/Rust）：托盘、全局键鼠钩子、安装器
site/    下载页静态站点
assets/  README、下载页用的动图和 App 图标源图
tools/   本地预览、截图、生成动图、构建下载页等脚本
```

## 来源与许可

本项目基于 [DevYangJC/KeyCat](https://github.com/DevYangJC/KeyCat) 保存的历史源码快照，提交：
`06bc85669fd62de41eeb7bf7f63f7dba12a75d35`。上游原始版本按 GPL-3.0 发布，原作者版权归 ElloboDK 所有。

本 fork 继续按 [GNU General Public License v3.0](LICENSE) 开源。你可以自由使用、修改和再分发；再分发（包括修改过的版本）时必须同样按 GPL-3.0 提供源码，并保留原始版权与来源声明。详见 [NOTICE.md](NOTICE.md)。

“KeyCat” 这个名称和原图标不属于本项目授权范围；KitKat 的图标和文案为本 fork 自行修改。请不要把本项目冒充官方 KeyCat 发布。

three.js 为 MIT 许可（见 `web/THREE_LICENSE`）；Tauri 按 MIT / Apache-2.0 双许可使用。
