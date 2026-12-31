//! Roads between the villages and cities. They seek the easy way: round the hills and the water, and along a road that
//! is there already. They start at a village's middle and at a city's gates. The ground is dug away and filled up under
//! them (`level`, used by `terrain::height`), and no tree stands on them.
//! Like the villages they are a plain, repeatable function of the land. Their surface is a strip of its own laid on the
//! ground, as the ground's mesh is too coarse to paint a road on.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::f32::consts::TAU;
use std::sync::OnceLock;

use bevy::asset::RenderAssetUsages;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use crate::flight::{Action, BODY, Flight, Mode};
use crate::terrain::{self, SEA, hash, raw_height, smoothstep};
use crate::villages::{self, sites};

/// The way is sought over cells this wide (m), so many from the middle of the world to its edge.
const CELL: f32 = 20.0;
const SPAN: i32 = 125;
const WIDE: usize = 2 * SPAN as usize + 1;
/// Inside a village it is sought over finer cells (m), so many from the middle outward.
const FINE: f32 = 3.0;
const FINE_SPAN: i32 = 36;
const FINE_WIDE: usize = 2 * FINE_SPAN as usize + 1;
/// Roads from outside end this far from the middle of a village (m), and from there go on between the houses.
const VILLAGE_EDGE: f32 = 82.0;
/// Roads keep this far from the middle of a city (m), but for the last bit to its gates.
const CITY_EDGE: f32 = 170.0;
/// A slope of this much makes a way twice as long to the one who seeks it.
const HARD_SLOPE: f32 = 0.07;
/// A road that is there already counts this part of its length.
const OLD_ROAD: f32 = 0.4;
/// Nobody builds a road higher up than this, nor lower down (m).
const HIGHEST: f32 = 230.0;
const LOWEST: f32 = SEA + 2.0;
/// Two places nearer than NEIGHBOURS m get a road of their own if the way round is DETOUR times the straight line; at
/// most SHORTCUTS of them.
const NEIGHBOURS: f32 = 1500.0;
const DETOUR: f32 = 1.9;
const SHORTCUTS: usize = 5;
/// Half the width of a road, and of a lane inside a village (m).
const HALF: f32 = 2.9;
const LANE_HALF: f32 = 1.7;
/// The ground is level across this far from the middle of the road (m; more than a cell of the ground's mesh) and blends
/// back to the land by BLEND.
const FLAT: f32 = 14.0;
const BLEND: f32 = 42.0;
/// Roads run at least this high over the sea (m).
const DRY: f32 = 3.2;
/// Trees keep this far from the middle of a road (m).
pub const VERGE: f32 = 8.0;
/// A point of the road every so many metres.
const STRIDE: f32 = 4.0;
/// How often bends are rounded off, a little each time.
const BEND_ROUNDS: usize = 12;
/// A road is drawn in pieces of so many points, so that those out of sight are left out.
const PIECE: usize = 80;
/// How high the strip lies on the ground (m).
const LIFT: f32 = 0.10;

/// A point on the middle of a road.
#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub at: Vec2,
    pub h: f32,
    pub half: f32,
}
pub struct Roads {
    /// from fork to fork
    pub ways: Vec<Vec<Point>>,
    /// where roads fork or end
    forks: Vec<Point>,
    /// the pieces (way, point) that may matter in each square of SQUARE m
    squares: Vec<Vec<(u32, u32)>>,
}
const SQUARE: f32 = 50.0;
const SQUARES: usize = (terrain::SIZE / SQUARE) as usize;

pub fn roads() -> &'static Roads {
    static ROADS: OnceLock<Roads> = OnceLock::new();
    ROADS.get_or_init(build)
}

