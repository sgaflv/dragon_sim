//! The princesses. The villages believe the old songs, that dragons want princesses, and offer one; what becomes of it is
//! the player's doing. Who a woman is differs from game to game (`Person::roll`): one of ten natures, with a gift; one of
//! twelve quirks; and traits of her own, which say how quickly she trusts and what frightens her. Trust and fear are two
//! things (0..100 each). The dragon does not speak: she reads its gestures, better the longer she knows it (`knows`).
//! Those who live in the lair hold its court; the unhappy run away.
//! Here: who they are, what they say, what moves them, what their gifts do. How they are carried: `bonds`. What the dragon
//! can answer: `talk`. Where they live: `lair`.

use std::sync::OnceLock;

use bevy::prelude::*;

use crate::animate::{Bitten, Wish, rand};
use crate::bonds::{Bonds, HAVEN, Stance};
use crate::combat::{Life, MissileLook, Tally, above_ground};
use crate::duel::Duel;
use crate::flight::{Dragon, Flight, FlySet};
use crate::hearts::{self, Heart, TALKS as HEART_TALKS, Task};
use crate::lair::{self, Lair};
use crate::raids::bearing;
use crate::talks::{self, Cry, State};
use crate::terrain;
use crate::villages::{name, offers, sites};
use crate::voices;

/// She is the offering of her village and goes along when asked, however afraid she is. Only one carried off by force wants
/// amends first, and so does one whose village the dragon has harmed by this much of its regard: until that is forgotten (so
/// much a minute), her village saved, or her trust this high.
const GRUDGE: f32 = 30.0;
const GRUDGE_FADES: f32 = 4.0;
pub const GOES: f32 = 35.0;
/// From this trust on she is a friend and her gift works, unless she is this afraid; from STAYS on she stays by choice,
/// whatever happens.
pub const RIDES: f32 = 40.0;
pub const TOO_AFRAID: f32 = 65.0;
/// From this fear on she wants to be calmed before anything else, and small talk is about that.
pub const UNEASY: f32 = 45.0;
/// She runs from the dragon if she is more afraid than this, and so much more for full courage; a little more or less by
/// chance. Then her nerve lasts so long (s) at the least and at the most fear; being asked aboard costs this share of it.
const BOLTS: (f32, f32) = (42.0, 30.0);
const FLIGHTY: f32 = 8.0;
const NERVE: (f32, f32) = (40.0, 14.0);
const ASKED_ABOARD: f32 = 0.35;
/// Caught or come back, she does not try it again for so long (s).
const RESIGNED: f32 = 150.0;
/// Snapped up on the run: her trust and fear. She was offered to the dragon: it is no abduction.
const SNAPPED: (f32, f32) = (-2.0, 5.0);
/// From this cruelty and this dread on they speak of it.
const NOTORIOUS: (f32, f32) = (25.0, 40.0);
/// Between two small talks (s).
const SMALL_TALK: f32 = 25.0;
pub const STAYS: f32 = 85.0;
/// Trust and fear from which on she is in awe.
const AWED: (f32, f32) = (62.0, 50.0);
/// Kindness and time alone win trust only up to here; each thing she asked for that was done, and each talk from the
/// heart, lets it grow so much further.
const SMALL_THINGS: f32 = 35.0;
const EACH_TASK: f32 = 10.0;
const EACH_TALK: f32 = 4.0 / 3.0;
/// Her talks from the heart: the trust each takes, and the rest after one that went well or badly (s).
const HEARTS: [f32; HEART_TALKS] = [5.0, 14.0, 22.0, 30.0, 42.0, 50.0, 57.0, 64.0, 76.0];
/// The trust at which she is wary, at ease, a friend, devoted; fallen this far below one of them, she has gone back a step.
const STEPS: [f32; 4] = [10.0, RIDES, 62.0, STAYS];
const GOES_BACK: f32 = 4.0;
const BROODS: (f32, f32) = (60.0, 240.0);
/// One who was carried off: the trust each step of the way back brings her to at least, and the fear it takes from her.
const WAY_BACK: [f32; 5] = [8.0, 14.0, 22.0, 32.0, 45.0];
/// One who was carried off once never trusts as quickly again (share).
const SCARRED: f32 = 0.7;
const WAY_CALMS: f32 = 15.0;
/// From this step on she would not run, nor be freed by knights.
pub const WAITS_TO_SEE: usize = 4;
/// Fear it takes to make her serve, and to press a secret out of her; below the last she obeys no longer. A friend tells
/// it from this trust on.
pub const OBEYS: f32 = 55.0;
pub const CONFESSES: f32 = 45.0;
const DEFIES: f32 = 40.0;
pub const CONFIDES: f32 = 62.0;
/// Her gift when she serves out of fear (share of her fear); and how restless she is then beside one who does not.
const SERVES: f32 = 0.6;
/// (so is one who has given her word to go with it)
const COWED_STAYS: f32 = 0.5;
/// Trust a minute: won by the greatest dread, lost by the greatest cruelty; cruelty forgotten below the third, and too
/// much for those who came for the thrill from the fourth on.
const DRAWN: f32 = 2.5;
const REPELLED: f32 = 5.0;
const FORGIVEN: f32 = 12.0;
const TOO_FAR: f32 = 40.0;
/// From this dread on, places that fear the dragon pay when it roars; the share of what the cruel one gets out of them.
const DREADED: f32 = 50.0;
const DREAD_PAYS: f32 = 0.7;
/// What bought armour and bought heat add, for each step.
const PLATES: f32 = 0.10;
const HOTTER: f32 = 0.15;
/// One who fears heights needs this much trust for the back.
const HEIGHTS_RIDES: f32 = 70.0;
/// A minute of calm flight: trust as she likes to be carried, and as she does not; fear that fades (in the lair too).
const CALM: f32 = 2.0;
const CALM_WRONG: f32 = 0.5;
const FADES: f32 = 5.0;
/// A minute in the lair: trust in a bare cave and in a fully furnished one.
const LAIR_LIFE: (f32, f32) = (-0.4, 1.4);
/// Every point of the dragon's health lost while she sits in the open: fear.
const HURT: f32 = 0.10;
/// A place saved: trust for the one with the dragon; for the woman from there; and for her if they have not met, who only
/// heard of it (once: trust and fear).
const SAVED: f32 = 5.0;
const SAVED_HOME: f32 = 12.0;
const HEARSAY: (f32, f32) = (4.0, 10.0);
/// Nobody trusts a dragon more than this before she has met it.
const STRANGER: f32 = 28.0;
/// The gift of one who stays by choice is this much stronger. What a quirk gives is this share of a nature's gift.
const DEVOTED: f32 = 1.5;
const QUIRK_SHARE: f32 = 0.6;

/// At full strength: health healed a second; share of harm warded off; regard won a second from a hostile place within
/// TALKS_WITHIN m if nothing was harmed for TALKS_AFTER s; more tribute, stronger fire (shares).
const HEALS: f32 = 12.0;
const WARDS: f32 = 0.35;
const TALKS: f32 = 0.7;
const TALKS_WITHIN: f32 = 300.0;
const TALKS_AFTER: f32 = 20.0;
const TRIBUTE_MORE: f32 = 0.6;
const BURNS: f32 = 0.8;
/// The warrior shoots every so often (s) at an enemy within this distance (m), for this harm; an arrow flies this fast (m/s).
const SHOOTS_EVERY: f32 = 1.6;
const SHOOTS_WITHIN: f32 = 90.0;
const SHOOTS_HARM: f32 = 9.0;
const SHAFT_SPEED: f32 = 130.0;
/// The scholar learns something about dragons in so many seconds of company; at most so many lessons; each makes the fire
/// stronger (share) and heals (1/s).
const LESSON: f32 = 100.0;
pub const LESSONS: u32 = 6;
const LESSON_BURNS: f32 = 0.06;
const LESSON_HEALS: f32 = 1.0;
/// Around the cursed one something happens every so often (s).
const OMENS: f32 = 80.0;
/// The lookout warns of enemies within this distance (m), and again after so long (s).
const WARNS_WITHIN: f32 = 280.0;
const WARNS_AGAIN: f32 = 14.0;
/// A bound village puts by so much gold a minute, up to so much, for when the dragon comes near; so does one that is
/// afraid of the cruel one's dragon, and gives it when the dragon roars.
const TRIBUTE: f32 = 25.0;
const TRIBUTE_MOST: f32 = 150.0;
/// Two of the court who cannot stand each other: trust lost a minute.
const QUARREL: f32 = 1.0;
/// Restlessness of one who wants to leave the lair: 1 and she runs. A minute per point of fear over trust; the thief and
/// the hunter in disguise have plans of their own (1/min). The thief takes this share of the gold.
const RESTLESS: f32 = 0.004;
const SCHEMES: f32 = 0.25;
const STEALS: f32 = 0.4;
/// What a dragon hunter tells about the dragon's weak spots: it is hurt this much more.
const EXPOSED: f32 = 0.15;

/// Chests hidden in the land, the gold in them, how near the dragon must come (m), and how far they lie from any place.
const CHESTS: usize = 10;
const CHEST_GOLD: (f32, f32) = (80.0, 240.0);
const CHEST_REACH: f32 = 11.0;
const CHEST_AWAY: f32 = 260.0;
/// She speaks for so long (s), longer if it is much (letters read a second), and of her own accord about so often (s).
const SPEAKS: f32 = 5.5;
const READS: f32 = 15.0;
const CHATS: f32 = 22.0;

/// What a woman does for the dragon while she is with it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Power {
    Ransom,
    Treasure,
    Tribute,
    Fight,
    Breath,
    Dread,
    Peace,
    Lore,
    Omens,
    Healing,
    Ward,
    Lookout,
    Beasts,
    Build,
}
impl Power {
    /// It works from the lair too: she looks after it there.
    fn at_court(self) -> bool {
        matches!(self, Power::Tribute | Power::Lore | Power::Build | Power::Dread)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Frightened,
    Adventurous,
    Spoiled,
    Warrior,
    Sorceress,
    Cruel,
    Kindhearted,
    Merry,
    Gentle,
    Scholar,
    Deceptive,
    Cursed,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Quirk {
    Sleepy,
    Greedy,
    Acrophobic,
    Worshipper,
    Exiled,
    Musician,
    Architect,
    BeastTamer,
    Rebellious,
    Hunter,
    Fake,
    DragonBlooded,
}
/// All 0..1; `heights` is the fear of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Traits {
    pub courage: f32,
    pub loyalty: f32,
    pub greed: f32,
    pub wit: f32,
    pub compassion: f32,
    pub heights: f32,
    pub affinity: f32,
    pub magic: f32,
}
const TRAITS: [&str; 8] = ["courage", "loyalty", "greed", "wit", "compassion", "fear of heights", "love of dragons", "magic"];
impl Traits {
    fn of(v: [f32; 8]) -> Self {
        let [courage, loyalty, greed, wit, compassion, heights, affinity, magic] = v;
        Traits { courage, loyalty, greed, wit, compassion, heights, affinity, magic }
    }
    fn all(&self) -> [f32; 8] {
        [self.courage, self.loyalty, self.greed, self.wit, self.compassion, self.heights, self.affinity, self.magic]
    }
}

struct Nature {
    kind: Kind,
    word: &'static str,
    power: Power,
    gift: &'static str,
    /// trust and fear when they meet
    first: (f32, f32),
    traits: [f32; 8],
    offered: &'static str,
    /// on the wing, and in the lair
    chats: [&'static str; 3],
}
const NATURES: [Nature; 12] = [
    Nature { kind: Kind::Frightened, word: "frightened", power: Power::Ransom, gift: "her people would pay a rich ransom", first: (4.0, 68.0), traits: [0.15, 0.6, 0.3, 0.5, 0.6, 0.6, 0.3, 0.2], offered: "Please, mighty dragon... my village has given you everything it has.", chats: ["Is it... is it supposed to sway like this?", "I have not screamed for a whole minute. I am rather proud.", "I dreamt that you ate me. Then I woke up and you had not."] },
    Nature { kind: Kind::Adventurous, word: "adventurous", power: Power::Treasure, gift: "finds hidden places and treasure", first: (22.0, 20.0), traits: [0.9, 0.3, 0.4, 0.6, 0.5, 0.0, 0.8, 0.3], offered: "So, you're my dragon? Can we fly now?", chats: ["Higher! I want to touch the clouds!", "Look! There's a castle beyond those mountains!", "All this sky, and we are sitting in a cave?"] },
    Nature { kind: Kind::Spoiled, word: "spoiled", power: Power::Tribute, gift: "makes tribute worthy of a queen", first: (8.0, 30.0), traits: [0.6, 0.3, 0.8, 0.5, 0.2, 0.3, 0.4, 0.2], offered: "I sincerely hope your lair is suitable for royalty.", chats: ["You have a surprisingly comfortable shoulder. I shall want a cushion.", "The wind is ruining my hair. Do something about the wind.", "All this gold, and you haven't bought a single chair?"] },
    Nature { kind: Kind::Warrior, word: "warlike", power: Power::Fight, gift: "shoots at your enemies from your back", first: (6.0, 25.0), traits: [1.0, 0.7, 0.2, 0.5, 0.5, 0.1, 0.5, 0.1], offered: "I came willingly, and I came armed. Leave my people alone.", chats: ["Keep steady in the turn and I shall hit whatever follows us.", "Your left flank is open when you climb. I'll watch it.", "The entrance needs a guard. I'll take the first watch."] },
    Nature { kind: Kind::Sorceress, word: "gifted with magic", power: Power::Breath, gift: "feeds your fire with her magic", first: (15.0, 20.0), traits: [0.8, 0.2, 0.4, 0.9, 0.4, 0.2, 0.8, 1.0], offered: "They fear me more than they fear you. Let us both be better than they think.", chats: ["Your fire is older than any spell I know. Breathe again. Slowly.", "Can you feel it too? The air hums around you.", "This cave has a heartbeat. No... that is yours."] },
    Nature { kind: Kind::Cruel, word: "cruel", power: Power::Dread, gift: "makes those who fear you pay for it: roar near them", first: (14.0, 12.0), traits: [0.8, 0.1, 0.7, 0.6, 0.0, 0.2, 0.7, 0.4], offered: "At last. I had begun to think that nobody in this valley had any teeth.", chats: ["That village down there never paid its respects.", "Lower. I want to see their faces.", "They will come with gold or they will come with buckets."] },
    Nature { kind: Kind::Kindhearted, word: "kind-hearted", power: Power::Peace, gift: "speaks for you: places that fear you calm down", first: (14.0, 35.0), traits: [0.7, 0.9, 0.1, 0.6, 1.0, 0.3, 0.6, 0.2], offered: "I asked to be the one, so that no one else must go. Would you guard them, instead?", chats: ["Fly gently over the houses. Let them see me wave.", "Do you ever get lonely up here?", "You could be their guardian. I think you would like it."] },
    Nature { kind: Kind::Merry, word: "merry", power: Power::Healing, gift: "cooks, sings and laughs with you: you heal as she does", first: (15.0, 25.0), traits: [0.7, 0.7, 0.2, 0.6, 0.9, 0.1, 0.6, 0.1], offered: "An innkeeper's girl, at your service! I have fed worse than you. Louder, too.", chats: ["Is that the inn, down there? They water the ale. You did not hear it from me.", "Hold still, I am teaching the clouds a song.", "This cave has a fine echo. Listen: HA! It laughs back!"] },
    Nature { kind: Kind::Gentle, word: "gentle", power: Power::Beasts, gift: "all beasts trust her: griffons let you be", first: (10.0, 32.0), traits: [0.5, 0.8, 0.1, 0.5, 1.0, 0.2, 0.7, 0.2], offered: "They said that somebody has to go. I said that somebody ought to ask you how you are.", chats: ["The geese have made room for us. Did you see?", "Not so near the flock, dear. They are only just asleep.", "There are bats in the back of the cave. I have asked them to stay."] },
    Nature { kind: Kind::Scholar, word: "learned", power: Power::Lore, gift: "learns what dragons once knew, and teaches you", first: (13.0, 30.0), traits: [0.6, 0.4, 0.2, 1.0, 0.5, 0.4, 0.8, 0.4], offered: "Remarkable! The books have your wings entirely wrong. May I measure one?", chats: ["Nine beats, then a glide. Fascinating. Do that again?", "Is it true that you shed your scales? May I keep one?", "How many centuries have you lived here?"] },
    Nature { kind: Kind::Deceptive, word: "frightened", power: Power::Treasure, gift: "seems to know a lot about treasure", first: (12.0, 25.0), traits: [0.7, 0.1, 1.0, 0.9, 0.2, 0.2, 0.3, 0.3], offered: "Oh, poor helpless me. You do have a lair with a great deal of gold in it, I suppose?", chats: ["Down there, by the rocks. Somebody buried something. I have an eye for it.", "What a shame, if anyone were to learn where you sleep.", "So much gold. Do you ever count it? No? Good."] },
    Nature { kind: Kind::Cursed, word: "cursed", power: Power::Omens, gift: "strange things happen around her", first: (8.0, 45.0), traits: [0.5, 0.3, 0.2, 0.6, 0.6, 0.3, 0.5, 0.9], offered: "They hope that you break what holds me. Or that it breaks you.", chats: ["Did you see that light? No? Then it was only for me.", "The crows know my name. I wish they did not.", "At night the shadows here lean toward me. Yours keeps them off."] },
];
/// Two of the first are in every game; one of the second only in one game of so many.
const KIND_ONES: [Kind; 3] = [Kind::Kindhearted, Kind::Merry, Kind::Gentle];
const BAD_ONES: [Kind; 2] = [Kind::Cruel, Kind::Deceptive];
const BAD_IN: usize = 4;
struct Oddity {
    quirk: Quirk,
    word: &'static str,
    power: Option<Power>,
    /// what she says when she tells about herself
    tells: &'static str,
}
const ODDITIES: [Oddity; 12] = [
    Oddity { quirk: Quirk::Sleepy, word: "always sleepy", power: None, tells: "I could sleep anywhere. On you, for instance." },
    Oddity { quirk: Quirk::Greedy, word: "fond of gold", power: None, tells: "I like how it sounds, when it falls on more of it." },
    Oddity { quirk: Quirk::Acrophobic, word: "afraid of heights: likes your claw better", power: None, tells: "It is not you. It is the... down. Hold me in your claw and I am brave." },
    Oddity { quirk: Quirk::Worshipper, word: "worships dragons", power: None, tells: "My grandmother prayed to you. I kept her candles." },
    Oddity { quirk: Quirk::Exiled, word: "an exile: will not go back", power: None, tells: "They did not offer me. They got rid of me. I shall never go back." },
    Oddity { quirk: Quirk::Musician, word: "sings: you heal as she does", power: Some(Power::Healing), tells: "When I sing, you breathe more slowly. Had you noticed?" },
    Oddity { quirk: Quirk::Architect, word: "a builder: furnishes your lair", power: Some(Power::Build), tells: "Good stone, terrible layout. Give me a week and some timber." },
    Oddity { quirk: Quirk::BeastTamer, word: "a friend of beasts: griffons let you be", power: Some(Power::Beasts), tells: "Griffons are only cross because nobody asks how they are." },
    Oddity { quirk: Quirk::Rebellious, word: "a rebel against her own town", power: Some(Power::Lookout), tells: "My father sits in that town and sells the harvest. One day I shall tell him to his face what I think of it. You need only stand behind me, and look large." },
    Oddity { quirk: Quirk::Hunter, word: "was sent to hunt you", power: Some(Power::Ward), tells: "I was sent to find where you can be hurt. I found it. I'll tell you, and nobody else." },
    Oddity { quirk: Quirk::Fake, word: "no princess at all: a baker's daughter", power: None, tells: "I am no princess. They dressed up the baker's daughter. Are you... laughing?" },
    Oddity { quirk: Quirk::DragonBlooded, word: "of dragon blood", power: Some(Power::Breath), tells: "Feel my hand. It has been warm like that since I met you." },
];
impl Quirk {
    fn info(self) -> &'static Oddity {
        ODDITIES.iter().find(|o| o.quirk == self).unwrap()
    }
    /// Two of them keep it to themselves until they trust the dragon.
    fn hidden(self) -> bool {
        matches!(self, Quirk::Hunter | Quirk::Fake)
    }
}

/// The women themselves; their models are `assets/models/town/MODEL.glb`.
pub struct Woman {
    pub name: &'static str,
    pub model: &'static str,
    /// always of this nature
    nature: Option<Kind>,
}
pub const WOMEN: [Woman; 6] = [
    Woman { name: "Maren", model: "maren", nature: None },
    Woman { name: "Brenna", model: "brenna", nature: None },
    Woman { name: "Elin", model: "elin", nature: None },
    Woman { name: "Sunniva", model: "sunniva", nature: None },
    Woman { name: "Aldith", model: "aldith", nature: None },
    Woman { name: "Eleanor", model: "eleanor", nature: Some(Kind::Sorceress) },
];
/// The woman a village offers: one of her own for each.
pub fn who(site: usize) -> &'static Woman {
    &WOMEN[(0..site).filter(|i| offers(*i)).count() % WOMEN.len()]
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood {
    Terrified,
    Cautious,
    Comfortable,
    Friendly,
    Devoted,
}
impl Mood {
    pub fn word(self) -> &'static str {
        match self {
            Mood::Terrified => "terrified",
            Mood::Cautious => "cautious",
            Mood::Comfortable => "at ease",
            Mood::Friendly => "a friend",
            Mood::Devoted => "devoted",
        }
    }
}

