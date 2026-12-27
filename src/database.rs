use crate::{
    Error,
    game_archive::{Game, GameArchive},
    parse,
    records::{RecordType, Records},
};

/// Player and tournament names shared by a collection of game archives.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Database {
    players: Records,
    tournaments: Records,
    archives: Vec<GameArchive>,
}

/// Identifies the input that could not be loaded into a [`Database`].
#[derive(Clone, Debug)]
pub enum DatabaseError {
    Players(Error),
    Tournaments(Error),
    ExpectedPlayers,
    ExpectedTournaments,
    /// The index is the zero-based position in the archive iterator.
    Archive {
        index: usize,
        error: Error,
    },
}

impl Database {
    /// Parse a `.jou` file, a `.trn` file and the associated `.wtb` files.
    /// The caller supplies matching name lists for all archives.
    ///
    /// # Errors
    ///
    /// Returns an error if an input fails to parse or a name list is of
    /// the wrong type. No partial database is returned.
    pub fn parse(
        players: &[u8],
        tournaments: &[u8],
        archives: impl IntoIterator<Item = impl AsRef<[u8]>>,
    ) -> Result<Self, DatabaseError> {
        let players = parse::<Records>(players).map_err(DatabaseError::Players)?;
        if !matches!(players.record_type, RecordType::Players) {
            return Err(DatabaseError::ExpectedPlayers);
        }
        let tournaments = parse::<Records>(tournaments).map_err(DatabaseError::Tournaments)?;
        if !matches!(tournaments.record_type, RecordType::Tournaments) {
            return Err(DatabaseError::ExpectedTournaments);
        }
        let archives = archives
            .into_iter()
            .enumerate()
            .map(|(index, bytes)| {
                parse::<GameArchive>(bytes.as_ref())
                    .map_err(|error| DatabaseError::Archive { index, error })
            })
            .collect::<Result<_, _>>()?;
        Ok(Self {
            players,
            tournaments,
            archives,
        })
    }

    /// Player names in player number order.
    #[must_use]
    pub fn players(&self) -> &[String] {
        &self.players.names
    }

    /// Tournament names in label number order.
    #[must_use]
    pub fn tournaments(&self) -> &[String] {
        &self.tournaments.names
    }

    /// Look up a game's black or white player, if present in the player list.
    #[must_use]
    pub fn player(&self, number: u16) -> Option<&str> {
        self.players().get(usize::from(number)).map(String::as_str)
    }

    /// Look up a game's tournament, if present in the tournament list.
    #[must_use]
    pub fn tournament(&self, number: u16) -> Option<&str> {
        self.tournaments()
            .get(usize::from(number))
            .map(String::as_str)
    }

    /// Parsed archives in input order, including each archive's metadata.
    #[must_use]
    pub fn archives(&self) -> &[GameArchive] {
        &self.archives
    }

    /// Iterate over all games in archive order.
    pub fn games(&self) -> impl Iterator<Item = &Game> {
        self.archives.iter().flat_map(|archive| &archive.games)
    }
}
