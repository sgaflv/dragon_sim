//! Villages and cities. A village is a cluster of houses round a watch tower, on the flattest dry land away from the
//! start; a city is ringed by a wall with towers and two gates, with streets of houses round a castle and a cathedral.
//! The ground under each is levelled (`level`, used by `terrain::height`) and trees keep clear of it.
//! Everything can be destroyed (`Building`): what is of wood burns, and the fire spreads to the neighbours; what is of
//! stone does not burn on, but the dragon's fire and its bite break it. Destroyed, a building sinks into dust and
//! flying rubble and leaves a ruin. A village is burnt when all its houses are, a city has fallen when CITY_FALLS of
//! them are.
//! The dragon can perch on roofs, walls and towers (`Perches`); landing on a tower, it smashes the little roof over
//! the platform and knocks the archers off.
//! The models are made by `tools/blender/town.py`. Sites and layouts are plain, repeatable functions of the land.

use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

use bevy::prelude::*;

use crate::animate::{FlameLook, Jaws, Wish, spawn_flame};
use crate::bonds::Bonds;
use crate::combat::{Burnable, Destroyed, Dice, Tally};
use crate::flight::{BODY, Cue, Dragon, Flight, FlySet, Mode};
use crate::terrain::{self, hash, raw_height, smoothstep};

pub const VILLAGES: usize = 9;
pub const CITIES: usize = 3;
/// Candidate sites are tried on a grid this wide (m), shifted a little at random.
const SITE_GRID: f32 = 240.0;
/// The ground is level within FLAT_RADIUS of a village's centre and blends back to the land by BLEND_RADIUS (m).
const FLAT_RADIUS: f32 = 75.0;
const BLEND_RADIUS: f32 = 150.0;
/// The same for a city.
const CITY_FLAT: f32 = 165.0;
const CITY_BLEND: f32 = 330.0;
/// Trees keep this far from a village centre (m).
pub const CLEARING: f32 = 110.0;
const MIN_APART: f32 = 700.0;
/// No village nearer the start than this, nor nearer the world's edge (m).
const START_CLEAR: f32 = 450.0;
const EDGE_CLEAR: f32 = 1000.0;
/// Cities: how far from the start, from the edge of the world, from villages and from each other (m).
const CITY_START_CLEAR: f32 = 800.0;
const CITY_EDGE_CLEAR: f32 = 1100.0;
const CITY_FROM_VILLAGE: f32 = 520.0;
const CITY_APART: f32 = 1200.0;
/// The city wall: a ring of SIDES sides, its towers at this radius (m); a side is PIECES pieces long. The gates are in
/// the middle of two opposite sides.
const WALL_RADIUS: f32 = 140.0;
const SIDES: usize = 12;
const PIECES: usize = 5;
const PIECE: f32 = 12.9;
/// The rings of houses in a city (m), and half the width of the main street and of the one across it.
const CITY_RINGS: [f32; 3] = [56.0, 84.0, 111.0];
const MAIN_STREET: f32 = 7.0;
const CROSS_STREET: f32 = 4.0;
/// The share of its houses that must be destroyed for a city to fall.
const CITY_FALLS: f32 = 0.6;
/// Houses of a village: how many, how far out from the centre (m).
const HOUSES_MIN: u32 = 8;
const HOUSES_MORE: u32 = 6;
const HOUSE_RING: (f32, f32) = (16.0, 62.0);
pub const TOWER_HP: f32 = 120.0;
const CITY_TOWER_HP: f32 = 300.0;
pub const TOWER_HEIGHT: f32 = 14.0;
/// Fire spreads to houses within this distance (m) of one more than half ablaze, at this rate (1/s).
const SPREAD_RANGE: f32 = 18.0;
const SPREAD_RATE: f32 = 0.05;
/// Fire does not spread while this many houses blaze in one place: a burning city is a row of fires, not one flood.
const SPREAD_MOST: usize = 14;
/// A bite at a building takes this much of its health, from no farther than CLAW_REACH m.
const CLAW_HARM: f32 = 70.0;
const CLAW_REACH: f32 = 6.0;
/// A destroyed building sinks into the ground in this time (s), and its rubble lies this long.
const SINK_TIME: f32 = 1.6;
const RUBBLE_TIME: f32 = 9.0;

/// A kind of building: its model (`models/town/NAME.glb`) and its ruin, its size (m: along the ridge, height, depth),
/// how high the dragon stands on it (0: it cannot), its health.
pub struct Model {
    pub name: &'static str,
    ruin: &'static str,
    pub size: Vec3,
    top: f32,
    hp: f32,
    /// people live in it: it counts for the tally and for the fall of the village
    pub home: bool,
    stone: bool,
}
const fn wood(name: &'static str, ruin: &'static str, size: [f32; 3], top: f32, hp: f32, home: bool) -> Model {
    Model { name, ruin, size: Vec3::new(size[0], size[1], size[2]), top, hp, home, stone: false }
}
const fn stone(name: &'static str, ruin: &'static str, size: [f32; 3], top: f32, hp: f32) -> Model {
    Model { name, ruin, size: Vec3::new(size[0], size[1], size[2]), top, hp, home: false, stone: true }
}
pub const MODELS: [Model; 21] = [
    wood("cottage", "cottage_ruin", [8.0, 6.4, 6.0], 5.7, 60.0, true),
    wood("farmhouse", "farmhouse_ruin", [11.0, 7.3, 7.0], 6.5, 80.0, true),
    wood("barn", "barn_ruin", [13.0, 8.6, 8.4], 7.7, 80.0, false),
    wood("smithy", "smithy_ruin", [9.0, 6.1, 6.0], 5.5, 80.0, false),
    wood("inn", "inn_ruin", [13.8, 10.4, 8.8], 9.6, 120.0, true),
    stone("chapel", "chapel_ruin", [13.0, 9.0, 7.0], 8.1, 160.0),
    stone("windmill", "windmill_ruin", [7.0, 12.9, 7.0], 12.4, 160.0),
    wood("stall", "stall_ruin", [4.2, 3.0, 3.0], 0.0, 20.0, false),
    wood("stall_b", "stall_ruin", [4.2, 3.0, 3.0], 0.0, 20.0, false),
    stone("well", "well_ruin", [2.6, 3.5, 2.6], 0.0, 40.0),
    wood("field", "", [16.0, 1.0, 11.0], 0.0, 15.0, false),
    wood("woodpile", "", [3.0, 1.0, 3.0], 0.0, 15.0, false),
    stone("altar", "altar_ruin", [10.4, 6.0, 10.4], 0.0, 200.0),
    wood("town_a", "town_a_ruin", [9.2, 12.6, 9.2], 11.7, 90.0, true),
    wood("town_b", "town_b_ruin", [10.2, 10.0, 8.2], 9.1, 90.0, true),
    wood("town_c", "town_c_ruin", [7.2, 12.8, 8.8], 12.0, 110.0, true),
    wood("guildhall", "guildhall_ruin", [18.6, 15.0, 12.6], 14.0, 260.0, true),
    stone("cathedral", "cathedral_ruin", [30.6, 18.6, 12.6], 17.0, 600.0),
    stone("keep", "keep_ruin", [26.0, 20.7, 26.0], 19.7, 1000.0),
    stone("fountain", "fountain_ruin", [7.2, 4.0, 7.2], 0.0, 120.0),
    stone("wall", "wall_ruin", [13.1, 9.4, 3.6], 8.9, 260.0),
];
/// Places in MODELS.
pub const COTTAGE: usize = 0;
pub const FARMHOUSE: usize = 1;
pub const BARN: usize = 2;
pub const SMITHY: usize = 3;
pub const INN: usize = 4;
pub const CHAPEL: usize = 5;
pub const WINDMILL: usize = 6;
pub const STALL: usize = 7;
pub const STALL_B: usize = 8;
pub const WELL: usize = 9;
pub const FIELD: usize = 10;
pub const WOODPILE: usize = 11;
pub const ALTAR: usize = 12;
pub const TOWN_A: usize = 13;
pub const TOWN_B: usize = 14;
pub const TOWN_C: usize = 15;
pub const GUILDHALL: usize = 16;
pub const CATHEDRAL: usize = 17;
pub const KEEP: usize = 18;
pub const FOUNTAIN: usize = 19;
pub const WALL: usize = 20;
/// The gatehouse, whose middle is open: the dragon stands on its two towers and walks through between them.
const GATE: Model = stone("gatehouse", "gatehouse_ruin", [13.0, 12.6, 6.0], 11.6, 400.0);
pub const GATEHOUSE: usize = MODELS.len();
impl Model {
    /// People come and go at its door.
    pub fn top_of_street(&self) -> bool {
        self.home || matches!(self.name, "barn" | "chapel" | "windmill" | "cathedral" | "keep")
    }
}
pub fn model(i: usize) -> &'static Model {
    MODELS.get(i).unwrap_or(&GATE)
}

