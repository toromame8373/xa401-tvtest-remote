#![windows_subsystem = "windows"]
// XA401 Bluetoothリモコン Raw Inputキャプチャ
// Androidでは KEYCODE_UNKNOWN に潰れるボタンを、HIDレポート/Usage単位で区別して記録する。
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::path::PathBuf;

type HWND = isize;
type HINSTANCE = isize;
type WPARAM = usize;
type LPARAM = isize;
type LRESULT = isize;

const WM_DESTROY: u32 = 0x0002;
const WM_SIZE: u32 = 0x0005;
const WM_COMMAND: u32 = 0x0111;
const WM_INPUT: u32 = 0x00FF;
const WM_INPUT_DEVICE_CHANGE: u32 = 0x00FE;
const WS_OVERLAPPEDWINDOW: u32 = 0x00CF0000;
const WS_VISIBLE: u32 = 0x10000000;
const WS_CHILD: u32 = 0x40000000;
const WS_BORDER: u32 = 0x00800000;
const WS_VSCROLL: u32 = 0x00200000;
const ES_MULTILINE: u32 = 0x0004;
const ES_READONLY: u32 = 0x0800;
const ES_AUTOVSCROLL: u32 = 0x0040;
const SS_CENTER: u32 = 0x0001;
const CW_USEDEFAULT: i32 = -2147483648i32;
const SW_SHOW: i32 = 5;
const IDC_ARROW: usize = 32512;
const COLOR_WINDOW: usize = 5;

const RID_INPUT: u32 = 0x10000003;
const RIDI_DEVICENAME: u32 = 0x20000007;
const RIDI_PREPARSEDDATA: u32 = 0x20000005;
const RIDEV_INPUTSINK: u32 = 0x00000100;
const RIDEV_DEVNOTIFY: u32 = 0x00002000;
const RIM_TYPEKEYBOARD: u32 = 1;
const RIM_TYPEHID: u32 = 2;
const RI_KEY_BREAK: u16 = 0x0001;

const ID_SKIP: usize = 101;
const ID_BACK: usize = 102;
const ID_RESTART: usize = 103;
const ID_FREE: usize = 104;
const ID_OPEN: usize = 105;