/// The shortest way by road from one place to another: points on the ground, from its middle or gate to the other's.
pub fn route(from: usize, to: usize) -> Option<Vec<Vec3>> {
    // a road that goes on through a village is cut in its middle
    let mut ways: Vec<Vec<Point>> = Vec::new();
    for w in &roads().ways {
        let mut cuts: Vec<usize> = sites()
            .iter()
            .filter_map(|s| (0..w.len()).map(|i| (i, w[i].at.distance(s.centre))).min_by(|a, b| a.1.total_cmp(&b.1)).filter(|x| x.1 < 15.0 && x.0 > 0 && x.0 < w.len() - 1).map(|x| x.0))
            .chain([0, w.len() - 1])
            .collect();
        cuts.sort();
        ways.extend(cuts.windows(2).map(|c| w[c[0]..=c[1]].to_vec()));
    }
    // two ends within this (m) are the same fork
    const SAME: f32 = 12.0;
    let ends: Vec<Vec2> = ways.iter().flat_map(|w| [w[0].at, w[w.len() - 1].at]).collect();
    let long: Vec<f32> = ways.iter().map(|w| w.windows(2).map(|p| p[0].at.distance(p[1].at)).sum()).collect();
    let reach = |site: usize| if sites()[site].city { 165.0 } else { 30.0 };
    let at = |site: usize, e: usize| ends[e].distance(sites()[site].centre) < reach(site);
    // Dijkstra over the ends of the ways: along a way, or over to another way at the same fork or in the same place
    let mut best = vec![f32::MAX; ends.len()];
    let mut before = vec![usize::MAX; ends.len()];
    let mut open: Vec<bool> = vec![true; ends.len()];
    (0..ends.len()).filter(|e| at(from, *e)).for_each(|e| best[e] = 0.0);
    loop {
        let e = (0..ends.len()).filter(|e| open[*e] && best[*e] < f32::MAX).min_by(|a, b| best[*a].total_cmp(&best[*b]))?;
        open[e] = false;
        if at(to, e) {
            let mut chain = vec![e];
            while before[chain[chain.len() - 1]] != usize::MAX {
                chain.push(before[chain[chain.len() - 1]]);
            }
            chain.reverse();
            let mut out: Vec<Vec3> = Vec::new();
            for pair in chain.windows(2).filter(|p| p[0] / 2 == p[1] / 2) {
                let w = &ways[pair[0] / 2];
                let points: Vec<Vec3> = w.iter().map(|p| Vec3::new(p.at.x, p.h, p.at.y)).collect();
                if pair[0] % 2 == 0 { out.extend(points) } else { out.extend(points.into_iter().rev()) }
            }
            // through a city from gate to gate: walk it in steps like the road
            let mut even: Vec<Vec3> = Vec::new();
            for p in out {
                if let Some(q) = even.last().copied() {
                    let n = (q.distance(p) / 20.0).ceil().max(1.0) as usize;
                    even.extend((1..n).map(|k| q.lerp(p, k as f32 / n as f32)));
                }
                even.push(p);
            }
            return (even.len() > 1).then_some(even);
        }
        for o in 0..ends.len() {
            let same_place = || (0..sites().len()).any(|s| at(s, e) && at(s, o));
            let d = if o / 2 == e / 2 { long[e / 2] } else if ends[o].distance(ends[e]) < SAME || same_place() { ends[o].distance(ends[e]) } else { continue };
            if open[o] && best[e] + d < best[o] {
                (best[o], before[o]) = (best[e] + d, e);
            }
        }
    }
}

/// The land with the village grounds levelled, before any road.
fn natural(p: Vec2) -> f32 {
    villages::level(p.x, p.y, raw_height(p.x, p.y))
}

// ------------------------------------------------------------------------------------------------ seeking the way

/// The cheapest way over a square of `wide` cells a side from one of `starts` (cell, cost so far) to a cell where `goal`
/// tells the cost still to come. `step` tells the cost of a step between neighbours of a length in cells; None: no way.
/// Gives the way from start to goal, and how each cell is best reached (itself: not at all, or a start).
fn seek(wide: usize, starts: &[(usize, f32)], step: impl Fn(usize, usize, f32) -> Option<f32>, goal: impl Fn(usize) -> Option<f32>) -> (Option<Vec<usize>>, Vec<f32>, Vec<usize>) {
    let mut cost = vec![f32::MAX; wide * wide];
    let mut from: Vec<usize> = (0..wide * wide).collect();
    // costs are never negative, so their bits sort as they do
    let mut heap = BinaryHeap::new();
    for (c, k) in starts {
        if *k < cost[*c] {
            cost[*c] = *k;
            heap.push(Reverse((k.to_bits(), *c)));
        }
    }
    let mut best: Option<(f32, usize)> = None;
    while let Some(Reverse((k, c))) = heap.pop() {
        let k = f32::from_bits(k);
        if best.is_some_and(|b| b.0 <= k) {
            break;
        }
        if k > cost[c] {
            continue;
        }
        if let Some(rest) = goal(c)
            && best.is_none_or(|b| k + rest < b.0)
        {
            best = Some((k + rest, c));
        }
        let (x, z) = ((c % wide) as i32, (c / wide) as i32);
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let (nx, nz) = (x + dx, z + dz);
            if nx < 0 || nz < 0 || nx >= wide as i32 || nz >= wide as i32 {
                continue;
            }
            let n = nz as usize * wide + nx as usize;
            let Some(s) = step(c, n, ((dx * dx + dz * dz) as f32).sqrt()) else { continue };
            if k + s < cost[n] {
                (cost[n], from[n]) = (k + s, c);
                heap.push(Reverse(((k + s).to_bits(), n)));
            }
        }
    }
    let way = best.map(|(_, end)| back(&from, end));
    (way, cost, from)
}
/// The way to `end`, from its start.
fn back(from: &[usize], end: usize) -> Vec<usize> {
    let mut way = vec![end];
    while from[way[way.len() - 1]] != way[way.len() - 1] {
        way.push(from[way[way.len() - 1]]);
    }
    way.reverse();
    way
}

