//! Brassblight render mode (Bevy). See README.md for the controls and the screenshot mode.
//!
//! The scene is drawn again from the game state whenever it changes (turn-based, so this is
//! cheap). Window mode reads mouse and keys; screenshot mode renders to an offscreen image, saves
//! one PNG and exits, without a window or a display.

use bevy::app::ScheduleRunnerPlugin;
use bevy::asset::RenderAssetUsages;
use bevy::camera::RenderTarget;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::sprite::Anchor;
use bevy::text::TextBackgroundColor;
use bevy::window::{ExitCondition, PrimaryWindow, WindowResolution};
use bevy::winit::WinitPlugin;
use brassblight_core::{Action, Card, Game, Hex};
use brassblight_render::input::Key;
use brassblight_render::layout::{self, LABEL_FONT, Layout, TILE, screen_to_world};
use brassblight_render::panel::{Click, Style};
use brassblight_render::rows::screen_rows;
use brassblight_render::session::{Options, Session, parse_actions};
use brassblight_render::sheet::{SHEET_FONT, SheetCell, sheet_cells};
use brassblight_render::view::{CACHE_SPRITE, Fog, POD_SPRITE, TRAP_SPRITE, View, WRECK_SPRITE, legal_actions};
use brassblight_render::{SCREEN_H, SCREEN_W, map_layout};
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

#[derive(Resource)]
struct SessionRes(Session);

#[derive(Resource)]
struct Screen {
    layout: Layout,
}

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
struct Sheet(Vec<SheetCell>);

#[derive(Resource)]
struct ScreenshotJob {
    path: PathBuf,
    target: Handle<Image>,
    frames: u32,
    started: Instant,
    requested: bool,
}

/// Everything drawn from the game state; despawned and drawn again on each change.
#[derive(Component)]
struct Drawn;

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

fn main() -> AppExit {
    let opts = match Options::parse(std::env::args().skip(1)) {
        Ok(o) => o,
        Err(e) => return fail(&e),
    };
    let mut session = Session::new(opts.seed);
    if let Some(path) = &opts.actions {
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) => return fail(&format!("cannot read {}: {e}", path.display())),
        };
        let applied = parse_actions(&text).and_then(|actions| session.apply_all(&actions));
        if let Err(e) = applied {
            return fail(&format!("{}: {e}", path.display()));
        }
    }
    if opts.market
        && let Err(e) = session.open_market()
    {
        return fail(&format!("--market: {e}"));
    }
    if let Some(card) = opts.card
        && let Err(e) = session.select_card(card)
    {
        return fail(&format!("--card: {e}"));
    }
    let layout = map_layout(Game::MAP_RADIUS);

    let mut app = App::new();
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
                target: Handle::default(),
                frames: 0,
                started: Instant::now(),
                requested: false,
            })
            .add_systems(Update, drive_screenshot);
        }
        None => {
            let window = Window {
                title: format!("Brassblight (seed {})", opts.seed),
                resolution: WindowResolution::new(SCREEN_W as u32, SCREEN_H as u32).with_scale_factor_override(1.0),
                resizable: false,
                ..default()
            };
            app.add_plugins(DefaultPlugins.set(WindowPlugin { primary_window: Some(window), ..default() }))
                .add_systems(Update, read_input.before(redraw));
        }
    }
    app.insert_resource(ClearColor(Color::srgb_u8(0x22, 0x1c, 0x20)));
    if opts.sprites {
        let cells = match sheet_cells() {
            Ok(c) => c,
            Err(e) => return fail(&format!("--sprites: {e}")),
        };
        // The ground colour fills the image.
        return app
            .insert_resource(ClearColor(pal('e')))
            .insert_resource(Sheet(cells))
            .add_systems(Startup, (setup, draw_sheet).chain())
            .run();
    }
    app.insert_resource(SessionRes(session))
        .insert_resource(Screen { layout })
        .add_systems(Startup, setup)
        .add_systems(Update, (redraw, move_cursor).chain())
        .run()
}

