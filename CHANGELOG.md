# Changelog

All notable changes are documented here.

## [Unreleased]

### Added

- Companions have their own way of coming down. A sure-footed one tucks into a flip, opens
  out and lands feet first. A clumsy one or a friend tipped off a ledge flails, rolls and
  bounces. Wings catch the air for a short banking glide. Close a window under a rider and
  you can see it fall to the next ledge or the floor, then look around for the window.
  You can catch them mid-turn. Slow releases still place them precisely, and Reduce Motion
  skips the acrobatics.
- Six more ways to fall. A companion can keep running on thin air until it looks down,
  swoon with a paw to its brow, dive headfirst and pull up, or tuck into a cannonball
  and bounce twice. Wings can beat hard enough to lift it back up. Toss one without wings
  towards the edge of the screen and it can slide down the wall and kick away.
- Companions fall 20% more slowly, giving you more time to see each move and catch them.
  In a crowded village, a companion can wait in an empty spot until its owner returns.

## [0.69.1] - 2026-11-27

Save version 36 (who lives where, the visitors the colony knows, and what each of a pair feels
about the other); every earlier colony opens with every bond score it had. Trips are written as
travel version 8 and houses as household version 14. A colony with no companion carrying the new
anatomy still asks for travel reader 1, and a household where nobody carries it and nobody feels
anything that shows still asks for household reader 1, so Formiga Hill and Home 0.69.0 host every
colony that exists today exactly as before. A companion given anatomy, generated or restyled, asks
for travel reader 7, and a household where somebody feels something that shows asks for reader
14: an older Hill or Home says it is too new rather than reading it wrongly. The standings and
feelings a trip carries are optional, so a Hill that knows nothing of them reads a pair by its
bands alone. Share codes are version 6 only for a companion with anatomy; every other companion is
still written as version 5, 4, 3 or 2, which older builds import. The Battle contract is
unchanged, so Formiga Battle reads exactly what it did.

Measured on an Apple M5 against 0.69.0, on copies of one six-companion colony (a minute to settle,
two minutes sampled, the builds alternated): the application is 21.41 MB against 21.08 MB; process
CPU read 1.91% and 1.60% against 2.81% and 2.03%, which is the spread between runs of one build
rather than a difference between the two; resident memory 76 MiB against 80.5 MiB. `tick-bench`
is unchanged: a full colony on a busy desktop ticks in 8.75 µs against 8.95 µs. Existing
companions' atlases are byte for byte the size they were, and an Echo Fox's grows by one row,
1.90 MB to 1.99 MB.

Measured with `formiga-tools bonds-watch`, five days of eight hours each, on a copy of one
five-companion colony and four colonies grown from seeds, against a build of 0.69.1 as first
published. Before, a full colony ended with four pairs at the top of every score and the other
eleven with nothing between them at all, and not one squabble in twenty-five colony-days. After,
the same seventy pairs ended as 26 best friends, 16 cozy, 6 playmates, 17 warming up and 1 polite,
with two pairs where one is shy of the other, one where one is cross with the other and one given
to squabbles; the copied colony had something between at least one pair in 69% of samples taken
every twenty minutes, across 20 spells of which 18 had ended, with 4 squabbles and 2 makings-up a
day, and its two pairs that began at the top of every score ended there. How much friction a
colony has follows its temperaments: two of the four grown colonies, all of one easy-going kind,
had none. `tick-bench` is unchanged: a full colony on a busy desktop ticks in 8.79 µs against
9.13 µs.

### Added
- Five new parts a companion can be generated or restyled with: antlers, ear tufts, a ruff, a
  brushy tail tip and a plume of a tail, each only on the bodies it fits and drawn facing the
  screen, side-on and from behind. New companions draw them from a stream of their own
  (`Edition::Anatomy`), so every existing seed, recipe and code resolves as before; a recipe
  carrying them shares as a version 6 code.
- Restyle a companion in the Creature studio: body, proportions, parts, colours, markings and face,
  the companion half of what Formiga Farm offers, kept as one change the footer can undo. Making a
  creature stays in Farm.
- The Echo Fox walks and runs side-on and walks away turned, in its own picture.
- `turn-sheet --anatomy`, `--wearables` and `--fox`, and turned clips and the fox on
  `accessory-sheet`.
- Who lives where is yours to arrange. A house picked out on the Home page lists who lives in it,
  each with a Move to… choice of the other houses (and, for a full-size companion living with
  somebody, a house of its own again); Swap households with… exchanges the people of two houses
  while the houses stay exactly where and as they are; and Take down this house… asks once,
  saying who will move where, before the house comes down. Any house can come down but the last
  one; when the colony house does, the next house along becomes the colony house. A household
  whose house comes down moves in together with the house that has room for all of them, the
  emptiest and nearest first, or else shares the emptiest. Nobody leaves the colony or forgets
  anything — memories, bonds, belongings, what it wears and what it has done all stay — and a
  house put up again comes back where it stood, built and decorated as it was. Every change can
  be undone, and none is offered, or taken back, while a house is open in Formiga Home.
- Visitors come back. The colony remembers up to twelve visitors it has met as themselves — the
  name, the origin that recreates them exactly, how often and when they came, and up to three
  residents they got on with — and now and then a wanderer it has met turns up again instead of
  somebody new, looking, sized and behaving exactly as it did, under the name it went by. A friend
  from last time is greeted with a heart and a bounce, gone over to first on the walk round and
  stayed with a little longer, and everyone who met a guest waves it off as it leaves. Visitors
  already in a colony's guest book are remembered from it.
- Magic fruit. Once every few days of a colony being out on the desktop, what a companion sits
  down to eat turns out to be a glowing star fruit, and once it has eaten it something odd happens
  to it for a minute or two: it floats a hand's breadth off the ground, every step is a bounce, it
  can hardly walk for running, or little lights twinkle all round it — whichever its temperament
  leans to — and then it wears off. Being picked up, a climb, a scene, falling asleep, going home,
  a trip or a visit, hiding or pausing put it straight back on its feet; nothing about it is
  saved, counted or shown anywhere but on the companion. With reduced motion it is a few lights
  that stay where they are. `formiga-tools magic-sheet` shows each one.
- Companions notice the desktop around them. Now and then one points at a window beside it and
  has a good look, peers round the end of the ledge it is on, or sits on a window's top with its
  legs over the front; a playful one gives a friend standing at the end of a low ledge a little
  push off it, once or twice a week, and the friend lands, has its say and is laughed with; a
  friend below cheers somebody up onto a window; and a friend nearby flinches as somebody falls and
  looks over once it is down, relieved or amused. They use poses companions already had, come a
  handful of times an hour between the whole colony and never the same twice running, wait for
  anything bigger to finish, and stay away with reduced motion.
- Guests join in with the village. Residents come over to a guest standing about, the way they call
  on one another, and it stops, turns to them and keeps them company while they stay; a guest
  looks on while somebody works in a garden or on a house; and a returning guest heads for a
  friend's doorstep first. Neither is ever done in somebody's face.
- `formiga-tools village-watch` counts face-cover episodes, and `--visitor` watches a village with a
  friend staying, reporting where the guest spends its visit.
- Companions feel things about one another on their own account. Each of a pair can be wary of
  the other or cross with it without the other feeling the same: a timid companion grows shy of a
  boisterous one that comes tearing past, a touchy one has had enough of a lively companion's
  attention, a jealous one holds somebody else's pet against whoever got it, and a prank is a
  game to a steady friend and a fright to a nervous one.
- It shows, in poses and bubbles the colony already had. One cross with you answers a hello with
  a huff and its back turned; one shy of you answers from behind its paws, starts when you walk
  up, and takes itself off — in behind its closest friend where it has one. Two who have had
  words grumble with their backs to each other, and rivals take up a contest more readily than
  anyone.
- They make it up. One of two with something between them goes over with a hello, or brings its
  next find, and the other lets it or does not; in the village a warm welcome does the same. A
  cross mood left alone passes in a couple of days, and wariness eases with time and with
  kindness.
- The journal notes a falling-out and a making-up, the Today page can notice whoever keeps clear
  of somebody just now and how often the other was seen to put it out, and each pair's tally
  counts those moments, one count each way.
- A house opened in Formiga Home is told how its people get on: Desktop's word for each pair
  (`standings`: best friends, rivals, shy of, …) and what one feels about another where it shows
  (`feelings`), in household version 14. Nobody who is shy of or cross with somebody in a house,
  or whom somebody there feels that way about, is lent to it as a visiting friend.
- `formiga-tools feelings-sheet` draws every way a feeling shows, with a colony's own companions
  given `--colony`, and `formiga-tools bonds-watch` lives colonies for some days and writes down
  how every pair stands.
- A magic fruit can be held out to a companion from its right-click menu, beside the snack and
  the toy. It is the companion's to take or leave; taken, it is eaten as the star fruit a
  companion finds for itself is, and the spell that follows is whichever its temperament leans
  to. It can be held out only where a spell could be kept: out on the desktop, to one of the
  colony's own who is not under a spell already, one fruit at a time. Otherwise the cell says
  "not now". The fruit that ripens by itself every few days ripens as it always did.
- A trip to Formiga Hill says how each travelling pair stands and what one feels about another
  (travel version 8): `standings`, Desktop's own word for each pair, lower id first, with
  `felt_by` on a word only one of the two feels, and `feelings`, each traveler's wariness of and
  crossness with another as bands, listed only where one shows. `TravelSnapshot::standing` and
  `feeling` look them up. A standing word a reader does not know reads as `Standing::Unknown`,
  and may still name who feels it; Formiga Home's household check now allows the same.
- A bond shows when a third companion is about, and when two meet again, in five new moments put
  together from poses the colony already had. When somebody is pranked, spooked or minds its toy
  being taken, a close friend standing by takes its part: a feisty or guardian sort draws itself up at
  whoever did it and stamps a foot, and is a little cross with them afterwards, while a gentle
  one goes to its friend with its paws out, and the fright is a little less for it. A jealous
  companion whose best friend has a game with somebody it is not fond of huffs at that somebody.
  Best friends who have not been near each other for five minutes bounce and have a little dance
  when they meet; rivals draw themselves up at each other, chins up, and get down low, ready to
  go. And the one sought out to make it up gives a last huff before it cannot keep it up.
  `formiga-tools feelings-sheet --moments` draws them all. Measured with `bonds-watch` as
  above, against a build without them: a friend steps in about five times in an eight-hour
  day (4.8), a jealous onlooker huffs about twice (1.6), and hellos rise by about eighteen a
  day, which is the reunions. Squabbles went from 1.7 to 2.4 a day and makings-up from 0.6 to
  0.8; how the seventy pairs ended is unchanged but for one fewer at best friends, no pair
  ended cross enough to show against one before, and wariness is a little lower on average
  (2.2 against 3.1), which is the comforting.

### Changed
- What a companion wears follows it turned: side-on, pieces at the front of the neck hang off the
  front of the chest and earmuffs show one puff; from behind, what is on the front of the head or
  chest is hidden, a bow and a snail pack are seen square on, and a kerchief shows its knot.
- A test pins every existing companion, mini, sculpted form and the fox to the pixels 0.69.0 drew.
- A companion lodging in another's house goes into Formiga Home with that household. A little one
  living away from its big version stays out on the desktop during a visit, and the home of a
  household whose house is down is kept aside, as it was, for when the house goes up again.
- The way back from an open section of a notebook page, "‹ Your colony" in the turned-up corner
  at the page's foot, sits four points lower, its writing level with the page number across from
  it rather than crowding the last line of the section, at every size of text.
- The Conditions note under the notebook's tabs no longer ends with "Entirely on this computer."
  It keeps the rest of what it jots down, and is that line shorter.
- How two companions take to each other is now their own (`chemistry.rs`): read from the two
  temperaments and a quirk of the pair's, never saved. It sets how readily warm moments draw them
  closer, how close they grow however long they spend together, and how readily each gets cross
  with or wary of the other, so a colony no longer ends with every pair that meets at the top of
  every score. Two who are already best friends stay so while they keep it up.
- A companion no longer thinks only of its single closest friend. It has one other in mind for a
  minute or two at a time, its closest friend most often and anyone else now and then, so the
  rest of the colony gets to know each other too.
- Squabbles can happen. They used to need a pair to be keeping its distance already, which
  nothing could bring about; now a game between two touchy companions ends in one now and then,
  and a pair with something between them may have words over nothing.
- What two keep between them fades: crossness, wariness and the distance a pair keeps ease a
  little every minute out and about, and a closeness nothing has kept up for half an hour settles
  slowly toward what the two are to each other without trying. Familiarity never fades.
- The notebook's word for a pair says what is between them first — keep apart, rivals, shy of,
  cross with, squabbles — and then how close they are: best friends, cozy, playmates, warming up,
  polite. A one-sided feeling is worded from the side that has it, and the Colony page names that
  one first. "Playmates" is no longer the word for every pair that has played two dozen games.
- Taking somebody's toy no longer costs the pair any affinity; only a touchy companion minds it.
- The Journal opens at a list of what it holds instead of one long page: day by day, milestones,
  kept moments, the guest book, the scrapbook, souvenirs, cups and wonders, each with how much is
  in it and each opening a page of its own, with the page's corner or Escape leading back. A
  section with nothing in it yet is not listed. Searching the journal, from the magnifier or
  with the keyboard, turns to the days from anywhere on the page, and a visitor's "profile"
  opens the guest book.
- The journal no longer says where a new look was made: a companion "has a new look", and its
  own page says it "got a new look", without naming Formiga Farm. A sculpted form's note on the
  restyling page says what it keeps rather than where to reshape it.

### Fixed

- The restyling choices in the creature studio stay where they are whatever is chosen. Every
  choice now has a cell of one fixed width, the same in every section, so picking an option with
  a longer name no longer widens its menu and pushes the choices beside and below it about, and
  "Candy colours" no longer wraps onto several lines and runs into "Marking" where the page is
  wide enough for three choices to a row. Sliders and the companion picker fill the same width.

## [0.69.0] - 2026-11-27

The animation pass, a lived-in village and a notebook that reads as a notebook, released together
with Formiga Hill and Home 0.69.0. Save version 34, travel version 6, household version 12 and
Battle contract version 5 are unchanged, so an older Formiga still opens a colony this release has
saved. Formiga Battle stays at 0.68.23 and works with this release; Battle pairs friends only on
the same Desktop version, so a friend match needs both sides on 0.69.0.

### Added

- Two review sheets for how a companion meets what it holds and what it climbs.
  `formiga-tools hold-sheet` draws every frame of eating, drinking, play, holding up a find and the
  village chores at 4x for every body at its smallest and largest, with crosshairs on the paw and
  the mouth each frame holds things by, so a belonging in the wrong place shows at a glance. `formiga-tools climb-sheet` shows a
  whole climb onto a window, a tenth of a second a picture, placed exactly as the desktop places a
  companion, and each body dangling from a ledge. Nothing a companion does or looks like changes.
- Companions turn to the way they are going. Walking along a window top, the floor or the
  village, a companion is seen from the side, one eye showing, its near foot planted and carried
  back under it while the far one comes forward; running, it leans into it with its ears back
  and both feet off the ground between strides; and walking back into the village, up a path to
  a doorstep, it has its back to you, its tail swinging across and the sole of each foot showing
  as it comes up. Coming forward and standing it faces you as before. Until now every walk was
  the body facing the screen, shuffling sideways. A turned body is put together from the parts
  and measurements the same companion is drawn from facing you, so it keeps its size, colours,
  markings, ears, wings and tail, and side-on it wears the near half of its own face. The
  original round companions and every newer body but the four-pawed one turn; the four-pawed
  ones, hoppers, soft quadrupeds, the Echo Fox and sculpted forms walk as they did. With reduced
  motion nothing changes. While it walks turned a companion keeps a plain open-eyed face, and a
  skip or a trudge is only taken facing you. Nothing is saved. Each companion's textures grow
  by eighteen frames, 1.89 MB to 2.07 MB, a full colony's from 11.3 MB to 12.4 MB.
- `formiga-tools turn-sheet` draws each companion facing the screen, side-on, from behind and
  side-on the other way, and the turned walks and run beside the ones facing the screen;
  `--animate` writes a GIF of them walking, running and going up and down a lane, and
  `--colony COLONY.json` draws everybody in a colony file, which is only read. `village-watch`
  also reports how a village's walks are drawn and how often a walker turns.
- Every companion now stands on a small shadow, so it reads as standing on a window's top or the
  floor rather than floating over the desktop. The shadow is as wide as its feet in the frame it is
  drawn in, dark at about a third, and drawn under the body so it never covers the feet. Thrown,
  hopping between ledges, hanging from one or climbing, its shadow stays on whatever is below it and
  shrinks the higher it goes; while you carry it there is none. On the village's grass it is drawn
  in the same shade the houses and trees stand on. It is worked out from the companion's own
  picture and the windows' rectangles, never from the screen, and costs one small quad per
  companion and no extra wakeups. `formiga-tools ui-sheet` shows it on light, dark and busy
  wallpaper, and `animation-preview` draws every frame on its shadow.

### Changed

- Climbing a window is redrawn, and a companion now does it one of two ways. Side-on, it goes up
  the outside of the window's edge as before, but turned to face the wall with its belly to it:
  a short arm out from its chest to a paw on the edge, a leg braced against it, its head tipped
  back to look up, one eye showing. Or it walks in under the window, turns its back to you and
  goes up the window's face, spread on it with a paw out past each side and a foot under each
  hip, its hips and tail swinging with each reach. It picks one for each climb, the back view a
  little more often than not (six climbs in ten). Either way it goes hand over hand, stretching
  long for each catch and bunching up to pull past it, and its paws stay where they grip. At the
  top, side-on it flops its belly over the corner of the window with its feet kicking and
  scrambles in; with its back to you it pulls up with a paw on the ledge either side, hooks a
  knee over and turns round to face you. A companion's arms stay short through all of it: it
  reaches for the ledge only once the ledge is in reach. Until now a climber faced the screen,
  leant over at an angle and held off the wall by long thin arms and legs. A stroke is shorter
  than it was, eight pixels rather than twelve, so short arms can keep hold; a climb is about a
  third slower for it, 27 pixels a second rather than 40. The original round companions and
  every newer body but the four-pawed one climb these two ways; four-pawed companions, hoppers,
  soft quadrupeds, the Echo Fox and sculpted forms climb as they did, at the new pace. While it
  climbs and tops out a companion keeps one set face, looking up the wall, rather than blinking
  or changing expression. Boarding the train for a trip, a companion that climbs these ways
  steps up with its back to you. Nothing is saved. Each companion's textures grow by eleven
  frames, 2.07 MB to 2.17 MB, a full colony's from 12.4 MB to 13.0 MB.
- `formiga-tools climb-sheet` shows each body climbing both ways, takes `--colony COLONY.json`
  and `--cast NAME@COLONY.json` to climb with a real colony's companions (the file is only read),
  and with `--animate` writes the climbs moving as a GIF.
- A village of four or more usually has about half its companions out of doors, two or three
  of them, with the rest in their houses behind drawn curtains. Everybody used to be out about
  four fifths of the time, at most two indoors, which made a full village a crowd. Now the more
  there are out beyond two, the likelier whoever's turn comes next is to go in, and a spell
  indoors is longer; two are always out at least, and everybody is still out together now and
  then, as when the colony walks home. Those who are out take their turns sooner the more of
  the village is in, so the few in sight are busier. A village of one, two or three is as it
  was. `formiga-tools village-watch` now counts how many are out of doors at once.
- Companions walk and run rather than march on the spot. A two-legged companion's feet used to
  lift out to their own sides and come back down where they were, the same for a walk and a run
  but for speed lines. Now each foot is planted out ahead, goes back along the ground as the body
  passes over it, and swings forward off the ground; the body sinks onto each step, rises over
  the planted foot and leans a pixel across onto it, the paws at its sides swing against the
  feet, and the ears and tail follow. A run lands crouched with the other leg flung up behind,
  drives off, and is in the air with both feet off the ground, ears flat and paws back. A blob
  keeps its waddle to walk and runs like the others. A four-pawed companion takes strides twice as
  long, its legs opening and closing under it and its head nodding with its forepaws, and runs
  stretched out with its ears back. Every clip has the frames it had, so nothing costs more.
- A hop looks like a hop in the air. Its leap was two frames a pixel or two apart, close to
  standing; it is four now, one for each part of the arc: sprung up at full stretch with the paws
  thrown up and the legs trailing, tucked into a ball over the top, opened out with paws and legs
  spread on the way down, and feet put down wide for the touch. A winged companion beats its wings
  down as it falls and a four-pawed one bounds, stretched out and then gathered. The two new
  frames fit in cells each creature's texture already had spare.
- The colony's atlases may use more memory. The test ceiling for a full colony with no two frames
  alike is 32 MiB, up from 15, and 5.5 MB for one companion, up from 4.5: the animation pass's
  frames together passed the old ceiling. A full colony at its most would use 16.3 MB today.
- A climbing companion holds on to what it climbs. Its paws used to go up either side of its head,
  one on the window's edge and one in the air, while each pull carried the body twenty or thirty
  pixels up past paws drawn to move four, so the grip slid up the wall with it. Now both paws hold
  the window's edge, one above the other, the far one coming round from behind the head, and a
  foot is set against the wall; a paw lands high, stays exactly where it landed while the body
  hauls up past it, and lets go only once the other has caught. The body faces what it climbs: it
  leans in to the wall as one piece, head tipped toward it and hips out, where it used to be drawn
  square to the screen as if standing in the air; and both its feet are on the wall, stepping up
  in turn, where one leg used to hang under it. It is drawn clear of its paws, so they no longer
  cover its face. A four-pawed companion goes up the
  wall upright on all four paws, head uppermost and face level, instead of floating up it lying
  flat. The climb stops with the paws on the ledge: the companion hangs from the ledge, pulls
  itself up until its chin is over it, brings its chest over the edge with both paws pressed down
  on the ledge, and then pushes up and steps in as before. It used to climb on until its feet were
  nearly level with the ledge, holding on to nothing above the top of the window. Every companion
  climbs at the same speed for its size, a little slower than before at the default size, and a
  ledge low enough to reach from the floor is pulled up onto without the hang. With reduced motion
  the climb still holds one frame and rises steadily. `formiga-tools climb-sheet` also shows the
  three looks from before recipes and the fox.
- A companion climbs up the side of a window a paw at a time. The climb was four nearly identical
  frames, the paws alternating three pixels while the body slid up at a steady speed out of step
  with them; it is six frames now, a reach, a pull and a settle with one paw and then the other,
  the leg on the reaching side bent up against the wall on the pull. The body rises on the pulls
  and hardly at all on the reaches, frame for frame, and the climb still starts, ends and takes
  as long as it did. Every companion climbs on the same beat. The two frames fit in cells each
  creature's texture already had spare, so it costs no memory, and no other clip draws differently.
- A stalk tail no longer looks like a paw waving all day. The two stalk tails were held up and
  back from the shoulder in the accent colour, at the angle and in the colour of a raised paw, so
  a companion with one seemed to be waving in every clip and its real wave when it said hello did
  not read. They now trail out behind from the rump, rising a row or two, in the coat's shade with
  only the tip, the club or the flame in colour. The recipe is unchanged; every companion whose
  recipe has one of these tails (about a quarter of new ones) is drawn this way in every frame.
- A blob walks instead of bobbing in place. Each foot comes up two pixels for both frames it is off
  the ground and the body sways a pixel over onto the planted foot, so the walk, the run, the skip
  and the trudge read as a waddle from foot to foot. Its feet stay planted, nothing else a blob does
  changes, and reduced motion still shows the walk's first frame with both feet down.
- A mini rests, naps and gestures a little quicker and lighter than its grown-up self, at 1.15
  times the adult's pace, the way its walk already patters. Its walk and everything else keep
  their timing, and adults look exactly as they did. `formiga-tools rest-sheet` ends with a mini
  beside its adult.
- The village breathes: every few seconds a breath of wind bends the tops of both keepsake trees a
  pixel the same way and blows each tent's pennant out, and a few seconds later it drops again,
  each colony on its own rhythm. It rides on frames the village is drawn on anyway, adds nothing to
  the village texture, and is off with Reduce motion. `formiga-tools home-yard-sheet` shows the
  still and the gusting village side by side.

- A new companion walks in instead of appearing. Adopted, or turning up as a mini or on the
  calendar, it comes out of its own house door when the village is out, and otherwise walks in
  along the floor from beyond the nearer edge of the display, a few seconds' walk at most. Paused,
  hidden or with reduced motion it is simply there, as before. `formiga-tools arrival-sheet` shows
  both ways in.
- A friend towing a sleeper reaches back for the rope for a moment before the rope appears, and
  stands with its paws down for a tick before it goes, so the rope is only ever drawn in a paw.
- On the train, each companion steps up at its coach door in the first frame of a climb, and then
  looks out of a compartment window until the train has gone; coming home, everyone looks out until
  they step off.
- A companion's menu names its items as it opens while the colony is new. The first three menus
  opened in a launch show every label in one row under the strip for a second, until the colony
  has finished or skipped the tour; the row stays on the display at every edge and corner, and the
  strip sits where it always has. A hovered item's label still shows on the first frame the
  pointer is over it.

- Preferences shows Creature size instead of only naming it: Small, Medium and Large each have
  the colony's first companion standing beside the word at that size, and clicking the companion
  chooses it too. The three words now rest on one line.
- The notebook reads less like a settings window. Apply and Revert are only under Habitat,
  Applications and Preferences, the pages with preferences on them (and under any page while a
  change is waiting to be applied); elsewhere the foot of the page holds only the undo offer and
  the last notice. Dates are written one way everywhere: "Monday 14 September" over a day,
  "14 Sep" beside a find or a visitor, "07:00" for a time and "14 Sep · 07:00" for a kept moment,
  never as 2026-09-14. A companion's page no longer numbers it as a specimen or a figure or names
  its body type, the colony is "Four of them, all awake." rather than four specimens observed, and
  what a companion is doing is said in plain words ("playing with a toy", "following a friend")
  rather than as "solo play" or "follow". The Journal's guest book, scrapbook, souvenirs, cups and
  wonders are headed in the same pencil capitals as the rest of the notebook, and the guest book
  shows its latest three visitors with the rest a click away.
- The village is lived in. Residents call on one another: one looks across at a neighbour, who
  stops and looks back, and walks over to say hello — welcomed warmly, shyly from behind its paws,
  or turned down with a yawn, a huff or a turn away, as that neighbour is. A welcome leads to
  sitting together a while, a short game of chase there and back, or a walk along the village
  side by side. Residents stop to look on at somebody gardening, tidying, playing or eating, nod
  to one another in passing, and look round when a neighbour goes indoors or comes out. Several
  things now go on at once, as many as the village's size allows, where before one plan and one
  quiet moment ran in the whole village at a time. What each does is its own: the sociable call,
  the playful start the games, the curious look on, the tidy see to their houses, each has a
  favourite pastime, and nobody does the same thing twice running as a rule. One thing leads to
  another — a nap to a stretch and a tidy, the roof to a call on somebody seen from up there —
  and a job somebody is picked up from is gone back to. Watched for fifteen minutes, residents
  of a village of three stood doing nothing 61% of the time and now do 48%, are busy with
  something 22% of the time rather than 9%, and begin something with or about a neighbour twelve
  times each in ten minutes rather than once. Nothing new is saved.
- An offer of a snack or a toy reaches a resident who is strolling the village or busy about it,
  not only one standing at its door.
- A companion's page opens on the companion. Everyone's face runs along the top, the chosen one
  taped, and the arrow keys and ⌘[ ⌘] turn between them. Under it the portrait and the name in
  the hand come first, with the temperament once, the traits, and one line of what it is doing,
  naming the friend it is playing with, following or greeting. Its days, pets, finds and climbs
  are one stamp in the margin instead of four boxes, and a companion that has just arrived says
  so, with "Still getting to know Mallow. I'll write things here as I see them." At 760 wide and
  150% text the portrait, name, temperament and traits are all in the first screen.
