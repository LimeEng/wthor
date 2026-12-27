use std::collections::HashSet;
use wthor::{Database, DatabaseError};

fn main() -> Result<(), DatabaseError> {
    let db = Database::parse(
        include_bytes!("../wthor-database/WTHOR.JOU"),
        include_bytes!("../wthor-database/WTHOR.TRN"),
        [include_bytes!("../wthor-database/WTH_2004.wtb")],
    )?;

    let player_number = 15;
    let tournaments: HashSet<_> = db
        .games()
        .filter(|game| {
            game.black_player_number == player_number || game.white_player_number == player_number
        })
        .filter_map(|game| db.tournament(game.tournament_label_number))
        .collect();

    if let Some(player) = db.player(player_number) {
        println!("{player} participated in the following tournaments in 2004:");
        println!("=====");
        for tournament in tournaments {
            println!("{tournament}");
        }
    }
    Ok(())
}