/// A point of the net while it is being made.
struct Node {
    at: Vec2,
    h: f32,
    /// it stays where it is
    fixed: bool,
    /// the village whose houses it must keep clear of
    site: Option<usize>,
    links: Vec<usize>,
}
/// Which node: of the wide cells, of a village's fine cells, or of a city gate (site, gate, how far out).
#[derive(PartialEq, Eq, Hash, Clone, Copy)]
enum Key {
    Land(usize),
    Lane(usize, usize),
    Gate(usize, usize, usize),
}
#[derive(Default)]
struct Net {
    nodes: Vec<Node>,
    index: HashMap<Key, usize>,
}
impl Net {
    fn node(&mut self, key: Key, at: Vec2, fixed: bool, site: Option<usize>) -> usize {
        *self.index.entry(key).or_insert_with(|| {
            self.nodes.push(Node { at, h: 0.0, fixed, site, links: Vec::new() });
            self.nodes.len() - 1
        })
    }
    fn link(&mut self, a: usize, b: usize) {
        if a != b && !self.nodes[a].links.contains(&b) {
            self.nodes[a].links.push(b);
            self.nodes[b].links.push(a);
        }
    }
    /// How far it is by road from node `a` to every other; a city is crossed from gate to gate.
    fn far(&self, a: usize, gates: &[(usize, usize)]) -> Vec<f32> {
        let mut d = vec![f32::MAX; self.nodes.len()];
        d[a] = 0.0;
        let mut heap = BinaryHeap::from([Reverse((0u32, a))]);
        while let Some(Reverse((k, n))) = heap.pop() {
            let k = f32::from_bits(k);
            if k > d[n] {
                continue;
            }
            let through = gates.iter().filter_map(|g| if g.0 == n { Some(g.1) } else if g.1 == n { Some(g.0) } else { None });
            for m in self.nodes[n].links.iter().copied().chain(through) {
                let e = k + self.nodes[n].at.distance(self.nodes[m].at);
                if e < d[m] {
                    d[m] = e;
                    heap.push(Reverse((e.to_bits(), m)));
                }
            }
        }
        d
    }
}

fn land(c: usize) -> Vec2 {
    Vec2::new((c % WIDE) as f32 - SPAN as f32, (c / WIDE) as f32 - SPAN as f32) * CELL
}
fn lane(c: usize) -> Vec2 {
    Vec2::new((c % FINE_WIDE) as f32 - FINE_SPAN as f32, (c / FINE_WIDE) as f32 - FINE_SPAN as f32) * FINE
}
/// Can a lane pass at p (relative to the middle of the village), with `room` m to the walls?
fn passable(site: usize, p: Vec2, room: f32) -> bool {
    let l = villages::layout(site);
    l.plans.iter().all(|q| q.depth(p, room) <= 0.0) && l.towers.iter().all(|t| t.distance(p) > room + 3.0)
}

/// A place where a road can enter a site: the wide cell, its cost, and which gate it is.
struct Entry {
    site: usize,
    cell: usize,
    cost: f32,
    gate: usize,
}

struct Builder {
    net: Net,
    height: Vec<f32>,
    shut: Vec<bool>,
    entries: Vec<Entry>,
    /// for each village: how its fine cells are reached from the middle
    lanes: Vec<Vec<usize>>,
    /// steps between cells where a road is, both ways
    built: HashSet<(usize, usize)>,
}
impl Builder {
    fn new() -> Self {
        let height: Vec<f32> = (0..WIDE * WIDE).map(|c| natural(land(c))).collect();
        let mut shut: Vec<bool> = height.iter().map(|h| !(LOWEST..HIGHEST).contains(h)).collect();
        let mut entries = Vec::new();
        let mut lanes = Vec::new();
        for (i, s) in sites().iter().enumerate() {
            let edge = if s.city { CITY_EDGE } else { VILLAGE_EDGE };
            let round: Vec<usize> = (0..WIDE * WIDE).filter(|c| land(*c).distance(s.centre) < edge + CELL * 1.5).collect();
            for c in &round {
                shut[*c] |= land(*c).distance(s.centre) < edge;
            }
            if s.city {
                for (gate, out) in villages::gates(i).into_iter().enumerate() {
                    let before = s.centre + out * (CITY_EDGE + CELL * 0.6);
                    let cell = *round.iter().filter(|c| !shut[**c]).min_by(|a, b| land(**a).distance(before).total_cmp(&land(**b).distance(before))).unwrap();
                    entries.push(Entry { site: i, cell, cost: 0.0, gate });
                }
                lanes.push(Vec::new());
                continue;
            }
            let ok: Vec<bool> = (0..FINE_WIDE * FINE_WIDE).map(|c| passable(i, lane(c), LANE_HALF + 0.6)).collect();
            let middle = (0..ok.len()).filter(|c| ok[*c]).min_by(|a, b| lane(*a).length().total_cmp(&lane(*b).length())).unwrap();
            let (_, cost, from) = seek(FINE_WIDE, &[(middle, 0.0)], |_, b, l| ok[b].then_some(l * FINE), |_| None);
            for c in round.into_iter().filter(|c| !shut[*c]) {
                let f = Self::lane_to(i, c);
                if cost[f] < f32::MAX {
                    entries.push(Entry { site: i, cell: c, cost: cost[f], gate: 0 });
                }
            }
            lanes.push(from);
        }
        Builder { net: Net::default(), height, shut, entries, lanes, built: HashSet::new() }
    }
    /// The fine cell of village `site` nearest to the wide cell c.
    fn lane_to(site: usize, c: usize) -> usize {
        let p = ((land(c) - sites()[site].centre) / FINE).round().clamp(Vec2::splat(-FINE_SPAN as f32), Vec2::splat(FINE_SPAN as f32)) + FINE_SPAN as f32;
        p.y as usize * FINE_WIDE + p.x as usize
    }

