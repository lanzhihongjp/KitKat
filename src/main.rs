#![allow(unexpected_cfgs)]

#![allow(dead_code)]

use chrono::{Local, Timelike};
use core_foundation::base::TCFType;
use gif::{Encoder as GifEncoder, Frame as GifFrame, Repeat};
use core_foundation::runloop::{kCFRunLoopCommonModes, CFRunLoop};
use core_foundation::string::CFString;
use core_graphics::event::{
    EventField, CGEventTap, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement,
    CGEventType, CallbackResult,
};
use macroquad::prelude::*;
use objc::declare::ClassDecl;
use objc::runtime::{Object, Sel};
use objc::{class, msg_send, sel, sel_impl};
use std::collections::HashMap;
use std::ffi::CStr;
use std::fs;
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::sync::{mpsc, Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

const CREAM: Color = Color::from_rgba(253, 249, 238, 255);
const RIM: Color = Color::from_rgba(246, 243, 232, 255);
const GOLD: Color = Color::from_rgba(224, 179, 66, 255);
const RED: Color = Color::from_rgba(198, 78, 74, 255);
const INK: Color = Color::from_rgba(38, 38, 42, 255);

#[derive(Clone, Copy, Debug)]
enum ShellAction {
    Quit,
    ToggleVisible,
    ResetPosition,
    TogglePomodoro,
    ShowStats,
    RecordGif,
    OpenPrivacy,
    OpenSettings,
    ToggleSecondCat,
}

#[derive(Clone, Debug)]
enum InputEvent {
    Key { label: String, down: bool },
    MouseMoved { x: f64, y: f64, dx: f64, dy: f64 },
}

static ACTION_TX: OnceLock<mpsc::Sender<ShellAction>> = OnceLock::new();
static INPUT_TX: OnceLock<mpsc::Sender<InputEvent>> = OnceLock::new();
static MENU_TARGET: OnceLock<usize> = OnceLock::new();
static STATUS_ITEM: OnceLock<usize> = OnceLock::new();
static MENU: OnceLock<usize> = OnceLock::new();
static LAST_GLOBAL_MOUSE: Mutex<Option<(f64, f64)>> = Mutex::new(None);

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct NSPoint {
    x: f64,
    y: f64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct NSSize {
    width: f64,
    height: f64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct NSRect {
    origin: NSPoint,
    size: NSSize,
}

unsafe fn ns_str(s: &str) -> *mut Object {
    let s = CFString::new(s);
    let p = s.as_CFTypeRef() as *mut Object;
    std::mem::forget(s);
    p
}

fn support_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join("Library/Application Support/KitKat")
}

#[derive(Clone)]
struct Settings {
    coat: String,
    scale: f32,
    opacity: f32,
    privacy: bool,
    sound: bool,
    click_through: bool,
    second_cat: bool,
    coat2: String,
    pair_mode: String,
    pattern: String,
    eyes: String,
    gloves: String,
    collar: String,
    blush: bool,
    whiskers: bool,
    festival: bool,
    keyboard_color: String,
    mouse_cable: bool,
    cup: bool,
    style3d: bool,
    sleep_after: f32,
    personality: String,
    night_on: bool,
}

fn settings_path() -> PathBuf {
    support_dir().join("settings.txt")
}

fn load_settings() -> Settings {
    let mut out = Settings { coat: "black".to_string(), scale: 0.9, opacity: 1.0, privacy: false, sound: false, click_through: false, second_cat: false, coat2: "tuxedo".to_string(), pair_mode: "play".to_string(),
        pattern: "solid".to_string(), eyes: "auto".to_string(), gloves: "auto".to_string(),
        collar: "red".to_string(), blush: false, whiskers: true, festival: true,
        keyboard_color: "cream".to_string(), mouse_cable: true, cup: true, style3d: false,
        sleep_after: 180.0, personality: "默认".to_string(), night_on: true };
    if let Ok(text) = fs::read_to_string(settings_path()) {
        for line in text.lines() {
            let mut it = line.splitn(2, '=');
            let key = it.next().unwrap_or("");
            let value = it.next().unwrap_or("");
            match key {
                "coat" => out.coat = value.to_string(),
                "scale" => if let Ok(v) = value.parse() { out.scale = v },
                "opacity" => if let Ok(v) = value.parse() { out.opacity = v },
                "privacy" => out.privacy = value == "1" || value.eq_ignore_ascii_case("true"),
                "sound" => out.sound = value == "1" || value.eq_ignore_ascii_case("true"),
                "click_through" => out.click_through = value == "1" || value.eq_ignore_ascii_case("true"),
                "second_cat" => out.second_cat = value == "1" || value.eq_ignore_ascii_case("true"),
                "coat2" => out.coat2 = value.to_string(),
                "pair_mode" => out.pair_mode = value.to_string(),
                "pattern" => out.pattern = value.to_string(),
                "eyes" => out.eyes = value.to_string(),
                "gloves" => out.gloves = value.to_string(),
                "collar" => out.collar = value.to_string(),
                "blush" => out.blush = value == "1",
                "whiskers" => out.whiskers = value != "0",
                "festival" => out.festival = value != "0",
                "keyboard_color" => out.keyboard_color = value.to_string(),
                "mouse_cable" => out.mouse_cable = value != "0",
                "cup" => out.cup = value != "0",
                "style3d" => out.style3d = value == "1",
                "sleep_after" => if let Ok(v)=value.parse(){out.sleep_after=v},
                "personality" => out.personality = value.to_string(),
                "night_on" => out.night_on = value != "0",
                _ => {}
            }
        }
    }
    out
}

fn save_settings(s: &Settings) {
    let _ = fs::create_dir_all(support_dir());
    let text = format!(
        "coat={}\nscale={}\nopacity={}\nprivacy={}\nsound={}\nclick_through={}\nsecond_cat={}\ncoat2={}\npair_mode={}\npattern={}\neyes={}\ngloves={}\ncollar={}\nblush={}\nwhiskers={}\nfestival={}\nkeyboard_color={}\nmouse_cable={}\ncup={}\nstyle3d={}\nsleep_after={}\npersonality={}\nnight_on={}\n",
        s.coat, s.scale, s.opacity, if s.privacy {1} else {0}, if s.sound {1} else {0},
        if s.click_through {1} else {0}, if s.second_cat {1} else {0}, s.coat2, s.pair_mode,
        s.pattern, s.eyes, s.gloves, s.collar, if s.blush {1} else {0}, if s.whiskers {1} else {0},
        if s.festival {1} else {0}, s.keyboard_color, if s.mouse_cable {1} else {0}, if s.cup {1} else {0},
        if s.style3d {1} else {0}, s.sleep_after, s.personality, if s.night_on {1} else {0}
    );
    let _ = fs::write(settings_path(), text);
}

fn position_path() -> PathBuf {
    support_dir().join("position.txt")
}

fn load_position() -> Option<(f64, f64)> {
    let text = fs::read_to_string(position_path()).ok()?;
    let mut it = text.split_whitespace();
    let x = it.next()?.parse().ok()?;
    let y = it.next()?.parse().ok()?;
    Some((x, y))
}

fn save_position(p: NSPoint) {
    let _ = fs::create_dir_all(support_dir());
    let _ = fs::write(position_path(), format!("{} {}", p.x, p.y));
}

fn trace(message: &str) {
    if std::env::var("KITKAT_DEBUG").is_err() {
        return;
    }
    let _ = fs::create_dir_all(support_dir());
    let line = format!("{:.3} {}\n", get_time() as f64, message);
    use std::io::Write;
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(support_dir().join("trace.log")) {
        let _ = f.write_all(line.as_bytes());
    }
}

unsafe fn main_window() -> *mut Object {
    let app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
    let windows: *mut Object = msg_send![app, windows];
    let count: usize = msg_send![windows, count];
    for i in 0..count {
        let win: *mut Object = msg_send![windows, objectAtIndex: i];
        let title: *mut Object = msg_send![win, title];
        if title.is_null() {
            continue;
        }
        let utf8: *const i8 = msg_send![title, UTF8String];
        let name = if utf8.is_null() { "" } else { CStr::from_ptr(utf8).to_str().unwrap_or("") };
        if name == "KitKat" {
            return win;
        }
    }
    if count > 0 {
        msg_send![windows, objectAtIndex: count - 1]
    } else {
        std::ptr::null_mut()
    }
}

unsafe fn window_origin() -> NSPoint {
    let win = main_window();
    if win.is_null() { NSPoint::default() } else { msg_send![win, frameOrigin] }
}

unsafe fn set_window_origin(p: NSPoint) {
    let win = main_window();
    if !win.is_null() {
        let _: () = msg_send![win, setFrameOrigin: p];
    }
}

unsafe fn window_frame() -> NSRect {
    let win = main_window();
    if win.is_null() { NSRect::default() } else { msg_send![win, frame] }
}

unsafe fn screen_frame() -> NSRect {
    let screen: *mut Object = msg_send![class!(NSScreen), mainScreen];
    if screen.is_null() { NSRect::default() } else { msg_send![screen, frame] }
}

unsafe fn reset_position() {
    let screen = screen_frame();
    let frame = window_frame();
    let p = NSPoint {
        x: screen.origin.x + screen.size.width - frame.size.width - 20.0,
        y: screen.origin.y + 20.0,
    };
    set_window_origin(p);
    save_position(p);
}

unsafe fn apply_saved_position() {
    if let Some((x, y)) = load_position() {
        set_window_origin(NSPoint { x, y });
    } else {
        reset_position();
    }
}

unsafe fn set_click_through(on: bool) {
    let win = main_window();
    if !win.is_null() {
        let _: () = msg_send![win, setIgnoresMouseEvents: on];
    }
}

unsafe fn window_is_key() -> bool {
    let win = main_window();
    if win.is_null() { false } else { msg_send![win, isKeyWindow] }
}

unsafe fn global_to_local(x: f64, y: f64) -> Vec2 {
    let frame = window_frame();
    let screen = screen_frame();
    let top = screen.origin.y + screen.size.height - (frame.origin.y + frame.size.height);
    vec2((x - frame.origin.x) as f32, (y - top) as f32)
}


fn send_shell(action: ShellAction) {
    if let Some(tx) = ACTION_TX.get() {
        let _ = tx.send(action);
    }
}

extern "C" fn menu_quit(_this: &Object, _cmd: Sel, _sender: *mut Object) {
    send_shell(ShellAction::Quit);
}
extern "C" fn menu_toggle_visible(_this: &Object, _cmd: Sel, _sender: *mut Object) {
    send_shell(ShellAction::ToggleVisible);
}
extern "C" fn menu_reset(_this: &Object, _cmd: Sel, _sender: *mut Object) {
    send_shell(ShellAction::ResetPosition);
}
extern "C" fn menu_pomodoro(_this: &Object, _cmd: Sel, _sender: *mut Object) {
    send_shell(ShellAction::TogglePomodoro);
}
extern "C" fn menu_stats(_this: &Object, _cmd: Sel, _sender: *mut Object) {
    send_shell(ShellAction::ShowStats);
}
extern "C" fn menu_gif(_this: &Object, _cmd: Sel, _sender: *mut Object) {
    send_shell(ShellAction::RecordGif);
}
extern "C" fn menu_privacy(_this: &Object, _cmd: Sel, _sender: *mut Object) {
    send_shell(ShellAction::OpenPrivacy);
}
extern "C" fn menu_settings(_this: &Object, _cmd: Sel, _sender: *mut Object) {
    send_shell(ShellAction::OpenSettings);
}
extern "C" fn menu_second(_this: &Object, _cmd: Sel, _sender: *mut Object) {
    send_shell(ShellAction::ToggleSecondCat);
}

unsafe fn menu_target() -> *mut Object {
    *MENU_TARGET.get_or_init(|| unsafe {
        let mut decl = ClassDecl::new("KitKatMenuTarget", class!(NSObject)).expect("menu class");
        decl.add_method(sel!(quit:), menu_quit as extern "C" fn(&Object, Sel, *mut Object));
        decl.add_method(sel!(toggleVisible:), menu_toggle_visible as extern "C" fn(&Object, Sel, *mut Object));
        decl.add_method(sel!(resetPosition:), menu_reset as extern "C" fn(&Object, Sel, *mut Object));
        decl.add_method(sel!(togglePomodoro:), menu_pomodoro as extern "C" fn(&Object, Sel, *mut Object));
        decl.add_method(sel!(showStats:), menu_stats as extern "C" fn(&Object, Sel, *mut Object));
        decl.add_method(sel!(recordGif:), menu_gif as extern "C" fn(&Object, Sel, *mut Object));
        decl.add_method(sel!(openPrivacy:), menu_privacy as extern "C" fn(&Object, Sel, *mut Object));
        decl.add_method(sel!(openSettings:), menu_settings as extern "C" fn(&Object, Sel, *mut Object));
        decl.add_method(sel!(toggleSecond:), menu_second as extern "C" fn(&Object, Sel, *mut Object));
        let cls = decl.register();
        let obj: *mut Object = msg_send![cls, new];
        obj as usize
    }) as *mut Object
}

unsafe fn menu_item(title: &str, action: Sel, target: *mut Object, enabled: bool) -> *mut Object {
    let item: *mut Object = msg_send![class!(NSMenuItem), alloc];
    let title_obj = ns_str(title);
    let key_obj = ns_str("");
    let item: *mut Object = msg_send![item, initWithTitle: title_obj action: action keyEquivalent: key_obj];
    let _: () = msg_send![item, setTarget: target];
    let _: () = msg_send![item, setEnabled: enabled];
    item
}

unsafe fn build_menu() -> *mut Object {
    let target = menu_target();
    let menu: *mut Object = msg_send![class!(NSMenu), alloc];
    let menu: *mut Object = msg_send![menu, init];
    let add = |menu: *mut Object, title: &str, action: Sel, enabled: bool| {
        let item = menu_item(title, action, target, enabled);
        let _: () = msg_send![menu, addItem: item];
    };
    add(menu, "开始/结束番茄钟", sel!(togglePomodoro:), true);
    add(menu, "第二只猫", sel!(toggleSecond:), true);
    add(menu, "养猫设置…", sel!(openSettings:), true);
    add(menu, "今日小结…", sel!(showStats:), true);
    add(menu, "拍一张动图（3 秒）", sel!(recordGif:), true);
    let sep: *mut Object = msg_send![class!(NSMenuItem), separatorItem];
    let _: () = msg_send![menu, addItem: sep];
    add(menu, "显示/隐藏", sel!(toggleVisible:), true);
    add(menu, "回到右下角", sel!(resetPosition:), true);
    let sep: *mut Object = msg_send![class!(NSMenuItem), separatorItem];
    let _: () = msg_send![menu, addItem: sep];
    add(menu, "开启「输入监控」权限…", sel!(openPrivacy:), true);
    add(menu, "退出 KitKat", sel!(quit:), true);
    menu
}

unsafe fn install_status_item() {
    let bar: *mut Object = msg_send![class!(NSStatusBar), systemStatusBar];
    let item: *mut Object = msg_send![bar, statusItemWithLength: -1.0f64];
    let button: *mut Object = msg_send![item, button];
    let _: () = msg_send![button, setTitle: ns_str("🐈‍⬛")];
    let menu = build_menu();
    let _: () = msg_send![item, setMenu: menu];
    STATUS_ITEM.set(item as usize).ok();
    MENU.set(menu as usize).ok();
    trace("status_item=installed menu_items=8");
}

unsafe fn pop_context_menu(local: Vec2) {
    let menu = match MENU.get() {
        Some(m) => *m as *mut Object,
        None => return,
    };
    let frame = window_frame();
    let point = NSPoint {
        x: frame.origin.x + local.x as f64,
        y: frame.origin.y + frame.size.height - local.y as f64,
    };
    let _: () = msg_send![menu, popUpMenuPositioningItem: std::ptr::null_mut::<Object>() atLocation: point inView: std::ptr::null_mut::<Object>()];
}

unsafe fn open_privacy_settings() {
    let workspace: *mut Object = msg_send![class!(NSWorkspace), sharedWorkspace];
    let url: *mut Object = msg_send![class!(NSURL), URLWithString: ns_str("x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent")];
    let _: () = msg_send![workspace, openURL: url];
}

fn keycode_label(code: i64) -> String {
    let s = match code {
        0 => "A", 1 => "S", 2 => "D", 3 => "F", 4 => "H", 5 => "G", 6 => "Z", 7 => "X",
        8 => "C", 9 => "V", 11 => "B", 12 => "Q", 13 => "W", 14 => "E", 15 => "R",
        16 => "Y", 17 => "T", 18 => "1", 19 => "2", 20 => "3", 21 => "4", 22 => "6",
        23 => "5", 24 => "=", 25 => "9", 26 => "7", 27 => "-", 28 => "8", 29 => "0",
        30 => "]", 31 => "O", 32 => "U", 33 => "[", 34 => "I", 35 => "P", 37 => "L",
        38 => "J", 39 => "'", 40 => "K", 41 => ";", 42 => "\\", 43 => ",", 44 => "/",
        45 => "N", 46 => "M", 47 => ".", 48 => "Tab", 49 => "Space", 50 => "`",
        51 => "Backspace", 53 => "Escape", 55 => "Super", 56 => "Shift", 57 => "CapsLock",
        58 => "Alt", 59 => "Control", 60 => "Shift", 61 => "Alt", 62 => "Control",
        122 => "F1", 120 => "F2", 99 => "F3", 118 => "F4", 96 => "F5", 97 => "F6",
        98 => "F7", 100 => "F8", 101 => "F9", 109 => "F10", 103 => "F11", 111 => "F12",
        36 => "Enter", 76 => "Enter", 65 => "Decimal", 67 => "Multiply", 75 => "Divide",
        _ => return String::new(),
    };
    s.to_string()
}

fn install_input_tap() {
    let tx = match INPUT_TX.get() {
        Some(tx) => tx.clone(),
        None => return,
    };
    let tap = CGEventTap::new(
        CGEventTapLocation::HID,
        CGEventTapPlacement::HeadInsertEventTap,
        CGEventTapOptions::ListenOnly,
        vec![
            CGEventType::KeyDown,
            CGEventType::KeyUp,
            CGEventType::MouseMoved,
            CGEventType::LeftMouseDown,
            CGEventType::LeftMouseUp,
            CGEventType::ScrollWheel,
        ],
        move |_, kind, event| {
            match kind {
                CGEventType::KeyDown | CGEventType::KeyUp => {
                    let code = event.get_integer_value_field(EventField::KEYBOARD_EVENT_KEYCODE);
                    let label = keycode_label(code);
                    if !label.is_empty() {
                        let _ = tx.send(InputEvent::Key { label, down: matches!(kind, CGEventType::KeyDown) });
                    }
                }
                CGEventType::MouseMoved | CGEventType::LeftMouseDragged => {
                    let p = event.location();
                    let (dx, dy) = {
                        let mut g = LAST_GLOBAL_MOUSE.lock().unwrap();
                        let d = match *g {
                            Some((px, py)) => (p.x - px, p.y - py),
                            None => (0.0, 0.0),
                        };
                        *g = Some((p.x, p.y));
                        d
                    };
                    let _ = tx.send(InputEvent::MouseMoved { x: p.x, y: p.y, dx, dy });
                }
                _ => {}
            }
            CallbackResult::Keep
        },
    );
    match tap {
        Ok(tap) => {
            if let Ok(source) = tap.mach_port().create_runloop_source(0) {
                CFRunLoop::get_current().add_source(&source, unsafe { kCFRunLoopCommonModes });
            }
            tap.enable();
            std::mem::forget(tap);
            trace("input_tap=installed");
        }
        Err(_) => trace("input_tap=failed"),
    }
}

/// Turns the macroquad window into the same kind of floating desk panel the original uses:
/// borderless, transparent, always above other windows, and absent from the Dock.
unsafe fn configure_desktop_window() {
    let app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
    // NSApplicationActivationPolicyAccessory: no Dock icon, no main menu.
    let _: () = msg_send![app, setActivationPolicy: 1isize];

    let windows: *mut Object = msg_send![app, windows];
    let count: usize = msg_send![windows, count];
    for i in 0..count {
        let win: *mut Object = msg_send![windows, objectAtIndex: i];
        let title: *mut Object = msg_send![win, title];
        if title.is_null() {
            continue;
        }
        let utf8: *const i8 = msg_send![title, UTF8String];
        let name = if utf8.is_null() { "" } else { CStr::from_ptr(utf8).to_str().unwrap_or("") };
        if name != "KitKat" && i + 1 != count {
            continue;
        }

        let clear: *mut Object = msg_send![class!(NSColor), clearColor];
        let _: () = msg_send![win, setStyleMask: 0usize]; // NSBorderlessWindowMask
        let _: () = msg_send![win, setOpaque: false];
        let _: () = msg_send![win, setBackgroundColor: clear];
        let _: () = msg_send![win, setHasShadow: false];
        let _: () = msg_send![win, setLevel: 3isize];     // NSFloatingWindowLevel
        let _: () = msg_send![win, setIgnoresMouseEvents: false];
        // Join all spaces and stay stationary, like a desktop companion.
        let _: () = msg_send![win, setCollectionBehavior: 17usize];
        let _: () = msg_send![win, makeKeyAndOrderFront: std::ptr::null_mut::<Object>()];
        return;
    }
}

unsafe fn set_window_hidden(hidden: bool) {
    let app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
    let windows: *mut Object = msg_send![app, windows];
    let count: usize = msg_send![windows, count];
    for i in 0..count {
        let win: *mut Object = msg_send![windows, objectAtIndex: i];
        let title: *mut Object = msg_send![win, title];
        if title.is_null() {
            continue;
        }
        let utf8: *const i8 = msg_send![title, UTF8String];
        let name = if utf8.is_null() { "" } else { CStr::from_ptr(utf8).to_str().unwrap_or("") };
        if name == "KitKat" || i + 1 == count {
            let _: () = msg_send![win, setHidden: hidden];
            return;
        }
    }
}

fn coat_frame_count(coat: &str) -> usize {
    match coat {
        "black" => 182,
        "grey" => 32,
        "siamese" => 36,
        "white" => 23,
        "calico" => 24,
        "ragdoll" => 24,
        "devon" => 24,
        "silver" => 24,
        "lihua" => 23,
        _ => 20,
    }
}

fn pictures_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join("Pictures/KitKat")
}

fn stamp() -> String {
    Local::now().format("%Y%m%d-%H%M%S").to_string()
}

fn downsample_rgba(img: &Image) -> (Vec<u8>, u16, u16) {
    let w = img.width / 4;
    let h = img.height / 4;
    let mut out = Vec::with_capacity(w as usize * h as usize * 4);
    for y in 0..h as usize {
        for x in 0..w as usize {
            let i = ((y * 4) * img.width as usize + x * 4) * 4;
            out.extend_from_slice(&img.bytes[i..i + 4]);
        }
    }
    (out, w, h)
}

fn save_gif(frames: &[Vec<u8>], w: u16, h: u16) {
    trace(&format!("gif_encode frames={} size={}x{}", frames.len(), w, h));
    if frames.is_empty() { return; }
    let dir = pictures_dir();
    let _ = fs::create_dir_all(&dir);
    let path = dir.join(format!("KitKat-{}.gif", stamp()));
    if let Ok(file) = fs::File::create(&path) {
        if let Ok(mut encoder) = GifEncoder::new(BufWriter::new(file), w, h, &[]) {
            if let Err(e) = encoder.set_repeat(Repeat::Infinite) { trace(&format!("gif_repeat_err={:?}", e)); }
            for frame in frames {
                let mut data = frame.clone();
                let f = GifFrame::from_rgba_speed(w, h, &mut data, 1);
                if let Err(e) = encoder.write_frame(&f) {
                    trace(&format!("gif_frame_err={:?}", e));
                    break;
                }
            }
            if let Ok(writer) = encoder.into_inner() {
                if let Ok(mut file) = writer.into_inner() {
                    let _ = file.flush();
                }
            }
        }
    }
    trace(&format!("gif_saved={}", path.display()));
}

fn play_sound(name: &str) {
    let _ = std::process::Command::new("afplay")
        .arg(format!("/System/Library/Sounds/{}.aiff", name))
        .spawn();
}

fn asset_path(rel: &str) -> String {
    let exe = std::env::current_exe().unwrap_or_default();
    let macos = exe.parent().map(|p| p.file_name().map(|n| n == "MacOS").unwrap_or(false)).unwrap_or(false);
    if macos {
        if let Some(contents) = exe.parent().and_then(|p| p.parent()) {
            return contents.join("Resources/assets").join(rel).to_string_lossy().to_string();
        }
    }
    PathBuf::from("assets").join(rel).to_string_lossy().to_string()
}

fn window_conf() -> Conf {
    Conf {
        window_title: "KitKat".to_owned(),
        window_width: 800,
        window_height: 600,
        window_resizable: false,
        ..Default::default()
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

fn key_label(code: KeyCode) -> String {
    format!("{:?}", code).strip_prefix("Key").unwrap_or("").to_string()
}

fn epoch() -> f32 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f32()).unwrap_or(0.0)
}

fn memory_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home)
        .join("Library/Application Support/KitKat/memory.txt")
}

