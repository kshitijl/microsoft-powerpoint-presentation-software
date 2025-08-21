use clap::Parser;
use egui_macroquad::*;
use macroquad::audio::*;
use macroquad::prelude::*;
use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

// lol hi everyone watching this on thursday august 21, 2025 HI!
const TOP_SECRET_POWERPOINT_SOURCE_CODE: &str = include_str!("main.rs");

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

fn random_la_theme_color() -> Color {
    LA_THEME_COLORS[randusize() % LA_THEME_COLORS.len()]
}

struct BouncyBallState {
    // We give them ids so that we can give them a rotation angle based on this
    // identity. If we don't do that, and instead use their index in the vector
    // to set rotation, then when balls leave that vector the ids change and the
    // rotation angle jumps suddenly.
    id: i32,
    x: f32,
    y: f32,
    xvel: f32,
    yvel: f32,
    radius: f32,
    color: Color,
}

const FLASHLIGHT_FRAGMENT_SHADER: &str = r#"#version 100
precision mediump float;

varying vec4 color;
varying vec2 uv;

uniform mediump float iTime;
uniform mediump float mouseX;
uniform mediump float mouseY;
uniform sampler2D Texture;

void main() {
    float distance = length(vec2(uv.x - mouseX, uv.y - mouseY));

    vec4 texColor = texture2D(Texture, uv);
    gl_FragColor = vec4(texColor.rgb * exp(-distance * 4.0), 1.0);
}
"#;

const RIPPLE_FRAGMENT_SHADER: &str = r#"#version 100
precision highp float;

varying vec4 color;
varying vec2 uv;

uniform mediump float iTime;
uniform sampler2D Texture;

void main() {
    float distance = length(vec2(uv.x - 0.5, uv.y - 0.5));
    vec2 rep_uv = uv + (uv - 0.5)*cos(distance*24.0 - iTime*4.0) * 0.03;
    vec4 texColor = texture2D(Texture, rep_uv);

    gl_FragColor = texColor; 
}
"#;

const FLASH_TRANSPARENT_PIXELS_SHADER: &str = r#"#version 100
precision mediump float;

varying vec4 color;
varying vec2 uv;

uniform mediump float iTime;
uniform sampler2D Texture;

void main() {
    vec4 texColor = texture2D(Texture, uv);

    // For a high-alpha pixel, shouldMix = 0
    // For a low-alpha pixel, shouldMix = 1
    float shouldMix = 1.0 - step(0.2, texColor.a);

    // For a high-alpha pixel, mixAmount = 0
    // For a low-alpha pixel, mixAmount varies between 0 and 1 with time.
    float mixAmount = shouldMix * (1.0 + sin(iTime * 5.0)) / 2.0;

    // For a high-alpha pixel, we always want texColor.
    // For a low-alpha pixel, we want to have a varying amount of mixing.
    gl_FragColor = vec4(mix(texColor, color, mixAmount).rgb, 1.0);
}
"#;

const NOOP_VERTEX_SHADER: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;

varying highp vec2 uv;
varying highp vec4 color;

uniform mat4 GameModel;
uniform mat4 Projection;
uniform highp float iTime;

void main() {
    gl_Position = Projection * GameModel * vec4(position, 1.0);
    color = color0 / 255.0;
    uv = texcoord;
}
"#;

const GRAYSCALE_FRAGMENT_SHADER: &str = r#"#version 100
precision mediump float;

varying vec4 color;
varying vec2 uv;

uniform sampler2D Texture;

void main() {
  vec4 texColor = texture2D(Texture, uv);

  // grayscale with standard luminance weights
  float gray = dot(texColor.rgb, vec3(0.299, 0.587, 0.114));
  gl_FragColor = vec4(gray, gray, gray, texColor.a);
}
"#;

const PIXELATE_FRAGMENT_SHADER: &str = r#"#version 100
precision mediump float;

varying vec4 color;
varying vec2 uv;

uniform sampler2D Texture;

void main() {
  float num_pixels_per_side = 100.0;
  vec2 representative_uv = vec2(floor(uv.x*num_pixels_per_side)/num_pixels_per_side, floor(uv.y*num_pixels_per_side)/num_pixels_per_side);

  vec4 texColor = texture2D(Texture, representative_uv);
  gl_FragColor = texColor;
}
"#;

const PIXELATE_TRANSITION_FRAGMENT_SHADER: &str = r#"#version 100
precision mediump float;

const float PI = 3.1415926535897932384626433832795;

varying vec4 color;
varying vec2 uv;

uniform sampler2D Texture;
uniform mediump float effectElapsedFrac;

void main() {
  float num_pixels_per_side = 30.0 + 100.0 * (1.0 + sin(-PI * effectElapsedFrac));
  vec2 representative_uv = vec2(floor(uv.x*num_pixels_per_side)/num_pixels_per_side, floor(uv.y*num_pixels_per_side)/num_pixels_per_side);

  vec4 texColor = texture2D(Texture, representative_uv);
  gl_FragColor = texColor;
}
"#;

const CROSSFADE_TRANSITION_FRAGMENT_SHADER: &str = r#"#version 100
precision mediump float;

const float PI = 3.1415926535897932384626433832795;

const vec4 dissolveColor = vec4(1.0, 1.0, 1.0, 1.0);

varying vec4 color;
varying vec2 uv;

uniform sampler2D Texture;
uniform mediump float effectElapsedFrac;

void main() {
  vec4 color = texture2D(Texture, uv);

  vec2 center = vec2(0.5, 0.5);

  float dist = distance(uv, center);

  float fadeWidth = 1.0 + sin(-PI * effectElapsedFrac);

  float transition = fadeWidth - smoothstep(0.0, fadeWidth, dist);

  vec4 finalColor = mix(dissolveColor, color, transition);

  gl_FragColor = finalColor;
}
"#;

impl BouncyBallState {
    fn step(&mut self, delta: f32) {
        self.x += delta * self.xvel;
        self.y += delta * self.yvel;
    }

    fn draw(&self) {
        draw_circle(self.x, self.y, self.radius, self.color);
    }

