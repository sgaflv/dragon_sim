//! People on the roads: merchants, pilgrims, a singer, a tax collector... Each band walks from one place to another along
//! the roads (`roads::route`) and has a story. Land near them, sit still and talk (`talk`): some want to be guarded, some
//! can be robbed, helped or paid. Those who fear a cruel dragon run from it. Fire and jaws do not touch them.

use bevy::prelude::*;

use crate::animate::{Wish, rand};
use crate::bonds::Bonds;
use crate::combat::{Destroyed, Dice, Life, Tally};
use crate::flight::{Cue, Dragon, Flight, FlySet};
use crate::griffons::GriffonLook;
use crate::mobs;
use crate::people::{Figure, Job, Wardrobe, pose, stand};
use crate::riders::{Hoards, who};
use crate::roads;
use crate::terrain;
use crate::villages::{name, sites};

/// How many bands are on the road; how fast they walk and run (m/s), and how far apart they go (m).
const BANDS: usize = 7;
const WALK: f32 = 2.0;
const RUN: f32 = 4.5;
const APART: f32 = 2.4;
/// They stop for a dragon on the ground this near (m), which can talk to them; they run from a cruel one within the second.
pub const TALKS: f32 = 38.0;
const SCARED: f32 = 120.0;
const CRUEL: f32 = 25.0;
/// Seen from this far (m).
const SEEN: f32 = 900.0;
/// Guarding: griffons come after so long (s), so many; the dragon may not go farther than this (m).
const AMBUSH: f32 = 12.0;
const AMBUSHERS: usize = 2;
const FORSAKEN: f32 = 700.0;
/// After its story is told a band has nothing more to say for so long (s), then it has another one.
const RETOLD: f32 = 400.0;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Deed {
    /// guard them: gold, and regard at both ends of their way
    Guard(u32, f32),
    /// take what they have: gold; cruelty and dread; regard at the place they go to, and where they come from
    Rob(u32, f32, f32, f32, f32),
    /// give this much; regard everywhere, cruelty forgiven
    Give(u32, f32, f32),
    /// pay this much for: dread, and cruelty forgotten
    Song(u32, f32, f32),
    /// pay this much, or nothing, for the way to a chest; cruelty
    Map(u32, f32),
    /// tell him of the woman he seeks; or drive him off
    Reveal,
    Drive,
    Pass,
}
struct Story {
    who: &'static str,
    outfit: usize,
    people: usize,
    cart: bool,
    says: &'static str,
    deeds: &'static [(&'static str, Deed, &'static str)],
}
const PASS: (&str, Deed, &str) = ("Step aside and let them pass", Deed::Pass, "Good roads to you, dragon. If dragons need roads.");
/// {to} and {from}: the places at the ends of their way; {she}: one who lives in the lair.
const STORIES: [Story; 8] = [
    Story { who: "a merchant", outfit: 3, people: 2, cart: true, says: "Salt and cloth for {to}, great one. Griffons took my brother's cart last week. I hear them again.", deeds: &[("Spread your wings over them: guard them", Deed::Guard(120, 12.0), "You would? Then stay close. They come out of the sun."), ("Lay your claw on the cart: it is yours", Deed::Rob(120, 12.0, 5.0, -8.0, -4.0), "Ruined! I am ruined! Tell them in {to} that I tried!"), PASS] },
    Story { who: "pilgrims", outfit: 7, people: 4, cart: false, says: "We have walked nine days to see whether you are real. You are. Oh, you are.", deeds: &[("Lower your head and let them touch your scales", Deed::Give(0, 3.0, 8.0), "So warm! They will not believe us at home."), ("Roar, so that they have something to tell", Deed::Song(0, 8.0, -3.0), "Run! No, kneel! No, RUN!"), PASS] },
    Story { who: "a singer", outfit: 4, people: 1, cart: false, says: "A song about you is worth more than your fire. It only depends on who pays the singer.", deeds: &[("40 gold for a song about your mercy", Deed::Song(40, 0.0, 25.0), "The Dragon Who Wept. They will love it. You did weep, did you not?"), ("40 gold for a song about your wrath", Deed::Song(40, 14.0, 0.0), "The Night the Sky Burned. Children will not sleep for years."), PASS] },
    Story { who: "people who lost their home", outfit: 1, people: 3, cart: true, says: "The black dragon burned our street. We thought... for a moment we thought you were it.", deeds: &[("Push 60 gold toward them", Deed::Give(60, 6.0, 20.0), "This is a house. This is a whole house! Everybody shall hear of this."), ("Walk beside them: guard them to {to}", Deed::Guard(0, 20.0), "The little ones say that you are the good one. Are you?"), ("Take the little they have", Deed::Rob(15, 30.0, 6.0, -15.0, -15.0), "Then there is no difference between you two."), PASS] },
    Story { who: "a treasure hunter", outfit: 5, people: 1, cart: false, says: "Me? Just walking. This? This is not a map. Why do you look at me like that?", deeds: &[("Offer 50 gold for the map", Deed::Map(50, 0.0), "Fifty, and I keep my head? A pleasure to do business."), ("Growl until he drops it", Deed::Map(0, 6.0), "Take it, take it! I never liked digging!"), PASS] },
    Story { who: "a young knight", outfit: 2, people: 1, cart: false, says: "Dragon! I am looking for {she}. If she lives, tell me. If she does not, draw... whatever it is you draw.", deeds: &[("Point your head toward your lair", Deed::Reveal, "Then I shall ask her myself what she wants."), ("Growl until he turns back", Deed::Drive, "This is not over! It is over for today!"), PASS] },
    Story { who: "a tax collector", outfit: 3, people: 3, cart: true, says: "Make way in the name of {to}! This is a third of the harvest of {from}, and it is the law.", deeds: &[("Take the strongbox", Deed::Rob(200, 0.0, 6.0, -15.0, 15.0), "The council will hear of this! The... why are those farmers cheering?"), ("Guard the strongbox", Deed::Guard(90, 8.0), "At last somebody who respects the law."), PASS] },
    Story { who: "an old smith", outfit: 2, people: 1, cart: true, says: "My grandfather shot at you, my father shot at you, and I made the arrows. I am tired of it. You too?", deeds: &[("Bow your head to him", Deed::Give(0, 4.0, 10.0), "Hm. There. That was not hard. I'll tell them that you bowed."), ("Bare your teeth", Deed::Song(0, 6.0, -4.0), "There it is. Father was right, then."), PASS] },
];

