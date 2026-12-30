# Volta Enhanced

A native Rust game in `volta-rs/`, ported from [jcllobet/volta](https://github.com/jcllobet/volta/). The JavaScript in `src/` is not a game any more: it is the models and helpers that `volta-rs/bake` runs. Do not remove files from `src/` or `public/` without baking before and after and comparing the results.

## Testing

Verify changes in the running game. Run only the checks relevant to the change; [CONTRIBUTING.md](CONTRIBUTING.md) lists them.

Do not add tests by default. Add one for critical behavior, complex logic or a recurring regression. Extend an existing check when possible. Do not lock in creative choices or duplicate the same scenario across suites.

## Texts

Every text in the game has a line in `volta-rs/data/words.tsv` (English, Catalan, Spanish). `README.md` is in Catalan; change `README.es.md` and `README.en.md` along with it.

## Private things

Never print, commit or paste credentials, `.env` contents or private check output into logs, issues, pull requests or chat.
