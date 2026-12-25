# astromech GPUI 0.3 FreeSync / VRR Probe

Standalone Windows probe (`gpui-probe.exe`) from item `astromech-2mfo` (mission `astromech-p6lu`).
Use it for a 10-minute FreeSync / VRR and frame-pacing check beside Elite Dangerous in
**Borderless** mode before Phase 2 corner callout popups (`astromech-4kli`) start.

## What it does

- Runs a GPUI 0.3 (`D3D11` + DirectComposition) process with `QuitMode::Explicit` and a
  `tray-icon` 0.29 orange icon in the Windows system tray.
- Opens an Elite-styled, transparent, non-activating, click-through `WindowKind::PopUp` corner
  callout card (`340 × 104 px`, top-right of primary monitor work area, `24 px` inset, bundled
  static **Saira Semi Condensed** + OpenType `tnum`).
- Cycles the popup automatically (6 s visible, 9 s hidden) or holds it visible while testing.

## 10-minute FreeSync / VRR check beside Elite Dangerous

1. Launch **Elite Dangerous** in **Borderless** display mode (not Exclusive Fullscreen) and enable
   your AMD Adrenalin / monitor refresh-rate overlay + frame-time graph.
2. Run `gpui-probe.exe` from PowerShell or Command Prompt (or double-click it):
   ```powershell
   .\gpui-probe.exe
   ```
   To keep the corner card continuously on screen while flying:
   ```powershell
   .\gpui-probe.exe --demo --persistent
   ```
3. Right-click the orange square icon in the system tray to:
   - **Show corner popup (6 s)** on demand,
   - **Toggle persistent popup (VRR check)**, or
   - **Quit probe**.
4. While flying (supercruise, station approach, orbital glide), check:
   - Does the monitor's FreeSync / VRR refresh rate stay locked to Elite's frame rate when the
     popup appears, stays visible, and closes?
   - Are there any frame-time spikes or stutter when the popup opens or closes?
   - Does Elite keep foreground focus, and do mouse clicks over the card pass straight through to
     Elite?
   - Note the printed Private Working Set (`pws`) values in the console (idle, popup open,
     post-close).

## Automated Windows CI mode

Used by `.github/workflows/gpui-probe.yml` on `windows-latest` (Microsoft Basic Render Driver /
WARP) against `mockgame.exe`:

```powershell
.\gpui-probe.exe --ci --mockgame .\mockgame.exe
```
