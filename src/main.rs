use macroquad::prelude::*;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const CREAM: Color = Color::from_rgba(253, 249, 238, 255);
const RIM: Color = Color::from_rgba(246, 243, 232, 255);
const FUR: Color = Color::from_rgba(27, 27, 31, 255);
const FUR_SOFT: Color = Color::from_rgba(46, 46, 52, 255);
const INNER_EAR: Color = Color::from_rgba(226, 154, 160, 255);
const GOLD: Color = Color::from_rgba(224, 179, 66, 255);
const PINK: Color = Color::from_rgba(240, 150, 166, 255);
const RED: Color = Color::from_rgba(198, 78, 74, 255);
const KEYBOARD: Color = Color::from_rgba(48, 48, 54, 255);
const KEYCAP: Color = Color::from_rgba(247, 245, 236, 255);
const KEYEDGE: Color = Color::from_rgba(214, 210, 198, 255);
const INK: Color = Color::from_rgba(38, 38, 42, 255);
const WHISKER: Color = Color::from_rgba(236, 233, 222, 255);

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

struct Spring2 {
    x: Vec2,
    v: Vec2,
    hz: f32,
    damping: f32,
}

impl Spring2 {
    fn new(x: Vec2, hz: f32, damping: f32) -> Self {
        Self { x, v: Vec2::ZERO, hz, damping }
    }
    fn step(&mut self, target: Vec2, dt: f32) -> Vec2 {
        let w = self.hz * std::f32::consts::TAU;
        let n = ((dt * 240.0).ceil() as usize).max(1);
        let h = dt / n as f32;
        for _ in 0..n {
            self.v += ((target - self.x) * (w * w) - self.v * (2.0 * self.damping * w)) * h;
            self.x += self.v * h;
        }
        self.x
    }
}

#[derive(Clone, Copy, PartialEq)]
enum ActKind { Tilt, Ear, SlowBlink, Look, Tail, Groom, Oops, Nod }

#[derive(Clone, Copy, PartialEq)]
enum SceneKind { Push, Nudge, Stretch }