/// One woman in this game.
#[derive(Clone, Debug)]
pub struct Person {
    pub kind: Kind,
    pub quirk: Quirk,
    pub traits: Traits,
    pub trust: f32,
    pub fear: f32,
    /// how well she reads the dragon's gestures (0..1)
    pub knows: f32,
    /// she has told about her quirk
    pub told: bool,
    /// she stays by choice
    pub stays: bool,
    /// lives in the lair
    pub at_lair: bool,
    /// was brought home once
    pub returned: bool,
    /// what she wants just now, whether she has said so, and how many wishes the dragon has granted
    pub want: Option<Want>,
    asked: bool,
    pub granted: usize,
    /// seconds until she wishes for something again; 1: she longs to see her home; the lair is good enough for her
    content: f32,
    homesick: f32,
    housed: bool,
    /// 1: she runs away
    restless: f32,
    /// seconds until a gesture or a present counts again
    pub sated: f32,
    /// how often the dragon nuzzled, growled, listened and gave gold since it last granted a wish; and whether it ever did
    pub tried: [u8; 4],
    pub known: [bool; 4],
    /// the dragon has sent her back from the altar: seconds until she can be asked again
    pub declined: f32,
    /// she serves the dragon because she is afraid of it, and only as long as she is
    pub cowed: bool,
    /// she has given away her secret
    pub secret: bool,
    /// she was shown the way out of the lair and stayed
    pub chose: bool,
    /// she and the dragon have stood before each other; before that she has only heard of it, good things perhaps
    pub met: bool,
    heard: bool,
    /// how many of her tasks are done (`hearts::tale`), and of her talks (`hearts::heart`); seconds until the next talk
    pub tale: usize,
    pub hearts: usize,
    brooding: f32,
    /// seconds she has had of what she wants, for wishes that take a while
    so_far: f32,
    /// carried off and held against her will; steps done on the way back from it (`hearts::CAPTIVE`), and whether she
    /// has asked why; she was carried off once, and has forgiven it
    pub taken: bool,
    pub way: usize,
    why: bool,
    /// the dragon has picked flowers for her
    flowers: bool,
    pub stolen: bool,
    pub forgave: bool,
    /// the step of trust she stands on, and the highest she has spoken of; how many of her thoughts she has told
    step: usize,
    best: usize,
    muse: usize,
    /// harm done to her village that she has not forgiven, in its regard
    grudge: f32,
    /// more (or less) inclined to run than others; how much of her nerve is gone (1: she runs; below 0: she has given it up)
    flighty: f32,
    nerve: f32,
    /// the dragon's name in the land: dread and cruelty
    pub name: (f32, f32),
    /// which of the tasks for each step of her story she has in this game; what makes her choose as she does
    plot: [usize; 4],
    seed: u32,
    /// which of the women of this game she is, so that no two of them begin with the same talks
    nth: u32,
    /// how often she has had each small talk (`talks`), how many in all, and seconds until the next
    said: Vec<u8>,
    chats: usize,
    chatted: f32,
    /// knights have come for her
    pub sought: bool,
}
/// Mixes two numbers into one that looks like chance.
fn mix(a: u32, b: u32) -> u32 {
    let x = (a ^ b.wrapping_mul(0x9E37_79B9)).wrapping_mul(0x85EB_CA6B);
    let x = (x ^ x >> 13).wrapping_mul(0xC2B2_AE35);
    x ^ x >> 16
}
/// The step of trust, 0 (terrified) to 4 (devoted).
fn step_of(trust: f32) -> usize {
    STEPS.iter().filter(|t| trust >= **t).count()
}
impl Person {
    fn new(kind: Kind, quirk: Quirk, dice: &mut u32) -> Person {
        let n = NATURES.iter().find(|n| n.kind == kind).unwrap();
        let mut t = n.traits.map(|v| (v + 0.15 * rand(dice)).clamp(0.0, 1.0));
        match quirk {
            Quirk::Acrophobic => t[5] = 1.0,
            Quirk::Greedy => t[2] = 1.0,
            Quirk::Worshipper | Quirk::DragonBlooded => t[6] = 1.0,
            Quirk::Exiled | Quirk::Rebellious => t[1] = 0.0,
            _ => {}
        }
        let (trust, fear) = ((n.first.0 + if quirk == Quirk::Worshipper { 8.0 } else { 0.0 }).min(STRANGER), n.first.1);
        Person { kind, quirk, traits: Traits::of(t), trust, fear, knows: 0.0, told: false, stays: false, at_lair: false, returned: false, want: None, asked: false, granted: 0, content: 0.0, homesick: 0.0, housed: false, restless: 0.0, sated: 0.0, tried: [0; 4], known: [false; 4], declined: 0.0, cowed: false, secret: false, chose: false, met: false, heard: false, tale: 0, hearts: 0, brooding: 0.0, so_far: 0.0, taken: false, way: 0, why: false, flowers: false, stolen: false, forgave: false, step: step_of(trust), best: step_of(trust), muse: 0, grudge: 0.0, flighty: FLIGHTY * rand(dice), nerve: 0.0, name: (0.0, 0.0), plot: std::array::from_fn(|_| ((rand(dice) + 1.0) * 1.5).min(2.0) as usize), seed: *dice, nth: 0, said: vec![0; talks::chats().len()], chats: 0, chatted: 0.0, sought: false }
    }
    /// The women of a game: no nature and no quirk twice.
    pub fn roll(seed: u32) -> Vec<Person> {
        let mut dice = seed.wrapping_mul(0x9E37_79B9) | 1;
        for _ in 0..4 {
            rand(&mut dice);
        }
        let fixed = |k: Kind| WOMEN.iter().any(|w| w.nature == Some(k));
        let mut quirks: Vec<Quirk> = ODDITIES.iter().map(|o| o.quirk).collect();
        let mut pick = |n: usize| (((rand(&mut dice) + 1.0) / 2.0 * n as f32) as usize).min(n - 1);
        // most of them are good company: two of the kindest are always there, one who is not to be trusted now and then
        let (mut kind_ones, mut bad) = (KIND_ONES.to_vec(), BAD_ONES.to_vec());
        let mut kinds: Vec<Kind> = (0..2).map(|_| kind_ones.remove(pick(kind_ones.len()))).collect();
        if pick(BAD_IN) == 0 {
            kinds.push(bad.remove(pick(bad.len())));
        }
        let mut others: Vec<Kind> = NATURES.iter().map(|n| n.kind).filter(|k| !fixed(*k) && !BAD_ONES.contains(k) && !kinds.contains(k)).collect();
        while kinds.len() < WOMEN.iter().filter(|w| w.nature.is_none()).count() {
            kinds.push(others.remove(pick(others.len())));
        }
        let drawn: Vec<(Kind, Quirk)> = WOMEN.iter().map(|w| (w.nature.unwrap_or_else(|| kinds.remove(pick(kinds.len()))), quirks.remove(pick(quirks.len())))).collect();
        drawn.into_iter().enumerate().map(|(i, (k, q))| Person { nth: i as u32, seed, ..Person::new(k, q, &mut dice) }).collect()
    }
    fn nature(&self) -> &'static Nature {
        NATURES.iter().find(|n| n.kind == self.kind).unwrap()
    }
    pub fn mood(&self) -> Mood {
        match self.trust {
            _ if self.fear >= TOO_AFRAID => Mood::Terrified,
            t if t < 10.0 => Mood::Terrified,
            t if t < RIDES => Mood::Cautious,
            t if t < 62.0 => Mood::Comfortable,
            t if t < STAYS => Mood::Friendly,
            _ => Mood::Devoted,
        }
    }
    /// She would climb onto the dragon's back.
    pub fn willing(&self) -> bool {
        self.cowed || self.goes() && (self.quirk != Quirk::Acrophobic || self.trust >= HEIGHTS_RIDES)
    }
    /// She goes along, on the back or at least in the claw: her village has offered her, and she knows what for.
    pub fn goes(&self) -> bool {
        self.cowed || !self.taken && !self.grieved()
    }
    /// The dragon has done her village harm that stands between them.
    pub fn grieved(&self) -> bool {
        self.grudge >= GRUDGE && self.trust < GOES && !self.stays
    }
    /// She was turned down and is not asked again yet; one who goes along by herself does not mind.
    pub fn closed(&self) -> bool {
        self.declined > 0.0 && !self.goes()
    }
    /// What keeps her off the back, or out of the claw, for the player to read.
    pub fn holds_back(&self, back: bool) -> Option<String> {
        if if back { self.willing() } else { self.steps_in() } {
            None
        } else if self.taken {
            Some("you carried her off: make amends first".into())
        } else if self.goes() {
            Some("afraid of heights: she takes your claw".into())
        } else {
            Some(format!("you harmed her village: save it, or give her {:.0} min", ((self.grudge - GRUDGE) / GRUDGE_FADES).max(1.0).ceil()))
        }
    }
    /// She would step into the open claw. One who was carried off does once the dragon has shown her that it can be still.
    pub fn steps_in(&self) -> bool {
        self.goes() || self.taken && self.way > 0
    }
    /// She is so afraid that she may run.
    pub fn skittish(&self) -> bool {
        self.excess() > 0.0 && !self.friend() && !self.stays && !self.cowed
    }
    fn excess(&self) -> f32 {
        self.fear - (BOLTS.0 + BOLTS.1 * self.traits.courage + self.flighty)
    }
    /// `dt` seconds before the dragon: true when her nerve breaks and she runs. Calmed, she gathers herself again.
    pub fn falters(&mut self, dt: f32) -> bool {
        if !self.skittish() {
            self.nerve = (self.nerve - dt / NERVE.0).max(self.nerve.min(0.0));
            return false;
        }
        let lasts = NERVE.0 + (NERVE.1 - NERVE.0) * (self.excess() / 30.0).min(1.0);
        self.nerve += dt / if self.nerve < 0.0 { RESIGNED } else { lasts };
        self.nerve >= 1.0
    }
    /// She is asked aboard: true if that is too much for her.
    pub fn balks(&mut self) -> bool {
        self.nerve += if self.skittish() && self.nerve >= 0.0 { ASKED_ABOARD } else { 0.0 };
        self.nerve >= 1.0
    }
    /// How near she is to running, for the screen: 0..1.
    pub fn trembles(&self) -> f32 {
        if self.skittish() { self.nerve.clamp(0.0, 1.0) } else { 0.0 }
    }
    /// She has run, and it is over: caught by the dragon, or she has thought better of it.
    pub fn resigned(&mut self, caught: bool) {
        self.nerve = -1.0;
        if caught {
            self.feel(SNAPPED.0, SNAPPED.1);
        }
    }
    /// For the screen, while she is afraid: how near she is to running, and what to do about it.
    pub fn to_calm(&self) -> Option<String> {
        if self.fear < UNEASY && !self.skittish() || self.friend() || self.cowed {
            return None;
        }
        let (good, bad) = talks::calms(self.kind);
        let now = match self.trembles() {
            t if t > 0.6 => "She is about to run! ",
            t if t > 0.0 => "She looks for a way out. ",
            _ => "",
        };
        Some(format!("{now}Calm her: {good}\nNot: {bad}"))
    }
    /// If knights came for her, would she go with them? Else she sends them home.
    pub fn wants_rescue(&self) -> bool {
        if self.quirk == Quirk::Exiled || self.stays || self.friend() {
            false
        } else if self.taken {
            self.way < WAITS_TO_SEE && (self.way < 2 || self.trust < self.fear + 10.0)
        } else {
            self.fear >= self.trust
        }
    }
    /// How she speaks: afraid, at ease, as a friend.
    fn manner(&self) -> usize {
        match self.mood() {
            _ if self.fear >= UNEASY && !self.friend() => 0,
            Mood::Terrified | Mood::Cautious if self.fear >= 30.0 || self.trust < 10.0 => 0,
            Mood::Friendly | Mood::Devoted => 2,
            _ => 1,
        }
    }
    /// Her trust has passed a step, up or down: what she says to it, and what there is to tell. Nothing while she is too
    /// afraid to notice, or a captive.
    pub fn turned(&mut self) -> Option<(&'static str, String)> {
        let now = step_of(self.trust);
        if !self.met || self.taken || self.cowed {
            self.step = now;
            return None;
        }
        if now > self.step && self.fear < TOO_AFRAID {
            let first = now > self.best;
            (self.step, self.best) = (now, now.max(self.best));
            let words = if first { voices::voice(self.kind).turns[now - 1] } else { voices::REGAINED[now - 1] };
            return Some((words, ["is no longer terrified of you", "is at ease with you now", "is your friend now", "is devoted to you"][now - 1].into()));
        }
        if now < self.step && self.trust < STEPS[self.step - 1] - GOES_BACK {
            self.step = now;
            return Some((voices::FELL[now], "trusts you less than before".into()));
        }
        None
    }
    /// What she thinks and does not say.
    pub fn thinks(&self) -> &'static str {
        match self.mood() {
            _ if self.taken => voices::CAPTIVE_THINKS[self.way.min(4)],
            _ if self.cowed => voices::COWED_THINKS,
            m => voices::voice(self.kind).thinks[m as usize],
        }
    }
    /// The next step of trust, for the screen.
    pub fn ahead(&self) -> String {
        STEPS.iter().position(|t| self.trust < *t).filter(|_| !self.taken).map(|i| format!(" ({} from {:.0})", ["calmer", "at ease", "a friend", "devoted"][i], STEPS[i])).unwrap_or_default()
    }
    /// How she stands to the dragon, for the screen.
    pub fn stands(&self) -> &'static str {
        match self.mood() {
            _ if self.cowed => "obeys out of fear",
            _ if self.taken => ["your captive, and hates you for it", "your captive, and watches you", "your captive, and keeps your flowers", "your captive, and wonders about you", "your captive, and could have run"][self.way.min(4)],
            _ if self.awed() => "in awe of you",
            // no trust, but no terror either
            Mood::Terrified if self.fear < 40.0 => "does not trust you",
            m => m.word(),
        }
    }
    /// She trusts the dragon and is afraid of it at the same time: nobody follows more blindly.
    pub fn awed(&self) -> bool {
        self.trust >= AWED.0 && self.fear >= AWED.1
    }
    /// A mighty, dreaded dragon draws her on.
    pub fn dark(&self) -> bool {
        self.kind != Kind::Kindhearted && (matches!(self.kind, Kind::Cruel | Kind::Sorceress) || matches!(self.quirk, Quirk::Greedy | Quirk::Worshipper | Quirk::DragonBlooded))
    }
    /// What she makes of the dragon's name in the land, `dt` minutes of it. Dread is might, and draws some of them;
    /// cruelty is harm to the harmless, and repels all but the cruel one by their compassion.
    pub fn judge(&mut self, dread: f32, cruelty: f32, dt: f32) {
        let (mut trust, mut fear) = (0.0, 0.0);
        let cruel = self.kind == Kind::Cruel;
        let thrilled = (self.dark() || self.kind == Kind::Adventurous) && cruelty < TOO_FAR;
        if cruel || thrilled {
            trust += DRAWN * ((dread - 25.0) / 75.0).max(0.0);
        }
        if !cruel && cruelty > FORGIVEN {
            trust -= REPELLED * cruelty / 100.0 * self.traits.compassion;
            fear += REPELLED * cruelty / 100.0 * (1.0 - self.traits.courage);
        }
        self.feel(trust * dt, fear * dt);
        self.cowed &= self.fear >= DEFIES;
    }
    /// How the dragon's name moves her, for the screen.
    pub fn drawn(&self) -> &'static str {
        if self.kind == Kind::Cruel {
            "drawn to a dreaded dragon"
        } else if self.dark() {
            "admires might, but not cruelty"
        } else if self.traits.compassion > 0.45 {
            "hates cruelty"
        } else {
            "does not care what others say of you"
        }
    }
    /// The dragon says no to her wish. True if there was one to refuse.
    pub fn refuse(&mut self) -> bool {
        let Some(want) = self.want.filter(|w| w.may_be_refused() && !self.taken) else { return false };
        let (trust, fear, quiet) = match self.kind {
            _ if self.quirk == Quirk::Rebellious => (4.0, 0.0, CONTENT),
            // she respects a firm no; the spoiled one sulks, but leaves the dragon in peace
            Kind::Warrior => (4.0, 0.0, CONTENT),
            Kind::Spoiled => (-5.0, 0.0, 6.0 * CONTENT),
            Kind::Kindhearted => (-8.0, 0.0, CONTENT),
            Kind::Cruel => (-6.0, 0.0, CONTENT),
            Kind::Frightened => (-2.0, 6.0, CONTENT),
            _ => (-3.0, 0.0, CONTENT),
        };
        self.feel(trust, fear);
        if want == Want::SeeHome {
            self.homesick = 0.5;
        }
        (self.granted, self.content, self.want, self.asked, self.so_far) = (self.granted + 1, quiet, None, false, 0.0);
        true
    }
    /// She does not mind the dragon taking her along, however it does.
    pub fn friend(&self) -> bool {
        self.fear < TOO_AFRAID && self.trust >= RIDES && !self.taken
    }
    pub fn likes_claw(&self) -> bool {
        self.traits.heights > 0.75
    }
    /// What she is like, as far as the dragon knows.
    pub fn about(&self) -> String {
        let quirk = if self.told { format!(", {}", self.quirk.info().word) } else { String::new() };
        format!("{}{quirk}; {}", self.nature().word, self.nature().gift)
    }
    /// The two traits that stand out.
    pub fn traits_told(&self) -> String {
        let mut t: Vec<(f32, &str)> = self.traits.all().into_iter().zip(TRAITS).collect();
        t.sort_by(|a, b| (b.0 - 0.5).abs().total_cmp(&(a.0 - 0.5).abs()));
        t[..2].iter().map(|(v, n)| format!("{} {n}", if *v >= 0.5 { "much" } else { "little" })).collect::<Vec<_>>().join(", ")
    }

    /// Trust and fear move as she is made: one who loves dragons trusts sooner, a brave one is not so easily afraid.
    /// This is for time and small kindnesses, which win her only up to a point (`bound`); for deeds: `win`.
    pub fn feel(&mut self, trust: f32, fear: f32) {
        let most = self.trust.max(self.bound());
        self.win(trust, fear);
        self.trust = self.trust.min(most);
    }
    /// How far kindness alone can bring her, after what the dragon has done for her.
    pub fn bound(&self) -> f32 {
        if self.taken {
            return 8.0 + self.way.checked_sub(1).map_or(0.0, |n| WAY_BACK[n]);
        }
        SMALL_THINGS + EACH_TASK * self.tale as f32 + EACH_TALK * self.hearts as f32
    }
    /// The same for a deed she will not forget.
    pub fn win(&mut self, trust: f32, fear: f32) {
        self.trust = (self.trust + if trust > 0.0 { trust * (0.6 + 0.8 * self.traits.affinity) * if self.stolen { SCARRED } else { 1.0 } } else { trust }).clamp(0.0, 100.0);
        self.fear = (self.fear + if fear > 0.0 { fear * (1.4 - 0.8 * self.traits.courage) } else { fear }).clamp(0.0, 100.0);
    }
    /// Carried off. One whom her people have cast out loses nothing by it but her good opinion of the dragon.
    pub fn carried_off(&mut self) {
        if self.quirk != Quirk::Exiled {
            (self.taken, self.stolen, self.forgave, self.why, self.flowers, self.way) = (true, true, false, false, false, 0);
        }
        (self.want, self.asked, self.content, self.so_far, self.brooding) = (None, false, 10.0, 0.0, 0.0);
    }
    /// Her village was saved from a raid.
    fn home_saved(&mut self) {
        self.grudge = 0.0;
        if self.met {
            self.win(SAVED_HOME, -30.0);
        } else if !std::mem::replace(&mut self.heard, true) {
            self.win(HEARSAY.0, -HEARSAY.1);
            self.trust = self.trust.min(STRANGER);
        }
    }
    /// What she has on her mind and would ask the dragon now: a talk of her story, or else a small one.
    pub fn heart(&self) -> Option<Heart> {
        self.deep().copied().or_else(|| self.chat().map(|n| talks::heart(self.kind, n)))
    }
    /// The next talk of her story.
    pub fn deep(&self) -> Option<&'static Heart> {
        if self.brooding > 0.0 || self.cowed {
            None
        } else if self.taken {
            (self.way > 0 && !self.why).then_some(&hearts::WHY)
        } else {
            (self.fear < TOO_AFRAID && HEARTS.get(self.hearts).is_some_and(|t| self.trust >= *t)).then(|| hearts::heart(self.kind, self.hearts))
        }
    }
    /// Does a talk of this sort fit how things stand?
    fn fits(&self, state: State) -> bool {
        let (dread, cruelty) = self.name;
        let (mood, notorious) = (self.mood(), cruelty >= NOTORIOUS.0);
        let warm = mood >= Mood::Comfortable;
        match state {
            State::Captive => self.taken,
            _ if self.taken => false,
            State::Afraid => mood == Mood::Terrified || self.fear >= UNEASY && !self.friend(),
            State::CruelStranger => notorious && !warm && self.kind != Kind::Cruel,
            State::CruelFriend => notorious && warm && self.kind != Kind::Cruel,
            State::Cruel => notorious,
            _ if mood == Mood::Terrified || self.fear >= UNEASY && !self.friend() => false,
            State::Dreaded => dread >= NOTORIOUS.1 && !notorious && self.trust >= GOES,
            State::Stranger => mood == Mood::Cautious,
            State::Ease => mood == Mood::Comfortable,
            // one who is devoted is a friend, too
            State::Friend => mood >= Mood::Friendly,
            State::Devoted => mood == Mood::Devoted,
        }
    }
    /// The small talk she would have now: of those that fit the one she has had least often. Her own come sooner, and what
    /// is said of the dragon's name; the others in an order of each game, in which every woman begins at another place.
    fn chat(&self) -> Option<usize> {
        if self.chatted > 0.0 || self.cowed {
            return None;
        }
        let turn = |(n, c): &(usize, &talks::Chat)| {
            let place = mix(*n as u32, self.seed).wrapping_sub(self.nth * (u32::MAX / 6));
            let near = c.kind.is_some() || matches!(c.state, State::CruelStranger | State::CruelFriend | State::Dreaded | State::Devoted);
            (self.said[*n], if near { place / 4 } else { place })
        };
        talks::chats().iter().enumerate().filter(|(_, c)| c.kind.is_none_or(|k| k == self.kind) && self.fits(c.state)).min_by_key(turn).map(|x| x.0)
    }
    /// The dragon answers what she has asked with the `n`-th gesture; gives back what she says. A wrong one in a talk of her
    /// story, and she asks again later.
    pub fn replied(&mut self, h: &Heart, n: usize) -> Option<String> {
        let r = h.replies.get(n)?;
        self.chatted = SMALL_TALK;
        self.learn(if h.chat.is_some() { 0.04 } else { 0.08 });
        let mut says = r.says.to_string();
        if let Some(chat) = h.chat {
            if let Some(more) = talks::verdict(self.kind, chat, n, self.chats) {
                says = format!("{says} {more}");
            }
            self.said[chat] = self.said[chat].saturating_add(1);
            self.chats += 1;
            // she has gathered herself a little
            if r.trust > 0.0 && self.nerve > 0.0 {
                self.nerve *= 0.5;
            }
        } else {
            self.brooding = if r.trust > 0.0 { BROODS.0 } else { BROODS.1 };
            if r.trust > 0.0 {
                if self.taken { self.why = true } else { self.hearts += 1 }
            }
        }
        // words, however true, are no deed
        self.feel(r.trust, r.fear);
        Some(says)
    }
    /// The task she has for the dragon now, if it is one of her own story.
    fn task(&self) -> Option<&'static Task> {
        if self.taken {
            return hearts::CAPTIVE.get(self.way);
        }
        let other = self.plot.get(self.tale).filter(|p| **p > 0).and_then(|p| talks::tasks(self.kind, self.tale).nth(p - 1));
        other.or_else(|| hearts::tale(self.kind).get(self.tale))
    }
    /// What is on her mind, the `n`-th thing: by how she stands to the dragon.
    fn muses(&self, n: usize) -> &'static str {
        let (own, chats) = (voices::voice(self.kind).muses, self.nature().chats);
        let mood = self.mood();
        let of = |a: &[&'static str], b: &[&'static str]| if n % (a.len() + b.len()) < a.len() { a[n % (a.len() + b.len())] } else { b[n % (a.len() + b.len()) - a.len()] };
        match mood {
            _ if self.taken => voices::CAPTIVE_MUSES[self.way.min(4)][n % 3],
            Mood::Terrified | Mood::Cautious => own[mood as usize][n % 4],
            Mood::Comfortable => of(&own[2], &chats[..2]),
            Mood::Friendly => of(&own[3], &chats),
            Mood::Devoted => of(&own[4], &own[3]),
        }
    }
    /// The next of her thoughts, so that she tells all of them before she begins again.
    fn next_muse(&mut self) -> &'static str {
        self.muse += 1;
        self.muses(self.muse - 1)
    }
    /// For tests: she says at once what she wants next, and has had her answer.
    #[cfg(test)]
    pub fn hurry(&mut self) {
        self.why |= self.way > 0;
        self.content = 0.0;
    }
    /// For tests: nothing about her is left to chance.
    #[cfg(test)]
    pub fn plain(&mut self) {
        (self.plot, self.flighty) = ([0; 4], 0.0);
    }
    /// Something disturbs what she wants to go on for a while.
    pub fn disturbed(&mut self) {
        self.so_far = 0.0;
    }
    /// The dragon has harmed a place, `much` in its regard.
    pub fn harm(&mut self, much: f32, own: bool) {
        if self.kind == Kind::Cruel {
            self.feel(much * 0.3, 0.0);
        } else if own {
            self.grudge += much;
            self.feel(-much * (0.4 + self.traits.loyalty), much * 0.6);
        } else {
            self.feel(-much * 0.5 * self.traits.compassion, much * 0.2);
        }
    }
    /// A calm flight, `dt` minutes of it.
    fn fly(&mut self, in_claw: bool, dt: f32) {
        let liked = in_claw == self.likes_claw();
        let trust = if self.friend() || liked { if liked { CALM } else { CALM_WRONG } } else { -CALM_WRONG };
        // up on the back heights are worse, in the claw a stranger stays afraid
        let fear = if !in_claw { FADES * (1.0 - 2.0 * self.traits.heights) } else if self.friend() { FADES } else { -1.0 };
        self.feel(trust * dt, -fear * dt);
        self.learn(0.10 * dt);
    }
    /// `dt` minutes in the lair, with this much comfort (0..1).
    pub fn dwell(&mut self, comfort: f32, dt: f32) {
        let (bare, full) = LAIR_LIFE;
        let mut trust = bare + (full - bare) * comfort;
        trust += match (self.kind, self.quirk) {
            (_, Quirk::Worshipper) => 1.5,
            (Kind::Spoiled, _) => 3.0 * (comfort - 0.4),
            (Kind::Adventurous, _) => -0.6,
            _ => 0.0,
        };
        self.feel(trust * dt, -FADES * 0.6 * dt);
    }
    /// She learns to read it.
    pub fn learn(&mut self, by: f32) {
        self.knows = (self.knows + by * (0.5 + self.traits.wit)).min(1.0);
    }
    /// What she wants now, on the dragon's back or in its claw (`carried`), or in a lair this comfortable.
    fn wish(&self, carried: Option<Place>, comfort: f32) -> Option<Want> {
        if self.taken {
            // she wants no amends from one who has not told her why
            return self.task().filter(|_| self.content <= 0.0 && (self.way != 1 || self.why)).map(|t| t.want);
        }
        if self.grieved() && self.quirk != Quirk::Exiled {
            return Some(Want::GoHome);
        }
        match carried {
            Some(Place::Claw) if self.friend() && !self.likes_claw() && self.willing() => return Some(Want::Back),
            Some(Place::Back) if self.likes_claw() => return Some(Want::Claw),
            _ => {}
        }
        if self.homesick >= 1.0 {
            return Some(Want::SeeHome);
        }
        if self.at_lair && !self.housed && comfort < self.needs() {
            return Some(Want::Comfort);
        }
        // what she has asked for she still wants, unless she has become too afraid for it
        let uneasy = self.fear >= UNEASY && !self.friend();
        if let Some(want) = self.want.filter(|w| w.may_be_refused() && *w != Want::SeeHome && (self.fear < TOO_AFRAID || w.calming())) {
            return Some(want);
        }
        (self.content <= 0.0).then(|| {
            let one_of = |of: &[Want]| of[mix(self.granted as u32 + 1, self.seed ^ self.kind as u32) as usize % of.len()];
            if uneasy {
                // to be left in peace comes first: something the dragon is NOT to do, more often than not
                one_of(if (self.granted as u32 + self.seed).is_multiple_of(3) { &CALMING } else { &REFRAIN })
            } else if self.name.1 >= NOTORIOUS.0 && self.traits.compassion > 0.35 && self.granted % 2 == 0 {
                one_of(&AMENDS)
            } else {
                self.task().map_or_else(|| { let of = dreams(self.kind); of[(self.granted + self.seed as usize) % of.len()] }, |t| t.want)
            }
        })
    }
    /// The comfort she expects of a lair.
    fn needs(&self) -> f32 {
        if self.kind == Kind::Spoiled { 0.8 } else { 0.3 }
    }
    /// The dragon has done what she wanted. What she says to it, if it was part of her story.
    fn grant(&mut self, want: Want) -> Option<&'static str> {
        let task = self.task().filter(|t| t.want == want);
        // what calms her calms her more, and is less of a deed
        let (trust, fear) = if want.calming() && task.is_none() { CALMED } else { GRANTED };
        self.win(trust, -fear);
        self.learn(0.10);
        (self.granted, self.content, self.want, self.asked, self.so_far) = (self.granted + 1, CONTENT, None, false, 0.0);
        if task.is_some() && self.taken {
            self.trust = self.trust.max(WAY_BACK[self.way]);
            self.fear = (self.fear - WAY_CALMS).max(0.0);
            self.way += 1;
            if self.way == WAY_BACK.len() {
                (self.taken, self.forgave, self.fear) = (false, true, self.fear.min(20.0));
            }
        } else if task.is_some() {
            self.tale += 1;
        }
        self.tried = [0; 4];
        match want {
            Want::SeeHome => self.homesick = 0.0,
            Want::Comfort => self.housed = true,
            _ => {}
        }
        task.map(|t| t.thanks)
    }
    /// She says what she wants, once for each wish.
    pub fn speaks_wish(&mut self) -> Option<&'static str> {
        let want = self.want.filter(|_| !self.asked)?;
        self.asked = true;
        Some(self.task().filter(|t| t.want == want).map_or_else(|| talks::asks_for(want, self.manner()).unwrap_or(want.info().2), |t| t.says))
    }
    /// It is time to pick flowers for her.
    pub fn needs_flowers(&self) -> bool {
        self.taken && self.want == Some(Want::Flowers) && !self.flowers
    }
    /// What the dragon can do now to be forgiven.
    fn next_step(&self, site: usize, f: &Flight) -> String {
        match self.want {
            Some(Want::Flowers) if self.flowers => "you have picked flowers: land beside her with them".into(),
            Some(Want::Flowers) => {
                let to = meadow_near(f.pos.xz()).map(|m| format!("\nthe nearest meadow is {:.1} km {}", m.xz().distance(f.pos.xz()) / 1000.0, bearing(f, m.xz()))).unwrap_or_default();
                format!("make amends: pick flowers for her\nland in a meadow far from any house{to}")
            }
            Some(want) => {
                let told = want.told(site, f);
                let how = told.split_once('\n').map_or("", |x| x.1);
                format!("she wants {}:\n{how}{}", want.what(), self.time_left(want))
            }
            None if self.cowed => "she only obeys out of fear now: let the fear fade".into(),
            None if self.deep().is_some() => "she has something on her mind: talk to her".into(),
            None if self.way == 1 && !self.why => format!("she has turned away: she will ask again in {:.0} s", self.brooding.ceil()),
            None => "leave her in peace for a moment".into(),
        }
    }
    fn time_left(&self, want: Want) -> String {
        want.takes().filter(|_| self.so_far > 0.0).map(|t| format!(" ({:.0} s more)", (t - self.so_far).max(0.0).ceil())).unwrap_or_default()
    }
    /// For the screen: what the woman of `site` wants, how to grant it, and how far it has come.
    pub fn wants_told(&self, site: usize, f: &Flight) -> Option<String> {
        if self.taken {
            return Some(format!("{}, your captive: step {} of {} to be forgiven\n{}", who(site).name, self.way + 1, hearts::CAPTIVE.len(), self.next_step(site, f)));
        }
        let want = self.want?;
        Some(format!("{}{}", want.told(site, f), self.time_left(want)))
    }
    /// Alone in the lair for `dt` minutes: true when she runs away.
    pub fn stir(&mut self, dt: f32) -> bool {
        let schemes = !self.stays && (self.kind == Kind::Deceptive && self.trust < 60.0 || self.quirk == Quirk::Hunter && self.trust < 50.0);
        let unhappy = if self.quirk == Quirk::Exiled || self.stays || self.taken && self.way >= WAITS_TO_SEE { 0.0 } else { (self.fear + 25.0 * self.traits.loyalty - self.trust).max(0.0) * RESTLESS * if self.cowed || self.goes() { COWED_STAYS } else { 1.0 } };
        let want = unhappy + if schemes { SCHEMES } else { 0.0 };
        self.restless = if want > 0.0 { self.restless + want * dt } else { (self.restless - 0.2 * dt).max(0.0) };
        if self.restless < 1.0 {
            return false;
        }
        self.restless = 0.0;
        true
    }
    /// How much she gives of this.
    fn power(&self, p: Power) -> f32 {
        let much = if self.awed() {
            self.trust / 100.0 * DEVOTED
        } else if self.cowed {
            SERVES * self.fear / 100.0
        } else if self.friend() {
            self.trust / 100.0 * if self.stays { DEVOTED } else { 1.0 }
        } else {
            0.0
        };
        let own = if self.nature().power == p { 1.0 } else { 0.0 };
        let quirk = if self.quirk.info().power == Some(p) && (self.told || !self.quirk.hidden()) { QUIRK_SHARE } else { 0.0 };
        // one who reads the dragon well can speak for it
        let speaks = if p == Power::Peace && self.knows > 0.8 { 0.3 } else { 0.0 };
        much * (own + quirk + speaks)
    }
}
/// Who cannot stand whom.
fn quarrel(a: &Person, b: &Person) -> bool {
    let is = |x: Kind, y: Kind| a.kind == x && b.kind == y || a.kind == y && b.kind == x;
    is(Kind::Cruel, Kind::Kindhearted) || is(Kind::Spoiled, Kind::Warrior) || is(Kind::Scholar, Kind::Deceptive)
}