#[repr(C)]
struct WndClassW {
    style: u32,
    lpfn_wnd_proc: Option<extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT>,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: HINSTANCE,
    h_icon: isize,
    h_cursor: isize,
    hbr_background: isize,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
}
#[repr(C)]
struct Msg {
    hwnd: HWND,
    message: u32,
    w_param: WPARAM,
    l_param: LPARAM,
    time: u32,
    pt_x: i32,
    pt_y: i32,
    l_private: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct RawInputDevice {
    usage_page: u16,
    usage: u16,
    flags: u32,
    hwnd_target: HWND,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct RawInputDeviceList {
    h_device: isize,
    dw_type: u32,
    _pad: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct SystemTime {
    year: u16, month: u16, dow: u16, day: u16,
    hour: u16, min: u16, sec: u16, ms: u16,
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(c: *const WndClassW) -> u16;
    fn CreateWindowExW(ex: u32, cls: *const u16, name: *const u16, style: u32,
        x: i32, y: i32, w: i32, h: i32, parent: HWND, menu: isize,
        inst: HINSTANCE, param: *mut c_void) -> HWND;
    fn DefWindowProcW(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT;
    fn ShowWindow(h: HWND, cmd: i32) -> i32;
    fn UpdateWindow(h: HWND) -> i32;
    fn GetMessageW(m: *mut Msg, h: HWND, min: u32, max: u32) -> i32;
    fn TranslateMessage(m: *const Msg) -> i32;
    fn DispatchMessageW(m: *const Msg) -> LRESULT;
    fn PostQuitMessage(code: i32);
    fn SetWindowTextW(h: HWND, s: *const u16) -> i32;
    fn GetWindowTextLengthW(h: HWND) -> i32;
    fn SendMessageW(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT;
    fn MoveWindow(h: HWND, x: i32, y: i32, w: i32, h: i32, repaint: i32) -> i32;
    fn LoadCursorW(inst: HINSTANCE, name: usize) -> isize;
    fn RegisterRawInputDevices(devs: *const RawInputDevice, num: u32, size: u32) -> i32;
    fn GetRawInputDeviceList(list: *mut RawInputDeviceList, num: *mut u32, size: u32) -> u32;
    fn GetRawInputDeviceInfoW(dev: isize, cmd: u32, data: *mut c_void, size: *mut u32) -> u32;
    fn GetRawInputData(raw: isize, cmd: u32, data: *mut c_void, size: *mut u32, hdr: u32) -> u32;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
    fn GetModuleFileNameW(m: isize, buf: *mut u16, size: u32) -> u32;
    fn GetLocalTime(t: *mut SystemTime);
    fn GetTickCount64() -> u64;
}
#[link(name = "gdi32")]
extern "system" {
    fn CreateFontW(h: i32, w: i32, esc: i32, ori: i32, weight: i32, italic: u32,
        underline: u32, strike: u32, charset: u32, out_prec: u32, clip_prec: u32,
        quality: u32, pitch_family: u32, face: *const u16) -> isize;
}
#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(h: HWND, op: *const u16, file: *const u16, params: *const u16,
        dir: *const u16, show: i32) -> isize;
}
#[link(name = "hid")]
extern "system" {
    fn HidP_GetCaps(preparsed: *const c_void, caps: *mut u8) -> i32;
    fn HidP_GetUsages(report_type: i32, usage_page: u16, link_collection: u16,
        usage_list: *mut u16, usage_length: *mut u32, preparsed: *const c_void,
        report: *mut i8, report_length: u32) -> i32;
}

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

const PROMPTS: &[&str] = &[
    "電源", "d", "青", "TV電源", "入力切換", "消音", "お気に入り（★）",
    "赤", "緑", "黄", "サブメニュー", "音声検索／マイク", "番組表", "録画一覧",
    "上", "下", "左", "右", "決定", "ホーム（○）", "戻る（←／見る）",
    "スタート", "VOD／オンデマンド", "地デジ", "BS", "BS4K", "CATV",
    "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12",
    "3桁入力／0", "画面表示", "前選局",
    "チャンネル ∧", "チャンネル ∨", "音量 +", "音量 -",
    "早戻し", "再生／一時停止", "早送り", "前", "停止", "次",
    "10秒戻し", "録画", "30秒送り",
    "YouTube", "タイムシフト", "予約一覧", "SHOP CHANNEL",
    "字幕切換", "音声切換",
];
const IR_SUSPECTS: &[&str] = &["TV電源", "入力切換", "音量 +", "音量 -", "消音"];

#[derive(Clone, Default)]
struct Record {
    prompt: String,
    skipped: bool,
    kind: String,          // "hid" / "keyboard"
    device_path: String,
    report_hex: String,    // HID raw report
    usages: String,        // "0x000C:0x00E9,..."
    vkey: u32,
    make_code: u32,
    flags: u32,
    extra: Vec<String>,    // 同一押下で続いた追加レポート
}

struct State {
    hwnd: HWND,
    prompt_label: HWND,
    info_label: HWND,
    log_edit: HWND,
    idx: usize,
    records: Vec<Record>,
    free_mode: bool,
    last_capture_tick: u64,
    prev_report: HashMap<String, Vec<u8>>,
    device_paths: HashMap<isize, String>,
    collections: Vec<String>,
    devices: Vec<String>,
    log: String,
}
impl State {
    fn new() -> Self {
        State { hwnd: 0, prompt_label: 0, info_label: 0, log_edit: 0, idx: 0,
            records: Vec::new(), free_mode: false, last_capture_tick: 0,
            prev_report: HashMap::new(), device_paths: HashMap::new(),
            collections: Vec::new(), devices: Vec::new(), log: String::new() }
    }
}
thread_local! { static ST: RefCell<State> = RefCell::new(State::new()); }

fn now_str() -> String {
    unsafe {
        let mut t = SystemTime::default();
        GetLocalTime(&mut t);
        format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}", t.year, t.month, t.day, t.hour, t.min, t.sec)
    }
}
fn exe_dir() -> PathBuf {
    unsafe {
        let mut buf = vec![0u16; 1024];
        let n = GetModuleFileNameW(0, buf.as_mut_ptr(), buf.len() as u32) as usize;
        let s = String::from_utf16_lossy(&buf[..n]);
        PathBuf::from(s).parent().map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from("."))
    }
}
fn json_escape(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o
}

fn save_files(st: &State) {
    let dir = exe_dir();
    let mut j = String::new();
    j.push_str("{\n  \"app\": \"xa401-remote-capture-win\",\n");
    j.push_str(&format!("  \"exportedAt\": \"{}\",\n", now_str()));
    j.push_str("  \"registeredCollections\": [");
    j.push_str(&st.collections.iter().map(|c| format!("\"{}\"", json_escape(c))).collect::<Vec<_>>().join(", "));
    j.push_str("],\n  \"devices\": [");
    j.push_str(&st.devices.iter().map(|c| format!("\"{}\"", json_escape(c))).collect::<Vec<_>>().join(", "));
    j.push_str("],\n  \"wizard\": [\n");
    for (i, r) in st.records.iter().enumerate() {
        j.push_str("    {");
        j.push_str(&format!("\"prompt\": \"{}\", \"skipped\": {}", json_escape(&r.prompt), r.skipped));
        if !r.skipped {
            j.push_str(&format!(", \"kind\": \"{}\", \"devicePath\": \"{}\"",
                r.kind, json_escape(&r.device_path)));
            if r.kind == "hid" {
                j.push_str(&format!(", \"reportHex\": \"{}\", \"usages\": \"{}\"",
                    r.report_hex, json_escape(&r.usages)));
            } else {
                j.push_str(&format!(", \"vkey\": {}, \"vkeyHex\": \"0x{:02X}\", \"makeCode\": {}, \"flags\": {}",
                    r.vkey, r.vkey, r.make_code, r.flags));
            }
            if !r.extra.is_empty() {
                j.push_str(", \"extraReports\": [");
                j.push_str(&r.extra.iter().map(|e| format!("\"{}\"", json_escape(e))).collect::<Vec<_>>().join(", "));
                j.push(']');
            }
        }
        j.push('}');
        if i + 1 < st.records.len() { j.push(','); }
        j.push('\n');
    }
    j.push_str("  ]\n}\n");
    let _ = std::fs::write(dir.join("xa401-remote-mapping.json"), &j);

    let mut csv = String::from("prompt,skipped,kind,devicePath,reportHex,usages,vkey,makeCode,flags\n");
    for r in &st.records {
        let q = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
        csv.push_str(&format!("{},{},{},{},{},{},{},{},{}\n",
            q(&r.prompt), r.skipped, r.kind, q(&r.device_path), r.report_hex,
            q(&r.usages), r.vkey, r.make_code, r.flags));
    }
    // Excelで文字化けしないようBOM付き
    let mut bytes = vec![0xEF, 0xBB, 0xBF];
    bytes.extend_from_slice(csv.as_bytes());
    let _ = std::fs::write(dir.join("xa401-remote-mapping.csv"), bytes);
}

fn duplicates(st: &State) -> Vec<String> {
    let mut seen: HashMap<String, String> = HashMap::new();
    let mut dups = Vec::new();
    for r in &st.records {
        if r.skipped { continue; }
        let key = if r.kind == "hid" {
            if !r.usages.is_empty() { format!("usage {}", r.usages) } else { format!("report {}", r.report_hex) }
        } else { format!("vkey 0x{:02X} make {}", r.vkey, r.make_code) };
        if let Some(prev) = seen.get(&key) {
            dups.push(format!("{} と {} が同じ ({})", prev, r.prompt, key));
        } else { seen.insert(key, r.prompt.clone()); }
    }
    dups
}

fn refresh_ui(st: &mut State) {
    let (prompt, info) = if st.free_mode {
        ("自由記録モード".to_string(),
         "押したボタンの生レポートを下に表示します（記録は進みません）".to_string())
    } else if st.idx >= PROMPTS.len() {
        let cap = st.records.iter().filter(|r| !r.skipped).count();
        let skip = st.records.iter().filter(|r| r.skipped).count();
        let dups = duplicates(st);
        let mut s = format!("完了: 記録{}件 / スキップ{}件\n保存先: {}\\xa401-remote-mapping.json",
            cap, skip, exe_dir().display());
        if !dups.is_empty() {
            s.push_str("\n重複の可能性:\n");
            s.push_str(&dups.join("\n"));
        }
        ("おわり".to_string(), s)
    } else {
        let p = PROMPTS[st.idx];
        let mut s = format!("{} / {}　PCのキーボードには触らないでください（マウスで操作）",
            st.idx + 1, PROMPTS.len());
        if IR_SUSPECTS.contains(&p) {
            s.push_str("\n※テレビ向け赤外線の可能性があり、届かないかもしれません。その場合はスキップしてください。");
        }
        (format!("「{}」ボタンを押してください", p), s)
    };
    unsafe {
        SetWindowTextW(st.prompt_label, wide(&prompt).as_ptr());
        SetWindowTextW(st.info_label, wide(&info).as_ptr());
        SetWindowTextW(st.log_edit, wide(&st.log).as_ptr());
        // 末尾へスクロール
        let len = GetWindowTextLengthW(st.log_edit);
        SendMessageW(st.log_edit, 0x00B1 /*EM_SETSEL*/, len as usize, len as isize);
        SendMessageW(st.log_edit, 0x00B7 /*EM_SCROLLCARET*/, 0, 0);
    }
}
fn log_line(st: &mut State, s: &str) {
    st.log.push_str(s);
    st.log.push_str("\r\n");
    if st.log.len() > 60000 {
        let cut = st.log.len() - 40000;
        st.log.drain(..cut);
    }
}

fn device_path(st: &mut State, h: isize) -> String {
    if let Some(p) = st.device_paths.get(&h) { return p.clone(); }
    let mut size: u32 = 0;
    unsafe { GetRawInputDeviceInfoW(h, RIDI_DEVICENAME, std::ptr::null_mut(), &mut size); }
    let mut path = String::new();
    if size > 0 && size < 8192 {
        let mut buf = vec![0u16; size as usize];
        let mut sz = size;
        let r = unsafe { GetRawInputDeviceInfoW(h, RIDI_DEVICENAME,
            buf.as_mut_ptr() as *mut c_void, &mut sz) };
        if r != u32::MAX {
            let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            path = String::from_utf16_lossy(&buf[..end]);
        }
    }
    st.device_paths.insert(h, path.clone());
    path
}

fn preparsed(h: isize) -> Vec<u8> {
    let mut size: u32 = 0;
    unsafe { GetRawInputDeviceInfoW(h, RIDI_PREPARSEDDATA, std::ptr::null_mut(), &mut size); }
    if size == 0 || size > 65536 { return Vec::new(); }
    let mut buf = vec![0u8; size as usize];
    let mut sz = size;
    let r = unsafe { GetRawInputDeviceInfoW(h, RIDI_PREPARSEDDATA,
        buf.as_mut_ptr() as *mut c_void, &mut sz) };
    if r == u32::MAX { return Vec::new(); }
    buf
}

/// (usagePage, usage) を返す
fn caps_usage(pre: &[u8]) -> Option<(u16, u16)> {
    if pre.is_empty() { return None; }
    let mut caps = [0u8; 128];
    let r = unsafe { HidP_GetCaps(pre.as_ptr() as *const c_void, caps.as_mut_ptr()) };
    if r < 0 { return None; }
    let usage = u16::from_le_bytes([caps[0], caps[1]]);
    let page = u16::from_le_bytes([caps[2], caps[3]]);
    Some((page, usage))
}

fn register_all(st: &mut State) {
    let mut set: HashSet<(u16, u16)> = HashSet::new();
    // 明示登録: キーボード / キーパッド / システムコントロール / Consumer
    for c in [(0x01u16, 0x06u16), (0x01, 0x07), (0x01, 0x80), (0x0C, 0x01)] {
        set.insert(c);
    }
    let mut num: u32 = 0;
    unsafe { GetRawInputDeviceList(std::ptr::null_mut(), &mut num,
        std::mem::size_of::<RawInputDeviceList>() as u32); }
    let mut devices = Vec::new();
    if num > 0 && num < 4096 {
        let mut list = vec![RawInputDeviceList { h_device: 0, dw_type: 0, _pad: 0 }; num as usize];
        let mut n = num;
        let r = unsafe { GetRawInputDeviceList(list.as_mut_ptr(), &mut n,
            std::mem::size_of::<RawInputDeviceList>() as u32) };
        if r != u32::MAX {
            for d in &list[..(r as usize).min(list.len())] {
                let path = device_path(st, d.h_device);
                let kind = match d.dw_type { 0 => "mouse", 1 => "keyboard", 2 => "hid", _ => "?" };
                if d.dw_type == RIM_TYPEHID {
                    let pre = preparsed(d.h_device);
                    if let Some((page, usage)) = caps_usage(&pre) {
                        set.insert((page, usage));
                        devices.push(format!("{} page=0x{:04X} usage=0x{:04X} {}", kind, page, usage, path));
                        continue;
                    }
                }
                devices.push(format!("{} {}", kind, path));
            }
        }
    }
    st.devices = devices;
    let devs: Vec<RawInputDevice> = set.iter().map(|&(page, usage)| RawInputDevice {
        usage_page: page, usage, flags: RIDEV_INPUTSINK | RIDEV_DEVNOTIFY, hwnd_target: st.hwnd,
    }).collect();
    let ok = unsafe { RegisterRawInputDevices(devs.as_ptr(), devs.len() as u32,
        std::mem::size_of::<RawInputDevice>() as u32) };
    st.collections = set.iter().map(|(p, u)| format!("0x{:04X}:0x{:04X}", p, u)).collect();
    st.collections.sort();
    log_line(st, &format!("Raw Input登録: {}コレクション (結果={})", devs.len(), ok));
    for d in st.devices.clone() { log_line(st, &format!("  device: {}", d)); }
}

fn parse_usages(pre: &[u8], report: &[u8]) -> Vec<(u16, u16)> {
    let mut out = Vec::new();
    if pre.is_empty() || report.is_empty() { return out; }
    let mut pages: Vec<u16> = Vec::new();
    if let Some((p, _)) = caps_usage(pre) { pages.push(p); }
    for p in [0x0Cu16, 0x01, 0x07] { if !pages.contains(&p) { pages.push(p); } }
    for page in pages {
        let mut list = vec![0u16; 128];
        let mut len: u32 = list.len() as u32;
        let r = unsafe { HidP_GetUsages(0, page, 0, list.as_mut_ptr(), &mut len,
            pre.as_ptr() as *const c_void,
            report.as_ptr() as *mut i8, report.len() as u32) };
        if r >= 0 {
            for &u in &list[..(len as usize).min(list.len())] {
                if u != 0 { out.push((page, u)); }
            }
        }
    }
    out
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02X}", b)).collect::<Vec<_>>().join(" ")
}