- A companion's page writes about it instead of listing it. The newest thing seen of it comes
  first, dated ("Napped beside Tofu this morning, the ninth time I've seen it."), then what the
  notebook has noticed about it in the same voice as Today, its friends as small faces with a word
  under each ("cozy", "playmates") that turn to that friend, its firsts ("Joined 5 Aug · first
  friend Tofu, 9 Sep · first find a key, 12 Sep"), and its little ways beside a picture of it doing
  its newest one. The Notes row is gone, since everything it held is on the page. The journal
  names a first find ("Moss found a key") instead of "found a little treasure".
- A companion's page is read first and changed second. Everything that changes or shares it is one
  row at the foot, Care & share: its name, where it likes to be, Formiga Farm, its code, card and
  sticker, and keeping, removing and starting over. Click its name where it is written to rename
  it; Enter keeps the new name and Escape leaves it. The collection of everything the colony
  could find moves to Home & keepsakes, beside the trees its finds hang in. An open section's way
  back is the page's corner turned up at its foot, "‹ Your colony", as well as Escape, instead of
  a button above its heading, on every page with sections.
- Your colony opens on everyone together: the same picture of everyone standing about that Today
  has, and the pairs who go together as two faces with a word between ("Mallow · cozy · Tofu").
  Everyone is the first face in the strip, and ⌘[ ⌘] turn from everyone through each companion.
  Any face in the notebook, on Today's highlight and log, the colony's picture, a pair or a
  friend, turns to that companion's page, and Today's highlight has a button for it. A
  companion's portrait on its page plays what it is doing, asleep while it sleeps, and holds
  still under Reduce motion. "How everyone gets along" is no longer a row on each companion's
  page, since the colony's own page shows it.
- The Journal reads as a diary. Each moment is written the way Today's log writes it, with its
  picture and the faces it is about, each turning to that companion's page. A day with only one
  moment is a single line with its day beside its time, and in a narrow window at large text the
  time goes above a moment rather than squeezing it into a column. The search and the filters wait
  behind a magnifier in the corner (or ⌘F). A pin shows at the end of a moment's line while you
  point at it, and a kept moment has a strip of tape across its time. A new colony's Journal is
  everyone on their plate and "Day 1. Nothing written down yet; I'll jot things here as they
  happen.", and the guest book, scrapbook and wonders appear only once they have something in them.
- The Journal has pictures. The newest days' best moment — an arrival, two companions growing
  close, a first find, a ritual or a visitor — is taped in as a little picture with its caption,
  drawn from the companions' own art: a wave under sparkles, two facing each other with a heart,
  the finder holding up what it found, everyone napping or dancing or at a picnic, a late-night
  sleep pile under stars, a visitor as a shape at the edge. The scrapbook's finds are pasted in
  like snapshots. `formiga-tools vignette-sheet` draws every picture for review.
- What a companion holds is held by the paw or the mouth it actually draws in that frame. Every
  body frame now says where its near forepaw is and where its face's mouth is, and toys, snacks,
  cups, a meal, a find held up, a watering can and anything picked are placed from those instead
  of from one offset against the face. A find is held up in the paws raised to show it, a cat
  presents its find against its chest and a Long body in its raised forepaw, a body standing on
  all four carries things in its mouth, snacks and cups come to the mouth itself, and nothing
  held goes over the eyes. Clips that hold nothing draw exactly as before.
- A toy, a snack and a cup move with the body that is using them. At keep-up the toy is caught
  in the paw on the crouch, knocked up as the body springs and at the top of its arc on the
  stretch, and the paw goes with it: held out to catch, up at the chin, up beside the head and
  back down, a wing opening for it on a winged body and a Long body lifting one forepaw with the
  other three down. A body on four legs keeps its toy up back over its shoulders, and no toy ever
  crosses the face. A snack is held up, carried into the mouth as the head dips to it, and gone
  while it is chewed, with crumbs at the end; a cup tips back with the head, further on the deepest
  of the sip. Every other clip draws exactly as before.
- Watering pours in time with the pour. The can tips over on the frames the companion leans into
  it and comes level when it does, and the water runs out of the spout only while it is tipped,
  rather than appearing beside an upright can for most of the watering whatever the pose. The water
  starts at the spout facing either way.
- Topping out a climb is a mantle of its own rather than the end of a jump. Every climb used to
  finish by hauling up in the climbing pose and then stepping in on the stiff legs a hop lands
  on. Now the companion lays its chest and forearms over the edge with a knee drawn up to it,
  pushes itself up on both paws planted flat on the ledge with its back leg still trailing, and
  stands on the ledge with a little settle as it steps in. The haul and the step in change over
  on the frame the art does, and the push is made the moment the paws plant, so they stay on
  the ledge. It faces the window it is climbing onto the whole way up, and with reduced motion it
  holds still on the push. A hop down still lands as a hop. The three frames fit in cells each
  creature's texture already had spare, so it costs no memory, and no other clip draws
  differently.
- A companion climbs a window up the outside of its side, hung from the paw that grips the edge,
  instead of up a track just inside it with half its body or more over the window the whole way
  up. How far out it hangs follows how wide it is drawn, at every display scale and size, and
  how far its paws reach in the art. It faces the window from the moment it reaches it, walking out
  from under the window first if it started there, which makes that walk a little longer. At the
  top the push heaves it up and over the edge onto both paws on the ledge, and the step in that
  follows is a short one. A window against the side of the display or of the habitat, with no
  room beside it, is climbed just inside its edge as before.
- In a tug of war, whoever is not digging in is hauled toward whoever is, whichever way round the
  two stand. It was hauled away from its partner when the pair stood one way round, which pulled
  them apart and set it stepping back and forth on the spot.
- A companion hanging from a ledge swings its legs slowly from side to side and glances down at
  the drop now and then, for longer when the hang has it worried, instead of hanging still.
- A tossed companion balls up in the air instead of hanging as if still carried: two frames of
  its own, legs folded under, head and tail tucked and its eyes shut, the second turned a little
  so it tumbles until it lands. Every body draws it — the original families, every modular plan
  including four-pawed bodies, the Echo Fox and sculpted forms — and it costs no texture: the two
  frames fill cells the atlas's last row had spare. Every other clip draws exactly as before.
  `motion-sheet` shows the tumble and the landing after the everyday loops.
- A hop is drawn as a hop. A companion crouches where it stands for a moment before it springs,
  is up in the air for the whole flight — stretched out long with its feet drawn up, its paws in
  and its ears laid back, rising and then coming down, a winged body with its wings spread — and
  lands on the touch, where it used to wobble through its landing squash the whole way across. The
  landing is played once: squashed on the touch, back up, a pixel past, and standing on the frame a
  rest starts from, so whatever comes next starts without a cut, after a toss as well. A hop it
  meant to take is no longer shaken off afterwards. Gap hops keep their run-up.
- A carried companion hangs still in the hand instead of bobbing: drawn out a pixel longer, its
  paws, ears and tail hanging, its head swaying a pixel over and back each second and its eyes
  down at the desk. A modular body's paws hang down its sides, where they used to stay folded.
- The leap's two frames cost no texture: being carried now repeats its frames in pairs and gives
  up two cells, which the leap takes. Every other clip draws exactly as before. `motion-sheet`
  shows being carried and a hop's crouch, leap and landing.
- A change of clip whose outline jumps no longer cuts straight across. Where the next clip sits
  more than three rows higher or lower at the crown or the feet than the frame on screen — a walk
  stopping on a high stride, a fright in mid-stride, a step up onto a ledge to sit — the companion
  passes through its plain settle for one tick on the way. A loop going round, a change from or to
  the settle, a body held, thrown, landing, climbing, topping out a climb, in the air on a hop,
  hanging, asleep or seated, and a frame with something in its paws all cut as before, and reduced motion never bridges. No new frames and
  nothing saved: the overlay keeps what it showed last, and the picture, the bubble and the grab
  mask show the settle together. `formiga-tools bridge-sheet` draws it tick by tick.
- Sitting and sleeping companions breathe. Sat up on a window or on its doorstep, a companion
  draws a slow breath every two seconds, chest up a pixel and the ears lifting and settling a
  frame behind, with a flick of the tail every other breath; up on a window its glances go mostly
  down over the edge. Asleep curled, sprawled or loafed it takes one slow breath in four frames,
  and the little z over its head rises three pixels and fades with each breath. Tails on the
  shared bob (looking at the cursor, riding a window, carried) and hanging from a ledge swing at
  half the rate they ticked at. A wash, a shake or a sniff started from a resident's sit at home
  begins and ends on the plain settle, as one at rest elsewhere already did, and a companion
  turning round while it rests or walks passes through the settle for one tick on the turn.
  Reduced motion holds each pose still as before and never bridges. Nothing is saved; a
  companion's textures grow by one row of cells, from 1.70 MB to 1.80 MB.
- A companion standing on a window you drag now glides along with it instead of being left behind
  and jumping after it a body's length or more two or three times a second. Between the moments the
  app reads where windows are, it carries the rider on at the speed the window was last measured
  moving, for as long as the pointer keeps dragging, and the next read sets it exactly back on its
  ledge. While a rider's window is moving the overlay is drawn twenty times a second, and the window
  list is read on time four times a second rather than every 400 ms when the colony ticks slowly.
  Only where the rider is drawn changes: what it does, the colony file and where it can be grabbed
  are untouched, and nothing more is read than the window rectangles and the pointer.
- The optional creature outline is now two-tone, so it shows on dark wallpaper too: the soft dark
  edge is ringed by a faint pale rim one pixel further out, which is nearly invisible on light
  wallpaper and is what you see on dark. The rim stops at the feet, so the shadow underneath stays
  dark. The setting reads "Outline creatures for busy or dark wallpaper". It is baked into the
  sprite pixels the outline already used, so it costs no texture and no frame time.
  `formiga-tools ui-sheet` shows three coats plain and outlined on light, dark, near-black and busy
  wallpaper.
- With reduced motion a companion holds each clip still on the moment that says what it is doing,
  rather than always on the first frame. Eating used to show the snack held away from the face
  before the first bite, drinking the cup held down and a climb the first reach with both paws up;
  now a companion eating holds its snack up at its mouth with a bite out of it, one drinking has
  its cup tipped to its mouth, and one climbing is pulling itself up, one paw above the other.
  Play already held the toy at the paw and is unchanged, as is every clip with motion on. Each
  clip is still one picture, so it costs no texture. `formiga-tools activity-sheet --reduced`
  draws the clips as reduced motion shows them.
- Walks get going and stop rather than starting and stopping at full speed. A companion comes up
  to its pace over the first quarter of a second of a walk and slows evenly over the last onto
  exactly the spot it was going to, its feet slowing with it, and one that turns round starts
  again from standing instead of sliding backwards out of its last step.
- A companion no longer turns one way and back on consecutive moments. Once it has turned it
  faces that way for at least a quarter of a second, unless what it is walking to is more than a
  few points behind it, so a follower whose friend drifts across its middle stops flickering, and
  a climb up a window keeps the way the creature was facing instead of always turning right.
- Going to see what the pointer is up to now looks like it: the companion leans in on one foot
  back with its ears pricked and its paw up, eyes on the pointer, the way it peers at the screen,
  instead of standing about with a bob.
- On the review sheets, cards and the notebook's pictures, a stroll and a ride on a window wear
  the plain face instead of the flat brow of concentrating; squeezing through a gap keeps it, and
  a run stays determined.
- A companion slipping through a narrow gap between two windows is drawn squeezed in two frames
  of its own instead of a walk narrowed on screen, which dropped columns unevenly and broke its
  outline. The body, face and all, is pinched to about three quarters of its width by taking out
  the columns that change it least — flat coat and the gaps between ears and legs, never the
  outline, the eyes or a thin leg — while its feet shuffle one and then the other; every body
  draws it, the original families, every modular plan including four-pawed bodies, the Echo Fox
  and sculpted forms. Stopped in the gap it stays squeezed, and it is grabbed by the shape it is
  drawn in. The two frames fill cells the atlas had spare, so a companion's textures stay 1.70 MB;
  every other clip draws exactly as before. `motion-sheet` shows the shuffle after the everyday
  loops.
- Five thought-bubble icons read at the smallest scale the companion runs at, where they used to
  blur into smudges: Grumble is an outlined storm cloud over a bolt, Jealous an outlined green
  heart broken in two, Swoon one big outlined star, Blush a little face with pink cheeks, and
  Watching an eye with a big round iris. `formiga-tools ui-sheet` shows them in its 2x rows.
- A mini of logical size 28 or smaller wears the moon clip, the shell necklace and the snail pack
  in plainer, bolder shapes, so they no longer turn to blobs at its size: a taller crescent, a
  ridged shell on a darker cord, and a pale snail shell with its spiral, sat clear of the face.
  Adults, and every other piece, are drawn exactly as before.
- The little marks round a companion move now. The sparkle or heart over a greeting, a game with a
  friend or a cheer drifts up and away from the head and fades, instead of hovering in one spot;
  crumbs from a bite fall from the mouth to the ground; and a chew fills the cheek out a pixel.
- A companion startled by a window jumping crouches for a moment before it scrambles, and one
  shying from the cursor leans away from it, so the two startles no longer look alike.
- A companion's bubble holds still over a bouncing greeting, a hop or a breath at rest, rather than
  bobbing with its head. `formiga-tools ui-sheet` shows a bubble over a greeting and a cheer frame
  by frame.
- A companion's face changes behind a blink. Where the new expression differs from the last both
  in the eyes and at the mouth, the plain face shows for one tick with its lids half down on the
  way, rather than one face swapping for the other between two frames. A change of only the eyes or
  only the mouth still cuts straight across, a fright still lands at once, and under reduced motion
  nothing comes between two faces. It uses faces every companion already has.
- Sleepy and startled faces have mouths of their own. Sleepy shared the resting mouth and a fright
  the classic face's little round "o" of a question, so each pair told itself apart only by a brow;
  now a sleepy companion's jaw goes slack and a startled classic face gasps open, as the authored
  faces already did. Every other expression draws exactly as before.

### Fixed

- A resident's turn at doing something about the village no longer starts over every time it
  takes a stroll, which had left most of a visit home spent standing still.
- A companion living alone strolls its short stretch of grass instead of standing at its door:
  no stroll was far enough to count on a village of one house.
- Residents no longer go indoors and leave the village empty while a neighbour is away in a
  house open elsewhere.
- Today's tally no longer runs off the edge of its card on a day with a long count in it, such as
  "1 shared moment" beside "2 new keepsakes": it goes to one count a row when two don't fit.

### Security

- `url` is updated from 2.5.8 to 2.5.9 for RUSTSEC-2026-0592, a stack overflow in `Url::origin()`
  on nested `blob:` URLs. It comes in through `webbrowser`, which egui uses to open links.

## [0.68.23] - 2026-11-12

The village on the desktop, wonders put out, visitors among the houses and a run of fixes, released
together with Formiga Hill, Home and Battle 0.68.23. The colony file moves to save version 34 for
the village staying out and the wonders put out, so once 0.68.23 has opened a colony an older
Formiga can no longer open it; travel version 6, household version 12 and Battle contract version 5
are unchanged. Battle pairs friends only on the same Desktop version, so a friend match needs both
sides on 0.68.23.

### Changed

- Visitors walk round the village and use it now, rather than standing at its outer edge. After
  the hello a guest tours the places a resident would go: one of the spots you put down, used the
  way it is for (a nap on the cushion, a snack on the blanket, a seat on the bench), a doorstep up
  the path to a house set back, the trodden path in the middle, a garden patch and a keepsake. It
  goes up and down the same door paths the residents use and is drawn smaller further back like
  them, picks somewhere nobody is standing or busy, and the residents make room for it as they do
  for each other. It comes back to the edge only to say goodbye. On a village of four, the time a
  visit spends standing at the edge went from 239 to 30 seconds of 779, and from none to about 300
  seconds back among the houses. `formiga-tools village-depth-sheet` shows a visitor on a doorstep.

### Fixed

- A grump that grumbles at being petted now looks it: it huffs with its grumpy face, nose in the
  air and looking away from your hand, instead of leaning into the hand with its eyes shut and a
  heart over it. A secretly soft grump still shows its heart bubble afterwards, and everyone
  else still leans into a pet as before.
- A companion takes one pet a second. Clicking it again within a second of the last pet no
  longer starts the pet over with a fresh bubble or counts as another pet, so a burst of clicks
  is one pet rather than a string of them.
- The village no longer loses a house each time a companion gets on the train for Formiga Hill or
  Formiga Battle, or gains one back as each gets off, when the colony sets off during a visit home.
- A village that stays on the desktop stays out while everyone is away on the train too, every
  house standing empty until they are home, rather than going with the train.
- A talk bubble that grows in near the top of a display no longer jumps from over a companion's
  head to under its feet as it grows: every step goes on the side the whole bubble takes.
- On a Retina Mac at display scale 2, the overlay draws at full resolution again, so talk bubbles
  keep the finer pictures they are drawn with.
- Snacks and toys can't be held out from a companion's profile while the colony is away in Hill or
  Battle.
- A modular companion skipping up or down a village path changes size as it lands, not in the air.
- A guest's snack and dance during a visit are laid out for what is left of the moment, and the
  dance shows its game rather than a bop over the top of it.
- Meals and games move on with their action's own clock: they wait through a yawn, and eating or
  playing chosen again straight after itself starts a fresh meal or game.
- Pausing the colony holds every companion still: no blinks, glances or settling while paused.
- A companion caught in Jump'n'Catch is set down where its head is in the open, so the round gets
  its shared ending.
- A picture search still running no longer clears new studio previews (four new companions, a
  shared code, or a Farm design) when it finishes.
- Held things (a rattle's handle, a cup's steam, a tower's top block) are no longer cut off at the
  edges: each held picture's cell is 24 art pixels.
- The notebook's pencil writing stops asking for frame after frame when one frame's text is more
  than its atlas holds.
- A computer clock that ran ahead and was then put right no longer holds the colony's houses out
  (or keeps them away), or its offers, rituals and journal moments back, until real time catches
  up. The colony's own timeline still never runs backwards, but while the clock reads earlier than
  it, it carries on by the time that really passes.
- A colony is checked before it is written: a save that would not read back is refused and shown
  as save trouble, leaving the colony file and its backup as they were, instead of being written
  and reported as fine. An everyday save also reads the colony once rather than twice.
- Hatch day is kept on the colony's birthday every year. It used to come only when an ordinary
  ritual happened to fall due that day, so about one birthday in four went by unkept.
- A colony begun on 29 February keeps its hatch day on 28 February outside leap years, the same day
  its birthday finds already used.
- A change made by hand while a weekly routine is on now lasts only until the next scheduled
  switch, even when that switch goes to the routine already in place, and a switch that came round
  while Formiga was closed counts too.
- Pausing the colony, or switching launch at login, from the tray while the notebook is open is
  no longer undone by pressing Apply on some other change in the notebook, and a habitat applied
  in the editor no longer leaves the footer saying it is not applied yet.
- Half-made changes in the notebook are kept when something brings it forward while it is open: a
  finished update download, a design coming back from Formiga Farm, or the tray's Settings item.
- If Formiga restarts while Formiga Battle is open, the colony now stays away with Battle and every
  match won after the restart is kept, rather than the session being closed under Battle and the
  colony reappearing on the desktop while Battle still showed it.
- Undoing the removal or replacement of a companion that was indoors at the time brings it back
  outside, where it can be seen and picked up, instead of invisible until a restart.
- Restoring a backup while a house is open in Formiga Home no longer writes the old colony back
  over the restored one for a moment.
- Creating a companion from a picture no longer freezes the notebook and the companions while the
  picture is read; the Studio says it is reading the picture until the takes appear.
- On Windows, opening the log folder no longer logs an error each time it works.
- Notebook writing no longer shows garbled for a frame when new letters make the pencil's atlas
  grow, as on opening a page, changing the text size or moving the window to another screen: the
  writing earlier in the same frame read from the wrong part of the grown atlas.
- Links written in the pencil hand show their underline again when hovered or focused.
- Once the pencil's atlas fills up it starts again on the next frame, instead of leaving new
  letters out for the rest of the session.
- A full-screen app no longer makes the overlay throw away its companions' sprite sheets, only to
  bake them all again in one frame, with a visible hitch, when it closes.
- A worn find is baked again when the colony's colours change, so it keeps matching the same find
  hung in the tree without a relaunch.
- A sculpted companion is baked as finely as the graphics card's largest texture allows, rather
  than failing on a card that cannot hold its finest sheet.
- The habitat editor always draws your red excluded areas, however many green regions the desktop
  is cut into; it is the green that gives way when there are too many to draw.
- Pausing holds a meal or a game where it is. Before, both kept going underneath, so carrying on
  jumped several bites or moves ahead.
- With Reduce motion on, a companion at play holds its toy still in its paws instead of tossing,
  bouncing or flying it, even when the setting is switched on mid-toss.
- A companion standing back in the village is grabbed by the smaller body you see there: a near
  miss no longer picks it up, and its edge no longer misses.
- Where two companions overlap, a click or a right-click goes to the one drawn in front.
- The snack or toy a companion holds no longer takes clicks meant for the desktop behind it; only
  its body and face do.
- A companion's menu closes as it goes inside its house, and its click area goes with it rather
  than staying over an empty strip of desktop.
- Snack or Toy chosen for a companion that has just started a climb or a journey says "not now"
  under the item and keeps the menu open, instead of closing as if nothing happened.
- The part of a companion hidden behind an app you chose to hide it behind lets clicks through to
  that app; the part still showing can be picked up as before.
- On Windows, the spot a companion has walked away from no longer swallows clicks meant for the
  app now underneath it.
- A snack offered while the village is out and eaten on the doorstep is a treat, the same as one
  offered anywhere else, rather than an ordinary meal of the hour.
- The umbrella is opened only at the start of a real hop down off a window, never for a companion
  set down on the floor, a step down or the end of a toss.
- A yarn ball or another belonging borrowed from the yard to play with is left out of the yard
  until it is put back, so it is only ever in one place; two companions never borrow the same one.
- A second tower of blocks goes up one, two, three from the ground again instead of asking for a
  fourth block and drawing a yarn ball. Every build-and-topple and every cast-and-catch in a game
  is played whole or left out, and what is kept fills the game, so the put-down is a moment again.
- A companion that looks its food over as a habit holds the meal's own look for as long as the
  habit takes, and the crack, the bites and the finish follow it instead of passing unseen under it.
  A play bow likewise comes before the toy is picked up.
- A walnut or an acorn opens on the knock that cracks it, and the first bite leaves the first mark.
- A paper plane is thrown once at the end of its game and glides down to the ground ahead, where it
  stays; nothing flown or thrown jumps back into the paw at the next move.
- A ball tossed or bounced is back in the paw when its move ends, however long the move came out.
- A toy in the air is drawn twenty times a second while its owner stands still watching it.
- A visiting companion that eats or plays has a meal or a game laid out like a resident's, with its
  own toy rather than the colony's things.
- A snack stays in the paw, held a little lower, while a crumb is wiped off a cheek.
- A bowl of soup or porridge is set down on the ground, empty, before the paws are licked or a
  tummy patted.
- Berries tossed up rise above the paws and are watched on the way up before they are caught with a
  gulp; with Reduce Motion they are eaten a bite at a time instead.
- A flown kite has a string from the paw to the kite.
- On the Village page, a two-word name such as Picnic blanket, Vegetable patch or Strawberry
  planter took two lines and ran into the picture above it at normal text size. The tiles are
  taller now, so every name sits whole under its picture.
- Formiga no longer stops at once if it opens within two seconds of the computer starting up.
- The checks every change goes through now include the content audit (names that fit, everything
  a colony can come by), and test Formiga Battle on the Desktop being changed, as Hill, Home and
  Farm already were. Battle's crates are scanned for security advisories every week too.
- A companion's hello is answered by the friend it walked over to greet, not by a bystander
  nearer to it or a companion up on another window, and an answer is dropped if by then the
  friend has wandered off, gone out of sight or fallen asleep.
- A companion asked something while it is still answering somebody else finishes what it is saying
  first, and answers once that bubble has gone.
- Goodnight is said once a companion has lain down, not as it sets off for bed, and a friend still
  walking to bed answers a hello.
- A companion behind a house in the village keeps quiet, and its bubble no longer floats over the
  house as if a neighbour had said it.
- A fish caught, a tower toppled or an umbrella ride is remarked on only when it is what is drawn,
  not while another moment hides the game.
- An invitation to play shows pawprints, since a pair at play is a chase or tag, rather than a toy
  that never appears.
- A companion's answer to you keeps the space over it: a neighbour's chatter waits rather than
  covering it.
- A companion at the very top of a display has its bubble under its feet, tail pointing up,
  instead of pressed against the top edge over its face.
- The overlay no longer crashes placing a bubble when a lost window surface comes back with no
  size.
- A companion turning over in a long nap is seen to turn — a stir, its weight gathered up in a
  crouch, and down the other way — instead of changing shape in one frame. With Reduce motion on
  a nap still never turns.
- A companion that walks to the drum stump plays it: a paw down on it twice, and a moment's
  listen, round after round, instead of turning to some other toy once it gets there. A walk to a
  spot that runs out of time no longer sits on, or plays, a spot it never reached.
- The open action strip stays put while its companion fidgets, washes or stretches, so Snack no
  longer slides out from under the pointer; it still follows a companion that walks, hops or is
  carried off.
- A companion strolling between the front of the village and the middle path changes to its
  smaller back-row drawing on a planted step, not mid-stride, and can be grabbed by the size you
  see throughout.
- At Small on a high-density display the action strip is drawn big enough to read and hit, at
  least one and a half points an art pixel, while the companion keeps its size.
- Today's Right now names the meal a companion is eating, such as "Eating soup", even up on a
  window ledge.

### Added

- The village can stay on the desktop. Home & keepsakes, Where the village lives, has a choice for
  the houses: Come and go, as before, or Always on the desktop. With the village always out the
  companions still come home for fifteen minutes and go out to roam for fifteen, stay home three
  times as long after dark, and head home while nobody is at the computer, staying until somebody
  is back. During a visit home, a companion's strip offers Out to send everyone roaming again: in
  Home's cell, or beside the moments when there are some. A wonder that turns up between visits
  never stands in among the houses. (Save version 34.)
- Wonders can be put out. Each wonder the colony has found has Put it out on the journal's Wonders
  page, up to three at a time; it stands on the floor of the village's display, or the main one,
  clear of the village and of the others, and stays there across relaunches until it is put away.
  Clicking one opens a strip like a house's: Play calls the nearest free companion over, with a
  friend for a seesaw; Move lifts it to follow the pointer until the next click sets it down on the
  floor or on top of a window, which it then rides (a right click leaves it where it was); Put away
  takes it back; and Profile opens the journal. Companions also go over to one now and then on their
  own, in place of a wonder turning up, and a wonder already out never turns up as a second. Three
  new icons, Play, Move and Put away, and Out are drawn in the interface atlas.
- Offer a snack and Offer a toy on each companion's profile in the notebook: the same offers as
  the strip over it on the desktop, reachable with Tab and Enter, with what came of the offer
  written underneath.

## [0.68.22] - 2026-11-04

Meals, play by shape and talk between companions, released on Desktop alone: Formiga Hill, Home
and Battle stay at 0.68.1 and work with it. Save version 33, travel version 6, household version 12
and Battle contract version 5 are unchanged, and everything new is runtime only, so an older
Formiga still opens the colony. Battle pairs friends only on the same Desktop version, so a friend
match needs both sides on 0.68.22.

### Changed

- What a companion eats, sips or plays with is drawn apart from its body, from one sheet every
  companion shares, in the paw or at the mouth where each frame holds it. Food is drawn in its own
  colours, so a berry is red and a biscuit golden whoever is eating it, and each toy comes in one
  of three colourways. It is what lets companions eat and play with more than the one snack and
  toy they were born with.

### Added

- Meals. A companion that settles down to eat now has a meal rather than the same mouthful over
  and over: one of 18 foods, from berries and peas to an apple, a slice of cake, a carrot, a walnut
  or a bowl of soup, chosen from the time of day, what is ripe in the village's gardens, its own
  favourite, or a treat when you offer a snack. Each is eaten its own way — tiny things gulped or
  tossed up and caught, hand-sized ones nibbled, big ones chomped in both paws, long ones munched
  end to end, nuts cracked first, soup blown on and slurped — and goes down bite by bite. Between
  the first look and the last lick of a paw, most meals have a moment of their own: a crumb wiped
  off a cheek, cheeks stuffed full, a hiccup, or nodding off over it when tired.
- Play by shape. What a companion plays with is played with the way that thing is played with:
  something round is kept up, tossed high and caught, bounced or balanced on the head; a stick is
  swished like a sword, leaned on like a cane, conducted with, or fished with, and now and then a
  fish comes up; an umbrella is twirled overhead or sat in like a boat; a kite is flown and a paper
  plane thrown to glide away; a top is set spinning; a drum is drummed; a plush is hugged; a tower
  of blocks goes up and comes down; a paper boat is sailed. Besides its own toy, a companion now
  plays with the colony's belongings and borrows finds from the scrapbook — a marble, a twig, a
  paper boat — for a while. With an umbrella in the colony, a hop down off a window is sometimes
  ridden down under it.
- Companions talk to each other. When one greets another, asks a friend to play, offers to share
  its meal, says goodnight, gets pounced on or catches a fish, it says so in a little picture
  bubble, and the friend answers a moment later. Every bubble is the same shape and size with one
  clear picture in it; how it is said shows in the colour of the bubble: cream for chat, yellow
  for excitement, lilac for a whisper, pale blue-grey for a thought, blue for a song, pink for
  something tender, grey for a grumble, peach for a shout. They speak now and then, not all the
  time.

### Changed

- Every bubble on the desktop, including a companion's answers to you, is drawn twice as finely
  as the companions, so the pictures in them read at a glance, and each kind of answer has the
  colour that suits it: a heart in a pink one, a grumble in a grey one.
- A sleeping companion's z reads as a Z rather than an I.

## [0.68.21] - 2026-10-29

Companions living in among the village's houses, released on its own: Formiga Hill, Home and
Battle stay at 0.68.1. 0.68.2 and 0.68.3 were built and tried but never released, so this is the
first release of everything listed under 0.68.2 too. Save version 33, travel version 6, household
version 12 and Battle contract version 5 are unchanged, so the 0.68.1 apps still work with it.
Battle pairs friends only on the same Desktop version, so a friend match needs both sides on
0.68.21.

### Changed

- Companions live in among the village's houses now, not along its front, and the village
  feels roomier for it. Each rests at its own place anywhere from the front of the grass to the
  house behind it, neighbours in staggered rows rather than a line, most strolls go up onto the
  middle path, onto a doorstep or along the strip further back, and the quiet things they do —
  a snack, a nap, a wave, a request from you — are done wherever they are standing. The garden,
  a cushion, a roof and the hangout spots are still at the front, and a companion back in the
  village walks down a path to them first. Over a long afternoon about 58% of their time
  outdoors is spent back among the houses, up from about 5%.
- Companions standing back in the village, from the middle path back, are drawn a tenth smaller.
  The art draws each afresh at that size from its own rig, as it draws a small companion, so the
  pixel art stays clean rather than having rows dropped out of it; faces keep their size.
  `formiga-tools village-depth-sheet` now shows the village at home as well.

## [0.68.2] - 2026-10-28

Livelier companions, a village with some depth, a new game and a Windows fix. Built and tried, but
never released: everything here first shipped in 0.68.21.

### Added

- The village has a little depth for its residents, not just its houses. Now and then a stroll at
  home goes up a door path onto the trodden path along the middle of the grass, passing behind
  the houses near the front and in front of the ones set back, or up onto a doorstep set back
  from the front to look about; a chore is done up at the front of the house, and a spell indoors
  goes up the path to the door and comes back out onto the doorstep. Companions only go further
  in or back out on the paths the ground draws to each door, so nobody walks through a wall, and
  they are drawn among the houses accordingly. One mostly hidden behind a house leaves a click
  there to the house, and one picked up from back in the village stays under the hand. The front
  of the grass is still where the village mostly lives: about 5% of an afternoon is spent further
  in. `formiga-tools village-depth-sheet` draws it.
- Jump'n'Catch, a new game two companions play on their own. When a bold, playful companion is
  down on the ground beside a window worth leaping off, with a playful friend nearby, it climbs the
  window, walks to the edge, teeters, crouches and leaps off on a real thrown arc, while the friend
  judges where it will come down and dashes there with its paws up. Under it in time, the friend
  catches it and holds it up overhead before setting it down, and the two cheer and share a heart;
  a misjudged leap lands on its own, dizzy, and is shaken off while the catcher frets and then the
  two of them make light of it. A quick, watchful catcher who knows the jumper well judges best.
  It needs a window at least about a hundred points tall and no taller than the jumper can climb,
  with open ground beside it; it never starts under reduced motion, and moving or closing the window
  calls it off with nobody left up in the air. A new catch sheet draws two rounds frame by frame.

### Changed

- Companions walk only when their feet are taking them somewhere. One that has walked up to a
  friend stands beside it and watches it, rather than walking on the spot, and a greeting with a
  few steps still to go walks over before it wiggles, rather than sliding across the floor. Walking
  on the spot fell from 1.6–3% of a wandering colony's time to 0.3–0.4%.
- A walk's steps keep pace with the ground going by: a slow stroller steps slowly, a busy one
  briskly, a run stretches out, and a mini patters.
- Resting holds still and shifts at its own pace instead of playing the same two-second loop over
  and over: a settle on coming to rest, then stillness broken by a shift of weight, a look off to
  the side, or the whole loop, with calmer companions holding still longer and curious ones looking
  about more.
- Eyes look where a companion is going, glance now and then at a friend nearby or about the desk,
  and watch a friend it is waiting on. Blinks come irregularly, sometimes two together, often with
  a glance, and are long enough to be seen at the rate a resting colony is drawn at; a content or
  affectionate companion sometimes blinks slowly. Under reduced motion the eyes stay still as
  before.
- Companions have a repertoire of their own. While resting, and while sitting about at home,
  they now and then wash their face with a paw (a winged one preens), shake themselves off all
  over, or sniff the air, as their temperament leans: calm ones wash most, lively ones shake,
  curious ones sniff. They nap three ways — curled, sprawled out on their side, or loafed sitting
  up — trusting ones sprawling more and wary ones dozing upright, and a long nap sometimes turns
  over partway. A tired companion, or one off to bed, trudges with its head low, and a contented
  one sometimes skips, more often if it is playful or walking over to say hello. Waking up, a calm
  companion stretches and a lively one shakes itself, and one set down or landing from a throw
  shakes itself off. `formiga-tools repertoire-sheet` draws them all on every body.
- What companions are doing is easier to tell apart. Watering is a pour, picking (and fetching a
  snack that rolled away) a pluck down at the ground, and tidying leaves, tying a flap or plumping a
  cushion a tend with both paws busy, where all of them used to be the same reach; showing off
  what it grew holds it up like a find. Eating dips and chews while drinking tips back with the
  cup; keeping a toy up and playing with a friend (a play bow, a spring and a bounce) no longer
  share one bounce; a pet is leaned into with eyes shut and a heart rather than waved at; and a
  companion a friend is walking over to watches it come. `formiga-tools doings-sheet` draws them
  all at the size the desktop shows them.
- Save version 33 and every contract version are unchanged. The 44 new frames bring a companion's
  textures from about 1.24 MB to 1.61 MB, inside the per-creature and colony budgets, and add about
  1.5% to the frames a resting colony at home presents; the other changes add no texture and no
  frame.

### Fixed

- On Windows, Formiga shows up once in Alt-Tab and the taskbar, as its notebook, rather than once
  for every creature, house, menu and display. The invisible windows that catch clicks on
  creatures, houses and menus, and the overlays the colony is drawn on, lost their tool-window
  style the first time they were shown, so each became an app window of its own.

## [0.68.1] - 2026-10-26

A patch to the notebook's pencil hand, released alongside Formiga Hill, Home and Battle 0.68.1.
Save version 33, travel version 6, household version 12 and Battle contract version 5 are
unchanged, so the 0.68.0 apps still work with it.

### Changed

- The pencil hand is drawn on a grain about a fifth finer, so the notebook's writing reads less
  blocky: a texel of writing now covers 0.8 pt rather than 1 pt, and a heading's 1.6 pt rather than
  2 pt. Formiga Hill, Home and Battle take the same hand from this release.
- Writing sits 1 pt above its rule rather than 3 pt, so the letters rest on the notebook's lines,
  and the ruled-lines writing now lives in `formiga-pencil` so Home and Battle write on their lines
  exactly as the Journal does.

### Fixed

- Today's Right now keeps every companion's name on the line under the ground, with the portraits
  level, however long what it is doing runs: a long activity such as "Taking a quiet moment" wraps
  downward, its lines centred, and the plate grows by a rule to hold it, instead of lifting that
  companion's name and portrait above the ground line.

## [0.68.0] - 2026-10-26

Released alongside Formiga Hill 0.68.0, Formiga Home 0.68.0 and Formiga Battle 0.68.0, which are
built on it. Save version 33, travel version 6, household version 12 and Battle contract version 5
are new; a colony saved by 0.67.14 opens as before, and older Hill and Home builds still host a
colony written by this one, drawing a Farm creature as its nearest companion as they always have.
A friend match in Battle needs both Handlers on Battle 0.68.0.

### Added

- Travel version 6 carries a creature's Formiga Farm sculpt on trips, so Hill, Home and Battle
  built on this release draw a Farm whale as a whale. Older Hill and Home builds ignore it and draw
  the companion recipe beside it, as before. Household version 12 says residents come in travel
  version 6.
- If Formiga Farm closes before answering, for example when the computer blocks an unsigned
  download, Formiga says "Formiga Farm closed before opening, so nothing changed" and how to get
  past the block, instead of saying nothing.
- Save version 33 and Battle contract version 5: the colony keeps an anonymous Handler key for
  Formiga Battle, 128 random bits made once, the first time the colony goes to Battle, and kept
  with the rest of its Battle record. It is made from nothing Desktop knows about the colony, the
  owner or the computer, and only Desktop makes or changes it; Battle reads it from the snapshot
  so a friend's Battle can know the same Handler again. A colony saved before has none until its
  next visit to Battle, and older Battles read the new snapshot as before, without the key.
- The About page lists Formiga's other apps under **Formiga's apps**: what each is, whether it is
  installed and which version, where to get it at formigaworld.com if not, and how to open it,
  with buttons to take the colony to Formiga Hill or Formiga Battle. Formiga Farm is listed only
  once it is installed. The colophon also links to the website and its feedback form.
- The daily update check also looks up the newest release of each installed companion app, so the
  About page says when a newer Formiga Hill, Home or Battle is out and where to get it. Nothing is
  downloaded for them, and turning automatic checks off turns this off too.
- The Journal page shows what the colony has won in Formiga Battle, in a **Cups** section beside
  the Souvenirs: each trophy and medal with its picture and the day it was won, newest first, under
  a line of the Handler's name, the cups won and the circuit points. The pictures match Formiga
  Home's, so a cup looks the same on its shelf there. Like the Souvenirs, the section appears only
  once the first keepsake has come home.

### Changed

- The notebook is written in a pencil hand: Kalam, drawn onto a pixel grid with no anti-aliasing so
  it reads as pixel-art pencil beside the stepped edges, with printed labels kept in monospace. Text
  is a little larger (never under 15 points), and the notebook speaks in the researcher's own loose
  first person ("Caught them napping together 9 times now!"), every claim still backed by the
  colony's counts. A new crate, `formiga-pencil`, does the drawing, so Formiga Battle and Formiga
  Home can write in the same hand.
- Today is laid out as a filled-in page: the colony standing on a plate with the bubble of whatever
  each did today, the day's highlight pasted in with tape and stamped NEW while unread, a tally of
  the day with its first finds, the day's log on the page's lines with each moment's bubble and
  faces, what the notebook has noticed, how today compares, and the week as a strip of seven days.
  The date is stamped in the corner.
- A companion app installed while Formiga runs is offered as soon as the pointer comes over the
  menu-bar or notification-area icon, or the notebook opens, instead of after up to ten minutes.
- A companion app too old for this Formiga now says so in plain words, with where to get a newer
  one, instead of naming its contract's version numbers: "Formiga Hill 0.67.9 is too old to take
  the colony there with Formiga 0.68.0. Get the newest Formiga Hill at formigaworld.com, then try
  again." The numbers still go to the log.
- The update setting's tooltip says checks run once a day while Formiga runs, as they have since
  0.67.14, not only as it starts.
- Every companion app checks the same things, in the same order, before a visit starts: a colony
  waiting to be recovered, then one that cannot be saved, then someone it needs being away in
  another app. Formiga Home used to name the companion away elsewhere first, and Formiga Farm said
  a companion was away before saying Farm had been removed.

### Fixed

- Formiga no longer stops on a rounding slip in about one colony in 1,500: a row of companions at a
  moment, a wonder's run on a ledge, or a gap beside a closing window that was exactly as wide as
  it needed to be could leave its two ends the wrong way round, and the clamp between them stopped
  the app.
- A companion indoors when a display shrank, with the houses out and Formiga paused, came out at
  their old door where no display reached, and stayed off-screen until Formiga was unpaused. A
  display change now lets go of a resident's village plan before bringing them back.
- A Battle trio retired to make room for a new one no longer loses a lineup the new trio played in
  the same session, and a friend match whose trio disagrees with who its history says played is
  refused.

### Security

- The update checker's TLS certificate checks take rustls-webpki 0.103.16 and webpki-roots
  1.0.10, which no longer trust the distrusted intermediates named in RUSTSEC-2026-0382 and
  RUSTSEC-2026-0381.

### Internal

- `formiga-art` drops two exports no Formiga app uses (`MENU_ICON_BOX` and the animation atlas),
  the sculpted forms share `paint::mix`, and every contract error comes from the rulebook's
  `contract_error!` with an `is_missing`.
- The settings window's `handle_settings_outcome`, which had been one function of about 770
  lines over every request the notebook can make, is a short dispatcher over one method per
  request or small group of them, called in the same order as before (`app/settings_window.rs`).
  Nothing a setting does, saves or shows changes.
- One frozen colony file for every save version since 14, in the shape that version wrote, under
  `crates/formiga-core/src/persistence/fixtures/`; a test opens each through the real load and
  migration path and writes the current version's back byte for byte. The migration tests had
  only ever downgraded a current colony by hand.
- `formiga-expansion-rulebook` gains `data_dir`, `text_zoom` and `first_argument_request`, the data
  folder, text zoom and packaging-flag helpers each companion app now copies, for the apps to adopt
  by tag; nothing in Desktop uses or changes because of them.
- Each creature's part of `World::tick`, which had been one loop of about 950 lines, is a sequence
  of named steps in `world/step.rs`. Nothing a colony does changes: two seeds of 40 colonies over
  two simulated days gave the same `soak --digest` before and after, and `tick-bench` is unchanged
  within its run-to-run noise.
- The desktop crate takes `windows` 0.62 and `directories` 6, the lines the rest of the workspace
  already pulls, so a Windows build no longer compiles nine `windows-*` crates twice, nor `dirs-sys`
  twice. The colony's folder is unchanged, and a test now holds it to
  `~/Library/Application Support/com.Formiga.Formiga` and `%APPDATA%\Formiga\Formiga\data`.
- The colony's tick while it is home, `tick_homebound_creatures` in `world/home.rs`, which had
  been one loop of about 830 lines, is a sequence of named phases: the village is looked over
  once, then each resident sits the tick out, follows a plan of its own, is given a heading,
  holds a quiet moment, takes and settles a step, and spends its time on its hands, in that
  order. Nothing a colony does changes: every value, random draw and tuning constant is as it
  was, in the order it was.
- The tests in `habitat.rs` and `world/attention/games.rs` moved into `habitat/tests.rs` and
  `games/tests.rs`, and the renderer's tests split by topic into `renderer/tests/` (frames, faces,
  poses, belongings), so those files read as the code they ship. No test changed.
- The save format's tests, one 2,787-line `persistence/tests.rs`, split by topic into
  `persistence/tests/` (privacy, versions, bounds, saving, recovery, frozen) with the shared colony
  builders in `mod.rs`. No test changed.

### Developer tools

- `formiga-tools soak --digest` sums up each colony's life (every event it raised and the file it
  ended with) as a SHA-256, so a refactor can be shown to change nothing: run it before and after
  with the same seed and compare. See docs/BUILD.md.
