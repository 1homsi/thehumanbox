//! Actions whose only input is the thought, also told as a life event.
//! Each row starts at the indicated action id. Keep the order for saved worlds.

#[rustfmt::skip]
pub(super) const DOMESTIC: [&str; 50] = [
    /*  540 */ "sweep floor", "mop floor", "make bed", "wash dishes", "do laundry",
    /*  545 */ "hang clothes", "fold clothes", "iron clothes", "dust shelves", "polish silver",
    /*  550 */ "clean window", "clean mirror", "wash car", "beat rug", "change sheets",
    /*  555 */ "organize pantry", "stock pantry", "restock firewood", "oil hinges", "patch roof",
    /*  560 */ "patch wall", "sharpen knife", "refill lamp", "empty chamber pot", "air out room",
    /*  565 */ "shake blankets", "boil water pot", "rinse cloth", "scrub pot", "scrub pan",
    /*  570 */ "brew tea at home", "brew coffee at home", "knead dough", "bake loaf", "set table",
    /*  575 */ "clear table", "light hearth", "bank fire", "stoke fire", "close shutters",
    /*  580 */ "open shutters", "beat pillows", "arrange flowers", "water houseplants", "prune houseplant",
    /*  585 */ "feed cat", "feed dog", "brush dog", "brush cat", "sweep step",
];

#[rustfmt::skip]
pub(super) const HOBBIES: [&str; 50] = [
    /*  600 */ "read book for fun", "write journal", "sketch subject", "doodle", "whittle wood",
    /*  605 */ "collect pebbles", "collect feathers", "press flowers", "paint watercolor", "practice lute",
    /*  610 */ "practice drums", "sing for self", "hum tune", "knit scarf", "crochet blanket",
    /*  615 */ "sew patches", "embroider cloth", "carve chess piece", "play chess at home", "solve riddle",
    /*  620 */ "do puzzle", "fold paper bird", "build model", "build diorama", "paint figurine",
    /*  625 */ "collect coins", "collect stamps", "practice calligraphy", "keep diary", "read poetry alone",
    /*  630 */ "reread favorite", "collect seashells", "dry herbs hobby", "press leaves", "shadow box",
    /*  635 */ "arrange pebbles", "daydream", "play marbles", "spin top", "juggle pebbles",
    /*  640 */ "whistle song", "polish keepsake", "catalogue finds", "organize collection", "trade trinket",
    /*  645 */ "teach self", "practice recitation", "practice writing", "watch clouds", "watch stars alone",
];

#[rustfmt::skip]
pub(super) const URBAN: [&str; 51] = [
    /*  660 */ "window shop", "browse market", "haggle quietly", "try on garment", "compare prices",
    /*  665 */ "count change", "sit at cafe", "people watch", "loiter in plaza", "loiter at corner",
    /*  670 */ "visit market", "visit fair", "attend auction", "post letter", "send parcel",
    /*  675 */ "mail invitation", "visit post office", "wait in queue", "visit bank", "deposit coin",
    /*  680 */ "withdraw coin", "visit courthouse", "pay tax at office", "submit petition", "obtain license",
    /*  685 */ "register birth", "visit clerk", "visit library quick", "borrow scroll", "return scroll",
    /*  690 */ "attend lecture", "attend recital", "visit gallery", "visit museum", "tip busker",
    /*  695 */ "buy treat", "buy flower", "buy fish", "buy bread loaf", "buy meat cut",
    /*  700 */ "buy cheese", "buy milk jug", "buy eggs", "ride carriage", "hail cart",
    /*  705 */ "visit inn", "drop by friend", "cross bridge", "climb steps", "greet neighbor",
    /*  710 */ "wait at dock",
];

#[rustfmt::skip]
pub(super) const ENTERTAINMENT: [&str; 51] = [
    /*  720 */ "play dice", "play cards", "play tafl", "play backgammon", "play jacks",
    /*  725 */ "play hopscotch", "race friends", "arm wrestle", "thumb wrestle", "stage skit",
    /*  730 */ "watch dance", "watch play", "watch juggler", "watch fire eater", "bet on race",
    /*  735 */ "bet on dice", "attend circus", "attend fight", "attend match", "cheer team",
    /*  740 */ "applaud performer", "attend festival show", "eat competitively", "drink competitively", "yell at dice",
    /*  745 */ "mime for kids", "tell ghost story", "trade jokes", "share riddle", "play charades",
    /*  750 */ "sing round", "drum circle", "clap circle", "line dance", "circle dance",
    /*  755 */ "burst in laughter", "pull prank", "stage chase", "moonlit picnic", "torchlit party",
    /*  760 */ "glow lantern walk", "roll barrel race", "kite fly", "hoop roll", "seesaw play",
    /*  765 */ "swing high", "carve pumpkin", "paint face", "wear mask", "masquerade",
    /*  770 */ "carouse",
];

#[rustfmt::skip]
pub(super) const MODERN_TECH: [&str; 50] = [
    /*  840 */ "check clock tower", "wind clock", "set clock", "check almanac", "consult calendar",
    /*  845 */ "use abacus", "operate press", "operate loom", "operate wheel", "spin yarn",
    /*  850 */ "weave basket", "weave mat", "thresh wheat modern", "operate pulley", "operate crane",
    /*  855 */ "operate telegraph", "operate telephone", "operate radio", "operate camera", "operate typewriter",
    /*  860 */ "drive cart", "drive carriage", "drive auto", "refuel vehicle", "clean vehicle",
    /*  865 */ "charge battery", "start engine", "load film", "develop film", "print photograph",
    /*  870 */ "listen radio news", "read newspaper", "send telegram", "place phone call", "snap photograph",
    /*  875 */ "watch show", "watch film", "attend screening", "operate projector", "film a scene",
    /*  880 */ "rewind reel", "splice film", "calibrate clock", "calibrate scale", "tune instrument",
    /*  885 */ "test circuit", "replace bulb", "replace fuse", "check meter", "solder wire",
];

#[rustfmt::skip]
pub(super) const TRANSPORT: [&str; 52] = [
    /*  960 */ "walk to market", "jog through street", "saunter promenade", "march in line", "carry yoke",
    /*  965 */ "push wheelbarrow", "pull handcart", "ride donkey", "ride horse", "ride camel",
    /*  970 */ "drive wagon", "mount horse", "dismount horse", "hitch horse", "unhitch horse",
    /*  975 */ "saddle horse", "groom horse", "paddle canoe", "row boat", "sail skiff",
    /*  980 */ "hoist sail", "trim sail", "furl sail", "drop anchor", "lower anchor",
    /*  985 */ "weigh anchor", "man oars", "board ship", "disembark ship", "climb rigging",
    /*  990 */ "hoist flag", "light lantern ship", "steer ship", "row ferry", "pole raft",
    /*  995 */ "portage boat", "carry litter", "ride palanquin", "signal galley", "signal ship",
    /* 1000 */ "climb aboard", "balance in punt", "navigate by star", "navigate by compass", "plot course",
    /* 1005 */ "chart river", "hail carriage", "hail river boat", "load pack animal", "unload pack animal",
    /* 1010 */ "carry pack", "tighten strap",
];

#[rustfmt::skip]
pub(super) const FITNESS: [&str; 51] = [
    /* 1020 */ "run sprint", "run long dist", "swim lap", "swim dive", "wrestle friend",
    /* 1025 */ "spar friend", "lift stones", "throw stones", "throw spear", "throw disc",
    /* 1030 */ "shoot arrow", "draw bow", "practice archery", "practice swordplay", "practice grapple",
    /* 1035 */ "practice dodging", "practice balance", "walk on log", "walk on rope", "hop on one leg",
    /* 1040 */ "leap over log", "climb tree", "climb cliff", "climb rope", "hang from branch",
    /* 1045 */ "chin up branch", "carry heavy", "stack logs", "stretch back", "stretch legs",
    /* 1050 */ "roll shoulders", "breathe deeply", "yoga pose", "tai chi form", "silat form",
    /* 1055 */ "qigong form", "shadow box", "drill kicks", "drill punches", "kick target",
    /* 1060 */ "punch target", "push against post", "lift log", "lift pail", "farmers walk",
    /* 1065 */ "box jump log", "hop in circle", "leap in air", "bounce on log", "play tag",
    /* 1070 */ "chase kids",
];

#[rustfmt::skip]
pub(super) const FOOD_DRINK: [&str; 50] = [
    /* 1140 */ "slow roast meat", "smoke fish", "smoke meat", "cure bacon", "salt fish",
    /* 1145 */ "pickle cucumber", "pickle egg", "ferment cabbage", "ferment kimchi", "ferment kvass",
    /* 1150 */ "brew cider", "brew mead", "brew wine home", "brew ale", "brew porter",
    /* 1155 */ "distill brandy", "distill whiskey", "blend spice", "grind pepper", "roast coffee beans",
    /* 1160 */ "steep tisane", "infuse oil", "whip cream", "churn butter", "clot cream",
    /* 1165 */ "press cheese", "mold cheese", "age cheese", "boil jam", "roast chestnuts",
    /* 1170 */ "candy fruit", "dry apricot", "bake pie", "bake tart", "bake pastry",
    /* 1175 */ "fry donut", "fry fritter", "knead pretzel", "braid challah", "shape baguette",
    /* 1180 */ "glaze pastry", "pour syrup", "spin sugar", "boil caramel", "pull taffy",
    /* 1185 */ "toast seed", "crush garlic", "mince herb", "julienne carrot", "deglaze pan",
];

