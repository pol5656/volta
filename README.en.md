# Volta Enhanced

[Català](README.md) · [Castellano](README.es.md) · **English**

**All of Barcelona, open and alive, in a native game written in Rust.** Take a Bicing bike, walk down the metro stairs, buy a rose on Sant Jordi, or fly over it all as a pigeon.

![Plaça de Catalunya and the Eixample from the air, late in the afternoon, with the Collserola hills behind](docs/fotos/ciutat.webp)

Volta Enhanced is a Rust port of [Volta](https://github.com/jcllobet/volta/), the browser game by jcllobet, with many new improvements. It draws with wgpu (Vulkan, Metal or DirectX 12), needs no browser, and traces light with rays on any graphics card, even one without circuits for it.

## A city that follows the calendar

The game knows the day and the hour in Barcelona, and the city changes with them. You can move the clock and pick any day you like.

<table>
<tr>
<td width="33%" valign="top"><img src="docs/fotos/sant-jordi.webp" alt="Sant Jordi. Rose stalls all over the city, with people selling, choosing and strolling with a rose."><br><strong>Sant Jordi.</strong> Rose stalls all over the city, with people selling, choosing and strolling with a rose.</td>
<td width="33%" valign="top"><img src="docs/fotos/llibreria.webp" alt="Books in the street. On 23 April the bookshops put a table by the door."><br><strong>Books in the street.</strong> On 23 April the bookshops put a table by the door.</td>
<td width="33%" valign="top"><img src="docs/fotos/sant-joan.webp" alt="Sant Joan. The bonfire on Barceloneta beach."><br><strong>Sant Joan.</strong> The bonfire on Barceloneta beach.</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/fotos/concert.webp" alt="La Mercè. A concert in Plaça Reial, with a band and a stage."><br><strong>La Mercè.</strong> A concert in Plaça Reial, with a band and a stage.</td>
<td width="33%" valign="top"><img src="docs/fotos/reis.webp" alt="The eve of the Three Kings. They wave to the crowd in Plaça de Sant Jaume."><br><strong>The eve of the Three Kings.</strong> They wave to the crowd in Plaça de Sant Jaume.</td>
<td width="33%" valign="top"><img src="docs/fotos/castellers.webp" alt="Castellers. Watch them climb, or be the one at the top."><br><strong>Castellers.</strong> Watch them climb, or be the one at the top.</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/fotos/sardana.webp" alt="Sardanes in front of the Cathedral: join hands and count."><br><strong>Sardanes</strong> in front of the Cathedral: join hands and count.</td>
<td width="33%" valign="top"><img src="docs/fotos/beatbox.webp" alt="Rap and beatbox in the street; at other hours, a violin."><br><strong>Rap and beatbox</strong> in the street; at other hours, a violin.</td>
<td width="33%" valign="top"><img src="docs/fotos/skaters.webp" alt="Skaters at the MACBA, with their jumps and their audience."><br><strong>Skaters at the MACBA</strong>, with their jumps and their audience.</td>
</tr>
</table>

There are also fire runs, giants, the horses of the Tres Tombs, chestnut sellers, the Santa Llúcia fair, New Year’s Eve grapes, petanca, swing, weddings, and Canaletes when Barça wins.

From 22 November to the night of the Three Kings the **Christmas lights** are on: each part of town has its own, Passeig de Gràcia has arches with stars and butterflies, Plaça de Catalunya a tree of light that you can walk into, and on the balconies everybody hangs what they like. From 10 to 23 June there are **firecracker stalls** where the districts usually allow them, and on the night of Sant Joan the whole town sets them off: `E` buys them and lights them.

## A free hour

<table>
<tr>
<td width="33%" valign="top"><img src="docs/fotos/barques.webp" alt="Boats in the Ciutadella. An oar in each hand, and half an hour to get round the lake."><br><strong>Boats in the Ciutadella.</strong> An oar in each hand, and half an hour to get round the lake.</td>
<td width="33%" valign="top"><img src="docs/fotos/tres-tombs.webp" alt="The Tres Tombs. Horses in Plaça de Catalunya, on a Saturday in January."><br><strong>The Tres Tombs.</strong> Horses in Plaça de Catalunya, on a Saturday in January.</td>
<td width="33%" valign="top"><img src="docs/fotos/cinema.webp" alt="Films under the stars. A silent film at the castle of Montjuïc, and three questions."><br><strong>Films under the stars.</strong> A silent film at the castle of Montjuïc, and three questions.</td>
</tr>
</table>

`J`, *A free hour*, lists them with their hours and shows the way. There is also beach volleyball at Sant Sebastià, the climbers’ tunnel of la Foixarda, the Friday skate, the colours of the Magic Fountain, cards at Sant Antoni, the auction at the Encants, ping-pong and the maze of Horta. All of them begin with `E`.

The places and the days are those of the city; some of the hours are approximate. Check the official times before you really go: the maze, for one, is being replanted until 2027.

## The small things

<table>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/gos.webp" alt="Dogs and cats. Dogs on their leads, and cats along the walls. Walk up slowly and pat them with E."><br><strong>Dogs and cats.</strong> Dogs on their leads, and cats along the walls. Walk up slowly and pat them with <code>E</code>.</td>
<td width="50%" valign="top"><img src="docs/fotos/balcons.webp" alt="Balconies with life. Washing that moves in the wind, geraniums, and neighbours who come out to look at the street."><br><strong>Balconies with life.</strong> Washing that moves in the wind, geraniums, and neighbours who come out to look at the street.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/paraigues.webp" alt="When it rains. Umbrellas open, drops make rings in the puddles and the street lamps are wrapped in light."><br><strong>When it rains.</strong> Umbrellas open, drops make rings in the puddles and the street lamps are wrapped in light.</td>
<td width="50%" valign="top"><img src="docs/fotos/lluna.webp" alt="The real moon. It is where it should be, in the phase it should be in, and lights the sea and the streets."><br><strong>The real moon.</strong> It is where it should be, in the phase it should be in, and lights the sea and the streets.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/mati.webp" alt="Morning on the Rambla. The sun comes through the leaves and the fronts stand in cool shade."><br><strong>Morning on the Rambla.</strong> The sun comes through the leaves and the fronts stand in cool shade.</td>
<td width="50%" valign="top"><img src="docs/fotos/migdia.webp" alt="Noon in Barceloneta. A strong sun, shadows that soften with distance and clouds with volume."><br><strong>Noon in Barceloneta.</strong> A strong sun, shadows that soften with distance and clouds with volume.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/rambla.webp" alt="Night on the Rambla. The lamps light the paving and the fronts, and the light bounces under the plane trees."><br><strong>Night on the Rambla.</strong> The lamps light the paving and the fronts, and the light bounces under the plane trees.</td>
<td width="50%" valign="top"><img src="docs/fotos/pluja.webp" alt="Rain and night, with reflections on the asphalt."><br><strong>Rain and night</strong>, with reflections on the asphalt.</td>
</tr>
</table>

There are also swifts that scream at dusk from April to August, gulls, parakeets, falling leaves and jacaranda flowers, cicadas and crickets in summer, the butane man, the knife grinder and the sound of plates at lunchtime.

## Get around any way you like

<table>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/metro.webp" alt="Metro, Rodalies, FGC, trams and buses on the companies’ timetables. Walk or take the lift down to the platform and board the train, with no loading screens."><br><strong>Metro, Rodalies, FGC, trams and buses</strong> on the companies’ timetables. Walk or take the lift down to the platform and board the train, with no loading screens.</td>
<td width="50%" valign="top"><img src="docs/fotos/andana.webp" alt="On the platform, people let others off first, go in by the door and look for a place."><br><strong>On the platform,</strong> people let others off first, go in by the door and look for a place.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/rodalies.webp" alt="Rodalies commuter trains on their own tracks and Renfe’s timetable, in the open air too."><br><strong>Rodalies commuter trains</strong> on their own tracks and Renfe’s timetable, in the open air too.</td>
<td width="50%" valign="top"><img src="docs/fotos/moto.webp" alt="Motorbikes that lean into the bends. Crash and you go flying."><br><strong>Motorbikes</strong> that lean into the bends. Crash and you go flying.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/cotxe.webp" alt="Cars and boats to drive, with a radio."><br><strong>Cars and boats</strong> to drive, with a radio.</td>
<td width="50%" valign="top"><img src="docs/fotos/teleferic.webp" alt="The harbour cable car, with the city at your feet."><br><strong>The harbour cable car</strong>, with the city at your feet.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/colom.webp" alt="Pigeon. Press Tab and fly: from high up you see the metro lines and their trains."><br><strong>Pigeon.</strong> Press <code>Tab</code> and fly: from high up you see the metro lines and their trains.</td>
<td width="50%" valign="top"><img src="docs/fotos/xoc.webp" alt="Crashes with physics. Rider and machine go down, and then people get up again."><br><strong>Crashes with physics.</strong> Rider and machine go down, and then people get up again.</td>
</tr>
</table>

## Go in and look around

<table>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/sagrada-familia.webp" alt="Inside the Sagrada Família, and many other buildings with their opening hours."><br><strong>Inside the Sagrada Família</strong>, and many other buildings with their opening hours.</td>
<td width="50%" valign="top"><img src="docs/fotos/sala.webp" alt="A concert hall, packed on a Saturday night."><br><strong>A concert hall</strong>, packed on a Saturday night.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/parc.webp" alt="Parks with jacarandas and lawns, and 14,821 trees added from OpenStreetMap."><br><strong>Parks with jacarandas</strong> and lawns, and 14,821 trees added from OpenStreetMap.</td>
<td width="50%" valign="top"><img src="docs/fotos/mapa.webp" alt="The map shows the way, the metro, errands and what is on now."><br><strong>The map</strong> shows the way, the metro, errands and what is on now.</td>
</tr>
</table>

## Sky, sea and storms

Clouds have depth and cast shade, the water has waves of many sizes, and now and then a shower passes. Lightning comes only with some storms, and the further away it strikes, the later you hear the thunder.

<table>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/nuvols.webp" alt="Above the clouds. The pigeon climbs up to them and flies through."><br><strong>Above the clouds.</strong> The pigeon climbs up to them and flies through.</td>
<td width="50%" valign="top"><img src="docs/fotos/llamp.webp" alt="A storm over Barceloneta. Call one up with K."><br><strong>A storm over Barceloneta.</strong> Call one up with <code>K</code>.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/port.webp" alt="The harbour at dusk. Moored yachts, and people out for a walk before dinner."><br><strong>The harbour at dusk.</strong> Moored yachts, and people out for a walk before dinner.</td>
<td width="50%" valign="top"><img src="docs/fotos/estornells.webp" alt="Starlings over the Christmas lights on winter evenings."><br><strong>Starlings over the Christmas lights</strong> on winter evenings.</td>
</tr>
</table>

## The four seasons

The city changes with the date: every kind of tree buds, flowers, turns and sheds its leaves in its own time, people dress for the weather and the music plays the same songs in another way. Press `9` for the next season.

<table>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/primavera.webp" alt="Spring. Young leaves, blossom, fluff from the plane trees, butterflies and blackbirds. The band sounds like a Catalan cobla."><br><strong>Spring.</strong> Young leaves, blossom, fluff from the plane trees, butterflies and blackbirds. The band sounds like a Catalan cobla.</td>
<td width="50%" valign="top"><img src="docs/fotos/estiu.webp" alt="Summer. Deep shade, short sleeves, straw hats and parasols on the beach. Rumba by day and bossa nova by night."><br><strong>Summer.</strong> Deep shade, short sleeves, straw hats and parasols on the beach. Rumba by day and bossa nova by night.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/tardor.webp" alt="Autumn. Golden plane trees, leaves on the ground and jackets. The songs turn to minor, with cello and piano."><br><strong>Autumn.</strong> Golden plane trees, leaves on the ground and jackets. The songs turn to minor, with cello and piano.</td>
<td width="50%" valign="top"><img src="docs/fotos/hivern.webp" alt="Winter. Bare branches, coats, scarves and woolly hats, Christmas lights, flocks of starlings at dusk and, with <code>K</code>, snow. A music box, a horn and sleigh bells."><br><strong>Winter.</strong> Bare branches, coats, scarves and woolly hats, Christmas lights, flocks of starlings at dusk and, with <code>K</code>, snow. A music box, a horn and sleigh bells.</td>
</tr>
</table>

## What is new compared with the original

- **Four seasons:** trees, light, weather, clothes, street life and music change with the date; `9` goes to the next.
- **Plants of Barcelona:** 76,000 trees in parks and green zones with their real species, roses in Cervantes, cacti in Costa i Llobera, tamarisks by the beach, bougainvillea on walls and flowers in the tree pits. Each flowers in its own time and moves in the wind in its own way.
- **A native program** in Rust, with traced light, reflections and shadows from street lamps.
- **Light traced with rays:** light bounces from wall to wall, and every street has its own shade and colour by the hour.
- **Cinema light:** a warm sun, bluish shadows that soften with distance, clouds with volume and rays between the leaves of the plane trees. Where the graphics card cannot keep up, it steps down by itself.
- **A living sky:** clouds with volume that the pigeon can fly through, and a shower now and then. Lightning and thunder come with only some storms, and the further the lightning, the later the thunder.
- **Water of harbour and sea:** waves of many sizes that calm down with distance, mirrors, and rings when it rains.
- **Birds of each season:** some thirty kinds that come and go when they should. Swallows and swifts from March to October; robins, black redstarts, wagtails, starlings and cormorants in winter; and storks, honey buzzards and bee-eaters passing through. Each has its own voice, and you hear it from where the bird is.
- **Pigeons that know the town:** in the centre they are not frightened, they step aside. When one takes off the others notice and follow it, on rounds that never repeat; then they come back, settle in another square or leave. If you are a pigeon and take off beside them, they follow you.
- **The pigeon lady:** every dry day from 12 to 1 in Plaça de Catalunya, with over two hundred pigeons at her feet and people who stop to watch.
- **Parakeets:** flocks that scream between the palms, and the nests of sticks they live in.
- **Its own music, by the hour:** calm jazz at night, with electric piano, double bass and brushes, and cheerful tunes on ocarina by day. When the pigeon climbs above the roofs, flutes, oboe and horn lead into a song of its own for flying: major by day, minor by night.
- **Ring roads and tunnels:** 37 km of roads below ground, and streets without humps.
- **More city:** 3,865 houses and 110 churches that were missing, the Carretera de les Aigües, and tram lines T1 to T6.
- **People with lives:** each has a name, an age, a job and a plan for the day. Follow them with `F`, even into the metro.
- **People who know where they are going:** they keep to the pavement, turn corners without brushing the walls, look at their phones or make a call, and use the doors to get on and off the metro.
- **A pigeon with character:** steer with the mouse, fold your wings to dive at 165 km/h and pull out just above the ground. People duck, wave you off and complain when you skim past, and walk round you when you strut about at their feet.
- **Street manners:** people make room as they pass and turn their shoulders, greet those they know, take the stairs step by step and open umbrellas in the rain. Bump into somebody and you both stagger, and one of you says sorry.
- **Different riders** on every bike and motorbike, and your own character when you ride. Motorbikes lean into the bends, and a crash throws you off.
- **Buses with sense:** they stop at the lights, queue and go through nobody, and still keep the timetable.
- **Body physics:** people fall, roll and get up, and chairs, bins and signs go flying.
- **Activities to play:** climb a castell, dance sardanes, petanca, busk with a violin, a round of tapas, and an album of fifteen photos.
- **A free hour:** ten things people in Barcelona really do, each in its place and at its hour.
- **Feats:** parachute jumps, penalties at the Camp Nou, the bank job, and delivering food by motorbike.
- **Details that bring it to life:** animals, balconies, palms that sway in the wind, umbrellas, leaves, the moon, and trades that still announce themselves in the street.
- **New sound:** voices with intonation, footsteps that depend on the ground, radio, and music that follows what you do.
- **3D sound:** everything is heard from where it is, above and behind you too, and the houses block the sound and send it back ([Steam Audio](https://valvesoftware.github.io/steam-audio/)). The music, the radio and your own bike stay as they were. Best with headphones.
- **Menu and options:** the game opens with a menu over the city, with graphics, sound, controls and language. `Esc` brings it back.
- **Upscaling for every graphics card:** the city is drawn smaller and enlarged from several pictures, as DLSS or FSR do, but on any card. On Windows you can also use [DLSS, FSR or XeSS](volta-rs/upscalers/README.md), with the files of a game you already own.
- **Three languages:** Catalan, Spanish and English, with `I`.

## Install and play

You need [Node](https://nodejs.org) 22.12 or later, [Rust](https://rustup.rs) and a few GB of disk space. On Linux you also need the ALSA headers (`alsa-lib-devel` on Fedora, `libasound2-dev` on Debian and Ubuntu).

### Windows

Get the repository with `git clone https://github.com/pol5656/volta-enhanced` and double-click [`run.bat`](run.bat). Each time, it fetches the latest version (if you have Git), prepares whatever has changed, builds the game and opens it. If a program is missing, it says which one and how to install it; if a step fails, it stops and shows the error. Its messages are in Catalan. Anything you add after the name goes to the game: `run.bat --time night`.

You need what the paragraph above lists, plus the Visual Studio C++ tools. The first run takes a good while.

### Linux, macOS or by hand

```sh
git clone https://github.com/pol5656/volta-enhanced && cd volta-enhanced
npm ci
git clone https://github.com/jcllobet/volta ../volta-original && (cd ../volta-original && git checkout 66a9fe82 && npm ci)
VOLTA_JS=../volta-original node volta-rs/bake/bake.mjs
cargo run --release --manifest-path volta-rs/Cargo.toml
```

The third step downloads the original game: some interiors and buildings come from its code and are not in this repository. It is only read. The fourth converts the models and takes about 1 GB; repeat it only when they change. In PowerShell, the fourth step is `$env:VOLTA_JS="../volta-original"; node volta-rs/bake/bake.mjs`.

## Controls

| | |
| --- | --- |
| W A S D | ride, walk, drive |
| `E` | whatever the line at the bottom says: board, go in, talk, buy |
| `Shift`, `Space` | sprint, jump (handbrake in a car) |
| `Z`, `Tab` | off the bike, fly as a pigeon |
| As a pigeon | mouse or `A` `D` steer, `W` flaps, `Space` climbs, `Shift` dives, `S` brakes and lands, `E` or click drops a gift |
| `V`, mouse | change view, look around |
| `T` `,` `.` `G` `U` | move the clock, next day, back to real time |
| `K`, `L` | weather (rain, thunderstorm, snow in winter, dry), light quality |
| `O`, `F4` | volume, sound for headphones or speakers |
| `9` | the next season |
| `M`, `J` | map, journal with activities and missions |
| `F`, `P` | follow somebody, photo camera |
| Right click | hold it to look behind |
| `Esc` | the menu, with the options |
| `I`, `F1` | language, help |

## What is missing

There is no multiplayer, and the job interviews are only in English. From the original, the Talaia viewpoint, the sports cars, the police chases and the jet skis are still to come.

## How it is laid out

- [`volta-rs/`](volta-rs/README.md): the game, and its technical guide.
- `volta-rs/bake/`: converts the models and data for the game.
- `public/`: city data, textures, music and sounds.
- `src/`: all that is left of the original game are the models and the code that the bake uses.

To bring in new things from the original, update the copy in `../volta-original` and bake again. This version was tested with commit [`66a9fe82`](https://github.com/jcllobet/volta/commit/66a9fe824dafe3325cd4a6dfb3d0fbe340c4aa12).

## Credits and licence

**Volta Enhanced exists thanks to [Volta](https://github.com/jcllobet/volta/), by jcllobet and its contributors.** The idea, the models, the prepared city data and much of the content come from there. You can play the original in your browser: [tourbarcelona.live](https://tourbarcelona.live/). Volta itself began as a fork of [Boris Bikes](https://github.com/terminum-labs/boris-bikes).

The code is published under the original’s [MIT licence](LICENSE). The data for streets, rails, tunnels and trees include © OpenStreetMap contributors (ODbL), in part by way of Overture Maps. Rodalies timetables: Renfe Operadora ([data.renfe.com](https://data.renfe.com), CC BY 4.0), adapted. Species of the trees in parks: Ajuntament de Barcelona ([Open Data BCN](https://opendata-ajuntament.barcelona.cat), CC BY 4.0), adapted. Models, textures, music and fonts have their own licences: [`public/licences.txt`](public/licences.txt), [`src/credits/`](src/credits) and [`docs/licences/`](docs/licences).

The matches and scenes in the game are invented. The project has no connection with the companies, clubs or institutions that appear in it.
