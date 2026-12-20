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

## 更新日志

### v1.4.0（2026-12-20）

- 品牌更名 **AnyControl**，全端新图标（桌面 exe / 托盘 / 通知 / 标题栏，Android 启动图标）；
- 大厅设备菜单新增**关机 / 重启**：免远程会话直发指令，未连接也可执行；
- 新增**锁屏自动解锁**：保存凭据后连入锁屏主机自动送密码，发送前经手机指纹 / 设备密码验证；
- 隐私屏与「断开后自动锁屏」联动修复：隐私屏会话断开必锁屏；
- 自建中转支持**域名接入**，动态公网 IP 变化无需改配置；
- 安全与隐私页条目精简；更新源与仓库链接指向本分支，不再提示上游更新。

### v1.3.6（上游基线）

- 引入上游 v1.3.6 作为本分支起点。

## 能力概览

- Windows / macOS / Linux / Android 互控；4K / 144 fps / 4:4:4 串流；
- 双向文件传输、终端（term / exec / cp）、GUI 自动化；
- 虚拟屏、隐私屏、手柄、虚拟键鼠；自建中转、组网、局域网发现；
- 后台服务支持锁屏解锁、Ctrl+Alt+Del、UAC 弹窗可见。

## 安装

1. **桌面端**：[Releases](https://github.com/yudachi0220/anycontrol/releases/latest) 下载 exe，双击即用；需锁屏解锁 / Ctrl+Alt+Del 等能力时以管理员执行 `remote-control.exe install-service` 安装后台服务。
2. **Android**：同页下载 apk 安装（覆盖升级保留数据）。
3. **自建中转（可选）**：运行官方 `rc-relay` 容器并做端口转发，客户端用 `rcr1…` 中转码添加。

## 更新

- 从本分支 [Releases](https://github.com/yudachi0220/anycontrol/releases) 取新包；各端尽量保持同版本；
- 本分支不追上游更新，需要上游新功能时手动合并上游 tag。

## 许可与致谢

- 上游 [Peteroooooooo/remote-control](https://github.com/Peteroooooooo/remote-control)，AGPL-3.0，见 [LICENSE](LICENSE)；本分支定制沿用 AGPL-3.0。