/// Draws the sprite sheet: each sprite with its id and its manifest status.
fn draw_sheet(mut commands: Commands, sheet: Res<Sheet>, sprites: Res<SpriteImages>) {
    for cell in &sheet.0 {
        let r = cell.sprite;
        commands.spawn((
            Sprite {
                image: sprites.get(cell.id),
                custom_size: Some(Vec2::new(r.w as f32, r.h as f32)),
                ..default()
            },
            Transform::from_translation(world(r.x, r.y, r.w, r.h, 1.0)),
        ));
        for (i, (text, key)) in [(cell.id.to_string(), 'w'), (format!("status: {}", cell.status), 'B')].into_iter().enumerate() {
            let (x, y) = cell.text_pos(i as i32);
            let (tx, ty) = screen_to_world(x as f32, y as f32, SCREEN_W as f32, SCREEN_H as f32);
            commands.spawn((
                Text2d::new(text),
                TextFont { font_size: FontSize::Px(SHEET_FONT), ..default() },
                TextColor(pal(key)),
                Anchor::TOP_LEFT,
                Transform::from_xyz(tx, ty, 2.0),
            ));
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
            let mut target =
                Image::new_target_texture(SCREEN_W as u32, SCREEN_H as u32, TextureFormat::Rgba8UnormSrgb, None);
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

/// Window mode: mouse and keys.
fn read_input(
    mut session: ResMut<SessionRes>,
    screen: Res<Screen>,
    window: Single<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    let session = &mut session.0;
    let cursor = window.cursor_position();
    // The hover ring belongs to the map.
    session.hover = cursor
        .map(|p| screen.layout.pixel_to_hex(p.x, p.y))
        .filter(|h| session.campaign.expedition().is_some() && Session::on_map(*h));
    if mouse.just_pressed(MouseButton::Left)
        && let Some(p) = cursor
    {
        session.click_at(p.x, p.y);
    } else if mouse.get_just_pressed().next().is_some() {
        session.key(Key::Other);
    }
    for code in keys.get_just_pressed() {
        if let Some(key) = key_of(*code) {
            session.key(key);
        }
    }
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

/// World position of the centre of a `w` x `h` box with its top-left corner at screen `(x, y)`.
fn world(x: i32, y: i32, w: i32, h: i32, z: f32) -> Vec3 {
    let (wx, wy) = screen_to_world((x * 2 + w) as f32 / 2.0, (y * 2 + h) as f32 / 2.0, SCREEN_W as f32, SCREEN_H as f32);
    Vec3::new(wx, wy, z)
}

/// A sprite covering the hex `h`.
fn hex_sprite(layout: &Layout, h: Hex, image: Handle<Image>, tint: Color, z: f32) -> impl Bundle {
    let (x, y) = layout.hex_top_left(h);
    let size = layout.sprite_size();
    (
        Sprite { image, color: tint, custom_size: Some(Vec2::splat(size as f32)), ..default() },
        Transform::from_translation(world(x, y, size, size, z)),
        Drawn,
    )
}

/// A solid rectangle in screen pixels.
fn rect(x: i32, y: i32, w: i32, h: i32, color: Color, z: f32) -> impl Bundle {
    (Sprite::from_color(color, Vec2::new(w as f32, h as f32)), Transform::from_translation(world(x, y, w, h, z)), Drawn)
}

/// `rect` for a rectangle of the layout.
fn fill(r: layout::Rect, color: Color, z: f32) -> impl Bundle {
    rect(r.x, r.y, r.w, r.h, color, z)
}

fn small_text(text: String, color: Color, size: f32, at: Vec3) -> impl Bundle {
    (
        Text2d::new(text),
        TextFont { font_size: FontSize::Px(size), ..default() },
        TextColor(color),
        TextBackgroundColor(Color::srgba_u8(0x1a, 0x14, 0x18, 0xc0)),
        Transform::from_translation(at),
        Drawn,
    )
}

/// Draws the current screen again when the state changed: the map with the panel, the ship or the
/// result.
fn redraw(
    mut commands: Commands,
    mut session: ResMut<SessionRes>,
    screen: Res<Screen>,
    sprites: Res<SpriteImages>,
    drawn: Query<Entity, With<Drawn>>,
) {
    let session = &mut session.0;
    if !session.dirty {
        return;
    }
    session.dirty = false;
    for e in &drawn {
        commands.entity(e).despawn();
    }
    if let Some(game) = session.campaign.expedition() {
        draw_map(&mut commands, session, game, &screen.layout, &sprites);
    }
    draw_text(&mut commands, session);
}

/// Draws the map, units, markers and threats of the running expedition.
fn draw_map(commands: &mut Commands, session: &Session, game: &Game, layout: &Layout, sprites: &SpriteImages) {
    let s = layout.scale;
    let view = View::from_game(game);
    let white = Color::WHITE;

    // Terrain under the fog: unseen hexes are not drawn (background); remembered hexes get a
    // half-transparent dark overlay in the shape of the hex (the same sprite, tinted black).
    let ring = sprites.get("highlight");
    for t in &view.tiles {
        let h = t.hex();
        let fog = view.fog(h);
        if fog != Fog::Unseen {
            let image = sprites.get(view.tile_sprite_id(h, &session.known_rocks));
            commands.spawn(hex_sprite(layout, h, image.clone(), white, 0.0));
            if fog == Fog::Remembered {
                commands.spawn(hex_sprite(layout, h, image, Color::srgba(0.0, 0.0, 0.0, 0.55), 0.5));
            }
        }
        // The landing zone is always shown: a white ring, also on unseen hexes.
        if t.landing {
            commands.spawn(hex_sprite(layout, h, ring.clone(), pal('w').with_alpha(0.7), 0.9));
        }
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
            commands.spawn(hex_sprite(layout, h, sprites.get(id), white, z));
        }
    }

    // Markers for the legal actions of the active unit, and the active unit itself.
    if let Some(active) = view.active() {
        commands.spawn(hex_sprite(layout, active.pos, ring.clone(), pal('B'), 1.0));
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
        commands.spawn(hex_sprite(layout, hex, ring.clone(), pal(key), 1.1));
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
            commands.spawn(hex_sprite(layout, step, ring.clone(), pal('P'), 1.2));
        }
        let (ax, ay) = layout.hex_center(from);
        let (bx, by) = layout.hex_center(target.pos);
        let a = Vec2::from(screen_to_world(ax as f32, ay as f32, SCREEN_W as f32, SCREEN_H as f32));
        let b = Vec2::from(screen_to_world(bx as f32, by as f32, SCREEN_W as f32, SCREEN_H as f32));
        let d = b - a;
        commands.spawn((
            Sprite::from_color(pal('r').with_alpha(0.85), Vec2::new(d.length(), s as f32)),
            Transform::from_translation(((a + b) / 2.0).extend(1.5)).with_rotation(Quat::from_rotation_z(d.y.atan2(d.x))),
            Drawn,
        ));
        if let Some(hit) = t.target_hit() {
            let text = format!("{}%", hit.chance);
            lines.push((from, target.pos, text.len()));
            chances.push(text);
        }
    }
    let marks: Vec<(Hex, bool)> = view.units.iter().map(|u| (u.pos, u.has_offer())).collect();
    for (text, label) in chances.into_iter().zip(layout.threat_labels(&lines, &marks)) {
        commands.spawn(fill(label, pal('k'), 6.0));
        commands.spawn(small_text(text, pal('C'), LABEL_FONT, world(label.x, label.y, label.w, label.h, 6.1)));
    }

    // Units, HP bars and map labels.
    for u in &view.units {
        // A turned pilot also has a red ring and a red label.
        let turned = u.is_turned();
        commands.spawn(hex_sprite(layout, u.pos, sprites.get(u.sprite_id()), white, 2.0));
        if turned {
            commands.spawn(hex_sprite(layout, u.pos, ring.clone(), pal('r'), 2.1));
        }
        // The places come from the layout, so that the threat labels can stay away from them.
        let bar = layout.hp_bar(u.pos);
        commands.spawn(fill(bar, pal('k'), 3.0));
        let hp_w = (bar.w * u.hp as i32 / u.max_hp.max(1) as i32).max(1);
        let hp_color = if u.is_squad() { pal('G') } else { pal('r') };
        commands.spawn(fill(layout::Rect { w: hp_w, ..bar }, hp_color, 3.1));
        let glyph = layout.glyph_box(u.pos);
        let at = world(glyph.x, glyph.y, glyph.w, glyph.h, 5.0);
        commands.spawn(small_text(u.glyph(), pal(if turned { 'r' } else { 'w' }), 4.0 * s as f32, at));
        // Top-right corner: a squad unit with an open mutation offer, also when it is not active.
        if u.has_offer() {
            // A white plus on a dark square, so that it does not mix with the colours of the mechs.
            let mark = layout.offer_mark(u.pos);
            commands.spawn(fill(mark, pal('k'), 5.0));
            commands.spawn(rect(mark.x + s, mark.y + 3 * s, 5 * s, s, pal('w'), 5.1));
            commands.spawn(rect(mark.x + 3 * s, mark.y + s, s, 5 * s, pal('w'), 5.1));
        }
    }
}

/// Draws the text rows of the current screen on their background.
fn draw_text(commands: &mut Commands, session: &Session) {
    let (area, rows) = screen_rows(session);
    commands.spawn(rect(area.x, area.y, area.w, area.h, Color::srgb_u8(0x2c, 0x24, 0x28), 0.0));
    for (i, row) in rows.into_iter().enumerate() {
        let (x, y) = area.row_pos(i);
        // A bar behind each line that a click can use.
        if row.click.as_ref().is_some_and(|c| !matches!(c, Click::Locked { .. })) {
            commands.spawn(rect(area.x + 4, y, area.w - 8, area.row_h - 1, Color::srgb_u8(0x40, 0x36, 0x3a), 0.5));
        }
        let color = match row.style {
            Style::Title | Style::Accent => pal('B'),
            Style::Heading => pal('T'),
            Style::Normal => pal('w'),
            Style::Dim => pal('s'),
            Style::Good => pal('G'),
            Style::Bad => pal('C'),
        };
        let (tx, ty) = screen_to_world(x as f32, y as f32, SCREEN_W as f32, SCREEN_H as f32);
        commands.spawn((
            Text2d::new(row.text),
            TextFont { font_size: FontSize::Px(area.font_size), ..default() },
            TextColor(color),
            Anchor::TOP_LEFT,
            Transform::from_xyz(tx, ty, 1.0),
            Drawn,
        ));
    }
}

/// Puts the hover ring on the hex under the mouse.
fn move_cursor(
    session: Res<SessionRes>,
    screen: Res<Screen>,
    mut cursor: Single<(&mut Transform, &mut Visibility, &mut Sprite), With<HoverCursor>>,
) {
    let (transform, visibility, sprite) = &mut *cursor;
    match session.0.hover {
        Some(h) => {
            let (x, y) = screen.layout.hex_top_left(h);
            let size = TILE * screen.layout.scale;
            transform.translation = world(x, y, size, size, 9.0);
            sprite.custom_size = Some(Vec2::splat(size as f32));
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
    }
}