    /// Builds the best road from the `starts` to an entry that `wanted` allows; gives the site it came to.
    fn road(&mut self, starts: &[(usize, f32)], from: impl Fn(&Entry) -> bool, wanted: impl Fn(&Entry) -> bool) -> Option<usize> {
        let step = |a: usize, b: usize, l: f32| {
            if self.shut[b] {
                return None;
            }
            let l = l * CELL;
            let slope = (self.height[a] - self.height[b]).abs() / l / HARD_SLOPE;
            let k = l * (1.0 + slope * slope);
            Some(if self.built.contains(&(a, b)) { k * OLD_ROAD } else { k })
        };
        let ends: HashMap<usize, (usize, f32)> = self.entries.iter().enumerate().filter(|e| wanted(e.1)).map(|(i, e)| (e.cell, (i, e.cost))).collect();
        let way = seek(WIDE, starts, step, |c| ends.get(&c).map(|e| e.1)).0?;
        let end = ends[&way[way.len() - 1]].0;
        for w in way.windows(2) {
            let (a, b) = (self.net.node(Key::Land(w[0]), land(w[0]), false, None), self.net.node(Key::Land(w[1]), land(w[1]), false, None));
            self.net.link(a, b);
            self.built.extend([(w[0], w[1]), (w[1], w[0])]);
        }
        // a road that starts on another one is joined to it already
        let first = self.entries.iter().position(|e| e.cell == way[0] && from(e));
        for e in first.into_iter().chain([end]) {
            self.enter(e);
        }
        Some(self.entries[end].site)
    }

    /// The last bit: from the entry to the middle of the village, or to the gate of the city.
    fn enter(&mut self, entry: usize) {
        let Entry { site, cell, gate, .. } = self.entries[entry];
        let s = &sites()[site];
        let mut last = self.net.node(Key::Land(cell), land(cell), false, None);
        if s.city {
            for (k, r) in [168.0, 152.0, 136.0].into_iter().enumerate() {
                let n = self.net.node(Key::Gate(site, gate, k), s.centre + villages::gates(site)[gate] * r, k > 0, None);
                self.net.link(last, n);
                last = n;
            }
            return;
        }
        for c in back(&self.lanes[site], Self::lane_to(site, cell)).into_iter().rev() {
            let n = self.net.node(Key::Lane(site, c), s.centre + lane(c), false, Some(site));
            self.net.link(last, n);
            last = n;
        }
        self.net.nodes[last].fixed = true;
    }

    /// A node in the middle of each site that has a road (of a city: a gate), and the pairs of gates.
    fn middles(&self) -> (Vec<Option<usize>>, Vec<(usize, usize)>) {
        let gate = |i, g| self.net.index.get(&Key::Gate(i, g, 2)).copied();
        let mut gates = Vec::new();
        let mids = sites()
            .iter()
            .enumerate()
            .map(|(i, s)| {
                if s.city {
                    if let (Some(a), Some(b)) = (gate(i, 0), gate(i, 1)) {
                        gates.push((a, b));
                    }
                    return gate(i, 0).or(gate(i, 1));
                }
                self.net.index.iter().find(|(k, n)| matches!(k, Key::Lane(j, _) if *j == i) && self.net.nodes[**n].fixed).map(|x| *x.1)
            })
            .collect();
        (mids, gates)
    }
}

