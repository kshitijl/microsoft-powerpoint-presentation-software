use egui_extras;
use egui_macroquad::*;
use macroquad::audio::*;
use macroquad::prelude::*;
use std::collections::HashMap;
use std::sync::LazyLock;

const DEBUG_TEXT_LAYOUT: bool = false;

/*
for each slide have a ring buffer of screenshots where every second a screenshot is taken and put in the ring buffer, then later there'll be a zoomed out slide showing all the slides

supported platforms

blur mouse

lawyer platformer, and if he catches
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
    font_size: f32,
    color: Color,
    dimensions: TextDimensions,
}

struct LaidOutTextInstruction {
    msg: String,
    x: f32,
    y: f32,
    dimensions: TextDimensions,
    font_size: f32,
    color: Color,
}

struct TextHelper<'a> {
    instructions: Vec<TextInstruction>,
    hsizes: Vec<f32>,
    font: &'a Font,
}

impl<'a> TextHelper<'a> {
    fn new(font: &'a Font) -> Self {
        Self {
            instructions: Vec::new(),
            // hsizes: vec![120.0, 90.0, 70.0, 60.0],
            hsizes: vec![90.0, 70.0, 50.0, 40.0, 30.0],
            font: font,
        }
    }

    fn centered_text(&mut self, msg: &str, font_size: f32) {
        let dimensions = measure_text(msg, Some(self.font), font_size as _, 1.0);
        self.instructions.push(TextInstruction {
            msg: msg.to_string(),
            dimensions: dimensions,
            font_size: font_size,
            color: BLACK,
        });
    }

    fn heading(&mut self, n: usize, msg: &str) {
        self.centered_text(msg, self.hsizes[n]);
    }

    fn h0(&mut self, msg: &str) {
        self.heading(0, msg);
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
            total_text_height += tt.dimensions.height;
        }

        let mut current_height = screen_height() / 2. - total_text_height / 2.;

        for tt in &self.instructions {
            laid_out_instructions.push(LaidOutTextInstruction {
                msg: tt.msg.clone(),
                x: screen_width() / 2. - tt.dimensions.width / 2.,
                y: current_height + tt.dimensions.offset_y,
                font_size: tt.font_size,
                color: tt.color,
                dimensions: tt.dimensions,
            });
            current_height += tt.dimensions.height + tt.dimensions.offset_y;
        }

        for tt in laid_out_instructions {
            if DEBUG_TEXT_LAYOUT {
                draw_rectangle(
                    tt.x,
                    tt.y - tt.dimensions.offset_y,
                    tt.dimensions.width,
                    tt.dimensions.height,
                    DARKGRAY,
                );
            }
            draw_text_ex(
                tt.msg.as_str(),
                tt.x,
                tt.y,
                TextParams {
                    font_size: tt.font_size as _,
                    font: Some(self.font),
                    color: tt.color,
                    ..Default::default()
                },
            );
        }
    }
}

struct NamedropSlideState {
    total_time: f32,
    howgreen: f32,
}

impl NamedropSlideState {
    fn new() -> Self {
        Self {
            howgreen: 0.0,
            total_time: 0.0,
        }
    }

    fn get_color(&self) -> Color {
        Color {
            r: LIME.r * self.howgreen + WHITE.r * (1. - self.howgreen),
            g: LIME.g * self.howgreen + WHITE.g * (1. - self.howgreen),
            b: LIME.b * self.howgreen + WHITE.b * (1. - self.howgreen),
            a: LIME.a * self.howgreen + WHITE.a * (1. - self.howgreen),
        }
    }

    fn step(&mut self, delta: f32) {
        self.total_time += delta * 5.0;
        while self.total_time > 2. * std::f32::consts::PI {
            self.total_time -= 2. * std::f32::consts::PI;
        }
        self.howgreen = 0.5 * (f32::sin(self.total_time) + 1.0);
    }
}

fn ch(color: u32) -> Color {
    let r = ((color >> 16) & 0xff) as u8;
    let g = ((color >> 8) & 0xff) as u8;
    let b = (color & 0xff) as u8;
    color_u8!(r, g, b, 255)
}
static LA_THEME_COLORS: LazyLock<Vec<Color>> = LazyLock::new(|| {
    vec![
        ch(0xea369e),
        ch(0xea3e7a),
        ch(0xfdf952),
        ch(0xec6734),
        ch(0xeb5943),
        ch(0xeb4d59),
        ch(0x68ded3),
        ch(0x60cee6),
        ch(0x58bff9),
        ch(0x5fc697),
    ]
});

struct BouncyBallState {
    x: f32,
    y: f32,
    xvel: f32,
    yvel: f32,
    radius: f32,
    color: Color,
}
fn frand() -> f32 {
    return (macroquad::rand::rand() as f32) / (u32::MAX as f32);
}

impl BouncyBallState {
    fn step(&mut self, delta: f32) {
        self.x += delta * self.xvel;
        self.y += delta * self.yvel;
    }

    fn draw(&self) {
        draw_circle(self.x, self.y, self.radius, self.color);
    }

    fn random(x: f32, y: f32) -> Self {
        let xvel = 100.0 + screen_width() * (frand() - 0.5);
        let yvel = 50.0 + 130.0 * (frand() - 0.5);
        let radius = 15.0 + 30.0 * frand();
        let color_idx = macroquad::rand::rand() as usize % LA_THEME_COLORS.len();
        let color = LA_THEME_COLORS[color_idx];
        Self {
            x,
            y,
            xvel,
            yvel,
            radius,
            color,
        }
    }

    fn is_onscreen(&self) -> bool {
        if self.x < -self.radius
            || self.y < -self.radius
            || self.x > screen_width() + self.radius
            || self.y > screen_height() + self.radius
        {
            return false;
        }
        return true;
    }
}
const LIFE_PIXEL_SIZE: usize = 16;

struct GameOfLifeState {
    boards: [Vec<bool>; 2],
    current_idx: usize,
    xsize: usize,
    ysize: usize,
    paused: bool,
}

impl GameOfLifeState {
    fn new() -> Self {
        let xsize = screen_width() as usize / LIFE_PIXEL_SIZE;
        let ysize = screen_height() as usize / LIFE_PIXEL_SIZE;
        let mut boards = [vec![false; xsize * ysize], vec![false; xsize * ysize]];
        let current_idx = 0;
        for x in 0..xsize {
            for y in 0..ysize {
                if macroquad::rand::rand() % 5 == 0 {
                    boards[current_idx][x + y * xsize] = true;
                }
            }
        }

        Self {
            xsize,
            ysize,
            current_idx,
            boards,
            paused: false,
        }
    }

    fn toggle_paused(&mut self) {
        self.paused = !self.paused;
    }

    fn set(&mut self, x: usize, y: usize) {
        if x < self.xsize && y < self.ysize {
            self.boards[self.current_idx][x + y * self.xsize] = true;
        }
    }

    fn is_legal_coordinate(&self, x: isize, y: isize) -> bool {
        if x < 0 || y < 0 || x >= self.xsize as isize || y >= self.ysize as isize {
            return false;
        }

        return true;
    }

    fn num_neighbors(&self, x: usize, y: usize) -> usize {
        let mut answer = 0;
        for dx in -1..2 {
            for dy in -1..2 {
                let neighbor_x: isize = x as isize + dx;
                let neighbor_y: isize = y as isize + dy;
                if dx == 0 && dy == 0 {
                    continue;
                }
                if self.is_legal_coordinate(neighbor_x, neighbor_y) {
                    if self.boards[self.current_idx]
                        [neighbor_x as usize + neighbor_y as usize * self.xsize]
                    {
                        answer += 1;
                    }
                }
            }
        }
        return answer;
    }

    fn step(&mut self) {
        if self.paused {
            return;
        }
        let other_idx = 1 - self.current_idx;
        for x in 0..self.xsize {
            for y in 0..self.ysize {
                let next;

                let n = self.num_neighbors(x, y);

                let cell_is_live = self.boards[self.current_idx][x + y * self.xsize];

                if cell_is_live {
                    if n < 2 {
                        next = false;
                    } else if n == 2 || n == 3 {
                        next = true;
                    } else {
                        next = false;
                    }
                } else {
                    if n == 3 {
                        next = true;
                    } else {
                        next = false;
                    }
                }

                self.boards[other_idx][x + y * self.xsize] = next;
            }
        }

        self.current_idx = other_idx;
    }
    fn draw(&self) {
        for x in 0..self.xsize {
            for y in 0..self.ysize {
                let color = if self.boards[self.current_idx][x + y * self.xsize] {
                    DARKGRAY
                } else {
                    if self.boards[1 - self.current_idx][x + y * self.xsize] {
                        BLUE
                    } else {
                        WHITE
                    }
                };

                draw_rectangle(
                    x as f32 * LIFE_PIXEL_SIZE as f32,
                    y as f32 * LIFE_PIXEL_SIZE as f32,
                    LIFE_PIXEL_SIZE as f32,
                    LIFE_PIXEL_SIZE as f32,
                    color,
                );
            }
        }

        if self.paused {
            draw_text("LIFE IS ON PAUSE", 500., 100., 100., ORANGE);
        }
    }
}

#[derive(Hash, PartialEq, Eq, Copy, Clone)]
enum Sound1 {
    Laser,
    Bye,
    Horror,
    SickTheme,
    CoolTheme,
}

static ALL_SOUNDS: &[Sound1] = &[
    Sound1::Laser,
    Sound1::Bye,
    Sound1::Horror,
    Sound1::SickTheme,
    Sound1::CoolTheme,
];

impl Sound1 {
    fn filename(&self) -> &str {
        match self {
            Sound1::Laser => "./laser.wav",
            Sound1::Bye => "./goodbye.wav",
            Sound1::Horror => "./horror.wav",
            Sound1::SickTheme => "./sick-theme.wav",
            Sound1::CoolTheme => "./cool-theme.wav",
        }
    }
}

struct SoundManager {
    sounds: HashMap<Sound1, Sound>,
    current_music: Option<Sound1>,
    previous_music: Option<Sound1>,
}

impl SoundManager {
    async fn new() -> Self {
        let mut sounds: HashMap<Sound1, Sound> = HashMap::new();
        for file in ALL_SOUNDS {
            sounds.insert(*file, load_sound(file.filename()).await.unwrap());
        }
        Self {
            sounds,
            current_music: None,
            previous_music: None,
        }
    }

    fn play_effect(&self, sound: Sound1) {
        let sound = &self.sounds[&sound];
        play_sound(
            &sound,
            PlaySoundParams {
                looped: false,
                volume: 0.05,
            },
        );
    }

    fn play_music(&mut self, music: Sound1) {
        if self.current_music == Some(music) {
            return;
        }
        if let Some(other_sound) = self.current_music {
            self.previous_music = Some(other_sound);
            stop_sound(&self.sounds[&other_sound]);
        }

        let sound = &self.sounds[&music];
        play_sound(
            &sound,
            PlaySoundParams {
                looped: true,
                volume: 1.,
            },
        );
        self.current_music = Some(music);
    }

    fn play_previous_music(&mut self) {
        if let Some(previous_music) = self.previous_music {
            self.play_music(previous_music);
        }
    }
}

#[macroquad::main("MICROSOFT POWERPOINT PRESENTATION SOFTWARE")]
async fn main() {
    let initial_slide_number = 15;
    set_fullscreen(true);
    macroquad::rand::srand(100);

    // let font = load_ttf_font("/Users/kshitijlauria/Library/Fonts/SourceCodePro-Regular.ttf")
    //     .await
    //     .unwrap();
    let font = load_ttf_font("./CourierPrime-Regular.ttf").await.unwrap();
    let mut sounds: SoundManager = SoundManager::new().await;

    let namedrop_slide_number = 17;

    let mut saved_ss: Option<Image> = None;
    let mut slide_number: i32 = initial_slide_number;
    let mut namedrop_slide_state = NamedropSlideState::new();
    let mut bouncy_balls: HashMap<i32, Vec<BouncyBallState>> = HashMap::new();
    let mut game_of_life: Option<GameOfLifeState> = None;
    let mut num_source_code_windows: HashMap<i32, i32> = HashMap::new();
    let mut balls_enabled = true;
    let mut source_code_font_size = 12.0;
    sounds.play_music(Sound1::Horror);

    loop {
        set_camera(&Camera2D {
            zoom: vec2(2.0 / screen_width(), 2.0 / screen_height()),

            offset: vec2(-1.0, 1.0),
            ..Default::default()
        });
        if is_key_pressed(KeyCode::Escape) {
            return;
        }

        if is_key_pressed(KeyCode::Right) {
            slide_number += 1;
        }

        if is_key_pressed(KeyCode::Left) {
            slide_number -= 1;
        }
        if is_key_pressed(KeyCode::A) {
            balls_enabled = !balls_enabled;
        }
        if is_key_pressed(KeyCode::C) {
            *num_source_code_windows.entry(slide_number).or_insert(0) += 1;
        }
        if is_key_pressed(KeyCode::Equal) {
            source_code_font_size += 4.;
        }
        if is_key_pressed(KeyCode::Minus) {
            source_code_font_size = f32::max(1.0, source_code_font_size - 4.);
        }

        if balls_enabled && (is_key_down(KeyCode::B) || is_mouse_button_down(MouseButton::Left)) {
            let (mouse_x, mouse_y) = mouse_position();
            sounds.play_effect(Sound1::Laser);
            bouncy_balls
                .entry(slide_number)
                .or_default()
                .push(BouncyBallState::random(mouse_x, mouse_y));
        }
        let delta = get_frame_time();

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
            match slide_number {
                n if n < namedrop_slide_number => {
                    clear_background(PINK);
                }
                _otherwise => {
                    clear_background(ORANGE);
                }
            }

            draw_line(
                40.0 + slide_number as f32 * 40.0,
                40.0,
                100.0,
                200.0 + slide_number as f32 * 80.0,
                15.0,
                BLUE,
            );
            let mut t = TextHelper::new(&font);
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
                7 => {
                    t.h3("but i'm a PROGRAMMER");
                }
                8 => {
                    t.h3("so i'm supposed to be efficient and stuff");
                }
                9 => {
                    t.h3("why not solve all THREE problems with ONE solution");
                }
                10 => {
                    t.h3("three problems");
                }
                11 => {
                    t.h3("* no project");
                    t.h3("* no slides");
                    t.h3("* no presentation software");
                }
                12 => {
                    t.h2("one solution");
                }

                13 => {
                    t.h2("three problems");
                }

                14 => {
                    t.h3("* no project");
                    t.h3("* no slides");
                    t.h2("* no presentation software");
                }
                15 => {
                    t.h3("* no project");
                    t.h3("* no slides");
                    t.h1("* no presentation software");
                }
                16 => {
                    t.h3("* no project");
                    t.h3("* no slides");
                    t.h0("* no presentation software");
                }
                17 => {
                    sounds.play_music(Sound1::SickTheme);
                    clear_background(namedrop_slide_state.get_color());
                    t.h3("welcome to");
                    t.h0("MICROSOFT POWERPOINT");
                    t.h0("PRESENTATION SOFTWARE");
                    t.h0("COPYRIGHT (C) 2025 MICROSOFT");

                    namedrop_slide_state.step(delta);
                }
                18 => t.h3("why write your own presentation software?"),
                19 => {
                    if game_of_life.is_none() {
                        game_of_life = Some(GameOfLifeState::new());
                    }
                    let game_of_life = game_of_life.as_mut().unwrap();
                    game_of_life.step();
                    game_of_life.draw();

                    // if is_mouse_button_down(MouseButton::Right) {
                    let (mouse_x, mouse_y) = mouse_position();
                    let (gol_x, gol_y) = (
                        mouse_x as usize / LIFE_PIXEL_SIZE,
                        mouse_y as usize / LIFE_PIXEL_SIZE,
                    );

                    game_of_life.set(gol_x, gol_y);
                    // }

                    if is_key_pressed(KeyCode::Space) {
                        game_of_life.toggle_paused();
                    }
                }
                20 => {
                    t.h4("??? i feel like we need a short name ???");
                }
                21 => {
                    t.h2("how about \"COPYRIGHT?\" idk");
                }

                22 => {
                    t.h1("wait no its POWERPOINT");
                }
                23 => {
                    t.h1("how it works");
                }
                _otherwise => {
                    // nothing to see here
                }
            }

            if let Some(count) = num_source_code_windows.get(&slide_number) {
                draw_source_code_ui(slide_number, *count, source_code_font_size);
            }

            if let Some(balls) = bouncy_balls.get_mut(&slide_number) {
                let mut i = balls.len();
                draw_text(
                    format!("{} balls", balls.len()).as_str(),
                    100.,
                    100.,
                    40.,
                    BLACK,
                );
                while i > 0 {
                    i -= 1;
                    let ball = &mut balls[i];
                    ball.step(delta);
                    ball.draw();

                    if !ball.is_onscreen() {
                        balls.swap_remove(i);
                        sounds.play_effect(Sound1::Bye);
                    }
                }
            }
            if slide_number > namedrop_slide_number {
                draw_mspp_title();
            }
            t.draw();

            draw_slide_numbers(slide_number);
        }
        if is_key_pressed(KeyCode::S) {
            if saved_ss.is_none() {
                saved_ss = Some(get_screen_data());
                sounds.play_music(Sound1::CoolTheme);
            } else {
                saved_ss = None;
                sounds.play_previous_music();
            }
        }
        next_frame().await
    }
}

fn draw_mspp_title() {
    let size = 50.0;
    let color = DARKGRAY;
    let msg = "MICROSOFT POWERPOINT PRESENTATION SOFTWARE";
    let dimensions = measure_text(msg, None, size as _, 1.0);

    draw_text(
        msg,
        screen_width() / 2. - dimensions.width / 2.,
        10.0 + dimensions.height,
        size,
        color,
    );

    let msg = "COPYRIGHT (C) 2025 MICROSOFT";
    let dimensions = measure_text(msg, None, size as _, 1.0);

    draw_text(
        msg,
        screen_width() / 2. - dimensions.width / 2.,
        screen_height() - dimensions.height,
        size,
        color,
    );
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
        format!("{} SLIDE", slide_number).as_str(),
        screen_width() - 200.0,
        50.0,
        40.0,
        color,
    );
    draw_text(
        format!("{} SLIDE", slide_number).as_str(),
        screen_width() - 200.0,
        screen_height() - 50.0,
        40.0,
        color,
    );
}

// lol hi everyone watching this on thursday august 21, 2025 HI!
const TOP_SECRET_POWERPOINT_SOURCE_CODE: &str = include_str!("main.rs");
fn draw_source_code_ui(slide_number: i32, num_source_code_windows: i32, font_size: f32) {
    egui_macroquad::ui(|ctx| {
        ctx.style_mut(|style| style.spacing.scroll = egui::style::ScrollStyle::solid());
        catppuccin_egui::set_theme(&ctx, catppuccin_egui::FRAPPE);
        for i in 0..num_source_code_windows {
            egui::Window::new("POWERPOINT SOURCE CODE (top secret)")
                .id(egui::Id::new(slide_number * 1000 + i))
                .default_pos(egui::pos2((i % 10) as f32 * 100.0, i as f32 * 30.0))
                .vscroll(true)
                .show(ctx, |ui| {
                    egui_extras::syntax_highlighting::code_view_ui(
                        ui,
                        &egui_extras::syntax_highlighting::CodeTheme::dark(font_size),
                        TOP_SECRET_POWERPOINT_SOURCE_CODE,
                        "rs",
                    );
                });
        }
    });

    egui_macroquad::draw();
}