pub struct Band {
    story: usize,
    from: usize,
    to: usize,
    way: Vec<Vec3>,
    /// metres walked along it
    along: f32,
    gait: f32,
    /// the story is told; seconds until there is another one
    quiet: f32,
    guard: Option<Guard>,
}
struct Guard {
    clock: f32,
    gold: u32,
    regard: f32,
    griffons: Vec<Entity>,
}
#[derive(Resource, Default)]
pub struct Travellers {
    pub bands: Vec<Band>,
    dice: u32,
}
#[derive(Component)]
struct Walker {
    band: usize,
    /// place in the row; nobody: the cart
    nth: Option<usize>,
}

impl Band {
    pub fn at(&self) -> Vec3 {
        along(&self.way, self.along).0
    }
    fn tale(&self) -> &'static Story {
        &STORIES[self.story]
    }
    pub fn who(&self) -> &'static str {
        self.tale().who
    }
    fn fill(&self, s: &str, bonds: &Bonds) -> String {
        let she = bonds.residents().next().map_or("a princess who was carried off", |i| who(i).name);
        s.replace("{to}", name(self.to)).replace("{from}", name(self.from)).replace("{she}", she)
    }
    pub fn says(&self, bonds: &Bonds) -> String {
        if self.guard.is_some() {
            return "Keep your eyes on the sky, not on us!".into();
        }
        if self.quiet > 0.0 {
            return "We have said all there is to say. The road is long.".into();
        }
        self.fill(self.tale().says, bonds)
    }
    /// What the dragon can do, in words.
    pub fn options(&self, bonds: &Bonds) -> Vec<String> {
        if self.quiet > 0.0 || self.guard.is_some() { Vec::new() } else { self.tale().deeds.iter().map(|d| self.fill(d.0, bonds)).collect() }
    }
}
/// The point so many metres along a way, and the way it leads there.
fn along(way: &[Vec3], mut m: f32) -> (Vec3, Vec3) {
    for w in way.windows(2) {
        let l = w[0].distance(w[1]);
        if m <= l && l > 0.0 {
            return (w[0].lerp(w[1], m.max(0.0) / l), (w[1] - w[0]) / l);
        }
        m -= l;
    }
    let n = way.len();
    (way[n - 1], (way[n - 1] - way[n - 2]).normalize_or(Vec3::Z))
}
fn length(way: &[Vec3]) -> f32 {
    way.windows(2).map(|w| w[0].distance(w[1])).sum()
}