// ------------------------------------------------------------------------------------------------ what they want

/// A wish granted: trust won, fear lost; and she wants nothing more for so long (s).
const GRANTED: (f32, f32) = (9.0, 12.0);
const CALMED: (f32, f32) = (6.0, 20.0);
const CONTENT: f32 = 50.0;
/// She asked for something not to be done, and it was done: trust and fear.
const BROKEN_WORD: (f32, f32) = (-2.0, 4.0);
/// Homesickness a minute, for the most loyal.
const HOMESICK: f32 = 0.15;
/// What counts: so high over the ground (m), so fast (m/s; 300 km/h), falling so fast (m/s), so near the sea's level (m).
const HIGH: f32 = 250.0;
const FAST: f32 = 83.0;
const DIVES: f32 = 24.0;
const SHORE: f32 = 7.0;
/// A peak: ground this high (m). Skimming: this near over the water (m), at least so fast (m/s). Gentle: no faster than
/// this, nor falling faster than that (m/s).
const PEAK: f32 = 260.0;
/// Wild flowers grow this far from any place (m), up to this height (m).
const WILD: (f32, f32) = (350.0, 200.0);
/// Meadows are looked for at this distance from each other (m).
const MEADOWS: f32 = 150.0;
const SKIMS: (f32, f32) = (9.0, 20.0);
const GENTLE: (f32, f32) = (62.0, 12.0);
/// Low over the land: this near (m), at least so fast (m/s). A walk and a run on the ground, at least so fast (m/s).
const LOW: (f32, f32) = (14.0, 19.0);
const STROLLS: f32 = 1.5;
const GALLOPS: f32 = 8.0;
/// Over her home: this near its middle, this high above the ground (m). The end of the land: this far from its middle; far
/// from home (m). In the clouds: between these heights (m).
const ABOVE: (f32, f32) = (160.0, 40.0);
const EDGE: f32 = terrain::SIZE / 2.0 - 650.0;
const FAR: f32 = 2000.0;
const CLOUDS: (f32, f32) = (340.0, 700.0);
/// Not high: no more than this above the ground (m). Not steeply: no faster down than this (m/s).
const NOT_HIGH: f32 = 90.0;
const NOT_STEEP: f32 = 14.0;

