//! Raids: now and then a flock of griffons, or the black dragon itself, falls on a village or a city. The griffons stoop
//! at the roofs and tear at them, the black dragon burns the streets; the people run indoors, and the archers shoot at
//! the raiders before anything else. If the player's dragon helps to beat them off, the place thanks it
//! (`bonds::Bonds::thank`), even one that feared it. If too many houses fall, or it takes too long, the raiders leave
//! with their plunder.
//! What is told of a raid and of how the nearest place regards the dragon stands in the `Tally`, for the screen.

use bevy::prelude::*;

use crate::animate::{FlameLook, Wish, spawn_flame};
use crate::bonds::Bonds;
use crate::combat::{Burnable, Destroyed, Dice, Tally};
use crate::flight::{Cue, Dragon, Flight, FlyCapture, FlySet};
use crate::griffons::GriffonLook;
use crate::mobs;
use crate::rival::{Rival, State};
use crate::terrain;
use crate::villages::{Building, model, name, sites};

/// The first raid comes after this long, the next so long after the last one, or up to as much again later (s).
const FIRST_RAID: f32 = 80.0;
const NEXT_RAID: f32 = 110.0;
/// Griffons that raid a village, and a city; how far off they are first seen (m).
const FLOCK_VILLAGE: u32 = 3;
const FLOCK_CITY: u32 = 5;
const COMING_FROM: f32 = 650.0;
/// How often it is the black dragon that comes to a city (0..1).
const BLACK_DRAGON: f32 = 0.5;
/// Raiders are there when one is this near the middle (m). They stay this long at most (s), and leave when so many
/// houses have fallen.
const THERE: f32 = 230.0;
const RAID_TIME: f32 = 150.0;
const PLUNDER_VILLAGE: usize = 3;
const PLUNDER_CITY: usize = 10;
/// What a griffon's claws take from a house.
const CLAWS: f32 = 14.0;
/// Raiders that have left are gone for good when this far from the player's dragon (m).
const OUT_OF_SIGHT: f32 = 900.0;
/// The regard a saved place gains, and for each griffon slain.
const THANKS: f32 = 25.0;
const THANKS_EACH: f32 = 3.0;
/// What the dragon breaks while it defends a place is judged when the raid is over: to one who fought for them they count
/// only this share, and a place that was saved still thinks at least so much better of it. Harm beyond this (in
/// regard) is no accident, and charged. For so long (s) after a victory the fires still burning are forgiven too.
pub const MISHAP: f32 = 0.25;
const STILL_THANKFUL: f32 = 12.0;
const NO_ACCIDENT: f32 = 100.0;
const AFTERMATH: f32 = 30.0;
const HATED: f32 = -60.0;
const AT_PEACE: f32 = 5.0;
/// The regard won by the raid's end, and the harm to be charged for.
fn verdict(won: bool, helped: bool, thanks: f32, spilt: f32) -> (f32, f32) {
    match (won, helped) {
        (_, false) => (0.0, spilt),
        (true, true) => ((thanks - MISHAP * spilt).max(STILL_THANKFUL), (spilt - NO_ACCIDENT).max(0.0)),
        (false, true) => (0.0, MISHAP * spilt + (spilt - NO_ACCIDENT).max(0.0)),
    }
}
/// How the nearest place regards the dragon is shown within this distance (m).
const STANDING_WITHIN: f32 = 450.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Foe {
    Griffons,
    BlackDragon,
}
#[derive(Debug)]
pub struct Raid {
    pub site: usize,
    pub foe: Foe,
    /// seconds since they arrived
    since: Option<f32>,
    /// houses in ruins before it began
    ruins: usize,
    /// raiders at first
    flock: usize,
    /// the player's dragon has fought them
    helped: bool,
    /// what the dragon has broken there meanwhile, in regard
    spilt: f32,
}
#[derive(Resource)]
pub struct Raids {
    pub now: Option<Raid>,
    wait: f32,
    /// where the next one goes, if that is settled
    next: Option<usize>,
    /// a place just saved, and how long (s) it still forgives fires
    aftermath: Option<(usize, f32)>,
}
impl Raids {
    /// The dragon has broken something there. True: they do not hold it against it now, but judge it after the fight.
    pub fn excuses(&mut self, site: usize, much: f32) -> bool {
        if let Some(r) = self.now.as_mut().filter(|r| r.site == site && (r.since.is_some() || r.helped)) {
            r.spilt += much;
            return true;
        }
        self.aftermath.is_some_and(|a| a.0 == site)
    }
    /// The next raid falls on this place, within so long (s).
    pub fn expect(&mut self, site: usize, within: f32) {
        (self.next, self.wait) = (Some(site), self.wait.min(within));
    }
    #[cfg(test)]
    pub fn quiet() -> Self {
        Raids { now: None, wait: f32::MAX, next: None, aftermath: None }
    }
    #[cfg(test)]
    pub fn under_way(&mut self, site: usize) {
        self.now = Some(Raid { site, foe: Foe::Griffons, since: Some(5.0), ruins: 0, flock: 3, helped: false, spilt: 0.0 });
    }
    #[cfg(test)]
    pub fn expected(&self) -> Option<usize> {
        self.next
    }
    /// Is this place under attack?
    pub fn at(&self, site: usize) -> bool {
        self.now.as_ref().is_some_and(|r| r.site == site && r.since.is_some())
    }
}

