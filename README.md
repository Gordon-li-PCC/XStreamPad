<p align="center"><img src="assets/branding/logo-256.png" width="104" alt="XStreamPad"></p>

# XStreamPad · X流柄

在 Windows 电脑上用键盘、鼠标和手柄玩 Xbox 或 PlayStation。你可以直接在电脑上看串流画面，也可以看电视或采集卡画面，让电脑负责输入。PlayStation 连接面向家庭局域网。

**[下载 1.2.3b 正式版 · Windows x64](https://github.com/Gordon-li-PCC/XStreamPad/releases/download/v1.2.3b/XStreamPad-1.2.3b-windows-x64.zip)** · [更新说明](https://github.com/Gordon-li-PCC/XStreamPad/releases/tag/v1.2.3b) · [SHA-256](https://github.com/Gordon-li-PCC/XStreamPad/releases/download/v1.2.3b/SHA256SUMS.txt) · [反馈问题](https://github.com/Gordon-li-PCC/XStreamPad/issues)

![专业电竞主题，首页可选择主机、控制方案和连接模式](docs/images/1.2.3b/esports.png)

## 选择适合你的玩法

| 使用场景 | 首页模式 | 操作方式 |
| --- | --- | --- |
| 在电脑上直接玩 | 串流直连 | 选择局域网主机和游戏方案，点击 Play，在电脑上接收画面和声音。 |
| 用电视或采集卡看画面 | 低延迟键鼠 | 配合外部画面使用键鼠控制，按实际设备选择画面输出。 |
| 已在使用 Veyra | Veyra 联动 | 在 Veyra 中连接主机，X流柄负责把键鼠操作映射为虚拟手柄输入。 |

**首次使用**：完整解压 ZIP，保留 `runtime`，双击 `XStreamPad.exe`。按首页教程登录或配对设备。升级前先退出旧版并备份 `config`，可将该文件夹复制到新版本目录继续使用。

## 1.2.3b · 用户体验优化

**从步行到驾驶。** 支持的 Xbox 和 PS5 方案可以尝试上下车自动切换图层。开启画面内键鼠提示后，电脑画面中识别到的手柄按钮会显示为当前绑定的键帽或鼠标图标。这两项功能处于实验阶段，可按游戏单独调整。

**让鼠标转向更平滑。** 在「设置 → 灵敏度」调整渐进转向、视角和瞄准灵敏度。也可以把 Xbox 或 PlayStation 手柄接到电脑上，与键鼠共用，按需开启手柄反馈。

**每个平台都有自己的方案。** 在「设置 → 按键绑定」下方打开「按键配置表」，左侧选择游戏，右侧复制、导入或导出配置。默认按 `F8` 启用或挂起映射，按 `F7` 查看键位表；与其他软件冲突时可自行改键。

![现代桌面主题，左侧可切换平台和手柄方案](docs/images/1.2.3b/desktop.png)

### 网络往返与本机输入

修复了 PlayStation 局域网直连时 RTT 不显示的问题。根据开发者反馈，**RTT 传输表现提升约 27%**，具体效果受设备和网络环境影响。RTT 反映主机链路的往返时间，不能直接换算为按键到画面的延迟。

下图单独测量电脑内部的输入交接。1000 Hz 本机模拟中，1 ms 内完成交接的比例由 **45.6% 提高至 82.8%**。对比的是优化前后的测试构建，未计入网络和游戏渲染。

![本机调度测试：1 ms 内完成输入交接的比例增加 37.2 个百分点](docs/images/1.2.3b/input-timing.png)

## 项目与版本

维护者：[Gordon-li-PCC](https://github.com/Gordon-li-PCC) · Windows x64 · 中文 / English

1.2.3b 的程序请从 [Releases](https://github.com/Gordon-li-PCC/XStreamPad/releases/tag/v1.2.3b) 下载。仓库中公开的程序源码对应 [1.2.1c 完整源码](https://github.com/Gordon-li-PCC/XStreamPad/releases/download/v1.2.1c/XStreamPad-1.2.1c-source.zip)。GitHub 自动生成的标签归档不包含 1.2.3b 的完整构建源码。

XStreamPad brings Xbox and PlayStation LAN streaming, keyboard and mouse mapping, and controller support to Windows. [Download the Windows x64 release](https://github.com/Gordon-li-PCC/XStreamPad/releases/tag/v1.2.3b). The published application source is for 1.2.1c, not the 1.2.3b binary.

**项目基于 [thedarkcr0w / XMouse](https://github.com/thedarkcr0w/Xmouse) 衍生开发。感谢原作者分享成果，并支持我们继续学习和向上游贡献。**

**公开、免费使用**：不出售软件，不设置付费功能或付费解锁。赞助完全自愿，仅用于支持开发，与软件功能、使用权限及授权权益无关。软件可在设置中切换中文和英文。

XStreamPad is a learning project derived from XMouse. It is publicly available and free to use, with no paid features or unlocks. Donations are optional and grant no additional features or licensing rights. Chinese and English are available in Settings.

## 开发缘起

开发这款软件，最初是为了解决我自己遇到的一个问题。在使用采集画面软件玩 Xbox 时，我发现开启其中的键鼠映射功能后，画面会被锁定在 30 帧，影响了游戏的流畅体验。

于是，我萌生了做一款适合自己使用的工具的想法：希望在保持画面流畅的同时，也能按照自己的习惯使用键盘和鼠标控制 Xbox。XStreamPad 就这样在原项目的基础上，经过不断调整和完善，逐渐成形。

这是我开始学习编程的第一个项目。我的初心是解决自己遇到的问题，并把有用的工具免费分享给其他人；今后也会继续保持这一初心。

开发过程中，主要由我提出想法、功能需求和执行逻辑，使用 AI 工具辅助编写代码，再由我检查生成的代码并进行测试验证，同时持续学习和理解实现。已有自动测试不能替代真实主机和游戏场景验证，测试功能会如实标注验证范围。

## 公开源码编译说明（1.2.1c）


以下步骤构建 1.2.1c 的 Rust 主程序。PS 功能还需要单独构建原生 DLL；本节说明两部分的构建要求。

1. 安装 Rust stable 的 **x86_64-pc-windows-msvc** 工具链。
2. 安装 Visual Studio 2022 Build Tools，勾选“使用 C++ 的桌面开发”和 Windows 10/11 SDK（需要 link.exe、cl.exe、rc.exe）。
3. 安装 CMake 并加入 PATH。首次构建需下载 Cargo.lock 锁定的依赖。
4. 在本项目根目录运行：

```powershell
$env:CMAKE_POLICY_VERSION_MINIMUM = '3.5'
cargo build --locked --release --bin xstreampad
cargo test --locked --release --all-targets -- --test-threads=1
```

程序输出为 `target/release/xstreampad.exe`；如果设置了 `CARGO_TARGET_DIR` 则在相应目录。首次运行默认将配置写入 Windows 用户配置目录；旁边放置 `portable.flag` 后改用 EXE 同目录的 `config`。

### PS 原生组件

当前 PS 实现由主程序加载 `xsp_ps.dll`，尚未改造成独立进程插件。构建入口为 [native/ps_bridge/CMakeLists.txt](native/ps_bridge/CMakeLists.txt)，使用 C++23、CMake 3.24 或更新版本及支持所需特性的 MSVC 工具链；本地构建记录使用 MSVC 14.52.37025。

- 协议核心源码在 [third_party/chiaki-ng-core](third_party/chiaki-ng-core)，版本为 `d713658fd038078afcac68fa33e5a0094e169de9`，包含本地适配修改。
- 原生依赖通过 vcpkg 获取 curl、OpenSSL 和 zlib，使用 `x64-windows-static-md-release` triplet；具体版本见 [依赖记录](licenses/ps/native-dependencies.json)。
- [tools/build-ps-bridge.cmd](tools/build-ps-bridge.cmd) 保留当前开发机的工具绝对路径和 `X:` 映射。其他电脑需要按实际安装位置调整路径并准备 vcpkg 依赖，不能直接将此脚本当成通用的一键构建入口。
- 构建后将 `xsp_ps.dll` 及其所需的 Visual C++ 运行库放到主程序旁。仅执行 `cargo build` 不会生成该 DLL。

[assets/runtime](assets/runtime) 中的 ViGEmClient DLL 和 ViGEmBus 安装程序是现有 `include_bytes!` 的构建资源，已随本次源码保留；安装驱动仍是运行时的独立操作。第三方组件保留各自许可。

源码快照中部分 NOTICE 和版本记录保留了早期准备时的描述；当前源码、发行状态和 PS 集成范围以本 README 为准。这次同步未修改程序实现，也未将许可兼容性标记为已解决。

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

赞助完全自愿，仅用于支持开发，不是购买授权，不解锁额外功能，也不改变软件的使用权限或授权权益。不赞助也可以免费使用全部已提供的功能。软件设置页中可点击二维码放大。

| 微信支付 | 支付宝 |
| --- | --- |
| <img src="assets/support/wechat-qr.png" width="220" alt="微信支付赞助二维码"> | <img src="assets/support/alipay-qr.png" width="220" alt="支付宝赞助二维码"> |


## 致谢原作者

特别感谢 **thedarkcr0w** 创作并分享了 [Xmouse](https://github.com/thedarkcr0w/Xmouse)。XStreamPad 是在 Xmouse 的基础上，结合我自己的使用需求逐步修改和完善而来的；原项目为这次开发提供了重要的起点。

感谢原作者投入的时间与精力，也感谢他愿意公开项目，让我有机会学习其实现，并在此基础上继续探索适合自己的 Xbox 串流与键鼠映射体验。

2026 年 12 月 10 日，原作者在 [XMouse #5 的公开回复](https://github.com/thedarkcr0w/Xmouse/issues/5#issuecomment-7571387416)中回应了我们的许可与衍生项目沟通，表达了让所有人免费使用的初衷，并欢迎我们通过 Pull Request 提交代码、翻译和功能改进。非常感谢他的理解与支持。

[XMouse 贡献分支](https://github.com/Gordon-li-PCC/Xmouse_upstream/tree/feature/chinese-localization) 用于整理可供上游审阅的改进。


继承的应用代码继续保留 [CC BY-NC-SA 4.0 许可证](LICENSE)和原作者署名，第三方代码、字体及资源分别遵守各自的许可，详见 [第三方说明](THIRD_PARTY_NOTICES.md)。本次同步保留 CC BY-NC-SA 4.0 正文，并补充上游版权与署名说明。

原项目地址：**[thedarkcr0w / Xmouse](https://github.com/thedarkcr0w/Xmouse)**

## Copyright & Attribution

Copyright © 2026 thedarkcr0w. All rights reserved subject to the [CC BY-NC-SA 4.0](LICENSE) license.

Any publicly distributed fork, modification, or derivative of XMouse must provide appropriate credit to the original author.

- **Original project:** XMouse
- **Original author:** thedarkcr0w
- **Original repository:** https://github.com/thedarkcr0w/Xmouse

Attribution must be retained in a reasonable and accessible manner. Commercial use requires prior written permission from the copyright holder.


## 免责声明

Xbox、PlayStation 和游戏名称属于各自权利人。本项目与 Microsoft、Sony 或游戏发行商无隶属或背书关系。
