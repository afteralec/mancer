use mancer_common::pb;

#[derive(Debug)]
pub struct Broadcast(pb::Broadcast);

impl From<Vec<mancer_common::player::Message>> for Broadcast {
    fn from(messages: Vec<mancer_common::player::Message>) -> Self {
        Self(messages.into())
    }
}

impl TryFrom<Broadcast> for Vec<mancer_common::player::Message> {
    type Error = mancer_common::player::MessageError;

    fn try_from(broadcast: Broadcast) -> std::result::Result<Self, Self::Error> {
        broadcast.into_inner().try_into()
    }
}

impl Broadcast {
    pub(crate) const fn new(broadcast: pb::Broadcast) -> Self {
        Self(broadcast)
    }

    pub(crate) fn into_inner(self) -> pb::Broadcast {
        self.0
    }
}
