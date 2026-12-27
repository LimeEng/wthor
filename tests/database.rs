use wthor::{Database, DatabaseError, Error};

const PLAYERS: &[u8] = include_bytes!("../wthor-database/WTHOR.JOU");
const TOURNAMENTS: &[u8] = include_bytes!("../wthor-database/WTHOR.TRN");
const FIRST: &[u8] = include_bytes!("../wthor-database/WTH_1977.wtb");
const SECOND: &[u8] = include_bytes!("../wthor-database/WTH_1978.wtb");

#[test]
fn combines_archives_in_input_order() {
    let db = Database::parse(PLAYERS, TOURNAMENTS, [FIRST, SECOND]).unwrap();
    assert_eq!(db.players().len(), 3884);
    assert_eq!(db.tournaments().len(), 439);
    assert_eq!(db.archives().len(), 2);
    assert_eq!(db.archives()[1].metadata.year_of_games, 1978);
    assert_eq!(db.games().count(), 20);

    let first = db.games().next().unwrap();
    assert_eq!(db.player(first.black_player_number), Some("Inoue Hiroshi"));
    assert_eq!(db.player(first.white_player_number), Some("Heiberg Thomas"));
    assert_eq!(
        db.tournament(first.tournament_label_number),
        Some("World Championship")
    );
    let second_year = db.games().nth(12).unwrap();
    assert_eq!(
        db.player(second_year.black_player_number),
        Some("Davison Jeff")
    );
}

#[test]
fn missing_names_return_none() {
    let db = Database::parse(PLAYERS, TOURNAMENTS, [FIRST]).unwrap();
    assert_eq!(db.player(u16::MAX), None);
    assert_eq!(db.tournament(u16::MAX), None);
}

#[test]
fn reports_mismatched_lists_and_malformed_archives() {
    assert!(matches!(
        Database::parse(TOURNAMENTS, PLAYERS, [FIRST]),
        Err(DatabaseError::ExpectedPlayers)
    ));
    assert!(matches!(
        Database::parse(PLAYERS, PLAYERS, [FIRST]),
        Err(DatabaseError::ExpectedTournaments)
    ));
    assert!(matches!(
        Database::parse(PLAYERS, TOURNAMENTS, [FIRST, &SECOND[..4]]),
        Err(DatabaseError::Archive {
            index: 1,
            error: Error::InvalidHeader
        })
    ));
}
