<div align="center">
  <img src="apps/remote-control/assets/icon.svg" width="84" alt="AnyControl" />
  <h1>AnyControl</h1>
  <p><strong>简体中文</strong> · <a href="README.en.md">English</a></p>
  <p>
    <img src="https://img.shields.io/badge/Platform-Windows%2010%2F11%20%7C%20macOS%2013%2B%20%7C%20Linux%20%7C%20Android%2010%2B-475569?style=flat-square" alt="Platform" />
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-AGPL--3.0-64748b?style=flat-square" alt="License" /></a>
  </p>
  <p><strong>自托管、免账号的跨平台远程桌面 / 终端 / AI Agent 控制工具</strong></p>
  <p>个人维护分支（fork of <a href="https://github.com/Peteroooooooo/remote-control">Peteroooooooo/remote-control</a>），品牌 AnyControl。</p>
  <p>
    <a href="https://github.com/yudachi0220/anycontrol/releases/latest"><strong>下载最新版</strong></a> ·
    <a href="https://github.com/yudachi0220/anycontrol/releases"><strong>全部版本</strong></a>
  </p>
</div>

---

## 与上游的差别（本分支定制）

| 定制点 | 说明 |
| --- | --- |
| 品牌与图标 | 全端换 AnyControl：exe 图标、托盘、通知、标题栏矢量图标、Android 启动图标（靛紫渐变 + 双节点互联标记） |
| 更新与链接 | 更新源、发行说明、仓库链接全部指向本分支；**切断上游更新提示**（编译期 `RC_CUSTOM_BUILD` / `RC_UPDATE_URL=off`） |
| 关机 / 重启 | 大厅设备菜单直达：走 term 通道**免远程会话**直发 `shutdown /s|/r`，未连接也能执行 |
| 隐私屏联动 | 隐私屏开启时「断开后自动锁屏」强制联动；隐私屏会话断开必锁屏（修复主机端跟随存储设置的偏差） |
| 锁屏自动解锁 | 凭据保存后，连入锁屏主机自动送密码；送密码前过**手机指纹 / 设备密码验证门**；安全页不再放「一键解锁」按钮 |
| 中转域名化 | 自建中转用域名（如 `rc.casses.top`，Lucky DDNS 维护 A + AAAA），动态公网 IP / IPv6 前缀变化无感 |
| 安全页精简 | 「发送 Ctrl+Alt+Del」「断开远程连接」移出安全与隐私页（入口仍在别处） |

## 继承的上游能力

- Windows / macOS / Linux / Android 互控；4K / 144 fps / 4:4:4 串流；
- 双向文件传输、终端（term / exec / cp）、GUI 自动化（ui tree / click / shot）；
- 虚拟屏、隐私屏、Xbox 手柄、虚拟键鼠、相对鼠标；
- 自建中转 `rc-relay`、EasyTier 组网、LAN 发现、免确认设备（auto-accept）；
- 后台服务：锁屏解锁、Ctrl+Alt+Del（SendSAS）、UAC 弹窗可见。

## 安装

1. **桌面端**：[Releases](https://github.com/yudachi0220/anycontrol/releases/latest) 下载 `remote-control-*.exe`，双击即用；
   需要锁屏解锁 / Ctrl+Alt+Del / UAC 可见的话装后台服务：`remote-control.exe install-service`（管理员）。
2. **Android**：同页下载 `remote-control-*.apk` 安装（覆盖旧版即可，数据保留）。
3. **自建中转（可选）**：NAS / 服务器上跑 `ghcr.io/peteroooooooo/rc-relay:latest`（host 网络，数据目录可写），路由器转发 7843 TCP/UDP 与 7842 UDP；客户端用 `rcr1…` 中转码添加。
4. **动态公网 IP**：给中转配 DDNS 域名（Lucky / 路由器 DDNS 均可，A + AAAA 双记录），中转码里用域名 URL；IP 变动由 DDNS 自动刷解析。

## 更新

- 本分支 [Releases](https://github.com/yudachi0220/anycontrol/releases) 取新包；**所有端（电脑、手机、中转）尽量同版本**，混用旧新可能断连；
- 本分支不追上游更新：上游新功能需要时手动 merge 上游 tag。

## 许可与致谢

- 上游 [Peteroooooooo/remote-control](https://github.com/Peteroooooooo/remote-control)，AGPL-3.0，见 [LICENSE](LICENSE)；
- 本分支全部定制沿用 AGPL-3.0。