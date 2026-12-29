//! Browser-only offline source. Keep the normal state consumer and field-loading schedule.
use super::*;

#[derive(Resource)]
pub(super) struct Demo {
    updates: Sender<UdpUpdate>,
    commands: Receiver<SendableUdp>,
    elapsed: f64,
    speed: f32,
    paused: bool,
}

pub(super) fn establish_connection(mut commands: Commands, mut state: ResMut<NextState<GameLoadState>>) {
    let (updates, incoming) = crossbeam_channel::bounded(1);
    let (outgoing, controls) = crossbeam_channel::unbounded();
    commands.insert_resource(Connection(outgoing));
    commands.insert_resource(UdpUpdateStream(incoming));
    commands.insert_resource(Demo {
        updates,
        commands: controls,
        elapsed: 0.,
        speed: 1.,
        paused: false,
    });
    state.set(GameLoadState::FieldExtra);
}

pub(super) fn play(time: Res<Time>, mut demo: ResMut<Demo>) {
    while let Ok(command) = demo.commands.try_recv() {
        match command {
            SendableUdp::Paused(paused) => demo.paused = paused,
            SendableUdp::Speed(speed) => demo.speed = speed,
            // The fixture owns the trajectory. There is no simulator to edit.
            SendableUdp::State(_) => {}
        }
    }

    if !demo.paused {
        demo.elapsed += time.delta_secs_f64() * f64::from(demo.speed);
    }

    let mut state = GameState {
        tick_rate: 120.,
        tick_count: (demo.elapsed * 120.) as u64,
        game_mode: GameMode::Soccar,
        ..default()
    };
    state.ball.physics.pos = Vec3A::new(0., 950. * demo.elapsed.sin() as f32, 800.).into();
    state.ball.physics.rot_mat = Mat3A::IDENTITY.into();
    // This system and the consumer run once per active update, in order.
    let _ = demo.updates.try_send(UdpUpdate::State(state));
}
