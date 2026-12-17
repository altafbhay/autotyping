#![windows_subsystem = "windows"]

// AutoTyping - program autotyping ringan untuk Windows.
// Rust murni + Win32 API langsung, tanpa crate eksternal,
// jadi hasil akhirnya satu file .exe kecil tanpa dependensi.

use std::ffi::c_void;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

type HWND = *mut c_void;
type HINSTANCE = *mut c_void;
type HMENU = *mut c_void;
type WPARAM = usize;
type LPARAM = isize;
type LRESULT = isize;
type UINT = u32;
type DWORD = u32;
type BOOL = i32;

const WS_OVERLAPPED: DWORD = 0x0000_0000;
const WS_CAPTION: DWORD = 0x00C0_0000;
const WS_SYSMENU: DWORD = 0x0008_0000;
const WS_MINIMIZEBOX: DWORD = 0x0002_0000;
const WS_CHILD: DWORD = 0x4000_0000;
const WS_VISIBLE: DWORD = 0x1000_0000;
const WS_BORDER: DWORD = 0x0080_0000;
const WS_VSCROLL: DWORD = 0x0020_0000;
const WS_TABSTOP: DWORD = 0x0001_0000;
const WS_EX_CLIENTEDGE: DWORD = 0x0000_0200;

const ES_MULTILINE: DWORD = 0x0004;
const ES_AUTOVSCROLL: DWORD = 0x0040;
const ES_NUMBER: DWORD = 0x2000;

const BS_PUSHBUTTON: DWORD = 0x0000;
const BS_DEFPUSHBUTTON: DWORD = 0x0001;
const BS_AUTOCHECKBOX: DWORD = 0x0003;

const WM_CREATE: UINT = 0x0001;
const WM_DESTROY: UINT = 0x0002;
const WM_CLOSE: UINT = 0x0010;
const WM_COMMAND: UINT = 0x0111;
const WM_HOTKEY: UINT = 0x0312;
const WM_SETFONT: UINT = 0x0030;
const WM_APP: UINT = 0x8000;
const WM_APP_STATUS: UINT = WM_APP + 1;
const WM_APP_DONE: UINT = WM_APP + 2;

const BM_GETCHECK: UINT = 0x00F0;
const CB_RESETCONTENT: UINT = 0x014B;
const CB_ADDSTRING: UINT = 0x0143;
const CB_SETCURSEL: UINT = 0x014E;
const CB_GETCURSEL: UINT = 0x0147;
const CBS_DROPDOWNLIST: DWORD = 0x0003;
const BST_CHECKED: usize = 1;

const VK_RETURN: u16 = 0x0D;
const VK_TAB: u16 = 0x09;
const VK_F8: u32 = 0x77;
const VK_F9: u32 = 0x78;
const VK_F10: u32 = 0x79;

const INPUT_KEYBOARD: DWORD = 1;
const KEYEVENTF_KEYUP: DWORD = 0x0002;
const KEYEVENTF_UNICODE: DWORD = 0x0004;

const IDC_ARROW: usize = 32512;
const COLOR_WINDOW: usize = 5;

const ID_TEXT: usize = 1001;
const ID_DELAY: usize = 1002;
const ID_SPEED: usize = 1003;
const ID_REPEAT: usize = 1004;
const ID_INTERVAL: usize = 1005;
const ID_ENTER: usize = 1006;
const ID_START: usize = 1007;
const ID_STOP: usize = 1008;
const ID_STATUS: usize = 1009;
const ID_TARGET: usize = 1010;
const ID_REFRESH: usize = 1011;
const ID_INTERVAL_UNIT: usize = 1012;
const ID_AUTO_ENTER_ONLY: usize = 1013;
const ID_PAUSE: usize = 1014;

#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
struct Msg {
    hwnd: HWND,
    message: UINT,
    w_param: WPARAM,
    l_param: LPARAM,
    time: DWORD,
    pt: Point,
    #[cfg(target_pointer_width = "64")]
    _private: DWORD,
}

#[repr(C)]
struct WndClassW {
    style: UINT,
    lpfn_wnd_proc: Option<extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT>,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: HINSTANCE,
    h_icon: *mut c_void,
    h_cursor: *mut c_void,
    hbr_background: *mut c_void,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
}

