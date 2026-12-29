//! A frame is one whole RLViser datagram, including the big-endian payload length.
use super::UdpUpdate;
use crate::flat::rocketsim::{Message, Packet, PacketRef};
use planus::ReadAsRoot;

pub(super) const MAX_FRAME: usize = 65_507; // IPv4 UDP payload

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn encode(builder: &mut planus::Builder, message: Message) -> Vec<u8> {
    builder.clear();
    let payload = builder.finish(Packet { message }, None);
    let mut frame = Vec::with_capacity(8 + payload.len());
    frame.extend_from_slice(&(payload.len() as u64).to_be_bytes());
    frame.extend_from_slice(payload);
    frame
}

pub(super) fn decode(frame: &[u8]) -> Option<UdpUpdate> {
    let (length, payload) = frame.split_at_checked(8)?;
    if frame.len() > MAX_FRAME || u64::from_be_bytes(length.try_into().ok()?) != payload.len() as u64 {
        return None;
    }
    let packet: Packet = PacketRef::read_as_root(payload).ok()?.try_into().ok()?;
    Some(match packet.message {
        Message::Quit(_) => UdpUpdate::Exit,
        Message::Connection(_) => UdpUpdate::Connection,
        Message::Speed(value) if value.speed.is_finite() => UdpUpdate::Speed(value.speed),
        Message::Paused(value) => UdpUpdate::Paused(value.paused),
        Message::AddRender(value) => UdpUpdate::AddRender(*value),
        Message::RemoveRender(value) => UdpUpdate::RemoveRender(*value),
        Message::GameState(value) if value.tick_rate.is_finite() && value.tick_rate > 0. => UdpUpdate::State(*value),
        _ => return None,
    })
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::flat::rocketsim::{AddRender, GameState, Paused, RemoveRender, Speed};

    #[test]
    fn round_trip_all_variants() {
        let mut builder = planus::Builder::new();
        let mut round_trip = |msg| decode(&encode(&mut builder, msg)).unwrap();
        assert!(matches!(
            round_trip(Message::Connection(Box::default())),
            UdpUpdate::Connection
        ));
        assert!(matches!(round_trip(Message::Quit(Box::default())), UdpUpdate::Exit));
        assert!(matches!(
            round_trip(Message::Speed(Box::new(Speed { speed: 2. }))),
            UdpUpdate::Speed(2.)
        ));
        assert!(matches!(
            round_trip(Message::Paused(Box::new(Paused { paused: true }))),
            UdpUpdate::Paused(true)
        ));
        let add = AddRender {
            id: 13,
            commands: vec![],
        };
        assert!(matches!(round_trip(Message::AddRender(Box::new(add))), UdpUpdate::AddRender(v) if v.id == 13));
        let remove = RemoveRender { id: 13 };
        assert!(matches!(round_trip(Message::RemoveRender(Box::new(remove))), UdpUpdate::RemoveRender(v) if v.id == 13));
        let state = GameState {
            tick_rate: 120.,
            tick_count: 1 << 40,
            ..Default::default()
        };
        assert!(matches!(round_trip(Message::GameState(Box::new(state.clone()))), UdpUpdate::State(v) if v == state));
    }

    #[test]
    fn reject_invalid_frames() {
        let mut builder = planus::Builder::new();
        let mut frame = encode(&mut builder, Message::Connection(Box::default()));
        assert_eq!(&frame[..8], &((frame.len() - 8) as u64).to_be_bytes());
        for end in 0..frame.len() {
            assert!(decode(&frame[..end]).is_none());
        }
        frame.push(0);
        assert!(decode(&frame).is_none());
        frame[..8].fill(255);
        assert!(decode(&frame).is_none());
        frame.resize(MAX_FRAME + 1, 0);
        frame[..8].copy_from_slice(&((MAX_FRAME - 7) as u64).to_be_bytes());
        assert!(decode(&frame).is_none());
        assert!(decode(&[0; 8]).is_none());
        assert!(decode(&encode(&mut builder, Message::GameState(Box::default()))).is_none());
        assert!(decode(&encode(&mut builder, Message::Speed(Box::new(Speed { speed: f32::NAN })))).is_none());
    }
}