/// The whole net: first every place is joined to the rest by the easiest way, then every gate gets its road, then
/// neighbours with a long way round get one of their own. Then the ways are made smooth, in plan and in height.
fn find_net() -> Net {
    let mut b = Builder::new();
    let first = (0..sites().len()).filter(|i| sites()[*i].city).min_by(|x, y| sites()[*x].centre.length().total_cmp(&sites()[*y].centre.length())).unwrap_or(0);
    let mut joined = HashSet::from([first]);
    while joined.len() < sites().len() {
        let mut starts: Vec<(usize, f32)> = b.entries.iter().filter(|e| joined.contains(&e.site)).map(|e| (e.cell, e.cost)).collect();
        // a road that is there is joined where it is easiest
        let on_road: HashSet<usize> = b.built.iter().map(|s| s.0).collect();
        starts.retain(|s| !on_road.contains(&s.0));
        starts.extend(on_road.iter().map(|c| (*c, 0.0)));
        // the order of a set differs from run to run
        starts.sort_by_key(|s| s.0);
        let Some(new) = b.road(&starts, |e| joined.contains(&e.site) && !on_road.contains(&e.cell), |e| !joined.contains(&e.site)) else { break };
        joined.insert(new);
    }
    for i in (0..sites().len()).filter(|i| sites()[*i].city) {
        for gate in 0..2 {
            if !b.net.index.contains_key(&Key::Gate(i, gate, 0)) {
                let starts: Vec<_> = b.entries.iter().filter(|e| e.site == i && e.gate == gate).map(|e| (e.cell, 0.0)).collect();
                b.road(&starts, |e| e.site == i && e.gate == gate, |e| e.site != i);
            }
        }
    }
    for _ in 0..SHORTCUTS {
        let (mids, gates) = b.middles();
        let mut worst: Option<(f32, usize, usize)> = None;
        for (i, m) in mids.iter().enumerate() {
            let Some(m) = m else { continue };
            let far = b.net.far(*m, &gates);
            for (j, n) in mids.iter().enumerate().skip(i + 1) {
                let Some(n) = n else { continue };
                let straight = sites()[i].centre.distance(sites()[j].centre);
                let round = far[*n] / straight;
                if straight < NEIGHBOURS && round > DETOUR && worst.is_none_or(|w| round > w.0) {
                    worst = Some((round, i, j));
                }
            }
        }
        let Some((_, i, j)) = worst else { break };
        let starts: Vec<_> = b.entries.iter().filter(|e| e.site == i).map(|e| (e.cell, e.cost)).collect();
        let before = b.built.len();
        b.road(&starts, |e| e.site == i, |e| e.site == j);
        if b.built.len() == before {
            break; // the way round is the best there is
        }
    }
    let mut net = b.net;
    smooth(&mut net);
    net
}

fn smooth(net: &mut Net) {
    let mean = |net: &Net, n: &Node| n.links.iter().map(|l| net.nodes[*l].at).sum::<Vec2>() / n.links.len() as f32;
    for _ in 0..14 {
        let to: Vec<Vec2> = net.nodes.iter().map(|n| if n.fixed || n.links.len() < 2 { n.at } else { n.at.lerp(mean(net, n), 0.5) }).collect();
        for (n, p) in net.nodes.iter_mut().zip(to) {
            let clear = match n.site {
                Some(i) => passable(i, p - sites()[i].centre, LANE_HALF + 0.4),
                None => sites().iter().all(|s| s.centre.distance(p) > if s.city { CITY_EDGE - 6.0 } else { VILLAGE_EDGE - 4.0 }),
            };
            if clear {
                n.at = p;
            }
        }
    }
    let held: Vec<bool> = net.nodes.iter().map(|n| villages::outside(n.at.x, n.at.y) < 0.5).collect();
    for n in &mut net.nodes {
        n.h = natural(n.at).max(SEA + DRY);
    }
    for _ in 0..10 {
        let to: Vec<f32> = net.nodes.iter().map(|n| n.h * 0.5 + 0.5 * n.links.iter().map(|l| net.nodes[*l].h).sum::<f32>() / n.links.len().max(1) as f32).collect();
        for (i, h) in to.into_iter().enumerate() {
            if !held[i] {
                net.nodes[i].h = h;
            }
        }
    }
}

fn point(at: Vec2, h: f32) -> Point {
    // a lane inside a village is narrower
    let inside = sites().iter().filter(|s| !s.city).map(|s| smoothstep(100.0, 70.0, s.centre.distance(at))).fold(0.0, f32::max);
    Point { at, h, half: HALF + (LANE_HALF - HALF) * inside }
}

/// Takes the sharpness out of bends, where no house is in the way.
fn round_off(way: &mut [Point]) {
    for _ in 0..BEND_ROUNDS {
        let old: Vec<Point> = way.to_vec();
        for i in 1..way.len() - 1 {
            let at = old[i].at.lerp((old[i - 1].at + old[i + 1].at) / 2.0, 0.5);
            let clear = sites().iter().enumerate().filter(|s| s.1.centre.distance(at) < CITY_EDGE).all(|(k, s)| {
                // through a gate straight on
                if s.city { s.centre.distance(at) > 150.0 } else { passable(k, at - s.centre, way[i].half) }
            });
            if clear {
                (way[i].at, way[i].h) = (at, (old[i].h * 2.0 + old[i - 1].h + old[i + 1].h) / 4.0);
            }
        }
    }
}