#[derive(Clone, Copy)]
#[repr(C)]
struct KeybdInput {
    w_vk: u16,
    w_scan: u16,
    dw_flags: DWORD,
    time: DWORD,
    dw_extra_info: usize,
}

#[derive(Clone, Copy)]
#[repr(C)]
union InputUnion {
    ki: KeybdInput,
    _pad: [u64; 4],
}

#[derive(Clone, Copy)]
#[repr(C)]
struct Input {
    input_type: DWORD,
    u: InputUnion,
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(wnd_class: *const WndClassW) -> u16;
    fn CreateWindowExW(
        ex_style: DWORD,
        class_name: *const u16,
        window_name: *const u16,
        style: DWORD,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: HWND,
        menu: HMENU,
        instance: HINSTANCE,
        param: *mut c_void,
    ) -> HWND;
    fn DefWindowProcW(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
    fn ShowWindow(hwnd: HWND, cmd_show: i32) -> BOOL;
    fn UpdateWindow(hwnd: HWND) -> BOOL;
    fn GetMessageW(msg: *mut Msg, hwnd: HWND, min: UINT, max: UINT) -> BOOL;
    fn TranslateMessage(msg: *const Msg) -> BOOL;
    fn DispatchMessageW(msg: *const Msg) -> LRESULT;
    fn PostQuitMessage(exit_code: i32);
    fn DestroyWindow(hwnd: HWND) -> BOOL;
    fn SendMessageW(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
    fn PostMessageW(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> BOOL;
    fn GetWindowTextLengthW(hwnd: HWND) -> i32;
    fn GetWindowTextW(hwnd: HWND, buf: *mut u16, max_count: i32) -> i32;
    fn SetWindowTextW(hwnd: HWND, text: *const u16) -> BOOL;
    fn EnableWindow(hwnd: HWND, enable: BOOL) -> BOOL;
    fn RegisterHotKey(hwnd: HWND, id: i32, modifiers: UINT, vk: UINT) -> BOOL;
    fn UnregisterHotKey(hwnd: HWND, id: i32) -> BOOL;
    fn SendInput(count: UINT, inputs: *const Input, size: i32) -> UINT;
    fn MessageBoxW(hwnd: HWND, text: *const u16, caption: *const u16, ty: UINT) -> i32;
    fn LoadCursorW(instance: HINSTANCE, cursor_name: usize) -> *mut c_void;
    fn EnumWindows(callback: extern "system" fn(HWND, LPARAM) -> BOOL, l_param: LPARAM) -> BOOL;
    fn IsWindowVisible(hwnd: HWND) -> BOOL;
    fn IsWindow(hwnd: HWND) -> BOOL;
    fn IsIconic(hwnd: HWND) -> BOOL;
    fn GetForegroundWindow() -> HWND;
    fn SetForegroundWindow(hwnd: HWND) -> BOOL;
    fn BringWindowToTop(hwnd: HWND) -> BOOL;
    fn SetProcessDPIAware() -> BOOL;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(module_name: *const u16) -> HINSTANCE;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: DWORD,
        underline: DWORD,
        strike_out: DWORD,
        char_set: DWORD,
        out_precision: DWORD,
        clip_precision: DWORD,
        quality: DWORD,
        pitch_and_family: DWORD,
        face_name: *const u16,
    ) -> *mut c_void;
}

static RUNNING: AtomicBool = AtomicBool::new(false);
static STOP: AtomicBool = AtomicBool::new(false);
static PAUSED: AtomicBool = AtomicBool::new(false);
static MAIN_HWND: AtomicUsize = AtomicUsize::new(0);

static mut FONT: *mut c_void = null_mut();
static mut EDIT_TEXT: HWND = null_mut();
static mut EDIT_DELAY: HWND = null_mut();
static mut EDIT_SPEED: HWND = null_mut();
static mut EDIT_REPEAT: HWND = null_mut();
static mut EDIT_INTERVAL: HWND = null_mut();
static mut CHECK_ENTER: HWND = null_mut();
static mut BTN_START: HWND = null_mut();
static mut BTN_STOP: HWND = null_mut();
static mut BTN_PAUSE: HWND = null_mut();
static mut LABEL_STATUS: HWND = null_mut();
static mut COMBO_TARGET: HWND = null_mut();
static mut COMBO_INTERVAL_UNIT: HWND = null_mut();
static mut CHECK_AUTO_ENTER_ONLY: HWND = null_mut();
static mut TARGETS: Vec<usize> = Vec::new();

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn create_control(
    class: &str,
    text: &str,
    style: DWORD,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    id: usize,
    parent: HWND,
    ex_style: DWORD,
) -> HWND {
    let class_w = wide(class);
    let text_w = wide(text);
    let hwnd = CreateWindowExW(
        ex_style,
        class_w.as_ptr(),
        text_w.as_ptr(),
        WS_CHILD | WS_VISIBLE | style,
        x,
        y,
        w,
        h,
        parent,
        id as HMENU,
        GetModuleHandleW(std::ptr::null()),
        null_mut(),
    );
    if !hwnd.is_null() && !FONT.is_null() {
        SendMessageW(hwnd, WM_SETFONT, FONT as WPARAM, 1);
    }
    hwnd
}

unsafe fn label(parent: HWND, text: &str, x: i32, y: i32, w: i32) {
    create_control("STATIC", text, 0, x, y, w, 20, 0, parent, 0);
}

unsafe fn number_edit(parent: HWND, value: &str, x: i32, y: i32, id: usize) -> HWND {
    create_control(
        "EDIT",
        value,
        WS_BORDER | WS_TABSTOP | ES_NUMBER,
        x,
        y,
        80,
        24,
        id,
        parent,
        WS_EX_CLIENTEDGE,
    )
}

unsafe fn build_ui(parent: HWND) {
    FONT = CreateFontW(
        -15, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0,
        wide("Segoe UI").as_ptr(),
    );

    label(parent, "Teks yang akan diketik:", 16, 14, 300);
    EDIT_TEXT = create_control(
        "EDIT",
        "Halo! Ini contoh autotyping.",
        WS_BORDER | WS_TABSTOP | WS_VSCROLL | ES_MULTILINE | ES_AUTOVSCROLL,
        16,
        38,
        508,
        120,
        ID_TEXT,
        parent,
        WS_EX_CLIENTEDGE,
    );

    label(parent, "Timer mulai (detik):", 16, 176, 180);
    EDIT_DELAY = number_edit(parent, "5", 210, 172, ID_DELAY);
    label(parent, "waktu buat pindah ke aplikasi tujuan", 300, 176, 230);

    label(parent, "Kecepatan (ms per huruf):", 16, 210, 180);
    EDIT_SPEED = number_edit(parent, "100", 210, 206, ID_SPEED);
    label(parent, "0 = langsung semua", 300, 210, 180);

    label(parent, "Jumlah pengulangan:", 16, 244, 180);
    EDIT_REPEAT = number_edit(parent, "1", 210, 240, ID_REPEAT);
    label(parent, "0 = tanpa batas", 300, 244, 180);

    label(parent, "Jeda antar pengulangan:", 16, 278, 190);
    EDIT_INTERVAL = number_edit(parent, "5", 210, 274, ID_INTERVAL);
    COMBO_INTERVAL_UNIT = create_control(
        "COMBOBOX",
        "",
        WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST,
        300,
        274,
        90,
        120,
        ID_INTERVAL_UNIT,
        parent,
        0,
    );
    for unit in ["detik", "menit", "jam"] {
        SendMessageW(
            COMBO_INTERVAL_UNIT,
            CB_ADDSTRING,
            0,
            wide(unit).as_ptr() as LPARAM,
        );
    }
    SendMessageW(COMBO_INTERVAL_UNIT, CB_SETCURSEL, 0, 0);

    label(parent, "Kunci aplikasi tujuan (opsional):", 16, 312, 300);
    COMBO_TARGET = create_control(
        "COMBOBOX",
        "",
        WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST,
        16,
        336,
        380,
        220,
        ID_TARGET,
        parent,
        0,
    );
    create_control(
        "BUTTON",
        "Muat ulang daftar",
        WS_TABSTOP | BS_PUSHBUTTON,
        404,
        336,
        120,
        24,
        ID_REFRESH,
        parent,
        0,
    );
    refresh_targets();

    CHECK_AUTO_ENTER_ONLY = create_control(
        "BUTTON",
        "Mode Auto Enter saja (tekan Enter berkala, tanpa mengetik teks)",
        WS_TABSTOP | BS_AUTOCHECKBOX,
        16,
        372,
        470,
        24,
        ID_AUTO_ENTER_ONLY,
        parent,
        0,
    );
    CHECK_ENTER = create_control(
        "BUTTON",
        "Auto Enter setelah setiap pengulangan",
        WS_TABSTOP | BS_AUTOCHECKBOX,
        16,
        398,
        340,
        24,
        ID_ENTER,
        parent,
        0,
    );

    BTN_START = create_control(
        "BUTTON",
        "Mulai (F8)",
        WS_TABSTOP | BS_DEFPUSHBUTTON,
        16,
        434,
        150,
        36,
        ID_START,
        parent,
        0,
    );
    BTN_STOP = create_control(
        "BUTTON",
        "Berhenti (F9)",
        WS_TABSTOP | BS_PUSHBUTTON,
        178,
        434,
        150,
        36,
        ID_STOP,
        parent,
        0,
    );
    EnableWindow(BTN_STOP, 0);
    BTN_PAUSE = create_control(
        "BUTTON",
        "Jeda (F10)",
        WS_TABSTOP | BS_PUSHBUTTON,
        340,
        434,
        150,
        36,
        ID_PAUSE,
        parent,
        0,
    );
    EnableWindow(BTN_PAUSE, 0);

    LABEL_STATUS = create_control(
        "STATIC",
        "Status: siap.",
        0,
        16,
        484,
        508,
        22,
        ID_STATUS,
        parent,
        0,
    );
    label(
        parent,
        "Setelah Mulai, klik aplikasi tujuan. F8 = mulai/berhenti, F9 = berhenti.",
        16,
        510,
        508,
    );
}

extern "system" fn enum_window_proc(hwnd: HWND, _l_param: LPARAM) -> BOOL {
    unsafe {
        if hwnd as usize == MAIN_HWND.load(Ordering::SeqCst) {
            return 1;
        }
        if IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return 1;
        }
        let mut buf = vec![0u16; (len + 1) as usize];
        let copied = GetWindowTextW(hwnd, buf.as_mut_ptr(), len + 1);
        if copied <= 0 {
            return 1;
        }
        let title = String::from_utf16_lossy(&buf[..copied as usize]);
        if title.trim().is_empty() || title == "Program Manager" {
            return 1;
        }
        TARGETS.push(hwnd as usize);
        let label = format!("{}  [#{:X}]", title, hwnd as usize);
        SendMessageW(
            COMBO_TARGET,
            CB_ADDSTRING,
            0,
            wide(&label).as_ptr() as LPARAM,
        );
    }
    1
}

unsafe fn refresh_targets() {
    if COMBO_TARGET.is_null() {
        return;
    }
    SendMessageW(COMBO_TARGET, CB_RESETCONTENT, 0, 0);
    TARGETS.clear();
    TARGETS.push(0);
    SendMessageW(
        COMBO_TARGET,
        CB_ADDSTRING,
        0,
        wide("(Bebas - aplikasi yang sedang fokus)").as_ptr() as LPARAM,
    );
    EnumWindows(enum_window_proc, 0);
    SendMessageW(COMBO_TARGET, CB_SETCURSEL, 0, 0);
}

unsafe fn selected_target() -> usize {
    if COMBO_TARGET.is_null() {
        return 0;
    }
    let idx = SendMessageW(COMBO_TARGET, CB_GETCURSEL, 0, 0);
    if idx < 0 {
        return 0;
    }
    TARGETS.get(idx as usize).copied().unwrap_or(0)
}

unsafe fn read_edit(hwnd: HWND) -> String {
    let len = GetWindowTextLengthW(hwnd);
    if len <= 0 {
        return String::new();
    }
    let mut buf = vec![0u16; (len + 1) as usize];
    let copied = GetWindowTextW(hwnd, buf.as_mut_ptr(), len + 1);
    if copied <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..copied as usize])
}

