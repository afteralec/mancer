use super::Id;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Action {
    player_id: Id,
    input: String,
}

impl Action {
    #[must_use]
    pub fn new(player_id: Id, input: &str) -> Self {
        Self {
            player_id,
            input: input.to_string(),
        }
    }

    #[must_use]
    pub const fn player_id(&self) -> Id {
        self.player_id
    }

    #[must_use]
    pub fn input(&self) -> &str {
        &self.input
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::Id;
    use uuid::Uuid;

    #[test]
    fn test_action_creation() {
        let player_id = Id::from(Uuid::now_v7());
        let action = Action::new(player_id, "hello world");

        assert_eq!(action.player_id(), player_id);
        assert_eq!(action.input(), "hello world");
    }
}
