//! What the princesses say from the heart: the five things each nature asks for, one after the other (`tale`), and nine
//! talks in which she asks and the dragon answers with a gesture (`heart`): three great ones here, six smaller ones and
//! all she says from day to day in `voices`.
//! One who was carried off has a way of her own from captive to friend (`CAPTIVE`, `WHY`). Only words and numbers here;
//! what they do: `riders`; how they are shown: `talk`.

use crate::riders::{Kind, Want};
use crate::voices;

/// Something she asks for, in her own words, and what she says when the dragon has done it.
#[derive(Clone, Copy, Debug)]
pub struct Task {
    pub want: Want,
    pub says: &'static str,
    pub thanks: &'static str,
}
/// An answer of the dragon: the gesture, trust and fear, and what she says to it. An answer that costs trust closes her
/// heart again: she asks once more another day.
#[derive(Clone, Copy, Debug)]
pub struct Reply {
    pub does: &'static str,
    pub trust: f32,
    pub fear: f32,
    pub says: &'static str,
}
#[derive(Clone, Copy, Debug)]
pub struct Heart {
    pub asks: &'static str,
    pub replies: [Reply; 3],
    /// which of the small talks it is (`talks`); none: one from the heart
    pub chat: Option<usize>,
}

const fn t(want: Want, says: &'static str, thanks: &'static str) -> Task {
    Task { want, says, thanks }
}
pub const fn r(does: &'static str, trust: f32, fear: f32, says: &'static str) -> Reply {
    Reply { does, trust, fear, says }
}
pub const fn h(asks: &'static str, replies: [Reply; 3]) -> Heart {
    Heart { asks, replies, chat: None }
}

// ------------------------------------------------------------------------------------------------ carried off

/// The way back from having been carried off: the last of them is her home, where she may choose.
pub const CAPTIVE: [Task; 5] = [
    t(Want::Quiet, "Do not come closer. Do not growl, do not breathe. Just be still, and let me see that you can be.", "You did not move. All that strength, and you did not move. ...Very well. I shall stop screaming."),
    t(Want::Flowers, "You are sorry? Then do something that you never did for anybody. Not gold. Not something you took from someone. Something nice.", "Flowers. You went out and picked FLOWERS, with those claws. Half of them have no heads. ...No. Leave them here. I said, leave them."),
    t(Want::Letter, "My mother thinks that I am dead. I have written to her. If there is anything in you but hunger, take it to my village.", "You carried it? Through their arrows? ...She will sleep tonight. I had not thought that you would know what that means."),
    t(Want::Walk, "I want to walk by the water, without your shadow on me. I could run. You would have to trust me. Strange, is it not?", "I looked at the hills and I thought: now. And then I turned round. Do not ask me why. I am still angry with you."),
    t(Want::SeeHome, "Take me home. Not to be rid of me, and not for gold. Take me home and let me choose, as you should have at the beginning.", "They held me and wept, and the gate stood open. And I walked back to you on my own two feet. You stole me once, dragon. This time I came."),
];
/// Her first talk, if she was carried off.
pub const WHY: Heart = h(
    "Why did you take me? I had a name down there. I had bread in the oven. Look at me and tell me what I am to you.",
    [
        r("Lay your head on the ground before her, lower than hers", 10.0, -15.0, "You are... ashamed? I have hated you for days. It was easier before I knew that you could be."),
        r("Push your gold toward her", -4.0, 0.0, "A price. So I am a thing with a price. Keep it, and sleep on it."),
        r("Curl your tail around her", -6.0, 10.0, "No! You do not hold what you have broken. Ask me again when you have understood that."),
    ],
);
/// Greetings of one who was carried off: while she has not forgiven it, and at each step (wary, at ease, a friend).
pub const TAKEN_GREETS: [&str; 2] = ["Have you come to look at what you stole?", "I counted the days on your wall. Do you want to know how many?"];
pub const FORGAVE_GREETS: [&str; 2] = ["My thief. You are late.", "I tell people that I was invited. Do not dare to correct me."];
/// At her village again, after she was stolen from it.
pub const YOU_AGAIN: &str = "You. You dare to land here, after what you did? Then say what you came to say, and keep your claws where I can see them.";
pub const LET_GO: &str = "You could have kept me. Nobody could have stopped you. ...Why do I want to know what you are thinking?";

// ------------------------------------------------------------------------------------------------ their five tasks