impl Travellers {
    /// The nearest band the dragon can talk to.
    pub fn near(&self, p: Vec3) -> Option<usize> {
        self.bands.iter().enumerate().map(|(i, b)| (i, b.at().distance(p))).filter(|x| x.1 < TALKS).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
    }
    fn number(&mut self, n: usize) -> usize {
        (((rand(&mut self.dice) + 1.0) / 2.0 * n as f32) as usize).min(n - 1)
    }
    /// A new way from here.
    fn set_out(&mut self, from: usize) -> (usize, Vec<Vec3>) {
        loop {
            let to = self.number(sites().len());
            if to != from
                && let Some(way) = roads::route(from, to)
            {
                return (to, way);
            }
        }
    }
    /// Does what was chosen, and gives back what they say to it.
    pub fn answer(&mut self, band: usize, nth: usize, bonds: &mut Bonds, tally: &mut Tally, hoards: &mut Hoards, dragon: Vec3) -> String {
        let b = &mut self.bands[band];
        let Some((_, deed, reply)) = b.tale().deeds.get(nth) else { return String::new() };
        let reply = b.fill(reply, bonds);
        let poor = "With what? Your purse is as empty as mine.".to_string();
        match *deed {
            Deed::Guard(gold, regard) => {
                b.guard = Some(Guard { clock: 0.0, gold, regard, griffons: Vec::new() });
                tally.tell("Stay near them, and slay what comes");
                return reply;
            }
            Deed::Rob(gold, cruelty, dread, to, from) => {
                tally.gold += gold;
                bonds.cruelty = (bonds.cruelty + cruelty).min(100.0);
                bonds.dread(dread);
                bonds.thank(b.to, to);
                bonds.thank(b.from, from);
                tally.tell(format!("You take {gold} gold"));
            }
            Deed::Give(gold, ..) | Deed::Song(gold, ..) | Deed::Map(gold, _) if tally.gold < gold => return poor,
            Deed::Give(gold, regard, forgiven) => {
                tally.gold -= gold;
                (0..sites().len()).for_each(|i| bonds.thank(i, regard));
                bonds.cruelty = (bonds.cruelty - forgiven).max(0.0);
                tally.tell("Word of it goes from place to place");
            }
            Deed::Song(gold, dread, forgiven) => {
                tally.gold -= gold;
                bonds.dread(dread);
                bonds.cruelty = (bonds.cruelty - forgiven).clamp(0.0, 100.0);
                tally.tell(format!("The land will call you {}", bonds.name_in_the_land()));
            }
            Deed::Map(gold, cruelty) => {
                if !hoards.tell(dragon) {
                    return "It is an old map. All of it has been dug up.".into();
                }
                tally.gold -= gold;
                bonds.cruelty = (bonds.cruelty + cruelty).min(100.0);
                tally.tell("The map shows a buried chest: follow the sign");
            }
            Deed::Reveal => {
                let she = bonds.residents().next();
                let captive = bonds.captives().next();
                if let Some(i) = captive {
                    bonds.her_mut(i).at_lair = false;
                    bonds.her_mut(i).feel(15.0, -20.0);
                    bonds.flee.push(i);
                    bonds.thank(i, 20.0);
                    tally.tell(format!("{} goes home with the young knight", who(i).name));
                } else if let Some(i) = she {
                    bonds.her_mut(i).feel(6.0, 0.0);
                    tally.tell(format!("{} sends the young knight away, laughing", who(i).name));
                } else {
                    tally.tell("The young knight finds an empty cave, and goes home thoughtful");
                }
            }
            Deed::Drive => {
                bonds.dread(5.0);
                tally.tell("He will tell of this, and make you larger than you are");
            }
            Deed::Pass => {}
        }
        b.quiet = RETOLD;
        reply
    }
}

