<div align="center">
  <img src="apps/remote-control/assets/icon.svg" width="84" alt="AnyControl" />
  <h1>AnyControl</h1>
  <p><a href="README.md">简体中文</a> · <strong>English</strong></p>
  <p><strong>Self-hosted, account-free cross-platform remote desktop / terminal / AI-agent control</strong></p>
  <p>Personally maintained fork of <a href="https://github.com/Peteroooooooo/remote-control">Peteroooooooo/remote-control</a>, rebranded AnyControl.</p>
  <p>
    <a href="https://github.com/yudachi0220/anycontrol/releases/latest"><strong>Download latest</strong></a> ·
    <a href="https://github.com/yudachi0220/anycontrol/releases"><strong>All releases</strong></a>
  </p>
</div>

---

## Fork customizations

- **Brand & icon**: AnyControl everywhere (exe/tray/notifications/title-bar vector icon, Android adaptive launcher icon — indigo→violet gradient with a white two-node link mark).
- **Update & links**: manifests, release notes and repo links point to this fork; upstream update prompts cut off (`RC_CUSTOM_BUILD` / `RC_UPDATE_URL=off`).
- **Power commands**: lobby device menu sends `shutdown /s|/r` over the term channel — **no session required**, works while disconnected.
- **Privacy screen linkage**: enabling the privacy screen force-enables lock-on-disconnect; a privacy session always locks on disconnect.
- **Lock-screen auto-unlock**: saved credential is sent automatically on connecting to a locked host, gated by a **phone fingerprint / device-password** check; the security page no longer carries a manual unlock button.
- **Domain-based relay**: self-hosted relay reachable by DNS name (A + AAAA via DDNS), so dynamic public IP / IPv6 prefix changes need no reconfiguration.
- **Security page trimmed**: "Send Ctrl+Alt+Del" and "Disconnect remote" moved out of the security page (entries remain elsewhere).

## Inherited from upstream

Windows / macOS / Linux / Android interop; 4K 144 fps 4:4:4 streaming; file transfer; terminal (term / exec / cp); GUI automation; virtual & privacy displays; gamepad; virtual keyboard/mouse; self-hosted `rc-relay`; EasyTier; LAN discovery; auto-accept devices; background service for lock-screen unlock, Ctrl+Alt+Del (SendSAS) and UAC visibility.

## Install

1. **Desktop**: download `remote-control-*.exe` from [Releases](https://github.com/yudachi0220/anycontrol/releases/latest) and run it. For lock-screen unlock / Ctrl+Alt+Del / UAC visibility install the background service: `remote-control.exe install-service` (admin).
2. **Android**: install the matching `remote-control-*.apk` (overwrite-upgrade keeps data).
3. **Self-hosted relay (optional)**: run `ghcr.io/peteroooooooo/rc-relay:latest` (host network, writable data dir); forward 7843 TCP/UDP and 7842 UDP; add the `rcr1…` relay code on clients.
4. **Dynamic public IP**: put a DDNS name (A + AAAA) in front of the relay; IP changes refresh DNS automatically.

## Updating

Grab new packages from this fork's [Releases](https://github.com/yudachi0220/anycontrol/releases); keep all endpoints on the same version where possible. This fork does not track upstream releases; merge upstream tags manually when a feature is wanted.

## License & credit

Upstream [Peteroooooooo/remote-control](https://github.com/Peteroooooooo/remote-control), AGPL-3.0 — see [LICENSE](LICENSE). Fork customizations stay AGPL-3.0.