pub struct Site {
    pub centre: Vec2,
    pub ground: f32,
    pub seed: u32,
    pub city: bool,
}
impl Site {
    fn flat(&self) -> f32 {
        if self.city { CITY_FLAT } else { FLAT_RADIUS }
    }
    fn blend(&self) -> f32 {
        if self.city { CITY_BLEND } else { BLEND_RADIUS }
    }
    /// The way of a city's main street.
    fn street(&self) -> f32 {
        hash(self.seed as i32, 9, 504) * PI
    }
}
/// The names of the villages, then of the cities.
const NAMES: [&str; VILLAGES + CITIES] = ["Aldermoor", "Brackwater", "Cinderford", "Dunhollow", "Eastmere", "Fernleigh", "Greywick", "Hollin", "Ivelstead", "Karrowgate", "Lornhaven", "Merrowdun"];
pub fn name(site: usize) -> &'static str {
    NAMES[site]
}
/// The ways out of the two gates of a city, from its middle.
pub fn gates(site: usize) -> [Vec2; 2] {
    let along = Vec2::from_angle(sites()[site].street());
    [along, -along]
}
/// The village nearest to the start.
pub fn nearest() -> usize {
    sites().iter().enumerate().filter(|s| !s.1.city).min_by(|a, b| a.1.centre.length().total_cmp(&b.1.centre.length())).map(|x| x.0).unwrap_or(0)
}
/// Does this village offer the dragon a princess? Every other one, and the one after the nearest but one; never the nearest.
pub fn offers(site: usize) -> bool {
    let one_more = (nearest() + 2) % sites().iter().filter(|s| !s.city).count();
    !sites()[site].city && site != nearest() && (site % 2 == (nearest() + 1) % 2 || site == one_more)
}

pub fn sites() -> &'static [Site] {
    static SITES: OnceLock<Vec<Site>> = OnceLock::new();
    SITES.get_or_init(find_sites)
}

