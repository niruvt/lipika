# Emoji data

Data for the emoji screen (spec §3.1f), gzip-compressed (the core unpacks it): Unicode's emoji list and the English emoji names. Each language's emoji names live in that language's pack (`imported/names-<lang>.tsv.gz`). Fetched by Claude with the user's approval (see `docs/decisions.md`); sources and licences are listed in `pack.toml`. Unicode's terms of use: <https://www.unicode.org/terms_of_use.html>.
