# Exynos 8890 (`herolte`) — Mainline Linux DTS & Driver Transition Roadmap

**Status:** Research & Build-Check Track (`%10` allocation). The working S7 device baseline remains `Linux 3.18.140` + Halium 11. **Nothing in this document claims mainline bootability on physical `herolte` hardware.**

---

## 1. Reproducible Upstream Build Check (Verified in Lab)

In the local upstream Linux tree (`/home/gemini/linux-mainline-lab/linux`, `7.4-rc7`, commit `93204efc930bd7e1d6c4ac323e77b7d1bd856023`, `IS_SHALLOW=true`):
- `arch/arm64/boot/dts/exynos/exynos8890*`: **Not present in upstream**.
- Closest upstream Exynos reference DTBs compiled cleanly under `ARCH=arm64 CROSS_COMPILE=aarch64-linux-gnu- defconfig`:
  - `exynos/exynos5433-tm2.dtb` (`79K`)
  - `exynos/exynos8895-dreamlte.dtb` (`43K`)

> **Important distinction:** Compiling `defconfig` and reference Exynos DTBs verifies toolchain/DTB buildability only; it does **not** demonstrate `exynos8890` SoC or `herolte` hardware bootability.

---

## 2. SoC (`exynos8890.dtsi`) vs. Board (`exynos8890-herolte.dts`) Split

### A. SoC Layer (`exynos8890.dtsi` — Shared across Exynos 8890 devices)
1. **Core Bring-Up (Minimum Serial Boot):**
   - `cpus` (`4x Exynos M1` + `4x Cortex-A53` big.LITTLE, PSCI `arm,psci-0.2` / `arm,psci-1.0`)
   - `gic@11001000` (`arm,gic-400` / GICv2) & `timer` (`arm,armv8-timer`)
   - `cmu` / clock controller (`samsung,exynos8890-cmu-*` — **missing in upstream**, must be authored against Exynos 8890 TRM / `3.18.140` `clk-exynos8890.c`)
   - `pinctrl` (`samsung,exynos8890-pinctrl` — **ALREADY UPSTREAM** in `drivers/pinctrl/samsung/pinctrl-samsung.c:1500` and `pinctrl-exynos-arm64.c:1620-1722` covering all 11 banks: `ALIVE`, `AUD`, `CCORE`, `ESE`, `FP`, `FSYS0`, `FSYS1`, `NFC`, `PERIC0`, `PERIC1`, `TOUCH`)
   - `serial@14c20000` / `uart1` (`samsung,exynos5433-uart` / `drivers/tty/serial/samsung_tty.c` — reusable once CMU clocks + `pinctrl` are wired in DTS)
2. **Storage & Peripherals:**
   - `ufs@155a0000` (`samsung,exynos8890-ufs`, `ufs-phy`) — primary internal storage (`UFS 2.0`)
   - `dwmmc2@15740000` (`microSD` slot)
   - `usb3` (`dwc3@15400000` + `usbdrd-phy`)
3. **GPU & Display:**
   - `mali@14ac0000` (`samsung,exynos8890-mali`, `arm,mali-t880`) — upstream `panfrost` driver + DT binding present, but depends on `cmu_g3d` clocks & `S2MPS16` regulator rails.
   - `decon_f@13960000` + `dsim@13900000` — no `exynos8890` compatible in upstream `exynos5433_drm_decon.c` / `exynos_drm_dsi.c`.

### B. Board Layer (`exynos8890-herolte.dts` — Specific to Galaxy S7 SM-G930F)
1. **PMIC (`S2MPS16` on I2C/SPI):** Mandatory for regulator rails (UFS, display, touch, Mali, Wi-Fi/BT). Upstream `S2MPS16` MFD/regulator/clk drivers are **not yet merged** in inspected `v6.18` tree.
2. **Panel & Touch:** `s6e3hf4` / QHD AMOLED DSI panel + `sec_ts` touchscreen (`I2C`).
3. **Connectivity (`BCM4359` Combo-Chip):**
   - Wi-Fi (`PCIe`): upstream `brcmfmac` supports `4359` (`brcmfmac4359-pcie`), but `pci-exynos.c` / `phy-exynos-pcie.c` lack `exynos8890` compatibles.
   - Bluetooth (`UART1` / `14c20000`): upstream `hci_bcm.c` lacks `brcm,bcm4359-bt` serdev compatible.
4. **Audio (`CS47L91` / Madera):** Codec + MFD exist upstream, but Samsung `lucky_arizona` machine driver is missing.
5. **Modem (`Shannon 335`) & Camera (`fimc-is2`):** No upstream equivalents; long-term out-of-scope for initial mainline boot.

---

## 3. Phased Upstream Bring-Up Sequence (No S7 Flashing Until Verified)

1. **Phase M1 (UART + GIC + Timer + Fixed-Clocks Stub):** Minimal `exynos8890.dtsi` + `exynos8890-herolte.dts` compiling cleanly with `dtc` / `make dtbs` in CI.
2. **Phase M2 (CMU Clocks + Pinctrl + S2MPS16 PMIC):** Required before UFS, USB, or Display can probe.
3. **Phase M3 (UFS/SD + USB Gadget + SimpleFB/DECON):** Enables non-Android rootfs boot without Halium.
4. **Phase M4 (Panfrost Mali-T880 + `brcmfmac` + `hci_bcm`):** Replaces `libhybris`/`hwcomposer` and `herolte-bt-attach`.
