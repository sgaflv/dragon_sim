//! Talking with a village or a city, friend or enemy. A dragon that sits still outside, without fire, is let be
//! (`Bonds::parley`): a herald comes out, and the dragon answers with gestures as in every talk (`talk`). It can give gold,
//! bow its head, demand tribute, or pledge to guard the place, which is then raided soon and has to be saved.

use crate::bonds::Bonds;
use crate::combat::Tally;
use crate::raids::Raids;
use crate::riders::Hoards;
use crate::villages::{name, sites};

/// So near the middle of the place the dragon can sit down to talk (m): a village, a city.
const WITHIN: (f32, f32) = (170.0, 270.0);
/// Quiet for so long (s) before they come out; after an insult they do not for so long (s).
const QUIET: f32 = 8.0;
const INSULTED: f32 = 60.0;
/// Gold given, and the regard for it.
const GIFT: (u32, f32) = (100, 12.0);
/// Bowing: regard, once in so long (s), and only believed below this cruelty.
const BOW: f32 = 10.0;
const AGAIN: f32 = 300.0;
const BELIEVED: f32 = 25.0;
/// Tribute: the dread a village and a city give in to; the gold at no dread, and at full dread as much again; regard lost.
const YIELDS: (f32, f32) = (20.0, 45.0);
const PAYS: (f32, f32) = (80.0, 250.0);
const RESENTED: f32 = 12.0;
const LAUGHED_AT: f32 = 8.0;
/// A pledge is taken from a dragon less hated and less cruel than this; the raid comes within so long (s). Kept, it is
/// worth so much regard and gold (a city twice the gold); broken it costs so much.
const HATED: f32 = -70.0;
const TRUSTED_CRUELTY: f32 = 40.0;
const RAID_WITHIN: f32 = 50.0;
const KEPT: (f32, u32) = (20.0, 80);
const BROKEN: f32 = 35.0;
/// From this regard on they tell where something is buried, once.
const TELLS: f32 = 40.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ask {
    Gift,
    Bow,
    Tribute,
    Pledge,
    News,
}

/// The place whose herald would come out to a dragon sitting here.
pub fn place(p: bevy::math::Vec2) -> Option<usize> {
    (0..sites().len()).find(|i| sites()[*i].centre.distance(p) < if sites()[*i].city { WITHIN.1 } else { WITHIN.0 })
}
fn of(site: usize, pair: (f32, f32)) -> f32 {
    if sites()[site].city { pair.1 } else { pair.0 }
}
/// They let the dragon be while it sits still.
pub fn truce(bonds: &Bonds, p: bevy::math::Vec2, still: bool) -> Option<usize> {
    place(p).filter(|i| still && bonds.since_harm > QUIET && bonds.insulted[*i] <= 0.0)
}

pub fn options(bonds: &Bonds, site: usize) -> Vec<Ask> {
    let mut o = vec![Ask::Gift];
    if bonds.regard(site) < 60.0 {
        o.push(Ask::Bow);
    }
    o.push(Ask::Tribute);
    if !bonds.pledged[site] {
        o.push(Ask::Pledge);
    }
    o.push(Ask::News);
    o
}
pub fn label(a: Ask, bonds: &Bonds, site: usize) -> String {
    match a {
        Ask::Gift => format!("Push {} gold toward them (regard +{:.0})", GIFT.0, GIFT.1),
        Ask::Bow if bonds.asked[site] > 0.0 => "Bow your head (you have done so just now)".into(),
        Ask::Bow => "Bow your head to the ground".into(),
        Ask::Tribute if bonds.asked[site] > 0.0 => "Demand tribute (they have nothing left now)".into(),
        Ask::Tribute => format!("Demand tribute (they yield from dread {:.0})", of(site, YIELDS)),
        Ask::Pledge => "Pledge to guard them against the next raid".into(),
        Ask::News => "Tilt your head: what is new?".into(),
    }
}
/// What the herald says first.
pub fn greeting(bonds: &Bonds, site: usize) -> String {
    let city = sites()[site].city;
    match bonds.regard(site) {
        _ if bonds.pledged[site] => "The watch is doubled, and you are here. We may live through this.".into(),
        r if r < -60.0 => "Say what you want, murderer. The archers have you in their sights.".into(),
        r if r < 0.0 && city => format!("I speak for the council of {}. Our bows are down as long as your fire is. What do you want?", name(site)),
        r if r < 0.0 => "They, uh, they sent me because I run fastest. What do you want from us?".into(),
        r if r < 20.0 => format!("That is near enough. {} has no quarrel with you, dragon, and wants none. What brings you?", name(site)),
        r if r < 40.0 => format!("Peace, dragon. {} will listen.", name(site)),
        _ => "Friend! Come nearer, the children want to see you.".into(),
    }
}

