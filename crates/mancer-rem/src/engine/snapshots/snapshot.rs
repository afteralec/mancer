use crate::engine::state::Players;
use serde_derive::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    pub(crate) generation: u64,
    #[serde(default)]
    pub(crate) player_ids: Vec<mancer_common::player::Id>,
}

impl Snapshot {
    pub(crate) fn as_bytes(&self) -> Result<Vec<u8>, serde_json::Error> {
        serde_json::to_vec(self)
    }
}

impl TryFrom<&[u8]> for Snapshot {
    type Error = serde_json::Error;

    fn try_from(bytes: &[u8]) -> Result<Self, Self::Error> {
        serde_json::from_slice(bytes)
    }
}

impl From<(&Players, u64)> for Snapshot {
    fn from((players, generation): (&Players, u64)) -> Self {
        let mut player_ids: Vec<mancer_common::player::Id> = players.iter().collect();
        player_ids.sort_unstable();
        Self {
            generation,
            player_ids,
        }
    }
}

impl From<&Snapshot> for Players {
    fn from(snapshot: &Snapshot) -> Self {
        snapshot.player_ids.iter().copied().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn player_id() -> mancer_common::player::Id {
        mancer_common::player::Id::from(Uuid::now_v7())
    }

    #[test]
    fn snapshot_sorts_player_ids() {
        let first = player_id();
        let second = player_id();
        let mut players = Players::new();
        let (lower, upper) = if first < second {
            (first, second)
        } else {
            (second, first)
        };
        players.insert(upper);
        players.insert(lower);

        let snapshot = Snapshot::from((&players, 4));

        assert_eq!(snapshot.player_ids, vec![lower, upper]);
        assert_eq!(snapshot.generation, 4);
        assert_eq!(Players::from(&snapshot), players);

        let json = snapshot.as_bytes();
        let expected = format!("\"player_ids\":[\"{lower}\",\"{upper}\"]");
        assert!(
            json.is_ok_and(|bytes| {
                String::from_utf8(bytes).is_ok_and(|json| json.contains(&expected))
            }),
            "snapshot serializes player ids"
        );
    }

    #[test]
    fn snapshot_round_trip() {
        let mut players = Players::new();
        players.insert(player_id());
        let snapshot = Snapshot::from((&players, 12));

        let encoded = snapshot.as_bytes();
        assert!(encoded.is_ok(), "snapshot encodes");
        let Ok(encoded) = encoded else {
            return;
        };

        let decoded = Snapshot::try_from(encoded.as_slice());
        assert!(decoded.is_ok(), "snapshot decodes");
        let Ok(decoded) = decoded else {
            return;
        };

        assert_eq!(decoded.generation, 12);
        assert_eq!(Players::from(&decoded), players);
    }
}