fn build() -> Roads {
    let net = find_net();
    let is_fork = |n: usize| net.nodes[n].links.len() != 2;
    let mut ways = Vec::new();
    let mut walked: HashSet<(usize, usize)> = HashSet::new();
    let ends = (0..net.nodes.len()).filter(|n| is_fork(*n)).chain((0..net.nodes.len()).filter(|n| !is_fork(*n)));
    for start in ends {
        for &next in &net.nodes[start].links {
            // of a ring without a fork only one way round
            if walked.contains(&(start, next)) || (!is_fork(start) && walked.iter().any(|w| w.0 == start)) {
                continue;
            }
            let mut chain = vec![start, next];
            walked.extend([(start, next), (next, start)]);
            while !is_fork(chain[chain.len() - 1]) && chain[chain.len() - 1] != start {
                let (last, before) = (chain[chain.len() - 1], chain[chain.len() - 2]);
                let Some(&n) = net.nodes[last].links.iter().find(|l| **l != before) else { break };
                walked.extend([(last, n), (n, last)]);
                chain.push(n);
            }
            // a curve through the nodes
            let p = |i: i32| {
                let n = &net.nodes[chain[i.clamp(0, chain.len() as i32 - 1) as usize]];
                Vec3::new(n.at.x, n.h, n.at.y)
            };
            let mut way = Vec::new();
            for i in 0..chain.len() as i32 - 1 {
                let (a, b, c, d) = (p(i - 1), p(i), p(i + 1), p(i + 2));
                let n = (b.xz().distance(c.xz()) / STRIDE).ceil().max(1.0) as usize;
                for k in 0..n {
                    let t = k as f32 / n as f32;
                    let q = 0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t);
                    way.push(point(q.xz(), q.y));
                }
            }
            let last = p(chain.len() as i32);
            way.push(point(last.xz(), last.y));
            round_off(&mut way);
            ways.push(way);
        }
    }
    let forks = (0..net.nodes.len()).filter(|n| is_fork(*n)).map(|n| point(net.nodes[n].at, net.nodes[n].h)).collect();
    let mut squares = vec![Vec::new(); SQUARES * SQUARES];
    for (w, way) in ways.iter().enumerate() {
        for (i, s) in way.windows(2).enumerate() {
            let (lo, hi) = (s[0].at.min(s[1].at) - BLEND, s[0].at.max(s[1].at) + BLEND);
            let to = |v: f32| ((v + terrain::SIZE / 2.0) / SQUARE).clamp(0.0, SQUARES as f32 - 1.0) as usize;
            for z in to(lo.y)..=to(hi.y) {
                for x in to(lo.x)..=to(hi.x) {
                    squares[z * SQUARES + x].push((w as u32, i as u32));
                }
            }
        }
    }
    Roads { ways, forks, squares }
}

// ------------------------------------------------------------------------------------------------ asking for them

/// The pieces of road round (x, z), at least those within BLEND m: how far off, and how high there.
fn around(x: f32, z: f32) -> impl Iterator<Item = (f32, f32)> {
    let r = roads();
    let to = |v: f32| ((v + terrain::SIZE / 2.0) / SQUARE) as usize;
    let inside = x.abs().max(z.abs()) < terrain::SIZE / 2.0;
    let list: &'static [(u32, u32)] = if inside { &r.squares[to(z) * SQUARES + to(x)] } else { &[] };
    list.iter().map(move |(w, i)| {
        let (a, b) = (r.ways[*w as usize][*i as usize], r.ways[*w as usize][*i as usize + 1]);
        let (p, ab) = (Vec2::new(x, z) - a.at, b.at - a.at);
        let t = (p.dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
        ((p - ab * t).length(), a.h + (b.h - a.h) * t)
    })
}

/// The ground height `h` at (x, z), dug away or filled up for the roads.
pub fn level(x: f32, z: f32, h: f32) -> f32 {
    let (mut sum, mut all, mut most) = (0.0, 0.0, 0.0f32);
    for (d, rh) in around(x, z) {
        if d >= BLEND {
            continue;
        }
        let w = 1.0 - smoothstep(FLAT, BLEND, d);
        let near = w / (4.0 + d * d);
        sum += rh * near;
        all += near;
        most = most.max(w);
    }
    // the grounds of the villages stay level
    if all > 0.0 { h + (sum / all - h) * most * villages::outside(x, z) } else { h }
}

/// How far (x, z) is from the middle of the nearest road, m; more than BLEND: f32::MAX.
pub fn distance(x: f32, z: f32) -> f32 {
    around(x, z).map(|a| a.0).filter(|d| *d <= BLEND).fold(f32::MAX, f32::min)
}

/// How much the grass at (x, z) is worn by the road beside it, 0..1.
pub fn worn(x: f32, z: f32) -> f32 {
    0.45 * (1.0 - smoothstep(3.0, 13.0, distance(x, z)))
}

// ------------------------------------------------------------------------------------------------ the surface

/// Across the road, as parts of half its width: the soft edges, the ruts and the ridge between them, each with its colour
/// (sRGB) and how solid it is.
const ACROSS: [(f32, [f32; 3], f32); 9] = [
    (-1.3, [0.44, 0.40, 0.27], 0.0),
    (-0.95, [0.50, 0.44, 0.31], 0.9),
    (-0.68, [0.57, 0.50, 0.37], 1.0),
    (-0.45, [0.41, 0.34, 0.25], 1.0),
    (0.0, [0.55, 0.49, 0.34], 1.0),
    (0.45, [0.41, 0.34, 0.25], 1.0),
    (0.68, [0.57, 0.50, 0.37], 1.0),
    (0.95, [0.50, 0.44, 0.31], 0.9),
    (1.3, [0.44, 0.40, 0.27], 0.0),
];
/// The trodden round where roads meet or end, from its middle outward.
const ROUND: [(f32, [f32; 3], f32); 3] = [(0.0, [0.53, 0.46, 0.33], 1.0), (0.95, [0.53, 0.46, 0.33], 1.0), (1.35, [0.44, 0.40, 0.27], 0.0)];
const ROUND_SIDES: usize = 16;

#[derive(Default)]
struct Strip {
    pos: Vec<[f32; 3]>,
    nor: Vec<[f32; 3]>,
    col: Vec<[f32; 4]>,
    idx: Vec<u32>,
}
impl Strip {
    /// A point of the surface at p, on the ground as it is drawn, relative to `origin`; `shade` makes it lighter or darker.
    fn put(&mut self, origin: Vec3, p: Vec2, colour: [f32; 3], solid: f32, shade: f32) {
        self.pos.push([p.x - origin.x, terrain::drawn(p.x, p.y) + LIFT - origin.y, p.y - origin.z]);
        self.nor.push(terrain::normal(p.x, p.y).to_array());
        // the vertex colours are linear
        let c = colour.map(|v| (v * shade).powf(2.2));
        self.col.push([c[0], c[1], c[2], solid]);
    }
    fn mesh(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.nor)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.col)
            .with_inserted_indices(Indices::U32(self.idx))
    }
}