/// One of those who raid (the black dragon only while it does).
#[derive(Component)]
pub struct Raider {
    pub site: usize,
    pub vel: Vec3,
    /// how near an arrow must come to hit (m)
    pub radius: f32,
    /// the house it stoops at
    pub prey: Option<(Entity, Vec3)>,
    /// the house its claws have just struck
    pub struck: Option<Entity>,
    pub leaving: bool,
}
impl Raider {
    pub fn new(site: usize, radius: f32) -> Self {
        Raider { site, vel: Vec3::ZERO, radius, prey: None, struck: None, leaving: false }
    }
}

pub struct RaidsPlugin;
impl Plugin for RaidsPlugin {
    fn build(&self, app: &mut App) {
        // the scripted run calls its raids itself
        let wait = if app.world().contains_resource::<FlyCapture>() { f32::MAX } else { FIRST_RAID };
        app.insert_resource(Raids { now: None, wait, next: None, aftermath: None }).add_systems(Update, (cue, begin, stoop, judge, leave, tell).chain().after(FlySet));
    }
}

/// How a raid stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum End {
    On,
    BeatenOff,
    Plundered,
}
fn outcome(raiders_left: usize, fallen: usize, since: Option<f32>, city: bool) -> End {
    if raiders_left == 0 {
        End::BeatenOff
    } else if fallen >= if city { PLUNDER_CITY } else { PLUNDER_VILLAGE } || since.is_some_and(|s| s > RAID_TIME) {
        End::Plundered
    } else {
        End::On
    }
}

fn homes_in_ruins(ruins: &Query<&Building, With<Destroyed>>, site: usize) -> usize {
    ruins.iter().filter(|b| b.site == site && model(b.model).home).count()
}

/// Sends the raiders out.
#[allow(clippy::too_many_arguments)]
fn send(commands: &mut Commands, look: &GriffonLook, dice: &mut Dice, tally: &mut Tally, rival: Option<(Entity, Mut<Rival>)>, site: usize, foe: Foe, from: f32, ruins: usize) -> Raid {
    let s = &sites()[site];
    let mut flock = 1;
    match (foe, rival) {
        (Foe::BlackDragon, Some((e, mut r))) => {
            r.raid = Some(site);
            commands.entity(e).insert(Raider::new(site, 4.0));
            tally.tell(format!("The black dragon flies at {}!", name(site)));
        }
        _ => {
            flock = if s.city { FLOCK_CITY } else { FLOCK_VILLAGE } as usize;
            // they come from the nearest nest
            let nest = mobs::nests().into_iter().min_by(|a, b| a.xz().distance(s.centre).total_cmp(&b.xz().distance(s.centre))).unwrap_or(Vec3::Y * 200.0);
            let way = (nest.xz() - s.centre).normalize_or(Vec2::X);
            for k in 0..flock {
                let p = s.centre + way * (from + 12.0 * k as f32) + way.perp() * 25.0 * dice.roll();
                let at = Vec3::new(p.x, terrain::floor(p.x, p.y).max(s.ground) + 60.0 + 10.0 * dice.roll(), p.y);
                let e = mobs::spawn_griffon(commands, look, at, nest, k as f32 * 1.3);
                commands.entity(e).insert(Raider::new(site, 2.2));
            }
            tally.tell(format!("Griffons attack {}!", name(site)));
        }
    }
    Raid { site, foe, since: None, ruins, flock, helped: false, spilt: 0.0 }
}

