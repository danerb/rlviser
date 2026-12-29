//! Standalone loopback source for testing the UDP and WebSocket viewers without RocketSim.
#[path = "../src/flat.rs"]
mod flat;

use flat::rocketsim::{GameState, Mat3, Message, Packet, Vec3};
use std::{
    io,
    net::UdpSocket,
    thread,
    time::{Duration, Instant},
};

fn main() -> io::Result<()> {
    let socket = UdpSocket::bind("127.0.0.1:0")?;
    socket.connect("127.0.0.1:45243")?;
    let mut builder = planus::Builder::new();
    let start = Instant::now();
    loop {
        let seconds = start.elapsed().as_secs_f64();
        let mut state = GameState {
            tick_rate: 120.,
            // Start at one minute to make this visually distinct from offline playback.
            tick_count: 7200 + (seconds * 120.) as u64,
            ..Default::default()
        };
        state.ball.physics.pos = Vec3 {
            x: 0.,
            y: 1000. * seconds.sin() as f32,
            z: 1200.,
        };
        state.ball.physics.rot_mat = Mat3 {
            forward: Vec3 {
                x: 1.,
                ..Default::default()
            },
            right: Vec3 {
                y: 1.,
                ..Default::default()
            },
            up: Vec3 {
                z: 1.,
                ..Default::default()
            },
        };
        builder.clear();
        let payload = builder.finish(
            Packet {
                message: Message::GameState(Box::new(state)),
            },
            None,
        );
        let size = (payload.len() as u64).to_be_bytes();
        socket.send(&[size.as_slice(), payload].concat())?;
        thread::sleep(Duration::from_millis(50));
    }
}
