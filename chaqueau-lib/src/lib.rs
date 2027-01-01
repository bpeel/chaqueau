// Chaqueau
// Copyright (C) 2026  Neil Roberts
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <http://www.gnu.org/licenses/>.

use fmt::Write;
use std::fmt;

pub const N_FILES: u8 = 8;
pub const N_RANKS: u8 = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Player {
    White,
    Black,
}

impl Player {
    fn home_rank(&self) -> u8 {
        match self {
            Player::White => N_RANKS - 1,
            Player::Black => 0,
        }
    }

    fn other(&self) -> Player {
        match self {
            Player::White => Player::Black,
            Player::Black => Player::White,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Piece {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

impl Piece {
    pub fn to_char(self) -> char {
        match self {
            Piece::Pawn => 'P',
            Piece::Knight => 'N',
            Piece::Bishop => 'B',
            Piece::Rook => 'R',
            Piece::Queen => 'Q',
            Piece::King => 'K',
        }
    }

    pub fn from_char(ch: char) -> Option<Piece> {
        match ch {
            'P' | '♙' | '♟' => Some(Piece::Pawn),
            'N' | '♘' | '♞' => Some(Piece::Knight),
            'B' | '♗' | '♝' => Some(Piece::Bishop),
            'R' | '♖' | '♜' => Some(Piece::Rook),
            'Q' | '♕' | '♛' => Some(Piece::Queen),
            'K' | '♔' | '♚' => Some(Piece::King),
            _ => None,
        }
    }

    pub fn value(self) -> u16 {
        match self {
            Piece::Pawn => 1,
            Piece::Knight => 3,
            Piece::Bishop => 3,
            Piece::Rook => 5,
            Piece::Queen => 9,
            Piece::King => 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PlayerPiece {
    pub piece: Piece,
    pub player: Player,
}

impl PlayerPiece {
    pub fn symbol(self) -> char {
        match self {
            PlayerPiece {
                piece: Piece::Pawn,
                player: Player::White,
            } => '♙',
            PlayerPiece {
                piece: Piece::Knight,
                player: Player::White,
            } => '♘',
            PlayerPiece {
                piece: Piece::Bishop,
                player: Player::White,
            } => '♗',
            PlayerPiece {
                piece: Piece::Rook,
                player: Player::White,
            } => '♖',
            PlayerPiece {
                piece: Piece::Queen,
                player: Player::White,
            } => '♕',
            PlayerPiece {
                piece: Piece::King,
                player: Player::White,
            } => '♔',
            PlayerPiece {
                piece: Piece::Pawn,
                player: Player::Black,
            } => '♟',
            PlayerPiece {
                piece: Piece::Knight,
                player: Player::Black,
            } => '♞',
            PlayerPiece {
                piece: Piece::Bishop,
                player: Player::Black,
            } => '♝',
            PlayerPiece {
                piece: Piece::Rook,
                player: Player::Black,
            } => '♜',
            PlayerPiece {
                piece: Piece::Queen,
                player: Player::Black,
            } => '♛',
            PlayerPiece {
                piece: Piece::King,
                player: Player::Black,
            } => '♚',
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Position {
    pub file: u8,
    pub rank: u8,
}

impl Position {
    pub fn file_to_char(&self) -> char {
        char::from_u32(self.file as u32 + 'a' as u32).unwrap()
    }

    pub fn rank_to_char(&self) -> char {
        char::from_u32((N_RANKS - 1 - self.rank) as u32 + '1' as u32).unwrap()
    }

    pub fn from_iter<I: IntoIterator<Item = char>>(chars: I) -> Result<Position, ()> {
        let mut chars = chars.into_iter();

        let file = match chars.next() {
            Some(ch) if ch >= 'a' && (ch as u32) < 'a' as u32 + N_FILES as u32 => ch as u8 - b'a',
            _ => return Err(()),
        };

        let rank = match chars.next() {
            Some(ch) if ch >= '1' && (ch as u32) < '1' as u32 + N_RANKS as u32 => {
                N_RANKS - 1 + b'1' - ch as u8
            }
            _ => return Err(()),
        };

        if chars.next().is_some() {
            Err(())
        } else {
            Ok(Position { file, rank })
        }
    }
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.file_to_char(), self.rank_to_char())
    }
}

impl std::str::FromStr for Position {
    type Err = ();

    fn from_str(s: &str) -> Result<Position, ()> {
        Position::from_iter(s.chars())
    }
}

#[derive(Debug, Clone, Copy)]
struct CastlingState {
    pub king_side: bool,
    pub queen_side: bool,
}

#[derive(Debug, Clone, Copy)]
enum FenError {
    UnknownCharacter(char),
    PositionOverflow,
    ShortRank(Position),
    MissingRank(u8),
    InvalidPlayer,
    InvalidCastlingCharacter,
    InvalidEnPassantPosition,
    InvalidHalfMoves,
    InvalidFullMoves,
    MissingData,
    ExtraData,
}

impl fmt::Display for FenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FenError::UnknownCharacter(ch) => write!(f, "unknown character: {}", ch),
            FenError::PositionOverflow => write!(f, "invalid position"),
            FenError::ShortRank(position) => {
                write!(f, "rank {} is too short", position.rank_to_char())
            }
            FenError::MissingRank(rank) => write!(f, "missing rank {}", N_RANKS - rank),
            FenError::InvalidPlayer => write!(f, "invalid next player"),
            FenError::InvalidCastlingCharacter => write!(f, "invalid castling state"),
            FenError::InvalidEnPassantPosition => write!(f, "invalid en-passant position"),
            FenError::InvalidHalfMoves => write!(f, "invalid number of half moves"),
            FenError::InvalidFullMoves => write!(f, "invalid number of full moves"),
            FenError::MissingData => write!(f, "some data is missing"),
            FenError::ExtraData => write!(f, "extra data is provided"),
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Ply {
    Normal(Position, Position),
    Promotion(Position, Position, Piece),
    KingSideCastle,
    QueenSideCastle,
}

type Board = [Option<PlayerPiece>; (N_FILES * N_RANKS) as usize];

#[derive(Debug, Clone)]
struct GameState {
    pub board: Board,
    pub next_player: Player,
    pub castling_state: [CastlingState; 2],
    pub en_passant_file: Option<u8>,
    pub half_moves: u16,
    pub full_moves: u16,
}

fn parse_piece(piece_char: char) -> Result<PlayerPiece, FenError> {
    let piece = match piece_char.to_ascii_lowercase() {
        'p' => Piece::Pawn,
        'n' => Piece::Knight,
        'b' => Piece::Bishop,
        'r' => Piece::Rook,
        'q' => Piece::Queen,
        'k' => Piece::King,
        _ => return Err(FenError::UnknownCharacter(piece_char)),
    };

    let player = if piece_char.is_ascii_lowercase() {
        Player::Black
    } else {
        Player::White
    };

    Ok(PlayerPiece { piece, player })
}

fn check_rank_end(position: Position) -> Result<(), FenError> {
    if position.file < N_FILES {
        Err(FenError::ShortRank(position))
    } else if position.file > N_FILES {
        Err(FenError::PositionOverflow)
    } else {
        Ok(())
    }
}

fn parse_board<I: IntoIterator<Item = char>>(fen_board: I) -> Result<Board, FenError> {
    let mut position = Position { file: 0, rank: 0 };
    let mut board: Board = [None; (N_FILES * N_RANKS) as usize];

    for ch in fen_board {
        if ch.is_ascii_alphabetic() {
            let piece = parse_piece(ch)?;

            if position.file >= N_FILES || position.rank >= N_RANKS {
                return Err(FenError::PositionOverflow);
            }

            board[(position.file + position.rank * N_FILES) as usize] = Some(piece);
            position.file += 1;
        } else if ('1'..='8').contains(&ch) {
            position.file += ch.to_digit(10).unwrap() as u8;
        } else if ch == '/' {
            check_rank_end(position)?;
            position.file = 0;
            position.rank += 1;
        } else {
            return Err(FenError::UnknownCharacter(ch));
        }
    }

    check_rank_end(position)?;

    if position.rank >= N_RANKS {
        Err(FenError::PositionOverflow)
    } else if position.rank < N_RANKS - 1 {
        Err(FenError::MissingRank(position.rank + 1))
    } else {
        Ok(board)
    }
}

fn parse_castling_state<I>(fen: I) -> Result<[CastlingState; 2], FenError>
where
    I: IntoIterator<Item = char>,
{
    let mut state = [
        CastlingState {
            king_side: false,
            queen_side: false,
        },
        CastlingState {
            king_side: false,
            queen_side: false,
        },
    ];

    let mut fen = fen.into_iter().peekable();

    if fen.peek() == Some(&'-') {
        fen.next();
        if fen.next().is_some() {
            return Err(FenError::InvalidCastlingCharacter);
        } else {
            return Ok(state);
        }
    }

    for ch in fen {
        match ch {
            'K' => state[Player::White as usize].king_side = true,
            'Q' => state[Player::White as usize].queen_side = true,
            'k' => state[Player::Black as usize].king_side = true,
            'q' => state[Player::Black as usize].queen_side = true,
            _ => return Err(FenError::InvalidCastlingCharacter),
        }
    }

    Ok(state)
}

fn parse_en_passant_file<I>(fen: I) -> Result<Option<u8>, FenError>
where
    I: IntoIterator<Item = char>,
{
    let mut fen = fen.into_iter().peekable();

    if fen.peek() == Some(&'-') {
        fen.next();
        if fen.next().is_some() {
            return Err(FenError::InvalidEnPassantPosition);
        } else {
            return Ok(None);
        }
    }

    match Position::from_iter(fen) {
        Ok(position) => Ok(Some(position.file)),
        Err(_) => Err(FenError::InvalidEnPassantPosition),
    }
}

fn parse_u16<I: IntoIterator<Item = char>>(chars: I) -> Option<u16> {
    let mut had_char = false;
    let mut result = 0u16;

    for ch in chars {
        if ('0'..='9').contains(&ch) {
            result = result
                .checked_mul(10)?
                .checked_add((ch as u8 - b'0') as u16)?;
            had_char = true;
        } else {
            return None;
        }
    }

    if had_char { Some(result) } else { None }
}

struct PartIterator<I> {
    iter: I,
}

impl<I: Iterator<Item = char>> Iterator for PartIterator<I> {
    type Item = char;

    fn next(&mut self) -> Option<char> {
        match self.iter.next() {
            Some(' ') => None,
            other => other,
        }
    }
}

impl<I> PartIterator<I> {
    pub fn new(iter: I) -> PartIterator<I> {
        PartIterator { iter }
    }
}

impl GameState {
    pub fn from_fen_iter<I>(fen: I) -> Result<GameState, FenError>
    where
        I: IntoIterator<Item = char>,
    {
        let mut board: Option<Board> = None;
        let mut next_player: Option<Player> = None;
        let mut castling_state: Option<[CastlingState; 2]> = None;
        let mut en_passant_file: Option<Option<u8>> = None;
        let mut half_moves: Option<u16> = None;
        let mut full_moves: Option<u16> = None;

        let mut chars = fen.into_iter().peekable();

        while chars.peek().is_some() {
            // Skip whitespace
            while let Some(ch) = chars.peek() {
                if !ch.is_whitespace() {
                    break;
                }
                chars.next();
            }

            if board.is_none() {
                board = Some(parse_board(PartIterator::new(&mut chars))?);
            } else if next_player.is_none() {
                next_player = Some(match chars.next() {
                    Some('w') => Player::White,
                    Some('b') => Player::Black,
                    _ => return Err(FenError::InvalidPlayer),
                });
                if let Some(ch) = chars.next()
                    && !ch.is_whitespace()
                {
                    return Err(FenError::InvalidPlayer);
                }
            } else if castling_state.is_none() {
                castling_state = Some(parse_castling_state(PartIterator::new(&mut chars))?);
            } else if en_passant_file.is_none() {
                en_passant_file = Some(parse_en_passant_file(PartIterator::new(&mut chars))?);
            } else if half_moves.is_none() {
                match parse_u16(PartIterator::new(&mut chars)) {
                    None => return Err(FenError::InvalidHalfMoves),
                    Some(m) => half_moves = Some(m),
                }
            } else if full_moves.is_none() {
                match parse_u16(PartIterator::new(&mut chars)) {
                    None => return Err(FenError::InvalidFullMoves),
                    Some(m) => full_moves = Some(m),
                }
            } else if chars.next().is_none() {
                break;
            } else {
                return Err(FenError::ExtraData);
            }
        }

        if let Some(full_moves) = full_moves {
            Ok(GameState {
                board: board.unwrap(),
                next_player: next_player.unwrap(),
                castling_state: castling_state.unwrap(),
                en_passant_file: en_passant_file.unwrap(),
                half_moves: half_moves.unwrap(),
                full_moves,
            })
        } else {
            Err(FenError::MissingData)
        }
    }

    pub fn from_fen(fen: &str) -> Result<GameState, FenError> {
        GameState::from_fen_iter(fen.chars())
    }

    fn write_board(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for rank in 0..N_RANKS {
            let mut blank_count = 0u8;

            if rank > 0 {
                write!(f, "/")?;
            }

            for file in 0..N_FILES {
                match self.lookup(Position { rank, file }) {
                    None => blank_count += 1,
                    Some(player_piece) => {
                        if blank_count > 0 {
                            write!(f, "{}", blank_count)?;
                            blank_count = 0;
                        }
                        let ch = player_piece.piece.to_char();
                        write!(
                            f,
                            "{}",
                            match player_piece.player {
                                Player::White => ch.to_ascii_uppercase(),
                                Player::Black => ch.to_ascii_lowercase(),
                            }
                        )?;
                    }
                }
            }

            if blank_count > 0 {
                write!(f, "{}", blank_count)?;
            }
        }

        Ok(())
    }

    fn write_castling_state(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self
            .castling_state
            .iter()
            .all(|state| !state.king_side && !state.queen_side)
        {
            write!(f, "-")
        } else {
            for (i, state) in self.castling_state.iter().enumerate() {
                if state.king_side {
                    write!(f, "{}", if i == 0 { 'K' } else { 'k' })?;
                }
                if state.queen_side {
                    write!(f, "{}", if i == 0 { 'Q' } else { 'q' })?;
                }
            }

            Ok(())
        }
    }

    pub fn lookup(&self, position: Position) -> Option<PlayerPiece> {
        self.board[(position.file + position.rank * N_FILES) as usize]
    }

    pub fn set_square(&mut self, position: Position, player_piece: Option<PlayerPiece>) {
        self.board[(position.file + position.rank * N_FILES) as usize] = player_piece;
    }

    fn is_in_check_from_pawn(
        &self,
        position: Position,
        rank_offset: i8,
        pawn_player: Player,
    ) -> bool {
        let rank = position.rank.wrapping_add_signed(rank_offset);

        if rank >= N_RANKS {
            return false;
        }

        for file_offset in [-1, 1] {
            let file = position.file.wrapping_add_signed(file_offset);
            if file >= N_FILES {
                continue;
            }
            let offset_pos = Position { file, rank };
            if let Some(PlayerPiece {
                piece: Piece::Pawn,
                player,
            }) = self.lookup(offset_pos)
                && player == pawn_player
            {
                return true;
            }
        }

        false
    }

    fn is_in_check_from_positions<I, F>(&self, positions: I, player: Player, f: F) -> bool
    where
        I: IntoIterator<Item = Position>,
        F: Fn(Piece) -> bool,
    {
        positions.into_iter().any(|pos| {
            if let Some(player_piece) = self.lookup(pos) {
                player_piece.player != player && f(player_piece.piece)
            } else {
                false
            }
        })
    }

    pub fn is_position_in_check(&self, position: Position, player: Player) -> bool {
        if self.is_in_check_from_positions(
            DiagonalPositions::new(self, position),
            player,
            |piece| matches!(piece, Piece::Queen | Piece::Bishop),
        ) {
            return true;
        }

        if self.is_in_check_from_positions(
            RankFilePositions::new(self, position),
            player,
            |piece| matches!(piece, Piece::Queen | Piece::Rook),
        ) {
            return true;
        }

        if self.is_in_check_from_positions(KnightPositions::new(position), player, |piece| {
            matches!(piece, Piece::Knight)
        }) {
            return true;
        }

        if self.is_in_check_from_positions(KingPositions::new(position), player, |piece| {
            matches!(piece, Piece::King)
        }) {
            return true;
        }

        match player {
            Player::White => {
                if self.is_in_check_from_pawn(position, -1, Player::Black) {
                    return true;
                }
            }
            Player::Black => {
                if self.is_in_check_from_pawn(position, 1, Player::White) {
                    return true;
                }
            }
        }

        false
    }

    pub fn is_player_in_check(&self, player: Player) -> bool {
        for rank in 0..N_RANKS {
            for file in 0..N_FILES {
                let position = Position { file, rank };

                if let Some(PlayerPiece {
                    player: square_player,
                    piece: Piece::King,
                }) = self.lookup(position)
                    && square_player == player
                    && self.is_position_in_check(position, player)
                {
                    return true;
                }
            }
        }

        false
    }

    fn can_castle_ranges(
        &self,
        player: Player,
        mut empty_spaces: std::ops::RangeInclusive<u8>,
        mut king_positions: std::ops::RangeInclusive<u8>,
    ) -> bool {
        let rank = player.home_rank();

        // All of the spaces between the king and the rook must be empty
        if empty_spaces.any(|file| self.lookup(Position { file, rank }).is_some()) {
            return false;
        }

        // The king must not be in check nor during any of its movement
        if king_positions.any(|file| self.is_position_in_check(Position { file, rank }, player)) {
            return false;
        }

        true
    }

    pub fn can_castle_king_side(&self, player: Player) -> bool {
        if !self.castling_state[player as usize].king_side {
            return false;
        }

        self.can_castle_ranges(player, 5..=6, 4..=6)
    }

    pub fn can_castle_queen_side(&self, player: Player) -> bool {
        if !self.castling_state[player as usize].queen_side {
            return false;
        }

        self.can_castle_ranges(player, 1..=3, 1..=4)
    }

    fn apply_normal_ply(&mut self, old_position: Position, new_position: Position) {
        let Some(PlayerPiece { piece, .. }) = self.lookup(old_position) else {
            // This shouldn’t happen
            return;
        };

        if piece == Piece::Pawn {
            // If it has moved two files then set up the en passant
            if new_position.rank.abs_diff(old_position.rank) > 1 {
                self.en_passant_file = Some(new_position.file);
            } else {
                self.en_passant_file = None;

                // If the pawn has changed file and the new square is
                // empty then it must have been a take en passant
                if old_position.file != new_position.file && self.lookup(new_position).is_none() {
                    let take_rank = if new_position.rank >= 4 { 4 } else { 3 };
                    self.set_square(
                        Position {
                            file: new_position.file,
                            rank: take_rank,
                        },
                        None,
                    );
                }
            }

            self.half_moves = 0;
        } else {
            self.en_passant_file = None;

            if piece == Piece::King {
                // No castling it allowed after moving the king
                self.castling_state[self.next_player as usize].king_side = false;
                self.castling_state[self.next_player as usize].queen_side = false;
            } else if old_position.rank == self.next_player.home_rank() {
                // No castling allowed after moving the rooks
                if old_position.file == N_FILES - 1 {
                    self.castling_state[self.next_player as usize].king_side = false;
                } else if old_position.file == 0 {
                    self.castling_state[self.next_player as usize].queen_side = false;
                }
            }

            if self.lookup(new_position).is_some() {
                self.half_moves = 0;
            } else {
                self.half_moves += 1;
            }
        }

        self.set_square(old_position, None);
        self.set_square(
            new_position,
            Some(PlayerPiece {
                player: self.next_player,
                piece,
            }),
        );
    }

    fn apply_castle(&mut self, new_king_file: u8, old_rook_file: u8, new_rook_file: u8) {
        let rank = self.next_player.home_rank();

        // Move the king
        self.set_square(Position { file: 4, rank }, None);
        self.set_square(
            Position {
                file: new_king_file,
                rank,
            },
            Some(PlayerPiece {
                player: self.next_player,
                piece: Piece::King,
            }),
        );

        // Move the rook
        self.set_square(
            Position {
                file: old_rook_file,
                rank,
            },
            None,
        );
        self.set_square(
            Position {
                file: new_rook_file,
                rank,
            },
            Some(PlayerPiece {
                player: self.next_player,
                piece: Piece::Rook,
            }),
        );

        // No more castling can be done by this player
        self.castling_state[self.next_player as usize].king_side = false;
        self.castling_state[self.next_player as usize].queen_side = false;

        self.en_passant_file = None;

        self.half_moves += 1;
    }

    pub fn apply_ply(&mut self, ply: Ply) {
        match ply {
            Ply::Normal(start_pos, end_pos) => self.apply_normal_ply(start_pos, end_pos),
            Ply::Promotion(start_pos, end_pos, new_piece) => {
                self.apply_normal_ply(start_pos, end_pos);
                self.set_square(
                    end_pos,
                    Some(PlayerPiece {
                        piece: new_piece,
                        player: self.next_player,
                    }),
                );
            }
            Ply::KingSideCastle => self.apply_castle(6, 7, 5),
            Ply::QueenSideCastle => self.apply_castle(2, 0, 3),
        }

        if self.next_player == Player::Black {
            self.full_moves += 1;
        }

        self.next_player = self.next_player.other();
    }

    pub fn display_board(self, pov: Player) -> [char; ((N_FILES + 1) * (N_RANKS + 1)) as usize] {
        let mut result = [' '; ((N_FILES + 1) * (N_RANKS + 1)) as usize];

        for rank in 0..N_RANKS {
            let rank_num = match pov {
                Player::White => N_RANKS - rank,
                Player::Black => rank + 1,
            };
            result[(rank * (N_FILES + 1)) as usize] = (rank_num + b'0') as char;

            for file in 0..N_FILES {
                let position = match pov {
                    Player::White => Position { file, rank },
                    Player::Black => Position {
                        file: N_FILES - 1 - file,
                        rank: N_RANKS - 1 - rank,
                    },
                };

                if let Some(player_piece) = self.lookup(position) {
                    result[(rank * (N_FILES + 1) + file + 1) as usize] = player_piece.symbol();
                }
            }
        }

        for x in 0..N_FILES {
            let file = match pov {
                Player::White => x,
                Player::Black => N_FILES - 1 - x,
            };
            result[(N_RANKS * (N_FILES + 1) + x + 1) as usize] = (file + b'a') as char;
        }

        result
    }

    pub fn evaluation(&self, player: Player) -> u16 {
        self.board
            .iter()
            .map(|square| {
                if let Some(player_piece) = square
                    && player_piece.player == player
                {
                    player_piece.piece.value()
                } else {
                    0
                }
            })
            .sum()
    }
}

impl Default for GameState {
    fn default() -> GameState {
        // Default to the standard starting position
        GameState::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap()
    }
}

impl fmt::Display for GameState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.write_board(f)?;

        write!(
            f,
            " {} ",
            match self.next_player {
                Player::White => 'w',
                Player::Black => 'b',
            }
        )?;

        self.write_castling_state(f)?;

        match self.en_passant_file {
            None => write!(f, " -")?,
            Some(file) => {
                let rank = match self.next_player {
                    Player::White => 2,
                    Player::Black => 5,
                };
                write!(f, " {}", Position { file, rank })?;
            }
        }

        write!(f, " {} {}", self.half_moves, self.full_moves)
    }
}

struct DiagonalPositions<'a> {
    state: &'a GameState,
    direction: u8,
    distance: u8,
    start_pos: Position,
}

impl<'a> DiagonalPositions<'a> {
    pub fn new(state: &'a GameState, start_pos: Position) -> DiagonalPositions<'a> {
        DiagonalPositions {
            state,
            direction: 0,
            distance: 1,
            start_pos,
        }
    }

    fn next_direction(&mut self) {
        self.direction += 1;
        self.distance = 1;
    }
}

impl<'a> Iterator for DiagonalPositions<'a> {
    type Item = Position;

    fn next(&mut self) -> Option<Position> {
        loop {
            let next_pos = match self.direction {
                0 => Position {
                    file: self.start_pos.file.wrapping_sub(self.distance),
                    rank: self.start_pos.rank.wrapping_sub(self.distance),
                },
                1 => Position {
                    file: self.start_pos.file + self.distance,
                    rank: self.start_pos.rank.wrapping_sub(self.distance),
                },
                2 => Position {
                    file: self.start_pos.file + self.distance,
                    rank: self.start_pos.rank + self.distance,
                },
                3 => Position {
                    file: self.start_pos.file.wrapping_sub(self.distance),
                    rank: self.start_pos.rank + self.distance,
                },
                _ => break None,
            };

            if next_pos.file >= N_FILES || next_pos.rank >= N_RANKS {
                self.next_direction();
            } else {
                if self.state.lookup(next_pos).is_some() {
                    self.next_direction();
                } else {
                    self.distance += 1;
                }

                break Some(next_pos);
            }
        }
    }
}

struct RankFilePositions<'a> {
    state: &'a GameState,
    direction: u8,
    distance: u8,
    start_pos: Position,
}

impl<'a> RankFilePositions<'a> {
    pub fn new(state: &'a GameState, start_pos: Position) -> RankFilePositions<'a> {
        RankFilePositions {
            state,
            direction: 0,
            distance: 1,
            start_pos,
        }
    }

    fn next_direction(&mut self) {
        self.direction += 1;
        self.distance = 1;
    }
}

impl<'a> Iterator for RankFilePositions<'a> {
    type Item = Position;

    fn next(&mut self) -> Option<Position> {
        loop {
            let next_pos = match self.direction {
                0 => Position {
                    file: self.start_pos.file,
                    rank: self.start_pos.rank.wrapping_sub(self.distance),
                },
                1 => Position {
                    file: self.start_pos.file + self.distance,
                    rank: self.start_pos.rank,
                },
                2 => Position {
                    file: self.start_pos.file,
                    rank: self.start_pos.rank + self.distance,
                },
                3 => Position {
                    file: self.start_pos.file.wrapping_sub(self.distance),
                    rank: self.start_pos.rank,
                },
                _ => break None,
            };

            if next_pos.file >= N_FILES || next_pos.rank >= N_RANKS {
                self.next_direction();
            } else {
                if self.state.lookup(next_pos).is_some() {
                    self.next_direction();
                } else {
                    self.distance += 1;
                }

                break Some(next_pos);
            }
        }
    }
}

type QueenPositions<'a> = std::iter::Chain<DiagonalPositions<'a>, RankFilePositions<'a>>;

struct KnightPositions {
    direction: u8,
    start_pos: Position,
}

impl KnightPositions {
    fn new(start_pos: Position) -> KnightPositions {
        KnightPositions {
            direction: 0,
            start_pos,
        }
    }
}

static KNIGHT_OFFSETS: [(i8, i8); 8] = [
    (-1, -2),
    (1, -2),
    (2, -1),
    (2, 1),
    (-1, 2),
    (1, 2),
    (-2, -1),
    (-2, 1),
];

impl Iterator for KnightPositions {
    type Item = Position;

    fn next(&mut self) -> Option<Position> {
        loop {
            let Some(offset) = KNIGHT_OFFSETS.get(self.direction as usize) else {
                break None;
            };

            let new_pos = Position {
                file: self.start_pos.file.wrapping_add_signed(offset.0),
                rank: self.start_pos.rank.wrapping_add_signed(offset.1),
            };

            self.direction += 1;

            if new_pos.file < N_FILES && new_pos.rank < N_RANKS {
                break Some(new_pos);
            }
        }
    }
}

struct KingPositions {
    file_offset: i8,
    rank_offset: i8,
    start_pos: Position,
}

impl KingPositions {
    fn new(start_pos: Position) -> KingPositions {
        KingPositions {
            file_offset: -1,
            rank_offset: -1,
            start_pos,
        }
    }
}

impl Iterator for KingPositions {
    type Item = Position;

    fn next(&mut self) -> Option<Position> {
        while self.rank_offset <= 1 {
            let file_offset = self.file_offset;
            let rank_offset = self.rank_offset;

            self.file_offset += 1;

            if self.file_offset > 1 {
                self.file_offset = -1;
                self.rank_offset += 1;
            }

            if file_offset != 0 || rank_offset != 0 {
                let file = self.start_pos.file.wrapping_add_signed(file_offset);
                let rank = self.start_pos.rank.wrapping_add_signed(rank_offset);

                if file < N_FILES && rank < N_RANKS {
                    return Some(Position { file, rank });
                }
            }
        }

        None
    }
}

struct PawnPositions<'a> {
    state: &'a GameState,
    next_move: u8,
    start_pos: Position,
}

impl<'a> PawnPositions<'a> {
    const ADVANCE_ONE: u8 = 0;
    const ADVANCE_TWO: u8 = 1;
    const TAKE_LEFT: u8 = 2;
    const TAKE_RIGHT: u8 = 3;
    const FINISHED: u8 = 4;

    pub fn new(state: &'a GameState, start_pos: Position) -> PawnPositions<'a> {
        // There shouldn’t be any pawns on the home row but just in
        // case there is some strange starting position let’s handle
        // that so that it won’t crash
        let next_move = if start_pos.rank == state.next_player.home_rank() {
            PawnPositions::FINISHED
        } else {
            0
        };

        PawnPositions {
            state,
            next_move,
            start_pos,
        }
    }

    fn try_take(&self, rank_offset: i8, file_offset: i8) -> Option<Position> {
        let new_file = self.start_pos.file.wrapping_add_signed(file_offset);

        if new_file >= N_FILES {
            return None;
        }

        let new_position = Position {
            file: new_file,
            rank: self.start_pos.rank.wrapping_add_signed(rank_offset),
        };

        match self.state.lookup(new_position) {
            Some(player_piece) => {
                if player_piece.player == self.state.next_player.other() {
                    Some(new_position)
                } else {
                    None
                }
            }
            None => {
                let en_passant_rank = match self.state.next_player {
                    Player::White => 2,
                    Player::Black => N_FILES - 3,
                };

                if let Some(en_passant_file) = self.state.en_passant_file
                    && en_passant_file == new_file
                    && new_position.rank == en_passant_rank
                {
                    Some(new_position)
                } else {
                    None
                }
            }
        }
    }
}

impl<'a> Iterator for PawnPositions<'a> {
    type Item = Position;

    fn next(&mut self) -> Option<Position> {
        let move_direction = match self.state.next_player {
            Player::White => -1i8,
            Player::Black => 1i8,
        };

        loop {
            let next_move = self.next_move;

            self.next_move += 1;

            match next_move {
                PawnPositions::ADVANCE_ONE => {
                    let new_pos = Position {
                        file: self.start_pos.file,
                        rank: self.start_pos.rank.wrapping_add_signed(move_direction),
                    };
                    if self.state.lookup(new_pos).is_none() {
                        break Some(new_pos);
                    }
                }
                PawnPositions::ADVANCE_TWO => {
                    let home_row = match self.state.next_player {
                        Player::White => N_RANKS - 2,
                        Player::Black => 1,
                    };
                    if self.start_pos.rank == home_row {
                        let skip_pos = Position {
                            file: self.start_pos.file,
                            rank: self.start_pos.rank.wrapping_add_signed(move_direction),
                        };
                        let new_pos = Position {
                            file: self.start_pos.file,
                            rank: self.start_pos.rank.wrapping_add_signed(move_direction * 2),
                        };

                        if self.state.lookup(skip_pos).is_none()
                            && self.state.lookup(new_pos).is_none()
                        {
                            break Some(new_pos);
                        }
                    }
                }
                PawnPositions::TAKE_LEFT => {
                    if let Some(position) = self.try_take(move_direction, -1) {
                        break Some(position);
                    }
                }
                PawnPositions::TAKE_RIGHT => {
                    if let Some(position) = self.try_take(move_direction, 1) {
                        break Some(position);
                    }
                }
                _ => break None,
            }
        }
    }
}

fn maybe_write_start_pos<I>(
    f: &mut fmt::Formatter<'_>,
    state: &GameState,
    start_pos: Position,
    end_pos: Position,
    player_piece: PlayerPiece,
    positions: I,
) -> fmt::Result
where
    I: IntoIterator<Item = Position>,
{
    let mut file_collision = false;
    let mut rank_collision = false;
    let mut need_disambiguation = false;

    for pos in positions {
        if pos != start_pos && state.lookup(pos) == Some(player_piece) {
            // We don’t need to take the piece into account if moving
            // it would put the player in check
            let mut new_state = state.clone();
            new_state.apply_ply(Ply::Normal(pos, end_pos));
            if new_state.is_player_in_check(player_piece.player) {
                continue;
            }
            need_disambiguation = true;

            if pos.file == start_pos.file {
                file_collision = true;
            } else if pos.rank == start_pos.rank {
                rank_collision = true;
            }
        }
    }

    if need_disambiguation {
        if !file_collision {
            write!(f, "{}", start_pos.file_to_char())?;
        } else if !rank_collision {
            write!(f, "{}", start_pos.rank_to_char())?;
        } else {
            write!(f, "{}", start_pos)?;
        }
    }

    Ok(())
}

fn write_normal_ply(
    f: &mut fmt::Formatter<'_>,
    start_pos: Position,
    end_pos: Position,
    state: &GameState,
    use_symbols: bool,
) -> fmt::Result {
    let Some(player_piece) = state.lookup(start_pos) else {
        // No piece on the start position, this shouldn’t happen
        return write!(f, "?");
    };

    if player_piece.piece != Piece::Pawn {
        if use_symbols {
            write!(
                f,
                "{}\u{fe0e}",
                PlayerPiece {
                    player: Player::White,
                    piece: player_piece.piece
                }
                .symbol()
            )?;
        } else {
            write!(f, "{}", player_piece.piece.to_char())?;
        }
    }

    match player_piece.piece {
        Piece::Pawn => {
            if start_pos.file != end_pos.file {
                write!(f, "{}x", start_pos.file_to_char())?;
            }
        }
        Piece::Knight => {
            maybe_write_start_pos(
                f,
                state,
                start_pos,
                end_pos,
                player_piece,
                KnightPositions::new(end_pos),
            )?;
        }
        Piece::Bishop => {
            maybe_write_start_pos(
                f,
                state,
                start_pos,
                end_pos,
                player_piece,
                DiagonalPositions::new(state, end_pos),
            )?;
        }
        Piece::Rook => {
            maybe_write_start_pos(
                f,
                state,
                start_pos,
                end_pos,
                player_piece,
                RankFilePositions::new(state, end_pos),
            )?;
        }
        Piece::Queen => {
            maybe_write_start_pos(
                f,
                state,
                start_pos,
                end_pos,
                player_piece,
                DiagonalPositions::new(state, end_pos)
                    .chain(RankFilePositions::new(state, end_pos)),
            )?;
        }
        Piece::King => (),
    }

    if player_piece.piece != Piece::Pawn && state.lookup(end_pos).is_some() {
        write!(f, "x")?;
    }

    write!(f, "{}", end_pos)
}

#[derive(Debug)]
enum AlgebraicError {
    InvalidNotation,
    InvalidMove,
    AmbiguousPiece(Position, Position),
}

impl fmt::Display for AlgebraicError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AlgebraicError::InvalidNotation => write!(f, "invalid notation"),
            AlgebraicError::InvalidMove => write!(f, "invalid move"),
            AlgebraicError::AmbiguousPiece(pos_a, pos_b) => {
                write!(f, "ambiguous piece between {} and {}", pos_a, pos_b)
            }
        }
    }
}

fn parse_file(ch: char) -> Option<u8> {
    if ('a'..(b'a' + N_FILES) as char).contains(&ch) {
        Some(ch as u8 - b'a')
    } else {
        None
    }
}

fn parse_rank(ch: char) -> Option<u8> {
    if ('1'..(b'1' + N_FILES) as char).contains(&ch) {
        Some(N_FILES - 1 + b'1' - ch as u8)
    } else {
        None
    }
}

impl Ply {
    pub fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
        state: &GameState,
        use_symbols: bool,
    ) -> fmt::Result {
        match self {
            &Ply::Normal(start_pos, end_pos) => {
                write_normal_ply(f, start_pos, end_pos, state, use_symbols)?;
            }
            &Ply::Promotion(start_pos, end_pos, new_piece) => {
                write_normal_ply(f, start_pos, end_pos, state, use_symbols)?;
                write!(f, "={}", new_piece.to_char())?
            }
            Ply::KingSideCastle => write!(f, "O-O")?,
            Ply::QueenSideCastle => write!(f, "O-O-O")?,
        }

        let mut new_state = state.clone();
        new_state.apply_ply(*self);

        if new_state.is_player_in_check(new_state.next_player) {
            write!(
                f,
                "{}",
                if Plys::new(&new_state).next().is_none() {
                    '#'
                } else {
                    '+'
                }
            )?;
        }

        Ok(())
    }

    fn from_algebraic_data(
        state: &GameState,
        piece: Piece,
        source_file: Option<u8>,
        source_rank: Option<u8>,
        dest: Position,
        promotion: Option<Piece>,
    ) -> Result<Ply, AlgebraicError> {
        // Can’t take your own pieces
        if let Some(PlayerPiece { player, .. }) = state.lookup(dest)
            && player == state.next_player
        {
            return Err(AlgebraicError::InvalidMove);
        }
        // Must promote if it’s not moving a pawn to the opposite rank
        if (piece == Piece::Pawn && dest.rank == state.next_player.other().home_rank())
            != promotion.is_some()
        {
            return Err(AlgebraicError::InvalidMove);
        }

        let mut found_source = None;
        let mut found_ply = None;

        let source_rank_range = match source_rank {
            Some(rank) => rank..rank + 1,
            None => 0..N_RANKS,
        };

        for source_rank in source_rank_range {
            let source_file_range = match source_file {
                Some(file) => file..file + 1,
                None => 0..N_FILES,
            };

            for source_file in source_file_range {
                let source_position = Position {
                    file: source_file,
                    rank: source_rank,
                };

                if state.lookup(source_position)
                    != Some(PlayerPiece {
                        player: state.next_player,
                        piece,
                    })
                {
                    continue;
                }

                for position in CombinedPositions::new(state, source_position, piece) {
                    if position != dest {
                        continue;
                    }

                    let ply = match promotion {
                        Some(promotion_piece) => {
                            Ply::Promotion(source_position, dest, promotion_piece)
                        }
                        None => Ply::Normal(source_position, dest),
                    };

                    let mut new_state = state.clone();
                    new_state.apply_ply(ply);

                    if new_state.is_player_in_check(state.next_player) {
                        continue;
                    }

                    if let Some(other_source) = found_source {
                        return Err(AlgebraicError::AmbiguousPiece(
                            other_source,
                            source_position,
                        ));
                    }

                    found_source = Some(source_position);
                    found_ply = Some(ply);
                }
            }
        }

        found_ply.ok_or(AlgebraicError::InvalidMove)
    }

    fn from_positional_algebraic<I>(state: &GameState, notation: I) -> Result<Ply, AlgebraicError>
    where
        I: IntoIterator<Item = char>,
    {
        enum ParseState {
            MaybePiece,
            MaybeVariantSelector,
            SourceFile,
            SourceRank,
            MaybeCapture,
            DestFile,
            DestRank,
            MaybeEquals,
            Promotion,
            MaybeCheck,
            End,
            Done,
        }

        let mut iter = notation.into_iter().chain(std::iter::once(' ')).peekable();

        let mut parse_state = ParseState::MaybePiece;

        let mut piece = Piece::Pawn;
        let mut source_file = None;
        let mut source_rank = None;
        let mut dest = Position { file: 0, rank: 0 };
        let mut promotion = None;
        let mut capture = false;

        while let Some(&ch) = iter.peek() {
            match parse_state {
                ParseState::MaybePiece => {
                    parse_state = if let Some(char_piece) = Piece::from_char(ch) {
                        piece = char_piece;
                        iter.next();
                        ParseState::MaybeVariantSelector
                    } else {
                        ParseState::SourceFile
                    }
                }
                ParseState::MaybeVariantSelector => {
                    if ch == '\u{fe0e}' || ch == '\u{fe0f}' {
                        iter.next();
                    }
                    parse_state = ParseState::SourceFile;
                }
                ParseState::SourceFile => {
                    if let Some(char_file) = parse_file(ch) {
                        source_file = Some(char_file);
                        iter.next();
                    }
                    parse_state = ParseState::SourceRank;
                }
                ParseState::SourceRank => {
                    if let Some(char_rank) = parse_rank(ch) {
                        source_rank = Some(char_rank);
                        iter.next();
                    }
                    parse_state = ParseState::MaybeCapture;
                }
                ParseState::MaybeCapture => {
                    if ch == 'x' {
                        capture = true;
                        iter.next();
                    }
                    parse_state = ParseState::DestFile;
                }
                ParseState::DestFile => match parse_file(ch) {
                    Some(char_file) => {
                        dest.file = char_file;
                        parse_state = ParseState::DestRank;
                        iter.next();
                    }
                    None => {
                        if !capture
                            && let Some(file) = source_file.take()
                            && let Some(rank) = source_rank.take()
                        {
                            dest = Position { file, rank };
                            parse_state = ParseState::MaybeEquals;
                        } else {
                            return Err(AlgebraicError::InvalidNotation);
                        }
                    }
                },
                ParseState::DestRank => match parse_rank(ch) {
                    Some(char_rank) => {
                        dest.rank = char_rank;
                        parse_state = ParseState::MaybeEquals;
                        iter.next();
                    }
                    None => {
                        return Err(AlgebraicError::InvalidNotation);
                    }
                },
                ParseState::MaybeEquals => {
                    if ch == '=' {
                        parse_state = ParseState::Promotion;
                        iter.next();
                    } else {
                        parse_state = ParseState::MaybeCheck;
                    }
                }
                ParseState::Promotion => match Piece::from_char(ch) {
                    Some(char_piece) => {
                        if let Piece::King | Piece::Pawn = char_piece {
                            return Err(AlgebraicError::InvalidNotation);
                        }
                        promotion = Some(char_piece);
                        parse_state = ParseState::MaybeCheck;
                        iter.next();
                    }
                    None => {
                        return Err(AlgebraicError::InvalidNotation);
                    }
                },
                ParseState::MaybeCheck => {
                    if ch == '+' || ch == '#' {
                        iter.next();
                    }
                    parse_state = ParseState::End;
                }
                ParseState::End => {
                    if ch != ' ' {
                        return Err(AlgebraicError::InvalidNotation);
                    }
                    iter.next();
                    parse_state = ParseState::Done;
                }
                ParseState::Done => return Err(AlgebraicError::InvalidNotation),
            }
        }

        if !matches!(parse_state, ParseState::Done) {
            return Err(AlgebraicError::InvalidNotation);
        }

        Ply::from_algebraic_data(state, piece, source_file, source_rank, dest, promotion)
    }

    pub fn from_algebraic_iter<I>(state: &GameState, notation: I) -> Result<Ply, AlgebraicError>
    where
        I: IntoIterator<Item = char>,
    {
        let mut chars = notation.into_iter().peekable();

        if chars.peek() == Some(&'O') {
            chars.next();

            let mut count = 0;

            while let Some(ch) = chars.next() {
                if ch != '-' || chars.next() != Some('O') {
                    return Err(AlgebraicError::InvalidMove);
                }
                count += 1;
            }

            match count {
                1 if state.can_castle_king_side(state.next_player) => Ok(Ply::KingSideCastle),
                2 if state.can_castle_queen_side(state.next_player) => Ok(Ply::QueenSideCastle),
                _ => Err(AlgebraicError::InvalidMove),
            }
        } else {
            Ply::from_positional_algebraic(state, chars)
        }
    }

    #[cfg(test)]
    pub fn from_algebraic(state: &GameState, notation: &str) -> Result<Ply, AlgebraicError> {
        Ply::from_algebraic_iter(state, notation.chars())
    }
}

enum CombinedPositions<'a> {
    Diagonal(DiagonalPositions<'a>),
    RankFile(RankFilePositions<'a>),
    Queen(QueenPositions<'a>),
    Knight(KnightPositions),
    King(KingPositions),
    Pawn(PawnPositions<'a>),
}

impl<'a> CombinedPositions<'a> {
    fn new(state: &'a GameState, position: Position, piece: Piece) -> CombinedPositions<'a> {
        match piece {
            Piece::Knight => CombinedPositions::Knight(KnightPositions::new(position)),
            Piece::Bishop => CombinedPositions::Diagonal(DiagonalPositions::new(state, position)),
            Piece::Rook => CombinedPositions::RankFile(RankFilePositions::new(state, position)),
            Piece::Queen => CombinedPositions::Queen(
                DiagonalPositions::new(state, position)
                    .chain(RankFilePositions::new(state, position)),
            ),
            Piece::King => CombinedPositions::King(KingPositions::new(position)),
            Piece::Pawn => CombinedPositions::Pawn(PawnPositions::new(state, position)),
        }
    }
}

impl<'a> Iterator for CombinedPositions<'a> {
    type Item = Position;

    fn next(&mut self) -> Option<Position> {
        match self {
            CombinedPositions::Diagonal(iter) => iter.next(),
            CombinedPositions::RankFile(iter) => iter.next(),
            CombinedPositions::Queen(iter) => iter.next(),
            CombinedPositions::Knight(iter) => iter.next(),
            CombinedPositions::King(iter) => iter.next(),
            CombinedPositions::Pawn(iter) => iter.next(),
        }
    }
}

struct StatePly<'a> {
    state: &'a GameState,
    ply: Ply,
}

impl<'a> StatePly<'a> {
    fn new(state: &'a GameState, ply: Ply) -> StatePly<'a> {
        StatePly { state, ply }
    }
}

impl<'a> fmt::Display for StatePly<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.ply.fmt(f, self.state, false)
    }
}

struct SymbolPly<'a> {
    state: &'a GameState,
    ply: Ply,
}

impl<'a> SymbolPly<'a> {
    fn new(state: &'a GameState, ply: Ply) -> SymbolPly<'a> {
        SymbolPly { state, ply }
    }
}

impl<'a> fmt::Display for SymbolPly<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.ply.fmt(f, self.state, true)
    }
}

struct PromotionIterator {
    next_piece: Piece,
}

impl PromotionIterator {
    pub fn new() -> PromotionIterator {
        PromotionIterator {
            next_piece: Piece::Knight,
        }
    }
}

impl Iterator for PromotionIterator {
    type Item = Piece;

    fn next(&mut self) -> Option<Piece> {
        match self.next_piece {
            Piece::Knight => {
                self.next_piece = Piece::Bishop;
                Some(Piece::Knight)
            }
            Piece::Bishop => {
                self.next_piece = Piece::Rook;
                Some(Piece::Bishop)
            }
            Piece::Rook => {
                self.next_piece = Piece::Queen;
                Some(Piece::Rook)
            }
            Piece::Queen => {
                self.next_piece = Piece::Pawn;
                Some(Piece::Queen)
            }
            _ => None,
        }
    }
}

struct Plys<'a> {
    state: &'a GameState,
    position: Position,
    square_iterator: Option<CombinedPositions<'a>>,
    promotion: Option<(Position, PromotionIterator)>,
    tried_king_side_castle: bool,
    tried_queen_side_castle: bool,
}

impl<'a> Plys<'a> {
    pub fn new(state: &'a GameState) -> Plys<'a> {
        Plys {
            state,
            position: Position { file: 0, rank: 0 },
            square_iterator: None,
            promotion: None,
            tried_king_side_castle: false,
            tried_queen_side_castle: false,
        }
    }

    fn next_position(&mut self) {
        self.position.file += 1;

        if self.position.file >= N_FILES {
            self.position.rank += 1;
            self.position.file = 0;
        }

        self.square_iterator = None;
    }

    fn try_normal_ply(&mut self) -> Option<Ply> {
        let new_position = match &mut self.square_iterator {
            None => {
                match self.state.lookup(self.position) {
                    None => self.next_position(),
                    Some(player_piece) => {
                        if player_piece.player != self.state.next_player {
                            self.next_position();
                        } else {
                            self.square_iterator = Some(CombinedPositions::new(
                                self.state,
                                self.position,
                                player_piece.piece,
                            ));
                        }
                    }
                }
                return None;
            }
            Some(iter) => match iter.next() {
                None => {
                    self.next_position();
                    return None;
                }
                Some(position) => position,
            },
        };

        // The player can’t take its own pieces
        if let Some(PlayerPiece { player, .. }) = self.state.lookup(new_position)
            && player == self.state.next_player
        {
            return None;
        }

        let ply;

        // If we’ve moving a pawn onto the other player’s home rank
        // then start a promotion iterator instead
        if let Some(PlayerPiece {
            piece: Piece::Pawn, ..
        }) = self.state.lookup(self.position)
            && new_position.rank == self.state.next_player.other().home_rank()
        {
            let mut iter = PromotionIterator::new();
            ply = Ply::Promotion(self.position, new_position, iter.next().unwrap());
            self.promotion = Some((new_position, iter));
        } else {
            ply = Ply::Normal(self.position, new_position);
        };

        // Don’t allow plys that leave the player in check
        let mut new_state = self.state.clone();
        new_state.apply_ply(ply);
        if new_state.is_player_in_check(self.state.next_player) {
            self.promotion = None;
            return None;
        }

        Some(ply)
    }
}

impl<'a> Iterator for Plys<'a> {
    type Item = Ply;

