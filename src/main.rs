#![windows_subsystem = "windows"]
#[macro_use]
mod language;
use language::{english, tr};
mod filter;
mod schedule;
use schedule::*;
use std::{
    fs,
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
};
use windows_sys::{
    w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{
            LibraryLoader::GetModuleHandleW, SystemInformation::GetLocalTime, Threading::*,
            Time::SystemTimeToFileTime,
        },
        UI::{Controls::*, HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
};
const BG: u32 = 0x221a18;
const PANEL: u32 = 0x3c2f2b;
const MINT: u32 = 0xd2e798;
const TRAY: u32 = WM_APP + 1;
const ACTION: u32 = WM_APP + 2;
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
unsafe fn now() -> (i64, SYSTEMTIME) {
    let mut t = zeroed();
    GetLocalTime(&mut t);
    let mut ft: FILETIME = zeroed();
    SystemTimeToFileTime(&t, &mut ft);
    (
        ((ft.dwHighDateTime as i64) << 32) + ft.dwLowDateTime as i64 + 504911232000000000,
        t,
    )
}
unsafe fn read(h: HWND) -> String {
    let mut b = [0; 128];
    let n = GetWindowTextW(h, b.as_mut_ptr(), 128);
    String::from_utf16_lossy(&b[..n as usize])
}
unsafe fn set(h: HWND, id: i32, s: &str) {
    let child = GetDlgItem(h, id);
    if read(child) != s {
        SetWindowTextW(child, wide(s).as_ptr());
    }
}
unsafe extern "system" fn proc(h: HWND, msg: u32, w: usize, l: isize) -> isize {
    match msg {
        WM_TIMECHANGE | WM_POWERBROADCAST => {
            PostMessageW(h, WM_APP + 3, 0, 0);
            return 1;
        }
        n if n >= 0xc000 && n == RegisterWindowMessageW(w!("TaskbarCreated")) => {
            PostMessageW(h, WM_APP + 4, 0, 0);
        }
        TRAY => {
            PostMessageW(h, WM_APP + 5, w, l);
        }
        WM_CLOSE => {
            ShowWindow(h, SW_HIDE);
        }
        WM_LBUTTONDOWN => {
            SendMessageW(h, WM_NCLBUTTONDOWN, HTCAPTION as usize, l);
        }
        WM_COMMAND => {
            let id = w & 65535;
            if w >> 16 == 0 {
                PostMessageW(h, ACTION, id, 0);
            } else if w >> 16 == EN_CHANGE as usize {
                set(h, 8, tr("儲存時段", "Save period"));
            }
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT => {
            let dc = w as HDC;
            let id = GetDlgCtrlID(l as HWND);
            let color = if msg == WM_CTLCOLOREDIT { PANEL } else { BG };
            SetTextColor(
                dc,
                match id {
                    20 => MINT,
                    21 | 11..=14 => 0xffffff,
                    _ => 0xd3c2bb,
                },
            );
            SetBkColor(dc, color);
            SetDCBrushColor(dc, color);
            return GetStockObject(DC_BRUSH) as isize;
        }
        WM_DRAWITEM => {
            let d = &*(l as *const DRAWITEMSTRUCT);
            let dc = d.hDC;
            let primary = d.CtlID == 8;
            let c = if d.itemState & ODS_SELECTED != 0 {
                0x806d50
            } else if primary {
                MINT
            } else {
                PANEL
            };
            SetDCBrushColor(dc, c);
            FillRect(dc, &d.rcItem, GetStockObject(DC_BRUSH));
            SetTextColor(dc, if primary { BG } else { 0xffffff });
            SetBkMode(dc, TRANSPARENT as i32);
            let old = SelectObject(dc, SendMessageW(d.hwndItem, WM_GETFONT, 0, 0) as _);
            DrawTextW(
                dc,
                wide(&read(d.hwndItem)).as_ptr(),
                -1,
                &mut d.rcItem.clone(),
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            SelectObject(dc, old);
            if d.itemState & ODS_FOCUS != 0 {
                DrawFocusRect(dc, &d.rcItem);
            }
            return 1;
        }
        WM_ENDSESSION if w != 0 => PostQuitMessage(0),
        _ => return DefWindowProcW(h, msg, w, l),
    }
    0
}
unsafe fn open(h: HWND) {
    let mut pt = zeroed();
    GetCursorPos(&mut pt);
    let mut mi: MONITORINFO = zeroed();
    mi.cbSize = size_of::<MONITORINFO>() as _;
    GetMonitorInfoW(MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST), &mut mi);
    let mut r = zeroed();
    GetWindowRect(h, &mut r);
    SetWindowPos(
        h,
        HWND_TOP,
        (mi.rcWork.right - 12 - r.right + r.left).max(mi.rcWork.left),
        (mi.rcWork.bottom - 12 - r.bottom + r.top).max(mi.rcWork.top),
        0,
        0,
        SWP_NOSIZE | SWP_SHOWWINDOW,
    );
    SetForegroundWindow(h);
}
unsafe fn moon() -> HICON {
    let mut mask = [255u8; 128];
    let mut pixels = [0u32; 1024];
    for y in 0..32i32 {
        for x in 0..32i32 {
            let circle = |a: i32, b: i32, r: i32| (x - a).pow(2) + (y - b).pow(2) <= r * r;
            if circle(15, 16, 15) {
                let i = (y * 32 + x) as usize;
                mask[i / 8] &= !(128 >> (i % 8));
                pixels[i] = if circle(20, 10, 2) {
                    0xffffffff
                } else if circle(20, 11, 10) {
                    0xff181a22
                } else {
                    0xff98e7d2
                };
            }
        }
    }
    CreateIcon(
        null_mut(),
        32,
        32,
        1,
        32,
        mask.as_ptr(),
        pixels.as_ptr().cast(),
    )
}

fn period_title(index: usize, count: usize) -> String {
    if index < count {
        translated!("時段  {} / {}", "Period {} / {}", index + 1, count)
    } else {
        tr("新增時段", "New period").into()
    }
}
#[test]
fn period_name_tracks_language() {
    language::select(true);
    assert_eq!(period_title(1, 2), "Period 2 / 2");
    language::select(false);
    assert_eq!(period_title(1, 2), "時段  2 / 2");
}
unsafe fn editor(h: HWND, s: &Schedule, i: usize) {
    let slot = s.periods.get(i).cloned().unwrap_or_default();
    set(h, 24, &period_title(i, s.periods.len()));
    set(h, 11, &slot.start);
    set(h, 12, &slot.end);
    set(h, 13, &slot.tint);
    set(h, 14, &slot.strength.to_string());
    set(
        h,
        34,
        if slot.grayscale {
            tr("灰階開", "Gray on")
        } else {
            tr("灰階關", "Gray off")
        },
    );
    set(h, 8, tr("儲存時段", "Save period"));
}
unsafe fn draft(h: HWND) -> Slot {
    let field = |id| read(GetDlgItem(h, id));
    Slot {
        start: field(11),
        end: field(12),
        tint: field(13),
        strength: field(14).parse().unwrap_or(255),
        grayscale: field(34) == tr("灰階開", "Gray on"),
    }
}
unsafe fn warn(h: HWND, text: &str) {
    MessageBoxW(h, wide(text).as_ptr(), w!("NightGray"), MB_ICONWARNING);
}
fn save(path: &std::path::Path, s: &Schedule) -> std::io::Result<()> {
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, s.encode())?;
    fs::rename(tmp, path)
}

unsafe fn run() {
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE);
    let mutex = CreateMutexW(null(), 0, w!("Local\\NightGray_0100_0700"));
    let exists = GetLastError() == ERROR_ALREADY_EXISTS;
    let event = CreateEventW(null(), 0, 0, w!("Local\\NightGrayShowPanel"));
    if exists {
        SetEvent(event);
        return;
    }
    if mutex.is_null() || event.is_null() {
        return;
    }
    let dir = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .to_owned();
    let language_path = dir.join("language.txt");
    language::select(language::preference(
        &fs::read_to_string(&language_path).unwrap_or_default(),
        windows_sys::Win32::Globalization::GetUserDefaultUILanguage(),
    ));
    let path = dir.join("schedule.json");
    let first_run = !path.exists();
    let mut initial_error = None;
    let mut s = if path.exists() {
        fs::read_to_string(&path)
            .map_err(|_| tr("無法讀取 schedule.json", "Cannot read schedule.json").to_string())
            .and_then(|v| Schedule::parse(&v))
            .unwrap_or_else(|e| {
                initial_error = Some(e);
                Schedule {
                    enabled: false,
                    ..Default::default()
                }
            })
    } else {
        let a = Schedule::legacy(&fs::read_to_string(dir.join("schedule.txt")).unwrap_or_default());
        if save(&path, &a).is_err() {
            initial_error =
                Some(tr("無法建立 schedule.json", "Cannot create schedule.json").to_string())
        }
        a
    };
    let instance = GetModuleHandleW(null());
    let class = w!("NightGrayRust");
    let brush = CreateSolidBrush(BG);
    let mut wc: WNDCLASSW = zeroed();
    wc.lpfnWndProc = Some(proc);
    wc.hInstance = instance;
    wc.lpszClassName = class;
    wc.hbrBackground = brush;
    wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
    if RegisterClassW(&wc) == 0 {
        return;
    }
    let scale = |v: i32| v * GetDpiForSystem() as i32 / 96;
    let h = CreateWindowExW(
        WS_EX_TOOLWINDOW,
        class,
        w!("NightGray"),
        WS_POPUP | WS_CLIPCHILDREN,
        0,
        0,
        scale(460),
        scale(598),
        null_mut(),
        null_mut(),
        instance,
        null(),
    );
    if h.is_null() {
        return;
    }
    let fonts = [15, 19, 30].map(|n| {
        CreateFontW(
            -scale(n),
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            w!("Microsoft JhengHei UI"),
        )
    });
    let add = |id: i32, text: &str, x, y, width, height| {
        if !GetDlgItem(h, id).is_null() {
            if !text.is_empty() {
                set(h, id, text);
            }
            return;
        }
        let (kind, style) = match id {
            1..=10 | 30..=36 | 38 | 40..=44 => (w!("BUTTON"), WS_TABSTOP | BS_OWNERDRAW as u32),
            11..=14 => (
                w!("EDIT"),
                WS_TABSTOP | WS_BORDER | ES_CENTER as u32 | ES_AUTOHSCROLL as u32,
            ),
            _ => (w!("STATIC"), 0x0200 /* SS_CENTERIMAGE */),
        };
        let c = CreateWindowExW(
            0,
            kind,
            wide(text).as_ptr(),
            WS_CHILD | WS_VISIBLE | style,
            scale(x),
            scale(y),
            scale(width),
            scale(height),
            h,
            id as _,
            instance,
            null(),
        );
        let font = match id {
            21 => 2,
            20 | 11..=14 => 1,
            _ => 0,
        };
        SendMessageW(c, WM_SETFONT, fonts[font] as _, 1);
        if (11..=14).contains(&id) {
            SendMessageW(
                c,
                EM_SETLIMITTEXT,
                match id {
                    13 => 7,
                    14 => 3,
                    _ => 5,
                },
                0,
            );
        }
    };
    let shortcut = if RegisterHotKey(h, 1, 0x4003, 71) != 0 {
        1
    } else if RegisterHotKey(h, 1, 0x4007, 71) != 0 {
        2
    } else {
        0
    };
    let labels = || {
        let key = if shortcut == 1 {
            tr(
                "Ctrl + Alt + G 切換黑白與彩色",
                "Ctrl + Alt + G   Toggle grayscale",
            )
        } else if shortcut == 2 {
            tr(
                "Ctrl + Alt + Shift + G 切換黑白與彩色",
                "Ctrl + Alt + Shift + G   Toggle grayscale",
            )
        } else {
            tr(
                "快捷鍵已被占用，請點系統匣圖示。",
                "Shortcut unavailable. Use the tray icon.",
            )
        };
        add(20, "NightGray", 22, 8, 252, 34);
        add(38, tr("English", "繁中"), 290, 8, 104, 36);
        add(1, "×", 404, 8, 36, 36);
        add(21, "", 22, 43, 415, 44);
        add(22, "", 22, 88, 415, 26);
        add(2, "", 22, 122, 202, 37);
        add(3, "", 236, 122, 202, 37);
        add(
            23,
            tr("暫停灰階，保留色調", "Pause grayscale and keep the tint"),
            22,
            170,
            415,
            24,
        );
        for (i, label) in [
            tr("15 分鐘", "15 min"),
            tr("30 分鐘", "30 min"),
            tr("1 小時", "1 hour"),
            tr("今晚停用", "Tonight"),
        ]
        .iter()
        .enumerate()
        {
            add(4 + i as i32, label, 22 + 106 * i as i32, 201, 98, 35);
        }
        add(24, "", 22, 256, 130, 34);
        for (i, label) in [
            tr("上一段", "Prev"),
            tr("下一段", "Next"),
            tr("新增", "Add"),
            tr("刪除", "Delete"),
        ]
        .iter()
        .enumerate()
        {
            add(30 + i as i32, label, 148 + 74 * i as i32, 256, 68, 34);
        }
        add(25, tr("開始", "Start"), 22, 304, 80, 23);
        add(26, tr("結束", "End"), 130, 304, 80, 23);
        add(28, tr("色碼", "Hex color"), 238, 304, 100, 23);
        add(29, tr("強度 %", "Strength %"), 354, 304, 98, 23);
        for (i, x) in [22, 130, 238, 362].iter().enumerate() {
            add(11 + i as i32, "", *x, 332, [96, 96, 112, 76][i], 30);
        }
        for (i, label) in [
            tr("原色", "Original"),
            tr("暖黃", "Warm"),
            tr("琥珀", "Amber"),
            tr("玫瑰", "Rose"),
            tr("冷藍", "Cool"),
        ]
        .iter()
        .enumerate()
        {
            add(40 + i as i32, label, 22 + 85 * i as i32, 374, 76, 34);
        }
        add(34, "", 22, 424, 96, 38);
        add(35, tr("預覽 10 秒", "Preview 10 s"), 130, 424, 142, 38);
        add(8, tr("儲存時段", "Save period"), 284, 424, 154, 38);
        add(36, tr("開啟 JSON", "Open JSON"), 22, 482, 134, 34);
        add(9, tr("夜間光線設定", "Night light"), 166, 482, 144, 34);
        add(10, tr("結束程式", "Exit"), 320, 482, 118, 34);
        add(27, key, 22, 530, 420, 24);
        add(37, "", 22, 558, 420, 26);
    };
    labels();
    let mut index = s.index(now().0).unwrap_or(0);
    editor(h, &s, index);
    let mut preview: Option<(Effect, i64)> = None;
    let mut stamp = fs::metadata(&path).and_then(|m| m.modified()).ok();
    let mut invalid = initial_error.is_some();
    if let Some(err) = initial_error {
        set(h, 37, &err);
    }

    let mut tray: NOTIFYICONDATAW = zeroed();
    tray.cbSize = size_of::<NOTIFYICONDATAW>() as _;
    tray.hWnd = h;
    tray.uID = 1;
    tray.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    tray.uCallbackMessage = TRAY;
    tray.hIcon = moon();
    let taskbar = RegisterWindowMessageW(w!("TaskbarCreated"));
    let mut added = false;
    let mut filter = filter::Filter::default();
    let mut last = "";
    let mut tip = String::new();
    let mut msg: MSG = zeroed();
    let mut dirty = true;
    let mut interval = 0;
    if first_run || std::env::args().nth(1).as_deref() == Some("show") {
        open(h)
    }
    loop {
        if dirty {
            dirty = false;
            let (t, st) = now();
            let current_stamp = fs::metadata(&path).and_then(|m| m.modified()).ok();
            if current_stamp != stamp {
                stamp = current_stamp;
                match fs::read_to_string(&path)
                    .map_err(|_| tr("無法讀取 JSON", "Cannot read JSON").to_owned())
                    .and_then(|v| Schedule::parse(&v))
                {
                    Ok(new) => {
                        s = new;
                        invalid = false;
                        index = s.index(t).unwrap_or(0);
                        editor(h, &s, index);
                        preview = None;
                        set(
                            h,
                            37,
                            tr("已重新載入 schedule.json", "Reloaded schedule.json"),
                        );
                    }
                    Err(e) => {
                        invalid = true;
                        set(h, 37, &e);
                    }
                }
            }
            preview = preview.filter(|(_, until)| *until > t);
            let fx = preview.map(|p| p.0).unwrap_or_else(|| s.want(t));
            let result = filter.apply(fx);
            let title = match result {
                "gray" if fx.rgb != CLEAR.rgb => tr("灰階＋色調", "Tinted grayscale"),
                "gray" => tr("黑白模式", "Grayscale"),
                "tint" => tr("彩色＋色調", "Tinted color"),
                "off" => tr("原色", "Original"),
                "other filter" => tr("其他濾鏡使用中", "Another filter is active"),
                _ => tr("無法切換濾鏡", "Filter unavailable"),
            };
            if last != result {
                last = result;
                let _ = fs::write(
                    dir.join("status.txt"),
                    format!(
                        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02} {}",
                        st.wYear, st.wMonth, st.wDay, st.wHour, st.wMinute, st.wSecond, result
                    ),
                );
            }
            let detail = if let Some((_, end)) = preview {
                translated!(
                    "預覽中，{} 秒後復原",
                    "Preview ends in {} s",
                    (end - t + SECOND - 1) / SECOND
                )
            } else if invalid {
                tr("設定檔有誤，請檢查 JSON", "Check the JSON configuration").into()
            } else if let Some(i) = s.index(t).filter(|_| s.enabled) {
                let p = &s.periods[i];
                format!("{} {}% · {}", p.tint, p.strength, s.detail(t))
            } else {
                s.detail(t)
            };
            set(h, 21, title);
            set(h, 22, &detail);
            set(
                h,
                2,
                if result == "gray" {
                    tr("切換為彩色", "Switch to color")
                } else {
                    tr("切換為黑白", "Switch to grayscale")
                },
            );
            set(
                h,
                3,
                if t < s.until {
                    tr("取消暫時切換", "Cancel override")
                } else if s.enabled {
                    tr("停用排程", "Disable schedule")
                } else {
                    tr("啟用排程", "Enable schedule")
                },
            );
            let next_tip = format!("NightGray · {title}  {detail}");
            if !added || next_tip != tip {
                tip = next_tip;
                for (dst, v) in tray.szTip.iter_mut().zip(wide(&tip)) {
                    *dst = v
                }
                added = Shell_NotifyIconW(if added { NIM_MODIFY } else { NIM_ADD }, &tray) != 0;
            }
            let rate = if preview.is_some()
                || t < s.until
                || IsWindowVisible(h) != 0
                || !added
                || st.wSecond >= 55
            {
                1000
            } else {
                5000
            };
            if interval != rate {
                interval = rate;
                SetTimer(h, 1, rate, None);
            }
        }
        if GetMessageW(&mut msg, null_mut(), 0, 0) <= 0 {
            break;
        }
        match msg.message {
            WM_TIMER if msg.hwnd == h => {
                if dir.join("stop").exists() {
                    break;
                }
                if WaitForSingleObject(event, 0) == WAIT_OBJECT_0 {
                    open(h)
                }
                dirty = true;
            }
            n if n == taskbar || n == WM_APP + 4 => {
                added = false;
                dirty = true;
            }
            n if (n == TRAY || n == WM_APP + 5)
                && matches!(msg.lParam as u32, WM_LBUTTONUP | WM_RBUTTONUP) =>
            {
                if IsWindowVisible(h) != 0 {
                    ShowWindow(h, SW_HIDE);
                } else {
                    open(h)
                }
                dirty = true;
            }
            n if n == WM_APP + 3 => dirty = true,
            WM_KEYDOWN if msg.wParam == 27 => {
                ShowWindow(h, SW_HIDE);
            }
            WM_HOTKEY | ACTION => {
                let t = now().0;
                let id = if msg.message == WM_HOTKEY {
                    2
                } else {
                    msg.wParam
                };
                if id == 38 {
                    let gray = draft(h).grayscale;
                    language::select(!english());
                    labels();
                    set(h, 24, &period_title(index, s.periods.len()));
                    set(
                        h,
                        34,
                        if gray {
                            tr("灰階開", "Gray on")
                        } else {
                            tr("灰階關", "Gray off")
                        },
                    );
                    set(h, 37, "");
                    if invalid {
                        let err = fs::read_to_string(&path)
                            .map_err(|_| tr("無法讀取 JSON", "Cannot read JSON").to_owned())
                            .and_then(|v| Schedule::parse(&v))
                            .err();
                        if let Some(err) = err {
                            set(h, 37, &err)
                        }
                    }
                    if fs::write(&language_path, tr("zh-TW", "en")).is_err() {
                        warn(
                            h,
                            tr(
                                "無法儲存語言偏好。",
                                "Could not save your language preference.",
                            ),
                        );
                    }
                    dirty = true;
                    continue;
                }
                let before = s.clone();
                preview = None;
                match id {
                    1 => {
                        ShowWindow(h, SW_HIDE);
                        dirty = true;
                        continue;
                    }
                    2 => s.switch(t),
                    3 => s.resume(t),
                    4..=7 => s.pause(t, [15, 30, 60, 0][id - 4]),
                    30..=32 => {
                        let len = s.periods.len();
                        let changed = if let Some(p) = s.periods.get(index) {
                            *p != draft(h)
                        } else {
                            draft(h) != Slot::default()
                        };
                        if changed
                            && MessageBoxW(
                                h,
                                wide(tr(
                                    "放棄這個時段尚未儲存的變更？",
                                    "Discard unsaved changes to this period?",
                                ))
                                .as_ptr(),
                                w!("NightGray"),
                                MB_YESNO | MB_DEFBUTTON2,
                            ) != IDYES
                        {
                            continue;
                        }
                        index = if id == 32 || len == 0 {
                            len
                        } else if id == 30 {
                            (index + len - 1) % len
                        } else if index >= len {
                            0
                        } else {
                            (index + 1) % len
                        };
                        editor(h, &s, index);
                        dirty = true;
                        continue;
                    }
                    34 => {
                        set(
                            h,
                            34,
                            if draft(h).grayscale {
                                tr("灰階關", "Gray off")
                            } else {
                                tr("灰階開", "Gray on")
                            },
                        );
                        set(h, 8, tr("儲存時段", "Save period"));
                        continue;
                    }
                    40..=44 => {
                        set(
                            h,
                            13,
                            ["#FFFFFF", "#FFD38A", "#FFBB66", "#FFABBF", "#ADCEFF"][id - 40],
                        );
                        continue;
                    }
                    35 => {
                        if let Some(f) = draft(h).effect() {
                            preview = Some((f, t + 10 * SECOND));
                            dirty = true
                        } else {
                            warn(h, tr("請檢查色碼與強度（0 到 100），或調亮色調。","Check the hex color and strength (0–100), or choose a lighter tint."))
                        }
                        continue;
                    }
                    36 => {
                        ShellExecuteW(
                            h,
                            w!("open"),
                            w!("notepad.exe"),
                            wide(&format!("\"{}\"", path.display())).as_ptr(),
                            null(),
                            SW_SHOW,
                        );
                        continue;
                    }
                    8 => {
                        let p = draft(h);
                        if index >= s.periods.len() {
                            s.periods.push(p)
                        } else {
                            s.periods[index] = p
                        }
                        if let Err(e) = s.validate() {
                            s = before;
                            warn(h, &e);
                            continue;
                        }
                        s.until = 0;
                        s.manual = false;
                    }
                    33 => {
                        if index >= s.periods.len() {
                            index = 0;
                            editor(h, &s, index);
                            continue;
                        }
                        if MessageBoxW(
                            h,
                            wide(tr("確定要刪除這個時段嗎？", "Delete this period?")).as_ptr(),
                            w!("NightGray"),
                            MB_YESNO | MB_DEFBUTTON2,
                        ) != IDYES
                        {
                            continue;
                        }
                        s.periods.remove(index);
                        s.until = 0;
                        s.manual = false;
                    }
                    9 => {
                        ShellExecuteW(
                            h,
                            w!("open"),
                            w!("ms-settings:nightlight"),
                            null(),
                            null(),
                            SW_SHOW,
                        );
                        continue;
                    }
                    10 => break,
                    _ => continue,
                }
                if invalid || stamp != fs::metadata(&path).and_then(|m| m.modified()).ok() {
                    s = before;
                    warn(
                        h,
                        tr(
                            "JSON 已變更或格式有誤。請先檢查檔案，再儲存。",
                            "The JSON file changed or is invalid. Check it before saving.",
                        ),
                    );
                    continue;
                }
                if save(&path, &s).is_err() {
                    s = before;
                    warn(
                        h,
                        tr(
                            "無法儲存變更，已保留原本的排程。",
                            "Could not save changes. Your previous schedule is still active.",
                        ),
                    );
                    continue;
                }
                stamp = fs::metadata(&path).and_then(|m| m.modified()).ok();
                if id == 8 || id == 33 {
                    index = index.min(s.periods.len().saturating_sub(1));
                    editor(h, &s, index);
                    set(
                        h,
                        37,
                        tr("已儲存到 schedule.json", "Saved to schedule.json"),
                    );
                }
                dirty = true;
            }
            _ => {
                if IsDialogMessageW(h, &msg) == 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        }
    }
    drop(filter);
    Shell_NotifyIconW(NIM_DELETE, &tray);
    DestroyIcon(tray.hIcon);
    UnregisterHotKey(h, 1);
    DestroyWindow(h);
    for f in fonts {
        DeleteObject(f);
    }
    UnregisterClassW(class, instance);
    DeleteObject(brush);
    CloseHandle(event);
    CloseHandle(mutex);
}
fn main() {
    unsafe { run() }
}
