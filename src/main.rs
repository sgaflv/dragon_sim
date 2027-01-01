//! Dragon Sim. Without `--model`: the dragon on a meadow in a wide land, ready to fly (`flight.rs`, `terrain.rs`).
//! With `--model`: the model viewer, a ground with a 1 m grid, light, a free camera and one model with its clips.
//! What the game will be: docs/goal.md. The conventions are in docs/technical.md.
//!
//!   cargo run --release -- [--model PATH under assets/] [--textures high|low] [--capture DIR [--from FRAME] [--every FRAMES]] [--clouds high|low|off] [--quality high|low] [--fps 60] [--stills DIR]

use std::f32::consts::FRAC_PI_2;
use std::path::PathBuf;

use bevy::asset::{AssetMetaCheck, LoadState};
use bevy::gltf::Gltf;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{CursorGrabMode, CursorOptions, MonitorSelection, PrimaryWindow, WindowMode};
use bevy::world_serialization::WorldAssetRoot;

mod aero;
mod animate;
mod bonds;
mod combat;
mod duel;
mod flight;
mod gait;
mod griffons;
mod hearts;
mod lair;
mod load;
mod look;
mod mobs;
mod parley;
mod people;
mod ragdoll;
mod raids;
mod riders;
mod rival;
mod roads;
mod signs;
mod talk;
mod talks;
mod terrain;
mod textures;
mod travellers;
mod troops;
mod villages;
mod voices;
mod wings;
use textures::*;

/// Frames to wait before each picture (shadows settle, clips advance) and after it (the file is written).
const SETTLE: u32 = 45;
const WRITE: u32 = 60;
/// Where `--capture` stands and looks: name, eye, target.
const VIEWS: [(&str, Vec3, Vec3); 4] = [
    ("front", Vec3::new(0.0, 1.7, 9.0), Vec3::new(0.0, 1.2, 0.0)),
    ("three_quarter", Vec3::new(6.0, 3.0, 6.5), Vec3::new(0.0, 1.0, 0.0)),
    ("side", Vec3::new(9.0, 1.7, 0.0), Vec3::new(0.0, 1.2, 0.0)),
    ("back", Vec3::new(0.0, 2.5, -9.0), Vec3::new(0.0, 1.2, 0.0)),
];
const DIGITS: [KeyCode; 9] = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9];

struct Options {
    model: Option<String>,
    capture: Option<PathBuf>,
    from: u32,
    /// with `--capture`: a small picture every so many frames
    every: Option<u32>,
    textures: TextureQuality,
    clouds: look::Clouds,
    /// the most pictures a second (0: as the screen shows), and cheaper pictures (`load`)
    fps: u32,
    low: bool,
    stills: Option<PathBuf>,
    /// the first signs of the names of the stills to take; empty: all
    only: String,
}

/// The model on show, while it loads and afterwards.
#[derive(Resource)]
struct Shown {
    path: String,
    gltf: Handle<Gltf>,
    status: Status,
    /// Clip names in alphabetical order, as the number keys choose them.
    clips: Vec<(String, AnimationNodeIndex)>,
    graph: Handle<AnimationGraph>,
}
#[derive(PartialEq)]
enum Status {
    Loading,
    Ready,
    Failed(String),
}

#[derive(Resource)]
struct Capture {
    dir: PathBuf,
    view: usize,
    frame: u32,
}

#[derive(Component)]
struct FlyCam {
    yaw: f32,
    pitch: f32,
}
#[derive(Component)]
struct StatusText;