/// The villages, on the flattest dry places, well apart; then the cities, where there is room between them.
fn find_sites() -> Vec<Site> {
    let n = ((terrain::SIZE / 2.0 - EDGE_CLEAR) / SITE_GRID) as i32;
    let mut found: Vec<(f32, Site)> = Vec::new();
    for gz in -n..=n {
        for gx in -n..=n {
            let c = Vec2::new(gx as f32 + 0.35 * hash(gx, gz, 501), gz as f32 + 0.35 * hash(gx, gz, 502)) * SITE_GRID;
            if c.length() < START_CLEAR || c.x.abs().max(c.y.abs()) > terrain::SIZE / 2.0 - EDGE_CLEAR {
                continue;
            }
            let h = raw_height(c.x, c.y);
            if !(terrain::SEA + 10.0..170.0).contains(&h) {
                continue;
            }
            // how uneven the ground is round about
            let mut rough = 0.0f32;
            let mut dry = true;
            for k in 0..12 {
                let a = k as f32 / 12.0 * TAU;
                for r in [35.0, 70.0] {
                    let hk = raw_height(c.x + r * a.cos(), c.y + r * a.sin());
                    rough = rough.max((hk - h).abs());
                    dry &= hk > terrain::SEA + 3.0;
                }
            }
            if !dry || rough > 22.0 {
                continue;
            }
            let score = rough + 4.0 * hash(gx, gz, 503);
            found.push((score, Site { centre: c, ground: h, seed: (gx * 7919 + gz * 104729) as u32, city: false }));
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut picked: Vec<Site> = Vec::new();
    for (_, s) in found {
        if picked.len() >= VILLAGES {
            break;
        }
        if picked.iter().all(|p| p.centre.distance(s.centre) > MIN_APART) {
            picked.push(s);
        }
    }
    let villages = picked.len();
    let step = 110.0;
    let edge = terrain::SIZE / 2.0 - CITY_EDGE_CLEAR;
    let n = (edge / step) as i32;
    let mut found: Vec<(f32, Site)> = Vec::new();
    for gz in -n..=n {
        for gx in -n..=n {
            let c = Vec2::new(gx as f32, gz as f32) * step;
            if c.length() < CITY_START_CLEAR || picked.iter().any(|p| p.centre.distance(c) < CITY_FROM_VILLAGE) {
                continue;
            }
            // the city stands at the middle height of its ground
            let mut heights: Vec<f32> = Vec::new();
            for k in 0..16 {
                let a = k as f32 / 16.0 * TAU;
                heights.extend([50.0, 100.0, 160.0].map(|r| raw_height(c.x + r * a.cos(), c.y + r * a.sin())));
            }
            heights.sort_by(f32::total_cmp);
            let (lo, hi) = (heights[0], heights[heights.len() - 1]);
            if lo < terrain::SEA + 2.0 || hi > 190.0 {
                continue;
            }
            let ground = heights[heights.len() / 2].max(terrain::SEA + 10.0);
            found.push((hi - lo, Site { centre: c, ground, seed: (gx * 6151 + gz * 98317) as u32, city: true }));
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, s) in found {
        if picked.len() >= villages + CITIES {
            break;
        }
        if picked[villages..].iter().all(|p| p.centre.distance(s.centre) > CITY_APART) {
            picked.push(s);
        }
    }
    picked
}

/// The ground height `h` at (x, z), levelled round the villages.
pub fn level(x: f32, z: f32, h: f32) -> f32 {
    let mut out = h;
    for s in sites() {
        let d = Vec2::new(x, z).distance(s.centre);
        if d < s.blend() {
            let w = 1.0 - smoothstep(s.flat(), s.blend(), d);
            out += (s.ground - out) * w;
        }
    }
    out
}

/// How far (x, z) is outside the level ground of every village and city, 0 (on it) .. 1 (20 m from its edge, or more).
pub fn outside(x: f32, z: f32) -> f32 {
    sites().iter().map(|s| smoothstep(s.flat(), s.flat() + 20.0, s.centre.distance(Vec2::new(x, z)))).fold(1.0, f32::min)
}

/// Is a village's centre within `r` m of (x, z)? A city counts from as much farther out as it is larger.
pub fn near(x: f32, z: f32, r: f32) -> bool {
    sites().iter().any(|s| s.centre.distance(Vec2::new(x, z)) < r + s.flat() - FLAT_RADIUS)
}

/// How much the ground at (x, z) is trodden bare or paved, 0..1.
pub fn trodden(x: f32, z: f32) -> f32 {
    let mut out = 0.0f32;
    for s in sites() {
        let d = s.centre.distance(Vec2::new(x, z));
        out = out.max(if s.city { 1.0 - smoothstep(136.0, 150.0, d) } else { 0.75 * (1.0 - smoothstep(18.0, 52.0, d)) });
    }
    out
}

/// A building to put up.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    /// place in MODELS
    pub model: usize,
    /// centre on the ground, relative to the centre of the village
    pub pos: Vec2,
    pub yaw: f32,
}
impl Plan {
    /// The way its front looks.
    pub fn front(&self) -> Vec2 {
        Vec2::new(self.yaw.sin(), self.yaw.cos())
    }
    /// The spot before its door.
    pub fn door(&self) -> Vec2 {
        self.pos + self.front() * (model(self.model).size.z / 2.0 + 0.9)
    }
    fn half(&self) -> Vec2 {
        let s = model(self.model).size;
        Vec2::new(s.x, s.z) / 2.0
    }
    /// How deep the point p (relative to the village centre) is inside the footprint widened by `room` m; 0 or less: outside.
    pub fn depth(&self, p: Vec2, room: f32) -> f32 {
        let l = Vec2::from_angle(self.yaw).rotate(p - self.pos).abs();
        let h = self.half() + room;
        (h.x - l.x).min(h.y - l.y)
    }
    /// Do two footprints come nearer than `room` m?
    fn crowds(&self, o: &Plan, room: f32) -> bool {
        // separating axes of the two rectangles
        let axes = |p: &Plan| [Vec2::from_angle(-p.yaw), Vec2::from_angle(-p.yaw).perp()];
        let d = o.pos - self.pos;
        let reach = |p: &Plan, n: Vec2| {
            let [u, v] = axes(p);
            p.half().x * u.dot(n).abs() + p.half().y * v.dot(n).abs()
        };
        axes(self).into_iter().chain(axes(o)).all(|n| d.dot(n).abs() < reach(self, n) + reach(o, n) + room)
    }
}
/// What stands in a village or city: its towers (centres) and its buildings, relative to its centre.
pub struct Layout {
    pub towers: Vec<Vec2>,
    pub plans: Vec<Plan>,
}
/// The yaw with which a front looks along `d`.
fn facing(d: Vec2) -> f32 {
    d.x.atan2(d.y)
}

pub fn layout(i: usize) -> &'static Layout {
    static LAYOUTS: OnceLock<Vec<Layout>> = OnceLock::new();
    &LAYOUTS.get_or_init(|| sites().iter().enumerate().map(|(i, s)| if s.city { city(s) } else { village(s, offers(i)) }).collect())[i]
}

fn village(site: &Site, offers: bool) -> Layout {
    let sd = site.seed;
    let r = |i: u32, k: u32| hash(i as i32, k as i32, sd) * 0.5 + 0.5; // 0..1
    let tower = Vec2::new(8.0, 0.0);
    let want = HOUSES_MIN + (r(0, 1) * HOUSES_MORE as f32) as u32;
    // the large and the rare first, while there is room; (kind, how near and how far from the middle)
    let mut wanted: Vec<(usize, f32, f32)> = Vec::new();
    if offers {
        wanted.push((ALTAR, 60.0, 62.0));
    }
    wanted.push((FIELD, 50.0, 63.0));
    wanted.push((FIELD, 50.0, 63.0));
    wanted.push(if r(0, 2) > 0.5 { (WINDMILL, 45.0, 64.0) } else { (CHAPEL, 26.0, 50.0) });
    wanted.push((BARN, 32.0, 60.0));
    wanted.push((INN, 20.0, 34.0));
    wanted.push((SMITHY, 18.0, 45.0));
    wanted.push((WELL, 11.0, 18.0));
    wanted.push((STALL, 11.0, 24.0));
    wanted.push((STALL_B, 11.0, 24.0));
    wanted.push((WOODPILE, 20.0, 50.0));
    wanted.push((WOODPILE, 20.0, 50.0));
    for k in 0..want {
        wanted.push((if r(k, 3) > 0.6 { FARMHOUSE } else { COTTAGE }, HOUSE_RING.0, HOUSE_RING.1));
    }
    let mut plans: Vec<Plan> = Vec::new();
    let mut i = 10;
    for (kind, near, far) in wanted {
        for _ in 0..300 {
            i += 1;
            let a = r(i, 2) * TAU;
            let out = Vec2::from_angle(a);
            let pos = out * (near + r(i, 4) * (far - near));
            // the doors look to the middle, more or less; the altar looks out over the land
            let yaw = if kind == ALTAR { facing(out) } else { facing(-out) + (r(i, 5) - 0.5) * 0.6 };
            let p = Plan { model: kind, pos, yaw };
            let long = p.half().length();
            let to_tower = p.depth(tower, 4.0);
            if pos.length() + long < FLAT_RADIUS - 0.5 && to_tower < 0.0 && plans.iter().all(|q| !p.crowds(q, if kind == ALTAR || q.model == ALTAR { 6.0 } else { 3.0 })) {
                plans.push(p);
                break;
            }
        }
    }
    Layout { towers: vec![tower], plans }
}

fn city(site: &Site) -> Layout {
    let r = |i: u32, k: u32| hash(i as i32, k as i32, site.seed) * 0.5 + 0.5; // 0..1
    let along = Vec2::from_angle(site.street());
    let across = along.perp();
    let mut plans: Vec<Plan> = Vec::new();
    // the middle: castle and cathedral on either side of the main street, a fountain, market stalls
    plans.push(Plan { model: KEEP, pos: -across * 27.0, yaw: facing(across) });
    plans.push(Plan { model: CATHEDRAL, pos: across * 28.0, yaw: facing(-across) });
    plans.push(Plan { model: FOUNTAIN, pos: Vec2::ZERO, yaw: 0.0 });
    for (k, (x, side)) in [(-30.0, 1.0), (-22.0, 1.0), (22.0, 1.0), (30.0, 1.0), (-30.0, -1.0), (-22.0, -1.0), (22.0, -1.0), (30.0, -1.0)].into_iter().enumerate() {
        plans.push(Plan { model: if k % 2 == 0 { STALL } else { STALL_B }, pos: along * x + across * side * 10.0, yaw: facing(-across * side) });
    }
    // the streets of houses, looking inward, cut by the main street and the one across it
    let mut i = 0;
    for (ring, radius) in CITY_RINGS.into_iter().enumerate() {
        let mut a = 0.0;
        while a < TAU {
            i += 1;
            let dice = r(i, 1);
            let kind = match ring {
                0 if !plans.iter().any(|p| p.model == GUILDHALL) && a > 0.5 => GUILDHALL,
                0 if dice < 0.12 => INN,
                2 if dice < 0.08 => SMITHY,
                2 if dice < 0.14 => BARN,
                2 if dice < 0.32 => COTTAGE,
                _ => [TOWN_A, TOWN_B, TOWN_C][(r(i, 2) * 2.999) as usize],
            };
            let wide = model(kind).size.x;
            let step = (wide + 1.6 + r(i, 3) * 1.5) / radius;
            let out = Vec2::from_angle(a + step / 2.0);
            let p = Plan { model: kind, pos: out * radius, yaw: facing(-out) };
            let half = wide / 2.0;
            let open = p.pos.dot(across).abs() > MAIN_STREET + half.min(model(kind).size.z) && p.pos.dot(along).abs() > CROSS_STREET + half.min(model(kind).size.z);
            if open && plans.iter().all(|q| !p.crowds(q, 1.0)) {
                plans.push(p);
            }
            a += if open { step } else { 0.04 };
        }
    }
    for k in 0..4 {
        let out = Vec2::from_angle(site.street() + 0.6 + k as f32 * TAU / 4.0);
        plans.push(Plan { model: if k % 2 == 0 { WELL } else { WOODPILE }, pos: out * 70.0, yaw: facing(-out) });
    }
    // the wall, its front outward; its corners are the towers
    let mut towers = Vec::new();
    for side in 0..SIDES {
        let a = site.street() + side as f32 / SIDES as f32 * TAU;
        let out = Vec2::from_angle(a);
        let middle = out * WALL_RADIUS * (PI / SIDES as f32).cos();
        for k in 0..PIECES {
            let gate = side % (SIDES / 2) == 0 && k == PIECES / 2;
            plans.push(Plan { model: if gate { GATEHOUSE } else { WALL }, pos: middle + out.perp() * (k as f32 - (PIECES / 2) as f32) * PIECE, yaw: facing(out) });
        }
        towers.push(Vec2::from_angle(a + PI / SIDES as f32) * WALL_RADIUS);
    }
    Layout { towers, plans }
}

#[derive(Component)]
pub struct Building {
    pub site: usize,
    /// place in the layout's plans
    pub plan: usize,
    pub model: usize,
}
/// The sails of a windmill.
#[derive(Component)]
struct Sails;
/// A destroyed building sinking into the ground: seconds so far, its height, the way it leans.
#[derive(Component)]
struct Sinking {
    age: f32,
    tall: f32,
    from: Transform,
    lean: Vec3,
}
/// A piece of rubble in the air or on the ground.
#[derive(Component)]
struct Rubble {
    vel: Vec3,
    spin: Vec3,
    age: f32,
}
#[derive(Component)]
pub struct Tower {
    pub village: usize,
    /// the posts and the pointed roof over the platform, until the dragon lands on them
    roof: Vec<Entity>,
}
#[cfg(test)]
impl Tower {
    /// A tower without a roof, for tests.
    pub fn bare() -> Self {
        Tower { village: 0, roof: Vec::new() }
    }
}
/// A tower the dragon has landed on: its roof is gone.
#[derive(Component)]
pub struct Crushed;

/// Where the dragon can stand above the ground: the ridge of a roof, the platform of a tower.
pub struct Perch {
    pub at: Vec2,
    pub yaw: f32,
    /// half the size of the footprint (along the ridge, across it); a tower's is round, of radius `half.x`
    pub half: Vec2,
    pub round: bool,
    pub top: f32,
    pub owner: Entity,
}
#[derive(Resource, Default)]
pub struct Perches(pub Vec<Perch>);
impl Perch {
    /// Is (x, z) over it, or within `room` m of it?
    fn covers(&self, x: f32, z: f32, room: f32) -> bool {
        let d = Vec2::new(x, z) - self.at;
        if self.round {
            return d.length() < self.half.x + room;
        }
        let l = Vec2::from_angle(self.yaw).rotate(d);
        l.x.abs() < self.half.x + room && l.y.abs() < self.half.y + room
    }
}
impl Perches {
    /// The way to look at `centre` from `dist` m behind along `back` (level, the way the camera looks): the elevation
    /// (rad), no lower than `elev`, at which no building stands between, and how near the camera must come if none is.
    pub fn view(&self, centre: Vec3, back: Vec3, dist: f32, elev: f32) -> (f32, f32) {
        let near: Vec<&Perch> = self.0.iter().filter(|p| p.at.distance(centre.xz()) < dist + p.half.max_element() * 1.5).collect();
        // how far along the line of sight it stays clear
        let clear = |e: f32| -> f32 {
            let way = -back * e.cos() + Vec3::Y * e.sin();
            let mut s = VIEW_FROM;
            while s < dist {
                let p = centre + way * s;
                if near.iter().any(|q| p.y < q.top + 1.0 && q.covers(p.x, p.z, 0.8)) {
                    return s;
                }
                s += 1.0;
            }
            dist
        };
        let mut best = (elev, clear(elev));
        let mut e = elev;
        while best.1 < dist && e < VIEW_STEEPEST {
            e += 0.08;
            let c = clear(e);
            if c > best.1 + 0.5 {
                best = (e, c);
            }
        }
        (best.0, best.1.max(VIEW_NEAREST).min(dist))
    }
    /// The height the dragon stands on at (x, z): the ground, or a roof or a tower there.
    pub fn floor(&self, x: f32, z: f32) -> f32 {
        let mut h = terrain::floor(x, z);
        for p in &self.0 {
            if p.covers(x, z, 0.0) {
                h = h.max(p.top);
            }
        }
        h
    }
}
/// A tower's platform, and how near (m above it) the dragon must come for the roof to give way.
const PLATFORM: f32 = TOWER_HEIGHT + 0.3;
const PLATFORM_RADIUS: f32 = 3.25;
const CRUSH_ABOVE: f32 = 7.0;
/// The camera among houses: the line of sight is looked at from this far off the dragon (m), it rises no steeper than
/// this (rad) and comes no nearer than this (m).
const VIEW_FROM: f32 = 3.0;
const VIEW_STEEPEST: f32 = 1.15;
const VIEW_NEAREST: f32 = 10.0;

#[derive(Resource)]
struct Ruin {
    look: Handle<StandardMaterial>,
    /// by place in MODELS, the gatehouse last
    ruins: Vec<Option<Handle<Mesh>>>,
    towers: [Handle<Mesh>; 2],
    rubble: Handle<Mesh>,
    beam: Handle<Mesh>,
    /// the buildings whole, by place in MODELS
    meshes: Vec<Handle<Mesh>>,
    sails: Handle<Mesh>,
    /// houses in ruins in each village or city, and how many make it fall
    down: Vec<u32>,
    enough: Vec<u32>,
}

pub struct VillagesPlugin;
impl Plugin for VillagesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Perches>().add_systems(Startup, spawn).add_systems(Update, (cue_tower, cue_raze, crush, claw, spread, fall_in, rebuild, sink, tumble, turn_sails).chain().after(FlySet));
    }
}