    fn random(id: i32, x: f32, y: f32) -> Self {
        let xvel = 100.0 + screen_width() * (frand() - 0.5);
        let yvel = 50.0 + 130.0 * (frand() - 0.5);
        let radius = 15.0 + 30.0 * frand();
        let color_idx = randusize() % LA_THEME_COLORS.len();
        let color = LA_THEME_COLORS[color_idx];
        Self {
            id,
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
        true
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

const DEBUG_TEXT_LAYOUT: bool = false;
struct TextLayouter<'a> {
    instructions: Vec<TextInstruction>,
    hsizes: Vec<f32>,
    font: &'a Font,
}

impl<'a> TextLayouter<'a> {
    fn new(font: &'a Font) -> Self {
        Self {
            instructions: Vec::new(),
            // hsizes: vec![120.0, 90.0, 70.0, 60.0],
            hsizes: vec![90.0, 70.0, 50.0, 40.0, 30.0],
            font,
        }
    }

    fn centered_text(&mut self, msg: &str, font_size: f32) {
        let dimensions = measure_text(msg, Some(self.font), font_size as _, 1.0);
        self.instructions.push(TextInstruction {
            msg: msg.to_string(),
            dimensions,
            font_size,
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
                &tt.msg,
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

fn ch(color: u32) -> Color {
    let r = ((color >> 16) & 0xff) as u8;
    let g = ((color >> 8) & 0xff) as u8;
    let b = (color & 0xff) as u8;
    color_u8!(r, g, b, 255)
}

fn mqrand() -> u32 {
    macroquad::rand::rand()
}

fn randusize() -> usize {
    mqrand() as usize
}

fn randf32() -> f32 {
    mqrand() as f32
}

fn frand() -> f32 {
    randf32() / (u32::MAX as f32)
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
                if mqrand() % 5 == 0 {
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

        true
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
                if self.is_legal_coordinate(neighbor_x, neighbor_y)
                    && self.boards[self.current_idx]
                        [neighbor_x as usize + neighbor_y as usize * self.xsize]
                {
                    answer += 1;
                }
            }
        }
        answer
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
                    } else {
                        next = n == 2 || n == 3;
                    }
                } else {
                    next = n == 3;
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
                } else if self.boards[1 - self.current_idx][x + y * self.xsize] {
                    BLUE
                } else {
                    BLANK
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
            TextBox {
                pos: vec2(500.0, 130.0),
                text: "LIFE IS ON PAUSE".to_string(),
                color: ORANGE,
                font_size: 100.0,
            }
            .draw(None);
        }
    }
}

#[derive(Hash, PartialEq, Eq, Copy, Clone)]
enum Sound1 {
    Alert,
    Bubbles,
    Bye,
    CoolTheme,
    DunDunDun,
    Horror,
    HoustonProblem,
    IChooseYou,
    Laser,
    Lofi,
    SickTheme,
    ThatsMyFavorite,
    WhatsYourFavoriteAminal,
    Wii,
}

static ALL_SOUNDS: &[Sound1] = &[
    Sound1::Alert,
    Sound1::Bubbles,
    Sound1::Bye,
    Sound1::CoolTheme,
    Sound1::DunDunDun,
    Sound1::Horror,
    Sound1::HoustonProblem,
    Sound1::IChooseYou,
    Sound1::Laser,
    Sound1::Lofi,
    Sound1::SickTheme,
    Sound1::ThatsMyFavorite,
    Sound1::WhatsYourFavoriteAminal,
    Sound1::Wii,
];

impl Sound1 {
    fn filename(&self) -> &str {
        match self {
            Sound1::Alert => "./assets/alert.wav",
            Sound1::Bubbles => "./assets/bubbles.wav",
            Sound1::Bye => "./assets/goodbye.wav",
            Sound1::CoolTheme => "./assets/cool-theme.wav",
            Sound1::DunDunDun => "./assets/dun-dun-dun.wav",
            Sound1::Horror => "./assets/horror.wav",
            Sound1::HoustonProblem => "./assets/houston-problem.wav",
            Sound1::IChooseYou => "./assets/project-pat-i-choose-you.wav",
            Sound1::Laser => "./assets/laser.wav",
            Sound1::Lofi => "./assets/lofi.wav",
            Sound1::SickTheme => "./assets/sick-theme.wav",
            Sound1::ThatsMyFavorite => "./assets/thats-my-favorite.wav",
            Sound1::WhatsYourFavoriteAminal => "./assets/whats-your-favorite-aminal.wav",
            Sound1::Wii => "./assets/wii.wav",
        }
    }
}

struct SoundManager {
    sounds: HashMap<Sound1, Sound>,
    current_music: Option<Sound1>,
    previous_music: Option<Sound1>,
    muted: bool,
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
            muted: false,
        }
    }

    fn toggle_mute(&mut self) {
        self.muted = !self.muted;

        if self.muted {
            for (_, sound) in self.sounds.iter() {
                set_sound_volume(sound, 0.0);
            }
        } else {
            for (_, sound) in self.sounds.iter() {
                // TODO remember previous volume for this sound. In reality
                // to do this really right we'd need to know all the sounds in
                // flight, including copies of the same sound.  But for now this
                // is fine.
                set_sound_volume(sound, 1.0);
            }
        }
    }

    fn play_effect_ex(&self, sound: Sound1, volume: f32) {
        let sound = &self.sounds[&sound];

        let volume = if self.muted { 0.0 } else { volume };
        play_sound(
            sound,
            PlaySoundParams {
                looped: false,
                volume,
            },
        );
    }