fn main() -> AppExit {
    let opts = match parse_args(given().into_iter()) {
        Ok(Some(o)) => o,
        Ok(None) => {
            println!("dragon_sim: [--model PATH relative to assets/] [--textures high|low] [--capture DIR [--from FRAME] [--every FRAMES]] [--clouds high|low|off] [--quality high|low] [--fps 60] [--stills DIR [--only 135]]");
            return AppExit::Success;
        }
        Err(e) => {
            eprintln!("{e}");
            return AppExit::error();
        }
    };
    let mut app = App::new();
    // no model has settings of its own (.meta): in the browser every vain question for them is a trip to the server
    let files = AssetPlugin { meta_check: if cfg!(target_arch = "wasm32") { AssetMetaCheck::Never } else { AssetMetaCheck::default() }, ..default() };
    app.add_plugins(DefaultPlugins.set(files).set(WindowPlugin {
        primary_window: Some(Window { title: "Dragon Sim".into(), resolution: if opts.stills.is_some() { (960, 540).into() } else if opts.every.is_some() { (800, 450).into() } else { (1600, 900).into() }, canvas: Some("#game".into()), fit_canvas_to_parent: true, ..default() }),
        ..default()
    }))
    .add_plugins(TexturesPlugin(opts.textures))
    .add_systems(Update, toggle_fullscreen);
    #[cfg(not(target_arch = "wasm32"))]
    app.add_systems(Update, quit_on_f10);
    // pictures for a file are made as fast as they can be
    let fps = if opts.capture.is_some() || opts.stills.is_some() { None } else { Some(opts.fps) };
    app.add_plugins(load::LoadPlugin { fps, low: opts.low });
    let Some(path) = opts.model else {
        // the game: the land and the dragon
        app.add_plugins(((look::LookPlugin { clouds: opts.clouds, stills: opts.stills.clone(), only: opts.only }, terrain::TerrainPlugin, roads::RoadsPlugin), flight::FlightPlugin { capture: opts.capture, from: opts.from, every: opts.every }, animate::AnimatePlugin, combat::CombatPlugin, villages::VillagesPlugin, mobs::MobsPlugin, ragdoll::RagdollPlugin, rival::RivalPlugin, people::PeoplePlugin, (bonds::BondsPlugin, riders::RidersPlugin, lair::LairPlugin, raids::RaidsPlugin, travellers::TravellersPlugin, signs::SignsPlugin, duel::DuelPlugin), (troops::TroopsPlugin, griffons::GriffonsPlugin)));
        return app.run();
    };
    app.insert_resource(ClearColor(Color::srgb(0.52, 0.64, 0.76)))
        .insert_resource(GlobalAmbientLight { color: Color::srgb(0.9, 0.94, 1.0), brightness: 350.0, ..default() })
        .add_systems(Startup, setup)
        .add_systems(Update, (track_loading, choose_clip, status_text).chain().run_if(resource_exists::<Shown>));
    {
        let gltf = app.world().resource::<AssetServer>().load(path.clone());
        app.insert_resource(Shown { path, gltf, status: Status::Loading, clips: Vec::new(), graph: Handle::default() });
    }
    if let Some(dir) = opts.capture {
        app.insert_resource(Capture { dir, view: 0, frame: 0 }).add_systems(Update, capture_step.after(track_loading));
    } else {
        app.add_systems(Update, (grab_cursor, mouse_look, fly_move).chain());
    }
    app.run()
}

/// The options: from the command line, or in the browser from the address (`?quality=high&clouds=off`).
#[cfg(not(target_arch = "wasm32"))]
fn given() -> Vec<String> {
    std::env::args().skip(1).collect()
}
#[cfg(target_arch = "wasm32")]
fn given() -> Vec<String> {
    let asked = web_sys::window().and_then(|w| w.location().search().ok()).unwrap_or_default();
    from_address(&asked)
}
/// Only the options that make sense in a browser; the others write files.
#[cfg(any(target_arch = "wasm32", test))]
fn from_address(asked: &str) -> Vec<String> {
    let pairs = asked.trim_start_matches('?').split('&').filter_map(|p| p.split_once('='));
    pairs.filter(|(k, _)| ["quality", "clouds", "textures", "model"].contains(k)).flat_map(|(k, v)| [format!("--{k}"), v.to_string()]).collect()
}