/// A mesh out of `models/town/NAME.glb`.
pub fn town_mesh(assets: &AssetServer, name: &str, primitive: usize) -> Handle<Mesh> {
    assets.load(GltfAssetLabel::Primitive { mesh: 0, primitive }.from_asset(format!("models/town/{name}.glb")))
}

pub fn spawn(mut commands: Commands, assets: Res<AssetServer>, mut materials: ResMut<Assets<StandardMaterial>>, mut tally: ResMut<Tally>, mut perches: ResMut<Perches>, bonds: Res<Bonds>) {
    // the colours are in the vertices: everything shares one material
    let look = materials.add(StandardMaterial { perceptual_roughness: 0.9, reflectance: 0.2, ..default() });
    let load = |name: &str| town_mesh(&assets, name, 0);
    let all = || (0..=MODELS.len()).map(model);
    let meshes: Vec<Handle<Mesh>> = all().map(|m| load(m.name)).collect();
    let ruins = all().map(|m| (!m.ruin.is_empty()).then(|| load(m.ruin))).collect();
    let tower_meshes = [(load("watchtower"), load("watchtower_roof")), (load("walltower"), load("walltower_roof"))];
    let mut enough = Vec::new();
    for (vi, site) in sites().iter().enumerate() {
        let Layout { towers, plans } = layout(vi);
        let homes = plans.iter().filter(|p| model(p.model).home).count() as u32;
        enough.push(if site.city { (homes as f32 * CITY_FALLS) as u32 } else { homes });
        tally.houses_total += homes;
        for (pi, p) in plans.iter().enumerate() {
            // the altars come later, for a dragon that has earned them
            if p.model != ALTAR || bonds.altar[vi] {
                put_up(&mut commands, &mut perches, &meshes, &look, vi, pi);
            }
        }
        for t in towers {
            let at = Vec3::new(site.centre.x + t.x, site.ground, site.centre.y + t.y);
            let (body, roof) = &tower_meshes[site.city as usize];
            let roof = commands.spawn((Mesh3d(roof.clone()), MeshMaterial3d(look.clone()), Transform::default())).id();
            let burn = Burnable::new(if site.city { CITY_TOWER_HP } else { TOWER_HP }, Vec3::new(3.0, TOWER_HEIGHT / 2.0 + 2.0, 3.0), Vec3::Y * (TOWER_HEIGHT / 2.0 + 2.0));
            let tower = commands
                .spawn((Tower { village: vi, roof: vec![roof] }, if site.city { burn.stone() } else { burn }, Mesh3d(body.clone()), MeshMaterial3d(look.clone()), Transform::from_translation(at)))
                .add_child(roof)
                .id();
            perches.0.push(Perch { at: at.xz(), yaw: 0.0, half: Vec2::splat(PLATFORM_RADIUS), round: true, top: site.ground + PLATFORM, owner: tower });
        }
    }
    commands.insert_resource(Ruin { look, meshes, sails: load("windmill_sails"), ruins, towers: [load("watchtower_ruin"), load("walltower_ruin")], rubble: load("rubble"), beam: load("beam"), down: vec![0; enough.len()], enough });
    info!("villages: {} villages and cities with {} houses", sites().len(), tally.houses_total);
}

