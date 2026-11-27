use crate::{
    cache::Cache,
    engine::{
        run, snapshots::Snapshot, spawn, Engine, Event, EventEmitter, EventReceiver, Signal,
        SignalReceiver, SignalSender,
    },
};

#[derive(Debug)]
pub struct Builder {
    signal_sender: SignalSender,
    signal_receiver: SignalReceiver,
    event_emitter: EventEmitter,
    event_receiver: EventReceiver,
}

impl Builder {
    pub(crate) fn new() -> Self {
        let (signal_sender, signal_receiver) = Signal::pair();
        let (event_emitter, event_receiver) = Event::pair();
        Self {
            signal_sender,
            signal_receiver,
            event_emitter,
            event_receiver,
        }
    }

    pub(crate) fn run(self, cache: Cache, snapshot: Snapshot) -> Engine {
        let handle = spawn(run(
            self.signal_receiver,
            self.event_emitter,
            cache,
            snapshot,
        ));

        Engine::new(handle, self.signal_sender, self.event_receiver)
    }
}

pub fn builder() -> Builder {
    Builder::new()
}