- `devtools/formiga validate` runs its soak on two threads at background priority on a Mac, so the
  computer stays usable while it runs; `--full-speed` gives it every core as before.

### Documentation

- The guide gains "A match in Formiga Battle": how to open it, the train, what comes home, and that
  the colony always comes home. The privacy notes say what Battle is told and what Formiga keeps of
  a match, and point to Battle's own account of what a friend match shares.

### Continuous integration

- Formiga Hill, Home and Farm are built and tested on each pull request's Desktop crates (the
  `companion-apps` workflow), so a change that would break one shows before that app repins.
- The public API of the contract crates the companion apps build on is kept beside each crate and
  checked on every pull request (`scripts/public-api.sh`).
- `cargo audit` runs every week and whenever `Cargo.lock` changes.
- The gate runs `formiga-tools dev check-fixtures` on macOS and Windows after the tests, so the
  developer toolkit's fixed colonies are held to the soak's rules on every pull request.
- The installers are built for a pull request only when it changes what goes into them; every push
  to `main` still builds them.

## [0.67.14] - 2026-10-17

Released alongside Formiga Hill 0.67.14, Formiga Home 0.67.14 and Formiga Battle 0.67.14, which are
built on it, so every app has the same version again. Save version 32, travel version 5,
household version 11 and Battle contract version 4 are unchanged, so the 0.67.11 apps still work
with it and a colony saved by 0.67.11 opens as before.

### Fixed

- A colony backup can no longer be restored while the colony is away in Formiga Hill or Formiga
  Battle. The restored colony used to keep that trip's souvenirs or that match's result, journal
  lines and keepsakes, naming companions it never had; the About page now says to restore once
  the colony is home.
- The daily update check also runs while Formiga keeps running, not only as it starts, so a
  colony left on for days still hears of a new release; one found that way shows in the tray and
  on the About page without opening the notebook. A check made offline is tried again an hour
  later instead of the next day. A download that fails part way no longer leaves up to 250 MB
  behind until the next day's start, and the choice to turn checks off can no longer be lost to a
  crash while it is written.
- A colony file with more habitat areas than a colony keeps is cut back to the first 32 as it
  loads, as a restored backup's already was; repair used to leave them, and every step of every
  companion walked them all.
- A damaged colony file whose times stand near the end of the calendar loads with its clock
  brought back to 2200, instead of stopping Formiga each time it started.
- Companions that keep to the clock grow sleepy at night by the clock on the desk, from ten in the
  evening to six in the morning, instead of by UTC: on the American west coast they had been
  dozing off from mid-afternoon and perking up again at eleven at night.
- Only one copy of Formiga runs on a colony at a time. On Windows, opening Formiga from the Start
  menu while the copy started at sign-in was running started a second one: the two saved over
  each other, and each could close the other's open trip, visit or match as if a crash had left
  it. A second copy now leaves at once, saying where the running one is.

## [0.67.11] - 2026-10-16

Released alongside Formiga Hill 0.67.11, Formiga Home 0.67.11 and Formiga Battle 0.67.12, which are
built on it. Battle contract version 4 is new, and a Battle on version 3 is kept as before.
Travel version 5, household version 11 and save version 32 are unchanged, so Formiga Hill and
Formiga Home 0.67.9 still work with it, and a colony saved by 0.67.9 or 0.67.10 opens as before.

### Changed

- Battle contract version 4: each match played as a trio says which three played, so a trio whose
  members changed during one Battle session keeps every lineup that played as one of its earlier
  lineups, not just the three it had when Battle opened. A result from a version 3 Battle is kept
  as before, and a version 3 Desktop reads a version 4 result, leaving out only who played.

### Fixed

- A new look from Formiga Farm is answered as kept only once the colony is written. One that
  arrived while the habitat editor was open or a companion was held was told it was kept though
  it was never saved; it now waits for Farm's next proposal, and stays Farm's draft if Farm
  closes first.
- The colony stays home when it cannot be saved leaving for Formiga Battle, as it does for a trip
  to Formiga Hill, rather than leaving and then coming back to an older save after a restart.
- Battle contract: a registry that retires a trio and names a new one keeps the new one whichever
  is listed first; a result whose friend match names one trio in its history line and credits
  another is refused; and a result with a notebook entry from a match against the visitors is
  written for a version 3 reader, so an older Desktop turns it away by its version.
- `formiga capture --binary` with a file that cannot be run, or one that never finishes, fails
  its capture step with the reason instead of ending in a traceback.
- Every download carries Formiga's MIT licence: inside the macOS app, and as License.txt on the
  disk image, in the portable Windows ZIP and beside the installed program.

## [0.67.10] - 2026-10-16

A patch to 0.67.9, released alongside Formiga Battle 0.67.10, which is built on it. Nothing a
companion app reads has changed: Battle contract version 3, travel version 5, household version 11
and save version 32 are as in 0.67.9, so Formiga Hill and Formiga Home 0.67.9 work with it as they
are, and a colony saved by 0.67.9 opens as before.

### Changed

- Playing Formiga Battle takes the colony there by train, as a trip to Formiga Hill does: the same
  train pulls in, everyone gets on, and Battle opens as it pulls away, so its first menu opens with
  them already riding. While Battle is open nobody is on the desktop, the world waits, and no trip
  or visit starts; when Battle closes the train brings everyone home to where they stood, and a
  roster Battle turned away is explained once they are. If Desktop stops while Battle is open, the
  next start keeps what the matches earned and brings the colony home by train.

## [0.67.9] - 2026-10-16

Released alongside Formiga Hill 0.67.9, Formiga Home 0.67.9 and Formiga Battle 0.67.9, which are
built on it. Travel version 5 and household version 11 are unchanged, so Formiga Hill and Formiga
Home 0.67.8 work with it as they are. Battle contract version 3 is new, and Formiga Battle 0.67.9
needs it. Save version 32 is new: a colony this release has saved does not open in an earlier
Formiga.

### Added

- Save version 32 and Battle contract version 3: the colony keeps Formiga Battle's Handler card
  (the name the player signs, an optional club, and a pennant chosen from Battle's own shapes,
  colours, symbols and trims) and up to twelve named trios of its companions, retired ones
  included. Each trio keeps its own record, matches against friends and against the visitors
  apart, with its wins toward each cup. A trio's members can change: its record carries on, and
  the three it had before are kept with when they stopped playing together, so a past match is
  never credited to someone who was not there. Desktop keeps what Battle says of the Handler and
  trios before the session's matches, by the contract's own rule, so a match played as a trio
  named that session counts for it, and editing a trio never changes what it has done. A friend
  match's history line also keeps the trio it was played as and the other Handler's trio and
  pennant. A colony this release has saved does not open in an earlier Formiga.
- Battle contract version 3 also lets a match against the visitors write the Handler's Notebook,
  as a friend match does: what each of the three was seen to do, and its moments. Before, only
  matches with friends filled it in, so most players never saw it.

### Changed

- The updater makes every request, and follows every redirect, over HTTPS only.
- rustls is updated to 0.23.46, which closes four advisories.
- A Formiga Battle record that grows past its limits keeps the newest cups and unlocks, as the
  colony does, instead of losing every match in it. A Battle acknowledgement whose version is not
  plain text is refused when it is read, so it can't put hidden or very long text in a dialog.
- A visit to a Formiga Home older than household version 8 no longer erases which residents the
  owner keeps out of the house.
- When the colony can't be saved, Desktop takes back a look from Formiga Farm and leaves it
  unanswered, so Farm keeps it as a draft and offers it again, instead of saying it was kept.
- The README's status table lists Hill, Home and Battle as previews and Farm as not yet released,
  and the workspace is described as the nine crates it is.

### Toolkit

- `devtools/formiga capture` can picture Formiga Battle, and `--binary` pictures an installed app.
- `formiga uses` no longer lists another item's line as a place to change when two items share a
  label.

## [0.67.8] - 2026-10-15

Released alongside Formiga Hill 0.67.8, Formiga Home 0.67.8 and the first downloadable Formiga
Battle 0.67.8, which are built on it. Household version 11 adds only Formiga Battle's keepsakes to
what a home is offered, so Formiga Home 0.67.7 still works with it and shows them on plain cards.
Travel version 5 is unchanged, so Formiga Hill 0.67.7 works with it as it is. Save version 31 is
new: a colony this release has saved does not open in an earlier Formiga.

### Added

- The village stands on a shallow strip of grass seen a little from above, with a trodden path
  along it, a path back to every door, small pale bushes beyond it, and grass and flowers along
  its front edge over the nearer houses' feet. The houses stand at different depths on it — the
  colony house at the front and the cottages taking turns further back and nearer — and a house
  further back is drawn a little higher and a little paler. The village is as wide as before, and
  a house set furthest back stands eight shelter pixels higher than it did.
- Save version 30: where each house stands front to back, chosen on the Home page for the picked
  house from Front, Near, Middle, Far and Back (or with the up and down arrow keys in Arrange
  mode), and given back its own place with "Its own place". It can be undone, follows the house
  along the row and to a replacement, and is cleared by putting the village back. A colony this
  release has saved does not open in an earlier Formiga.
- `formiga-battle-contract`, the roster contract with Formiga Battle, adopted from Battle as
  version 1 with golden fixtures: every companion as a trip to Formiga Hill carries it, with the
  leanings it has learned, and Battle's answer. Battle's own rules stay Battle's.
- With Formiga Battle installed, the tray offers "Play Formiga Battle…": Battle is handed a copy of
  the colony's roster and everyone goes on living on the desktop, so a match never waits for a
  trip or a visit, nor they for it. A refusal is said in Battle's own words. Nothing comes back
  from a match yet, so the save is unchanged.
- `formiga-battle-stub`, a stand-in for Battle, and end-to-end tests of a session against it.
- What a match in Formiga Battle earns is the colony's (save version 31, contract version 2): the
  colony's Battle record (Open Circuit points, match history, notebook, cup wins and unlocks) is
  kept in the colony and handed to Battle with every roster, and when Battle closes each match it
  played is kept once, by its id, with its line in the journal and any keepsake Desktop knows (a
  trophy and a medal for each of the Backyard, Woodland, Millpond and Sandy Cove Cups). A colony
  saved by this version does not open in an earlier Formiga.
- Household version 11: Formiga Home is offered the colony's keepsakes from Formiga Battle to show.
  An older Home shows them on their cards.

## [0.67.7] - 2026-10-15

Released alongside Formiga Hill 0.67.7 and Formiga Home 0.67.7, which are built on it and draw the
redrawn finds and wearables too. Household version 10 adds only the optional projects a home
keeps, so Formiga Home 0.67.6 works with it as it is and the projects a newer Home made are kept
as they were. Travel version 5 and save version 29 are unchanged, so Formiga Hill 0.67.6 works
with it as it is. A colony this release has saved still opens in Formiga 0.67.6.

### Added

- Household version 10: a home may keep its household's projects, each with the stages finished
  and when, and a few counts of what has happened at home for them to count towards. Formiga Home
  makes and reads them; Desktop keeps them in `home/state.json` with the rest of the home, and
  keeps them as they were when a Home that predates them answers a visit. Nothing in the colony
  file changes.

### Changed

- Every find and everything a companion wears is redrawn to be told apart at a glance. Each is
  painted in what it is made of — acorns are brown, clover green, buckles brass, teacups china —
  with three or four tones of shade lit from the upper left; only what is dyed, painted or
  printed (ribbons, buttons, wool, cloth) keeps the colony's own colour, still chosen to stand
  clear of every coat. The 160 finds keep their 16-pixel cells and the wearables the companions'
  own pixel size, so nothing is drawn finer or blurrier than the companion holding it. The first
  sixteen finds, once drawn by hand in code, are grids like the rest.
- The wardrobe pictures each thing to wear beside its name, as it would sit on that companion,
  and shows the companion trying something on larger, standing at half as large again as the
  other poses. The Collection draws its finds crisply, at a whole number of points to the pixel
  (they were stretched by a quarter, which blurred them), and shows a find large beside what is
  known about it while the pointer rests on it.
- The notebook's longest pages open on what matters most and a short list of the rest. Your
  colony shows the companion, its traits and its tally, then a line for each of its notes, name,
  wardrobe, sharing, keeping, how everyone gets along, and the collection; Home & keepsakes keeps
  the village at the top; Preferences keeps a quiet moment; About keeps the colophon. Each line
  says how its section stands ("Wearing a paper crown", "Formiga 0.67.7 is available"), and
  choosing one opens it alone under a way back to the page, which Escape takes too. Coming back
  finds the page where it was scrolled, with the section just read marked, and each section keeps
  its own place. The tour opens whichever section it is pointing at.
- The tiles for putting gardens, spots and ornaments down grow with the notebook's text, so a
  name in large text still fits under its picture instead of running into it.
- What is written on the notebook's pages sits on its ruled lines: page names and section
  labels, every moment in the Journal with its time and its pin, a companion's name, nature and
  ways beside its portrait, and the preferences' checkboxes, each line of text resting on a rule
  however it wraps. Cards are pinned over the lines, and whatever follows one goes on the first
  line clear of it. The lines are a little closer (24 points apart at 100% text, growing with the
  text), and a moment new since the Journal was last read is run over with a highlighter.

### Fixed

