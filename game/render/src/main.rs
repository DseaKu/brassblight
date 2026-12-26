//! Brassblight render mode (Bevy). See README.md for the controls and the screenshot mode.
//!
//! The scene is drawn again from the game state whenever it changes (turn-based, so this is
//! cheap). Window mode reads the mouse and the keys; screenshot mode renders to an offscreen image, saves
//! one PNG and exits, without a window or a display.
//!
//! All places come from the library in physical pixels. The world of the camera has points, so `Place` divides them
//! by the scale factor.

use bevy::app::ScheduleRunnerPlugin;
use bevy::asset::RenderAssetUsages;
use bevy::camera::RenderTarget;
use bevy::image::ImageSampler;
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::sprite::Anchor;
use bevy::text::TextBackgroundColor;
use bevy::window::{ExitCondition, PrimaryWindow, WindowResizeConstraints, WindowResolution};
use bevy::winit::WinitPlugin;
use brassblight_core::{Action, Card, Game, Hex};
use brassblight_render::Frame;
use brassblight_render::anim::{Effect, UnitShot, number_box};
use brassblight_render::frame::{MIN_SIZE, SHOT_SIZE};
use brassblight_render::hud;
use brassblight_render::input::Key;
use brassblight_render::layout::{LABEL_FONT, Layout, Rect, screen_to_world};
use brassblight_render::paint::Shape;
use brassblight_render::session::{Grab, Options, Session, parse_actions};
use brassblight_render::sheet::{SHEET_FONT, SheetCell, sheet_cells};
use brassblight_render::tips::Tips;
use brassblight_render::view::{CACHE_SPRITE, Fog, POD_SPRITE, TRACK_SPRITE, TRAP_SPRITE, View, WRECK_SPRITE, legal_actions};
use brassblight_sprites::palette;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Frames to render before the screenshot, so that text layout and assets are ready.
const WARMUP_FRAMES: u32 = 120;
/// Least time before the screenshot: the sprite shaders compile in the background, and with too
/// short a wait only the text is drawn.
const WARMUP_TIME: Duration = Duration::from_millis(1500);
/// Give up when the screenshot has not arrived after this many frames.
const MAX_FRAMES: u32 = 5000;
/// The size of the window before it opens maximized, in points.
const START_SIZE: (u32, u32) = (1440, 860);
/// The points of one row for a mouse wheel or a touchpad that sends pixels.
const WHEEL_ROW: f32 = 15.0;
/// The points of one scale step of the map for a touchpad. One finger movement sends many pixels.
const WHEEL_STEP: f32 = 80.0;
/// The lowest place of the HUD. All parts of the map are below it. The camera sees up to 1000.
const HUD_Z: f32 = 20.0;

#[derive(Resource)]
struct SessionRes(Session);

