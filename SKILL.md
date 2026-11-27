---
name: m355-studio-builder
description: Recreate or extend M355 Studio — a portable Rust (eframe/egui + Win32 HID) desktop configuration app for the Marvo M355 gaming mouse (VID 30FA / PID 1340) with Liquid Glass cards, crimson Silk Waves background, Vapor Type cyberpunk headers, Arc Cursor, hover-expanding sidebar, folder-based PUBG macros, JSON profile export/import, and PT-BR/EN/ZH localization.
metadata:
  author: RD7 Void
  repository: https://github.com/RD7Void/M355-Studio
---

# M355 Studio Builder Skill

Use this skill to recreate, customize, or adapt **M355 Studio** (originally created by **RD7 Void**) for the **Marvo M355** or compatible Instant-MCU USB gaming mice on Windows x64.

## Architecture Overview

- **Language & UI:** Rust (Edition 2024) + `eframe`/`egui` (`glow` OpenGL renderer) + `image` + `serde`/`serde_json` + `windows-sys`.
- **Single Portable Executable:** All images (`m355.ico`, `assets/m355-side.png`, `assets/m355-top.png`, legacy skins) and display fonts (`assets/ChakraPetch-Bold.ttf`) are embedded at compile time via `include_bytes!`.
- **Core Modules:**
  - `src/main.rs` — Entry point, viewport setup (`1120×650`, borderless, non-resizable), CLI modes (`default`, `--original`, `--studio`, `--diagnostico`).
  - `src/device.rs` — Win32 SetupAPI/ConfigMgr HID enumeration (`vid_30fa&pid_1340`, `mi_01&col04`), 8-byte HID feature report read/write with read-back verification and rollback, plus Win32 `SystemParametersInfoW` pointer & wheel APIs.
  - `src/modern.rs` — Modern RD7 Void Edition UI, animations, Liquid Glass cards, i18n, profiles, folder-based macros, and Win32 dialogs.
  - `src/original.rs` — Legacy skin UI (`--original`) and shared `Panel`, `Settings`, and `LocalMacro` state.
  - `build.rs` — Compiles `m355.ico` into the Windows PE icon resource using `rc.exe`.

## Reverse Engineering & Decompilation Methodology

When adapting this skill to a new mouse or verifying firmware commands, follow the exact pipeline used to reconstruct the Marvo M355 driver:

1. **Static Binary Analysis (REA + Ghidra 12.2):**
   - Inspect the vendor PE32 executable (`Gaming Mouse 2.0.exe`, `2,212,864` bytes, SHA-256 `9390666451526cf7f6c06f7ce57ba9d3a29c4b40b8faec39befbf4deeaef82ed`).
   - Trace imports `HidD_GetFeature`, `HidD_SetFeature` (IAT `0x005861E4`), `HidP_GetCaps`, and `SystemParametersInfoW` (`0x00415A82` / `0x00415A99`).
   - Decompile the apply path (`0x00412F20`), block writer (`0x0040CE50`), block reader (`0x0040CD50`), transfer init (`0x0041AF60`), and completion handlers (`0x004159AE` / `0x004159E2`).
2. **Dynamic HID Capture (Frida):**
   - Hook `HidD_GetFeature` / `HidD_SetFeature` on `mi_01&col04` while toggling one setting at a time (polling rate, DPI stage, fire speed, single button) and diff the 8-byte blocks (`0x08`, `0x10`, `0x18`).
   - Validate every write in Rust with mandatory read-back verification and automatic restore of the original block on mismatch.
3. **Resource & Macro Extraction:**
   - Extract the PE icon resource (`159` -> `m355.ico`) and parse vendor UI coordinates/strings from `skins/INI_EN/skin_main_en.ini` and `skins/config/config.ini`.
   - Decode `skins/INI_EN/macro/PUBG.dat`: each macro line encodes `1861` bytes as 3-digit decimal triplets — bytes `0..64` are the UTF-16LE macro name, and 8-byte event records starting at offset `80` encode key/mouse state (`1`=Down, `2`=Up), Win32 VK (`240`=LeftClick, `241`=RightClick, `160`=LShift, ASCII/VK keys), and delay in ms.

## Hardware Protocol Reference (Marvo M355 — `30FA:1340`)

- **HID Feature Collection:** `mi_01&col04`, 8-byte reports with Report ID `0x07`.
- **Block Read/Write:** Subcommand `0x03` (stage bytes), `0x09` (commit), `0x05` (read back), `0x00` (reset). Always verify read-back and restore previous block on mismatch.
- **Polling Rate:** Block `0x18`, byte `6` (`0` = 1000 Hz, `1` = 500 Hz, `3` = 250 Hz, `7` = 125 Hz).
- **DPI Stages:** 4 stages (200–7200 DPI, 17 discrete codes in `device::DPI_STEPS`) packed across blocks `0x10` and `0x18` with enable bitmask (`1..=15`) and active stage index (`0..=3`).
- **Buttons (9 slots):** Blocks `0x08` and `0x10` mapped via `BUTTON_SLOTS = [0, 2, 1, 4, 3, 5, 6, 7, 8]`. Require at least one Left (`33`) and Right (`35`) click.
- **Fire Interval:** Block `0x18`, bytes `2..=3` (u16 LE × 8 ms, range `8..=296 ms`).

## Design System & Visual Craft

1. **Palette:**
   - Canvas `#0E0F12`, Liquid Glass cards `rgba(16, 18, 24, 148)` with crisp white-alpha glass rims and cursor-following perimeter crimson gradient (`paint_card_border_gradient`).
   - Single crimson accent `#E02236` (`RED`), active surface `#8A1624` (`RED_FILL`), border `#D42E41` (`RED_BORDER`).
2. **Typography:**
   - Titles: embedded **Chakra Petch Bold** (`assets/ChakraPetch-Bold.ttf`).
   - UI body: Windows `Segoe UI` / `Segoe UI Semibold` with automatic CJK fallback (`Microsoft YaHei` / `msyh.ttc` & `msyhbd.ttc`) for Simplified Chinese.
3. **Signature Effects:**
   - **Silk Waves:** Real-time `44×26` GPU vertex mesh in deep satin crimson reacting to pointer movement.
   - **Vapor Type:** Per-character mist condense/drift animation on panel and page headers.
   - **Arc Cursor:** 3 braided crimson electric filaments + tip sparks + click discharge bolts on `Order::Foreground`.
   - **Hover-Expanding Sidebar:** Starts collapsed (`68 px`) and smoothly expands to `192 px` on hover with a sliding crimson active indicator.
   - **DWM Rounded Corners:** Native Windows 11 `DwmSetWindowAttribute(hwnd, 33, &2, 4)`.
4. **Zero-Scroll Tabs & Flyouts:**
   - `Desempenho`, `Botões` (3-column layout with full side-opening category/submenu flyouts), and `Perfis` (create, rename, duplicate, delete, native Windows `.json` Export/Import via `comdlg32`) fit cleanly inside `1120×650` without outer scroll.
   - `Macros` uses an expandable folder tree (`PUBG` preloaded with the 7 original presets: `Mirror`, `Run`, `Map`, `Snipe hotkey`, `Rescue`, `Knife`, `Grenade`) + event timeline + repeat modes.

## Build & Verification

Compile on Windows with the MSVC x64 toolchain:

```powershell
cargo +stable-x86_64-pc-windows-msvc build --release
Copy-Item -Force "target\release\m355-studio.exe" "M355 Studio.exe"
```

To capture a real rendered framebuffer preview directly from the executable:

```powershell
.\target\release\m355-studio.exe --screenshot assets\studio-preview.png
```