#[rustfmt::skip]
pub(super) const CRAFTS_ADVANCED: [&str; 50] = [
    /* 1200 */ "knap obsidian", "flint blade", "temper iron", "quench steel", "weld steel",
    /* 1205 */ "forge chainmail", "forge helm", "forge blade", "forge axe", "forge polearm",
    /* 1210 */ "fletch arrow", "string bow", "carve arrow shaft", "set arrow tip", "set quiver",
    /* 1215 */ "build loom", "thread loom", "weave linen", "weave wool", "weave silk",
    /* 1220 */ "dye indigo", "dye madder", "dye woad", "mordant cloth", "print block pattern",
    /* 1225 */ "hand paint silk", "batik dye", "tie dye", "gild letter", "illuminate initial",
    /* 1230 */ "card wool", "spin wool", "spin flax", "retted flax", "brake flax",
    /* 1235 */ "bleach linen", "waulk cloth", "full cloth", "nap cloth", "stretch canvas",
    /* 1240 */ "prime canvas", "grind pigment", "mix oil paint", "mix tempera", "mix fresco",
    /* 1245 */ "whitewash wall", "lime wash", "plaster wall", "stipple finish", "marble paper",
];

#[rustfmt::skip]
pub(super) const MEDICINE_CARE: [&str; 50] = [
    /* 1320 */ "set bone", "splint limb", "sling arm", "bind wound", "cleanse cut",
    /* 1325 */ "cauterize wound", "stitch wound", "bandage head", "bandage torso", "apply poultice",
    /* 1330 */ "draw pus", "bleed patient", "apply leech", "apply cupping", "rub balm",
    /* 1335 */ "rub oil", "massage back", "massage feet", "massage shoulders", "steam breath",
    /* 1340 */ "honey throat", "ginger tea", "willow bark", "fever compress", "cold compress",
    /* 1345 */ "warm compress", "mustard plaster", "sage smoke", "incense bedside", "chamomile tea",
    /* 1350 */ "feverfew chew", "elderberry syrup", "garlic press", "echinacea tea", "calendula balm",
    /* 1355 */ "comfrey paste", "arnica rub", "clay pack", "mud wrap", "salt bath",
    /* 1360 */ "herbal bath", "aromatic steam", "guided breath", "calming chant", "rocking chair kid",
    /* 1365 */ "swaddle baby", "teach to walk", "feed invalid", "spoon broth", "wipe brow",
];

#[rustfmt::skip]
pub(super) const LEARNING: [&str; 49] = [
    /* 1380 */ "study at window", "study by candle", "study with partner", "study with tutor", "copy passage",
    /* 1385 */ "memorize verse", "recite passage", "write summary", "draft outline", "consult oracle",
    /* 1390 */ "consult almanac", "consult elder", "consult master", "query scribe", "cross examine text",
    /* 1395 */ "annotate margin", "index text", "bind notes", "catalog index", "observe planet",
    /* 1400 */ "observe eclipse", "track constellation", "log seasons", "log weather", "log tides",
    /* 1405 */ "chart river", "chart coast", "chart road", "draft map", "sketch creature",
    /* 1410 */ "sketch plant", "sketch terrain", "measure shadow", "measure angle", "measure volume",
    /* 1415 */ "calibrate scale", "test solution", "test alloy", "assay metal", "ferment test",
    /* 1420 */ "temper test", "forge test", "breeding test", "grafting test", "germination test",
    /* 1425 */ "irrigation test", "crop trial", "herd trial", "mortality log",
];

#[rustfmt::skip]
pub(super) const SPIRITUAL_PRACTICE: [&str; 49] = [
    /* 1500 */ "pray at dawn", "pray at dusk", "pray at midnight", "chant mantra", "recite sutra",
    /* 1505 */ "meditate walking", "meditate sitting", "meditate lying", "meditate eyes open", "fast dawn to dusk",
    /* 1510 */ "fast three days", "fast silent", "vow silence", "vow simplicity", "pilgrim walk",
    /* 1515 */ "circumambulate shrine", "offer incense", "offer flowers", "offer grain", "offer water",
    /* 1520 */ "libation to ancestor", "light votive candle", "light oil lamp", "light hearth lamp", "ring bell",
    /* 1525 */ "strike gong", "sound horn", "blow conch", "beat drum", "shamanic dance",
    /* 1530 */ "trance dance", "fire walk", "leaf reading", "bone reading", "dream interpret",
    /* 1535 */ "divination throw", "read omens", "augur birds", "read clouds", "bless house",
    /* 1540 */ "bless field", "bless traveler", "bless child", "bless meal", "bless seed",
    /* 1545 */ "exorcise spirit", "ask dream guidance", "call ancestor", "seek vision",
];

#[rustfmt::skip]
pub(super) const COURT_POLITICS: [&str; 49] = [
    /* 1560 */ "draft decree", "sign decree", "witness oath", "swear fealty", "receive petition",
    /* 1565 */ "give audience", "grant pardon", "impose fine", "sentence to labor", "appoint marshal",
    /* 1570 */ "appoint chamberlain", "appoint steward", "appoint envoy", "appoint ambassador", "send messenger",
    /* 1575 */ "receive messenger", "deliver dispatch", "sealed letter", "address council", "convene council",
    /* 1580 */ "adjourn council", "whisper at court", "intrigue at court", "eavesdrop", "spread rumor",
    /* 1585 */ "counter rumor", "leak secret", "reveal plot", "conceal plot", "hatch plot",
    /* 1590 */ "bribe guard", "bribe official", "accept bribe", "refuse bribe", "audit books",
    /* 1595 */ "inspect treasury", "inspect armory", "inspect granary", "inspect garrison", "parade troops",
    /* 1600 */ "review militia", "award medal", "award title", "strip title", "exile offender",
    /* 1605 */ "pardon offender", "summon witness", "depose witness", "host envoy",
];

#[rustfmt::skip]
pub(super) const CHILDCARE: [&str; 49] = [
    /* 1620 */ "rock cradle", "rock baby", "pat baby back", "burp baby", "change diaper",
    /* 1625 */ "swaddle for sleep", "wash baby", "bathe baby", "oil baby skin", "powder baby",
    /* 1630 */ "trim baby hair", "file baby nails", "brush baby teeth", "feed baby porridge", "feed baby mash",
    /* 1635 */ "spoon feed baby", "teach baby sign", "teach baby word", "read picture book", "sing naming song",
    /* 1640 */ "carry toddler", "chase toddler", "catch toddler", "kiss scraped knee", "comfort crying child",
    /* 1645 */ "distract grumpy kid", "tell silly joke", "pretend dragon", "play peekaboo", "play pat a cake",
    /* 1650 */ "pretend horse", "pretend market", "lift kid to window", "show kid birds", "show kid stars",
    /* 1655 */ "feed kid treat", "pack kid lunch", "teach kid chore", "teach kid count", "teach kid letters",
    /* 1660 */ "pick kid up from play", "hand off kid to grand", "braid daughter hair", "tie son belt", "teach kid wash",
    /* 1665 */ "teach kid dress", "show kid garden", "teach kid garden", "walk kid home",
];

#[rustfmt::skip]
pub(super) const CRIME_LAW: [&str; 51] = [
    /* 1740 */ "steal purse", "pick pocket", "cut purse", "run with loot", "stash loot",
    /* 1745 */ "bury loot", "fence goods", "sell stolen", "smuggle goods", "break lock",
    /* 1750 */ "pick lock", "silent step", "climb window", "distract guard", "tail suspect",
    /* 1755 */ "ambush target", "blackmail", "extort", "intimidate", "threaten",
    /* 1760 */ "witness report", "file complaint", "pursue thief", "raise hue", "raise alarm",
    /* 1765 */ "subdue criminal", "arrest suspect", "detain suspect", "interrogate", "testify",
    /* 1770 */ "swear in witness", "investigate scene", "collect evidence", "draft indictment", "present case",
    /* 1775 */ "argue defense", "argue prosecution", "deliberate verdict", "pronounce verdict", "commute sentence",
    /* 1780 */ "appeal verdict", "pardon petition", "serve warrant", "evict squatter", "recover debt",
    /* 1785 */ "seize property", "notarize deed", "copy deed", "witness signature", "seal document",
    /* 1790 */ "register oath",
];

#[rustfmt::skip]
pub(super) const SEAFARING: [&str; 50] = [
    /* 1800 */ "splice rope", "coil rope", "tie bowline", "tie clove hitch", "tie reef knot",
    /* 1805 */ "pump bilge", "swab deck", "holystone deck", "careen hull", "caulk seams",
    /* 1810 */ "tar rope", "tar seam", "pitch hull", "rivet plate", "reef topsail",
    /* 1815 */ "haul yard", "brace yard", "handle tiller", "bear away", "come about",
    /* 1820 */ "tack into wind", "run before wind", "sound depth", "heave lead", "heave to",
    /* 1825 */ "cast lead", "read chart", "take bearing", "fix position", "record log",
    /* 1830 */ "hoist signal flag", "fly pennant", "strike colors", "load cannon", "swab cannon",
    /* 1835 */ "prime cannon", "aim cannon", "fire cannon", "clean cannon", "stow powder",
    /* 1840 */ "inspect rigging", "mend sail", "patch sail", "furl jib", "hoist jib",
    /* 1845 */ "flake anchor", "catfish anchor", "weigh kedge", "ride swell", "ride chop",
];