/// Puts a building of a layout into the world, with the places on its roof where the dragon can stand.
fn put_up(commands: &mut Commands, perches: &mut Perches, meshes: &[Handle<Mesh>], look: &Handle<StandardMaterial>, vi: usize, pi: usize) -> Entity {
    let (site, p) = (&sites()[vi], &layout(vi).plans[pi]);
    let m = model(p.model);
    let at = Vec3::new(site.centre.x + p.pos.x, site.ground, site.centre.y + p.pos.y);
    // the box in which it burns lies along the world's axes
    let (sn, cs) = (p.yaw.sin().abs(), p.yaw.cos().abs());
    let half = Vec3::new(m.size.x * cs + m.size.z * sn, m.size.y, m.size.x * sn + m.size.z * cs) / 2.0;
    let burn = Burnable::new(m.hp, half, Vec3::Y * m.size.y / 2.0);
    let burn = if m.stone { burn.stone() } else { burn.kindling(1.0, if site.city { 0.3 } else { 0.8 }) };
    let b = commands
        .spawn((Building { site: vi, plan: pi, model: p.model }, burn, Mesh3d(meshes[p.model].clone()), MeshMaterial3d(look.clone()), Transform::from_translation(at).with_rotation(Quat::from_rotation_y(p.yaw))))
        .id();
    if p.model == WINDMILL {
        commands.queue(HangSails(b));
    }
    if m.top > 0.0 {
        let mut perch = |x: f32, half: Vec2| {
            let off = Vec2::from_angle(-p.yaw) * x;
            perches.0.push(Perch { at: at.xz() + off, yaw: p.yaw, half, round: false, top: site.ground + m.top, owner: b });
        };
        match p.model {
            GATEHOUSE => {
                perch(4.65, Vec2::new(1.85, 3.0));
                perch(-4.65, Vec2::new(1.85, 3.0));
            }
            _ => perch(0.0, if p.model == KEEP { Vec2::splat(7.0) } else { Vec2::new(m.size.x, m.size.z) / 2.0 }),
        }
    }
    b
}
/// The sails on a windmill.
struct HangSails(Entity);
impl Command for HangSails {
    type Out = ();
    fn apply(self, world: &mut World) {
        let Some(r) = world.get_resource::<Ruin>() else { return };
        let (sails, look) = (r.sails.clone(), r.look.clone());
        if let Ok(mut e) = world.get_entity_mut(self.0) {
            e.with_child((Sails, Mesh3d(sails), MeshMaterial3d(look), Transform::from_xyz(0.0, 10.5, 3.35)));
        }
    }
}

/// A place builds up one ruin after the other: one in so long (s) at peace with the dragon, and in so long if it fears it;
/// after harm nobody dares for so long (s), nor with the dragon this near (m). A building rises in so long (s). A village
/// burnt to the last house stays empty until it is at peace.
const REBUILD: (f32, f32) = (25.0, 75.0);
const DARE: f32 = 40.0;
const TOO_NEAR: f32 = 45.0;
const RISE_TIME: f32 = 14.0;
/// From this regard on a village that has a woman to offer raises an altar.
pub const ALTAR_FROM: f32 = 35.0;
/// A building going up: seconds so far, its height.
#[derive(Component)]
struct Rising(f32, f32);