fn on_press(st: &mut State, rec: Record, desc: &str) {
    let tick = unsafe { GetTickCount64() };
    if st.free_mode || st.idx >= PROMPTS.len() {
        log_line(st, desc);
        refresh_ui(st);
        return;
    }
    if tick.saturating_sub(st.last_capture_tick) < 600 && !st.records.is_empty() {
        // 同一押下の追加レポートとして直前の記録に付ける
        if let Some(last) = st.records.last_mut() {
            if !last.skipped { last.extra.push(desc.to_string()); }
        }
        log_line(st, &format!("(追加レポート) {}", desc));
        save_files(st);
        refresh_ui(st);
        return;
    }
    let mut rec = rec;
    rec.prompt = PROMPTS[st.idx].to_string();
    log_line(st, &format!("[{}] {}", rec.prompt, desc));
    st.records.push(rec);
    st.idx += 1;
    st.last_capture_tick = tick;
    save_files(st);
    refresh_ui(st);
}

fn handle_wm_input(st: &mut State, h_raw: isize) {
    let mut size: u32 = 0;
    unsafe { GetRawInputData(h_raw, RID_INPUT, std::ptr::null_mut(), &mut size, 24); }
    if size == 0 || size > 1_000_000 { return; }
    let mut buf = vec![0u8; size as usize];
    let mut sz = size;
    let r = unsafe { GetRawInputData(h_raw, RID_INPUT, buf.as_mut_ptr() as *mut c_void, &mut sz, 24) };
    if r == u32::MAX || buf.len() < 24 { return; }
    let dw_type = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]);
    let h_device = isize::from_le_bytes(buf[8..16].try_into().unwrap());
    let path = device_path(st, h_device);
    if dw_type == RIM_TYPEKEYBOARD && buf.len() >= 24 + 16 {
        let d = &buf[24..];
        let make = u16::from_le_bytes([d[0], d[1]]);
        let flags = u16::from_le_bytes([d[2], d[3]]);
        let vkey = u16::from_le_bytes([d[6], d[7]]);
        let desc = format!("keyboard vkey=0x{:02X} make={} flags=0x{:02X} dev={}",
            vkey, make, flags, path);
        if flags & RI_KEY_BREAK != 0 {
            if st.free_mode { log_line(st, &format!("(離した) {}", desc)); refresh_ui(st); }
            return;
        }
        let rec = Record { kind: "keyboard".into(), device_path: path,
            vkey: vkey as u32, make_code: make as u32, flags: flags as u32, ..Default::default() };
        on_press(st, rec, &desc);
    } else if dw_type == RIM_TYPEHID && buf.len() >= 24 + 8 {
        let d = &buf[24..];
        let size_hid = u32::from_le_bytes([d[0], d[1], d[2], d[3]]) as usize;
        let count = u32::from_le_bytes([d[4], d[5], d[6], d[7]]) as usize;
        if size_hid == 0 || count == 0 || count > 64 { return; }
        let pre = preparsed(h_device);
        for i in 0..count {
            let start = 24 + 8 + i * size_hid;
            if start + size_hid > buf.len() { break; }
            let report = buf[start..start + size_hid].to_vec();
            let usages = parse_usages(&pre, &report);
            let usage_str = usages.iter()
                .map(|(p, u)| format!("0x{:04X}:0x{:04X}", p, u))
                .collect::<Vec<_>>().join(",");
            let desc = format!("hid report=[{}] usages={} dev={}", hex(&report), usage_str, path);
            let key = format!("{}#{}", path, report.first().copied().unwrap_or(0));
            let prev = st.prev_report.get(&key).cloned().unwrap_or_default();
            let all_zero = report.iter().all(|&b| b == 0);
            st.prev_report.insert(key, report.clone());
            if all_zero {
                if st.free_mode { log_line(st, &format!("(離した) {}", desc)); refresh_ui(st); }
                continue;
            }
            if report == prev {
                if st.free_mode { log_line(st, &format!("(同一レポート) {}", desc)); refresh_ui(st); }
                continue;
            }
            let rec = Record { kind: "hid".into(), device_path: path.clone(),
                report_hex: hex(&report), usages: usage_str, ..Default::default() };
            on_press(st, rec, &desc);
        }
    }
}