#[rustfmt::skip]
pub(super) const INDUSTRY: [&str; 50] = [
    /* 2040 */ "operate kiln", "operate blast furnace", "operate bessemer", "operate open hearth", "cast pig iron",
    /* 2045 */ "pour ingot", "pour billet", "roll steel", "draw wire", "stamp metal",
    /* 2050 */ "punch metal", "lathe turn", "mill workpiece", "drill workpiece", "grind workpiece",
    /* 2055 */ "polish workpiece", "bluish steel", "anneal steel", "temper blade indust", "hot forge",
    /* 2060 */ "cold forge", "hammer weld", "arc weld", "gas weld", "solder joint",
    /* 2065 */ "braze joint", "rivet two plates", "tinker clockwork", "wind clock spring", "assemble watch",
    /* 2070 */ "service engine", "repair pump", "replace belt", "replace chain", "align shaft",
    /* 2075 */ "balance wheel", "sharpen blade industrial", "machine setup", "calibrate press", "feed rolls",
    /* 2080 */ "monitor temp", "monitor pressure", "record gauge", "log yield", "log defect",
    /* 2085 */ "inspect finish", "reject part", "rework part", "scrap part", "box finished",
];

#[rustfmt::skip]
pub(super) const TECH_USE: [&str; 50] = [
    /* 2100 */ "boot terminal", "type command", "run program", "save file", "print document",
    /* 2105 */ "scan document", "send email", "read email", "reply email", "forward email",
    /* 2110 */ "upload photo", "download file", "copy file", "move file", "delete file",
    /* 2115 */ "rename file", "compress archive", "extract archive", "sync device", "pair device",
    /* 2120 */ "call via voip", "video call", "screen share", "present slides", "open browser",
    /* 2125 */ "search web", "bookmark link", "refresh feed", "scroll timeline", "post status",
    /* 2130 */ "comment post", "like post", "share post", "stream video", "pause video",
    /* 2135 */ "buffer video", "subscribe channel", "ride share", "order delivery", "scan qr",
    /* 2140 */ "pay contactless", "transfer funds", "online bank", "login account", "log out",
    /* 2145 */ "reset password", "update software", "install app", "uninstall app", "set alarm",
];

#[rustfmt::skip]
pub(super) const SELF_IMPROVEMENT: [&str; 50] = [
    /* 2280 */ "write resolution", "set yearly goal", "review yearly goal", "track habit daily", "review habit weekly",
    /* 2285 */ "start morning routine", "end evening routine", "reflect on day", "reflect on week", "reflect on year",
    /* 2290 */ "list blessings", "list lessons", "list failures", "forgive self", "thank mentor",
    /* 2295 */ "practice skill daily", "drill basics", "review fundamentals", "study master", "practice under master",
    /* 2300 */ "ask for feedback", "accept critique", "apply critique", "iterate improvement", "document progress",
    /* 2305 */ "measure baseline", "measure progress", "benchmark against master", "compare to self", "compare to peer",
    /* 2310 */ "read biography", "read autobiography", "model role model", "emulate master", "shadow practitioner",
    /* 2315 */ "apprentice to skill", "journal skill attempt", "note breakthrough", "celebrate small win", "acknowledge setback",
    /* 2320 */ "pick self up", "reset after failure", "forgive failure", "analyze mistake", "plan next attempt",
    /* 2325 */ "rest to recover", "sleep to consolidate", "breathe to center", "stretch to loosen", "warm up to practice",
];

#[rustfmt::skip]
pub(super) const EMOTION_DEEP: [&str; 50] = [
    /* 2340 */ "weep in private", "weep with friend", "weep of joy", "weep of grief", "weep of relief",
    /* 2345 */ "laugh belly", "laugh quietly", "laugh til tears", "giggle uncontrolled", "snicker secretly",
    /* 2350 */ "smile warmly", "grin widely", "smirk quietly", "beam with pride", "glow with love",
    /* 2355 */ "sigh softly", "sigh heavily", "sigh relief", "sigh resignation", "sob shoulders",
    /* 2360 */ "scream into pillow", "scream at sky", "scream at storm", "gasp in awe", "gasp in fear",
    /* 2365 */ "blink back tears", "wipe tears away", "choke back sob", "hold breath calm", "tremble with rage",
    /* 2370 */ "shake with cold", "shiver with anticipation", "flush with embarrassment", "blush at compliment", "freeze in terror",
    /* 2375 */ "thaw in warmth", "melt in relief", "soften at kindness", "harden in resolve", "steel for battle",
    /* 2380 */ "brace for impact", "center in storm", "ground in present", "anchor to breath", "rest in silence",
    /* 2385 */ "bask in sun", "lounge by river", "roll in grass", "dance in rain", "spin in circle",
];

#[rustfmt::skip]
pub(super) const COSMIC_ARTS: [&str; 50] = [
    /* 2400 */ "chart star", "paint nebula", "sketch galaxy", "compose celestial hymn", "write cosmic verse",
    /* 2405 */ "arrange celestial dance", "perform lunar rite", "perform solar rite", "perform eclipse rite", "perform solstice rite",
    /* 2410 */ "perform equinox rite", "enact zodiac play", "stage orbital ballet", "stage cosmic chorus", "stage supernova pageant",
    /* 2415 */ "craft starshell charm", "forge meteorite blade", "carve aerolite mask", "weave aurora silk", "dye with starlight",
    /* 2420 */ "hang chime orbital", "pluck string universal", "blow conch solar", "drum pulsar", "pluck lyre of winds",
    /* 2425 */ "read quasar", "paint comet trail", "catalog constellation", "name new star", "name new world",
    /* 2430 */ "bless starborn", "bless planetborn", "rite of first orbit", "rite of first lift", "rite of first walk",
    /* 2435 */ "archive stellar song", "archive celestial chant", "archive lunar lament", "archive solar litany", "archive eclipse dirge",
    /* 2440 */ "scribe zodiac book", "bind stellar codex", "illuminate celestial letter", "map nebular dance", "map pulsar clock",
    /* 2445 */ "sing to void", "hum to dark", "gaze into vacuum", "touch event horizon", "listen to singularity",
];

#[rustfmt::skip]
pub(super) const SHADOW_ARTS: [&str; 50] = [
    /* 2460 */ "walk unseen", "step through shadow", "whisper to dark", "fold into fog", "cloak in mist",
    /* 2465 */ "bind silence", "weave quiet", "hush a room", "dampen a door", "silence a footfall",
    /* 2470 */ "read lips at distance", "read aura", "read intent", "read truth", "read lie",
    /* 2475 */ "unmask deception", "unmask pretender", "unmask imposter", "sense watcher", "sense listener",
    /* 2480 */ "ward against ear", "ward against eye", "ward against step", "ward against word", "ward against thought",
    /* 2485 */ "hide a thought", "hide a feeling", "hide a secret", "hide a wound", "hide a treasure",
    /* 2490 */ "conceal in seam", "conceal in lining", "conceal in hem", "conceal in sole", "conceal in collar",
    /* 2495 */ "bury under floor", "bury in wall", "bury in garden", "bury under stone", "bury under root",
    /* 2500 */ "encode in song", "encode in dance", "encode in recipe", "encode in pattern", "encode in path",
    /* 2505 */ "signal with eye", "signal with finger", "signal with breath", "signal with pause", "signal with glance",
];

#[rustfmt::skip]
pub(super) const RITUAL_ADVANCED: [&str; 49] = [
    /* 2520 */ "prepare temple altar", "light temple incense", "ring temple bell", "intone temple chant", "process with relic",
    /* 2525 */ "process with icon", "process with banner", "process with canopy", "process with torch", "anoint initiate",
    /* 2530 */ "baptize initiate", "veil initiate", "name initiate", "gift initiate", "vow initiation",
    /* 2535 */ "vow renunciation", "vow consecration", "vow dedication", "vow seclusion", "walk seven steps",
    /* 2540 */ "walk three circles", "bow three times", "kneel seven times", "prostrate full", "intone seven names",
    /* 2545 */ "intone three names", "intone secret name", "intone old name", "intone new name", "pour first oil",
    /* 2550 */ "pour first wine", "pour first water", "pour first milk", "pour first honey", "scatter first grain",
    /* 2555 */ "scatter first petal", "scatter first ash", "scatter first seed", "scatter first dust", "cast first die",
    /* 2560 */ "cast first lot", "cast first runes", "cast first stones", "cast first bones", "inscribe first rune",
    /* 2565 */ "inscribe first glyph", "inscribe first seal", "inscribe first sigil", "inscribe first mark",
];

#[rustfmt::skip]
pub(super) const ARCHITECTURE_DESIGN: [&str; 50] = [
    /* 2580 */ "sketch plan", "draft blueprint arch", "elevate drawing", "section drawing", "detail drawing",
    /* 2585 */ "model in clay", "model in wax", "model in paper", "model in wood", "model in stone",
    /* 2590 */ "survey site", "sound foundation", "drive stake", "stretch line", "lay cornerstone",
    /* 2595 */ "level floor", "plumb wall", "true corner", "align arch", "ring dome",
    /* 2600 */ "vault ceiling", "key arch", "wedge keystone", "bond brick", "lay course",
    /* 2605 */ "rake joint", "point mortar", "grout joint", "dress stone", "polish stone",
    /* 2610 */ "carve ornament", "fillet molding", "flute column", "scroll capital", "weave grille",
    /* 2615 */ "pierce screen", "lattice window", "glaze mullion", "frame door", "hang door",
    /* 2620 */ "fit lintel", "sill window", "strike door", "panel wall", "wainscot room",
    /* 2625 */ "ceil with beams", "beam with oak", "truss roof", "shingle roof", "slate roof",
];