/// One image handle per sprite id.
#[derive(Resource)]
struct SpriteImages(HashMap<&'static str, Handle<Image>>);

impl SpriteImages {
    fn get(&self, id: &str) -> Handle<Image> {
        self.0.get(id).cloned().unwrap_or_else(|| panic!("no sprite '{id}'"))
    }
}

/// The sprites of the sprite sheet (`--sprites`).
#[derive(Resource)]
struct Sheet {
    cells: Vec<SheetCell>,
    frame: Frame,
}

#[derive(Resource)]
struct ScreenshotJob {
    path: PathBuf,
    size: (i32, i32),
    target: Handle<Image>,
    frames: u32,
    started: Instant,
    requested: bool,
}

/// Everything drawn from the game state; despawned and drawn again on each change.
#[derive(Component)]
struct Drawn;

/// The parent of all parts of the map, with the origin of the layout at the time of the drawing. When the camera moves
/// at the same scale, only this entity moves.
#[derive(Component)]
struct MapRoot((i32, i32));

/// The HUD, the menus and the tooltips; drawn again also when only the mouse moves to another part.
#[derive(Component)]
struct DrawnHud;

/// The units and the effects of a playback; drawn again for each frame of it.
#[derive(Clone, Component)]
struct DrawnAnim;

/// The hover ring.
#[derive(Component)]
struct HoverCursor;

/// A palette colour by key.
fn pal(key: char) -> Color {
    let [r, g, b, a] = palette().get(key).unwrap_or_else(|| panic!("palette key '{key}'"));
    Color::srgba_u8(r, g, b, a)
}

fn fail(msg: &str) -> AppExit {
    eprintln!("brassblight-render: {msg}");
    AppExit::from_code(2)
}

/// The session with all options of the command line.
fn start_session(opts: &Options) -> Result<Session, String> {
    let mut session = Session::new(opts.seed);
    if opts.screenshot.is_some() {
        // Before the actions, because the camera needs the size.
        let size = opts.size.unwrap_or(SHOT_SIZE);
        session.set_frame(Frame::new(size.0, size.1, 1.0));
    }
    session.animate = opts.anim.is_some();
    if let Some(path) = &opts.actions {
        let text = std::fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let applied = parse_actions(&text).and_then(|actions| session.apply_all(&actions));
        applied.map_err(|e| format!("{}: {e}", path.display()))?;
    }
    if opts.market {
        session.open_market().map_err(|e| format!("--market: {e}"))?;
    }
    if let Some(card) = opts.card {
        session.select_card(card).map_err(|e| format!("--card: {e}"))?;
    }
    if let Some(panel) = opts.panel {
        session.open_panel(panel).map_err(|e| format!("--log or --details: {e}"))?;
    }
    if opts.overview {
        session.show_all();
    }
    if let Some(hex) = opts.menu {
        session.show_menu(hex).map_err(|e| format!("--menu: {e}"))?;
    }
    if let Some(tile) = opts.ship_menu {
        session.open_tile_menu(tile).map_err(|e| format!("--ship-menu: {e}"))?;
    }
    if let Some(seconds) = opts.anim {
        session.show_playback(seconds).map_err(|e| format!("--anim: {e}"))?;
    }
    if opts.screenshot.is_none() || opts.tips {
        session.tips = Tips::new(true);
        session.update_tips();
    }
    if opts.help_screen {
        session.open_help();
    }
    // The actions of the file have no animations in the window. Each action of the player has one.
    session.animate = true;
    Ok(session)
}

fn main() -> AppExit {
    let opts = match Options::parse(std::env::args().skip(1)) {
        Ok(o) => o,
        Err(e) => return fail(&e),
    };
    let session = match start_session(&opts) {
        Ok(s) => s,
        Err(e) => return fail(&e),
    };

    let mut app = App::new();
    let size = opts.size.unwrap_or(SHOT_SIZE);
    match &opts.screenshot {
        Some(path) => {
            // No window and no display: render into an offscreen image.
            app.add_plugins(
                DefaultPlugins
                    .set(WindowPlugin { primary_window: None, exit_condition: ExitCondition::DontExit, ..default() })
                    .disable::<WinitPlugin>(),
            )
            .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::from_millis(1)))
            .insert_resource(ScreenshotJob {
                path: path.clone(),
                size,
                target: Handle::default(),
                frames: 0,
                started: Instant::now(),
                requested: false,
            })
            .add_systems(Update, drive_screenshot);
        }
        None => {
            let mut window = Window {
                title: format!("Brassblight (seed {})", opts.seed),
                resolution: WindowResolution::new(START_SIZE.0, START_SIZE.1),
                resize_constraints: WindowResizeConstraints {
                    min_width: MIN_SIZE.0 as f32,
                    min_height: MIN_SIZE.1 as f32,
                    ..default()
                },
                ..default()
            };
            window.set_maximized(true);
            app.add_plugins(DefaultPlugins.set(WindowPlugin { primary_window: Some(window), ..default() }))
                .add_systems(Update, read_input.before(redraw));
        }
    }
    app.insert_resource(ClearColor(Color::srgb_u8(0x22, 0x1c, 0x20)));
    if opts.sprites {
        let frame = Frame::new(size.0, size.1, 1.0);
        let cells = match sheet_cells(&frame) {
            Ok(c) => c,
            Err(e) => return fail(&format!("--sprites: {e}")),
        };
        // The ground colour fills the image.
        return app
            .insert_resource(ClearColor(pal('e')))
            .insert_resource(Sheet { cells, frame })
            .add_systems(Startup, (setup, draw_sheet).chain())
            .run();
    }
    app.insert_resource(SessionRes(session))
        .add_systems(Startup, setup)
        .add_systems(Update, (redraw, draw_playback, move_cursor).chain())
        .run()
}

/// Draws the sprite sheet: each sprite with its id and its manifest status.
fn draw_sheet(mut commands: Commands, sheet: Res<Sheet>, sprites: Res<SpriteImages>) {
    let place = Place(sheet.frame);
    for cell in &sheet.cells {
        commands.spawn(place.sprite(cell.sprite, sprites.get(cell.id), Color::WHITE, 1.0));
        for (i, (text, key)) in [(cell.id.to_string(), 'w'), (format!("status: {}", cell.status), 'B')].into_iter().enumerate() {
            let (x, y) = cell.text_pos(i as i32);
            commands.spawn(place.text(x, y, SHEET_FONT, pal(key), text, 2.0));
        }
    }
}