#[derive(Default, Clone)]
struct Memory {
    keys: f32,
    pets: f32,
    pet_sec: f32,
    nap_sec: f32,
    pushes: f32,
    breaks: f32,
    focus: f32,
    blinks: f32,
    bond: f32,
    last_seen: f32,
}

fn load_memory() -> Memory {
    let mut m = Memory { last_seen: epoch(), ..Default::default() };
    if let Ok(text) = fs::read_to_string(memory_path()) {
        let nums: Vec<f32> = text.split_whitespace().filter_map(|s| s.parse().ok()).collect();
        if nums.len() >= 10 {
            m.keys = nums[0]; m.pets = nums[1]; m.pet_sec = nums[2]; m.nap_sec = nums[3];
            m.pushes = nums[4]; m.breaks = nums[5]; m.focus = nums[6]; m.blinks = nums[7];
            m.bond = nums[8]; m.last_seen = nums[9];
        }
    }
    m
}

fn save_memory(m: &Memory) {
    if let Some(parent) = memory_path().parent() {
        let _ = fs::create_dir_all(parent);
    }
    let text = format!(
        "{:.0} {:.0} {:.0} {:.0} {:.0} {:.0} {:.0} {:.0} {:.0} {:.0}",
        m.keys, m.pets, m.pet_sec, m.nap_sec, m.pushes, m.breaks, m.focus, m.blinks, m.bond, m.last_seen
    );
    let _ = fs::write(memory_path(), text);
}

