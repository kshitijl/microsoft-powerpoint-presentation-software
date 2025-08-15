use egui_macroquad::*;
use macroquad::prelude::*;

/*
LA theme with gradient as you move across slides
after name is shown, show a centered title at the very top "MICROSOFT POWERPOINT COPYRIGHT (C) ME"
b to create bouncy ball on any slide and when you come back to the slide it's still bouncing around
for each slide have a ring buffer of screenshots where every second a screenshot is taken and put in the ring buffer, then later there'll be a zoomed out slide showing all the slides
game of life slide

*/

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

struct TextInstruction {
    msg: String,
    width: f32,
    height: f32,
    font_size: f32,
    color: Color,
}

struct LaidOutTextInstruction {
    msg: String,
    x: f32,
    y: f32,
    font_size: f32,
    color: Color,
}

struct TextHelper {
    instructions: Vec<TextInstruction>,

    hsizes: Vec<f32>,
}

impl TextHelper {
    fn new() -> Self {
        Self {
            instructions: Vec::new(),
            hsizes: vec![120.0, 90.0, 70.0, 60.0],
        }
    }

    fn centered_text(&mut self, msg: &str, font_size: f32) {
        let text_size = measure_text(msg, None, font_size as _, 1.0);
        self.instructions.push(TextInstruction {
            msg: msg.to_string(),
            width: text_size.width,
            height: text_size.height,
            font_size: font_size,
            color: BLACK,
        });
    }

    fn heading(&mut self, n: usize, msg: &str) {
        self.centered_text(msg, self.hsizes[n - 1]);
    }

    fn h1(&mut self, msg: &str) {
        self.heading(1, msg);
    }
    fn h2(&mut self, msg: &str) {
        self.heading(2, msg);
    }
    fn h3(&mut self, msg: &str) {
        self.heading(3, msg);
    }
    fn h4(&mut self, msg: &str) {
        self.heading(4, msg);
    }

    fn draw(&self) {
        let mut laid_out_instructions: Vec<LaidOutTextInstruction> = vec![];

        let mut total_text_height = 0.0;

        for tt in &self.instructions {
            total_text_height += tt.height;
        }

        let mut current_height = screen_height() / 2. - total_text_height / 2.;

        for tt in &self.instructions {
            laid_out_instructions.push(LaidOutTextInstruction {
                msg: tt.msg.clone(),
                x: screen_width() / 2. - tt.width / 2.,
                y: current_height,
                font_size: tt.font_size,
                color: tt.color,
            });
            current_height += tt.height;
        }

        for tt in laid_out_instructions {
            draw_text(tt.msg.as_str(), tt.x, tt.y, tt.font_size, tt.color);
        }
    }
}

#[macroquad::main("MICROSOFT POWERPOINT PRESENTATION SOFTWARE")]
async fn main() {
    set_fullscreen(true);

    let mut saved_ss: Option<Image> = None;
    let mut slide_number: i32 = 1;

    loop {
        if is_key_pressed(KeyCode::Escape) {
            return;
        }

        if is_key_pressed(KeyCode::Right) {
            slide_number += 1;
        }

        if is_key_pressed(KeyCode::Left) {
            slide_number -= 1;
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
            let mut t = TextHelper::new();
            match slide_number {
                n if n < 0 => {
                    t.h3("haha lol nothing to see here");
                }
                0 => {
                    //
                }
                1 => {
                    t.h1("Welcome to my PRESENTATION hi");
                }
                2 => {
                    t.h3("Last thursday I saw all these cool presentations");
                }
                3 => {
                    t.h3("So I wanted to give a presentation too!");
                }
                4 => {
                    t.h2("BUT");
                }
                5 => {
                    t.h1("OH NO");
                }
                6 => {
                    t.h3("I had:");
                    t.h3("* no project");
                    t.h3("* no slides");
                    t.h3("* no presentation software");
                }
                _otherwise => {
                    // nothing to see here
                }
            }
            t.draw();

            draw_slide_numbers(slide_number);
        }
        if is_key_pressed(KeyCode::S) {
            if saved_ss.is_none() {
                saved_ss = Some(get_screen_data());
            } else {
                saved_ss = None;
            }
        }
        next_frame().await
    }
}
fn draw_slide_numbers(slide_number: i32) {
    let color = match slide_number {
        n if n < 0 => RED,
        0 => DARKGRAY,
        _otherwise => BLUE,
    };
    draw_text(
        format!("SLIDE {}", slide_number).as_str(),
        10.0,
        50.0,
        40.0,
        color,
    );
    draw_text(
        format!("SLIDE {}", slide_number).as_str(),
        10.0,
        screen_height() - 50.0,
        40.0,
        color,
    );
    draw_text(
        format!("SLIDE {}", slide_number).as_str(),
        screen_width() - 200.0,
        50.0,
        40.0,
        color,
    );
    draw_text(
        format!("SLIDE {}", slide_number).as_str(),
        screen_width() - 200.0,
        screen_height() - 50.0,
        40.0,
        color,
    );
}
// fn egui_stuff() {
//     egui_macroquad::ui(|egui_ctx| {
//         egui::Window::new("egui boop").show(egui_ctx, |ui| {
//             ui.label("Test");
//         });
//     });

//     egui_macroquad::draw();
// }