unsafe fn read_number(hwnd: HWND, default: u64, max: u64) -> u64 {
    read_edit(hwnd)
        .trim()
        .parse::<u64>()
        .unwrap_or(default)
        .min(max)
}

fn post_status(hwnd: usize, text: String) {
    let boxed = Box::into_raw(Box::new(text));
    let ok = unsafe {
        PostMessageW(hwnd as HWND, WM_APP_STATUS, 0, boxed as LPARAM)
    };
    if ok == 0 {
        unsafe {
            drop(Box::from_raw(boxed));
        }
    }
}

fn wait_while_paused(hwnd: usize) -> bool {
    // Return false kalau diminta berhenti selagi jeda (pause).
    if !PAUSED.load(Ordering::SeqCst) {
        return !STOP.load(Ordering::SeqCst);
    }
    post_status(
        hwnd,
        "Status: dijeda (pause). Tekan Lanjutkan atau F10 untuk resume.".to_string(),
    );
    while PAUSED.load(Ordering::SeqCst) {
        if STOP.load(Ordering::SeqCst) {
            return false;
        }
        thread::sleep(Duration::from_millis(50));
    }
    !STOP.load(Ordering::SeqCst)
}

fn sleep_interruptible(hwnd: usize, ms: u64) -> bool {
    // Return false kalau diminta berhenti. Waktu jeda (pause)
    // tidak dihitung, jadi sisa waktu tetap utuh saat resume.
    let mut remaining_ms = ms;
    while remaining_ms > 0 {
        if STOP.load(Ordering::SeqCst) {
            return false;
        }
        if !wait_while_paused(hwnd) {
            return false;
        }
        let step = remaining_ms.min(25);
        thread::sleep(Duration::from_millis(step));
        remaining_ms -= step;
    }
    !STOP.load(Ordering::SeqCst)
}