#[derive(Clone, Copy, PartialEq)]
enum ActKind { Tilt, Ear, SlowBlink, Look, Tail, Groom }

#[derive(Clone, Copy, PartialEq)]
enum SceneKind { Push, Nudge, Stretch }

#[derive(Clone, Copy)]
struct Act { t0: f32, dur: f32 }

#[derive(Clone, Copy)]
struct Scene { kind: SceneKind, t0: f32, dur: f32, caught: bool }

struct Fx {
    kind: String,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    born: f32,
    life: f32,
    size: f32,
}

struct Cat {
    mem: Memory,
    last_input: f32,
    last_mouse: f32,
    last_user_key: f32,
    work_start: f32,
    strokes: Vec<f32>,
    backs: Vec<f32>,
    annoy: f32,
    cross: bool,
    cross_since: f32,
    last_poke: f32,
    asleep: bool,
    sleep: f32,
    sleep_pose: u8,
    lie: f32,
    lying: bool,
    nag: bool,
    nag_since: f32,
    nag_said: f32,
    curious_until: f32,
    curious: f32,
    petting: bool,
    pet_start: f32,
    purr: f32,
    last_pet_down: f32,
    blink_ask: f32,
    yawn_until: f32,
    stretch_until: f32,
    act: Option<Act>,
    next_act: f32,
    scene: Option<Scene>,
    next_push: f32,
    clip: bool,
    clip_t: f32,
    pomodoro: Option<(bool, f32)>,
    bubble: Option<(String, f32)>,
    fx: Vec<Fx>,
    flashes: HashMap<String, f32>,
    last_key: String,
    cup_x: f32,
    cup_v: f32,
    cup_tilt: f32,
    sulk_until: f32,
    sulk_pet: f32,
    greet_pending: bool,
    last_wall_input: f32,
    night_said: f32,
    next_night_yawn: f32,
    sleep_after: f32,
    last_save: f32,
    next_z: f32,
}