/// When it is time, a raid on some place that still stands.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn begin(mut commands: Commands, wish: Res<Wish>, look: Option<Res<GriffonLook>>, mut raids: ResMut<Raids>, mut dice: ResMut<Dice>, mut tally: ResMut<Tally>, mut rival: Query<(Entity, &mut Rival), Without<Destroyed>>, houses: Query<(&Building, Has<Destroyed>)>, ruins: Query<&Building, With<Destroyed>>) {
    let Some(look) = look else { return };
    if raids.now.is_some() {
        return;
    }
    raids.wait -= wish.dt;
    if raids.wait > 0.0 {
        return;
    }
    raids.wait = NEXT_RAID;
    // worth a raid: a place with more houses left than would be plundered
    let mut standing = vec![0; sites().len()];
    for (b, gone) in &houses {
        standing[b.site] += (model(b.model).home && !gone) as usize;
    }
    let open: Vec<usize> = (0..sites().len()).filter(|i| standing[*i] > if sites()[*i].city { PLUNDER_CITY } else { PLUNDER_VILLAGE }).collect();
    if open.is_empty() {
        return;
    }
    let site = raids.next.take().filter(|i| open.contains(i)).unwrap_or(open[((dice.roll() * 0.5 + 0.5) * open.len() as f32) as usize % open.len()]);
    let rested = rival.single_mut().ok().filter(|r| r.1.state == State::Perch && sites()[site].city);
    let foe = if rested.is_some() && dice.roll() * 0.5 + 0.5 < BLACK_DRAGON { Foe::BlackDragon } else { Foe::Griffons };
    raids.now = Some(send(&mut commands, &look, &mut dice, &mut tally, rested, site, foe, COMING_FROM, homes_in_ruins(&ruins, site)));
}

/// Gives the griffons houses to stoop at, and does the harm of their claws.
fn stoop(mut commands: Commands, look: Res<FlameLook>, mut dice: ResMut<Dice>, mut raiders: Query<&mut Raider, Without<Destroyed>>, mut houses: Query<(Entity, &Building, &Transform, &mut Burnable), Without<Destroyed>>) {
    for mut r in &mut raiders {
        if let Some((e, _, t, mut b)) = r.struck.take().and_then(|e| houses.get_mut(e).ok()) {
            b.hp -= CLAWS;
            if b.hp <= 0.0 {
                b.hp = 0.0;
                commands.entity(e).insert(Destroyed);
            }
            let top = t.translation + Vec3::Y * b.half.y * 1.8;
            for _ in 0..4 {
                spawn_flame(&mut commands, &look, top, Vec3::new(dice.roll() * 4.0, 2.0, dice.roll() * 4.0), true, true, false);
            }
        }
        if r.prey.is_none() && !r.leaving {
            let site = r.site;
            let homes: Vec<(Entity, Vec3)> = houses.iter().filter(|h| h.1.site == site && model(h.1.model).home).map(|(e, _, t, b)| (e, t.translation + Vec3::Y * b.half.y * 1.8)).collect();
            if !homes.is_empty() {
                r.prey = Some(homes[((dice.roll() * 0.5 + 0.5) * homes.len() as f32) as usize % homes.len()]);
            }
        }
    }
}