/// Something she wishes for. The dragon grants it by doing it while she is with it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Want {
    /// home, for good
    GoHome,
    /// to see it again, and stay with the dragon
    SeeHome,
    Back,
    Claw,
    Comfort,
    High,
    Fast,
    Dive,
    Gold,
    Fight,
    Fire,
    Visit,
    Shore,
    Lair,
    /// the dragon sits still by her; flies without frightening her; skims the water
    Quiet,
    Gentle,
    Skim,
    /// set down on a high place; a hidden chest found; a letter brought to her village
    Peak,
    Chest,
    Letter,
    /// a place saved from raiders with her there; a place that feared the dragon no longer does
    Save,
    Peace,
    /// to walk by the water, not held
    Walk,
    /// amends for having been carried off
    Flowers,
    /// a roar up in the air; no beating of wings; to stay in one place in the air; low over the land
    Roar,
    Glide,
    Hover,
    Low,
    /// set down where nobody lives; the dragon has eaten; a walk, and a run, on its back
    Meadow,
    Supper,
    Stroll,
    Gallop,
    /// over her village without landing; the end of the land; into the clouds; far from her home; a roll in the air
    Above,
    Edge,
    Cloud,
    Far,
    Roll,
    /// what the dragon is not to do for a while: no fire, no roar, no dive, no eating, not high, not looking at her, no
    /// harm to anybody
    NoFire,
    NoRoar,
    NoDive,
    NoMeat,
    NoHeights,
    NoStare,
    NoHarm,
}
/// What one who is afraid wishes for: quiet things, and things not to be done.
const CALMING: [Want; 7] = [Want::Quiet, Want::Gentle, Want::Stroll, Want::Glide, Want::Shore, Want::Meadow, Want::Supper];
const REFRAIN: [Want; 7] = [Want::NoFire, Want::NoRoar, Want::NoDive, Want::NoMeat, Want::NoHeights, Want::NoStare, Want::NoHarm];
/// What they ask of a cruel dragon.
const AMENDS: [Want; 5] = [Want::Peace, Want::Save, Want::NoHarm, Want::NoFire, Want::Visit];
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Place {
    Back,
    Claw,
}
impl Want {
    /// The wish: in a word or two, how the dragon grants it, and how she says it.
    fn info(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Want::GoHome => ("to go home", "land there and let her go", "I want to go home. Please. Just take me home."),
            Want::SeeHome => ("to see her home again", "land there with her", "I miss them. Could we go and see my village? I would come back with you."),
            Want::Back => ("to sit on your back", "talk to her and lower your shoulder", "May I climb up? I am tired of being luggage."),
            Want::Claw => ("to be held in your claw", "talk to her and take her into it", "Please, take me in your claw. I cannot look down any longer."),
            Want::Comfort => ("a lair fit to live in", "furnish it", "A bed. A chair. Is that so much to ask?"),
            Want::High => ("to touch the clouds", "fly more than 250 m above the ground", "Higher! I want to touch the clouds!"),
            Want::Fast => ("to race the wind", "fly faster than 300 km/h", "Is that as fast as you can go? I do not believe it."),
            Want::Dive => ("to feel a dive", "fold your wings and drop", "What happens if you fold your wings up here? Show me!"),
            Want::Gold => ("gold", "find some while she is with you", "I should so like to see some gold. New gold."),
            Want::Fight => ("a fight", "slay a griffon while she is with you", "There are griffons in these hills. Let us have one."),
            Want::Fire => ("to see your fire", "breathe fire in flight", "Show me your fire. All of it."),
            Want::Visit => ("to see people", "land by a friendly village that is not her own", "Could we land somewhere with people? I miss voices."),
            Want::Shore => ("to walk by the water", "land on the shore", "Set down by the water for a while. I like the sound of it."),
            Want::Lair => ("to see where you live", "take her to your lair", "Where does a dragon sleep? Show me."),
            Want::Quiet => ("you to be still with her", "sit on the ground by her: no fire, no roar, no growl", "Sit with me for a while. Only sit."),
            Want::Gentle => ("a gentle flight", "fly below 220 km/h with her: no dives, no fire, no roar", "Slowly this time. I want to look at things."),
            Want::Skim => ("to skim the water", "fly less than 9 m over water with her", "Low over the water! I want to feel the spray!"),
            Want::Peak => ("to stand on a peak", "land with her on high ground, 260 m up or more", "Up there, on the very top. Can you land there?"),
            Want::Chest => ("to find buried gold", "find a chest while she is with you", "Let us look for a chest. I like the looking."),
            Want::Letter => ("a letter brought to her village", "land there", "Would you carry a letter home for me?"),
            Want::Save => ("to save somebody", "beat off a raid while she is with you", "If the bell rings, take me along."),
            Want::Peace => ("one enemy fewer", "make peace with a place that fears you: gifts, bows, pledges, help", "Is there nobody you could make friends with today?"),
            Want::Walk => ("to walk by the water, unheld", "land on the shore, set her down, and stay near", "Let me walk a little."),
            Want::Flowers => ("you to make amends", "pick flowers for her: land in the open, far (350 m) from any house", "Do something nice."),
            // these she says in words of `talks::asks_for`
            Want::Roar => ("to hear you roar up here", "roar in flight", ""),
            Want::Glide => ("to float", "fly with her without beating your wings", ""),
            Want::Hover => ("to stand still in the air", "hover with her in one place", ""),
            Want::Low => ("to fly low over the land", "fly less than 14 m over land with her, 70 km/h or more", ""),
            Want::Meadow => ("a place with nobody in it", "land with her in the open, far (350 m) from any house", ""),
            Want::Supper => ("you to eat something", "catch a sheep and eat it while she is with you", ""),
            Want::Stroll => ("a walk", "carry her on foot", ""),
            Want::Gallop => ("a run", "run on foot with her: Shift", ""),
            Want::Above => ("to see her home from above", "fly over it with her, 40 m up or more", ""),
            Want::Edge => ("to see the end of the land", "fly with her to its edge, any side", ""),
            Want::Cloud => ("to be inside a cloud", "fly with her between 340 and 700 m up", ""),
            Want::Far => ("to be far away", "take her 2 km away from her village", ""),
            Want::Roll => ("to be upside down", "roll in the air with her: tap A or D twice", ""),
            Want::NoFire => ("no fire for a while", "do NOT breathe fire", ""),
            Want::NoRoar => ("no roaring for a while", "do NOT roar, and do not growl", ""),
            Want::NoDive => ("no dives for a while", "fly with her, and do NOT drop steeply", ""),
            Want::NoMeat => ("you not to eat for a while", "do NOT eat anything", ""),
            Want::NoHeights => ("not to fly high", "fly with her, and do NOT go more than 90 m above the ground", ""),
            Want::NoStare => ("you not to look at her", "do NOT turn your head right round to her", ""),
            Want::NoHarm => ("nobody to be hurt for a while", "do NOT harm any people or houses", ""),
        }
    }
    /// Not a longing for home for good, nor how she is carried or housed: those do not go away by a no.
    fn may_be_refused(self) -> bool {
        !matches!(self, Want::GoHome | Want::Back | Want::Claw | Want::Comfort)
    }
    /// Seconds it has to go on.
    fn takes(self) -> Option<f32> {
        match self {
            Want::Quiet => Some(20.0),
            Want::Gentle => Some(50.0),
            Want::Skim => Some(5.0),
            Want::Walk => Some(12.0),
            Want::Glide => Some(6.0),
            Want::Hover | Want::Low | Want::Gallop => Some(5.0),
            Want::Stroll => Some(12.0),
            Want::NoDive | Want::NoHeights => Some(45.0),
            Want::NoFire | Want::NoRoar | Want::NoMeat | Want::NoStare => Some(60.0),
            Want::NoHarm => Some(90.0),
            _ => None,
        }
    }
    /// It asks the dragon not to do something.
    fn refrains(self) -> bool {
        REFRAIN.contains(&self)
    }
    /// It calms one who is afraid.
    fn calming(self) -> bool {
        self.refrains() || CALMING.contains(&self)
    }
    pub const ALL: [Want; 44] = {
        use Want::*;
        [GoHome, SeeHome, Back, Claw, Comfort, High, Fast, Dive, Gold, Fight, Fire, Visit, Shore, Lair, Quiet, Gentle, Skim, Peak, Chest, Letter, Save, Peace, Walk, Flowers, Roar, Glide, Hover, Low, Meadow, Supper, Stroll, Gallop, Above, Edge, Cloud, Far, Roll, NoFire, NoRoar, NoDive, NoMeat, NoHeights, NoStare, NoHarm]
    };
    pub fn what(self) -> &'static str {
        self.info().0
    }
    /// For the screen: what the woman of `site` wants and how to grant it.
    fn told(self, site: usize, f: &Flight) -> String {
        let (what, how, _) = self.info();
        let way = if matches!(self, Want::GoHome | Want::SeeHome | Want::Letter | Want::Above | Want::Far) {
            let to = sites()[site].centre;
            format!("\n{} is {:.1} km {}", name(site), to.distance(f.pos.xz()) / 1000.0, bearing(f, to))
        } else {
            String::new()
        };
        format!("{} wants {what}:\n{how}{way}", who(site).name)
    }
}
/// What a nuzzle, a growl and a listening ear do to women of this nature: trust and fear. No gesture is right for all.
pub fn reactions(kind: Kind) -> [(f32, f32); 3] {
    match kind {
        Kind::Frightened => [(5.0, -15.0), (-5.0, 20.0), (3.0, -10.0)],
        Kind::Adventurous => [(3.0, -5.0), (2.0, 3.0), (2.0, 0.0)],
        Kind::Spoiled => [(-3.0, 3.0), (-6.0, 8.0), (3.0, -3.0)],
        Kind::Warrior => [(-2.0, 0.0), (8.0, 0.0), (2.0, 0.0)],
        Kind::Sorceress => [(2.0, -3.0), (3.0, 2.0), (5.0, -3.0)],
        Kind::Cruel => [(-3.0, 0.0), (7.0, 3.0), (2.0, 0.0)],
        Kind::Kindhearted => [(6.0, -10.0), (-4.0, 8.0), (4.0, -5.0)],
        Kind::Merry => [(5.0, -8.0), (-1.0, 4.0), (4.0, -6.0)],
        Kind::Gentle => [(7.0, -12.0), (-3.0, 6.0), (4.0, -6.0)],
        Kind::Scholar => [(2.0, -3.0), (1.0, 8.0), (7.0, -5.0)],
        Kind::Deceptive => [(1.0, 0.0), (-2.0, 12.0), (1.0, -3.0)],
        Kind::Cursed => [(5.0, -8.0), (-2.0, 10.0), (5.0, -8.0)],
    }
}
/// What women of this nature wish for when their story is told, one after the other.
fn dreams(kind: Kind) -> &'static [Want] {
    use Want::*;
    match kind {
        Kind::Frightened => &[Shore, Visit, Lair, Hover, Cloud, Above, Glide, Roar, Meadow, Peak],
        Kind::Adventurous => &[High, Fast, Shore, Roll, Edge, Low, Cloud, Gallop, Far, Chest, Skim],
        Kind::Spoiled => &[Gold, Lair, Visit, Stroll, High, Above, Shore, Chest, Supper, Peak],
        Kind::Warrior => &[Fight, Fast, Dive, Low, Roll, Roar, Save, Gallop, Peak, Above],
        Kind::Sorceress => &[Fire, High, Shore, Cloud, Roar, Edge, Meadow, Glide, Peak, Quiet],
        Kind::Cruel => &[Fight, Fire, Gold, Roar, Dive, High, Low, Chest, Supper, Edge],
        Kind::Kindhearted => &[Visit, High, Shore, Peace, NoHarm, Save, Above, Supper, Letter, Low],
        Kind::Merry => &[Visit, Skim, Chest, Roll, Roar, Gallop, Supper, Above, Low, Shore],
        Kind::Gentle => &[Shore, Gentle, Quiet, Meadow, Glide, NoMeat, Stroll, NoRoar, Hover, Above],
        Kind::Scholar => &[Dive, High, Lair, Hover, Cloud, Edge, Glide, Roar, Far, Peak],
        Kind::Deceptive => &[Gold, Lair, Chest, NoStare, Visit, High, Far, Peak, Fast],
        Kind::Cursed => &[Shore, Visit, High, Cloud, Meadow, Roar, Edge, NoFire, Stroll, Quiet],
    }
}

/// Wild flowers grow here: open land, far from any house and from the lair.
fn wild(p: Vec2) -> bool {
    let y = terrain::height(p.x, p.y) - terrain::SEA;
    y > 2.0 && y < WILD.1 && !lair::near(p.x, p.y, 2.0 * lair::GROUNDS) && sites().iter().all(|s| s.centre.distance(p) > WILD.0)
}
/// Meadows to land in, all over the land.
fn meadows() -> &'static [Vec3] {
    static AT: OnceLock<Vec<Vec3>> = OnceLock::new();
    AT.get_or_init(|| {
        let n = ((terrain::SIZE - 1400.0) / MEADOWS) as i32 / 2;
        (-n..=n).flat_map(|i| (-n..=n).map(move |k| Vec2::new(i as f32, k as f32) * MEADOWS)).filter(|p| {
            let y = terrain::height(p.x, p.y);
            // level, with room about it
            wild(*p) && [(15.0, 0.0), (-15.0, 0.0), (0.0, 15.0), (0.0, -15.0)].iter().all(|(a, b)| wild(*p + Vec2::new(*a, *b)) && (terrain::height(p.x + a, p.y + b) - y).abs() < 3.0)
        }).map(|p| Vec3::new(p.x, terrain::height(p.x, p.y), p.y)).collect()
    })
}
pub fn meadow_near(p: Vec2) -> Option<Vec3> {
    meadows().iter().copied().min_by(|a, b| a.xz().distance(p).total_cmp(&b.xz().distance(p)))
}