/// `None`: help was asked for.
fn parse_args(mut args: impl Iterator<Item = String>) -> Result<Option<Options>, String> {
    let mut o = Options { model: None, capture: None, from: 0, every: None, textures: TextureQuality::default(), clouds: look::Clouds::Low, fps: load::FPS, low: true, stills: None, only: String::new() };
    // the clouds follow the quality unless they are asked for by themselves
    let mut clouds = None;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--model" => o.model = Some(args.next().ok_or("--model needs a path relative to assets/")?),
            "--capture" => o.capture = Some(args.next().ok_or("--capture needs a directory")?.into()),
            "--from" => o.from = args.next().and_then(|n| n.parse().ok()).ok_or("--from needs a frame of the scripted run")?,
            "--textures" => o.textures = TextureQuality::parse(args.next()),
            "--clouds" => clouds = Some(look::Clouds::parse(args.next().as_deref()).ok_or("--clouds needs high, low or off")?),
            "--fps" => o.fps = args.next().and_then(|n| n.parse().ok()).ok_or("--fps needs a number (0: as many as the screen shows)")?,
            "--quality" => {
                o.low = match args.next().as_deref() {
                    Some("low") => true,
                    Some("high") => false,
                    _ => return Err("--quality needs high or low".into()),
                }
            }
            "--stills" => o.stills = Some(args.next().ok_or("--stills needs a directory")?.into()),
            "--every" => o.every = Some(args.next().and_then(|v| v.parse().ok()).filter(|n| *n > 0).ok_or("--every needs a number of frames")?),
            "--only" => o.only = args.next().ok_or("--only needs the numbers of the stills, such as 135")?,
            "-h" | "--help" => return Ok(None),
            _ => return Err(format!("unknown option '{a}' (--help lists them)")),
        }
    }
    o.clouds = clouds.unwrap_or(if o.low { look::Clouds::Low } else { look::Clouds::High });
    Ok(Some(o))
}

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, shown: Option<Res<Shown>>) {
    // ground with a 1 m grid, for scale
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(400.0, 400.0))),
        MeshMaterial3d(materials.add(StandardMaterial { base_color: Color::srgb(0.33, 0.36, 0.27), perceptual_roughness: 0.95, ..default() })),
    ));
    let line = materials.add(StandardMaterial { base_color: Color::srgb(0.24, 0.27, 0.20), unlit: true, ..default() });
    let (along_x, along_z) = (meshes.add(Cuboid::new(40.0, 0.002, 0.015)), meshes.add(Cuboid::new(0.015, 0.002, 40.0)));
    for i in -20..=20 {
        let p = i as f32;
        commands.spawn((Mesh3d(along_x.clone()), MeshMaterial3d(line.clone()), Transform::from_xyz(0.0, 0.002, p)));
        commands.spawn((Mesh3d(along_z.clone()), MeshMaterial3d(line.clone()), Transform::from_xyz(p, 0.002, 0.0)));
    }
    // a post as tall as a man (1.8 m), beside the spot where a model stands
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.06, 1.8))),
        MeshMaterial3d(materials.add(StandardMaterial { base_color: Color::srgb(0.80, 0.45, 0.20), perceptual_roughness: 0.8, ..default() })),
        Transform::from_xyz(2.0, 0.9, 0.0),
    ));
    // warm key light with shadows, cool fill
    commands.spawn((
        DirectionalLight { illuminance: 10000.0, shadow_maps_enabled: true, color: Color::srgb(1.0, 0.95, 0.86), ..default() },
        Transform::from_xyz(4.0, 7.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight { illuminance: 2500.0, color: Color::srgb(0.75, 0.84, 1.0), ..default() },
        Transform::from_xyz(-5.0, 3.0, -3.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    let (_, eye, target) = VIEWS[0];
    let view = Transform::from_translation(eye).looking_at(target, Vec3::Y);
    let (yaw, pitch, _) = view.rotation.to_euler(EulerRot::YXZ);
    commands.spawn((Camera3d::default(), view, FlyCam { yaw, pitch }));
    if shown.is_some() {
        commands.spawn((
            StatusText,
            Text::new("Loading..."),
            TextFont { font_size: 18.0.into(), ..default() },
            Node { position_type: PositionType::Absolute, left: px(12), top: px(10), ..default() },
        ));
    }
}

/// Puts the model into the world as soon as it is there; an error is shown, not hidden.
fn track_loading(mut commands: Commands, assets: Res<AssetServer>, gltfs: Res<Assets<Gltf>>, mut graphs: ResMut<Assets<AnimationGraph>>, mut shown: ResMut<Shown>) {
    if shown.status != Status::Loading {
        return;
    }
    if let LoadState::Failed(e) = assets.load_state(shown.gltf.id()) {
        error!("{} failed to load: {e}", shown.path);
        shown.status = Status::Failed(e.to_string());
        return;
    }
    if !assets.is_loaded_with_dependencies(&shown.gltf) {
        return;
    }
    let Some(gltf) = gltfs.get(&shown.gltf) else { return };
    let Some(scene) = gltf.default_scene.clone().or_else(|| gltf.scenes.first().cloned()) else {
        shown.status = Status::Failed("the file has no scene".into());
        return;
    };
    let mut named: Vec<_> = gltf.named_animations.iter().map(|(n, h)| (n.to_string(), h.clone())).collect();
    named.sort_by(|a, b| a.0.cmp(&b.0));
    let mut graph = AnimationGraph::new();
    let root = graph.root;
    let clips = named.into_iter().map(|(n, h)| (n, graph.add_clip(h, 1.0, root))).collect();
    commands.spawn(WorldAssetRoot(scene));
    shown.clips = clips;
    shown.graph = graphs.add(graph);
    shown.status = Status::Ready;
}

/// Plays Idle (or the first clip) at the start, and clip 1-9 on the number keys, in a loop.
fn choose_clip(mut commands: Commands, keys: Res<ButtonInput<KeyCode>>, shown: Res<Shown>, new: Query<Entity, (With<AnimationPlayer>, Without<AnimationGraphHandle>)>, mut players: Query<&mut AnimationPlayer>) {
    if shown.clips.is_empty() {
        return;
    }
    let first = shown.clips.iter().position(|c| c.0 == "Idle").unwrap_or(0);
    for e in &new {
        commands.entity(e).insert(AnimationGraphHandle(shown.graph.clone()));
        if let Ok(mut p) = players.get_mut(e) {
            p.play(shown.clips[first].1).repeat();
        }
    }
    let Some((_, node)) = DIGITS.iter().position(|k| keys.just_pressed(*k)).and_then(|i| shown.clips.get(i)) else { return };
    for mut p in &mut players {
        p.stop_all();
        p.play(*node).repeat();
    }
}

fn status_text(shown: Res<Shown>, mut text: Query<(&mut Text, &mut TextColor), With<StatusText>>) {
    if !shown.is_changed() {
        return;
    }
    let Ok((mut t, mut c)) = text.single_mut() else { return };
    t.0 = match &shown.status {
        Status::Loading => format!("Loading {} ...", shown.path),
        Status::Failed(e) => format!("{} failed to load: {e}", shown.path),
        Status::Ready => shown.clips.iter().take(9).enumerate().fold(shown.path.clone(), |s, (i, c)| s + &format!("\n{}  {}", i + 1, c.0)),
    };
    if matches!(shown.status, Status::Failed(_)) {
        c.0 = Color::srgb(1.0, 0.25, 0.2);
    }
}

/// `--capture`: pictures from all sides, then the end; exit code 1 if the model did not load.
fn capture_step(mut commands: Commands, mut cap: ResMut<Capture>, shown: Option<Res<Shown>>, mut cam: Query<&mut Transform, With<FlyCam>>, mut exit: MessageWriter<AppExit>) {
    match shown.as_ref().map(|s| &s.status) {
        Some(Status::Loading) => return,
        Some(Status::Failed(_)) => {
            exit.write(AppExit::error());
            return;
        }
        _ => {}
    }
    let Some((name, eye, target)) = VIEWS.get(cap.view) else {
        exit.write(AppExit::Success);
        return;
    };
    cap.frame += 1;
    if cap.frame == 1
        && let Ok(mut t) = cam.single_mut()
    {
        *t = Transform::from_translation(*eye).looking_at(*target, Vec3::Y);
    }
    if cap.frame == SETTLE {
        if let Err(e) = std::fs::create_dir_all(&cap.dir) {
            error!("{}: {e}", cap.dir.display());
            exit.write(AppExit::error());
            return;
        }
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(cap.dir.join(format!("{name}.png"))));
    }
    if cap.frame >= SETTLE + WRITE {
        cap.view += 1;
        cap.frame = 0;
    }
}

/// Click: the mouse turns the camera. Esc: lets the cursor go.
fn grab_cursor(mut cursor: Query<&mut CursorOptions, With<PrimaryWindow>>, mouse: Res<ButtonInput<MouseButton>>, keys: Res<ButtonInput<KeyCode>>) {
    let Ok(mut c) = cursor.single_mut() else { return };
    if mouse.just_pressed(MouseButton::Left) {
        (c.grab_mode, c.visible) = (CursorGrabMode::Locked, false);
    }
    if keys.just_pressed(KeyCode::Escape) {
        (c.grab_mode, c.visible) = (CursorGrabMode::None, true);
    }
}

fn mouse_look(motion: Res<AccumulatedMouseMotion>, cursor: Query<&CursorOptions, With<PrimaryWindow>>, mut cam: Query<(&mut Transform, &mut FlyCam)>) {
    if motion.delta == Vec2::ZERO || !cursor.single().is_ok_and(|c| c.grab_mode != CursorGrabMode::None) {
        return;
    }
    let Ok((mut t, mut fc)) = cam.single_mut() else { return };
    fc.yaw -= motion.delta.x * 0.0025;
    fc.pitch = (fc.pitch - motion.delta.y * 0.0025).clamp(-FRAC_PI_2 + 0.01, FRAC_PI_2 - 0.01);
    t.rotation = Quat::from_euler(EulerRot::YXZ, fc.yaw, fc.pitch, 0.0);
}

/// WASD over the ground, Space / left Ctrl up and down, left Shift faster.
fn fly_move(keys: Res<ButtonInput<KeyCode>>, time: Res<Time>, mut cam: Query<(&mut Transform, &FlyCam)>) {
    let Ok((mut t, fc)) = cam.single_mut() else { return };
    let turn = Quat::from_rotation_y(fc.yaw);
    let ways = [(KeyCode::KeyW, turn * Vec3::NEG_Z), (KeyCode::KeyS, turn * Vec3::Z), (KeyCode::KeyD, turn * Vec3::X), (KeyCode::KeyA, turn * Vec3::NEG_X), (KeyCode::Space, Vec3::Y), (KeyCode::ControlLeft, Vec3::NEG_Y)];
    let way: Vec3 = ways.iter().filter(|w| keys.pressed(w.0)).map(|w| w.1).sum();
    let speed = if keys.pressed(KeyCode::ShiftLeft) { 20.0 } else { 5.0 };
    t.translation += way.normalize_or_zero() * speed * time.delta_secs();
    t.translation.y = t.translation.y.max(0.1);
}

#[cfg(not(target_arch = "wasm32"))]
fn quit_on_f10(keys: Res<ButtonInput<KeyCode>>, mut exit: MessageWriter<AppExit>) {
    if keys.just_pressed(KeyCode::F10) {
        exit.write(AppExit::Success);
    }
}

fn toggle_fullscreen(keys: Res<ButtonInput<KeyCode>>, mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    if keys.just_pressed(KeyCode::F11)
        && let Ok(mut w) = windows.single_mut()
    {
        w.mode = match w.mode {
            WindowMode::Windowed => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
            _ => WindowMode::Windowed,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(line: &str) -> Result<Option<Options>, String> {
        parse_args(line.split_whitespace().map(String::from))
    }

    #[test]
    fn options_are_read() {
        let o = parse("--model models/a/a.glb --textures low --capture out --from 90").unwrap().unwrap();
        assert_eq!((o.model.as_deref(), o.textures), (Some("models/a/a.glb"), TextureQuality::Low));
        assert_eq!((o.capture, o.from), (Some(PathBuf::from("out")), 90));
        assert_eq!((parse("").unwrap().unwrap().fps, parse("--fps 0").unwrap().unwrap().fps), (60, 0));
        let look = |line: &str| parse(line).unwrap().map(|o| (o.low, o.clouds)).unwrap();
        assert_eq!((look(""), look("--quality low")), ((true, look::Clouds::Low), (true, look::Clouds::Low)));
        assert_eq!((look("--quality high"), look("--clouds high")), ((false, look::Clouds::High), (true, look::Clouds::High)));
        assert!(parse("--quality").is_err());
        assert_eq!(parse("--clouds off --quality low").unwrap().unwrap().clouds, look::Clouds::Off);
        assert!(parse("--flight old").is_err() && parse("--from x").is_err());
        assert!(parse("--help").unwrap().is_none());
        assert!(parse("--model").is_err() && parse("--nonsense").is_err());
    }

    #[test]
    fn the_address_gives_options_too() {
        assert_eq!(from_address("?quality=high&clouds=off"), ["--quality", "high", "--clouds", "off"]);
        assert!(from_address("").is_empty() && from_address("?capture=out&x").is_empty());
    }
}
