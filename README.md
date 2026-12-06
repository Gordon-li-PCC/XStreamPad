<p align="center"><img src="assets/branding/logo-256.png" width="160" alt="XStreamPad logo"></p>

# XStreamPad · X流柄

**Xbox 串流 + 键鼠映射手柄**  
全称：XBOX Streaming & Mapping Control Pad  
首发版：1.0.0（SMC 仅用于文档和版本信息）

维护者：**Gordon-li-PCC**  
项目仓库：https://github.com/Gordon-li-PCC/XStreamPad  
下载发行版：https://github.com/Gordon-li-PCC/XStreamPad/releases

XStreamPad（中文名：X流柄）是一款面向 Windows 的 Xbox 串流与键鼠映射工具。它将键盘、鼠标操作转换为手柄输入，让你按照自己的习惯控制 Xbox：既可以在电脑上串流游玩，也可以用电视显示画面、由电脑负责键鼠控制。

## 开发缘起

开发这款软件，最初是为了解决我自己遇到的一个问题。在使用采集画面软件玩 Xbox 时，我发现开启其中的键鼠映射功能后，画面会被锁定在 30 帧，影响了游戏的流畅体验。

于是，我萌生了做一款适合自己使用的工具的想法：希望在保持画面流畅的同时，也能按照自己的习惯使用键盘和鼠标控制 Xbox。XStreamPad 就这样在原项目的基础上，经过不断调整和完善，逐渐成形。

## 软件介绍

### 首页：选择主机，开始游玩

在首页选择 Xbox 主机和键位方案，按需要切换“串流直连”或“低延迟键鼠”，再启动连接。首页同时提供画面显示位置和灵敏度入口，方便在开始游戏前调整。

![XStreamPad 首页：主机选择、连接模式、键位方案与灵敏度入口](assets/screenshots/01-home.png)

### 串流与键位表：随时查看，随时切换

游戏画面在独立窗口中显示，主控制页保留连接状态和常驻键位表。按 **F8** 可在启用映射与挂起映射之间切换；挂起后释放键鼠，方便回到桌面操作。按 **F7** 可显示或隐藏串流画面中的操作表，主控制页上的键位表仍可随时查看。

![XStreamPad 串流画面与主控制页：F8 挂起映射、常驻键位表和 F7 操作表](assets/screenshots/02-streaming-and-keymap-redacted.png)

### 映射反馈：看见每一次输入

启用映射后，主控制页显示手柄按键反馈，方便检查键鼠输入是否触发了预期的手柄动作。右侧键位表同时列出基础按键、摇杆移动、慢走和组合键，便于边操作边核对。

![XStreamPad 映射启用界面：手柄反馈与对应键位表](assets/screenshots/03-mapping-feedback-redacted.png)

### Keys 配置：按自己的习惯绑定

在可视化键盘和鼠标上选择按键，为它指定手柄动作；也可以查看当前图层中还没有绑定的手柄按键。支持鼠标侧键、滚轮、左右修饰键、手柄组合键，以及步行、载具等不同图层。

配置文件支持加载、保存和新建。外部配置加载到软件时会复制到专用目录，后续在软件里修改绑定，不会覆盖原始文件。

![XStreamPad Keys 配置页：键盘、鼠标、图层、配置管理与未绑定提示](assets/screenshots/04-keys.png)

## 主要功能

- **两种画面使用方式**：在电脑上串流游玩，或用电视显示画面、电脑发送键鼠控制。
- **自定义键鼠映射**：支持左右修饰键、鼠标侧键和滚轮，也能用一个按键触发多个手柄按键，例如 `V → L3 + R3`。
- **多图层布局**：为步行、载具等场景分别配置，支持按顺序切换或直接跳转到指定图层。
- **慢走与线性油门**：慢走可选择作用于左摇杆或右摇杆并设置开度；线性油门可调整起始开度和渐变时长。
- **分项灵敏度**：提供全局灵敏度，以及视角、瞄准各自的横向和纵向调整。
- **键位提示与反馈**：Keys 未绑定提示、主控制页常驻键位表、F7 操作表和手柄按键反馈。
- **独立输入处理**：键鼠采集与发送脱离界面刷新，减少界面操作对控制响应的影响。
- **配置与界面**：支持独立配置文件、中英文切换，以及跳过登录后的受限浏览。