#[derive(Clone, Copy)]
struct Act { kind: ActKind, t0: f32, dur: f32, side: f32 }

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
            petting: false, pet_start: t - 10.0, purr: 0.0, last_pet_down: t - 10.0, blink_ask: t - 10.0,
            yawn_until: t - 10.0, stretch_until: t - 10.0, act: None, next_act: t + 5.0,
            scene: None, next_push: t + 25.0, clip: false, clip_t: t - 10.0,
            pomodoro: None, bubble: None, fx: vec![], flashes: HashMap::new(), last_key: "-".to_string(),
            cup_x: 175.0, cup_v: 0.0, cup_tilt: 0.0,
            sulk_until: if away > 172800.0 { t + 40.0 } else { t - 1.0 }, sulk_pet: 0.0,
            last_save: t, next_z: t + 2.0, mem,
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
        self.last_input = t;
        if self.work_start < t - 180.0 {
            self.work_start = t;
            self.mem.breaks += 1.0;
        }
    }

    fn on_key(&mut self, code: KeyCode, t: f32, mods: bool) {
        let label = key_label(code);
        if label.is_empty() {
            return;
        }
        self.last_key = label.clone();
        self.mem.keys += 1.0;
        self.strokes.push(t);
        self.last_user_key = t;
        self.note_input(t);
        self.flashes.insert(label.clone(), 1.0);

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
                    self.act = Some(Act { kind: ActKind::Oops, t0: t, dur: 1.4, side: 1.0 });
                    self.fx("sweat", 470.0, 140.0, t, 1.4, 18.0, 4.0, -18.0);
                }
            }
            "Enter" => {
                self.fx("bang", 400.0, 480.0, t, 0.35, 30.0, 0.0, -10.0);
            }
            "S" if mods => {
                self.act = Some(Act { kind: ActKind::Nod, t0: t + 0.05, dur: 0.7, side: 1.0 });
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
        if self.blink_ask < t {
            self.blink_ask = t - 10.0;
            self.act = Some(Act { kind: ActKind::SlowBlink, t0: t, dur: 1.8, side: 1.0 });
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
        if !self.asleep && !petting && !self.nag && idle > 20.0 {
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
                    else if u < 0.8 && !sc.caught { self.cup_v = 140.0; self.mem.pushes += 1.0; }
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
            self.act = Some(Act { kind: k, t0: t, dur, side: if (t as u64) % 2 == 0 { 1.0 } else { -1.0 } });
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

#[macroquad::main(window_conf)]
async fn main() {
    let font = load_ttf_font("/System/Library/Fonts/Supplemental/Arial Unicode.ttf")
        .await
        .expect("font");
    let mut cat = Cat::new();
    let mut head = Spring2::new(vec2(400.0, 218.0), 3.0, 0.72);
    let mut paw_l = Spring2::new(vec2(320.0, 414.0), 7.0, 0.65);
    let mut paw_r = Spring2::new(vec2(480.0, 414.0), 7.0, 0.65);
    let mut prev_mouse = vec2(400.0, 200.0);
    let mut prev_tests: Vec<KeyCode> = vec![];

    loop {
        let dt = get_frame_time().min(0.05);
        let t = get_time() as f32;
        let mouse = vec2(mouse_position().0, mouse_position().1);
        let mouse_speed = (mouse - prev_mouse).length() / dt.max(0.001);
        prev_mouse = mouse;

        let mods = is_key_down(KeyCode::LeftControl)
            || is_key_down(KeyCode::RightControl)
            || is_key_down(KeyCode::LeftSuper)
            || is_key_down(KeyCode::RightSuper);
        let keys = get_keys_down();
        let tests = [KeyCode::F1, KeyCode::F2, KeyCode::F3, KeyCode::F4, KeyCode::F5, KeyCode::F6, KeyCode::F7, KeyCode::F8];
        for (i, k) in tests.iter().enumerate() {
            if keys.contains(k) && !prev_tests.contains(k) {
                cat.test(i as u8 + 1, t);
            }
        }
        prev_tests = tests.iter().copied().filter(|k| keys.contains(k)).collect();
        for code in &keys {
            if !tests.contains(code) {
                cat.on_key(*code, t, mods);
            }
        }

        let petting = is_mouse_button_down(MouseButton::Left) && mouse.distance(vec2(400.0, 218.0)) < 105.0;
        cat.update(t, dt, mouse, mouse_speed, petting, mods);

        let looking = (mouse - vec2(400.0, 218.0)).clamp_length(0.0, 260.0) / 260.0;
        let act = cat.act;
        let tilt = if let Some(a) = act { match a.kind { ActKind::Tilt => a.side * 10.0 * ((t - a.t0) / a.dur).sin(), _ => 0.0 } } else { 0.0 };
        let hp = head.step(vec2(400.0 + looking.x * 9.0 + tilt, 218.0 + looking.y * 5.0 + cat.sleep * 8.0), dt);
        let tap = cat.flashes.values().copied().fold(0.0f32, f32::max);
        let knead = cat.purr * (t * 6.0).sin();
        let stretch = if cat.scene.map(|s| s.kind == SceneKind::Stretch).unwrap_or(false) { 1.0 } else { 0.0 };
        paw_l.step(vec2(320.0 - stretch * 40.0 + knead * 5.0, 410.0 + tap * 22.0 - stretch * 18.0), dt);
        paw_r.step(vec2(480.0 + stretch * 40.0 - knead * 5.0, 410.0 + tap * 22.0 - stretch * 18.0), dt);

        clear_background(CREAM);
        ellipse(400.0, 575.0, 310.0, 15.0, Color::from_rgba(226, 219, 203, 255));

        // Keyboard
        round_rect(110.0, 430.0, 580.0, 142.0, 18.0, KEYEDGE);
        round_rect(114.0, 434.0, 572.0, 134.0, 16.0, KEYBOARD);
        let rows = [
            ["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"],
            ["A", "S", "D", "F", "G", "H", "J", "K", "L", ""],
            ["Z", "X", "C", "V", "B", "N", "M", "", "", ""],
        ];
        for (r, row) in rows.iter().enumerate() {
            for (c, key) in row.iter().enumerate() {
                if key.is_empty() { continue; }
                let x = 132.0 + c as f32 * 54.0 + r as f32 * 8.0;
                let y = 446.0 + r as f32 * 40.0;
                let hot = cat.flashes.get(*key).copied().unwrap_or(0.0);
                let col = Color::from_rgba(
                    (247.0 - 23.0 * hot) as u8, (245.0 - 66.0 * hot) as u8, (236.0 - 170.0 * hot) as u8, 255,
                );
                round_rect(x, y, 44.0, 32.0, 7.0, KEYEDGE);
                round_rect(x + 2.0, y + 1.0, 40.0, 28.0, 6.0, col);
                label(key, x + 12.0, y + 22.0, 18.0, INK, &font);
            }
        }
        round_rect(250.0, 526.0, 300.0, 30.0, 8.0, KEYEDGE);
        round_rect(252.0, 527.0, 296.0, 26.0, 7.0, if cat.flashes.get("Space").copied().unwrap_or(0.0) > 0.0 { GOLD } else { KEYCAP });

        // Cup
        let tilt = cat.cup_tilt;
        round_rect(cat.cup_x, 360.0, 46.0, 58.0, 10.0, Color::from_rgba(143, 208, 242, 255));
        ellipse(cat.cup_x + 23.0, 363.0, 18.0 + tilt, 5.0, Color::from_rgba(120, 78, 50, 255));
        thick_line(vec2(cat.cup_x + 42.0, 372.0), vec2(cat.cup_x + 58.0, 385.0), 5.0, Color::from_rgba(143, 208, 242, 255));

        // Pose blend for lying on the keyboard
        let lie = cat.lie;
        let body_y = lerp(365.0, 470.0, lie);
        let body_rx = lerp(136.0, 205.0, lie);
        let body_ry = lerp(112.0, 58.0, lie);
        let head_y = lerp(hp.y, 430.0, lie);

        // Tail
        let thump = if cat.cross { (t * 16.0).sin() * 28.0 } else { (t * (1.6 + cat.curious * 2.0)).sin() * 12.0 };
        let tail0 = vec2(505.0 + lie * 30.0, body_y + 20.0);
        let tail1 = vec2(585.0, body_y - 20.0 + thump * 0.3);
        let tail2 = vec2(590.0, body_y - 95.0 + thump);
        thick_line(tail0, tail1, 26.0, RIM);
        thick_line(tail1, tail2, 26.0, RIM);
        thick_line(tail0, tail1, 19.0, FUR);
        thick_line(tail1, tail2, 19.0, FUR);

        // All outlines first
        ellipse(400.0, body_y, body_rx + 4.0, body_ry + 4.0, RIM);
        ellipse(325.0, 445.0, 41.0, 21.0, RIM);
        ellipse(475.0, 445.0, 41.0, 21.0, RIM);
        draw_triangle(vec2(hp.x - 82.0, head_y - 55.0), vec2(hp.x - 66.0, head_y - 138.0), vec2(hp.x - 20.0, head_y - 72.0), RIM);
        draw_triangle(vec2(hp.x + 82.0, head_y - 55.0), vec2(hp.x + 66.0, head_y - 138.0), vec2(hp.x + 20.0, head_y - 72.0), RIM);
        ellipse(hp.x, head_y, 102.0, 94.0, RIM);

        // Fur fills
        ellipse(400.0, body_y, body_rx, body_ry, FUR);
        ellipse(325.0, 443.0, 37.0, 18.0, FUR);
        ellipse(475.0, 443.0, 37.0, 18.0, FUR);
        draw_triangle(vec2(hp.x - 76.0, head_y - 58.0), vec2(hp.x - 62.0, head_y - 122.0), vec2(hp.x - 27.0, head_y - 70.0), FUR);
        draw_triangle(vec2(hp.x + 76.0, head_y - 58.0), vec2(hp.x + 62.0, head_y - 122.0), vec2(hp.x + 27.0, head_y - 70.0), FUR);
        draw_triangle(vec2(hp.x - 66.0, head_y - 65.0), vec2(hp.x - 57.0, head_y - 105.0), vec2(hp.x - 36.0, head_y - 70.0), INNER_EAR);
        draw_triangle(vec2(hp.x + 66.0, head_y - 65.0), vec2(hp.x + 57.0, head_y - 105.0), vec2(hp.x + 36.0, head_y - 70.0), INNER_EAR);
        ellipse(hp.x, head_y, 99.0, 91.0, FUR);

        // Collar
        thick_line(vec2(hp.x - 58.0, head_y + 104.0), vec2(hp.x + 58.0, head_y + 104.0), 9.0, RED);
        ellipse(hp.x, head_y + 113.0, 9.0, 9.0, GOLD);

        // Muzzle
        ellipse(hp.x - 22.0, head_y + 38.0, 28.0, 19.0, RIM);
        ellipse(hp.x + 22.0, head_y + 38.0, 28.0, 19.0, RIM);
        ellipse(hp.x, head_y + 52.0, 24.0, 16.0, RIM);

        // Face
        let slow_blink = matches!(act, Some(a) if a.kind == ActKind::SlowBlink);
        let closed = cat.sleep > 0.3 || slow_blink || cat.purr > 0.5 || t % 4.8 < 0.13;
        if closed {
            thick_line(vec2(hp.x - 52.0, head_y + 2.0), vec2(hp.x - 20.0, head_y + 2.0), 5.0, GOLD);
            thick_line(vec2(hp.x + 20.0, head_y + 2.0), vec2(hp.x + 52.0, head_y + 2.0), 5.0, GOLD);
        } else {
            let dx = looking.x * 8.0;
            let dy = looking.y * 5.0;
            let ry = 25.0 + cat.curious * 6.0;
            ellipse(hp.x - 36.0 + dx, head_y + 2.0 + dy, 19.0, ry, GOLD);
            ellipse(hp.x + 36.0 + dx, head_y + 2.0 + dy, 19.0, ry, GOLD);
            ellipse(hp.x - 36.0 + dx, head_y + 2.0 + dy, 5.0, 17.0 + cat.curious * 4.0, INK);
            ellipse(hp.x + 36.0 + dx, head_y + 2.0 + dy, 5.0, 17.0 + cat.curious * 4.0, INK);
        }
        draw_triangle(vec2(hp.x - 8.0, head_y + 34.0), vec2(hp.x + 8.0, head_y + 34.0), vec2(hp.x, head_y + 44.0), PINK);
        draw_line(hp.x, head_y + 44.0, hp.x, head_y + 54.0, 2.0, INK);
        draw_line(hp.x, head_y + 54.0, hp.x - 10.0, head_y + 61.0, 2.0, INK);
        draw_line(hp.x, head_y + 54.0, hp.x + 10.0, head_y + 61.0, 2.0, INK);
        for s in [-1.0f32, 1.0f32] {
            draw_line(hp.x + s * 62.0, head_y + 32.0, hp.x + s * 132.0, head_y + 20.0, 2.0, WHISKER);
            draw_line(hp.x + s * 62.0, head_y + 40.0, hp.x + s * 134.0, head_y + 42.0, 2.0, WHISKER);
            draw_line(hp.x + s * 62.0, head_y + 48.0, hp.x + s * 126.0, head_y + 66.0, 2.0, WHISKER);
        }
        if cat.cross {
            label("><", hp.x - 14.0, head_y - 18.0, 22.0, RED, &font);
        }
        if cat.purr > 0.3 {
            ellipse(hp.x - 72.0, head_y + 24.0, 13.0, 7.0, Color::from_rgba(240, 138, 138, 160));
            ellipse(hp.x + 72.0, head_y + 24.0, 13.0, 7.0, Color::from_rgba(240, 138, 138, 160));
        }

        // Front paws
        for p in [paw_l.x, paw_r.x] {
            ellipse(p.x, p.y, 34.0, 20.0, RIM);
            ellipse(p.x, p.y - 1.0, 31.0, 17.0, FUR);
            draw_line(p.x - 8.0, p.y - 12.0, p.x - 8.0, p.y + 1.0, 2.0, FUR_SOFT);
            draw_line(p.x + 8.0, p.y - 12.0, p.x + 8.0, p.y + 1.0, 2.0, FUR_SOFT);
        }

        // Sleep Zs
        if cat.asleep && cat.sleep > 0.5 && t > cat.next_z {
            cat.next_z = t + 1.6;
            cat.fx("z", hp.x + 70.0, head_y - 70.0, t, 1.8, 18.0, 8.0, -18.0);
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
        label("F1烦 F2睡 F3推杯 F4休息 F5哈欠 F6找玩 F7呼噜 F8番茄", 24.0, 62.0, 15.0, INK, &font);

        // Pointer
        thick_line(vec2(mouse.x - 45.0, mouse.y + 55.0), mouse, 1.5, INK);
        ellipse(mouse.x, mouse.y, 10.0, 7.0, WHISKER);
        ellipse(mouse.x, mouse.y, 4.0, 3.0, INK);

        next_frame().await;
    }
}