fn format_duration(seconds: u64) -> String {
    if seconds >= 3600 {
        let h = seconds / 3600;
        let m = (seconds % 3600) / 60;
        if m > 0 {
            format!("{} jam {} menit", h, m)
        } else {
            format!("{} jam", h)
        }
    } else if seconds >= 60 {
        let m = seconds / 60;
        let d = seconds % 60;
        if d > 0 {
            format!("{} menit {} detik", m, d)
        } else {
            format!("{} menit", m)
        }
    } else {
        format!("{} detik", seconds)
    }
}

fn countdown(hwnd: usize, seconds: u64, what: &str) -> bool {
    if seconds == 0 {
        return !STOP.load(Ordering::SeqCst);
    }
    let mut remaining_ms = seconds * 1000;
    let mut last_shown = u64::MAX;
    loop {
        if STOP.load(Ordering::SeqCst) {
            return false;
        }
        if remaining_ms == 0 {
            return true;
        }
        if PAUSED.load(Ordering::SeqCst) {
            if !wait_while_paused(hwnd) {
                return false;
            }
            last_shown = u64::MAX; // tampilkan lagi sisa waktu setelah resume
            continue;
        }
        let remaining = remaining_ms.div_ceil(1000);
        if remaining != last_shown {
            last_shown = remaining;
            post_status(hwnd, format!("Status: {} dalam {}...", what, format_duration(remaining)));
        }
        thread::sleep(Duration::from_millis(50));
        remaining_ms = remaining_ms.saturating_sub(50);
    }
}