pub struct TravellersPlugin;
impl Plugin for TravellersPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(first(17)).add_systems(Startup, spawn.after(mobs::spawn)).add_systems(Update, (cue_road, guard, walk).chain().after(FlySet));
    }
}
/// The bands of a new game, spread over the roads.
fn first(seed: u32) -> Travellers {
    let mut t = Travellers { bands: Vec::new(), dice: seed | 1 };
    for i in 0..BANDS {
        let from = t.number(sites().len());
        let (to, way) = t.set_out(from);
        let start = length(&way) * (0.2 + 0.6 * i as f32 / BANDS as f32);
        t.bands.push(Band { story: i % STORIES.len(), from, to, way, along: start, gait: 0.0, quiet: 0.0, guard: None });
    }
    t
}

fn spawn(mut commands: Commands, t: Res<Travellers>, wardrobe: Res<Wardrobe>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let most = STORIES.iter().map(|s| s.people).max().unwrap_or(1);
    let (bed, side, wheel, load) = (meshes.add(Cuboid::new(1.3, 0.12, 2.0)), meshes.add(Cuboid::new(0.08, 0.45, 2.0)), meshes.add(Cylinder::new(0.55, 0.1)), meshes.add(Cuboid::new(0.55, 0.5, 0.6)));
    let shaft = meshes.add(Cuboid::new(0.07, 0.07, 1.7));
    let mut colour = |c: Color| mats.add(StandardMaterial { base_color: c, perceptual_roughness: 0.9, ..default() });
    let (wood, dark, cloth) = (colour(Color::srgb(0.42, 0.28, 0.15)), colour(Color::srgb(0.24, 0.16, 0.10)), [colour(Color::srgb(0.62, 0.22, 0.17)), colour(Color::srgb(0.72, 0.62, 0.40)), colour(Color::srgb(0.25, 0.38, 0.45))]);
    for i in 0..t.bands.len() {
        // everybody any story may need; those this one does not are hidden
        for nth in 0..most {
            let outfit = if nth == 0 { t.bands[i].tale().outfit } else { (t.bands[i].tale().outfit + 3 * nth) % 8 };
            let job = if nth == 1 { Job::Sack } else { Job::Stroll };
            let e = wardrobe.dress(&mut commands, outfit, job, Transform::default());
            commands.entity(e).insert((Walker { band: i, nth: Some(nth) }, Visibility::Hidden));
        }
        commands.spawn((Walker { band: i, nth: None }, Transform::default(), Visibility::Hidden)).with_children(|c| {
            c.spawn((Mesh3d(bed.clone()), MeshMaterial3d(wood.clone()), Transform::from_xyz(0.0, 0.7, 0.0)));
            for x in [-0.65, 0.65] {
                c.spawn((Mesh3d(side.clone()), MeshMaterial3d(wood.clone()), Transform::from_xyz(x, 0.95, 0.0)));
                c.spawn((Mesh3d(wheel.clone()), MeshMaterial3d(dark.clone()), Transform::from_xyz(x * 1.2, 0.55, 0.0).with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))));
                c.spawn((Mesh3d(shaft.clone()), MeshMaterial3d(wood.clone()), Transform::from_xyz(x * 0.6, 0.85, 1.7)));
            }
            for (k, x, z) in [(0, -0.3, -0.5), (1, 0.3, -0.45), (2, -0.25, 0.3), (1, 0.32, 0.35)] {
                c.spawn((Mesh3d(load.clone()), MeshMaterial3d(cloth[k].clone()), Transform::from_xyz(x, 1.02, z).with_rotation(Quat::from_rotation_y(x))));
            }
        });
    }
}