/// What `desires` counts from one frame to the next: chests left, places that fear the dragon, places saved.
#[derive(Clone, Copy, Default)]
pub struct Lands {
    chests: usize,
    hostile: usize,
    rescues: u32,
    seen: bool,
}
/// Wishes come up, are said, and are granted by what the dragon does.
pub fn desires(wish: Res<Wish>, mut bonds: ResMut<Bonds>, lair: Res<Lair>, hoards: Res<Hoards>, mut speech: ResMut<Speech>, mut tally: ResMut<Tally>, mut was: Local<(u32, u32, u32)>, mut lands: Local<Lands>, dragon: Query<&Flight, With<Dragon>>) {
    let Ok(f) = dragon.single() else { return };
    let (gold, slain, eaten) = (tally.gold > was.0, tally.griffons > was.1, tally.sheep_eaten > was.2);
    *was = (tally.gold, tally.griffons, tally.sheep_eaten);
    if slain {
        bonds.dread(3.0);
    }
    let now = Lands { chests: hoards.left.iter().filter(|x| **x).count(), hostile: (0..sites().len()).filter(|i| !bonds.peaceful(*i)).count(), rescues: bonds.rescues, seen: true };
    // the first time there is nothing to compare with
    let before = if lands.seen { *lands } else { now };
    let (dug, befriended, rescued) = (now.chests < before.chests || now.chests == 0, now.hostile < before.hostile || now.hostile == 0, now.rescues > before.rescues);
    *lands = now;
    let quiet = !wish.controls.fire && !wish.controls.roar;
    let in_lair = lair::near(f.pos.x, f.pos.z, lair::GROUNDS);
    let low = f.pos.y - crate::flight::BODY - terrain::SEA;
    let over_water = terrain::height(f.pos.x, f.pos.z) < terrain::SEA;
    let ashore = low < SHORE;
    let meadow = crate::bonds::still(f) && wild(f.pos.xz());
    let (dread, cruelty) = (bonds.dread, bonds.cruelty);
    let (with, back, claw) = (bonds.with(), bonds.back, bonds.claw);
    let still = crate::bonds::still(f);
    let visiting = still && (0..sites().len()).any(|i| Some(i) != with && bonds.peaceful(i) && crate::bonds::at_home(f, i));
    let lairs = bonds.residents().collect::<Vec<_>>();
    let c = wish.controls;
    let (speed, up) = (f.velocity().length(), above_ground(f));
    let afoot_speed = if f.mode == crate::flight::Mode::Ground { f.speed.abs() } else { 0.0 };
    let harmed = bonds.since_harm < 1.0;
    let stares = c.from_head && c.look.x.abs() > 1.9;
    for site in 0..sites().len() {
        // set down on the ground, not far from the dragon
        let afoot = bonds.near.contains(&(site, crate::talk::Where::Ground));
        let Some(p) = bonds.people[site].as_mut() else { continue };
        let carried = if back == Some(site) { Some(Place::Back) } else { (claw == Some(site)).then_some(Place::Claw) };
        if carried.is_none() && !lairs.contains(&site) && !(afoot && p.taken) {
            // at home, or on her way there, she wants nothing of the dragon
            (p.want, p.asked, p.homesick, p.so_far) = (None, false, 0.0, 0.0);
            continue;
        }
        p.content -= wish.dt;
        p.judge(dread, cruelty, wish.dt / 60.0);
        if p.quirk != Quirk::Exiled {
            p.homesick += HOMESICK * p.traits.loyalty * wish.dt / 60.0;
        }
        let beside = carried.is_some() || afoot || in_lair;
        let going_on = match p.want {
            Some(Want::Quiet) => still && quiet && beside,
            Some(Want::Gentle) => carried.is_some() && f.flying() && quiet && f.velocity().length() < GENTLE.0 && f.velocity().y > -GENTLE.1,
            Some(Want::Skim) => carried.is_some() && f.flying() && over_water && low < SKIMS.0 && f.velocity().length() > SKIMS.1,
            Some(Want::Walk) => afoot && still && ashore,
            Some(Want::Glide) => carried.is_some() && f.mode == crate::flight::Mode::Air && f.effort < 0.05 && speed > 15.0,
            Some(Want::Hover) => carried.is_some() && f.mode == crate::flight::Mode::Hover && speed < 6.0,
            Some(Want::Low) => carried.is_some() && f.flying() && !over_water && up < LOW.0 && speed > LOW.1,
            Some(Want::Stroll) => carried.is_some() && afoot_speed > STROLLS,
            Some(Want::Gallop) => carried.is_some() && afoot_speed > GALLOPS,
            Some(Want::NoDive | Want::NoHeights) => carried.is_some() && f.flying(),
            Some(w) if w.refrains() => beside,
            _ => false,
        };
        // what she asked not to be done was done
        let broken = match p.want {
            Some(Want::NoFire) => c.fire,
            Some(Want::NoRoar) => c.roar,
            Some(Want::NoDive) => f.velocity().y < -NOT_STEEP,
            Some(Want::NoMeat) => eaten,
            Some(Want::NoHeights) => up > NOT_HIGH,
            Some(Want::NoStare) => stares,
            Some(Want::NoHarm) => harmed,
            _ => false,
        } && beside;
        // on the ground a gentle flight only rests
        if broken {
            // once, not for as long as it goes on
            if p.so_far > 3.0 {
                p.feel(BROKEN_WORD.0, BROKEN_WORD.1);
                tally.tell(format!("{} had asked you not to do that\nit begins again", who(site).name));
            }
            p.so_far = 0.0;
        } else if going_on {
            p.so_far += wish.dt;
        } else if !(p.want == Some(Want::Gentle) && still || p.want.is_some_and(|w| w.refrains() || matches!(w, Want::Stroll))) {
            p.so_far = 0.0;
        }
        if p.want == Some(Want::Flowers) && meadow && !std::mem::replace(&mut p.flowers, true) {
            tally.tell(format!("You pick flowers, as gently as claws can\nbring them to {}", who(site).name));
        }
        let met = match p.want {
            Some(Want::Flowers) => p.flowers && still && beside,
            Some(w) if w.takes().is_some_and(|t| p.so_far >= t) => true,
            // these she need not see herself
            Some(Want::Letter) => still && crate::bonds::at_home(f, site),
            Some(Want::Peace) => befriended,
            Some(Want::Comfort) => lair.comfort() >= p.needs(),
            Some(Want::Supper) => eaten && beside,
            Some(Want::Back) => carried == Some(Place::Back),
            Some(Want::Claw) => carried == Some(Place::Claw),
            Some(w) if carried.is_some() => match w {
                Want::SeeHome => still && crate::bonds::at_home(f, site),
                Want::High => above_ground(f) > HIGH,
                Want::Fast => f.velocity().length() > FAST,
                Want::Dive => f.velocity().y < -DIVES,
                Want::Gold => gold,
                Want::Fight => slain,
                Want::Fire => f.flying() && wish.controls.fire,
                Want::Visit => visiting,
                Want::Shore => still && ashore,
                Want::Peak => still && low >= PEAK,
                Want::Chest => dug,
                Want::Save => rescued,
                Want::Lair => still && in_lair,
                Want::Roar => f.flying() && c.roar,
                Want::Meadow => meadow,
                Want::Supper => eaten,
                Want::Above => f.flying() && up > ABOVE.1 && sites()[site].centre.distance(f.pos.xz()) < ABOVE.0,
                Want::Edge => f.pos.x.abs().max(f.pos.z.abs()) > EDGE,
                Want::Cloud => f.pos.y > CLOUDS.0 && f.pos.y < CLOUDS.1,
                Want::Far => sites()[site].centre.distance(f.pos.xz()) > FAR,
                Want::Roll => f.dodge != 0.0,
                _ => false,
            },
            _ => false,
        };
        if let Some(want) = p.want.filter(|_| met) {
            let captive = p.taken;
            match p.grant(want) {
                Some(words) => speech.put(site, words),
                None => speech.say(site, Event::Granted, p),
            }
            let forgiven = captive && !p.taken;
            tally.tell(format!("{} has what she wanted: {}", who(site).name, want.info().0));
            if forgiven {
                bonds.reconcile(site);
                tally.tell(format!("{} was free to go, and came back to you
{} lets go of its anger", who(site).name, name(site)));
            }
            continue;
        }
        let want = p.wish(carried, lair.comfort());
        if want != p.want {
            (p.want, p.asked, p.so_far) = (want, false, 0.0);
        }
        // the one with the dragon says it by herself
        if carried.is_some() && speech.text.is_empty() && speech.since > 6.0
            && let Some(words) = p.speaks_wish()
        {
            speech.put(site, words);
        }
    }
}

// ------------------------------------------------------------------------------------------------ what they say

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Event {
    Offered,
    Aboard,
    Palm,
    ShrinksBack,
    Taken,
    ToClaw,
    NotReady,
    SetDown,
    Settled,
    Home,
    Leaves,
    Harm,
    HarmLiked,
    Saved,
    Hurt,
    Stays,
    Ransom,
    Roar,
    Dive,
    Gold,
    Ate,
    NearHome,
    Night,
    Looked,
    LeftBehind,
    Nuzzle,
    Growl,
    GrowlKnown,
    Free,
    StaysThen,
    Present,
    Furnished,
    Greeting,
    Quarrel,
    Omen,
    CurseBroken,
    Granted,
    Refused,
    Obeys,
    Defies,
    Secret,
}
/// Her words by her mood: for one who is afraid, one who is at ease, one who is a friend; more than one, she takes turns.
fn lines(event: Event) -> [&'static [&'static str]; 3] {
    match event {
        Event::Offered => [
            &["I... I am ready. I think.", "They told me to stand here and be brave."],
            &["You came back. I had hoped so.", "I was not sure that you would land.", "I have thought about what you did for us."],
            &["There you are! I have packed already.", "I heard your wings from the kitchen!", "Finally! They have been weeping over me since breakfast."],
        ],
        Event::Aboard => [
            &["If I fall, I shall haunt you.", "Oh. It is high already, and we are still on the ground.", "Where do I hold on? Is there anything to hold on to?"],
            &["So this is what it feels like. Do not drop me.", "Up here? Very well. Slowly, please.", "I have hold of a spike. Is that all right? Does it hurt?", "Tell me before you jump. Somehow."],
            &["Move up, old friend. Where to?", "Come on, partner. The world isn't going to explore itself.", "My old seat! It has kept my shape.", "Up we go! I have told everybody not to wait with supper."],
        ],
        Event::Palm => [
            &["Your palm? I... very well. Gently, please.", "I am stepping in. I am stepping in. Do not close it!", "It is... it is like a boat. A boat with claws."],
            &["At least your claws are warm.", "You know, you could simply ask me to climb aboard.", "Mind your thumb. Is that a thumb?", "It is quite roomy, when one is not being snatched."],
            &["Into your palm? How gallant.", "My carriage!", "Close the lid, I am in."],
        ],
        Event::ShrinksBack => [
            &["Into that? With those claws? No. Not before I know what you are.", "No closer! You have not even let me look at you yet.", "They are as long as my arm. Each of them. As long as my ARM."],
            &["Give me a moment. I am still talking to my knees.", "Tomorrow, perhaps. Ask me tomorrow.", "Let me watch you hold something else first."],
            &["Not just now, dear.", "I have just washed my hair. Later."],
        ],
        Event::Taken => [
            &["Let me go! Put me down this instant!", "Please don't hurt me, mighty dragon!", "No! NO! Somebody! Anybody!"],
            &["Careful! I'm considerably more fragile than you!", "Could you loosen your grip a little?", "A word would have been enough!", "I have legs, you know!"],
            &["You might have asked. But yes, let us go.", "Are you going to carry me everywhere like this?", "Hello to you too!", "One of these days you will learn to knock."],
        ],
        Event::ToClaw => [
            &["Not the claw! Please!", "I shall be good! I shall be quiet! Not in there!", "It is closing. It is closing!"],
            &["In your claw? If it is safer there...", "Is something coming? Something is coming.", "Quickly, then, and do not squeeze."],
            &["Hold me tight and give them what they deserve.", "Yes, hide me, but leave a gap. I want to see it!", "Go and be terrible. I am quite comfortable."],
        ],
        Event::NotReady => [
            &["Climb up there? No. No, no, no.", "I can see how high it is from HERE.", "Please do not make me."],
            &["Not yet. I do not know you well enough.", "You go. I shall wave.", "I believe that you would not drop me. My legs do not believe it yet."],
            &["Not today, dear. My stomach.", "Ask me again when the wind is down.", "I love you dearly, and no."],
        ],
        Event::SetDown => [
            &["Solid ground. Thank heaven.", "Grass. Real grass. I shall never leave it again.", "Is this... are you letting me stand here by myself?"],
            &["Thank you. I shall wait here a while.", "My legs are still flying.", "Will you be near? I only ask."],
            &["You're coming back for me, aren't you?", "Off with you, then. I shall pick some flowers.", "Do not be long. And do not eat anything that talks."],
        ],
        Event::Settled => [
            &["Is this where I'm supposed to sleep?", "Do you intend to keep me here forever?", "It is dark. Is it always so dark?"],
            &["So this is where you live. It is very... stone.", "Is this where I'm supposed to sleep?", "I can hear water somewhere. It is not so bad.", "Which part of it is mine?"],
            &["Welcome home, you enormous menace.", "I shall have that corner, and the good light.", "I have been away from here for a day, and I missed it. Is that not odd?"],
        ],
        Event::Home => [
            &["You brought me home? I... had not expected that.", "Is it a trick? It is not a trick?"],
            &["Home. Perhaps the songs are wrong about you.", "I had begun to think that I should not see that gate again. Thank you.", "They are staring. Let them stare. You kept your word."],
            &["Home. Come and see me again, will you?", "They will want to hear everything. I shall tell them the good parts twice.", "I shall leave a lamp in the window. You cannot miss it."],
        ],
        Event::Leaves => [
            &["Enough. I will not ride with a monster.", "I am going. Do not follow me. Please do not follow me."],
            &["Let me down. I need to walk.", "I need to think, and I cannot think up there.", "It is too much, just now."],
            &["Let me down for a while, will you?", "I am not angry. I only want my own two feet for a while."],
        ],
        Event::Harm => [
            &["Stop! Those people have done nothing to you!", "No, no, no! There are people in there!", "What did they do? What did they DO?"],
            &["Those are their homes! What are you doing?", "Stop it! There are children in that street!", "I had begun to believe in you. Do not do this."],
            &["Stop! I thought better of you.", "Come away. Now. Please. This is not who you are.", "Look at what you did. We are going to talk about this."],
        ],
        Event::HarmLiked => [
            &["Yes! More!", "Oh, that got their attention."],
            &["Beautiful. Do the one next to it.", "Not bad. You lack style, but not bad."],
            &["You do know how to please a lady.", "I ought to scold you. Give me a moment, and I shall."],
        ],
        Event::Saved => [
            &["You... saved them? You?", "They were cheering. For a dragon. I must have hit my head.", "You could have flown past. Why did you not fly past?"],
            &["Perhaps they were wrong about dragons.", "That was well done. I mean it. That was well done.", "Did you see the old man? He took off his hat to you."],
            &["They will sing of this. I shall see to it that they get it right.", "That is my dragon! I shouted it. I think that they heard me in the next valley.", "I was never prouder of anyone. Bend down, you have soot on your nose."],
        ],
        Event::Hurt => [
            &["They are shooting at us! I am going to die up here!", "That was an arrow! That was a real ARROW!", "Down! Go down! Or up! Go anywhere!"],
            &["That was close. Take me in your claw if it gets worse!", "You are hit! How bad is it? Can you still fly?", "Turn away from them! We have nothing to prove!"],
            &["You're bleeding! We need somewhere safe to land.", "Hold on, my dear. Hold on. I have you. Well, you have me.", "I shall remember their faces. Every one of them."],
        ],
        Event::Stays => [
            &[""],
            &["I am staying."],
            &["I have made up my mind. I am staying, because I want to.", "I shall need a hook for my cloak. I am staying.", "I looked at both roads, and only one of them had you on it."],
        ],
        Event::Ransom => [
            &["Is it over? Truly over?", "Quick, before it changes its mind.", "They paid. They really paid for me."],
            &["So that is what I was worth to you.", "I hope that the gold keeps you warm.", "I had thought that we were getting on."],
            &["You sold me. You sold ME.", "Count it. Go on. I want to see whether you can look at me while you do.", "I would have stayed for nothing, you know."],
        ],
        Event::Roar => [
            &["Oh no. Oh no, oh no.", "My ears! My poor ears!", "It is angry. What did I do?"],
            &["A little warning would be kind. My ears!", "Was that at me? It was not at me. Good.", "They heard that in the next kingdom."],
            &["Yes, yes. Very terrifying.", "Show-off.", "A little lower next time, it is better with the echo."],
        ],
        Event::Dive => [
            &["We are falling! WE ARE FALLING!", "I do not want to see it. Tell me when it is over!", "My stomach is still up there!"],
            &["A little warning next time!", "Hoo! All right. I am all right. Am I all right?", "You ENJOYED that."],
            &["Again! Do that again!", "Faster! No, that was a joke. No, it was not!", "My hat! That was my third hat!"],
        ],
        Event::Gold => [
            &["Take it. Take all of it. Just do not look at me like that.", "It glitters like its eyes.", "All this, and it still wants more."],
            &["Surely you have enough by now?", "What do you DO with it all?", "That would feed a village for a year. I only mention it."],
            &["One more for the pile. You are hopeless.", "Is that one for me? No? I had to ask.", "Put it with the others. I shall sort them on Sunday."],
        ],
        Event::Ate => [
            &["It ate it. It ate it whole.", "I must not look. I looked.", "It was alive a moment ago."],
            &["Remind me never to stand near your dinner.", "You might at least chew.", "Did you say grace? No. I thought not."],
            &["You have wool on your chin.", "Shall I bring a napkin? A very large napkin?", "Bones on the left, dear, we talked about it."],
        ],
        Event::NearHome => [
            &["That's my home! Please, please let me go home!", "There is our roof! Let me down, please let me down!", "Mother? MOTHER! It cannot hear me from here."],
            &["That's my home! I recognize those towers!", "That is our street. It looks so small.", "There is smoke from our chimney. Somebody is cooking."],
            &["That's my home! Look how small it is from up here.", "Look, there is my window! I used to watch for you from there.", "Wave with a wing! They will like that."],
        ],
        Event::Night => [
            &["It sleeps. If I were braver...", "It has one eye open. It has one eye OPEN.", "If I am very quiet, it might forget that I am here."],
            &["Goodnight, great beast.", "Your breathing is like the tide. I had not expected to like it.", "Are you asleep? No? Neither am I."],
            &["Goodnight, great beast. Would you mind moving your tail?", "Sleep well. I shall keep your left side warm.", "Goodnight. Yes, goodnight to the tail too."],
        ],
        Event::Looked => [
            &["Why is it looking at me? Why is it looking at me?", "It is counting my bones.", "Please look at something else. There is so much else."],
            &["What? Is there something on my face?", "You turn your head right round. That is a little unsettling.", "Hello. Yes. I am still here."],
            &["Eyes on the sky, you. I am not going anywhere.", "Checking on me? I am quite well. Mind the mountain.", "You have a very nice face, from this close. Now look where you are flying."],
        ],
        Event::LeftBehind => [
            &["It is gone. Now, where was that path...", "Alone. Good. Alone is good. Alone is... very quiet.", "Is it really gone? Or is it waiting outside?"],
            &["When will you be back?", "Well. I suppose that I shall tidy up.", "Be careful out there. I said that, did I not? How strange."],
            &["You're coming back for me, aren't you?", "Go on. I have a hundred things to do, and all of them are waiting for you.", "Bring me something. A stone will do. A pretty one."],
        ],
        Event::Nuzzle => [
            &["Aah! Oh. That was... was that meant to be kind?", "It pushed me. Was that a push, or was it... a pat?", "Is this how it tastes things?"],
            &["Your nose is warm. I did not expect that.", "Oh! You are all bristly. No, it is all right.", "You might warn a person. That was nice, though."],
            &["You know, you're rather sweet for a giant fire-breathing monster.", "I think I'm beginning to understand you.", "There, there, you big kitten.", "A little to the left. Yes. There."],
        ],
        Event::Growl => [
            &["I'm sorry! Whatever I did, I'm sorry!", "What does it want? What do you WANT?", "I shall be quiet. See? I am being quiet."],
            &["There is no need for that tone.", "Is it me? It is not me, is it?", "You have your tail in a knot today."],
            &["Don't you growl at me.", "Now, now. Use your nice voice.", "Who has trodden on your tail? Come, tell me."],
        ],
        Event::GrowlKnown => [
            &["That is... the sulking growl. I think.", "It does that when it is tired too. Not only when it is angry."],
            &["Ah. That one only means that you are hungry.", "I know that one. That is only your stomach.", "You growl at the rain in just the same way."],
            &["Grumble all you like. I know that one.", "That is the one for 'I am not sulking'.", "Come here, grumbler."],
        ],
        Event::Free => [
            &["You're letting me leave? Truly?", "I can go? I can simply go?", "I shall not look back. If I look back, it might change its mind."],
            &["You're letting me leave? Truly? Then... thank you.", "I do not know what to say. I had a speech ready against you.", "You keep surprising me."],
            &["If you wish it. I shall tell them who you really are.", "You open the door, and so I shall come back through it. You will see.", "Then only until we meet again."],
        ],
        Event::StaysThen => [
            &["Go? Where to? There is nobody who waits for me.", "There are wolves out there, and people. I would rather have the dragon."],
            &["Out there? No. I would rather stay.", "It has just started to rain. I shall stay a bit.", "I was free to go this morning too, and I made tea instead."],
            &["You great fool. I am already home.", "And who would keep you out of trouble?", "You cannot get rid of me that easily."],
        ],
        Event::Present => [
            &["For me? What do you want for it?", "Is it a trap? It looks like a trap.", "I have nothing to give you back."],
            &["Gold? You surprise me.", "It is pretty. You chose the one that shines most, did you not?", "I shall keep it. Not because it is gold."],
            &["You, giving gold away? I shall treasure it.", "You remembered that I like the small ones!", "One of these days I shall give you something, and you will have to act surprised."],
        ],
        Event::Furnished => [
            &["It is a little less like a tomb now. Thank you.", "A real bed. I had forgotten beds."],
            &["That is much better. I may even sleep.", "Did you carry that in your teeth? There are marks on it.", "Somebody could LIVE here. Well. I suppose that I do."],
            &["It is beginning to look like a home.", "A little further to the wall. Perfect!", "Look at us. We have a carpet."],
        ],
        // of these each has her own words (`hearts::voice`)
        Event::Greeting => [&[""]; 3],
        Event::Quarrel => [
            &["I will not share a cave with her!", "Must she breathe so loudly?"],
            &["Either she takes the far corner, or I do.", "Tell her that it is MY corner.", "I am not saying that she started it. I am saying that it was not me."],
            &["Would you kindly growl at her? Just once?", "You choose. No, do not choose. Just sit between us.", "I have been patient. I have been a SAINT."],
        ],
        Event::Omen => [
            &["It has found me again. Forgive me.", "Do you smell snow? In summer? It has begun."],
            &["Do not be afraid of the lights. They follow me.", "The birds have stopped. Look where they are not looking.", "It is only showing us something. It does not always mean harm."],
            &["There they are again. Follow them, quickly!", "It cannot frighten me any more, so it has started to be useful.", "There, over the hill! It never could keep a secret."],
        ],
        Event::Granted => [
            &["You... understood me?", "You did it. I asked, and you did it.", "Nobody was ever that quick to do what I said."],
            &["That was what I wanted. Thank you.", "Oh, that was lovely. That was even better than I had thought.", "You listened. You really do listen."],
            &["You understand me better than most people do.", "You remembered! Dear old beast.", "I shall be smiling about that all week.", "You spoil me. Do go on."],
        ],
        Event::Refused => [
            &["No. Of course not. Forgive me for asking.", "I should not have asked.", "It does not matter. It never matters."],
            &["No? Then no.", "Well. It was worth asking.", "I see. Another day, perhaps?"],
            &["Very well. But I shall ask again.", "You old mule. All right.", "I shall look at you sadly until you give in. I am starting now."],
        ],
        Event::Obeys => [
            &["Yes. Yes, I will do it. Only do not look at me like that.", "Anything. Only stay over there."],
            &["As you command. I had thought we were past this.", "If I must. But I shall remember that you made me."],
            &["You need not loom. You could have asked.", "You could have said please. With your eyebrows. You know how."],
        ],
        Event::Defies => [
            &["No. You do not frighten me enough for that.", "Do what you like. I am sitting down."],
            &["You will have to do better than growl.", "No. I have found out that I can say that. No.", "Growl as much as you want. I have heard thunder."],
            &["Ha! Put your teeth away.", "That may work on the sheep.", "Do you know how your nose wrinkles when you do that? It is adorable."],
        ],
        Event::Secret => [
            &["There is gold! They buried it, I saw the place! Please...", "If I tell you, will you let me be? There is a chest..."],
            &["There is a chest. My uncle never could keep quiet about it.", "My grandfather drew a map on the table with gravy. I still know it.", "I was not going to tell anybody. But you did ask nicely."],
            &["I have been saving this one for you. There is a chest...", "Lean down. Closer. It is about a chest.", "Between friends: I know where there is gold."],
        ],
        Event::CurseBroken => [
            &[""],
            &["It is gone.", "Listen. There is nothing there."],
            &["It is quiet. For the first time in my life, it is quiet. You did that.", "I am only me now. Is that not the most wonderful thing you ever heard?"],
        ],
    }
}

/// What is being said to the dragon.
#[derive(Resource, Default)]
pub struct Speech {
    pub by: Option<usize>,
    pub text: String,
    left: f32,
    pub since: f32,
    turn: usize,
}
impl Speech {
    /// What she cries out as she runs, is caught, or sees knights come for her.
    pub fn cry(&mut self, site: usize, cry: Cry, p: &Person) {
        self.turn += 1;
        self.put(site, talks::cry(p.kind, cry, self.turn));
    }
    pub fn say(&mut self, site: usize, event: Event, p: &Person) {
        let mood = p.mood();
        let twice = |set: [&'static str; 2], turn: usize| set[turn % 2];
        let words = if let Some(words) = (mood == Mood::Devoted).then(|| match event {
            Event::Aboard => Some(hearts::DEVOTED_ABOARD),
            Event::Hurt => Some(hearts::DEVOTED_HURT),
            Event::Nuzzle => Some(hearts::DEVOTED_NUZZLE),
            Event::LeftBehind => Some(hearts::DEVOTED_LEFT),
            Event::Harm => Some(hearts::DEVOTED_HARM),
            Event::Night => Some(hearts::DEVOTED_NIGHT),
            _ => None,
        }).flatten() {
            self.turn += 1;
            twice(words, self.turn)
        } else if event == Event::Offered && p.stolen && !p.forgave && mood < Mood::Friendly {
            hearts::YOU_AGAIN
        } else if event == Event::Free && p.taken {
            hearts::LET_GO
        } else if event == Event::Offered && mood < Mood::Friendly {
            self.turn += 1;
            if self.turn % 4 == 0 { p.nature().offered } else { talks::cry(p.kind, Cry::Offered, self.turn % 4) }
        } else if event == Event::Aboard && mood < Mood::Comfortable {
            self.turn += 1;
            talks::cry(p.kind, Cry::Aboard, self.turn)
        } else if event == Event::Greeting && p.taken {
            hearts::TAKEN_GREETS[(p.way > 1) as usize]
        } else if event == Event::Greeting {
            // now and then she teases it with how it began
            self.turn += 1;
            if p.forgave && self.turn % 3 == 0 { twice(hearts::FORGAVE_GREETS, (mood >= Mood::Friendly) as usize) } else { voices::voice(p.kind).greets[mood as usize][self.turn % 3] }
        } else {
            let set = lines(event)[match mood {
                Mood::Terrified | Mood::Cautious => 0,
                Mood::Comfortable => 1,
                _ => 2,
            }];
            self.turn += 1;
            set[self.turn % set.len()]
        };
        self.put(site, words);
    }
    /// Only if nobody has said anything for a while.
    fn remark(&mut self, site: usize, event: Event, p: &Person) {
        if self.text.is_empty() && self.since > 4.0 {
            self.say(site, event, p);
        }
    }
    pub fn put(&mut self, site: usize, words: &str) {
        (self.by, self.text) = (Some(site), format!("\"{words}\""));
        (self.left, self.since) = (SPEAKS.max(2.0 + words.len() as f32 / READS), 0.0);
    }
    fn tick(&mut self, dt: f32) {
        self.left -= dt;
        self.since += dt;
        if self.left <= 0.0 {
            self.text.clear();
        }
    }
}
impl PartialOrd for Mood {
    fn partial_cmp(&self, o: &Mood) -> Option<std::cmp::Ordering> {
        (*self as u8).partial_cmp(&(*o as u8))
    }
}
/// What she tells about herself when the dragon tilts its head and listens.
pub fn story(p: &mut Person) -> &'static str {
    p.learn(0.08);
    if !p.told && (!p.quirk.hidden() || p.trust >= 60.0) && p.fear < TOO_AFRAID {
        p.told = true;
        return p.quirk.info().tells;
    }
    p.next_muse()
}

// ------------------------------------------------------------------------------------------------ the chests

#[derive(Resource)]
pub struct Hoards {
    pub left: [bool; CHESTS],
    /// one that somebody has told the dragon about
    pub told: Option<usize>,
}
impl Hoards {
    /// Somebody tells of the nearest chest that is left. False if there is none.
    pub fn tell(&mut self, from: Vec3) -> bool {
        self.told = (0..CHESTS).filter(|i| self.left[*i]).min_by(|a, b| chests()[*a].distance(from).total_cmp(&chests()[*b].distance(from)));
        self.told.is_some()
    }
}
#[derive(Component)]
struct Chest(usize);
/// Where they lie: dry, fairly level, away from places and roads.
pub fn chests() -> &'static [Vec3] {
    static AT: OnceLock<Vec<Vec3>> = OnceLock::new();
    AT.get_or_init(|| {
        let mut dice = 0x51ED_270Bu32;
        let mut at: Vec<Vec3> = Vec::new();
        let reach = terrain::SIZE / 2.0 - 700.0;
        while at.len() < CHESTS {
            let (x, z) = (rand(&mut dice) * reach, rand(&mut dice) * reach);
            let y = terrain::height(x, z);
            let steep = [(4.0, 0.0), (0.0, 4.0)].iter().any(|(a, b)| (terrain::height(x + a, z + b) - y).abs() > 1.6);
            let p = Vec2::new(x, z);
            if y > terrain::SEA + 3.0 && !steep && !lair::near(x, z, 150.0) && sites().iter().all(|s| s.centre.distance(p) > CHEST_AWAY) && at.iter().all(|q| q.xz().distance(p) > 400.0) && crate::roads::distance(x, z) > 30.0 {
                at.push(Vec3::new(x, y, z));
            }
        }
        at
    })
}
pub fn chest_gold(i: usize) -> f32 {
    CHEST_GOLD.0 + (CHEST_GOLD.1 - CHEST_GOLD.0) * ((i * 7 % CHESTS) as f32 / (CHESTS - 1) as f32)
}