fn send_key(vk: u16, scan: u16, flags: DWORD) {
    let inputs = [
        Input {
            input_type: INPUT_KEYBOARD,
            u: InputUnion {
                ki: KeybdInput {
                    w_vk: vk,
                    w_scan: scan,
                    dw_flags: flags,
                    time: 0,
                    dw_extra_info: 0,
                },
            },
        },
        Input {
            input_type: INPUT_KEYBOARD,
            u: InputUnion {
                ki: KeybdInput {
                    w_vk: vk,
                    w_scan: scan,
                    dw_flags: flags | KEYEVENTF_KEYUP,
                    time: 0,
                    dw_extra_info: 0,
                },
            },
        },
    ];
    unsafe {
        SendInput(2, inputs.as_ptr(), std::mem::size_of::<Input>() as i32);
    }
}

fn activate_target(target: usize) -> bool {
    if target == 0 {
        return true;
    }
    unsafe {
        let hwnd = target as HWND;
        if IsWindow(hwnd) == 0 {
            return false;
        }
        if IsIconic(hwnd) != 0 {
            ShowWindow(hwnd, 9); // SW_RESTORE
        }
        BringWindowToTop(hwnd);
        SetForegroundWindow(hwnd);
    }
    thread::sleep(Duration::from_millis(300));
    unsafe { GetForegroundWindow() as usize == target }
}