/// The people build their houses up again, and altars for a dragon that does them good.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn rebuild(mut commands: Commands, wish: Res<Wish>, mut ruin: ResMut<Ruin>, mut perches: ResMut<Perches>, mut tally: ResMut<Tally>, mut bonds: ResMut<Bonds>, raids: Res<crate::raids::Raids>, mut clocks: Local<Vec<f32>>, ruins: Query<(Entity, &Building, &Transform), With<Destroyed>>, mut rising: Query<(Entity, &Building, &mut Rising, &mut Transform), Without<Destroyed>>) {
    let Some(f) = wish.flight else { return };
    clocks.resize(sites().len(), 0.0);
    for (e, b, mut r, mut t) in &mut rising {
        r.0 += wish.dt;
        let k = (r.0 / RISE_TIME).min(1.0);
        t.translation.y = sites()[b.site].ground - r.1 * (1.0 - k) * (1.0 - k);
        if k >= 1.0 {
            commands.entity(e).remove::<Rising>();
            if b.model == ALTAR {
                bonds.altar[b.site] = true;
                tally.tell(format!("{} has raised an altar for you\nand offers you a princess", name(b.site)));
            }
        }
    }
    for site in 0..sites().len() {
        if raids.at(site) || bonds.since_harm < DARE {
            continue;
        }
        let peace = bonds.peaceful(site);
        clocks[site] += wish.dt;
        if clocks[site] < if peace { REBUILD.0 } else { REBUILD.1 } {
            continue;
        }
        clocks[site] = 0.0;
        let raise = |commands: &mut Commands, perches: &mut Perches, ruin: &Ruin, plan: usize| {
            let e = put_up(commands, perches, &ruin.meshes, &ruin.look, site, plan);
            commands.entity(e).insert(Rising(0.0, model(layout(site).plans[plan].model).size.y));
        };
        let far = |p: Vec2| p.distance(f.pos.xz()) > TOO_NEAR;
        let altar = layout(site).plans.iter().position(|p| p.model == ALTAR);
        if let Some(plan) = altar.filter(|p| !bonds.altar[site] && bonds.regard(site) >= ALTAR_FROM && far(sites()[site].centre + layout(site).plans[*p].pos) && !rising.iter().any(|r| r.1.site == site && r.1.model == ALTAR)) {
            // the broken one is cleared away
            ruins.iter().filter(|r| r.1.site == site && r.1.model == ALTAR).for_each(|r| commands.entity(r.0).despawn());
            raise(&mut commands, &mut perches, &ruin, plan);
            tally.tell(format!("{} is building something for you", name(site)));
            continue;
        }
        if !peace && ruin.down[site] >= ruin.enough[site] {
            continue;
        }
        // homes first
        let next = ruins.iter().filter(|r| r.1.site == site && r.1.model != ALTAR && far(r.2.translation.xz())).min_by_key(|r| (!model(r.1.model).home, r.1.plan));
        if let Some((e, b, _)) = next {
            if model(b.model).home {
                if ruin.down[site] == ruin.enough[site] {
                    // people live here again
                    let fallen = if sites()[site].city { &mut tally.cities } else { &mut tally.villages };
                    *fallen = fallen.saturating_sub(1);
                    tally.tell(format!("The people come back to {}", name(site)));
                }
                ruin.down[site] = ruin.down[site].saturating_sub(1);
                tally.houses = tally.houses.saturating_sub(1);
            }
            commands.entity(e).despawn();
            raise(&mut commands, &mut perches, &ruin, b.plan);
        }
    }
}

/// The scripted run: the dragon hovering 10 m over the platform of the nearest village's tower.
fn cue_tower(cue: Res<Cue>, mut dragon: Query<&mut Flight, With<Dragon>>, towers: Query<(&Tower, &Transform)>) {
    if *cue != Cue::ToTower {
        return;
    }
    let Ok(mut f) = dragon.single_mut() else { return };
    let near = nearest();
    if let Some((_, t)) = towers.iter().find(|(tw, _)| tw.village == near) {
        let p = t.translation;
        *f = Flight { pos: p + Vec3::Y * (PLATFORM + 10.0 + BODY), mode: Mode::Hover, action: crate::flight::Action::Hover, yaw: f.yaw, ..Flight::standing(p.x, p.z, f.yaw) };
    }
}

/// A dragon coming down onto a tower smashes the roof over the platform.
fn crush(mut commands: Commands, mut tally: ResMut<Tally>, dragon: Query<&Flight, With<Dragon>>, mut towers: Query<(Entity, &Tower, &Transform, &mut Burnable), (Without<Crushed>, Without<Destroyed>)>) {
    let Ok(f) = dragon.single() else { return };
    let feet = f.pos.y - BODY;
    for (e, t, tr, mut b) in &mut towers {
        let top = tr.translation.y + PLATFORM;
        if f.pos.xz().distance(tr.translation.xz()) < PLATFORM_RADIUS + 0.5 && feet > top - 0.5 && feet < top + CRUSH_ABOVE && f.speed < 20.0 {
            for r in &t.roof {
                commands.entity(*r).despawn();
            }
            commands.entity(e).insert(Crushed);
            b.harmed = true;
            tally.tell("The dragon lands on the watch tower");
        }
    }
}

/// A bite with nothing alive in reach goes into the nearest building ahead and tears a piece out of it.
#[allow(clippy::type_complexity)]
fn claw(mut commands: Commands, wish: Res<Wish>, jaws: Res<Jaws>, ruin: Res<Ruin>, look: Res<FlameLook>, mut dice: ResMut<Dice>, mut striking: Local<bool>, mut things: Query<(Entity, &Transform, &mut Burnable), (Or<(With<Building>, With<Tower>)>, Without<Destroyed>)>) {
    let was = std::mem::replace(&mut *striking, jaws.strike.is_some());
    let (Some(f), Some((_, None)), false) = (wish.flight, jaws.strike, was) else { return };
    let mouth = jaws.mouth;
    let nearest = |t: &Transform, b: &Burnable| mouth.clamp(t.translation + b.centre - b.half, t.translation + b.centre + b.half);
    let hit = things
        .iter()
        .map(|(e, t, b)| (e, nearest(t, b)))
        .filter(|(_, p)| p.distance(mouth) < CLAW_REACH && (*p - f.pos).dot(f.heading()) > 0.0)
        .min_by(|a, b| a.1.distance(mouth).total_cmp(&b.1.distance(mouth)));
    let Some((e, at)) = hit else { return };
    let Ok((_, _, mut b)) = things.get_mut(e) else { return };
    b.hp -= CLAW_HARM;
    b.harmed = true;
    shatter(&mut commands, &ruin, &look, &mut dice, at, Vec3::splat(1.0), 7);
    if b.hp <= 0.0 {
        commands.entity(e).insert(Destroyed);
    }
}

/// Throws up `n` pieces of rubble and some dust from a box of half size `half` round `at`.
fn shatter(commands: &mut Commands, ruin: &Ruin, look: &FlameLook, dice: &mut Dice, at: Vec3, half: Vec3, n: usize) {
    for k in 0..n {
        let off = Vec3::new(dice.roll(), dice.roll(), dice.roll());
        let vel = Vec3::new(off.x * 6.0, 4.0 + 5.0 * dice.roll().abs(), off.z * 6.0);
        let mesh = if k % 3 == 0 { &ruin.beam } else { &ruin.rubble };
        let size = 0.5 + 0.7 * dice.roll().abs();
        commands.spawn((
            Rubble { vel, spin: Vec3::new(dice.roll(), dice.roll(), dice.roll()) * 5.0, age: 0.0 },
            Mesh3d(mesh.clone()),
            MeshMaterial3d(ruin.look.clone()),
            Transform::from_translation(at + off * half).with_scale(Vec3::splat(size)),
        ));
        let dust = at + Vec3::new(dice.roll(), dice.roll() * 0.6, dice.roll()) * half;
        spawn_flame(commands, look, dust, Vec3::new(dice.roll() * 3.0, 1.5, dice.roll() * 3.0), true, true, false);
    }
}

/// Destroyed buildings sink into the ground, leaning, while their ruin already stands there in the dust.
fn sink(mut commands: Commands, wish: Res<Wish>, mut q: Query<(Entity, &mut Sinking, &mut Transform)>) {
    for (e, mut s, mut t) in &mut q {
        s.age += wish.dt;
        let k = (s.age / SINK_TIME).min(1.0);
        t.translation = s.from.translation - Vec3::Y * s.tall * k * k;
        t.rotation = Quat::from_axis_angle(s.lean, 0.28 * k) * s.from.rotation;
        if k >= 1.0 {
            commands.entity(e).despawn();
        }
    }
}