pub fn tale(kind: Kind) -> &'static [Task; 5] {
    use Want::*;
    match kind {
        Kind::Frightened => {
            const T: [Task; 5] = [
                t(Gentle, "If we must fly, then slowly. No diving. No fire. Please. I want to open my eyes just once.", "I opened them. Both! There was a river, and it was silver, and I forgot to be afraid of you for as long as it took to cross."),
                t(Shore, "There was a beach, when I was small, before I was afraid of everything. Could we find one?", "I had forgotten the sound. I was brave here once, you know. I was six, and I shouted at the waves."),
                t(Letter, "My sister lies awake until she knows that I am safe. Would you take her a letter? I wrote that you are kind. Do not make a liar of me.", "She read it? She will read it to everybody. The girl who feared the geese, writing from a dragon's cave!"),
                t(Quiet, "Sit with me. Do nothing at all. I want to find out whether my heart can be slow beside you.", "Listen. It is slow. It has not been slow since I was a child."),
                t(Save, "When the bell rings for a raid, I always hid under the stairs. Next time I want to be there, with you, on the side that helps.", "I was not under the stairs! I was in the middle of it, and I held on, and people are alive! Did you see me? Did you SEE me?"),
            ];
            &T
        }
        Kind::Adventurous => {
            const T: [Task; 5] = [
                t(High, "I have climbed every tree and every roof in that village. Show me what comes after roofs.", "It is so quiet up here! They told me that the sky was empty. It is not empty. It is the only full thing I ever saw."),
                t(Skim, "Low over the water, so low that I can put my hand in! I dare you.", "Ha! Wet to the shoulder! My hand was in a lake at the speed of a hawk. Nobody in the world has done that. Only us."),
                t(Chest, "There is gold buried in these hills, everybody says so and nobody looks. Let us be the ones who look.", "We found it! No, you keep the gold. I wanted the finding."),
                t(Peak, "The highest peak we can stand on. I want to sit on top of the world, and not say anything clever.", "I always ran so that nobody would see me lonely. Up here with you I do not want to run. Well. Not yet."),
                t(Fast, "Once more, and with everything you have. If my heart bursts, it will have been worth it.", "I screamed your name! You have not told me your name, so I made one up, and I screamed it!"),
            ];
            &T
        }
        Kind::Spoiled => {
            const T: [Task; 5] = [
                t(Gold, "A lady cannot be seen with nothing. I expect gold. New gold, found for me.", "It is... yes, adequate. Nobody ever went out and got something for me before. They sent servants."),
                t(Visit, "Land where there are people. Let them see how I arrive. I want at least one of them to drop a bucket.", "Two buckets! ...That little girl asked whether I was happy. What an impertinent question. I have been thinking about it ever since."),
                t(Quiet, "No tricks, no presents. Sit with me. I am told that one can simply sit with somebody.", "So that is what it is like, when nobody wants anything. Do not tell anyone that I cried. The smoke got in my eyes."),
                t(Peace, "There are places that shake when they hear your wings. Make friends of one of them. I want to be proud of the company I keep.", "You bowed your head to farmers, because I asked it. I have asked for jewels all my life, and I never asked for the right thing."),
                t(Letter, "Take this to my father. It says that I am not coming back to be married to a warehouse. Look large when you deliver it.", "It is done, then. I am nobody's bargain any more. Is my chin trembling? It is not. Look away."),
            ];
            &T
        }
        Kind::Warrior => {
            const T: [Task; 5] = [
                t(Fight, "Words are wind. Show me how you fight, with me beside you, and I shall know what you are.", "You turned your flank to it so that it could not reach me. I saw that. A soldier sees that."),
                t(Dive, "Drop out of the sky with me. I must know that I can keep my head, and that you will pull up.", "I did not close my eyes. And you pulled up. That is all that trust is, you know: somebody pulls up."),
                t(Quiet, "I stood a night's watch beside everyone I ever fought for. Stand one with me. Still, and without a sound.", "You keep a good watch. The last one who sat with me like this is buried at a ford. I have not spoken of him in years."),
                t(Save, "I took an oath to shield those who cannot fight. It did not say with whom. Keep a place from harm, with me beside you.", "They came out of their cellars, and they cheered for us. For US. I would follow you anywhere. There, it is said."),
                t(Peak, "On the highest rock, where only the wind is a witness. I have something to swear.", "My sword is yours, and my shield, and my temper too. Not because I must. I have never said this to a king."),
            ];
            &T
        }
        Kind::Sorceress => {
            const T: [Task; 5] = [
                t(Fire, "Burn for me. In the air, where it hurts nobody. I want to see whether the books lied.", "They did lie. They called it a weapon. It is a language, and I nearly understood a word of it."),
                t(High, "Take me up to where the air is thin. Magic is thin there too, and I shall hear myself think.", "Nothing whispered. For the length of a breath I was only a woman in the wind. Do you know how rare that is?"),
                t(Peak, "The old stones lie high. Carry me to a peak, and I shall ask them what you are to me.", "They answered, and I shall not tell you what they said. Not yet. Oh, stop looking so smug."),
                t(Skim, "Low over the water now. It is the best mirror there is, and I want to see the two of us in it.", "One shadow. Did you see it? Two of us, and the water showed one shadow."),
                t(Quiet, "Be still. I am going to put down every ward I have. Nobody has ever been near me without them.", "There. No spells, no smoke, no clever words. Only me. It is terrifying. Stay."),
            ];
            &T
        }
        Kind::Cruel => {
            const T: [Task; 5] = [
                t(Fight, "Show me that you have teeth. There are griffons in these hills, and nobody will weep for a griffon.", "Yes. That. The whole land holds its breath when you do that. So do I."),
                t(Fire, "Paint the sky with it. I want them to look up from their suppers and forget to chew.", "I wanted to laugh at them. I forgot to. It was too beautiful. Say nothing."),
                t(Gold, "They took everything from me, once. I want gold, and I want to be there when it becomes ours.", "Mine. Ours. I was twelve when they put me out in the snow. I have never told that to anyone who lived."),
                t(Peace, "I want to try something. Make one of those trembling places stop trembling. I want to see what their faces do.", "They smiled. At ME. One of them gave me a pear. What am I supposed to do with a PEAR?"),
                t(Letter, "This goes to the house that put me out. It does not say what you think. Take it before I burn it.", "I forgave them. On paper. It is the cruellest thing that I have ever done to myself, and I feel... light. Damn you, dragon."),
            ];
            &T
        }
        Kind::Kindhearted => {
            const T: [Task; 5] = [
                t(Visit, "Come and meet them. Not over the roofs with a roar. Land, and fold your wings, and let the children look.", "That boy touched your claw, and you held your breath for him. I saw it. I shall never unsee it."),
                t(Gentle, "Fly softly for a while. There is somebody in every house down there who is trying to put a child to sleep.", "Not one candle was lit. You passed over them like a blessing. You did that, you, with all those teeth."),
                t(Peace, "There is a place that hates you. I cannot bear it. Give, bow, wait, whatever it takes. Let them see what I see.", "They laid down their bows. I am crying, do not mind me. I am so terribly proud of you."),
                t(Save, "When the raiders come again, let us be there first. I do not care how frightened I am.", "Every one of them alive. You were bleeding, and you did not stop. How dare anybody call you a beast?"),
                t(Quiet, "I look after everyone. Would you sit with me, only this once, and look after me?", "Thank you. I did not know how tired I was, until somebody large sat between me and the world."),
            ];
            &T
        }
        Kind::Merry => {
            const T: [Task; 5] = [
                t(Visit, "I miss a full room. Set me down where there are people, and I shall have them laughing before the cider is poured.", "Did you hear them? The smith fell off his bench! And then he looked at you, and he went on laughing. That is the best trick I ever did."),
                t(Skim, "I have carried a thousand mugs, and I was never once splashed for fun. Low over the water, please. Lower!", "HA! Soaked! Look at us! I have not squealed like that since I was seven. Do not tell the drovers."),
                t(Quiet, "Now sit down with me, and I shall not tell a single joke. I want to see what happens.", "Nothing happened. I was not funny, and you stayed. Well. Now I have to blow my nose."),
                t(Letter, "Father is building the inn up again, with his own two hands. Would you take him this? Tell him that I am well. Look well when you do.", "He read it on the roof beam, did he? And he wants to name the inn after you? Oh, the old dear. He is going to spell you wrong."),
                t(Save, "Everybody whom I ever made laugh lives down there somewhere. If raiders come, I want to be with you when we stop them.", "They are all right. All of them. I started to make a joke about it, and I could not. So I shall only say it: you are wonderful."),
            ];
            &T
        }
        Kind::Gentle => {
            const T: [Task; 5] = [
                t(Gentle, "Would you fly as if there were a nest on your back? I shall sit very still. I should like to see the hills from above, the way the hawk does.", "I saw the whole flock at once. Such a small white cloud. I never knew that I had been looking after a cloud."),
                t(Shore, "The streams all go somewhere. I have only ever seen where they begin. Could we go and see where they end?", "So that is where it all goes. It is so large, and it comes back every time. I think that I am a little in love with it."),
                t(Peak, "The eagles nest up there, and nobody has ever gone to tell them good day. Will you take me to the top?", "She looked at me, that old eagle, and she did not lift a wing. She has eggs. We shall not tell anybody."),
                t(Quiet, "There is something that I do with new lambs. I sit beside them until they stop listening for the wolf. Would you let me sit beside you?", "There. You stopped listening. I felt it go out of your shoulders. How long have you been on watch, you poor thing?"),
                t(Peace, "There is a town that is afraid of you, and you of it. I know that kind of fear, it goes in circles. One of you has to lie down first.", "You lay down first. The larger one should. I shall tell every shepherd I know how it is done."),
            ];
            &T
        }
        Kind::Scholar => {
            const T: [Task; 5] = [
                t(Dive, "I have calculated that a dive ought to stop my heart. I should very much like to be wrong.", "I was wrong! Gloriously wrong! Write that down. No, wait, you cannot. I shall. My hands will not stop shaking."),
                t(Lair, "Everything written about where dragons sleep was written by people who ran away. Show me.", "You arrange them by colour. Your gold. In all those books nobody ever wrote that you arrange it by colour."),
                t(Peak, "I want to see the land from a peak and draw it as it is. All the maps have you in the corner as a warning.", "Finished. I left out the warning. I drew you in the middle, asleep. It is the first true map of this land."),
                t(Chest, "There is an old account of a buried chest. I want to know whether anything I ever read was real.", "It was real. I read about the world for twenty years, and here I am, with earth under my nails, IN it."),
                t(Quiet, "Sit still. I am going to ask you nothing. Do you know how hard that is for me?", "I had a hundred questions. Then you breathed, and I had none. I think that this is what the poets were on about."),
            ];
            &T
        }
        Kind::Deceptive => {
            const T: [Task; 5] = [
                t(Gold, "Poor me, I left without a coin. If you were to find some gold, I should feel so much... safer.", "How generous. How easy. ...You did not even count it. Why did you not count it?"),
                t(Lair, "I only want to see where you sleep. For my peace of mind, of course.", "No traps. No locks. You simply let me in. Do you have any idea what I am? No. No, you do not."),
                t(Chest, "I know of a chest. Really. I was going to keep it to myself. Come, before I think better of it.", "Halves? You are giving me halves? People do not DO that. I had a whole speech ready about why I deserved a third."),
                t(Quiet, "Stop. Sit. I must tell you something, and I cannot if you look at me with that trusting great face.", "I came to rob you. There. I had the sack with me. And you are still sitting here. Why are you still sitting here?"),
                t(Letter, "This goes to the man who sent me to you. It says that I am done. If I take it myself, I might lose my nerve.", "It is delivered. That was the last lie I had, and I gave it away for you. I hope that you are worth it. You are. Hush."),
            ];
            &T
        }
        Kind::Cursed => {
            const T: [Task; 5] = [
                t(Shore, "They say that it cannot follow me over running water. It always does. Take me to the shore all the same.", "It stood at the edge of the light, and it did not come nearer. It was looking at you."),
                t(Visit, "I have not been among people since the milk turned in the whole village. Stay close to me. Please.", "A woman gave me her hand. She knew who I was, and she gave me her hand. It was because you stood behind me."),
                t(High, "Higher than crows fly. I want one hour that they cannot tell to anybody.", "No crows. No whispers. I sang, did you hear it? I used to sing."),
                t(Quiet, "Tonight it will come close. Do not fight it. Only stay where you are, and let me hold on to one of your claws.", "It called me, and I did not answer. I had something to hold on to. I never had something to hold on to."),
                t(Peak, "The place where it began was high and cold. Carry me to a peak like that one. I want to tell it to its face that I am not alone.", "I said it aloud. I am not alone. And the wind had nothing to say! NOTHING! Did you hear that silence?"),
            ];
            &T
        }
    }
}

