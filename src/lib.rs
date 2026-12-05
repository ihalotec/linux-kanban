//! Local board rules. UI and storage adapters are intentionally separate.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Lane {
    Todo,
    Doing,
    Done,
}

#[derive(Debug, Eq, PartialEq)]
pub enum BoardError {
    BlankTitle,
    DuplicateId,
    UnknownCard,
    InvalidPosition,
}

#[derive(Debug, Eq, PartialEq)]
pub struct Card {
    pub id: u64,
    pub title: String,
}

#[derive(Debug, Eq, PartialEq)]
pub struct MoveEvent {
    pub id: u64,
    pub from: (Lane, usize),
    pub to: (Lane, usize),
}

#[derive(Debug, Default)]
pub struct Board {
    lanes: [Vec<Card>; 3],
    history: Vec<MoveEvent>,
}

impl Lane {
    const ALL: [Self; 3] = [Self::Todo, Self::Doing, Self::Done];

    fn index(self) -> usize {
        match self {
            Self::Todo => 0,
            Self::Doing => 1,
            Self::Done => 2,
        }
    }
}

impl Board {
    pub fn cards(&self, lane: Lane) -> &[Card] {
        &self.lanes[lane.index()]
    }

    pub fn history(&self) -> &[MoveEvent] {
        &self.history
    }

    pub fn add(&mut self, id: u64, title: &str) -> Result<(), BoardError> {
        if title.trim().is_empty() {
            return Err(BoardError::BlankTitle);
        }
        if self.find(id).is_some() {
            return Err(BoardError::DuplicateId);
        }
        self.lanes[Lane::Todo.index()].push(Card {
            id,
            title: title.trim().to_owned(),
        });
        Ok(())
    }

    fn find(&self, id: u64) -> Option<(Lane, usize)> {
        Lane::ALL.into_iter().find_map(|lane| {
            self.cards(lane)
                .iter()
                .position(|card| card.id == id)
                .map(|position| (lane, position))
        })
    }

    /// Position is the zero-based index in the final destination list.
    /// An unchanged position is a no-op and does not append to history.
    pub fn move_card(&mut self, id: u64, to: Lane, position: usize) -> Result<(), BoardError> {
        let (from, original) = self.find(id).ok_or(BoardError::UnknownCard)?;
        let max = self.cards(to).len() - usize::from(from == to);
        if position > max {
            return Err(BoardError::InvalidPosition);
        }
        if (from, original) == (to, position) {
            return Ok(());
        }
        let card = self.lanes[from.index()].remove(original);
        self.lanes[to.index()].insert(position, card);
        self.history.push(MoveEvent {
            id,
            from: (from, original),
            to: (to, position),
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(board: &Board, lane: Lane) -> Vec<u64> {
        board.cards(lane).iter().map(|card| card.id).collect()
    }

    #[test]
    fn moves_and_reorders_cards_with_history() {
        let mut board = Board::default();
        for (id, title) in [(1, "Design"), (2, "Build"), (3, "Verify")] {
            board.add(id, title).unwrap();
        }
        board.move_card(1, Lane::Todo, 2).unwrap();
        board.move_card(3, Lane::Doing, 0).unwrap();
        board.move_card(2, Lane::Doing, 1).unwrap();
        assert_eq!(ids(&board, Lane::Todo), [1]);
        assert_eq!(ids(&board, Lane::Doing), [3, 2]);
        assert_eq!(board.history().len(), 3);
        assert_eq!(board.history()[0].from, (Lane::Todo, 0));
        assert_eq!(board.history()[0].to, (Lane::Todo, 2));
    }

    #[test]
    fn rejects_invalid_changes_without_partial_mutation() {
        let mut board = Board::default();
        assert_eq!(board.add(1, " "), Err(BoardError::BlankTitle));
        board.add(1, "First").unwrap();
        assert_eq!(board.add(1, "Duplicate"), Err(BoardError::DuplicateId));
        assert_eq!(
            board.move_card(1, Lane::Done, 1),
            Err(BoardError::InvalidPosition)
        );
        assert_eq!(
            board.move_card(2, Lane::Done, 0),
            Err(BoardError::UnknownCard)
        );
        board.move_card(1, Lane::Todo, 0).unwrap();
        assert_eq!(ids(&board, Lane::Todo), [1]);
        assert!(board.cards(Lane::Done).is_empty());
        assert!(board.history().is_empty());
    }
}