    fn next(&mut self) -> Option<Ply> {
        while self.position.rank < N_RANKS {
            if let Some((end_pos, iter)) = &mut self.promotion
                && let Some(piece) = iter.next()
            {
                return Some(Ply::Promotion(self.position, *end_pos, piece));
            }

            if let Some(ply) = self.try_normal_ply() {
                return Some(ply);
            }
        }

        if !self.tried_king_side_castle {
            self.tried_king_side_castle = true;
            if self.state.can_castle_king_side(self.state.next_player) {
                return Some(Ply::KingSideCastle);
            }
        }

        if !self.tried_queen_side_castle {
            self.tried_queen_side_castle = true;
            if self.state.can_castle_queen_side(self.state.next_player) {
                return Some(Ply::QueenSideCastle);
            }
        }

        None
    }
}

#[repr(C)]
#[allow(non_camel_case_types)]
pub enum ChaqueauResult {
    OK,
    INVALID_PLY,
    INVALID_FEN,
}

unsafe fn game_state_from_utf16_pointer(s: *const u16, len: usize) -> Result<GameState, FenError> {
    let fen_slice = unsafe { std::slice::from_raw_parts(s, len) };
    GameState::from_fen_iter(
        char::decode_utf16(fen_slice.iter().cloned())
            .map(|r| r.unwrap_or(char::REPLACEMENT_CHARACTER)),
    )
}

unsafe fn ply_from_utf16_pointer(
    state: &GameState,
    s: *const u16,
    len: usize,
) -> Result<Ply, AlgebraicError> {
    let ply_slice = unsafe { std::slice::from_raw_parts(s, len) };
    Ply::from_algebraic_iter(
        state,
        char::decode_utf16(ply_slice.iter().cloned())
            .map(|r| r.unwrap_or(char::REPLACEMENT_CHARACTER)),
    )
}

unsafe fn string_to_utf8_pointer(s: String, s_out: *mut *mut u8, len_out: *mut usize) {
    unsafe {
        *len_out = s.len();
        let raw = Box::into_raw(s.into_bytes().into_boxed_slice());
        *s_out = (*raw).as_mut_ptr();
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn chaqueau_free_string(s: *mut u8, len: usize) {
    unsafe {
        let _ = Box::from_raw(std::slice::from_raw_parts_mut(s, len));
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn chaqueau_game_start(fen_result: *mut *mut u8, fen_result_len: *mut usize) {
    let state = GameState::default();

    unsafe {
        string_to_utf8_pointer(state.to_string(), fen_result, fen_result_len);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn chaqueau_apply_ply(
    fen: *const u16,
    fen_len: usize,
    ply: *const u16,
    ply_len: usize,
    fen_result: *mut *mut u8,
    fen_result_len: *mut usize,
) -> ChaqueauResult {
    let result = unsafe { game_state_from_utf16_pointer(fen, fen_len) };

    let Ok(mut state) = result else {
        return ChaqueauResult::INVALID_FEN;
    };

    let result = unsafe { ply_from_utf16_pointer(&state, ply, ply_len) };

    let Ok(ply) = result else {
        return ChaqueauResult::INVALID_PLY;
    };

    state.apply_ply(ply);

    unsafe {
        string_to_utf8_pointer(state.to_string(), fen_result, fen_result_len);
    }

    ChaqueauResult::OK
}

#[unsafe(no_mangle)]
pub extern "C" fn chaqueau_possible_moves(
    fen: *const u16,
    fen_len: usize,
    n_moves_out: *mut usize,
    result_out: *mut *mut u8,
    result_len: *mut usize,
) -> ChaqueauResult {
    let result = unsafe { game_state_from_utf16_pointer(fen, fen_len) };

    let Ok(state) = result else {
        return ChaqueauResult::INVALID_FEN;
    };

    let mut result = String::default();

    let mut n_moves = 0;

    for ply in Plys::new(&state) {
        if !result.is_empty() {
            result.push(' ');
        }
        write!(result, "{}", StatePly::new(&state, ply)).unwrap();

        n_moves += 1;
    }

    unsafe {
        string_to_utf8_pointer(result, result_out, result_len);
        *n_moves_out = n_moves;
    }

    ChaqueauResult::OK
}

#[unsafe(no_mangle)]
pub extern "C" fn chaqueau_game_state(
    fen: *const u16,
    fen_len: usize,
    result_out: *mut *mut u8,
    result_len: *mut usize,
) -> ChaqueauResult {
    let result = unsafe { game_state_from_utf16_pointer(fen, fen_len) };

    let Ok(state) = result else {
        return ChaqueauResult::INVALID_FEN;
    };

    let result = if Plys::new(&state).next().is_none() {
        if state.is_player_in_check(state.next_player) {
            "checkmate"
        } else {
            "stalemate"
        }
    } else {
        ""
    };

    unsafe {
        string_to_utf8_pointer(result.to_string(), result_out, result_len);
    }

    ChaqueauResult::OK
}

#[unsafe(no_mangle)]
pub extern "C" fn chaqueau_display_board(
    fen: *const u16,
    fen_len: usize,
    pov: *const u16,
    pov_len: usize,
    mut result_out: *mut u16,
) -> ChaqueauResult {
    let result = unsafe { game_state_from_utf16_pointer(fen, fen_len) };

    let Ok(state) = result else {
        return ChaqueauResult::INVALID_FEN;
    };

    let pov = unsafe { std::slice::from_raw_parts(pov, pov_len) };

    let pov = if pov == [b'b' as u16] {
        Player::Black
    } else {
        Player::White
    };

    unsafe {
        for ch in state.display_board(pov) {
            *result_out = ch as u16;
            result_out = result_out.add(1);
        }
    }

    ChaqueauResult::OK
}

#[unsafe(no_mangle)]
pub extern "C" fn chaqueau_normalize_ply(
    fen: *const u16,
    fen_len: usize,
    ply: *const u16,
    ply_len: usize,
    ply_result: *mut *mut u8,
    ply_result_len: *mut usize,
) -> ChaqueauResult {
    let result = unsafe { game_state_from_utf16_pointer(fen, fen_len) };

    let Ok(state) = result else {
        return ChaqueauResult::INVALID_FEN;
    };

    let result = unsafe { ply_from_utf16_pointer(&state, ply, ply_len) };

    let Ok(ply) = result else {
        return ChaqueauResult::INVALID_PLY;
    };

    let normalized_ply = StatePly::new(&state, ply).to_string();

    unsafe {
        string_to_utf8_pointer(normalized_ply, ply_result, ply_result_len);
    }

    ChaqueauResult::OK
}

#[unsafe(no_mangle)]
pub extern "C" fn chaqueau_symbol_ply(
    fen: *const u16,
    fen_len: usize,
    ply: *const u16,
    ply_len: usize,
    ply_result: *mut *mut u8,
    ply_result_len: *mut usize,
) -> ChaqueauResult {
    let result = unsafe { game_state_from_utf16_pointer(fen, fen_len) };

    let Ok(state) = result else {
        return ChaqueauResult::INVALID_FEN;
    };

    let result = unsafe { ply_from_utf16_pointer(&state, ply, ply_len) };

    let Ok(ply) = result else {
        return ChaqueauResult::INVALID_PLY;
    };

    let normalized_ply = SymbolPly::new(&state, ply).to_string();

    unsafe {
        string_to_utf8_pointer(normalized_ply, ply_result, ply_result_len);
    }

    ChaqueauResult::OK
}

#[unsafe(no_mangle)]
pub extern "C" fn chaqueau_in_check(
    fen: *const u16,
    fen_len: usize,
    result_out: *mut bool,
) -> ChaqueauResult {
    let result = unsafe { game_state_from_utf16_pointer(fen, fen_len) };

    let Ok(state) = result else {
        return ChaqueauResult::INVALID_FEN;
    };

    let result = state.is_player_in_check(state.next_player);

    unsafe {
        *result_out = result;
    }

    ChaqueauResult::OK
}

#[unsafe(no_mangle)]
pub extern "C" fn chaqueau_next_player(
    fen: *const u16,
    fen_len: usize,
    result_out: *mut u8,
) -> ChaqueauResult {
    let result = unsafe { game_state_from_utf16_pointer(fen, fen_len) };

    let Ok(state) = result else {
        return ChaqueauResult::INVALID_FEN;
    };

    unsafe {
        *result_out = match state.next_player {
            Player::White => 0,
            Player::Black => 1,
        };
    }

    ChaqueauResult::OK
}

#[unsafe(no_mangle)]
pub extern "C" fn chaqueau_move_num(
    fen: *const u16,
    fen_len: usize,
    result_out: *mut u16,
) -> ChaqueauResult {
    let result = unsafe { game_state_from_utf16_pointer(fen, fen_len) };

    let Ok(state) = result else {
        return ChaqueauResult::INVALID_FEN;
    };

    unsafe {
        *result_out = state.full_moves;
    }

    ChaqueauResult::OK
}

#[unsafe(no_mangle)]
pub extern "C" fn chaqueau_half_moves(
    fen: *const u16,
    fen_len: usize,
    result_out: *mut u16,
) -> ChaqueauResult {
    let result = unsafe { game_state_from_utf16_pointer(fen, fen_len) };

    let Ok(state) = result else {
        return ChaqueauResult::INVALID_FEN;
    };

    unsafe {
        *result_out = state.half_moves;
    }

    ChaqueauResult::OK
}

#[unsafe(no_mangle)]
pub extern "C" fn chaqueau_piece_score(
    fen: *const u16,
    fen_len: usize,
    player: *const u16,
    player_len: usize,
    result_out: *mut u16,
) -> ChaqueauResult {
    let result = unsafe { game_state_from_utf16_pointer(fen, fen_len) };

    let Ok(state) = result else {
        return ChaqueauResult::INVALID_FEN;
    };

    let player = unsafe { std::slice::from_raw_parts(player, player_len) };

    let player = if player == [b'b' as u16] {
        Player::Black
    } else {
        Player::White
    };

    unsafe {
        *result_out = state.evaluation(player);
    }

    ChaqueauResult::OK
}

#[cfg(test)]
mod test {
    use super::*;

    fn positions_to_string<I: IntoIterator<Item = Position>>(iter: I) -> String {
        let mut result = String::default();

        for position in iter {
            if !result.is_empty() {
                result.push(' ');
            }
            write!(result, "{}", position).unwrap();
        }

        result
    }

    #[test]
    fn test_diagonals() {
        let state = GameState::from_fen(
            "11111111/\
             1p111111/\
             11111111/\
             11111111/\
             1111K111/\
             11111111/\
             11111111/\
             11111111 \
             w - - 0 0",
        )
        .unwrap();

        assert_eq!(
            positions_to_string(DiagonalPositions::new(
                &state,
                "e4".parse::<Position>().unwrap()
            )),
            "d5 c6 b7 f5 g6 h7 f3 g2 h1 d3 c2 b1"
        );
    }

    #[test]
    fn test_rank_file_positions() {
        let state = GameState::from_fen(
            "11111111/\
             1111p111/\
             11111111/\
             11111111/\
             1111K111/\
             11111111/\
             11111111/\
             11111111 \
             w - - 0 0",
        )
        .unwrap();

        assert_eq!(
            positions_to_string(RankFilePositions::new(
                &state,
                "e4".parse::<Position>().unwrap()
            )),
            "e5 e6 e7 f4 g4 h4 e3 e2 e1 d4 c4 b4 a4"
        );
    }

    #[test]
    fn test_knight_positions() {
        assert_eq!(
            positions_to_string(KnightPositions::new("e4".parse::<Position>().unwrap())),
            "d6 f6 g5 g3 d2 f2 c5 c3"
        );
        assert_eq!(
            positions_to_string(KnightPositions::new("a8".parse::<Position>().unwrap())),
            "c7 b6"
        );
        assert_eq!(
            positions_to_string(KnightPositions::new("h1".parse::<Position>().unwrap())),
            "g3 f2"
        );
    }

    #[test]
    fn test_king_positions() {
        assert_eq!(
            positions_to_string(KingPositions::new("e4".parse::<Position>().unwrap())),
            "d5 e5 f5 d4 f4 d3 e3 f3"
        );
        assert_eq!(
            positions_to_string(KingPositions::new("a8".parse::<Position>().unwrap())),
            "b8 a7 b7"
        );
        assert_eq!(
            positions_to_string(KingPositions::new("h1".parse::<Position>().unwrap())),
            "g2 h2 g1"
        );
    }

    #[test]
    fn test_diagonal_check() {
        let check_for_white = GameState::from_fen(
            "11111111/\
             1q111111/\
             11111111/\
             11111111/\
             1111K111/\
             11111111/\
             11111111/\
             11111111 \
             w - - 0 0",
        )
        .unwrap();

        assert!(
            check_for_white.is_position_in_check("e4".parse::<Position>().unwrap(), Player::White,)
        );
        assert!(
            !check_for_white
                .is_position_in_check("e4".parse::<Position>().unwrap(), Player::Black,)
        );

        let wrong_piece = GameState::from_fen(
            "11111111/\
             1n111111/\
             11111111/\
             11111111/\
             1111K111/\
             11111111/\
             11111111/\
             11111111 \
             w - - 0 0",
        )
        .unwrap();

        assert!(
            !wrong_piece.is_position_in_check("e4".parse::<Position>().unwrap(), Player::White,)
        );

        let bishop_check = GameState::from_fen(
            "11111111/\
             11111111/\
             11111111/\
             11111111/\
             1111K111/\
             11111111/\
             11111111/\
             1111111b \
             w - - 0 0",
        )
        .unwrap();

        assert!(
            bishop_check.is_position_in_check("e4".parse::<Position>().unwrap(), Player::White,)
        );
    }

    #[test]
    fn test_rank_file_check() {
        let check_for_white = GameState::from_fen(
            "11111111/\
             1111q111/\
             11111111/\
             11111111/\
             1111K111/\
             11111111/\
             11111111/\
             11111111 \
             w - - 0 0",
        )
        .unwrap();

        assert!(
            check_for_white.is_position_in_check("e4".parse::<Position>().unwrap(), Player::White,)
        );
        assert!(
            !check_for_white
                .is_position_in_check("e4".parse::<Position>().unwrap(), Player::Black,)
        );

        let wrong_piece = GameState::from_fen(
            "11111111/\
             1111n111/\
             11111111/\
             11111111/\
             1111K111/\
             11111111/\
             11111111/\
             11111111 \
             w - - 0 0",
        )
        .unwrap();

        assert!(
            !wrong_piece.is_position_in_check("e4".parse::<Position>().unwrap(), Player::White,)
        );

        let rook_check = GameState::from_fen(
            "11111111/\
             11111111/\
             11111111/\
             11111111/\
             1111K111/\
             11111111/\
             11111111/\
             1111r111 \
             w - - 0 0",
        )
        .unwrap();

        assert!(rook_check.is_position_in_check("e4".parse::<Position>().unwrap(), Player::White,));
    }

    #[test]
    fn test_knight_check() {
        let check_for_white = GameState::from_fen(
            "11111111/\
             11111111/\
             11111111/\
             11n11111/\
             1111K111/\
             11111111/\
             11111111/\
             11111111 \
             w - - 0 0",
        )
        .unwrap();

        assert!(
            check_for_white.is_position_in_check("e4".parse::<Position>().unwrap(), Player::White,)
        );
        assert!(
            !check_for_white
                .is_position_in_check("e4".parse::<Position>().unwrap(), Player::Black,)
        );

        let wrong_piece = GameState::from_fen(
            "11111111/\
             11111111/\
             11111111/\
             11q11111/\
             1111K111/\
             11111111/\
             11111111/\
             11111111 \
             w - - 0 0",
        )
        .unwrap();

        assert!(
            !wrong_piece.is_position_in_check("e4".parse::<Position>().unwrap(), Player::White,)
        );
    }

    #[test]
    fn test_pawn_check() {
        let check_for_white = GameState::from_fen(
            "11111111/\
             11111111/\
             11111111/\
             111p1111/\
             1111K111/\
             11111111/\
             11111111/\
             11111111 \
             w - - 0 0",
        )
        .unwrap();

        assert!(
            check_for_white.is_position_in_check("e4".parse::<Position>().unwrap(), Player::White,)
        );
        assert!(
            !check_for_white
                .is_position_in_check("e4".parse::<Position>().unwrap(), Player::Black,)
        );

        let right_check = GameState::from_fen(
            "11111111/\
             11111111/\
             11111111/\
             11111p11/\
             1111K111/\
             11111111/\
             11111111/\
             11111111 \
             w - - 0 0",
        )
        .unwrap();

        assert!(
            right_check.is_position_in_check("e4".parse::<Position>().unwrap(), Player::White,)
        );

        let wrong_rank = GameState::from_fen(
            "11111111/\
             11111111/\
             11111p11/\
             11111111/\
             1111K111/\
             11111111/\
             11111111/\
             11111111 \
             w - - 0 0",
        )
        .unwrap();
        assert!(
            !wrong_rank.is_position_in_check("e4".parse::<Position>().unwrap(), Player::White,)
        );

        let clipped_left = GameState::from_fen(
            "11111111/\
             11111111/\
             11111111/\
             1p111111/\
             K1111111/\
             11111111/\
             11111111/\
             11111111 \
             w - - 0 0",
        )
        .unwrap();
        assert!(
            clipped_left.is_position_in_check("a4".parse::<Position>().unwrap(), Player::White,)
        );

        let clipped_top = GameState::from_fen(
            "1111K111/\
             111p1p11/\
             11111111/\
             11111111/\
             11111111/\
             11111111/\
             11111111/\
             11111111 \
             w - - 0 0",
        )
        .unwrap();
        assert!(
            !clipped_top.is_position_in_check("e8".parse::<Position>().unwrap(), Player::White,)
        );

        let check_for_black = GameState::from_fen(
            "11111111/\
             11111111/\
             11111111/\
             11111111/\
             1111k111/\
             111P1111/\
             11111111/\
             11111111 \
             w - - 0 0",
        )
        .unwrap();

        assert!(
            !check_for_black
                .is_position_in_check("e4".parse::<Position>().unwrap(), Player::White,)
        );
        assert!(
            check_for_black.is_position_in_check("e4".parse::<Position>().unwrap(), Player::Black,)
        );

        let right_check = GameState::from_fen(
            "11111111/\
             11111111/\
             11111111/\
             11111111/\
             1111k111/\
             11111P11/\
             11111111/\
             11111111 \
             w - - 0 0",
        )
        .unwrap();

        assert!(
            right_check.is_position_in_check("e4".parse::<Position>().unwrap(), Player::Black,)
        );

        let clipped_bottom = GameState::from_fen(
            "1111K111/\
             11111111/\
             11111111/\
             11111111/\
             11111111/\
             11111111/\
             111P1P11/\
             1111k111 \
             w - - 0 0",
        )
        .unwrap();
        assert!(
            !clipped_bottom.is_position_in_check("e1".parse::<Position>().unwrap(), Player::Black,)
        );
    }

    #[test]
    fn test_king_check() {
        let check = GameState::from_fen(
            "11111111/\
             11111111/\
             11111111/\
             111k1111/\
             1111K111/\
             11111111/\
             11111111/\
             11111111 \
             w - - 0 0",
        )
        .unwrap();

        assert!(check.is_position_in_check("e4".parse::<Position>().unwrap(), Player::White));
        assert!(!check.is_position_in_check("e4".parse::<Position>().unwrap(), Player::Black));
        assert!(check.is_position_in_check("d5".parse::<Position>().unwrap(), Player::Black));
        assert!(!check.is_position_in_check("d5".parse::<Position>().unwrap(), Player::White));
    }

    #[test]
    fn test_player_in_check() {
        assert!(
            GameState::from_fen(
                "11111111/\
                 11K11111/\
                 11111111/\
                 1111q111/\
                 11111111/\
                 11Q111k1/\
                 11111111/\
                 11111111 \
                 b - - 0 0"
            )
            .unwrap()
            .is_player_in_check(Player::White)
        );

        assert!(
            !GameState::from_fen(
                "11111111/\
                 11K11111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11Q111k1/\
                 11111111/\
                 11111111 \
                 b - - 0 0"
            )
            .unwrap()
            .is_player_in_check(Player::White)
        );
    }

    #[test]
    fn test_can_castle_king_side() {
        // Normal castle
        assert!(
            GameState::from_fen(
                "11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 1111K11R \
                 w KQ - 0 0"
            )
            .unwrap()
            .can_castle_king_side(Player::White)
        );

        // Castling disallowed from state
        assert!(
            !GameState::from_fen(
                "11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 1111K11R \
                 w Q - 0 0"
            )
            .unwrap()
            .can_castle_king_side(Player::White)
        );

        // Piece blocking
        assert!(
            !GameState::from_fen(
                "11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 1111KP1R \
                 w KQ - 0 0"
            )
            .unwrap()
            .can_castle_king_side(Player::White)
        );
        assert!(
            !GameState::from_fen(
                "11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 1111K1PR \
                 w KQ - 0 0"
            )
            .unwrap()
            .can_castle_king_side(Player::White)
        );

        // In check
        assert!(
            !GameState::from_fen(
                "11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 1111r111/\
                 1111K11R \
                 w KQ - 0 0"
            )
            .unwrap()
            .can_castle_king_side(Player::White)
        );

        // Spaces in-between are attacked
        assert!(
            !GameState::from_fen(
                "11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111r11/\
                 1111K11R \
                 w KQ - 0 0"
            )
            .unwrap()
            .can_castle_king_side(Player::White)
        );
        assert!(
            !GameState::from_fen(
                "11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 111111r1/\
                 1111K11R \
                 w KQ - 0 0"
            )
            .unwrap()
            .can_castle_king_side(Player::White)
        );

        // It doesn’t matter if the rook is attacked
        assert!(
            GameState::from_fen(
                "11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 1111111r/\
                 1111K11R \
                 w KQ - 0 0"
            )
            .unwrap()
            .can_castle_king_side(Player::White)
        );

        // Black castle
        assert!(
            GameState::from_fen(
                "1111k11r/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111 \
                 w k - 0 0"
            )
            .unwrap()
            .can_castle_king_side(Player::Black)
        );

        // Black can’t castle from state
        assert!(
            !GameState::from_fen(
                "1111k11r/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111 \
                 w - - 0 0"
            )
            .unwrap()
            .can_castle_king_side(Player::Black)
        );

        // Black king in check
        assert!(
            !GameState::from_fen(
                "1111k11r/\
                 11N11111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111 \
                 w k - 0 0"
            )
            .unwrap()
            .can_castle_king_side(Player::Black)
        );
    }

    #[test]
    fn test_can_castle_queen_side() {
        // Normal castle
        assert!(
            GameState::from_fen(
                "11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 R111K111 \
                 w KQ - 0 0"
            )
            .unwrap()
            .can_castle_queen_side(Player::White)
        );

        // Castling disallowed from state
        assert!(
            !GameState::from_fen(
                "11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 R111K111 \
                 w K - 0 0"
            )
            .unwrap()
            .can_castle_queen_side(Player::White)
        );

        // Piece blocking
        assert!(
            !GameState::from_fen(
                "11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 RP11K111 \
                 w KQ - 0 0"
            )
            .unwrap()
            .can_castle_queen_side(Player::White)
        );
        assert!(
            !GameState::from_fen(
                "11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 R1P1K111 \
                 w KQ - 0 0"
            )
            .unwrap()
            .can_castle_queen_side(Player::White)
        );
        assert!(
            !GameState::from_fen(
                "11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 R11PK111 \
                 w KQ - 0 0"
            )
            .unwrap()
            .can_castle_queen_side(Player::White)
        );

        // In check
        assert!(
            !GameState::from_fen(
                "11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 1111r111/\
                 R111K111 \
                 w KQ - 0 0"
            )
            .unwrap()
            .can_castle_queen_side(Player::White)
        );

        // Spaces in-between are attacked
        assert!(
            !GameState::from_fen(
                "11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 111r1111/\
                 R111K111 \
                 w KQ - 0 0"
            )
            .unwrap()
            .can_castle_queen_side(Player::White)
        );
        assert!(
            !GameState::from_fen(
                "11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11r11111/\
                 R111K111 \
                 w KQ - 0 0"
            )
            .unwrap()
            .can_castle_queen_side(Player::White)
        );
        assert!(
            !GameState::from_fen(
                "11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 1r111111/\
                 R111K111 \
                 w KQ - 0 0"
            )
            .unwrap()
            .can_castle_queen_side(Player::White)
        );

        // It doesn’t matter if the rook is attacked
        assert!(
            GameState::from_fen(
                "11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 r1111111/\
                 R111K111 \
                 w KQ - 0 0"
            )
            .unwrap()
            .can_castle_queen_side(Player::White)
        );

        // Black castle
        assert!(
            GameState::from_fen(
                "r111k111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111 \
                 w q - 0 0"
            )
            .unwrap()
            .can_castle_queen_side(Player::Black)
        );

        // Black can’t castle from state
        assert!(
            !GameState::from_fen(
                "r111k111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111 \
                 w - - 0 0"
            )
            .unwrap()
            .can_castle_queen_side(Player::Black)
        );

        // Black king in check
        assert!(
            !GameState::from_fen(
                "r111k111/\
                 11N11111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111/\
                 11111111 \
                 w q - 0 0"
            )
            .unwrap()
            .can_castle_queen_side(Player::Black)
        );
    }

    fn normal_ply(start_pos: &str, end_pos: &str) -> Ply {
        Ply::Normal(
            start_pos.parse::<Position>().unwrap(),
            end_pos.parse::<Position>().unwrap(),
        )
    }

    #[test]
    fn test_write_pawn_ply() {
        let state = GameState::from_fen(
            "11111111/\
             11111111/\
             11111111/\
             111Pp111/\
             11111111/\
             111r1111/\
             11P11111/\
             11111111 \
             w - e5 0 0",
        )
        .unwrap();

        assert_eq!(
            StatePly::new(&state, normal_ply("d5", "d6")).to_string(),
            "d6"
        );
        // En passant
        assert_eq!(
            StatePly::new(&state, normal_ply("d5", "e6")).to_string(),
            "dxe6"
        );
        // Normal capture
        assert_eq!(
            StatePly::new(&state, normal_ply("c2", "d3")).to_string(),
            "cxd3"
        );
    }

    #[test]
    fn test_write_promotion() {
        let state = GameState::from_fen(
            "11111111/\
             11111111/\
             11111111/\
             11111111/\
             11111111/\
             11111111/\
             1111p111/\
             11111R11 \
             b - - 0 0",
        )
        .unwrap();

        assert_eq!(
            StatePly::new(
                &state,
                Ply::Promotion(
                    "e2".parse::<Position>().unwrap(),
                    "e1".parse::<Position>().unwrap(),
                    Piece::Queen
                )
            )
            .to_string(),
            "e1=Q"
        );
        assert_eq!(
            StatePly::new(
                &state,
                Ply::Promotion(
                    "e2".parse::<Position>().unwrap(),
                    "f1".parse::<Position>().unwrap(),
                    Piece::Queen
                )
            )
            .to_string(),
            "exf1=Q"
        );
    }

    #[test]
    fn test_write_rook_ply() {
        let state = GameState::from_fen(
            "11111111/\
             1111R111/\
             11111111/\
             1R1111R1/\
             11111111/\
             1111R111/\
             11111111/\
             11111111 \
             w q - 0 0",
        )
        .unwrap();

        assert_eq!(
            StatePly::new(&state, normal_ply("b5", "b4")).to_string(),
            "Rb4"
        );
        assert_eq!(
            StatePly::new(&state, normal_ply("b5", "e5")).to_string(),
            "Rbe5"
        );
        assert_eq!(
            StatePly::new(&state, normal_ply("e7", "e5")).to_string(),
            "R7e5"
        );

        // We need to add the disambiguation when there are multiple
        // pieces even if there is no collision
        let state =
            GameState::from_fen("3r4/2p2k1p/3n4/r1PP4/6Pp/2pP3R/b3K3/4RBN1 b - - 0 41").unwrap();
        assert_eq!(
            StatePly::new(&state, normal_ply("d8", "a8")).to_string(),
            "Rda8"
        );
    }

    #[test]
    fn test_write_queen_ply() {
        let state = GameState::from_fen(
            "11111111/\
             11Q1Q111/\
             11111111/\
             11Q11111/\
             11111111/\
             11111111/\
             11111111/\
             11111111 \
             w q - 0 0",
        )
        .unwrap();

        assert_eq!(
            StatePly::new(&state, normal_ply("e7", "f7")).to_string(),
            "Qf7"
        );
        assert_eq!(
            StatePly::new(&state, normal_ply("e7", "e5")).to_string(),
            "Qee5"
        );
        assert_eq!(
            StatePly::new(&state, normal_ply("c5", "e5")).to_string(),
            "Q5e5"
        );
        assert_eq!(
            StatePly::new(&state, normal_ply("c7", "e5")).to_string(),
            "Qc7e5"
        );
    }

    #[test]
    fn test_write_bishop_ply() {
        let state = GameState::from_fen(
            "11111111/\
             11b111b1/\
             11111111/\
             11111111/\
             11111111/\
             11B11111/\
             11111111/\
             11111111 \
             b - - 0 0",
        )
        .unwrap();

        assert_eq!(
            StatePly::new(&state, normal_ply("c7", "b8")).to_string(),
            "Bb8"
        );
        assert_eq!(
            StatePly::new(&state, normal_ply("c7", "e5")).to_string(),
            "Bce5"
        );
    }

    #[test]
    fn test_write_king_ply() {
        let state = GameState::from_fen(
            "11111111/\
             1111Kp11/\
             11111111/\
             11111111/\
             11111111/\
             11111111/\
             11111111/\
             11111111 \
             w q - 0 0",
        )
        .unwrap();

        assert_eq!(
            StatePly::new(&state, normal_ply("e7", "e6")).to_string(),
            "Ke6"
        );
        assert_eq!(
            StatePly::new(&state, normal_ply("e7", "f7")).to_string(),
            "Kxf7"
        );
    }

    #[test]
    fn test_disambiguate_check() {
        let state = GameState::from_fen(
            "11111111/\
             111111K1/\
             11R1p1R1/\
             111111r1/\
             11111111/\
             11111111/\
             11111111/\
             11111111 \
             w - - 0 0",
        )
        .unwrap();

        // The move doesn’t need a disambiguation if one of them would
        // put the player in check
        assert_eq!(
            StatePly::new(&state, normal_ply("c6", "e6")).to_string(),
            "Rxe6"
        );
    }

    #[test]
    fn test_write_check() {
        let state = GameState::from_fen(
            "11111111/\
             1111k111/\
             11111111/\
             11111P11/\
             11111111/\
             11111111/\
             11111111/\
             11111111 \
             w - - 0 0",
        )
        .unwrap();

        assert_eq!(
            StatePly::new(&state, normal_ply("f5", "f6")).to_string(),
            "f6+"
        );

        let state = GameState::from_fen(
            "k1111111/\
             11111111/\
             1Q1N1111/\
             11111111/\
             11111111/\
             11111111/\
             11111111/\
             11111111 \
             w - - 0 0",
        )
        .unwrap();

        assert_eq!(
            StatePly::new(&state, normal_ply("b6", "b7")).to_string(),
            "Qb7#"
        );
    }

    #[test]
    fn test_fen_roundtrip() {
        let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
        assert_eq!(fen, GameState::from_fen(fen).unwrap().to_string());

        let fen = "rnbqkbnr/pp1ppppp/8/2p5/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq - 1 2";
        assert_eq!(fen, GameState::from_fen(fen).unwrap().to_string());

        let fen = "rnbqk2r/pppp1ppp/5n2/2b1p3/2B1P3/5N2/PPPP1PPP/RNBQ1RK1 b kq - 0 1";
        assert_eq!(fen, GameState::from_fen(fen).unwrap().to_string());

        let fen = "rnbqk1r1/pppp1ppp/5n2/2b1p3/2B1P3/5N2/PPPP1PPP/RNBQ1RK1 w q - 0 1";
        assert_eq!(fen, GameState::from_fen(fen).unwrap().to_string());

        let fen = "rnbqk1r1/pppp1ppp/5n2/2b1p3/1PB1P3/5N2/P1PP1PPP/RNBQ1RK1 b q b3 0 1";
        assert_eq!(fen, GameState::from_fen(fen).unwrap().to_string());

        let fen = "rnbqk1r1/p1pp1ppp/5n2/1pb1p3/1PB1P3/5N2/P1PP1PPP/RNBQ1RK1 w q b6 0 1";
        assert_eq!(fen, GameState::from_fen(fen).unwrap().to_string());

        let fen = "rnbq1kr1/p1pp1ppp/5n2/1pb1N3/1PB1P3/8/P1PP1PPP/RNBQ1RK1 w - - 0 1";
        assert_eq!(fen, GameState::from_fen(fen).unwrap().to_string());
    }

    #[test]
    fn test_move_disables_castling() {
        let mut state = GameState::default();

        // Move the pawns out of the way
        state.apply_ply(normal_ply("e2", "e4"));
        assert_eq!(
            state.to_string(),
            "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1"
        );
        state.apply_ply(normal_ply("e7", "e5"));
        assert_eq!(
            state.to_string(),
            "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6 0 2"
        );

        // Moving the king disables castling
        state.apply_ply(normal_ply("e1", "e2"));
        assert_eq!(
            state.to_string(),
            "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPPKPPP/RNBQ1BNR b kq - 1 2"
        );
        state.apply_ply(normal_ply("e8", "e7"));
        assert_eq!(
            state.to_string(),
            "rnbq1bnr/ppppkppp/8/4p3/4P3/8/PPPPKPPP/RNBQ1BNR w - - 2 3"
        );

        state = GameState::default();

        // Move king-side the knights out of the way
        state.apply_ply(normal_ply("g1", "f3"));
        assert_eq!(
            state.to_string(),
            "rnbqkbnr/pppppppp/8/8/8/5N2/PPPPPPPP/RNBQKB1R b KQkq - 1 1"
        );
        state.apply_ply(normal_ply("g8", "f6"));
        assert_eq!(
            state.to_string(),
            "rnbqkb1r/pppppppp/5n2/8/8/5N2/PPPPPPPP/RNBQKB1R w KQkq - 2 2"
        );

        // Move the king-side rooks
        state.apply_ply(normal_ply("h1", "g1"));
        assert_eq!(
            state.to_string(),
            "rnbqkb1r/pppppppp/5n2/8/8/5N2/PPPPPPPP/RNBQKBR1 b Qkq - 3 2"
        );
        state.apply_ply(normal_ply("h8", "g8"));
        assert_eq!(
            state.to_string(),
            "rnbqkbr1/pppppppp/5n2/8/8/5N2/PPPPPPPP/RNBQKBR1 w Qq - 4 3"
        );

        // Move the queen-side knights out of the way
        state.apply_ply(normal_ply("b1", "c3"));
        assert_eq!(
            state.to_string(),
            "rnbqkbr1/pppppppp/5n2/8/8/2N2N2/PPPPPPPP/R1BQKBR1 b Qq - 5 3"
        );
        state.apply_ply(normal_ply("b8", "c6"));
        assert_eq!(
            state.to_string(),
            "r1bqkbr1/pppppppp/2n2n2/8/8/2N2N2/PPPPPPPP/R1BQKBR1 w Qq - 6 4"
        );

        // Move the queen-side rooks
        state.apply_ply(normal_ply("a1", "b1"));
        assert_eq!(
            state.to_string(),
            "r1bqkbr1/pppppppp/2n2n2/8/8/2N2N2/PPPPPPPP/1RBQKBR1 b q - 7 4"
        );
        state.apply_ply(normal_ply("a8", "b8"));
        assert_eq!(
            state.to_string(),
            "1rbqkbr1/pppppppp/2n2n2/8/8/2N2N2/PPPPPPPP/1RBQKBR1 w - - 8 5"
        );
    }

    #[test]
    fn test_kingside_castle() {
        let mut state =
            GameState::from_fen("rnbqk2r/ppppbppp/5n2/4p3/4P3/5N2/PPPPBPPP/RNBQK2R w KQkq - 2 3")
                .unwrap();

        state.apply_ply(Ply::KingSideCastle);
        assert_eq!(
            state.to_string(),
            "rnbqk2r/ppppbppp/5n2/4p3/4P3/5N2/PPPPBPPP/RNBQ1RK1 b kq - 3 3"
        );
        state.apply_ply(Ply::KingSideCastle);
        assert_eq!(
            state.to_string(),
            "rnbq1rk1/ppppbppp/5n2/4p3/4P3/5N2/PPPPBPPP/RNBQ1RK1 w - - 4 4"
        );
    }

    #[test]
    fn test_queenside_castle() {
        let mut state =
            GameState::from_fen("r3kbnr/ppp1pppp/2nqb3/3p4/3P4/2NQB3/PPP1PPPP/R3KBNR w KQkq - 6 5")
                .unwrap();

        state.apply_ply(Ply::QueenSideCastle);
        assert_eq!(
            state.to_string(),
            "r3kbnr/ppp1pppp/2nqb3/3p4/3P4/2NQB3/PPP1PPPP/2KR1BNR b kq - 7 5"
        );
        state.apply_ply(Ply::QueenSideCastle);
        assert_eq!(
            state.to_string(),
            "2kr1bnr/ppp1pppp/2nqb3/3p4/3P4/2NQB3/PPP1PPPP/2KR1BNR w - - 8 6"
        );
    }

    #[test]
    fn test_take_reset_half_moves_counter() {
        let mut state =
            GameState::from_fen("r1bqkb1r/pppppppp/2n2n2/8/3N4/8/PPPPPPPP/RNBQKB1R w KQkq - 4 3")
                .unwrap();

        state.apply_ply(normal_ply("d4", "c6"));
        assert_eq!(
            state.to_string(),
            "r1bqkb1r/pppppppp/2N2n2/8/8/8/PPPPPPPP/RNBQKB1R b KQkq - 0 3"
        );
    }

    #[test]
    fn test_pawn_ply() {
        let mut state = GameState::from_fen(
            "k1111111/\
             111p1111/\
             11111111/\
             1111P111/\
             11111111/\
             11111111/\
             11111111/\
             1111111K \
             b - - 20 21",
        )
        .unwrap();

        // Set up an en-passant capture
        state.apply_ply(normal_ply("d7", "d5"));
        assert_eq!(state.to_string(), "k7/8/8/3pP3/8/8/8/7K w - d6 0 22");

        // Make the en-passant capture
        state.apply_ply(normal_ply("e5", "d6"));
        assert_eq!(state.to_string(), "k7/8/3P4/8/8/8/8/7K b - - 0 22");

        // Dummy moves to get nearer the end of the board
        state.apply_ply(normal_ply("a8", "b8"));
        assert_eq!(state.to_string(), "1k6/8/3P4/8/8/8/8/7K w - - 1 23");
        state.apply_ply(normal_ply("d6", "d7"));
        assert_eq!(state.to_string(), "1k6/3P4/8/8/8/8/8/7K b - - 0 23");
        state.apply_ply(normal_ply("b8", "a8"));
        assert_eq!(state.to_string(), "k7/3P4/8/8/8/8/8/7K w - - 1 24");

        // Promote the pawn to a knight
        state.apply_ply(Ply::Promotion(
            "d7".parse::<Position>().unwrap(),
            "d8".parse::<Position>().unwrap(),
            Piece::Knight,
        ));
        assert_eq!(state.to_string(), "k2N4/8/8/8/8/8/8/7K b - - 0 24");
    }

    #[test]
    fn test_fen_error() {
        assert_eq!(
            GameState::from_fen("z2N4/8/8/8/8/8/8/7K b - - 0 24")
                .unwrap_err()
                .to_string(),
            "unknown character: z"
        );
        assert_eq!(
            GameState::from_fen("+2N4/8/8/8/8/8/8/7K b - - 0 24")
                .unwrap_err()
                .to_string(),
            "unknown character: +"
        );
        assert_eq!(
            GameState::from_fen("k2N3/8/8/8/8/8/8/7K b - - 0 24")
                .unwrap_err()
                .to_string(),
            "rank 8 is too short"
        );
        assert_eq!(
            GameState::from_fen("k2N5/8/8/8/8/8/8/7K b - - 0 24")
                .unwrap_err()
                .to_string(),
            "invalid position"
        );
        assert_eq!(
            GameState::from_fen("k2N4/8/8/8/8/8/8/7K/8 b - - 0 24")
                .unwrap_err()
                .to_string(),
            "invalid position"
        );
        assert_eq!(
            GameState::from_fen("k2N4/8/8/8/8/8/8 b - - 0 24")
                .unwrap_err()
                .to_string(),
            "missing rank 1"
        );
        assert_eq!(
            GameState::from_fen("k2N4/8/8/8/8/8/8/8 b - u 0 24")
                .unwrap_err()
                .to_string(),
            "invalid en-passant position"
        );
        assert_eq!(
            GameState::from_fen("k2N4/8/8/8/8/8/8/8 u - - 0 24")
                .unwrap_err()
                .to_string(),
            "invalid next player"
        );
        assert_eq!(
            GameState::from_fen("k2N4/8/8/8/8/8/8/8 b KK3 - 0 24")
                .unwrap_err()
                .to_string(),
            "invalid castling state"
        );
        assert_eq!(
            GameState::from_fen("k2N4/8/8/8/8/8/8/8 b - - three 24")
                .unwrap_err()
                .to_string(),
            "invalid number of half moves"
        );
        assert_eq!(
            GameState::from_fen("k2N4/8/8/8/8/8/8/8 b - - 0 four")
                .unwrap_err()
                .to_string(),
            "invalid number of full moves"
        );
        assert_eq!(
            GameState::from_fen("k2N4/8/8/8/8/8/8/8 b - - 0 0 nice")
                .unwrap_err()
                .to_string(),
            "extra data is provided"
        );
    }

    fn plys_to_string<I: IntoIterator<Item = Ply>>(state: &GameState, iter: I) -> String {
        let mut result = String::default();

        for ply in iter {
            if !result.is_empty() {
                result.push(' ');
            }
            write!(result, "{}", StatePly::new(state, ply)).unwrap();
        }

        result
    }

    #[test]
    fn test_queen_plys() {
        let state = GameState::from_fen(
            "k1111111/\
             11p1p1p1/\
             11P11111/\
             11P1Q1p1/\
             11111111/\
             11p1p1p1/\
             11111111/\
             11111111 \
             w - - 20 21",
        )
        .unwrap();

        assert_eq!(
            plys_to_string(&state, Plys::new(&state)),
            "Qd6 Qxc7 Qf6 Qxg7 Qf4 Qxg3 Qd4 Qxc3 Qe6 Qxe7 Qf5 Qxg5 Qe4 Qxe3 Qd5"
        );
    }

    #[test]
    fn test_cant_move_into_check() {
        let state = GameState::from_fen(
            "111111r1/\
             11111111/\
             111b1111/\
             1111Q111/\
             11111K11/\
             r11111n1/\
             11111111/\
             11111111 \
             w - - 20 21",
        )
        .unwrap();

        assert!(!state.is_player_in_check(Player::White));

        // The king can’t move and the queen is pinned so the only
        // move it can do is to take the bishop
        assert_eq!(plys_to_string(&state, Plys::new(&state)), "Qxd6");
    }

    #[test]
    fn test_pawn_plys() {
        let state = GameState::from_fen(
            "111111r1/\
             1p1111p1/\
             P111111P/\
             111Pp111/\
             11111p11/\
             111p1111/\
             1P1P1P11/\
             11111111 \
             w - e6 20 21",
        )
        .unwrap();

        assert_eq!(
            plys_to_string(&state, Plys::new(&state)),
            "a7 axb7 h7 hxg7 d6 dxe6 b3 b4 f3"
        );
    }

    #[test]
    fn test_promotion() {
        let state = GameState::from_fen("p1p5/1P6/8/8/8/8/8/8 w - - 0 0").unwrap();
        assert_eq!(
            plys_to_string(&state, Plys::new(&state)),
            "b8=N b8=B b8=R b8=Q bxa8=N bxa8=B bxa8=R bxa8=Q bxc8=N bxc8=B bxc8=R bxc8=Q",
        );

        // Promotion won’t get you out of check
        let state =
            GameState::from_fen("2r3kr/3P4/3np3/1p5p/2P1KP2/1p3NP1/1P4b1/qB6 w - - 0 56").unwrap();
        assert_eq!(plys_to_string(&state, Plys::new(&state)), "Ke5 Kd4 Kd3 Ke3");
    }

    #[test]
    fn test_castle() {
        let state = GameState::from_fen("8/8/8/8/8/8/8/R3K2R w KQ - 0 0").unwrap();
        assert_eq!(
            plys_to_string(&state, Plys::new(&state)),
            "Ra2 Ra3 Ra4 Ra5 Ra6 Ra7 Ra8 \
             Rb1 Rc1 Rd1 \
             Kd2 Ke2 Kf2 Kd1 Kf1 \
             Rh2 Rh3 Rh4 Rh5 Rh6 Rh7 Rh8 \
             Rg1 Rf1 \
             O-O O-O-O"
        );

        let state = GameState::from_fen("8/8/8/8/8/8/8/R3K2R w - - 0 0").unwrap();
        assert_eq!(
            plys_to_string(&state, Plys::new(&state)),
            "Ra2 Ra3 Ra4 Ra5 Ra6 Ra7 Ra8 \
             Rb1 Rc1 Rd1 \
             Kd2 Ke2 Kf2 Kd1 Kf1 \
             Rh2 Rh3 Rh4 Rh5 Rh6 Rh7 Rh8 \
             Rg1 Rf1"
        );
    }

    fn algebraic_roundtrip(state: &GameState, source: &str, expected: &str) {
        let state_ply = StatePly::new(state, Ply::from_algebraic(&state, source).unwrap());

        let actual = state_ply.to_string();

        if actual != expected {
            eprintln!("algebraic_roundtrip failed for {}", source);
        }

        assert_eq!(actual, expected);
    }

    fn symbolic_algebraic_roundtrip(state: &GameState, source: &str, expected: &str) {
        let symbol_ply = SymbolPly::new(state, Ply::from_algebraic(&state, source).unwrap());

        let actual = symbol_ply.to_string();

        if actual != expected {
            eprintln!("symbolic_algebraic_roundtrip failed for {}", source);
        }

        assert_eq!(actual, expected);
    }

    #[test]
    fn test_normal_algebraic() {
        let state = GameState::default();

        algebraic_roundtrip(&state, "e4", "e4");
        algebraic_roundtrip(&state, "Nc3", "Nc3");
    }

    #[test]
    fn test_algebraic_disambiguation() {
        let state = GameState::from_fen(
            "11111111/\
             11111111/\
             11Q111Q1/\
             11111111/\
             11Q11111/\
             11111111/\
             11111111/\
             11111111 \
             w - - 0 0",
        )
        .unwrap();

        assert_eq!(
            Ply::from_algebraic(&state, "Qe6").unwrap_err().to_string(),
            "ambiguous piece between c6 and g6"
        );
        algebraic_roundtrip(&state, "Qge6", "Qge6");
        algebraic_roundtrip(&state, "Qg6e6", "Qge6");

        assert_eq!(
            Ply::from_algebraic(&state, "Qce6").unwrap_err().to_string(),
            "ambiguous piece between c6 and c4"
        );
        algebraic_roundtrip(&state, "Qc6e6", "Qc6e6");
        algebraic_roundtrip(&state, "Qc4e6", "Q4e6");
        algebraic_roundtrip(&state, "Q4e6", "Q4e6");

        // Don’t need to disambiguate if one of the moves would put
        // the player in check
        let state = GameState::from_fen(
            "11111111/\
             111111r1/\
             11Q111Q1/\
             111111K1/\
             11111111/\
             11111111/\
             11111111/\
             11111111 \
             w - - 0 0",
        )
        .unwrap();
        algebraic_roundtrip(&state, "Qe6", "Qe6");
    }

    #[test]
    fn test_algebraic_promotion() {
        let state = GameState::from_fen(
            "11111111/\
             11P11111/\
             11111111/\
             111111P1/\
             11111111/\
             11111111/\
             11111111/\
             11111111 \
             w - - 0 0",
        )
        .unwrap();

        algebraic_roundtrip(&state, "c8=N", "c8=N");
        algebraic_roundtrip(&state, "c8=B", "c8=B");
        algebraic_roundtrip(&state, "c8=R", "c8=R");
        algebraic_roundtrip(&state, "c8=Q", "c8=Q");
        assert_eq!(
            Ply::from_algebraic(&state, "c8=P").unwrap_err().to_string(),
            "invalid notation"
        );
        assert_eq!(
            Ply::from_algebraic(&state, "c8=K").unwrap_err().to_string(),
            "invalid notation"
        );
        assert_eq!(
            Ply::from_algebraic(&state, "c8").unwrap_err().to_string(),
            "invalid move"
        );

        algebraic_roundtrip(&state, "g6", "g6");
        assert_eq!(
            Ply::from_algebraic(&state, "g6=Q").unwrap_err().to_string(),
            "invalid move"
        );
    }

    #[test]
    fn test_algebraic_pawn_take() {
        let state = GameState::from_fen(
            "11111111/\
             11111111/\
             11111111/\
             111p1p11/\
             11P1P111/\
             11111111/\
             11111111/\
             11111111 \
             w - - 0 0",
        )
        .unwrap();

        // Don’t have to specify the file if it’s not ambiguous
        algebraic_roundtrip(&state, "f5", "exf5");
        algebraic_roundtrip(&state, "exf5", "exf5");

        algebraic_roundtrip(&state, "cxd5", "cxd5");
        assert_eq!(
            Ply::from_algebraic(&state, "xd5").unwrap_err().to_string(),
            "ambiguous piece between c4 and e4"
        );
    }

    #[test]
    fn test_algebraic_too_short() {
        let state = GameState::default();
        assert_eq!(
            Ply::from_algebraic(&state, "d").unwrap_err().to_string(),
            "invalid notation"
        );
        assert_eq!(
            Ply::from_algebraic(&state, "d5=").unwrap_err().to_string(),
            "invalid notation"
        );
        assert_eq!(
            Ply::from_algebraic(&state, "ff").unwrap_err().to_string(),
            "invalid notation"
        );
    }

    #[test]
    fn test_extra_algebraic_data() {
        let state = GameState::default();
        assert_eq!(
            Ply::from_algebraic(&state, "e4 ").unwrap_err().to_string(),
            "invalid notation"
        );
    }

    #[test]
    fn test_algebraic_check() {
        let state = GameState::from_fen(
            "1111111k/\
             11111111/\
             111NN111/\
             11111111/\
             11111111/\
             11111111/\
             11111111/\
             K11111Q1 \
             w - - 0 0",
        )
        .unwrap();

        algebraic_roundtrip(&state, "Nf7+", "Nf7+");
        algebraic_roundtrip(&state, "Nf7", "Nf7+");
        algebraic_roundtrip(&state, "Qg7#", "Qg7#");
    }

    #[test]
    fn test_invalid_algebraic() {
        let state = GameState::from_fen(
            "11111111/\
             11111111/\
             11111111/\
             1111P111/\
             111Q1111/\
             11111111/\
             11111111/\
             11111111 \
             w - - 0 0",
        )
        .unwrap();

        // Can’t take your own pieces
        assert_eq!(
            Ply::from_algebraic(&state, "Qxe5").unwrap_err().to_string(),
            "invalid move"
        );
    }

    #[test]
    fn test_algebraic_castle() {
        let state =
            GameState::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/R3K2R w KQkq - 0 1").unwrap();
        algebraic_roundtrip(&state, "O-O", "O-O");
        algebraic_roundtrip(&state, "O-O-O", "O-O-O");
        assert_eq!(
            Ply::from_algebraic(&state, "O").unwrap_err().to_string(),
            "invalid move"
        );
        assert_eq!(
            Ply::from_algebraic(&state, "O-").unwrap_err().to_string(),
            "invalid move"
        );
        assert_eq!(
            Ply::from_algebraic(&state, "O-O-O-O")
                .unwrap_err()
                .to_string(),
            "invalid move"
        );

        let state = GameState::default();
        assert_eq!(
            Ply::from_algebraic(&state, "O-O").unwrap_err().to_string(),
            "invalid move"
        );
        assert_eq!(
            Ply::from_algebraic(&state, "O-O-O")
                .unwrap_err()
                .to_string(),
            "invalid move"
        );
    }

    #[test]
    fn test_symbol_algebraic() {
        let state = GameState::from_fen("7k/8/8/8/8/8/PNBRQK2/8 w - - 0 0").unwrap();

        algebraic_roundtrip(&state, "♙a3", "a3");
        algebraic_roundtrip(&state, "♘a4", "Na4");
        algebraic_roundtrip(&state, "♗b3", "Bb3");
        algebraic_roundtrip(&state, "♖d4", "Rd4");
        algebraic_roundtrip(&state, "♕e4", "Qe4");
        algebraic_roundtrip(&state, "♔f3", "Kf3");

        let state = GameState::from_fen("8/pnbrqk2/8/8/8/8/8/7K b - - 0 0").unwrap();

        algebraic_roundtrip(&state, "♟a6", "a6");
        algebraic_roundtrip(&state, "♞a5", "Na5");
        algebraic_roundtrip(&state, "♝b6", "Bb6");
        algebraic_roundtrip(&state, "♜d5", "Rd5");
        algebraic_roundtrip(&state, "♛e5", "Qe5");
        algebraic_roundtrip(&state, "♚f6", "Kf6");

        // Text variant selector
        algebraic_roundtrip(&state, "♚\u{fe0e}f6", "Kf6");
        // Emoji variant selector
        algebraic_roundtrip(&state, "♚\u{fe0f}f6", "Kf6");

        symbolic_algebraic_roundtrip(&state, "a6", "a6");
        symbolic_algebraic_roundtrip(&state, "Na5", "♘\u{fe0e}a5");
        symbolic_algebraic_roundtrip(&state, "Bb6", "♗\u{fe0e}b6");
        symbolic_algebraic_roundtrip(&state, "Rd5", "♖\u{fe0e}d5");
        symbolic_algebraic_roundtrip(&state, "Qe5", "♕\u{fe0e}e5");
        symbolic_algebraic_roundtrip(&state, "Kf6", "♔\u{fe0e}f6");
    }

    #[test]
    fn test_display_board() {
        assert_eq!(
            GameState::default()
                .display_board(Player::White)
                .iter()
                .collect::<String>(),
            "8♜♞♝♛♚♝♞♜\
             7♟♟♟♟♟♟♟♟\
             6        \
             5        \
             4        \
             3        \
             2♙♙♙♙♙♙♙♙\
             1♖♘♗♕♔♗♘♖ \
              abcdefgh"
        );
        assert_eq!(
            GameState::default()
                .display_board(Player::Black)
                .iter()
                .collect::<String>(),
            "1♖♘♗♔♕♗♘♖\
             2♙♙♙♙♙♙♙♙\
             3        \
             4        \
             5        \
             6        \
             7♟♟♟♟♟♟♟♟\
             8♜♞♝♚♛♝♞♜ \
              hgfedcba"
        );
    }

    #[test]
    fn test_evaluation() {
        assert_eq!(
            GameState::from_fen("Pq6/8/8/8/8/8/8/8 b - - 0 1")
                .unwrap()
                .evaluation(Player::White),
            1
        );
        assert_eq!(
            GameState::from_fen("nP6/8/8/8/8/8/8/8 b - - 0 1")
                .unwrap()
                .evaluation(Player::Black),
            3
        );
        assert_eq!(
            GameState::from_fen("bPk5/8/8/8/8/8/8/8 b - - 0 1")
                .unwrap()
                .evaluation(Player::Black),
            3
        );
        assert_eq!(
            GameState::from_fen("rPk5/8/8/8/8/8/8/8 b - - 0 1")
                .unwrap()
                .evaluation(Player::Black),
            5
        );
        assert_eq!(
            GameState::from_fen("qPk5/8/8/8/8/8/8/8 b - - 0 1")
                .unwrap()
                .evaluation(Player::Black),
            9
        );
        assert_eq!(GameState::default().evaluation(Player::Black), 39);
    }
}