/// The strip along way[from..=to], and where it stands.
fn strip(way: &[Point], from: usize, to: usize) -> (Strip, Vec3) {
    let middle = way[(from + to) / 2];
    let origin = Vec3::new(middle.at.x, middle.h, middle.at.y);
    let mut s = Strip::default();
    let n = ACROSS.len() as u32;
    for i in from..=to {
        let along = (way[(i + 1).min(way.len() - 1)].at - way[i.saturating_sub(1)].at).normalize_or(Vec2::X);
        let right = Vec2::new(-along.y, along.x);
        for (k, (part, colour, solid)) in ACROSS.into_iter().enumerate() {
            // the edges run a little uneven, and no stretch looks like the next
            let p = way[i].at;
            let uneven = 0.10 * hash(p.x as i32, p.y as i32, 600 + k as u32) * part.abs();
            let shade = 1.0 + 0.07 * hash(p.x as i32, p.y as i32, 620 + k as u32);
            s.put(origin, p + right * way[i].half * (part + uneven), colour, solid, shade);
        }
        if i < to {
            let a = (i - from) as u32 * n;
            for k in a..a + n - 1 {
                s.idx.extend([k, k + 1, k + n, k + 1, k + n + 1, k + n]);
            }
        }
    }
    (s, origin)
}

fn round(p: &Point) -> (Strip, Vec3) {
    let origin = Vec3::new(p.at.x, p.h, p.at.y);
    let mut s = Strip::default();
    let n = ROUND_SIDES as u32;
    for (r, colour, solid) in ROUND {
        for k in 0..ROUND_SIDES {
            s.put(origin, p.at + Vec2::from_angle(k as f32 / ROUND_SIDES as f32 * TAU) * p.half * r, colour, solid, 1.0);
        }
    }
    for ring in 0..ROUND.len() as u32 - 1 {
        for k in 0..n {
            let (a, b) = (ring * n + k, ring * n + (k + 1) % n);
            s.idx.extend([a, b, a + n, b, b + n, a + n]);
        }
    }
    (s, origin)
}

pub struct RoadsPlugin;
impl Plugin for RoadsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn);
    }
}

fn spawn(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<crate::look::Road>>) {
    // see-through only at the edges, and drawn with the solid things, so that clouds can hide it (`look.rs`); drawn a little nearer than it is, so that far off the ground does not shine through
    let earth = materials.add(crate::look::Road { base: StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 1.0, reflectance: 0.1, alpha_mode: AlphaMode::AlphaToCoverage, depth_bias: 40.0, ..default() }, extension: default() });
    let r = roads();
    let strips = r.ways.iter().flat_map(|w| (0..w.len() - 1).step_by(PIECE).map(|i| strip(w, i, (i + PIECE).min(w.len() - 1))));
    for (s, origin) in strips.chain(r.forks.iter().map(round)) {
        commands.spawn((Mesh3d(meshes.add(s.mesh())), MeshMaterial3d(earth.clone()), Transform::from_translation(origin), NotShadowCaster));
    }
}