/// Creates the sprite images, the camera (to the window or to the offscreen image) and the
/// hover ring.
fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>, job: Option<ResMut<ScreenshotJob>>) {
    let mut handles = HashMap::new();
    for id in brassblight_sprites::ids() {
        let sprite = brassblight_sprites::sprite(id).expect("registered sprite");
        let mut image = Image::new(
            Extent3d { width: sprite.width as u32, height: sprite.height as u32, depth_or_array_layers: 1 },
            TextureDimension::D2,
            sprite.to_rgba(palette()),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        // Nearest-neighbour scaling keeps the pixels crisp.
        image.sampler = ImageSampler::nearest();
        handles.insert(id, images.add(image));
    }
    let sprites = SpriteImages(handles);

    match job {
        Some(mut job) => {
            let (w, h) = (job.size.0 as u32, job.size.1 as u32);
            let mut target = Image::new_target_texture(w, h, TextureFormat::Rgba8UnormSrgb, None);
            target.texture_descriptor.usage |= TextureUsages::COPY_SRC;
            let handle = images.add(target);
            job.target = handle.clone();
            commands.spawn((Camera2d, RenderTarget::Image(handle.into()), Msaa::Off));
        }
        None => {
            commands.spawn((Camera2d, Msaa::Off));
        }
    }
    commands.spawn((
        Sprite { image: sprites.get("cursor"), custom_size: Some(Vec2::splat(0.0)), ..default() },
        Transform::from_xyz(0.0, 0.0, 9.0),
        Visibility::Hidden,
        HoverCursor,
    ));
    commands.insert_resource(sprites);
}

/// Window mode: the size of the window, the mouse and the keys.
fn read_input(
    mut session: ResMut<SessionRes>,
    window: Single<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    scroll: Res<AccumulatedMouseScroll>,
    time: Res<Time>,
) {
    let session = &mut session.0;
    // A minimized window has no size.
    if window.physical_width() == 0 || window.physical_height() == 0 {
        return;
    }
    session.set_frame(Frame::new(window.physical_width() as i32, window.physical_height() as i32, window.scale_factor()));
    session.tick(time.delta_secs());
    let cursor = window.cursor_position().map(|p| (p.x, p.y));
    let grabs = [(MouseButton::Left, Grab::Left), (MouseButton::Middle, Grab::Middle)];
    if let Some((x, y)) = cursor {
        session.drag_to(x, y);
        for (button, grab) in grabs {
            if mouse.just_pressed(button) {
                session.mouse_down(grab, x, y);
            }
        }
        if mouse.just_pressed(MouseButton::Right) && !session.dragging() {
            session.right_click_at(x, y);
        }
    }
    // Also when the mouse is outside of the window.
    for (button, grab) in grabs {
        if !mouse.pressed(button) {
            session.mouse_up(grab);
        }
    }
    if scroll.delta.y != 0.0 {
        let y = scroll.delta.y;
        match scroll.unit {
            MouseScrollUnit::Line => session.wheel(y, y),
            MouseScrollUnit::Pixel => session.wheel(y / WHEEL_ROW, y / WHEEL_STEP),
        }
    }
    for code in keys.get_just_pressed() {
        if let Some(key) = key_of(*code) {
            session.key(key);
        }
    }
    // After the clicks, so that the tooltip and the hover ring belong to the new state.
    session.mouse_move(cursor);
}

/// The key of the session for a key of the keyboard. `None` for modifier keys, so that a shortcut of the
/// system (for example a screenshot) does not count as input.
fn key_of(code: KeyCode) -> Option<Key> {
    Some(match code {
        KeyCode::Digit1 => Key::Slot(1),
        KeyCode::Digit2 => Key::Slot(2),
        KeyCode::Digit3 => Key::Slot(3),
        KeyCode::Digit4 => Key::Slot(4),
        KeyCode::Digit5 => Key::Slot(5),
        KeyCode::Digit6 => Key::Slot(6),
        KeyCode::Digit7 => Key::Slot(7),
        KeyCode::Digit8 => Key::Slot(8),
        KeyCode::Digit9 => Key::Slot(9),
        // The names in `MUTATE_KEYS`.
        KeyCode::KeyQ => Key::Mutate(1),
        KeyCode::KeyW => Key::Mutate(2),
        KeyCode::KeyT => Key::Mutate(3),
        KeyCode::KeyM => Key::Market,
        KeyCode::KeyP => Key::Planet,
        KeyCode::KeyE => Key::EndTurn,
        KeyCode::KeyX => Key::Extract,
        KeyCode::KeyV => Key::Escape,
        KeyCode::KeyS => Key::Salvage,
        KeyCode::KeyC => Key::Search,
        KeyCode::KeyB => Key::Absorb,
        KeyCode::KeyF => Key::Repair,
        KeyCode::KeyL => Key::Launch,
        KeyCode::KeyR => Key::Restart,
        KeyCode::KeyH => Key::Help,
        KeyCode::Escape => Key::Cancel,
        KeyCode::ShiftLeft
        | KeyCode::ShiftRight
        | KeyCode::ControlLeft
        | KeyCode::ControlRight
        | KeyCode::AltLeft
        | KeyCode::AltRight
        | KeyCode::SuperLeft
        | KeyCode::SuperRight
        | KeyCode::Fn => return None,
        _ => Key::Other,
    })
}

/// Screenshot mode: wait a few frames, capture the offscreen image, save it and exit.
fn drive_screenshot(mut commands: Commands, mut job: ResMut<ScreenshotJob>, mut exit: MessageWriter<AppExit>) {
    job.frames += 1;
    if !job.requested && job.frames >= WARMUP_FRAMES && job.started.elapsed() >= WARMUP_TIME {
        job.requested = true;
        let path = job.path.clone();
        commands.spawn(Screenshot::image(job.target.clone())).observe(
            move |captured: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
                let size = (captured.image.width(), captured.image.height());
                let saved = captured
                    .image
                    .clone()
                    .try_into_dynamic()
                    .map_err(|e| format!("cannot convert the image: {e:?}"))
                    .and_then(|img| img.to_rgba8().save(&path).map_err(|e| format!("cannot save {}: {e}", path.display())));
                match saved {
                    Ok(()) => {
                        println!("Saved {} ({}x{} pixels).", path.display(), size.0, size.1);
                        exit.write(AppExit::Success);
                    }
                    Err(e) => {
                        eprintln!("brassblight-render: {e}");
                        exit.write(AppExit::from_code(1));
                    }
                }
            },
        );
    }
    if job.frames > MAX_FRAMES {
        eprintln!("brassblight-render: no screenshot after {MAX_FRAMES} frames");
        exit.write(AppExit::from_code(1));
    }
}