/// What the princesses do for the dragon at the moment, for the fire (`combat`) and the griffons (`mobs`).
#[derive(Resource)]
pub struct Boons {
    /// the harm its fire does, 1 as it is
    pub breath: f32,
    /// griffons see it only this near, 1 as they do
    pub beasts: f32,
    pub lessons: u32,
    lesson: f32,
    omen: f32,
    /// somebody has told the hunters where it can be hurt
    pub exposed: bool,
}
impl Default for Boons {
    fn default() -> Self {
        Boons { breath: 1.0, beasts: 1.0, lessons: 0, lesson: 0.0, omen: 0.0, exposed: false }
    }
}

pub struct RidersPlugin;
impl Plugin for RidersPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Speech>().init_resource::<Boons>().insert_resource(Hoards { left: [true; CHESTS], told: None }).add_systems(Startup, bury).add_systems(Update, (moods, desires, court, gifts, omens, archer, shafts, lookout, dig).chain().after(FlySet));
    }
}

fn bury(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let (body, lid, coin) = (meshes.add(Cuboid::new(1.5, 0.8, 0.95)), meshes.add(Cuboid::new(1.6, 0.16, 1.05)), meshes.add(Sphere::new(0.16).mesh().ico(1).unwrap()));
    let wood = mats.add(StandardMaterial { base_color: Color::srgb(0.32, 0.19, 0.10), perceptual_roughness: 0.9, ..default() });
    let gold = mats.add(StandardMaterial { base_color: Color::srgb(1.0, 0.78, 0.22), metallic: 0.6, perceptual_roughness: 0.35, emissive: LinearRgba::rgb(0.5, 0.33, 0.05), ..default() });
    for (i, p) in chests().iter().enumerate() {
        commands.spawn((Chest(i), Transform::from_translation(*p).with_rotation(Quat::from_rotation_y(i as f32 * 1.7)), Visibility::default())).with_children(|c| {
            c.spawn((Mesh3d(body.clone()), MeshMaterial3d(wood.clone()), Transform::from_xyz(0.0, 0.35, 0.0)));
            // the lid stands open, the gold shows
            c.spawn((Mesh3d(lid.clone()), MeshMaterial3d(wood.clone()), Transform::from_xyz(0.0, 1.15, -0.62).with_rotation(Quat::from_rotation_x(-1.25))));
            for k in 0..16 {
                let a = k as f32 * 2.4;
                let r = 0.045 * k as f32;
                c.spawn((Mesh3d(coin.clone()), MeshMaterial3d(gold.clone()), Transform::from_xyz(a.cos() * r * 0.9, 0.86 - 0.12 * r, a.sin() * r * 0.5)));
            }
        });
    }
}

// ------------------------------------------------------------------------------------------------ what moves them

/// What `moods` remembers from the frame before.
#[derive(Default)]
struct Before {
    hp: Option<f32>,
    gold: u32,
    eaten: u32,
    roar: bool,
    dive: f32,
    near_home: bool,
    looked: f32,
}
/// The one with the dragon: what it does moves her, and she speaks of it.
fn moods(wish: Res<Wish>, life: Res<Life>, mut bonds: ResMut<Bonds>, mut speech: ResMut<Speech>, mut tally: ResMut<Tally>, mut was: Local<Before>, dragon: Query<&Flight, With<Dragon>>) {
    let Ok(f) = dragon.single() else { return };
    let (dt, c) = (wish.dt, &wish.controls);
    speech.tick(dt);
    let name = (bonds.dread, bonds.cruelty);
    for p in bonds.people.iter_mut().flatten() {
        p.name = name;
        p.grudge = (p.grudge - GRUDGE_FADES * dt / 60.0).max(0.0);
        p.chatted = (p.chatted - dt).max(0.0);
        p.brooding = (p.brooding - dt).max(0.0);
        p.sated = (p.sated - dt).max(0.0);
        p.declined = (p.declined - dt).max(0.0);
    }
    let lost = (was.hp.unwrap_or(life.hp) - life.hp).max(0.0);
    let (gold, eaten, roar) = (tally.gold > was.gold, tally.sheep_eaten > was.eaten, c.roar && !was.roar);
    (was.hp, was.gold, was.eaten, was.roar) = (Some(life.hp), tally.gold, tally.sheep_eaten, c.roar);
    was.dive -= dt;
    was.looked -= dt;
    if let Some(site) = bonds.saved.take() {
        for (i, p) in bonds.people.iter_mut().enumerate().filter_map(|(i, p)| Some((i, p.as_mut()?))) {
            if i == site {
                p.home_saved();
            }
        }
        bonds.rescues += 1;
        // might without cruelty
        bonds.dread(8.0);
        bonds.cruelty = (bonds.cruelty - 20.0).max(0.0);
        if let Some(i) = bonds.with() {
            bonds.her_mut(i).win(SAVED, -15.0);
            speech.say(i, Event::Saved, bonds.her(i));
        }
    }
    // whoever is there says so when her trust has passed a step
    if speech.text.is_empty() && speech.since > 1.0 {
        let here: Vec<usize> = bonds.with().into_iter().chain(bonds.near.iter().map(|n| n.0)).collect();
        for i in here {
            if let Some((words, news)) = bonds.her_mut(i).turned() {
                tally.tell(format!("{} {news}", who(i).name));
                speech.put(i, words);
                break;
            }
        }
    }
    let Some(site) = bonds.with() else { return };
    let in_claw = bonds.claw == Some(site);
    let home = sites()[site].centre.distance(f.pos.xz());
    let p = bonds.her_mut(site);
    let quiet = f.flying() && !c.fire && life.calm() && !life.dead();
    if quiet {
        p.fly(in_claw, dt / 60.0);
    }
    if !in_claw && lost > 0.0 && !life.dead() {
        p.feel(-HURT * 0.4 * lost, HURT * lost);
        if lost > 3.0 && speech.since > 12.0 {
            speech.remark(site, Event::Hurt, p);
        }
    }
    if roar {
        p.feel(0.0, if p.friend() { 0.0 } else { 5.0 });
        speech.remark(site, Event::Roar, p);
    }
    if f.velocity().y < -24.0 && was.dive <= 0.0 {
        was.dive = 25.0;
        p.feel(if p.traits.courage > 0.75 { 1.0 } else { 0.0 }, 8.0 * p.traits.heights);
        speech.remark(site, Event::Dive, p);
    }
    if gold {
        p.feel(4.0 * p.traits.greed, 0.0);
        speech.remark(site, Event::Gold, p);
    }
    if eaten {
        p.feel(0.0, 6.0 * (1.0 - p.traits.affinity));
        speech.remark(site, Event::Ate, p);
    }
    if home < 600.0 && !was.near_home {
        speech.remark(site, Event::NearHome, p);
    }
    was.near_home = home < if was.near_home { 1000.0 } else { 600.0 };
    // the head turned right round to her
    if c.from_head && c.look.x.abs() > 1.9 && was.looked <= 0.0 && !in_claw {
        was.looked = 40.0;
        speech.remark(site, Event::Looked, p);
    }
    if p.trust >= STAYS && !p.stays {
        p.stays = true;
        tally.tell(format!("{} has chosen to stay with you", who(site).name));
        speech.say(site, Event::Stays, p);
    }
    if quiet && !p.taken && speech.since > if p.friend() { CHATS } else { 1.5 * CHATS } {
        speech.turn += 1;
        let words = if p.quirk == Quirk::Sleepy && speech.turn % 2 == 0 { "Zzz... five more minutes..." } else { p.next_muse() };
        speech.put(site, words);
    }
}

/// Life in the lair: comfort, quarrels, the builder at work, and those who run away while the dragon is out.
fn court(wish: Res<Wish>, mut bonds: ResMut<Bonds>, mut lair: ResMut<Lair>, mut boons: ResMut<Boons>, mut speech: ResMut<Speech>, mut tally: ResMut<Tally>, mut was_in: Local<bool>, mut built: Local<f32>, mut sulk: Local<f32>, dragon: Query<&Flight, With<Dragon>>) {
    let Ok(f) = dragon.single() else { return };
    let dt = wish.dt / 60.0;
    let here = lair::near(f.pos.x, f.pos.z, lair::GROUNDS);
    let residents: Vec<usize> = bonds.residents().collect();
    if here != *was_in {
        *was_in = here;
        if let Some(i) = residents.first() {
            speech.remark(*i, if here { Event::Greeting } else { Event::LeftBehind }, bonds.her(*i));
        }
    }
    *sulk -= wish.dt;
    for i in &residents {
        let quarrels = !bonds.concord() && residents.iter().any(|j| quarrel(bonds.her(*i), bonds.her(*j)));
        let p = bonds.her_mut(*i);
        p.dwell(lair.comfort(), dt);
        if quarrels {
            p.feel(-QUARREL * dt, 0.0);
            if here && *sulk <= 0.0 {
                *sulk = 60.0;
                speech.remark(*i, Event::Quarrel, p);
            }
        }
        if here && p.friend() && speech.since > CHATS {
            speech.turn += 1;
            let words = if speech.turn % 3 == 0 { p.nature().chats[2] } else { p.next_muse() };
            speech.put(*i, words);
        }
        if !here && p.stir(dt) {
            bonds.flee.push(*i);
            let p = bonds.her_mut(*i);
            p.at_lair = false;
            let she = who(*i).name;
            if p.kind == Kind::Deceptive {
                let gone = (tally.gold as f32 * STEALS) as u32;
                tally.gold -= gone;
                tally.tell(format!("{she} was a thief! She has run off with {gone} gold"));
            } else if p.quirk == Quirk::Hunter {
                boons.exposed = true;
                tally.tell(format!("{she} was sent to hunt you\nShe has fled, and knows where you can be hurt"));
            } else {
                tally.tell(format!("{she} has run away from your lair"));
            }
        }
    }
    let build = bonds.power(Power::Build);
    if build > 0.0 && lair.furniture < lair::PIECES {
        *built += build * dt / 2.0;
        if *built >= 1.0 {
            *built = 0.0;
            lair.furniture += 1;
            tally.tell("Your lair has been furnished a little more");
        }
    }
}

/// What the gifts do, and the tribute of the places.
fn gifts(wish: Res<Wish>, mut life: ResMut<Life>, mut bonds: ResMut<Bonds>, mut boons: ResMut<Boons>, mut tally: ResMut<Tally>, lair: Res<Lair>, mut last_roar: Local<f32>, dragon: Query<&Flight, With<Dragon>>) {
    let Ok(f) = dragon.single() else { return };
    let dt = wish.dt;
    bonds.since_harm += dt;
    bonds.fade(dt / 60.0);
    *last_roar -= dt;
    if wish.controls.roar && *last_roar <= 0.0 && (0..sites().len()).any(|i| !bonds.peaceful(i) && sites()[i].centre.distance(f.pos.xz()) < TALKS_WITHIN) {
        *last_roar = 30.0;
        bonds.dread(3.0);
    }
    let lessons = boons.lessons as f32;
    life.heal((HEALS * bonds.power(Power::Healing) + LESSON_HEALS * lessons) * dt);
    life.guard = (WARDS * bonds.power(Power::Ward) + PLATES * lair.armour as f32).min(0.6) - if boons.exposed { EXPOSED } else { 0.0 };
    boons.breath = 1.0 + BURNS * bonds.power(Power::Breath) + LESSON_BURNS * lessons + HOTTER * lair.heat as f32;
    boons.beasts = 1.0 - (0.9 * bonds.power(Power::Beasts)).min(0.7);
    if boons.lessons < LESSONS {
        boons.lesson += bonds.power(Power::Lore) * dt;
        if boons.lesson > LESSON {
            (boons.lesson, boons.lessons) = (0.0, boons.lessons + 1);
            tally.tell(format!("Dragon lore {} of {LESSONS}: your fire burns hotter, you heal faster", boons.lessons));
        }
    }
    let (peace, dread) = (bonds.power(Power::Peace), bonds.power(Power::Dread).max(if bonds.dread >= DREADED { DREAD_PAYS * bonds.dread / 100.0 } else { 0.0 }));
    let more = 1.0 + TRIBUTE_MORE * bonds.power(Power::Tribute) + 0.1 * bonds.residents().filter(|i| bonds.her(*i).friend()).count() as f32;
    for i in 0..sites().len() {
        let far = sites()[i].centre.distance(f.pos.xz());
        if peace > 0.0 && far < TALKS_WITHIN && !bonds.peaceful(i) && bonds.since_harm > TALKS_AFTER {
            bonds.thank(i, TALKS * peace * dt);
            if bonds.peaceful(i) {
                tally.tell(format!("{} has listened: it fears you no longer", name(i)));
            }
        }
        let bound = bonds.stance(i) == Stance::Bonded;
        let cowed = dread > 0.0 && !bonds.peaceful(i);
        if bound || cowed {
            bonds.due[i] = (bonds.due[i] + TRIBUTE * dt / 60.0 * if bound { 1.0 } else { 2.0 * dread }).min(TRIBUTE_MOST);
            if bonds.due[i] >= 10.0 && far < HAVEN && (bound || wish.controls.roar) {
                let gold = (bonds.due[i] * more).round();
                bonds.due[i] = 0.0;
                tally.gold += gold as u32;
                tally.tell(if bound { format!("{} gives you {gold:.0} gold", name(i)) } else { format!("{} trembles and pays {gold:.0} gold", name(i)) });
            }
        }
    }
}