fn wait_for_target(hwnd: usize, target: usize) -> bool {
    // Jaga supaya ketikan hanya masuk ke window yang dikunci.
    // Kalau fokus pindah, jeda sampai window target aktif lagi.
    if target == 0 {
        return !STOP.load(Ordering::SeqCst);
    }
    let mut announced = false;
    loop {
        if STOP.load(Ordering::SeqCst) {
            return false;
        }
        if !wait_while_paused(hwnd) {
            return false;
        }
        unsafe {
            if IsWindow(target as HWND) == 0 {
                post_status(hwnd, "Status: aplikasi tujuan sudah tertutup.".to_string());
                return false;
            }
            if GetForegroundWindow() as usize == target {
                return true;
            }
        }
        if !announced {
            announced = true;
            post_status(
                hwnd,
                "Status: jeda, fokus pindah dari aplikasi yang dikunci...".to_string(),
            );
        }
        thread::sleep(Duration::from_millis(200));
    }
}

fn type_text(hwnd: usize, text: &str, speed_ms: u64, target: usize) -> bool {
    for ch in text.chars() {
        if STOP.load(Ordering::SeqCst) {
            return false;
        }
        if !wait_while_paused(hwnd) {
            return false;
        }
        if !wait_for_target(hwnd, target) {
            return false;
        }
        match ch {
            '\r' => continue,
            '\n' => send_key(VK_RETURN, 0, 0),
            '\t' => send_key(VK_TAB, 0, 0),
            _ => {
                let mut buf = [0u16; 2];
                for unit in ch.encode_utf16(&mut buf) {
                    send_key(0, *unit, KEYEVENTF_UNICODE);
                }
            }
        }
        if speed_ms > 0 && !sleep_interruptible(hwnd, speed_ms) {
            return false;
        }
    }
    true
}

struct Job {
    hwnd: usize,
    text: String,
    delay_secs: u64,
    speed_ms: u64,
    repeat: u64, // 0 = tanpa batas
    interval_secs: u64,
    press_enter: bool,
    target_hwnd: usize, // 0 = bebas
    auto_enter_only: bool,
}