/// Turns places in pixels into the world of the camera, which has points and its origin in the middle of the window.
#[derive(Clone, Copy)]
struct Place(Frame);

impl Place {
    /// The world position of a point in pixels.
    fn point(&self, x: f32, y: f32) -> Vec2 {
        let Frame { w, h, sf } = self.0;
        Vec2::from(screen_to_world(x, y, w as f32, h as f32)) / sf
    }

    /// The world position of the centre of `r`.
    fn center(&self, r: Rect, z: f32) -> Vec3 {
        self.point((r.x * 2 + r.w) as f32 / 2.0, (r.y * 2 + r.h) as f32 / 2.0).extend(z)
    }

    fn size(&self, r: Rect) -> Vec2 {
        Vec2::new(r.w as f32, r.h as f32) / self.0.sf
    }

    /// A sprite that fills `r`.
    fn sprite(&self, r: Rect, image: Handle<Image>, tint: Color, z: f32) -> impl Bundle + use<> {
        (
            Sprite { image, color: tint, custom_size: Some(self.size(r)), ..default() },
            Transform::from_translation(self.center(r, z)),
        )
    }

    /// The three lines of an arrow in the middle of `r`. `angle` is clockwise on the screen, 0 is right.
    fn arrow(&self, r: Rect, angle: f32, color: Color, z: f32) -> [(Sprite, Transform); 3] {
        let (size, center) = (self.size(r).x, self.center(r, z));
        let turn = Quat::from_rotation_z(-angle);
        let line = |at: Vec3, length: f32, tilt: f32| {
            let shape = Sprite::from_color(color, Vec2::new(length * size, 0.14 * size));
            (shape, Transform::from_translation(center + turn * (at * size)).with_rotation(turn * Quat::from_rotation_z(tilt)))
        };
        let tilt = std::f32::consts::FRAC_PI_4;
        [
            line(Vec3::ZERO, 0.8, 0.0),
            line(Vec3::new(0.25, 0.13, 0.0), 0.45, -tilt),
            line(Vec3::new(0.25, -0.13, 0.0), 0.45, tilt),
        ]
    }