// ------------------------------------------------------------------------------------------------ the great talks

pub const TALKS: usize = 9;
/// Her `n`-th talk. The great ones open the time in which she is wary, the one in which she is at ease, and nearly close
/// the one in which she is a friend; the smaller ones lie between them.
pub fn heart(kind: Kind, n: usize) -> &'static Heart {
    match n {
        0 => great(kind, 0),
        1..=3 => &voices::small(kind)[n - 1],
        4 => great(kind, 1),
        5 | 6 => &voices::small(kind)[n - 2],
        7 => great(kind, 2),
        _ => &voices::small(kind)[5],
    }
}
fn great(kind: Kind, n: usize) -> &'static Heart {
    let all: &'static [Heart; 3] = match kind {
        Kind::Frightened => {
            const H: [Heart; 3] = [
                h("They told us that you can smell fear. Then you know. You must think me ridiculous.", [
                    r("Shiver, from nose to tail, as she does", 8.0, -15.0, "You... are you showing me that you are afraid too? Of what? Of ballistas? Oh. Oh, of course you are."),
                    r("Snort, and look away", -3.0, 5.0, "I thought so. Everybody does."),
                    r("Turn your head, so that she need not meet your eyes", 5.0, -10.0, "That is easier. Thank you. How did you know?"),
                ]),
                h("When they chose me, nobody said a word. Not my friends. Not the priest. Would you have said something?", [
                    r("Roar toward her village", 7.0, 0.0, "Ha! Yes! Like that! That is what somebody ought to have done!"),
                    r("Lay your chin beside her, and wait", 9.0, -8.0, "...I was so angry. I called it fear, because a girl may be afraid, but she may not be angry. Thank you for waiting."),
                    r("Shake your head", -5.0, 0.0, "No. At least you are honest. It does hurt, though."),
                ]),
                h("I was so afraid of dying that I never lived. If I asked you never to let me be that girl again, would you promise?", [
                    r("Nod, slowly, so that she cannot mistake it", 10.0, -10.0, "A dragon's promise. I shall hold you to it. And when I tremble, remind me who I am!"),
                    r("Nudge her forward, to stand by herself", 8.0, -5.0, "By myself. Yes. You will be behind me, but by myself. You are wiser than you look."),
                    r("Spread your wing over her", -2.0, -5.0, "That is warm, and it is kind. But you see, I do not want to hide any more. Not even under you."),
                ]),
            ];
            &H
        }
        Kind::Adventurous => {
            const H: [Heart; 3] = [
                h("Everybody asks where I am going. Nobody asks what I am running from. Do you want to know?", [
                    r("Settle down, as if you had all day", 8.0, -5.0, "A small life. That is all. A good, small, kind life with a door in it. I could hear it closing."),
                    r("Look at the horizon", 5.0, 0.0, "Yes. You are the same, I think. What are you running from, big one?"),
                    r("Yawn", -3.0, 0.0, "Charming. I shall tell it to the tail, then."),
                ]),
                h("My brother climbed after me once. He fell. I was the one who said that it was safe. So. Now you know why I laugh so much.", [
                    r("Fold a wing about her, and say nothing", 10.0, 0.0, "Do not be kind. If you are kind, I shall... oh, there. There it goes. Ten years, and there it goes."),
                    r("Point your nose to the sky: shall we fly?", -4.0, 0.0, "That is what I always do. I thought that you might stop me, for once."),
                    r("Lower your head, until your brow touches hers", 8.0, 0.0, "He would have loved you. He would have asked you the most dreadful questions."),
                ]),
                h("If I ask you for something mad, will you take it seriously? Come with me beyond the mountains, one day. No lair, no gold. Just us, and what is there.", [
                    r("Beat your wings once, hard", 10.0, 0.0, "YES! Oh, you glorious monster, YES! Not today. But one day. I have never had a one day with somebody in it."),
                    r("Look back toward your lair", -4.0, 0.0, "I see. No, I do see. Somebody has to stay. I only hoped that it would not be you."),
                    r("Draw a line in the earth with your claw, over the hills", 9.0, 0.0, "Is that a map? Is that our WAY? I am going to learn it by heart."),
                ]),
            ];
            &H
        }
        Kind::Spoiled => {
            const H: [Heart; 3] = [
                h("You do not bow. You do not flatter. Is it that you do not know who I am, or that you do not care?", [
                    r("Look her in the eye, and tilt your head: who are you?", 8.0, 0.0, "Who am... Nobody has ever ASKED. Give me a moment. I shall have to think."),
                    r("Bow down to the ground", -3.0, 0.0, "Oh, get up. I know what a bow is worth. I grew up among them."),
                    r("Show her your teeth", 2.0, 8.0, "Well! That is at least an honest answer."),
                ]),
                h("I heard my father bargain over what you should have: me, or the winter grain. He took rather long to decide.", [
                    r("Growl, low and long", 8.0, 0.0, "Yes. That is precisely the noise that I wanted to make. At the table. In front of the guests."),
                    r("Push the finest piece of your hoard to her", -4.0, 0.0, "No! Not gold. Do you not see? It was always gold."),
                    r("Move closer, until she can lean on you", 9.0, -5.0, "I am not leaning. I am resting. ...He chose the grain, you know. I have never said that aloud."),
                ]),
                h("Suppose that I had nothing. No name, no gown, no tribute. Would you still have come back to the cave tonight?", [
                    r("Turn your back on the gold, and lie down at her feet", 10.0, 0.0, "You great fool. You ridiculous, enormous, darling fool. I would have come back for you too."),
                    r("Look at the gold, then at her", -5.0, 0.0, "You had to look. You had to LOOK. Leave me alone for a while."),
                    r("Snort, as if it were the silliest question in the world", 8.0, 0.0, "Do not you laugh at me, I was in earnest! ...Was that a yes? It was. It was a yes."),
                ]),
            ];
            &H
        }
        Kind::Warrior => {
            const H: [Heart; 3] = [
                h("I had you in my sights, the day you first flew over. I could have loosed. Do you want to know why I did not?", [
                    r("Hold her gaze, without blinking", 8.0, 0.0, "Because you saw me, and flew on. You could have burned that wall. I do not shoot at those who spare."),
                    r("Growl", 5.0, 0.0, "Good. You would have fought back. I should have thought less of you otherwise."),
                    r("Flatten yourself to the ground", -3.0, 0.0, "Stand up. I will not be flattered by something your size."),
                ]),
                h("I have killed men who had mothers. They call me brave for it. What do they call you?", [
                    r("Look at your claws for a long time", 10.0, 0.0, "Yes. Like that. That is exactly how I look at mine. I did not know that anybody else did."),
                    r("Raise your head in pride", -5.0, 0.0, "Then you have not understood it yet. I hope that you never have to."),
                    r("Close your eyes", 7.0, 0.0, "Neither do I sleep. We might not sleep together, then. It is better than alone."),
                ]),
                h("If they come for you with an army, and my own brothers in it, you must know where I shall stand. Ask me.", [
                    r("Shake your head: you will not ask it of her", 10.0, 0.0, "You would spare me that? Then hear it unasked: between you and them. Facing them. Arms wide, if I must."),
                    r("Tilt your head: where?", 7.0, 0.0, "Before you. I would weep, and I would not move. There is your answer. Do not make me need it."),
                    r("Growl toward the towns", -4.0, 0.0, "They are my blood. Growl at them again, and you and I shall have words."),
                ]),
            ];
            &H
        }
        Kind::Sorceress => {
            const H: [Heart; 3] = [
                h("You have not asked what I can do. Everybody does, just before they step back. Are you not curious?", [
                    r("Step nearer", 8.0, -5.0, "Nearer. Well. That has never happened. I had a cutting remark prepared for the other thing."),
                    r("Blow a small ring of smoke", 7.0, -3.0, "Showing off! You are showing OFF! Very well, watch my left hand."),
                    r("Step back", -4.0, 0.0, "There it is. I do not know why I hoped."),
                ]),
                h("They burned my teacher. I stood in the crowd, and I could have stopped it, and I did not. I was afraid that they would see me.", [
                    r("Let the fire in your throat go out", 10.0, 0.0, "You put it out. For her. Nobody has ever... I must go and stand over there for a moment. Do not follow me. No. Do follow me."),
                    r("Breathe fire at the sky", -5.0, 5.0, "NOT fire. Not now. Gods, not now."),
                    r("Lay a claw beside her hand, open", 8.0, 0.0, "I was seventeen. I have been seventeen in that square every night since. Your claw is warm."),
                ]),
                h("There is a spell that ties two lives. If one bleeds, both do. I would never cast it on you. I only want you to know that I looked it up.", [
                    r("Hold out your claw to her: do it", 9.0, 0.0, "No! No, you magnificent idiot, put that away! ...You would have. You really would have. I shall need a while with that."),
                    r("Touch your brow to hers", 10.0, 0.0, "No spell, then. Only this. It seems to work just as well, and I cannot explain it at ALL."),
                    r("Draw back", -4.0, 0.0, "Forgive me. I always say one thing too many, and then it is quiet for years."),
                ]),
            ];
            &H
        }
        Kind::Cruel => {
            const H: [Heart; 3] = [
                h("You could have burned the whole valley by now. I would have. What are you waiting for?", [
                    r("Look at her, and slowly shake your head", 7.0, 0.0, "You are not waiting. You do not WANT to. How odd. How very irritating. Why do I want to know more?"),
                    r("Bare your teeth in a grin", 5.0, 0.0, "Ah. The pleasure of not doing it. Yes, I know that one too."),
                    r("Lower your head as if ashamed", -4.0, 0.0, "Never do that. Never let them see you do that."),
                ]),
                h("When I was put out in the snow, I knocked at eleven doors. I counted them. I can still name them. Shall I?", [
                    r("Lie down, and listen to all eleven", 10.0, 0.0, "...and Marta, by the well. That was eleven. You stayed for all of them. No one has ever stayed for all of them."),
                    r("Rise: which one shall burn first?", 2.0, 5.0, "I used to dream that somebody would say that. It is strange. It does not taste of anything."),
                    r("Turn away", -5.0, 0.0, "That makes twelve."),
                ]),
                h("I was going to use you. All that fire, and nobody holding the reins. And now I lie awake if you are late. Explain that.", [
                    r("Rumble, deep down, like a cat", 9.0, 0.0, "Are you PURRING? Stop that. Do not stop that. If you tell anybody, I shall deny it."),
                    r("Lay your head in her lap", 10.0, 0.0, "It is very heavy. I hate this. I hate you. Do not move. If anything ever hurts you, I shall end the world."),
                    r("Look at her as if you had known it all along", -4.0, 0.0, "Do not look so sure of me. I bite when I am cornered."),
                ]),
            ];
            &H
        }
        Kind::Kindhearted => {
            const H: [Heart; 3] = [
                h("I am going to ask you something, and you must not be angry. The people you have hurt. Do you think about them?", [
                    r("Bow your head, and keep it down", 9.0, -10.0, "I thought so. I hoped so. Then there is a road back, and I will walk it with you."),
                    r("Growl", -5.0, 8.0, "I had to ask. I shall ask again, you know. I am gentle, but I am very stubborn."),
                    r("Look toward the roofs", 6.0, -5.0, "You do look down there often. I had wondered whether it was hunger."),
                ]),
                h("Everyone says how good I am. Nobody asks whether I ever wanted something for myself. Is it wicked, that I do?", [
                    r("Tilt your head: what is it?", 10.0, 0.0, "To be chosen. Not needed. CHOSEN. Oh, I have never said that. Is my face red? My face is red."),
                    r("Nudge her toward the open sky", 7.0, 0.0, "Just go? And do what I like? You make it look so simple. Perhaps it is."),
                    r("Look solemn", -4.0, 0.0, "Yes. You are right. It was a silly thing to say."),
                ]),
                h("I said that I came so that nobody else must. That was true, once. It is not why I stay. Do you want to hear why I stay?", [
                    r("Hold quite still", 10.0, 0.0, "Because when you come home, the whole cave is warm, and my heart runs to the door before my feet do. There. That is why."),
                    r("Fold both wings about her", 9.0, 0.0, "Then you know it already. You knew it before I did, you dear old furnace."),
                    r("Point toward her village", -5.0, 0.0, "You think that I would be happier there? Do not be noble at me. It is MY heart, I know where it lives."),
                ]),
            ];
            &H
        }
        Kind::Merry => {
            const H: [Heart; 3] = [
                h("You have laughed at none of my jokes. Not one. I have made BISHOPS laugh. Tell me honestly: am I not funny?", [
                    r("Show your teeth, and shake all over", 8.0, -10.0, "Is that... are you LAUGHING? You were laughing the whole time? I thought that you were going to be sick! Oh, thank heaven!"),
                    r("Tilt your head: one more?", 6.0, -5.0, "One more! Those are the two finest words there are. Very well. A priest, a goose and a dragon..."),
                    r("Yawn", -3.0, 0.0, "I shall pretend that this was a laugh with a very wide mouth."),
                ]),
                h("Do you know when I tell the most jokes? When my heart is breaking. Nobody has ever noticed. They only say: how merry she is tonight!", [
                    r("Look at her, and do not laugh at the next one", 10.0, 0.0, "You noticed. I told a joke, a good one, and you LOOKED at me. ...My mother died in the spring. I was so funny that spring."),
                    r("Lay the tip of your tail over her hands", 8.0, -5.0, "Do not be nice, I shall spill. Oh, there I go. It is only a leak. Everything leaks in an old inn."),
                    r("Laugh, to please her", -4.0, 0.0, "Yes. Exactly so. They always do. Never mind. Who wants another?"),
                ]),
                h("I have poured for a thousand guests, and in the morning they were always gone. Are you a guest, big one? I should like to know, before I grow any fonder.", [
                    r("Lie down across the doorway, and shut your eyes", 10.0, 0.0, "You are not a guest. You are the DOOR. Oh, come here! Nobody is leaving! Nobody is ever leaving again! Move your elbow, it is in the soup."),
                    r("Shake your head", 9.0, 0.0, "No? Not a guest. Then you will have to help with the washing up. That is how one can tell family."),
                    r("Look out at the sky", -4.0, 0.0, "I see. The sky pays the bill. Well. I shall keep a lamp lit all the same, I am foolish like that."),
                ]),
            ];
            &H
        }
        Kind::Gentle => {
            const H: [Heart; 3] = [
                h("Everything that comes to me has been hurt by somebody. I do not ask who it was. But I look for where it hurts. May I look?", [
                    r("Lie down, and close your eyes", 8.0, -12.0, "You closed your eyes. I have waited a whole winter for a deer to do that. Here, is it? ...Yes. It is an old one. I am here."),
                    r("Let her come one step nearer", 6.0, -8.0, "One step is a great deal. I know what it costs. Thank you for the step."),
                    r("Show your teeth", -3.0, 5.0, "That is quite all right. That is where it hurts, then. I shall sit a little farther off."),
                ]),
                h("I let them go, when they are well. Every one. People say: how good of you. I go home, and I stand in the empty stall. What do I do with that?", [
                    r("Go and stand beside her, as if there were a stall", 10.0, 0.0, "Oh. You... stand in it. Yes. It is not so empty with you in it. It is not empty at ALL, there is hardly room for me."),
                    r("Look up, to where the geese fly", 8.0, -5.0, "They come back over in autumn, you mean. And one of them always calls. I used to tell myself that it was for me."),
                    r("Shake your head: keep them, then", -4.0, 0.0, "In a cage? No. You do not mean that. You know what a cage is."),
                ]),
                h("You are well now. Your eyes are bright, and you no longer sleep on one side. I know what I must do when they are well. I have never been so bad at it.", [
                    r("Go to the open sky, turn round, and come back to her", 10.0, 0.0, "You came... the gate was OPEN. You could see that it was open. They never come back, they never... Let me hold your big foolish face."),
                    r("Limp, very badly", 9.0, 0.0, "That is the wrong LEG! You wicked thing! That one was never hurt! Oh, yes. Oh, you poor dear, you had better stay for years."),
                    r("Spread your wings, ready to go", -4.0, 0.0, "Yes. That is right. That is how it should be. Go on, quickly, while I am still smiling."),
                ]),
            ];
            &H
        }
        Kind::Scholar => {
            const H: [Heart; 3] = [
                h("I have eleven names for your kind in my books, and all of them mean 'terror'. What do you call yourselves?", [
                    r("Hum, so low that the stones shake", 9.0, -8.0, "That is it? That is the word? It feels like standing in a church. I can never write it down. How wonderful."),
                    r("Scratch a sign into the earth", 7.0, -5.0, "You WRITE? You can write! Move your foot, move your foot, I must copy it!"),
                    r("Huff at her notes", -3.0, 3.0, "Those took me a week! ...Is it something I spelled wrong?"),
                ]),
                h("I did not come for knowledge. I tell everyone so. My desk was so quiet that I had begun to talk to the lamp.", [
                    r("Lie down where her lamp would stand", 10.0, 0.0, "Oh. Oh, you are a much better lamp. I shall tell you everything. It may take years."),
                    r("Look about for a lamp", 4.0, 0.0, "No, it was a figure of... never mind. You are very sweet."),
                    r("Tap her book with a claw", -4.0, 0.0, "Yes. Back to work. Of course."),
                ]),
                h("I have found out how long dragons live. Then I worked out how long I shall. I wish that I were worse at sums.", [
                    r("Lay your great head beside her, and close your eyes", 10.0, 0.0, "Now. You mean now. Yes. I have spent my life on what was, and I have never once been any good at now. Teach me."),
                    r("Shake your head, fiercely", 9.0, 0.0, "You cannot refuse arithmetic! ...But do go on refusing. It helps. It helps more than I can prove."),
                    r("Look away to the hills", -4.0, 0.0, "You have done this before. How many of us were there? No. Do not tell me."),
                ]),
            ];
            &H
        }
        Kind::Deceptive => {
            const H: [Heart; 3] = [
                h("I am ever so frightened, and ever so helpless. You do believe me, do you not?", [
                    r("Raise one brow", 8.0, 0.0, "...Damn. Was it the eyelashes? It is usually the eyelashes. Very well, you are not stupid. How refreshing."),
                    r("Nod, full of pity", -2.0, 0.0, "Good. That is good. That was almost too easy."),
                    r("Look at the knife in her sleeve", 6.0, 5.0, "That is for the bread. All right. It is not for the bread."),
                ]),
                h("Here is a riddle. A girl lies to everybody, so nobody knows her. So nobody can love her. So she lies. Where does it stop?", [
                    r("Put a claw on the ground between you: here", 10.0, 0.0, "Here? As if it were that... My name is not even what they told you. I shall tell it to you. Come closer. I do not say it loudly."),
                    r("Scratch your head", 3.0, 0.0, "No, I have not solved it either. Thank you for trying."),
                    r("Cover your gold with your tail", -6.0, 0.0, "Yes. That is where it stops. It always stops there."),
                ]),
                h("You leave the gold open. You sleep with your back to me. Anybody could rob you! Why do you make it so HARD?", [
                    r("Roll over, and go to sleep with your back to her", 10.0, 0.0, "I am going to guard this gold with my LIFE. Do you hear? Nobody robs you. Nobody! I would know how."),
                    r("Push the whole heap to her", -2.0, 0.0, "No! I do not want it! I wanted to be somebody whom you would not have to... Take it back. Take it BACK."),
                    r("Look at her for a long while", 8.0, 0.0, "You knew. From the first day, you knew. And you let me find out by myself. Oh, that was a dirty trick."),
                ]),
            ];
            &H
        }
        Kind::Cursed => {
            const H: [Heart; 3] = [
                h("Things die around me. Flowers, first. I thought that you should know before you let me sit so close.", [
                    r("Lay a flower in her hand", 9.0, -8.0, "It will only... it is not wilting. Why is it not wilting? What ARE you?"),
                    r("Sit closer", 8.0, -10.0, "You foolish, foolish creature. ...Thank you."),
                    r("Shuffle away", -4.0, 5.0, "Yes. That is wise. That is what I would do."),
                ]),
                h("I asked for it. That is what nobody knows. My mother was dying, and I called into the dark, and something answered.", [
                    r("Press your brow against her shoulder", 10.0, 0.0, "She lived. She lived for nine years, and I would do it again. I would do it AGAIN. I have never been allowed to say so."),
                    r("Look into the dark, and growl at it", 8.0, 0.0, "It flinched. I felt it flinch! Do that again, oh, please, do that again!"),
                    r("Look at her in dismay", -5.0, 5.0, "Now you know. You may look at me like the others do."),
                ]),
                h("If it breaks, I shall be nobody in particular. No whispers, no crows. Just some woman. Would that be enough for you?", [
                    r("Nudge her, so hard that she nearly falls", 10.0, 0.0, "Ow! All right! ALL RIGHT! It would be enough. You need not knock me into the wall. Oh, I am laughing. Listen to me, I am laughing!"),
                    r("Wrap your tail around her", 9.0, 0.0, "Then let it break. I was always afraid of who would be left. I had not thought that somebody would be waiting for her."),
                    r("Look at the lights that follow her", -4.0, 0.0, "You would miss them. I see. Everybody loves a mystery."),
                ]),
            ];
            &H
        }
    };
    &all[n.min(2)]
}

