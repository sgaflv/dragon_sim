//! Signs on the screen: over every village and city its name and how it regards the dragon, and a red arrow to the place
//! that is under attack. While that place is out of view the arrow stands at the edge of the screen and points the way
//! to turn; near the place it points at the closest raider instead. In a fight a ring stands round the enemy the fire would
//! go for, red once it is in reach, and small arrows point to those that hunt the dragon out of view.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::ui::UiSystems;

use crate::bonds::Bonds;
use crate::combat::{Banner, Destroyed};
use crate::duel::Duel;
use crate::flight::{Dragon, Flight};
use crate::riders::{Hoards, Power, chests, meadow_near};
use crate::raids::{Foe, Raider, Raids};
use crate::villages::{name, sites};

/// Names are shown from this near to this far (m); over the last part of it they fade. Nearer, the lines at the top right
/// tell the same.
const NAMES_FROM: f32 = 140.0;
const NAMES_TO: f32 = 1800.0;
const FADE: f32 = 500.0;
/// The signs float so high over the ground of a village, and of a city (m).
const OVER_VILLAGE: f32 = 32.0;
const OVER_CITY: f32 = 55.0;
/// Names shrink with the distance to this size (1: as near).
const SMALLEST: f32 = 0.7;
/// The arrow points at the raiders themselves when the dragon is this near the place (m).
const AT_RAIDERS: f32 = 300.0;
/// Room kept free between the arrow and the edges of the screen: at the sides, the top (the texts), the bottom (px).
const SIDE: f32 = 50.0;
const TOP: f32 = 200.0;
const BOTTOM: f32 = 50.0;
/// Sizes on the screen: a sign's text box, the arrow, how far the arrow's text stands from it (px).
const BOX: Vec2 = Vec2::new(300.0, 44.0);
/// A sign moves up at most this far (px) to make room for another.
const LIFT_MOST: f32 = 150.0;
const ARROW: f32 = 34.0;
const TEXT_OFF: Vec2 = Vec2::new(125.0, 44.0);
/// The arrow stands so far above the place's sign point (px), and beats so fast (rad/s).
const ABOVE_PLACE: f32 = 20.0;
const BEAT: f32 = 5.0;
/// Names keep off the texts in the upper corners, left and right, and off the announcement: its size, and where its middle
/// is (part of the screen's height; px).
const CORNERS: [Vec2; 2] = [Vec2::new(920.0, 135.0), Vec2::new(500.0, 200.0)];
const BANNER: Vec2 = Vec2::new(1000.0, 90.0);
const BANNER_AT: (f32, f32) = (0.2, 35.0);
/// Points of the arrow's picture along each side.
const PICTURE: u32 = 64;
/// The ring round the marked enemy (px), and the arrows to the nearest hunters: how many, their size (px), within (m).
const RING: f32 = 54.0;
const HUNTERS: usize = 3;
const HUNTER: f32 = 24.0;
const HUNTERS_WITHIN: f32 = 350.0;
/// The names over the women in the lair: so high over their feet (m), and above this part of the screen during a talk.
const OVER_HEAD: f32 = 2.4;
const TALK_FROM: f32 = 0.68;
const AMBER: Color = Color::srgb(1.0, 0.7, 0.2);
const RED: Color = Color::srgb(1.0, 0.25, 0.15);

#[derive(Component)]
struct NameSign(usize);
#[derive(Component)]
struct RoadSign;
#[derive(Component)]
struct WomanSign(usize);
#[derive(Component)]
struct LairSign;
#[derive(Component)]
struct GoldSign;
#[derive(Component)]
struct MeadowSign;
#[derive(Component)]
struct Arrow;
#[derive(Component)]
struct Ring;
#[derive(Component)]
struct RingText;
#[derive(Component)]
struct Hunter(usize);
#[derive(Component)]
struct ArrowText;
/// The arrow of this frame: the place it leads to, and what it and its text cover.
#[derive(Resource, Default)]
struct Pointing(Option<(usize, [Rect; 2])>);

/// What the texts already set this frame cover. Those that matter more are set first.
#[derive(Resource, Default)]
struct Taken(Vec<Rect>);
impl Taken {
    /// Room for a sign at `p`, or just above what is in its way there, and takes it; None if that is too far up.
    fn find(&mut self, p: Vec2) -> Option<Vec2> {
        let mut at = p;
        while let Some(t) = self.0.iter().find(|t| !t.intersect(name_box(at)).is_empty()) {
            at.y = t.min.y - BOX.y / 2.0 - 1.0;
            if at.y < BOX.y / 2.0 || p.y - at.y > LIFT_MOST {
                return None;
            }
        }
        self.0.push(name_box(at));
        Some(at)
    }
}