    /// A line between two points in pixels. `width` is in pixels.
    fn line(&self, a: (f32, f32), b: (f32, f32), width: f32, color: Color, z: f32) -> impl Bundle + use<> {
        let (a, b) = (self.point(a.0, a.1), self.point(b.0, b.1));
        let d = b - a;
        (
            Sprite::from_color(color, Vec2::new(d.length(), width / self.0.sf)),
            Transform::from_translation(((a + b) / 2.0).extend(z)).with_rotation(Quat::from_rotation_z(d.y.atan2(d.x))),
        )
    }

    /// A solid rectangle.
    fn fill(&self, r: Rect, color: Color, z: f32) -> impl Bundle + use<> {
        (Sprite::from_color(color, self.size(r)), Transform::from_translation(self.center(r, z)))
    }

    /// One row of text with its top-left corner at `(x, y)`. `size` is in pixels.
    fn text(&self, x: i32, y: i32, size: f32, color: Color, text: String, z: f32) -> impl Bundle + use<> {
        (
            Text2d::new(text),
            TextFont { font_size: FontSize::Px(size / self.0.sf), ..default() },
            TextColor(color),
            Anchor::TOP_LEFT,
            Transform::from_translation(self.point(x as f32, y as f32).extend(z)),
        )
    }

    /// A text on a dark background in the middle of `r`. `size` is in pixels.
    fn label(&self, r: Rect, size: f32, color: Color, text: String, z: f32) -> impl Bundle + use<> {
        (
            Text2d::new(text),
            TextFont { font_size: FontSize::Px(size / self.0.sf), ..default() },
            TextColor(color),
            TextBackgroundColor(Color::srgba_u8(0x1a, 0x14, 0x18, 0xc0)),
            Transform::from_translation(self.center(r, z)),
        )
    }
}

/// Draws the current screen again when the state changed: the map, and above it the HUD. The ship, the market and the
/// result view are only in the HUD.
fn redraw(
    mut commands: Commands,
    mut session: ResMut<SessionRes>,
    sprites: Res<SpriteImages>,
    drawn: Query<Entity, With<Drawn>>,
    drawn_hud: Query<Entity, With<DrawnHud>>,
    mut root: Query<(&MapRoot, &mut Transform)>,
) {
    let session = &mut session.0;
    if !session.dirty && session.hud_dirty {
        let (x, y) = session.map_layout().origin;
        for (from, mut transform) in &mut root {
            let moved = Vec2::new((x - from.0.0) as f32, (from.0.1 - y) as f32) / session.frame.sf;
            transform.translation = moved.extend(0.0);
        }
    }
    if session.dirty {
        for e in &drawn {
            commands.entity(e).despawn();
        }
        if let Some(game) = session.campaign.expedition() {
            draw_map(&mut commands, session, game, &sprites);
        }
    }
    if session.dirty || session.hud_dirty {
        for e in &drawn_hud {
            commands.entity(e).despawn();
        }
        draw_hud(&mut commands, session, &sprites);
    }
    (session.dirty, session.hud_dirty) = (false, false);
}

/// Draws the HUD, the menus and the tooltips: each shape is above the shapes before it.
fn draw_hud(commands: &mut Commands, session: &Session, sprites: &SpriteImages) {
    let place = Place(session.frame);
    for (i, paint) in hud::overlay(session).into_iter().enumerate() {
        let (r, z) = (paint.rect, HUD_Z + i as f32 * 0.01);
        match paint.shape {
            Shape::Fill(key, alpha) => commands.spawn((place.fill(r, pal(key).with_alpha(alpha), z), DrawnHud)),
            Shape::Sprite(id) => commands.spawn((place.sprite(r, sprites.get(id), Color::WHITE, z), DrawnHud)),
            Shape::Text { text, size, key } => commands.spawn((place.text(r.x, r.y, size, pal(key), text, z), DrawnHud)),
            Shape::Arrow(angle, key) => {
                for line in place.arrow(r, angle, pal(key), z) {
                    commands.spawn((line, DrawnHud));
                }
                continue;
            }
        };
    }
}