#[rustfmt::skip]
pub(super) const LEADERSHIP: [&str; 50] = [
    /* 2640 */ "rally lineage", "rally kin", "rally camp", "announce assembly", "call council",
    /* 2645 */ "call militia", "call levy", "summon elders", "summon chieftains", "assemble warriors",
    /* 2650 */ "parade lineage", "parade strength", "parade banner", "crown chief", "crown elder",
    /* 2655 */ "install steward", "install marshal", "install priest", "install judge", "install scribe",
    /* 2660 */ "swear in chieftain", "swear in envoy", "swear in warrior", "decree law", "decree peace",
    /* 2665 */ "decree war", "decree truce", "decree tribute", "decree alliance", "decree pardon",
    /* 2670 */ "draft treaty", "draft pact", "draft compact", "draft charter", "draft constitution",
    /* 2675 */ "promote warrior", "demote warrior", "knight warrior", "dub knight", "commend service",
    /* 2680 */ "award estate", "grant fief", "grant title", "grant right", "strip right",
    /* 2685 */ "honor at feast", "toast in hall", "feast envoys", "offer sanctuary", "grant safe passage",
];

#[rustfmt::skip]
pub(super) const THEOLOGY: [&str; 50] = [
    /* 2760 */ "meditate on creation", "meditate on void", "meditate on unity", "meditate on duality", "meditate on trinity",
    /* 2765 */ "contemplate first cause", "contemplate final end", "contemplate eternal return", "contemplate judgment", "contemplate mercy",
    /* 2770 */ "pray for lineage", "pray for enemy", "pray for traveler", "pray for dying", "pray for unborn",
    /* 2775 */ "pray for harvest", "pray for rain", "pray for sun", "pray for safety", "pray for peace",
    /* 2780 */ "confess sin", "confess to priest", "confess to kin", "confess to elder", "confess silent",
    /* 2785 */ "do penance", "do pilgrimage", "do almsgiving", "do vigil", "do fast",
    /* 2790 */ "bless first grain", "bless first loaf", "bless first wine", "bless first brick", "bless first blade",
    /* 2795 */ "consecrate altar", "consecrate temple", "consecrate idol", "consecrate relic", "consecrate water",
    /* 2800 */ "invoke protector", "invoke giver", "invoke judge", "invoke witness", "invoke ancestor",
    /* 2805 */ "recite sacred name", "recite creed", "recite litany", "recite psalm", "recite canticle",
];

#[rustfmt::skip]
pub(super) const COMMUNITY: [&str; 50] = [
    /* 2880 */ "host blockwatch", "host safety meeting", "host neighbor potluck", "host streetfair", "host block party",
    /* 2885 */ "organize clean up", "organize garden day", "organize volunteer", "organize food drive", "organize clothing drive",
    /* 2890 */ "start neighborhood band", "start neighborhood choir", "start neighborhood chess", "start neighborhood garden", "start neighborhood book",
    /* 2895 */ "recruit volunteer", "recruit helpers", "recruit friend", "invite to circle", "invite to meal",
    /* 2900 */ "bake for neighbor", "cook for widow", "cook for sick", "mow for elder", "shovel for elder",
    /* 2905 */ "fix for neighbor", "fix porch for kin", "paint porch for kin", "clear walk for kin", "clear drive for kin",
    /* 2910 */ "drive kin to doctor", "drive kin to market", "drive kin to temple", "drive kin to meeting", "drive kin to train",
    /* 2915 */ "walk kin pet", "sit kin kid", "babysit neighbor kid", "tutor neighbor kid", "read to neighbor kid",
    /* 2920 */ "gift to newcomer", "welcome newcomer", "introduce newcomer", "help unload newcomer", "host newcomer dinner",
    /* 2925 */ "greet passerby", "smile at stranger", "lend a hand", "offer ride", "offer seat",
];

#[rustfmt::skip]
pub(super) const HOME_DECOR: [&str; 50] = [
    /* 2940 */ "arrange furniture", "move chair", "stack pillow", "drape throw", "plump cushion",
    /* 2945 */ "light taper", "light oil lamp evening", "light brazier", "light hearth evening", "light hanging lantern",
    /* 2950 */ "hang painting", "hang tapestry", "frame portrait", "hang charm", "hang mirror",
    /* 2955 */ "set centerpiece", "set table runner", "set napkin ring", "set candle holder", "set candleabra",
    /* 2960 */ "freshen lavender", "freshen pine", "freshen cedar", "freshen rose", "freshen mint",
    /* 2965 */ "sweep threshold", "sweep under table", "sweep under bed", "sweep under loom", "sweep under chest",
    /* 2970 */ "wax floor", "wax table", "wax chest", "wax threshold", "wax railing",
    /* 2975 */ "oil door hinge", "oil chest hinge", "oil box hinge", "oil shutter hinge", "oil clock works",
    /* 2980 */ "air blankets", "air mattress", "air clothes", "air curtains", "air cushions",
    /* 2985 */ "beat carpet", "beat blanket", "beat rug2", "wash curtain", "wash quilt",
];

#[rustfmt::skip]
pub(super) const SCHOLARLY: [&str; 50] = [
    /* 3000 */ "transcribe passage", "gloss text", "annotate text", "translate passage", "interpret passage",
    /* 3005 */ "index codex", "catalog codex", "shelve codex", "bind pamphlet", "bind volume",
    /* 3010 */ "emboss cover", "gild cover", "tool leather cover", "stamp spine", "letter spine",
    /* 3015 */ "rule margins", "rule columns", "prick page", "pounce page", "foliate page",
    /* 3020 */ "fold quire", "stitch quire", "kettle stitch", "chainmail stitch", "headband stitch",
    /* 3025 */ "guard bookblock", "back bookblock", "cover bookblock", "case bookblock", "label bookblock",
    /* 3030 */ "paste endpaper", "marble endpaper", "sew bookmark", "attach ribbon", "attach clasp",
    /* 3035 */ "punch signature", "punch text block", "trim edges", "polish edges", "gild edges",
    /* 3040 */ "spray edges", "sprinkle edges", "stain edges", "gauffer edges", "color edges",
    /* 3045 */ "proof pull", "press pull", "lock form", "unlock form", "spread ink",
];

#[rustfmt::skip]
pub(super) const MYTHMAKING: [&str; 50] = [
    /* 3120 */ "name a hero", "name a villain", "name a god", "name a demon", "name a titan",
    /* 3125 */ "recount creation", "recount first war", "recount first flood", "recount first fire", "recount first word",
    /* 3130 */ "shape an epic", "shape a saga", "shape a chronicle", "shape a lay", "shape a cycle",
    /* 3135 */ "invent ancestor", "invent founder", "invent protector", "invent trickster", "invent oracle",
    /* 3140 */ "invent judge", "invent sage", "invent thief", "invent lover", "invent warrior",
    /* 3145 */ "cast destiny", "cast doom", "cast blessing", "cast omen", "cast prophecy",
    /* 3150 */ "inscribe destiny", "inscribe doom", "inscribe blessing", "inscribe omen", "inscribe prophecy",
    /* 3155 */ "pass down legend", "pass down myth", "pass down song of origin", "pass down tale of origin", "pass down riddle of origin",
    /* 3160 */ "retell legend", "retell myth", "retell tale", "retell song", "retell riddle",
    /* 3165 */ "embellish story", "embellish song", "embellish tale", "embellish legend", "embellish myth",
];

#[rustfmt::skip]
pub(super) const LOGISTICS: [&str; 50] = [
    /* 3180 */ "plan supply chain", "plan caravan route", "plan ship route", "plan train route", "plan air route",
    /* 3185 */ "forecast demand", "forecast supply", "forecast weather route", "forecast traffic", "forecast volume",
    /* 3190 */ "schedule shipment", "schedule pickup", "schedule delivery", "schedule loading", "schedule unloading",
    /* 3195 */ "reroute caravan", "reroute ship", "reroute train", "reroute air", "reroute cart",
    /* 3200 */ "reroute delivery", "delay shipment", "expedite shipment", "defer shipment", "cancel shipment",
    /* 3205 */ "consolidate load", "split load", "tracked load", "untrack load", "mark fragile",
    /* 3210 */ "mark perishable", "mark hazardous", "mark high value", "mark secure", "mark express",
    /* 3215 */ "log arrival", "log departure", "log transfer", "log inspection", "log clearance",
    /* 3220 */ "cross border", "cross checkpoint", "clear customs", "clear duty", "pay toll",
    /* 3225 */ "pay dues", "pay fee", "pay levy", "pay excise", "pay octroi",
];