fn tumble(mut commands: Commands, wish: Res<Wish>, mut q: Query<(Entity, &mut Rubble, &mut Transform)>) {
    let dt = wish.dt;
    for (e, mut r, mut t) in &mut q {
        r.age += dt;
        if r.age > RUBBLE_TIME {
            commands.entity(e).despawn();
            continue;
        }
        r.vel.y -= crate::combat::G * dt;
        t.translation += r.vel * dt;
        let spin = r.spin * dt;
        t.rotate(Quat::from_euler(EulerRot::XYZ, spin.x, spin.y, spin.z));
        let ground = terrain::floor(t.translation.x, t.translation.z) + 0.25;
        if t.translation.y < ground {
            t.translation.y = ground;
            r.vel = Vec3::new(r.vel.x * 0.5, r.vel.y.abs() * 0.3, r.vel.z * 0.5);
            r.spin *= 0.4;
            if r.vel.length() < 0.8 {
                r.vel = Vec3::ZERO;
                r.spin = Vec3::ZERO;
            }
        }
    }
}

fn turn_sails(wish: Res<Wish>, mut q: Query<&mut Transform, With<Sails>>) {
    for mut t in &mut q {
        t.rotate_local_z(0.7 * wish.dt);
    }
}

/// A building more than half ablaze sets its neighbours alight.
fn spread(wish: Res<Wish>, mut houses: Query<(&Building, &Transform, &mut Burnable), Without<Destroyed>>) {
    let blazing: Vec<(usize, Vec3)> = houses.iter().filter(|(_, _, b)| b.burning > 0.5).map(|(h, t, _)| (h.site, t.translation)).collect();
    if blazing.is_empty() || blazing.len() >= SPREAD_MOST {
        return;
    }
    for (h, t, mut b) in &mut houses {
        for (v, p) in &blazing {
            if *v == h.site && p.distance(t.translation) < SPREAD_RANGE && p.distance(t.translation) > 0.1 {
                b.kindle(SPREAD_RATE * wish.dt);
            }
        }
    }
}

/// Destroyed buildings fall in; a village with no house left is burnt, a city with too few has fallen.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn fall_in(
    mut commands: Commands,
    mut ruin: ResMut<Ruin>,
    look: Res<FlameLook>,
    mut dice: ResMut<Dice>,
    mut tally: ResMut<Tally>,
    mut perches: ResMut<Perches>,
    mut bonds: ResMut<Bonds>,
    mut fallen: Query<(Entity, Option<&Building>, Option<&Tower>, &Transform, &mut Mesh3d, &Burnable), (Or<(With<Building>, With<Tower>)>, Added<Destroyed>)>,
) {
    if fallen.is_empty() {
        return;
    }
    // nothing destroyed holds the dragon up
    perches.0.retain(|p| !fallen.contains(p.owner));
    for (e, building, tower, t, mut mesh, b) in &mut fallen {
        let lean = Vec3::new(dice.roll(), 0.0, dice.roll()).normalize_or(Vec3::X);
        let tall = b.half.y * 2.0 + 1.5;
        commands.spawn((Sinking { age: 0.0, tall, from: *t, lean }, mesh.clone(), MeshMaterial3d(ruin.look.clone()), *t));
        // sails and tower roofs go with it
        commands.entity(e).despawn_children();
        let pieces = (6.0 + b.half.x * b.half.z * 0.25).min(26.0) as usize;
        shatter(&mut commands, &ruin, &look, &mut dice, t.translation + b.centre, b.half * 0.8, pieces);
        let left = match (building, tower) {
            (Some(b), _) => ruin.ruins[b.model].clone(),
            (_, Some(t)) => Some(ruin.towers[sites()[t.village].city as usize].clone()),
            _ => None,
        };
        match left {
            Some(m) => mesh.0 = m,
            None => {
                commands.entity(e).insert(Visibility::Hidden);
            }
        }
        if let Some(b) = building.filter(|b| b.model == ALTAR) {
            bonds.altar[b.site] = false;
        }
        if tower.is_some() {
            tally.towers += 1;
            tally.tell("A watch tower falls");
        }
        let Some(h) = building.filter(|b| model(b.model).home) else { continue };
        tally.houses += 1;
        ruin.down[h.site] += 1;
        // told once, when it is enough
        if ruin.down[h.site] == ruin.enough[h.site] {
            let what = name(h.site);
            if sites()[h.site].city {
                tally.cities += 1;
                tally.tell(format!("The city of {what} has fallen!"));
            } else {
                tally.villages += 1;
                let (v, n) = (tally.villages, tally.villages_total);
                tally.tell(format!("{what} burns!  ({v} of {n} villages)"));
            }
        }
    }
}

/// The scripted run: what stands within 45 m ahead of the dragon loses all its health.
fn cue_raze(cue: Res<Cue>, wish: Res<Wish>, mut q: Query<(&Transform, &mut Burnable), Or<(With<Building>, With<Tower>)>>) {
    let (Cue::Raze, Some(f)) = (*cue, wish.flight) else { return };
    for (t, mut b) in &mut q {
        let to = t.translation.xz() - f.pos.xz();
        if to.length() < 60.0 && to.dot(f.heading().xz()) > 0.0 {
            b.hp = 0.0;
            b.burning = b.burning.max(0.01);
        }
    }
}

/// The scripted run: standing in the main street of the nearest city, looking along it to the market.
pub fn city_street() -> Option<(usize, Flight)> {
    let (i, s) = sites().iter().enumerate().filter(|s| s.1.city).min_by(|a, b| a.1.centre.length().total_cmp(&b.1.centre.length()))?;
    let along = Vec2::from_angle(s.street());
    let at = s.centre - along * 40.0;
    Some((i, Flight::standing(at.x, at.y, facing(along))))
}

