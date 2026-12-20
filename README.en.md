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

## Changelog

### v1.4.0 (2026-12-20)

- Rebranded to **AnyControl** with a new icon across desktop (exe / tray / notifications / title bar) and the Android launcher;
- Lobby device menu gains **shut down / restart**: sent over the terminal channel, no session required;
- New **lock-screen auto-unlock**: a saved credential is sent automatically when connecting to a locked host, gated by a phone fingerprint / device-password check;
- Privacy-screen and lock-on-disconnect linkage fixed: a privacy session always locks on disconnect;
- Self-hosted relay can be reached by **DNS name**, so dynamic public IP changes need no reconfiguration;
- Security page entries trimmed; update manifests and repo links point to this fork (no upstream update prompts).

### v1.3.6 (upstream baseline)

- Fork starts from upstream v1.3.6.

## Capabilities

- Windows / macOS / Linux / Android interop; 4K 144 fps 4:4:4 streaming;
- File transfer, terminal (term / exec / cp), GUI automation;
- Virtual & privacy displays, gamepad, virtual keyboard/mouse; self-hosted relay, networking, LAN discovery;
- Background service for lock-screen unlock, Ctrl+Alt+Del and UAC visibility.

## Install

1. **Desktop**: download the exe from [Releases](https://github.com/yudachi0220/anycontrol/releases/latest) and run it; install the background service as admin (`remote-control.exe install-service`) for lock-screen unlock / Ctrl+Alt+Del.
2. **Android**: install the matching apk (overwrite-upgrade keeps data).
3. **Self-hosted relay (optional)**: run the official `rc-relay` container with port forwards; add the `rcr1…` relay code on clients.

## Updating

- Take new packages from this fork's [Releases](https://github.com/yudachi0220/anycontrol/releases); keep all endpoints on the same version where possible;
- This fork does not track upstream releases; merge upstream tags manually when needed.

## License & credit

- Upstream [Peteroooooooo/remote-control](https://github.com/Peteroooooooo/remote-control), AGPL-3.0 — see [LICENSE](LICENSE). Fork customizations stay AGPL-3.0.