/// The scripted run: along the longest road, `up` m over it.
pub fn road_approach(up: f32) -> Option<Flight> {
    let way = roads().ways.iter().max_by_key(|w| w.len())?;
    let i = way.len() / 3;
    let (p, d) = (way[i], way[i + 12].at - way[i].at);
    let yaw = d.x.atan2(d.y);
    Some(Flight { pos: Vec3::new(p.at.x, p.h + BODY + up, p.at.y), speed: 28.0, mode: Mode::Air, action: Action::Glide, ..Flight::standing(p.at.x, p.at.y, yaw) })
}

/// The scripted run: on the road a little way outside the village nearest to the start, looking toward it.
pub fn road_into_village() -> Option<Flight> {
    let s = &sites()[villages::nearest()];
    let p = roads().ways.iter().flatten().filter(|p| p.at.distance(s.centre) > 74.0).min_by(|a, b| a.at.distance(s.centre).total_cmp(&b.at.distance(s.centre)))?;
    let d = s.centre - p.at;
    Some(Flight::standing(p.at.x, p.at.y, d.x.atan2(d.y)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn steps() -> impl Iterator<Item = (Point, Point)> {
        roads().ways.iter().flat_map(|w| w.windows(2).map(|s| (s[0], s[1])))
    }

    #[test]
    fn every_village_and_city_can_be_reached_by_road() {
        // from way to way through their common ends, and through the cities from gate to gate
        let r = roads();
        let ends: Vec<[Vec2; 2]> = r.ways.iter().map(|w| [w[0].at, w[w.len() - 1].at]).collect();
        let touches = |p: Vec2, i: usize| p.distance(sites()[i].centre) < if sites()[i].city { 140.0 } else { 20.0 };
        let mut on = HashSet::from([0usize]);
        loop {
            let more: Vec<usize> = (0..ends.len())
                .filter(|w| !on.contains(w))
                .filter(|w| on.iter().any(|o| ends[*o].iter().any(|p| ends[*w].iter().any(|q| p.distance(*q) < 0.1 || (0..sites().len()).any(|i| touches(*p, i) && touches(*q, i))))))
                .collect();
            if more.is_empty() {
                break;
            }
            on.extend(more);
        }
        assert_eq!(on.len(), r.ways.len(), "all roads hang together");
        for (i, s) in sites().iter().enumerate() {
            assert!(r.ways.iter().flatten().any(|p| touches(p.at, i)), "no road to {}", villages::name(i));
            if s.city {
                for g in villages::gates(i) {
                    assert!(ends.iter().flatten().any(|p| p.distance(s.centre + g * 136.0) < 1.0), "a gate of {} has no road", villages::name(i));
                }
            }
        }
        let long: f32 = steps().map(|(a, b)| a.at.distance(b.at)).sum();
        println!("{} ways, {long} m", r.ways.len());
    }

    #[test]
    fn roads_are_dry_and_not_too_steep() {
        for (a, b) in steps() {
            assert!(terrain::height(a.at.x, a.at.y) > SEA + 1.5, "{a:?}");
            let l = a.at.distance(b.at);
            assert!(l < 2.0 * STRIDE && (a.h - b.h).abs() < 0.3 * l + 0.01, "{a:?} {b:?}");
        }
    }

    #[test]
    fn the_ground_lies_under_the_road() {
        for (a, b) in steps() {
            let side = (b.at - a.at).normalize_or(Vec2::X).perp() * a.half;
            for p in [a.at - side, a.at, a.at + side] {
                let h = terrain::drawn(p.x, p.y);
                assert!((h - a.h).abs() < 1.2, "{a:?}: the ground is at {h}");
            }
        }
    }

    #[test]
    fn the_surface_looks_up() {
        let r = roads();
        let strips = r.ways.iter().map(|w| strip(w, 0, w.len() - 1).0).chain(r.forks.iter().map(|f| round(f).0));
        for s in strips {
            let up = |t: &[u32]| {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(s.pos[i as usize]));
                (b - a).cross(c - a).y >= 0.0 // in the middle of a round some have no size
            };
            // in a sharp bend a few at the inner edge may fold over
            let bad = s.idx.chunks(3).filter(|t| !up(t)).count();
            assert!(bad * 100 <= s.idx.len() / 3, "{bad} of {} look down near {:?}", s.idx.len() / 3, s.pos[0]);
        }
    }

    #[test]
    fn no_house_stands_on_a_road() {
        for p in roads().ways.iter().flatten() {
            for (i, s) in sites().iter().enumerate().filter(|s| s.1.centre.distance(p.at) < 200.0) {
                for q in &villages::layout(i).plans {
                    assert!(q.model == villages::GATEHOUSE || q.depth(p.at - s.centre, p.half * 0.9) <= 0.0, "{q:?} of {} stands on {p:?}", villages::name(i));
                }
            }
        }
    }
}