impl Cat {
    fn new() -> Self {
        let mem = load_memory();
        let t = get_time() as f32;
        let away = epoch() - mem.last_seen;
        Self {
            last_input: t, last_mouse: t - 10.0, last_user_key: t, work_start: t,
            strokes: vec![], backs: vec![], annoy: 0.0, cross: false, cross_since: t, last_poke: t,
            asleep: false, sleep: 0.0, sleep_pose: 0, lie: 0.0, lying: false,
            nag: false, nag_since: t, nag_said: t, curious_until: t - 10.0, curious: 0.0,
            petting: false, pet_start: t - 10.0, purr: 0.0, last_pet_down: t - 10.0, blink_ask: -1.0,
            yawn_until: t - 10.0, stretch_until: t - 10.0, act: None, next_act: t + 5.0,
            scene: None, next_push: t + 25.0, clip: false, clip_t: t - 10.0,
            pomodoro: None, bubble: None, fx: vec![], flashes: HashMap::new(), last_key: "-".to_string(),
            cup_x: 175.0, cup_v: 0.0, cup_tilt: 0.0,
            sulk_until: if away > 172800.0 { t + 40.0 } else { t - 1.0 }, sulk_pet: 0.0,
            greet_pending: away > 3.0 * 3600.0 && away <= 172800.0,
            last_wall_input: epoch(), night_said: t - 1800.0, next_night_yawn: t + 60.0,
            sleep_after: 20.0, last_save: t, next_z: t + 2.0, mem,
        }
    }

    fn say(&mut self, text: &str, dur: f32, t: f32) {
        self.bubble = Some((text.to_string(), t + dur));
    }

    fn poke(&mut self, amount: f32, t: f32) {
        self.annoy = (self.annoy + amount).clamp(0.0, 1.0);
        self.last_poke = t;
    }

    fn fx(&mut self, kind: &str, x: f32, y: f32, t: f32, life: f32, size: f32, vx: f32, vy: f32) {
        self.fx.push(Fx { kind: kind.to_string(), x, y, vx, vy, born: t, life, size });
    }

    fn note_input(&mut self, t: f32) {
        let wall = epoch();
        if wall - self.last_wall_input > 3.0 * 3600.0 {
            self.greet_pending = true;
        }
        self.last_wall_input = wall;
        self.last_input = t;
        if self.work_start < t - 180.0 {
            self.work_start = t;
            self.mem.breaks += 1.0;
        }
    }

    fn on_key_label(&mut self, label: String, t: f32, mods: bool) {
        if label.is_empty() {
            return;
        }
        self.last_key = label.clone();
        let strike_label = if label.starts_with('F') && label.len() > 1 && label[1..].parse::<u8>().is_ok() {
            format!("{}", label[1..].parse::<u8>().unwrap() % 10)
        } else {
            label.clone()
        };
        self.mem.keys += 1.0;
        self.strokes.push(t);
        self.last_user_key = t;
        self.note_input(t);
        self.flashes.insert(strike_label, 1.0);

        if self.nag || (self.asleep && self.lie > 0.6) {
            self.say("不让你打字", 1.5, t);
            return;
        }

        match label.as_str() {
            "Space" => {
                self.flashes.insert("Space".to_string(), 1.0);
            }
            "Backspace" => {
                self.backs.push(t);
                while !self.backs.is_empty() && t - self.backs[0] > 1.6 { self.backs.remove(0); }
                if self.backs.len() >= 5 {
                    self.backs.clear();
                    self.act = Some(Act { t0: t, dur: 1.4 });
                    self.fx("sweat", 470.0, 140.0, t, 1.4, 18.0, 4.0, -18.0);
                }
            }
            "Enter" => {
                self.fx("bang", 400.0, 480.0, t, 0.35, 30.0, 0.0, -10.0);
            }
            "S" if mods => {
                self.act = Some(Act { t0: t + 0.05, dur: 0.7 });
                self.fx("check", 345.0, 160.0, t, 0.9, 20.0, 0.0, -16.0);
            }
            "C" if mods => {
                self.clip = true;
                self.clip_t = t;
                self.fx("card", 400.0, 500.0, t, 8.0, 26.0, 0.0, 0.0);
            }
            "V" if mods && self.clip => {
                self.clip = false;
                self.fx("card", 400.0, 500.0, t, 0.6, 26.0, 0.0, 30.0);
            }
            _ => {}
        }

        let recent = self.strokes.iter().filter(|s| t - **s < 0.15).count();
        if recent >= 4 {
            self.poke(0.3, t);
        }
    }

    fn on_key(&mut self, code: KeyCode, t: f32, mods: bool) {
        let label = key_label(code);
        self.on_key_label(label, t, mods);
    }