/// Around the cursed one strange things happen; when she trusts the dragon wholly, the curse breaks.
fn omens(wish: Res<Wish>, mut life: ResMut<Life>, mut bonds: ResMut<Bonds>, mut boons: ResMut<Boons>, mut speech: ResMut<Speech>, mut tally: ResMut<Tally>, mut n: Local<u32>, dragon: Query<&Flight, With<Dragon>>) {
    let Some(site) = bonds.with().filter(|i| bonds.her(*i).kind == Kind::Cursed) else { return };
    if !dragon.single().is_ok_and(|f| f.flying()) {
        return;
    }
    let p = bonds.her_mut(site);
    if p.trust >= STAYS {
        // free of it she is what she always was: a sorceress
        p.kind = Kind::Sorceress;
        tally.gold += 300;
        tally.tell(format!("The curse on {} is broken!\n300 gold fall out of the empty air", who(site).name));
        speech.say(site, Event::CurseBroken, p);
        return;
    }
    boons.omen += wish.dt;
    if boons.omen < OMENS {
        return;
    }
    boons.omen = 0.0;
    *n += 1;
    match *n % 3 {
        1 => {
            tally.gold += 60;
            tally.tell("Pale lights dance ahead of you, and leave 60 gold behind");
        }
        2 => {
            life.heal(200.0);
            tally.tell("Cold blue fire runs over your wings and closes your wounds");
        }
        _ => {
            p.feel(3.0, 12.0);
            tally.tell("For a moment the sun goes out. She holds on to you");
        }
    }
    speech.say(site, Event::Omen, p);
}

/// An arrow of hers on its way.
#[derive(Component)]
struct Shaft {
    to: Entity,
    left: f32,
}
/// The warrior shoots from the dragon's back at what is near.
fn archer(mut commands: Commands, wish: Res<Wish>, bonds: Res<Bonds>, duel: Res<Duel>, look: Option<Res<MissileLook>>, mut rest: Local<f32>, dragon: Query<&Flight, With<Dragon>>) {
    let Ok(f) = dragon.single() else { return };
    *rest -= wish.dt;
    let much = bonds.power(Power::Fight);
    if much <= 0.0 || *rest > 0.0 || bonds.back.is_none() {
        return;
    }
    let Some(foe) = duel.foes.iter().filter(|x| x.at.distance(f.pos) < SHOOTS_WITHIN).min_by(|a, b| a.at.distance(f.pos).total_cmp(&b.at.distance(f.pos))) else { return };
    *rest = SHOOTS_EVERY / much;
    let from = f.pos + f.rotation() * Vec3::new(0.0, 1.8, 1.5);
    let mut e = commands.spawn((Shaft { to: foe.entity, left: from.distance(foe.at) / SHAFT_SPEED }, Transform::from_translation(from)));
    if let Some(l) = look {
        e.insert((Mesh3d(l.arrow.clone()), MeshMaterial3d(l.wood.clone())));
    }
}
fn shafts(mut commands: Commands, wish: Res<Wish>, duel: Res<Duel>, mut q: Query<(Entity, &mut Shaft, &mut Transform)>) {
    for (e, mut s, mut t) in &mut q {
        let foe = duel.foes.iter().find(|x| x.entity == s.to);
        let Some(foe) = foe.filter(|_| s.left > 0.0) else {
            if let Some(foe) = foe {
                commands.entity(foe.entity).insert(Bitten(SHOOTS_HARM));
            }
            commands.entity(e).despawn();
            continue;
        };
        let to = foe.at - t.translation;
        let step = (wish.dt / s.left).min(1.0);
        t.translation += to * step;
        t.rotation = Quat::from_rotation_arc(Vec3::Z, to.normalize_or(Vec3::Z));
        s.left -= wish.dt;
    }
}

/// The lookout calls when something hunts the dragon.
fn lookout(wish: Res<Wish>, bonds: Res<Bonds>, duel: Res<Duel>, mut speech: ResMut<Speech>, mut rest: Local<f32>, dragon: Query<&Flight, With<Dragon>>) {
    let Ok(f) = dragon.single() else { return };
    *rest -= wish.dt;
    let Some(site) = bonds.with().filter(|_| *rest <= 0.0 && bonds.power(Power::Lookout) > 0.0) else { return };
    if let Some(foe) = duel.foes.iter().filter(|x| x.hunting && x.at.distance(f.pos) < WARNS_WITHIN).min_by(|a, b| a.at.distance(f.pos).total_cmp(&b.at.distance(f.pos))) {
        let height = if foe.at.y > f.pos.y + 25.0 { ", above us" } else if foe.at.y < f.pos.y - 25.0 { ", below us" } else { "" };
        speech.put(site, &format!("Look out, a {} {}{height}!", foe.name, bearing(f, foe.at.xz())));
        *rest = WARNS_AGAIN;
    }
}

/// A chest the dragon comes near is its own.
fn dig(mut commands: Commands, mut hoards: ResMut<Hoards>, mut tally: ResMut<Tally>, dragon: Query<&Flight, With<Dragon>>, q: Query<(Entity, &Chest, &Transform)>) {
    let Ok(f) = dragon.single() else { return };
    for (e, c, t) in &q {
        if t.translation.xz().distance(f.pos.xz()) < CHEST_REACH && above_ground(f) < CHEST_REACH {
            hoards.left[c.0] = false;
            hoards.told = hoards.told.filter(|i| *i != c.0);
            tally.gold += chest_gold(c.0) as u32;
            tally.tell(format!("A chest of gold: {:.0}", chest_gold(c.0)));
            commands.entity(e).despawn();
        }
    }
}

