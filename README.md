[![CI status](https://github.com/LimeEng/wthor/actions/workflows/ci.yaml/badge.svg)](https://github.com/LimeEng/wthor/actions/workflows/ci.yaml)
[![Latest version](https://img.shields.io/crates/v/wthor?color=blue)](https://crates.io/crates/wthor)
[![Fuzz status](https://github.com/LimeEng/wthor/actions/workflows/fuzz.yaml/badge.svg)](https://github.com/LimeEng/wthor/actions/workflows/fuzz.yaml)

# Wthor

Wthor is a rather archaic data-format used extensively by the [Fédération Française d'Othello](https://www.ffothello.org/informatique/la-base-wthor/) to document games of Othello. As a result of their massive collection, Wthor has become a popular data-format in this space. Unfortunately, the only [official documentation](https://www.ffothello.org/wthor/Format_WThor.pdf) is in French. Machine-translating the specification with Google Translate worked reasonably well and the result can be [found here](/spec/wthor_spec.pdf).

The translated documentation is however still imprecise and as a result, this library makes very few assumptions about the data. The data extracted is rarely processed in any way but presented as is.

Three types of Wthor files can be parsed as of now. They commonly have the extensions `.jou`, `.trn` and `.wtb`.

- `.jou` - This type of file contains a list of players.
- `.trn` - This type of file contains a list of tournaments.
- `.wtb` - These are "game files", essentially a long list of games. Each game contain a header with additional information, such as the tournament it was played at and the name of the players. They are however not directly represented in the structure but instead contains an index which corresponds to an entry in the associated `.jou` and `.trn` files.

Solitaire files are currently not supported.

## Installation

```sh
cargo add wthor
# Serde support is available through the serde feature flag.
cargo add wthor -F serde
```

## Reading related files

Use `Database::parse` when several game archives share the same player and
tournament lists. The archives retain their metadata and input order.

```rust
let players = std::fs::read("wthor-database/WTHOR.JOU").unwrap();
let tournaments = std::fs::read("wthor-database/WTHOR.TRN").unwrap();
let archives = ["1977", "1978"].map(|year| {
    std::fs::read(format!("wthor-database/WTH_{year}.wtb")).unwrap()
});
let db = wthor::Database::parse(&players, &tournaments, archives).unwrap();
for game in db.games() {
    if let Some(name) = db.player(game.black_player_number) {
        println!("{name} played black");
    }
}
```

`players()` and `tournaments()` expose the full name lists. A lookup with
`player(number)` or `tournament(number)` returns `None` for a missing name.

## Examples

Examples are [described here](/examples).