/// Draws a unit with its HP bar and its label. `tag` marks the entities, so that they despawn with the others.
fn draw_unit(commands: &mut Commands, place: Place, layout: &Layout, sprites: &SpriteImages, shot: &UnitShot, tag: impl Bundle + Clone) {
    let (u, s, alpha) = (&shot.unit, layout.scale, shot.alpha);
    let (dx, dy) = shot.offset(layout);
    let moved = |r: Rect| Rect { x: r.x + dx, y: r.y + dy, ..r };
    let faded = |key: char| pal(key).with_alpha(alpha);
    let mut fill = |r: Rect, key: char, z: f32| {
        commands.spawn((place.fill(moved(r), faded(key), z), tag.clone()));
    };
    // The places come from the layout, so that the threat labels can stay away from them.
    let bar = layout.hp_bar(shot.from);
    fill(bar, 'k', 3.0);
    if u.hp > 0 {
        let w = (bar.w * u.hp as i32 / u.max_hp.max(1) as i32).clamp(1, bar.w);
        fill(Rect { w, ..bar }, if u.is_squad() { 'G' } else { 'r' }, 3.1);
    }
    // Top-right corner: a squad unit with an open mutation offer, also when it is not active.
    if u.has_offer() {
        // A white plus on a dark square, so that it does not mix with the colours of the mechs.
        let mark = layout.offer_mark(shot.from);
        fill(mark, 'k', 5.0);
        fill(Rect { x: mark.x + s, y: mark.y + 3 * s, w: 5 * s, h: s }, 'w', 5.1);
        fill(Rect { x: mark.x + 3 * s, y: mark.y + s, w: s, h: 5 * s }, 'w', 5.1);
    }
    let sprite = shot.sprite_box(layout);
    commands.spawn((place.sprite(sprite, sprites.get(u.sprite_id()), Color::WHITE.with_alpha(alpha), 2.0), tag.clone()));
    // A turned pilot also has a red ring and a red label.
    let turned = u.is_turned();
    if turned {
        commands.spawn((place.sprite(sprite, sprites.get("highlight"), faded('r'), 2.1), tag.clone()));
    }
    let glyph = moved(layout.glyph_box(shot.from));
    commands.spawn((place.label(glyph, 4.0 * s as f32, faded(if turned { 'r' } else { 'w' }), u.glyph(), 5.0), tag));
}

/// Draws the units and the effects of the running playback. It draws again only when the time or the camera changes.
fn draw_playback(
    mut commands: Commands,
    session: Res<SessionRes>,
    sprites: Res<SpriteImages>,
    drawn: Query<Entity, With<DrawnAnim>>,
    mut last: Local<Option<(f32, Layout)>>,
) {
    let session = &session.0;
    let (place, layout) = (Place(session.frame), session.map_layout());
    let now = session.playback.as_ref().map(|p| (p.time, layout));
    if *last == now {
        return;
    }
    *last = now;
    for e in &drawn {
        commands.entity(e).despawn();
    }
    let Some(playback) = &session.playback else { return };
    let shot = playback.shot();
    for unit in &shot.units {
        draw_unit(&mut commands, place, &layout, &sprites, unit, DrawnAnim);
    }
    let font = 20.0 * session.frame.sf;
    for effect in shot.effects {
        match effect {
            Effect::Trap { at } => {
                commands.spawn((place.sprite(layout.sprite_box(at), sprites.get(TRAP_SPRITE), Color::WHITE, 0.97), DrawnAnim));
            }
            Effect::Line { from, to, head } => {
                let ((ax, ay), (bx, by)) = (layout.hex_center(from), layout.hex_center(to));
                let at = |k: f32| (ax as f32 + (bx - ax) as f32 * k, ay as f32 + (by - ay) as f32 * k);
                let tail = (head - 0.3).max(0.0);
                commands.spawn((place.line(at(tail), at(head), 1.5 * layout.scale as f32, pal('B'), 6.0), DrawnAnim));
            }
            Effect::Number { at, text, miss, rise } => {
                let size = ((text.len() as f32 * font * 0.6) as i32, (font * 1.2) as i32);
                let r = number_box(&layout, at, rise, size);
                // The dark background makes the number clear on each terrain.
                let back = Rect { x: r.x - r.h / 6, w: r.w + r.h / 3, ..r };
                commands.spawn((place.fill(back, pal('k'), 6.9), DrawnAnim));
                commands.spawn((place.label(r, font, pal(if miss { 'w' } else { 'C' }), text, 7.0), DrawnAnim));
            }
        }
    }
}