- The notebook's ruled lines scroll with the page's writing. They were painted on the window, so
  a scrolled page slid its words across lines that stayed put; now a line stays under whatever it
  was under, and the lines run on from the top of the page once its heading has scrolled away.
- Quieter text reads easily in both themes: secondary text is darker by daylight and lighter after
  dark (better than 4.5:1 on the page, a card or a chosen row), small print is a step under body
  text rather than two, and the tabs of pages already turned past are lettered at about 6:1 on
  their leather instead of 2.5:1 by daylight and 2:1 after dark.

## [0.67.6] - 2026-10-12

Released alongside the first preview of Formiga Farm (0.1.0), which is offered from its own GitHub
page. Travel version 5 and household version 9 add only Echo Fox Mode's optional `echo_fox`, so
Formiga Hill 0.67.5 and Formiga Home 0.67.5 work with it as they are: they show a reshaped
companion as the companion nearest it, and a fox as the companion it stands in for. Save version 29
is new; an earlier Formiga does not open a colony this one has saved.

### Added

- Room for a companion reshaped in Formiga Farm on one of seven new body plans: compact, large and
  tall four-legged bodies, an upright body, a floater, a crawler and a percher. Save version 29
  keeps the form beside the companion recipe nearest it, and every creature drawn from a recipe or
  its genes is written exactly as before. A reshaped companion is drawn as itself everywhere a
  companion is, with its every expression and whatever it wears, and as the nearest companion by
  anything that cannot draw the new bodies, such as an earlier Formiga Hill or Home or a share code.
  `formiga-tools forms-sheet` draws every new body in the poses it is seen in most.
- A reshaped companion is painted finer on the desktop, as Formiga Farm paints it: the same pixel
  art and the same shapes in the same places, with smaller steps in its curves, three tones of
  shade, and its face redrawn larger with rounded corners, as finely as the overlay draws it at the
  companion size (up to four pixels to each; on a Retina Mac, three at Medium and two at Large).
  Companions drawn from a recipe are drawn exactly as before.
- `formiga-farm-contract`, the agreement with Formiga Farm, adopted with its golden fixtures
  unchanged: what a session opens on, a design Farm proposes and what it is for, and Desktop's
  verdict on each. Desktop keeps a proposal only through `accept_proposal`, which refuses anything
  from another session, out of range, made from a look the creature no longer has, or for a
  creature that is away, and `apply_design`, which changes how a creature looks and nothing else.
  It is built on the rulebook, as Hill's and Home's contracts are.
- A companion can be reshaped in Formiga Farm, and a new one drawn there, once Farm is installed:
  a companion's page in the notebook offers "Reshape in Formiga Farm", and the studio "Draw one in
  Formiga Farm". The companion goes on living on the desktop meanwhile. Each look the owner applies
  in Farm is kept at once, noted in the journal and saved, while its name, ways, friends and
  history stay its own; a new companion's design comes back to the studio as a sketch to adopt.
  Anything Farm sends that does not check out changes nothing, and a companion away in Formiga
  Hill or Formiga Home is reshaped once it is back. `formiga-farm-stub` stands in for Farm while
  developing.
- Echo Fox Mode, an easter egg on the notebook's last page: a click on the colophon's title turns
  every companion into the Echo Fox, and another brings them back, as does the next start. The fox
  is one hand-drawn picture (`renderer/fox.rs`), cut into a tail, a head with its ears, a body, two
  feet and two forepaws, and moved through every clip and gesture by the same poses and paw
  placements a companion's body uses, with its own face in the face frame. Every fox is the same
  fox; names, traits, memories and looks are untouched, and nothing about the mode is saved.
  Travel version 5 carries `echo_fox` on a traveler's look and household version 9 writes its
  residents in it, so a fox visiting a Formiga Hill or Home built on this release is a fox there
  too. `formiga-tools fox-sheet` draws the fox through every clip and every face.

## [0.67.5] - 2026-10-08

Released together with Formiga Hill 0.67.5 and Formiga Home 0.67.5. Travel version 4 is unchanged.
Household version 8 is new, and Formiga Home 0.67.5 uses it; a house opened by an older Home works
as before.

### Added

- Household version 8: Formiga Home can say who is in the house while it is open
  (`indoors.json`, offered by the `indoors` capability), and a home remembers which residents its
  owner keeps out on the desktop (`stays_out`). Desktop follows it: whoever Home does not have in
  the house just now, a resident sent out or a friend not yet come over, lives on the desktop as
  usual, and goes indoors again when Home says so. An older Home has everyone in, as before. Every
  earlier version's golden fixtures read and write as they did.

### Changed

- `formiga-core`'s `model.rs` is split into sixteen topic files under `model/`, and the tools'
  `main.rs` into a module per kind of sheet or image. Every public item resolves under the same
  path as before, such as `formiga_core::Name`, so Formiga Hill, Home and Farm build unchanged, and
  every review sheet matches byte for byte. Nothing an owner sees changes.

### Fixed

- The train reads as one piece at the station and on the desktop. The engine's side tank now runs
  up to the smokebox, so no strip of boiler shows between them, and the smokebox comes down to the
  running plate instead of stopping short of it. The coaches' doors and ends are lined in cream
  above the waist and maroon below, so no dark line runs up through the cream.

## [0.67.3] - 2026-10-06

Released together with Formiga Hill 0.67.3 and Formiga Home 0.67.3, which take its version number
from here on. Travel version 4 and household version 7 are unchanged.

### Added

- `formiga-expansion-rulebook`, what every visit to a companion app is made of: the session's
  identifier, documents bounded, version-checked and written whole, text made safe, and an app's
  reasons for turning a visit away. `formiga-travel` and `formiga-home-contract` are built on it
  and re-export what they used to define, under the same names; nothing either writes changes by
  a byte, and both contracts' golden fixtures read and write as before. Nothing an owner sees
  changes.
- `formiga_art::paint`, the painting helpers Formiga Hill and Formiga Home each kept a copy of,
  exactly as Formiga Home draws with them, with Formiga Hill's `bevel`.

### Changed

- Formiga Hill and Formiga Home are found, started, waited on and their visits' files kept through
  one slot that any companion app fills in with its names, its folder and the words it is spoken
  of in. Every message about either app, the tray, and every file a visit writes are unchanged, so
  a trip or a house visit an earlier Desktop left open is finished as before.
- The tray's items for Formiga Hill and Formiga Home, and the rule that a companion is away in one
  companion app at a time, come from the same list of apps. The tray reads as before, and the
  colony still cannot leave for the Hill while a house is open, nor a house open while it is away.

### Fixed

- `AnimationSpec::frame_at` counts frames past 255, so a looping clip asked for long after it began
  keeps playing instead of standing still on one frame (a 3 fps idle stopped after 85 seconds).
  Desktop's own companions were never affected, since their looping frames come from their own
  timing. Formiga Home draws its residents with `frame_at`.

## [0.67.1] - 2026-10-06

### Fixed

- A companion no longer half disappears at the edge of a display, or pokes out past the side of
  the area it is allowed. Every wall stopped a companion's feet 8 points from the edge, but its
  frame is 48 pixels times the size setting wide, and each display's overlay draws only the
  companions standing on it, so whatever reached past a seam was drawn nowhere and whatever
  reached past the side of an allowed region was drawn where it was not wanted. Now the sides of
  each display and of each allowed region keep a companion's whole body inside, measured in that
  display's own points, so mixed scaling such as a 125% laptop beside a 100% monitor is handled.
  A region narrower than a companion has a single place to stand, in its middle. The same walls
  apply to walking, landing after a toss or a drop, window ledges that run past a display's side,
  journeys across displays, and the way to a wonder.

## [0.67.0] - 2026-10-06

### Added

- **Visits to Formiga Home.** Formiga Home is a separate app, and Formiga gains no dependency on
  it: without it installed no house can be clicked and nothing mentions it. With it installed,
  clicking a house brings up the house's own menu, as clicking a companion does, and **look
  inside** opens the house in Formiga Home. The household that lives there, and perhaps a close
  friend or two from another house, go indoors while the rest of the colony carries on, and come
  back out where they went in when the house closes. The way the rooms were arranged is kept for
  next time, and the journal notes the visit in Formiga's own words. A picked house on the Home
  page has an **Open in Formiga Home** button too, and while a house is open the tray offers to
  bring its household back.
- The household always comes back out. Formiga Home missing, refusing, crashing or closing early,
  and Formiga itself being closed mid-visit, all end with everyone back out and the rooms as last
  kept. Only the house that was opened can change, and only as the household contract allows.
- `formiga-home-contract`, the versioned contract the two apps share, now lives in Formiga's own
  workspace beside `formiga-travel`, adopted unchanged from Formiga Home with every version's
  fixtures, and Formiga Home builds against it by this release's tag.
- **Four more souvenirs from Formiga Hill**, all from its Fairground: the rosette from the sack
  race, the little brass bell from the high striker, the teddy from the hoopla stall and the knot
  of rope from the tug-of-war. They come home to the Journal's Souvenirs like the rest, drawn as
  Formiga Hill draws them.

### Changed

- The travel snapshot is **version 4**: it lists all eleven souvenirs Formiga keeps. Every
  Formiga Hill still reads it.
- The household contract is **version 7**, its residents written in travel version 4. Formiga
  Home builds that read version 6 still read it.
- Save version **28** adds the Fairground's souvenirs and the journal moment for time spent inside
  a house; a version 27 colony opens unchanged.

## [0.66.6] - 2026-10-03

### Added

- **Souvenirs from Formiga Hill.** Anything the colony is given to keep at Formiga Hill — a
  gingham ribbon from a picnic, a ticket from the Fairground — now comes home with it, and the
  Journal page shows each under **Souvenirs** with the day it came home, drawn exactly as Formiga
  Hill draws it in its station's display case. Souvenirs are there to look at and nothing more:
  they hang in no tree, are worn by nobody, write no journal moment and change nothing about the
  colony. Each comes home once, and the Journal has no Souvenirs at all until the first one has.
- Formiga keeps seven of Formiga Hill's souvenirs by Formiga Hill's own names for them, with its
  own words for each. One brought home on a trip that ended early, or kept before this version,
  comes home on the next trip; one this version does not know is set aside.

### Changed

- The travel snapshot is **version 3**: it lists the souvenirs Formiga keeps — the same list for
  every colony, saying nothing about which it already has — and offers to keep them. Formiga Hill
  builds that read versions 1 and 2 still read it, and bring no souvenirs home.
- Save version **27** adds the souvenirs that have come home and when; a version 26 colony opens
  unchanged, having brought none home.

## [0.66.5] - 2026-10-03

### Changed

- The train is **Formiga Hill's own**: a green tank engine lined in gold and two coaches in cream
  over maroon, drawn to the same design and the same size against the companions as at the Hill's
  station, so the train that leaves the desktop is the one that arrives there. It was a train in
  the village's colours with a carriage for every two travellers.
- The train always runs **left to right**, engine first, as Formiga Hill's own train does. Leaving
  the desktop it used to run the other way, so the colony seemed to turn round between leaving
  and arriving.
- The travel snapshot is **version 2**: each companion's traits also travel by identifier
  (`brave`, `night_owl`), so Formiga Hill's stories can choose companions by trait however
  Formiga words them. Formiga Hill builds that read version 1 still read it, and a trait a reader
  does not know is read as unknown rather than refused.
- If Formiga ever draws a companion in a way an older Formiga Hill cannot, the snapshot asks for
  the newer reader and the trip is turned away with that reason before the colony leaves, rather
  than Formiga Hill calling the colony damaged. Every companion drawn so far can travel to any
  Formiga Hill.

## [0.66.4] - 2026-10-02

### Added

- **Trips to Formiga Hill.** Formiga Hill is a separate app, and Formiga gains no dependency on it:
  without it installed nothing here shows. With it installed, the tray offers **Go to Formiga
  Hill…** — a little train in the village's colours pulls in, everyone gets on, and Formiga Hill
  opens as it pulls away. While the colony is away nothing of it is drawn and the world holds
  still; **Bring the colony home** calls it back at any time. Coming home, everyone gets off and
  walks back to exactly where they stood, and the journal notes the trip.
- The colony always comes home. Formiga Hill missing, refusing, crashing or closing early, and
  Formiga itself being closed mid-trip, all end with the colony home as it left; Formiga never
  waits on Formiga Hill to show it again.
- `formiga-travel`, the versioned contract the two apps share: a deliberate projection of the
  colony that carries no seed and nothing about the desktop, bounded and sanitized documents, a
  receipt Formiga applies only as far as an allowlist goes (a counted trip and a journal line in its
  own words), and golden fixtures for version 1. `formiga-hill-stub` stands in for Formiga Hill in
  development and tests, and `formiga-tools train-sheet` draws the train for review.

### Changed

- Save version 26 adds the trip count, the last trip, and the journal moment for coming home. A
  version 25 colony opens unchanged, having been nowhere.

## [0.66.3] - 2026-10-02

### Added

- **Today, compared.** The Today page compares today with the rest of the week in a few lines, each
  printed with the counts it rests on: two companions who sought each other out, or one who kept
  going looking for another; a first sit up on a roof this week; a garden patch that came round to
  its third or fourth stage today; more time at home, or more play, than the whole of yesterday.
  They come from a small **day book** the colony now keeps: for each of its last eight local days,
  how long the houses were out, who sat up on a roof, and what each pair did together. Nothing is
  compared with a day before the book began counting, so an upgraded colony has no yesterday until
  tomorrow.
- **Undo, several steps back.** The notebook keeps the last eight changes to who lives here and how
  the village is laid out, and takes them back newest first; the undo button says on hover how many
  more are behind it. They are still kept only while Formiga runs. A companion brought back by undo
  now returns with its shared history — the pair tallies and the day book's counts — as well as its
  bonds.
- **Saying what a change will do.** A change that alters what the companions do now says so once, in
  the footer, in the notebook's words: a new roaming leaning ("Moss will now wander farther from
  home"), a weekly routine saved ("Relax begins at 22:00 today · until then, the preferences stay as
  they are") or resumed, a routine kept from the current preferences, a quiet while ("Everyone is
  heading home to settle until 22:05"), a spot or a garden put out or put away, and the village
  moved to another corner or display.
- **Long simulated runs.** `formiga-tools soak` lives many randomized colonies through days of
  sessions and gaps — displays plugged in, unplugged and rescaled, windows moving, preferences and
  weekly routines, changes made and undone, companions carried, tossed and offered things, the
  colony written and read back as a relaunch would, and damaged files — and checks what must always
  hold. A new `soak` workflow runs 1,500 colonies of three simulated days each, in each of three
  time zones, every night, and keeps the save of any colony that fails so it can be replayed.

### Fixed

- **Frozen, then a jump, in the village.** A resident setting off from rest at home — often to step
  out of somebody's way — was drawn on its resting schedule, two frames a second, until the next of
  those came round: it walked up to half a second unseen, and seemed to freeze and then reappear up
  to half its own width along. Frames now follow a colony that starts moving from its first step.
  Measured over ten display setups and fifteen simulated hours, the most anyone moves between two
  frames fell from 26 points to under 9.
- **A drop off the roof.** A resident sitting up on its roof whose sit was cut short — the houses
  going, a shared moment, an offer, the village rearranged, the colony paused — was set down on the
  ground between two frames, a fall of up to 145 points. It now hops down the way it went up; a
  paused colony keeps it up there until it carries on.
- **Catching a throw.** A companion caught in mid-air snapped back to where it had been thrown
  from, then hung that far from the cursor for the whole carry. It is now held where it was caught,
  under the cursor, and let go without a throw comes down from there.
- **Nowhere on screen.** A colony opened on a smaller arrangement of displays than it was closed on
  left anyone standing where no display reaches there for as long as it stayed paused; a companion
  brought back by undo returned to where it last stood, even on a display unplugged since; a wonder
  out when the displays changed stayed where they had been, holding its players with it; and at
  home a wonder could choose a resident still on its way home from another display and send it
  running at the village floor's height, below the display it was on. Each now ends on a display.
- **The same colony after a relaunch.** Opening a colony could give a mini a different grown-up
  every time, and put its pair tallies in another order; minis keep their own grown-up, and tallies
  are kept in pair order throughout.
- **Damaged colony files.** A file damaged in certain ways opened with a nameless companion,
  companions repeated past six, a routine table claiming more than it holds, or a number too large
  for any field. Each is now repaired, or refused as damaged so the backup is used. A restore from a
  file that is not a whole colony was explained as "larger than any colony file can be"; it now
  says what is missing.

### Changed

- **Save version 25**, which adds the day book. Older builds refuse a colony that has kept one. A
  copy of the development Mac's five-companion colony migrated with nothing changed but its version,
  lived an hour with its day book counting, and was written and read back.
- **A stronger boundary around saves.** A colony file is read as plain JSON, brought forward one
  version at a time by a table holding exactly one step per version, parsed into the current shape,
  and validated: every limit, reference and schedule the running colony relies on is enforced in one
  place, and a colony is opened from nothing else. A restored backup that is not a whole colony is
  refused with the reason.
- **Notebook pages keep their own state.** Today, the Journal, Your colony, the Studio, Home, and the
  recovery cards each keep and draw their own state, and share only the portraits, the sheet of
  finds, the tour and the footer. Nothing looks different.
- **Design values in one place.** How often, how long, how far and how likely, for wonders, finds,
  roaming, village life, visits, offers and the notebook's observations, live in
  `formiga_core::tuning`, grouped by feature. The colony behaves exactly as before.
- **Measured:** the owner's colony on 0.66.1, sampled for ten minutes with the menu closed, ran at
  2.71% CPU and 61 MB resident with an energy impact of 2.51 — the first energy figure from the
  procedure's own sample (`docs/PERFORMANCE.md`). `World::tick` costs the same as in 0.66.1 within
  the noise of `tick-bench`.
- **Windows 11 has been used by hand**, with several displays, and the README and test matrix say
  so. Known gaps and the remaining hands-on checks are tracked as GitHub issues, with the labels
  `native-qa`, `simulation`, `notebook`, `accessibility`, `performance` and `polish`.

## [0.66.1] - 2026-10-01

### Changed

- The tiny bike is now a **leaf sled**: a big leaf with its tip rolled up at the front, sat in and
  scooted along by paw and back again, in place of a bike that did not belong in a garden. A colony
  that found the bike has found the sled, and its count of goes carries over. The pedalling pose
  is now a scoot, sat low with one paw pushing at the ground and then the other.
- At the **stump table** the players sit on their own stools out beside it, low, rather than
  perched in front of it with the table hidden behind them, so the table and the cards on it stay
  in view; the stools are bigger to match.
- The **fountain** is drawn with depth: a round basin seen a little from above, its front wall in
  courses of stone lit from the left, water lying inside the rim with rings spreading over it, a
  column up to a bowl, and two streams curving back down into the basin. It plays in six frames
  and splashes in six more, throwing water out over the rim.

### Fixed

- The **colony portrait** came out a whole size smaller for some colonies in 0.66.0: it scales the
  row to the largest whole size that fits, and the livelier greeting it shows is a pixel or two
  wider. The row is sized from everyone standing plainly again, and drawn greeting at that size.
- The documentation's review sheets, cards and previews are drawn again from the current art.
  Several had not been, because a check meant to keep unchanged images untouched compared only
  their transparency.

## [0.66.0] - 2026-10-01

### Added

- **Wonders.** Every ten to twenty minutes of visible time something to play on turns up for a
  little while — a little chair, a tiny bike, a fountain, a tightrope, a stump table, an arrow sign,
  a hammock, a stack of books or a seesaw — somewhere a companion can get to: along the floor or the
  window it is on, down on the floor below, or up on a window it climbs to. While the houses are out
  it only ever turns up on the village's own ground. Whoever it turned up for goes straight over,
  and a wonder for two sends both at once. Each has its own play: sitting back and swinging feet,
  pedalling out and back, splashing, crossing the rope with a wobble in the middle while a friend
  watches, cards at the stump, spinning the sign and pointing where it stops, a doze in the
  hammock, reading on top of the books while a friend peeks round them, going up and down on the
  seesaw. Picking a player up, on the way or mid-play, sends the wonder away.
- The first of each kind is marvelled at, written in the journal, and kept on the notebook's new
  **Wonders** page with who found it, when, and how many goes the colony has had on it since. That
  is all that is kept: a wonder is never stored, placed or shown anywhere else.
- Two new poses, **sitting** and **pedalling**, for every body, and hops on and off whatever a
  companion sits on, with a crouch to get ready.
- `formiga-tools wonder-sheet` draws every wonder and companions playing on it through its script;
  `formiga-tools motion-sheet` draws every body's walk, run, rest, meal and sleep loops frame by
  frame.

### Changed

- **A few finds a day.** A colony now finds one to five trinkets a day, three on average, however
  many companions it has — on the desktop and at home alike — where it used to find a few an hour.
- **Walking reads as walking.** Every walk and run took its stride from a pattern that repeated a
  step where the loop came round, a hitch once a second, and on the modular bodies barely moved the
  feet. Each body now walks the way it is drawn: the family bodies swing their legs past each
  other, the modular ones step out one foot then the other and rise and land with each step, and
  four-pawed ones still lift one paw at a time.
- Livelier small loops: a wiggle and a wagging tail for a hello or a pet, a nibbling lean over a
  meal, a visible breath while asleep, and a crouch before lying down.
- The village's **bench and swing** are sat on, the **hammock** lain in at the cloth's own height,
  and the **book nook** sat beside with a book, instead of each being stood at.
- The **menu bar and tray icon** is the app's own icon, with its small dot for news.
- Save version 24. Older builds refuse a colony that has found wonders or counted its finds today.

## [0.65.0] - 2026-10-01

### Added

- The notebook opens on a new first page, **Today**: what is new since the journal was last read,
  "Today in your colony", what each companion is doing right now, the last seven days counted by
  kind with the week's milestones, what the notebook has observed, and the last warm moment each
  pair shared in the past fortnight. A colony under a day old is welcomed first, with the three
  things to try on the desktop, and every section says what will appear in it rather than standing
  empty.
- **Observations**, on the Today page and on each companion's own page: patterns the colony's own
  records show, each printed with the counts it rests on — a companion that keeps to high places,
  rides windows, finds the most, sleeps soundly, keeps to one corner of a display or plays the most;
  the pair that keeps seeking each other out, one that follows another around, and the pairs that
  nap, play, squabble or share finds the most; and regular visitors. Below its threshold, or tied
  for the most, nothing is said, and only the standout pair is named for each kind.
- Each pair keeps a **tally** of what it is seen doing together: calm spells, greetings, naps side
  by side, games, finds brought over, squabbles, how often each went looking for the other of its
  own accord, and the last warm moment they shared. A companion's page says when it grew close to
  its closest friend, as the journal has it, and the last thing they did together.
- The journal can be **searched** (⌘F or Ctrl+F) and filtered by kind of moment as well as by
  companion, and says how much of it is showing. A **Milestones** card gathers its arrivals,
  friendships and first visits, which are now set a little stronger in the log.
- **A returning visitor** is written down as coming back, and which visit it is; the residents who
  met it before wave and say hello instead of eyeing a stranger, while anyone who hatched since
  greets it as the stranger it is to them. The guest book says how many visits each visitor has in
  it, and the visiting card when a guest was last here.
- **A quiet sign of news.** While something noteworthy in the journal — an arrival, a friendship, a
  new preference or habit, a visit — has not been read, the Today and Journal tabs carry a dot and
  the tray icon a small one in its corner. No sound, no count, nothing on the desktop; reading the
  Today page or the Journal clears it, and what was new stays highlighted while you read.
- The notebook **remembers where its window was** — position, size and whether it was zoomed — and
  opens there again, or centred on the main display if that spot is no longer on any screen.
- **Keyboard and screen readers.** ⌘1–⌘9 turn to a page (Ctrl on Windows), ⌘[ and ⌘] to the page
  before and after, and ⌘W closes the notebook; every tab can be reached with Tab and turned to with
  Enter or Space, shows a focus ring, and is named with its page number; the Collection's finds, the
  pins and the Home page's shelves are named and ringed the same way, and each application rule's
  checkbox is labelled with its application rather than left blank. egui's AccessKit support
  is switched on for the notebook, so screen readers are offered its controls; it has not yet been
  checked by hand with VoiceOver or Narrator.
- An About Formiga item in the tray menu, and a colophon on the About page with the build, the
  privacy promise, updates, and where everything is kept.
- `formiga-tools decoration-sheet`: every house decoration on its own, on a cottage of each type,
  and the four that light up, lit.

### Changed

- **The houses are a fifth larger** — half as large again as before 0.61.0 — beside the same
  companions: the colony house draws at 36 twenty-fourths and a cottage at 30, the village atlas's
  cells are 96 pixels, and the footprints are 84 and 68. A full village of six measures 539 shelter
  pixels instead of 465; the keepsake trees keep their size and still stand in front of the end
  houses. Roofs are a fifth higher, and companions still sit right on them.
- **Every decoration is redrawn**, about twice the size, as one solid shape ringed with an outline,
  so each reads at desktop scale as what it is: a four-pointed star, a weather vane with its arrow
  and fletched tail, a pennant flying in two stripes, a round bird with its beak, a pinwheel's four
  sails, bunting in three colours, fairy lights and paper lanterns that glow after dark, a wind
  chime, a leaf garland, a wreath with a bow, a planter box in flower, ivy climbing from the ground,
  a hanging sign with a painted heart, a bracket lamp, a clock, a birdhouse on its post, a lucky
  horseshoe, a letterbox with its flag up, a doorstone, a woodpile, a watering can, a pair of
  wellingtons, a rain barrel, a tall flower, a potted plant, a ribbed pumpkin, a pair of mushrooms
  and a post lantern. Wall pieces sit between the wall's edge and the door and never cover it;
  ground pieces stand half in front of the house's corners. Every colony's choices hang exactly
  where they did.
- The colony card and postcards keep the scale they drew a village at, so their houses are a fifth
  taller too.
