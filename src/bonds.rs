//! The bond between the dragon and a village. Some villages (`villages::offers`) do not shoot: they offer the dragon a
//! rider, a grown woman who has chosen to go and waits at the altar outside the houses, her neighbours kneeling by.
//! When the dragon stands before the altar it can take her along, one woman at a time: on its back, side-saddle, if she
//! dares; in its open claw; or seized without asking, on the ground (`talk`) or in passing (X). Taken with her consent her
//! village is its friend from then on: its people wave, its archers hold their fire, and near it the dragon heals quickly.
//! The same claw is a comfort to a friend and an abduction to a stranger, and she shows it.
//! She can be brought to the lair and live there (`lair`), set down, brought home, set free or given back for a ransom;
//! one who has had enough walks home by herself. Who they are and how they feel: `riders`.
//! Every village and city has a regard for the dragon, -100..100 (`Bonds::regard`): below 0 it fears the dragon and
//! shoots. Harm done to it lowers the regard, and below 0 the peace, the offer and the bond end; saved from a raid
//! (`raids`) it thinks better of the dragon, and may offer or be bound again.
//! They come to no harm: she cannot be let go in the air, and when the dragon falls they make their way home and can ride again.
//! `Bonds` is plain and tested.

use std::f32::consts::PI;

use bevy::prelude::*;

use crate::animate::{CHEST, Claw, WRIST, Wish};
use crate::combat::{Burnable, Destroyed, Life, Tally};
use crate::flight::{Cue, Dragon, Flight, FlySet, Mode};
use crate::mobs::{Defender, spawn as spawn_mobs};
use crate::people::{Figure, Job, Pose, Wardrobe, pose, stand};
use crate::ragdoll::bones_under;
use crate::lair;
use crate::riders::{Event, Kind, Person, Quirk, Speech, WAITS_TO_SEE, who};
use crate::talk::{self, Act, Talk, Where};
use crate::talks::Cry;
use crate::terrain;
use crate::villages::{ALTAR, Building, Plan, Tower, layout, name, offers, sites};

/// How near the altar (m) and how slow (m/s) the dragon must stand to accept.
const ACCEPT_RANGE: f32 = 17.0;
const ACCEPT_SPEED: f32 = 1.0;
/// The offer is told to a dragon this near (m).
const TOLD: f32 = 420.0;
/// Her walk to the dragon (m/s), and the climb onto its back (s).
const WALK: f32 = 2.2;
const CLIMB: f32 = 1.4;
/// Near a friendly village (m) the dragon heals this much more a second.
pub const HAVEN: f32 = 130.0;
const HAVEN_HEALS: f32 = 30.0;
/// The top of the altar's steps (m), and where she stands on it, before the gate.
const ALTAR_TOP: f32 = 0.9;
const ALTAR_EDGE: f32 = 5.4;
/// Where the rider's feet would be on the dragon, in its own frame (its centre 2.1 m above the ground), her hips on its
/// back behind the neck; the chest carries her.
const SEAT: Vec3 = Vec3::new(0.0, 0.30, 1.55);
/// Where her feet would be when she sits in the palm (the dragon's own frame).
const IN_CLAW: Vec3 = Vec3::new(WRIST.x, WRIST.y - 0.62, WRIST.z + 0.34);
/// A woman is shown this near to the dragon (m).
const SEEN: f32 = 400.0;
/// The claw reaches a woman this near (m); pressed in flight it stays ready so long (s). Up into the claw, or down from
/// it, takes this long (s).
const CLAW_REACH: f32 = 9.0;
const GRAB_TIME: f32 = 1.5;
const SCOOP: f32 = 0.8;
/// One who is too afraid runs: so fast (m/s), for so long (s) at least and at most, and until the dragon is this far (m);
/// then she thinks better of it, with so much less fear. Her nerve only fails her with the dragon this near (m). While she
/// runs, X or a bite snaps her up from this far (m).
const RUNS: f32 = 5.0;
const RUNS_FOR: (f32, f32) = (12.0, 25.0);
const RUNS_CLEAR: f32 = 35.0;
const THINKS_AGAIN: f32 = 12.0;
const NEAR_HER: f32 = 24.0;
const SNAP_REACH: f32 = 11.0;
/// Fire or a roar this near (m) frightens her so much, and again after so long (s).
const STARTLES: f32 = 60.0;
const STARTLED: (f32, f32) = (8.0, 6.0);
/// Taken against her will: the trust it costs and the fear it brings, and the regard of her village if she is taken from there.
const SEIZED: (f32, f32) = (15.0, 25.0);
const SEIZED_COSTS: f32 = 45.0;
/// Let go or brought home: trust won and fear lost, and the first time regard. Left standing somewhere, farther than this
/// (m) from the dragon, she sets out for home and thinks less of it.
const FREED: (f32, f32) = (15.0, 30.0);
const LEFT_BEHIND: f32 = 220.0;
const FORSAKEN: f32 = 5.0;
/// Harm to a place makes for so much dread and cruelty (shares of the regard it costs); both fade (1/min). A fallen dragon
/// is dreaded less, and those who love might think less of it.
const HARM_DREAD: f32 = 0.6;
const HARM_CRUELTY: f32 = 0.9;
const DREAD_FADES: f32 = 0.5;
const CRUELTY_FADES: f32 = 2.0;
const FALLEN: (f32, f32) = (25.0, 12.0);
/// A feast keeps the peace in the lair so long (s); after so many feasts they are friends.
const CONCORD: f32 = 300.0;
const FRIENDS_AFTER: u32 = 3;
/// Given back for a truce, or for a secret: the trust it costs her. A truce brings the regard to at least so much.
const TRADED: f32 = 10.0;
const TRUCE: f32 = 25.0;
/// Turned down at the altar: not asked again for so long (s), and the fear it takes from her.
const DECLINED: (f32, f32) = (300.0, 10.0);
/// One who trusts the dragon this much does not go when she may.
const WOULD_STAY: f32 = 75.0;
/// On her way home, and out of the dragon's sight (m), she has arrived after so long (s). If she fled, her village thinks
/// so much less of the dragon.
const TREK: f32 = 150.0;
const FLED: f32 = 10.0;
/// Gold for a ransom: at least, and more for each point of the village's regard; twice for one whose people are generous,
/// a tenth for a baker's daughter. Her trust falls to SOLD, that of the lair's court by so much.
const RANSOM: (f32, f32) = (300.0, 4.0);
/// Asked for more than they have, they stop talking, and it costs this much regard.
const OUTRAGE: f32 = 25.0;
const SOLD: f32 = 8.0;
const SOLD_OTHERS: f32 = 12.0;
/// A broken bond costs her trust this much more.
const BROKEN: f32 = 15.0;