pub struct SignsPlugin;
impl Plugin for SignsPlugin {
    fn build(&self, app: &mut App) {
        // after the camera has moved, before the screen is laid out
        app.init_resource::<Pointing>().init_resource::<Taken>().add_systems(Startup, setup).add_systems(PostUpdate, (arrow, names, gold, meadow, home, travellers, court, foes).chain().before(UiSystems::Prepare));
    }
}

/// A white arrow head that points up.
fn arrow_picture() -> Image {
    // a triangle with a notch in its base
    picture(|x, y| (y - x.abs()).min(1.0 - 0.3 * (1.0 - x.abs()) - y))
}
fn ring_picture() -> Image {
    picture(|x, y| 0.05 - (Vec2::new(x, y * 2.0 - 1.0).length() - 0.88).abs() * 0.5)
}
/// A white picture of what is `inside` (more than 0; x from -1 to 1, y from 0 down to 1), its edge one point soft.
fn picture(inside: impl Fn(f32, f32) -> f32) -> Image {
    let n = PICTURE as f32;
    let mut data = Vec::with_capacity((PICTURE * PICTURE * 4) as usize);
    for y in 0..PICTURE {
        for x in 0..PICTURE {
            let (x, y) = ((x as f32 + 0.5) / n * 2.0 - 1.0, (y as f32 + 0.5) / n);
            let inside = inside(x, y);
            data.extend([255, 255, 255, ((inside * n * 0.7 + 0.5).clamp(0.0, 1.0) * 255.0) as u8]);
        }
    }
    Image::new(Extent3d { width: PICTURE, height: PICTURE, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD)
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let text = |size: f32| {
        (
            Text::new(""),
            TextFont { font_size: size.into(), ..default() },
            TextShadow { offset: Vec2::splat(1.5), color: Color::BLACK },
            TextLayout::justify(Justify::Center),
            Node { position_type: PositionType::Absolute, width: px(BOX.x), ..default() },
            UiTransform::IDENTITY,
            Visibility::Hidden,
            // under the other texts
            GlobalZIndex(-1),
        )
    };
    for i in 0..sites().len() {
        commands.spawn((NameSign(i), text(18.0), TextColor(Color::WHITE)));
    }
    for i in 0..crate::riders::WOMEN.len() {
        commands.spawn((WomanSign(i), text(16.0), TextColor(Color::WHITE)));
    }
    commands.spawn((RoadSign, text(16.0), TextColor(Color::srgb(0.95, 0.92, 0.80))));
    commands.spawn((LairSign, text(17.0), TextColor(Color::srgb(0.75, 0.90, 1.0))));
    commands.spawn((GoldSign, text(17.0), TextColor(Color::srgb(1.0, 0.82, 0.25))));
    commands.spawn((MeadowSign, text(17.0), TextColor(Color::srgb(1.0, 0.70, 0.85))));
    commands.spawn((ArrowText, text(18.0), TextColor(RED)));
    let head = images.add(arrow_picture());
    let sign = |image: Handle<Image>, color: Color, size: f32| (ImageNode { image, color, ..default() }, Node { position_type: PositionType::Absolute, width: px(size), height: px(size), ..default() }, UiTransform::IDENTITY, Visibility::Hidden, GlobalZIndex(-1));
    commands.spawn((Arrow, sign(head.clone(), RED, ARROW)));
    for i in 0..HUNTERS {
        commands.spawn((Hunter(i), sign(head.clone(), AMBER, HUNTER)));
    }
    commands.spawn((Ring, sign(images.add(ring_picture()), AMBER, RING)));
    commands.spawn((RingText, text(16.0), TextColor(AMBER)));
}

/// Where the sign of a place floats.
fn over(site: usize) -> Vec3 {
    let s = &sites()[site];
    Vec3::new(s.centre.x, s.ground + if s.city { OVER_CITY } else { OVER_VILLAGE }, s.centre.y)
}

/// What the player sees with: where the camera is, how far it sees up from its middle (tan of the angle), the screen (px).
struct Eye {
    cam: Transform,
    tan: f32,
    screen: Vec2,
}
type Cameras<'w, 's> = Query<'w, 's, (&'static Transform, &'static Projection, &'static Camera), With<Camera3d>>;
fn eye(cameras: &Cameras) -> Option<Eye> {
    let (t, p, c) = cameras.single().ok()?;
    let Projection::Perspective(p) = p else { return None };
    Some(Eye { cam: *t, tan: (p.fov / 2.0).tan(), screen: c.logical_viewport_size()? })
}
impl Eye {
    /// Where a point of the land is on the screen (px from the top left), if it is before the camera.
    fn see(&self, p: Vec3) -> Option<Vec2> {
        let v = self.cam.rotation.inverse() * (p - self.cam.translation);
        (v.z < -0.1).then(|| self.screen / 2.0 + Vec2::new(v.x, -v.y) / (-v.z * self.tan) * self.screen.y / 2.0)
    }
    /// Where the arrow to a point stands, and the way it points on the screen: down at the point, `lift` px over it, or
    /// from the edge toward where it lies.
    fn arrow(&self, p: Vec3, lift: f32) -> (Vec2, Vec2) {
        let (min, max) = (Vec2::new(SIDE, TOP), (self.screen - Vec2::new(SIDE, BOTTOM)).max(Vec2::new(SIDE, TOP) + 1.0));
        let middle = (min + max) / 2.0;
        let seen = self.see(p).map(|s| s - Vec2::Y * lift);
        if let Some(s) = seen.filter(|s| s.cmpge(min).all() && s.cmple(max).all()) {
            return (s, Vec2::Y);
        }
        let way = match seen {
            Some(s) => s - middle,
            // behind: at the bottom, on the side to turn to
            None => {
                let v = self.cam.rotation.inverse() * (p - self.cam.translation);
                Vec2::new(v.x, v.y.abs().max(1.0))
            }
        }
        .normalize_or(Vec2::Y);
        let half = (max - min) / 2.0;
        let reach = (half.x / way.x.abs().max(1e-4)).min(half.y / way.y.abs().max(1e-4));
        (middle + way * reach, way)
    }
}

/// What a name covers: most are narrower than their box.
fn name_box(centre: Vec2) -> Rect {
    Rect::from_center_size(centre, BOX * Vec2::new(0.75, 1.0))
}
fn corners(screen: Vec2) -> [Rect; 2] {
    let [left, right] = CORNERS;
    [Rect::from_corners(Vec2::ZERO, left), Rect::from_corners(Vec2::new(screen.x - right.x, 0.0), Vec2::new(screen.x, right.y))]
}

fn distance_text(m: f32) -> String {
    if m < 1000.0 { format!("{:.0} m", (m / 10.0).round() * 10.0) } else { format!("{:.1} km", m / 1000.0) }
}
/// Feared places red, at peace yellow, friends green.
fn regard_colour(regard: f32) -> Color {
    match regard {
        r if r < 0.0 => Color::srgb(1.0, 0.55, 0.45),
        r if r < crate::bonds::FRIEND => Color::srgb(1.0, 0.92, 0.65),
        _ => Color::srgb(0.6, 1.0, 0.6),
    }
}
fn put(node: &mut Node, centre: Vec2, size: Vec2) {
    let at = centre - size / 2.0;
    (node.left, node.top) = (px(at.x), px(at.y));
}
fn write(text: &mut Text, new: String) {
    if text.0 != new {
        text.0 = new;
    }
}

#[allow(clippy::type_complexity)]
fn names(bonds: Res<Bonds>, pointing: Res<Pointing>, mut all: ResMut<Taken>, banner: Query<&Text, (With<Banner>, Without<NameSign>)>, cameras: Cameras, dragon: Query<&Flight, With<Dragon>>, mut signs: Query<(&NameSign, &mut Text, &mut TextColor, &mut Node, &mut UiTransform, &mut Visibility)>) {
    let (Some(eye), Ok(f)) = (eye(&cameras), dragon.single()) else { return };
    let mut near: Vec<_> = signs.iter_mut().map(|s| (sites()[s.0.0].centre.distance(f.pos.xz()), s)).collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    // the nearer one is shown where two would cover each other, none over the other texts
    let taken = &mut all.0;
    taken.clear();
    taken.extend(corners(eye.screen));
    if banner.iter().any(|t| !t.0.is_empty()) {
        taken.push(Rect::from_center_size(Vec2::new(eye.screen.x / 2.0, eye.screen.y * BANNER_AT.0 + BANNER_AT.1), BANNER));
    }
    taken.extend(pointing.0.iter().flat_map(|p| p.1));
    let raided = pointing.0.map(|p| p.0);
    let (carried, at_home) = (bonds.with(), crate::lair::inside(f.pos));
    for (d, (sign, mut text, mut colour, mut node, mut turn, mut seen)) in near {
        let at = eye.see(over(sign.0)).filter(|p| {
            let on_screen = p.cmpge(Vec2::ZERO).all() && p.cmple(eye.screen).all();
            // the arrow names the place under attack itself
            // the home of the one it carries is shown from everywhere; in the cave the rock hides them all
            !at_home && d > NAMES_FROM && (d < NAMES_TO || carried == Some(sign.0)) && raided != Some(sign.0) && on_screen && taken.iter().all(|t| t.intersect(name_box(*p)).is_empty())
        });
        seen.set_if_neq(if at.is_some() { Visibility::Visible } else { Visibility::Hidden });
        let Some(p) = at else { continue };
        taken.push(name_box(p));
        let regard = bonds.regard(sign.0);
        if carried == Some(sign.0) {
            write(&mut text, format!("{}: the home of {}\n{}", name(sign.0), crate::riders::who(sign.0).name, distance_text(d)));
            colour.set_if_neq(TextColor(Color::srgb(1.0, 0.80, 0.90)));
        } else {
            write(&mut text, format!("{}\n{} ({regard:+.0})", name(sign.0), bonds.words(sign.0)));
            colour.set_if_neq(TextColor(regard_colour(regard).with_alpha(((NAMES_TO - d) / FADE).clamp(0.0, 1.0))));
        }
        turn.scale = Vec2::splat(1.0 + (SMALLEST - 1.0) * (d / NAMES_TO).min(1.0));
        put(&mut node, p, BOX);
    }
}

/// While one with an eye for treasure is with the dragon, a sign stands over the nearest hidden chest; the more she trusts it, the
/// farther she tells (m at full trust).
const GOLD_WITHIN: f32 = 2600.0;
#[allow(clippy::type_complexity)]
fn gold(mut taken: ResMut<Taken>, bonds: Res<Bonds>, hoards: Res<Hoards>, cameras: Cameras, dragon: Query<&Flight, With<Dragon>>, mut sign: Query<(&mut Text, &mut Node, &mut Visibility), With<GoldSign>>) {
    let (Some(eye), Ok(f), Ok((mut text, mut node, mut seen))) = (eye(&cameras), dragon.single(), sign.single_mut()) else { return };
    let near = chests().iter().enumerate().filter(|(i, _)| hoards.left[*i]).map(|(_, p)| (p.distance(f.pos), *p)).min_by(|a, b| a.0.total_cmp(&b.0));
    // one that was told of is shown from anywhere
    let told = hoards.told.map(|i| (chests()[i].distance(f.pos), chests()[i]));
    let at = told.or(near.filter(|(d, _)| *d < GOLD_WITHIN * bonds.power(Power::Treasure))).and_then(|(d, p)| Some((d, eye.see(p + Vec3::Y * 6.0)?))).and_then(|(d, p)| Some((d, taken.find(p)?)));
    seen.set_if_neq(if at.is_some() { Visibility::Visible } else { Visibility::Hidden });
    if let Some((d, p)) = at {
        write(&mut text, format!("hidden gold\n{}", distance_text(d)));
        put(&mut node, p, BOX);
    }
}

/// While a captive waits for amends: over the nearest meadow where flowers grow.
fn meadow(mut taken: ResMut<Taken>, bonds: Res<Bonds>, cameras: Cameras, dragon: Query<&Flight, With<Dragon>>, mut sign: Query<(&mut Text, &mut Node, &mut Visibility), With<MeadowSign>>) {
    let (Some(eye), Ok(f), Ok((mut text, mut node, mut seen))) = (eye(&cameras), dragon.single(), sign.single_mut()) else { return };
    let near = if bonds.people.iter().flatten().any(|p| p.needs_flowers()) { meadow_near(f.pos.xz()) } else { None };
    let at = near.and_then(|m| Some((m.distance(f.pos), eye.see(m + Vec3::Y * 6.0)?))).and_then(|(d, p)| Some((d, taken.find(p)?)));
    seen.set_if_neq(if at.is_some() { Visibility::Visible } else { Visibility::Hidden });
    if let Some((d, p)) = at {
        write(&mut text, format!("wild flowers\n{}", distance_text(d)));
        put(&mut node, p, BOX);
    }
}

/// Over the nearest people on the road, who they are.
const TRAVELLERS_WITHIN: f32 = 700.0;
fn travellers(mut taken: ResMut<Taken>, bands: Res<crate::travellers::Travellers>, cameras: Cameras, dragon: Query<&Flight, With<Dragon>>, mut sign: Query<(&mut Text, &mut Node, &mut Visibility), With<RoadSign>>) {
    let (Some(eye), Ok(f), Ok((mut text, mut node, mut seen))) = (eye(&cameras), dragon.single(), sign.single_mut()) else { return };
    let near = bands.bands.iter().map(|b| (b.at().distance(f.pos), b)).filter(|x| x.0 < TRAVELLERS_WITHIN).min_by(|a, b| a.0.total_cmp(&b.0));
    let at = near.and_then(|(d, b)| Some((d, b.who(), eye.see(b.at() + Vec3::Y * 5.0)?))).filter(|x| x.2.y > CORNERS[1].y && x.2.cmple(eye.screen).all()).and_then(|(d, who, p)| Some((d, who, taken.find(p)?)));
    seen.set_if_neq(if at.is_some() { Visibility::Visible } else { Visibility::Hidden });
    if let Some((d, who, p)) = at {
        write(&mut text, format!("{who}\n{}", distance_text(d)));
        put(&mut node, p, BOX);
    }
}

/// In the lair a name stands over each who lives there, so that one knows whom to choose; amber over the one spoken to.
fn court(mut taken: ResMut<Taken>, bonds: Res<Bonds>, talk: Res<crate::talk::Talk>, cameras: Cameras, dragon: Query<&Flight, With<Dragon>>, mut signs: Query<(&WomanSign, &mut Text, &mut TextColor, &mut Node, &mut Visibility)>) {
    let (Some(eye), Ok(f)) = (eye(&cameras), dragon.single()) else { return };
    let here = crate::lair::near(f.pos.x, f.pos.z, crate::lair::GROUNDS);
    // the talk covers the lower part of the screen
    let low = eye.screen.y * if talk.open { TALK_FROM } else { 1.0 };
    for (sign, mut text, mut colour, mut node, mut seen) in &mut signs {
        let at = bonds.stand.get(sign.0).filter(|_| here).and_then(|(i, at)| Some((*i, eye.see(*at + Vec3::Y * OVER_HEAD)?))).filter(|(_, p)| p.x > 0.0 && p.x < eye.screen.x && p.y > CORNERS[1].y && p.y < low);
        seen.set_if_neq(if at.is_some() { Visibility::Visible } else { Visibility::Hidden });
        if let Some((i, p)) = at {
            write(&mut text, crate::riders::who(i).name.into());
            colour.set_if_neq(TextColor(if talk.open && talk.site == Some(i) { AMBER } else { Color::WHITE }));
            // whom to choose must stay readable: without room she keeps her place
            put(&mut node, taken.find(p).unwrap_or(p), BOX);
        }
    }
}

/// The dragon always knows where its lair is.
fn home(mut taken: ResMut<Taken>, cameras: Cameras, dragon: Query<&Flight, With<Dragon>>, mut sign: Query<(&mut Text, &mut Node, &mut Visibility), With<LairSign>>) {
    let (Some(eye), Ok(f), Ok((mut text, mut node, mut seen))) = (eye(&cameras), dragon.single(), sign.single_mut()) else { return };
    let at = crate::lair::place().0 + Vec3::Y * 24.0;
    let far = at.distance(f.pos);
    let p = eye.see(at).filter(|p| far > 90.0 && p.y > CORNERS[1].y && p.cmple(eye.screen).all()).and_then(|p| taken.find(p));
    seen.set_if_neq(if p.is_some() { Visibility::Visible } else { Visibility::Hidden });
    if let Some(p) = p {
        write(&mut text, format!("your lair\n{}", distance_text(far)));
        put(&mut node, p, BOX);
    }
}

#[allow(clippy::type_complexity)]
fn arrow(
    time: Res<Time>,
    raids: Res<Raids>,
    mut pointing: ResMut<Pointing>,
    cameras: Cameras,
    dragon: Query<&Flight, With<Dragon>>,
    raiders: Query<(&Raider, &Transform), Without<Destroyed>>,
    mut arrow: Query<(&mut Node, &mut UiTransform, &mut Visibility), (With<Arrow>, Without<ArrowText>)>,
    mut label: Query<(&mut Text, &mut Node, &mut Visibility), With<ArrowText>>,
) {
    let (Ok((mut node, mut turn, mut seen)), Ok((mut text, mut text_node, mut text_seen))) = (arrow.single_mut(), label.single_mut()) else { return };
    let (Some(raid), Some(eye), Ok(f)) = (&raids.now, eye(&cameras), dragon.single()) else {
        seen.set_if_neq(Visibility::Hidden);
        text_seen.set_if_neq(Visibility::Hidden);
        pointing.0 = None;
        return;
    };
    let far = sites()[raid.site].centre.distance(f.pos.xz());
    let foe = if far < AT_RAIDERS {
        raiders.iter().filter(|(r, _)| r.site == raid.site && !r.leaving).map(|(_, t)| t.translation).min_by(|a, b| a.distance(f.pos).total_cmp(&b.distance(f.pos)))
    } else {
        None
    };
    let (one, many) = if raid.foe == Foe::Griffons { ("griffon", "griffons") } else { ("black dragon", "black dragon") };
    let (to, lift, words) = match foe {
        Some(p) => (p, ARROW, format!("{one}\n{}", distance_text(p.distance(f.pos)))),
        None => (over(raid.site), ABOVE_PLACE, format!("Defend {}!\n{many}, {}", name(raid.site), distance_text(far))),
    };
    let (at, way) = eye.arrow(to, lift);
    put(&mut node, at, Vec2::splat(ARROW));
    // the picture points up; the screen's y goes down
    turn.rotation = Rot2::radians(way.x.atan2(-way.y));
    turn.scale = Vec2::splat(1.0 + 0.12 * (time.elapsed_secs() * BEAT).sin());
    write(&mut text, words);
    let text_at = at - way * TEXT_OFF;
    put(&mut text_node, text_at, BOX);
    pointing.0 = Some((raid.site, [Rect::from_center_size(at, Vec2::splat(ARROW)), Rect::from_center_size(text_at, BOX)]));
    seen.set_if_neq(Visibility::Visible);
    text_seen.set_if_neq(Visibility::Visible);
}

/// The ring round the marked enemy, and the arrows to the hunters that are out of view.
#[allow(clippy::type_complexity)]
fn foes(
    duel: Res<Duel>,
    pointing: Res<Pointing>,
    cameras: Cameras,
    dragon: Query<&Flight, With<Dragon>>,
    mut ring: Query<(&mut Node, &mut ImageNode, &mut Visibility), (With<Ring>, Without<RingText>, Without<Hunter>)>,
    mut label: Query<(&mut Text, &mut Node, &mut Visibility), (With<RingText>, Without<Hunter>)>,
    mut arrows: Query<(&Hunter, &mut Node, &mut UiTransform, &mut Visibility)>,
) {
    let (Some(eye), Ok(f), Ok((mut node, mut picture, mut seen)), Ok((mut text, mut text_node, mut text_seen))) = (eye(&cameras), dragon.single(), ring.single_mut(), label.single_mut()) else { return };
    let on_screen = |p: Vec3| eye.see(p).filter(|s| s.cmpge(Vec2::ZERO).all() && s.cmple(eye.screen).all());
    let mark = duel.marked().or(duel.watched()).filter(|_| f.flying()).and_then(|m| Some((m, on_screen(m.at)?)));
    let shown = if mark.is_some() { Visibility::Visible } else { Visibility::Hidden };
    seen.set_if_neq(shown);
    text_seen.set_if_neq(shown);
    if let Some((m, p)) = mark {
        let far = m.at.distance(f.pos);
        put(&mut node, p, Vec2::splat(RING));
        picture.color = if Duel::in_reach(f, m) { RED } else { AMBER };
        write(&mut text, format!("{} {}", m.name, distance_text(far)));
        put(&mut text_node, p + Vec2::Y * (RING / 2.0 + 30.0), BOX);
    }
    let mut hidden: Vec<_> = duel.foes.iter().filter(|x| x.hunting && on_screen(x.at).is_none()).map(|x| (x.at.distance(f.pos), x.at)).filter(|x| x.0 < HUNTERS_WITHIN).collect();
    hidden.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (h, mut node, mut turn, mut seen) in &mut arrows {
        // the arrow of a raid may point at the same one already
        let at = hidden.get(h.0).map(|x| eye.arrow(x.1, 0.0)).filter(|(at, _)| pointing.0.is_none_or(|p| !p.1[0].inflate(HUNTER).contains(*at)));
        seen.set_if_neq(if at.is_some() { Visibility::Visible } else { Visibility::Hidden });
        if let Some((at, way)) = at {
            put(&mut node, at, Vec2::splat(HUNTER));
            turn.rotation = Rot2::radians(way.x.atan2(-way.y));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Looks along -Z from the middle of the land.
    fn looking() -> Eye {
        Eye { cam: Transform::IDENTITY, tan: 0.5, screen: Vec2::new(1600.0, 900.0) }
    }

    #[test]
    fn signs_in_one_direction_stand_over_each_other() {
        let mut taken = Taken(corners(Vec2::new(1600.0, 900.0)).to_vec());
        let p = Vec2::new(1000.0, 500.0);
        let placed: Vec<_> = [p, p + Vec2::new(40.0, 10.0), p + Vec2::new(-60.0, -8.0)].map(|p| taken.find(p).unwrap()).to_vec();
        assert_eq!(placed[0], p, "the first keeps its place");
        for (i, a) in placed.iter().enumerate() {
            assert!(placed[..i].iter().all(|b| name_box(*a).intersect(name_box(*b)).is_empty()), "{placed:?}");
        }
        assert_eq!(taken.find(Vec2::new(300.0, 500.0)), Some(Vec2::new(300.0, 500.0)), "elsewhere there is room");
        // no room: at the corner texts, and when too many are stacked
        assert_eq!(taken.find(Vec2::new(300.0, 60.0)), None);
        assert!((0..9).any(|_| taken.find(p).is_none()));
    }

    #[test]
    fn points_are_seen_where_they_are() {
        let e = looking();
        assert_eq!(e.see(Vec3::new(0.0, 0.0, -100.0)), Some(Vec2::new(800.0, 450.0)));
        assert_eq!(e.see(Vec3::new(0.0, 50.0, -100.0)), Some(Vec2::new(800.0, 0.0)), "the top edge");
        assert_eq!(e.see(Vec3::new(50.0, 0.0, -100.0)), Some(Vec2::new(1250.0, 450.0)));
        assert_eq!(e.see(Vec3::new(0.0, 0.0, 100.0)), None, "behind");
    }

    #[test]
    fn the_arrow_leads_to_the_place() {
        let e = looking();
        let (at, way) = e.arrow(Vec3::new(0.0, 0.0, -100.0), 40.0);
        assert_eq!((at, way), (Vec2::new(800.0, 410.0), Vec2::Y), "in view it stands over the place and points down");
        let (at, way) = e.arrow(Vec3::new(500.0, 0.0, -100.0), 0.0);
        assert!(way.x > 0.9 && (at.x - (1600.0 - SIDE)).abs() < 1.0, "to the right: {at} {way}");
        let (at, way) = e.arrow(Vec3::new(-100.0, 10.0, 60.0), 0.0);
        assert!(way.x < -0.9 && (at.x - SIDE).abs() < 1.0, "behind on the left: {at} {way}");
        let (at, way) = e.arrow(Vec3::new(0.0, 30.0, 100.0), 0.0);
        assert!(way.y > 0.9 && at.y > 800.0, "right behind: at the bottom {at} {way}");
        // wherever it is, the arrow stays within the free part of the screen
        for k in 0..200 {
            let a = k as f32 * 0.37;
            let (at, way) = e.arrow(Vec3::new(a.sin() * 300.0, (a * 1.7).sin() * 200.0, a.cos() * 300.0), 40.0);
            assert!(at.x > SIDE - 1.0 && at.x < 1601.0 - SIDE && at.y > TOP - 1.0 && at.y < 901.0 - BOTTOM && (way.length() - 1.0).abs() < 1e-3, "{at}");
        }
    }

    #[test]
    fn distances_read_well() {
        assert_eq!((distance_text(347.0), distance_text(2340.0)), ("350 m".into(), "2.3 km".into()));
    }
}
