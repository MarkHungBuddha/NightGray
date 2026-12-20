# NightGray

[產品介紹與色調預覽](https://markhungbuddha.github.io/NightGray/?lang=zh)

**繁體中文** · [English](README.en.md)

[下載 NightGray.exe（Windows x64）](https://github.com/MarkHungBuddha/NightGray/releases/latest/download/NightGray.exe) · [版本紀錄與 SHA-256](https://github.com/MarkHungBuddha/NightGray/releases/latest)

NightGray 是 Windows 系統匣裡的螢幕色調工具。你可以在晚上讓畫面偏暖，凌晨再轉成帶暖色的灰階。臨時要看照片時，暫停灰階就能看見彩色，暖色設定會保留。

![NightGray 控制面板，顯示凌晨的琥珀色灰階排程](docs/panel.png)

## 安裝與第一次使用

1. 下載上方的 EXE，放到你有寫入權限的固定資料夾，例如 `%LOCALAPPDATA%\NightGray`。不必安裝 Rust 或 .NET。
2. 執行 `NightGray.exe`。第一次啟動會打開面板，並在同一個資料夾建立 `schedule.json`。之後可點系統匣的月亮圖示開啟面板。
3. 如果已啟用 Windows 夜間光線，建議先關閉夜間光線和內建排程，以免畫面過黃。NightGray 不會自動更改這兩項設定。
4. 點「上一段」或「下一段」選取時段，也可以按「新增」。填好時間、色碼、強度和灰階選項後，按「預覽 10 秒」試看，再按「儲存時段」。

Windows 顯示語言為中文時，NightGray 預設使用繁體中文，其他語言則預設使用英文。點右上角的「English」或「繁中」即可切換，偏好會存在程式旁的 `language.txt`。

已在 Windows 11 x64 測試。EXE 未經數位簽章。可在下載資料夾執行 `Get-FileHash .\NightGray.exe -Algorithm SHA256`，比對同一版 Release 的 `SHA256SUMS.txt`。

## WinGet

[套件清單](winget)可供本機驗證。等社群來源收錄後，即可使用 `winget install --id MarkHungBuddha.NightGray --exact --source winget`，再執行 `nightgray`。若查無套件，請直接下載上方的 EXE。請擇一安裝，以免產生兩份設定。

## 預設排程

| 每天的時間 | 畫面 | 色碼 | 強度 |
|---|---|---|---|
| 07:00–21:00 | 原色 | — | 0% |
| 21:00–01:00 | 暖黃 | `#FFD38A` | 65% |
| 01:00–07:00 | 琥珀色灰階 | `#FFBB66` | 75% |

- 按 **Ctrl + Alt + G** 切換灰階，維持到下一個時段交界。若快捷鍵已被占用，程式會嘗試 **Ctrl + Alt + Shift + G**。面板下方會顯示可用的組合。
- 暫停灰階可選 15 分鐘、30 分鐘、1 小時或「今晚停用」。按「取消暫時切換」就會立刻回到排程。
- 按 × 或 Esc 會收合面板。按「結束程式」才會移除 NightGray 套用的濾鏡並退出。

## 編輯 JSON

按「開啟 JSON」可用記事本編輯設定，完整範例見 [schedule.example.json](schedule.example.json)。`enabled` 決定是否套用排程，`periods` 陣列裡的每個物件代表一個時段。

- `start` 和 `end` 採本機 24 小時制 `HH:mm`。包含開始時間，不含結束時間。可跨午夜，時段不可重疊。空白時段會恢復原色。
- `tint` 採 `#RRGGBB`，`strength` 是 0 到 100 的整數。強度 0 會移除色調，仍可用 `grayscale: true` 顯示純灰階。太暗的組合會被拒絕。
- 暫時切換時，程式會自行管理 `until` 和 `manual`。儲存檔案後幾秒內會重新載入。執行中遇到格式錯誤會保留上次有效的設定。

## 登入啟動、更新與移除

要在登入時啟動，按 Win + R，輸入 `shell:startup`，把 EXE 的**捷徑**放進去。手動更新前先結束程式，保留 `schedule.json`，只替換 EXE。手動移除時，結束程式後刪掉捷徑和專用資料夾即可。

## 自行編譯

在 Windows x64 安裝 [Rust](https://rustup.rs/) 後，在專案根目錄執行以下指令。

```powershell
cargo test --locked
cargo build --release --locked
.\target\release\NightGray.exe show
```

[第三方套件授權聲明](THIRD-PARTY-NOTICES.txt)