/// Things of the moment, from one who is devoted to the dragon.
pub const DEVOTED_ABOARD: [&str; 2] = ["My heart is up there already. Wait for the rest of me!", "Take me anywhere. I mean it. Anywhere, if it is with you."];
pub const DEVOTED_HURT: [&str; 2] = ["They hurt you! I will never forgive them. Never! Land, let me see it!", "Do not you dare die. Do you hear me? I have not finished with you!"];
pub const DEVOTED_NUZZLE: [&str; 2] = ["Closer. No, closer. There. Now the world may do as it likes.", "All that fire, and you are this gentle with me. It undoes me every time."];
pub const DEVOTED_LEFT: [&str; 2] = ["Come back to me. That is not a request.", "Go, then. But fly as if somebody were waiting. Somebody is."];
pub const DEVOTED_HARM: [&str; 2] = ["No! Not you! I told everyone that you were better than this. I told MYSELF!", "Look at me! Look at me, and then look at what you are doing!"];
pub const DEVOTED_NIGHT: [&str; 2] = ["Sleep. I shall keep watch over the most terrible thing in the land, and hum to it.", "I can hear your heart through the stone. I set mine by it."];

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Kind; 12] = [Kind::Merry, Kind::Gentle, Kind::Frightened, Kind::Adventurous, Kind::Spoiled, Kind::Warrior, Kind::Sorceress, Kind::Cruel, Kind::Kindhearted, Kind::Scholar, Kind::Deceptive, Kind::Cursed];

    #[test]
    fn every_talk_has_a_way_in_and_a_way_to_hurt_her() {
        let mut said = std::collections::HashSet::new();
        for h in ALL.iter().flat_map(|k| (0..TALKS).map(|n| heart(*k, n))).chain([&WHY]) {
            assert!(h.replies.iter().any(|r| r.trust >= 5.0) && h.replies.iter().any(|r| r.trust < 3.0) && said.insert(h.asks), "{}", h.asks);
            for r in &h.replies {
                // an answer fits half the panel, and nothing is said twice
                assert!(r.does.len() <= 72 && said.insert(r.says), "{}", r.does);
            }
        }
        assert!(ALL.iter().all(|k| tale(*k).iter().all(|t| said.insert(t.says) && said.insert(t.thanks))));
        for v in ALL.iter().map(|k| voices::voice(*k)) {
            let lines = v.greets.iter().flatten().chain(v.muses.iter().flatten()).chain(&v.thinks).chain(&v.turns);
            // no line of one is ever heard from another; a thought fits into one line of the panel
            lines.for_each(|l| assert!(said.insert(l), "twice: {l}"));
            assert!(v.thinks.iter().all(|t| t.len() < 110));
        }
    }
}
