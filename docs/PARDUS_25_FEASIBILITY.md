# Pardus 25.2 (Debian 13 Trixie) Userspace Feasibility Analysis

> **Status:** `DOCUMENTED BUT UNVERIFIED` (Read-only feasibility study; working Pardus 23 + Linux `3.18.140` rootfs on `/dev/mmcblk0p3` is untouched.)

## 1. Current Baseline (`scripts/build-pardus-mobile-rootfs.sh`)
- **Base:** Pardus 23 (`yirmiuc`, `arm64`, Debian 12 `bookworm` debootstrap script).
- **Init / cgroup:** `systemd 252` with **cgroup v1** compatibility (required by Linux `3.18.140` + Halium 11 LXC container).
- **Graphics / Shell:** Droidian `phoc 0.28.0` (`libwlroots7d`), `libgtk-4-1 4.8.3`, `libgtk-layer-shell0`, `pardus-pure-*` Rust binaries.
- **Audio / Radio:** Droidian `pulseaudio 14.2` + `pulseaudio-modules-droid-jb2q` + `pulseaudio-modules-droid-hidl`, `bluez 5.66`, `NetworkManager`, `ofono 1.24`.

## 2. Key Compatibility Risks: Pardus 23 (Bookworm) -> Pardus 25.2 (Trixie) on Linux `3.18.140`
| Component | Pardus 23 (Bookworm) | Pardus 25.2 (Trixie) Risk on `3.18.140` | Mitigation / Test Plan |
|---|---|---|---|
| **`systemd` & cgroup v1** | `systemd 252` (supports cgroup v1) | **UNVERIFIED COMPATIBILITY RISK:** The exact Debian 13 `systemd` version, its cgroup v1 support, and its minimum supported kernel requirements must be verified against upstream documentation and tested independently. The absence of `CONFIG_CGROUP_BPF` on the current `3.18.140` kernel is a separate compatibility consideration; it does not by itself establish that cgroup v1 is unsupported. | Verify exact Trixie `systemd` minimum kernel version & cgroup v1 behavior in isolated chroot/QEMU before any device test. |
| **Halium 11 / `libhybris` / LXC** | Bookworm Droidian packages | **HIGH:** `libhybris` + `pulseaudio-modules-droid-jb2q` compiled against Bookworm `glibc`/`libstdc++`/PulseAudio `14.2` ABI. | Test whether Droidian provides Trixie/testing builds or if `pulseaudio 14.2` / `libhybris` must be rebuilt cleanly for Trixie. |
| **`phoc` & `wlroots`** | `phoc 0.28.0` + `libwlroots7d` (`0.12`) | **MEDIUM:** Trixie ships newer `wlroots`; `phoc 0.28.0` with `hwcomposer` backend must be rebuilt or pinned. | Verify `phoc` `hwcomposer` patch compatibility against Trixie `mesa`/`libdrm`. |
| **`GTK4` & `pardus-pure-*`** | `libgtk-4-1 4.8.3` | **LOW-MEDIUM:** Trixie ships newer GTK4 (`4.16+`); Rust `gtk4-rs` bindings (`0.8`/`0.9`) are API-compatible, requires clean `aarch64` rebuild against Trixie sysroot. | Cross-compile `pardus-pure-*` against isolated Trixie sysroot. |
| **`BlueZ` & `NetworkManager`** | `bluez 5.66`, `NM` | **LOW:** D-Bus interfaces (`org.bluez.Adapter1`, `org.freedesktop.NetworkManager`) remain stable; `herolte-bt-attach.py` is pure Python `termios`/`ioctl`. | Verify Python `3.13` syntax & `bluetoothctl` output/D-Bus behavior. |

## 3. Isolated Test Plan (Zero Risk to S7)
1. **Do NOT modify** `/home/gemini/pardus23-mobile-build/rootfs` or `/dev/mmcblk0p3`.
2. Add an optional `--suite pardus25` / isolated `ROOTFS=/home/gemini/pardus25-mobile-build/rootfs` experiment in a separate build directory.
3. Validate `qemu-system-aarch64` (`arm64-virt`) boot & `systemd` startup first (decoupling `systemd` + `GTK4` + `zbus` verification from `3.18.140` Halium).
4. **Gate:** Never deploy Pardus 25.2 to physical S7 until `systemd` compatibility on `3.18.140` (or mainline 6.18) and `libhybris`/`phoc` ABI are verified.
