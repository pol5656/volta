# Volta in Rust

The city and the ride of Volta as a native program, drawn with wgpu (Vulkan, Metal or DirectX 12). It reads the same `public/data` as the browser game. The shapes of vehicles, street furniture, trees, people and landmarks come from the browser game's own model code, which is run once in Node.

## Run

```sh
npm ci                          # in the repository's root, once
node volta-rs/bake/bake.mjs     # writes volta-rs/assets (about 500 MB); again when a model or public/data changes
cd volta-rs && cargo run --release
```

`cargo run --release -- --help` lists the options: where and at what hour to start, `--novsync`, and the checks below.

| Key | |
| --- | --- |
| W A S D, arrows | ride and steer |
| Shift, Space, C | sprint, hop, skid |
| Q, or drag the mouse | look round |
| V | own eyes, or from behind |
| T | time of day |
| L | traced light: off, low, high |
| M | map: click on a street to go there |
| N, B | next and previous start |
| R | back to the street |
| H, F1, F3, F11 | hide the text, help, numbers, full screen |

## What is here, and what is not

Here: the whole city with its hills, 152 landmarks, streets with their paint, kerbs, trees, furniture and parked cars, houses with procedural fronts, the far city and the mountains, moving traffic that obeys the lights, people on the pavements, the ride itself (`src/bike.js` and the camera of `src/feel.js`), four times of day, shadows, light traced with rays, the map and the count of landmarks found.

Not ported: metro, buses and trains to ride, driving cars, boats and the harbour, missions, interviews, the pigeon, the film, other players, hiring and docking, rain, sound and music, saved progress, and pictures painted on a canvas by the models (signs, liveries, labels), which become one plain colour. Fronts of houses are simpler than in the browser. People and drivers follow simpler rules.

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
```

## How it is made

- `cell.rs` builds a square of 512 m on another thread: ground laid over the hills, houses, what stands in the street, what is solid. It goes to the graphics card once.
- `game.rs` keeps 5 × 5 of them round the rider and chooses each frame what is near enough to draw, and how finely.
- `town.rs` is everything beyond: a box a house, the ground, the hills. `render.rs` and `shader.wgsl` draw. `life.rs` moves cars and people.
- `rays.rs` and `rays.wgsl` trace the light: a small picture of what is seen, one to three rays a dot, 48 frames gathered together (9 near the rider), four rounds of smoothing. The rays meet simplified shapes: far versions of things, one blob a tree crown, houses without balconies. `--inspect` shows what they see.
- `assets/cover.bin` keeps the colours of the far ground; delete it when `public/data/cells` changes.