/// Draws the map, units, markers and threats of the running expedition. During a playback, only the map itself: then
/// `draw_playback` draws the units.
fn draw_map(commands: &mut Commands, session: &Session, game: &Game, sprites: &SpriteImages) {
    let place = Place(session.frame);
    let layout: Layout = session.map_layout();
    let s = layout.scale;
    let view = View::from_game(game);
    let white = Color::WHITE;
    // Everything on the map is a child of this entity. It takes its children with it when it despawns.
    let root = commands.spawn((MapRoot(layout.origin), Transform::default(), Visibility::default(), Drawn)).id();
    let on_hex =
        |h: Hex, image: Handle<Image>, tint: Color, z: f32| (place.sprite(layout.sprite_box(h), image, tint, z), ChildOf(root));
    let fill = |r: Rect, color: Color, z: f32| (place.fill(r, color, z), ChildOf(root));

    // Terrain under the fog: unseen hexes are not drawn (background); remembered hexes get a
    // half-transparent dark overlay in the shape of the hex (the same sprite, tinted black).
    let ring = sprites.get("highlight");
    for t in &view.tiles {
        let h = t.hex();
        let fog = view.fog(h);
        if fog != Fog::Unseen {
            let image = sprites.get(view.tile_sprite_id(h, &session.known_rocks));
            commands.spawn(on_hex(h, image.clone(), white, 0.0));
            if fog == Fog::Remembered {
                commands.spawn(on_hex(h, image, Color::srgba(0.0, 0.0, 0.0, 0.55), 0.5));
            }
        }
        // The landing zone is always shown: a white ring, also on unseen hexes.
        if t.landing {
            commands.spawn(on_hex(h, ring.clone(), pal('w').with_alpha(0.7), 0.9));
        }
    }

    // The known tracks of the apex, turned to their direction: above the fog, below all other marks and the units.
    for (h, angle) in view.track_marks() {
        let at = Transform::from_translation(place.center(layout.sprite_box(h), 0.92)).with_rotation(Quat::from_rotation_z(angle));
        let size = Some(place.size(layout.sprite_box(h)));
        commands.spawn((Sprite { image: sprites.get(TRACK_SPRITE), custom_size: size, ..default() }, at, ChildOf(root)));
    }

    // Wrecks that are not salvaged, caches that are not searched and full blight pods, also on unseen hexes:
    // above the fog, below the rings of the legal actions. A steam trap is above the other marks on the same hex.
    let marks = [
        (view.wreck_marks(), WRECK_SPRITE, 0.95),
        (view.cache_marks(), CACHE_SPRITE, 0.95),
        (view.pod_marks(), POD_SPRITE, 0.95),
        (view.trap_marks(), TRAP_SPRITE, 0.97),
    ];
    for (marks, id, z) in marks {
        for h in marks {
            commands.spawn(on_hex(h, sprites.get(id), white, z));
        }
    }

    if session.playback.is_some() {
        return;
    }

    // Markers for the legal actions of the active unit, and the active unit itself.
    if let Some(active) = view.active() {
        commands.spawn(on_hex(active.pos, ring.clone(), pal('B'), 1.0));
    }
    for a in legal_actions(game) {
        let (hex, key) = match a {
            Action::Move { to } if session.pending.is_none() => (to, 'T'),
            Action::Climb { to } if session.pending.is_none() => (to, 'H'),
            Action::Mine { at } if session.pending.is_none() => (at, 's'),
            Action::Flank { to } if session.pending.is_none() => (to, 'G'),
            Action::Attack { target } if session.pending.is_none() => match view.unit(target) {
                Some(u) => (u.pos, 'r'),
                None => continue,
            },
            Action::PlaceTrap { at } if session.pending == Some(Card::Trap) => (at, 'T'),
            Action::Leap { to } if session.pending == Some(Card::Leap) => (to, 'T'),
            Action::Play { card, target: Some(t) } if session.pending == Some(card) => match view.unit(t) {
                // Red for an enemy, green for a squad unit (patch).
                Some(u) => (u.pos, if u.is_squad() { 'G' } else { 'r' }),
                None => continue,
            },
            _ => continue,
        };
        commands.spawn(on_hex(hex, ring.clone(), pal(key), 1.1));
    }

    // Enemy threats: the step hex (purple ring) and a red line to the planned target. The hit chances come
    // after the loop, because their places depend on each other.
    let (mut chances, mut lines) = (Vec::new(), Vec::new());
    for t in &view.threats {
        let (Some(enemy), Some(target)) = (view.unit(t.enemy), t.target.and_then(|id| view.unit(id))) else {
            continue;
        };
        let from = t.move_to.unwrap_or(enemy.pos);
        if let Some(step) = t.move_to {
            commands.spawn(on_hex(step, ring.clone(), pal('P'), 1.2));
        }
        let [a, b] = [from, target.pos].map(|h| layout.hex_center(h)).map(|(x, y)| (x as f32, y as f32));
        commands.spawn((place.line(a, b, s as f32, pal('r').with_alpha(0.85), 1.5), ChildOf(root)));
        if let Some(hit) = t.target_hit() {
            let text = format!("{}%", hit.chance);
            lines.push((from, target.pos, text.len()));
            chances.push(text);
        }
    }
    let marks: Vec<(Hex, bool)> = view.units.iter().map(|u| (u.pos, u.has_offer())).collect();
    for (text, label) in chances.into_iter().zip(layout.threat_labels(&lines, &marks)) {
        commands.spawn(fill(label, pal('k'), 6.0));
        commands.spawn((place.label(label, LABEL_FONT * session.frame.sf, pal('C'), text, 6.1), ChildOf(root)));
    }

    // Units, HP bars and map labels.
    for u in &view.units {
        let shot = UnitShot { unit: u.clone(), from: u.pos, to: u.pos, part: 1.0, alpha: 1.0 };
        draw_unit(commands, place, &layout, sprites, &shot, ChildOf(root));
    }
}