/// The scripted run: over the nearest city, coming in along its main street.
pub fn city_approach(back: f32, up: f32) -> Option<Flight> {
    let s = sites().iter().filter(|s| s.city).min_by(|a, b| a.centre.length().total_cmp(&b.centre.length()))?;
    let along = Vec2::from_angle(s.street());
    let at = s.centre - along * back;
    let yaw = facing(along);
    Some(Flight { pos: Vec3::new(at.x, s.ground + BODY + up, at.y), yaw, speed: 28.0, mode: Mode::Air, action: crate::flight::Action::Glide, ..Flight::standing(at.x, at.y, yaw) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn villages_stand_on_dry_level_ground_far_apart() {
        let s = sites();
        assert!(s.len() >= 6, "only {} villages", s.len());
        assert_eq!(s.iter().filter(|s| s.city).count(), CITIES);
        assert!(s.len() <= NAMES.len());
        for (i, a) in s.iter().enumerate() {
            assert!(a.ground > terrain::SEA + 5.0);
            assert!(a.centre.length() > START_CLEAR);
            for b in &s[i + 1..] {
                // their level grounds do not meet
                assert!(a.centre.distance(b.centre) > if a.city || b.city { CITY_FROM_VILLAGE - 1.0 } else { MIN_APART });
            }
            // levelled: the same height all over the village ground
            for k in 0..8 {
                let d = Vec2::from_angle(k as f32) * (a.flat() - 5.0);
                assert!((terrain::height(a.centre.x + d.x, a.centre.y + d.y) - a.ground).abs() < 0.01);
            }
            assert!(!terrain::forest(a.centre.x + 30.0, a.centre.y));
        }
    }

    #[test]
    fn perches_hold_the_dragon_above_the_ground() {
        let owner = Entity::PLACEHOLDER;
        let p = Perches(vec![
            Perch { at: Vec2::new(100.0, 0.0), yaw: 0.5, half: Vec2::new(4.0, 2.0), round: false, top: 500.0, owner },
            Perch { at: Vec2::new(0.0, 100.0), yaw: 0.0, half: Vec2::splat(3.0), round: true, top: 400.0, owner },
        ]);
        assert_eq!(p.floor(100.0, 0.0), 500.0);
        // along the ridge (turned 0.5 rad) it reaches 4 m, across it 2 m
        let along = Vec2::from_angle(-0.5) * 3.5;
        assert_eq!(p.floor(100.0 + along.x, along.y), 500.0);
        let across = Vec2::from_angle(-0.5).perp() * 3.5;
        assert_eq!(p.floor(100.0 + across.x, across.y), terrain::floor(100.0 + across.x, across.y));
        assert_eq!(p.floor(2.0, 101.0), 400.0);
        assert_eq!(p.floor(0.0, 104.0), terrain::floor(0.0, 104.0));
    }

    #[test]
    fn houses_do_not_overlap_and_fit_the_level_ground() {
        for (i, s) in sites().iter().enumerate() {
            let l = layout(i);
            let homes = l.plans.iter().filter(|p| model(p.model).home).count();
            println!("{} city {} homes {homes} buildings {} towers {} offers {}", name(i), s.city, l.plans.len(), l.towers.len(), offers(i));
            assert!(homes >= if s.city { 60 } else { HOUSES_MIN as usize - 2 }, "{homes} homes");
            for (k, a) in l.plans.iter().enumerate() {
                assert!(a.pos.length() + a.half().length() < s.flat(), "{a:?}");
                for b in &l.plans[k + 1..] {
                    // the pieces of the wall meet; nothing else does
                    let walls = [a, b].iter().all(|p| p.model == WALL || p.model == GATEHOUSE);
                    assert!(walls || !a.crowds(b, 0.0), "{a:?} {b:?}");
                }
                for t in &l.towers {
                    assert!(a.model == WALL || a.depth(*t, 3.0) < 0.0, "{a:?} in a tower");
                }
            }
            assert_eq!(offers(i), l.plans.iter().any(|p| p.model == ALTAR));
        }
        assert!((0..sites().len()).filter(|i| offers(*i)).count() >= 3);
    }

    #[test]
    fn the_camera_looks_over_the_houses() {
        let house = |z: f32, top: f32| Perch { at: Vec2::new(0.0, z), yaw: 0.0, half: Vec2::new(6.0, 4.0), round: false, top, owner: Entity::PLACEHOLDER };
        let at = Vec3::new(0.0, 4.6, 0.0);
        assert_eq!(Perches(vec![]).view(at, Vec3::Z, 30.0, 0.27), (0.27, 30.0));
        assert_eq!(Perches(vec![house(40.0, 12.0)]).view(at, Vec3::Z, 30.0, 0.27), (0.27, 30.0), "a house ahead is in nobody's way");
        let (e, d) = Perches(vec![house(-14.0, 12.0)]).view(at, Vec3::Z, 30.0, 0.27);
        assert!(e > 0.4 && e < VIEW_STEEPEST && d == 30.0, "over the roof: {e} {d}");
        let (e, d) = Perches(vec![house(-12.0, 60.0)]).view(at, Vec3::Z, 30.0, 0.27);
        assert!(d * e.cos() < 8.0, "before a cliff of a wall, not in it: {e} {d}");
    }

    #[test]
    fn a_dragon_can_walk_in_through_the_city_gate() {
        let i = sites().iter().position(|s| s.city).unwrap();
        let along = Vec2::from_angle(sites()[i].street());
        for k in 60..160 {
            let p = along * k as f32;
            for q in &layout(i).plans {
                // the way through the gate is open though its footprint is not
                assert!(q.model == GATEHOUSE || q.depth(p, 2.0) < 0.0, "{q:?} stands in the street");
            }
        }
    }

    #[test]
    fn a_place_builds_up_its_ruins_and_raises_an_altar_for_a_friend() {
        let site = (0..sites().len()).find(|i| offers(*i)).unwrap();
        let mut w = World::new();
        let mut b = Bonds::default();
        b.altar[site] = false;
        w.insert_resource(b);
        w.init_resource::<Tally>();
        w.init_resource::<Perches>();
        w.insert_resource(crate::raids::Raids::quiet());
        w.insert_resource(Wish { dt: 1.0, flight: Some(Flight::standing(0.0, 0.0, 0.0)), ..default() });
        let homes = layout(site).plans.iter().filter(|p| model(p.model).home).count() as u32;
        let mut down = vec![0; sites().len()];
        down[site] = homes;
        w.resource_mut::<Tally>().villages = 1;
        w.insert_resource(Ruin { look: default(), meshes: vec![default(); MODELS.len() + 1], sails: default(), ruins: vec![], towers: default(), rubble: default(), beam: default(), enough: vec![homes; sites().len()], down });
        for (pi, p) in layout(site).plans.iter().enumerate().filter(|(_, p)| model(p.model).home) {
            let c = sites()[site].centre + p.pos;
            w.spawn((Building { site, plan: pi, model: p.model }, Destroyed, Transform::from_xyz(c.x, 0.0, c.y)));
        }
        let run = w.register_system(rebuild);
        let wait = |w: &mut World, secs: usize| (0..secs).for_each(|_| w.run_system(run).unwrap());
        w.resource_mut::<Bonds>().since_harm = 0.0;
        wait(&mut w, 100);
        assert_eq!(w.resource::<Ruin>().down[site], homes, "nobody dares yet");
        w.resource_mut::<Bonds>().since_harm = 100.0;
        wait(&mut w, REBUILD.0 as usize * (homes as usize + 1));
        assert!(w.resource::<Ruin>().down[site] == 0 && w.resource::<Tally>().villages == 0);
        assert!(w.query_filtered::<&Building, With<Destroyed>>().iter(&w).count() == 0 && w.query::<&Building>().iter(&w).count() as u32 == homes);
        assert!(!w.resource::<Bonds>().altar[site], "it has done them no good");
        w.resource_mut::<Bonds>().thank(site, ALTAR_FROM);
        wait(&mut w, (REBUILD.0 + RISE_TIME) as usize + 3);
        assert!(w.resource::<Bonds>().altar[site]);
    }

    #[test]
    fn every_building_has_its_models() {
        for m in (0..=MODELS.len()).map(model) {
            for n in [m.name, m.ruin] {
                assert!(n.is_empty() || std::path::Path::new(&format!("assets/models/town/{n}.glb")).exists(), "{n}");
            }
        }
        assert_eq!((MODELS[WALL].name, MODELS[KEEP].name, MODELS[ALTAR].name, MODELS[TOWN_A].name), ("wall", "keep", "altar", "town_a"));
    }
}