/// The regard at first of the places that fear the dragon, and of those that may offer a rider: in a new game some of these
/// are more afraid and some hope for more (`MOODS`), but none is a friend. What a bond makes it at least; from where on a place is a friend, near which the dragon heals too (half as fast as near a bound one).
const FEARED: f32 = -20.0;
const HOPED: f32 = 5.0;
const MOODS: [f32; 3] = [-12.0, 5.0, 15.0];
/// Below this a place at peace is only wary of the dragon.
const WARY: f32 = 20.0;
const BOUND: f32 = 60.0;
pub const FRIEND: f32 = 40.0;
/// What each thing harmed costs, and as much again when it is destroyed: a building or a tower, a soldier; and a soldier
/// taken in the jaws.
const HOUSE_COSTS: f32 = 6.0;
const SOLDIER_COSTS: f32 = 6.0;
const TAKEN_COSTS: f32 = 10.0;
/// An enemy that hunts the dragon this near (m) excuses most of what its fire hits.
const BESET: f32 = 150.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stance {
    Hostile,
    /// at peace with the dragon, no more
    Peace,
    Offering,
    Bonded,
}
/// How each village and city stands to the dragon, and whose riders it carries, front to back.
#[derive(Resource)]
pub struct Bonds {
    regard: Vec<f32>,
    bound: Vec<bool>,
    /// who is on its back, or in its claw: one of the two at most
    pub back: Option<usize>,
    pub claw: Option<usize>,
    /// the woman of each place that offers one
    pub people: Vec<Option<Person>>,
    /// who has just run away from the lair
    pub flee: Vec<usize>,
    /// who can be talked to, the nearest first
    pub near: Vec<(usize, Where)>,
    /// where those in the lair stand
    pub stand: Vec<(usize, Vec3)>,
    /// gold put by for the dragon
    pub due: Vec<f32>,
    /// a place just saved from a raid; seconds since the dragon last harmed one
    pub saved: Option<usize>,
    pub since_harm: f32,
    /// harm to places that is to be charged after a raid (site, regard)
    pub charged: Vec<(usize, f32)>,
    /// how many places it has saved
    pub rescues: u32,
    /// a place that holds its fire, because the dragon sits before it and wants to talk (`parley`)
    pub parley: Option<usize>,
    /// for each place: seconds until it talks again after an insult, and until it can be asked or bowed to again; the
    /// dragon is pledged to guard it; it has told of a chest
    pub insulted: Vec<f32>,
    pub asked: Vec<f32>,
    pub pledged: Vec<bool>,
    pub has_told: Vec<bool>,
    /// its altar stands: only then does it offer a woman (`villages::rebuild` raises it for a dragon that does it good)
    pub altar: Vec<bool>,
    /// the dragon's name in the land, 0..100 each: dread of its might, and cruelty to those who did it nothing
    pub dread: f32,
    pub cruelty: f32,
    /// after a feast nobody in the lair quarrels for so long (s); how many feasts there were
    pub concord: f32,
    pub feasts: u32,
}
impl Default for Bonds {
    fn default() -> Self {
        Self::rolled(1)
    }
}
impl Bonds {
    /// The start of a game; the seed decides who the women are.
    pub fn rolled(seed: u32) -> Self {
        let n = sites().len();
        let mut women = Person::roll(seed).into_iter();
        Bonds {
            regard: (0..n).map(|i| if offers(i) { HOPED } else { FEARED }).collect(),
            bound: vec![false; n],
            back: None,
            claw: None,
            people: (0..n).map(|i| if offers(i) { women.next() } else { None }).collect(),
            flee: Vec::new(),
            near: Vec::new(),
            stand: Vec::new(),
            due: vec![0.0; n],
            saved: None,
            since_harm: 1000.0,
            charged: Vec::new(),
            rescues: 0,
            parley: None,
            insulted: vec![0.0; n],
            asked: vec![0.0; n],
            pledged: vec![false; n],
            has_told: vec![false; n],
            altar: (0..n).map(offers).collect(),
            dread: 0.0,
            cruelty: 0.0,
            concord: 0.0,
            feasts: 0,
        }
    }
}
impl Bonds {
    pub fn stance(&self, site: usize) -> Stance {
        if self.regard[site] < 0.0 {
            Stance::Hostile
        } else if self.bound[site] {
            Stance::Bonded
        } else if self.altar[site] {
            Stance::Offering
        } else {
            Stance::Peace
        }
    }
    pub fn regard(&self, site: usize) -> f32 {
        self.regard[site]
    }
    /// How it regards the dragon, in words.
    pub fn words(&self, site: usize) -> &'static str {
        match self.regard[site] {
            r if r < -60.0 => "hates you",
            r if r < 0.0 => "fears you",
            r if r < WARY => "is wary of you",
            r if r < FRIEND => "trusts you",
            r if r < 80.0 => "is your friend",
            _ => "reveres you",
        }
    }
    /// The dragon has done it good.
    pub fn thank(&mut self, site: usize, much: f32) {
        self.regard[site] = (self.regard[site] + much).min(100.0);
    }
    /// Its archers and knights hold back and its people do not run.
    pub fn peaceful(&self, site: usize) -> bool {
        self.regard[site] >= 0.0
    }
    pub fn count(&self) -> u32 {
        (0..self.regard.len()).filter(|i| self.stance(*i) == Stance::Bonded).count() as u32
    }
    /// The woman of a place that offers one.
    pub fn her(&self, site: usize) -> &Person {
        self.people[site].as_ref().expect("a place that offers a woman")
    }
    pub fn her_mut(&mut self, site: usize) -> &mut Person {
        self.people[site].as_mut().expect("a place that offers a woman")
    }
    /// The one with the dragon.
    pub fn with(&self) -> Option<usize> {
        self.back.or(self.claw)
    }
    /// Those who live in its lair.
    pub fn residents(&self) -> impl Iterator<Item = usize> + '_ {
        self.people.iter().enumerate().filter(|(_, p)| p.as_ref().is_some_and(|p| p.at_lair)).map(|x| x.0)
    }
    /// Those held in the lair against their will.
    pub fn captives(&self) -> impl Iterator<Item = usize> + '_ {
        self.residents().filter(|i| {
            let p = self.her(*i);
            if p.taken { p.way < WAITS_TO_SEE } else { !p.friend() && p.fear >= 50.0 }
        })
    }
    pub fn dread(&mut self, by: f32) {
        self.dread = (self.dread + by).clamp(0.0, 100.0);
    }
    /// It does not shoot now: at peace, or talking.
    pub fn holds_fire(&self, site: usize) -> bool {
        self.peaceful(site) || self.parley == Some(site)
    }
    /// `dt` minutes in which the land forgets.
    pub fn fade(&mut self, dt: f32) {
        self.dread(-DREAD_FADES * dt);
        self.cruelty = (self.cruelty - CRUELTY_FADES * dt).max(0.0);
        self.concord = (self.concord - dt * 60.0).max(0.0);
        for t in self.insulted.iter_mut().chain(&mut self.asked) {
            *t = (*t - dt * 60.0).max(0.0);
        }
    }
    /// Nobody quarrels in the lair: just after a feast, and for good after some of them.
    pub fn concord(&self) -> bool {
        self.concord > 0.0 || self.feasts >= FRIENDS_AFTER
    }
    pub fn feast(&mut self) {
        (self.concord, self.feasts) = (CONCORD, self.feasts + 1);
        for i in self.residents().collect::<Vec<_>>() {
            self.her_mut(i).feel(8.0, -10.0);
        }
    }
    /// The name the dragon has made for itself.
    pub fn name_in_the_land(&self) -> &'static str {
        match (self.dread >= 40.0, self.cruelty >= 25.0) {
            (true, false) => "dreaded but just",
            (true, true) => "a terror",
            (false, true) => "cruel",
            (false, false) if self.count() > 0 => "a guardian",
            _ => "a stranger",
        }
    }
    /// Is somebody in its claw who does not want to be there?
    pub fn captive(&self) -> bool {
        self.claw.is_some_and(|i| !self.her(i).friend())
    }
    /// She was carried off, and has forgiven it: so does her village.
    pub fn reconcile(&mut self, site: usize) {
        self.bind(site);
    }
    /// The village is bound to the dragon: its woman is with it, and is its friend.
    fn bind(&mut self, site: usize) {
        self.bound[site] = true;
        self.regard[site] = self.regard[site].max(BOUND);
    }
    /// Gives her back for this much gold.
    fn ransom(&mut self, site: usize, gold: u32) -> u32 {
        let p = self.her_mut(site);
        // for a baker's daughter they only pretended to have it
        let gold = if p.quirk == Quirk::Fake { gold / 10 } else { gold };
        (p.trust, p.stays, p.at_lair, p.cowed) = (p.trust.min(SOLD), false, false, false);
        (self.back, self.claw) = (None, None);
        self.bound[site] = false;
        self.regard[site] = self.regard[site].min(FEARED);
        self.dread(5.0);
        for i in self.residents().collect::<Vec<_>>() {
            let p = self.her_mut(i);
            // those who love power admire a good price
            if p.dark() { p.feel(3.0, 0.0) } else { p.feel(-SOLD_OTHERS, 8.0) }
        }
        gold
    }
    /// The village calls to arms: it was asked too much.
    pub fn outrage(&mut self, site: usize) {
        self.wrong(site, OUTRAGE);
        self.her_mut(site).declined = DECLINED.0;
    }
    /// What her people think a fair ransom.
    pub fn worth(&self, site: usize) -> f32 {
        (RANSOM.0 + RANSOM.1 * self.regard[site].max(0.0)) * if self.her(site).kind == Kind::Frightened { 2.0 } else { 1.0 }
    }
    /// She is let go. The first time her village hears of it.
    fn free(&mut self, site: usize) {
        let p = self.her_mut(site);
        p.at_lair = false;
        // only once: she is not won by being let go again and again
        if !std::mem::replace(&mut p.returned, true) {
            p.win(FREED.0, -FREED.1);
            self.thank(site, FREED.0);
        }
    }
    /// The dragon has harmed this village. If that ends the peace, gives back how it stood before.
    fn wrong(&mut self, site: usize, much: f32) -> Option<Stance> {
        let was = self.stance(site);
        self.regard[site] = (self.regard[site] - much).max(-100.0);
        if self.peaceful(site) || was == Stance::Hostile {
            return None;
        }
        self.bound[site] = false;
        if was == Stance::Bonded
            && let Some(p) = &mut self.people[site]
        {
            p.feel(-BROKEN, 5.0);
        }
        Some(was)
    }
}

/// The woman a village offers.
#[derive(Component)]
struct Chosen {
    site: usize,
    doing: Doing,
    clock: f32,
    gait: f32,
    /// she said yes to the dragon: her village is bound to it when she is with it
    willing: bool,
    /// on her way home for so long (s), and whether she ran away
    trek: f32,
    fled: bool,
    /// seconds she has been running from the dragon, and until a roar startles her again
    ran: f32,
    startled: f32,
}
impl Chosen {
    fn new(site: usize) -> Self {
        Chosen { site, doing: Doing::Waiting, clock: site as f32, gait: 0.0, willing: false, trek: 0.0, fled: false, ran: 0.0, startled: 0.0 }
    }
    /// She stands somewhere where the dragon can take her up.
    fn loose(&self) -> bool {
        self.bolting() || matches!(self.doing, Doing::Waiting | Doing::Standing(..) | Doing::Homeward(_) | Doing::Living(_))
    }
    fn bolting(&self) -> bool {
        matches!(self.doing, Doing::Bolting(_))
    }
    /// Her nerve breaks: she runs from here.
    fn bolt(&mut self, at: Vec3, bonds: &mut Bonds, speech: &mut Speech, tally: &mut Tally) {
        let p = bonds.her_mut(self.site);
        // out of the lair she runs for good
        self.fled = std::mem::take(&mut p.at_lair);
        p.met = true;
        speech.cry(self.site, Cry::Bolts, p);
        (self.ran, self.trek, self.doing) = (0.0, 0.0, Doing::Bolting(at));
        tally.tell(format!("{} runs away from you!\nsnap her up with X or a bite, or let her run", who(self.site).name));
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Place {
    Back,
    Claw,
}
/// What she does once she is set down.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Then {
    Stand,
    Home,
    Live,
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Doing {
    Waiting,
    /// on her feet from here, to be taken up there
    Walking(Vec3, Place),
    /// how far she is (0..1) on the way from here (the dragon's own frame) to there
    Moving(f32, Vec3, Place),
    Riding,
    InClaw,
    /// how far she is (0..1) on the way down from here to there (the world), and what then
    Lowered(f32, Vec3, Vec3, Then),
    /// left standing, looking this way
    Standing(Vec3, f32),
    /// running away from the dragon
    Bolting(Vec3),
    /// walking back to her altar
    Homeward(Vec3),
    /// at home in the lair
    Living(Vec3),
    /// her village has withdrawn her
    Gone,
}

pub struct BondsPlugin;
impl Plugin for BondsPlugin {
    fn build(&self, app: &mut App) {
        // other women in every game; the scripted run always has the same
        let capture = std::env::args().any(|a| a == "--capture");
        let seed = if capture { 1 } else { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_secs() as u32) };
        let mut bonds = Bonds::rolled(seed);
        if !capture {
            // the altars have to be earned
            bonds.altar.fill(false);
            for (k, i) in (0..sites().len()).filter(|i| offers(*i)).enumerate() {
                bonds.regard[i] = MOODS[(k + seed as usize) % MOODS.len()];
            }
        }
        app.insert_resource(bonds)
            .init_resource::<Talk>()
            .add_systems(Startup, (setup.after(spawn_mobs), talk::setup))
            .add_systems(Update, (cue_altar, wronged, talk::converse, wishes, chosen, haven, talk::show).chain().after(FlySet));
    }
}

fn altar(site: usize) -> Option<&'static Plan> {
    layout(site).plans.iter().find(|p| p.model == ALTAR)
}
/// Where she waits: on the altar, looking out over the land.
fn waiting(site: usize) -> Option<(Vec3, f32)> {
    let (p, s) = (altar(site)?, &sites()[site]);
    let at = s.centre + p.pos;
    Some((Vec3::new(at.x, s.ground + ALTAR_TOP, at.y), p.yaw))
}
/// The ground under her feet, the altar's steps too.
fn footing(site: usize, p: Vec2) -> f32 {
    let ground = terrain::floor(p.x, p.y);
    match waiting(site) {
        Some((a, _)) => ground.max(a.y - ((p.distance(a.xz()) - 3.4).max(0.0) / (ALTAR_EDGE - 3.4)) * ALTAR_TOP),
        None => ground,
    }
}

