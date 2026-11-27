use mancer_common::player::Id;
use rustc_hash::FxHashSet as HashSet;

/// The connected player ids. Callers that need this set take `Players` and nothing else.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Players(HashSet<Id>);

impl Players {
    #[must_use]
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn insert(&mut self, id: Id) {
        self.0.insert(id);
    }

    #[must_use]
    pub(crate) fn contains(&self, id: Id) -> bool {
        self.0.contains(&id)
    }

    pub(crate) fn remove(&mut self, id: Id) {
        self.0.remove(&id);
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = Id> + '_ {
        self.0.iter().copied()
    }
}

impl FromIterator<Id> for Players {
    fn from_iter<T: IntoIterator<Item = Id>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn player_id() -> Id {
        Id::from(Uuid::now_v7())
    }

    #[test]
    fn players_tracks_membership() {
        let mut players = Players::new();
        let id = player_id();

        players.insert(id);

        assert!(players.contains(id), "inserted id is connected");
        assert_eq!(players.iter().collect::<Vec<_>>(), vec![id]);

        players.remove(id);

        assert!(!players.contains(id), "removed id is gone");
    }
}