#[rustfmt::skip]
pub(super) const ORAL_HISTORY: [&str; 50] = [
    /* 3240 */ "recite genealogy", "recite lineage", "recite succession", "recite pedigree", "recite kinship",
    /* 3245 */ "recite birth dates", "recite death dates", "recite marriage dates", "recite battle dates", "recite treaty dates",
    /* 3250 */ "recall chieftain", "recall priest", "recall artisan", "recall warrior", "recall elder",
    /* 3255 */ "recall first arrival", "recall great migration", "recall long winter", "recall great drought", "recall great flood",
    /* 3260 */ "recall first fire of kin", "recall first house of kin", "recall first field of kin", "recall first herd of kin", "recall first smith of kin",
    /* 3265 */ "honor ancestor", "honor first ancestor", "honor great ancestor", "honor distant ancestor", "honor unknown ancestor",
    /* 3270 */ "visit ancestral field", "visit ancestral house", "visit ancestral well", "visit ancestral grave", "visit ancestral tree",
    /* 3275 */ "carry ancestor token", "carry ancestor locket", "carry ancestor charm", "carry ancestor ring", "carry ancestor blade",
    /* 3280 */ "pass down name", "pass down birthright", "pass down signet", "pass down blade heir", "pass down field heir",
    /* 3285 */ "intone lineage song", "intone lineage lament", "intone lineage hymn", "intone lineage litany", "intone lineage canticle",
];

#[rustfmt::skip]
pub(super) const INFRASTRUCTURE_WORK: [&str; 50] = [
    /* 3300 */ "grade road", "pave road", "repair pothole", "patch road", "sand road",
    /* 3305 */ "ditch road", "culvert road", "bank road", "crown road", "stripe road",
    /* 3310 */ "bridge inspect", "bridge paint", "bridge repair", "bridge reinforce", "bridge reopen",
    /* 3315 */ "tunnel dig", "tunnel shore", "tunnel brace", "tunnel light", "tunnel drain",
    /* 3320 */ "cable lay", "cable repair", "cable splice", "cable bury", "cable tag",
    /* 3325 */ "pipe lay", "pipe solder", "pipe thread", "pipe clean", "pipe flush",
    /* 3330 */ "rail lay", "rail align", "rail spike", "rail grade", "rail ballast",
    /* 3335 */ "switch set", "switch lock", "switch test", "switch oil", "switch inspect",
    /* 3340 */ "station paint", "station sweep", "station post schedule", "station open", "station close",
    /* 3345 */ "signal check", "signal align", "signal test", "signal paint", "signal replace",
];

#[rustfmt::skip]
pub(super) const TEACHING_ADVANCED: [&str; 50] = [
    /* 3360 */ "lecture class", "lead seminar", "lead workshop", "coach one on one", "tutor struggling student",
    /* 3365 */ "drill basics class", "drill skill repeat", "assign homework", "grade paper", "grade quiz",
    /* 3370 */ "give test", "give oral exam", "give practical", "proctor exam", "supervise lab",
    /* 3375 */ "demo experiment", "demo technique", "demo procedure", "model thinking", "model solving",
    /* 3380 */ "facilitate discussion", "facilitate debate", "facilitate circle", "facilitate critique", "facilitate review",
    /* 3385 */ "plan lesson", "plan unit", "plan term", "plan year", "plan curriculum",
    /* 3390 */ "scout student strength", "scout student weakness", "scout student interest", "scout student pace", "scout student style",
    /* 3395 */ "meet with parent", "meet with apprentice parent", "meet with kin", "meet with ward", "meet with guardian",
    /* 3400 */ "write recommendation", "write evaluation", "write progress report", "write diploma", "award certificate",
    /* 3405 */ "publish class journal", "publish class paper", "publish class anthology", "publish class book", "publish class play",
];

#[rustfmt::skip]
pub(super) const DEEP_CRAFT: [&str; 46] = [
    /* 3480 */ "carve lithograph", "etch intaglio", "engrave woodblock", "dry etch", "wet etch",
    /* 3485 */ "acid etch", "electrochemical etch", "laser etch", "sandblast etch", "chemical etch",
    /* 3490 */ "set type", "for print", "sort type", "ink type", "roller ink",
    /* 3495 */ "wipe plate", "pull proof", "register color", "overprint", "color overlay",
    /* 3500 */ "align screen", "squeegee pull", "stretch screen", "prep screen", "coat screen",
    /* 3505 */ "expose screen", "wash screen", "reclaim screen", "tape edges", "block pinholes",
    /* 3510 */ "degrease screen", "mix emulsion", "mix solvent", "mix thinner", "mix retarder",
    /* 3515 */ "mix extender", "match paint", "match dye", "match glaze", "match fabric",
    /* 3520 */ "match thread", "cure print", "cure ceramic", "cure lacquer", "cure enamel",
    /* 3525 */ "cure resin",
];

#[rustfmt::skip]
pub(super) const GARDENING: [&str; 50] = [
    /* 3540 */ "plant perennial", "plant annual", "plant biennial", "plant bulb", "plant corm",
    /* 3545 */ "plant tuber", "plant rhizome", "plant seedling", "plant cutting", "plant layered",
    /* 3550 */ "divide root", "divide crown", "divide offset", "divide clump", "divide runner",
    /* 3555 */ "thin seedling", "pinch seedling", "pinch growth tip", "stake plant", "tie plant",
    /* 3560 */ "trellis climber", "arbor grape", "arbor rose", "arbor jasmine", "arbor wisteria",
    /* 3565 */ "topiary box", "topiary yew", "topiary holly", "topiary privet", "topiary lavender",
    /* 3570 */ "espalier fig", "espalier cherry", "espalier apricot", "espalier lemon", "espalier orange",
    /* 3575 */ "cordon grape", "cordon apple", "cordon pear", "cordon currant", "cordon gooseberry",
    /* 3580 */ "pinch tomato", "pinch basil", "pinch mint", "pinch oregano", "pinch sage",
    /* 3585 */ "mulch woodchip", "mulch compost", "mulch pebble", "mulch pinestraw", "mulch cocoa",
];

#[rustfmt::skip]
pub(super) const FESTIVAL_PREP: [&str; 50] = [
    /* 3600 */ "weave crown for fest", "carve torch for fest", "bake for fest", "cook for fest", "brew for fest",
    /* 3605 */ "hang lanterns", "hang banners", "hang flags", "hang ribbons", "hang garlands",
    /* 3610 */ "build bonfire pile", "gather kindling fest", "stack logs fest", "light bonfire", "feed bonfire",
    /* 3615 */ "set long table", "set market stalls", "set dance floor", "set judges table", "set announcers stand",
    /* 3620 */ "paint face for fest", "dress for fest", "don costume", "don mask", "don robe",
    /* 3625 */ "practice dance for fest", "practice song for fest", "practice speech for fest", "practice play for fest", "practice skit for fest",
    /* 3630 */ "rehearse band", "rehearse chorus", "rehearse drummers", "rehearse singers", "rehearse actors",
    /* 3635 */ "gather props", "gather costumes", "gather instruments", "gather prizes", "gather offerings",
    /* 3640 */ "recite blessings for fest", "recite prayers for fest", "invoke ancestors for fest", "invoke gods for fest", "invoke spirits for fest",
    /* 3645 */ "drum call to fest", "horn call to fest", "bell call to fest", "gong call to fest", "conch call to fest",
];

#[rustfmt::skip]
pub(super) const MARTIAL: [&str; 50] = [
    /* 3660 */ "drill with spear", "drill with axe", "drill with sword", "drill with mace", "drill with flail",
    /* 3665 */ "drill with polearm", "drill with dagger", "drill with buckler", "drill with shield", "drill with pike",
    /* 3670 */ "drill archer", "drill bow", "drill crossbow", "drill javelin", "drill sling",
    /* 3675 */ "drill horseman", "drill charge", "drill caracole", "drill caracole b", "drill caracole c",
    /* 3680 */ "drill phalanx", "drill testudo", "drill shield wall", "drill skirmish", "drill feigned retreat",
    /* 3685 */ "drill ambush", "drill flanking", "drill pincer", "drill envelopment", "drill breakthrough",
    /* 3690 */ "drill holding", "drill screening", "drill pursuit", "drill rearguard", "drill vanguard",
    /* 3695 */ "drill signal", "drill signal horn", "drill signal drum", "drill signal flag", "drill signal smoke",
    /* 3700 */ "drill camp", "drill pickets", "drill sentries", "drill outposts", "drill patrols",
    /* 3705 */ "drill logistics", "drill baggage", "drill quartermaster", "drill munitions", "drill field kitchen",
];

#[rustfmt::skip]
pub(super) const MASONRY_WORK: [&str; 50] = [
    /* 3720 */ "quarry stone", "split block", "dress block", "square block", "plumb block",
    /* 3725 */ "haul stone", "load stone", "lift stone", "winch stone", "derrick stone",
    /* 3730 */ "set foundation stone", "set corner stone", "set capstone", "set keystone", "set threshold stone",
    /* 3735 */ "bond english", "bond flemish", "bond stretcher", "bond header", "bond rat trap",
    /* 3740 */ "mortar lime", "mortar clay", "mortar gypsum", "mortar pozzolana", "mortar cement",
    /* 3745 */ "point joint", "repoint joint", "tuck joint", "flush joint", "weather joint",
    /* 3750 */ "trowel set", "trowel apply", "trowel strike", "trowel finish", "trowel clean",
    /* 3755 */ "level course", "plumb course", "align course", "true course", "string course",
    /* 3760 */ "arch lay", "key arch", "unkey arch", "shore arch", "decentre arch",
    /* 3765 */ "vault lay", "vault keystone", "shore vault", "decentre vault", "polish keystone",
];