impl Bonds {
    /// How much of this the dragon has from its princesses: from the one with it, and for some things from its court.
    pub fn power(&self, p: Power) -> f32 {
        let court = self.residents().filter(|_| p.at_court()).map(|i| self.her(i).power(p));
        self.with().map(|i| self.her(i).power(p)).into_iter().chain(court).fold(0.0, f32::max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// One who has known the dragon for long: her story is told, and nothing holds her trust back.
    fn woman(kind: Kind, quirk: Quirk) -> Person {
        Person { tale: 5, hearts: HEART_TALKS, met: true, ..stranger(kind, quirk) }
    }
    fn stranger(kind: Kind, quirk: Quirk) -> Person {
        Person { plot: [0; 4], seed: 0, ..Person::new(kind, quirk, &mut 7) }
    }
    /// The best answer to what she asks now; in her story only.
    fn answers_well(p: &mut Person) -> bool {
        p.deep().copied().is_some_and(|h| answers(p, &h))
    }
    fn answers(p: &mut Person, h: &Heart) -> bool {
        let best = (0..3).max_by(|a, b| h.replies[*a].trust.total_cmp(&h.replies[*b].trust)).unwrap();
        p.replied(h, best).is_some()
    }

    /// All that she has on her mind for now, with time between.
    fn talk_it_out(p: &mut Person) {
        p.brooding = 0.0;
        while answers_well(p) {
            p.brooding = 0.0;
        }
    }

    #[test]
    fn she_says_so_when_her_trust_passes_a_step() {
        for n in &NATURES {
            let mut p = Person { fear: 0.0, trust: 5.0, met: true, step: 0, best: 0, ..stranger(n.kind, Quirk::Sleepy) };
            assert!(p.turned().is_none());
            for (i, t) in STEPS.iter().enumerate() {
                assert!(p.ahead().contains(&format!("{t:.0}")));
                p.trust = *t;
                assert_eq!(p.turned().unwrap().0, voices::voice(n.kind).turns[i]);
                assert!(p.turned().is_none(), "once");
                assert_eq!(p.thinks(), voices::voice(n.kind).thinks[i + 1]);
            }
            p.trust = STAYS - 1.0;
            assert!(p.turned().is_none(), "a little less does not count");
            p.trust = 50.0;
            assert_eq!(p.turned().unwrap().0, voices::FELL[2]);
            p.trust = 63.0;
            assert_eq!(p.turned().unwrap().0, voices::REGAINED[2], "and back");
        }
        // she tells all her thoughts before she begins again
        let mut p = Person { trust: 50.0, fear: 0.0, ..woman(Kind::Merry, Quirk::Sleepy) };
        assert_eq!((0..6).map(|_| p.next_muse()).collect::<std::collections::HashSet<_>>().len(), 6);
    }

    #[test]
    fn most_of_them_are_good_company() {
        let games: Vec<Vec<Kind>> = (1..400).map(|s| Person::roll(s).iter().map(|p| p.kind).collect()).collect();
        let bad = |g: &Vec<Kind>| g.iter().filter(|k| BAD_ONES.contains(k)).count();
        assert!(games.iter().all(|g| bad(g) <= 1 && g.iter().filter(|k| KIND_ONES.contains(k)).count() >= 2));
        let share = games.iter().filter(|g| bad(g) == 1).count() as f32 / games.len() as f32;
        assert!((0.15..0.35).contains(&share), "{share}");
    }

    #[test]
    fn nobody_is_a_friend_at_first_sight_and_a_good_talk_opens_the_door() {
        for n in &NATURES {
            for o in &ODDITIES {
                let mut p = stranger(n.kind, o.quirk);
                // even if the dragon has saved her village before they met, twice
                p.home_saved();
                p.home_saved();
                assert!(p.trust < 35.0 && !p.friend(), "{:?} {:?}: {}", n.kind, o.quirk, p.trust);
                // but she is the offering, and goes
                assert!(p.goes() && p.steps_in() && p.willing() == (o.quirk != Quirk::Acrophobic), "{:?} {:?}", n.kind, o.quirk);
                assert!(p.fear > 0.0 || o.quirk == Quirk::Worshipper || n.kind == Kind::Cruel, "{:?}", n.kind);
                // what is right for her, and an answer to what she asks: then she does not think of running, but nobody is a
                // friend yet
                p.met = true;
                let mut gestures = 0;
                while p.skittish() && gestures < 12 {
                    let best = reactions(n.kind).into_iter().max_by(|a, b| (a.0 - a.1).total_cmp(&(b.0 - b.1))).unwrap();
                    p.feel(best.0 * 0.6f32.powi(gestures), best.1 * 0.6f32.powi(gestures));
                    answers_well(&mut p);
                    gestures += 1;
                }
                assert!(gestures < 5, "{:?} {:?}: trust {} fear {}", n.kind, o.quirk, p.trust, p.fear);
                assert!(!p.friend() && p.trust < RIDES, "{:?} {:?}: {}", n.kind, o.quirk, p.trust);
            }
        }
    }

    #[test]
    fn only_a_bad_accident_keeps_her_from_going() {
        for n in NATURES.iter().filter(|n| n.kind != Kind::Cruel) {
            let mut p = Person { fear: 100.0, trust: 0.0, declined: 200.0, ..stranger(n.kind, Quirk::Sleepy) };
            assert!(p.willing() && p.steps_in() && !p.closed() && p.holds_back(true).is_none(), "{:?}: scared to death, and she goes", n.kind);
            assert_ne!(p.wish(Some(Place::Back), 0.0), Some(Want::GoHome));
            // a roof or two is forgiven, half a village is not
            p.harm(GRUDGE / 2.0, true);
            assert!(p.goes());
            p.harm(GRUDGE, true);
            assert!(!p.goes() && !p.steps_in() && p.holds_back(false).unwrap().contains("harmed her village"), "{:?}", n.kind);
            assert_eq!(p.wish(Some(Place::Back), 0.0), Some(Want::GoHome));
            assert!(Person { trust: GOES, ..p.clone() }.goes(), "one who trusts the dragon that much forgives it");
            p.home_saved();
            assert!(p.goes());
        }
        let p = Person { trust: 51.0, fear: 0.0, ..stranger(Kind::Scholar, Quirk::Acrophobic) };
        assert!(p.goes() && p.holds_back(true).unwrap().contains("heights") && p.holds_back(false).is_none());
        assert!(Person { taken: true, ..p }.holds_back(true).unwrap().contains("amends"));
    }

    /// Seconds before the dragon until she runs, if she does within three minutes.
    fn holds_out(mut p: Person) -> Option<u32> {
        (0..180).find(|_| p.falters(1.0))
    }
    #[test]
    fn who_is_too_afraid_runs_unless_she_is_calmed() {
        let with = |k, fear| Person { fear, trust: 10.0, flighty: 0.0, ..stranger(k, Quirk::Sleepy) };
        let (little, much) = (holds_out(with(Kind::Frightened, 55.0)).unwrap(), holds_out(with(Kind::Frightened, 90.0)).unwrap());
        assert!(much < little && much >= 10, "there is time to calm her: {much} {little}");
        assert!(holds_out(with(Kind::Warrior, 60.0)).is_none() && holds_out(with(Kind::Warrior, 95.0)).is_some());
        assert!(holds_out(with(Kind::Frightened, 30.0)).is_none());
        for p in [Person { stays: true, ..with(Kind::Frightened, 90.0) }, Person { cowed: true, ..with(Kind::Frightened, 90.0) }] {
            assert!(holds_out(p).is_none());
        }
        // calmed, she gathers herself; caught once, she gives it up for a good while
        let mut p = with(Kind::Frightened, 90.0);
        (0..10).for_each(|_| assert!(!p.falters(1.0)));
        assert!(p.trembles() > 0.5 && p.to_calm().unwrap().contains("about to run"));
        p.fear = 20.0;
        (0..60).for_each(|_| assert!(!p.falters(1.0)));
        assert!(p.nerve == 0.0 && p.to_calm().is_none());
        p.fear = 90.0;
        p.resigned(true);
        assert!(holds_out(Person { fear: 90.0, ..p.clone() }).is_none_or(|t| t as f32 > RESIGNED) && !p.taken && p.goes());
        // asked aboard at the wrong moment
        let mut p = with(Kind::Frightened, 90.0);
        assert!(!p.balks() && !p.balks() && p.balks());
    }

    #[test]
    fn she_wants_to_be_rescued_or_not() {
        let with = |trust, fear| Person { trust, fear, ..stranger(Kind::Merry, Quirk::Sleepy) };
        assert!(with(10.0, 60.0).wants_rescue() && !with(30.0, 10.0).wants_rescue() && !with(60.0, 20.0).wants_rescue());
        assert!(Person { taken: true, ..with(8.0, 10.0) }.wants_rescue());
        assert!(!Person { taken: true, way: 3, ..with(30.0, 10.0) }.wants_rescue(), "she wonders about it by now");
        assert!(Person { taken: true, way: 3, ..with(30.0, 40.0) }.wants_rescue());
        assert!(!Person { quirk: Quirk::Exiled, ..with(5.0, 90.0) }.wants_rescue(), "back to whom?");
    }

    #[test]
    fn small_talk_follows_how_things_stand_and_does_not_repeat_itself() {
        use crate::talks::chats;
        let state = |p: &Person| p.heart().and_then(|h| h.chat).map(|n| chats()[n].state);
        for k in talks::KINDS {
            let told = |trust, fear, name| Person { trust, fear, name, ..woman(k, Quirk::Sleepy) };
            let mut every = HashSet::new();
            for (trust, fear, name) in [(5.0, 80.0, (0.0, 0.0)), (30.0, 10.0, (0.0, 0.0)), (50.0, 0.0, (0.0, 0.0)), (75.0, 0.0, (0.0, 0.0)), (95.0, 0.0, (0.0, 0.0)), (30.0, 10.0, (0.0, 60.0)), (75.0, 0.0, (0.0, 60.0)), (50.0, 0.0, (80.0, 0.0))] {
                let mut p = told(trust, fear, name);
                // twenty talks, and never the same one twice
                for _ in 0..20 {
                    p.chatted = 0.0;
                    (p.trust, p.fear) = (trust, fear);
                    let h = p.heart().unwrap();
                    assert!(p.fits(state(&p).unwrap()) && every.insert((h.asks, trust as u32, fear as u32, name.1 as u32, name.0 as u32)), "{k:?}: {}", h.asks);
                    assert!(answers(&mut p, &h) && p.heart().is_none(), "and a rest");
                }
            }
            // a fright turns the talk at once
            assert_eq!(state(&told(30.0, 80.0, (0.0, 0.0))), Some(State::Afraid));
            assert!(state(&Person { taken: true, ..told(5.0, 10.0, (0.0, 0.0)) }) == Some(State::Captive));
            assert!(told(50.0, 0.0, (0.0, 60.0)).fits(State::CruelFriend) == (k != Kind::Cruel));
            // the right gesture calms one who is afraid
            let mut p = told(5.0, 80.0, (0.0, 0.0));
            let h = p.heart().unwrap();
            assert!(answers(&mut p, &h) && p.fear < 70.0, "{k:?}");
        }
        // no two women of a game begin with the same talks
        let mut first = HashSet::new();
        for p in Person::roll(5) {
            let mut p = Person { trust: 30.0, fear: 10.0, hearts: HEART_TALKS, ..p };
            for _ in 0..8 {
                p.chatted = 0.0;
                let h = p.heart().unwrap();
                assert!(first.insert(h.asks), "{}", h.asks);
                (p.trust, p.fear) = (30.0, 10.0);
                p.replied(&h, 0);
                (p.trust, p.fear) = (30.0, 10.0);
            }
        }
    }

    #[test]
    fn what_she_wants_depends_on_her_fear_and_on_the_dragons_name() {
        for k in talks::KINDS {
            let of = |fear: f32, name| (0..40).filter_map(|i| Person { fear, trust: 25.0, granted: i, name, ..stranger(k, Quirk::Sleepy) }.wish(Some(Place::Back), 1.0)).collect::<Vec<_>>();
            let afraid = of(70.0, (0.0, 0.0));
            assert!(afraid.len() == 40 && afraid.iter().all(|w| w.calming()), "{k:?}: {afraid:?}");
            assert!(afraid.iter().filter(|w| w.refrains()).count() > 15 && afraid.iter().any(|w| !w.refrains()), "most of all to be let alone");
            assert!(of(10.0, (0.0, 0.0)).iter().all(|w| *w == hearts::tale(k)[0].want), "else her story goes on");
        }
        let p = Person { fear: 0.0, trust: 30.0, name: (0.0, 60.0), ..stranger(Kind::Kindhearted, Quirk::Sleepy) };
        assert!(AMENDS.contains(&p.wish(Some(Place::Back), 1.0).unwrap()), "she asks a cruel dragon for amends");
        // calmed in the middle of it, she still wants what she asked for; terrified, no longer what frightens her
        let p = Person { fear: 10.0, trust: 25.0, want: Some(Want::NoFire), ..stranger(Kind::Scholar, Quirk::Sleepy) };
        assert_eq!(p.wish(Some(Place::Back), 1.0), Some(Want::NoFire));
        assert_ne!(Person { fear: 80.0, want: Some(Want::Dive), ..p }.wish(Some(Place::Back), 1.0), Some(Want::Dive));
        // every wish is said in three ways, and every game has other tasks
        for w in Want::ALL {
            assert!(!w.info().2.is_empty() || (0..3).all(|i| talks::asks_for(w, i).is_some()), "{w:?}");
        }
        let plots: HashSet<_> = (1..40).map(|s| Person::roll(s)[0].plot).collect();
        assert!(plots.len() > 20, "{}", plots.len());
        for (step, plot) in (0..4).flat_map(|s| (0..3).map(move |p| (s, p))) {
            let p = Person { tale: step, plot: [plot; 4], ..stranger(Kind::Merry, Quirk::Sleepy) };
            assert_eq!(p.task().unwrap().says == hearts::tale(Kind::Merry)[step].says, plot == 0);
        }
    }

    #[test]
    fn kindness_alone_goes_only_so_far_and_her_whole_story_goes_all_the_way() {
        for n in &NATURES {
            let mut p = Person { met: true, fear: 0.0, ..stranger(n.kind, Quirk::Sleepy) };
            (0..600).for_each(|_| p.fly(false, 1.0));
            assert!(p.trust <= SMALL_THINGS && !p.friend(), "ten hours of flying: {}", p.trust);
            let mut p = Person { met: true, fear: 0.0, trust: 20.0, ..stranger(n.kind, Quirk::Sleepy) };
            let mut steps = Vec::new();
            for i in 0..5 {
                assert!(!p.stays, "{:?}", n.kind);
                p.content = 0.0;
                talk_it_out(&mut p);
                assert_eq!(p.wish(Some(Place::Back), 1.0), Some(hearts::tale(n.kind)[i].want));
                let want = p.wish(Some(Place::Back), 1.0).unwrap();
                p.grant(want);
                // and time together between them
                (0..4).for_each(|_| p.fly(false, 1.0));
                steps.push(p.trust);
            }
            assert!(steps[0] < 62.0 && steps[1] < STAYS && steps[4] >= STAYS, "{:?}: {steps:?}", n.kind);
            talk_it_out(&mut p);
            assert_eq!((p.tale, p.hearts), (5, HEART_TALKS), "{:?}", n.kind);
        }
    }

    #[test]
    fn a_wrong_answer_closes_her_heart_for_a_while() {
        let mut p = Person { fear: 0.0, ..stranger(Kind::Scholar, Quirk::Sleepy) };
        let before = p.trust;
        let h = p.heart().unwrap();
        let bad = h.replies.iter().position(|r| r.trust < 0.0).unwrap();
        p.replied(&h, bad);
        assert!(p.trust < before && p.hearts == 0 && p.heart().is_none());
        p.brooding = 0.0;
        assert!(answers_well(&mut p) && p.hearts == 1, "and she asks once more");
        // meanwhile there is small talk
        p.chatted = 0.0;
        assert!(p.deep().is_none() && p.heart().unwrap().chat.is_some());
    }

    #[test]
    fn she_was_carried_off_and_became_a_friend() {
        for n in &NATURES {
            let mut p = stranger(n.kind, Quirk::Sleepy);
            p.feel(-15.0, 25.0);
            p.carried_off();
            assert!(p.taken && p.trust < 10.0 && !p.steps_in() && p.deep().is_none());
            // no gifts, no caresses and no time make up for it
            (0..100).for_each(|_| p.dwell(1.0, 1.0));
            assert!(p.trust <= 8.0 && !p.friend(), "{}", p.trust);
            for (i, t) in hearts::CAPTIVE.iter().enumerate() {
                p.content = 0.0;
                assert!(p.taken && !p.willing());
                assert_eq!(p.wish(Some(Place::Claw), 0.0), Some(t.want));
                p.want = Some(t.want);
                assert!(p.speaks_wish() == Some(t.says) && p.grant(t.want) == Some(t.thanks));
                if i == 0 {
                    assert!(p.steps_in() && p.heart().unwrap().asks == hearts::WHY.asks, "now she asks why");
                    p.content = 0.0;
                    assert!(p.wish(None, 0.0).is_none(), "no amends before that");
                    assert!(answers_well(&mut p) && p.heart().is_none());
                }
            }
            assert!(!p.taken && p.forgave && p.friend() && p.willing() && p.trust < 55.0, "{:?}: {}", n.kind, p.trust);
            // it is harder with her from now on than with one who came by herself
            let (mut one, mut other) = (Person { trust: 50.0, ..p.clone() }, Person { trust: 50.0, stolen: false, ..p.clone() });
            one.win(10.0, 0.0);
            other.win(10.0, 0.0);
            assert!(one.trust < other.trust - 1.5);
            // and then her own story begins
            p.content = 0.0;
            assert_eq!(p.wish(Some(Place::Back), 1.0), Some(hearts::tale(n.kind)[0].want));
        }
        let mut exile = stranger(Kind::Scholar, Quirk::Exiled);
        exile.carried_off();
        assert!(!exile.taken, "who has no home is not robbed of it");
    }

    #[test]
    fn she_speaks_differently_at_every_step_of_trust() {
        let mut s = Speech::default();
        for n in &NATURES {
            let mut said = std::collections::HashSet::new();
            for (trust, fear) in [(0.0, 80.0), (25.0, 20.0), (50.0, 0.0), (75.0, 0.0), (95.0, 0.0)] {
                let p = Person { trust, fear, ..stranger(n.kind, Quirk::Sleepy) };
                s.say(0, Event::Greeting, &p);
                assert!(said.insert(s.text.clone()), "{:?}: {}", n.kind, s.text);
                (0..4).for_each(|k| assert!(p.muses(k).len() > 8));
            }
        }
        let p = Person { taken: true, ..stranger(Kind::Scholar, Quirk::Sleepy) };
        s.say(0, Event::Greeting, &p);
        assert!(s.text.contains(hearts::TAKEN_GREETS[0]));
        s.say(0, Event::Offered, &Person { taken: false, stolen: true, ..p });
        assert!(s.text.contains(hearts::YOU_AGAIN));
    }

    #[test]
    fn a_captive_always_has_a_next_step_to_show() {
        let f = Flight::standing(0.0, 0.0, 0.0);
        let mut p = Person { met: true, ..stranger(Kind::Scholar, Quirk::Sleepy) };
        assert!(p.wants_told(0, &f).is_none());
        p.carried_off();
        let told = |p: &Person| p.wants_told(0, &f).unwrap();
        assert!(told(&p).contains("step 1 of 5") && told(&p).contains("in peace"));
        p.want = Some(Want::Quiet);
        assert!(told(&p).contains("sit on the ground"));
        p.so_far = 5.0;
        assert!(told(&p).contains("(15 s more)"));
        p.grant(Want::Quiet);
        assert!(told(&p).contains("step 2 of 5") && told(&p).contains("on her mind"));
        let h = p.heart().unwrap();
        let bad = h.replies.iter().position(|r| r.trust < 0.0).unwrap();
        p.replied(&h, bad);
        assert!(told(&p).contains("ask again in 240 s"));
        p.brooding = 0.0;
        assert!(answers_well(&mut p));
        p.want = Some(Want::Flowers);
        assert!(p.needs_flowers() && told(&p).contains("the nearest meadow is"));
        p.flowers = true;
        assert!(!p.needs_flowers() && told(&p).contains("beside her"));
    }

    #[test]
    fn a_meadow_is_never_far() {
        assert!(meadows().len() > 20, "{}", meadows().len());
        for s in sites() {
            let far = meadow_near(s.centre).unwrap().xz().distance(s.centre);
            assert!(far < 1200.0, "{far}");
        }
    }

    #[test]
    fn there_is_a_peak_to_land_on() {
        let n = 300;
        let at = |i: i32| (i as f32 / n as f32 - 0.5) * (terrain::SIZE - 1000.0);
        let level = (0..n * n).filter(|k| {
            let (x, z) = (at(k % n), at(k / n));
            let y = terrain::height(x, z);
            y > PEAK && [(6.0, 0.0), (0.0, 6.0)].iter().all(|(a, b)| (terrain::height(x + a, z + b) - y).abs() < 2.5)
        }).count();
        assert!(level > 30, "{level}");
    }

    #[test]
    fn every_game_has_other_women_and_each_is_one_of_a_kind() {
        let kinds = |seed: u32| Person::roll(seed).iter().map(|p| (p.kind, p.quirk)).collect::<Vec<_>>();
        for seed in 1..60 {
            let k = kinds(seed);
            assert_eq!(k.len(), WOMEN.len());
            for (i, a) in k.iter().enumerate() {
                assert!(k[..i].iter().all(|b| b.0 != a.0 && b.1 != a.1), "{seed}: {k:?}");
            }
            assert_eq!(k[5].0, Kind::Sorceress, "Eleanor");
        }
        assert!((2..10).any(|s| kinds(s) != kinds(1)));
        assert!((1..80).flat_map(kinds).map(|k| k.0 as usize).collect::<std::collections::HashSet<_>>().len() == NATURES.len(), "all of them turn up");
        let mut names: Vec<&str> = (0..sites().len()).filter(|i| offers(*i)).map(|i| who(i).name).collect();
        assert_eq!(names.len(), WOMEN.len());
        names.sort();
        names.dedup();
        assert_eq!(names.len(), WOMEN.len(), "one for each village");
        assert!(WOMEN.iter().all(|w| std::path::Path::new(&format!("assets/models/town/{}.glb", w.model)).exists()));
    }

    #[test]
    fn they_differ_in_what_they_like() {
        let minutes = |mut p: Person, claw: bool| {
            let before = p.trust;
            p.fear = 0.0;
            (0..10).for_each(|_| p.fly(claw, 0.5));
            p.trust - before
        };
        let friend = |q: Quirk| Person { trust: 50.0, ..woman(Kind::Scholar, q) };
        assert!(minutes(friend(Quirk::Sleepy), false) > minutes(friend(Quirk::Sleepy), true));
        assert!(minutes(friend(Quirk::Acrophobic), true) > minutes(friend(Quirk::Acrophobic), false));
        let harmed = |k: Kind, q: Quirk, own: bool| {
            let mut p = Person { trust: 50.0, ..woman(k, q) };
            p.harm(10.0, own);
            p.trust - 50.0
        };
        assert!(harmed(Kind::Kindhearted, Quirk::Sleepy, false) < -3.0 && harmed(Kind::Cruel, Quirk::Sleepy, false) > 0.0);
        assert!(harmed(Kind::Kindhearted, Quirk::Sleepy, true) < harmed(Kind::Kindhearted, Quirk::Sleepy, false) && harmed(Kind::Warrior, Quirk::Rebellious, true) < 0.0, "not even a rebel wants her town burnt");
        let (mut brave, mut timid) = (woman(Kind::Warrior, Quirk::Sleepy), woman(Kind::Frightened, Quirk::Sleepy));
        (brave.fear, timid.fear) = (0.0, 0.0);
        brave.feel(0.0, 20.0);
        timid.feel(0.0, 20.0);
        assert!(timid.fear > brave.fear + 5.0);
    }

    /// Minutes alone in the lair until she runs; none within an hour.
    fn stays_for(mut p: Person, comfort: f32) -> Option<u32> {
        (0..60).find(|_| {
            p.dwell(comfort, 1.0);
            p.stir(1.0)
        })
    }
    #[test]
    fn the_unhappy_run_away_and_the_contented_stay() {
        let with = |k, q, trust, fear| Person { trust, fear, ..woman(k, q) };
        let afraid = stays_for(with(Kind::Frightened, Quirk::Sleepy, 10.0, 70.0), 0.0);
        assert!(afraid.is_some_and(|m| (1..10).contains(&m)), "{afraid:?}");
        assert_eq!(stays_for(with(Kind::Scholar, Quirk::Sleepy, 70.0, 0.0), 0.5), None);
        assert_eq!(stays_for(with(Kind::Frightened, Quirk::Exiled, 10.0, 70.0), 0.0), None, "nowhere to go");
        assert!(stays_for(with(Kind::Deceptive, Quirk::Sleepy, 45.0, 0.0), 0.3).is_some(), "the thief");
        assert_eq!(stays_for(with(Kind::Deceptive, Quirk::Sleepy, 70.0, 0.0), 0.8), None, "won over");
        assert_eq!(stays_for(Person { stays: true, ..with(Kind::Frightened, Quirk::Sleepy, 90.0, 60.0) }, 0.0), None);
    }

    #[test]
    fn gifts_need_trust_and_some_work_from_the_lair() {
        let mut b = Bonds::default();
        let site = (0..sites().len()).find(|i| offers(*i)).unwrap();
        *b.her_mut(site) = Person { trust: 30.0, fear: 0.0, ..woman(Kind::Spoiled, Quirk::Musician) };
        b.back = Some(site);
        assert_eq!((b.power(Power::Tribute), b.power(Power::Healing)), (0.0, 0.0));
        b.her_mut(site).trust = 80.0;
        assert!(b.power(Power::Tribute) > b.power(Power::Healing) && b.power(Power::Healing) > 0.0);
        b.back = None;
        b.her_mut(site).at_lair = true;
        assert!(b.power(Power::Tribute) > 0.0 && b.power(Power::Healing) == 0.0, "she keeps the books, but nobody hears her sing");
        b.her_mut(site).trust = 45.0;
        b.her_mut(site).fear = 90.0;
        assert_eq!(b.power(Power::Tribute), 0.0);
    }

    #[test]
    fn wishes_follow_from_who_she_is_and_how_she_is() {
        let calm = |k, q| Person { trust: 50.0, fear: 0.0, ..woman(k, q) };
        let (back, claw) = (Some(Place::Back), Some(Place::Claw));
        assert_eq!(calm(Kind::Warrior, Quirk::Sleepy).wish(back, 1.0), Some(Want::Fight));
        assert_eq!(calm(Kind::Warrior, Quirk::Sleepy).wish(claw, 1.0), Some(Want::Back));
        assert_eq!(calm(Kind::Warrior, Quirk::Acrophobic).wish(back, 1.0), Some(Want::Claw));
        assert_eq!(Person { homesick: 1.0, ..calm(Kind::Warrior, Quirk::Sleepy) }.wish(back, 1.0), Some(Want::SeeHome));
        assert_eq!(Person { at_lair: true, ..calm(Kind::Warrior, Quirk::Sleepy) }.wish(None, 0.0), Some(Want::Comfort));
        let mut p = calm(Kind::Scholar, Quirk::Sleepy);
        let first = p.wish(back, 1.0).unwrap();
        p.grant(first);
        assert!(p.trust > 58.0 && p.wish(back, 1.0).is_none(), "content for a while");
        p.content = 0.0;
        assert!(p.wish(back, 1.0).is_some_and(|w| w != first), "then something else");
    }

    #[test]
    fn dread_draws_some_and_cruelty_repels_others() {
        let after = |k, dread, cruelty| {
            let mut p = Person { trust: 50.0, fear: 10.0, ..woman(k, Quirk::Sleepy) };
            (0..10).for_each(|_| p.judge(dread, cruelty, 1.0));
            p.trust - 50.0
        };
        // dreaded but just: nobody is lost, so all of them can be won
        for n in &NATURES {
            assert!(after(n.kind, 100.0, 0.0) >= 0.0, "{:?}", n.kind);
        }
        assert!(after(Kind::Cruel, 100.0, 0.0) > 10.0 && after(Kind::Kindhearted, 100.0, 80.0) < -10.0 && after(Kind::Cruel, 100.0, 80.0) > 10.0);
        assert!(after(Kind::Adventurous, 80.0, 0.0) > 5.0 && after(Kind::Adventurous, 80.0, 80.0) < 0.0, "until it goes too far");
    }

    #[test]
    fn fear_makes_her_serve_only_as_long_as_it_lasts() {
        let mut p = Person { trust: 10.0, fear: 80.0, cowed: true, ..woman(Kind::Scholar, Quirk::Sleepy) };
        assert!(p.willing() && !p.friend() && p.power(Power::Lore) > 0.3);
        let trusting = Person { trust: 80.0, fear: 0.0, ..woman(Kind::Scholar, Quirk::Sleepy) };
        assert!(trusting.power(Power::Lore) > p.power(Power::Lore), "trust gives more");
        assert!(Person { trust: 80.0, fear: 60.0, ..trusting.clone() }.power(Power::Lore) > trusting.power(Power::Lore), "awe the most");
        p.fear = 30.0;
        p.judge(0.0, 0.0, 0.01);
        assert!(!p.cowed && p.willing(), "she goes, but no longer serves");
        assert_eq!(p.power(Power::Lore), 0.0);
    }

    #[test]
    fn a_no_is_taken_differently() {
        let no = |k| {
            let mut p = Person { trust: 50.0, fear: 0.0, want: Some(Want::High), ..woman(k, Quirk::Sleepy) };
            assert!(p.refuse() && p.want.is_none());
            p
        };
        assert!(no(Kind::Warrior).trust > 50.0 && no(Kind::Kindhearted).trust < 45.0 && no(Kind::Spoiled).content > 200.0);
        assert!(!Person { want: Some(Want::GoHome), ..woman(Kind::Warrior, Quirk::Sleepy) }.refuse(), "she still wants to go home");
    }

    #[test]
    fn a_wish_is_granted_by_doing_it() {
        let site = (0..sites().len()).find(|i| offers(*i)).unwrap();
        let mut w = World::new();
        let mut b = Bonds::default();
        *b.her_mut(site) = Person { trust: 50.0, fear: 0.0, ..woman(Kind::Adventurous, Quirk::Sleepy) };
        b.back = Some(site);
        w.insert_resource(b);
        w.init_resource::<Lair>();
        w.init_resource::<Speech>();
        w.init_resource::<Tally>();
        w.insert_resource(Hoards { left: [true; CHESTS], told: None });
        w.insert_resource(Wish { dt: 0.05, ..default() });
        let ground = terrain::floor(0.0, 0.0);
        let d = w.spawn((Dragon, Flight { pos: Vec3::new(0.0, ground + 100.0, 0.0), mode: crate::flight::Mode::Air, ..Flight::standing(0.0, 0.0, 0.0) })).id();
        let run = w.register_system(desires);
        (0..3).for_each(|_| w.run_system(run).unwrap());
        assert_eq!((w.resource::<Bonds>().her(site).want, w.resource::<Bonds>().her(site).granted), (Some(Want::High), 0));
        w.get_mut::<Flight>(d).unwrap().pos.y = ground + HIGH + 10.0;
        w.run_system(run).unwrap();
        let p = w.resource::<Bonds>().her(site);
        assert!(p.granted == 1 && p.trust > 58.0 && p.want.is_none());
        // homesick: landing in her village is enough, she stays with the dragon
        w.resource_mut::<Bonds>().her_mut(site).homesick = 1.0;
        w.run_system(run).unwrap();
        let c = sites()[site].centre;
        *w.get_mut::<Flight>(d).unwrap() = Flight::standing(c.x, c.y, 0.0);
        assert!(w.resource::<Bonds>().her(site).want.unwrap().told(site, w.get::<Flight>(d).unwrap()).contains(name(site)));
        w.run_system(run).unwrap();
        assert!(w.resource::<Bonds>().her(site).granted == 2 && w.resource::<Bonds>().with() == Some(site));
    }

    #[test]
    fn everyone_has_something_to_say() {
        let mut s = Speech::default();
        for trust in [5.0, 50.0, 90.0] {
            for n in &NATURES {
                let mut p = Person { trust, fear: 0.0, ..woman(n.kind, Quirk::Fake) };
                for e in [Event::Offered, Event::Aboard, Event::Taken, Event::Greeting, Event::Dive, Event::Free, Event::Growl] {
                    s.say(0, e, &p);
                    assert!(s.text.len() > 8, "{e:?} {trust}");
                }
                assert_eq!((story(&mut p).contains("baker"), p.told), (trust >= 60.0, trust >= 60.0), "a secret");
            }
        }
        assert!(NATURES.iter().any(|n| n.kind == Kind::Deceptive && n.word == "frightened"), "she pretends");
    }

    #[test]
    fn chests_can_be_reached() {
        assert_eq!(chests().len(), CHESTS);
        for (i, p) in chests().iter().enumerate() {
            assert!(p.y > terrain::SEA && (CHEST_GOLD.0..=CHEST_GOLD.1).contains(&chest_gold(i)));
        }
    }
}