fn worker(job: Job) {
    let mut finished = false;

    if countdown(job.hwnd, job.delay_secs, "mulai mengetik") {
        let mut round: u64 = 1;
        loop {
            if STOP.load(Ordering::SeqCst) {
                break;
            }
            if !wait_while_paused(job.hwnd) {
                break;
            }
            if job.repeat > 0 && round > job.repeat {
                finished = true;
                break;
            }
            if job.auto_enter_only {
                if job.repeat == 0 {
                    post_status(
                        job.hwnd,
                        format!("Status: Auto Enter (putaran {})...", round),
                    );
                } else {
                    post_status(
                        job.hwnd,
                        format!(
                            "Status: Auto Enter (putaran {}/{})...",
                            round, job.repeat
                        ),
                    );
                }
            } else if job.repeat == 0 {
                post_status(job.hwnd, format!("Status: mengetik (putaran {})...", round));
            } else {
                post_status(
                    job.hwnd,
                    format!("Status: mengetik (putaran {}/{})...", round, job.repeat),
                );
            }

            if job.target_hwnd != 0 && !activate_target(job.target_hwnd) {
                // Jangan matikan pengulangan hanya karena fokus gagal
                // dipindah sekali. Coba lagi, lalu jeda menunggu user
                // mengaktifkan window target sendiri.
                post_status(
                    job.hwnd,
                    "Status: menunggu aplikasi tujuan aktif...".to_string(),
                );
                let mut activated = false;
                for _ in 0..5 {
                    if STOP.load(Ordering::SeqCst) {
                        break;
                    }
                    if activate_target(job.target_hwnd) {
                        activated = true;
                        break;
                    }
                    if !sleep_interruptible(job.hwnd, 500) {
                        break;
                    }
                }
                if !activated && !wait_for_target(job.hwnd, job.target_hwnd) {
                    break;
                }
            }
            if job.auto_enter_only {
                if !wait_for_target(job.hwnd, job.target_hwnd) {
                    break;
                }
                send_key(VK_RETURN, 0, 0);
            } else {
                if !type_text(job.hwnd, &job.text, job.speed_ms, job.target_hwnd) {
                    break;
                }
                if job.press_enter {
                    send_key(VK_RETURN, 0, 0);
                }
            }

            if job.repeat > 0 && round >= job.repeat {
                finished = true;
                break;
            }
            round += 1;
            if !countdown(job.hwnd, job.interval_secs, "putaran berikutnya") {
                break;
            }
        }
    }

    if finished {
        post_status(job.hwnd, "Status: selesai.".to_string());
    } else {
        post_status(job.hwnd, "Status: berhenti.".to_string());
    }
    RUNNING.store(false, Ordering::SeqCst);
    unsafe {
        PostMessageW(job.hwnd as HWND, WM_APP_DONE, 0, 0);
    }
}

unsafe fn start_job(parent: HWND) {
    if RUNNING.load(Ordering::SeqCst) {
        return;
    }
    let auto_enter_only =
        SendMessageW(CHECK_AUTO_ENTER_ONLY, BM_GETCHECK, 0, 0) == BST_CHECKED as LRESULT;
    let text = read_edit(EDIT_TEXT);
    if !auto_enter_only && text.trim().is_empty() {
        MessageBoxW(
            parent,
            wide("Isi dulu teks yang akan diketik.").as_ptr(),
            wide("AutoTyping").as_ptr(),
            0x30, // MB_ICONWARNING
        );
        return;
    }

    let job = Job {
        hwnd: parent as usize,
        text,
        delay_secs: read_number(EDIT_DELAY, 5, 3600),
        speed_ms: read_number(EDIT_SPEED, 100, 5000),
        repeat: read_number(EDIT_REPEAT, 1, 100_000),
        interval_secs: {
            let unit_idx = SendMessageW(COMBO_INTERVAL_UNIT, CB_GETCURSEL, 0, 0);
            let multiplier: u64 = match unit_idx {
                1 => 60,   // menit
                2 => 3600, // jam
                _ => 1,    // detik
            };
            read_number(EDIT_INTERVAL, 5, 100_000)
                .saturating_mul(multiplier)
                .min(7 * 86_400)
        },
        press_enter: SendMessageW(CHECK_ENTER, BM_GETCHECK, 0, 0) == BST_CHECKED as LRESULT,
        target_hwnd: selected_target(),
        auto_enter_only,
    };

    STOP.store(false, Ordering::SeqCst);
    PAUSED.store(false, Ordering::SeqCst);
    RUNNING.store(true, Ordering::SeqCst);
    EnableWindow(BTN_START, 0);
    EnableWindow(BTN_STOP, 1);
    EnableWindow(BTN_PAUSE, 1);
    SetWindowTextW(BTN_PAUSE, wide("Jeda (F10)").as_ptr());
    let summary = if job.repeat == 0 {
        format!(
            "Status: bersiap, pengulangan tanpa batas, jeda {}...",
            format_duration(job.interval_secs)
        )
    } else {
        format!(
            "Status: bersiap, {}x pengulangan, jeda {}...",
            job.repeat,
            format_duration(job.interval_secs)
        )
    };
    SetWindowTextW(LABEL_STATUS, wide(&summary).as_ptr());

    thread::spawn(move || worker(job));
}

unsafe fn stop_job() {
    if RUNNING.load(Ordering::SeqCst) {
        PAUSED.store(false, Ordering::SeqCst);
        STOP.store(true, Ordering::SeqCst);
        SetWindowTextW(LABEL_STATUS, wide("Status: menghentikan...").as_ptr());
    }
}

