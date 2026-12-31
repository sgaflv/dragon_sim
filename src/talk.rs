//! Talking with the princesses. The dragon has no words: it answers with a gesture, chosen from a list on the screen by
//! clicking or by its number, and she says what she makes of it. T opens the talk with whoever is near, or with the one
//! it carries, in the air too; before an altar it opens by itself. What can be answered depends on where she is
//! (`options`). Gestures that carry her somewhere are done by `bonds::wishes`.

use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

use crate::animate::{Wish, rand};
use crate::bonds::Bonds;
use crate::combat::{Life, Tally};
use crate::flight::{Dragon, Flight, STAMINA};
use crate::hearts::Heart;
use crate::lair::{self, Lair};
use crate::parley::Ask;
use crate::raids::Raids;
use crate::travellers::Travellers;
use crate::riders::{CONFESSES, CONFIDES, OBEYS, Hoards, Event, Kind, Person, Quirk, Speech, reactions, story, who};
use crate::villages::name;

/// A gesture or a present counts again after so long (s).
const SATED: f32 = 25.0;
/// The same gesture again does this share of the time before.
const REPEATED: f32 = 0.6;
/// The gold of a present.
const PRESENT: u32 = 50;
/// While the dragon sleeps so many minutes of the lair's life go by.
const SLEEPS: f32 = 6.0;
/// The most answers at a time; the tenth has the key 0.
const MOST: usize = 10;

