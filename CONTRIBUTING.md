# Taking part

Pull requests are welcome.

1. Install and bake as the [README](README.en.md#install-and-play) says. The [technical guide](volta-rs/README.md) tells how each part works.
2. Try the change in the game. Run the relevant checks below and say which you ran.
3. If it can be seen, add a picture.

## Checks

From `volta-rs/`:

- `cargo test --release`: the calendar, the timetables, the translations, and a way through every tunnel.
- `target/release/volta-enhanced --sim 20`: rides without drawing.
- `target/release/volta-enhanced --bench 15`: how long a frame takes.
- `target/release/volta-enhanced --shot a.png --do 'foot; wait 2'`: a picture after a list of steps.

For a change in the bake, run `node volta-rs/bake/bake.mjs` before and after it and compare `volta-rs/assets`.

## Licence

What you contribute is published under the [MIT licence](LICENSE), like the rest of the code.

## Things made by others

Only add models, pictures, sounds or data that are CC0 or CC BY 4.0, and add their credit in the same pull request (`src/credits/` or `public/licences.txt`).

## Keep private things out

No passwords, keys, `.env` files, or paths and addresses from your own computer.
