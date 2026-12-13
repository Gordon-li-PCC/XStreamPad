# XStreamPad · X流柄

**[下载 1.2.3b 正式版 · Windows x64](https://github.com/Gordon-li-PCC/XStreamPad/releases/download/v1.2.3b/XStreamPad-1.2.3b-windows-x64.zip)**　[发行说明](https://github.com/Gordon-li-PCC/XStreamPad/releases/tag/v1.2.3b)　[校验文件](https://github.com/Gordon-li-PCC/XStreamPad/releases/download/v1.2.3b/SHA256SUMS.txt)　[反馈问题](https://github.com/Gordon-li-PCC/XStreamPad/issues)

![X流柄 1.2.3b：把键盘和鼠标映射成手柄输入](docs/images/1.2.3b/cover.png)

想用鼠标转动视角，开车时又习惯拿起手柄？X流柄把键鼠和接在电脑上的实体手柄合并到同一条串流控制通道。你可以在 Windows 上直接看串流，也可以坐在电视前玩，让电脑只负责控制。支持 Xbox 和家庭局域网内的 PlayStation，设置中可切换中英文。

**快速导航**　[连接主机](#connect) · [键鼠绑定](#mapping) · [手感与反馈](#feel) · [自动切层与提示](#overlay) · [性能实测](#timing) · [升级与卸载](#upgrade)

<a id="connect"></a>

## 从画面来源选择连接方式

![串流直连、低延迟键鼠、Veyra 联动的使用场景](docs/images/1.2.3b/modes.png)

1. **首次启动**：完整解压运行包，保留 `runtime`，双击 `XStreamPad.exe`。可从首页左下角重新打开「使用教程」或「新功能引导」。
2. **选择平台**：Xbox 先在主机开启远程功能，再登录微软账户。PS4 / PS5 先开启远程游玩，在家庭局域网内完成配对。首次发现失败可手动填写主机内网 IP。设备配对码为 8 位，主机用户登录密码为 4 位。
3. **选择主机**：从局域网列表选中目标。1.2.3b 的「选择并唤醒」可提前建立会话，此时仍停留在首页。点击 **Play** 可复用已建立的连接。需要释放主机时，点击「断开主机会话」。

| 专业电竞 · 查看主机与会话状态 | 现代桌面 · 选择方案和画面输出 |
| --- | --- |
| ![专业电竞首页](docs/images/1.2.3b/esports.png) | ![现代桌面首页](docs/images/1.2.3b/desktop.png) |

<details>
<summary>查看 Xbox 与 PlayStation 主机端设置对照图</summary>

![两台平台的远程功能、电源模式和局域网配对说明](docs/images/1.2.3b/setup.png)

</details>

**与 Veyra 一起用**：选择「Veyra 联动」时，在 Veyra 里连接主机，X流柄提供虚拟手柄输入。如果由 X流柄直接串流，可在「设置 → 更多设置」开启防抢占，减少 Veyra 重复发起连接导致的掉线。已建立的冲突连接仍可能需要手动关闭。

<a id="mapping"></a>

## 看着键盘改键，按游戏保存方案

在「设置 → 按键绑定」里，切换「图示」和「列表」查看同一套绑定。图示会区分已绑定、空闲和软件快捷键。点击键帽或鼠标侧键，就能检查它对应的手柄动作。步行和载具图层可以分别编辑，例如同一个 W 键在步行时控制前进，上车后控制油门。

![图形化按键绑定：键盘、鼠标侧键、滚轮和步行与载具图层](docs/images/1.2.3b/keys.png)

**换游戏时不用重新绑一遍。** 在「按键绑定」下一栏打开「按键配置表」，左侧选择游戏，右侧可以新建、复制、导入、导出，或直接打开当前平台的配置目录。内置方案能恢复默认；建议先复制再改。Xbox 与 PlayStation 独立保存方案，切回平台时会记住上次选择。

| 设置 · 主题与配置入口 | 按键配置表 · 选择和管理方案 |
| --- | --- |
| ![设置页，二维码已打码](docs/images/1.2.3b/settings.png) | ![按键配置表双栏布局](docs/images/1.2.3b/profiles.png) |

| 默认键 | 功能 | 什么时候用 |
| --- | --- | --- |
| `F8` | 启用或挂起键鼠映射 | 回到桌面操作，仍可保留电脑上的实体手柄输入 |
| `F7` | 显示或隐藏键位表 | 在串流时临时查看当前图层的绑定 |
| `F6` | 查找摇杆死区 | 鼠标小幅移动时视角没有响应 |
| `F11` | 切换全屏 | 在窗口和全屏之间切换 |

四个软件快捷键都能在「按键绑定」顶部修改。和 Veyra 快捷键冲突时，先改其中一边。

<a id="feel"></a>

## 鼠标手感与手柄反馈

**转向太急**，先在「设置 → 灵敏度」试用默认开启的渐进转向，缓解快速移动时过早打满摇杆和反向拖尾。**小幅移动没反应**，优先校准死区，再分开调整视角与瞄准的横纵向灵敏度。游戏自身的摇杆转速上限仍然有效。

| 灵敏度 · 渐进转向、死区与微调 | 按一次即可 · 单独设置持续按住的动作 |
| --- | --- |
| ![鼠标灵敏度面板](docs/images/1.2.3b/mouse.png) | ![按一次启用，再按一次释放](docs/images/1.2.3b/pressonce.png) |

**键鼠和手柄轮换使用**：将手柄接到电脑，在「画面与连接」里选择设备、启用共用串流和反馈。键鼠接管某根摇杆时优先采用映射方向，减少实体摇杆漂移的干扰。振动和扳机反馈取决于游戏、设备和连接方式。

<details>
<summary>查看手柄测试页：不进入游戏也能检查按键和摇杆输出</summary>

![本地手柄测试界面和扳机读数](docs/images/1.2.3b/test.png)

</details>

<a id="overlay"></a>

## 上车换图层，画面提示跟着换

这两项是实验功能。打开「设置 → 画面与连接」，按游戏决定是否启用。

- **上下车自动切层**：Xbox 结合 Y 键操作和振动反馈判断，PS5 结合 △ 和自适应扳机反馈判断。游戏没有提供对应反馈时可能识别不到，仍可手动切换。1.2.3b 的 PS4 和 Veyra 联动不支持自动切层。
- **画面内键鼠图标**：把识别到的手柄提示换成当前图层的键帽或鼠标图标。可冻结画面、框选提示并单独校准移动图标。内置串流与 Veyra 采集画面可以分别校准。默认关闭，仅改变电脑画面，电视直出画面不变。

![画面与连接：刷新频率、键鼠图标、自动切层与实体手柄反馈](docs/images/1.2.3b/picture.png)

<a id="timing"></a>

## 从按下按键到主机响应，时间花在哪里？

![XSX 网络往返延迟降低约 27%，本机模拟交接达标率由 45.6% 提高到 82.8%](docs/images/1.2.3b/latency.png)

**主机链路实测**：开发者使用千兆宽带（上行 50 Mbps）连接 Xbox Series X（XSX），测得链路往返延迟（RTT）降低约 27%。这是该设备与网络环境下的观察值。RTT 不包含游戏处理、解码和屏幕显示时间。Veyra 联动由外部程序持有会话，X流柄无法显示该链路的 RTT。

**电脑本机模拟**：1000 Hz 输入下，1 ms 内完成发送交接的比例从 45.6% 上升至 82.8%，提高 **37.2 个百分点**。平均发送交接耗时从 0.733 ms 降至 0.246 ms。该测试比较调度调整前后的测试构建，不包含主机或网络。发送交接时间已包含本机处理时间，两者不应相加。

<details>
<summary>查看平均耗时、P95 和实际发送频率的完整对照</summary>

![本机 1000 Hz 调度测试数据](docs/images/1.2.3b/input-timing.png)

</details>

<a id="upgrade"></a>

## 升级与卸载

退出旧版并备份 `config`，将新包解压到新目录。要沿用设置，在首次启动前复制备份的 `config`。只想分享键位时，请从「按键配置表」导出单个 JSON，避免分享包含登录信息的整个目录。

运行包共 9 个文件，根目录只有主程序、`卸载Uninstall.exe` 和 `runtime`。启动后再生成 `config`。卸载时可分别勾选清除个人登录凭证和配置、清除运行库与驱动配置缓存。默认保留两项，系统共享驱动不会被卸载。

界面示例取自 1.2.3b，功能页使用演示配置。公开配图中的账户、IP 和二维码已遮挡。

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

<details>
<summary>公开源码编译说明（1.2.1c）</summary>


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

</details>

## 支持与反馈

- **Discord**：https://discord.gg/YDK7jNjmV
- **国内 QQ 群**：**376397536**（洛圣都旅游局），通过群号加入，展示图已打码。
- **软件问题与功能建议**：https://github.com/Gordon-li-PCC/XStreamPad/issues

反馈时请提供软件版本、电脑/电视模式、问题现象和复现步骤。更多说明见 [支持与反馈](docs/SUPPORT.md)。

<img src="docs/images/1.2.3b/qq-group.png" width="300" alt="QQ群 376397536 入群码">

## 自愿赞助

感谢每一位试用、反馈和支持开发的玩家。下方二维码已打码，实际入口位于软件设置页。

赞助完全自愿，仅用于支持开发，不是购买授权，不解锁额外功能，也不改变软件的使用权限或授权权益。不赞助也可以免费使用全部已提供的功能。软件设置页中可点击二维码放大。

| 微信支付 | 支付宝 |
| --- | --- |
| <img src="docs/images/1.2.3b/wechat-qr.png" width="220" alt="微信支付赞助二维码"> | <img src="docs/images/1.2.3b/alipay-qr.png" width="220" alt="支付宝赞助二维码"> |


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