/// Where she is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Where {
    Altar,
    Ground,
    Lair,
    Back,
    Claw,
}
/// Whom the dragon can talk to besides the women near it: its lair, a place, a band on the road.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Extra {
    Lair,
    Town(usize),
    Road(usize),
}
/// What the dragon can do.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    Shoulder,
    Palm,
    Seize,
    /// one who runs, caught with the claw or the jaws
    Snap,
    ToClaw,
    SetDown,
    /// set her down in the lair, to live there
    Settle,
    /// she is free to go
    Free,
    /// talk with her village about a price: open the bargaining; ask for more; take this much; peace, or a secret, instead
    Ransom,
    More,
    Take(u32),
    Truce,
    Tell,
    /// the harsher answers, and back from there (from the bargaining too)
    Harsh,
    Back,
    /// serve me; give me your secret; no to what she wants
    Demand,
    Secret,
    Refuse,
    /// she has something on her mind: hear her; and answer her so
    Heart,
    Reply(usize),
    /// to a village or a city, and to people on the road
    Town(Ask),
    Road(usize),
    /// for the dragon's gold: plates, hotter fire, a feast for the lair
    Armour,
    Kindle,
    Feast,
    Nuzzle,
    Growl,
    Listen,
    Present,
    Furnish,
    Sleep,
    /// back to the list of who is here; and from it to this one: the so-many-th near, past the last the lair itself
    Other,
    To(usize),
    Close,
}
impl Act {
    /// It takes her somewhere: `bonds` does it.
    fn carries(self) -> bool {
        matches!(self, Act::Shoulder | Act::Palm | Act::Seize | Act::Snap | Act::ToClaw | Act::SetDown | Act::Settle | Act::Free | Act::Take(_) | Act::Truce | Act::Tell)
    }
}
/// What the answers depend on.
#[derive(Clone, Copy, Debug)]
pub struct Scene {
    pub place: Option<Where>,
    /// the dragon stands still on the ground; at her home; in its lair
    pub still: bool,
    pub home: bool,
    pub lair: bool,
    /// it carries somebody else
    pub laden: bool,
    /// she was turned down and cannot be asked yet
    pub declined: bool,
    /// turned down, and she would not come if asked again now
    pub closed: bool,
    /// she fears the dragon enough to serve; she trusts or fears it enough to tell a secret she still has; her wish can be refused
    pub afraid: bool,
    pub secret: bool,
    pub trusted: bool,
    pub wishes: bool,
    pub friend: bool,
    /// she would not even step into the claw: she can only be taken
    pub unwilling: bool,
    /// she would ask the dragon something
    pub asks: bool,
    /// her people fear the dragon, and would give much for peace
    pub at_war: bool,
    /// somebody lives in the lair
    pub court: bool,
    pub gold: u32,
    pub price: Option<u32>,
    /// others are near to talk to
    pub others: bool,
    pub extra: Option<Extra>,
}
pub fn options(s: &Scene) -> Vec<Act> {
    let mut o = Vec::new();
    let listen = if s.asks { Act::Heart } else { Act::Listen };
    match s.place {
        Some(Where::Altar | Where::Ground | Where::Lair) => {
            let closed = s.closed && s.place == Some(Where::Altar);
            if !s.laden && !closed {
                o.extend(if s.unwilling { [Act::Palm, Act::Seize] } else { [Act::Shoulder, Act::Palm] });
            }
            o.extend([Act::Nuzzle, listen]);
            if !closed {
                o.push(Act::Free);
            }
        }
        Some(p) => {
            if s.still {
                o.push(if s.lair { Act::Settle } else { Act::SetDown });
                if s.home && !s.declined {
                    o.push(Act::Ransom);
                }
                o.push(Act::Free);
            }
            o.push(if p == Where::Back { Act::ToClaw } else { Act::Shoulder });
            o.extend([Act::Nuzzle, listen]);
        }
        None => {}
    }
    if matches!(s.place, Some(Where::Lair | Where::Altar)) && s.gold >= PRESENT {
        o.push(Act::Present);
    }
    if s.place.is_none() && s.lair && s.still {
        if s.price.is_some() {
            o.push(Act::Furnish);
        }
        o.extend([Act::Armour, Act::Kindle]);
        if s.court {
            o.push(Act::Feast);
        }
        o.push(Act::Sleep);
    }
    if s.place.is_some() {
        if s.trusted && s.secret {
            o.push(Act::Secret);
        }
        o.push(Act::Harsh);
    }
    if s.others {
        o.push(Act::Other);
    }
    o.push(Act::Close);
    o
}
/// The harsher answers.
fn harsh(s: &Scene) -> Vec<Act> {
    let mut o = vec![Act::Growl];
    if !s.laden && !matches!(s.place, Some(Where::Back | Where::Claw)) {
        o.push(Act::Seize);
    }
    if !s.friend {
        o.push(Act::Demand);
    }
    if s.secret && !s.trusted {
        o.push(Act::Secret);
    }
    if s.wishes {
        o.push(Act::Refuse);
    }
    o.extend([Act::Back, Act::Close]);
    o
}
/// Bargaining with her village over what it gives to have her back.
#[derive(Clone, Copy, Debug)]
struct Deal {
    /// what they offer, and the most they have, which the dragon does not know
    offer: f32,
    most: f32,
}
/// They begin at this share of a fair price; asked for more they add this much; the most they have, at full dread, and by luck.
const BEGINS: f32 = 0.6;
const RAISES: f32 = 1.25;
const DREAD_ADDS: f32 = 0.8;
const LUCK: f32 = 0.25;
impl Deal {
    /// `luck` -1..1
    fn open(fair: f32, dread: f32, luck: f32) -> Deal {
        Deal { offer: (fair * BEGINS).round(), most: fair * (1.1 + DREAD_ADDS * dread / 100.0 + LUCK * luck) }
    }
    /// Asked for more: false, and they stop talking.
    fn more(&mut self) -> bool {
        self.offer = (self.offer * RAISES).round();
        self.offer <= self.most
    }
    /// What can be seen of the elder, who hides it as well as he can.
    fn looks(&self) -> &'static str {
        match self.offer * RAISES / self.most {
            r if r < 0.8 => "The elder agrees quickly. Too quickly.",
            r if r < 1.12 => "The elder's hands shake. The people look at each other.",
            _ => "The people have stopped weeping. Some pick up their bows.",
        }
    }
}
fn bargain(d: &Deal, s: &Scene) -> Vec<Act> {
    let mut o = vec![Act::Take(d.offer as u32), Act::More];
    if s.at_war {
        o.push(Act::Truce);
    }
    o.extend([Act::Tell, Act::Free, Act::Back]);
    o
}
/// What is on the screen to choose from.
fn choices(talk: &Talk, bonds: &Bonds, s: &Scene, bands: &Travellers) -> Vec<Act> {
    match &talk.deal {
        _ if talk.heart.is_some() => vec![Act::Reply(0), Act::Reply(1), Act::Reply(2), Act::Back],
        _ if talk.choosing => list(bonds.near.len(), s.extra.is_some()),
        _ if s.place.is_none() && matches!(s.extra, Some(Extra::Town(_) | Extra::Road(_))) => {
            let mut o: Vec<Act> = match s.extra {
                Some(Extra::Town(i)) => crate::parley::options(bonds, i).into_iter().map(Act::Town).collect(),
                Some(Extra::Road(i)) => (0..bands.bands[i].options(bonds).len()).map(Act::Road).collect(),
                _ => Vec::new(),
            };
            if s.others {
                o.push(Act::Other);
            }
            o.push(Act::Close);
            o
        }
        Some(d) => bargain(d, s),
        None if talk.harsh => harsh(s),
        None => options(s),
    }
}
/// The list to choose from when several can be talked to: each of them, and last the lair, the place or the travellers.
fn list(near: usize, more: bool) -> Vec<Act> {
    (0..near + more as usize).map(Act::To).chain([Act::Close]).collect()
}
fn capital(s: &str) -> String {
    s[..1].to_uppercase() + &s[1..]
}
/// One line of the list.
fn entry(bonds: &Bonds, n: usize, extra: Option<Extra>, bands: &Travellers) -> String {
    match bonds.near.get(n) {
        Some((i, _)) => {
            let p = bonds.her(*i);
            let asks = if p.deep().is_some() { "has something on her mind, " } else { "" };
            format!("{} ({}) {asks}{}", who(*i).name, p.stands(), p.want.map(|w| format!("wants {}", w.what())).unwrap_or("wants nothing now".into()))
        }
        None => match extra {
            Some(Extra::Town(i)) => format!("{}: it {}", name(i), bonds.words(i)),
            Some(Extra::Road(i)) => capital(bands.bands[i].who()),
            _ => "Your lair: sleep, spend gold".into(),
        },
    }
}
/// The gesture in words.
fn label(a: Act, s: &Scene, p: Option<&Person>, lair: &Lair) -> String {
    let willing = p.is_some_and(|p| p.willing());
    match a {
        Act::Shoulder if willing => "Lower your shoulder: she may climb up".into(),
        Act::Shoulder => format!("Lower your shoulder ({})", p.and_then(|p| p.holds_back(true)).unwrap_or_default()),
        Act::Palm if p.is_some_and(|p| !p.steps_in()) => format!("Lay your open claw before her ({})", p.and_then(|p| p.holds_back(false)).unwrap_or_default()),
        Act::Palm => "Lay your open claw before her".into(),
        Act::Seize if p.is_some_and(|p| p.friend()) => "Seize her in your claw (she will not mind)".into(),
        Act::Seize if s.place == Some(Where::Altar) => "Take her anyway (both she and her village will hate you)".into(),
        Act::Seize => "Seize her in your claw (trust falls, fear grows)".into(),
        Act::Snap => "Snap her up".into(),
        Act::ToClaw => "Take her into your claw, where she is safe".into(),
        Act::SetDown => "Set her down gently".into(),
        Act::Settle => "Set her down: here she shall live".into(),
        Act::Free if s.home && s.place != Some(Where::Altar) => "Let her go home, for nothing".into(),
        Act::Free => match s.place {
            Some(Where::Altar) => "Nudge her back: turn the offer down for now".into(),
            Some(Where::Lair) => "Point your head toward the cave entrance".into(),
            _ => "Look toward her home and step aside".into(),
        },
        Act::Ransom => "Hold her back, and bargain with her village".into(),
        Act::More => "Bare your teeth: more! (they may break off)".into(),
        Act::Take(gold) => format!("Take {gold} gold (ends the friendship)"),
        Act::Truce => "Instead: they lay down their arms for good".into(),
        Act::Tell => "Instead: they tell where a chest is buried".into(),
        Act::Harsh => "Be harsh...".into(),
        Act::Back => "Draw back".into(),
        Act::Demand if s.afraid => "Make her serve you out of fear".into(),
        Act::Demand => format!("Make her serve you (needs fear {OBEYS:.0})"),
        Act::Secret if s.trusted => "Ask her for a secret".into(),
        Act::Secret => format!("Press a secret out of her (needs fear {CONFESSES:.0})"),
        Act::Refuse => "Shake your head: no to what she wants".into(),
        Act::Armour => lair::step(lair.armour).map_or("Your scales are plated: nothing to add".into(), |g| format!("Have your scales plated: harm -10 % ({g} gold)")),
        Act::Kindle => lair::step(lair.heat).map_or("Your fire is as hot as it gets".into(), |g| format!("Swallow fire salts: fire +15 % ({g} gold)")),
        Act::Feast => format!("Give a feast for all who live here ({} gold)", lair::FEAST),
        Act::Nuzzle => format!("Gently nuzzle her{}", p.map(|p| hint(p, a)).unwrap_or_default()),
        Act::Growl => format!("Let out a deep growl{}", p.map(|p| hint(p, a)).unwrap_or_default()),
        Act::Listen => format!("Tilt your head and listen{}", p.map(|p| hint(p, a)).unwrap_or_default()),
        Act::Present => format!("Push {PRESENT} gold toward her{}", p.map(|p| hint(p, a)).unwrap_or_default()),
        Act::Furnish => format!("Trade {} gold for {}", lair.price().unwrap_or(0), lair.next_piece()),
        Act::Sleep => "Curl up on your gold and sleep".into(),
        Act::Other => "Turn to somebody else".into(),
        Act::Heart => "She has something on her mind: bend down to her".into(),
        Act::Reply(_) | Act::To(_) | Act::Town(_) | Act::Road(_) => String::new(),
        Act::Close => "Look away".into(),
    }
}