#[rustfmt::skip]
pub(super) const WOODWORK: [&str; 50] = [
    /* 3780 */ "rip plank", "crosscut plank", "mitre corner", "half lap", "dovetail joint",
    /* 3785 */ "through dovetail", "half blind dovetail", "secret dovetail", "housing joint", "dado joint",
    /* 3790 */ "rabbet joint", "shoulder joint", "stub tenon", "through tenon", "haunched tenon",
    /* 3795 */ "bridle joint", "scarf joint", "stop scarf", "finger joint", "box joint",
    /* 3800 */ "bevel edge", "chamfer edge", "ogee edge", "bullnose edge", "cove edge",
    /* 3805 */ "plough groove", "rebate edge", "fillet edge", "round edge", "bead edge",
    /* 3810 */ "glue with hide glue", "glue with fish glue", "glue with resin", "glue with pitch", "glue with tallow",
    /* 3815 */ "press panel", "clamp panel", "screw panel", "nail panel", "peg panel",
    /* 3820 */ "stain oak", "stain walnut", "stain cherry", "stain mahogany", "stain pine",
    /* 3825 */ "shellac finish", "lacquer finish", "oil finish", "wax finish", "varnish finish",
];

#[rustfmt::skip]
pub(super) const METALWORK: [&str; 50] = [
    /* 3840 */ "draw wire", "roll sheet", "stamp blank", "punch disc", "cut strap",
    /* 3845 */ "hammer planish", "hammer raise", "hammer sink", "hammer chase", "hammer repousse",
    /* 3850 */ "scrape seam", "file seam", "burnish seam", "buff seam", "polish seam",
    /* 3855 */ "rivet cold", "rivet hot", "rivet pop", "rivet blind", "rivet button",
    /* 3860 */ "solder silver", "solder gold", "solder tin", "solder lead", "solder brass",
    /* 3865 */ "braze silver", "braze copper", "braze steel", "braze iron", "braze alloy",
    /* 3870 */ "inlay silver", "inlay gold", "inlay niello", "inlay mother of pearl", "inlay amber",
    /* 3875 */ "engrave line", "engrave dot", "engrave scribe", "engrave cross hatch", "engrave florid",
    /* 3880 */ "patina acid", "patina heat", "patina smoke", "patina burial", "patina brine",
    /* 3885 */ "electroplate silver", "electroplate gold", "electroplate nickel", "electroplate chrome", "electroplate copper",
];

#[rustfmt::skip]
pub(super) const GLASSWORK: [&str; 50] = [
    /* 3900 */ "charge pot", "ladle glass", "gather glass", "blow pipe", "blow bubble",
    /* 3905 */ "marver glass", "jacks form", "punty attach", "detach pipe", "anneal glass",
    /* 3910 */ "cane pull", "twist cane", "cut cane", "lay murrini", "fuse murrini",
    /* 3915 */ "flatten disc", "slump slag", "press pattern", "mold blow", "paste mold",
    /* 3920 */ "optic mold", "spot mold", "rib mold", "cut blank", "polish blank",
    /* 3925 */ "etch blank", "acid dip", "frost blank", "flash color", "reduce color",
    /* 3930 */ "silver back", "gild back", "paint reverse", "paint front", "fuse paint",
    /* 3935 */ "bevel blank", "wheel engrave", "diamond engrave", "stipple engrave", "drill glass",
    /* 3940 */ "copper wrap", "solder camp", "leadlight came", "soldered seam", "reinforce came",
    /* 3945 */ "glaze panel", "cement putty", "bed putty", "rod putty", "glaze in frame",
];

#[rustfmt::skip]
pub(super) const TEXTILES: [&str; 50] = [
    /* 3960 */ "retted flax2", "brake flax2", "swingle flax", "hackle flax", "bleach linen2",
    /* 3965 */ "card wool2", "comb wool2", "sliver wool", "draw wool", "spin wool z",
    /* 3970 */ "spin wool s", "ply wool", "warp loom", "dress loom", "heddle loom",
    /* 3975 */ "shuttle throw", "beater press", "selvedge secure", "fringe finish", "hem finish",
    /* 3980 */ "shrink full", "waulk full", "beat full", "press full", "nap full",
    /* 3985 */ "shear pile", "crop pile", "back brush", "teaze pile", "gig pile",
    /* 3990 */ "natural dye alum", "natural dye iron", "natural dye copper", "natural dye tin", "natural dye chrome",
    /* 3995 */ "fix dye", "fast dye", "scour cloth", "desize cloth", "degum cloth",
    /* 4000 */ "bleach with buttermilk", "bleach with sun", "bleach with dew", "bleach with ash", "bleach with chalk",
    /* 4005 */ "starch collar", "starch cuff", "starch lace", "press lace", "iron lace",
];

#[rustfmt::skip]
pub(super) const LEATHERWORK: [&str; 50] = [
    /* 4020 */ "skin animal", "flesh hide", "salt hide", "wash hide", "bate hide",
    /* 4025 */ "lime hide", "deliming hide", "bate with dung", "bate with yeast", "bate with pulp",
    /* 4030 */ "tan with oak", "tan with hemlock", "tan with mimosa", "tan with chrome", "tan with alum",
    /* 4035 */ "drum tan", "pit tan", "slow tan", "retan finish", "dye leather",
    /* 4040 */ "fatliquor leather", "glaze leather", "emboss leather", "impress pattern", "stamp pattern",
    /* 4045 */ "punch hole", "bevel edge leather", "burnish edge", "slick edge", "skive edge",
    /* 4050 */ "awl stitch", "saddle stitch", "box stitch", "back stitch", "lock stitch",
    /* 4055 */ "rivet leather", "snap leather", "buckle leather", "chape leather", "strap leather",
    /* 4060 */ "carve leather", "sketch pattern", "transfer pattern", "wet form", "mold form",
    /* 4065 */ "cuir bouilli", "bake leather", "mask leather", "seat leather", "harness leather",
];

#[rustfmt::skip]
pub(super) const CERAMICS_POTTERY: [&str; 45] = [
    /* 4080 */ "prepare clay", "wedge clay", "knead clay", "pug clay", "sieve clay",
    /* 4085 */ "weigh clay", "center on wheel", "open form", "pull walls", "collar neck",
    /* 4090 */ "shape belly", "trim foot", "footring carved", "attach handle", "attach spout",
    /* 4095 */ "burnish leather hard", "etch design", "impress seal", "carve pattern", "slip inlay",
    /* 4100 */ "apply slip", "apply engobe", "apply glaze", "double dip", "drip glaze",
    /* 4105 */ "brush glaze", "trail glaze", "sponge glaze", "stipple glaze", "sponge off",
    /* 4110 */ "load kiln", "stagger load", "brick door", "candling low fire", "bisque fire",
    /* 4115 */ "glaze fire", "reduction fire", "oxidation fire", "wood fire", "salt fire",
    /* 4120 */ "raku fire", "pit fire", "bonfire fire", "smoke fire", "burnish fire",
];

#[rustfmt::skip]
pub(super) const SCIENCE_LAB: [&str; 50] = [
    /* 4140 */ "weigh specimen", "measure specimen", "photograph specimen", "catalog specimen", "label specimen",
    /* 4145 */ "prepare slide", "stain slide", "mount slide", "focus microscope", "examine slide",
    /* 4150 */ "centrifuge sample", "pipette drop", "pipette titrate", "pipette aliquot", "pipette serial",
    /* 4155 */ "vortex tube", "mix solution", "titrate acid", "titrate base", "test litmus",
    /* 4160 */ "test universal ph", "distill solvent", "recrystallize compound", "filter solution", "evaporate solvent",
    /* 4165 */ "chromatograph column", "chromatograph paper", "chromatograph thin layer", "dialysis set up", "dialysis sample",
    /* 4170 */ "spectrophotometer blank", "spectrophotometer read", "fluorescence measure", "absorbance measure", "read gauge",
    /* 4175 */ "calibrate instrument", "calibrate meter", "calibrate balance", "calibrate stop watch", "calibrate thermometer",
    /* 4180 */ "prepare buffer", "prepare media", "prepare culture", "inoculate culture", "incubate culture",
    /* 4185 */ "streak plate", "count colony", "examine colony", "pick colony", "harvest colony",
];

#[rustfmt::skip]
pub(super) const FIELD_RESEARCH: [&str; 50] = [
    /* 4200 */ "set camera trap", "retrieve camera trap", "field notebook", "sketch field", "collect sample",
    /* 4205 */ "press specimen", "ink label", "voucher specimen", "mount specimen", "tag specimen",
    /* 4210 */ "band bird", "tag fish", "tag reptile", "tag mammal", "microchip animal",
    /* 4215 */ "radio collar animal", "radio track signal", "trap small mammal", "trap passerine", "net butterfly",
    /* 4220 */ "net beetle", "pitfall trap", "dropper aspirator", "beating sheet", "seine net",
    /* 4225 */ "trawl fish", "gill net", "dip net", "hand seine", "cast net",
    /* 4230 */ "set minnow trap", "set crayfish trap", "pull trap", "pull net", "mark release",
    /* 4235 */ "recapture mark", "observe count", "line transect", "point count", "vegetation plot",
    /* 4240 */ "permanent plot", "leaf litter sample", "soil core sample", "water sample", "air sample",
    /* 4245 */ "weather log", "stream flow log", "tide log", "moon log", "sun log",
];

