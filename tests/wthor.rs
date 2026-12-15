use magpie::othello::{Game as OthelloGame, Position, Status, Stone};
use std::{fs, path::PathBuf};
use wthor::game_archive::{Game, GameArchive};

/// Number of games in each file whose move transcripts end before the game
/// reaches a terminal position. The recorded score of these games reflects
/// the completed game and cannot be verified by replaying the transcript,
/// so their scores are skipped. The counts are pinned so that any *new*
/// truncation, which would indicate a parser bug, fails the test.
///
/// This might ALREADY suggest a parser bug, but genuinely corrupted or
/// incomplete data seems to be a more likely cause. There is some precedent
/// found in [qiyiping/othello](https://github.com/qiyiping/othello/blob/7e32dbca0c752165027b07e666ee7706fbe2f958/database.py#L74)
/// where the code keeps track of `inconsistencies`.
const TRUNCATED_TRANSCRIPTS: &[(u32, usize)] = &[
    (1981, 3),
    (1983, 1),
    (1984, 8),
    (1985, 8),
    (1986, 10),
    (1987, 4),
    (1988, 8),
    (1989, 20),
    (1990, 21),
    (1991, 31),
    (1992, 37),
    (1993, 22),
    (1994, 62),
    (1995, 41),
    (1996, 28),
    (1997, 23),
    (1998, 12),
    (1999, 41),
    (2000, 33),
];

enum Replay {
    Verified,
    Truncated,
}

#[test]
fn validate_game_transcripts() {
    let expected_years: Vec<u32> = (1977..=2021).collect();
    let files = discover_wtb_files();

    let actual_years: Vec<_> = files.iter().map(|(year, _)| *year).collect();
    assert_eq!(
        actual_years, expected_years,
        "discovered WTHOR files should cover every expected year"
    );

    for (year, path) in files {
        validate_transcripts(year, &path);
    }
}

fn discover_wtb_files() -> Vec<(u32, PathBuf)> {
    let mut files: Vec<_> = fs::read_dir("wthor-database")
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter_map(|path| {
            if path.extension().and_then(|ext| ext.to_str()) != Some("wtb") {
                return None;
            }
            let year = path
                .file_stem()?
                .to_str()?
                .strip_prefix("WTH_")?
                .parse()
                .unwrap();
            Some((year, path))
        })
        .collect();
    files.sort_unstable_by_key(|(year, _)| *year);
    files
}

fn validate_transcripts(year: u32, path: &PathBuf) {
    let bytes = fs::read(path).unwrap();
    let file = wthor::parse::<GameArchive>(&bytes).unwrap();

    let truncated = file
        .games
        .iter()
        .filter(|game| matches!(replay(game), Replay::Truncated))
        .count();

    let expected = TRUNCATED_TRANSCRIPTS
        .iter()
        .find(|(y, _)| *y == year)
        .map(|&(_, n)| n)
        .unwrap_or(0);
    assert_eq!(
        truncated, expected,
        "WTH_{year}.wtb: expected {expected} truncated transcripts, found {truncated}"
    );
}

fn replay(game: &Game) -> Replay {
    let mut state = OthelloGame::new();
    for pos in &game.moves {
        let pos = Position::try_from((pos.rank, pos.file)).unwrap();
        state.play(pos).expect("every recorded move must be legal");
    }

    let score = state.score();

    // The score should always add up to 64
    // with the winner taking the empty squares
    let real_score = match state.status() {
        Status::Win(Stone::Black) => 64 - score.white,
        Status::Win(Stone::White) => score.black,
        Status::Draw => 32,
        Status::Progressing => return Replay::Truncated,
    };
    assert_eq!(real_score, game.real_score);
    Replay::Verified
}