#[derive(Resource, Default)]
pub struct Talk {
    pub open: bool,
    /// with whom; nobody: the lair itself
    pub site: Option<usize>,
    /// what `bonds` is to do
    pub acts: Vec<(Act, usize)>,
    turn: usize,
    /// the list of who is here is open
    pub choosing: bool,
    /// what the herald or the traveller says, and who it is
    words: String,
    to: Option<Extra>,
    /// the harsher answers are shown; the bargaining over her
    harsh: bool,
    deal: Option<Deal>,
    /// what she has asked, while the dragon has not answered
    heart: Option<Heart>,
    /// what the last gesture did: trust and fear
    felt: Option<(f32, f32)>,
    shown: Vec<Act>,
    /// the mouse turned the camera before the talk
    grabbed: bool,
    dice: u32,
    /// whom it has already opened for
    greeted: Option<usize>,
}

impl Talk {
    /// She has asked something, and waits for the answer.
    pub fn hears(&self, site: usize) -> bool {
        self.open && self.site == Some(site) && self.heart.is_some()
    }
}

#[derive(Component)]
pub struct Panel;
#[derive(Component)]
pub struct Title;
#[derive(Component)]
pub struct Words;
#[derive(Component)]
pub struct Answer(usize);

pub fn setup(mut commands: Commands) {
    let text = |size: f32, colour: Color| (Text::new(""), TextFont { font_size: size.into(), ..default() }, TextColor(colour), TextShadow { offset: Vec2::splat(1.5), color: Color::BLACK }, TextLayout::justify(Justify::Center));
    commands.spawn(Node { position_type: PositionType::Absolute, bottom: Val::Percent(3.0), width: Val::Percent(100.0), justify_content: JustifyContent::Center, ..default() }).with_children(|c| {
        c.spawn((Panel, Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, max_width: px(1180), padding: UiRect::axes(px(22), px(10)), row_gap: px(3), ..default() }, BackgroundColor(Color::NONE))).with_children(|c| {
            c.spawn((Title, text(17.0, Color::srgb(0.80, 0.86, 0.95))));
            c.spawn((Words, text(23.0, Color::srgb(1.0, 0.94, 0.74))));
            // two columns, so that the dragon stays in view
            c.spawn(Node { flex_wrap: FlexWrap::Wrap, width: px(1120), ..default() }).with_children(|c| {
            for i in 0..MOST {
                c.spawn((Answer(i), RelativeCursorPosition::default(), Node { display: Display::None, width: px(560), padding: UiRect::axes(px(12), px(2)), ..default() }, BackgroundColor(Color::NONE))).with_children(|c| {
                    c.spawn(text(17.0, Color::WHITE));
                });
            }
            });
        });
    });
}

