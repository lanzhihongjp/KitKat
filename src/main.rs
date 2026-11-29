use macroquad::prelude::*;

const FUR: Color = Color::from_rgba(28, 28, 32, 255);
const CREAM: Color = Color::from_rgba(253, 246, 227, 255);
const KEYBOARD: Color = Color::from_rgba(48, 48, 54, 255);
const KEY: Color = Color::from_rgba(238, 236, 228, 255);
const GOLD_EYE: Color = Color::from_rgba(242, 190, 70, 255);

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
    let text = format!("{:?}", code);
    text.strip_prefix("Key").unwrap_or(&text).to_string()
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut last_key = "—".to_string();
    let mut flash = 0.0f32;

    loop {
        let dt = get_frame_time();
        let (mx, my) = mouse_position();

        for code in get_keys_down() {
            last_key = key_label(code);
            flash = 1.0;
        }
        flash = (flash - dt * 2.0).max(0.0);

        let head = vec2(400.0, 215.0);
        let petting = is_mouse_button_down(MouseButton::Left)
            && vec2(mx, my).distance(head) < 95.0;

        clear_background(CREAM);

        // Keyboard
        draw_rectangle(120.0, 430.0, 560.0, 140.0, KEYBOARD);
        for row in 0..3 {
            for col in 0..14 {
                let x = 136.0 + col as f32 * 38.0;
                let y = 446.0 + row as f32 * 38.0;
                let label = format!("{}", (row * 14 + col + 1) % 10);
                let hot = flash > 0.0 && label == last_key;
                draw_rectangle(x, y, 32.0, 30.0, if hot { GOLD_EYE } else { KEY });
            }
        }
        draw_rectangle(136.0, 446.0, 120.0, 30.0, if last_key == "Space" && flash > 0.0 { GOLD_EYE } else { KEY });

        // Cat body and head
        draw_circle(400.0, 360.0, 130.0, FUR);
        draw_circle(head.x, head.y, 100.0, FUR);
        draw_triangle(vec2(325.0, 155.0), vec2(342.0, 70.0), vec2(385.0, 145.0), FUR);
        draw_triangle(vec2(475.0, 155.0), vec2(458.0, 70.0), vec2(415.0, 145.0), FUR);

        // Eyes follow the pointer, or squint when petted
        let dx = ((mx - head.x) / 18.0).clamp(-9.0, 9.0);
        let dy = ((my - head.y) / 18.0).clamp(-6.0, 6.0);
        if petting {
            draw_line(350.0, 210.0, 382.0, 210.0, 4.0, GOLD_EYE);
            draw_line(418.0, 210.0, 450.0, 210.0, 4.0, GOLD_EYE);
        } else {
            draw_circle(366.0 + dx, 205.0 + dy, 17.0, GOLD_EYE);
            draw_circle(434.0 + dx, 205.0 + dy, 17.0, GOLD_EYE);
            draw_circle(366.0 + dx, 205.0 + dy, 5.0, FUR);
            draw_circle(434.0 + dx, 205.0 + dy, 5.0, FUR);
        }

        // Whiskers
        draw_line(330.0, 235.0, 275.0, 225.0, 2.0, FUR);
        draw_line(330.0, 245.0, 272.0, 250.0, 2.0, FUR);
        draw_line(470.0, 235.0, 525.0, 225.0, 2.0, FUR);
        draw_line(470.0, 245.0, 528.0, 250.0, 2.0, FUR);

        // Paws pressing keys
        let paw_y = 430.0 - flash * 14.0;
        draw_circle(320.0, paw_y, 30.0, FUR);
        draw_circle(480.0, paw_y, 30.0, FUR);

        // Tail
        draw_line(510.0, 380.0, 570.0, 340.0, 18.0, FUR);
        draw_line(570.0, 340.0, 570.0, 270.0, 18.0, FUR);

        // Pointer as a tiny mouse
        draw_circle(mx, my, 9.0, WHITE);
        draw_circle(mx, my, 4.0, KEYBOARD);

        draw_text(&format!("key: {}", last_key), 24.0, 36.0, 24.0, KEYBOARD);
        draw_text("type / move mouse / hold head", 24.0, 66.0, 18.0, KEYBOARD);

        next_frame().await;
    }
}