fn make_control(cls: &str, text: &str, style: u32, parent: HWND, id: usize, font: isize) -> HWND {
    let h = unsafe { CreateWindowExW(0, wide(cls).as_ptr(), wide(text).as_ptr(),
        WS_CHILD | WS_VISIBLE | style, 0, 0, 10, 10, parent, id as isize,
        GetModuleHandleW(std::ptr::null()), std::ptr::null_mut()) };
    unsafe { SendMessageW(h, 0x0030 /*WM_SETFONT*/, font as usize, 1); }
    h
}

fn layout(st: &State, w: i32, h: i32) {
    unsafe {
        MoveWindow(st.prompt_label, 10, 10, w - 20, 70, 1);
        MoveWindow(st.info_label, 10, 85, w - 20, 55, 1);
        MoveWindow(st.log_edit, 10, 145, w - 20, (h - 205).max(50), 1);
    }
    // ボタンは固定位置（下部）
    let ids = [ID_SKIP, ID_BACK, ID_RESTART, ID_FREE, ID_OPEN];
    for (i, id) in ids.iter().enumerate() {
        let btn = BUTTONS.with(|b| b.borrow().get(id).copied().unwrap_or(0));
        if btn != 0 {
            unsafe { MoveWindow(btn, 10 + i as i32 * 150, h - 50, 140, 38, 1); }
        }
    }
}
thread_local! { static BUTTONS: RefCell<HashMap<usize, HWND>> = RefCell::new(HashMap::new()); }