/// What she would ask now. Small talk is for the ground: up in the air the dragon has no claw free for it.
fn on_her_mind(p: &Person, still: bool) -> Option<Heart> {
    if still { p.heart() } else { p.deep().copied() }
}
/// What is near to talk to, and how things stand.
fn scene(f: &Flight, bonds: &Bonds, tally: &Tally, lair: &Lair, talk: &Talk, bands: &Travellers) -> (Option<usize>, Scene) {
    let still = crate::bonds::still(f);
    let in_lair = lair::near(f.pos.x, f.pos.z, lair::GROUNDS);
    let extra = if !still {
        None
    } else if in_lair {
        Some(Extra::Lair)
    } else {
        bands.near(f.pos).map(Extra::Road).or(crate::parley::place(f.pos.xz()).filter(|i| bonds.holds_fire(*i)).map(Extra::Town))
    };
    // it comes after the women
    let n = bonds.near.len() + extra.is_some() as usize;
    let who = bonds.near.get(if n > 0 { talk.turn % n } else { 0 });
    let site = who.map(|w| w.0);
    let laden = bonds.with().is_some_and(|w| Some(w) != site);
    let her = site.map(|s| bonds.her(s));
    (site, Scene { place: who.map(|w| w.1), still, home: site.is_some_and(|s| crate::bonds::at_home(f, s)), lair: in_lair, laden, declined: site.is_some_and(|s| bonds.her(s).declined > 0.0), closed: her.is_some_and(|p| p.closed()), afraid: her.is_some_and(|p| p.fear >= OBEYS),
        secret: her.is_some_and(|p| !p.secret),
        trusted: her.is_some_and(|p| p.trust >= CONFIDES),
        wishes: her.is_some_and(|p| p.clone().refuse()),
        friend: her.is_some_and(|p| p.friend() || p.cowed),
        unwilling: her.is_some_and(|p| !p.steps_in()),
        asks: her.is_some_and(|p| on_her_mind(p, still).is_some()),
        at_war: site.is_some_and(|s| !bonds.peaceful(s)),
        court: bonds.residents().next().is_some(),
        gold: tally.gold, price: lair.price().filter(|p| *p <= tally.gold), others: n > 1, extra })
}

/// Opens and closes the talk, and does what the dragon chooses.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn converse(
    wish: Res<Wish>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut life: ResMut<Life>,
    mut talk: ResMut<Talk>,
    mut bonds: ResMut<Bonds>,
    (mut lair, mut raids, mut bands): (ResMut<Lair>, ResMut<Raids>, ResMut<Travellers>),
    mut hoards: ResMut<Hoards>,
    mut speech: ResMut<Speech>,
    mut tally: ResMut<Tally>,
    mut dragon: Query<&mut Flight, With<Dragon>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    under_mouse: Query<(&Answer, &RelativeCursorPosition)>,
    mut cursor: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    let Ok(mut f) = dragon.single_mut() else { return };
    let c = wish.controls;
    let was = talk.open;
    let before = (talk.open, talk.choosing, talk.site);
    let (site, mut s) = scene(&f, &bonds, &tally, &lair, &talk, &bands);
    // a place lets a dragon be that sits still before it
    bonds.parley = crate::parley::truce(&bonds, f.pos.xz(), s.still && !life.dead());
    let anybody = !bonds.near.is_empty() || s.extra.is_some();
    if talk.open && !talk.choosing && site != talk.site {
        // the one talked to is gone, or another has come nearer: stay with her if she is still there
        match bonds.near.iter().position(|n| Some(n.0) == talk.site) {
            Some(i) => talk.turn = i,
            None => (talk.open, talk.turn) = (false, 0),
        }
    }
    // another place, or other people on the road: that is another talk
    if talk.open && !talk.choosing && talk.site.is_none() && s.extra != talk.to {
        talk.open = false;
    }
    talk.to = s.extra;
    let altar = s.place == Some(Where::Altar) && s.still;
    if life.dead() || !anybody || keys.is_some_and(|k| k.just_pressed(KeyCode::Escape)) {
        talk.open = false;
    } else if c.talk {
        talk.open = !talk.open;
        talk.felt = None;
        // several here: first the list of them
        talk.choosing = talk.open && s.others;
        if talk.choosing {
            speech.text.clear();
        } else if talk.open
            && let Some(i) = site
        {
            speech.say(i, if altar { Event::Offered } else { Event::Greeting }, bonds.her(i));
        }
    } else if altar && talk.greeted != site && !s.laden {
        (talk.open, talk.choosing, talk.felt) = (true, false, None);
        if let Some(i) = site {
            speech.say(i, Event::Offered, bonds.her(i));
        }
        talk.greeted = site;
    }
    if !anybody {
        (talk.greeted, talk.turn) = (None, 0);
    }
    // everybody but one has gone while the list was open
    talk.choosing &= talk.open && s.others;
    // a bargain needs her here, and the dragon before the village
    if !talk.open || talk.choosing || talk.site != site || !(s.still && s.home) {
        talk.deal = None;
    }
    talk.harsh &= talk.open && !talk.choosing;
    if !talk.open || talk.choosing || talk.site != site {
        talk.heart = None;
    }
    if let Some(i) = talk.site.filter(|_| talk.open) {
        bonds.her_mut(i).met = true;
    }
    if talk.open {
        talk.site = scene(&f, &bonds, &tally, &lair, &talk, &bands).0.filter(|_| !talk.choosing);
        (_, s) = scene(&f, &bonds, &tally, &lair, &talk, &bands);
        talk.shown = choices(&talk, &bonds, &s, &bands);
        // only while the answers were already there to be read
        let clicked = was && mouse.is_some_and(|m| m.just_pressed(MouseButton::Left));
        let by_mouse = under_mouse.iter().find(|p| clicked && p.1.cursor_over()).map(|p| p.0.0);
        if let Some(act) = c.choose.map(|n| n as usize - 1).or(by_mouse).and_then(|i| talk.shown.get(i).copied()) {
            answer(act, &mut talk, &mut bonds, (&mut lair, &mut hoards, &mut raids, &mut bands), &mut speech, &mut tally, &mut life, &mut f);
        }
    }
    // a herald or a traveller speaks first
    if talk.open && !talk.choosing && talk.site.is_none() && before != (true, false, None) {
        talk.words = match s.extra {
            Some(Extra::Town(i)) => crate::parley::greeting(&bonds, i),
            Some(Extra::Road(i)) => bands.bands[i].says(&bonds),
            _ => String::new(),
        };
    }
    // the mouse points at the answers while the talk is open
    if was != talk.open
        && let Ok(mut c) = cursor.single_mut()
    {
        if talk.open {
            talk.grabbed = c.grab_mode != CursorGrabMode::None;
            (c.grab_mode, c.visible) = (CursorGrabMode::None, true);
        } else if talk.grabbed {
            (c.grab_mode, c.visible) = (CursorGrabMode::Locked, false);
        }
    }
}

