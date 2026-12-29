//! Pending updates between two browser frames, including while Bevy reloads a field.
use super::{GameState, UdpUpdate, protocol};

pub(super) const EVENTS: usize = 128;
const EVENT_BYTES: usize = 1024 * 1024;

#[derive(Default)]
pub(super) struct Inbox {
    pub latest: Option<GameState>,
    pub events: Vec<UdpUpdate>,
    pub overflow: bool,
    pub ended: bool,
    event_bytes: usize,
}

impl Inbox {
    pub fn receive(&mut self, frame: &[u8]) {
        if self.overflow || self.ended {
            return;
        }
        match protocol::decode(frame) {
            Some(UdpUpdate::State(state)) => self.latest = Some(state),
            Some(UdpUpdate::Exit) => self.ended = true,
            // The bridge owns the simulator handshake. A viewer must never reply.
            None | Some(UdpUpdate::Connection) => {}
            Some(update) => {
                self.event_bytes += frame.len();
                if self.events.len() == EVENTS || self.event_bytes > EVENT_BYTES {
                    self.overflow = true;
                } else {
                    self.events.push(update);
                }
            }
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::flat::rocketsim::{Message, Paused};

    #[test]
    fn coalesce_states_preserve_events_and_honor_quit() {
        let mut inbox = Inbox::default();
        let mut builder = planus::Builder::new();
        let mut send = |msg| inbox.receive(&protocol::encode(&mut builder, msg));
        send(Message::Connection(Box::default()));
        send(Message::AddRender(Box::default()));
        for tick_count in 0..1000 {
            let state = GameState {
                tick_rate: 120.,
                tick_count,
                ..Default::default()
            };
            send(Message::GameState(Box::new(state)));
        }
        send(Message::Paused(Box::new(Paused { paused: true })));
        send(Message::RemoveRender(Box::default()));
        send(Message::Quit(Box::default()));
        send(Message::AddRender(Box::default()));
        assert_eq!(inbox.latest.unwrap().tick_count, 999);
        assert!(matches!(
            inbox.events.as_slice(),
            [UdpUpdate::AddRender(_), UdpUpdate::Paused(true), UdpUpdate::RemoveRender(_)]
        ));
        assert!(inbox.ended && !inbox.overflow);
    }

    #[test]
    fn signal_resync_instead_of_growing_the_event_queue() {
        let mut inbox = Inbox::default();
        let frame = protocol::encode(&mut planus::Builder::new(), Message::Paused(Box::default()));
        for _ in 0..EVENTS {
            inbox.receive(&frame);
        }
        assert!(!inbox.overflow);
        inbox.receive(&frame);
        assert!(inbox.overflow);
        assert_eq!(inbox.events.len(), EVENTS);
    }
}
