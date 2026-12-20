# NightGray

[Website and interactive preview](https://markhungbuddha.github.io/NightGray/?lang=en)

[繁體中文](README.md) · **English**

[Download NightGray.exe for Windows x64](https://github.com/MarkHungBuddha/NightGray/releases/latest/download/NightGray.exe) · [Release notes and SHA-256](https://github.com/MarkHungBuddha/NightGray/releases/latest)

NightGray is a Windows tray app that schedules screen tints and grayscale independently. Keep a warm display in the evening, switch to amber grayscale after midnight, and pause grayscale when you need to see a photo in color.

![NightGray showing the overnight amber grayscale period](docs/panel.png)

## Install and run

1. Save the EXE in a writable folder such as `%LOCALAPPDATA%\NightGray`. No Rust or .NET installation is required.
2. Run `NightGray.exe`. The first launch opens the panel and creates `schedule.json` beside the executable. Click the moon in the system tray to reopen the panel.
3. If Windows Night light is active, turn off both Night light and its schedule to avoid stacking tints. NightGray leaves these Windows settings unchanged.
4. Use **上一段** (previous), **下一段** (next), or **新增** (add). Enter start and end times, a hex color and strength. Toggle **灰階** (grayscale), try **預覽 10 秒** (10-second preview), then click **儲存時段** (save period).

The interface is in Traditional Chinese. Tested on Windows 11 x64. The executable is unsigned. To verify the download, run `Get-FileHash .\NightGray.exe -Algorithm SHA256` and compare it with `SHA256SUMS.txt` from the same release.

## WinGet

The [manifests](winget) are available for local validation. Once listed in the community source, use `winget install --id MarkHungBuddha.NightGray --exact --source winget`, then run `nightgray`. If no package is found, use the EXE above. Choose one installation method to avoid separate configuration files.

## Default schedule

| Local time | Appearance | Tint | Strength |
|---|---|---|---|
| 07:00–21:00 | Original colors | — | 0% |
| 21:00–01:00 | Warm yellow | `#FFD38A` | 65% |
| 01:00–07:00 | Amber grayscale | `#FFBB66` | 75% |

- **Ctrl + Alt + G** toggles grayscale until the next schedule boundary. If already taken, NightGray tries **Ctrl + Alt + Shift + G**. Check the bottom of the panel for the active shortcut.
- Pause grayscale for 15, 30 or 60 minutes, or choose **今晚停用** for the night. Tint stays on. **取消暫時切換** restores the schedule immediately.
- Close the panel with × or Esc. **結束程式** removes NightGray's filter and exits.

## Edit the schedule

Click **開啟 JSON** to open the configuration in Notepad. See [schedule.example.json](schedule.example.json) for the defaults. Set `enabled` to turn scheduling on or off. Each object in `periods` defines one daily interval.

- `start` and `end` use local 24-hour time (`HH:mm`). The start is inclusive and the end exclusive. Intervals may cross midnight but cannot overlap. Gaps restore original colors.
- `tint` is a `#RRGGBB` value. `strength` is an integer from 0 to 100. Use 0 with `grayscale: true` for neutral grayscale. Very dark combinations are rejected.
- The app manages `until` and `manual` for temporary overrides. Changes reload within seconds. If a running instance encounters an invalid edit, it keeps the last valid schedule.

## Startup, updates and removal

To run at sign-in, press Win + R, enter `shell:startup`, and put a **shortcut** to the EXE there. For a manual update, exit the app and replace only the EXE, keeping `schedule.json`. To remove a manual installation, exit the app, delete the shortcut and remove the dedicated folder.

## Build from source

Install [Rust](https://rustup.rs/) on Windows x64 and run these commands in the project root.

```powershell
cargo test --locked
cargo build --release --locked
.\target\release\NightGray.exe show
```

[Third-party notices](THIRD-PARTY-NOTICES.txt)