/// The gestures that only move her, in the order of `Person::tried`.
const GESTURES: [Act; 4] = [Act::Nuzzle, Act::Growl, Act::Listen, Act::Present];
/// What a gesture does to her: as she is made (`riders::reactions`), less each time until the dragon has granted her a
/// wish, and a kindness repeated at once nothing. One who can read the dragon is not frightened by its growl.
fn touch(p: &mut Person, act: Act) {
    let Some(n) = GESTURES.iter().position(|g| *g == act) else { return };
    let (trust, fear) = if act == Act::Present { (4.0 + 10.0 * p.traits.greed, -5.0) } else { reactions(p.kind)[n] };
    let fresh = if p.sated > 0.0 && act != Act::Present { 0.0 } else { REPEATED.powi(p.tried[n] as i32) };
    let fear = if fear > 0.0 { fear * (1.0 - 0.8 * p.knows) } else { fear * fresh };
    if act == Act::Growl {
        p.disturbed();
    }
    p.feel(if trust > 0.0 { trust * fresh } else { trust }, fear);
    p.learn(0.05);
    p.known[n] = true;
    p.tried[n] = p.tried[n].saturating_add(1);
    if act != Act::Present {
        p.sated = SATED;
    }
}
/// What the player knows of a gesture's effect on her: nothing until it was tried once.
fn hint(p: &Person, act: Act) -> String {
    let Some(n) = GESTURES.iter().position(|g| *g == act) else { return String::new() };
    if !p.known[n] {
        return "  (?)".into();
    }
    let mut then = p.clone();
    touch(&mut then, act);
    format!("  ({})", felt(then.trust - p.trust, then.fear - p.fear))
}
fn felt(trust: f32, fear: f32) -> String {
    let part = |what: &str, v: f32| (v.abs() >= 0.5).then(|| format!("{what} {v:+.0}"));
    let parts: Vec<String> = [part("trust", trust), part("fear", fear)].into_iter().flatten().collect();
    if parts.is_empty() { "no effect".into() } else { parts.join(", ") }
}