fn setup(mut commands: Commands, wardrobe: Res<Wardrobe>, assets: Res<AssetServer>) {
    for site in 0..sites().len() {
        if let Some((at, yaw)) = waiting(site) {
            let e = wardrobe.princess(&mut commands, &assets, who(site).model, Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw)));
            commands.entity(e).insert(Chosen::new(site));
        }
    }
}

/// The dragon stands still on the ground.
pub fn still(f: &Flight) -> bool {
    f.mode == Mode::Ground && f.speed.abs() < ACCEPT_SPEED
}
/// Is the dragon at the home of this woman?
pub fn at_home(f: &Flight, site: usize) -> bool {
    sites()[site].centre.distance(f.pos.xz()) < HAVEN
}

/// Who is near to talk to; what the player chose in the talk; and X, the claw that catches one in passing.
#[allow(clippy::too_many_arguments)]
fn wishes(wish: Res<Wish>, life: Res<Life>, mut bonds: ResMut<Bonds>, mut talk: ResMut<Talk>, mut speech: ResMut<Speech>, mut tally: ResMut<Tally>, mut told: Local<Option<usize>>, mut grab: Local<f32>, dragon: Query<&Flight, With<Dragon>>, mut women: Query<(&mut Chosen, &Transform)>) {
    let Ok(f) = dragon.single() else { return };
    let c = &wish.controls;
    // she comes first who stands before the dragon, then the one it carries
    let mut near: Vec<(f32, usize, Where)> = women
        .iter()
        .filter_map(|(w, t)| {
            let far = t.translation.xz().distance(f.pos.xz());
            let place = match w.doing {
                Doing::Riding => return Some((1000.0, w.site, Where::Back)),
                Doing::InClaw => return Some((1000.0, w.site, Where::Claw)),
                Doing::Waiting => Where::Altar,
                Doing::Living(_) => Where::Lair,
                Doing::Standing(..) | Doing::Homeward(_) => Where::Ground,
                _ => return None,
            };
            (still(f) && far < if place == Where::Lair { lair::GROUNDS } else { ACCEPT_RANGE }).then_some((far, w.site, place))
        })
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    // the residents keep their order, so that turning from one to the next reaches them all
    if near.iter().any(|n| n.2 == Where::Lair) {
        near.sort_by_key(|n| (n.2 == Where::Lair, n.1));
    }
    bonds.near = near.into_iter().map(|n| (n.1, n.2)).collect();
    bonds.stand = women.iter().filter(|(w, _)| matches!(w.doing, Doing::Living(_))).map(|(w, t)| (w.site, t.translation)).collect();
    if life.dead() {
        talk.acts.clear();
        *grab = 0.0;
        return;
    }
    let busy = women.iter().any(|(c, _)| matches!(c.doing, Doing::Walking(..) | Doing::Moving(..) | Doing::Lowered(..)));
    let into = |p: Vec3| f.rotation().inverse() * (p - f.pos);
    // X in flight: the claw is ready for a moment; one who runs is snapped up on the ground too, and with the jaws
    let runs = women.iter().any(|(w, t)| w.bolting() && t.translation.distance(f.pos) < 3.0 * SNAP_REACH);
    *grab = if (c.claw && (f.flying() || runs) || c.bite && runs) && bonds.with().is_none() { GRAB_TIME } else { *grab - wish.dt };
    let hand = f.pos + f.rotation() * IN_CLAW;
    let caught = women.iter().filter(|(w, _)| w.bolting() || w.loose() && f.flying()).map(|(w, t)| (w.site, t.translation.distance(hand), w.bolting())).filter(|x| x.1 < if x.2 { SNAP_REACH } else { CLAW_REACH }).min_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((site, _, runs)) = caught.filter(|_| *grab > 0.0 && !busy) {
        *grab = 0.0;
        talk.acts.push((if runs { Act::Snap } else { Act::Seize }, site));
    }
    for (act, site) in std::mem::take(&mut talk.acts) {
        if busy {
            break;
        }
        let Some((mut w, t)) = women.iter_mut().find(|(w, _)| w.site == site) else { continue };
        let aboard = matches!(w.doing, Doing::Riding | Doing::InClaw);
        // one at a time
        if !aboard && bonds.with().is_some() && matches!(act, Act::Shoulder | Act::Palm | Act::Seize | Act::Snap) {
            continue;
        }
        let from = f.pos + f.rotation() * if w.doing == Doing::Riding { SEAT } else { IN_CLAW };
        // beside the claw, clear of the dragon
        let spot = f.pos + f.right() * 2.4 + f.heading() * 4.4;
        let down = Vec3::new(spot.x, footing(site, spot.xz()), spot.z);
        let friend = bonds.her(site).friend();
        // not up there, but she comes along: the claw will do
        let act = if act == Act::Shoulder && !aboard && !bonds.her(site).willing() && bonds.her(site).goes() { Act::Palm } else { act };
        if matches!(act, Act::Shoulder | Act::Palm)
            && let Some(why) = bonds.her(site).holds_back(act == Act::Shoulder)
        {
            tally.tell(format!("{} does not come\n{why}", who(site).name));
        }
        // asked aboard, it is too much for her
        if !aboard && matches!(act, Act::Shoulder | Act::Palm) && bonds.her(site).steps_in() && bonds.her_mut(site).balks() {
            w.bolt(t.translation, &mut bonds, &mut speech, &mut tally);
            break;
        }
        match act {
            Act::Snap if !w.bolting() => {}
            Act::Snap => {
                // her village has given her to the dragon, and she knows it: this is no abduction
                let p = bonds.her_mut(site);
                p.resigned(true);
                speech.cry(site, Cry::Caught, p);
                (w.willing, w.fled, w.doing) = (!p.taken, false, Doing::Moving(0.0, into(t.translation), Place::Claw));
                tally.tell(format!("You snap {} up as she runs\nshe comes with you now: be gentle with her for a while", who(site).name));
                bonds.claw = Some(site);
            }
            Act::Shoulder | Act::Palm if w.doing == Doing::Waiting && bonds.her(site).closed() => {}
            Act::Shoulder if !bonds.her(site).willing() => speech.say(site, Event::NotReady, bonds.her(site)),
            Act::Shoulder => {
                if w.doing == Doing::InClaw {
                    (bonds.claw, bonds.back) = (None, Some(site));
                    w.doing = Doing::Moving(0.0, IN_CLAW, Place::Back);
                } else {
                    (w.willing, w.fled, w.doing) = (true, false, Doing::Walking(t.translation, Place::Back));
                }
                speech.say(site, Event::Aboard, bonds.her(site));
            }
            Act::Palm if !bonds.her(site).steps_in() => speech.say(site, Event::ShrinksBack, bonds.her(site)),
            Act::Palm => {
                (w.willing, w.fled, w.doing) = (true, false, Doing::Walking(t.translation, Place::Claw));
                speech.say(site, Event::Palm, bonds.her(site));
            }
            Act::Seize => {
                // taken, not asked
                if !friend {
                    let p = bonds.her_mut(site);
                    p.feel(-SEIZED.0, SEIZED.1);
                    // from her home, or on her way there: that is a different matter
                    if matches!(w.doing, Doing::Waiting | Doing::Homeward(_)) {
                        p.carried_off();
                    }
                    p.met = true;
                }
                let outraged = w.doing == Doing::Waiting && !friend && bonds.wrong(site, SEIZED_COSTS).is_some();
                let she = who(site).name;
                let outrage = if outraged { format!("{} is outraged: you have carried off {she}", name(site)) } else { String::new() };
                if !friend && bonds.her(site).taken {
                    tally.tell(format!("{outrage}\n{she} will not forgive this easily\nSit still with her, and hear what she has to say").trim_start().to_string());
                } else if outraged {
                    tally.tell(outrage);
                }
                let p = bonds.her_mut(site);
                p.at_lair = false;
                speech.say(site, Event::Taken, p);
                (w.willing, w.fled, w.doing) = (friend, false, Doing::Moving(0.0, into(t.translation), Place::Claw));
                bonds.claw = Some(site);
            }
            Act::ToClaw if w.doing == Doing::Riding => {
                (bonds.back, bonds.claw) = (None, Some(site));
                w.doing = Doing::Moving(0.0, SEAT, Place::Claw);
                let p = bonds.her_mut(site);
                p.feel(if p.kind == Kind::Spoiled { -3.0 } else { 0.0 }, if p.friend() { -3.0 } else { 5.0 });
                speech.say(site, Event::ToClaw, p);
            }
            Act::SetDown | Act::Settle if aboard && still(f) => {
                (bonds.back, bonds.claw) = (None, None);
                w.doing = Doing::Lowered(0.0, from, down, if act == Act::Settle { Then::Live } else { Then::Stand });
                let p = bonds.her_mut(site);
                if act == Act::Settle {
                    p.at_lair = true;
                    p.feel(0.0, if friend { 0.0 } else { 6.0 });
                    tally.tell(format!("{} lives in your lair now", who(site).name));
                }
                speech.say(site, if act == Act::Settle { Event::Settled } else { Event::SetDown }, p);
            }
            Act::Free if still(f) => {
                let home = at_home(f, site);
                let p = bonds.her(site);
                if !home && (p.stays || p.quirk == Quirk::Exiled || p.trust >= WOULD_STAY) {
                    // free to go, she stays
                    speech.say(site, Event::StaysThen, p);
                    let p = bonds.her_mut(site);
                    if !std::mem::replace(&mut p.chose, true) {
                        p.win(8.0, -FREED.1);
                    }
                    continue;
                }
                if w.doing == Doing::Waiting {
                    // the offer refused: she is relieved, and is not asked again for a while
                    speech.say(site, Event::Free, p);
                    let p = bonds.her_mut(site);
                    if p.declined <= 0.0 {
                        p.feel(0.0, -DECLINED.1);
                    }
                    p.declined = DECLINED.0;
                    let later = if p.closed() { format!("she cannot be asked again for {:.0} minutes", DECLINED.0 / 60.0) } else { "she would still come if you asked".into() };
                    tally.tell(format!("You turn {} down\n{later}", who(site).name));
                    continue;
                }
                speech.say(site, if home && aboard { Event::Home } else { Event::Free }, p);
                let first = !p.returned;
                bonds.free(site);
                if aboard {
                    (bonds.back, bonds.claw) = (None, None);
                    w.doing = Doing::Lowered(0.0, from, down, Then::Home);
                } else if w.doing != Doing::Waiting {
                    w.doing = Doing::Homeward(t.translation);
                }
                (w.trek, w.fled) = (0.0, false);
                if first {
                    tally.tell(format!("You let {} go: {} {}", who(site).name, name(site), bonds.words(site)));
                }
            }
            Act::Take(_) | Act::Truce | Act::Tell if aboard && still(f) && at_home(f, site) => {
                if let Act::Take(gold) = act {
                    let gold = bonds.ransom(site, gold);
                    tally.gold += gold;
                    let p = bonds.her_mut(site);
                    if p.quirk == Quirk::Fake {
                        p.told = true;
                        tally.tell(format!("{} laughs: she is the baker's daughter\n{gold} gold is all they give", name(site)));
                    } else {
                        tally.tell(format!("{} pays {gold} gold for {}\nand will not forget it", name(site), who(site).name));
                    }
                } else {
                    (bonds.back, bonds.claw) = (None, None);
                    let p = bonds.her_mut(site);
                    p.cowed = false;
                    p.feel(-TRADED, -10.0);
                    if act == Act::Truce {
                        bonds.regard[site] = bonds.regard[site].max(TRUCE);
                        tally.tell(format!("{} has {} back and lays down its arms", name(site), who(site).name));
                    } else {
                        tally.tell(format!("{} has {} back\nthe elder points out where a chest is buried", name(site), who(site).name));
                    }
                }
                speech.say(site, if act == Act::Truce { Event::Home } else { Event::Ransom }, bonds.her(site));
                (w.willing, w.trek, w.fled) = (false, 0.0, false);
                w.doing = Doing::Lowered(0.0, from, down, Then::Home);
            }
            _ => {}
        }
        break;
    }
    // who waits at an altar nearby is told once
    let offer = women.iter().filter(|(w, t)| w.doing == Doing::Waiting && bonds.stance(w.site) == Stance::Offering && t.translation.distance(f.pos) < TOLD).map(|(w, _)| w.site).next();
    if offer.is_some() && *told != offer {
        *told = offer;
        tally.tell(format!("{} offers you a princess, as the old songs demand\nland before the altar", offer.map(name).unwrap_or_default()));
    }
}