/// Watches how the raid goes, and ends it.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn judge(mut commands: Commands, wish: Res<Wish>, mut raids: ResMut<Raids>, mut dice: ResMut<Dice>, mut bonds: ResMut<Bonds>, mut tally: ResMut<Tally>, mut raiders: Query<(Entity, &mut Raider, &Transform, &Burnable, Has<Destroyed>, Option<&mut Rival>)>, ruins: Query<&Building, With<Destroyed>>) {
    raids.aftermath = raids.aftermath.map(|(i, t)| (i, t - wish.dt)).filter(|a| a.1 > 0.0);
    let Some(raid) = &mut raids.now else { return };
    let s = &sites()[raid.site];
    let mut left = 0;
    // called and made in the same frame they may not be there yet
    let mut any = false;
    for (_, r, t, b, slain, rival) in &raiders {
        if r.site != raid.site || r.leaving {
            continue;
        }
        any = true;
        raid.helped |= b.harmed;
        // the black dragon gives up by itself when it is hurt enough
        if !slain && rival.is_none_or(|r| r.raid.is_some()) {
            left += 1;
            if raid.since.is_none() && t.translation.xz().distance(s.centre) < THERE {
                raid.since = Some(0.0);
            }
        }
    }
    if !any {
        return;
    }
    if let Some(t) = &mut raid.since {
        *t += wish.dt;
    }
    let fallen = homes_in_ruins(&ruins, raid.site).saturating_sub(raid.ruins);
    let end = outcome(left, fallen, raid.since, s.city);
    if end == End::On {
        return;
    }
    let place = name(raid.site);
    let (won, spilt) = (end == End::BeatenOff, raid.spilt);
    let (thanks, charge) = verdict(won, raid.helped, THANKS + if raid.foe == Foe::Griffons { THANKS_EACH * raid.flock as f32 } else { 20.0 }, spilt);
    if charge > 0.0 {
        bonds.charged.push((raid.site, charge));
    }
    let aftermath = (won && raid.helped && spilt <= NO_ACCIDENT).then_some((raid.site, AFTERMATH));
    match end {
        End::BeatenOff if raid.helped => {
            let feared = !bonds.peaceful(raid.site);
            let before = bonds.regard(raid.site);
            // whoever is saved makes peace, unless it hated the dragon or half of it was burnt meanwhile
            let peace = if before > HATED && charge == 0.0 { AT_PEACE - before } else { 0.0 };
            bonds.thank(raid.site, thanks.max(peace));
            bonds.saved = Some(raid.site);
            let more = if feared && bonds.peaceful(raid.site) { "\nit fears you no longer" } else if spilt > 0.0 && charge == 0.0 { "\nand forgives you the broken roofs" } else { "" };
            tally.tell(format!("{place} is saved: it {}{more}", bonds.words(raid.site)));
        }
        End::BeatenOff => tally.tell(format!("{place} has beaten off the raid")),
        _ => tally.tell(format!("{place} has been plundered")),
    }
    crate::parley::settle(raid.site, end == End::BeatenOff, &mut bonds, &mut tally);
    for (e, mut r, _, _, slain, rival) in &mut raiders {
        if slain {
            commands.entity(e).remove::<Raider>();
            continue;
        }
        (r.leaving, r.prey) = (true, None);
        if let Some(mut black) = rival {
            black.raid = None;
            commands.entity(e).remove::<Raider>();
        }
    }
    raids.now = None;
    raids.aftermath = aftermath;
    raids.wait = NEXT_RAID * (1.5 + 0.5 * dice.roll());
}

/// Raiders on their way home vanish out of sight.
fn leave(mut commands: Commands, wish: Res<Wish>, raiders: Query<(Entity, &Raider, &Transform), Without<Destroyed>>) {
    let Some(f) = wish.flight else { return };
    for (e, r, t) in &raiders {
        if r.leaving && t.translation.distance(f.pos) > OUT_OF_SIGHT {
            commands.entity(e).despawn();
        }
    }
}

/// Where something lies as the dragon sees it.
pub fn bearing(f: &Flight, to: Vec2) -> &'static str {
    let d = to - f.pos.xz();
    let ahead = d.normalize_or_zero().dot(f.heading().xz());
    if ahead > 0.85 {
        "ahead"
    } else if ahead < -0.7 {
        "behind"
    } else if d.dot(f.right().xz()) > 0.0 {
        "to the right"
    } else {
        "to the left"
    }
}

fn tell(raids: Res<Raids>, bonds: Res<Bonds>, mut tally: ResMut<Tally>, dragon: Query<&Flight, With<Dragon>>) {
    let Ok(f) = dragon.single() else { return };
    tally.raid = match &raids.now {
        Some(r) => {
            let c = sites()[r.site].centre;
            let who = if r.foe == Foe::Griffons { "griffons" } else { "the black dragon" };
            format!("{who} at {}: {:.1} km {}", name(r.site), c.distance(f.pos.xz()) / 1000.0, bearing(f, c))
        }
        None => String::new(),
    };
    let near = (0..sites().len()).map(|i| (i, sites()[i].centre.distance(f.pos.xz()))).filter(|x| x.1 < STANDING_WITHIN).min_by(|a, b| a.1.total_cmp(&b.1));
    tally.standing = near.map(|(i, _)| format!("{} {} ({:+.0})", name(i), bonds.words(i), bonds.regard(i))).unwrap_or_default();
}