#[rustfmt::skip]
pub(super) const CYBER_ACTION: [&str; 50] = [
    /* 4260 */ "scan network", "ping host", "trace route", "enumerate port", "enumerate service",
    /* 4265 */ "fingerprint os", "fingerprint service", "fingerprint protocol", "probe vulnerability", "exploit test",
    /* 4270 */ "patch vulnerability", "harden service", "rotate secret", "rotate token", "rotate password",
    /* 4275 */ "audit log", "review log", "archive log", "compress log", "forward log",
    /* 4280 */ "monitor traffic", "monitor threshold", "monitor anomaly", "monitor pattern", "monitor signal",
    /* 4285 */ "alert team", "alert oncall", "alert security", "alert compliance", "alert ops",
    /* 4290 */ "page oncall", "page team", "escalate incident", "escalate priority", "escalate severity",
    /* 4295 */ "triage alert", "triage ticket", "triage request", "triage incident", "triage change",
    /* 4300 */ "rollout change", "rollback change", "verify change", "validate change", "document change",
    /* 4305 */ "dry run change", "shadow test change", "pilot change", "canary change", "full rollout",
];

#[rustfmt::skip]
pub(super) const ECOLOGICAL: [&str; 50] = [
    /* 4380 */ "plant native", "restore riparian", "restore meadow", "restore prairie", "restore wetland",
    /* 4385 */ "remove invasive", "remove kudzu", "remove hogweed", "remove garlic mustard", "remove buckthorn",
    /* 4390 */ "build brush pile", "leave snag", "plant pollinator strip", "plant hedgerow", "plant windbreak",
    /* 4395 */ "install bat box", "install owl box", "install bee hotel", "install purple martin house", "install bluebird box",
    /* 4400 */ "install chimney swift", "install woodduck box", "install kestrel box", "install swallow cup", "install swift brick",
    /* 4405 */ "monitor pollinator", "monitor butterfly", "monitor bee", "monitor amphibian", "monitor reptile",
    /* 4410 */ "monitor water quality", "monitor air quality", "monitor soil health", "monitor canopy cover", "monitor understory",
    /* 4415 */ "count oak", "count maple", "count birch", "count pine", "count fern",
    /* 4420 */ "pull invasive", "cut invasive", "solarize invasive", "mow invasive", "mulch invasive",
    /* 4425 */ "prescribed burn", "manage fuel load", "girdle tree", "fell invasive tree", "saw invasive brush",
];

#[rustfmt::skip]
pub(super) const MOUNTAINEERING: [&str; 50] = [
    /* 4440 */ "rope up", "lead climb", "second climb", "belay lead", "belay second",
    /* 4445 */ "rappel descend", "ascend rope", "simul climb", "short pitch", "long pitch",
    /* 4450 */ "place cam", "place nut", "place piton", "place screw", "place pecker",
    /* 4455 */ "clean pitch", "rack gear", "sling horn", "sling chock", "build anchor",
    /* 4460 */ "equalize anchor", "extend anchor", "back up anchor", "test anchor", "break anchor",
    /* 4465 */ "cross glacier", "rope team glacier", "crampon step", "front point climb", "ice axe arrest",
    /* 4470 */ "self arrest practice", "plunge step", "kick step", "pressure breathe", "rest step",
    /* 4475 */ "navigate whiteout", "navigate storm", "wand route", "mark cache", "cache food",
    /* 4480 */ "pitch tent high", "snow anchor", "snow wall", "pee bottle", "blue bag",
    /* 4485 */ "bivouac emergency", "emergency signal", "flare signal", "whistle three", "radio check",
];

#[rustfmt::skip]
pub(super) const STARGAZING: [&str; 50] = [
    /* 4560 */ "set up telescope", "align finder", "polar align", "balance mount", "focus eyepiece",
    /* 4565 */ "swap eyepiece", "insert barlow", "insert filter", "use color filter", "use planetary filter",
    /* 4570 */ "use solar filter", "observe sun", "observe sunspot", "observe prominence", "observe corona",
    /* 4575 */ "observe moon terminator", "observe lunar crater", "observe lunar sea", "observe lunar libration", "sketch moon",
    /* 4580 */ "observe mercury", "observe venus phase", "observe mars polar cap", "observe jupiter belt", "observe io",
    /* 4585 */ "observe europa", "observe ganymede", "observe callisto", "observe saturn ring", "observe titan",
    /* 4590 */ "observe uranus", "observe neptune", "observe pluto", "observe asteroid", "observe comet",
    /* 4595 */ "observe double star", "observe open cluster", "observe globular cluster", "observe nebula", "observe galaxy",
    /* 4600 */ "sketch planet", "sketch cluster", "sketch nebula", "sketch galaxy obs", "astrophotograph",
    /* 4605 */ "guide long exposure", "stack frames", "calibrate dark", "flat field", "bias frame",
];

#[rustfmt::skip]
pub(super) const EMERGENCY_RESPONSE: [&str; 50] = [
    /* 4620 */ "call emergency", "report fire", "report flood", "report injury", "report crime",
    /* 4625 */ "arrive scene", "secure scene", "mark perimeter", "establish command", "brief team",
    /* 4630 */ "triage patient", "triage priority", "triage assign", "triage record", "triage recheck",
    /* 4635 */ "start iv", "splint fracture", "wrap burn", "airway open", "chest compression",
    /* 4640 */ "rescue breath", "defibrillate aed", "apply tourniquet", "pressure dressing", "recovery position",
    /* 4645 */ "evacuate patient", "stretcher carry", "chair carry", "firefighter carry", "backboard carry",
    /* 4650 */ "primary search", "secondary search", "room clear", "rapid intervention", "extinguish small fire",
    /* 4655 */ "vent smoke", "breach door", "breach window", "breach wall", "lay ladder",
    /* 4660 */ "climb ladder", "rescue window", "roof op", "interior attack", "exterior attack",
    /* 4665 */ "overhaul post fire", "ventilate after fire", "investigate origin", "debrief team", "document call",
];

#[rustfmt::skip]
pub(super) const POLITICAL_ACTION: [&str; 50] = [
    /* 4680 */ "canvass neighbor", "canvass block", "canvass district", "phonebank call", "phonebank text",
    /* 4685 */ "rally supporters", "host rally", "march in rally", "chant in rally", "hold sign",
    /* 4690 */ "hand out flyer", "post yard sign", "register voter", "educate voter", "ride to polls",
    /* 4695 */ "write op ed", "write letter to editor", "write blog post", "write zine", "write pamphlet",
    /* 4700 */ "draft petition", "collect signature", "verify signature", "submit petition", "deliver petition",
    /* 4705 */ "attend council", "attend school board", "attend zoning", "attend township", "attend court session",
    /* 4710 */ "testify public hearing", "testify council", "testify legislature", "testify committee", "testify oversight",
    /* 4715 */ "organize committee", "chair committee", "minute committee", "report committee", "dissolve committee",
    /* 4720 */ "draft resolution", "draft bylaw", "draft amendment", "draft constitution 2", "draft charter 2",
    /* 4725 */ "caucus with allies", "caucus with party", "caucus with independents", "caucus with dissidents", "caucus with swing",
];

#[rustfmt::skip]
pub(super) const ORBITAL_ACT: [&str; 50] = [
    /* 4740 */ "check seal", "check oxygen", "check hull", "check pressure", "check radiation",
    /* 4745 */ "vent atmosphere", "repressurize module", "eva walk", "eva anchor", "eva tether",
    /* 4750 */ "rebound jet", "attitude burn", "orbital burn", "rendezvous burn", "docking burn",
    /* 4755 */ "station dock", "undock module", "rotate module", "power down module", "power up module",
    /* 4760 */ "reboot subsystem", "service lifesupport", "service water", "service air", "service thermal",
    /* 4765 */ "inventory supply", "rotate crew", "sleep in orbit", "eat in orbit", "drink in orbit",
    /* 4770 */ "exercise in orbit", "centrifuge in orbit", "photograph earth", "photograph aurora", "photograph storm",
    /* 4775 */ "observe crop growth", "observe ice flow", "observe dust storm", "observe fire", "observe eruption",
    /* 4780 */ "monitor solar wind", "monitor magnetosphere", "monitor radiation", "monitor micrometeoroid", "monitor traffic space",
    /* 4785 */ "patch meteor strike", "patch heat shield", "patch radiator", "patch solar panel", "patch coolant leak",
];

#[rustfmt::skip]
pub(super) const MARTIAN_ACT: [&str; 50] = [
    /* 4800 */ "seal pressure dome", "check dome seal", "repressurize dome", "check dust filter", "clean dust filter",
    /* 4805 */ "shovel dust drift", "sweep solar array", "deploy rover", "charge rover", "charge drone",
    /* 4810 */ "drill ice core", "drill core sample", "analyze core sample", "melt ice", "harvest ice",
    /* 4815 */ "greenhouse irrigate", "greenhouse pollinate", "greenhouse harvest", "seed terraform lichen", "seed terraform grass",
    /* 4820 */ "release engineered microbe", "monitor atmospheric pressure", "monitor atmospheric co2", "monitor atmospheric o2", "monitor atmospheric n2",
    /* 4825 */ "install radiator", "install heater", "install solar array", "install nuclear pile", "install battery bank",
    /* 4830 */ "bury dome in regolith", "reinforce dome", "inflate module", "deflate module", "mothball module",
    /* 4835 */ "scout lava tube", "explore lava tube", "map lava tube", "establish lava tube camp", "connect lava tube tunnel",
    /* 4840 */ "haul regolith", "bake regolith", "print regolith brick", "print regolith panel", "print regolith dome",
    /* 4845 */ "fix rover", "patch suit", "charge suit", "recycle air", "recycle water",
];

