use egui_macroquad::*;
use macroquad::prelude::*;

fn pixelize(image: &mut Image, pixel_size: i32) {
    let width = image.width() as i32;
    let height = image.height() as i32;

    for y in (0..height).step_by(pixel_size as usize) {
        for x in (0..width).step_by(pixel_size as usize) {
            let sample_idx = ((y * width + x) * 4) as usize;
            if sample_idx + 3 < image.bytes.len() {
                let r = image.bytes[sample_idx];
                let g = image.bytes[sample_idx + 1];
                let b = image.bytes[sample_idx + 2];
                let a = image.bytes[sample_idx + 3];

                for dy in 0..pixel_size {
                    for dx in 0..pixel_size {
                        let nx = x + dx;
                        let ny = y + dy;

                        if nx < width && ny < height {
                            let idx = ((ny * width + nx) * 4) as usize;
                            image.bytes[idx] = r;
                            image.bytes[idx + 1] = g;
                            image.bytes[idx + 2] = b;
                            image.bytes[idx + 3] = a;
                        }
                    }
                }
            }
        }
    }
}

#[macroquad::main("MICROSOFT POWERPOINT PRESENTATION SOFTWARE")]
async fn main() {
    set_fullscreen(true);

    let mut saved_ss: Option<Image> = None;
    loop {
        if is_key_pressed(KeyCode::Escape) {
            return;
        }

        if let Some(ref mut ss) = saved_ss {
            clear_background(BLUE);
            pixelize(ss, 8);
            let texture = Texture2D::from_image(ss);

            // draw_texture(&texture, 20.0, 30.0, WHITE);

            draw_texture_ex(
                &texture,
                0.0,
                0.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(screen_width(), screen_height())),
                    flip_y: true,
                    ..Default::default()
                },
            );
        } else {
            clear_background(PINK);

            draw_line(40.0, 40.0, 100.0, 200.0, 15.0, BLUE);
            draw_rectangle(screen_width() / 2.0 - 60.0, 100.0, 120.0, 60.0, GREEN);

            draw_text("Hello, Macroquad!", 20.0, 20.0, 30.0, DARKGRAY);

            egui_macroquad::ui(|egui_ctx| {
                egui::Window::new("egui boop").show(egui_ctx, |ui| {
                    ui.label("Test");
                });
            });

            egui_macroquad::draw();
        }
        if is_key_pressed(KeyCode::S) {
            saved_ss = Some(get_screen_data());
        }
        next_frame().await
    }
}
