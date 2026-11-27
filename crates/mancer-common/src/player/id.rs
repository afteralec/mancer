use serde_derive::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Id(Uuid);

impl From<Uuid> for Id {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl TryFrom<&str> for Id {
    type Error = uuid::Error;

    /// # Errors
    ///
    /// Returns the error from [`Uuid::parse_str`] when `value` is not a UUID.
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Uuid::parse_str(value).map(Self::from)
    }
}

impl std::fmt::Display for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&self.0, f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player_id() -> Id {
        Id::from(Uuid::now_v7())
    }

    #[test]
    fn test_id_try_from_accepts_a_uuid() {
        for raw in [Uuid::now_v7(), Uuid::new_v4()] {
            let text = raw.to_string();
            let id = Id::try_from(text.as_str());
            assert!(id.is_ok(), "{text}");
            let Ok(id) = id else {
                return;
            };
            assert_eq!(id, Id::from(raw));
            assert_eq!(id.to_string(), text);
        }
    }

    #[test]
    fn test_id_try_from_rejects_non_uuids() {
        for value in ["", "not-a-uuid"] {
            let id = Id::try_from(value);
            assert!(id.is_err(), "{value} is not a player id");
            let Err(err) = id else {
                return;
            };
            let parsed = Uuid::parse_str(value);
            assert!(parsed.is_err(), "{value} is not a uuid");
            let Err(expected) = parsed else {
                return;
            };
            assert_eq!(err, expected);
        }
    }

    #[test]
    fn test_id_display() {
        let raw = Uuid::now_v7();
        let id = Id::from(raw);
        assert_eq!(id.to_string(), raw.to_string());
    }

    #[test]
    fn test_id_debug() {
        let id = player_id();
        let debug_str = format!("{id:?}");
        assert!(debug_str.contains(&id.to_string()));
    }

    #[test]
    fn test_id_copy() {
        let id1 = player_id();
        let id2 = id1;
        assert_eq!(id1, id2);
    }

    #[test]
    fn test_id_partial_eq() {
        let id1 = player_id();
        let id2 = id1;
        let id3 = player_id();

        assert_eq!(id1, id2);
        assert_ne!(id1, id3);
    }

    #[test]
    fn test_id_hash() {
        use std::collections::HashMap;

        let mut map = HashMap::new();
        let id1 = player_id();
        let id2 = id1;

        map.insert(id1, "value1");
        assert_eq!(map.get(&id2), Some(&"value1"));
    }
}