/// They walk their way, stop for the dragon, run from a cruel one.
#[allow(clippy::type_complexity)]
fn walk(wish: Res<Wish>, life: Res<Life>, bonds: Res<Bonds>, mut t: ResMut<Travellers>, dragon: Query<&Flight, With<Dragon>>, mut q: Query<(&Walker, &Figure, &mut Transform, &mut Visibility)>, mut others: ParamSet<(Query<&mut Transform, Without<Figure>>, Query<(&Walker, &mut Transform, &mut Visibility), Without<Figure>>)>) {
    let Ok(f) = dragon.single() else { return };
    let dt = wish.dt;
    let mut jobs = Vec::new();
    for i in 0..t.bands.len() {
        let b = &mut t.bands[i];
        let far = b.at().distance(f.pos);
        let (listens, runs) = if life.dead() { (false, false) } else { (far < TALKS && !f.flying(), far < SCARED && bonds.cruelty >= CRUEL) };
        let speed = if listens || b.guard.is_some() { 0.0 } else if runs { RUN } else { WALK };
        b.along += speed * dt;
        b.gait += speed * dt / 1.5 * std::f32::consts::TAU;
        b.quiet = (b.quiet - dt).max(0.0);
        jobs.push(if listens { Job::Stand } else if runs { Job::Run } else if b.guard.is_some() { Job::Stand } else { Job::Stroll });
        if b.along >= length(&b.way) {
            // there: another way, another story
            let from = b.to;
            let (to, way) = t.set_out(from);
            let story = t.number(STORIES.len());
            let b = &mut t.bands[i];
            (b.from, b.to, b.way, b.along, b.story, b.quiet) = (from, to, way, 0.0, story, 0.0);
        }
    }
    // where one of a band is, and which way the band goes there; nothing if it is not to be seen
    let place = |w: &Walker| {
        let b = &t.bands[w.band];
        let tale = b.tale();
        if !w.nth.map_or(tale.cart, |n| n < tale.people) || b.at().distance(f.pos) > SEEN {
            return None;
        }
        // the first pulls the cart, the others come behind it
        let back = w.nth.map_or(2.6, |n| if n == 0 { 0.0 } else { n as f32 * APART + if tale.cart { 3.0 } else { 0.0 } });
        let (p, way) = along(&b.way, (b.along - back).max(0.0));
        let p = p + way.cross(Vec3::Y) * w.nth.map_or(0.0, |n| if n % 2 == 1 { 0.5 } else { 0.0 });
        Some((Vec3::new(p.x, terrain::floor(p.x, p.z), p.z), way))
    };
    for (w, figure, mut at, mut seen) in &mut q {
        let here = place(w);
        seen.set_if_neq(if here.is_some() { Visibility::Visible } else { Visibility::Hidden });
        let Some((p, way)) = here else { continue };
        let (job, b, n) = (jobs[w.band], &t.bands[w.band], w.nth.unwrap_or(0) as f32);
        // they look at the dragon that listens
        let looks = if job == Job::Stand { f.pos - p } else { way };
        let body = pose(job, b.gait * 0.1 + n, b.gait + n, if job == Job::Stand { 0.0 } else { 1.0 });
        *at = stand(p, looks.x.atan2(looks.z), &body);
        figure.put(&body, &mut others.p0());
    }
    for (w, mut at, mut seen) in &mut others.p1() {
        let here = place(w);
        seen.set_if_neq(if here.is_some() { Visibility::Visible } else { Visibility::Hidden });
        if let Some((p, way)) = here {
            *at = Transform::from_translation(p).with_rotation(Quat::from_rotation_y(way.x.atan2(way.z)));
        }
    }
}

