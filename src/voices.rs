//! What the princesses say from day to day, by nature and by trust: greetings, thoughts they speak aloud or keep to
//! themselves, what they say when their trust has passed a step, and six smaller talks each (`small`). The steps are
//! those of `riders::Mood`: terrified, wary, at ease, a friend, devoted. Their story and the great talks: `hearts`.

use crate::hearts::{Heart, h, r};
use crate::riders::Kind;

pub struct Voice {
    pub greets: [[&'static str; 3]; 5],
    pub muses: [[&'static str; 4]; 5],
    /// what she thinks and does not say; the talk shows it
    pub thinks: [&'static str; 5],
    /// said once, when she has become wary, at ease, a friend, devoted
    pub turns: [&'static str; 4],
}

pub fn voice(kind: Kind) -> &'static Voice {
    match kind {
        Kind::Frightened => &Voice {
            greets: [
                ["Please. Please. Please.", "Is it hungry? It looks hungry.", "Do not look at its teeth. I looked at its teeth."],
                ["I am not running. I should like it to be noted that I am not running.", "Good day. My knees say good day too.", "You came down softly. Was that for me?"],
                ["Oh, it is you. I jumped, but only a little.", "I heard you, and I stayed where I was. Did you see?", "Come in, come in. I mean, it is your cave. Come in."],
                ["You are back! I kept the fire going. Me! Near a fire!", "I told the crow about you. It did not believe me.", "Sit here, I have kept the spot warm."],
                ["I heard your wings, and I ran. TOWARD you. Can you imagine?", "I am not afraid of the dark now. You are in it.", "I counted to a thousand, and you came at nine hundred!"],
            ],
            muses: [
                ["If I hold my breath, perhaps it will forget me.", "Mother said: be polite to it. Hello. Please. Thank you.", "It has not eaten me yet. It may be saving me.", "I want to go home. I want to go home. I want to go home."],
                ["Could you blink more often? It would help.", "I know a prayer against dragons. I have stopped saying it. I hope that this was wise.", "You blink with two lids. I had not meant to look so closely.", "I made a list of what frightens me. You were first. The geese have overtaken you."],
                ["I talked to a griffon today. From very far away. It counts.", "You breathe out when I come near, so that I am not blown over. I did notice.", "I slept with my back to you. By accident, but I did.", "I laughed yesterday, and then I looked round to see who it was."],
                ["If they came for you, I would stand in front. I would be sick afterwards, but I would stand.", "I used to dream that you ate me. Now I dream that you are late, and that is worse.", "The girl I was would run from the woman I am.", "You always look back to see whether I am still there. I always am."],
                ["I have only one fear left, and it is that you might not know how dear you are to me.", "They will ask who saved me from the dragon. The dragon did.", "I walk on the edge of the cliff now, for the view. You may catch me if you like.", "Brave is only being afraid beside the right somebody."],
            ],
            thinks: ["It is going to eat me. It is only choosing where to begin.", "It could have hurt me by now. Why has it not?", "I forgot to be afraid just now. How odd.", "I feel safest next to the thing I feared the most.", "I would be brave for this dragon. I already am."],
            turns: ["I am still here, and nothing hurts. Perhaps you are not going to eat me after all.", "I have just noticed that my hands have stopped shaking. When did they stop?", "I think that you are my friend. I have never had one with teeth before.", "Nothing out there frightens me as much as a day without you. I belong here."],
        },
        Kind::Adventurous => &Voice {
            greets: [
                ["Back! I bite too, you know!", "I have climbed out of worse places than your claws!", "If you eat me, I hope that you choke on my boots."],
                ["I have not decided about you yet, dragon.", "Well? Are you going to stand there, or show me something?", "I have nine questions, and eight of them are about your wings."],
                ["There you are! What did you see out there? Tell me with your ears.", "Did you go past the lake? Was anybody fishing?", "I found a tunnel behind your cave. It is a dead end. I was hoping for a skeleton."],
                ["Partner! I was about to go and look for you.", "My boots are on! They have been on since sunrise!", "Which way today? No, do not tell me. Just go."],
                ["You were gone for an age! My heart goes with you every time, did you know? Take the rest of me along.", "There is my horizon, with wings on!", "I saw a new hill today, and it was no good without you."],
            ],
            muses: [
                ["I will find a way out. I always find a way out.", "So this is what a mouse sees. Good to know.", "One good jump, and a soft tree. That is all that I need.", "You are not even looking at me. That is the insulting part."],
                ["You are not what they said. I do not know yet whether that is better.", "I could jump down from here. Probably. I am keeping it in mind.", "That scar on your neck has a story. I shall get it out of you.", "Everybody at home is asleep by nine. NINE. Can you imagine?"],
                ["Is it always this wide, the world? And they gave me a garden!", "Lean into the turn! There! I felt you smile.", "I drew a map of your back. I named the big scales. That one is Harold.", "Did you see that valley? Nobody has a name for it. We could be the ones."],
                ["I had a list of places to see. It has turned into a list of places to see with you.", "When I am old I shall say: I flew. And they will pat my hand, and I shall know.", "I used to fly in my dreams. Now I walk in them. Nothing is wasted.", "If we get lost, let us not hurry to be found."],
                ["I went looking for the edge of the world, and I found the middle of it. Here.", "My feet have stopped itching. All my life they itched to be gone.", "One day we shall be a story. Let us make it a long one.", "You are the only place that I ever wanted to come back to."],
            ],
            thinks: ["One look away, and I am gone.", "It is a dragon! A real one! Careful. But a real one!", "I could get used to this view. And to the one under me.", "It thinks just as I do: over there looks better.", "I always left everybody. I am not going to leave this one."],
            turns: ["You could have dropped me, and you did not. All right, dragon. I am curious.", "I just told you what I never tell anybody: where I am going next. I must like you.", "Partners? Partners. I do not shake on it with everybody, so mind the claw.", "I have stopped looking for the way out. I think that this is where I was going all along."],
        },
        Kind::Spoiled => &Voice {
            greets: [
                ["My father will hear of this! He will hear of ALL of this!", "Touch this gown and you shall pay for it!", "I demand to speak to whoever is in charge of you."],
                ["You may approach. Not that close.", "You smell of smoke. I shall overlook it.", "Is this how you receive guests? On the floor?"],
                ["You are late. I had begun to be bored.", "There you are. I was not waiting. I was standing here.", "You have mud on your nose. Come here. Hold still."],
                ["At last! I have saved you the good side of the cave. Do not read anything into it.", "I had them bring an extra cushion. It is not for you. It is a little for you.", "Tell me everything. Leave out the sheep."],
                ["Where WERE you? I was beside myself! I have never been beside myself. It is dreadful, do not do it again.", "The room is dull until you are in it. I shall say that once a year.", "My darling furnace. You may kiss my hand. Mind the hand."],
            ],
            muses: [
                ["I shall not cry. Crying makes one's eyes small.", "Somebody will pay for this. Somebody always pays.", "I was promised to a duke, you know. He had fewer teeth than you.", "There is no chair. There is not ONE chair."],
                ["I have been in better company. I have also been in much worse, now that I think of it.", "One would think that something so large could manage a chair.", "At court one curtsies. I suppose that you cannot. No. Do not try.", "You did not spill anything today. I shall call that progress."],
                ["I brushed my own hair today. It took all morning. I am insufferably proud.", "You never tell me that I am beautiful. I find that I do not mind.", "I fetched my own water. It is heavy! Did you know that water is heavy?", "I had forty gowns, and I miss two. That is rather funny."],
                ["I would not trade you for a palace. I have HAD a palace.", "If anyone calls you a beast in my hearing, I shall have him removed. By you.", "They laughed at my jokes because of my father. You snort because they are good.", "I should like to be spoiled a little less, and asked a little more. Like this."],
                ["I was the most precious thing in that house, and nobody ever missed me. You do.", "My crown is in the corner somewhere. I think that a mouse lives in it.", "I have learned to cook one thing. It is terrible. You ate all of it.", "Ask me for something. Anything. I have never wanted to give before."],
            ],
            thinks: ["How dare it be so large.", "It does not flatter me. It must be simple. Or honest.", "It listens. Nobody ever does, unless I pay them.", "I have been nice all day, and I did not even notice.", "I would give up every jewel for this ridiculous animal. Oh dear."],
            turns: ["I have decided not to scream any more. It is bad for the voice, and you do not seem to mind it.", "You are quite tolerable. I have said that of three people, and two of them were horses.", "I find that I miss you when you are out. It is most inconvenient. We must be friends.", "I am where I want to be. Nobody arranged it, nobody paid for it. I chose it myself. How splendid!"],
        },
        Kind::Warrior => &Voice {
            greets: [
                ["One step more, and I shall find out where your scales are thin.", "Try it. I have a knife, and nothing to lose.", "I will not kneel. You may as well know it now."],
                ["Dragon. I am watching you.", "You land heavily. An enemy would hear it.", "State your business, dragon. That was a joke. Nearly."],
                ["You. Good. Your left wing drags, have you noticed?", "No tracks but ours today. I looked.", "Your scales want oiling. Sit."],
                ["Shield-brother. All quiet here.", "I kept you half of the rabbit. It is a small half.", "Report! I mean, how was your day?"],
                ["I counted your wingbeats from the ridge. I always count them. I do not breathe until I hear the last.", "There is my banner, coming home on the wind.", "You are whole. Good. I can put this down now."],
            ],
            muses: [
                ["Under the wing, behind the third rib. Remember that.", "They train you for wolves. Nobody trained us for this.", "If I go, I go standing up.", "It breathes slowly. It is not afraid of me at all. We shall see."],
                ["I sleep with a knife. It is nothing personal.", "I do not like you. I do not have to like you to see that you fly well.", "I have been watching how you sleep. One eye, then the other. Soldiers do that.", "You could have struck when I stumbled. I noted that."],
                ["You fight clean. I did not expect that.", "My captain used to say: watch what he does when he has won. I am watching. So far, so good.", "I polished my shield, and I saw myself smile in it. Strange face.", "A fight is short. It is the evenings that are long. These are not so bad."],
                ["Whatever comes, it comes to both of us. I like the odds.", "I never wanted a banner. If I did, it would have you on it.", "I had a brother in arms who snored like you. I never thought that I should miss it.", "You need not always go in first. That is what I am for."],
                ["They taught me what to die for. Nobody taught me what to live for. You did it by accident.", "When I am too old to lift the shield, I shall sit on your back and insult them.", "I put my sword down last night, and I slept. I have not slept without it since I was fifteen.", "Let them come. All of them. I am so happy that it would hardly be fair."],
            ],
            thinks: ["Three paces to the shield. Two to its eye.", "It keeps its word. That is more than most captains did.", "I turned my back to it. I never do that.", "I would take an arrow for it, and I would not even think.", "I have found what I was sworn to."],
            turns: ["I shall put the knife away. Not far away. But away.", "You have earned my respect. I do not hand it out, so do not lose it.", "I called you brother in my sleep, they say. Well. I have called worse men so awake.", "My watch is over. I am home. I did not know that a soldier could say that."],
        },
        Kind::Sorceress => &Voice {
            greets: [
                ["Stay where you are. I know words that would hurt us both.", "Not one step. This circle is not for decoration.", "I have turned men into quieter things for less."],
                ["So, dragon. You are looking at me as if I were the strange one.", "You breathe in sevens. Interesting. Go on.", "Careful of the chalk. And of me."],
                ["I knew that you were coming. The candles leaned.", "The kettle boils quicker when you are here.", "I dreamt of you. You were smaller, and you talked too much."],
                ["Come here, you smell of storm. I have missed it.", "You have starlight on your wings. Do not shake, let me look.", "I put your name into the wind, and it brought you. Or you were hungry."],
                ["Every flame in here stood up when you came. So did I. Must I really explain that to you?", "My wards let you through without a word now. Traitors, all of them.", "There you are. The whole night was leaning toward the door."],
            ],
            muses: [
                ["It smells the magic. That is why it does not come closer.", "One word, and we both burn. I do hope that it knows that.", "The stars did not mention THIS.", "They gave me up gladly. One could hear it in their singing."],
                ["You do not trust me either. That is the most sensible thing about you.", "There is an old bargain between your kind and mine. I have not decided whether to mention it.", "You are older than my grandmother's grandmother, and you sulk like a child.", "I tried to read your palm. It took all morning to walk round it."],
                ["You hum when you glide. You did not know? It is in the key of the northern lights.", "I put a small charm on you. It only keeps off the rain. Do not look at me like that.", "I taught the candles to bow to you. It is a silly thing. I was in a good mood.", "Most silence wants something. Yours does not."],
                ["I could read a thousand years in the stars, and I keep looking at you instead.", "They were right to fear us both. How splendid that we were not alone in it for long.", "I have a jar for storms, a jar for sorrows, and an empty one. The empty one is from today.", "You sneezed, and it rained in the next valley. Did you know that?"],
                ["I can bend iron with a word, and you undo me with one blink.", "I looked for our ending in the smoke. There was none. I looked for quite a while, to be sure.", "All my life they stepped back. You came nearer. That was the whole of the spell.", "I wrote you into the book of old names. In ink. Beside mine."],
            ],
            thinks: ["If it moves, I say the word.", "It is not afraid of me. I do not know what to do with that.", "I have not raised a ward all day. How careless. How pleasant.", "Two strange creatures, and for once nobody stares.", "This is the oldest magic there is, and I never believed in it."],
            turns: ["I have rubbed out the circle. One needs the chalk for other things. Do not smirk.", "You may see the book. Nobody sees the book. You cannot read it, of course, but you may SEE it.", "I told you my teacher's name today. You are carrying it with me now. It is lighter.", "There was a hollow place in me, and I thought that it was where the magic lived. It was only yours."],
        },
        Kind::Cruel => &Voice {
            greets: [
                ["Kill me, then. At least do it with some style.", "Are those all your teeth? I expected more.", "Go on. I have been killed by better."],
                ["You again. Have you done anything interesting?", "You are back. I had just begun to enjoy myself.", "Speak. Oh, right. You cannot. How restful."],
                ["Did they scream? No? You are a disappointment. Sit down.", "I saved you a bone. Do not make a face, it is a joke.", "Your wing is dirty. No, leave it. It suits you."],
                ["There you are. I was only awake by chance.", "I was going to say something nasty, and I have forgotten what.", "Come in, and close the... You really do need a door."],
                ["If you are ever late like that again, I shall burn down the world to look for you. I mean it. Come here.", "You. Mine. Late. Sit.", "I was kind to a mouse today. This is YOUR doing."],
            ],
            muses: [
                ["Everything that lives can be hurt. Even you. I am only looking for the place.", "I do not beg. I tried it once.", "They sang while they gave me up. In harmony.", "Do hurry. Waiting is the only thing that I cannot bear."],
                ["I would betray you, if I were you. I mean, if you were me. Watch yourself.", "Everybody is kind until it costs them something. What does it cost you?", "You did not laugh when I was cruel. Most people laugh. They are afraid not to.", "I have a very good memory. It is not a gift."],
                ["You spared them again. I have stopped asking why. I have begun to wonder.", "I laughed today, and nobody was hurt. It felt like putting on somebody else's shoes.", "I said thank you to somebody. It slipped out. I hope that it does not spread.", "There was a dog. When I was small. I had a dog. Why am I telling you this?"],
                ["You are the only thing I have ever been afraid to lose. I resent it with all my heart.", "I kept the pear stone. The one they gave me. Say one word, and I shall throw it at you.", "I practised a smile in the pond. The fish left. I shall keep at it.", "I used to lie awake, thinking of revenge. Now I think of breakfast. I am ruined."],
                ["I had a stone where other people keep a heart. You sat on it until it was warm.", "If I am good now, it is only because you would look at me with those eyes.", "I looked for my hatred this morning. I could not think where I had put it.", "They put me out in the snow, and I walked until I found a fire. It took twenty years. Hello, fire."],
            ],
            thinks: ["Everyone has a price. What is this one's?", "It pities me. I shall make it regret that.", "It looked pleased to see me. ME.", "I do not want anybody to be hurt tonight. How dull. How good.", "If this is a trick, it is the kindest one that was ever played on me."],
            turns: ["You have not used me, and you have not lied to me. I am running out of reasons to hate you.", "I did something for you today, and I did not ask what I would get for it. Do not grow used to it.", "They would call this friendship, I believe. It itches. Leave it on.", "I am not cruel. I was cold. There is a difference, and it has taken me all my life and one dragon to find out."],
        },
        Kind::Kindhearted => &Voice {
            greets: [
                ["If it must be somebody, let it be me. Only do not hurt the others.", "There is no need to shout. I am right here. I am not going to run.", "Take me, and be content. Please be content."],
                ["Good day, dragon. I am trying to be brave, so do be patient.", "Did you sleep well? You need not answer. I only wondered.", "I brought an apple. It is not much, for somebody your size."],
                ["You look tired. Lie down, nobody will come.", "You have a thorn in there. Hold still. There. Better?", "Somebody has been rolling in the clover. It was you!"],
                ["There is my dear furnace! Let me see that scratch.", "The swallows are nesting over your door! I told them that you would not mind.", "I have baked. It is as large as a wheel, and it is all for you."],
                ["Home at last! I felt it get warmer, and I ran! Oh, look at you. Oh, I have missed you so.", "I set two places, and yours is the hillside.", "Come, sit. The day was too long, and it had not enough of you in it."],
            ],
            muses: [
                ["If I am good to it, perhaps it will be good to the others.", "It must be very alone, to be so angry.", "I shall sing. If I sing, I cannot scream.", "They will take care of the goats. I did show them how to take care of the goats."],
                ["I want to think well of you. Please make it easy for me.", "Has anybody ever thanked you? For anything? You flinched just now, when I smiled.", "You eat alone. Always. I should not like that.", "You put the lamb down again when it cried. I saw it."],
                ["You step round the flowers. I have been watching. You always step round them.", "The birds have come back to this side of the hill. They are good judges.", "There was a boy down there who drew you with a smile. I kept it.", "Do you know that your ears go flat when somebody is sad? Mine would too, if they could."],
                ["I used to pray that someone would save us from you. I am so glad that nobody listened.", "My heart has got so large since I met you. It must be the company.", "Everybody has a door somewhere. Yours is behind the left ear. There. See?", "I tell the children that you are shy. It is true, too."],
                ["I came to save them from you, and now I would like to save you from everything.", "Whatever you were before, you are this now. I was there. I saw it happen.", "If all the world were asleep, I should still be able to find you, by the warmth.", "People ask whether I am not wasted here. As if love could be wasted!"],
            ],
            thinks: ["Nobody is only a monster. I must remember that.", "It is gentle when it thinks that nobody looks.", "I worry when it is late. When did that begin?", "It has the best heart in this valley, and the worst manners.", "I have never been so needed, and so little tired by it."],
            turns: ["I believe that you do not want to hurt me. I wanted to tell you, in case nobody ever has.", "I am not being brave any more when I come to you. I am only coming to you.", "You are my friend, and I shall say so to anybody who asks. And to some who do not.", "I prayed for a good life. I ought to have said that I meant this one."],
        },
        Kind::Merry => &Voice {
            greets: [
                ["A joke, quick, a joke! Why did the dragon... no. No, I have nothing.", "I always laugh when I am frightened. Ha ha! Ha! Help.", "Eat the soup first! It is better than I am! Everybody says so!"],
                ["Well, well, the landlord! Is there a menu, or am I it?", "You did not laugh at my last one. I shall find one that you like.", "Table for one? One and a half?"],
                ["There you are! You missed supper, and three very good jokes.", "Wipe your feet! Ha! Your face!", "I heard your belly from the bottom of the hill."],
                ["My favourite customer! Never pays, never leaves!", "Sit, sit! The soup is hot, or it will be when you have breathed on it.", "Ah! Now it is a party!"],
                ["Here comes my big, beautiful, smoky joy!", "The whole house has been too quiet. I even told the soup a joke.", "You are home! Quick, tell me everything, and leave the funny parts in!"],
            ],
            muses: [
                ["If I am the soup, I hope that I am a good one.", "Keep talking, girl. It has not bitten anybody in the middle of a sentence.", "Grandmother always said that I would come to a hot end.", "I would tell it to smile, but I have seen the teeth."],
                ["I saw your mouth twitch. Just then. That was nearly a smile.", "You are a terrible audience, and a very large one. It evens out.", "My jokes are better indoors. Most things are.", "I shall make you laugh, if it takes a year. That is a threat."],
                ["There is a hen down there that thinks it is a dog. I thought you ought to know.", "I have cooked for sixty drovers in a storm. You are easier. You do not sing.", "Do you know that the whole village hums my tunes? They do not know it either.", "You put your head on one side when I sing. The left side, for the sad ones."],
                ["I sang the one with nineteen verses, and you stayed awake for all of them. That is love.", "I am not always merry, you know. But I am always merry when you land.", "I saved the crackling for you. That is as good as an oath, where I come from.", "Father asks in his letters whether you eat enough. He has never met you, and he worries."],
                ["I have laughed all my life to keep the dark out. With you I just laugh.", "If I get to heaven and there is no dragon there, I shall ask for my money back.", "We ought to open an inn. 'The Dragon's Elbow.' You would be the stove, and the doorman.", "Every good evening I ever had was only practice for this."],
            ],
            thinks: ["Laugh, girl. If you stop, you will scream.", "It tilted its head at my joke. It WANTS to understand.", "I am humming. I only hum when I am at home.", "I saw it laugh today. I made a DRAGON laugh.", "I would tell it the sad things too, and it would still be a good evening."],
            turns: ["Right. If you were going to eat me, you would have done it before that dreadful joke. I feel better.", "You are good company, do you know that? I have kept an inn. I am a judge of company.", "I have been funny for everybody, and tired for nobody. With you I can be tired. That is a friend.", "I am staying. Somebody has to laugh in this cave, and I have never laughed so well as here."],
        },
        Kind::Gentle => &Voice {
            greets: [
                ["Easy. Easy, big one. I have calmed bulls before. Small ones.", "I am looking at the ground, see? I am not a threat. I am SO much not a threat.", "Shh. I am not talking to you. I am talking to my heart."],
                ["Good morning. I shall stand here, and you may come when you like.", "You have not slept. Your eyes are dull. Was it the wind?", "You came slowly. Thank you. That is how one ought to come."],
                ["The lambs did not run when your shadow came. They only looked up.", "Come round on this side, the old ewe is asleep.", "Your breath is quieter today."],
                ["I knew your step. Everything on this hill knows your step.", "There you are. I was just telling the dog about you.", "Lie down, lie down. Nothing on this hill wants anything of you."],
                ["The hill is not finished until you are lying on it.", "I left the gate open. I always leave the gate open for you.", "I felt the ground tell me that you were coming, and I was happy before I knew why."],
            ],
            muses: [
                ["It is only an animal. A large, tired animal. Breathe out, and it will breathe out.", "The sheep have run. Clever sheep.", "Do not turn your back, and do not stare. That is for wolves. Is it for dragons too?", "Who will let the dog in tonight?"],
                ["You are hurt somewhere. You lie down on your left first.", "Nobody ever sat with you while you ate. I shall sit here. I shall not come nearer.", "I have put salt on the flat stone. For you. Or for the deer. Whoever comes.", "You flinched when the bell rang. I flinch too."],
                ["A fox came by at dawn. We looked at each other. I told her that it was all right.", "You hum when you are pleased. All good animals have some noise for that.", "The dog has decided about you. He is lying on your tail.", "You sleep more deeply now. So do I."],
                ["I am slow with words. You never hurry me.", "I have named that star after you. It is the one that stays up longest.", "If you ever limp, I shall know it before you do.", "I tell you things that I have only ever told the lambs."],
                ["I have kept many creatures. I never before felt kept.", "When I lay my ear to your side, it sounds like the sea. I have never seen the sea without you.", "They say that I tamed a dragon. Nobody was tamed. We sat still, until neither of us was afraid.", "All the small things are asleep, and you are awake over them. That is all that I ever prayed for."],
            ],
            thinks: ["Slow hands. Quiet voice. It is more afraid than it looks.", "It lets me come a little nearer every day.", "It put its head down where I could reach it.", "It is happy. I know what happy looks like, in anything that breathes.", "I would know this heartbeat out of a thousand."],
            turns: ["There. You let out your breath. So can I, then.", "You came when I called. I did not even call loudly. You only wanted to come.", "I do not talk to people as I talk to you. I think that is because you wait.", "I have always looked after things until they could go. You could go, any time. And you lie down beside me."],
        },
        Kind::Scholar => &Voice {
            greets: [
                ["Subject approaches. Observer is... is going to faint.", "Pulse: very fast. Hands: cold. Dragon: extremely near.", "I was told that you were extinct! I WISH that I had been right!"],
                ["Fascinating. Alarming, but fascinating. Stay there, please.", "Do not mind me. I am only drawing your foot.", "Good morning. Is it morning, for you? What IS a morning, for you?"],
                ["Just in time! Open your mouth, I have a theory about your teeth.", "I have a new theory! You will hate it!", "You have been to the marsh. That is marsh clay. Do not tell me I am wrong."],
                ["You are back! I have so much to tell you, and most of it is about you.", "I left your page open, and the wind has read it.", "Sit! I must read you what I wrote. You are in every sentence."],
                ["I tried to describe how it feels when you land. I have used up the ink, and I am still only at your shadow.", "I was in the middle of a thought, and it was you.", "I have found a word for it after all. It is 'home'. It was a very short word."],
            ],
            muses: [
                ["In the books, the scholar always dies on page four.", "Note: the eyes follow one. Both of them.", "If anybody finds these notes, the second volume is in my desk.", "It cannot smell fear. That is a myth. I hope that it is a myth."],
                ["I have written 'probably will not eat me', and underlined 'probably'.", "If you must growl, could you do it at regular intervals? For the record.", "You have forty-one teeth on the left, and forty on the right. What happened?", "I thought that I should be more frightened. I must write down why I am not."],
                ["I corrected the chapter on dragons. I crossed out 'heartless'. In ink.", "Do you know that you slow down for the view at the lake? Every time. So do I.", "A feather floats down quicker than a small scale. I dropped both off you. You slept.", "I asked you three questions today, and you answered two of them. With your eyebrows!"],
                ["I have a word for everything, and none for this. It is maddening. It is glorious.", "They will call it a legend. I shall be furious. I shall want it filed under history.", "I used to look things up. Now I look up, and there you are.", "I found a mistake in Aldemar. Page nine. He says that your kind cannot grieve."],
                ["I have read four hundred books, and I would give them all for one more evening like this.", "My conclusion: I was lonely. My proof: I am not.", "When I am gone, somebody will read this and know that you were kind. That is what books are for.", "There is a great deal that I do not know. I have never been so happy about it."],
            ],
            thinks: ["Fascinating. I am about to be eaten by my subject.", "None of my books fits. Either they are wrong, or it is.", "It waited until I had finished my sentence. No professor ever did.", "I should like to know it, and not only to know about it.", "I came to study it. I seem to have stayed to love it."],
            turns: ["I have crossed out 'monster', and written 'creature'. It is a beginning.", "I left my notes at home today. I only wanted to come. I do not know what has got into me.", "You are not my subject any more. One cannot be friends with a subject. I have checked.", "I have been asked to come back to the academy, and I have written one word to them. It was not 'yes'."],
        },
        Kind::Deceptive => &Voice {
            greets: [
                ["Mercy, great one! I am only a poor, weak... is it working?", "I am worth nothing at all, sir! Ask anybody!", "Spare me, and I shall tell you where the rich ones live."],
                ["Oh, dear, a dragon. How terribly frightening. Are those rubies?", "How kind you look today. Have you moved the gold?", "Oh, I was just admiring your... wall."],
                ["There you are. I have not touched anything. You may count it.", "All present and correct. I even found a coin that you had dropped.", "You left without counting again. It drives me mad."],
                ["Partner in crime! Without the crime, lately. I am losing my edge.", "Nobody came. I told two knights that you had moved to the coast.", "I have cheated at cards all day. Against myself. I lost."],
                ["I had my bag packed for a week, in case. This morning I unpacked it. All of it. Say something, or I shall cry.", "There is the only creature I never lied to. Lately.", "Here is my hand, and there is nothing up the sleeve. Look! Nothing!"],
            ],
            muses: [
                ["Cry a little. Not too much. Now look up through the lashes. Is it looking?", "I have talked my way out of two weddings and a hanging.", "It must have a weakness. Everybody has one. Mine is rubies.", "Oh, my poor old mother! She is quite well, really."],
                ["You really ought to be more careful whom you carry. That is a general remark.", "I lie when I am nervous. I am never nervous. There, you see?", "You believed me about the wolf. Nobody believes me about the wolf.", "It is no fun to fool somebody who does not mind."],
                ["I said something true today. By accident. It did not even hurt.", "You are a dreadful judge of character. Do not change.", "I could have had your purse just now. I wanted you to know that I did not.", "Do you know what is restful? Not having to remember what I told you."],
                ["I could have been rich by now, and I am sitting on a rock with you. Best bargain I ever made.", "I have been a dozen women. This is the first one that I should like to keep.", "I gave a beggar a real coin. He bit it. I was so offended.", "If I ever wink at you, it means: duck. If I wink twice, it means that I am fond of you."],
                ["They all wanted who I pretended to be. You wanted whoever was left.", "I stole one thing from you, on the first day. A small scale. I wear it. You may not have it back.", "My best trick was to make everybody love me. My worst was to believe that nobody could.", "Ask me anything. Go on. I shall tell you the truth, and I shall not even cross my fingers."],
            ],
            thinks: ["Helpless. Look helpless. Where does it keep the big ones?", "It sees through me, and it says nothing. That is unfair.", "I forgot to lie today. I must be ill.", "I should hate for it to find out who I was. I should hate more to go.", "It knows everything about me, and it still leaves the door open."],
            turns: ["You are not as stupid as you look. That is a compliment. It is also a nuisance.", "That was a true story just now. The whole of it. I heard myself tell it, and I could not stop.", "If I had a friend, I suppose that it would be like this. ...I have a friend. Good heavens.", "I have burned my false papers. All five of me. There is only this one left, and she is yours."],
        },
        Kind::Cursed => &Voice {
            greets: [
                ["Go away! It is not safe here! It is ME that is not safe!", "It is behind you. No. It is behind ME.", "Do not touch me. I say it for your sake."],
                ["You came back. They do not, usually.", "The milk is still good today. I looked.", "You sat down on the side that it comes from. Did you know?"],
                ["It is quieter when you are here. Sit down. Please.", "Good evening. Only the two of us? Yes. Only the two of us.", "I lit no candle. I do not need one when you are about."],
                ["I felt you beyond the hills. It did too, and it hid.", "The crows asked after you. I told them to mind their own business.", "I hummed all day. It hates that."],
                ["It said that you would not come. It says so every night. And every night I laugh at it. You came. You always come!", "I drew the curtain, and it was only night out there. Just night! Come and see!", "I have flowers on the sill. Look at them. They are GROWING."],
            ],
            muses: [
                ["It is laughing. Can you not hear it laughing?", "Seven steps from the door, and never on the third stone. Never on the third stone.", "They tied a bell to me, once. So that people could step aside.", "If it wants you, I shall not be able to stop it. Go. Please."],
                ["Do not say my name after dark. You cannot say it at all, of course. Good.", "I count who leaves. It is a short list now. There is nobody left on it but you.", "My shadow was late this morning. It does that.", "You do not make the sign when I pass. They all make the sign."],
                ["The shadow under your wing is only a shadow. You cannot think how restful that is.", "I slept. A whole night. I had forgotten that it ends in a morning.", "I broke a mirror, and nothing happened. NOTHING. I nearly broke another.", "It is so tired of you. It told me so. I pretended to be sorry."],
                ["If it takes me in the end, it will have to get past you. I do not think it likes its chances.", "I am happy. I am whispering it, so that it does not hear. I am HAPPY.", "It whispers that you will leave. I have begun to whisper back.", "Somebody sneezed, and I said 'bless you', and he thanked me! Just like that!"],
                ["I thought that I was a door for something dark. I am a door for you.", "I made a plan for next year. I never had a next year before.", "Whatever it took from me, it did not get this. It did not get this evening.", "I am not cursed. I was only waiting in a bad place."],
            ],
            thinks: ["Do not come close. Everything that comes close is harmed.", "It has not gone away. What does it want of me?", "It is quieter by this dragon. I can hear my own thoughts.", "I dare to hope. How dangerous.", "Let the dark come. It will find two of us."],
            turns: ["You have been here for a while, and nothing has happened to you. Nothing has happened to you!", "I dreamt last night. An ordinary dream. There was a goat in it. I woke up and wept for joy.", "I shall say it quickly, before it hears: you are my friend. There. Did the roof fall? The roof did not fall!", "It has let go of my hand. Or I have let go of it. I needed the hand for you."],
        },
    }
}

/// Said by anyone whose trust has fallen a step, to terrified, wary, at ease, a friend; and when it has come back.
pub const FELL: [&str; 4] = [
    "I was a fool to come near you. Stay away from me.",
    "I was beginning to feel at ease with you. I shall be more careful now.",
    "Something has changed between us. I do not like it, and I think that you know why.",
    "It hurts, you know. It hurts because it is you.",
];
pub const REGAINED: [&str; 4] = [
    "Very well. I shall try with you once more.",
    "It is better between us again. I had missed that.",
    "Friends again? Friends. Let us not do that a second time.",
    "I am all yours again. I never quite stopped, if you want to know.",
];
/// One who was carried off, at each step of the way back: what she thinks, and what little she says.
pub const CAPTIVE_THINKS: [&str; 5] = [
    "I hate it. I hate it. I must remember every turn of the way.",
    "It can be still. So it chose not to be, that day.",
    "It is trying to be sorry. I do not want to see that. I do see it.",
    "I do not forgive it. I only notice that I have stopped counting the days.",
    "I could go. Why do I look round for it first?",
];
pub const CAPTIVE_MUSES: [[&str; 3]; 5] = [
    ["...", "Do not look at me.", "They will come for me. You will see."],
    ["I have nothing to say to you.", "There was washing on the line, when you came. It will be ruined.", "You are quiet today. It changes nothing."],
    ["They have wilted. I have not thrown them out. Do not make anything of it.", "You need not walk on tiptoe. I can hear that you are doing it.", "I was going to be angry today, and then I slept too well."],
    ["The sea is that way. I can smell it.", "I laughed at something, and I was furious with myself.", "Do you ever wish that you had simply knocked?"],
    ["You are not what I wanted you to be. It was easier when you were.", "I have practised what I shall say to them at home. It keeps coming out kinder than I meant.", "If I ask you to take me home, will you really do it?"],
];
pub const COWED_THINKS: &str = "I do as it says. Only until it looks away.";

/// Six smaller talks of each nature, from the first shy one to one among friends.
pub fn small(kind: Kind) -> &'static [Heart; 6] {
    match kind {
        Kind::Frightened => {
            const H: [Heart; 6] = [
                h("I jump at everything. At doors. At spoons. Do I annoy you?", [
                    r("Tap the ground very softly with one claw, and wait", 5.0, -8.0, "That was a small noise. Was that so that I could practise? Do it again. There! I hardly jumped."),
                    r("Shake your head", 4.0, -5.0, "No? They all sighed at home, whenever I did it. You do not even sigh."),
                    r("Click your teeth, for fun", -2.0, 5.0, "EEK! That was not funny! It was not even a LITTLE bit funny!"),
                ]),
                h("What do dragons do, when they cannot sleep for worry?", [
                    r("Curl up small, nose under tail", 5.0, -6.0, "You make yourself little? But you are... Oh. I do that too. Under the blanket."),
                    r("Look up at the stars", 4.0, -4.0, "You count them? That is better than sheep. Sheep make me think of wolves."),
                    r("Breathe a tongue of flame", -2.0, 3.0, "You burn things. Yes. I might have guessed that."),
                ]),
                h("I saw a spider this morning, and I carried it outside. By myself. I wanted somebody to know.", [
                    r("Bow your head to her, as before a knight", 5.0, -5.0, "Oh, stop it! ...No, do not stop. One more bow. A small one."),
                    r("Look for the spider", 4.0, -3.0, "It went that way. You need not look so worried, it was only THIS big."),
                    r("Yawn", -3.0, 0.0, "It was large to me. Never mind. I should not have said anything."),
                ]),
                h("My sister says that I am the bravest of us, because I am afraid and she never is. Is that how it works?", [
                    r("Nod", 5.0, -5.0, "Then I have been brave every day of my life! Someone should have told me sooner!"),
                    r("Show her the old scars under your wing", 4.0, -4.0, "You were frightened too, when you got those? And you still fly. Oh, you do understand."),
                    r("Shrug your wings", -2.0, 0.0, "You do not know either. I had hoped that somebody did."),
                ]),
                h("When I am old, I want a garden with a low wall. So low that anybody could come in. What would you want?", [
                    r("Step over a wall that is not there, and lie down", 5.0, 0.0, "You would come in and lie on my cabbages! Very well. I shall plant them round you."),
                    r("Sniff at a flower", 4.0, 0.0, "Flowers? Then there shall be flowers. And cabbages. I am very fond of cabbages."),
                    r("Look at the sheep on the hill", -2.0, 3.0, "Not sheep. There will be no sheep, if you look at them like that."),
                ]),
                h("I practised something. I am going to shout at you, and you must not mind. ...BOO! Did it work?", [
                    r("Fall over sideways", 5.0, 0.0, "I KNOCKED OVER A DRAGON! Did anybody see? Nobody? I knocked over a DRAGON!"),
                    r("Jump back, eyes wide", 4.0, 0.0, "You did jump! Or you are very kind. I do not care which of them it was."),
                    r("Roar back at her", -3.0, 5.0, "That was too good. That was MUCH too good. Give me a moment, I must find my shoes."),
                ]),
            ];
            &H
        }
        Kind::Adventurous => {
            const H: [Heart; 6] = [
                h("What is the farthest that you have ever been? Point!", [
                    r("Point straight up", 5.0, 0.0, "UP? How far up? What is there? Is it cold? Oh, I am going to burst!"),
                    r("Point across the sea", 4.0, 0.0, "Over the water? They told us that there is nothing. I KNEW that there was something!"),
                    r("Point to your cave", -2.0, 0.0, "Home. Oh. Well. That is... nice for you, I suppose."),
                ]),
                h("I stole a boat when I was nine. It had a hole in it. What was your first bad idea?", [
                    r("Show her a burnt patch on your own tail", 5.0, 0.0, "You set fire to YOURSELF! Ha! Oh, we are going to get on, you and I."),
                    r("Hide your face under a wing", 4.0, 0.0, "So bad that you cannot tell me? I shall guess. Was it a church? It was a church!"),
                    r("Look stern", -2.0, 2.0, "I did give it back! Most of it. The part that floated."),
                ]),
                h("They say that I shall fall down dead one of these days, with a silly grin on my face. Do you think so?", [
                    r("Put a wing under her, to catch her", 5.0, 0.0, "A net! I have a net with teeth! Now I can do ANYTHING! Why do you look so worried?"),
                    r("Show her your own grin", 4.0, 0.0, "Ha! There are a great many teeth in that grin. Two of us, then."),
                    r("Shake your head at her", -3.0, 0.0, "You sound just like my aunt. And she had no wings to say it with."),
                ]),
                h("If you could give one hour of the sky to somebody who had never flown, to whom would you give it?", [
                    r("Look at the oldest house in the valley", 5.0, 0.0, "Old Tam! He has sat by that window for ten years, watching the birds. Oh, you have a good heart, you monster."),
                    r("Look at her", 4.0, 0.0, "To me? You did that already, silly. And I have not come down since."),
                    r("Fold your wings tight", -2.0, 0.0, "Nobody? You would keep it all? I do not believe you. Not quite."),
                ]),
                h("I had a chance to turn back, on the first day. There was a gap in the rocks. I looked at it, and I looked at you. Guess.", [
                    r("Tilt your head: why did you stay?", 5.0, 0.0, "Because you were pretending not to watch! You left that gap for me. Did you not? You DID!"),
                    r("Lie down across the gap that she means", 4.0, 0.0, "Too late, great lump! I am in already. You would have to throw me out."),
                    r("Look surprised that there was a gap", -2.0, 0.0, "You did not know? Then I am a worse prisoner than I thought, and you a worse jailer."),
                ]),
                h("I am going to say something, and then we shall both look at the view. I am happiest when I am with you. There. Look at the view.", [
                    r("Look at the view, and lean on her a little", 5.0, 0.0, "You leaned. I felt that. We are still looking at the view. What a good view."),
                    r("Look at her instead", 4.0, 0.0, "The VIEW, I said! It is over THERE! Oh, you impossible animal. All right. Look, then."),
                    r("Take off", -3.0, 0.0, "I say one true thing, and off it flies! Come back! That was my trick!"),
                ]),
            ];
            &H
        }
        Kind::Spoiled => {
            const H: [Heart; 6] = [
                h("What do you think of this gown? Be honest. No, do not be honest.", [
                    r("Look at her face, and not at the gown", 5.0, 0.0, "You did not even look at it. You looked at... Well. Nobody has ever failed to look at the gown."),
                    r("Blow the dust off it, gently", 4.0, 0.0, "Oh! It IS blue! I had forgotten that it was blue!"),
                    r("Shrug", -2.0, 0.0, "I said do not be honest! What did I just say?"),
                ]),
                h("I had a singing teacher, a dancing teacher, and a teacher for sitting down. What did they teach you?", [
                    r("Sit down, very badly", 5.0, 0.0, "Oh, that is dreadful! No, back straight! Tail in! Ha! I am the teacher now!"),
                    r("Dance three steps", 4.0, 0.0, "You are treading on everything I own. Again! With the left foot!"),
                    r("Look proud: nothing", -2.0, 0.0, "Nothing. And you are pleased about it. That is my father all over."),
                ]),
                h("My maid had a little boy. I never asked for his name. It has begun to bother me. Is that normal?", [
                    r("Nod, and look toward her village", 5.0, 0.0, "I could still ask. Yes. I could simply go up to her and ask. Heavens, what if it is Bertram."),
                    r("Lay your head down beside her", 4.0, 0.0, "You think that it does me credit. It does not. But thank you."),
                    r("Look bored", -2.0, 0.0, "I see. Then I shall be bothered by myself."),
                ]),
                h("I made this for you. It is a scarf. It is for one claw. I ran out of wool, and of patience.", [
                    r("Hold out the claw, and keep quite still", 5.0, 0.0, "It fits! It does not fit at all! Do not ever take it off!"),
                    r("Sniff at it, and hum", 4.0, 0.0, "It smells of sheep, yes. Do not EAT it. It is a gift, not a starter."),
                    r("Drop it on the heap of gold", -3.0, 0.0, "Not there. That is where things go that do not matter."),
                ]),
                h("They always said that I am difficult. You may say it too. I should prefer to hear it from you.", [
                    r("Shrug, and stay where you are", 5.0, 0.0, "Difficult, and you stay. So those are two separate things. All my life I thought that it was one."),
                    r("Nod, with a grin", 4.0, 0.0, "You need not enjoy it so much! ...You are right, though. I am. Magnificently."),
                    r("Shake your head, all innocence", -2.0, 0.0, "Liar. That is what they all did. They shook their heads, and they left early."),
                ]),
                h("If somebody wrote a song about me, what should be in it? Not my hair.", [
                    r("Point at the water that she fetched herself", 5.0, 0.0, "The WATER? A ballad about a bucket. Oh, you are right. That was the best day. Put in the bucket."),
                    r("Hum a tune, low and grand", 4.0, 0.0, "That is how it goes? It is so much bigger than I am. Hum it again."),
                    r("Point at her jewels", -2.0, 0.0, "I said... never mind. You were doing so well."),
                ]),
            ];
            &H
        }
        Kind::Warrior => {
            const H: [Heart; 6] = [
                h("When did you last lose a fight?", [
                    r("Show her an old, long scar", 5.0, 0.0, "That was a ballista. From below. And you told me, straight out. Good. I trust those who can lose."),
                    r("Nod toward her", 4.0, 0.0, "To me? I have not even fought you yet! Ha! Flatterer."),
                    r("Look as if it never happened", -3.0, 0.0, "Everyone has lost one. Those who say no are lying, or are about to."),
                ]),
                h("My drill master hit us when we were tired. I hit nobody, and mine held the line. Which of us was right?", [
                    r("Tap the ground beside her", 5.0, 0.0, "Me. Yes. I always thought so. I never had a dragon to agree with me before."),
                    r("Growl at the thought of the drill master", 4.0, 0.0, "He would have dropped his stick. How I should have liked to see that."),
                    r("Shrug", -2.0, 0.0, "You are large enough not to need to know. We small ones had to."),
                ]),
                h("Teach me something. How do you know that somebody is behind you?", [
                    r("Close your eyes, and turn your ears", 5.0, 0.0, "By listening. Wait. There is... a mouse! There is a mouse behind me! Ha!"),
                    r("Lift one scale on your back", 4.0, 0.0, "You feel the air move? I shall have to grow scales, then. Or shave my neck."),
                    r("Creep up behind her", -2.0, 5.0, "Do NOT do that. My hand was on the knife. I mean it. Not that."),
                ]),
                h("I was offered a medal for a day I am ashamed of. I threw it into a river. What would you have done?", [
                    r("Dip your claw into the water with hers", 5.0, 0.0, "You would have thrown it with me. Yes. I think that you would. It went a long way, for so small a thing."),
                    r("Lie down beside her in silence", 4.0, 0.0, "No questions. Good. You are the first who did not ask which day."),
                    r("Look for the river: gold?", -2.0, 0.0, "It was tin. They are always tin. That is not the POINT, you old magpie."),
                ]),
                h("Do you want to spar? Gently. I promise not to hurt you.", [
                    r("Lie down, and offer one claw to wrestle", 5.0, 0.0, "One claw against both my arms! Unfair! Push harder! HA! That one was mine!"),
                    r("Bow, as fighters do", 4.0, 0.0, "You know the bow! Who taught you the bow? There is a story there, and I shall have it."),
                    r("Knock her over with your tail", -2.0, 3.0, "Oof. Right. Yes. You are bigger. I had noticed that before."),
                ]),
                h("I am asked what I fight for. I used to say: for the king. I have never met him. I have met you.", [
                    r("Lay your sword arm, so to speak, across your chest", 5.0, 0.0, "A salute! From a dragon! Straighten the wing. There. Now I shall have to stand up and return it."),
                    r("Touch her shield with your brow", 4.0, 0.0, "So be it. I shall paint you on it. I cannot paint. It will look like a duck."),
                    r("Look away, embarrassed", -3.0, 0.0, "Too much. I know. Soldiers should stick to the weather."),
                ]),
            ];
            &H
        }
        Kind::Sorceress => {
            const H: [Heart; 6] = [
                h("Pick a card. No, not with THAT claw. There. Now, what do you think that it means?", [
                    r("Turn the card over, and look at her", 5.0, 0.0, "The Tower. And you look at me, not at it. Yes. Quite right. It is only paper."),
                    r("Blow it away", 4.0, 0.0, "That is one way to change your fate! I must try that!"),
                    r("Eat the card", -2.0, 0.0, "That was my mother's deck. You have just eaten Death. I hope that he disagrees with you."),
                ]),
                h("I can make a light. Only a little one. It is the first thing one learns. Do you want to see it?", [
                    r("Lower your eye to her palm", 5.0, 0.0, "See how it leans to you? It likes you. It is not supposed to like anybody."),
                    r("Make a small flame of your own beside it", 4.0, 0.0, "Oh! They are dancing. Yours leads. Of course yours leads."),
                    r("Blow it out", -2.0, 0.0, "It took me two years to learn that. You took one breath."),
                ]),
                h("They sent for me when a cow was sick, and crossed themselves when I left. Which of the two is the truth?", [
                    r("Hold up one claw, then the other: both", 5.0, 0.0, "Both. They were grateful AND afraid. Yes. That is less simple, and it hurts less."),
                    r("Moo", 4.0, 0.0, "Did you just... Do that again. No, do not. I have a reputation. Do it again."),
                    r("Look toward the cows with interest", -2.0, 0.0, "We were talking about ME."),
                ]),
                h("Something true, for something true. I am afraid of deep water. Now you.", [
                    r("Show her how you flinch at thunder", 5.0, 0.0, "THUNDER? You are the thing that they mistake for thunder! Oh, come here."),
                    r("Point at the ballistas on the wall", 4.0, 0.0, "Yes. That is a sensible fear. I had hoped for something sillier, but thank you."),
                    r("Shake your head: nothing frightens you", -2.0, 0.0, "I gave you a real one. That was not a fair trade."),
                ]),
                h("I could make you small. For an hour. You could sit in my lap, and see what a teacup is like. Shall I?", [
                    r("Make yourself as small as you can", 5.0, 0.0, "There is no need! You are doing it all by yourself! Look at you! Oh, look at your TAIL!"),
                    r("Look at a teacup with great longing", 4.0, 0.0, "You want to! You really do! I shall have to look up how to bring you back. It is a detail."),
                    r("Spread your wings to their full width", -2.0, 0.0, "Yes, yes. We have all seen them. I only thought that it might be cosy."),
                ]),
                h("Everything I love, I have kept secret, so that it could not be taken. I am tired of secrets. Whom should we tell first?", [
                    r("Turn toward the valley, and hum so that all may hear", 5.0, 0.0, "All of them? At ONCE? They are coming out of their doors! Oh well. Good evening, everybody. This is my dragon."),
                    r("Look at the moon", 4.0, 0.0, "She knows. She has known for weeks. She is a dreadful gossip."),
                    r("Lay a claw on your lips", -2.0, 0.0, "Still a secret. If you like. I had rather hoped... No. It is nothing."),
                ]),
            ];
            &H
        }
        Kind::Cruel => {
            const H: [Heart; 6] = [
                h("If I pushed somebody off this rock, would you catch them?", [
                    r("Nod at once", 5.0, 0.0, "At once. Not even a pause. Then you would catch me too, would you not? I am only asking."),
                    r("Move between her and the edge", 4.0, 0.0, "I was not GOING to. You stepped in front of it so quickly. Were you afraid for them, or for me?"),
                    r("Look over the edge, curious", -2.0, 0.0, "You would watch. So would I, once. I did not like seeing it from outside."),
                ]),
                h("I pulled the wings off things when I was small. You have wings. You ought to know that about me.", [
                    r("Spread a wing, and lay it in her lap", 5.0, 0.0, "Are you mad? After what I just... It is so thin. One can see the light through it. I would not. I would never."),
                    r("Look at her for a long time", 4.0, 0.0, "Do not ask me why. I was small, and I wanted something to be smaller."),
                    r("Pull your wings close", -3.0, 5.0, "Yes. Keep them there. That is where I should keep them."),
                ]),
                h("A child waved at us today. I looked behind me, to see whom she meant. Whom did she mean?", [
                    r("Touch her with the tip of your nose", 5.0, 0.0, "Me. Nonsense. ...What does one do? Does one wave back? How high does one hold the hand?"),
                    r("Wave a wing", 4.0, 0.0, "You waved back. I see. That is all that it takes. How stupid. How stupidly easy."),
                    r("Point at yourself", -2.0, 0.0, "Of course. You. Who else would she mean."),
                ]),
                h("Somebody left bread at the foot of your hill. It is not poisoned. I tried it. Why would anybody do that?", [
                    r("Push the bread back to her", 5.0, 0.0, "It is for me? There is a note. 'For the lady.' I have never been anybody's lady. I am not hungry. Give it here."),
                    r("Eat half, and leave her half", 4.0, 0.0, "We share it. Fine. It wants salt. I have something in my eye, that is all."),
                    r("Look for who left it, and growl", -2.0, 0.0, "Do not frighten them off! ...Did I say that? I did not say that."),
                ]),
                h("I met one of the eleven today. At the market road. She did not know me. I could have told her. What do you think I did?", [
                    r("Wait, without judging", 5.0, 0.0, "I carried her basket. She is old. It was heavy. I did not say who I was. I just carried the wretched basket."),
                    r("Lay your chin on the ground, eyes on her", 4.0, 0.0, "You think that I was kind. I was! It was horrible! I should like to do it again."),
                    r("Draw a claw across your throat", -3.0, 0.0, "You still think that? After all this time? ...No. I suppose that I have earned it."),
                ]),
                h("If I had met you when I was twelve, in the snow, what would you have done?", [
                    r("Curl round her, and close your eyes", 5.0, 0.0, "Yes. Like this. Just like this. Stay. I am going to be twelve for a moment, and you are not to mention it."),
                    r("Blow warm air over her hands", 4.0, 0.0, "They are not even cold now. You know that, do you not? Do not stop."),
                    r("Look toward the village that did it", -2.0, 0.0, "No. Not them. For once I was not talking about them."),
                ]),
            ];
            &H
        }
        Kind::Kindhearted => {
            const H: [Heart; 6] = [
                h("What do you like best? I have only ever heard what you like to EAT.", [
                    r("Roll in the grass", 5.0, -5.0, "Oh! Look at you! Like a pony! A dreadful, enormous pony!"),
                    r("Look at the evening sky", 4.0, -4.0, "The quiet, just then. Yes. When the swallows go in. That is mine too."),
                    r("Look at the sheep", -2.0, 0.0, "Yes. That is the part that I had heard about."),
                ]),
                h("The baker is a mean man, and he lost his wife last year. Should I be cross with him, or sorry for him?", [
                    r("Look at both her hands, one after the other", 5.0, 0.0, "Both. One in each hand. Yes. I shall be cross about the bread, and sorry about the rest."),
                    r("Lay your head down, sadly", 4.0, 0.0, "Sorry, then. You are softer than I am! Who would have thought it?"),
                    r("Show your teeth", -2.0, 3.0, "We do not bite the baker. I am quite sure about that one."),
                ]),
                h("I found a bird with a broken wing. Would you keep it warm? You are the best stove for miles.", [
                    r("Open your claw, flat on the ground, and wait", 5.0, -5.0, "It hopped in! It is asleep! You may not move until Thursday. I am sorry. I ought to have said so before."),
                    r("Breathe on it, very softly", 4.0, -3.0, "Not too hot! ...No. Just so. You have done this before, I think. You have such careful breath."),
                    r("Lick your lips", -3.0, 5.0, "NO. No! Give me a moment, I shall take it to the priest."),
                ]),
                h("When I was angry as a girl, they told me to smile. I have been smiling for twenty years. May I stop for a little?", [
                    r("Pull a dreadful, scowling face with her", 5.0, 0.0, "GRRR! Like that? GRRRR! Oh, that is good! Why did nobody ever tell me how good that is?"),
                    r("Nod, and look away, to let her", 4.0, 0.0, "Thank you. There. This is only my face. It is rather a tired one."),
                    r("Nudge her cheek upward", -2.0, 0.0, "Oh. No, you mean it well. There. I am smiling again."),
                ]),
                h("A mother in the village has named her baby after you. After the word that they use for you, that is. Do not laugh.", [
                    r("Sit up very straight", 5.0, 0.0, "You are PROUD! You are! Little 'Beast' weighs nine pounds, and he has your voice."),
                    r("Snort smoke in surprise", 4.0, 0.0, "I know! I wept for an hour! They used to frighten children with that word!"),
                    r("Look as if it were only right", -2.0, 0.0, "A little humility, dear. A very little. There, that is enough."),
                ]),
                h("If I am ever hard on you, will you tell me? I am so afraid of hurting what I love, and not seeing it.", [
                    r("Nod, and tap your heart with one claw", 5.0, 0.0, "You shall tap, just there, and I shall stop. That is a good sign. I wish that people had it."),
                    r("Look at her as if she could not hurt a fly", 4.0, 0.0, "I once made the priest cry! He was very wrong about the poor box, but STILL!"),
                    r("Pretend to limp", -2.0, 0.0, "Where? WHERE does it... Oh, you wicked thing! I believed you!"),
                ]),
            ];
            &H
        }
        Kind::Merry => {
            const H: [Heart; 6] = [
                h("Why did the dragon cross the river? Go on. Guess!", [
                    r("Think hard, scratch your chin, and give up", 5.0, -5.0, "Because nobody had the courage to tell him about the bridge! HA! Oh, you were thinking so hard, you dear!"),
                    r("Look at the river, worried", 4.0, -3.0, "It is a joke, my lamb. There is no river. Well, there is one, but it is not in the joke."),
                    r("Turn your back", -2.0, 0.0, "Tough crowd. All right. I have forty more."),
                ]),
                h("I put too much salt in everything when I am worried. Taste this. Am I worried?", [
                    r("Drink half a lake", 5.0, -5.0, "THAT bad? Ha! Oh dear. Yes. I suppose that I am worried. It is better, now that it is funny."),
                    r("Lick the pot clean, bravely", 4.0, -4.0, "You ate it. All of it. With your eyes shut. You are a gentleman, wherever you keep it."),
                    r("Spit it out", -2.0, 0.0, "One says 'interesting'. In my trade one says 'interesting', and asks for bread."),
                ]),
                h("Every inn has one guest who sits alone and says nothing. I always sat down by that one. Can you guess why I came to you?", [
                    r("Move over on the bench that you do not have", 5.0, 0.0, "Shove up, then. There. Two mugs, no talk. You will be telling me your whole life by midnight, they always do."),
                    r("Look down at your claws", 4.0, 0.0, "I know. It is all right. You need not say anything. That was always the rule at that table."),
                    r("Growl that you are quite well alone", -2.0, 0.0, "They all say that too. I shall bring the soup anyway."),
                ]),
                h("I will tell you something that is not funny. Our inn burned down. It was not you. It was a candle. I made jokes about it all winter.", [
                    r("Lie down beside her, and make no sound", 5.0, 0.0, "...Father sat in the ashes, looking for his spoon. I have never been able to make that one funny. Thank you for not laughing."),
                    r("Scratch the shape of a house into the earth", 4.0, 0.0, "With the crooked chimney! No, more to the left. There. That was it. That was just how it was."),
                    r("Chuckle, to be polite", -3.0, 0.0, "Not this one, love. I did say."),
                ]),
                h("If I taught you one song, only one, for when I am not there, which kind should it be?", [
                    r("Sway slowly from side to side", 5.0, 0.0, "A slow one. For carrying somebody up to bed. My mother's, then. Low, now. Lower. Oh, listen to you. The cups are humming."),
                    r("Stamp your foot, so that the pots jump", 4.0, 0.0, "A DRINKING song! Mind the pots! ONE, two, three, and up she goes!"),
                    r("Cover your ears", -2.0, 0.0, "My singing is NOT that... It is a little bit that bad. But you need not show it!"),
                ]),
                h("Everybody asks me to cheer them up. If I were ever sad, properly sad, what would you do?", [
                    r("Pull the silliest face that a dragon can pull", 5.0, 0.0, "Your EYES went in two... HA HA! Oh! Oh, you studied! You have been practising that for me!"),
                    r("Fold her under your wing, and wait", 4.0, 0.0, "And no joke at all. Just the wing. Yes. That would do it. That would do it better than any joke."),
                    r("Look lost", -2.0, 0.0, "You would not know. No. Nobody does. I shall write you some instructions."),
                ]),
            ];
            &H
        }
        Kind::Gentle => {
            const H: [Heart; 6] = [
                h("May I look at that claw? I shall not touch it, if you do not want me to.", [
                    r("Lay it down before her, and look the other way", 5.0, -6.0, "You looked away so that it would be easier. For me, or for you? ...There was a stone in it. Look. All this time."),
                    r("Hold out just the tip", 4.0, -5.0, "Only the tip. That is quite right. We have all the time in the world. Tomorrow a little more."),
                    r("Snatch it back", -2.0, 5.0, "Shh. It is all right. I asked too soon. That was my mistake, and not yours."),
                ]),
                h("The old ewe died last night. I sat with her. People say that it was only a sheep. What do you say?", [
                    r("Lower your head, and close your eyes", 5.0, -3.0, "Yes. That is what I did. She was called Nettle. She bit everybody, and I loved her so."),
                    r("Dig a place for her under the tree", 4.0, 0.0, "With such care. You went round the roots. Thank you. I could not have got through the frost."),
                    r("Look hungry", -4.0, 5.0, "Not this one. Please. Not this one."),
                ]),
                h("I can tell what an animal wants, and with people I never can. They say one thing, and their hands say another. Are you like that?", [
                    r("Lay your ears, your tail and your claws all quite still", 5.0, -4.0, "No. All of you says the same thing. How restful! I could look at that for hours."),
                    r("Shake your head", 4.0, -3.0, "I did not think so. Your tail would have told me, anyway. It tells me everything."),
                    r("Nod, with a wagging tail", -2.0, 0.0, "Your head says yes, and your tail says no. Now you are teasing me! ...I think? You see? That is just what I mean."),
                ]),
                h("They laughed at me, because I cried when the geese flew south. I only wanted to know that they would come back. Do you know where they go?", [
                    r("Point south, then draw a circle that comes back", 5.0, 0.0, "And back again. You have SEEN it. You have flown beside them, have you not? Oh, tell me that they were well."),
                    r("Offer her your back: we can go and look", 4.0, 0.0, "Follow them? One can simply follow them? I never thought of that. I thought that one had to wait."),
                    r("Snap at a goose that is not there", -2.0, 0.0, "I had forgotten about that side of you. They are not for that."),
                ]),
                h("I bottle-fed a wolf once. Everybody told me that it would turn on me. It did not. It turned on them, a little. Was I wrong?", [
                    r("Lay your head in her lap, like a pup", 5.0, 0.0, "You great soft... That is exactly what he did. With the same foolish look. No. No, I was not wrong."),
                    r("Tilt your head: where is he now?", 4.0, 0.0, "In the high woods. He has pups. He comes down when it snows, and we do not say much."),
                    r("Show your fangs, and look innocent", -2.0, 0.0, "Yes. I know what teeth look like. I also know what a joke looks like. That was one, was it not?"),
                ]),
                h("I should like to ask you for nothing. I only wanted to sit here and tell you that there is nothing I want. That has never happened to me before.", [
                    r("Breathe out, long and slow, as she does", 5.0, 0.0, "...There. Together. Do you hear it? The whole hill does it with us."),
                    r("Lay a wing round the two of you", 4.0, 0.0, "It is like being inside a tent when it rains. And it does not even rain."),
                    r("Look about for something to give her", -2.0, 0.0, "No, no. Lie down, you dear. You have already done it."),
                ]),
            ];
            &H
        }
        Kind::Scholar => {
            const H: [Heart; 6] = [
                h("How do you count? With your claws? Then you would count in eights! Do you count in eights?", [
                    r("Tap eight times, stop, and tap once more", 5.0, -4.0, "Eight, and one! It is TRUE! Do you know what this means for the calendars? No? Nobody ever does!"),
                    r("Look at your claws, puzzled", 4.0, -3.0, "You have never thought about it. I have ruined counting for you. I am so sorry. Try not to think of your tongue."),
                    r("Scatter her counting stones", -2.0, 0.0, "Those were in ORDER."),
                ]),
                h("They let me into the library, but only after dark, so that nobody would see a girl there. Would you have let me in?", [
                    r("Push open a door that is not there, very wide", 5.0, -3.0, "In broad daylight! By the FRONT door! Oh, I shall imagine that every time I climb through a window."),
                    r("Growl at the thought", 4.0, 0.0, "At the librarian? Yes. He had a small beard. You would have liked to growl at it."),
                    r("Tilt your head: what is a library?", -2.0, 0.0, "It is... Oh dear. Sit down. This will take a while."),
                ]),
                h("Here is my drawing of you. The proportions gave me trouble. Is it like you?", [
                    r("Look at it for a long time, then at the lake, at yourself", 5.0, 0.0, "You are comparing! You are checking my WORK! That is the nicest thing that anybody has ever done!"),
                    r("Hum, and tap the wings with a claw", 4.0, 0.0, "They ought to be larger? They will not fit on the page. Nothing about you fits on the page."),
                    r("Sneeze on it", -2.0, 0.0, "Well. Now it has your likeness AND your sneeze."),
                ]),
                h("I corrected a great man in front of everybody. He was wrong. I was right. They never asked me again. Was I wrong to be right?", [
                    r("Shake your head, slowly and firmly", 5.0, 0.0, "No. No! I was not! I have wanted somebody to shake their head like that for eleven years!"),
                    r("Move over, so that there is room beside you", 4.0, 0.0, "A seat. That is all that I wanted. A seat at the table. It is a very large table, yours."),
                    r("Waver with your claw: perhaps", -2.0, 0.0, "Perhaps. Everybody says perhaps. Two and two is not PERHAPS."),
                ]),
                h("If you could keep only one memory out of all your centuries, which one would it be?", [
                    r("Look at her", 5.0, 0.0, "That is not an answer, that is... You are serious. You have had six hundred years, and... I need to sit down."),
                    r("Close your eyes, and spread your wings a little", 4.0, 0.0, "The first flight. Of course. I shall not ask for more. I could see it on your face."),
                    r("Look at your gold", -2.0, 0.0, "You have a great deal of memory, and very little taste."),
                ]),
                h("I have finished the book. The one about you. Now I do not know what to do with my hands. What comes after the last page?", [
                    r("Turn an empty page for her with the tip of a claw", 5.0, 0.0, "Another one. Naturally. Volume two! How could I be so... And you turned it so carefully. You did not even tear it."),
                    r("Take her onto your back", 4.0, 0.0, "Out THERE. Yes. One has to go and get some more of it first. Wait, my hat!"),
                    r("Curl up on the book, and sleep", -2.0, 0.0, "That is one opinion of it, I suppose."),
                ]),
            ];
            &H
        }
        Kind::Deceptive => {
            const H: [Heart; 6] = [
                h("Which hand is the coin in?", [
                    r("Point at her sleeve", 5.0, 0.0, "How did you... Nobody ever says the sleeve! NOBODY! Again. This time I shall try."),
                    r("Point at both hands", 4.0, 0.0, "Hedging! You would make a dreadful gambler, and a very good banker."),
                    r("Snatch at her hands", -2.0, 0.0, "Ow! It is a GAME. You are supposed to guess."),
                ]),
                h("If you caught a thief, a small one, with cold hands, what would you do?", [
                    r("Move aside, to let her nearer to the warmth", 5.0, -3.0, "Oh. You would let... They would never leave. You do see that? They would never ever leave."),
                    r("Give the thief one coin", 4.0, 0.0, "One. That is clever. That is so much harder to steal from than a locked door."),
                    r("Bite the air", -3.0, 8.0, "Yes. Well. It was only a question. Somebody else's question."),
                ]),
                h("I told the others at the well that you snore poetry. They believed it. Are you cross?", [
                    r("Snore, in rhyme", 5.0, 0.0, "That was a COUPLET! You wonderful liar! Where have you been all my life?"),
                    r("Snort with laughter", 4.0, 0.0, "You see, a good lie hurts nobody, and everybody goes home happy. That is an art."),
                    r("Look dignified", -2.0, 0.0, "It was a compliment. Partly. Oh, do not puff up like that."),
                ]),
                h("I had a sister. We worked together. She got caught, and I got away. I tell it as a funny story, usually.", [
                    r("Do not laugh", 5.0, 0.0, "No. It is not funny, is it? I leave out her name, when I tell it. It is Isolde. It was Isolde."),
                    r("Lay your tail about her feet", 4.0, 0.0, "That is not fair. I had the funny ending all ready."),
                    r("Laugh", -3.0, 0.0, "Yes. That is where they all laugh."),
                ]),
                h("You could look into my bag, any time. You never have. Do you want to know what is in it?", [
                    r("Push the bag back to her, closed", 5.0, 0.0, "You do not NEED to know. Ugh. That is so much worse than being searched. It is a comb. It is only a comb and a spoon."),
                    r("Look at her, and not at the bag", 4.0, 0.0, "I am more interesting than the bag? That is the best thing that anybody has ever got wrong about me."),
                    r("Sniff at it for gold", -2.0, 0.0, "There it is. I knew it. No, no, look, by all means. It is a comb."),
                ]),
                h("They have offered me a job. One night, and I should be rich. All I have to do is open your door. I said I would think about it. I am thinking. Out loud. To you.", [
                    r("Go and open the door yourself", 5.0, 0.0, "What are you... You cannot just OPEN it! Now I have to stand in it all night with a stick! Give me a stick!"),
                    r("Lie down, and wait for her answer", 4.0, 0.0, "I said no. I said it before he had finished. I only wanted to see whether you would trust me to."),
                    r("Drag your gold into the farthest corner", -4.0, 0.0, "I told you, did I not? I came and TOLD you. That ought to have been worth something."),
                ]),
            ];
            &H
        }
        Kind::Cursed => {
            const H: [Heart; 6] = [
                h("It speaks to me at night. Would you like to know what it says? Most people would not.", [
                    r("Lie down, and turn both ears to her", 5.0, -5.0, "It says that nobody would lie down and listen. Ha. HA! Did you hear that? You made a liar of it!"),
                    r("Look her in the eye, and nod", 4.0, -4.0, "It says that I am alone. It has only ever said that one thing. It is not very clever, is it?"),
                    r("Look nervously behind you", -2.0, 5.0, "No. You are right. It is better not to know."),
                ]),
                h("I used to have a cat. He was not afraid of it. I think that he simply had not noticed. Are you a little like that?", [
                    r("Wash your claw, like a cat", 5.0, -4.0, "You ARE! That is exactly how he did it! Oh, I have not thought of him for so long without it hurting."),
                    r("Curl up, and pretend to sleep", 4.0, -3.0, "Just so. Whole armies of darkness, and he was on the warm chair."),
                    r("Look offended", -2.0, 0.0, "He was a very GOOD cat."),
                ]),
                h("People ask what it is like. I say: like being followed by the last thing that you regret. What would follow you?", [
                    r("Look back over your shoulder, toward a burnt field", 5.0, -3.0, "That one. Yes. Then we both have somebody walking behind us. Let them talk to each other for a while."),
                    r("Look at the sky, for a long time", 4.0, 0.0, "Many things. I am sorry. I did not mean to call them."),
                    r("Shake yourself: nothing", -2.0, 0.0, "Nothing at all? I should like to know how one does that. Or perhaps I would not."),
                ]),
                h("There is a word that would send it away. I have to say it to somebody who will not run. I am not ready. I only wanted you to know that there is one.", [
                    r("Sit down, as one who has time", 5.0, 0.0, "You will wait. For as long as... Yes. I believe that you will. It does not believe it. It has gone very quiet."),
                    r("Nod once", 4.0, 0.0, "One nod. That is enough. That is just the right amount."),
                    r("Nudge her: say it now!", -2.0, 0.0, "Not now! I said that I... No. Not today. Do not push me toward it."),
                ]),
                h("If I laugh too loudly, it comes. So I have always laughed very small. Do you want to hear how small?", [
                    r("Tickle her with the tip of your tail", 5.0, 0.0, "Do not! It will... ha! HA HA! Stop! It is... it did not come. It did not COME! Do that again!"),
                    r("Laugh as small as you can, too", 4.0, 0.0, "Hff. Hff. That is the silliest thing I have ever heard. A dragon, giggling into a claw!"),
                    r("Look about for it, on guard", -2.0, 0.0, "You are kind. But now I am listening for it too."),
                ]),
                h("I should like to plant a tree. One that takes a hundred years. It is a very bold thing, for somebody like me. Where shall we put it?", [
                    r("Dig a hole with one claw, right there", 5.0, 0.0, "HERE? Now? I have only this chestnut! ...There. In you go. Grow. We shall both be watching you, one of us for longer."),
                    r("Look at the hill where the sun comes up", 4.0, 0.0, "On the morning side. Yes! It hates the morning. Oh, that is a very good place."),
                    r("Count on your claws how long that is", -2.0, 0.0, "I know how long it is. That is the whole point. Do not do sums at me."),
                ]),
            ];
            &H
        }
    }
}