    fn update(&mut self, t: f32, dt: f32, mouse: Vec2, mouse_speed: f32, petting: bool, _mods: bool) {
        while !self.strokes.is_empty() && t - self.strokes[0] > 2.0 { self.strokes.remove(0); }
        while !self.backs.is_empty() && t - self.backs[0] > 1.6 { self.backs.remove(0); }
        for v in self.flashes.values_mut() { *v = (*v - dt * 2.6).max(0.0); }

        // Pointer and attention
        if mouse_speed > 900.0 {
            self.curious_until = t + 2.0;
            self.last_mouse = t;
            self.note_input(t);
        }
        self.curious = lerp(self.curious, if t < self.curious_until { 1.0 } else { 0.0 }, 1.0 - (-8.0 * dt).exp());

        // Petting / purring / slow blink back
        let fresh_press = petting && !self.petting;
        self.petting = petting;
        if petting {
            self.mem.pet_sec += dt;
            self.mem.bond += dt / 10.0;
            if self.pet_start < t - 10.0 { self.pet_start = t; }
            if fresh_press {
                self.mem.pets += 1.0;
                self.note_input(t);
                if t - self.last_pet_down < 0.45 { self.blink_ask = t + 1.0; }
                self.last_pet_down = t;
                if self.nag { self.nag = false; self.mem.breaks += 1.0; }
                if t < self.sulk_until { self.sulk_pet += dt; }
                self.asleep = false;
            }
        } else {
            self.pet_start = t - 10.0;
        }
        if t < self.sulk_until && self.sulk_pet > 3.0 {
            self.sulk_until = t - 1.0;
            self.say("好吧，原谅你了", 2.4, t);
        }
        if self.blink_ask > 0.0 && t >= self.blink_ask {
            self.blink_ask = -1.0;
            self.act = Some(Act { t0: t, dur: 1.8 });
            self.mem.blinks += 1.0;
            self.mem.bond += 2.0;
        }
        let purring = petting && t - self.pet_start > 1.5;
        self.purr = lerp(self.purr, if purring { 1.0 } else { 0.0 }, 1.0 - (-5.0 * dt).exp());

        // Irritation
        if petting && self.purr < 0.2 && t - self.pet_start > 4.0 { self.poke(0.3 * dt, t); }
        if t - self.last_poke > 2.0 { self.annoy = (self.annoy - 0.10 * dt).max(0.0); }
        if !self.cross && self.annoy >= 0.6 {
            self.cross = true;
            self.cross_since = t;
            self.act = None;
        }
        if self.cross && self.annoy < 0.25 && t - self.cross_since > 3.0 { self.cross = false; }
        if self.asleep { self.cross = false; }

        // Sleep and lying on the keyboard
        let idle = t - self.last_input;
        if !self.asleep && !petting && !self.nag && idle > self.sleep_after {
            self.asleep = true;
            self.sleep_pose = ((t * 13.0) as u64 % 3) as u8;
        }
        if self.asleep && idle > 200.0 { self.sleep_pose = 3; }
        self.mem.nap_sec += if self.asleep { dt } else { 0.0 };
        self.sleep = lerp(self.sleep, if self.asleep { 1.0 } else { 0.0 }, 1.0 - (-if self.asleep { 1.2 } else { 6.0 } * dt).exp());
        self.lying = self.nag || (self.asleep && self.sleep_pose == 3);
        self.lie = lerp(self.lie, if self.lying { 1.0 } else { 0.0 }, 1.0 - (-if self.lying { 1.2 } else { 2.0 } * dt).exp());

        // Break reminder
        if !self.nag && self.pomodoro.is_none() && !self.asleep && t - self.work_start > 3000.0 && t - self.last_user_key < 10.0 {
            self.nag = true;
            self.nag_since = t;
            self.nag_said = t;
            self.say("起来活动一下吧", 4.0, t);
        }
        if self.nag {
            if t - self.nag_said > 40.0 && t - self.last_user_key < 5.0 {
                self.nag_said = t;
                self.say("休息一下嘛", 3.0, t);
            }
            if idle > 45.0 {
                self.nag = false;
                self.mem.breaks += 1.0;
            } else if t - self.nag_since > 180.0 {
                self.nag = false;
            }
        }

        // Pomodoro
        if let Some((focus, until)) = self.pomodoro {
            if t >= until {
                if focus {
                    self.mem.focus += 1.0;
                    self.pomodoro = Some((false, t + 300.0));
                    self.say("专注完成，休息一下", 4.0, t);
                    self.scene = Some(Scene { kind: SceneKind::Stretch, t0: t, dur: 2.6, caught: false });
                } else {
                    self.pomodoro = Some((true, t + 1500.0));
                    self.say("继续专注吧", 3.0, t);
                }
            }
        }

        // Greeting after a long absence, and late-night reminders.
        if self.greet_pending && t < self.sulk_until {
            self.greet_pending = false;
            let hour = Local::now().format("%H").to_string().parse::<u32>().unwrap_or(12);
            self.say(if hour < 11 { "早呀" } else { "回来啦" }, 2.4, t);
            self.fx("heart", 520.0, 130.0, t, 1.3, 18.0, 2.0, -12.0);
        }
        let hour = Local::now().hour() as f32 + Local::now().minute() as f32 / 60.0;
        let night = (hour >= 23.5 || hour < 6.0) && epoch() - self.last_wall_input < 60.0 && !self.asleep;
        if night && t > self.next_night_yawn {
            self.next_night_yawn = t + 70.0;
            self.yawn_until = t + 0.01;
        }
        if night && t - self.night_said > 1800.0 {
            self.night_said = t;
            self.say("该睡觉啦", 3.0, t);
        }

        // Yawn and stretch
        if t > self.yawn_until && self.yawn_until > t - 1.0 {
            self.yawn_until = t - 10.0;
            self.stretch_until = t + 7.0;
        }
        if t < self.stretch_until && self.scene.is_none() && idle > 1.2 && !self.asleep && !self.lying {
            self.stretch_until = t - 10.0;
            self.scene = Some(Scene { kind: SceneKind::Stretch, t0: t, dur: 2.6, caught: false });
        }

        // Scenes
        if let Some(mut sc) = self.scene.clone() {
            let u = (t - sc.t0) / sc.dur;
            match sc.kind {
                SceneKind::Push => {
                    if u < 0.45 { self.cup_v = 0.0; }
                    else if u < 0.62 { self.cup_v = 18.0; }
                    else if u < 0.78 && mouse.distance(vec2(175.0, 360.0)) < 80.0 { sc.caught = true; self.cup_v = 0.0; self.cup_tilt = 0.0; }
                    else if u < 0.8 && !sc.caught && self.cup_v < 1.0 {
                        self.cup_v = 140.0;
                        self.mem.pushes += 1.0;
                    }
                    if sc.caught && u > 0.85 { self.say("被发现了", 1.4, t); }
                }
                SceneKind::Nudge => {
                    self.flashes.insert("Space".to_string(), 1.0);
                    if u > 0.9 { self.say("陪我玩会儿嘛", 2.5, t); }
                }
                SceneKind::Stretch => {}
            }
            self.cup_x += self.cup_v * dt;
            if self.cup_x > 280.0 { self.cup_x = 175.0; self.cup_v = 0.0; self.cup_tilt = 0.0; }
            if u >= 1.0 { self.scene = None; } else { self.scene = Some(sc); }
        }

        // Idle fidgets
        if let Some(a) = self.act {
            if t > a.t0 + a.dur { self.act = None; }
        }
        if self.act.is_none() && self.scene.is_none() && t > self.next_act && idle > 2.5 && !self.asleep && !petting && !self.cross && self.curious < 0.5 && !self.nag && t >= self.sulk_until {
            let kinds = [ActKind::Tilt, ActKind::Ear, ActKind::SlowBlink, ActKind::Look, ActKind::Tail, ActKind::Groom];
            let k = kinds[((t * 7.0) as usize) % kinds.len()];
            let dur = match k { ActKind::Groom => 2.6, ActKind::SlowBlink => 1.4, _ => 1.8 };
            self.act = Some(Act { t0: t, dur });
            self.next_act = t + 4.0 + ((t * 3.0) as f32 % 5.0);
        }

        // Needy nudge after long mouse-only use
        if self.scene.is_none() && t - self.last_mouse < 5.0 && t - self.last_user_key > 180.0 && t > self.next_push {
            self.next_push = t + 180.0;
            self.scene = Some(Scene { kind: SceneKind::Nudge, t0: t, dur: 2.2, caught: false });
        }
        // Cup push once in a while
        if self.scene.is_none() && t > self.next_push && idle > 20.0 && (t as u64) % 4 == 0 {
            self.next_push = t + 60.0;
            self.scene = Some(Scene { kind: SceneKind::Push, t0: t, dur: 4.0, caught: false });
        }

        // Effects
        self.fx.retain(|f| t - f.born < f.life);
        for f in &mut self.fx { f.x += f.vx * dt; f.y += f.vy * dt; }
        if let Some((_, until)) = self.bubble {
            if t > until { self.bubble = None; }
        }
        if t - self.last_save > 60.0 {
            self.mem.last_seen = epoch();
            save_memory(&self.mem);
            self.last_save = t;
        }
    }

    fn test(&mut self, n: u8, t: f32) {
        match n {
            1 => self.poke(1.0, t),
            2 => { self.asleep = true; self.sleep_pose = 3; self.last_input = t - 1000.0; }
            3 => self.scene = Some(Scene { kind: SceneKind::Push, t0: t, dur: 4.0, caught: false }),
            4 => { self.nag = true; self.nag_since = t; self.say("该休息一下啦", 4.0, t); }
            5 => self.yawn_until = t + 0.01,
            6 => self.scene = Some(Scene { kind: SceneKind::Nudge, t0: t, dur: 2.2, caught: false }),
            7 => { self.pet_start = t - 10.0; self.petting = true; }
            8 => {
                self.pomodoro = if self.pomodoro.is_some() { None } else { Some((true, t + 1500.0)) };
            }
            _ => {}
        }
    }
}

fn ellipse(cx: f32, cy: f32, rx: f32, ry: f32, color: Color) {
    let n = 48;
    let c = vec2(cx, cy);
    for i in 0..n {
        let a0 = i as f32 / n as f32 * std::f32::consts::TAU;
        let a1 = (i + 1) as f32 / n as f32 * std::f32::consts::TAU;
        draw_triangle(c, vec2(cx + a0.cos() * rx, cy + a0.sin() * ry), vec2(cx + a1.cos() * rx, cy + a1.sin() * ry), color);
    }
}

fn round_rect(x: f32, y: f32, w: f32, h: f32, r: f32, color: Color) {
    draw_rectangle(x + r, y, w - 2.0 * r, h, color);
    draw_rectangle(x, y + r, w, h - 2.0 * r, color);
    draw_circle(x + r, y + r, r, color);
    draw_circle(x + w - r, y + r, r, color);
    draw_circle(x + r, y + h - r, r, color);
    draw_circle(x + w - r, y + h - r, r, color);
}

fn thick_line(a: Vec2, b: Vec2, w: f32, color: Color) {
    draw_line(a.x, a.y, b.x, b.y, w, color);
    draw_circle(a.x, a.y, w * 0.5, color);
    draw_circle(b.x, b.y, w * 0.5, color);
}

fn label(text: &str, x: f32, y: f32, size: f32, color: Color, font: &Font) {
    draw_text_ex(text, x, y, TextParams { font: Some(font), font_size: size as u16, color, ..Default::default() });
}