## 编译（Windows x64）

1. 安装 Rust stable 的 **x86_64-pc-windows-msvc** 工具链。
2. 安装 Visual Studio 2022 Build Tools，勾选“使用 C++ 的桌面开发”和 Windows 10/11 SDK（需要 link.exe、cl.exe、rc.exe）。
3. 安装 CMake 并加入 PATH。首次构建需下载 Cargo.lock 锁定的依赖。
4. 在本项目根目录运行：

```powershell
cargo build --locked --release --bin xstreampad
cargo test --locked --release --all-targets -- --test-threads=1
```

程序输出为 `target/release/xstreampad.exe`；如果设置了 `CARGO_TARGET_DIR` 则在相应目录。首次运行默认将配置写入 Windows 用户配置目录；旁边放置 `portable.flag` 后改用 EXE 同目录的 `config`。

Windows 原生输入线程集成测试会短暂创建窗口、改变焦点，需要在有桌面的本机单独执行：

```powershell
cargo test --locked --release --lib native_receiver_maps_while_owner_ui_is_blocked_and_restores_registration -- --ignored --nocapture --test-threads=1
```

其他被忽略的网络/环境测试不属于普通离线回归。无实际 Xbox 的自动测试使用模拟会话，不能代替真实串流和游戏测试。

## 支持与反馈

- **Discord**：https://discord.gg/YDK7jNjmV
- **国内 QQ 群**：**376397536**（洛圣都旅游局），可扫描下方入群码。
- **软件问题与功能建议**：https://github.com/Gordon-li-PCC/XStreamPad/issues

反馈时请提供软件版本、电脑/电视模式、问题现象和复现步骤。更多说明见 [支持与反馈](docs/SUPPORT.md)。

<img src="assets/support/qq-group.png" width="300" alt="QQ群 376397536 入群码">

## 自愿赞助

🙇‍感谢使用这款软件，如果软件实实在在的给你提供了帮助，自愿投喂🥰十分的感谢

赞助完全自愿，不是购买授权，也不解锁额外功能。软件设置页中可点击二维码放大。

| 微信支付 | 支付宝 |
| --- | --- |
| <img src="assets/support/wechat-qr.png" width="220" alt="微信支付赞助二维码"> | <img src="assets/support/alipay-qr.png" width="220" alt="支付宝赞助二维码"> |

## 项目结构

| 路径 | 用途 |
| --- | --- |
| `src/` | 主程序和运行时逻辑 |
| `tests/` | 键位、灵敏度、图层、慢走等回归 |
| `examples/` | 方案导出、串流诊断、本地虚拟手柄检查 |
| `assets/` | 字体、手柄轮廓、品牌图片和 Windows 清单 |
| `tools/` | 编译打包、签名和许可收集脚本 |
| `licenses/` | 锁定依赖的许可证及清单 |
| `docs/` | 使用、签名和第三方许可说明 |

请勿提交个人 `config/`、`xbox-tokens.json`、日志、证书私钥或本机打包输出。`.gitignore` 已排除这些内容。

## 致谢原作者

特别感谢 **thedarkcr0w** 创作并分享了 [Xmouse](https://github.com/thedarkcr0w/Xmouse)。XStreamPad 是在 Xmouse 的基础上，结合我自己的使用需求逐步修改和完善而来的；原项目为这次开发提供了重要的起点。

感谢原作者投入的时间与精力，也感谢他愿意公开项目，让我有机会学习其实现，并在此基础上继续探索适合自己的 Xbox 串流与键鼠映射体验。

原项目地址：**[thedarkcr0w / Xmouse](https://github.com/thedarkcr0w/Xmouse)**

## 免责声明

Xbox 和游戏名称属于各自权利人。本项目与 Microsoft、Xbox 或游戏发行商无隶属或背书关系。