/// Puts the hover ring on the hex under the mouse.
fn move_cursor(
    session: Res<SessionRes>,
    mut cursor: Single<(&mut Transform, &mut Visibility, &mut Sprite), With<HoverCursor>>,
) {
    let (transform, visibility, sprite) = &mut *cursor;
    let session = &session.0;
    match session.hover() {
        Some(h) => {
            let (place, hex) = (Place(session.frame), session.map_layout().sprite_box(h));
            transform.translation = place.center(hex, 9.0);
            sprite.custom_size = Some(place.size(hex));
            **visibility = Visibility::Visible;
        }
        None => **visibility = Visibility::Hidden,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use brassblight_core::Action;
    use brassblight_render::input::{MUTATE_KEYS, offered};
    use brassblight_render::view::legal_actions;

    /// The first game (from seed 1 on) in which the active unit has a mutation offer. The squad only
    /// attacks, moves away from the start and ends its turns.
    fn with_offer() -> Session {
        for seed in 1..=40 {
            let mut s = Session::new(seed);
            s.key(Key::Launch);
            for _ in 0..300 {
                let Some(game) = s.campaign.expedition() else { break };
                let legal = legal_actions(game);
                if offered(&legal).count() == 3 {
                    return s;
                }
                let start = brassblight_core::Hex::new(0, 0);
                let here = brassblight_render::view::View::from_game(game).active().unwrap().pos;
                let action = legal
                    .iter()
                    .find(|a| matches!(a, Action::Attack { .. }))
                    .or_else(|| legal.iter().find(|a| matches!(a, Action::Move { to } if to.distance(start) > here.distance(start))))
                    .unwrap_or(&Action::EndTurn)
                    .to_string();
                s.apply_all(&[action]).unwrap();
            }
        }
        panic!("no game with an offer");
    }

    #[test]
    fn q_w_and_t_take_the_bonus_and_f1_to_f3_do_nothing() {
        let codes = [KeyCode::KeyQ, KeyCode::KeyW, KeyCode::KeyT];
        for (i, code) in codes.into_iter().enumerate() {
            assert_eq!(format!("Key{}", MUTATE_KEYS[i]), format!("{code:?}"));
            let (mut by_key, mut by_text) = (with_offer(), with_offer());
            let bonus = offered(&legal_actions(by_text.campaign.expedition().unwrap())).nth(i).unwrap().to_string();
            by_key.key(key_of(code).unwrap());
            by_text.apply_all(&[bonus]).unwrap();
            assert_eq!(by_key.campaign.snapshot(), by_text.campaign.snapshot(), "{code:?}");
        }
        let mut s = with_offer();
        let before = s.campaign.snapshot();
        for code in [KeyCode::F1, KeyCode::F2, KeyCode::F3] {
            assert_eq!(key_of(code), Some(Key::Other), "{code:?}");
            s.key(key_of(code).unwrap());
            assert_eq!(s.campaign.snapshot(), before);
        }
    }

    #[test]
    fn m_is_the_market_key_and_p_is_the_planet_key() {
        assert_eq!(key_of(KeyCode::KeyC), Some(Key::Search));
        assert_eq!(key_of(KeyCode::KeyB), Some(Key::Absorb));
        assert_eq!(key_of(KeyCode::KeyM), Some(Key::Market));
        assert_eq!(key_of(KeyCode::KeyP), Some(Key::Planet));
        assert_eq!(key_of(KeyCode::KeyH), Some(Key::Help));
    }
}