#[allow(clippy::too_many_arguments)]
fn answer(act: Act, talk: &mut Talk, bonds: &mut Bonds, (lair, hoards, raids, bands): (&mut Lair, &mut Hoards, &mut Raids, &mut Travellers), speech: &mut Speech, tally: &mut Tally, life: &mut Life, f: &mut Flight) {
    talk.felt = None;
    match act {
        Act::Close => talk.open = false,
        Act::Town(ask) => {
            if let Some(Extra::Town(i)) = scene(f, bonds, tally, lair, talk, bands).1.extra {
                talk.words = crate::parley::answer(ask, i, bonds, tally, raids, hoards);
                talk.open = !talk.words.is_empty();
            }
        }
        Act::Road(nth) => {
            if let Some(Extra::Road(i)) = scene(f, bonds, tally, lair, talk, bands).1.extra {
                talk.words = bands.answer(i, nth, bonds, tally, hoards, f.pos);
            }
        }
        Act::Other => {
            (talk.choosing, talk.site) = (true, None);
            speech.text.clear();
        }
        Act::To(n) => {
            (talk.turn, talk.choosing) = (n, false);
            talk.site = scene(f, bonds, tally, lair, talk, bands).0;
            speech.text.clear();
            if let Some(i) = talk.site {
                speech.say(i, Event::Greeting, bonds.her(i));
            }
        }
        Act::Furnish => {
            if let Some(price) = lair.price().filter(|p| *p <= tally.gold) {
                tally.gold -= price;
                tally.tell(format!("The peddlers bring {} to your lair", lair.next_piece()));
                lair.furniture += 1;
                for i in bonds.residents().collect::<Vec<_>>() {
                    let p = bonds.her_mut(i);
                    p.feel(if p.kind == Kind::Spoiled { 10.0 } else { 4.0 }, -5.0);
                    speech.say(i, Event::Furnished, p);
                }
            }
        }
        Act::Armour | Act::Kindle => {
            let have = if act == Act::Armour { &mut lair.armour } else { &mut lair.heat };
            match lair::step(*have) {
                Some(price) if price <= tally.gold => {
                    tally.gold -= price;
                    *have += 1;
                    tally.tell(if act == Act::Armour { "Smiths rivet plates over your scales" } else { "The salts burn in your throat: your fire is hotter" });
                }
                Some(price) => tally.tell(format!("That takes {price} gold")),
                None => {}
            }
        }
        Act::Feast if tally.gold < lair::FEAST => tally.tell(format!("That takes {} gold", lair::FEAST)),
        Act::Feast => {
            tally.gold -= lair::FEAST;
            bonds.feast();
            tally.tell("They eat, they sing, and for once nobody quarrels");
        }
        Act::Harsh => talk.harsh = true,
        Act::Back => (talk.harsh, talk.deal, talk.heart) = (false, None, None),
        Act::Sleep => {
            life.heal(crate::combat::DRAGON_HP);
            (f.stamina, f.tired) = (STAMINA, false);
            for i in bonds.residents().collect::<Vec<_>>() {
                let p = bonds.her_mut(i);
                p.dwell(lair.comfort(), SLEEPS);
                speech.say(i, Event::Night, p);
            }
            tally.tell("You sleep, and wake whole and rested");
            talk.open = false;
        }
        _ => {
            let Some(i) = talk.site else { return };
            match act {
                Act::Heart => {
                    talk.heart = on_her_mind(bonds.her(i), crate::bonds::still(f));
                    return;
                }
                Act::Reply(n) => {
                    let Some(asked) = talk.heart.take() else { return };
                    let p = bonds.her_mut(i);
                    let before = (p.trust, p.fear);
                    if let Some(words) = p.replied(&asked, n) {
                        talk.felt = Some((p.trust - before.0, p.fear - before.1));
                        speech.put(i, &words);
                        if p.trust < before.0 && asked.chat.is_none() {
                            tally.tell(format!("{} turns away\nGive her time, she will ask again", who(i).name));
                        }
                    }
                    return;
                }
                Act::Ransom => {
                    // no two villages have the same in their chests
                    talk.dice = talk.dice.wrapping_add(tally.gold + 77 * i as u32 + bonds.worth(i) as u32) | 1;
                    let luck = (0..5).map(|_| rand(&mut talk.dice)).last().unwrap_or(0.0);
                    talk.deal = Some(Deal::open(bonds.worth(i), bonds.dread, luck));
                    return;
                }
                Act::More => {
                    if talk.deal.as_mut().is_some_and(|d| !d.more()) {
                        talk.deal = None;
                        bonds.outrage(i);
                        tally.tell(format!("{} has no more, and breaks off the talk\nit calls to arms", name(i)));
                    }
                    return;
                }
                Act::Tell if !hoards.tell(f.pos) => {
                    tally.tell("There is no buried gold left in this land");
                    return;
                }
                Act::Secret | Act::Demand | Act::Refuse => {
                    let p = bonds.her_mut(i);
                    let before = (p.trust, p.fear);
                    let event = match act {
                        Act::Refuse => {
                            p.refuse();
                            Event::Refused
                        }
                        Act::Demand if p.fear >= OBEYS => {
                            p.cowed = true;
                            p.feel(-5.0, 0.0);
                            Event::Obeys
                        }
                        // a friend gives it gladly
                        Act::Secret if p.trust >= CONFIDES || p.fear >= CONFESSES => {
                            if p.trust < CONFIDES {
                                p.feel(-8.0, 5.0);
                            }
                            p.secret = true;
                            tally.tell(if hoards.tell(f.pos) { "She knows of a buried chest: the sign leads you to it" } else { "All she knows of has been dug up" });
                            Event::Secret
                        }
                        _ => {
                            p.feel(-2.0, 4.0);
                            Event::Defies
                        }
                    };
                    talk.felt = Some((p.trust - before.0, p.fear - before.1));
                    speech.say(i, event, p);
                    return;
                }
                _ => {}
            }
            if act.carries() {
                // she says no: the talk goes on
                talk.open = act == Act::Shoulder && !bonds.her(i).willing() && (bonds.with() == Some(i) || !bonds.her(i).goes()) || act == Act::Palm && !bonds.her(i).steps_in();
                talk.acts.push((act, i));
                return;
            }
            let p = bonds.her_mut(i);
            let before = (p.trust, p.fear);
            match act {
                Act::Present if tally.gold < PRESENT => return,
                Act::Present => tally.gold -= PRESENT,
                _ => {}
            }
            let known = p.knows;
            touch(p, act);
            talk.felt = Some((p.trust - before.0, p.fear - before.1));
            match act {
                Act::Nuzzle => speech.say(i, Event::Nuzzle, p),
                Act::Growl => speech.say(i, if known < 0.5 { Event::Growl } else { Event::GrowlKnown }, p),
                Act::Present => speech.say(i, Event::Present, p),
                _ => {
                    let told = p.told;
                    let words = p.speaks_wish().unwrap_or_else(|| story(p));
                    if p.told && !told && p.quirk == Quirk::Hunter {
                        tally.tell("She shows you your weak spot: you guard it now");
                    }
                    speech.put(i, words);
                }
            }
        }
    }
}

