use macroquad::prelude::*;
use std::collections::HashMap;

const CREAM: Color = Color::from_rgba(253, 249, 238, 255);
const RIM: Color = Color::from_rgba(246, 243, 232, 255);
const FUR: Color = Color::from_rgba(27, 27, 31, 255);
const FUR_SOFT: Color = Color::from_rgba(46, 46, 52, 255);
const INNER_EAR: Color = Color::from_rgba(226, 154, 160, 255);
const GOLD: Color = Color::from_rgba(224, 179, 66, 255);
const PINK: Color = Color::from_rgba(240, 150, 166, 255);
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

fn key_label(code: KeyCode) -> String {
    format!("{:?}", code)
        .strip_prefix("Key")
        .unwrap_or("")
        .to_string()
}

fn ellipse(cx: f32, cy: f32, rx: f32, ry: f32, color: Color) {
    let n = 48;
    let c = vec2(cx, cy);
    for i in 0..n {
        let a0 = i as f32 / n as f32 * std::f32::consts::TAU;
        let a1 = (i + 1) as f32 / n as f32 * std::f32::consts::TAU;
        let p0 = vec2(cx + a0.cos() * rx, cy + a0.sin() * ry);
        let p1 = vec2(cx + a1.cos() * rx, cy + a1.sin() * ry);
        draw_triangle(c, p0, p1, color);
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
            let accel = (target - self.x) * (w * w) - self.v * (2.0 * self.damping * w);
            self.v += accel * h;
            self.x += self.v * h;
        }
        self.x
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut last_key = "-".to_string();
    let mut flashes: HashMap<String, f32> = HashMap::new();
    let mut head = Spring2::new(vec2(400.0, 215.0), 3.0, 0.72);
    let mut paw_l = Spring2::new(vec2(320.0, 414.0), 7.0, 0.65);
    let mut paw_r = Spring2::new(vec2(480.0, 414.0), 7.0, 0.65);
    let mut prev_mouse = vec2(400.0, 200.0);
    let mut curious = 0.0f32;
    let mut pet_time = 0.0f32;

    loop {
        let dt = get_frame_time().min(0.05);
        let t = get_time() as f32;
        let mouse = vec2(mouse_position().0, mouse_position().1);
        let mouse_speed = (mouse - prev_mouse).length() / dt.max(0.001);
        prev_mouse = mouse;
        curious = (curious + if mouse_speed > 900.0 { dt * 3.0 } else { -dt }).clamp(0.0, 1.0);

        for code in get_keys_down() {
            let label = key_label(code);
            if label.is_empty() {
                continue;
            }
            last_key = label.clone();
            flashes.insert(label, 1.0);
        }
        for v in flashes.values_mut() {
            *v = (*v - dt * 2.6).max(0.0);
        }
        let tapping = flashes.values().copied().fold(0.0f32, f32::max);

        let head_center = vec2(400.0, 218.0);
        let looking = (mouse - head_center).clamp_length(0.0, 260.0) / 260.0;
        let head_target = head_center + looking * vec2(9.0, 5.0)
            + vec2((t * 0.7).sin() * 1.5, (t * 1.1).sin() * 1.2);
        let hp = head.step(head_target, dt);

        let petting = is_mouse_button_down(MouseButton::Left)
            && mouse.distance(head_center) < 105.0;
        pet_time = if petting { pet_time + dt } else { 0.0 };
        let purring = pet_time > 0.45;
        let blinking = (t % 4.8) < 0.13;

        paw_l.step(vec2(320.0, 410.0 + tapping * 22.0), dt);
        paw_r.step(vec2(480.0, 410.0 + tapping * 22.0), dt);
        let tail_sway = (t * (1.6 + curious * 2.0)).sin() * (12.0 + curious * 18.0);

        clear_background(CREAM);

        // Desk shadow
        ellipse(400.0, 575.0, 310.0, 15.0, Color::from_rgba(226, 219, 203, 255));

        // Keyboard body
        round_rect(110.0, 430.0, 580.0, 142.0, 18.0, KEYEDGE);
        round_rect(114.0, 434.0, 572.0, 134.0, 16.0, KEYBOARD);

        let rows = [
            ["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"],
            ["A", "S", "D", "F", "G", "H", "J", "K", "L", ""],
            ["Z", "X", "C", "V", "B", "N", "M", "", "", ""],
        ];
        for (r, row) in rows.iter().enumerate() {
            for (c, label) in row.iter().enumerate() {
                if label.is_empty() {
                    continue;
                }
                let x = 132.0 + c as f32 * 54.0 + r as f32 * 8.0;
                let y = 446.0 + r as f32 * 40.0;
                let hot = flashes.get(*label).copied().unwrap_or(0.0);
                let col = Color::from_rgba(
                    (247.0 + (224.0 - 247.0) * hot) as u8,
                    (245.0 + (179.0 - 245.0) * hot) as u8,
                    (236.0 + (66.0 - 236.0) * hot) as u8,
                    255,
                );
                round_rect(x, y, 44.0, 32.0, 7.0, KEYEDGE);
                round_rect(x + 2.0, y + 1.0, 40.0, 28.0, 6.0, col);
                draw_text(label, x + 12.0, y + 22.0, 18.0, INK);
            }
        }
        let space_hot = flashes.get("Space").copied().unwrap_or(0.0);
        round_rect(250.0, 526.0, 300.0, 30.0, 8.0, KEYEDGE);
        round_rect(252.0, 527.0, 296.0, 26.0, 7.0, if space_hot > 0.0 { GOLD } else { KEYCAP });

        // Sticker outlines all go down first, so fur fills hide every seam where parts meet.
        let tail0 = vec2(505.0, 385.0);
        let tail1 = vec2(585.0, 345.0 + tail_sway * 0.35);
        let tail2 = vec2(590.0, 270.0 + tail_sway);
        thick_line(tail0, tail1, 26.0, RIM);
        thick_line(tail1, tail2, 26.0, RIM);
        ellipse(400.0, 365.0, 140.0, 116.0, RIM);
        ellipse(400.0, 305.0, 106.0, 116.0, RIM);
        ellipse(325.0, 445.0, 41.0, 21.0, RIM);
        ellipse(475.0, 445.0, 41.0, 21.0, RIM);
        draw_triangle(vec2(hp.x - 82.0, hp.y - 55.0), vec2(hp.x - 66.0, hp.y - 138.0), vec2(hp.x - 20.0, hp.y - 72.0), RIM);
        draw_triangle(vec2(hp.x + 82.0, hp.y - 55.0), vec2(hp.x + 66.0, hp.y - 138.0), vec2(hp.x + 20.0, hp.y - 72.0), RIM);
        ellipse(hp.x, hp.y, 102.0, 94.0, RIM);

        // Tail fill
        thick_line(tail0, tail1, 19.0, FUR);
        thick_line(tail1, tail2, 19.0, FUR);

        // Body fill: overlapping beans make a soft chibi silhouette
        ellipse(400.0, 365.0, 136.0, 112.0, FUR);
        ellipse(400.0, 305.0, 103.0, 113.0, FUR_SOFT);

        // Hind paws
        ellipse(325.0, 443.0, 37.0, 18.0, FUR);
        ellipse(475.0, 443.0, 37.0, 18.0, FUR);

        // Ears and head fill
        draw_triangle(vec2(hp.x - 76.0, hp.y - 58.0), vec2(hp.x - 62.0, hp.y - 122.0), vec2(hp.x - 27.0, hp.y - 70.0), FUR);
        draw_triangle(vec2(hp.x + 76.0, hp.y - 58.0), vec2(hp.x + 62.0, hp.y - 122.0), vec2(hp.x + 27.0, hp.y - 70.0), FUR);
        draw_triangle(vec2(hp.x - 66.0, hp.y - 65.0), vec2(hp.x - 57.0, hp.y - 105.0), vec2(hp.x - 36.0, hp.y - 70.0), INNER_EAR);
        draw_triangle(vec2(hp.x + 66.0, hp.y - 65.0), vec2(hp.x + 57.0, hp.y - 105.0), vec2(hp.x + 36.0, hp.y - 70.0), INNER_EAR);
        ellipse(hp.x, hp.y, 99.0, 91.0, FUR);

        // Collar and bell, tucked under the chin
        thick_line(vec2(342.0, 322.0), vec2(458.0, 322.0), 9.0, Color::from_rgba(198, 78, 74, 255));
        ellipse(400.0, 331.0, 9.0, 9.0, GOLD);
        ellipse(400.0, 331.0, 3.0, 3.0, INK);

        // Muzzle
        ellipse(hp.x - 22.0, hp.y + 38.0, 28.0, 19.0, RIM);
        ellipse(hp.x + 22.0, hp.y + 38.0, 28.0, 19.0, RIM);
        ellipse(hp.x, hp.y + 52.0, 24.0, 16.0, RIM);

        // Eyes: gold ovals, slit pupils, blinking and purring squint
        if blinking || purring {
            thick_line(vec2(hp.x - 52.0, hp.y + 2.0), vec2(hp.x - 20.0, hp.y + 2.0), 5.0, GOLD);
            thick_line(vec2(hp.x + 20.0, hp.y + 2.0), vec2(hp.x + 52.0, hp.y + 2.0), 5.0, GOLD);
        } else {
            let dx = looking.x * 8.0;
            let dy = looking.y * 5.0;
            ellipse(hp.x - 36.0 + dx, hp.y + 2.0 + dy, 19.0, 25.0 + curious * 4.0, GOLD);
            ellipse(hp.x + 36.0 + dx, hp.y + 2.0 + dy, 19.0, 25.0 + curious * 4.0, GOLD);
            ellipse(hp.x - 36.0 + dx, hp.y + 2.0 + dy, 5.0, 17.0 + curious * 3.0, INK);
            ellipse(hp.x + 36.0 + dx, hp.y + 2.0 + dy, 5.0, 17.0 + curious * 3.0, INK);
        }

        // Nose, mouth, whiskers and blush
        draw_triangle(vec2(hp.x - 8.0, hp.y + 34.0), vec2(hp.x + 8.0, hp.y + 34.0), vec2(hp.x, hp.y + 44.0), PINK);
        draw_line(hp.x, hp.y + 44.0, hp.x, hp.y + 54.0, 2.0, INK);
        draw_line(hp.x, hp.y + 54.0, hp.x - 10.0, hp.y + 61.0, 2.0, INK);
        draw_line(hp.x, hp.y + 54.0, hp.x + 10.0, hp.y + 61.0, 2.0, INK);
        for s in [-1.0f32, 1.0f32] {
            draw_line(hp.x + s * 62.0, hp.y + 32.0, hp.x + s * 132.0, hp.y + 20.0, 2.0, WHISKER);
            draw_line(hp.x + s * 62.0, hp.y + 40.0, hp.x + s * 134.0, hp.y + 42.0, 2.0, WHISKER);
            draw_line(hp.x + s * 62.0, hp.y + 48.0, hp.x + s * 126.0, hp.y + 66.0, 2.0, WHISKER);
        }
        if purring {
            ellipse(hp.x - 72.0, hp.y + 24.0, 13.0, 7.0, Color::from_rgba(240, 138, 138, 160));
            ellipse(hp.x + 72.0, hp.y + 24.0, 13.0, 7.0, Color::from_rgba(240, 138, 138, 160));
        }

        // Front paws pressing the keys
        for p in [paw_l.x, paw_r.x] {
            ellipse(p.x, p.y, 34.0, 20.0, RIM);
            ellipse(p.x, p.y - 1.0, 31.0, 17.0, FUR);
            draw_line(p.x - 8.0, p.y - 12.0, p.x - 8.0, p.y + 1.0, 2.0, FUR_SOFT);
            draw_line(p.x + 8.0, p.y - 12.0, p.x + 8.0, p.y + 1.0, 2.0, FUR_SOFT);
        }

        // Pointer as a tiny mouse
        thick_line(vec2(mouse.x - 45.0, mouse.y + 55.0), mouse, 1.5, INK);
        ellipse(mouse.x, mouse.y, 10.0, 7.0, WHISKER);
        ellipse(mouse.x, mouse.y, 4.0, 3.0, INK);

        draw_text(&format!("KEY  {}", last_key), 24.0, 34.0, 22.0, INK);
        draw_text("type / move mouse / hold head", 24.0, 62.0, 16.0, INK);

        next_frame().await;
    }
}
