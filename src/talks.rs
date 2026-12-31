//! What the princesses say by how things stand: several hundred small talks, chosen by who she is, how much she trusts the
//! dragon, how afraid she is and what name it has in the land; other tasks for her story; what she cries out when she
//! runs, is caught or is to be rescued; how she asks for something; and what calms her. The words are in `words/*.txt`,
//! read once; here is how they are read and what an answer does. When they come up: `riders`.
//!
//! A talk is a line "? what she asks" and three answers "tone: gesture | what she says to it". The tones are t tender,
//! p proud, s still, f playful, h humble, g generous. Every nature likes four of them ("+t: ...") and dislikes two
//! ("-p: ..."), and says so in one of the lines given there.

use std::sync::OnceLock;

use crate::hearts::{Heart, Reply, Task};
use crate::riders::{Kind, Want};

pub const KINDS: [Kind; 12] = [Kind::Frightened, Kind::Adventurous, Kind::Spoiled, Kind::Warrior, Kind::Sorceress, Kind::Cruel, Kind::Kindhearted, Kind::Merry, Kind::Gentle, Kind::Scholar, Kind::Deceptive, Kind::Cursed];

/// What an answer in a tone she likes does (trust, fear), and one she does not. To one who is afraid the right tone is
/// worth more: it calms her.
const LIKED: (f32, f32) = (3.0, -6.0);
const DISLIKED: (f32, f32) = (-2.0, 4.0);
const CALMS: f32 = -12.0;

/// How things stand between her and the dragon when a talk fits.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Afraid,
    Stranger,
    Ease,
    Friend,
    Devoted,
    /// the dragon is known for its cruelty: to one who hardly knows it, to one who likes it all the same, to either
    CruelStranger,
    CruelFriend,
    Cruel,
    /// it is dreaded, but just
    Dreaded,
    Captive,
}
const STATES: [(&str, State); 10] = [
    ("afraid", State::Afraid),
    ("stranger", State::Stranger),
    ("ease", State::Ease),
    ("friend", State::Friend),
    ("devoted", State::Devoted),
    ("cruel_stranger", State::CruelStranger),
    ("cruel_friend", State::CruelFriend),
    ("cruel", State::Cruel),
    ("dreaded", State::Dreaded),
    ("captive", State::Captive),
];
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Tone {
    Tender,
    Proud,
    Still,
    Playful,
    Humble,
    Generous,
}
fn tone(c: &str) -> Tone {
    match c {
        "t" => Tone::Tender,
        "p" => Tone::Proud,
        "s" => Tone::Still,
        "f" => Tone::Playful,
        "h" => Tone::Humble,
        "g" => Tone::Generous,
        _ => panic!("no tone {c}"),
    }
}
pub struct Chat {
    pub state: State,
    /// only women of this nature say it
    pub kind: Option<Kind>,
    asks: &'static str,
    answers: Vec<(Tone, &'static str, &'static str)>,
}

/// What a woman of one nature says at a moment.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cry {
    /// at the altar; on her way onto the dragon, afraid
    Offered,
    Aboard,
    /// she runs; she has been caught
    Bolts,
    Caught,
    /// knights are there to free her, and she wants it; and does not
    Rescue,
    Stay,
}
const CRIES: [(&str, Cry); 6] = [("offer", Cry::Offered), ("aboard", Cry::Aboard), ("bolts", Cry::Bolts), ("caught", Cry::Caught), ("rescue", Cry::Rescue), ("stay", Cry::Stay)];