/// The panel: who she is, what she says, what the dragon can do.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn show(
    talk: Res<Talk>,
    bonds: Res<Bonds>,
    (lair, bands): (Res<Lair>, Res<Travellers>),
    speech: Res<Speech>,
    tally: Res<Tally>,
    dragon: Query<&Flight, With<Dragon>>,
    mut panel: Query<&mut BackgroundColor, (With<Panel>, Without<Answer>)>,
    mut texts: ParamSet<(Query<&mut Text, With<Title>>, Query<&mut Text, With<Words>>, Query<&mut Text>)>,
    mut answers: Query<(&Answer, &RelativeCursorPosition, &mut Node, &mut BackgroundColor, &Children)>,
) {
    let Ok(f) = dragon.single() else { return };
    let (site, s) = scene(f, &bonds, &tally, &lair, &talk, &bands);
    let she = |i: usize| format!("{} of {}", who(i).name, name(i));
    let title = if talk.open && talk.choosing {
        format!("Whom do you turn to?   {} gold", tally.gold)
    } else if talk.open {
        match site {
            Some(i) => {
                let p = bonds.her(i);
                let known = if p.knows > 0.12 { format!("\n{}", p.traits_told()) } else { String::new() };
                let laden = if s.laden { format!("\nYou carry {} already, and only one at a time", bonds.with().map(|w| who(w).name).unwrap_or_default()) } else { String::new() };
                let wants = p.wants_told(i, f).map(|w| format!("\n{w}")).unwrap_or_default();
                let wants = format!("{}{wants}", p.to_calm().map(|w| format!("\n{w}")).unwrap_or_default());
                let felt = talk.felt.map(|(t, f)| format!("   ({})", felt(t, f))).unwrap_or_default();
                if let Some(d) = &talk.deal {
                    format!("Bargaining for {}\n{} offers {:.0} gold\n{}", who(i).name, name(i), d.offer, d.looks())
                } else {
                format!("{}, {}\n{}, {}   trust {:.0}{}   fear {:.0}{felt}{known}\nShe thinks: {}{wants}{laden}", she(i), p.about(), p.stands(), p.drawn(), p.trust, p.ahead(), p.fear, p.thinks())
                }
            }
            None => match s.extra {
                Some(Extra::Town(i)) => format!("The herald of {}\nit {} (regard {:+.0})   you have {} gold, dread {:.0}", name(i), bonds.words(i), bonds.regard(i), tally.gold, bonds.dread),
                Some(Extra::Road(i)) => format!("{} on the road   you have {} gold", capital(bands.bands[i].who()), tally.gold),
                _ => format!("Your lair   {} gold", tally.gold),
            },
        }
    } else if let Some(i) = speech.by.filter(|_| !speech.text.is_empty()) {
        who(i).name.into()
    } else {
        match (site, s.still) {
            (_, true) if s.others => "T: talk".into(),
            (Some(i), true) if s.asks => format!("T: talk to {}, who has something on her mind", who(i).name),
            (Some(i), true) => format!("T: talk to {}", who(i).name),
            (None, true) => match s.extra {
                Some(Extra::Lair) => "T: your lair".into(),
                Some(Extra::Town(i)) => format!("T: talk to {}", name(i)),
                Some(Extra::Road(i)) => format!("T: talk to {}", bands.bands[i].who()),
                // enemies: they come out when it is quiet for a while
                None => crate::parley::place(f.pos.xz()).map(|i| format!("Sit still without fire, and {} may send a herald", name(i))).unwrap_or_default(),
            },
            _ => String::new(),
        }
    };
    let set = |t: &mut Text, new: &str| {
        if t.0 != new {
            t.0 = new.into();
        }
    };
    if let Ok(mut t) = texts.p0().single_mut() {
        set(&mut t, &title);
    }
    if let Ok(mut t) = texts.p1().single_mut() {
        let quoted = format!("\"{}\"", talk.words);
        let asked = talk.heart.filter(|_| talk.open).map(|h| format!("\"{}\"", h.asks));
        set(&mut t, if let Some(asked) = &asked { asked } else if talk.open && !talk.choosing && matches!(s.extra, Some(Extra::Town(_) | Extra::Road(_))) && site.is_none() && !talk.words.is_empty() { &quoted } else { &speech.text });
    }
    if let Ok(mut b) = panel.single_mut() {
        b.set_if_neq(BackgroundColor(if talk.open { Color::srgba(0.05, 0.05, 0.09, 0.72) } else { Color::NONE }));
    }
    let shown = if talk.open { choices(&talk, &bonds, &s, &bands) } else { Vec::new() };
    let mut label_of = Vec::new();
    for (a, over, mut node, mut back, kids) in &mut answers {
        let act = shown.get(a.0);
        let display = if act.is_some() { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        back.set_if_neq(BackgroundColor(if !over.cursor_over() { Color::NONE } else { Color::srgba(0.95, 0.75, 0.30, 0.30) }));
        if let (Some(act), Some(k)) = (act, kids.first()) {
            label_of.push((*k, format!("{}.  {}", (a.0 + 1) % 10, match (act, s.extra) {
                (Act::Back, _) if talk.heart.is_some() => "(Leave it for another time)".into(),
                (Act::Reply(n), _) => talk.heart.map(|h| h.replies[*n].does.to_string()).unwrap_or_default(),
                (Act::To(n), _) => entry(&bonds, *n, s.extra, &bands),
                (Act::Town(a), Some(Extra::Town(i))) => crate::parley::label(*a, &bonds, i),
                (Act::Road(n), Some(Extra::Road(i))) => bands.bands[i].options(&bonds).get(*n).cloned().unwrap_or_default(),
                _ => label(*act, &s, site.map(|i| bonds.her(i)), &lair),
            })));
        }
    }
    let mut all = texts.p2();
    for (e, words) in label_of {
        if let Ok(mut t) = all.get_mut(e) {
            set(&mut t, &words);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOBODY: Scene = Scene { place: None, still: true, home: false, lair: false, laden: false, declined: false, closed: false, afraid: false, secret: false, trusted: false, wishes: false, friend: false, unwilling: false, asks: false, at_war: false, court: false, gold: 0, price: None, others: false, extra: None };

    #[test]
    fn what_can_be_answered_depends_on_where_she_is() {
        let has = |s: Scene, a: Act| options(&s).contains(&a);
        let altar = Scene { place: Some(Where::Altar), ..NOBODY };
        assert!(has(altar, Act::Shoulder) && has(altar, Act::Palm) && harsh(&altar).contains(&Act::Seize) && has(altar, Act::Free) && !has(altar, Act::Ransom));
        let no = Scene { unwilling: true, ..altar };
        assert!(has(no, Act::Seize) && has(no, Act::Palm) && !has(altar, Act::Seize), "she says no: it can take her all the same");
        let laden = Scene { laden: true, ..altar };
        assert!(!has(laden, Act::Shoulder) && !has(laden, Act::Palm) && !harsh(&laden).contains(&Act::Seize), "one at a time");
        let flying = Scene { place: Some(Where::Back), still: false, ..NOBODY };
        assert!(has(flying, Act::ToClaw) && !has(flying, Act::SetDown) && !has(flying, Act::Free) && !has(flying, Act::Settle), "never let go in the air");
        assert!(has(Scene { still: true, lair: true, ..flying }, Act::Settle) && !has(Scene { still: true, lair: true, ..flying }, Act::SetDown));
        assert!(has(Scene { still: true, home: true, ..flying }, Act::Ransom));
        assert!(has(Scene { lair: true, ..NOBODY }, Act::Sleep) && !has(NOBODY, Act::Sleep));
        assert!(!has(Scene { lair: true, ..NOBODY }, Act::Furnish) && has(Scene { lair: true, price: Some(60), ..NOBODY }, Act::Furnish));
    }

    #[test]
    fn all_answers_fit_on_the_screen() {
        for place in [None, Some(Where::Altar), Some(Where::Ground), Some(Where::Lair), Some(Where::Back), Some(Where::Claw)] {
            for bits in 0..32 {
                let s = Scene { place, still: bits & 1 > 0, home: bits & 2 > 0, lair: bits & 4 > 0, laden: bits & 8 > 0, declined: false, closed: false, afraid: true, secret: true, trusted: true, wishes: true, friend: false, unwilling: bits & 2 > 0, asks: bits & 1 > 0, at_war: true, court: true, gold: 900, price: Some(60), others: bits & 16 > 0, extra: None };
                // her home is never at the lair
                if s.home && s.lair {
                    continue;
                }
                assert!(harsh(&s).len() <= MOST);
                assert!(options(&s).len() <= MOST, "{s:?}: {}", options(&s).len());
            }
        }
    }

    /// Six women in the lair: first whom, then what.
    #[test]
    fn in_the_lair_one_first_chooses_whom_to_talk_to() {
        let mut w = World::new();
        let mut b = Bonds::default();
        let six: Vec<usize> = (0..crate::villages::sites().len()).filter(|i| crate::villages::offers(*i)).collect();
        for i in &six {
            b.her_mut(*i).at_lair = true;
            b.near.push((*i, Where::Lair));
        }
        w.insert_resource(b);
        w.init_resource::<Life>();
        w.init_resource::<Talk>();
        w.init_resource::<Lair>();
        w.init_resource::<Speech>();
        w.init_resource::<Tally>();
        w.insert_resource(Hoards { left: [true; 10], told: None });
        w.insert_resource(Raids::quiet());
        w.init_resource::<Travellers>();
        w.insert_resource(Wish { dt: 0.05, ..default() });
        w.spawn((Dragon, lair::before(3.0, true)));
        let run = w.register_system(converse);
        let press = |w: &mut World, talk: bool, choose: Option<u8>| {
            let c = &mut w.resource_mut::<Wish>().controls;
            (c.talk, c.choose) = (talk, choose);
            w.run_system(run).unwrap();
            let t = w.resource::<Talk>();
            (t.open, t.choosing, t.site)
        };
        assert_eq!(press(&mut w, true, None), (true, true, None), "the list");
        assert_eq!(press(&mut w, false, Some(4)), (true, false, Some(six[3])));
        assert_eq!(press(&mut w, false, None), (true, false, Some(six[3])), "she stays the one");
        assert!(!w.resource::<Speech>().text.is_empty(), "she greets");
        // back to the list, and to the lair itself
        let other = w.resource::<Talk>().shown.iter().position(|a| *a == Act::Other).unwrap() as u8 + 1;
        assert_eq!(press(&mut w, false, Some(other)), (true, true, None));
        assert_eq!(press(&mut w, false, Some(7)), (true, false, None));
        press(&mut w, false, None);
        assert!(w.resource::<Talk>().shown.contains(&Act::Sleep));
        assert_eq!(press(&mut w, true, None).0, false);
        assert!(list(six.len() + 1, true).len() <= MOST);
    }

    #[test]
    fn a_village_can_be_pressed_until_it_has_no_more() {
        let push = |dread: f32| {
            let mut d = Deal::open(400.0, dread, 0.0);
            let mut best = d.offer;
            while d.more() {
                best = d.offer;
            }
            best
        };
        assert!(Deal::open(400.0, 0.0, 0.0).offer < 300.0 && push(0.0) >= 350.0);
        assert!(push(100.0) > 1.4 * push(0.0), "a dreaded dragon gets more");
        // the elder's face is a hint, not a promise
        let looks = |offer: f32| Deal { offer, most: 500.0 }.looks();
        assert!(looks(250.0) != looks(395.0) && looks(395.0) == looks(410.0) && looks(490.0) != looks(410.0));
    }

    fn woman(kind: Kind) -> Person {
        let mut p = Person::roll(1).remove(0);
        (p.kind, p.trust, p.fear) = (kind, 40.0, 30.0);
        // her story is told: nothing holds her trust back
        (p.tale, p.hearts) = (5, crate::hearts::TALKS);
        p
    }
    fn moved(p: &mut Person, act: Act) -> (f32, f32) {
        let was = (p.trust, p.fear);
        touch(p, act);
        (p.trust - was.0, p.fear - was.1)
    }

    #[test]
    fn no_gesture_is_right_for_every_woman() {
        let one = |k, a| moved(&mut woman(k), a);
        assert!(one(Kind::Warrior, Act::Growl).0 > 3.0 && one(Kind::Warrior, Act::Nuzzle).0 < 0.0, "she respects strength");
        assert!(one(Kind::Frightened, Act::Growl).1 > 10.0 && one(Kind::Frightened, Act::Nuzzle).1 < -10.0);
        assert!(one(Kind::Scholar, Act::Listen).0 > one(Kind::Scholar, Act::Nuzzle).0);
    }

    #[test]
    fn gestures_wear_out_and_she_learns_to_read_them() {
        let mut p = woman(Kind::Frightened);
        let first = moved(&mut p, Act::Nuzzle);
        assert_eq!(moved(&mut p, Act::Nuzzle), (0.0, 0.0), "at once again: nothing");
        p.sated = 0.0;
        assert!(moved(&mut p, Act::Nuzzle).0 < first.0);
        let (mut stranger, mut friend) = (woman(Kind::Kindhearted), woman(Kind::Kindhearted));
        friend.knows = 0.9;
        assert!(moved(&mut stranger, Act::Growl).1 > 2.0 * moved(&mut friend, Act::Growl).1);
    }

    #[test]
    fn the_effect_is_shown_once_it_has_been_tried() {
        let mut p = woman(Kind::Kindhearted);
        assert!(hint(&p, Act::Growl).contains('?'));
        touch(&mut p, Act::Growl);
        let shown = hint(&p, Act::Growl);
        let (trust, fear) = moved(&mut p, Act::Growl);
        assert_eq!(shown, format!("  ({})", felt(trust, fear)), "what it says is what happens");
        assert!(shown.contains("fear +"));
    }
}