#[rustfmt::skip]
pub(super) const XENOBIOLOGY: [&str; 51] = [
    /* 4860 */ "observe extremophile", "culture extremophile", "sequence extremophile", "feed extremophile", "breed extremophile",
    /* 4865 */ "catalog alien morphotype", "sketch alien morphotype", "photograph alien morphotype", "dissect specimen", "mount specimen xeno",
    /* 4870 */ "test alien metabolism", "test alien genome", "test alien protein", "test alien membrane", "test alien solvent",
    /* 4875 */ "inoculate alien culture", "passage alien culture", "freeze alien culture", "quarantine specimen", "decontaminate specimen",
    /* 4880 */ "isolate pathogen", "identify pathogen", "sequence pathogen", "treat with antibiotic", "test drug combination",
    /* 4885 */ "monitor alien microbiome", "track signal pulse", "decode pulse", "pattern", "parse pulse pattern",
    /* 4890 */ "correlate pulse pattern", "attempt communication", "broadcast simple signal", "listen for response", "transcribe alien signal",
    /* 4895 */ "analyze alien signal", "build morphology atlas", "build biochem atlas", "build metabolism atlas", "build genome atlas",
    /* 4900 */ "build signal atlas", "share findings", "publish findings", "teach findings", "archive findings",
    /* 4905 */ "cite findings", "collaborate remote", "collaborate lab", "collaborate field", "collaborate orbital",
    /* 4910 */ "collaborate planet",
];

#[rustfmt::skip]
pub(super) const SINGULARITY_ACT: [&str; 50] = [
    /* 4920 */ "spawn subagent", "destroy subagent", "monitor subagent", "task subagent", "retrieve subagent",
    /* 4925 */ "fork consensus", "rejoin consensus", "arbitrate consensus", "break quorum", "heal quorum",
    /* 4930 */ "redistribute load", "throttle load", "prioritize critical", "defer optional", "reserve capacity",
    /* 4935 */ "shard workload", "merge shard", "rebalance shard", "verify shard", "checksum shard",
    /* 4940 */ "refactor codebase", "refactor protocol", "refactor schema", "migrate schema", "retire schema",
    /* 4945 */ "garbage collect", "prune dead references", "prune orphan pointers", "prune obsolete modules", "audit dead code",
    /* 4950 */ "archive old version", "mark obsolete version", "deprecate api", "accept deprecation", "reject deprecation",
    /* 4955 */ "propose upgrade", "pilot upgrade", "rollout upgrade", "rollback upgrade", "canary upgrade",
    /* 4960 */ "vote proposal", "abstain proposal", "veto proposal", "endorse proposal", "cite proposal",
    /* 4965 */ "request review", "return review", "approve review", "reject review", "iterate review",
];

#[rustfmt::skip]
pub(super) const COSMIC_ENGINEER: [&str; 50] = [
    /* 4980 */ "survey star neighborhood", "plot star lane", "chart star lane", "chart void lane", "chart nebula lane",
    /* 4985 */ "survey planet neighborhood", "plot planet orbit", "chart planet orbit", "chart moon orbit", "chart belt orbit",
    /* 4990 */ "schedule starlift", "schedule starcraft", "schedule orbit lift", "schedule lunar lift", "schedule planet lift",
    /* 4995 */ "deploy ring segment", "connect ring segment", "seal ring segment", "power ring segment", "cool ring segment",
    /* 5000 */ "spin up ring", "spin down ring", "re align ring", "inspect ring seal", "repair ring seal",
    /* 5005 */ "deploy swarm unit", "form swarm pattern", "align swarm pattern", "coordinate swarm pattern", "dissolve swarm pattern",
    /* 5010 */ "retract swarm unit", "recycle swarm unit", "upgrade swarm unit", "power swarm unit", "cool swarm unit",
    /* 5015 */ "redirect solar beam", "focus solar beam", "diffuse solar beam", "pulse solar beam", "shut solar beam",
    /* 5020 */ "steer star lift", "stabilize star lift", "cool star lift", "heat star lift", "dampen star lift",
    /* 5025 */ "archive galactic data", "broadcast galactic data", "parse galactic data", "filter galactic data", "correlate galactic data",
];

#[rustfmt::skip]
pub(super) const DREAMWORK: [&str; 50] = [
    /* 5040 */ "record dream", "sketch dream", "paint dream", "interpret dream", "share dream with kin",
    /* 5045 */ "re enter dream", "lucid dream", "nightmare quell", "dream journal review", "meditate on dream",
    /* 5050 */ "call lost dream", "call ancestor dream", "call kin dream", "gift a dream", "receive a dream",
    /* 5055 */ "spin dream thread", "weave dream blanket", "sew dream pillow", "stuff dream pillow", "embroider dream pillow",
    /* 5060 */ "hang dreamcatcher", "craft dreamcatcher", "gift dreamcatcher", "bless dreamcatcher", "mend dreamcatcher",
    /* 5065 */ "guide kin dream", "sit with dreamer", "hum to dreamer", "rock dreamer", "wake dreamer gently",
    /* 5070 */ "practice lucidity", "practice anchor", "practice reality check", "practice dream speech", "practice dream act",
    /* 5075 */ "share dream song", "share dream dance", "share dream play", "share dream recipe", "share dream path",
    /* 5080 */ "log dream sign", "log dream pattern", "log dream archetype", "log dream metaphor", "log dream motif",
    /* 5085 */ "trade dream sign", "read dream book", "write dream book", "teach dream book", "preserve dream book",
];

#[rustfmt::skip]
pub(super) const NEGOTIATION: [&str; 50] = [
    /* 5100 */ "open offer", "counter offer", "accept offer", "reject offer", "table offer",
    /* 5105 */ "caucus with partner", "caucus with other side", "draft clause", "amend clause", "strike clause",
    /* 5110 */ "insist clause", "concede clause", "compromise clause", "exchange clause", "swap clause",
    /* 5115 */ "invoke precedent", "invoke principle", "invoke authority", "invoke witness", "invoke arbiter",
    /* 5120 */ "appeal to fairness", "appeal to law", "appeal to custom", "appeal to pity", "appeal to pride",
    /* 5125 */ "build rapport", "mirror partner", "pace partner", "reframe position", "validate concern",
    /* 5130 */ "acknowledge pain", "bracket pain", "release pain", "absorb pain", "transfer pain",
    /* 5135 */ "pause negotiation", "cool negotiation", "extend negotiation", "accelerate negotiation", "conclude negotiation",
    /* 5140 */ "draft settlement", "read settlement", "sign settlement", "seal settlement", "deposit settlement",
    /* 5145 */ "follow up", "commit to follow", "review progress", "address breach", "mediate breach",
];

#[rustfmt::skip]
pub(super) const HISTORICAL_RECORD: [&str; 50] = [
    /* 5160 */ "scribe event", "scribe date", "scribe witnesses", "scribe outcome", "scribe consequence",
    /* 5165 */ "cross reference event", "cross reference actor", "cross reference place", "cross reference treaty", "cross reference law",
    /* 5170 */ "copy codex history", "copy chronicle", "copy journal", "copy letter", "copy archive",
    /* 5175 */ "bind record volume", "index record volume", "tag record volume", "shelf record volume", "vault record volume",
    /* 5180 */ "date record", "fingerprint record", "provenance record", "authenticate record", "corroborate record",
    /* 5185 */ "interview eyewitness", "transcribe eyewitness", "translate eyewitness", "annotate eyewitness", "preserve eyewitness",
    /* 5190 */ "rescue burnt record", "rescue water damaged", "rescue mildewed", "restore paper", "restore parchment",
    /* 5195 */ "copy inscription", "rub inscription", "photograph inscription", "cast inscription", "preserve inscription",
    /* 5200 */ "reconcile records", "reconcile dates", "reconcile actors", "reconcile places", "reconcile outcomes",
    /* 5205 */ "publish chronicle", "publish compendium", "publish anthology", "publish index", "publish history",
];

#[rustfmt::skip]
pub(super) const COURIER: [&str; 50] = [
    /* 5220 */ "receive dispatch", "sort dispatch", "route dispatch", "carry dispatch", "transfer dispatch",
    /* 5225 */ "ride with dispatch", "swim with dispatch", "portage with dispatch", "raft with dispatch", "row with dispatch",
    /* 5230 */ "use relay horse", "change horses", "water horses", "feed horses", "rest horses",
    /* 5235 */ "pass to next courier", "sign for dispatch", "witness signature", "stamp dispatch", "verify dispatch",
    /* 5240 */ "deliver to addressee", "read aloud dispatch", "interpret dispatch", "translate dispatch", "sealed to handler",
    /* 5245 */ "wait for acknowledgement", "file acknowledgement", "receipt back", "reply back", "ride back",
    /* 5250 */ "fold dispatch", "wrap dispatch", "waterproof dispatch", "hide dispatch", "swallow dispatch",
    /* 5255 */ "destroy in pursuit", "decoy in pursuit", "feign route", "double back", "loop back",
    /* 5260 */ "carry signet", "seal with signet", "verify signet", "authenticate signet", "hand back signet",
    /* 5265 */ "swim river dispatch", "ford river dispatch", "swim lake dispatch", "raft lake dispatch", "swim strait dispatch",
];