/// Does it, and gives back what the herald says to it. Empty: he has run, the talk is over.
pub fn answer(a: Ask, site: usize, bonds: &mut Bonds, tally: &mut Tally, raids: &mut Raids, hoards: &mut Hoards) -> String {
    let feared = !bonds.peaceful(site);
    let made_peace = |bonds: &Bonds, tally: &mut Tally| {
        if feared && bonds.peaceful(site) {
            tally.tell(format!("{} makes peace with you", name(site)));
        }
    };
    match a {
        Ask::Gift if tally.gold < GIFT.0 => "You have nothing to give. But it was a kind thought. I think.".into(),
        Ask::Gift => {
            tally.gold -= GIFT.0;
            bonds.thank(site, GIFT.1);
            made_peace(bonds, tally);
            "Gold? From a dragon? This will mend a few roofs.".into()
        }
        Ask::Bow if bonds.asked[site] > 0.0 => "Yes, yes. We have seen it. Deeds now, please.".into(),
        Ask::Bow if bonds.cruelty >= BELIEVED => "Do you think that a bow puts out a fire? We buried people.".into(),
        Ask::Bow => {
            bonds.asked[site] = AGAIN;
            bonds.thank(site, BOW);
            made_peace(bonds, tally);
            "It bows! Did you see it? It bows to us!".into()
        }
        Ask::Tribute if bonds.asked[site] > 0.0 => "There is nothing left. Come back when we have earned something.".into(),
        Ask::Tribute if bonds.dread < of(site, YIELDS) => {
            bonds.insulted[site] = INSULTED;
            bonds.thank(site, -LAUGHED_AT);
            tally.tell(format!("{} laughs at you, and draws its bows\nyou are not dreaded enough", name(site)));
            String::new()
        }
        Ask::Tribute => {
            let gold = (of(site, PAYS) * (1.0 + bonds.dread / 100.0)) as u32;
            bonds.asked[site] = AGAIN;
            tally.gold += gold;
            bonds.thank(site, -RESENTED);
            bonds.dread(2.0);
            bonds.cruelty = (bonds.cruelty + 5.0).min(100.0);
            tally.tell(format!("{} pays {gold} gold", name(site)));
            "Take it. Take it and go.".into()
        }
        Ask::Pledge if bonds.regard(site) < HATED || bonds.cruelty >= TRUSTED_CRUELTY => "You? Guard us? The wolf offers to count the sheep.".into(),
        Ask::Pledge if raids.now.is_some() => "Then start now! There are raiders in the air already!".into(),
        Ask::Pledge => {
            bonds.pledged[site] = true;
            let short = -bonds.regard(site);
            bonds.thank(site, short.max(0.0));
            raids.expect(site, RAID_WITHIN);
            tally.tell(format!("You are pledged to {}: be there when the raid comes", name(site)));
            "Then we hold our fire, dragon. Griffons have been circling since dawn. Do not fail us.".into()
        }
        Ask::News => {
            if bonds.regard(site) >= TELLS && !bonds.has_told[site] && hoards.tell(bevy::math::Vec3::new(sites()[site].centre.x, sites()[site].ground, sites()[site].centre.y)) {
                bonds.has_told[site] = true;
                return "Between friends: somebody buried a chest not far from here. I'll show you the way.".into();
            }
            match &raids.now {
                Some(r) => format!("Have you not heard? {} is under attack, this very hour!", name(r.site)),
                None if crate::villages::offers(site) && !bonds.altar[site] && bonds.peaceful(site) => "The old ones say: if the dragon did us a good turn or two, we ought to raise an altar, as in the songs.".into(),
                None if bonds.cruelty >= BELIEVED => "News? You are the news. Nobody sleeps any more.".into(),
                None if bonds.dread >= 40.0 => "They say that even the griffons fly round you now.".into(),
                None => "There are strangers on the roads: merchants, pilgrims, a singer. Each of them has a story.".into(),
            }
        }
    }
}
/// The raid on a place the dragon was pledged to is over.
pub fn settle(site: usize, saved: bool, bonds: &mut Bonds, tally: &mut Tally) {
    if !std::mem::take(&mut bonds.pledged[site]) {
        return;
    }
    if saved {
        let gold = KEPT.1 * if sites()[site].city { 2 } else { 1 };
        bonds.thank(site, KEPT.0);
        tally.gold += gold;
        tally.tell(format!("You kept your pledge: {} gives you {gold} gold\nand {}", name(site), bonds.words(site)));
    } else {
        break_pledge(site, bonds);
        tally.tell(format!("You broke your pledge to {}\nand it {}", name(site), bonds.words(site)));
    }
}
pub fn break_pledge(site: usize, bonds: &mut Bonds) {
    bonds.pledged[site] = false;
    bonds.thank(site, -BROKEN);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::math::Vec2;

    fn all() -> (Bonds, Tally, Raids, Hoards) {
        (Bonds::default(), Tally { gold: 1000, ..Default::default() }, Raids::quiet(), Hoards { left: [true; 10], told: None })
    }
    fn city() -> usize {
        (0..sites().len()).find(|i| sites()[*i].city).unwrap()
    }

    #[test]
    fn every_place_listens_to_a_dragon_that_sits_still() {
        let mut b = Bonds::default();
        b.since_harm = 100.0;
        for (i, s) in sites().iter().enumerate() {
            let p = s.centre + Vec2::new(150.0, 0.0);
            assert_eq!(truce(&b, p, true), Some(i), "{}", name(i));
            assert_eq!(truce(&b, p, false), None);
            assert!(!greeting(&b, i).is_empty() && options(&b, i).len() >= 4);
        }
        b.since_harm = 1.0;
        assert_eq!(truce(&b, sites()[0].centre, true), None, "not with smoke in its mouth");
    }

    #[test]
    fn a_city_can_be_won_without_a_fight() {
        let (mut b, mut t, mut r, mut h) = all();
        let c = city();
        assert!(!b.peaceful(c));
        answer(Ask::Bow, c, &mut b, &mut t, &mut r, &mut h);
        answer(Ask::Bow, c, &mut b, &mut t, &mut r, &mut h);
        assert_eq!(b.regard(c), -10.0, "once in a while");
        answer(Ask::Gift, c, &mut b, &mut t, &mut r, &mut h);
        assert!(b.peaceful(c) && t.gold == 900);
    }

    #[test]
    fn tribute_needs_dread() {
        let (mut b, mut t, mut r, mut h) = all();
        let c = city();
        assert!(answer(Ask::Tribute, c, &mut b, &mut t, &mut r, &mut h).is_empty());
        b.since_harm = 100.0;
        assert!(t.gold == 1000 && truce(&b, sites()[c].centre, true).is_none(), "they shoot again");
        b.dread(60.0);
        answer(Ask::Tribute, c, &mut b, &mut t, &mut r, &mut h);
        assert_eq!(t.gold, 1400);
        answer(Ask::Tribute, c, &mut b, &mut t, &mut r, &mut h);
        assert_eq!(t.gold, 1400, "not twice at once");
    }

    #[test]
    fn a_pledge_stops_the_arrows_and_must_be_kept() {
        let (mut b, mut t, mut r, mut h) = all();
        let c = city();
        answer(Ask::Pledge, c, &mut b, &mut t, &mut r, &mut h);
        assert!(b.peaceful(c) && b.pledged[c] && r.expected() == Some(c));
        settle(c, true, &mut b, &mut t);
        assert!(b.regard(c) == KEPT.0 && t.gold == 1160 && !b.pledged[c]);
        answer(Ask::Pledge, c, &mut b, &mut t, &mut r, &mut h);
        settle(c, false, &mut b, &mut t);
        assert_eq!(b.regard(c), KEPT.0 - BROKEN);
        b.cruelty = 90.0;
        answer(Ask::Pledge, c, &mut b, &mut t, &mut r, &mut h);
        assert!(!b.pledged[c], "nobody believes a cruel one");
    }
}