/// The scripted run: the dragon sits beside the road before the merchant.
fn cue_road(cue: Res<Cue>, t: Res<Travellers>, mut dragon: Query<&mut Flight, With<Dragon>>) {
    if let (Cue::Road, Ok(mut f), Some(b)) = (*cue, dragon.single_mut(), t.bands.first()) {
        let (p, way) = along(&b.way, b.along);
        let at = p + way * 12.0 + way.cross(Vec3::Y) * 5.0;
        *f = Flight::standing(at.x, at.z, (p - at).x.atan2((p - at).z));
    }
}

/// Griffons fall on those the dragon guards; when they are slain, the band is safe.
#[allow(clippy::too_many_arguments)]
fn guard(mut commands: Commands, wish: Res<Wish>, life: Res<Life>, look: Option<Res<GriffonLook>>, mut dice: ResMut<Dice>, mut t: ResMut<Travellers>, mut bonds: ResMut<Bonds>, mut tally: ResMut<Tally>, dragon: Query<&Flight, With<Dragon>>, alive: Query<Entity, Without<Destroyed>>) {
    let Ok(f) = dragon.single() else { return };
    for b in &mut t.bands {
        let at = b.at();
        let (from, to, who) = (b.from, b.to, b.who());
        let Some(g) = &mut b.guard else { continue };
        let before = g.clock;
        g.clock += wish.dt;
        if at.distance(f.pos) > FORSAKEN || life.dead() {
            bonds.thank(to, -6.0);
            tally.tell(format!("You have left {who} to the griffons"));
        } else if before < AMBUSH && g.clock >= AMBUSH {
            if let Some(look) = &look {
                for k in 0..AMBUSHERS {
                    let p = at + Vec3::new(140.0 + 20.0 * dice.roll(), 90.0, 60.0 * dice.roll());
                    g.griffons.push(mobs::spawn_griffon(&mut commands, look, p, at + Vec3::Y * 40.0, k as f32 * 1.3));
                }
            }
            tally.tell("Griffons! They come down on the road");
            continue;
        } else if g.clock > AMBUSH + 1.0 && g.griffons.iter().all(|e| !alive.contains(*e)) {
            bonds.thank(to, g.regard);
            bonds.thank(from, g.regard);
            bonds.dread(3.0);
            tally.gold += g.gold;
            let gold = if g.gold > 0 { format!("\nthey give you {} gold", g.gold) } else { String::new() };
            tally.tell(format!("The road is safe: {} and {} hear of it{gold}", name(from), name(to)));
        } else {
            continue;
        }
        (b.guard, b.quiet) = (None, RETOLD);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_roads_lead_from_every_place_to_every_other() {
        for a in 0..sites().len() {
            for b in (0..sites().len()).filter(|b| *b != a) {
                let way = roads::route(a, b).unwrap_or_else(|| panic!("no way from {} to {}", name(a), name(b)));
                let reach = |i: usize| if sites()[i].city { 170.0 } else { 40.0 };
                assert!(way[0].xz().distance(sites()[a].centre) < reach(a) && way[way.len() - 1].xz().distance(sites()[b].centre) < reach(b), "{} {}", name(a), name(b));
                assert!(way.windows(2).all(|w| w[0].distance(w[1]) < 30.0), "no jumps");
            }
        }
    }

    #[test]
    fn they_are_spread_over_the_land_and_have_something_to_say() {
        let t = first(17);
        let b = Bonds::default();
        assert_eq!(t.bands.len(), BANDS);
        for band in &t.bands {
            assert!(!band.says(&b).contains('{') && band.options(&b).len() >= 3 && band.options(&b).iter().all(|o| !o.contains('{')));
        }
        assert!(STORIES.iter().all(|s| s.deeds.iter().any(|d| d.1 == Deed::Pass)), "one can always let them be");
    }

    #[test]
    fn what_the_dragon_does_to_them_goes_round() {
        let run = |story: usize, nth: usize| {
            let mut t = first(17);
            t.bands[0].story = story;
            let (mut b, mut tally, mut h) = (Bonds::default(), Tally { gold: 100, ..default() }, Hoards { left: [true; 10], told: None });
            b.cruelty = 20.0;
            let says = t.answer(0, nth, &mut b, &mut tally, &mut h, Vec3::ZERO);
            assert!(!says.is_empty());
            (b, tally.gold, h.told, t)
        };
        let (b, gold, _, t) = run(0, 1);
        assert!(gold == 220 && b.cruelty > 30.0 && t.bands[0].options(&b).is_empty(), "robbed, and nothing more to say");
        let (b, gold, _, _) = run(3, 0);
        assert!(gold == 40 && b.cruelty == 0.0);
        // the collector's strongbox: the village is glad, the town is not
        let (b, _, _, t) = run(6, 0);
        let fresh = Bonds::default();
        assert!(b.cruelty == 20.0 && b.regard(t.bands[0].to) < fresh.regard(t.bands[0].to) && b.regard(t.bands[0].from) > fresh.regard(t.bands[0].from));
        assert!(run(4, 0).2.is_some(), "the map");
        assert!(run(0, 0).3.bands[0].guard.is_some());
    }

    #[test]
    fn they_walk_and_stop_for_a_dragon_that_sits_down_by_the_road() {
        let mut w = World::new();
        let t = first(17);
        let (start, at) = (t.bands[0].along, t.bands[0].at());
        w.insert_resource(t);
        w.init_resource::<Bonds>();
        w.init_resource::<Life>();
        w.insert_resource(Wish { dt: 1.0, ..default() });
        let far = Flight::standing(at.x + 600.0, at.z, 0.0);
        let d = w.spawn((Dragon, far)).id();
        let cart = w.spawn((Walker { band: 0, nth: None }, Transform::default(), Visibility::Hidden)).id();
        w.spawn((Walker { band: 0, nth: Some(0) }, Figure::for_test(), Transform::default(), Visibility::Hidden));
        let run = w.register_system(walk);
        w.run_system(run).unwrap();
        assert_eq!(w.resource::<Travellers>().bands[0].along, start + WALK);
        assert_eq!(*w.get::<Visibility>(cart).unwrap(), Visibility::Visible);
        *w.get_mut::<Flight>(d).unwrap() = Flight::standing(at.x + 15.0, at.z, 0.0);
        w.run_system(run).unwrap();
        assert!(w.resource::<Travellers>().bands[0].along == start + WALK && w.resource::<Travellers>().near(at) == Some(0));
        // from a cruel one they run, once it flies again
        w.resource_mut::<Bonds>().cruelty = 60.0;
        *w.get_mut::<Flight>(d).unwrap() = Flight { mode: crate::flight::Mode::Air, ..Flight::standing(at.x + 60.0, at.z, 0.0) };
        w.run_system(run).unwrap();
        assert_eq!(w.resource::<Travellers>().bands[0].along, start + WALK + RUN);
    }

    #[test]
    fn along_the_way() {
        let way = [Vec3::ZERO, Vec3::X * 10.0, Vec3::new(10.0, 0.0, 10.0)];
        assert_eq!(length(&way), 20.0);
        assert!(along(&way, 15.0).0.distance(Vec3::new(10.0, 0.0, 5.0)) < 1e-4 && along(&way, 15.0).1.distance(Vec3::Z) < 1e-4);
        assert_eq!(along(&way, 99.0).0, way[2]);
    }
}
