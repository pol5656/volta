# Volta Enhanced: technical guide

The game as a native program, drawn with wgpu (Vulkan, Metal or DirectX 12). It reads the city from `public/data`. The shapes of vehicles, street furniture, trees, people and landmarks come from the model code of the original browser game, [Volta](https://github.com/jcllobet/volta/), which is run once in Node: the bake. What the bake needs of it is kept in `src/`; "the browser game" below means the original.

## Run

The [README](../README.en.md#install-and-play) has the steps. The houses, the bank and the club described below come from a newer version of the browser game than the models in `src/`, so bake from a copy of it, named in `VOLTA_JS`. It is only read. Without `VOLTA_JS` the bake uses `src/` and leaves those rooms out.

`cargo run --release -- --help` lists the options: where and at what hour to start, `--novsync`, and the checks below.

You need [Node](https://nodejs.org) 22 or later and [Rust](https://rustup.rs). `npm ci` must come first: without it the second step stops at `Cannot find module 'sharp'`. On Windows, Rust also asks for the Visual Studio C++ build tools. [`run.bat`](../run.bat) does all the steps there: it pulls, names what is missing, bakes only when `src/`, `public/` or the bake has changed (it notes what it baked from in `assets/.volta-made`), builds and starts the game.

Sound goes through ALSA on Linux: building needs its headers (`alsa-lib-devel` on Fedora, `libasound2-dev` on Debian and Ubuntu).

| Key | |
| --- | --- |
| W A S D, arrows | ride, walk, drive, steer |
| Shift, Space, C | sprint, jump (handbrake in a car), skid on the bike or drop to the ground on foot |
| Click, X | on foot: shove; on the bike the bell, in a car the horn |
| 1 to 7 | on foot: wave, dance, clap, fold the arms, hands on the hips, telephone, sardana |
| E | whatever the line at the foot of the screen offers: board, get off, hire or return a bike, take a car or a boat, talk, start an errand; otherwise the bell |
| Z | off the bike and on again |
| F | follow the person nearest to you, or leave them; Space skips to the end of what they are doing |
| Tab | the pigeon, and back |
| as a pigeon | the mouse points where to fly, or A and D turn; W flaps, Space beats the wings and climbs, Shift folds them and dives, S brakes and lands, E or a click drops a gift. On the ground W walks, Shift trots, E pecks and Space takes off |
| J | journal: activities, what is on in town, missions, errands, interviews, the feasts of the year, the film |
| P | camera: wheel to zoom, click to take the picture |
| 8 | on foot: throw crumbs to the pigeons |
| I | language: Catalan, Spanish, English |
| Mouse, Q | look round: click once and the mouse turns the camera |
| Right click | held: look behind |
| Esc | the menu, with the options; the game waits |
| Wheel, V | nearer or further, own eyes |
| T, `,` and `.`, G | later in the day, an hour back or on, the next day |
| U | back to the real time in Barcelona |
| K, O | weather (rain, thunderstorm, in winter also snow, dry), sound |
| F4 | sound for headphones or for two speakers |
| 9 | the next season |
| X, Y | the next station of the car radio, the radio on and off (at the wheel) |
| L | traced light: off, low, high |
| M | map: click marks a place and the way there, right click takes you there, the wheel zooms, 1 to 8 hide and show signs |
| N, B | next and previous start |
| R | back to the street |
| H, F1, F3, F11 | hide the text, help, numbers, full screen |

Progress is kept in `~/.local/share/volta/save.json` (or under `$XDG_DATA_HOME`): every half minute, when something is achieved, and on leaving. `--fresh` starts without it.

## The town and its week

The top right corner shows the day of the week, the date and the hour in Barcelona. Both decide what goes on: shops and offices open and close, metro, trains and buses keep the timetable of that day, and there are gatherings at their own days and hours (sardanes, a party in the squares, guided tours, musicians, runners). The journal lists what is on now.

No metro, train or bus is there for show: each is a run of the companies' own timetables (TMB, FGC, AMB and Renfe; [TIMETABLE.md](https://github.com/jcllobet/volta/blob/66a9fe824dafe3325cd4a6dfb3d0fbe340c4aa12/docs/TIMETABLE.md)) on that day, placed by the clock. The sign over a bus near by gives its line, where it goes and when it is due at the next stop; aboard, the list shows the stops to come. The clock starts at the real time in Barcelona and U returns to it. Days outside the timetables take the same weekday of their last whole week. Delays of the real day are not known.

Everybody has a name, an age, a job and a plan for the day, made from the day of the week and the weather. They go from one place to the next on foot, by metro (with a change if need be) or by bus, down the real stairs and aboard the vehicle that the timetable sends. Follow somebody with F and they stay until you let go, through doors and tunnels too. Of those nobody follows, the ones far away are forgotten, and new people are made where you are.

## Feasts, friends and things to do

`src/folk.rs` (`events`) says what is on. Every week: castellers at Plaça de Sant Jaume, sardanes at the Cathedral, petanca, skaters, swing, a wedding, a birthday, friends out at night, and Canaletes when Barça wins (the matches are invented). By the calendar: Reis, Sant Jordi, Sant Joan, the Festa Major de Gràcia, the Mercè, Santa Llúcia, New Year's Eve, the Tres Tombs, the correfoc of Santa Eulàlia, the chestnut sellers of autumn and the firecracker stalls of June. On Sundays there is the book and card market of Sant Antoni, and four mornings a week the auction at the Encants. Friends stand talking in squares and promenades, and fill the terraces at the hours people eat.

`src/play.rs` holds what the player can do: climb a castell, dance a sardana, play petanca, keep a ball up, play the violin for the street, eat the twelve grapes, make a round of tapas, get people to dance, feed pigeons, and photograph fifteen things for the album. Pictures are kept in `~/.local/share/volta/photos` (`%LOCALAPPDATA%\volta\photos` on Windows). The tunes are this game's own.

### A free hour

`src/leisure.rs` holds ten things people in Barcelona do with a free hour: its table `PLACES` has where, what the hint says and the hours in words, and `open()` the hours themselves. J, A free hour, lists them, those open now first, marks them on the map and can go on to the next time one opens. E begins, E or Esc leaves, and nobody is left out on the lake: they are put back where they began.

| What | Where | When | Keys | File |
| --- | --- | --- | --- | --- |
| Beach volleyball, two against two | Sant Sebastià | 10 to sunset, dry | W A S D, Space | `balls.rs` |
| Climbing along the wall | tunnel of la Foixarda, below ground | 8–22 | W A S D | `wall.rs` |
| Rowing boats | the lake of the Ciutadella | 10–18, until 20 in summer, dry | A and D an oar each, W both, S back | `row.rs` |
| The Friday skate | Carrer de Salvador Espriu | Fridays 22–23:30, dry | W, S, A, D | `skates.rs` |
| The Magic Fountain | Montjuïc | Thursday to Saturday 21–22, winter 20–21, not in November | W A S D | `shows.rs` |
| Films under the stars | castle of Montjuïc | 10 July to 5 August: Monday, Wednesday, Friday, Saturday, from 20:45, dry | 1 to 3 | `shows.rs` |
| Swapping cards | Mercat de Sant Antoni | Sundays 8:30–14 | Space, D | `trade.rs` |
| The auction | Encants | Monday, Wednesday, Friday, Saturday 7:45–9 | Space | `trade.rs` |
| Ping-pong | the Ciutadella | 7 to sunset, dry | A, D, Space | `balls.rs` |
| The maze | Horta | 10–18, until 20 in summer | W A S D, mouse, Space for a hint | `maze.rs` |

The days are those of the real ones. These hours are approximate or this game's own: volleyball, climbing and ping-pong (the real places have none), the end of the skate, the last boat, and the exact dates of the films, which change every year. Half an hour on the lake lasts 200 seconds. The film, its pictures and the tune of the fountain were made for this game, and so were the cards. The real maze is closed while its hedges are replanted, until 2027; here it stays open. The hedges one walks between are counted out again in `maze.rs` as `src/models/laberint_horta.js` does, so change both together; a test says whether there is still a way in.

To add another: a line in `PLACES`, its hours in `open()`, a struct with `Pastime`, a line in `start_leisure`, its mission in `quest.rs` and its texts in `data/words.tsv`. `bot()` says what a fair player would press, and `--do 'foot; at X,Z; wait 1; key E; pastime 240; say'` then plays it to the end.

Traffic and people on foot follow the hour, with a curve each for working days, Saturdays, and Sundays and public holidays; August, Christmas and rain change them. The curves are in `src/clock.rs`. They are estimates, not counts.

## The four seasons

The date decides the season, and nothing jumps: `src/year.rs` gives, for any day, how many leaves each kind of tree has, how far they have turned, what is in flower, how dry the grass is and how warm it is. The trees differ: planes hold brown leaves until the middle of December, jacarandas flower in June before their leaves, tipuanas in early summer, palms and pines never change. `9` goes to the next season, `--season spring|summer|autumn|winter` starts in one, `--snow` starts with snow.

- `wardrobe.rs` cuts four wardrobes out of the same baked people: heat, mild (as baked), cool and cold. They are chosen by the average temperature of the day, not by the name of the season. All four must keep the same corners, and a test sees to it.
- `season.rs` puts on the streets what comes and goes with the year: leaves and petals under the trees that shed them, parasols and bathers, starlings at dusk, breath in the cold, butterflies.
- `lights.rs` hangs the lights of Christmas, from 22 November to 6 January, from half past five to one (to two on Fridays, Saturdays and the eves of feasts). `taste` says which shapes a part of town has, `SHOW` what they do in turn; `bulb` in `shader.wgsl` makes the bulbs run, take turns, fill up, fall and twinkle. The shapes are the game's own: those of the real streets change every year. `homes` says how many balconies have lights and in which colours.
- `petards.rs` has the firecracker stalls, 10 to 23 June from 10 to 22, at 30 addresses of the last few years (the lists of the districts of Barcelona, El Nacional, beteve and Barcelona Secreta; placed with the house numbers of Overture Maps), and how many go off, near by and far away, at each hour. `--do 'petard 0'` to `'petard 3'` lights a banger, a string, a fountain or a whirling one a few metres ahead.
- `versions.rs` plays the written tunes of `score.rs` in each season's way. The melody stays note for note; players, speed, key, chords and beat change, and two rounds in six are the first version. `VOLTA_TAPES=folder cargo test --release every_season` keeps 80 seconds of each to listen to.
- When something falls is up to `storm.rs`; `year.rs` says whether it is snow. Snow on Barcelona's streets is rare, so it falls by itself on one day in about one winter out of three; `K` asks for it.

## Plants

The map says where a tree stands and, for most, which of sixteen groups it belongs to. `src/flora.rs` turns group, street and place into a species, so that a street keeps one or two kinds, and gives hedges, shrubs, beds, garden walls and tree pits their flowers. `data/flora.json` names fifteen gardens and beaches with plants of their own: middle, radius, trees, shrubs, and what is scattered over the grass.

- The place of each tree is data. So is the species of 76,000 trees in parks and green zones: `bake/species.py` takes them from the city's own list (Open Data BCN) and writes `data/species.bin`, with the model that looks most like each of 387 species. Of street trees the map knows the group only: planes, nettle trees, tipuanas, pagoda trees, limes, palms, pines, cypresses, jacarandas, poplars, holm oaks and elms are right, the others are chosen by rule, as often as they stand in the city's list. Shrubs and flowers all follow rules, and the radii of the gardens are approximate.
- `year.rs` has a calendar for each kind: almonds flower in February on bare wood, plums in March, Judas trees in April, roses in May and again in October. Beds are replanted three times a year. `wears()` also says how the wind takes the plant: stiff, normal or loose.
- The models are in `src/models`, grown by `src/green/grow.js`. Their leaves are on two sheets, `public/data/green-leaf.webp` and `green-leaf-2.webp`; `node volta-rs/bake/leaves.mjs` paints the second. `bake.mjs small` puts one under the other: ten rows, which `mat.js`, `render.rs` and `shader.wgsl` all count on.

To add one: a model and its line in `src/models/index.js`, its size in `src/green/place.js`, its kind in `year.rs`, its name in a list of `flora.rs` or in `flora.json`, then bake.

## Languages

Catalan by default, Spanish and English with I or `--lang ca|es|en`. The code is written in English, and `data/words.tsv` has one line for each text: English, Catalan, Spanish, separated by tabs. What people say in the street is in `src/voices.rs`. A `--do` run prints the texts it met without a translation. The job interviews (`talks.json`, about a million characters) are still in English.

## What is here, and what is not

Here: the whole city with its hills, 152 landmarks, streets, trees, furniture and parked cars, the far city and the mountains, traffic that obeys the lights, the ride itself (`src/bike.js` and the camera of `src/feel.js`), walking, metro, trains, trams and buses to ride, cars to drive, the harbour and its boats, Bicing docks, the pigeon, missions, errands, dares, 197 job interviews, a short film, rain, sound and music, saved progress, names over the shops, rooms behind the windows, and light traced with rays.

Simpler than in the browser: the film is a cut of its own, shot in the engine; interviews take place in one kind of room, with murmurs for voices; there are fewer dares; the pigeon flies through landmarks; liveries and small labels painted on a canvas by the models are one plain colour.

Not ported: other players.

## Bodies and blows

On foot the camera turns freely round the player, who walks the way the keys point as seen from it. People near by are bent from a skeleton (26 joints, the browser game's own clips), so they can look at you, talk with their hands and fall. Whoever is hit goes limp: 16 points with rods between them, which roll over bonnets, against walls and down steps, and then get up again. Cars push each other and knock over bins, chairs, signs and people; ordinary traffic lets people step aside. The player can be run over too, and is thrown off the bike by a hard knock against a wall. Health comes back by itself.

## The map

`chart.rs` and `chart.wgsl` draw one map twice: small, turned with the camera and tilted, in the corner, and flat over the whole picture. The ground is a sheet of 4 m squares, houses and streets are the game's own. The way to the marked place, or to the errand at hand, follows the streets, and one-way streets when driving.

## Going in

Press E at the door of any landmark that is a building: the Sagrada Família (the browser game's own interior), the houses by Gaudí and his neighbours, churches, museums, markets, theatres, shopping centres and stations, each with its opening hours. Some have a roof or a viewpoint to go up to. The rooms are laid out after the kind of building, with the best known parts in place; only the Sagrada Família is modelled in detail. The stadiums can be entered by day, and Camp Nou fills up on the evenings of a match (kick-off at 20:30, on days the game makes up).

## Metro halls, tram and inspectors

The metro stairs and lifts lead on foot to a hall with ticket machines and gates, on to each platform and aboard the train, without a cut. 102 stations are joined up this way. Where there is no room for stairs, on viaducts and outside the city, E takes the eye through the ground to the platform instead. A ticket lasts 75 minutes on everything. Without one, Space jumps over a gate, unless an inspector is about.

`bake/doors.py` writes `data/doors.json` from the city's layout: where each metro entrance is, which way its steps go down, and whether it is stairs, an escalator, a lift or only a sign. `station.rs` plans the way from each entrance to each platform, round the tunnels that are there; `lobby.rs` turns the plan into walls, signs, gates and lifts in the colours measured in that station; `down.rs` moves the player, the lifts and the people in it, and works on another thread for the stations near by. `cargo test --release` walks every way that people take. `metro.rs` draws the entrances themselves.

Rodalies (R1, R2, R3, R4, R11 and R13 to R17) runs on its own tracks from the map and on the timetable of Renfe ([data.renfe.com](https://data.renfe.com), CC BY 4.0), at 17 stations between El Prat, Sant Joan Despí, Montcada and Sant Adrià. `bake/rodalies.py` writes `data/rodalies.json` from that timetable and from the rails that `bake/overture.py` fetches; the first lines of both tell how. The timetable covers 28 December 2026 to 26 January 2027; outside it the game takes the same weekday of the last whole week. Trains come out of nowhere at the edge of the area. Some things are worked out or drawn from memory, not measured: how deep the tracks lie, the colours of the platforms, and the train, a five-car Civia. Where stations gave no room, the platforms of Catalunya are shorter than they are. The stations outside the city have no entrance from the street, only from the train. After pulling this, run `node volta-rs/bake/bake.mjs trains` again.

`veins.rs` draws what the pigeon sees through the city from 50 metres up: every line of metro, FGC, funicular and tram along its real track, each train where the timetable has it now, and the names of stations, quarters and sights. After pulling this, run `node volta-rs/bake/bake.mjs small` again: bikes, scooters and their riders are now baked apart.

`riders.rs` seats people of the cast on bikes and scooters. Whoever is hit falls, the machine tips over, and the rider gets up and walks on. `fest.rs` holds the performers of the activities (rap, violin, skaters, bands, devils, kings) with what they carry, and the stalls of Sant Jordi: on 23 April from 9:00 to 21:30 there are roses on pavements all over the city, and books by the doors of the bookshops.

Trams T1 to T6 run on the operator's own timetable ([TRAM open data](https://opendata.tram.cat)), on rails from OpenStreetMap. Inspectors get on now and then and work their way through the cars: get off in time, or pay 150 points. `bake/tram.py` writes `data/tram.json`; the timetable covers about a month from the day it was fetched, and other days follow the last whole week of it.

## Houses, churches and the hillside track

`bake/extra.py` compares the city's own files with OpenStreetMap and writes what they leave out to `data/extra.json`: 3865 houses, 110 churches, school yards, gardens, pitches, pools, walls and 14 821 trees. `bake/trail.py` does the same for the Carretera de les Aigües (`data/trail.json`). `bake/extra.overpass` holds the queries. All of it is © OpenStreetMap contributors, ODbL.

### Sound from where it is

`bake.mjs steam` fetches Valve's own build of Steam Audio 4.8.1 (17 to 19 MB; only the file for this computer, its checksum is in `bake/steam.mjs`) into `assets/steam`, and `steam.rs` loads it while the game runs. Without it the game goes by left and right, and says so when it starts. `VOLTA_FLAT=1` leaves it out on purpose, to compare.

- A sound says where it is (`Spot` in `sound.rs`). `At`: a place in the town, with its height. `Round`: on all sides, as the rain, or spread about a direction, as the leaves and the sea. `Head`: it has no place. Music, the radio, the signs of the game, and the player's own wheels, wind and steps are `Head`; `Ears::from` and `Ears::at` give everything else its place.
- The 16 loudest, and whoever speaks, go through the measured head one by one. The rest become one sound that is all round (second order Ambisonics) and go through it together, so a crowded street costs little more than a quiet one: 2 to 8 % of one core.
- Rays look for what stands between the ear and up to 64 sounds (`Rays::look`, 0.1 to 0.3 ms, on a thread of its own). Walls let more of the low notes through than of the high ones, and some always comes round the corner. Other rays work out how the houses answer (`Rays::answer`, about 10 ms, once a second or after 1.5 m, on another thread). Rooms, tunnels and stations keep the echo of `sound.rs`.
- To check: `--tape FILE.wav` with the step `near NAME RIGHT,UP,AHEAD` plays one sound from there.

After pulling these changes run `node volta-rs/bake/bake.mjs` again: the plants are new. For the new grass and sounds alone, `node volta-rs/bake/bake.mjs walls` and `node volta-rs/bake/bake.mjs sounds` are enough.

## Houses to enter, and feats

`bake/rooms.mjs` turns rooms of the browser game into shapes, floors, walls and lamps, one file a room; `houses.rs` puts them behind their doors: Banc Barcelona, Razzmatazz, the penthouse, the Old Fashioned, a pharmacy, two shops, the Itnig houses in Poblenou, the agency Àngels & Vilars, Casa dels Tarongers and Vil·la Lorda. Three of them can be bought with points, and their beds slept in. Shops of the same kind anywhere in town open onto the same room.

`feats.rs` holds jumps with a parachute from four towers, the harbour cable car, two rides of the Tibidabo, penalties at the Camp Nou, the vault of the bank and the way home with the bag, food by motorbike, and swimming. J, New in town, lists them all and marks them on the map.

## Stairs in the street

`public/data/streets.json` holds 4095 stairs as lines (`steps`, © OpenStreetMap contributors, ODbL). `steps.rs` lays treads along them when a cell is built: about 16 cm high, never under the ground, as wide as the path they lie on (0.9 to 4.8 m), with a rail where they climb more than 1.2 m. Whoever walks or rides there goes up tread by tread (`Streets::step`).

Known limits: the land knows a height every 8 m, so 1642 flights that climb less than 30 cm on it are left out, short ones before a door or a square among them. The width is a guess. Zigzags with flights a metre apart come out cramped. `--do 'foot; walk X,Z'` walks to a place and tells how the ground went.

`porch.rs` gives the churches of `extra.json` a landing and steps down to the street, straight on where there is room and to the sides where there is not; where the street touches the front, the door stays level with it. The floor of a church goes up to 4.8 m over the street to suit the hill under it. `data/churches.json` corrects a church by hand: which end is the front, year, tower, how high the door lies, colour of the stone. `--fly church,14` takes a picture of the nearest church from 14 m before its door.

A house on a slope keeps its storeys level, with the highest door at the height of the street, or up to one storey under it on a very steep one; each bay of its ground floor stands on its own piece of pavement (`houses` and `seat` in `cell.rs`). Where the street falls far enough, more storeys show under the first floor. Sant Vicenç de Sarrià has a file of its own, `vicenc.rs`, after a photograph.

## Ring roads and tunnels

`public/data/streets.json` has no tunnels, so a ring road breaks off at every cover. This port adds them: 37 km in 260 pieces (Ronda de Dalt, Ronda Litoral, Ronda del Mig, Plaça d'Espanya, Glòries, Rovira, Travessera de Dalt and others), and it lays the ring roads that streets pass over in open cuttings. Traffic uses them, and so can you: riding, driving or walking. The map shows them as pale bands and the way for cars leads through them.

`bake/below.py` writes `data/below.json` from OpenStreetMap (© OpenStreetMap contributors, ODbL) with a height every 4 m; its first lines tell how to run it again, which is needed when `streets.json` or `data/ground.json` changes. `bake/ground.mjs` writes `data/ground.json` from `land.json`: it takes out the humps that the coarse heights leave in streets and keeps the hills. Run it before `below.py`. `below.rs` joins the roads to the streets and says how high the ground is for whoever is down there; `cell.rs` cuts the ground open and builds walls, roofs and mouths.

Known limits: there are no bridges, so where one road crosses another the fast one always goes below. The heights come from the land and what crosses, not from a survey. Some slip roads are steeper than the real ones. A few tunnels at the edge of the map are missing.

## Light

The sun and its shadows are drawn as before (shadow maps). All other light is traced: what the sky gives through the gap between the houses, what sunlit walls and pavements throw back, shop windows and lit windows at night, and the shadows of street lamps. On `high`, water, glass and car paint also mirror the city. The eye opens in narrow streets and closes in the sun.

Each ray is followed from wall to wall (once on `low`, twice on `high`, three times on `cinema`). Where it lands on something that the last frame saw, it takes the light gathered there and stops, so that light bounces any number of times for the price of one. A dot that has gathered enough rests every other frame.

| `--light` | |
| --- | --- |
| `cinema` | `high`, drawn with all the light there is and developed afterwards: glow, rays of sun, film; what a separate graphics card starts with |
| `high` | one dot traced for 2 × 2 of the picture, and mirrors; shadows soften with distance and clouds have a lit side |
| `low` | one for 3 × 3, no mirrors; what an integrated one starts with |
| `off` | the plain light |

Vulkan ray queries (`VK_KHR_ray_query`) find what a ray meets where the card has them. Elsewhere, on macOS too, and always with `--ownrays`, the shader walks boxes of its own (`bvh.rs`): one dot for 3 × 3 (`low`: 4 × 4), and a rested dot casts one frame in four. With `--norays` the same light is looked for in the picture itself: corners and contact shadows remain, but nothing outside the picture gives light or is mirrored. If the level was not chosen and the game stays under 42 frames a second, it steps down by itself.

## Upscaling

The city is drawn at a part of the size of the window, each time shifted by less than a dot, and `scale.rs` and `scale.wgsl` put the last pictures together at full size: each dot is looked for where it was, what does not fit its neighbours is thrown away, and the result is sharpened. It is all ordinary shaders, so it works on every card, and it also smooths the edges. The menu (*Options, Graphics*) and `--scale` choose how much is drawn; if the game stays slow it goes down by itself, before the light does, unless you chose it.

| `--scale` | drawn, in width and height |
| --- | --- |
| `off` | everything, with four samples a dot |
| `whole` | everything, only smoothed |
| `quality` | 67 %; what the game starts with |
| `balanced`, `fast`, `fastest` | 59 %, 50 %, 33 % |

On Windows, DLSS, FSR and XeSS can take its place and make up pictures between the drawn ones, with files that you copy from a game of yours: see [upscalers](upscalers/README.md). `vendor.rs` finds them and says in the menu what is missing; `vendor_win.rs` calls them on Direct3D 12, as their public headers say. `--upscaler fsr --between 1` asks for one without the menu. If one fails, the game's own takes over.

## Checks

```sh
target/release/volta-enhanced --sim 60 --start 3          # rides without drawing
target/release/volta-enhanced --bench 20 --start 1        # time of a frame, without a window
target/release/volta-enhanced --demo 10 --novsync         # the same in the window
target/release/volta-enhanced --sim 30 --start 3 --tape a.wav   # what would have been heard, as a file
target/release/volta-enhanced --shot a.png --start 2 --time golden --after 10
target/release/volta-enhanced --shot b.png --time 9:00 --day monday --do 'foot; ticket; down Diagonal; board; wait 9; say'
cargo test --release                                # the calendar, the timetables, and a way through every tunnel
```

`--do` plays a list of steps before the picture and prints what happened; `Game::perform` in `quest.rs` has them all. The photos of the README are made so: the steps with `--light off`, then `light cinema; snap FILE RIGHT,UP,AHEAD,YAW,PITCH,40,50`, which gathers the traced light over 40 frames at one moment.

## How it is made

- `cell.rs` builds a square of 512 m on another thread: ground laid over the hills, houses, what stands in the street, what is solid. It goes to the graphics card once.
- `game.rs` keeps 5 × 5 of them round the rider and chooses each frame what is near enough to draw, and how finely.
- `town.rs` is everything beyond: a box a house, the ground, the hills. `render.rs` and `shader.wgsl` draw. `life.rs` moves the traffic.
- `clock.rs` is the calendar, `transit.rs` the lines and where each train and bus is at a given second, `folk.rs` the people and their plans, `under.rs` stations and tunnels, `sound.rs` the mixing desk (places, echo, voices, tapes), `steam.rs` the part of Steam Audio that the game uses, `ears.rs` what is heard and which music suits it, `score.rs` the band that plays by itself and follows the game (four written tunes, two for the day and two for the night, and what it makes up on them), `wing.rs` the song of the pigeon (one melody in steps of the scale, major by day and minor by night) and how the height leads from one to the other, `band.rs` the players that are recordings (`data/band`, built into the program). The sounds are those of `src/sound/cook.js` and a few more, baked by `bake/sounds.mjs`.
- `me.rs`, `go.rs` and `quest.rs` are parts of `game.rs`: on foot and aboard; cars and boats; missions, interviews, the film and the saved progress.
- `front.rs` is the menu over the city, the options (kept with the progress) and what hides the city until its streets are there.
- `boughs.rs` says where the boughs of each kind of tree are, for the birds that sit on them, the pigeon that lands there, and what bumps into them.
- `post.rs` and `post.wgsl` are the last steps at `cinema`; `tone.wgsl` turns light into what a screen shows, at every level.
- `bvh.rs` puts boxes round triangles, for cards without ray queries. Cells bring theirs from the thread that builds them; the library's shapes go to the card when one stands near.
- `rays.rs` and `rays.wgsl` trace the light: a small picture of what is seen, one to three rays a dot, 48 frames gathered together (9 near the rider), four rounds of smoothing. The rays meet simplified shapes: far versions of things, one blob a tree crown, houses without balconies. `--inspect` shows what they see.
- `alive.rs` is what makes a street more than its people: swifts, gulls and parakeets, dogs and cats, umbrellas, neighbours at the rail, falling leaves, and the glow round lamps and headlights (`vs_halo` in `shader.wgsl`). What hangs on the balconies is built with them in `cell.rs`; the calls and cries are chosen in `ears.rs` and made in `bake/sounds.mjs`. `--do 'pet'` goes to the nearest animal and prints how much is about.
- `pigeon.rs` is the pigeon: it trades height for speed, turns towards the mouse, and comes out of a dive by itself when the ground is near (`room()` says how much height that takes). `bother()` makes those it skims past duck, lurch, wave it off and speak; `underfoot()` tells `folk.rs` where it walks, so that people go round it. `feathers.rs` works out its sounds when the game starts. `--do 'soar 50; bird Shift 4; bird 2'` holds keys and prints the flight, `mouse DX,DY` moves the mouse.
- `storm.rs` is the weather: a forecast by the clock, so that everybody has the same showers (some 7 % of the time, more in autumn, most of it without thunder), lightning, and thunder made from the length of the bolt and its distance. `--rain`, `--storm`, `--snow` and `--dry` choose it; `--do 'bolt 1500'` strikes so many metres ahead. `cloud.rs` and `cloud.wgsl` draw clouds from 640 to 1,010 metres up in a small picture of their own, laid over the city by distance, so that one can fly through them; the water is in `cloud.wgsl` too (`swell`, `water`).
- `birds.rs` is the birds besides pigeons, swifts and gulls: which are here on a day (`YEAR`), what each sounds like (`voice`), flocks that pass, small ones that sit and move on, those that hunt in the air, and the parakeets' nests. Their shapes are `FOWLS` in `alive.rs`. `--do 'birds 4'` sends cormorants, `aviary` puts one of every kind in front of you, `flocks` prints who is about.
- `pigeons.rs` is the pigeons: coveys on the squares, how one that leads takes the others with it, and the feeding in Plaça de Catalunya at noon. `--do 'flyup'` sends the nearest up; `perch` sits the player down beside one.
- `coach.rs` drives the buses near the player: `transit.rs` says when each is due, `coach.rs` how it gets there, with lights, queues and people in the way. It never leaves a stop early and makes up for lost time. `--do 'buses'` prints how late each is, `'redbus'` looks at one that waits.
- `body.rs` holds skeletons, falls and loose things, `act.rs` what the player and the street do to each other, `ui.rs` everything written over the picture.
- `gait.rs` is how a body carries itself, worked out and not baked: whom one makes room for and at which side (`meet`), the shoulder turned on the way past, feet on the treads of stairs, weight, and what people do while they wait, in the rain and in the heat. `manners.rs` is what happens between the player and passers-by: a brush, an apology, a thank you. To look at them, `--do` has `meet`, `seat`, `breath`, `look` and `snap FILE` (a picture on the way, also from another spot).
- Openings in the fronts are set back into the wall by the shader alone (`sink` in `shader.wgsl`), with their own thickness and shadow; brick, stone, stains and cracks come from `assets/walls.rgba`. Awnings, glazed galleries, balconies and pipes are real shapes from `cell.rs`.
- `assets/cover.bin` and `assets/chart.bin` keep the colours of the far ground and the ground of the map; delete them when `public/data/cells` changes.
