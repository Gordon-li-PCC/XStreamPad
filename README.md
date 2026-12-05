<p align="center"><img src="assets/branding/logo-256.png" width="160" alt="XStreamPad logo"></p>

# XStreamPad · X流柄

**Xbox 串流 + 键鼠映射手柄**  
全称：XBOX Streaming & Mapping Control Pad  
首发版：1.0.0（SMC 仅用于文档和版本信息）

维护者：**Gordon-li-PCC**  
项目仓库：https://github.com/Gordon-li-PCC/XStreamPad  
下载发行版：https://github.com/Gordon-li-PCC/XStreamPad/releases

这是从已验证的 GTA6 测试分支整理的 Windows 桌面版本。程序可串流自己的 Xbox，或在电视显示游戏时只通过电脑发送控制；键盘和鼠标映射为手柄输入。本项目不包含游戏，也不保证内置动作名称适配尚未实测的游戏版本。

## 功能

- 独立 Raw Input 采集和发送调度，输入处理脱离界面刷新；窗口事件兼容路径保留。
- 自定义键鼠绑定，左右修饰键、鼠标侧键、滚轮、手柄组合键。
- 多图层、独立循环切层和直达图层快捷键。
- 慢走键可选摇杆和开度；松开后恢复正常输入。线性油门支持可调整的起始开度和时长。
- 全局灵敏度，视角/瞄准各自横向和纵向灵敏度。
- Keys 未绑定提示、F7 浮动操作表、主控制页键位表和映射反馈。
- 中英文界面、跳过登录后的受限浏览。
- 导入配置复制到软件自己的配置目录，后续修改不影响外部原文件。
- 设置页提供自愿赞助二维码（支持点击放大）与项目仓库入口；窄窗口自动纵向排列。

正式版不包含鼠标布局编辑器、备用独立程序或已移除的 PlayStation 插件。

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

## 生成便携发行包

在 Developer PowerShell（或已正确配置 Rust/C++ 工具链的 PowerShell）执行：

```powershell
.\tools\build-release.ps1
```

输出到 `dist/XStreamPad-1.0.0-windows-x64/`，目录已存在时脚本停止，避免覆盖配置。发行目录只含运行文件、使用说明和许可声明，不含源码、测试数据和登录凭据。

本地虚拟 Xbox 手柄测试需要单独安装 ViGEmBus，并提供 x64 `ViGEmClient.dll`；Xbox 串流输入使用自己的网络链路。需要一起打包 DLL 时明确提供文件：

```powershell
.\tools\build-release.ps1 -ViGEmClientDll "C:\path\to\ViGEmClient.dll"
```

源码仓库不含第三方 DLL 或驱动安装器。DLL 许可证见 `docs/ViGEmClient-LICENSE.txt`。本程序不会自动提权安装驱动。

## 图标和签名

原始 PNG 和生成的图标位于 `assets/branding/`。Windows EXE 资源、任务栏/窗口图标、顶部标识使用同一张素材。构建不需要 Python；更新素材时可安装 Pillow 后运行 `python tools/make-icons.py`。

程序权限清单使用 `asInvoker`，正常启动不主动要求管理员权限。未配置证书时产物为未签名程序。“未知发布者”、自签证书与公开发行签名的区别，见 [签名说明](docs/SIGNING.zh-CN.md)。仓库和脚本不附带任何私钥。

本次 1.0.0 发行文件使用维护者 `Gordon-li-PCC` 的**自签名**证书签名。它不具有公众证书机构的身份背书，Windows 仍可能提示未知发布者或应用信誉不足；不需要为运行软件安装额外根证书。源码构建不会自动创建证书或复用维护者的签名身份。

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

## 许可与来源

继承原项目的 **CC BY-NC-SA 4.0**，参见 [LICENSE](LICENSE)、[NOTICE.md](NOTICE.md) 和 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。该许可限制商业使用，准确地说是“公开源码”，不属于 OSI 所定义的开源许可证。当前整理不会擅自改变上游许可。

只在 GitHub 首次上传源码、后续仅提供二进制，是仓库发布方式；它本身不改变上游或第三方许可义务。未来版本仍需遵守适用的署名、非商业、相同方式共享以及各依赖许可要求。

Xbox 和游戏名称属于各自权利人。本项目与 Microsoft、Xbox 或游戏发行商无隶属或背书关系。

## English

XStreamPad is a Windows x64 Xbox streaming and keyboard/mouse controller mapping app. Build with Rust stable MSVC, Visual Studio C++ Build Tools, the Windows SDK and CMake. Run `cargo build --locked --release --bin xstreampad` and `cargo test --locked --release --all-targets -- --test-threads=1`. The release packager never copies personal account/configuration data. See the inherited CC BY-NC-SA 4.0 license and third-party notices before redistribution.