/// Where on the ground she goes to be taken up: beside the seat, or before the claw.
fn stirrup(f: &Flight, place: Place) -> Vec2 {
    match place {
        Place::Back => (f.pos - f.right() * 2.4 + f.heading() * SEAT.z).xz(),
        Place::Claw => (f.pos + f.right() * 1.3 + f.heading() * 4.4).xz(),
    }
}
/// How she sits, in the dragon's own frame: on the back looking ahead, in the palm with her feet forward.
fn sits(place: Place) -> Transform {
    match place {
        Place::Back => Transform::from_translation(SEAT),
        Place::Claw => Transform::from_translation(IN_CLAW).with_rotation(Quat::from_rotation_y(-PI / 2.0)),
    }
}
/// Her body in the claw: at ease (0), or struggling, the more the more afraid she is (1).
fn in_claw(fear: f32, t: f32) -> Pose {
    if fear <= 0.0 {
        // leaning back a little, one hand on the claw, looking ahead past its thumb
        return Pose { lean: -0.10, turn: 0.45 + 0.25 * (t * 0.5).sin(), arms: [Vec2::new(0.35, 0.10), Vec2::new(-0.25, 0.35)], ..default() };
    }
    if fear < GIVEN_UP {
        // she has given herself up to it: stiff and trembling, both hands on the claw
        let shiver = |rate: f32| (t * rate).sin() * fear * 0.12;
        return Pose { lean: 0.12 + shiver(23.0), nod: 0.18, turn: 0.15 * (t * 0.7).sin(), arms: [Vec2::new(0.45 + shiver(27.0), 0.05), Vec2::new(0.45 + shiver(25.0), 0.05)], ..default() };
    }
    let k = 0.45 + 0.55 * fear;
    let beat = |rate: f32, shift: f32| (t * rate + shift).sin() * k;
    Pose { lean: 0.10 + 0.22 * beat(5.3, 0.0), nod: 0.15 + 0.2 * beat(3.1, 1.0), turn: 0.7 * beat(4.1, 2.0), arms: [Vec2::new(1.4 + 0.9 * beat(9.0, 0.0), 0.35), Vec2::new(1.4 + 0.9 * beat(9.0, 3.1), 0.35)], ..default() }
}
/// How much she struggles: less than this is only trembling.
const GIVEN_UP: f32 = 0.36;
fn struggle(p: &Person) -> f32 {
    if p.friend() { 0.0 } else if p.goes() { (0.05 + 0.3 * p.fear / 100.0).min(GIVEN_UP - 0.01) } else { (0.3 + p.fear / 100.0 - p.trust / 200.0).clamp(0.05, 1.0) }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn chosen(
    mut commands: Commands,
    wish: Res<Wish>,
    life: Res<Life>,
    mut bonds: ResMut<Bonds>,
    talk: Res<Talk>,
    mut claw: ResMut<Claw>,
    mut speech: ResMut<Speech>,
    mut tally: ResMut<Tally>,
    dragon: Query<(Entity, &Flight), With<Dragon>>,
    kids: Query<&Children>,
    names: Query<&Name>,
    globals: Query<&GlobalTransform>,
    mut q: Query<(Entity, &mut Chosen, &Figure, &mut Transform, &mut Visibility)>,
    (mut parts, mut gowns): (Query<&mut Transform, Without<Figure>>, Query<&mut Visibility, Without<Figure>>),
    mut fell: Local<bool>,
) {
    let Ok((d, f)) = dragon.single() else { return };
    let dt = wish.dt;
    // a fall costs it its name, once
    if life.dead() && !*fell {
        bonds.dread(-FALLEN.0);
        for p in bonds.people.iter_mut().flatten().filter(|p| p.dark() && p.at_lair) {
            p.feel(-FALLEN.1, 0.0);
        }
    }
    *fell = life.dead();
    if life.dead()
        && let Some(site) = bonds.with()
    {
        tally.tell(format!("The dragon has fallen; {} makes her way home", who(site).name));
        (bonds.back, bonds.claw) = (None, None);
    }
    let fled = std::mem::take(&mut bonds.flee);
    // sets her on the back or into the palm; from then on the chest carries her
    let sit = |commands: &mut Commands, e: Entity, t: &mut Transform, place: Place| {
        let carrier = bones_under(d, &kids, &names).get("chest").copied().unwrap_or(d);
        let Ok(g) = globals.get(carrier) else { return false };
        *t = if place == Place::Claw {
            // the claw is held in one place before the chest, so she is too
            Transform::from_matrix(CHEST.to_matrix().inverse() * sits(place).to_matrix())
        } else {
            (GlobalTransform::from(Transform::from_translation(f.pos).with_rotation(f.rotation())) * sits(place)).reparented_to(g)
        };
        commands.entity(e).insert(ChildOf(carrier));
        true
    };
    for (nth, (e, mut c, figure, mut t, mut seen)) in q.iter_mut().enumerate() {
        c.clock += dt;
        let site = c.site;
        let fear = struggle(bonds.her(site));
        let spoken_to = talk.open && talk.site == Some(site);
        let Some((home, home_yaw)) = waiting(site) else { continue };
        if life.dead() && matches!(c.doing, Doing::Walking(..) | Doing::Moving(..) | Doing::Riding | Doing::InClaw | Doing::Lowered(..)) {
            commands.entity(e).remove::<ChildOf>();
            c.doing = if bonds.her(site).at_lair { Doing::Living(lair::spot(nth, c.clock)) } else { Doing::Waiting };
        }
        if let Doing::Riding = c.doing {
            let p = bonds.her(site);
            if p.grieved() && !p.cowed && still(f) {
                // she has had enough of the dragon: down she climbs as soon as it stands
                bonds.back = None;
                let down = stirrup(f, Place::Back);
                c.trek = 0.0;
                c.doing = Doing::Lowered(0.0, f.pos + f.rotation() * SEAT, Vec3::new(down.x, footing(site, down), down.y), Then::Home);
                speech.say(site, Event::Leaves, bonds.her(site));
            }
        }
        // too afraid, with the dragon so near: she runs, from the altar, out of the lair, off its back
        let here = match c.doing {
            Doing::Waiting | Doing::Standing(..) | Doing::Living(_) if bonds.with().is_none() => Some(t.translation),
            Doing::Riding => { let down = stirrup(f, Place::Back); Some(Vec3::new(down.x, footing(site, down), down.y)) }
            _ => None,
        };
        c.startled -= dt;
        if let Some(at) = here.filter(|at| at.distance(f.pos) < STARTLES && !life.dead()) {
            if (wish.controls.roar || wish.controls.fire) && c.startled <= 0.0 && c.doing != Doing::Riding && !bonds.her(site).friend() {
                c.startled = STARTLED.1;
                bonds.her_mut(site).feel(0.0, STARTLED.0);
            }
            // not while she waits for an answer
            if still(f) && at.xz().distance(f.pos.xz()) < NEAR_HER && !talk.hears(site) && bonds.her_mut(site).falters(dt) {
                if c.doing == Doing::Riding {
                    commands.entity(e).remove::<ChildOf>();
                    bonds.back = None;
                }
                c.bolt(at, &mut bonds, &mut speech, &mut tally);
            }
        }
        if fled.contains(&site)
            && let Doing::Living(at) = c.doing
        {
            (c.trek, c.fled, c.doing) = (0.0, true, Doing::Homeward(at));
        }
        // her village hides her from a dragon it fears, and offers her again when it trusts it
        let offered = bonds.peaceful(site) && bonds.altar[site];
        if !offered && matches!(c.doing, Doing::Waiting) {
            c.doing = Doing::Gone;
        } else if offered && c.doing == Doing::Gone {
            c.doing = Doing::Waiting;
        }
        match c.doing {
            // on her way or at home nobody holds her
            Doing::Waiting | Doing::Gone | Doing::Homeward(_) => {
                let p = bonds.her_mut(site);
                p.taken = false;
            }
            // not by going along, only by becoming its friend does she bind her village to the dragon
            Doing::Riding | Doing::InClaw if c.willing && bonds.her(site).friend() && bonds.stance(site) == Stance::Offering => {
                bonds.bind(site);
                tally.tell(format!("{} has come to trust you\n{} is bound to you in friendship", who(site).name, name(site)));
            }
            _ => {}
        }
        let mut p = pose(Job::Stand, c.clock, 0.0, 0.0);
        let mut sitting = false;
        let facing = |at: Vec3| (f.pos - at).x.atan2((f.pos - at).z);
        match c.doing {
            Doing::Gone => {
                seen.set_if_neq(Visibility::Hidden);
                continue;
            }
            Doing::Waiting => {
                if bonds.stance(site) == Stance::Bonded && f.pos.distance(home) < 60.0 {
                    p = pose(Job::Wave, c.clock, 0.0, 0.0);
                }
                *t = stand(home, home_yaw, &p);
            }
            Doing::Living(at) => {
                // from one corner to another; spoken to, she turns to the dragon
                let way = lair::spot(nth, c.clock) - at;
                let step = if spoken_to { 0.0 } else { (WALK * 0.6 * dt).min(way.length()) };
                let next = at + way.normalize_or_zero() * step;
                let moving = step > 0.0 && way.length() > 0.05;
                if moving {
                    c.gait += step / 1.5 * 2.0 * PI;
                    p = pose(Job::Stroll, c.clock, c.gait, 1.0);
                }
                let yaw = if moving { way.x.atan2(way.z) } else { facing(at) };
                *t = stand(next, yaw, &p);
                c.doing = Doing::Living(next);
            }
            Doing::Standing(at, yaw) => {
                if lair::near(at.x, at.z, lair::GROUNDS) {
                    bonds.her_mut(site).at_lair = true;
                    c.doing = Doing::Living(at);
                } else if at.distance(f.pos) > LEFT_BEHIND {
                    bonds.her_mut(site).feel(-FORSAKEN, 0.0);
                    tally.tell(format!("{} sets out for home by herself", who(site).name));
                    (c.trek, c.fled, c.doing) = (0.0, false, Doing::Homeward(at));
                }
                *t = stand(at, if spoken_to { facing(at) } else { yaw }, &p);
            }
            Doing::Bolting(at) => {
                c.ran += dt;
                // away from the dragon, but not into the sea
                let away = (at - f.pos).xz().normalize_or(Vec2::Y);
                let dry = |way: Vec2| { let p = at.xz() + way * 6.0; terrain::floor(p.x, p.y) > terrain::SEA + 0.3 };
                let way = [0.0, 0.7, -0.7, 1.4, -1.4, 2.1, -2.1].into_iter().map(|a| Vec2::from_angle(a).rotate(away)).find(|w| dry(*w)).unwrap_or(away);
                let next = at.xz() + way * RUNS * dt;
                let next = Vec3::new(next.x, footing(site, next), next.y);
                c.gait += RUNS * dt / 1.5 * 2.0 * PI;
                p = pose(Job::Run, c.clock, c.gait, 1.0);
                *t = stand(next, way.x.atan2(way.y), &p);
                let clear = next.distance(f.pos) > RUNS_CLEAR;
                c.doing = Doing::Bolting(next);
                if clear && c.ran > RUNS_FOR.0 || c.ran > RUNS_FOR.1 {
                    let p = bonds.her_mut(site);
                    p.resigned(false);
                    p.feel(0.0, -THINKS_AGAIN);
                    tally.tell(if c.fled { format!("{} has got away, and makes for home", who(site).name) } else { format!("You let {} run\nshe stops, and walks back by herself", who(site).name) });
                    c.doing = Doing::Homeward(next);
                }
            }
            Doing::Homeward(at) if spoken_to => *t = stand(at, facing(at), &p),
            Doing::Walking(at, _) | Doing::Homeward(at) => {
                let place = if let Doing::Walking(_, place) = c.doing { Some(place) } else { None };
                let goal = place.map(|place| stirrup(f, place)).unwrap_or(home.xz());
                let way = goal - at.xz();
                let hurry = if c.fled && place.is_none() { 1.6 } else { 1.0 };
                let step = (WALK * hurry * dt).min(way.length());
                let next = at.xz() + way.normalize_or_zero() * step;
                let next = Vec3::new(next.x, footing(site, next), next.y);
                c.gait += step / 1.5 * 2.0 * PI;
                p = pose(if hurry > 1.0 { Job::Run } else { Job::Stroll }, c.clock, c.gait, 1.0);
                *t = stand(next, way.x.atan2(way.y), &p);
                c.doing = match place {
                    None => {
                        c.trek += dt;
                        if way.length() < 0.3 || c.trek > TREK && at.distance(f.pos) > SEEN {
                            if std::mem::take(&mut c.fled) {
                                bonds.thank(site, -FLED);
                                tally.tell(format!("{} has reached {}\nand tells what she thinks of dragons", who(site).name, name(site)));
                            }
                            Doing::Waiting
                        } else {
                            Doing::Homeward(next)
                        }
                    }
                    // it flew off without her
                    Some(_) if f.flying() || way.length() > ACCEPT_RANGE * 3.0 => {
                        c.willing = false;
                        if bonds.her(site).at_lair { Doing::Living(next) } else if at.distance(home) < 40.0 { Doing::Homeward(next) } else { Doing::Standing(next, way.x.atan2(way.y)) }
                    }
                    Some(place) if way.length() < 0.3 => {
                        bonds.her_mut(site).at_lair = false;
                        // her mind is made up: she does not think of running for a good while
                        bonds.her_mut(site).resigned(false);
                        if place == Place::Claw { bonds.claw = Some(site) } else { bonds.back = Some(site) }
                        Doing::Moving(0.0, f.rotation().inverse() * (next - f.pos), place)
                    }
                    Some(place) => Doing::Walking(next, place),
                };
            }
            Doing::Moving(k, from, place) => {
                commands.entity(e).remove::<ChildOf>();
                let k = k + dt / if place == Place::Back { CLIMB } else { SCOOP };
                c.doing = Doing::Moving(k, from, place);
                let to = sits(place);
                // up in an arc, over the shoulder
                let s = k.min(1.0) * k.min(1.0) * (3.0 - 2.0 * k.min(1.0));
                let here = Transform::from_translation(from.lerp(to.translation, s) + Vec3::Y * if place == Place::Back { 0.9 } else { 0.2 } * (PI * s).sin()).with_rotation(to.rotation);
                let on = Transform::from_translation(f.pos).with_rotation(f.rotation()) * here;
                *t = Transform { rotation: t.rotation.slerp(on.rotation, (dt * 8.0).min(1.0)), ..on };
                sitting = s > 0.5;
                p = if place == Place::Back { pose(Job::Ride, c.clock, 0.0, 0.0) } else { in_claw(fear, c.clock) };
                if k >= 1.0 && sit(&mut commands, e, &mut t, place) {
                    c.doing = if place == Place::Back { Doing::Riding } else { Doing::InClaw };
                    if c.willing && !bonds.her(site).friend() && bonds.stance(site) == Stance::Offering {
                        tally.tell(format!("{} goes with you, because someone must\n{} watches the sky, and hopes", who(site).name, name(site)));
                    }
                }
            }
            Doing::Lowered(k, from, to, then) => {
                commands.entity(e).remove::<ChildOf>();
                let k = k + dt / SCOOP;
                let s = k.min(1.0) * k.min(1.0) * (3.0 - 2.0 * k.min(1.0));
                let yaw = if then == Then::Home { (home - to).x.atan2((home - to).z) } else { facing(to) };
                *t = stand(from.lerp(to, s), yaw, &p);
                sitting = s < 0.4;
                c.doing = match then {
                    _ if k < 1.0 => Doing::Lowered(k, from, to, then),
                    Then::Home => Doing::Homeward(to),
                    Then::Live => Doing::Living(to),
                    Then::Stand => Doing::Standing(to, yaw),
                };
            }
            Doing::Riding => {
                sitting = true;
                p = Pose { turn: 0.35 * (c.clock * 0.4).sin(), arms: [Vec2::new(0.75, -0.10), Vec2::new(0.55, 0.25)], ..default() };
            }
            Doing::InClaw => {
                sitting = true;
                p = in_claw(fear, c.clock);
                // the struggle is in her whole body
                *t = Transform::from_matrix(CHEST.to_matrix().inverse() * sits(Place::Claw).to_matrix()) * Transform::from_translation(Vec3::Y * 0.9).with_rotation(Quat::from_rotation_x(p.lean)) * Transform::from_translation(Vec3::Y * -0.9);
            }
        }
        // far away nobody sees her
        seen.set_if_neq(if t.translation.distance(f.pos) < SEEN || matches!(c.doing, Doing::Riding | Doing::InClaw) { Visibility::Inherited } else { Visibility::Hidden });
        figure.sit(sitting, &mut gowns);
        figure.put(&p, &mut parts);
    }
    claw.full = bonds.claw.is_some();
    tally.bonds = bonds.count();
    let told = |i: usize| format!("{} ({})", who(i).name, bonds.her(i).stands());
    let with = bonds.with().map(told).unwrap_or("nobody".into());
    // what the one with the dragon wants; and captives, wherever they are
    let wants = (0..sites().len()).filter(|i| bonds.with() == Some(*i) || bonds.people[*i].as_ref().is_some_and(|p| p.taken)).filter_map(|i| Some(format!("\n{}", bonds.her(i).wants_told(i, f)?))).collect::<String>();
    // two to a line
    let court = bonds.residents().map(told).collect::<Vec<_>>().chunks(2).map(|c| format!("\nin your lair: {}", c.join(", "))).collect::<String>();
    let riders = format!("{with}{wants}{court}\nthe land calls you {} (dread {:.0}, cruelty {:.0})", bonds.name_in_the_land(), bonds.dread, bonds.cruelty);
    if tally.riders != riders {
        tally.riders = riders;
    }
}

/// Harm by the dragon to a house, a tower or a defender lowers the regard of the place: once when it is first harmed, once
/// when it is destroyed.
#[allow(clippy::type_complexity)]
fn wronged(
    mut commands: Commands,
    mut bonds: ResMut<Bonds>,
    mut tally: ResMut<Tally>,
    mut speech: ResMut<Speech>,
    things: Query<(Entity, &Burnable, Option<&Building>, Option<&Tower>, Option<&Defender>, Option<&Blamed>, Has<Destroyed>, Has<crate::mobs::Rescuer>), Or<(Changed<Burnable>, Added<Destroyed>)>>,
    held: Query<&Defender, Added<crate::animate::Held>>,
    (mut raids, duel, dragon): (ResMut<crate::raids::Raids>, Res<crate::duel::Duel>, Query<&Flight, With<Dragon>>),
) {
    let mut harm: Vec<(usize, f32)> = held.iter().map(|d| (d.0, TAKEN_COSTS)).collect();
    harm.append(&mut bonds.charged);
    let mut slips: Vec<(usize, f32)> = Vec::new();
    // set upon by beasts, it cannot look where all of its fire goes
    let beset = dragon.single().is_ok_and(|f| duel.foes.iter().any(|x| x.hunting && x.at.distance(f.pos) < BESET));
    for (e, b, house, tower, soldier, blamed, gone, rescuer) in &things {
        // who comes to the lair to fight has himself to blame
        if rescuer {
            continue;
        }
        let Some((site, costs)) = house.map(|b| (b.site, HOUSE_COSTS)).or(tower.map(|t| (t.village, HOUSE_COSTS))).or(soldier.map(|d| (d.0, SOLDIER_COSTS))) else { continue };
        let new = blamed.is_none() as u32 + (gone && !blamed.is_some_and(|b| b.gone)) as u32;
        if !b.harmed || new == 0 {
            continue;
        }
        let much = costs * new as f32;
        // what was lit by accident falls by accident
        let excused = raids.excuses(site, much) || blamed.is_some_and(|b| b.excused);
        commands.entity(e).insert(Blamed { gone, excused });
        if excused {
            continue;
        }
        if beset && bonds.peaceful(site) {
            slips.push((site, much * crate::raids::MISHAP));
        } else {
            harm.push((site, much));
        }
    }
    for (site, much) in slips {
        if bonds.wrong(site, much).is_some() {
            tally.tell(format!("{} has had enough of your fights over its roofs", name(site)));
        }
    }
    for (site, much) in harm {
        bonds.since_harm = 0.0;
        bonds.dread(much * HARM_DREAD);
        bonds.cruelty = (bonds.cruelty + much * HARM_CRUELTY).min(100.0);
        if bonds.pledged[site] {
            crate::parley::break_pledge(site, &mut bonds);
            tally.tell(format!("You have harmed {}, which you had pledged to guard", name(site)));
        }
        // the one with the dragon sees it, the woman from there hears of it wherever she is
        for i in [bonds.with(), Some(site).filter(|i| offers(*i))].into_iter().flatten().collect::<std::collections::BTreeSet<_>>() {
            bonds.her_mut(i).harm(much, i == site);
        }
        if let Some(i) = bonds.with().filter(|_| speech.text.is_empty()) {
            let p = bonds.her(i);
            speech.say(i, if p.kind == Kind::Cruel { Event::HarmLiked } else { Event::Harm }, p);
        }
        match bonds.wrong(site, much) {
            Some(Stance::Bonded) => tally.tell(format!("You have broken your bond with {}", name(site))),
            Some(Stance::Offering) => tally.tell(format!("{} takes back its offer", name(site))),
            Some(_) => tally.tell(format!("{} fears you now", name(site))),
            None => {}
        }
    }
}

/// Harm to this thing has been counted; its destruction too; it was an accident in the defence of the place.
#[derive(Component)]
struct Blamed {
    gone: bool,
    excused: bool,
}

/// Near a friendly village the dragon heals quickly.
fn haven(wish: Res<Wish>, bonds: Res<Bonds>, mut life: ResMut<Life>, dragon: Query<&Flight, With<Dragon>>) {
    let Ok(f) = dragon.single() else { return };
    let near = sites().iter().enumerate().filter(|(_, s)| s.centre.distance(f.pos.xz()) < HAVEN).map(|(i, _)| i);
    let much = near.map(|i| if bonds.stance(i) == Stance::Bonded { 1.0 } else if bonds.regard(i) >= FRIEND { 0.5 } else { 0.0 }).fold(0.0, f32::max);
    if much > 0.0 {
        life.heal(HAVEN_HEALS * much * wish.dt);
    }
}

/// The scripted run: before an altar, looking at it; in a city street as its friend; and with every rider on its back.
fn cue_altar(cue: Res<Cue>, mut bonds: ResMut<Bonds>, mut dragon: Query<&mut Flight, With<Dragon>>, mut all: Query<(&mut Chosen, &Transform)>) {
    let Ok(mut f) = dragon.single_mut() else { return };
    match *cue {
        Cue::ToAltar => {
            if let Some((a, yaw)) = (0..sites().len()).find(|i| bonds.stance(*i) == Stance::Offering).and_then(waiting) {
                let at = a + Quat::from_rotation_y(yaw) * Vec3::new(2.0, 0.0, 13.5);
                *f = Flight::standing(at.x, at.z, yaw + PI);
            }
            // the first time she dares to ride, the second time she does not
            let first = bonds.count() == 0;
            for p in bonds.people.iter_mut().flatten() {
                (p.trust, p.fear) = if first { (60.0, 0.0) } else { (25.0, 40.0) };
            }
        }
        // one of them on its back
        Cue::Ride => {
            if let Some((mut c, _)) = all.iter_mut().find(|(c, _)| bonds.peaceful(c.site)) {
                bonds.back = Some(c.site);
                (c.willing, c.doing) = (true, Doing::Moving(1.0, SEAT, Place::Back));
            }
        }
        // the others in a furnished lair, the dragon before it
        Cue::Court => {
            *f = lair::before(24.0, true);
            for (k, (mut c, _)) in all.iter_mut().enumerate() {
                (bonds.back, bonds.claw) = (None, None);
                let p = bonds.her_mut(c.site);
                (p.at_lair, p.trust, p.fear) = (true, 45.0, 10.0);
                c.doing = Doing::Living(lair::spot(k, 0.0));
            }
        }
        Cue::ToStreet => {
            if let Some((site, s)) = crate::villages::city_street() {
                bonds.regard[site] = BOUND;
                *f = s;
            }
        }
        Cue::GriffonRaid | Cue::BlackRaid => {
            if let Some((site, _)) = crate::villages::city_street() {
                bonds.regard[site] = BOUND;
            }
        }
        // the picture of the friendly city is taken: it is an enemy again
        Cue::ToCity => {
            for i in 0..sites().len() {
                if sites()[i].city {
                    bonds.regard[i] = FEARED;
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offering() -> Vec<usize> {
        (0..sites().len()).filter(|i| offers(*i)).collect()
    }

    #[test]
    fn a_rider_binds_her_village_and_harm_breaks_the_bond() {
        let mut b = Bonds::default();
        let offering = offering();
        assert!(offering.len() == 6 && b.count() == 0 && offering.iter().all(|i| b.stance(*i) == Stance::Offering));
        assert!(!b.peaceful(crate::villages::nearest()), "the nearest village fights");
        for i in 0..3 {
            b.bind(offering[i]);
        }
        assert_eq!(b.count(), 3);
        assert_eq!(b.wrong(offering[1], BOUND - 1.0), None, "a friend forgives a little");
        assert_eq!(b.wrong(offering[1], 2.0), Some(Stance::Bonded));
        assert_eq!(b.wrong(offering[1], 5.0), None, "told once");
        assert_eq!(b.wrong(offering[3], HOPED + 1.0), Some(Stance::Offering));
        assert!(b.count() == 2 && !b.peaceful(offering[3]) && b.peaceful(offering[0]));
        // help mends it: the offer stands again, the broken bond does not come back by itself
        b.thank(offering[1], 40.0);
        assert_eq!(b.stance(offering[1]), Stance::Offering);
        let n = crate::villages::nearest();
        b.thank(n, 40.0);
        assert_eq!((b.stance(n), b.words(n)), (Stance::Peace, "trusts you"));
        b.thank(n, 500.0);
        assert_eq!(b.regard(n), 100.0);
        b.wrong(n, 500.0);
        assert_eq!((b.regard(n), b.words(n)), (-100.0, "hates you"));
    }

    #[test]
    fn the_dragon_can_land_before_every_altar() {
        for i in offering() {
            let (a, yaw) = waiting(i).expect("an altar");
            let at = a + Quat::from_rotation_y(yaw) * Vec3::Z * 13.0;
            let ground = terrain::floor(at.x, at.z);
            assert!(ground > terrain::SEA + 1.0 && (ground - sites()[i].ground).abs() < 6.0, "{}: {ground} {}", name(i), sites()[i].ground);
            // down the steps without a jump
            let mut last = footing(i, a.xz());
            assert!((last - a.y).abs() < 0.01);
            for k in 1..130 {
                let p = a.lerp(at, k as f32 / 130.0);
                let y = footing(i, p.xz());
                assert!((y - last).abs() < 0.25, "a step of {}", y - last);
                last = y;
            }
        }
    }

    /// A world with the dragon standing before the first altar, and its woman, plain in every way.
    fn at_the_altar(trust: f32) -> (World, Entity, usize) {
        let site = offering()[0];
        let (a, yaw) = waiting(site).unwrap();
        let mut w = World::new();
        let mut b = Bonds::default();
        let p = b.her_mut(site);
        (p.kind, p.quirk, p.trust, p.fear) = (Kind::Scholar, Quirk::Sleepy, trust, 0.0);
        p.plain();
        w.insert_resource(b);
        w.init_resource::<Tally>();
        w.init_resource::<Life>();
        w.init_resource::<Claw>();
        w.init_resource::<Speech>();
        w.init_resource::<Talk>();
        w.init_resource::<lair::Lair>();
        w.insert_resource(crate::riders::Hoards { left: [true; 10], told: None });
        w.insert_resource(crate::raids::Raids::quiet());
        w.init_resource::<crate::travellers::Travellers>();
        w.insert_resource(Wish { dt: 0.05, ..default() });
        let at = a + Quat::from_rotation_y(yaw) * Vec3::Z * 8.0;
        w.spawn((Dragon, Flight::standing(at.x, at.z, yaw + PI), GlobalTransform::default()));
        let e = w.spawn((Chosen::new(site), Figure::for_test(), Transform::from_translation(a), Visibility::default())).id();
        (w, e, site)
    }
    /// Lets `secs` go by.
    fn wait(w: &mut World, secs: f32) {
        let (a, b, c) = (w.register_system_cached(talk::converse), w.register_system_cached(wishes), w.register_system_cached(chosen));
        for _ in 0..(secs / 0.05) as usize {
            w.run_system(a).unwrap();
            w.run_system(b).unwrap();
            w.run_system(c).unwrap();
            w.resource_mut::<Wish>().controls = default();
        }
    }
    /// The dragon answers like this, and `secs` go by.
    fn act(w: &mut World, a: Act, secs: f32) {
        let site = offering()[0];
        w.resource_mut::<Talk>().acts.push((a, site));
        wait(w, secs);
    }
    fn doing(w: &World, e: Entity) -> Doing {
        w.get::<Chosen>(e).unwrap().doing
    }
    fn fly_to(w: &mut World, to: Flight) {
        *w.query::<&mut Flight>().single_mut(w).unwrap() = to;
    }

    #[test]
    fn asked_she_climbs_up_or_steps_into_the_palm() {
        let (mut w, e, site) = at_the_altar(60.0);
        wait(&mut w, 0.2);
        assert!(w.resource::<Talk>().open && w.resource::<Bonds>().near == [(site, Where::Altar)], "the talk opens by itself");
        // the first answer on the list
        w.resource_mut::<Wish>().controls.choose = Some(1);
        wait(&mut w, 12.0);
        assert_eq!(doing(&w, e), Doing::Riding);
        let b = w.resource::<Bonds>();
        assert!(b.stance(site) == Stance::Bonded && b.back == Some(site) && b.claw.is_none() && b.her(site).trust == 60.0, "asking costs nothing");
        // one who hardly knows it goes too: she is the offering
        let (mut w, e, site) = at_the_altar(3.0);
        w.resource_mut::<Bonds>().her_mut(site).fear = 60.0;
        act(&mut w, Act::Shoulder, 12.0);
        assert_eq!((doing(&w, e), w.resource::<Bonds>().stance(site)), (Doing::Riding, Stance::Offering), "she goes, but nobody is a friend yet");
        wait(&mut w, 20.0);
        assert_eq!(doing(&w, e), Doing::Riding, "and she does not climb down at the first halt");
        (w.resource_mut::<Bonds>().her_mut(site).trust, w.resource_mut::<Bonds>().her_mut(site).fear) = (45.0, 20.0);
        wait(&mut w, 0.1);
        assert_eq!(w.resource::<Bonds>().stance(site), Stance::Bonded, "her trust is what binds them");
        // but not with one who has burnt half her village
        let (mut w, e, site) = at_the_altar(10.0);
        w.resource_mut::<Bonds>().her_mut(site).harm(60.0, true);
        for a in [Act::Shoulder, Act::Palm] {
            act(&mut w, a, 5.0);
            assert_eq!(doing(&w, e), Doing::Waiting);
        }
    }

    /// The dragon before the altar, and a woman there so afraid that she has just run from it.
    fn she_runs() -> (World, Entity, usize) {
        let (mut w, e, site) = at_the_altar(10.0);
        w.resource_mut::<Bonds>().her_mut(site).fear = 100.0;
        let mut waited = 0.0;
        while !matches!(doing(&w, e), Doing::Bolting(_)) {
            wait(&mut w, 0.5);
            waited += 0.5;
            assert!(waited < 40.0, "she runs in the end");
        }
        assert!(waited > 8.0, "but not at once: {waited}");
        (w, e, site)
    }
    #[test]
    fn she_runs_and_the_dragon_snaps_her_up() {
        // by X, and with a bite; on the ground
        for bite in [false, true] {
            let (mut w, e, site) = she_runs();
            let regard = w.resource::<Bonds>().regard(site);
            wait(&mut w, 1.0);
            // after her
            let at = w.get::<Transform>(e).unwrap().translation;
            fly_to(&mut w, Flight::standing(at.x, at.z - 5.0, 0.0));
            let c = &mut w.resource_mut::<Wish>().controls;
            if bite { c.bite = true } else { c.claw = true }
            wait(&mut w, 2.0);
            assert_eq!(doing(&w, e), Doing::InClaw);
            let b = w.resource::<Bonds>();
            assert!(b.claw == Some(site) && !b.her(site).taken && !b.her(site).stolen && b.regard(site) == regard, "she was given to it: no abduction");
            assert!(b.her(site).goes());
            // set down she does not try it again at once
            act(&mut w, Act::SetDown, 20.0);
            assert!(matches!(doing(&w, e), Doing::Standing(..)));
        }
    }
    #[test]
    fn let_run_she_comes_back_by_herself() {
        let (mut w, e, site) = she_runs();
        let from = w.get::<Transform>(e).unwrap().translation;
        wait(&mut w, 5.0);
        assert!(w.get::<Transform>(e).unwrap().translation.distance(from) > 15.0 && w.resource::<Bonds>().near.is_empty(), "nobody to talk to");
        wait(&mut w, RUNS_FOR.1);
        assert!(matches!(doing(&w, e), Doing::Homeward(_) | Doing::Waiting));
        wait(&mut w, 60.0);
        assert!(doing(&w, e) == Doing::Waiting && w.resource::<Bonds>().her(site).fear < 100.0);
        // X does nothing on the ground when nobody runs
        w.resource_mut::<Wish>().controls.claw = true;
        wait(&mut w, 1.0);
        assert_eq!(doing(&w, e), Doing::Waiting);
    }

    /// Carried off, she is a captive until the dragon has gone the whole way back with her; let go before, she is not.
    #[test]
    fn carried_off_she_forgives_it_in_the_end() {
        let (mut w, e, site) = at_the_altar(12.0);
        act(&mut w, Act::Seize, 2.0);
        let b = w.resource::<Bonds>();
        assert!(b.her(site).taken && !b.peaceful(site) && b.captive());
        let desires = w.register_system(crate::riders::desires);
        let live = |w: &mut World, secs: f32| {
            for _ in 0..(secs / 0.05) as usize {
                wait(w, 0.051);
                w.run_system(desires).unwrap();
            }
        };
        let way = |w: &World| (w.resource::<Bonds>().her(site).way, w.resource::<Bonds>().her(site).taken);
        // it sits still with her: nothing else is asked of it
        w.resource_mut::<Bonds>().her_mut(site).hurry();
        live(&mut w, 22.0);
        assert_eq!(way(&w), (1, true));
        // flowers do not grow between the houses; out in the open they do
        w.resource_mut::<Bonds>().her_mut(site).hurry();
        live(&mut w, 1.0);
        assert_eq!(way(&w), (1, true));
        let village = *w.query::<&Flight>().single(&w).unwrap();
        let wild = (0..3000).map(|k| Vec2::from_angle(k as f32 * 2.4) * k as f32).find(|p| (10.0..100.0).contains(&terrain::height(p.x, p.y)) && !lair::near(p.x, p.y, 100.0) && sites().iter().all(|s| s.centre.distance(*p) > 400.0)).expect("a meadow");
        fly_to(&mut w, Flight::standing(wild.x, wild.y, 0.0));
        live(&mut w, 1.0);
        assert_eq!(way(&w), (2, true));
        // her letter
        fly_to(&mut w, village);
        w.resource_mut::<Bonds>().her_mut(site).hurry();
        live(&mut w, 1.0);
        assert_eq!(way(&w), (3, true));
        // by the water, set down
        let shore = (0..3000).map(|k| Vec2::from_angle(k as f32 * 2.4) * k as f32).find(|p| (1.0..4.0).contains(&terrain::height(p.x, p.y)) && offering().iter().all(|i| sites()[*i].centre.distance(*p) > 300.0)).expect("a shore");
        fly_to(&mut w, Flight::standing(shore.x, shore.y, 0.0));
        act(&mut w, Act::SetDown, 2.0);
        assert!(matches!(doing(&w, e), Doing::Standing(..)));
        w.resource_mut::<Bonds>().her_mut(site).hurry();
        live(&mut w, 14.0);
        assert_eq!(way(&w), (4, true));
        // home, where she may choose
        act(&mut w, Act::Palm, 12.0);
        assert_eq!(doing(&w, e), Doing::InClaw);
        w.resource_mut::<Bonds>().her_mut(site).hurry();
        live(&mut w, 1.0);
        assert_eq!(way(&w), (4, true), "not here");
        let c = sites()[site].centre;
        fly_to(&mut w, Flight::standing(c.x, c.y, 0.0));
        live(&mut w, 1.0);
        assert_eq!(way(&w), (5, false));
        let b = w.resource::<Bonds>();
        assert!(b.her(site).friend() && b.with() == Some(site) && b.stance(site) == Stance::Bonded, "her people make their peace");
        // another time she is let go before that
        let (mut w, e, site) = at_the_altar(12.0);
        act(&mut w, Act::Seize, 2.0);
        act(&mut w, Act::Free, 2.0);
        let p = w.resource::<Bonds>().her(site);
        assert!(!p.taken && p.stolen && !p.forgave && !matches!(doing(&w, e), Doing::InClaw));
    }

    #[test]
    fn seized_she_is_afraid_unless_she_is_a_friend() {
        let (mut w, e, site) = at_the_altar(45.0);
        act(&mut w, Act::Seize, 2.0);
        assert_eq!(doing(&w, e), Doing::InClaw);
        let b = w.resource::<Bonds>();
        assert!(b.her(site).trust == 45.0 && b.stance(site) == Stance::Bonded, "a friend minds as little as her village");
        assert!(!b.her(site).taken);
        let (mut w, _, site) = at_the_altar(35.0);
        act(&mut w, Act::Seize, 2.0);
        let b = w.resource::<Bonds>();
        assert!(b.her(site).trust == 35.0 - SEIZED.0 && b.her(site).fear > 15.0 && b.captive() && b.regard(site) == HOPED - SEIZED_COSTS, "outraged");
        assert!(w.resource::<Claw>().full);
    }

    #[test]
    fn only_one_at_a_time() {
        let (mut w, _, site) = at_the_altar(60.0);
        let other = offering()[1];
        w.resource_mut::<Bonds>().claw = Some(other);
        act(&mut w, Act::Palm, 4.0);
        act(&mut w, Act::Seize, 4.0);
        assert_eq!(w.resource::<Bonds>().with(), Some(other));
        assert!(w.resource::<Bonds>().stance(site) != Stance::Bonded);
    }

    #[test]
    fn she_changes_between_back_and_claw_in_the_air_but_is_never_dropped() {
        let (mut w, e, _) = at_the_altar(60.0);
        act(&mut w, Act::Shoulder, 12.0);
        let f = *w.query::<&Flight>().single(&w).unwrap();
        fly_to(&mut w, Flight { mode: Mode::Air, pos: f.pos + Vec3::Y * 100.0, ..f });
        act(&mut w, Act::ToClaw, 2.0);
        assert_eq!(doing(&w, e), Doing::InClaw);
        for a in [Act::SetDown, Act::Free, Act::Take(100), Act::Truce, Act::Settle] {
            act(&mut w, a, 1.0);
            assert_eq!(doing(&w, e), Doing::InClaw, "{a:?} in the air");
        }
        act(&mut w, Act::Shoulder, 2.0);
        assert_eq!(doing(&w, e), Doing::Riding);
    }

    #[test]
    fn turned_down_she_is_not_won_by_it() {
        let (mut w, e, site) = at_the_altar(30.0);
        w.resource_mut::<Bonds>().her_mut(site).fear = 50.0;
        for _ in 0..5 {
            act(&mut w, Act::Free, 0.5);
        }
        assert_eq!(w.resource::<Bonds>().her(site).trust, 30.0, "no trust for being sent away");
        act(&mut w, Act::Shoulder, 12.0);
        assert_eq!(doing(&w, e), Doing::Riding, "but asked after all she comes");
    }

    #[test]
    fn who_fears_heights_comes_along_in_the_claw() {
        let (mut w, e, site) = at_the_altar(51.0);
        w.resource_mut::<Bonds>().her_mut(site).quirk = Quirk::Acrophobic;
        act(&mut w, Act::Shoulder, 12.0);
        assert_eq!(doing(&w, e), Doing::InClaw);
    }

    #[test]
    fn caught_in_passing() {
        let (mut w, e, _) = at_the_altar(60.0);
        let at = w.get::<Transform>(e).unwrap().translation;
        let f = Flight { mode: Mode::Air, pos: at + Vec3::Y * 40.0, ..Flight::standing(at.x, at.z, 0.0) };
        fly_to(&mut w, f);
        w.resource_mut::<Wish>().controls.claw = true;
        wait(&mut w, 0.5);
        assert_eq!(doing(&w, e), Doing::Waiting, "too high");
        fly_to(&mut w, Flight { pos: at + Vec3::Y * 6.0, ..f });
        wait(&mut w, 0.2);
        assert!(matches!(doing(&w, e), Doing::Moving(_, _, Place::Claw)), "the claw stays ready for a moment");
    }

    #[test]
    fn she_lives_in_the_lair_and_may_go_or_run() {
        let (mut w, e, site) = at_the_altar(50.0);
        act(&mut w, Act::Shoulder, 12.0);
        fly_to(&mut w, lair::before(3.0, false));
        act(&mut w, Act::Settle, 20.0);
        assert!(matches!(doing(&w, e), Doing::Living(_)) && w.resource::<Bonds>().residents().eq([site]) && w.resource::<Bonds>().with().is_none());
        assert_eq!(w.resource::<Bonds>().near, [(site, Where::Lair)]);
        // shown the way out, a friend stays; one who hardly knows the dragon goes
        w.resource_mut::<Bonds>().her_mut(site).trust = 80.0;
        act(&mut w, Act::Free, 1.0);
        assert!(matches!(doing(&w, e), Doing::Living(_)));
        w.resource_mut::<Bonds>().her_mut(site).trust = 50.0;
        let before = w.resource::<Bonds>().regard(site);
        act(&mut w, Act::Free, 1.0);
        assert!(matches!(doing(&w, e), Doing::Homeward(_)) && w.resource::<Bonds>().residents().count() == 0);
        assert!(w.resource::<Bonds>().her(site).trust > 60.0 && w.resource::<Bonds>().regard(site) > before);
        // caught up with, she can be asked back
        act(&mut w, Act::Palm, 15.0);
        assert_eq!(doing(&w, e), Doing::InClaw);
        // and run away she is home in the end, with a tale to tell
        act(&mut w, Act::Settle, 3.0);
        let b = &mut *w.resource_mut::<Bonds>();
        b.her_mut(site).at_lair = false;
        b.flee.push(site);
        let before = b.regard(site);
        fly_to(&mut w, Flight::standing(0.0, 0.0, 0.0));
        wait(&mut w, TREK + 5.0);
        assert_eq!(doing(&w, e), Doing::Waiting);
        assert_eq!(w.resource::<Bonds>().regard(site), before - FLED);
    }

    #[test]
    fn a_ransom_brings_gold_and_costs_every_friendship() {
        let (mut w, e, site) = at_the_altar(60.0);
        act(&mut w, Act::Shoulder, 12.0);
        let other = offering()[1];
        let mut b = w.resource_mut::<Bonds>();
        (b.her_mut(other).at_lair, b.her_mut(other).trust) = (true, 50.0);
        (b.her_mut(other).kind, b.her_mut(other).quirk) = (Kind::Scholar, Quirk::Sleepy);
        act(&mut w, Act::Take(500), 2.0);
        assert_eq!(w.resource::<Tally>().gold, 500);
        let b = w.resource::<Bonds>();
        assert!(!b.peaceful(site) && b.her(site).trust <= SOLD && b.her(other).trust == 50.0 - SOLD_OTHERS && b.with().is_none());
        assert!(!matches!(doing(&w, e), Doing::Riding));
    }

    #[test]
    fn given_back_for_a_truce_her_village_makes_peace() {
        let (mut w, _, site) = at_the_altar(60.0);
        act(&mut w, Act::Shoulder, 12.0);
        w.resource_mut::<Bonds>().regard[site] = -50.0;
        act(&mut w, Act::Truce, 1.0);
        let b = w.resource::<Bonds>();
        assert!(b.peaceful(site) && b.with().is_none() && b.her(site).trust == 50.0 && w.resource::<Tally>().gold == 0);
    }

    #[test]
    fn a_defender_is_not_blamed_for_broken_roofs() {
        let site = offering()[0];
        let regard = |raid: bool, hunted: bool| {
            let mut w = World::new();
            w.init_resource::<Bonds>();
            w.init_resource::<Tally>();
            w.init_resource::<Speech>();
            let mut raids = crate::raids::Raids::quiet();
            if raid {
                raids.under_way(site);
            }
            w.insert_resource(raids);
            let mut duel = crate::duel::Duel::default();
            if hunted {
                duel.foes.push(crate::duel::Foe { entity: Entity::PLACEHOLDER, name: "griffon", at: Vec3::ZERO, vel: Vec3::ZERO, hunting: true });
            }
            w.insert_resource(duel);
            w.spawn((Dragon, Flight { pos: Vec3::Y * 50.0, ..Flight::standing(0.0, 0.0, 0.0) }));
            for _ in 0..4 {
                let mut b = Burnable::new(30.0, Vec3::ONE, Vec3::ZERO);
                b.harmed = true;
                w.spawn((Building { site, plan: 0, model: 0 }, b, Destroyed));
            }
            let run = w.register_system(wronged);
            w.run_system(run).unwrap();
            w.run_system(run).unwrap();
            (w.resource::<Bonds>().regard(site), w.resource::<Bonds>().cruelty)
        };
        assert_eq!(regard(false, false).0, HOPED - 48.0, "for nothing");
        assert_eq!(regard(true, false), (HOPED, 0.0), "in a raid they wait with their judgement");
        assert_eq!(regard(false, true), (HOPED - 12.0, 0.0), "hunted by a griffon: a quarter");
    }

    #[test]
    fn the_name_the_dragon_makes_for_itself() {
        let mut b = Bonds::default();
        assert_eq!(b.name_in_the_land(), "a stranger");
        b.dread(60.0);
        assert_eq!(b.name_in_the_land(), "dreaded but just");
        b.cruelty = 60.0;
        assert_eq!(b.name_in_the_land(), "a terror");
        b.fade(20.0);
        assert!(b.dread == 50.0 && b.cruelty == 20.0, "cruelty is forgiven sooner than might is forgotten");
        // quarrels end for a while with a feast, and for good with the third
        b.feast();
        assert!(b.concord());
        b.fade(6.0);
        assert!(!b.concord());
        b.feast();
        b.feast();
        b.fade(60.0);
        assert!(b.concord());
    }

    #[test]
    fn she_fits_the_palm_and_struggles_only_when_afraid() {
        assert!(CHEST.rotation.is_normalized());
        assert!(crate::flight::BODY + IN_CLAW.y > 0.5, "her gown stays off the ground");
        let moves = |fear: f32| (0..60).map(|k| in_claw(fear, k as f32 * 0.05).arms[0].x).fold((f32::MAX, f32::MIN), |a, x| (a.0.min(x), a.1.max(x)));
        let (calm, wild, wary, given_up) = (moves(0.0), moves(1.0), moves(0.4), moves(0.3));
        assert!(calm.1 - calm.0 < 0.1 && wild.1 - wild.0 > wary.1 - wary.0 && wary.1 - wary.0 > 0.3);
        let shivers = given_up.1 - given_up.0;
        assert!(shivers > 0.02 && shivers < 0.15, "who has given herself up to it only trembles");
        let mut p = Person::roll(1).remove(0);
        (p.trust, p.fear) = (5.0, 100.0);
        assert!(p.goes() && struggle(&p) < GIVEN_UP);
        p.taken = true;
        assert!(struggle(&p) > 0.9);
    }
}