unsafe fn toggle_pause() {
    if !RUNNING.load(Ordering::SeqCst) {
        return;
    }
    let now_paused = !PAUSED.load(Ordering::SeqCst);
    PAUSED.store(now_paused, Ordering::SeqCst);
    if now_paused {
        SetWindowTextW(BTN_PAUSE, wide("Lanjutkan (F10)").as_ptr());
        SetWindowTextW(
            LABEL_STATUS,
            wide("Status: dijeda (pause). Tekan Lanjutkan atau F10 untuk resume.").as_ptr(),
        );
    } else {
        SetWindowTextW(BTN_PAUSE, wide("Jeda (F10)").as_ptr());
        SetWindowTextW(LABEL_STATUS, wide("Status: dilanjutkan...").as_ptr());
    }
}

extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_CREATE => {
                MAIN_HWND.store(hwnd as usize, Ordering::SeqCst);
                build_ui(hwnd);
                RegisterHotKey(hwnd, 1, 0, VK_F8);
                RegisterHotKey(hwnd, 2, 0, VK_F9);
                RegisterHotKey(hwnd, 3, 0, VK_F10);
                0
            }
            WM_COMMAND => {
                match w_param & 0xFFFF {
                    ID_START => start_job(hwnd),
                    ID_STOP => stop_job(),
                    ID_PAUSE => toggle_pause(),
                    ID_REFRESH => refresh_targets(),
                    _ => {}
                }
                0
            }
            WM_HOTKEY => {
                match w_param {
                    1 => {
                        if RUNNING.load(Ordering::SeqCst) {
                            stop_job();
                        } else {
                            start_job(hwnd);
                        }
                    }
                    2 => stop_job(),
                    3 => toggle_pause(),
                    _ => {}
                }
                0
            }
            WM_APP_STATUS => {
                if l_param != 0 {
                    let text = Box::from_raw(l_param as *mut String);
                    SetWindowTextW(LABEL_STATUS, wide(&text).as_ptr());
                }
                0
            }
            WM_APP_DONE => {
                PAUSED.store(false, Ordering::SeqCst);
                EnableWindow(BTN_START, 1);
                EnableWindow(BTN_STOP, 0);
                EnableWindow(BTN_PAUSE, 0);
                SetWindowTextW(BTN_PAUSE, wide("Jeda (F10)").as_ptr());
                0
            }
            WM_CLOSE => {
                PAUSED.store(false, Ordering::SeqCst);
                STOP.store(true, Ordering::SeqCst);
                DestroyWindow(hwnd);
                0
            }
            WM_DESTROY => {
                PAUSED.store(false, Ordering::SeqCst);
                STOP.store(true, Ordering::SeqCst);
                UnregisterHotKey(hwnd, 1);
                UnregisterHotKey(hwnd, 2);
                UnregisterHotKey(hwnd, 3);
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, w_param, l_param),
        }
    }
}

fn main() {
    unsafe {
        SetProcessDPIAware();
        let instance = GetModuleHandleW(std::ptr::null());
        let class_name = wide("AutoTypingRustWindow");
        let wc = WndClassW {
            style: 0,
            lpfn_wnd_proc: Some(wnd_proc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: instance,
            h_icon: null_mut(),
            h_cursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbr_background: (COLOR_WINDOW + 1) as *mut c_void,
            lpsz_menu_name: std::ptr::null(),
            lpsz_class_name: class_name.as_ptr(),
        };
        RegisterClassW(&wc);

        let title = wide("AutoTyping");
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            100,
            100,
            556,
            590,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );
        if hwnd.is_null() {
            return;
        }
        MAIN_HWND.store(hwnd as usize, Ordering::SeqCst);
        ShowWindow(hwnd, 1); // SW_SHOWNORMAL
        UpdateWindow(hwnd);

        let mut msg = Msg {
            hwnd: null_mut(),
            message: 0,
            w_param: 0,
            l_param: 0,
            time: 0,
            pt: Point { x: 0, y: 0 },
            #[cfg(target_pointer_width = "64")]
            _private: 0,
        };
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