extern "system" fn wnd_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_SIZE => {
            let width = (l & 0xFFFF) as i32;
            let height = ((l >> 16) & 0xFFFF) as i32;
            ST.with(|s| layout(&s.borrow(), width, height));
            0
        }
        WM_INPUT => {
            ST.with(|s| handle_wm_input(&mut s.borrow_mut(), l));
            unsafe { DefWindowProcW(hwnd, msg, w, l) }
        }
        WM_INPUT_DEVICE_CHANGE => {
            ST.with(|s| {
                let mut st = s.borrow_mut();
                log_line(&mut st, "デバイス構成が変わりました。再登録します。");
                register_all(&mut st);
                refresh_ui(&mut st);
            });
            0
        }
        WM_COMMAND => {
            let id = w & 0xFFFF;
            ST.with(|s| {
                let mut st = s.borrow_mut();
                match id {
                    ID_SKIP => {
                        if !st.free_mode && st.idx < PROMPTS.len() {
                            let p = PROMPTS[st.idx].to_string();
                            log_line(&mut st, &format!("[{}] スキップ", p));
                            st.records.push(Record { prompt: p, skipped: true, ..Default::default() });
                            st.idx += 1;
                            st.last_capture_tick = 0;
                            save_files(&st);
                        }
                    }
                    ID_BACK => {
                        if st.idx > 0 {
                            st.idx -= 1;
                            let n=st.idx; st.records.truncate(n);
                            st.last_capture_tick = 0;
                            save_files(&st);
                        }
                    }
                    ID_RESTART => {
                        st.idx = 0;
                        st.records.clear();
                        st.last_capture_tick = 0;
                        log_line(&mut st, "最初からやり直します。");
                        save_files(&st);
                    }
                    ID_FREE => {
                        st.free_mode = !st.free_mode;
                        let m = if st.free_mode { "自由記録モード ON" } else { "自由記録モード OFF" }; log_line(&mut st, m);
                    }
                    ID_OPEN => {
                        let p = exe_dir().join("xa401-remote-mapping.json");
                        let param = format!("/select,\"{}\"", p.display());
                        unsafe { ShellExecuteW(hwnd, wide("open").as_ptr(),
                            wide("explorer.exe").as_ptr(), wide(&param).as_ptr(),
                            std::ptr::null(), SW_SHOW); }
                    }
                    _ => {}
                }
                refresh_ui(&mut st);
            });
            0
        }
        WM_DESTROY => { unsafe { PostQuitMessage(0); } 0 }
        _ => unsafe { DefWindowProcW(hwnd, msg, w, l) },
    }
}