/// The scripted run: a raid on the nearest city, by griffons and then by the black dragon.
#[allow(clippy::too_many_arguments)]
fn cue(mut commands: Commands, cue: Res<Cue>, look: Option<Res<GriffonLook>>, mut raids: ResMut<Raids>, mut dice: ResMut<Dice>, mut tally: ResMut<Tally>, raiders: Query<Entity, (With<Raider>, Without<Rival>)>, mut rival: Query<(Entity, &mut Rival, &mut Transform)>, ruins: Query<&Building, With<Destroyed>>) {
    let (Some(look), Some((site, _))) = (look, crate::villages::city_street()) else { return };
    let foe = match *cue {
        Cue::GriffonRaid => Foe::Griffons,
        Cue::BlackRaid => Foe::BlackDragon,
        _ => return,
    };
    for e in &raiders {
        commands.entity(e).despawn();
    }
    let black = rival.single_mut().ok().map(|(e, mut r, mut t)| {
        if foe == Foe::BlackDragon {
            let s = &sites()[site];
            t.translation = Vec3::new(s.centre.x, s.ground + 40.0, s.centre.y) + Vec3::new(120.0, 0.0, 60.0);
            r.state = State::Raid;
        }
        (e, r)
    });
    raids.now = Some(send(&mut commands, &look, &mut dice, &mut tally, black, site, foe, 150.0, homes_in_ruins(&ruins, site)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_raid_ends_when_the_raiders_do_or_have_enough() {
        assert_eq!(outcome(3, 0, None, false), End::On, "on their way");
        assert_eq!(outcome(3, 1, Some(60.0), false), End::On);
        assert_eq!(outcome(0, 1, Some(60.0), false), End::BeatenOff);
        assert_eq!(outcome(2, PLUNDER_VILLAGE, Some(60.0), false), End::Plundered);
        assert_eq!(outcome(2, PLUNDER_VILLAGE, Some(60.0), true), End::On, "a city can bear more");
        assert_eq!(outcome(2, 0, Some(RAID_TIME + 1.0), true), End::Plundered);
        assert_eq!(outcome(0, PLUNDER_VILLAGE, Some(60.0), false), End::BeatenOff, "the last of them slain");
    }

    #[test]
    fn a_saved_place_is_thankful_only_to_one_who_helped() {
        use bevy::ecs::system::RunSystemOnce;
        for helped in [true, false] {
            let mut w = World::new();
            let site = crate::villages::nearest();
            w.insert_resource(Raids { now: Some(Raid { site, foe: Foe::Griffons, since: Some(5.0), ruins: 0, flock: 1, helped: false, spilt: 48.0 }), next: None, wait: 0.0, aftermath: None });
            w.insert_resource(Dice(7));
            w.init_resource::<Bonds>();
            w.init_resource::<Tally>();
            w.init_resource::<Wish>();
            let mut b = Burnable::new(30.0, Vec3::ONE, Vec3::ZERO);
            b.harmed = helped;
            let e = w.spawn((Raider::new(site, 2.0), Transform::default(), b)).id();
            w.run_system_once(judge).unwrap();
            assert!(w.resource::<Raids>().now.is_some(), "it goes on while one is left");
            let before = w.resource::<Bonds>().regard(site);
            assert!(before < 0.0);
            w.entity_mut(e).insert(Destroyed);
            w.run_system_once(judge).unwrap();
            assert!(w.resource::<Raids>().now.is_none());
            assert_eq!(w.resource::<Bonds>().peaceful(site), helped);
            assert_eq!(w.resource::<Bonds>().regard(site) > before, helped);
            // four houses broken: forgiven to a defender, charged to one who only came to burn
            assert_eq!(w.resource::<Bonds>().charged.is_empty(), helped);
            assert_eq!(w.resource_mut::<Raids>().excuses(site, 6.0), helped, "nor what still burns");
        }
    }

    #[test]
    fn what_a_defender_breaks_never_costs_more_than_the_rescue_wins() {
        let thanks = THANKS + 3.0 * THANKS_EACH;
        assert_eq!(verdict(true, true, thanks, 0.0), (thanks, 0.0));
        for spilt in [6.0, 48.0, 96.0] {
            let (won, charged) = verdict(true, true, thanks, spilt);
            assert!(won >= STILL_THANKFUL && won < thanks && charged == 0.0);
        }
        assert_eq!(verdict(false, true, thanks, 48.0), (0.0, 12.0), "it lost, but it tried");
        assert_eq!(verdict(true, false, thanks, 48.0), (0.0, 48.0));
        assert_eq!(verdict(true, true, thanks, 200.0).1, 100.0, "half a village is no accident");
    }

    #[test]
    fn directions_are_the_dragons() {
        let f = Flight::standing(0.0, 0.0, 0.0); // looks along +Z
        assert_eq!(bearing(&f, Vec2::new(0.0, 500.0)), "ahead");
        assert_eq!(bearing(&f, Vec2::new(0.0, -500.0)), "behind");
        let right = f.right().xz() * 500.0;
        assert_eq!((bearing(&f, right), bearing(&f, -right)), ("to the right", "to the left"));
    }
}
