# Volta in Rust

The city and the ride of Volta as a native program, drawn with wgpu (Vulkan, Metal or DirectX 12). It reads the same `public/data` as the browser game. The shapes of vehicles, street furniture, trees, people and landmarks come from the browser game's own model code, which is run once in Node.

## Run

```sh
npm ci                          # in the repository's root, once
node volta-rs/bake/bake.mjs     # writes volta-rs/assets (about 700 MB); again when a model or public/data changes
cd volta-rs && cargo run --release
```

`cargo run --release -- --help` lists the options: where and at what hour to start, `--novsync`, and the checks below.

Sound goes through ALSA on Linux: building needs its headers (`alsa-lib-devel` on Fedora, `libasound2-dev` on Debian and Ubuntu).

| Key | |
| --- | --- |
| W A S D, arrows | ride, walk, drive, steer |
| Shift, Space, C | sprint, hop (handbrake in a car), skid |
| E | whatever the line at the foot of the screen offers: board, get off, hire or return a bike, take a car or a boat, talk, start an errand; otherwise the bell |
| Z | off the bike and on again |
| F | follow the person nearest to you, or leave them; Space skips to the end of what they are doing |
| Tab | the pigeon |
| J | journal: missions, errands, interviews, what is on in town, the film |
| Q, or drag the mouse | look round |
| V | own eyes, or from behind |
| T, `,` and `.`, G | later in the day, an hour back or on, the next day |
| K, O, X | rain, sound, another piece on the car radio |
| L | traced light: off, low, high |
| M | map: click on a street to go there |
| N, B | next and previous start |
| R | back to the street |
| H, F1, F3, F11 | hide the text, help, numbers, full screen |

Progress is kept in `~/.local/share/volta/save.json` (or under `$XDG_DATA_HOME`): every half minute, when something is achieved, and on leaving. `--fresh` starts without it.

## The town and its week

The top right corner shows the day of the week, the date and the hour in Barcelona. Both decide what goes on: shops and offices open and close, metro, trains and buses keep the timetable of that day, and there are gatherings at their own days and hours (sardanes, a party in the squares, guided tours, musicians, runners). The journal lists what is on now.

Everybody has a name, an age, a job and a plan for the day, made from the day of the week and the weather. They go from one place to the next on foot, by metro (with a change if need be) or by bus, down the real stairs and aboard the vehicle that the timetable sends. Follow somebody with F and they stay until you let go, through doors and tunnels too. Of those nobody follows, the ones far away are forgotten, and new people are made where you are.

## What is here, and what is not

Here: the whole city with its hills, 152 landmarks, streets, trees, furniture and parked cars, the far city and the mountains, traffic that obeys the lights, the ride itself (`src/bike.js` and the camera of `src/feel.js`), walking, metro, trains and buses to ride, cars to drive, the harbour and its boats, Bicing docks, the pigeon, missions, errands, dares, 197 job interviews, a short film, rain, sound and music, saved progress, names over the shops, rooms behind the windows, and light traced with rays.

Simpler than in the browser: the film is a cut of its own, shot in the engine; interviews take place in one kind of room, with murmurs for voices; there are fewer dares; the pigeon flies through landmarks; liveries and small labels painted on a canvas by the models are one plain colour.

Not ported: other players.

## Light

The sun and its shadows are drawn as before (shadow maps). All other light is traced: what the sky gives through the gap between the houses, what sunlit walls and pavements throw back, shop windows and lit windows at night, and the shadows of street lamps. On `high`, water, glass and car paint also mirror the city. The eye opens in narrow streets and closes in the sun.

| `--light` | |
| --- | --- |
| `high` | one dot traced for 2 × 2 of the picture, and mirrors; what a separate graphics card starts with |
| `low` | one for 3 × 3, no mirrors; what an integrated one starts with |
| `off` | the plain light |

Rays need Vulkan ray queries (`VK_KHR_ray_query`). Where they are missing, and always with `--norays`, the same light is looked for in the picture itself: corners and contact shadows remain, but nothing outside the picture gives light or is mirrored. If the level was not chosen and the game stays under 42 frames a second, it steps down by itself.

## Checks

```sh
target/release/volta-rs --sim 60 --start 3          # rides without drawing
target/release/volta-rs --bench 20 --start 1        # time of a frame, without a window
target/release/volta-rs --demo 10 --novsync         # the same in the window
target/release/volta-rs --shot a.png --start 2 --time golden --after 10
target/release/volta-rs --shot b.png --time 9:00 --day monday --do 'foot; metro Diagonal; key 1; until board; key E; wait 9; say'
cargo test --release                                # the calendar and the timetables
```

`--do` plays a list of steps before the picture and prints what happened; `Game::perform` in `quest.rs` has them all.

## How it is made

- `cell.rs` builds a square of 512 m on another thread: ground laid over the hills, houses, what stands in the street, what is solid. It goes to the graphics card once.
- `game.rs` keeps 5 × 5 of them round the rider and chooses each frame what is near enough to draw, and how finely.
- `town.rs` is everything beyond: a box a house, the ground, the hills. `render.rs` and `shader.wgsl` draw. `life.rs` moves the traffic.
- `clock.rs` is the calendar, `transit.rs` the lines and where each train and bus is at a given second, `folk.rs` the people and their plans, `under.rs` stations and tunnels, `sound.rs` all that is heard.
- `me.rs`, `go.rs` and `quest.rs` are parts of `game.rs`: on foot and aboard; cars, boats and the pigeon; missions, interviews, the film and the saved progress.
- `rays.rs` and `rays.wgsl` trace the light: a small picture of what is seen, one to three rays a dot, 48 frames gathered together (9 near the rider), four rounds of smoothing. The rays meet simplified shapes: far versions of things, one blob a tree crown, houses without balconies. `--inspect` shows what they see.
- `assets/cover.bin` keeps the colours of the far ground; delete it when `public/data/cells` changes.