fn main() {
    unsafe {
        let inst = GetModuleHandleW(std::ptr::null());
        let cls = wide("Xa401CaptureWnd");
        let wc = WndClassW {
            style: 0, lpfn_wnd_proc: Some(wnd_proc), cb_cls_extra: 0, cb_wnd_extra: 0,
            h_instance: inst, h_icon: 0,
            h_cursor: LoadCursorW(0, IDC_ARROW),
            hbr_background: (COLOR_WINDOW + 1) as isize,
            lpsz_menu_name: std::ptr::null(), lpsz_class_name: cls.as_ptr(),
        };
        RegisterClassW(&wc);
        let hwnd = CreateWindowExW(0, cls.as_ptr(),
            wide("XA401リモコン記録 (Windows Raw Input)").as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            CW_USEDEFAULT, CW_USEDEFAULT, 860, 640, 0, 0, inst, std::ptr::null_mut());
        let big = CreateFontW(-34, 0, 0, 0, 700, 0, 0, 0, 128, 0, 0, 0, 0,
            wide("Yu Gothic UI").as_ptr());
        let normal = CreateFontW(-17, 0, 0, 0, 400, 0, 0, 0, 128, 0, 0, 0, 0,
            wide("Yu Gothic UI").as_ptr());
        let mono = CreateFontW(-14, 0, 0, 0, 400, 0, 0, 0, 128, 0, 0, 0, 0,
            wide("Consolas").as_ptr());
        ST.with(|s| {
            let mut st = s.borrow_mut();
            st.hwnd = hwnd;
            st.prompt_label = make_control("STATIC", "", SS_CENTER, hwnd, 0, big);
            st.info_label = make_control("STATIC", "", SS_CENTER, hwnd, 0, normal);
            st.log_edit = make_control("EDIT", "",
                WS_BORDER | WS_VSCROLL | ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL,
                hwnd, 0, mono);
            for (id, label) in [(ID_SKIP, "スキップ"), (ID_BACK, "1つ戻る"),
                (ID_RESTART, "最初から"), (ID_FREE, "自由記録モード"),
                (ID_OPEN, "保存フォルダを開く")] {
                let b = make_control("BUTTON", label, 0, hwnd, id, normal);
                BUTTONS.with(|m| m.borrow_mut().insert(id, b));
            }
            log_line(&mut st, "XA401リモコンをWindowsにBluetoothペアリングしてから使ってください。");
            log_line(&mut st, "操作はマウスで。PCのキーボードを押すとそれも記録されてしまいます。");
            register_all(&mut st);
            layout(&st, 860, 640);
            refresh_ui(&mut st);
        });
        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);
        let mut msg = Msg { hwnd: 0, message: 0, w_param: 0, l_param: 0,
            time: 0, pt_x: 0, pt_y: 0, l_private: 0 };
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
