use macroquad::prelude::*;

const W: f32 = 400.0;
const H: f32 = 600.0;
const GROUND: f32 = 60.0;
const GRAVITY: f32 = 1400.0;
const FLAP: f32 = -420.0;
const PIPE_W: f32 = 60.0;
const GAP: f32 = 150.0;
const SPEED: f32 = 150.0;
const BIRD_X: f32 = 100.0;
const R: f32 = 14.0;

struct Pipe {
    x: f32,
    gap_y: f32,
    scored: bool,
}

#[derive(PartialEq)]
enum State {
    Ready,
    Playing,
    Dead,
}

fn conf() -> Conf {
    Conf {
        window_title: "Flappy Bird".to_owned(),
        window_width: W as i32,
        window_height: H as i32,
        window_resizable: false,
        ..Default::default()
    }
}

fn center_text(text: &str, y: f32, size: f32, color: Color) {
    let d = measure_text(text, None, size as u16, 1.0);
    draw_text(text, (W - d.width) / 2.0, y, size, color);
}

#[macroquad::main(conf)]
async fn main() {
    rand::srand(macroquad::miniquad::date::now() as u64);
    let mut state = State::Ready;
    let (mut y, mut vy) = (H / 2.0, 0.0_f32);
    let mut pipes: Vec<Pipe> = Vec::new();
    let (mut score, mut best) = (0u32, 0u32);
    let mut spawn_t = 0.0_f32;

    loop {
        let dt = get_frame_time().min(0.05);
        let flap = is_key_pressed(KeyCode::Space)
            || is_key_pressed(KeyCode::Up)
            || is_mouse_button_pressed(MouseButton::Left);

        match state {
            State::Ready => {
                y = H / 2.0 + (get_time() as f32 * 4.0).sin() * 8.0;
                if flap {
                    state = State::Playing;
                    vy = FLAP;
                    spawn_t = 1.6;
                }
            }
            State::Playing => {
                if flap {
                    vy = FLAP;
                }
                vy += GRAVITY * dt;
                y += vy * dt;

                spawn_t += dt;
                if spawn_t >= 1.6 {
                    spawn_t = 0.0;
                    pipes.push(Pipe {
                        x: W,
                        gap_y: rand::gen_range(120.0, H - GROUND - 120.0),
                        scored: false,
                    });
                }
                for p in pipes.iter_mut() {
                    p.x -= SPEED * dt;
                    if !p.scored && p.x + PIPE_W < BIRD_X {
                        p.scored = true;
                        score += 1;
                    }
                }
                pipes.retain(|p| p.x + PIPE_W > 0.0);

                let mut hit = y - R < 0.0 || y + R > H - GROUND;
                for p in &pipes {
                    if BIRD_X + R > p.x
                        && BIRD_X - R < p.x + PIPE_W
                        && (y - R < p.gap_y - GAP / 2.0 || y + R > p.gap_y + GAP / 2.0)
                    {
                        hit = true;
                    }
                }
                if hit {
                    state = State::Dead;
                    best = best.max(score);
                }
            }
            State::Dead => {
                if flap {
                    state = State::Ready;
                    y = H / 2.0;
                    vy = 0.0;
                    pipes.clear();
                    score = 0;
                }
            }
        }

        // draw
        clear_background(Color::from_rgba(112, 197, 206, 255));
        let scale = (screen_width() / W).min(screen_height() / H);
        set_camera(&Camera2D {
            zoom: vec2(2.0 * scale / screen_width(), -2.0 * scale / screen_height()),
            target: vec2(W / 2.0, H / 2.0),
            ..Default::default()
        });
        for p in &pipes {
            let green = Color::from_rgba(94, 178, 52, 255);
            let dark = Color::from_rgba(60, 120, 30, 255);
            let top_h = p.gap_y - GAP / 2.0;
            let bot_y = p.gap_y + GAP / 2.0;
            draw_rectangle(p.x, 0.0, PIPE_W, top_h, green);
            draw_rectangle(p.x - 4.0, top_h - 20.0, PIPE_W + 8.0, 20.0, dark);
            draw_rectangle(p.x, bot_y, PIPE_W, H - GROUND - bot_y, green);
            draw_rectangle(p.x - 4.0, bot_y, PIPE_W + 8.0, 20.0, dark);
        }
        draw_rectangle(0.0, H - GROUND, W, GROUND, Color::from_rgba(222, 184, 135, 255));
        draw_rectangle(0.0, H - GROUND, W, 8.0, Color::from_rgba(94, 178, 52, 255));

        let tilt = (vy / 600.0).clamp(-0.5, 1.0);
        draw_circle(BIRD_X, y, R, YELLOW);
        draw_circle_lines(BIRD_X, y, R, 2.0, ORANGE);
        draw_circle(BIRD_X + 6.0, y - 4.0 + tilt * 3.0, 3.5, WHITE);
        draw_circle(BIRD_X + 7.0, y - 4.0 + tilt * 3.0, 1.5, BLACK);
        draw_triangle(
            vec2(BIRD_X + R - 2.0, y),
            vec2(BIRD_X + R + 9.0, y + 3.0 + tilt * 4.0),
            vec2(BIRD_X + R - 2.0, y + 7.0),
            ORANGE,
        );

        if state == State::Playing {
            center_text(&score.to_string(), 80.0, 64.0, WHITE);
        }
        if state == State::Ready {
            center_text("FLAPPY BIRD", 200.0, 48.0, WHITE);
            center_text("Space / Click to flap", 400.0, 28.0, WHITE);
        }
        if state == State::Dead {
            center_text("GAME OVER", 220.0, 52.0, RED);
            center_text(&format!("Score: {}   Best: {}", score, best), 270.0, 30.0, WHITE);
            center_text("Space / Click to retry", 320.0, 26.0, WHITE);
        }

        next_frame().await;
    }
}