    fn play_effect(&self, sound: Sound1) {
        self.play_effect_ex(sound, 0.05);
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

        let volume = if self.muted { 0.0 } else { 1.0 };
        play_sound(
            sound,
            PlaySoundParams {
                looped: true,
                volume,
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

const MAX_SHOTS_PER_SLIDE: usize = 10;
const TAKE_SHOT_EVERY_N_SECS: f64 = 0.8;
const SHOW_NEXT_SHOT_EVERY_N_SECS: f64 = 0.3;

struct SlideScreenshotState {
    textures: Vec<Texture2D>,
    currently_showing: usize,
    last_moved_forward_at: f64,
    place_next_shot_at_idx: usize,
    time_of_last_shot: f64,
}

impl SlideScreenshotState {
    fn new() -> Self {
        Self {
            textures: Vec::new(),
            currently_showing: 0,
            place_next_shot_at_idx: 0,
            last_moved_forward_at: 0.0,
            time_of_last_shot: 0.0,
        }
    }

    fn add_shot(&mut self, tex: Texture2D, current_time: f64) {
        assert!(self.textures.len() <= MAX_SHOTS_PER_SLIDE);
        if self.place_next_shot_at_idx >= self.textures.len() {
            self.textures.push(tex);
        } else {
            self.textures[self.place_next_shot_at_idx] = tex;
        }
        self.place_next_shot_at_idx = (self.place_next_shot_at_idx + 1) % MAX_SHOTS_PER_SLIDE;
        self.time_of_last_shot = current_time;
    }

    fn should_take_shot(&self, current_time: f64) -> bool {
        current_time > self.time_of_last_shot + TAKE_SHOT_EVERY_N_SECS
    }

    fn advance_time(&mut self, current_time: f64) {
        if current_time > self.last_moved_forward_at + SHOW_NEXT_SHOT_EVERY_N_SECS {
            self.last_moved_forward_at = current_time;
            self.currently_showing = (self.currently_showing + 1) % self.textures.len();
        }
    }

    fn current_texture(&self) -> &Texture2D {
        &self.textures[self.currently_showing]
    }
}

struct ScreenshotManager {
    shots_by_slide: BTreeMap<i32, SlideScreenshotState>,
    scale_shots_by: f32,
    x_offset: f32,
    y_offset: f32,
}

impl ScreenshotManager {
    fn new() -> Self {
        Self {
            shots_by_slide: BTreeMap::new(),
            scale_shots_by: 6.0,
            x_offset: 0.0,
            y_offset: 0.0,
        }
    }

    fn take(&mut self, slide_number: i32, current_time: f64) {
        let shot_state = self
            .shots_by_slide
            .entry(slide_number)
            .or_insert_with(SlideScreenshotState::new);

        if shot_state.should_take_shot(current_time) {
            let shot = get_screen_data();
            let texture = Texture2D::from_image(&shot);
            shot_state.add_shot(texture, current_time);
        }
    }

    fn advance_time(&mut self, current_time: f64) {
        for slide_state in self.shots_by_slide.values_mut() {
            slide_state.advance_time(current_time);
        }
    }

    fn draw(&self) {
        let num_columns = 5;
        let shot_width = screen_width() / self.scale_shots_by;
        let shot_height = screen_height() / self.scale_shots_by;

        let initial_x = 10.0 - self.x_offset;
        let initial_y = 10.0 - self.y_offset;

        let mut current_x = initial_x;
        let mut current_y = initial_y;
        let padding_x = 20.0;
        let padding_y = 20.0;
        let number_font_size = 30.0;

        let mut column = 1;
        let text_dimensions = measure_text("20", None, number_font_size as _, 1.0);

        for (slide_number, slide_state) in self.shots_by_slide.iter() {
            if slide_state.textures.is_empty() {
                continue;
            }

            draw_texture_ex(
                slide_state.current_texture(),
                current_x,
                current_y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(shot_width, shot_height)),
                    flip_y: true,
                    ..Default::default()
                },
            );
            draw_text(
                &format!("{}", slide_number),
                current_x,
                current_y + shot_height - text_dimensions.height / 2.,
                30.0,
                BLACK,
            );

            current_x += shot_width + padding_x;
            if column >= num_columns {
                current_x = initial_x;
                current_y += shot_height + padding_y;
                column = 1;
            } else {
                column += 1;
            }
        }
    }
}

struct EguiState {
    num_source_code_windows: HashMap<i32, i32>,
    show_bg_color_selector: bool,
    source_code_font_size: f32,
    show_cursor: bool,
}

impl EguiState {
    fn new() -> Self {
        Self {
            num_source_code_windows: HashMap::new(),
            show_bg_color_selector: false,
            source_code_font_size: 12.0,
            show_cursor: true,
        }
    }

    fn add_new_code_window(&mut self, slide_number: i32) {
        *self
            .num_source_code_windows
            .entry(slide_number)
            .or_insert(0) += 1;
    }

    fn draw(
        &mut self,
        slide_number: i32,
        bg_color: &mut HashMap<i32, Color>,
        sounds: &SoundManager,
    ) {
        let color_names = [
            ("PINK", PINK),
            ("RED", RED),
            ("ORANGE", ORANGE),
            ("YELLOW", YELLOW),
            ("BLUE", BLUE),
            ("WHITE", WHITE),
            ("DARK GRAY", DARKGRAY),
        ];

        egui_macroquad::ui(|ctx| {
            ctx.style_mut(|style| style.spacing.scroll = egui::style::ScrollStyle::solid());

            if self.show_bg_color_selector {
                egui::Window::new("FAVORITE COLOR")
                    .default_pos(egui::pos2(150.0, 100.0))
                    .show(ctx, |ui| {
                        ui.spacing_mut().button_padding = egui::Vec2::new(20.0, 10.0);
                        ui.spacing_mut().item_spacing = egui::Vec2::new(10.0, 10.0);
                        ui.horizontal_wrapped(|ui| {
                            for (name, color) in color_names {
                                if ui.button(name).clicked() {
                                    bg_color.insert(slide_number, color);
                                    sounds.play_effect_ex(Sound1::ThatsMyFavorite, 1.0);
                                }
                            }
                        });

                        if ui
                            .button(egui::RichText::new("goodbye please").size(50.0).strong())
                            .clicked()
                        {
                            self.show_bg_color_selector = false;
                        }
                    });
            }

            if let Some(num_source_code_windows) = self.num_source_code_windows.get(&slide_number) {
                for i in 0..*num_source_code_windows {
                    egui::Window::new("POWERPOINT SOURCE CODE (top secret)")
                        .id(egui::Id::new(slide_number * 1000 + i))
                        .default_pos(egui::pos2((i % 10) as f32 * 100.0, i as f32 * 30.0))
                        .vscroll(true)
                        .show(ctx, |ui| {
                            egui_extras::syntax_highlighting::code_view_ui(
                                ui,
                                &egui_extras::syntax_highlighting::CodeTheme::dark(
                                    self.source_code_font_size,
                                ),
                                TOP_SECRET_POWERPOINT_SOURCE_CODE,
                                "rs",
                            );
                        });
                }
            }

            // This needs to be after the call to `code_view_ui`, otherwise it
            // will get ignored and a cursor will be shown when on top of the
            // code view.
            if !self.show_cursor {
                ctx.set_cursor_icon(egui::CursorIcon::None);
            }
        });

        egui_macroquad::draw();
    }
}
struct TextBox {
    pos: Vec2,
    text: String,
    color: Color,
    font_size: f32,
}

impl TextBox {
    fn draw(&self, border_color: Option<Color>) -> bool {
        let (x1, y1, x2, y2);
        let dimensions = measure_text(&self.text, None, self.font_size as _, 1.0);
        if let Some(border_color) = border_color {
            let thicc = 8.;
            x1 = self.pos.x - thicc;
            y1 = self.pos.y - dimensions.offset_y / 2. - thicc;

            draw_rectangle(
                x1,
                y1,
                dimensions.width + 2. * thicc,
                dimensions.height + 2. * thicc,
                border_color,
            );

            x2 = x1 + dimensions.width + 2. * thicc;
            y2 = y1 + dimensions.height + 2. * thicc;
        } else {
            x1 = self.pos.x;
            y1 = self.pos.y - dimensions.offset_y / 2.;
            x2 = x1 + dimensions.width;
            y2 = y1 + dimensions.height;
        }
        draw_rectangle(
            self.pos.x,
            self.pos.y - dimensions.offset_y / 2.,
            dimensions.width,
            dimensions.height,
            DARKGRAY,
        );
        draw_text(
            &self.text,
            self.pos.x,
            self.pos.y + dimensions.offset_y / 2.,
            self.font_size,
            self.color,
        );
        let (mx, my) = mouse_position();

        // TODO try to do proper click detection rather than just mouse button
        // down on this one. when shooting balls this becomes a problem.
        mx > x1 && mx < x2 && my > y1 && my < y2 && is_mouse_button_down(MouseButton::Left)
    }
}

struct EditableTextBox {
    has_not_been_edited_yet: bool,
    b: TextBox,
}
struct SlideOverlay {
    text_boxes: Vec<EditableTextBox>,
}

impl SlideOverlay {
    fn new() -> Self {
        Self {
            text_boxes: Vec::new(),
        }
    }
}

#[derive(Copy, Clone)]
struct EditTarget {
    slide_number: i32,
    box_number: usize,
}

struct EditableTextBoxes {
    overlay_by_slide: HashMap<i32, SlideOverlay>,
    currently_editing: Option<EditTarget>,
    default_texts: Vec<String>,
    next_default_text_idx: usize,
}

fn is_printable(ch: char) -> bool {
    ch.is_alphabetic() || ch.is_numeric() || ch.is_ascii_punctuation() || ch == ' '
}

impl EditableTextBoxes {
    fn new() -> Self {
        Self {
            overlay_by_slide: HashMap::new(),
            currently_editing: None,
            default_texts: ["WAHOO!!", "MISROSOFT", "oops", "hi lol"]
                .iter()
                .map(|x| x.to_string())
                .collect(),
            next_default_text_idx: 0,
        }
    }

    fn start_text_box(&mut self, slide_number: i32, pos: Vec2) {
        let slide_overlay = self
            .overlay_by_slide
            .entry(slide_number)
            .or_insert_with(SlideOverlay::new);

        slide_overlay.text_boxes.push(EditableTextBox {
            has_not_been_edited_yet: true,
            b: TextBox {
                pos,
                text: self.default_texts[self.next_default_text_idx % self.default_texts.len()]
                    .clone(),
                color: random_la_theme_color(),
                font_size: 60.0,
            },
        });
        self.next_default_text_idx += 1;

        self.currently_editing = Some(EditTarget {
            slide_number,
            box_number: slide_overlay.text_boxes.len() - 1,
        });
    }

    fn get_currently_editing(&mut self) -> Option<&mut EditableTextBox> {
        if self.is_currently_editing() {
            let editing = self.currently_editing.unwrap();
            let text_box = &mut self
                .overlay_by_slide
                .get_mut(&editing.slide_number)
                .unwrap()
                .text_boxes[editing.box_number];

            return Some(text_box);
        }

        None
    }

    fn user_typed(&mut self, ch: char) {
        if let Some(text_box) = self.get_currently_editing() {
            if ch == '\x08' || ch == '\x7f' {
                text_box.b.text.pop();
            } else if is_printable(ch) {
                if text_box.has_not_been_edited_yet {
                    text_box.b.text = String::new();
                    text_box.has_not_been_edited_yet = false;
                }
                text_box.b.text.push(ch);
            }
        }
    }

    fn is_currently_editing(&self) -> bool {
        self.currently_editing.is_some()
    }

    fn draw_mode_indicator(&self) {
        if self.is_currently_editing() {
            TextBox {
                pos: vec2(10., screen_height() - 50.0),
                text: "INSERT MODE".to_string(),
                color: ORANGE,
                font_size: 100.0,
            }
            .draw(None);
        }
    }
    fn draw(&mut self, slide_number: i32, sounds: &SoundManager) {
        self.draw_mode_indicator();
        if let Some(slide_overlay) = self.overlay_by_slide.get(&slide_number) {
            for (idx, text_box) in slide_overlay.text_boxes.iter().enumerate() {
                let mut currently_editing_this_one = false;
                if let Some(currently_editing) = self.currently_editing
                    && currently_editing.slide_number == slide_number
                    && currently_editing.box_number == idx
                {
                    currently_editing_this_one = true;
                }

                let border_color = if currently_editing_this_one {
                    Some(ORANGE)
                } else {
                    None
                };

                let this_one_is_clicked = text_box.b.draw(border_color);

                if this_one_is_clicked && !currently_editing_this_one {
                    self.currently_editing = Some(EditTarget {
                        slide_number,
                        box_number: idx,
                    });

                    // TODO don't play this multiple times when mouse overlaps multiple boxes
                    sounds.play_effect_ex(Sound1::Alert, 1.0);
                }
            }
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq)]
enum FullscreenEffect {
    Pixelate,
    Grayscale,
    Ripple,
    Flashlight,
    FlashTransparentPixels,
}

fn load_fullscreen_effect(fragment_shader: &str) -> Material {
    load_material(
        ShaderSource::Glsl {
            vertex: NOOP_VERTEX_SHADER,
            fragment: fragment_shader,
        },
        MaterialParams {
            uniforms: vec![
                UniformDesc::new("iTime", UniformType::Float1),
                UniformDesc::new("GameModel", UniformType::Mat4),
                UniformDesc::new("mouseX", UniformType::Float1),
                UniformDesc::new("mouseY", UniformType::Float1),
                // I guess we could pass in material-specific additional
                // uniforms so that materials only have the uniforms they need.
                // But for now it's probably fine for all materials to have the
                // union of all uniforms needed by any shader.
                UniformDesc::new("effectElapsedFrac", UniformType::Float1),
            ],
            pipeline_params: PipelineParams {
                depth_test: miniquad::Comparison::Less,
                depth_write: true,
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .unwrap()
}

#[derive(Copy, Clone)]
enum TransitionEffect {
    Pixelate,
    Crossfade,
}

struct Transition {
    effect: TransitionEffect,
    elapsed_fraction: f32,
}

enum SlideState {
    OnSlide(i32),
    Transitioning {
        from: i32,
        to: i32,
        time_transition_started: f64,
        effect: TransitionEffect,
    },
}

struct SlideNumberManager {
    state: SlideState,
    current_time: f64,
}

const NAMEDROP_SLIDE: i32 = 17;
const GAME_OF_LIFE_SLIDE: i32 = 19;
const RECAP_SLIDE: i32 = 26;
const BTS_3D_SLIDE: i32 = 29;
const FIRST_THANK_YOU_SLIDE: i32 = 30;
const MEGHNA_SLIDE: i32 = 36;

const TOTAL_TRANSITION_TIME_IN_SECS: f64 = 0.5;
impl SlideNumberManager {
    fn new(start_at_slide: i32) -> Self {
        Self {
            state: SlideState::OnSlide(start_at_slide),
            current_time: 0.0,
        }
    }

    fn get_current_slide(&self) -> i32 {
        match self.state {
            SlideState::OnSlide(s) => s,
            SlideState::Transitioning {
                from,
                to,
                time_transition_started,
                effect: _,
            } => {
                let elapsed = self.current_time - time_transition_started;
                if elapsed <= TOTAL_TRANSITION_TIME_IN_SECS / 2.0 {
                    from
                } else {
                    to
                }
            }
        }
    }

    fn goto_slide(&mut self, target: i32, sounds: &SoundManager) {
        match self.state {
            SlideState::OnSlide(current) => {
                if target <= 21 || target >= FIRST_THANK_YOU_SLIDE {
                    self.state = SlideState::OnSlide(target)
                } else {
                    sounds.play_effect_ex(Sound1::Bubbles, 1.0);

                    let effect = if target % 2 == 0 {
                        TransitionEffect::Pixelate
                    } else {
                        TransitionEffect::Crossfade
                    };

                    self.state = SlideState::Transitioning {
                        from: current,
                        to: target,
                        time_transition_started: self.current_time,
                        effect,
                    }
                }
            }
            SlideState::Transitioning { .. } => {
                // do nothing
            }
        }
    }

    fn advance_time(&mut self, current_time: f64) {
        self.current_time = current_time;
        match self.state {
            SlideState::OnSlide(_) => {
                // do nothing
            }
            SlideState::Transitioning {
                from: _,
                to,
                time_transition_started,
                effect: _,
            } => {
                let elapsed = self.current_time - time_transition_started;
                if elapsed >= TOTAL_TRANSITION_TIME_IN_SECS {
                    self.state = SlideState::OnSlide(to);
                }
            }
        }
    }

    fn fullscreen_effect(&self) -> Option<Transition> {
        match self.state {
            SlideState::OnSlide(_) => None,
            SlideState::Transitioning {
                from: _,
                to: _,
                time_transition_started,
                effect,
            } => {
                let elapsed_time = (self.current_time - time_transition_started) as f32;
                let elapsed_fraction = elapsed_time / TOTAL_TRANSITION_TIME_IN_SECS as f32;

                Some(Transition {
                    effect,
                    elapsed_fraction,
                })
            }
        }
    }
}

#[derive(Parser, Debug)]
#[command(name = "mspp")]
#[command(about = "Microsoft PowerPoint Presentation Software Copyright (C) 2025 Microsoft")]
struct Args {
    /// Mute sound at startup (press M to toggle mute during the slideshow)
    #[arg(short, long)]
    muted: bool,

    /// Initial slide
    #[arg(short, long, default_value = "1")]
    start_at_slide: i32,

    /// Presentation length, in seconds
    #[arg(short, long, default_value = "300")]
    presentation_length_in_secs: u32,

    /// Windowed mode instead of fullscreen
    #[arg(short, long)]
    windowed: bool,

    /// Draw current FPS
    #[arg(short, long)]
    draw_fps: bool,
}

#[macroquad::main("MICROSOFT POWERPOINT PRESENTATION SOFTWARE")]
async fn main() {
    let args = Args::parse();

    let should_fullscreen = !args.windowed;
    if should_fullscreen {
        set_fullscreen(true);
    }
    macroquad::rand::srand(100);

    let font = load_ttf_font("./assets/CourierPrime-Regular.ttf")
        .await
        .unwrap();
    let mut sounds: SoundManager = SoundManager::new().await;
    if args.muted {
        sounds.muted = true;
    }

    let ripple_material = load_fullscreen_effect(RIPPLE_FRAGMENT_SHADER);
    let flashlight_material = load_fullscreen_effect(FLASHLIGHT_FRAGMENT_SHADER);
    let flash_transparent_pixels_material = load_fullscreen_effect(FLASH_TRANSPARENT_PIXELS_SHADER);
    let grayscale_material = load_fullscreen_effect(GRAYSCALE_FRAGMENT_SHADER);
    let pixelate_material = load_fullscreen_effect(PIXELATE_FRAGMENT_SHADER);
    let pixelate_transition_material = load_fullscreen_effect(PIXELATE_TRANSITION_FRAGMENT_SHADER);
    let crossfade_transition_material =
        load_fullscreen_effect(CROSSFADE_TRANSITION_FRAGMENT_SHADER);

    let mut saved_ss: Option<Image> = None;
    let mut bouncy_balls: HashMap<i32, Vec<BouncyBallState>> = HashMap::new();
    let mut game_of_life: Option<GameOfLifeState> = None;
    let mut screenshots = ScreenshotManager::new();
    let mut egui_stuff = EguiState::new();
    let mut bg_color: HashMap<i32, Color> = HashMap::new();
    let mut balls_enabled = true;
    let mut text_boxes = EditableTextBoxes::new();
    let mut current_effect: Option<FullscreenEffect> = None;
    let mut slide_changer = SlideNumberManager::new(args.start_at_slide);
    let mut cubes = CubesState::new();
    let mut last_frame_slide = 0;
    let mut current_render_target = render_target(screen_width() as u32, screen_height() as u32);
    let heart = load_texture("./assets/heart-emoji.png").await.unwrap();
    let mut timeleft = TimeLeftDisplay::new(args.presentation_length_in_secs).await;
    let mut next_ball_id: i32 = 0;
    let stars = load_texture("./assets/hubble-stars.png").await.unwrap();

    sounds.play_music(Sound1::Lofi);

    bg_color.insert(GAME_OF_LIFE_SLIDE, WHITE);
    bg_color.insert(RECAP_SLIDE, WHITE);
    bg_color.insert(MEGHNA_SLIDE, WHITE);
    bg_color.insert(BTS_3D_SLIDE, LA_THEME_COLORS[0]);
    bg_color.insert(NAMEDROP_SLIDE, color_u8!(255, 255, 255, 0));

    loop {
        let delta = get_frame_time();
        let current_time = get_time();
        slide_changer.advance_time(current_time);
        let slide_number = slide_changer.get_current_slide();
        let slide_changed = slide_number != last_frame_slide;
        last_frame_slide = slide_number;

        let mut color_for_fullscreen_effect_fragment_shader = WHITE;

        if !text_boxes.is_currently_editing() {
            if is_key_pressed(KeyCode::Right) {
                slide_changer.goto_slide(slide_number + 1, &sounds);
            }

            if is_key_pressed(KeyCode::Left) {
                slide_changer.goto_slide(slide_number - 1, &sounds);
            }
            if is_key_pressed(KeyCode::E) {
                balls_enabled = !balls_enabled;
            }
            if is_key_pressed(KeyCode::P) {
                timeleft.reset(current_time);
            }
            if is_key_pressed(KeyCode::C) {
                sounds.play_effect_ex(Sound1::DunDunDun, 0.7);
                egui_stuff.add_new_code_window(slide_number);
            }

            if is_key_pressed(KeyCode::M) {
                sounds.toggle_mute();
            }

            if is_key_pressed(KeyCode::Key1) {
                current_effect = None;
                show_mouse(true);
                egui_stuff.show_cursor = true;
            }
            if is_key_pressed(KeyCode::Key2) {
                current_effect = Some(FullscreenEffect::Pixelate);
            }
            if is_key_pressed(KeyCode::Key3) {
                current_effect = Some(FullscreenEffect::Ripple);
            }
            if is_key_pressed(KeyCode::Key4) {
                show_mouse(false);
                egui_stuff.show_cursor = false;

                current_effect = Some(FullscreenEffect::Flashlight);
            }
            if is_key_pressed(KeyCode::Key5) {
                current_effect = Some(FullscreenEffect::Grayscale);
            }

            if current_effect == Some(FullscreenEffect::Flashlight) {
                // Work around a macOS weird thing: when the mouse is not being
                // shown, moving it all the way left to where my macOS taskbar
                // is will re-show the cursor. At that point, simply calling
                // `show_mouse(false)` won't un-show it again. But calling
                // `show_mouse(true)` followed by `show_mouse(false)` does the
                // job. Oh well.
                let (mx, _my) = mouse_position();
                if mx / screen_width() < 0.1 {
                    show_mouse(true);
                    show_mouse(false);
                }
            }

            if is_key_pressed(KeyCode::I) || is_mouse_button_pressed(MouseButton::Right) {
                sounds.play_effect_ex(Sound1::Alert, 1.0);
                let (x, y) = mouse_position();
                text_boxes.start_text_box(slide_number, vec2(x, y));

                while get_char_pressed().is_some() {
                    // consume the I that was just pressed
                }
            }

            // The binding to B is because sometimes in fullscreen the
            // `is_mouse_button_down` doesn't work. I'm not sure why. It might
            // be because of Aerospace.
            if balls_enabled && (is_key_down(KeyCode::B) || is_mouse_button_down(MouseButton::Left))
            {
                let (mouse_x, mouse_y) = mouse_position();
                sounds.play_effect(Sound1::Laser);
                bouncy_balls
                    .entry(slide_number)
                    .or_default()
                    .push(BouncyBallState::random(next_ball_id, mouse_x, mouse_y));
                next_ball_id += 1;
            }
        } else if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Enter) {
            text_boxes.currently_editing = None;
        } else {
            while let Some(ch) = get_char_pressed() {
                text_boxes.user_typed(ch);
            }
        }

        if let Some(ref mut ss) = saved_ss {
            clear_background(BLUE);
            pixelize(ss, 8);
            let texture = Texture2D::from_image(ss);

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
            if current_render_target.texture.width() != screen_width()
                || current_render_target.texture.height() != screen_height()
            {
                println!(
                    "remaking render target. old: {} {}. new: {} {}",
                    current_render_target.texture.width(),
                    current_render_target.texture.height(),
                    screen_width(),
                    screen_height()
                );
                current_render_target =
                    render_target(screen_width() as u32, screen_height() as u32);
            }
            let color = bg_color
                .entry(slide_number)
                .or_insert_with(random_la_theme_color);
            clear_background(*color);

            draw_line(
                40.0 + slide_number as f32 * 40.0,
                40.0,
                100.0,
                200.0 + slide_number as f32 * 80.0,
                15.0,
                BLUE,
            );
            let mut t = TextLayouter::new(&font);
            let mut should_draw_cubes = false;
            match slide_number {
                n if n < 0 => {
                    t.h3("haha lol nothing to see here");
                }
                0 => {
                    //
                }
                1 => {
                    t.h1("Welcome to my PRESENTATION hi");
                    t.h4("my name is Lauria");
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
                    // say: I didn't really HAVE anything to present.
                    t.h1("OH NO");
                }
                6 => {
                    // say: no project, no sldies. i didn't even have
                    // presentation software that i liked. HMMMM. what if.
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
                    // say: so of course I wrote THIS
                    current_effect = None;

                    t.h3("* no project");
                    t.h3("* no slides");
                    t.h0("* no presentation software");
                }
                17 => {
                    assert!(slide_number == NAMEDROP_SLIDE);

                    sounds.play_music(Sound1::SickTheme);
                    current_effect = Some(FullscreenEffect::FlashTransparentPixels);
                    color_for_fullscreen_effect_fragment_shader = LIME;

                    // say the full name of the software
                    t.h3("welcome to");
                    t.h0("MICROSOFT POWERPOINT");
                    t.h0("PRESENTATION SOFTWARE");
                    t.h0("COPYRIGHT (C) 2025 MICROSOFT");
                }
                18 => {
                    current_effect = None;

                    // say: why write your own presentation software?
                    t.h1("WHY?");
                    // say: well, so you can do *that*. and click to make bouncy
                    // balls appear.
                }
                19 => {
                    assert!(slide_number == GAME_OF_LIFE_SLIDE);

                    // say: or so you can embed the game of life.

                    if game_of_life.is_none() {
                        game_of_life = Some(GameOfLifeState::new());
                    }
                    let game_of_life = game_of_life.as_mut().unwrap();
                    game_of_life.step();
                    game_of_life.draw();

                    let (mouse_x, mouse_y) = mouse_position();
                    let (gol_x, gol_y) = (
                        mouse_x as usize / LIFE_PIXEL_SIZE,
                        mouse_y as usize / LIFE_PIXEL_SIZE,
                    );

                    game_of_life.set(gol_x, gol_y);
                    if !text_boxes.is_currently_editing() && is_key_pressed(KeyCode::Space) {
                        game_of_life.toggle_paused();
                    }
                }
                20 => {
                    if slide_changed {
                        sounds.play_effect_ex(Sound1::HoustonProblem, 1.0);
                    }
                    t.h4("??? i feel like we need a short name ???");
                }

                21 => {
                    // say: but will i get into trouble with lawyers? uh oh
                    // lemme cover this up. then right-click or press I to make
                    // text boxes appear.
                    t.h1("how about POWERPOINT");
                }
                22 => {
                    t.h1("how does it work???");
                }
                23 => {
                    // press C to get a code window.

                    // say: this is TOP SECRET! in fact, i'm nervous having it
                    // up on the screen like this. press 4 to go into flashlight
                    // mode.
                    t.h0("are you ready to find out?");
                }
                24 => {
                    // say: if something is very important to you, you should
                    // have lots of copies of it.
                    t.h2("powerpoint source code is very");
                    t.h2("important for me");
                }
                25 => {
                    t.h3("hmm ok that was a lot of slides");
                }
                26 => {
                    assert!(slide_number == RECAP_SLIDE);
                    if slide_changed {
                        sounds.play_music(Sound1::Wii);
                    }

                    if !text_boxes.is_currently_editing() {
                        let scale = 1.5;
                        if is_key_down(KeyCode::Up) {
                            screenshots.y_offset -= 7.0;
                        }
                        if is_key_down(KeyCode::Down) {
                            screenshots.y_offset += 7.0;
                        }

                        if is_key_pressed(KeyCode::Equal) {
                            screenshots.scale_shots_by /= scale;
                            screenshots.x_offset *= scale;
                            screenshots.y_offset *= scale;
                        }
                        if is_key_pressed(KeyCode::Minus) {
                            screenshots.scale_shots_by *= scale;
                            screenshots.x_offset /= scale;
                            screenshots.y_offset /= scale;
                        }
                        let (mouse_wheel_x, mouse_wheel_y) = mouse_wheel();

                        if is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl) {
                            screenshots.scale_shots_by *= f32::exp(-mouse_wheel_y / 1000.);
                        } else {
                            screenshots.x_offset += mouse_wheel_x;
                            screenshots.y_offset += mouse_wheel_y;
                        }
                    }

                    draw_text("RECAP TIME", 400.0, 400.0, 100.0, ORANGE);
                    screenshots.advance_time(current_time);
                    screenshots.draw();
                }

                27 => {
                    // say: interactive UI elements!
                    t.h1("what is your favorite color");
                    if slide_changed {
                        sounds.play_effect_ex(Sound1::WhatsYourFavoriteAminal, 1.0);
                        egui_stuff.show_bg_color_selector = true;
                    }
                }
                28 => {
                    // say: this here is thousands of lines of ARTISANALLY
                    // written bad code. you can do it yourself.
                    t.h2("you don't need an LLM");
                    t.h3("to write thousands of lines of bad code");
                }

                29 => {
                    // say: where do the slides go when they're not being shown
                    // on the screen?
                    assert!(slide_number == BTS_3D_SLIDE);

                    if slide_changed {
                        sounds.play_music(Sound1::Horror);
                    }
                    t.h0("BUT HOW DOES IT REALLY WORK?");
                    t.h1("BEHIND THE SCENES?");
                    should_draw_cubes = true;
                }

                30 => {
                    assert!(slide_number == FIRST_THANK_YOU_SLIDE);
                    t.h0("THANK YOU");

                    if slide_changed {
                        sounds.play_music(Sound1::IChooseYou);
                        text_boxes.default_texts = [
                            "THANK YOU",
                            "THX!! FOR WATCHING",
                            "thankS dfor coming to my PRESENTATION",
                            "miSCROSFot",
                            "AUDIENCE THANK",
                            "pewter pint sofware",
                            "LOVE YOU MEGHNA",
                            "THANK AUDIENCE",
                        ]
                        .iter()
                        .map(|x| x.to_string())
                        .collect();
                    }
                }

                31 => {
                    t.h0("THANK YOU");
                    t.h2("Michael Yang F1'25");
                }

                32 => {
                    t.h0("THANK YOU");
                    t.h2("Benji Welner S2'25");
                    t.h2("Michael Yang F1'25");
                }

                33 => {
                    t.h0("THANK YOU");
                    t.h2("Joachim Pfefferkorn SP1'24");
                    t.h2("Benji Welner S2'25");
                    t.h2("Michael Yang F1'25");
                }

                34 => {
                    t.h0("THANK YOU");
                    t.h2("Joseph Abrahamson F2'25");
                    t.h2("Joachim Pfefferkorn SP1'24");
                    t.h2("Benji Welner S2'25");
                    t.h2("Michael Yang F1'25");
                }

                35 => {
                    t.h0("THANK YOU");
                    t.h4("whoever came up with the idea of working at the edge of one's abilities");
                    t.h2("Joseph Abrahamson F2'25");
                    t.h2("Joachim Pfefferkorn SP1'24");
                    t.h2("Benji Welner S2'25");
                    t.h2("Michael Yang F1'25");
                }

                36 => {
                    // say: love you meghna! and right-click everywhere to make
                    // messages appear.
                    assert!(slide_number == MEGHNA_SLIDE);
                    t.h0("THANK YOU");
                    t.h2("MY WIFE Meghna Dholakia F2'19 WIFE MY");
                    t.h4("whoever came up with the idea of working at the edge of one's abilities");
                    t.h2("Joseph Abrahamson F2'25");
                    t.h2("Joachim Pfefferkorn SP1'24");
                    t.h2("Benji Welner S2'25");
                    t.h2("Michael Yang F1'25");
                }

                _otherwise => {
                    // nothing to see here
                }
            }

            egui_stuff.draw(slide_number, &mut bg_color, &sounds);

            if egui_stuff
                .num_source_code_windows
                .contains_key(&slide_number)
                && !text_boxes.is_currently_editing()
            {
                if is_key_pressed(KeyCode::Equal) {
                    egui_stuff.source_code_font_size += 4.;
                }
                if is_key_pressed(KeyCode::Minus) {
                    egui_stuff.source_code_font_size =
                        f32::max(1.0, egui_stuff.source_code_font_size - 4.);
                }
            }

            if let Some(balls) = bouncy_balls.get_mut(&slide_number) {
                let mut i = balls.len();
                draw_text(&format!("{} balls", balls.len()), 100., 100., 40., BLACK);
                while i > 0 {
                    i -= 1;
                    let ball = &mut balls[i];
                    ball.step(delta);

                    if slide_number == MEGHNA_SLIDE {
                        draw_texture_ex(
                            &heart,
                            ball.x,
                            ball.y,
                            WHITE,
                            DrawTextureParams {
                                dest_size: Some(vec2(ball.radius, ball.radius)),

                                // mod by 1000 in case we get to 10s of k's of
                                // balls, and the trig functions don't deal with
                                // ranges up there correctly.
                                rotation: (ball.id % 1000) as f32
                                    + current_time as f32 * ((ball.id % 2) * 2 - 1) as f32,
                                ..Default::default()
                            },
                        );
                    } else {
                        ball.draw();
                    }

                    if !ball.is_onscreen() {
                        balls.swap_remove(i);

                        if mqrand() % 20 == 0 {
                            sounds.play_effect(Sound1::Bye);
                        }
                    }
                }
            }
            if slide_number > NAMEDROP_SLIDE {
                draw_mspp_title();
            }
            t.draw();

            draw_slide_numbers(slide_number);
            timeleft.draw(current_time);
            text_boxes.draw(slide_number, &sounds);

            if should_draw_cubes {
                screenshots.advance_time(current_time);
                let materials = [
                    &ripple_material,
                    &grayscale_material,
                    &pixelate_material,
                    &flashlight_material,
                    &pixelate_transition_material,
                    &crossfade_transition_material,
                ];
                cubes.draw(&materials, &screenshots, current_time, &stars);
            }
        }
        if !text_boxes.is_currently_editing() && is_key_pressed(KeyCode::Q) {
            if saved_ss.is_none() {
                saved_ss = Some(get_screen_data());
                sounds.play_music(Sound1::CoolTheme);
            } else {
                saved_ss = None;
                sounds.play_previous_music();
            }
        }
        if current_effect.is_some() || slide_changer.fullscreen_effect().is_some() {
            let ss = get_screen_data();
            let texture = Texture2D::from_image(&ss);
            clear_background(BLANK);

            let material = match slide_changer.fullscreen_effect() {
                Some(Transition {
                    effect,
                    elapsed_fraction,
                }) => {
                    let material = match effect {
                        TransitionEffect::Pixelate => &pixelate_transition_material,
                        TransitionEffect::Crossfade => &crossfade_transition_material,
                    };
                    material.set_uniform("effectElapsedFrac", elapsed_fraction);
                    material
                }

                None => match current_effect.unwrap() {
                    FullscreenEffect::Grayscale => &grayscale_material,
                    FullscreenEffect::Pixelate => &pixelate_material,
                    FullscreenEffect::Ripple => &ripple_material,
                    FullscreenEffect::Flashlight => &flashlight_material,
                    FullscreenEffect::FlashTransparentPixels => &flash_transparent_pixels_material,
                },
            };

            gl_use_material(material);

            set_all_shared_uniforms(material, &glam::Mat4::IDENTITY, current_time);
            draw_texture_ex(
                &texture,
                0.0,
                0.0,
                color_for_fullscreen_effect_fragment_shader,
                DrawTextureParams {
                    dest_size: Some(vec2(screen_width(), screen_height())),
                    flip_y: true,
                    ..Default::default()
                },
            );

            gl_use_default_material();
        }

        if slide_changer.fullscreen_effect().is_none() {
            // Only take screenshots after the transition effect is done,
            // otherwise the very first screenshot of every slide is a weird
            // transition-effect-y shot.
            screenshots.take(slide_number, current_time);
        }
        if args.draw_fps {
            draw_fps();
        }
        next_frame().await
    }
}

fn set_all_shared_uniforms(material: &Material, model: &glam::Mat4, current_time: f64) {
    material.set_uniform("iTime", current_time as f32);
    let (mouse_x, mouse_y) = mouse_position();
    let mouse_x = mouse_x / screen_width();
    let mouse_y = mouse_y / screen_height();

    material.set_uniform("mouseX", mouse_x);
    material.set_uniform("mouseY", 1.0 - mouse_y);

    material.set_uniform("GameModel", *model);
}

struct CubesState {
    camera_x: f32,
    camera_y: f32,
    camera_z: f32,
}

impl CubesState {
    fn new() -> Self {
        Self {
            camera_x: 0.0,
            camera_y: 0.0,
            camera_z: 1.641,
        }
    }

    fn handle_keys(&mut self) {
        let speed = 0.005;
        if is_key_down(KeyCode::W) {
            self.camera_z -= speed;
        }
        if is_key_down(KeyCode::S) {
            self.camera_z += speed;
        }
        if is_key_down(KeyCode::A) {
            self.camera_x -= speed;
        }
        if is_key_down(KeyCode::D) {
            self.camera_x += speed;
        }
    }

    fn draw(
        &mut self,
        materials: &[&Material],
        screenshots: &ScreenshotManager,
        current_time: f64,
        stars_texture: &Texture2D,
    ) {
        self.handle_keys();
        let ss = get_screen_data();
        let mega_billboard_texture = Texture2D::from_image(&ss);

        clear_background(BLANK);
        set_camera(&Camera3D {
            position: vec3(self.camera_x, self.camera_y, self.camera_z),
            up: vec3(0.0, 1.0, 0.0),
            target: vec3(0.0, 0.0, 0.0),
            ..Default::default()
        });

        draw_cube(
            vec3(
                -25.0 + self.camera_x,
                -25. + self.camera_y,
                -25. + self.camera_z,
            ),
            vec3(300.0, 300.0, 300.0),
            Some(stars_texture),
            WHITE,
        );

        // This is the mega billboard cube with this slide's content.
        draw_cube(
            vec3(0.0, 0.0, 0.0),
            vec3(1.512, 0.945, 1.0),
            Some(&mega_billboard_texture),
            WHITE,
        );

        let we_have_screenshots_for: Vec<i32> =
            screenshots.shots_by_slide.keys().copied().collect();

        #[derive(Copy, Clone)]
        struct CubeInstruction<'a> {
            transform: glam::Mat4,
            texture: &'a Texture2D,
        }
        // Group geometry by material so we don't change material 1000 times.
        // It's fine in practice but nice to get this little detail right.
        let mut instructions: Vec<Vec<CubeInstruction>> = vec![Vec::new(); materials.len()];

        let mut screenshot_idx = 0;
        let mut material_idx = 0;
        for i in 0..10 {
            for j in 0..10 {
                for k in 0..10 {
                    let which_slide = we_have_screenshots_for[screenshot_idx];

                    let texture = screenshots
                        .shots_by_slide
                        .get(&which_slide)
                        .unwrap()
                        .current_texture();

                    let i = i as f32;
                    let j = j as f32;
                    let k = k as f32;
                    let spacing = 1.3;
                    let mut transform = glam::Mat4::from_translation(vec3(
                        i * spacing - 6.0,
                        j * spacing - 7.0,
                        k * spacing - 17.0,
                    ));
                    transform = transform.mul_mat4(&glam::Mat4::from_rotation_x(
                        current_time as f32 * (i * 5. + j).sin(),
                    ));
                    transform = transform.mul_mat4(&glam::Mat4::from_rotation_z(
                        current_time as f32 * (k * 5. + j).cos(),
                    ));

                    instructions[material_idx].push(CubeInstruction { transform, texture });

                    screenshot_idx = (screenshot_idx + 1) % we_have_screenshots_for.len();
                    material_idx = (material_idx + 1) % materials.len();
                }
            }
        }

        for (material_idx, instructions) in instructions.iter().enumerate() {
            let material = materials[material_idx];
            gl_use_material(material);
            set_all_shared_uniforms(material, &glam::Mat4::IDENTITY, current_time);
            material.set_uniform("effectElapsedFrac", current_time.fract() as f32);
            for instruction in instructions {
                material.set_uniform("GameModel", instruction.transform);
                draw_cube(
                    vec3(0.0, 0.0, 0.0),
                    vec3(0.6, 0.6, 0.6),
                    Some(instruction.texture),
                    WHITE,
                );
            }
        }

        gl_use_default_material();

        set_default_camera();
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
    draw_text(&format!("SLIDE {}", slide_number), 10.0, 50.0, 40.0, color);
    draw_text(
        &format!("SLIDE {}", slide_number),
        10.0,
        screen_height() - 50.0,
        40.0,
        color,
    );
    draw_text(
        &format!("{} SLIDE", slide_number),
        screen_width() - 200.0,
        50.0,
        40.0,
        color,
    );
    draw_text(
        &format!("{} SLIDE", slide_number),
        screen_width() - 200.0,
        screen_height() - 50.0,
        40.0,
        color,
    );
}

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

struct TimeLeftDisplay {
    bar_bg: Texture2D,
    bar_fg: Texture2D,
    start_time: f64,
    presentation_length_in_secs: f32,
}

const TIMES_UP_DISPLAY_SECS: i32 = 5;
const FLASH_FOR_THE_LAST_SECS: i32 = 20;

impl TimeLeftDisplay {
    async fn new(presentation_length_in_secs: u32) -> Self {
        let bar_bg = load_texture("./assets/timerbar-bg.png").await.unwrap();
        let bar_fg = load_texture("./assets/timerbar-fg.png").await.unwrap();

        Self {
            bar_bg,
            bar_fg,
            start_time: 0.0,
            presentation_length_in_secs: presentation_length_in_secs as _,
        }
    }

    fn reset(&mut self, current_time: f64) {
        self.start_time = current_time
    }

    fn draw(&self, current_time: f64) {
        let elapsed_fraction = ((current_time - self.start_time) as f32
            / self.presentation_length_in_secs)
            .clamp(0.0, 1.0);
        let remaining_fraction = 1.0 - elapsed_fraction;

        let elapsed_secs = (current_time - self.start_time).floor() as i32;
        let remaining_secs = i32::max(0, self.presentation_length_in_secs as i32 - elapsed_secs);
        let remaining_mins = remaining_secs / 60;

        let sizex = screen_width() / 4.0;
        let x = screen_width() / 2.0 - sizex / 2.0;
        let (y, sizey) = (42.0, 40.0);

        draw_texture_ex(
            &self.bar_bg,
            x,
            y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(sizex, sizey)),
                ..Default::default()
            },
        );

        let should_flash_bar = remaining_secs < FLASH_FOR_THE_LAST_SECS;
        let should_display_bar = !should_flash_bar || current_time.fract() > 0.5;

        let fg_bar_width = sizex * remaining_fraction;

        if should_display_bar {
            let fg_height = self.bar_fg.height();
            draw_texture_ex(
                &self.bar_fg,
                x,
                y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(fg_bar_width, sizey)),
                    source: Some(Rect {
                        x: 0.0,
                        y: 0.0,
                        w: self.bar_fg.width() * remaining_fraction,
                        h: fg_height,
                    }),
                    ..Default::default()
                },
            );
        }

        let should_flash_text =
            (TIMES_UP_DISPLAY_SECS..FLASH_FOR_THE_LAST_SECS).contains(&remaining_secs);
        let should_display_text = !should_flash_text || current_time.fract() > 0.5;

        if should_display_text {
            let (time_left_text, time_left_color) = match remaining_secs {
                n if n < TIMES_UP_DISPLAY_SECS => ("TIME'S UP!".to_string(), RED),
                n if (55..=65).contains(&n) => ("ONE MINUTE!".to_string(), YELLOW),
                _otherwise => {
                    let text = format!("{:02}:{:02}", remaining_mins, remaining_secs % 60);
                    (text, WHITE)
                }
            };
            let time_left_font_size = 30.0;

            let dimensions = measure_text(&time_left_text, None, time_left_font_size as _, 1.0);

            let padding = 17.0;
            let naive_textx = x + sizex * remaining_fraction + 10.0;
            let inside_textx = x + sizex - dimensions.width - padding;

            let textx = if naive_textx + dimensions.width + padding > x + sizex {
                inside_textx
            } else {
                naive_textx
            };
            let texty = y + (sizey / 2.0) + (dimensions.height / 2.0);

            let shadow_offset = 2.0;

            draw_text(
                &time_left_text,
                textx + shadow_offset,
                texty + shadow_offset,
                time_left_font_size,
                BLACK,
            );
            draw_text(
                &time_left_text,
                textx,
                texty,
                time_left_font_size,
                time_left_color,
            );
        }
    }
}