struct Words {
    chats: Vec<Chat>,
    /// nature, tone, whether she likes it, and her words
    tastes: Vec<(Kind, Tone, bool, Vec<&'static str>)>,
    cries: Vec<(Kind, Cry, Vec<&'static str>)>,
    /// nature, step (0..4) and task
    tasks: Vec<(Kind, usize, Task)>,
    wants: Vec<(Want, [&'static str; 3])>,
    calms: Vec<(Kind, &'static str, &'static str)>,
}
fn kind(name: &str) -> Kind {
    *KINDS.iter().find(|k| format!("{k:?}") == name.trim()).unwrap_or_else(|| panic!("no nature {name}"))
}
fn want(name: &str) -> Want {
    *Want::ALL.iter().find(|w| format!("{w:?}") == name.trim()).unwrap_or_else(|| panic!("no wish {name}"))
}
fn fields<const N: usize>(line: &'static str) -> [&'static str; N] {
    line.split('|').map(str::trim).collect::<Vec<_>>().try_into().unwrap_or_else(|_| panic!("{N} fields: {line}"))
}
fn lines(text: &'static str) -> impl Iterator<Item = &'static str> {
    text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("//"))
}
fn words() -> &'static Words {
    static WORDS: OnceLock<Words> = OnceLock::new();
    WORDS.get_or_init(|| {
        let mut w = Words { chats: Vec::new(), tastes: Vec::new(), cries: Vec::new(), tasks: Vec::new(), wants: Vec::new(), calms: Vec::new() };
        for text in [
            include_str!("words/talks_a.txt"),
            include_str!("words/talks_b.txt"),
            include_str!("words/talks_c.txt"),
            include_str!("words/talks_d.txt"),
            include_str!("words/talks_e.txt"),
            include_str!("words/natures_a.txt"),
            include_str!("words/natures_b.txt"),
            include_str!("words/natures_c.txt"),
            include_str!("words/natures_d.txt"),
            include_str!("words/natures_e.txt"),
        ] {
            let (mut who, mut state) = (None, State::Afraid);
            for l in lines(text) {
                if let Some(name) = l.strip_prefix("# ") {
                    who = Some(kind(name));
                } else if let Some(name) = l.strip_prefix('@') {
                    state = STATES.iter().find(|s| s.0 == name).unwrap_or_else(|| panic!("no state {name}")).1;
                } else if let Some(asks) = l.strip_prefix("? ") {
                    w.chats.push(Chat { state, kind: who, asks, answers: Vec::new() });
                } else {
                    let (key, rest) = l.split_once(": ").unwrap_or_else(|| panic!("what is this: {l}"));
                    let said = || rest.split(" / ").map(str::trim).collect::<Vec<_>>();
                    if let Some(c) = CRIES.iter().find(|c| c.0 == key) {
                        w.cries.push((who.expect("a nature"), c.1, said()));
                    } else if let Some(t) = key.strip_prefix(['+', '-']) {
                        w.tastes.push((who.expect("a nature"), tone(t), key.starts_with('+'), said()));
                    } else {
                        let [does, says] = fields(rest);
                        w.chats.last_mut().expect("a talk").answers.push((tone(key), does, says));
                    }
                }
            }
        }
        let mut who = Kind::Frightened;
        for l in lines(include_str!("words/tasks.txt")) {
            if let Some(name) = l.strip_prefix("# ") {
                who = kind(name);
            } else {
                let [step, wants, says, thanks] = fields(l);
                w.tasks.push((who, step.parse::<usize>().expect("a step") - 1, Task { want: want(wants), says, thanks }));
            }
        }
        w.wants = lines(include_str!("words/wants.txt")).map(|l| { let [name, afraid, ease, friend] = fields(l); (want(name), [afraid, ease, friend]) }).collect();
        w.calms = lines(include_str!("words/calms.txt")).map(|l| { let [name, calms, frightens] = fields(l); (kind(name), calms, frightens) }).collect();
        w
    })
}

pub fn chats() -> &'static [Chat] {
    &words().chats
}
/// The `n`-th talk as a woman of this nature has it: what each answer does to her, and says to it. Of her own talks no
/// answer is wrong, but some are better.
pub fn heart(who: Kind, n: usize) -> Heart {
    let chat = &chats()[n];
    let replies = std::array::from_fn(|i| {
        let (tone, does, says) = chat.answers[i];
        let (_, _, likes, _) = taste(who, tone);
        let (mut trust, mut fear) = if *likes { LIKED } else { DISLIKED };
        if chat.kind.is_some() && !likes {
            (trust, fear) = (1.0, 0.0);
        }
        if *likes && chat.state == State::Afraid {
            fear = CALMS;
        }
        Reply { does, trust, fear, says }
    });
    Heart { asks: chat.asks, replies, chat: Some(n) }
}
fn taste(who: Kind, tone: Tone) -> &'static (Kind, Tone, bool, Vec<&'static str>) {
    words().tastes.iter().find(|t| t.0 == who && t.1 == tone).expect("every nature has a taste for every tone")
}
/// What she adds to the `i`-th answer of a talk: a word about the gesture itself. Always if she did not like it, else now
/// and then (`turn` counts her talks); nothing to a talk of her own, whose answers are hers already.
pub fn verdict(who: Kind, n: usize, i: usize, turn: usize) -> Option<&'static str> {
    let chat = &chats()[n];
    let (_, _, likes, said) = taste(who, chat.answers[i].0);
    (chat.kind.is_none() && (!likes || turn % 3 == 0)).then(|| said[(n + turn) % said.len()])
}
/// What a woman of this nature cries out, the `turn`-th time.
pub fn cry(who: Kind, cry: Cry, turn: usize) -> &'static str {
    let said = &words().cries.iter().find(|c| c.0 == who && c.1 == cry).expect("every nature has a word for everything").2;
    said[turn % said.len()]
}
/// The other tasks for this step of her story.
pub fn tasks(who: Kind, step: usize) -> impl Iterator<Item = &'static Task> {
    words().tasks.iter().filter(move |t| t.0 == who && t.1 == step).map(|t| &t.2)
}
/// How she asks for this: afraid (0), at ease (1), as a friend (2).
pub fn asks_for(want: Want, how: usize) -> Option<&'static str> {
    words().wants.iter().find(|w| w.0 == want).map(|w| w.1[how])
}
/// What calms her, and what frightens her more.
pub fn calms(who: Kind) -> (&'static str, &'static str) {
    let c = words().calms.iter().find(|c| c.0 == who).expect("every nature");
    (c.1, c.2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};

    #[test]
    fn every_talk_is_whole_and_nothing_is_said_twice() {
        let (mut said, mut wrong) = (HashSet::new(), Vec::new());
        for c in chats() {
            let tones: HashSet<_> = c.answers.iter().map(|a| a.0).collect();
            if c.answers.len() != 3 || tones.len() != 3 {
                wrong.push(format!("three answers in three tones: {}", c.asks));
            }
            if !said.insert(c.asks) {
                wrong.push(format!("twice: {}", c.asks));
            }
            for (_, does, says) in &c.answers {
                // an answer fits half the panel
                if does.len() > 72 {
                    wrong.push(format!("too long ({}): {does}", does.len()));
                }
                if !said.insert(*says) {
                    wrong.push(format!("twice: {says}"));
                }
            }
        }
        let w = words();
        let more = w.tastes.iter().flat_map(|t| &t.3).chain(w.cries.iter().flat_map(|c| &c.2)).copied().chain(w.tasks.iter().flat_map(|t| [t.2.says, t.2.thanks])).chain(w.wants.iter().flat_map(|x| x.1));
        wrong.extend(more.filter(|l| !said.insert(l)).map(|l| format!("twice: {l}")));
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn every_nature_has_words_for_everything() {
        for k in KINDS {
            let likes = words().tastes.iter().filter(|t| t.0 == k).map(|t| t.2).collect::<Vec<_>>();
            assert_eq!((likes.len(), likes.iter().filter(|l| **l).count()), (6, 4), "{k:?}");
            assert!(CRIES.iter().all(|c| cry(k, c.1, 0) != cry(k, c.1, 1)), "{k:?}");
            assert!((0..4).all(|i| tasks(k, i).count() == 2), "{k:?}");
            let (good, bad) = calms(k);
            assert!(!good.is_empty() && !bad.is_empty());
            // there is a right answer to everything
            for (n, _) in chats().iter().enumerate().filter(|c| c.1.kind.is_none_or(|x| x == k)) {
                let h = heart(k, n);
                assert!(h.replies.iter().any(|r| r.trust > 2.0), "{k:?}: {}", h.asks);
                assert!((0..3).all(|i| h.replies[i].trust > 0.0 || verdict(k, n, i, 1).is_some()));
            }
        }
    }

    /// There used to be nine for each; forty times as many were asked for.
    #[test]
    fn there_is_a_great_deal_to_talk_about() {
        for k in KINDS {
            let mut by: HashMap<String, usize> = HashMap::new();
            for c in chats().iter().filter(|c| c.kind.is_none_or(|x| x == k)) {
                *by.entry(format!("{:?}", c.state)).or_default() += 1;
            }
            let all: usize = by.values().sum();
            assert!(all + crate::hearts::TALKS >= 360, "{k:?}: {all} {by:?}");
        }
    }
}