fn draw_fx(fx: &Fx, t: f32, font: &Font) {
    let u = (t - fx.born) / fx.life;
    let a = (1.0 - u).clamp(0.0, 1.0);
    let col = Color::from_rgba(255, 255, 255, (a * 255.0) as u8);
    match fx.kind.as_str() {
        "heart" => {
            draw_circle(fx.x - fx.size * 0.35, fx.y, fx.size * 0.55, Color::from_rgba(242, 120, 143, (a * 255.0) as u8));
            draw_circle(fx.x + fx.size * 0.35, fx.y, fx.size * 0.55, Color::from_rgba(242, 120, 143, (a * 255.0) as u8));
            draw_triangle(vec2(fx.x - fx.size, fx.y + fx.size * 0.35), vec2(fx.x + fx.size, fx.y + fx.size * 0.35), vec2(fx.x, fx.y + fx.size), Color::from_rgba(242, 120, 143, (a * 255.0) as u8));
        }
        "sweat" => ellipse(fx.x, fx.y, fx.size * 0.6, fx.size, Color::from_rgba(143, 208, 242, (a * 255.0) as u8)),
        "check" => {
            ellipse(fx.x, fx.y, fx.size, fx.size, Color::from_rgba(140, 198, 90, (a * 255.0) as u8));
            thick_line(vec2(fx.x - 8.0, fx.y), vec2(fx.x - 2.0, fx.y + 8.0), 4.0, col);
            thick_line(vec2(fx.x - 2.0, fx.y + 8.0), vec2(fx.x + 10.0, fx.y - 8.0), 4.0, col);
        }
        "card" => {
            round_rect(fx.x - fx.size, fx.y - fx.size * 1.3, fx.size * 2.0, fx.size * 2.6, 6.0, Color::from_rgba(251, 250, 243, (a * 255.0) as u8));
            label("C", fx.x - 6.0, fx.y + 7.0, 18.0, INK, &font);
        }
        "bang" => {
            for i in 0..10 {
                let ang = i as f32 / 10.0 * std::f32::consts::TAU;
                let r0 = fx.size * 0.5;
                let r1 = fx.size * (1.0 + a * 0.4);
                thick_line(vec2(fx.x + ang.cos() * r0, fx.y + ang.sin() * r0), vec2(fx.x + ang.cos() * r1, fx.y + ang.sin() * r1), 4.0, GOLD);
            }
        }
        _ => ellipse(fx.x, fx.y, fx.size, fx.size, col),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Panel { Settings, Stats }

fn cycle_str(options: &[&str], current: &str, dir: i32) -> String {
    let idx = options.iter().position(|v| *v == current).unwrap_or(0) as i32;
    options[((idx + dir).rem_euclid(options.len() as i32)) as usize].to_string()
}

fn settings_rows(page: usize, s: &Settings) -> Vec<(String, String)> {
    match page {
        0 => vec![
            ("毛色".into(), s.coat.clone()),
            ("花纹".into(), s.pattern.clone()),
            ("眼睛".into(), s.eyes.clone()),
            ("手套".into(), s.gloves.clone()),
            ("项圈".into(), s.collar.clone()),
            ("腮红".into(), s.blush.to_string()),
            ("胡须".into(), s.whiskers.to_string()),
            ("节日装扮".into(), s.festival.to_string()),
        ],
        1 => vec![
            ("键盘颜色".into(), s.keyboard_color.clone()),
            ("鼠标线".into(), s.mouse_cable.to_string()),
            ("杯子".into(), s.cup.to_string()),
            ("透明度".into(), s.opacity.to_string()),
            ("大小".into(), s.scale.to_string()),
            ("立体效果".into(), s.style3d.to_string()),
            ("鼠标穿透".into(), s.click_through.to_string()),
            ("隐私模式".into(), s.privacy.to_string()),
        ],
        2 => vec![
            ("多久睡着".into(), format!("{}s", s.sleep_after as u64)),
            ("声音".into(), s.sound.to_string()),
            ("第二只猫".into(), s.second_cat.to_string()),
            ("相处".into(), s.pair_mode.clone()),
            ("第二只毛色".into(), s.coat2.clone()),
            ("性格".into(), s.personality.clone()),
            ("深夜催睡".into(), s.night_on.to_string()),
            ("关闭".into(), String::new()),
        ],
        _ => vec![
            ("休息提醒".into(), "50min".into()),
            ("深夜时间".into(), "23:30".into()),
            ("番茄专注".into(), "25min".into()),
            ("番茄休息".into(), "5min".into()),
            ("返回外观".into(), String::new()),
        ],
    }
}

fn apply_settings_option(s: &mut Settings, page: usize, index: usize, dir: i32, panel: &mut Option<Panel>) {
    match page {
        0 => match index {
            0 => s.coat = cycle_str(&["black","tuxedo","orange","grey","white","calico","siamese","ragdoll","devon","silver","lihua"], &s.coat, dir),
            1 => s.pattern = cycle_str(&["solid","tabby"], &s.pattern, dir),
            2 => s.eyes = cycle_str(&["auto","gold","green","blue","amber","odd"], &s.eyes, dir),
            3 => s.gloves = cycle_str(&["auto","white","black","pink"], &s.gloves, dir),
            4 => s.collar = cycle_str(&["none","red","blue","pink","green"], &s.collar, dir),
            5 => s.blush = !s.blush,
            6 => s.whiskers = !s.whiskers,
            7 => s.festival = !s.festival,
            _ => {}
        },
        1 => match index {
            0 => s.keyboard_color = cycle_str(&["cream","dark","pink","mint"], &s.keyboard_color, dir),
            1 => s.mouse_cable = !s.mouse_cable,
            2 => s.cup = !s.cup,
            3 => {
                let steps=[1.0,0.85,0.7,0.55];
                let i=steps.iter().position(|v|(*v-s.opacity).abs()<0.01).unwrap_or(0) as i32;
                s.opacity=steps[((i+dir).rem_euclid(steps.len() as i32)) as usize];
            }
            4 => {
                let steps=[0.5,0.7,0.9,1.1,1.35];
                let i=steps.iter().position(|v|(*v-s.scale).abs()<0.01).unwrap_or(2) as i32;
                s.scale=steps[((i+dir).rem_euclid(steps.len() as i32)) as usize];
            }
            5 => s.style3d = !s.style3d,
            6 => {
                s.click_through = !s.click_through;
                unsafe { set_click_through(s.click_through); }
            }
            7 => s.privacy = !s.privacy,
            _ => {}
        },
        2 => match index {
            0 => {
                let steps=[30.0,60.0,180.0,600.0,0.0];
                let i=steps.iter().position(|v|(*v-s.sleep_after).abs()<1.0).unwrap_or(2) as i32;
                s.sleep_after=steps[((i+dir).rem_euclid(steps.len() as i32)) as usize];
            }
            1 => s.sound = !s.sound,
            2 => s.second_cat = !s.second_cat,
            3 => s.pair_mode = if s.pair_mode == "play" { "split".to_string() } else { "play".to_string() },
            4 => s.coat2 = cycle_str(&["black","tuxedo","orange","grey","white","calico","siamese","ragdoll","devon","silver","lihua"], &s.coat2, dir),
            5 => s.personality = cycle_str(&["默认","高冷","粘人","暴躁","胆小"], &s.personality, dir),
            6 => s.night_on = !s.night_on,
            7 => *panel = None,
            _ => {}
        },
        _ => match index {
            4 => *panel = Some(Panel::Settings),
            _ => {}
        },
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let font = load_ttf_font("/System/Library/Fonts/Supplemental/Arial Unicode.ttf")
        .await
        .expect("font");
    let mut sheets: HashMap<String, Texture2D> = HashMap::new();
    sheets.insert("black".to_string(), load_texture(&asset_path("cat-sprites.png")).await.expect("black sprites"));
    for name in ["tuxedo", "orange", "grey", "white", "calico", "siamese", "ragdoll", "devon", "silver", "lihua"] {
        let tex = load_texture(&asset_path(&format!("coats/{}.png", name))).await.unwrap_or_else(|_| sheets["black"].clone());
        sheets.insert(name.to_string(), tex);
    }
    let mut settings = load_settings();
    let coats = ["black", "tuxedo", "orange", "grey", "white", "calico", "siamese", "ragdoll", "devon", "silver", "lihua"];
    let mut cat = Cat::new();
    let (action_tx, action_rx) = mpsc::channel();
    ACTION_TX.set(action_tx).expect("action channel");
    let (input_tx, input_rx) = mpsc::channel();
    INPUT_TX.set(input_tx).expect("input channel");
    let mut prev_mouse = vec2(400.0, 200.0);
    let mut prev_tests: Vec<KeyCode> = vec![];
    let mut configured = false;
    let mut hidden = false;
    let shot_path = std::env::var("KITKAT_SHOT").ok();
    let mut saved_shot = false;
    let mut dragging = false;
    let mut recording: Option<(f32, Vec<Vec<u8>>, f32)> = None;
    let mut panel: Option<Panel> = match std::env::var("KITKAT_PANEL").as_deref() {
        Ok("settings") => Some(Panel::Settings),
        Ok("stats") => Some(Panel::Stats),
        _ => None,
    };
    let mut settings_index = 0usize;
    let mut settings_page = 0usize;
    let mut next_friend = 8.0f32;
    let auto_gif = std::env::var("KITKAT_GIF").is_ok();
    let mut auto_gif_started = false;
    let mut gif_size = (0u16, 0u16);
    let mut purr_played = false;
    let mut typing_key_cooldown = 0.0f32;
    let mut drag_start = Vec2::ZERO;
    let mut drag_origin = NSPoint::default();

    loop {
        let dt = get_frame_time().min(0.05);
        if !configured {
            unsafe {
                configure_desktop_window();
                apply_saved_position();
                install_status_item();
                install_input_tap();
            }
            configured = true;
        }
        let t = get_time() as f32;
        let local_mouse = vec2(mouse_position().0, mouse_position().1);
        let mut mouse_speed = (local_mouse - prev_mouse).length() / dt.max(0.001);
        prev_mouse = local_mouse;
        let mut mouse = local_mouse;

        let mods = is_key_down(KeyCode::LeftControl)
            || is_key_down(KeyCode::RightControl)
            || is_key_down(KeyCode::LeftSuper)
            || is_key_down(KeyCode::RightSuper);
        let keys = get_keys_down();

        if auto_gif && !auto_gif_started && t > 1.0 {
            recording = Some((t, Vec::new(), 0.0));
            auto_gif_started = true;
            trace("auto_gif=start");
        }

        while let Ok(action) = action_rx.try_recv() {
            match action {
                ShellAction::Quit => std::process::exit(0),
                ShellAction::ToggleVisible => {
                    hidden = !hidden;
                    unsafe { set_window_hidden(hidden); }
                    trace("menu=toggle_visible");
                }
                ShellAction::ResetPosition => {
                    unsafe { reset_position(); }
                    trace("menu=reset_position");
                }
                ShellAction::TogglePomodoro => {
                    cat.pomodoro = if cat.pomodoro.is_some() { None } else { Some((true, t + 1500.0)) };
                    cat.say(if cat.pomodoro.is_some() { "开始专注" } else { "结束番茄钟" }, 2.0, t);
                    trace("menu=pomodoro");
                }
                ShellAction::ShowStats => {
                    panel = Some(Panel::Stats);
                    trace("menu=stats");
                }
                ShellAction::OpenSettings => {
                    panel = Some(Panel::Settings);
                    trace("menu=settings");
                }
                ShellAction::ToggleSecondCat => {
                    settings.second_cat = !settings.second_cat;
                    save_settings(&settings);
                    cat.say(if settings.second_cat { "第二只猫来了" } else { "第二只猫走了" }, 2.0, t);
                    trace(&format!("second_cat={}", settings.second_cat));
                }
                ShellAction::RecordGif => {
                    recording = Some((t, Vec::new(), 0.0));
                    cat.say("咔嚓！", 1.5, t);
                    trace("menu=gif_start");
                }
                ShellAction::OpenPrivacy => unsafe { open_privacy_settings(); },
            }
        }

        while let Ok(input) = input_rx.try_recv() {
            match input {
                InputEvent::Key { label, down } => {
                    if !unsafe { window_is_key() } {
                        trace(&format!("global_key={} down={}", label, down));
                        cat.on_key_label(label, t, mods);
                    }
                }
                InputEvent::MouseMoved { x, y, dx, dy } => {
                    let speed = (dx * dx + dy * dy).sqrt() as f32 / 0.016;
                    mouse_speed = mouse_speed.max(speed);
                    mouse = unsafe { global_to_local(x, y) };
                }
            }
        }

        if (mods && keys.contains(&KeyCode::Q)) || keys.contains(&KeyCode::Escape) {
            std::process::exit(0);
        }
        if mods && (keys.contains(&KeyCode::H) || keys.contains(&KeyCode::W)) {
            hidden = true;
            unsafe { set_window_hidden(true); }
        }
        if keys.contains(&KeyCode::F9) {
            hidden = !hidden;
            unsafe { set_window_hidden(hidden); }
        }
        if mods && keys.contains(&KeyCode::P) {
            settings.privacy = !settings.privacy;
            save_settings(&settings);
            cat.say(if settings.privacy { "隐私模式" } else { "显示键名" }, 1.5, t);
            trace(&format!("privacy={}", settings.privacy));
        }
        if mods && keys.contains(&KeyCode::I) {
            panel = Some(Panel::Stats);
            trace("hotkey=stats");
        }
        if mods && keys.contains(&KeyCode::Comma) {
            panel = Some(Panel::Settings);
            trace("hotkey=settings");
        }
        if mods && keys.contains(&KeyCode::G) {
            recording = Some((t, Vec::new(), 0.0));
            cat.say("咔嚓！", 1.5, t);
            trace("hotkey=gif_start");
        }
        if mods && keys.contains(&KeyCode::B) {
            settings.sound = !settings.sound;
            save_settings(&settings);
            cat.say(if settings.sound { "声音开" } else { "声音关" }, 1.5, t);
            trace(&format!("sound={}", settings.sound));
        }
        if panel.is_some() {
            if keys.contains(&KeyCode::Escape) {
                panel = None;
            } else if keys.contains(&KeyCode::Tab) {
                settings_page = (settings_page + 1) % 4;
                settings_index = 0;
            } else if keys.contains(&KeyCode::Up) {
                settings_index = settings_index.saturating_sub(1);
            } else if keys.contains(&KeyCode::Down) {
                let rows = settings_rows(settings_page, &settings).len();
                settings_index = (settings_index + 1).min(rows.saturating_sub(1));
            } else if keys.contains(&KeyCode::Left) || keys.contains(&KeyCode::Right) || keys.contains(&KeyCode::Enter) || keys.contains(&KeyCode::Space) {
                let dir = if keys.contains(&KeyCode::Left) { -1i32 } else { 1 };
                apply_settings_option(&mut settings, settings_page, settings_index, dir, &mut panel);
                save_settings(&settings);
                trace(&format!("settings_page={} index={}", settings_page, settings_index));
            }
        }

        let tests = [KeyCode::F1, KeyCode::F2, KeyCode::F3, KeyCode::F4, KeyCode::F5, KeyCode::F6,
                     KeyCode::F7, KeyCode::F8, KeyCode::F10, KeyCode::F11, KeyCode::F12];
        for (i, k) in tests.iter().enumerate() {
            if keys.contains(k) && !prev_tests.contains(k) {
                trace(&format!("hotkey={:?}", k));
                match i {
                    8 => {
                        let idx = coats.iter().position(|c| *c == settings.coat).unwrap_or(0);
                        settings.coat = coats[(idx + 1) % coats.len()].to_string();
                        save_settings(&settings);
                        cat.say(&format!("coat: {}", settings.coat), 1.5, t);
                        trace(&format!("coat={}", settings.coat));
                    }
                    9 => {
                        let steps = [1.0, 0.85, 0.7, 0.55];
                        let idx = steps.iter().position(|v| (*v - settings.opacity).abs() < 0.01).unwrap_or(0);
                        settings.opacity = steps[(idx + 1) % steps.len()];
                        save_settings(&settings);
                        cat.say(&format!("透明度 {}", settings.opacity), 1.5, t);
                        trace(&format!("opacity={}", settings.opacity));
                    }
                    10 => {
                        let steps = [0.5, 0.7, 0.9, 1.1, 1.35];
                        let idx = steps.iter().position(|v| (*v - settings.scale).abs() < 0.01).unwrap_or(2);
                        settings.scale = steps[(idx + 1) % steps.len()];
                        save_settings(&settings);
                        cat.say(&format!("大小 {}", settings.scale), 1.5, t);
                        trace(&format!("scale={}", settings.scale));
                    }
                    _ => cat.test(i as u8 + 1, t),
                }
            }
        }
        prev_tests = tests.iter().copied().filter(|k| keys.contains(k)).collect();
        for code in &keys {
            if panel.is_none() && !tests.contains(code) {
                let label = key_label(*code);
                if !label.is_empty() {
                    trace(&format!("key={}", label));
                }
                cat.on_key(*code, t, mods);
            }
        }

        if is_mouse_button_pressed(MouseButton::Right) {
            unsafe { pop_context_menu(mouse); }
            trace("menu=context");
        }

        let head_center = vec2(400.0, 218.0);
        let petting = is_mouse_button_down(MouseButton::Left) && mouse.distance(head_center) < 105.0;
        let body_hit = mouse.x > 250.0 && mouse.x < 550.0 && mouse.y > 230.0 && mouse.y < 500.0
            && mouse.distance(head_center) > 105.0;
        if is_mouse_button_pressed(MouseButton::Left) && body_hit {
            dragging = true;
            drag_start = mouse;
            drag_origin = unsafe { window_origin() };
            trace("drag=start");
        }
        if dragging && is_mouse_button_down(MouseButton::Left) {
            let dx = (mouse.x - drag_start.x) as f64;
            let dy = (mouse.y - drag_start.y) as f64;
            unsafe { set_window_origin(NSPoint { x: drag_origin.x + dx, y: drag_origin.y - dy }); }
        }
        if dragging && is_mouse_button_released(MouseButton::Left) {
            let p = unsafe { window_origin() };
            save_position(p);
            dragging = false;
            trace("drag=end");
        }
        cat.sleep_after = settings.sleep_after;
        cat.update(t, dt, mouse, mouse_speed, petting, mods);

        if settings.sound && cat.purr > 0.6 && !purr_played {
            play_sound("Purr");
            purr_played = true;
        }
        if cat.purr < 0.3 { purr_played = false; }
        if settings.sound && typing_key_cooldown < t {
            play_sound(if (t as u64) % 3 == 0 { "Tink" } else { "Pop" });
            typing_key_cooldown = t + 0.12;
        }

        let typing = cat.flashes.values().any(|v| *v > 0.08);
        let frame = if cat.cross {
            120 + ((t * 12.0) as usize % 42)
        } else if cat.nag || cat.asleep {
            96 + ((t * 4.0) as usize % 18)
        } else if cat.purr > 0.4 {
            90 + ((t * 8.0) as usize % 24)
        } else if typing {
            12 + ((t * 16.0) as usize % 30)
        } else if cat.curious > 0.4 || mouse_speed > 900.0 {
            42 + ((t * 12.0) as usize % 48)
        } else {
            (t * 8.0) as usize % 12
        };
        let sheet = sheets.get(&settings.coat).unwrap_or(&sheets["black"]);
        let count = coat_frame_count(&settings.coat);
        let cols = if settings.coat == "black" { 13 } else { 8 };
        let frame = frame % count;
        let sx = (frame % cols) as f32 * 300.0;
        let sy = (frame / cols) as f32 * 307.0;
        let draw_scale = 1.8 * settings.scale / 0.9;
        let w = 300.0 * draw_scale;
        let h = 307.0 * draw_scale;
        let x = 400.0 - w / 2.0;
        let y = 20.0 + (553.0 - h) * 0.5;
        let alpha = (settings.opacity * 255.0) as u8;

        clear_background(Color::from_rgba(0, 0, 0, 0));
        draw_texture_ex(
            sheet,
            x,
            y,
            Color::from_rgba(255, 255, 255, alpha),
            DrawTextureParams {
                source: Some(Rect::new(sx, sy, 300.0, 307.0)),
                dest_size: Some(vec2(w, h)),
                ..Default::default()
            },
        );

        if settings.second_cat {
            let sheet2 = sheets.get(&settings.coat2).unwrap_or(&sheets["black"]);
            let count2 = coat_frame_count(&settings.coat2);
            let cols2 = if settings.coat2 == "black" { 13 } else { 8 };
            let f2 = if settings.pair_mode == "split" {
                if cat.curious > 0.4 || mouse_speed > 900.0 {
                    (42 + ((t * 12.0) as usize % 48)).min(count2 - 1)
                } else {
                    ((t * 8.0) as usize % 12).min(count2 - 1)
                }
            } else {
                (frame + 5) % count2
            };
            let w2 = w * 0.65;
            let h2 = h * 0.65;
            let x2 = 8.0;
            let y2 = 150.0 + (h - h2) * 0.2;
            draw_texture_ex(
                sheet2,
                x2,
                y2,
                Color::from_rgba(255, 255, 255, alpha),
                DrawTextureParams {
                    source: Some(Rect::new((f2 % cols2) as f32 * 300.0, (f2 / cols2) as f32 * 307.0, 300.0, 307.0)),
                    dest_size: Some(vec2(w2, h2)),
                    ..Default::default()
                },
            );
            let mood_link = cat.cross || cat.purr > 0.5 || cat.nag;
            if t > next_friend || (mood_link && t > next_friend - 4.0) {
                next_friend = t + 6.0 + ((t as u64) % 6) as f32;
                let kind = if cat.cross || cat.nag { "bang" } else { "heart" };
                cat.fx(kind, 330.0, 210.0, t, 1.0, 16.0, 0.0, -12.0);
                trace(&format!("friend={} mood={}", kind, mood_link));
            }
        }

        // Cup (the original GIF has no desk prop)
        round_rect(90.0, 360.0, 42.0, 54.0, 10.0, Color::from_rgba(143, 208, 242, 255));
        ellipse(111.0, 363.0, 17.0, 5.0, Color::from_rgba(120, 78, 50, 255));
        thick_line(vec2(130.0, 372.0), vec2(145.0, 384.0), 5.0, Color::from_rgba(143, 208, 242, 255));

        // Sleep Zs
        if cat.asleep && cat.sleep > 0.5 && t > cat.next_z {
            cat.next_z = t + 1.6;
            cat.fx("z", 520.0, 90.0, t, 1.8, 18.0, 8.0, -18.0);
        }

        // Effects, bubble, HUD
        for f in &cat.fx { draw_fx(f, t, &font); }
        if let Some((text, _)) = &cat.bubble {
            round_rect(500.0, 90.0, 250.0, 52.0, 22.0, RIM);
            label(text, 520.0, 108.0, 20.0, INK, &font);
        }
        if let Some((focus, until)) = cat.pomodoro {
            let mins = ((until - t) / 60.0).ceil().max(0.0) as i32;
            round_rect(650.0, 24.0, 130.0, 42.0, 20.0, if focus { RED } else { GOLD });
            label(&format!("{} {}", if focus { "FOCUS" } else { "BREAK" }, mins), 670.0, 40.0, 18.0, CREAM, &font);
        }
        let mode = if cat.nag { "休息提醒" } else if cat.cross { "生气" } else if cat.asleep { "睡觉" } else if cat.purr > 0.5 { "呼噜" } else if cat.curious > 0.5 { "好奇" } else { "醒着" };
        label(&format!("{}  keys {}  pets {}  bond {}", mode, cat.mem.keys as u64, cat.mem.pets as u64, cat.mem.bond as u64), 24.0, 34.0, 18.0, INK, &font);
        label(&format!("KEY  {}", if settings.privacy { "***" } else { &cat.last_key }), 24.0, 108.0, 15.0, INK, &font);
        label("F1烦 F2睡 F3推杯 F4休息 F5哈欠 F6找玩 F7呼噜 F8番茄 F9显隐 F10毛色 F11透明 F12大小", 24.0, 62.0, 14.0, INK, &font);
        label("Cmd+,设置 Cmd+I小结 Cmd+G GIF Cmd+B声音 Cmd+Q退出", 24.0, 84.0, 14.0, INK, &font);

        if let Some(kind) = panel {
            round_rect(220.0, 100.0, 360.0, 360.0, 16.0, Color::from_rgba(253,249,238,245));
            round_rect(220.0, 100.0, 360.0, 44.0, 16.0, Color::from_rgba(232,220,196,245));
            let title = if kind == Panel::Settings { "养猫设置" } else { "今日小结" };
            label(title, 240.0, 116.0, 22.0, INK, &font);
            if kind == Panel::Settings {
                let rows = settings_rows(settings_page, &settings);
                for (i, (key, value)) in rows.iter().enumerate() {
                    let col = if i == settings_index { RED } else { INK };
                    label(&format!("{}: {}", key, value), 244.0, 166.0 + i as f32 * 30.0, 16.0, col, &font);
                }
                label("Tab 换页  ↑↓ 选择  ←/→ 修改  Esc 关闭", 244.0, 430.0, 14.0, INK, &font);
            } else {
                let lines = [
                    format!("按键: {}", cat.mem.keys as u64),
                    format!("摸头: {}", cat.mem.pets as u64),
                    format!("呼噜: {}s", cat.mem.pet_sec as u64),
                    format!("睡觉: {}s", cat.mem.nap_sec as u64),
                    format!("推杯: {}", cat.mem.pushes as u64),
                    format!("休息: {}", cat.mem.breaks as u64),
                    format!("专注: {}", cat.mem.focus as u64),
                    format!("慢眨眼: {}", cat.mem.blinks as u64),
                    format!("关系: {}", cat.mem.bond as u64),
                ];
                for (i, line) in lines.iter().enumerate() {
                    label(line, 244.0, 166.0 + i as f32 * 28.0, 18.0, INK, &font);
                }
                label("Esc 关闭", 244.0, 430.0, 15.0, INK, &font);
            }
        }

        if let Some((start, frames, last_at)) = &mut recording {
            if t - *last_at > 1.0 / 8.0 && frames.len() < 24 {
                let image = get_screen_data();
                let img_w = image.width;
                let img_h = image.height;
                let (data, w, h) = downsample_rgba(&image);
                if img_w <= 1000 && img_h <= 1000 {
                    frames.push(data);
                    gif_size = (w, h);
                }
                *last_at = t;
            }
            if t - *start >= 3.0 {
                save_gif(frames, gif_size.0, gif_size.1);
                recording = None;
            }
        }

        if !saved_shot {
            if let Some(path) = &shot_path {
                if t > 2.0 {
                    get_screen_data().export_png(path);
                    saved_shot = true;
                }
            }
        }

        next_frame().await;
    }
}
