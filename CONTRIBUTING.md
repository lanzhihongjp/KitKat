# 参与开发

欢迎提 Issue 和 PR。流程是普通的 fork 加 PR：

```sh
git clone https://github.com/<你的用户名>/KitKat.git
cd KitKat && git switch -c <分支名>
```

改完推到你自己的 fork，向 `lanzhihongjp/KitKat` 的 `main` 开 PR。这个项目不含 CLA，提交即表示你的贡献按 [GPL-3.0](LICENSE) 并入仓库。

## 本地开发

| 改什么 | 需要 | 怎么跑 |
|---|---|---|
| `web/`（猫、键盘、动作，两端共用） | Python 3 | `python3 tools/serve.py`，浏览器打开 <http://127.0.0.1:8765/index.html?dev> |
| `mac/` | macOS 12+、Xcode 命令行工具 | `sh mac/build.sh && open build/KitKat.app` |
| `win/` | Node.js 22+、Rust | `cd win && npm ci && npm start`（安装包要在 Windows 上 `npm run dist`） |
| `site/`（下载页） | Node.js 22+ | `node tools/site/build.js`，产物在 `_site/` |

页面地址加 `?dev` 后，控制台里的 `cat.freeze()`、`cat.step(秒)`、`cat.test(名字)` 可以停住时间、逐帧推进、播放某个动作，方便截图对比。

mac 版第一次构建时会在 `signing/` 生成一张只属于你这台机器的证书，用来保持「输入监控」授权。不要提交 `signing/`。

## 改代码时守住的约束

- **隐私**：外壳只把「哪个键按下 / 抬起」传给页面，记忆只存次数和时长；不记录、不持久化、不外传具体按键。
- **两端同步**：菜单项、设置键名、默认值、`cat.options` 字段在 mac 和 Windows 两边保持一致。
- **`web/` 不分平台**：页面只用 `window.webkit.messageHandlers` 和 `KeyboardEvent.code`，平台差异放在外壳。
- **可调参数只在 `web/tuning.js` 定义**：外壳只存与默认值不同的项。
- **记忆兼容**：`web/life.js` 的 `load()` 只认已知字段，加字段要加进 `DAY_FIELDS`。
- **打包范围**：mac 只拷 `web/*.html`、`web/*.js`、`THREE_LICENSE`；新脚本要写进对应构建脚本。

## PR 检查

PR 会自动构建受影响的平台。本 fork 不含自动更新，也没有配置发布签名密钥；tag 发布前需要先自行配置 CI secrets。

## 许可

你的贡献按 [GPL-3.0](LICENSE) 并入本仓库。原始上游代码的版权声明见 [NOTICE.md](NOTICE.md)。