- Applying preferences says what will change on the desktop ("they'll keep off window ledges and
  come down"), the footer names what is waiting to be applied, and a quiet moment and a roaming
  leaning say what they mean when they are set. The behaviour checkboxes, saved routines and update
  checks explain themselves on hover.
- Errors say what to do. A share code that will not read says which way it is wrong — part missing,
  a character no code uses, a typo, or a code from a newer Formiga; a picture says whether it is too
  large, not a PNG or JPEG, or damaged; an export says whether it was refused permission, the disk
  is full, or the folder has gone; a backup says whether it is from a newer Formiga or not a colony
  at all; an update says whether GitHub could not be reached, the download did not check out, or it
  would not open. A failure you caused by asking for something — an export, a restore, opening an
  update — is also shown in a native dialog; background failures stay on the About page.
- The tour is nineteen steps and starts on the Today page.
- The Journal, Collection and Guest Book say what will appear in them, and how, while they are empty.
- The journal holds on to the colony's milestones: when it is full, an everyday moment rolls out
  before an arrival, a friendship or a first visit does, up to 24 of them, inside its 64.

### Fixed

- A colony that cannot be saved — a full disk, a folder made read-only — no longer fails quietly.
  It carries on, keeps trying at every checkpoint, says so in the tray icon's tooltip, and shows a
  calm card on every page of the notebook with the reason, Try again now, a way to export the
  colony elsewhere, and the logs, until a save works and the notebook says it is saving again.
- Recovery from a colony that could not be read now says first that nothing has been lost, and
  lays out the two choices.
- A doorway test sampled the cell as it was before 0.61.0, so it could no longer fail; it reads the
  real doorway again.

### Compatibility

- Save version 23 adds the pair tallies, the journal's read marker and the return-visit moment. A
  colony from an earlier release keeps every companion, bond, journal moment, visitor and house
  exactly as it was; every pair's tally starts at nothing, since nothing was counted before, and the
  journal counts as read up to its newest moment. An older build refuses a version 23 colony rather
  than dropping what it does not know.
- The village is fitted to the room above the ground by how tall its houses are drawn, 80 pixels,
  rather than by their 96-pixel cell, so a band along the bottom of a display that held the village
  before still holds it.
- On a display too narrow for every house laid out comfortably, the village is laid out snug: the
  colony house tucks into the corner, the outward keepsake tree gives up its ground, and the houses
  stand shoulder to shoulder on footprints only as wide as what is drawn on them. Every display and
  size shows at least as many houses as 0.64.0 did — without it, a full colony at the default size on
  a 1280- to 1440-point display at 100% would have lost a cottage — and a test holds it to 0.64.0's
  numbers.
- The notebook's window position is kept in `notebook-window.json`, not in the colony file, so a
  backup does not carry it to another computer.
- The notebook now includes egui-winit's AccessKit adapter, which does nothing until an assistive
  app asks.

### Measured

- A tick costs what it did in 0.64.0 (six creatures on a quiet desktop 3.1 µs against 3.4, at home
  4.0 against 4.1). As first written it was 12–15% dearer: the pair tallies lived inside the bond
  records every decision copies, and choosing the village's fit laid the whole walk out dozens of
  times a tick. Both were fixed before release, and tests now hold a bond record to 24 bytes and
  the quick fit check to placing every house.
- A presented frame costs the same, about 2.1 ms of process CPU. With the houses out, residents
  walk a little more of the time across the wider village — 68.7% of ticks against 65.3% for the
  owner's colony of five over twenty simulated minutes, about 5% more frames — and the
  documented method measured that colony at home at 2.96% average CPU and 64.0 MB resident.
- The village atlas is 1,032,192 bytes per display, from 716,800, and the app binary is 445 KB
  larger, most likely the AccessKit adapter.

## [0.64.0] - 2026-10-01

### Changed

- The settings window is a field notebook, after the "Researcher's journal" design in its ink on
  ruled paper direction, by day and after dark. The navigation rail is a leather cover with the
  notebook's name stitched on a patch and the eight pages' index tabs down its edge: the open
  page's tab is cut from the page and joined to it, the pages still to come are tabs of faint
  paper, and the pages already turned past are pressed into the leather and turn back when
  clicked. Each page is ruled paper with a margin line, a stepped edge, the binding's shade down
  its right side and its number at its foot, with the footer on the page below a dashed line.
- Every page is headed "Field notes · Nº 0X" with what kind of note it is — specimen register,
  sketchbook, the settlement, daily log, range survey, cover, conditions, colophon — and a line in
  a neutral, observing voice; the Your colony page counts its specimens and how many are napping.
  Section headings on the page are printed labels in spaced capitals.
- Buttons, fields, chips and checkboxes are square with a two-pixel plum outline, and cards and
  tally boxes have stepped corners; nothing in the window is rounded.
- Your colony numbers its specimens, labels a companion's entry "Specimen Nº" and its portrait
  "Fig. Nº", stacks each tally over its label, and gathers its favourite place and closest friend
  under Observations. The creature studio's candidates are takes under "Sketches", and Discover is
  its primary button. The journal is a log: a time, the moment, and Pin or Unpin at the end of the
  line, under printed day headings, with kept moments dated.
- The tour is a sticky note taped to the page, and it rings what it is pointing at in red dashes.
- The habitat map's sand and clay follow the window into charcoal.
- The notebook's stitching, ruling, dashes and stepped edges are drawn as a mesh per piece of the
  window rather than as hundreds of separate rectangles, which brings a frame of a page from 99 µs
  back to 71 µs on average (0.63.1's plainer window took 60 µs), and its labels share one size and
  its page names stop growing at 36 points, which keeps the window's font atlas at one megabyte at
  150% text rather than two.

### Added

- Turning to another page turns the page: the old page lifts away toward the binding, or back
  toward the cover, for 0.76 seconds, a single quad with its shadow. Under Reduce motion the page
  is simply there.
- A note tucked under the tabs jots down the colony's conditions: where it is out, who is up high
  or napping, how many specimens there are, and that all of it is on this computer. It is left off
  a cover too short to hold it.

## [0.63.1] - 2026-10-01

### Added

- Companions vary in size. Every adult has a stature from 85% to 115% of the average, drawn from a
  `creature-stature-v1` stream of its own seed: four in five within five points of the average,
  one in ten small and one in ten large. A mini is its parent's size scaled to its generation's
  share. The appearance stream still makes the size draw it always made, so nothing else a seed
  draws changes.
- The generation and cuteness sheets, and the creature studio's large preview, stand each companion
  beside the same village tree, so its size reads against something that never changes. The
  cuteness sheet's table gains a size column.

### Changed

- Save version 22 gives every companion already in a colony the size its seed gives it, and a mini
  of a companion adopted from a code its parent's size scaled down; nothing else changes.
- The modular renderer draws bodies up to 116% of the average size, a four-pawed body up to 110%.
  A large four-pawed body carries its head no further forward than before, so its face stays where
  the simulation spaces faces.

### Fixed

- A long curled or tufted tail on an original blob, a bobble tail tip on a long four-pawed body,
  and a large head with floppy ears could touch the edge of their frame, where the drawing is cut
  off or slid inward a pixel. Each now stops a pixel short of it, and a test keeps every body at the
  largest stature off the frame's outermost rows and columns.

## [0.63.0] - 2026-10-01

### Added

- Four details a companion can carry over its body: wing-nubs folded up off the shoulders (or the
  back of a four-pawed body), as a membrane or as feathers, in the accent colour; horns between the
  ears, short or swept back; a belly patch in a colour of its own; and a flame or a round bobble at
  the tip of a tapering tail. Each comes to about one new companion in eight on its own, leaning
  toward the archetypes it suits, from a `creature-details-v1` stream drawn after everything else,
  so the recipe under them is exactly the one 0.62's generator draws. A tip brings the tapering tail
  it sits on. A recipe never doubles a part it has: no wing-nubs on a winged body, no horns among
  antennae or sprouts, no tip on a classic tail. Minis keep their parent's details. Every part stays
  one connected shape with the face clear, inside the extents earlier parts already reach.
- The creature studio offers four takes on a picture — the closest, the cutest of the close ones,
  the closest on another body, and a wildcard in the picture's colours — and **Four more takes**
  to search again. The file's path is kept in memory only while those takes are on show.
- Version 5 seed codes, twenty-six groups long, carry a recipe with details; a code without details
  is written exactly as before. Save version 21 adds details and migrates nothing.

### Changed

- The picture reader reads colours by place. The coat is the commonest colour down the middle; a
  lighter colour down the lower middle is a belly; a colour of their own high on both sides are
  wings, whose colour becomes the accent; a small saturated patch out to a side or above, where a
  tail goes, is a tip; and narrow points over the head are pointed ears, or horns on a picture that
  already has wings or a tip. Candidates try each body the picture could be in turn, and are
  compared with the picture in each ninth of its box as well as overall.
- `formiga-tools cuteness-sheet` draws from the 0.63 generator by default; `--edition archetypes`
  draws what 0.62 made from the same seeds.

### Fixed

- A picture on a plain background whose subject touched the edge of the picture — a wingtip, a
  tail — was read with the background averaged into a pale grey, so white counted as part of the
  subject and became the coat. The background is now the commonest colour along the edges, filled
  in from them, so a white belly or the shine in an eye still counts as the subject.

### Removed

- Two functions nothing called, `FixedClock::set_utc` and `World::forget_last_edit`, and a copy of
  the colour conversions the generator already has.

## [0.62.5] - 2026-10-01

### Fixed

- Four-pawed companions look like they stand on four legs. A Critter or a Whelp, and any recipe
  with the four-pawed body, was drawn as a short round body with its head over the front of it and
  its legs in two pairs a pixel apart, so it read as a round creature on two stubby legs, and
  whatever it did with a paw it did with a long tube of an arm out of its side — out of its back
  end as well, for anything that took both. It now has a longer, lower body with its head held up
  off the chest, on four short legs shaped like a letter U and rounded off at the foot: the near
  pair in its coat colour and the far pair in shade, each far leg a step toward the head, as on a
  body turned a little toward whoever is looking, which is the way its face looks.
  - It does with one forepaw what another body does with a hand — a wave, a cheer, a reach,
    something to show — lifted a little forward and never above the chin, so the paw is seen under
    the face rather than drawn across it, and it stands on the other three while it does. A walk
    lifts one leg at a time.
  - Hanging from a window ledge or climbing one still takes both forepaws, which now go up the front
    and the back of the head so the face between them is clear.
  - Every other body is drawn exactly as before: every frame of the round, upright, winged and blob
    bodies is identical to 0.62.2's, and none of the owner's six companions is four-pawed.

### Changed

- Four paws read best small, so a new Critter or Whelp is never put up on stick legs and their big
  forked feet. It stands on round-ended legs, now and then tipped with accent nubs. Companions
  already in a colony keep the legs they have.

## [0.62.2] - 2026-09-30

### Fixed

- The creature studio's first look at a new companion is a friendly one. Its candidates were shown
  walking, and a walk wears the focused face: on the faces new companions have had since 0.62.0,
  that cut the top off each eye flat, which read as sunglasses or a glare over a straight mouth. The
  studio now shows a new face walking along pleased with itself — eyes open with their shine, a
  small smile, a beak tipped up — and then the wave it always ended on. Out on the desktop the
  focused look keeps its eyes open too, their shine moved ahead to where the walk is going, and a
  face whose mouth is a smile now smiles at rest instead of drawing a straight line. Companions from
  before 0.62.0 are drawn exactly as they were: every body frame and every face of the owner's six,
  and of the three reference creatures, is identical to 0.62.1's.
- Residents at home keep out of each other's faces. Nothing moves anybody aside while the colony is
  home, and the village's own ways let faces stay covered for long stretches: on the owner's colony
  of six, over forty simulated minutes at home, 208 times for more than five and a quarter seconds,
  1,607 seconds in all and the worst for 30.9. What did it, and what changed:
  - A stroll dawdled at its own slow pace past whoever stood at their place, and the places stand
    shoulder to shoulder, so a resident strolling home passed face after face for seconds each. A
    stroll now picks up to the ordinary walk while it goes past somebody and eases back once it is
    by, and anybody walking close behind somebody going the same way drops back to give them room.
  - Everybody's first stop is beside its own door, and neighbouring doors are less than a face
    apart: a mini stood exactly on its big version, and neighbours on each other. Whoever gets
    there first keeps the spot and the next stands a step further out, or goes straight to its own
    place, and a stop at a door or at the far end of a stroll ends as soon as somebody settles
    beside it.
  - A nap on a cushion or a turn in the garden could happen right beside somebody's place, for as
    long as it took, and a dropped snack was finished wherever it had rolled. Somebody busy now has
    the spot to themselves: a resident whose place is right beside it waits somewhere clear — often
    the busy one's own empty place — and comes back once they are done; nothing settles in front of
    somebody standing there; quiet moments start only at a resident's own place or door; a chore
    takes whichever side of the door is clear; and a snack that rolls away is chased and carried
    back to be finished.
  - Two companions placed exactly a face apart, as the village's places and every line-up are,
    could count as covering each other by a rounding error. They no longer do.

  Over the same forty minutes, faces stay covered past five and a quarter seconds 7 times, 44
  seconds in all, the worst for 7.5. Over six seeded colonies each of four and of six from both
  generators, eight minutes apiece, that went from 231–385 times a group, the worst 35–47 seconds,
  to 7–26, the worst 8.4–9.5, most of what is left being chores and passing. An afternoon at home
  has as many quiet moments and plans as before, and a tick at home costs about 0.3 µs more on
  `tick-bench`, nothing beside drawing a frame.

## [0.62.1] - 2026-09-30

### Fixed

- A face no longer stays behind another companion for long in a colony of the new companions. The
  ones 0.62.0 makes meet each other in ways the spacing rules had never been tried against, and the
  tests of those rules only ever drew the original generator's companions. Over ninety-six seeded
  colonies of four, six of the new generator's left a face covered past the five and a quarter
  seconds the rules allow, the worst for 10.85 seconds, and over thirty-two full colonies the worst
  ran to 18.00. Four things did it:
  - A game never gave way. A companion watching a game of tag stood over a player's face for as
    long as the game lasted, a dance kept a dancer over a sleeper that could only wriggle away, and a
    chase kept running through a bystander however it stepped aside, because nobody a scene held was
    ever asked to move. Now, once a face has been covered for two and a half seconds, a scene gives
    way for anybody but two of its own players still playing: the one it holds can be asked to step
    aside after anybody free and before a sleeper, and first if the face is still covered at three
    and three quarter seconds. A watcher stops watching, and a game is called off for everybody in
    it. In the crowded sessions the tests run, about one game in twelve ends this way.
  - A companion stepping out of the way of one on its way somewhere could step into its path, and a
    slow walker kept catching up with the companion that had just moved ahead of it. It now steps
    only to the side the other is leaving — judged by where it is walking, where it has set off for,
    or for a player in a game the way it is facing — and with nothing free there it stays put and
    lets the other go on.
  - Once a face had been covered for two and a half seconds, the resolver asked again while a step
    aside it had ordered was still under way, sending the mover somewhere else or the other
    companion off as well, and the two went after each other. A step aside is now waited out.
  - A companion walking to bed counted as asleep, so it was wriggled over at a sleeper's crawl while
    it walked on at full pace, which also kept it from being asked properly for up to five seconds.
    Only a companion lying down counts as asleep now.

  Over the same sessions, no colony of four from the new generator leaves a face covered past the
  bound, the worst for 4.75 seconds, and the full colonies' worst is 6.75. The original generator's
  colonies improved too: three of the ninety-six past the bound rather than five, the worst 6.25
  rather than 6.70, and its full colonies' worst 4.60 rather than 5.80. The face-cover tests now
  draw colonies from both generators, including the three sessions 0.62.0 left past the bound, and
  a tick costs what it did on `tick-bench`.

## [0.62.0] - 2026-09-30

### Added

- New companions come out cuter and more of a piece. A companion made from now on is drawn from one
  of eight body archetypes — a round mochi, a four-legged critter, a big-headed bean, a fluffy puff,
  a sprite crowned with antennae or sprouts, a whelp with a proper tail, a winged birb, and the
  goober, a blob strange on purpose — whose odds over the parts every companion already has lean
  toward parts that suit one another: big ears make a big tail less likely, wings keep the ears and
  tail simple, a tiny body keeps everything that sticks out small, and busy markings keep the face
  plain. Seven in ten are the most coherent of six recipes drawn for them, two in ten the most
  coherent of six that each break one of their archetype's rules, and one in ten a genuine oddball.
  Its coat and accent start from a pair that belong together. It is a new generator beside the old
  one rather than a change to it, so nobody already in a colony is redrawn, and a mini of a family
  that began before archetypes is drawn the way its family always was.
- Twelve authored face layouts for new companions: round button eyes, the same set wide, big eyes
  low on the face, the modular face, small beady eyes and the same set low, tall ovals and small tall
  eyes held apart, soft squares, the originals' mask and visor, and a little beak. A layout fixes
  where the eyes sit and how big they are; the mouth, cheeks and shine still come from each
  companion's own face, kept to what its layout allows. `face-sheet` shows every layout in every
  expression.
- Expressions on the new faces are drawn in the eyes themselves: a lid lowered flat for a sleepy or
  bored look, a top corner cut on a slant for a scowl or a worry, a shut smiling curve for joy and
  affection, and white round a shrunken pupil for a fright. Brows sit a clear row above the eyes and
  show only while they move, so a face at rest stays clean and no feature is drawn over another.
- Three new expressions, for every companion: grumpy, smug and pleading.
- A temperament for every companion. A new one is given one of ten kinds — sweetheart,
  troublemaker, grump, explorer, wallflower, show-off, scholar, oddball, lazybones or guardian —
  nine plain-language sides drawn loosely around it, from solitary to social and trusting to
  suspicious, and about one time in four a tension such as brave but nervous or grumpy but
  affectionate. Its profile says who it is in a phrase, "A curious professor", and shows three of
  sixty-eight traits read out of all of that, one per side of it: warm ones, plain ones and mild
  flaws — Nosy, Vain, Stubborn, Jealous — never two that contradict each other. The behaviour values
  the simulation has always read are drawn from the temperament, so a grump really does keep to
  itself. Every companion already in a colony reads its temperament from the values it has always
  had, and nothing new is drawn for it.
- A companion's temperament shows. A jealous one huffs when somebody near it is petted, and a grump
  grumbles at a pet of its own, though a secretly soft one follows the grumble with a heart. A
  dramatic one swoons at a fright and a jumpy one hides behind its paws. A food-lover sits up and
  begs when somebody near it is eating, a show-off strikes a pose after a climb or a find, and one
  that embarrasses easily peeks out from behind its paws after a mishap. Now and then a troublemaker
  creeps up on a friend who is resting and pounces, and the friend jumps; a stubborn one stamps its
  foot when it will not join in, and an impatient one left standing about taps its foot. Each is a
  moment with a pose, a face and a bubble — six new poses, a pounce and a start, and five new bubbles
  (a grumble, jealousy, a swoon, a blush, and watching) — and then a while to itself before the
  next. Reduced motion keeps the bubbles and leaves out the poses.
- `cuteness-sheet` draws a numbered sheet of freshly generated companions, with a table of how each
  was chosen and what it is made of, and reads back a file of good, ok and bad ratings to report
  which parts turn up among the bad ones more than they turn up at all. `temperament-sheet` shows
  the poses a temperament strikes.

### Changed

- What companions learn now moves both ways and fades. Six of the eight things a companion learns
  to lean toward only ever went up, so within days every companion had learned all of them as far as
  they go, and five of the owner's six showed the same three words. A lesson now teaches a little at
  a time, less the nearer a leaning already is to its end; everything learned drifts back toward
  where the companion's own nature rests it, about half the way in a day of company; and how
  readily it learns something follows its temperament, so a solitary one takes a squabble to heart
  and a suspicious one holds a toss against you for longer. The profile shows at most two learned
  words, under "Lately", and only where a companion leans further than the rest of its colony. A
  companion already in a colony keeps what it learned, which now fades like anything else, so its
  habits of mind drift over the coming days.
- A temperament has its say in what a companion chooses. A food-lover is readier to take a snack
  and a picky one less so; a suspicious or wary one is warier of anything held out to it. A
  food-lover never misses a picnic and a sleepy or lazy one never a nap, a dramatic or confident one
  is far readier to dance and a shy one less so, and a stubborn one digs its heels in over anything.
  A competitive one takes up a race, a chase or a contest it would otherwise be too idle for, and a
  shy one would rather not be seen playing. When a visitor comes, a guardian watches it, a shy resident peeks and blushes, a vain
  one struts and a grump huffs.
- A creature card shows who a companion is — its temperament's phrase and three traits — in place
  of its body and the words it had learned, since a card goes with the companion's code and nothing
  it learned in its colony goes with that.
- How two companions get along says more than how much they play: squabbling, partners in mischief,
  an odd couple, quiet company, easy company, cozy, or polite, from their temperaments, and playful
  or very playful for a pair that plays a lot.
- A village strolling round the commons is drawn twenty times a second, like every other movement.
  From 0.59.2 strolls at home were ticked and drawn at ten, which left the village visibly steppier
  than the desktop around it. The speed limit that told a stroll from a walk for that rule is gone
  with it.
- A companion's textures hold each distinct frame once. Frames and faces that come out the same — a
  pose held across frames, a whole clip under reduced motion, eyes shut whichever way they would be
  looking — share one cell, and each companion keeps a table of the cell every frame is drawn from.
  The eight trinket cells at the end of every face texture, which nothing had read since the
  keepsakes moved to the colony's own sheet, are gone.

### Fixed

- A worried companion no longer scowls, and a determined one no longer looks worried. The original
  faces tilted each brow's inner end the wrong way for worry, affection, focus, determination and a
  yawn; they now lift for worry and affection and lower for focus, determination and a yawn.
- A player in a chase, a game of tag or keep-away that stood on the same spot for a second and a
  half, every goal it was set refused, held the others beside it for the rest of the game. It now
  drops out and gets on with its day, and if it was the one being chased the game winds down as a
  game does that has run out of room.

### Compatibility

- Colonies are saved in format 20, which adds temperaments, archetype recipes and fractional
  leanings, and migrates nothing: a companion without a temperament reads one from its own values,
  a recipe without an archetype is drawn as it always was, and whole-number leanings read as the
  same values. Earlier versions cannot open a format 20 save.
- Every companion already in a colony looks as it did. For the owner's colony of six and the three
  reference creatures, all 2,412 body frames — every clip, with and without reduced motion — are
  identical to 0.61.0's pixel for pixel, face anchors included, and so is every face in every
  expression, eyelid pose and gaze, but for the brows of the five expressions above.
- A companion made by the new generator is shared as a version 4 code, whose last reserved byte
  holds its archetype and face layout; it brings back the same companion with the same temperament,
  and needs 0.62.0 or newer to import. Versions 1 to 3 are unchanged, and a companion made before
  0.62.0 is still shared exactly as before.
- Colonies from the new generator have not had the face-spacing model retuned for their bodies.
  Measured over thirty-two seeded sessions, three of them left a face behind another body for 6.4
  to 7.3 seconds — a dance over a sleeper, a slow walker, and a game of tag — where the tests hold
  colonies of the original generator to 5.25, and one of theirs went over in the same measurement,
  at 5.45.

### Performance

- The owner's colony of six, with the houses out, averaged 3.00% of one core over two minutes
  against 2.92% for 0.61.0 on a fresh copy of the same colony in the same sitting, with 53 MB
  resident against 60 and a footprint of 122 MB against 121: the village's twenty frames a second
  while it strolls cost about a twelfth of a point.
- A companion's textures cost less than in 0.61.0 despite thirteen more body frames and three more
  expressions: 1,244,160 bytes for a new companion against 1,649,664, and 506,880 under reduced
  motion. The owner's six take 8,202,240 bytes against 9,897,984, and 3,870,720 under reduced
  motion. A companion none of whose frames came out alike would cost 1,797,120, and the ceiling for
  a full colony of six at that worst was raised from 10 MiB to 15 MiB.
- `tick-bench` is unchanged within its spread: a full colony on a busy desktop with the cursor about
  takes 6.52 µs a tick against 6.51. A save of the benchmark's colony is 56,543 bytes against
  53,308, the temperaments and fractional leanings, and takes 5.65 ms against 5.17.

## [0.61.0] - 2026-09-24

### Added

- A tour for a new colony. The first time the settings window opens on a colony that has never
  finished or skipped it, a card above the page walks through eighteen steps: the desktop basics
  on the Your colony page — petting a companion, carrying one, its right-click menu, and the
  menu-bar or tray icon — and then every page of the window from the top of the rail to the
  bottom, and back. The card stays in view above the page while the page scrolls to whatever the
  step is about, which it outlines. It turns the pages itself; a page chosen from the rail part
  way through shows which page the tour is waiting on, with a way back. The three desktop steps
  notice being tried, counted from the moment each step begins. Back, Next, and Skip the tour are
  on every step, and Take the tour in Preferences, in place of Show introduction again, starts it
  again. It replaces the four-card introduction. Nothing new is saved: finishing or skipping sets
  the flag the introduction set, which an older colony already has, so it is not shown the tour
  unasked; a window closed part way keeps its place until Formiga quits.

### Changed

- The houses are drawn a quarter larger beside the companions. Every house was drawn at the colony
  house's size in twelfths; they are now written at that old size in twenty-fourths and drawn at
  thirty for the colony house and twenty-five for a cottage, so every detail scales with the house
  and a single-pixel outline stays a pixel. The village atlas's cells grew from 64 pixels to 80,
  the footprints the village reserves from 60 and 46 to 70 and 56 — less than the drawings,
  because shadows and decorations did not grow with them — and every roof a quarter higher, where
  the simulation seats a roof sitter within two pixels of it as before. The keepsake trees keep
  their size, in their own 64-pixel cell set into the middle of the village's on the houses'
  ground line.
- The village is about a tenth wider: a full village of six measures 465 shelter pixels rather
  than 423, a founder's 170 rather than 178, and three houses 288 rather than 276. Each tree
  stands six pixels in over the end house's ground rather than a seam clear of it — its shadow
  and whatever decoration stands beside the wall, never the wall — and wherever a tree and a house
  meet, the tree is drawn in front: on the desktop, in the Home page's preview, on the colony
  card, on the postcards, and on the review sheets.
- The colony card and the postcards keep drawing a village at the scale they did, so its houses
  stand a quarter taller beside the colony there too. The height they allow the colony house rose
  by the same quarter: from 90 to 113 on the card, and from 72 to 90 on the postcards, 118 to 148
  at dusk.
- The village atlas is 560×320 rather than 512×256: seven cells across of 80 pixels rather than
  eight of 64, since the eighth column was never drawn in. It costs 716,800 bytes on each display
  rather than 524,288, and the Home page's row of it is 560×80, which moves the settings window's
  artwork budget from 760 KiB to 807. The simulation costs what it did on `tick-bench`: a tick of
  six companions on a busy desktop with the cursor about took 6.36 µs against 6.44, and six at
  home 3.34 against 3.34.

### Fixed

- The Creature studio counted the colony against a cap of four companions and three full-size
  ones, which had been six and six since 0.58.7; it now says how many of six there are.

## [0.60.1] - 2026-09-23

### Fixed

- Choosing something to wear no longer shakes the menu out from under the pointer. Pointing at a
  choice put a line above them all saying what was being tried on, which moved every choice down
  twenty-two points. Unless the pointer was low on it, the choice pointed at left the pointer, so
  the line went, the choices sprang back, and it went round again every frame, for every
  companion. With the pointer high on a choice, the one above slid under it instead, and a click
  put that on. The line is always there now, one line whatever it says, and when nothing is being
  tried on it says to point at something; pointing at Nothing says it will take off what is worn.
  A choice pointed at no longer grows by a point all round, either: one that is not being worn
  draws no frame until it is pointed at, and egui takes a frame's border back off its padding, so
  under the window's bordered style it came out two points wider and nudged every choice after it
  along the row, or over onto the next. A settings-window test rests the pointer on every choice
  and every pin, wearable or not, for several frames, and checks that nothing moves and that a
  click puts on what was pointed at.
- The settings pages stay inside their window at larger text. At 125% and 150%, a few rows on
  the Your colony, Creature studio and Home pages were wider than the narrowest window allows,
  and egui widens a page to fit whatever is too wide for it, so each took the rest of its page
  past the window's edge with it, where the scroll area cut it off: the right-hand end of every
  row of things to wear, the last companion to choose from in the studio, and the choice of
  display to live on. Even at 100% text, the fourth card under Life here ran off the edge of the
  narrowest window. The description of where a companion likes to be now follows its choice onto
  the next line when there is no room beside it, and so do a belonging's Closer and Further; the
  cards under Life here, a companion's descriptors, the studio's candidates, the try-on poses and
  the display chooser start a new row when the one they are in has no room left, which egui
  cannot do for them, since it learns how big a frame, a column or a combo box is only once it
  has placed it. The navigation rail stops growing at half as large again, but its buttons did
  not, so at 150% text they were thirteen points too wide for it; they now stop where it does. A
  settings-window test draws every page whole, at the
  narrowest window and the default one and at 100%, 125% and 150% text, and fails on anything
  drawn past the edge of what shows it: it found 434 things cut off, and now finds none.

## [0.60.0] - 2026-09-23

### Added

- A hundred and sixty keepsakes to find, up from sixteen. Forty-eight turn up anywhere; the rest
  belong to a circumstance and only turn up when it holds: sixteen at home while the houses are
  out, twelve after dark, twelve while tending a garden, ten high up on a ledge, ten beside a
  close friend, eight mid-ride, eight in the early morning, six each at the weekend, up on a roof,
  on waking from a nap, and while a guest is visiting, and four each under a full moon, around the
  colony's own birthday, and — anywhere, once in sixty finds — the rare ones. Three finds in four
  still prefer something the scrapbook has not got yet. Each has its own drawing in the colony's
  own inks, on one 256×320 sheet with its glint frames.
- A Collection on the Your colony page: every keepsake there is, the found ones in colour and the
  rest as the shadow of their shape with a hint about where they turn up. Sixteen of the found ones
  hang in the village's two trees; with nothing chosen the trees fill themselves as finds come in,
  the original sixteen on the hooks they always had, and a click hangs one up or takes it down.
  The Journal now keeps the scrapbook itself, and lists only what has actually been found, newest
  first, with who found it and when.
- Something to wear. Each companion has one place for it, and what there is to wear comes from
  what the colony has found: twenty accessories — a leaf hat, a flower crown, an acorn cap, a
  knitted scarf, a bell collar, a tiny satchel, a snail-shell pack and more — each made from a
  find of its own and coloured in that find's inks, and any find at all worn as a pin. It is drawn
  onto every frame of the companion's own body, placed from where that frame puts the head, the
  neck, the chest and the hip, so it walks, climbs, sleeps and dances with them at a mini's size as
  well as an adult's. It is chosen on the Your colony page, where pointing at something shows the
  companion wearing it standing, walking, up high and asleep before it is put on, and Nothing takes
  it off again. A companion shared with a friend arrives as itself, wearing nothing.
- The village gains things to choose from over time. Decorations, hangout spots, gardens and
  ornaments each start with three, and one more arrives every day or two, chosen by what the colony
  has been up to, and noted in the journal as something new for the village. There are thirty
  decorations, fifteen spots, twelve gardens and fifteen ornaments in all, and the belongings that
  turn up in the tree yards come from a catalogue of twenty.
- Every house can be decorated, not only the colony house: six places on each — the roof, under
  the eaves, a wall either side of the door, and the ground either side of the house — one
  decoration in each, chosen for that house on the Home page.
- Gardens grow. Each patch goes round sprout, growing, grown and at its fullest by itself, at its
  own pace — herbs in five hours a stage, pumpkins in twelve — and back to seed again. There is no
  watering to keep up with and nothing wilts.
- Ornaments to set out on the village ground beside the gardens and spots: a lamp post, a bird
  bath, a signpost, a wishing well, a picket fence and ten more.
- Village life while the houses are out. Residents water the gardens, crouch to look in on
  something still coming up, pick something ready and eat it, and carry something grown at its
  fullest over to show a friend, who looks on pleased. They see to their own houses in the way
  each kind asks — retying a tent's flap, plumping the pillow a pillow fort is made of, patting a
  mushroom's cap, tidying a leaf house's leaves — and the house answers: the cap wobbles, the
  pillow puffs up, a leaf comes loose. They go indoors for a while, when their curtain is drawn
  across the door and the window glows, and a Z drifts up while they nap in there; never more than
  two at once and never the only companion there is, so the village never looks empty. They sit up
  on their own roofs and look out. And now and then one of them turns something up about the
  village, which is where the home, garden, roof and visitor keepsakes are found.
- Small mishaps, each a start, a recovery and carrying on: a leaf drifts down onto a face and is
  shaken off, a snack gets away and rolls off and is chased and picked up and eaten on with, and a
  companion sits down just beside the nap cushion and shuffles across onto it. Somebody nearby
  stops to look.
- Yawns are catching. Every few minutes somebody yawns — the sleepiest likeliest — and the nearest
  friend within a few widths looks over and, a moment later, yawns too, four times in five; two
  times in five it goes on to a third, who holds out for a second or two before giving in. A
  friend out for a stroll stops for it and walks on. Nothing about a yawn is saved or written down,
  and a paused, hidden or still colony does not yawn.
- An Arrange mode in the Home page's preview. The cottages can be carried along the row to stand
  in another order, and anything on the ground carried along it, with the gap a cottage would drop
  into marked and the ground a thing can go anywhere along picked out while it is carried; the
  arrow keys nudge whatever is picked out. Clicking a house shows whose it is, who else lives there,
  what it is built as, and its six places to decorate. The spots, gardens and ornaments are put
  down and taken up again from shelves of what the village has so far, each placed in the widest
  gap left.

### Changed

- Companions climb windows about half of the time they spend roaming. A companion on the floor
  used to think only of ledges within 640 points above it, so on a desktop of ordinary windows,
  which mostly start high up the screen, nobody ever climbed at all; and once a companion that
  likes to be anywhere was up, it stayed up. Now any window is worth climbing from the floor so
  long as a companion sitting on top of it fits below the top of the screen; everybody comes down
  now and then, a companion that likes to be anywhere a third of the times it chooses something to
  do up high and a climber one time in twenty; and a companion that has just come down potters
  about the floor for a while — half a minute to a minute and a half, less for a climber, more for
  a homebody or a floor-dweller — before it thinks of climbing again. Over half an hour of four
  companions on five desktops: a grid of six mid-height windows went from 98.7% of their time up
  high to 47.1%, a laptop's three windows from 99.1% to 48.6%, and an everyday desktop — a browser
  the height of the screen and two windows starting high up — from 0% to 40.3%, where all four
  had been on the floor all the time and now are 16.2% of it. A maximised window, or two side by
  side, still has nothing to climb: its top is under the menu bar.
- A companion caught up from behind by another going the same way stops for a moment to let it
  past, rather than running on ahead and being caught again. Walking to a spot of its own, or
  being on its way through a game, now excuses covering a face for two and a half seconds rather
  than for as long as the walk lasts; somebody the user is holding, somebody in the air or
  climbing, and a sleeper being moved are left alone as before. A sprinter on its way into a game
  had carried a playing friend's face behind its body for over seven seconds.
- The Home page is arranged around its preview. The sliders and the rows of checkboxes are gone:
  the houses and everything on the ground are arranged in the preview, and what goes on the ground
  comes off three shelves. The earned-decorations list is replaced by each house's own six places.
- The Home page holds only the row of the village atlas it draws, a quarter of the atlas, and the
  settings pages only the resting half of the keepsake sheet: 760 KiB of artwork at most, up from
  500, for ten times the keepsakes, an object sheet that now carries every garden at every stage,
  fifteen spots, fifteen ornaments and the village's props, and a companion trying something on in
  four poses.
- None of it costs the simulation anything measurable. On `tick-bench`, built in release on the
  development Mac, a tick of six companions on a busy desktop with the cursor about went from
  6.48 µs to 6.30, and six at home from 3.26 µs to 3.26, with every walk about the village drawn at
  the stroll's ten frames a second. A colony's file grows by about 4.5%, from 50,749 bytes to
  53,041 for the benchmark's six.
- A companion's atlas is 1,649,664 bytes, up from 1,529,856: the yawn's four frames opened a
  fourteenth row of bodies and its face a row of its own, leaving six spare body slots. A full
  colony of six is held under 10 MiB.
- Dependencies are brought up to their latest compatible versions: egui and its companion crates
  from 0.36.1 to 0.36.2, ureq from 3.4.0 to 3.4.2, and the crates beneath them, 55 packages in
  all. Nothing drawn changes: every documentation image regenerates byte for byte, the
  settings-window review tests pass unchanged, and `cargo audit` finds no vulnerability. Its three
  remaining warnings are for crates that are only built on Linux.
- The four largest source files are split into themed modules, the way the simulation was in
  0.58.0. `renderer.rs` goes from 5,241 lines to 798: pose, classic bodies, face, props, effects,
  and tests. `gpu.rs` goes from 3,996 to 1,196: atlas baking, occlusion, village geometry, GPU
  resources, the on-desktop interface, and tests. `app.rs` goes from 3,134 to 1,124: cadence, the
  region editor, the creature menu, the settings window, updates, and tests.
  `world/attention.rs` goes from 3,051 to 1,212: scene presentation and tests. Nothing behaves
  differently. All 20,280 rendered frames are identical pixel for pixel, face anchors included.
  Five seeded four-companion sessions produce identical event streams and saves, the same 676
  tests pass, and the app runs on a copy of a real colony.

### Compatibility

- Colonies are saved in format 19. A colony from an earlier version opens with everything it had
  earned: its decorations hang on the colony house as they were showing, the hidden ones taken
  down; the three spots and three gardens it had stay; and every category is topped up to its first
  three, so it gains three ornaments. A save naming something to wear that the colony has not
  found opens with that companion wearing nothing. Earlier versions cannot open a format 19 save.

### Fixed

- Nothing a companion folds against itself sinks below its own feet any more. A folded wing hangs
  from the shoulder, so on some winged bodies a sleeper's breath or a crouch carried the wingtip a
  pixel into the ground. A large head on a body a crouch had squashed flat did the same, and a
  blob's last mouthful dropped a crumb a row beneath its feet. Each now stops at the ground. Of
  20,280 frames rendered for 67 test bodies and the owner's colony, exactly 17 changed, and every
  one of them was a frame where something had gone below the feet. A test now holds sleeping,
  eating, and crouching to the ground for every body. A cup held by a body that sits low still
  hangs below its feet, because lifting it clear of the ground puts it across the face.

## [0.59.5] - 2026-09-22

### Added

- A music note over each companion as it joins a game: the pair that start one, and anyone
  recruited once it is under way. The ones who stop to watch stay quiet, and a player who steps
  out to cross a gap and comes back does not say it twice.
- A Z over a companion as it drops off to sleep, however it got there: a quiet moment at its own
  door, the nap cushion, or an ordinary sleep out on the desktop. Every way into a nap ends in the
  same event, so one pass over each tick's events catches them all. Both bubbles use icons the
  interface atlas already had, so neither adds any art.
- Formiga clears out the installers it has finished with. Each time it starts, it removes from its
  `updates` folder every installer it downloaded for the version now running or an earlier one,
  and any part-finished download left untouched for a day. An installer for a later version stays,
  since it may not have been installed yet. Files that are not named as Formiga's own downloads
  are never touched, and nothing is cleared while Formiga is running from a mounted disk image.

### Changed

- A companion with nothing to do now sits like it has something on its mind. Resting was four
  frames of a one-pixel bob, held square and facing the screen for as long as there was nothing
  else to do. It is now a six-frame loop at three frames a second: it settles, shifts its weight
  onto one foot with the other scuffing in and its shoulders dropping, tips its head and pricks
  its ears toward that side to look at something, and settles back. Which side it settles onto,
  and whether it slumps into the shift or keeps its legs under it, are read from bytes the
  creature's appearance already carries, so a colony sitting about is not a row of companions
  doing the same nothing in step, and nothing new is stored to say so. The plain square settle is
  still the first frame of the loop, and it is the only frame reduced motion draws.
- The liveliest companions now stroll at ten frames a second like everyone else, a step of about
  two and a half points with the walk cycle at four and a half frames a second. Their strolls ran
  just over the old threshold and were drawn at twenty. A walk home, and anything out on the
  desktop, still gets twenty.

### Fixed

- Standing companions keep to one ground line. For blobs and every modular body plan, a bob or a
  lift moved the floor along with the body. The resting pose therefore set the ground, and every
  other standing clip was drawn a pixel or two above it, so a companion rose as it set off walking
  and dropped back when it stopped. That was most noticeable in the village. The floor is now the
  same row in every standing clip, and the body settles over feet that stay planted; a blob, which
  has no legs to fold, squashes against the ground instead. A test holds every standing clip of the
  three classic families and 64 modular seeds to one row, with and without reduced motion.

### Security

- `rustls` is updated from 0.23.43 to 0.23.45 for RUSTSEC-2026-0285, a TLS 1.3 handshake flaw
  rated medium. It is the TLS library behind the update check and update downloads.

### Performance

- A strolling village costs about half what it did. With the houses out, the owner's colony of five
  averaged 1.32% CPU against 2.44% for 0.59.2 in the same sitting, and 1.30% against 2.47% in a
  second, independent pair of runs; the footprint is 110 MB against 111. Almost all of the cost was
  frames. The rule that lets a stroll tick and draw at ten frames a second tested movement against
  a round 24 points a second, but a stroll reaches 26.1 for the briskest companion, so a colony
  with one lively member held the whole village at twenty. The threshold is now the stroll's own
  ceiling, `MAX_STROLL_SPEED`, derived from the walk speed the village itself uses, and a test
  holds strolls under it and walks well over it. Frames presented at home fell from 11.5 a second
  to 7.1.
- The overlay binds its vertex buffer once per frame and each draw names its own range, rather
  than binding a new slice for every draw. That is 48.4 µs against 41.8 µs per pass in a headless
  benchmark; in the running app it is inside the spread between runs.
- Measured and left alone: skipping frames that changed nothing (one frame in 1,381 was unchanged),
  caching the village layout (0.26 µs a frame), and the interaction proxies (no native calls at all
  over two minutes of strolling). [PERFORMANCE.md](docs/PERFORMANCE.md) has the numbers.
- The longer rest costs nothing and saves a little. Its six frames are exactly the two spare slots
  left in the creature atlas's thirteenth row, so a creature's textures are the same 1,529,856
  bytes they were and a full colony of six the same 9,179,136. A still colony is drawn at the
  frame rate of whatever it is resting in, so resting at three frames a second is one redraw a
  second fewer than the four it used to be.

### Documentation

- The README is rewritten around what Formiga is, why it exists, its design priorities, what it
  does, its status (what is stable, what is still preview, and what has not been verified), how to
  build it, how it works, and how it is built with AI assistance under human direction. The
  feature tour it used to carry is now [docs/GUIDE.md](docs/GUIDE.md), and every earlier "New in"
  section is in [docs/RELEASE_NOTES.md](docs/RELEASE_NOTES.md), both moved word for word.
- ARCHITECTURE.md opens with an orientation for someone new to the code: the crates and where to
  start reading, how the app starts, the main loop, where state lives, how a feature usually
  touches each layer, and the design constraints and why they hold. CONTRIBUTING.md gains setup,
  a map of the code, the checks, and what to watch when changing persistence, generation, art,
  performance, or privacy. BUILD.md gains the full list of image commands and how a release is cut.
  The case study gains four sections on how the codebase has grown without breaking colonies.
- Out-of-date documentation is corrected. The architecture notes, case study, and test matrix
  described save versions 15 to 17 where the code is at 18, and the privacy notes had no entry for
  version 18. The performance notes said nothing had been measured since 0.57.0, the suggested
  repository description still said the colony tops out at four, and the architecture notes' lists
  of simulation modules and test files were out of date.
- `rust-toolchain.toml` pins rustfmt and Clippy along with Rust 1.97.1. The minimal profile it
  asked for has neither, so the documented checks failed on a fresh clone until they were added by
  hand. `formiga-tools`' usage text now lists `home-yard-sheet`, and `formiga-art` no longer names
  `time` as both a dependency and a dev-dependency.

## [0.59.2] - 2026-09-22

### Added

- Four kinds of house, each built from a shape of its own: a tent pitched from triangles of
  canvas with a triangle door, a pennant and guy ropes; a mushroom of circles; a pillow house of
  two plump cushions, one for the walls and a flatter one lying across the top for a roof, with
  tufted buttons and tassels; and a leaf house, the old paper house roofed in rows of overlapping
  leaves with a sprout on the ridge and a vine up the side. A village now mixes them: the colony
  house keeps the colony's own type, every cottage is built as the type its keeper would build,
  and the Home page can build any house as any type or give it back its own. Putting the village
  back as it grew returns every house to its own type, and the last change can be undone.
- A sleeper that has to make room is towed clear on a little rope. A nearby friend who is awake
  and doing nothing much walks over, takes up the rope, pulls the sleeper aside at an unhurried
  pace, lets go, and carries on; with nobody free, the sleeper wriggles over in its sleep instead.
  Nobody wakes, and the rope is drawn behind the pair so each end disappears into whoever holds it.
- `village-palette-sheet` and `home-yard-sheet` show every kind of house, and the yard sheet shows
  villages that mix them.

### Changed

- Companions stroll the village while the houses are out. Before, a resident walked home to its
  place and, in a colony of three or more, almost never left it: the ground between the trees
  was too short for the room each stroll kept clear, so 99.6% of strolls were called off. Now a
  resident strolls out from its own place to somewhere along the ground, looks about, and strolls
  back, at a little under half its walking pace with its walk slowed to match, and at most three
  are out at once. Residents stroll about a fifth of their time instead of under one percent, and
  a colony of six has one or two out most of the time.
- A companion on its way to bed walks there, heavy-lidded, and lies down when it arrives. It used
  to be drawn asleep for the whole walk, so a colony of four spent about 400 seconds an hour
  gliding across the floor in its sleep, some 16,000 points of it.

### Compatibility

- Save version 18 adds a house type chosen by hand for any house, absent until one is chosen, and
  migrates nothing. The four kinds keep the names colony files have always used for them, so every
  colony opens with the same houses it had, drawn anew.

### Performance

- Strolls cost drawing time. With the houses out, the finished build averaged 2.59% CPU over two
  minutes on the owner's colony against 0.98% for 0.59.0 on the same colony, with the same 112 MB
  footprint: something is nearly always moving now, and a moving village is drawn every tick where
  a still one was drawn a few times a second. Strolls at home tick and draw at 10 Hz rather than
  20, which is all a stroll needs and trims that by about a tenth. The simulation itself costs
  what it did, and the colony is written about four times a minute at home instead of three.
- A tow's rope is one two-texel texture, made the first time a rope is drawn, and one extra draw
  call while a tow is under way; a pillow house or a tent costs the same as any other house.

## [0.59.0] - 2026-09-21

### Added

- Classic parts bring the charm of the original one-piece companions into the modular recipe:
  candy colours with a lit top and a crescent of shade; a mask, a visor, beads, tall eyes, or square
  eyes; accent nubs or stick legs on forked feet; antennae or sprouts; stripes, spots, or patches
  across the coat; and an open curl or a star on the tail. Each part is chosen on its own, so a
  companion can sit anywhere between the tidy modular look and the older, scrappier one.
- New companions lean a quarter of the time wholly modular, a quarter wholly classic, and otherwise
  mix the two a part at a time: about 29% come out plainly modular, and colours, face, and limbs
  are each classic about half the time. Minis keep their parent's colouring, face, and build, and
  usually its crown, pattern, and tail. Image references reach classic parts too, always in the
  reference's own colours, and match as closely as before.
- Each companion can be given a leaning from its profile — wherever they like, homebody,
  floor-dweller, or climber — kept apart from its nature and what it has learned. It nudges rather
  than forbids: in a colony that spent 96% of its time out on the desktop up on ledges, homebodies
  spent about half as much and floor-dwellers about 11%. A floor-dweller or homebody on a ledge
  comes down to do what it chose next, and a homebody that sets out usually heads for home.
- The Journal page opens with "Today in your colony": who the day was about, what kinds of thing
  happened, the treasures first found today, and the latest few moments, all read from what the
  journal actually recorded. It never fills in time the app was not running, and says so when
  some of today's earlier moments have already rolled out of the journal.
- The Colony page shows how everyone gets along: every pair of companions once, grouped as keeping
  their distance, close friends, playmates, or still getting to know each other, with the same bond
  and play words the profiles use. A name opens that companion's profile.
- Visitors can be kept as favorites and invited again from the Journal page, without copying codes
  around. Up to eight are kept apart from the guest book, so a favorite stays after the book moves
  on; inviting one uses the same invitation a friend's code does and brings back the same visitor.
- Companions have little ways of their own. Each celebrates its own way from the day it arrives —
  a hop, a little dance, or a twirl, from its temperament and its own seed — and over its first
  hours and days picks up as many as two habits, each for a different kind of moment: looking a
  snack over before eating it, stretching or turning in circles before a nap, waving hello, or a
  play bow before a game. It does a habit most times the moment comes round, standing still for
  the second or so it takes, and the action then carries on exactly as it would have. Its profile
  lists them, and the journal records the day each one was picked up. Across three simulated
  colonies of five, every companion had a habit within about ten hours and 11 of the 15 a second
  within a day. Reduced motion hides the flourishes, as it hides every other pose.
- While the houses are out, a companion's menu offers Moment in place of Home. It opens a second
  strip beside the menu — nothing in the menu moves — with whatever the village could share right
  now: a picnic, a dance, or a nap on the ground between the houses. Everyone home answers for
  themselves with a bubble, and whoever wants to join lines up, faces the middle, and does it
  together; a dance ends with each dancer celebrating its own way. The same strip stops a moment
  under way. A moment keeps the houses out until it is over, ends if the colony is hidden or
  paused or when a companion is picked up and the houses go, carries on through a pet, and happens
  where everyone stands under reduced motion, which never offers a dance. One that runs its course
  goes in the journal and brings everyone in it a little closer.
- The Home page can put down a nap cushion, a picnic blanket, and a lookout on the ground between
  the houses, one of each, each slid along the ground to wherever you like; they never land on one
  another or off the ground. While the houses are out the colony sometimes goes to nap on the
  cushion, snack or sip on the blanket, or look out over the desktop from beside the spyglass, a
  sleepy, hungry, or curious companion more often, and otherwise carries on as before. An invited
  picnic or nap gathers around its spot, and the spots appear in the Home page's preview and in
  the colony portrait.
- Every house has been rebuilt to stand beside the creatures: its own materials with a roof, walls
  and trim that each have a shade and a light, lit from the upper left, a recessed doorway on a
  threshold, and a sign that somebody lives there. The leaf tent is three leaves leaned on tied
  twigs over a straw floor, with a planter; the mushroom hut a spotted domed cap on a stem with a
  round window and a stepping stone; the cushion den an unmistakable pillow fort under a gingham
  blanket, with a patch, a pillow inside and a cushion on the doorstep; and the paper house folded
  card with a taped roof, a cut-out window and a mat. Each companion's door is hung with a curtain
  in its own colours, which goes wherever its house does, and from seven in the evening until seven
  in the morning the houses glow from inside, the colony house's lamp too if it has earned one.
  Saved shelter styles, seeds and decorations are drawn anew rather than rerolled.
- The Home page arranges the village. The cottages can be stood in any order, each keeper's
  curtain going with its house and everyone walking home to where theirs now stands; the colony
  house always stays first. The village can be painted in one of six named palettes — Meadow,
  Blossom, Harbour, Autumn, Twilight, or Pebble — or keep its own colours, and a palette recolours
  every house and both trees without changing a single house's shape. A flower bed, a vegetable
  patch, and a herb box can be planted along the ground, each slid to wherever you like and kept
  clear of the hangout spots and of each other. One button, asked twice, puts the order, the
  colours, and the gardens back as the village grew, and leaves the hangout spots where they are.
  A companion replaced from the Colony page keeps the cottage where it stood. The preview, the
  desktop, and the colony portrait all show the arrangement.
- The Home page sends postcards. Pick a scene — everyone asleep on a patchwork quilt one golden
  afternoon, round a gingham blanket with a snack or a cup each, playing on the grass with a ball in
  the air and a kite overhead, or waving goodnight in front of the village at dusk with every house
  lit — add a caption of up to sixty characters if you like, and export a 960×600 picture with a
  stamp and a postmark. The whole colony is in it, posed from the same frames the desktop draws,
  in front of its own village as it is arranged. A postcard carries no names, and nothing about it
  is saved.
- The last change to the colony can be undone from the settings window's footer, on any page, for
  as long as the app runs. It covers a companion removed, replaced, started over, or welcomed from
  the studio, and every change to how the village is laid out: cottages, colours, gardens, spots,
  the home's corner and display, decorations, and keepsakes. A companion brought back returns
  exactly as it left, with the same identity, memories, bonds, minis, and cottage, standing where it
  or its replacement last stood, while everyone else keeps whatever they did in the meantime and
  anyone who arrived on their own since stays. Only the one most recent change is kept, and never
  in the colony file.
- `classic-sheet` shows each classic part alone on every body plan, and wholly classic companions
  standing, walking, greeting, hanging, sleeping, and gesturing. `habit-sheet` shows every habit
  and celebration on every body, drawn the way the desktop draws them. `village-palette-sheet`
  shows every style of house in its own colours and in each named palette. `postcard` draws one
  postcard of a sample colony in any scene with any caption, and `postcard-sheet` all four.

### Changed

- The colony's ground follows where the system's own bars really are on each display — the Dock
  on either side or hidden, a larger or smaller Dock, a notched display's taller menu bar, or a
  taskbar along any edge — instead of assuming a menu bar 24 points tall and a Dock or taskbar of
  factory size along the bottom. A bar that moves is followed within a couple of seconds, and
  anyone standing on ground that moved is carried to where it now is. With a Dock that hides, the
  colony stands on the floor of the screen and the Dock slides over it when it shows. Only the
  rectangle each system leaves for windows is read.

### Fixed

- A companion that walked up to a snack, a drink, a game on its own, a ledge to hang from, a find to
  hold up, or something to look over kept the walk's speed through the whole of it and glided
  across the desktop mid-snack: about 30 px a second, 150 to 280 px over a snack. It now comes to a
  stop in about an eighth of a second, as it always did when it simply stood about.
- The fifth and sixth companions of a full colony were left out of things the first four had: a
  window they rode on was never felt as a ride, a ledge they loved was never remembered, nobody
  looked for a playmate among them, and when a display went away they could be left pointing at a
  monitor that no longer existed. A full colony carried back from a removed display could also
  stack its last companion on its first. Everything remembered about each companion is now sized
  by the colony; a scene still gathers at most four.
- A companion from before recipes gave its new minis an unrelated modular recipe. Its minis are
  now drawn from its own genes the way the originals always were, and share through a version 1
  code that replays them exactly.

### Compatibility

- Every existing companion keeps its exact appearance: a real five-companion colony and every
  modular body plan, ear, clip, and frame render pixel-identical to v0.58.9. Modular recipes are
  generated byte for byte as before, and their share codes and imported lineages are unchanged.
- A recipe with classic parts is shared as a version 3 code, a version 2 code whose four reserved
  bytes hold the parts; it needs v0.59.0 or newer to import.
- Save version 17 adds classic parts to stored recipes and migrates nothing. It moved so an older
  build refuses the colony rather than quietly dropping the parts.
- Hangout spots are kept with the village in the colony file, as a kind and a place along the
  ground, and are absent until one is put down. The cottage order, the chosen palette, and the
  garden patches are kept the same way, each absent until it is chosen; an order put back to the
  order everyone arrived in is not written down.
- A companion's habits are kept with it in the colony file, absent until it picks one up, and each
  is recorded in the journal. A share code carries none: a companion shared into another colony
  celebrates the same way, since that comes from its seed, and picks up habits of its own there.

### Performance

- A busy colony is no longer rewritten to disk every time a creature starts an action. Arrivals,
  the houses, rituals, and new belongings are still saved at once; everyday movement is gathered
  into a checkpoint at most every fifteen seconds, so a full colony on a busy desktop writes its
  file about 4 times a minute instead of about 85, saving roughly 390 ms of main-thread time and
  12 MB of disk writes a minute. At most fifteen seconds of everyday movement can be lost to a
  crash.
- `tick-bench` measures a full colony of six and a guest touring the village, holds each
  scenario's colony at its named size, keeps homebound scenarios at home for the whole run, and
  reports how often the colony asks to be saved and how often it is written, with the cost of a
  save. A full colony on a busy desktop costs 6.5 µs a tick, against v0.58.9's 6.7 in the same
  sitting.
- On the desktop it was written on, with the owner's own colony, the finished build averaged 0.81%
  CPU over three minutes against 0.86% for v0.58.9 freshly launched on the same colony, with the
  same 111 MB footprint. A companion that stops to eat or play no longer glides, so a lone creature
  is in motion 19% of the time instead of 30%, and the app ticks at its fastest only while something
  moves.
- A recipe grows from 16 to 22 bytes in memory. Classic parts are drawn into the existing body and
  face frames when the atlas is built, so they add no frame, quad, texture, or per-frame work.
- The village texture grows from 128×128 to 256×256 so every house has a cell of its own, by day
  and after dark: 196,608 bytes more on the display the village is on. The settings window holds
  only the daylit half, 64 KiB more than before.
- The stretch before a nap is four new frames in each companion's atlas, in slots the atlas
  already had spare, so a creature's textures stay 1,529,856 bytes. Every other habit and
  celebration reuses frames that were already baked.
- A postcard, like the colony portrait, is drawn only once its save dialog has a destination and
  is dropped as soon as it is written; choosing a scene or typing a caption draws nothing.
- The colony's object sheet grows from eight 16×16 cells to fourteen for the three hangout spots
  and three garden patches, 6 KiB, and the settings window's artwork budget from 432 KiB to
  500 KiB with the Home page's larger village. A palette or a new cottage order redraws the
  village texture once; nothing about either is done per frame.

## [0.58.9] - 2026-09-21

### Fixed

- A colony that has filled up left companions standing on one another's faces. The table that
  watches which pairs are drawn through each other had one slot for every pair a colony of four
  can make; six companions make fifteen pairs, and a table too small to hold them all does not
  merely lose the odd pair — it hands back whichever record it landed on, so one pair's time was
  credited to another and another's cooldown was read in its place, and nobody was asked to step
  aside from an overlap that was really happening. Across sixteen seeded sessions of a full
  colony the worst episode falls from 22.2 seconds to 8.2, and the number of sessions with any
  episode longer than a moment and a walk falls from twelve to three. A colony of four is
  unaffected, measuring exactly as it did before.
- A companion asked to step aside was treated as having already moved. The pair was then left
  alone for five seconds whether or not anything came of it, so an overlap that the step did not
  clear simply sat there. The pair is now given only as long as the move itself takes, and asked
  again if they are still drawn through each other once the mover has arrived. A sleeper part way
  through shuffling over is left to finish, which it was not before.
- A companion walking over to a friend aimed at a spot measured against that friend and nobody
  else, so on a crowded floor it walked into a third companion and stood there — both of them
  exactly where their own errands had sent them, and so neither one able to be asked to move. On
  open ground the spot now slides clear of whoever is already standing there.

## [0.58.8] - 2026-09-20

### Fixed

- Setting a region for your companions on the desktop left the application unusable. The open
  editor claimed every event the overlay was sent, including its redraw, so the colony froze on
  its last frame and not one of the regions being dragged out was ever drawn; and because the
  editor's overlays take the mouse across the whole display, the first press on the desktop
  ordered one of them in front of the settings window, putting Apply and Cancel behind a
  full-screen window that swallows every click. Nothing but the tray menu answered after that, and
  only restarting cleared it. The editor now takes the pointer and leaves the overlay everything
  else, and the settings window is kept above the overlays for as long as the edit lasts.
- Using the desktop editor cost you every creature menu for the rest of the session. The windows
  that carry each companion's clickable silhouette were hidden behind their own bookkeeping while
  the editor was open, so nothing ordered them back in afterwards: right-clicking a companion,
  petting one and picking one up all stayed dead until Formiga was restarted.

### Changed

- The village stands on top of the Dock rather than behind it. The ground the colony is founded on
  was forty points above the bottom of the display, inside a Dock at its factory size; it now
  clears the strip the system keeps for itself, on Windows as well as macOS.

## [0.58.7] - 2026-09-20

### Added

- A colony can grow to six companions, and every full-size one has a house of its own — so the
  village can run to six houses where it used to stop at four. A mini has no house: it lives in
  its big version's, comes home to that door, and keeps it if it ever grows full-size. Each
  full-size companion can also raise one more little one than before.
- The ground in front of the houses belongs to the whole colony, and they walk it. A companion
  home for the afternoon goes somewhere, stays a while, and then wanders somewhere else, anywhere
  between the two trees — it keeps its distance from whoever is already standing there and prefers
  not to plant itself square in a doorway. The first place it goes when the houses appear is still
  its own door. A hidden colony and one with reduced motion stay where they are, as before.
- Anything held out to a companion is taken where it stands. A snack or a toy offered to somebody
  mid-stroll stops it there rather than being turned down for bad timing.

### Changed

- The village is tighter again. The standing places that used to be parcelled out between the
  houses are gone — the houses now stand a seam apart, and the ground in front of them is shared —
  so six houses take less room than four did with their doorsteps: 423 shelter pixels against 445,
  and a colony that has not filled up takes proportionally less. A founder on its own is 178.
- The save format moves to version 16. A colony of up to six needs more room for who-knows-whom,
  and an older build would quietly drop the sixth companion rather than admit it could not read
  the file; every colony from version 1 onward still opens here, with nothing to do.

### Fixed

- Climbing onto a window ended with the creature sliding diagonally along the ledge, which read as
  the body clipping across it. Topping out is two beats now: it hauls itself straight up where its
  hands are, and then steps in onto the ledge.

## [0.58.5] - 2026-09-20

### Added

- A tree stands at each end of the village, with the houses gathered between them, so the corner
  reads as one small place rather than a row of buildings. Every keepsake the colony has found
  hangs in the branches on a cord of its own, in the same spot every time: the eight everyday
  finds in the tree beside the colony house, and the eight that only ever turn up in a particular
  circumstance in the tree at the far end. A keepsake never moves once it has turned up, and the
  trees fill in exactly as the scrapbook does.
- The colony's belongings have left the lane between the houses and are scattered around the two
  trunks instead — four in each yard, some tucked in behind a trunk, some sitting out in front of
  the roots, and arranged a little differently for every colony. Which yard a belonging keeps to
  never changes, so nothing shuffles along when a new one turns up. The colony portrait draws both
  trees and both yards, so a picture of the village is the village.
- A visitor walks the village instead of standing at one end of it. After it has walked over and
  said hello it goes from place to place — between the houses where there is room, out to a tree's
  yard where there is not — stopping a few times on the way round, and at each stop going over to
  whichever companion it has not met yet. It looks up at a house it is standing beside, stoops to
  a belonging, or simply rests a moment, and it makes its way back to where it came in before it
  waves goodbye. Over a visit it gets to everybody rather than keeping one creature company, and
  nobody leaves their own doorstep to answer: they turn, they hold the look for as long as their
  temperament asks, and they go back to their afternoon.

### Changed

- The village takes much less of your desktop. A full colony of four with all eight belongings ran
  to 523 shelter pixels in 0.58.0; the same colony measures 445 now, with a tree at each end as
  well — 15% narrower while gaining two trees. The seam between one lot and the next is three
  pixels rather than five, a doorstep is narrower, and the belongings cost the strip nothing at
  all now that they live in the trees' yards. The houses themselves are exactly as big as they
  were.
- The save format is unchanged. It is still version 15, there is no migration, and a colony
  coming from 0.58.0 keeps everything it had and needs nothing done to it: the trees are drawn
  from the colony's own seed and the scrapbook it already keeps, and 0.58.5 adds no saved field.
- The simulation costs less per tick, for exactly the same behaviour. A tick on a busy desktop
  with the cursor moving is about a quarter cheaper than it was, and a tick with the colony at
  home about three fifths. Each window's neighbours are walked once to answer all
  three questions about the desktop's shape instead of once per question, the windows really on
  screen are gathered once and sorted front to back so the search for whatever covers one stops as
  soon as it can, the most expensive question an
  action asks — whether there is a ledge it could reach — is asked where the action is chosen
  instead of on every tick of one already under way, and the picture of the colony each creature
  answers against reuses its storage rather than being built again every tick. That the behaviour
  is unchanged was proved rather than assumed: six seeds across thirteen scenarios, 40,000 ticks
  each, driven through both builds and compared on the save, the events, the bubbles, every
  creature's pose and every interaction flag — seventy-eight identical results.
- Three separate answers to what lies below a point, three ways of settling the colony down, two
  ways of replacing a creature and two ways of welcoming one became one of each. Nothing about it
  is visible from the desk.
- The roadmap file is gone, and the performance document no longer carries forty-seven rows that
  never held a measurement. The changelog records every release, the architecture document
  describes what exists, and the performance document states plainly what has not been measured.
- Continuous integration builds and tests on `main` and on pull requests rather than on every
  branch push. Tagged releases are packaged exactly as before.

### Fixed

- A window narrower than 24 points could crash the simulation. Working out where a falling
  creature would land asks each window for the standable part of its top edge, which for a window
  that narrow is nothing at all, and the search then tried to hold a position between a minimum
  above its own maximum. A surface too narrow to stand on is no landing now, rather than an
  impossible one.
- **Gather Creatures** stood everyone down on the floor with room around them, then left whatever
  they had stopped to watch running over the top of them. Gathering now settles every plan the
  colony is part-way through, the same way going home already did. A quiet spell settles the same
  way too: it had been leaving a throw still in the air, and a scene creatures had gathered to
  watch still running under it.
- Regenerating a colony stopped at the first unkept adult it had no seed for and left everybody
  after it exactly as they were — including unkept minis, which owe nothing to a seed and should
  simply have gone. Running out of seeds now costs only the adults that had none left.
- A creature adopted over another one quietly moved to the back of the group. It was removed and
  added on the end rather than put into the place it was taking over, so it lost that creature's
  spot in the colony list and in the order the overlay draws. Adopting and replacing with a design
  both hand over the place in the colony now, and two creatures arriving in the same moment take
  their turn instead of appearing on top of one another.
- Living at the houses had begun to make friends of neighbours. The tighter village seats every
  resident a step from the one next door, which put every pair inside the distance that reads as
  two creatures choosing to be near each other, and a pair would have gained a calm-company moment
  for every five minutes the colony spent at home — enough to swamp every other way a friendship
  forms. Living next door is not the same as choosing somebody's company, so proximity no longer
  counts while the home is out. The village says where a creature lives, not who it likes. A pair
  keeps the calm minutes it had already gathered rather than losing them to an afternoon indoors.
- Keepsakes in the scrapbook were drawn squashed flat. The page cuts one square out of a sheet of
  sixteen laid side by side, and the drawing was being measured against the whole sheet rather
  than the square being shown, so it was letterboxed into a sliver an eighth of its proper height.
  Every keepsake is square again, on the page and in the village.
- Companions near one another would shiver on the spot, flicking left and right several times a
  second. Three separate things could cause it, and all three look the same from the desk. A walk
  covers one to three points in a tick and had nothing telling it to stop, so a creature that
  reached the spot it was walking to stepped over it, turned, stepped over it coming back, and
  carried on like that for the rest of the walk — which is why it happened beside a companion,
  since a spot beside a friend is a spot a creature actually arrives at. A walk now stops when it
  arrives, and the creature turns to face the companion it walked over for. A game worked out
  where its players should be going afresh every tick and would send a runner with no room ahead
  back past whoever was chasing it, then away again the tick after; a player now keeps the way it
  is going until it gets there, while a chaser still follows a lead that keeps running. And the
  rule that keeps faces from being hidden would pull a creature away from a spot its own walk was
  still carrying it toward, the two moving it a pixel at a time in opposite directions; a creature
  on its way somewhere is left to arrive, and asked to move once it has.

## [0.58.0] - 2026-09-18

### Added

- Right-click a creature and a small strip floats above its head: a snack, a toy, send it home,
  and its profile. Control-click does the same on macOS. Clicking an icon acts; the border and the
  gaps between icons do nothing, and everything around the strip stays click-through, so the
  desktop underneath is exactly as usable as it was. The menu closes when you choose something,
  when you right-click the same creature again, when the cursor wanders off for a moment, or after
  eight seconds of being left alone.
- A creature decides for itself what to do with a snack or a toy. A hungry one takes the food; a
  bored, playful one takes the toy; a tired one shows you it is sleepy and nothing else happens.
  Being offered the same thing over and over does not wear a creature down — it has just eaten, or
  just played, and says so. A timid creature thinks about it visibly before answering. Accepting
  something nudges how much a creature trusts your hand, the same small, reversible amount a pet
  does.
- Send home gathers the whole colony at the houses straight away, for the usual fifteen minutes,
  without waiting out the cooldown first. Everyone answers with a small house over its head.
- Creatures answer what you do with a picture over the head rather than a word: a heart for a pet,
  surprise at being picked up, a dizzy swirl after a toss lands, a house for going home, and the snack,
  toy, question mark, or gentle "no thanks" that goes with an offer. A bubble grows in, holds for a
  couple of seconds, and shrinks away; asking for the same thing again holds the one that is there
  instead of popping a second. At most five are ever up at once, none while the colony is hidden,
  and reduced motion skips the growing.
- Creatures from elsewhere come to visit. At about one home gathering in four, somebody nobody
  knows wanders in along the floor, says hello, spends the gathering pottering about with your
  colony, waves goodbye, and walks off before the houses close — never three gatherings in a row,
  never more than seven apart, and never while somebody else is already here. Your creatures turn
  and answer the hello in their own time, then carry on with their own afternoon; nothing about a
  visit changes a bond, a memory, or a habit.
- You can also invite a friend's creature for the day. Paste their seed code under
  **Settings → Creature studio → Adopt a shared companion from a code** and the preview now offers
  **Invite for a day** beside adopting: they turn up at the houses promptly and come back at every
  gathering for twenty-four hours, and then go home. The Journal page keeps a guest book of the last
  twenty-four visitors with the date each one came and a code to copy, and whoever is here right now
  sits on top of it with **Ask to stay** beside their code. A guest can be petted and offered snacks
  and toys, but not picked up — a drag on a visitor is only ever a friendly rub.
- The colony corner is a proper village now. Companion cottages and minis' cottages are visibly
  bigger, and every creature rests beside its own front door instead of lining up in front of the
  houses. While the colony is home they get on with small things: a nibble, a drink, a game with a
  toy, a look up at their own house, a nap in the sun, a wave that the neighbour waves back at, and
  a short errand out to a belonging and back. None of it counts for anything — it is what a quiet
  afternoon at home looks like.
- Creatures no longer stand on top of one another. A face covered by somebody else's body is
  cleared within a moment or two, either by whoever is on top taking a short step aside or, for a
  sleeping or ceremonial creature, by a quiet shuffle that does not wake anybody. Resting
  arrangements are still shoulder to shoulder, because that is how creatures rest; it is faces
  being hidden that gets fixed. Greetings, games, line-ups, and races all start from spacing that
  already works, and **Gather Creatures** now sets everyone down with room around them rather than
  in one stack.
- There are sixteen kinds of trinket to find rather than eight. Eight turn up on any ordinary day,
  and the other eight only ever turn up in a particular circumstance: after dark, high up on a ledge
  with real air beneath it, in the middle of a window ride, or standing beside a close friend. The
  scrapbook shows all sixteen slots from the start, with the ones nobody has found yet as a dim
  silhouette and a hint about where to look.
- Toys, snacks, and drinks are redrawn. A top, a rattle, and a pinwheel read at a glance, a mug is
  not a bowl is not a bottle, and whatever a creature is holding sits in the paw or at the mouth
  that is actually drawn, with a little trail as it moves.
- A creature that is genuinely interested in something now looks it: drawn up tall, head leaned
  toward whatever it is watching, ears pricked, forelimbs gathered in. It is the pose you will see
  when a window moves nearby and a creature has stopped to watch what happens next.
- Any creature can be exported as an animated sticker from its Colony profile — a walk, a wave, a
  cheer, playing, a snack, a nap, or a dance, at four or eight times size, as an ordinary GIF that
  loops. The timing is the creature's own, so a sticker moves the way that creature moves.
- The Home page can export a colony portrait: a 960×600 picture of every member in a friendly pose
  with its name, the month the colony began, how many of you there are, how many family lines, and
  your village behind them.
- Formiga now ships a small distribution kit alongside the app: winget manifest templates and a
  script that fills them in for a published release, an itch.io page kit, and suggested repository
  metadata.

### Changed

- Save version 15 adds only the visitor state: whoever is visiting, how many home gatherings the
  colony has held, and the guest book. Every v1–v14 colony migrates as before, and a v14 colony
  simply arrives with no visitors and an empty book; nothing else is touched, added, or invented.
- Each creature's artwork grows from 118 to 124 frames for the new watching pose: 1,529,856 bytes
  per creature, about 5.84 MiB for a full colony of four. The per-creature limit the tests enforce
  is now 4,500,000 bytes rather than 1.5 MB — a deliberate raise, so there is room for more poses
  without the budget having to move again every time one is added.
- The settings artwork budget is 432 KiB. The scrapbook's eight separate trinket drawings became
  one sheet carrying all sixteen trinkets and their glints: one texture instead of eight, and the
  only thing on any page that grew.
- The simulation's largest source file is now a directory of themed modules, with its tests beside
  them. Behaviour is unchanged — this matters to anyone reading the code and to nobody else.

### Fixed

- A find could be written into the scrapbook as the gem rather than the trinket that was actually
  held up. Since the scrapbook shipped in 0.57.0, a presentation that ended by the ordinary route
  back to everyday behaviour had already had its trinket cleared by the time the find was written
  down, so it went into the book as the first kind; finds that ended another way were recorded
  correctly. Finds are now recorded as what they were. Earlier entries are left as they are, since
  what was really found cannot be reconstructed.
- Two bonded creatures could greet each other from almost on top of one another. The walk that
  brought them together stopped a fixed short distance from the companion rather than from the
  spot it was aiming at, so the greeting could end up nose to nose with one face behind the other.
- A cottage and a belonging could land on the same spot in the village. Houses were placed against
  however many belongings the colony happened to own while belongings were placed as though there
  were always eight, so the two walks disagreed. One walk now lays out the whole strip.
- A creature reacting to a window looked at its own feet. The gaze aimed at the nearest point of
  the window, which for a creature standing beside one is the ground it is standing on; it now
  looks at the near edge halfway up, and a creature standing on the window looks at its middle and
  turns toward it.
- Five poses were authored with a lean that never appeared, because the older renderer did not draw
  it. Leaning is now drawn on every body, and a creature looking at a screen leans in slightly too.

## [0.57.1] - 2026-09-17

### Added

- Creatures now have bodies to match the things they do. Watchers cover their eyes at a risky
  moment, gasp at a catch, wring their paws while it is going on, and throw their arms up when it
  goes well. A jumper squares up at the edge, wobbles once it has been hauled over, and celebrates
  a hard landing. Someone reaching down for a hanging companion visibly hauls, then cheers when
  they are up. Along a ledge, a creature teeters at the brink and frets while it sizes up a gap.
- The games got their own shapes too: a tug of war heaves, keep-away leaves the empty-handed
  reaching, hide and seek has the seeker cover its eyes while it counts and the hider crouch out of
  sight until it is found, the floor-is-lava balances, leapfrog crouches under the vault, creeping
  around a sleeper stays low and the prank pays off with a dance, the field cheers a race winner
  in, whoever holds the middle of a ledge celebrates while the others shove, a staring contest's
  loser hides its face while the winners cheer, a copied flourish passes down the chain, and being
  tagged is a genuine surprise. A creature near the cursor reaches for it, and one whose window
  vanishes out from under it gasps before looking around.
- These poses are never saved, never appear with reduced motion, and never replace an action that
  is already using the body, such as walking, hanging, sleeping, eating, or showing off a find.

### Changed

- Each creature's artwork grows from 90 to 118 frames for the new poses: 1,437,696 bytes per
  creature under a 1.5 MB limit, about 5.48 MiB for a full colony of four. A pose is drawn at its
  own frame rate rather than that of the action underneath it.

### Fixed

- Waving, reaching, dangling, climbing, and presenting no longer grow a second arm beside the paw
  or wing a creature already has. The limb you can see is the one that extends: a nub stretches
  out, a winged creature raises its own wings, and a long-bodied one lifts a front paw off the
  ground.
- A tug of war never actually pulled. The settling-in walk stopped a hand's width short of a shared
  grip, because what was left was shorter than a stride either creature would take, and the tussle
  waited there for a step neither could make. It now starts from where they stand and hauls in
  steps the walk will take.
- A creature invited to try a gap no longer keeps its pose when the edge it was invited from
  disappears.

## [0.57.0] - 2026-09-17

### Added

- Creatures peek over ledges, judge height and gap difficulty, take a running start, and celebrate
  difficult landings. A borderline gap brings visible hesitation: a look down, a step back, and up
  to two reconsiderations before a jump from the edge or a retreat. Recent slips and retreats make
  a creature briefly more cautious and stop it retrying the same gap at once. Marginal jumps can
  catch an edge, struggle up, attract a helper, or end in a rare shared tumble. Spectators
  anticipate, gasp at a catch or fall, avert their eyes, and react to the actual outcome.
- Window rides now include balance loss, panic grips, vertical glances, adventurous riders,
  nearby dismounts, boundary retreats, and brief dizziness. Close ledges permit crossings.
  Windows closing in prompt a retreat along the ledge, or a hop down to exposed support when both
  sides close; abrupt movement can briefly launch a bold rider.
  Existing staircase routes can repair one changed step, with clearer squeeze entry/exit poses.
- Frequently occupied surfaces become temporary hangouts. Bold creatures can make short dangling
  commutes, with continuous hand contact and a pull-up at the end.
- Ordinary encounters can become small games. Following turns into a chase, a procession, or a
  route to copy; a solo flourish gathers a dance circle or a tug over a plaything; sustained mutual
  gazes become staring contests; playful company vaults over one another, plays keep-away, passes
  "it" along, takes turns at a gap, or contests the middle of a ledge. Resting company piles up
  beside a companion. A creature can be invited to try a gap another just cleared, and answer with
  an attempt, a nervous approach, or a refusal. Every invitation can be declined, and a refusal is
  respected for a while.
- Company creeps around a sleeping companion, and a playful one may pester a rested friend awake in
  capped attempts. A creature that still needs its rest sleeps through it.
- Three games about the desktop's own shape. Two companions race across the windows to a ledge
  they can both reach, each by the route its own nerve allows, and the race replans or is called
  off if the finish line closes. Standing at the end of a high ledge can start a round of
  the-floor-is-lava, with visible reluctance near the edge, crossings that read as saves, and a
  round that ends the moment somebody touches the floor — safety always permits the landing. And
  one companion hides around the far end of a surface while the other counts and then searches,
  using only where it last actually saw them.
- The journal groups moments by Today, Yesterday, and date in your own local time, filters to one
  companion, and keeps up to eight moments pinned above the rolling sixty-four. A pin names an
  existing moment, so it can never say something the journal did not.
- A scrapbook records the first time each of the eight kinds of trinket was found, with a drawing,
  a short description, the date, and who found it — still named even if that companion has since
  left. Colonies from before this release simply start theirs empty.
- The home page now previews the corner as it really is: the colony house with the decorations it
  has earned, a cottage for each companion, and the belongings along the same ground line, placed
  by the same functions the desktop places them with. Looking at it never calls the colony home.
- A charcoal-and-sage dark appearance alongside the cream one, an option to follow the system, and
  modest text scaling up to 150%. Keyboard focus is drawn in the accent colour in either theme.
- An optional soft outline behind creatures, for bright or busy wallpaper. It is baked into the
  existing artwork, reads nothing from the desktop, and never changes where you can click.
- An opt-in weekly routine can move between your saved Work and Relax presets at times you choose,
  up to fourteen changes a week. It shows what is in force and what is next, yields to a manual
  choice until the next change, and applies only the routine intended right now — a machine that
  slept through a week of changes wakes into today's, not through every one it missed. Showing the
  colony, pausing, and a quiet moment stay yours.
- Two riders on one moving window watch each other and show off when the ride is steady, and a
  playful creature with an eye for the cursor races a fast pass in short dashes, never leaving its
  display or touching input.
- Games carry at most one temporary plaything, held in someone's hands and gone when the game ends.
  Every game has explicit joining, leaving, timeouts, bounded turns, and a cooldown before the next
  one, and none of them are written to the journal.
- Curious creatures can explore a newly connected display through a short, continuous habitat
  route. Display loss recovers displaced creatures immediately, with space between them, followed
  by reorientation. Stable display keys distinguish removal from identifier or DPI changes.
- Fast cursor passes draw brief glances; repeated local movement can invite investigation or
  cautious withdrawal. Personality and learned trust modify the response. Cursor warps, disabled
  reactions, missing input, and interrupted observations clear the invitation.
- Nearby creatures notice new windows, approach safe edges, react to sudden growth according to
  temperament, and briefly search after a recently used surface disappears. Several local window
  moves can attract curiosity; exposed overlapping tiers encourage climbing, while empty desktop
  space encourages roaming when no ledge is reachable.
- Watchers now react in their own time rather than together: each one notices, gasps briefly at a
  catch or a fall, shows concern, and settles. Timid companions cover their eyes through the
  frightening part, playful ones celebrate a real success, and a companion facing the other way is
  slower to look up. Window, cursor, and display reactions all read through the same stages.
- Creatures keep their own walking, resting, greeting, and recovery cadence, so the same creature
  always moves like itself without any change to how it looks.
- Staircases are chosen to suit the creature climbing them: how far it will rise or drop depends on
  temperament, liveliness, learned climbing, and tiredness, and a route that doubles back is passed
  over for one that keeps going. Each step is looked at before it is taken.
- Companions watch an investigator or startled rider with staggered gaze, concern, and recovery.
  Short approaches reserve space around companions and existing landings, stop when blocked, and
  respect habitat restrictions and reduced motion. Window observations and reactions remain transient.
- A native cream-and-forest colony interface inspired by the creature cards: portrait profiles,
  life-history tiles, a short optional introduction, journal, home editor, and dedicated studio.
- Four-candidate comparisons with optional six-fps movement/expression previews and color/body
  locks for the next random set. Reference images and shared codes have explicit previews.
- Shared-creature adoption into existing colonies or a confirmed, unkept replacement. Original
  appearance and personality survive exactly; unrelated creatures and their histories remain intact.
- A local journal capped at 64 typed moments: arrivals, discoveries, learned preferences, new close
  friendships, completed rituals, keepsakes, and decorations. Repeated moments are throttled.
- Home corner/display selection, earned-decoration visibility, and ordered keepsake slots using
  existing village placement and behavior influences.
- Temporary 15/30/60-minute quiet moments, early cancellation, and two saved Work/Relax behavior
  routines. Quiet expiry uses the normal world tick and survives relaunch.
- Full-colony JSON export/restore, bounded input validation, and preserved recovery copies.

### Changed

- An audience now watches what a game is actually about, and keeps up when it changes hands: the
  companion holding the toy, the one who is "it", the one standing on the contested spot. Watchers
  stay for as long as the game lasts rather than being released partway through a long one, and a
  companion leaping a gap during a game reads as the risk it is, so a timid watcher may look away.
  In hide and seek the audience follows the seeker, never the hider.
- Turning off "Explore application-window ledges" now keeps creatures on the floor. The preference
  was already respected everywhere else and not in the ordinary decision to go and perch.
- A kept journal moment stays kept. Once the rolling sixty-four moved past it, a pinned moment
  became invisible while still occupying one of the eight slots, with no way to unpin it.
- A desktop with more than sixty-four windows no longer switches every behavior off. The frontmost
  sixty-four are watched, chosen the same way the route planner chooses them, and windows past the
  end are never mistaken for windows that closed.
- A window dragged straight upward no longer sends its rider on a sideways scramble that could not
  have helped, or stretch the ride past its own ending.
- The settings window: "About & backups" could not be reached at the smallest window size with the
  largest text, checkboxes stayed small beside scaled-up labels, and the dark theme's navigation
  rail was brighter than the page it sat on, with inactive tabs standing out more than the
  selected one.
- Formiga uses about a twelfth of the CPU it did and about 40% less memory. Creatures' click
  targets no longer chase them across the screen while the cursor is elsewhere, the desktop is
  scanned quickly only while a window could be moving under a creature, which application owns
  each window is remembered rather than asked again every scan, and on a Retina display at an even
  creature size the overlay draws at half resolution without losing a single pixel of detail.
- Save version 14 migrates v1–v13 without replacing creature identities, bonds, recipes, learned
  history, or preferences. Pins, the scrapbook, appearance preferences, and weekly routines all
  start empty on an older colony; none of them is invented from an existing discovery count.
  Existing colonies skip onboarding; new colonies receive the introduction.
- The settings artwork budget is 416 KiB. The home preview now draws the whole village from the
  same 128px village atlas the desktop samples, and the scrapbook adds one 16px drawing per
  trinket variant; neither grows with the size of the colony.
- Anything a creature is carrying now rides at one fixed point in front of its face, mirrored with
  the way it is facing and kept inside its own frame, so a toy is clipped and covered along with
  whoever holds it and a hand-off reads as one creature passing something to another rather than
  two objects swapping places in mid-air.
- The tray groups secondary preferences and diagnostics, with quick access to a 30-minute quiet
  moment. Habitat presets use readable labels and show a monitor map; exact coordinates are advanced.
- Copy/save/apply/export actions provide feedback. Preferences show unapplied changes and are
  acknowledged after successful saving. Milestone bubbles carry a small growth sprout.

### Fixed

- Failed colony loading no longer overwrites either original file with a new colony. A temporary
  session offers restore or an explicit fresh start after preserving recovery copies. A valid backup
  is retained when repairing a corrupt primary, and a missing primary can recover from its backup.
- Settings texture deltas are explicitly consumed, including recoverable GPU-surface failures.
- A staring contest is decided by who is steadier rather than by chance, ends early if something
  nearby distracts one of them, and watchers look between both contestants before settling on
  whoever broke first.
- Dragging one edge of a window is treated as a resize rather than a move, so it no longer startles
  riders as though the whole window lurched. A window whose native identifier changes while its
  frame stays put keeps the creatures standing on it instead of dropping them.

### Resource budget

- No new dependency, runtime, background worker, polling loop, desktop atlas, or overlay draw call.
- UI artwork is cached on demand, bounded by a 416 KiB texture budget (excluding the existing egui
  font/window resources), and released on close. Studio playback is opt-in and respects reduced
  motion; hidden/occluded settings windows do not schedule preview redraws.
- The journal stores only bounded typed colony moments, never desktop observations or window history.

## [0.55.6] - 2026-09-12

### Changed

- Winged creatures grow actual wings rather than large accent nubs. Each membrane keeps a lit
  leading edge and a shaded underside, and carries a tip up and out past the shoulder so a wing
  is never read as another arm. One of three structures is drawn over that: feathered quills,
  ribs reaching a drawn-down tip, or a pale panel behind a darker outer rim.
- The wing a creature grows comes from bytes already in its recipe, so wings vary between
  creatures, stay the same every time one is drawn, and travel intact inside a shared code. The
  recipe is still 16 bytes and existing creatures keep their exact appearance.

## [0.55.5] - 2026-09-12

### Added

- The blob returns as a body plan of its own, alongside round, upright, four-pawed, and winged. It
  is one soft mass that carries its face directly, with no separate head, a rounder minimum
  footprint, and stubby feet, and it composes with the same ears, tails, markings, and colors as
  every other plan. Compact, blobby reference images can reach it too.
- Every colony member after the first gets a house of its own beside the colony house: a full-size
  cottage for an adult and a matching half-size one for a mini, in the house's own style and
  palette. The corner grows into a small village as the colony does.

### Changed

- Loose objects have left their keepsake cubbies. Houses and belongings are laid out by one walk
  along a shared ground line, so a belonging rests on the ground between the houses and can never
  land on one.
- Shelter decorations attach to the silhouette they belong to. Banners hang from the actual
  roofline, lamps mount on the wall, ornaments sit on the real peak, and stones and flowers rest on
  the ground. Only the two ground pieces still drift, and only by a pixel.
- Toys, snacks, drinkware, and found trinkets are coloured against the creature carrying them
  rather than from its coat, so a belonging reads as a separate object instead of another marking.
- The README covers what someone actually needs to know to use Formiga, and the project no longer
  describes itself as a portfolio preview. The `portfolio-hero` and `portfolio-demo` tools are now
  `hero-image` and `demo-animation`, and the release workflow is named `release`.
- The shelter sheet shows each style plain and fully decorated; the home-yard sheet shows a full
  village at both corners.

### Compatibility

- Existing creatures keep their stored design and appearance. The blob occupies the last body index,
  so earlier recipes and version 2 codes decode exactly as before; a code carrying a blob needs
  v0.55.5 or newer. Save version 12 is unchanged.

### Performance

- Dwellings share one 128×128 shelter atlas in place of the previous 64×64 texture, so a full
  village is at most four quads against a single texture, sampler, and bind group. Belonging colors
  are derived once per atlas build. Frame budgets, sprite dimensions, and the four-creature cap are
  unchanged.

## [0.55.0] - 2026-09-12

### Added

- A bounded modular creature framework: four rounded body plans combine with six ear styles,
  five tail choices, safe head/body/leg proportions, muzzle patches, seven marking treatments,
  and custom coat/accent colors. Big expressive eyes and a mouth remain part of every design.
- Image-guided construction uses temporary dominant/accent color bins and silhouette cues to
  adapt 512 safe candidates, preserving source aspect ratio and transparent backgrounds. This is
  a cute reinterpretation, not object recognition; no model, network request, or new dependency.
- Version 2 shared creature codes carry the exact compact design. Version 1 codes and legacy
  creatures retain their original appearance; save version 12 accepts every previous save version.
- Reproducible generation and house-yard preview sheets, plus compatibility and layout checks.

### Changed

- House objects occupy at most eight fixed spots in a compact two-row yard beside the house,
  following its corner, display, and scale. Unavailable spots stay hidden rather than scattering;
  the yard appears only with the house and uses its existing object atlas and draw budget.
- Objects sit in small stackable keepsake cubbies baked into that atlas; decorations now anchor
  to each shelter's actual roof and walls rather than floating at fixed canvas heights.
- Stones and flowers sit closer to the shelter, and the lamp is mounted beside the wall.
- New minis inherit their parent's design family and colors with bounded variation. Preview
  acceptance, saves, cards, and shared codes preserve custom designs and palettes.
- README, privacy, architecture, and performance documentation describe the current version.

### Performance

- Design recipes occupy 16 bytes each in memory; no source image survives generation. Existing
  48×48 body frames, 16×16 face frames, animation caches, and the four-creature cap are unchanged.

## [0.51.6] - 2026-09-05

### Fixed

- When the house appears, creatures immediately walk toward their resting spots from their current
  positions. Creatures on ledges descend first, and everyone uses the resting pose only on arrival.
  Walking respects pause and pet reactions, resumes after relaunch, and stops when the house is
  dismissed. The existing house timing, colony spacing, and save version 11 remain unchanged.

## [0.51.5] - 2026-09-05

### Changed

- Creature-to-creature greetings, play, following, discoveries, and shared rest now use stable
  side-by-side staging marks instead of converging on the same point. Companions continue tracking
  one another when they move, but their silhouettes, faces, paw gestures, and activity motifs stay
  readable during the interaction.
- Playful and dynamic choices receive a modest lift: solo and social play, greetings, and sprints
  compete more often with passive idling, while climb-watching, playful interruptions, and the rare
  squabble occur slightly more often when their existing relationship requirements are met.

### Fixed

- Soft-quadruped gesture paws use a compact cat-specific reach and chest-rooted placement, keeping
  long generated forelimbs from crossing the body or obscuring the face. Stored genomes and save
  version 11 remain unchanged.

## [0.51.0] - 2026-09-02

### Changed

- Soft quadrupeds read as cats. Filled triangular ears layered from outline, coat, and inner-ear
  colors sit on the crown, a smaller head carries a muzzle and nose, the tail is carried up off the
  rump, and all four paws stay planted in every action that does not visibly use them.
- Hoppers read as rabbits. Long upright ears—or a lop pair—carry an inner-ear streak, the tail is a
  cotton puff behind the rump, the hind feet are longer and planted forward, and a rounder, lower
  crouch replaces the upright egg while leaving headroom for the ears.
- Ear and tail genes now shape those features instead of removing them, so no cat or rabbit rolls a
  genome without ears or a tail. Style, size, and length still vary each one, and the rounded,
  folded, tufted, and lop variants remain distinguishable. Blobs are unchanged.
- Every change is in the renderer, so save version remains 11 and genome generation is untouched.
  Existing colony members keep their exact stored genome and simply get the new rig, and a
  `FORMIGA-…` seed code still imports the same creature it did in v0.50.0.

## [0.50.0] - 2026-09-02

### Added

- An entirely local PNG/JPEG reference matcher in the Colony Creature Studio. It decodes at most a
  16 MB, 4096×4096, 16-million-pixel image, compares palette, silhouette, proportion, symmetry, and
  appendage cues against exactly 512 valid procedural candidates, and presents the closest normal
  Formiga genome before any save change.
- Random full-size creature previews plus explicit add, replace, and remove controls. A persistent
  Keep toggle protects chosen creatures from both individual replacement and confirmed bulk
  regeneration.
- Persisted adult/mini roles and mini parentage. Colonies retain at most four creatures and three
  full-size adults; no adult receives more than two minis, and existing minis rebalance evenly when
  adults join, using the oldest adult as the deterministic tie-break.

### Changed

- The one-hour and one-week calendar arrivals are minis. The one-calendar-month arrival is a new
  full-size adult whenever an adult slot is open. Newly accepted full-size adults can receive minis
  on the same one-hour and one-week cadence, subject to colony and per-adult caps.
- Accepted reference matches store only an ordinary procedural seed, fresh birth, and fresh compact
  history. Source pixels, file paths, metadata, extracted features, and temporary preview textures
  are discarded and never enter the save or a network request.
- Save version 11 deterministically classifies legacy first creatures as adults and later creatures
  as minis cared for by the first. Every prior creature, ID, resolved appearance, name, birth,
  memory, tendency, routine, relationship, object, shelter, position, and setting is preserved;
  legacy colonies are never truncated to satisfy the new generation caps.

### Fixed

- Removing an adult now deterministically reparents its minis, and the final full-size adult cannot
  be removed. Replacement also reparents dependents and rebuilds bounded relationships without
  leaving stale runtime state.

## [0.47.0] - 2026-09-01

### Added

- On-demand 960×600 PNG creature cards from each Colony profile. The illustrated keepsake uses the
  creature's generated sprite and palette, cozy pixel scenery, learned descriptor badges, family,
  UTC birth month/year, and a deliberately abbreviated seed glimpse.
- A native save dialog with a Unicode-safe suggested filename and explicit PNG filter. Cancelling
  the dialog performs no render and creates no file.
- A deterministic `formiga-tools creature-card` preview command and checked-in reference card for
  visual review of the release artwork.

### Changed

- Card canvases, font atlases, and PNG buffers are created only after the user chooses a destination
  and are released when export finishes. The normal simulation and renderer retain no card state,
  texture, worker, or idle allocation.
- Exported PNGs contain only the visible read-only profile fields and ordinary pixel data. They omit
  the full seed, memory JSON, relationship values, device data, screen information, source paths,
  and hidden text metadata.
- Save version remains 10. Card export is read-only, so every v1–v10 colony remains compatible and
  no creature identity, name, history, relationship, object, or shelter state is rewritten.

## [0.46.0] - 2026-09-01

### Added

- Exact offline creature sharing through a case-insensitive `FORMIGA-…` code. The grouped
  Crockford Base32 payload contains a format version, original generation, full 256-bit origin
  seed, and four-byte checksum.
- “Copy seed” on each read-only Colony profile, plus a General-tab import field that validates the
  prefix, grouping, length, alphabet, version, generation, padding, and checksum before any state is
  changed.
- An explicit colony-replacement acknowledgement for import. The recreated creature begins as
  colony order zero with a fresh birth, memory, learned state, routines, relationships, objects,
  home, and companion schedule.

### Changed

- Imported appearances, innate personalities, display scales, IDs, and behavior seeds reproduce all
  four possible source generations byte-for-byte. Custom names and lived history are intentionally
  not included.
- Future companions use a deterministic colony seed derived from the shared origin, preventing the
  source generation from reappearing in its own imported lineage. Existing visibility, habitat,
  motion, and application settings are retained.
- Save version remains 10. Seed codes use the already-persisted immutable `CreatureOrigin`, so every
  v1–v10 colony remains compatible and no save migration or network access is introduced.

## [0.45.0] - 2026-09-01

### Added

- Six deterministic shelter decorations: leaf, banner, stone, flower, lamp, and roof ornament. A
  colony earns one unique decoration every four to nine UTC days and retains at most six.
- Decoration selection reflects the dominant compact colony state across creature memories, bond
  scores, the last ritual, and accumulated colony objects, with seed-derived deterministic
  tie-breaking.

### Changed

- Decorations are baked into the existing procedural 64×64 shelter canvas. The GPU regenerates and
  uploads that one texture only when the shelter genome or bounded decoration list changes; normal
  rendering retains the existing shelter quad and draw call.
- Save version 10 adds only the decoration list, next timestamp, and ordinal inside the existing
  home state. Deterministic v1–v9 migration preserves every creature, bond, ritual, object, setting,
  custom name, memory, tendency, routine, birth time, home identity, and resolved genome.
- Overdue colonies receive at most one decoration before scheduling the next date from the current
  maximum-seen UTC time. Duplicate or excess saved decorations are canonicalized to six unique
  typed values without affecting the rest of the colony.

## [0.44.0] - 2026-09-01

### Added

- Eight deterministic static colony-object families: pillows, toys, plants, blankets, paper scraps,
  pebbles, lamps, and cups. A colony retains at most eight objects, each with a stable ID, display,
  normalized position, and semantic role.
- A deterministic three-to-seven-day UTC object schedule. An overdue colony receives at most one
  object before the next timestamp is scheduled from the current time, so downtime never replays a
  backlog.
- One seed-derived 128×16 object atlas and at most eight cached static quads per display. Object
  vertices rebuild only when the objects, habitat, display geometry, scale, or colony seed changes.

### Changed

- Nearby objects contribute role-specific sleep, play, comfort, social, or curiosity utility at
  existing action-selection boundaries, capped at `+0.25` without adding actions or simulation.
- Save version 9 adds only the bounded colony-object projection and its next schedule timestamp.
  Deterministic v1–v8 migration preserves every existing creature, bond, ritual, setting, name,
  memory, tendency, routine, birth time, home, and resolved genome.

### Fixed

- Objects whose saved display or normalized position is no longer valid now snap to the nearest safe
  habitat floor or shelter area instead of disappearing or escaping the configured habitat.

## [0.43.0] - 2026-09-01

### Added

- A bounded runtime graph for overlapping window tiers, with deterministic routes of at most four
  hops or climbs through the existing window-journey system.
- Narrow-gap recognition for horizontally separated windows with 10–28 logical points of space and
  at least 64 points of overlapping height. Eligible creatures can traverse the gap with a new
  runtime `SqueezeWindow` state that reuses the ordinary six-frame traversal clip.
- A temporary 0.72× horizontal body-and-face quad scale during squeezes. No collision engine,
  physics body, texture regeneration, or additional atlas frame is introduced.

### Changed

- Route scoring combines bounded learned climbing, exploration, cursor trust, cursor invitations,
  and preferred-region hints while preserving the creature's innate utility behavior.
- New runtime action code 24 is appended after all prior routine codes, leaving persisted routine
  keys 0–23 byte-for-byte stable. Save version remains 8 and all v1–v8 colonies load unchanged.

### Fixed

- Multi-tier and squeeze routes retain the exact supporting rectangles and cancel immediately if
  the topology hash or either supporting window changes, settling the creature onto a safe habitat
  surface rather than following stale geometry.

## [0.42.0] - 2026-09-01

### Added

- A runtime-only `DesktopTopology` derived from safe visible-window rectangles, bounded to 64
  windows and 96 landmarks. It recognizes isolated window islands, exposed top corners, and slow
  moving platforms without reading titles, pixels, URLs, or document content.
- Privacy-safe cursor invitations: dwelling within 24 logical points of a ledge for 1.5 seconds at
  under 25 points per second can coax a sufficiently trusting creature toward that ledge.
- Geometry-aware corner peeks and island preferences that reuse existing inspection, gaze, perch,
  climb, hop, and riding actions with no new atlas frames.

### Changed

- Desktop topology rebuilds only when the bounded visible-window geometry hash changes. Calm
  platform motion uses the existing attachment behavior, while successful rides continue to feed
  compact experience memory through the existing 60-active-second observation projection.
- Save version remains 8. v1–v8 colonies load without an additional schema migration, and topology,
  cursor dwell, window landmarks, and prior geometry are never serialized.

### Fixed

- Exposed-corner and island classification remains bounded and deterministic across negative
  virtual-desktop coordinates, overlapping windows, display scaling, and rapid geometry changes.

## [0.41.0] - 2026-09-01

### Added

- Rare deterministic colony rituals scheduled 12–48 hours apart: picnics, group naps, floor races,
  shelter gatherings, two-creature catch games, group presentations, hatch days, quiet-day huddles,
  and late-night sleep piles.
- A runtime-only `ColonyPlan` that gathers eligible creatures and coordinates existing actions and
  habitat-safe target points. Rituals use the ordinary behavior-selection cadence and add no new
  animation atlas, physics system, polling loop, or persisted event history.
- Local-time hatch-day and late-night eligibility with UTC fallback. Reduced motion substitutes
  calm rituals for races, while idle and unchanged geometry can permit a privacy-safe quiet huddle.

### Changed

- Save version 8 persists only the next ritual timestamp, last kind, ordinal, and hatch-day
  acknowledgement. Deterministic v1–v7 migration preserves all creature identity, appearance,
  custom names, memories, tendencies, routines, current state, and bond scores.
- An overdue ritual waits for a safe action boundary, runs at most once, and schedules its next
  occurrence from the current time instead of replaying anything missed during downtime.
- Rituals cancel safely when the colony is hidden, paused, dragged, tossed, or loses valid display
  geometry. Interrupted rituals retry after a deterministic two-to-six-hour delay.

### Fixed

- A long-running multi-creature overlay could remain transparent after the presentation surface
  became repeatedly occluded or timed out. The renderer now reconfigures and redraws a stalled
  surface automatically, grows its bounded vertex buffer if needed, and no longer requires an app
  restart to recover.
- Creatures whose native monitor identifier changes after sleep, hot-plugging, or a display-mode
  transition are rebound to the monitor containing their saved position instead of remaining alive
  but absent from every overlay.
- v7→v8 migration preserves already-canonical relationship scores byte-for-byte rather than
  rebuilding them as legacy relationship records.
- Creatures could disappear from a desktop and stay missing until every window covering the screen
  was hidden, and revealing them on one macOS Space left the others empty. Full-screen occlusion
  hid the colony by ordering the shared overlay window out, which detached it from every Space at
  once; it then rejoined only whichever Space was active when it was ordered back in. Full-screen
  apps now suppress drawing instead, so the overlay stays attached to all Spaces, and its
  all-Spaces collection behavior is re-applied on every hide/show cycle.

## [0.40.0] - 2026-08-31

### Added

- Compact persistent bonds for every unordered creature pair. Affinity, familiarity, playfulness,
  and avoidance use exactly four raw score bytes per pair, with at most six pairs in a four-creature
  colony.
- Calm five-minute proximity observations and completed greetings, shared rest, play, discoveries,
  homecoming greetings, climb watching, toss concern, toy stealing, and harmless squabbles now
  adjust bond scores through the existing ephemeral `WorldEvent` projection.
- Target-aware sequences that reuse `Follow`, `Sleep`, `PresentDiscovery`, `SocialPlay`, `Greet`,
  `InspectScreen`, and `ReactToWindow`. Creatures can follow a preferred companion, sleep beside it,
  bring it a discovery, steal its temporary toy, greet it after shelter visits, watch it climb, and
  react when it is tossed without adding relationship-specific animation frames.
- Read-only qualitative bond and playfulness summaries in Colony profiles.

### Changed

- Social utility now combines innate personality with bounded pair scores. Positive contact can
  reduce avoidance, while stressful or competitive encounters can increase it; scores saturate
  safely and never rewrite a creature's genome.
- Runtime bond plans refresh a moving target's position and cancel safely if that target is missing,
  sleeping, homebound, tossed, removed, on another display, or otherwise unavailable for the
  selected interaction.
- Five-second milestone thought bubbles are now intentionally blank. Learned descriptors remain
  private until the user chooses to inspect the creature's read-only Colony profile.
- Save version 7 migrates every v1–v6 colony deterministically. Legacy per-creature relationship
  floats become canonical shared pair records, reciprocal values are averaged, and all creature
  identity, generated appearance, custom names, birth times, memories, tendencies, routines,
  positions, and settings are preserved.
- Relationship diagnostics retain only the `bond_interaction` event category; names, coordinates,
  scores, targets, and memory payloads remain absent from logs.

## [0.39.0] - 2026-08-31

### Added

- Click-without-drag petting with a visible affectionate response that reuses the greeting body
  clip and adds no creature-atlas frames.
- Compact typed memories for pets, tosses, placements, interrupted and uninterrupted sleep,
  ledges, window rides, climbs, discoveries, play, and home visits. One-minute active observations
  update accumulated state and are discarded; cursor paths, coordinates, layouts, and event history
  are never saved.
- Eight bounded learned tendencies for cursor trust, sociability, climbing, sleep security,
  exploration, play, home affinity, and routine. Their combined utility contribution is capped at
  ±0.35 and contrary experiences can reverse every learned preference.
- Deterministic cozy names and a Colony settings tab with learned descriptors, age, discoveries,
  favorite display/region, and closest companion. Only names are editable; 1–24 trimmed Unicode
  scalar values are accepted while control characters and line breaks are rejected.
- Persistent profile badges with ±35/±25 descriptor hysteresis and optional five-second milestone
  bubbles. Bubbles are globally singular, throttled to once per creature per 12 active hours, and
  rendered into a temporary texture that is released when the notice ends.
- `ActionChoice` targets for creatures and points, allowing repeated placement to gradually guide
  ordinary traversal toward a preferred 3×3 display region.

### Changed

- Save version 6 replaces unbounded string-keyed habits with a fixed twelve-slot numeric routine
  table and migrates the twelve strongest v1–v5 entries. It also adds stable creature origin,
  colony order, name, memory, and tendency records within a 192-byte raw-memory and 2 KiB serialized
  per-creature budget.
- Every world event passes through the compact projection path before it can be drained. Diagnostic
  logs retain event categories only, never names, coordinates, relationship values, or memory
  payloads.
- Direct manipulation now tracks maximum cursor excursion. Gestures at or below six logical points
  are pets; larger gestures retain precise placement, tossing, cancellation, and in-flight re-grab.
  Petting a homebound creature no longer dismisses its shelter.
- Dangling art is raised two source pixels so hands sit on the window edge. Upward routes now lift
  and move inward throughout a continuous climbing mantle, removing the brief landing-pose hitch
  before a creature settles onto a ledge.

## [0.38.1] - 2026-08-31

### Changed

- Additional creatures now join a colony one hour, one week, and one calendar month after it is
  created, while the default colony remains capped at four creatures.
- Calendar-month arrivals preserve the UTC time of day and clamp end-of-month dates safely, so a
  colony created on January 31 receives its monthly arrival on February 28 or 29.
- Overdue arrivals retain the existing 15-second reveal spacing and maximum-seen UTC guard, so
  relaunches and clock rollback cannot skip, duplicate, or remove a creature.
- Save version 5 records each creature's birth timestamp and deterministically reconstructs birth
  dates for v4 colonies without replacing their existing shelter state.

## [0.38.0] - 2026-08-28

### Added

- Low-frequency `ClimbWindow`, `Dangle`, `InspectScreen`, and `PresentDiscovery` activities with
  four-frame family-specific poses, expressions, gaze, and static reduced-motion variants.
- Staged upward window routes that traverse to the nearest inner edge, climb at 44–62 logical
  points/second, and mantle onto the ledge; downward transfers retain the existing hop.
- Geometry-only inspection landmarks at safe-region and window thirds, per-creature dangle and
  inspection cadence, and one colony-wide discovery cadence. All ambient countdowns stop while
  Formiga is paused or hidden.
- Eight deterministic gems, keys, leaves, shells, charms, and relics per creature, pre-baked into
  one appended layered-texture row and shown with a temporary third quad only during discovery.
- Fast-release creature tossing with a fixed three-sample cursor history, capped launch velocity,
  gravity, swept ledge/floor collision, one soft bounce, a three-second recovery limit, and final
  landing events. Slow releases retain precise placement.
- An accelerated ambient-art sheet covering every family, new action frame, placement mode, and
  discovery variant.

### Changed

- The body atlas remains at 90 unique frames by reusing the dragged clip for `Tossed`; the exact
  combined body/face/trinket texture budget is 1,161,216 bytes per creature under a 1.2 MB limit.
- GPU sprite placement and alpha-aware interaction proxies share a handhold-relative contract for
  dangling art.
- Drag update and release commands now carry normalized cursor velocity and distinguish placed from
  tossed outcomes. Paused, reduced-motion, and disabled-window-ledge modes retain non-ballistic safe
  behavior.
- A defaulted transient `activity_variant` keeps existing v4 saves compatible without a version bump;
  interrupted ambient activity and toss flight reload as idle and no discovery collection persists.

## [0.37.1] - 2026-08-27

### Fixed

- Creatures were hidden on any monitor covered by a driver HUD. The NVIDIA GeForce overlay keeps a
  window sized to the primary display for as long as the driver is loaded, and fullscreen app
  occlusion counted it as a fullscreen application, so creatures disappeared on that monitor
  whenever the default occlusion setting was on. Windows that cannot be activated, are
  click-through, or are layered tool windows are no longer treated as ordinary application windows,
  which also stops creatures from walking along an invisible ledge across the screen.

## [0.37.0] - 2026-08-27

### Fixed

- Creatures were invisible on Windows overlays. The overlay needs `WS_EX_LAYERED` for reliable
  cross-process click-through, but a plain HWND swap chain cannot keep per-pixel transparency while
  that style is set, so every creature rendered blank. Overlays now present through
  DirectComposition, which can target a layered HWND without discarding alpha.
- The Windows overlay surface now requests premultiplied alpha. DirectComposition composites
  `DXGI_ALPHA_MODE_PREMULTIPLIED` only, and the previously preferred `PostMultiplied` mode maps to
  `DXGI_ALPHA_MODE_STRAIGHT`, which DXGI does not support for composition swap chains. macOS keeps
  `PostMultiplied`, the only transparent mode CAMetalLayer reports.
- Layered window attributes are initialized so the overlay HWND is presented at all, and the
  requested input mode is reapplied after each hide/show cycle because winit rebuilds native window
  styles when showing a window.

### Changed

- Windows overlays now require a DX12-capable adapter. DirectComposition is the only path that
  preserves per-pixel alpha on a layered, click-through window, so the overlay instance no longer
  falls back to the Vulkan or OpenGL backends.

## [0.36.6] - 2026-08-27

### Added

- Optional once-daily and manual GitHub release checks in the tray and About screen.
- Background downloads for exact-platform DMG/MSI assets with size limits and mandatory SHA-256
  verification before the installer can be opened.
- Windows MSI handoff with clean Formiga shutdown and macOS DMG handoff for manual replacement.
- Autonomous eating, drinking, and short sprinting behaviors with distinct drive outcomes.
- Deterministic balls, yarn, tossed leaves, snacks, cups, and bowls derived from each creature's
  existing appearance genome and pre-baked into its animation atlas.
- Family-specific hand and front-paw poses for play, eating, drinking, and sprinting.
- A generated passive-activity art sheet for reviewing every body family.

### Changed

- Tagged release versions now flow into the binary, macOS bundle, Windows MSI, and artifact names.
- Solo play now visibly manipulates a generated toy instead of relying on an effect motif alone.
- Desktop scheduling treats sprinting as spatial motion while eating and drinking remain low-cost
  pose-only clips.
- Homebound creatures are spaced by their drawn width instead of a fixed 18 points, so the colony
  no longer stacks onto a single point at the shelter.
- Creature sprites are seated by each creature's authored under-body clearance, putting their feet
  on the surface they stand on rather than hovering above it.

### Fixed

- Creatures at the shelter could not be picked up. Interaction proxies were positioned before they
  were resized, and on macOS that offsets the window by the size difference; because both calls
  only run when the value changes, a motionless creature never corrected it.
- A press landing on an overlapping interaction proxy is resolved against the creature alpha masks,
  so clicks reach the creature actually drawn under the cursor.
- A drag whose mouse release was never delivered to the proxy window no longer wedges the session
  and blocks every later grab.

## [0.31.0] - 2026-08-26

### Added

- Default-on full-screen application occlusion on macOS and Windows, detected exclusively from
  safe display and window geometry.
- An Applications setting for opting out of automatic full-screen hiding.
- A close-up coral mascot app icon, peeking from a mint shelter with expressive eyes and hands,
  designed to remain readable down to system-tray sizes.

### Changed

- Replaced the fixed 50 Hz active wake-up with adaptive 4–20 Hz simulation deadlines.
- Capped moving presentation at the 20 Hz simulation rate and matched pose-only presentation to
  each authored animation's actual frame rate.
- Native drag-proxy position, size, visibility, and generated alpha masks are now cached.
- Empty or fully occluded monitor overlays stop presenting after one clearing frame.
- Full-screen displays hide their overlay and interaction proxies, preventing compositor work and
  invisible input interception while Formiga is covered.
- Application owner identity lookups are deduplicated within each desktop-window scan.
- Application-occlusion geometry is recalculated and its GPU uniform uploaded only when window or
  rule state changes.

## [0.25.0] - 2026-08-26

### Added

- Layered face atlas with eleven expressions, nine gaze directions, and open/half/closed eyelids.
- State- and activity-aware expression resolution with deterministic irregular blinking.
- Family-specific blob pseudopods, hopper mitten hands, and quadruped front-paw gestures.
- Pre-baked sleep, investigation, play, greeting, social, and startle effects.
- Expression and gesture art-lab contact-sheet commands.
- Deterministic v2→v3 save migration for resolved face, forelimb, and effect genes.
- Drag-to-Applications macOS DMG and normal per-user Windows installer packaging.
- Generated cross-platform application icon and first-launch Settings onboarding.
- Seeded bottom-corner colony homes with four procedurally rendered shelter families.
- Persistent 15-minute home visits and 15-minute minimum reappearance cooldowns.
- Drag-to-dismiss home behavior and calm activity-coordinated homebound poses.
- Deterministic v3→v4 migration for shelter identity and durable home timing.

### Changed

- Replaced three gaze-duplicated body atlases with one body atlas and one compact face atlas.
- Interaction masks now use the fully composited expressive frame.
- Fixed one-pixel line rasterization, improving facial and appendage clarity.
- Updated portfolio assets and release metadata for v0.25.0.
- Creatures now transfer between reachable window ledges at different heights instead of treating
  the first ledge as a permanent horizontal track.
- Release automation now publishes the current-version DMG, MSI, and portable ZIP artifacts.

## [0.2.0] - 2026-08-25

### Added

- Native settings window with General, Habitat, Applications, and About sections.
- Alpha-aware direct creature dragging, safe landing, cancellation, and gather command.
- Visible ledge journeys and immediate reactions to nearby window creation, movement, and closure.
- Habitat presets plus allowed/excluded per-display rectangles and desktop editing.
- Privacy-safe application rules and GPU visual occlusion with window-order subtraction.
- Stable display identities, macOS bundle IDs, Windows AUMIDs, and executable-hash fallback.
- Explicit v1 save migration and portfolio/release documentation.

### Changed

- Upgraded the renderer/UI stack to wgpu 30.0.1 and egui 0.36.1.
- Detailed controls moved from the tray into Settings.

## [0.1.0] - 2026-08-25

- Initial procedural desktop ecosystem foundation for macOS and Windows.
