//! Read-only browser transport. JS callbacks own no references into the ECS world.
use std::{cell::RefCell, rc::Rc};

use js_sys::{ArrayBuffer, Uint8Array};
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{BinaryType, Element, MessageEvent, WebSocket};

use super::{
    inbox::{EVENTS, Inbox},
    *,
};

struct Session {
    socket: WebSocket,
    inbox: Rc<RefCell<Inbox>>,
    _receive: Closure<dyn FnMut(MessageEvent)>,
}

impl Session {
    fn open(url: &str) -> Option<Self> {
        let socket = WebSocket::new(url).ok()?;
        socket.set_binary_type(BinaryType::Arraybuffer);
        let inbox = Rc::new(RefCell::new(Inbox::default()));
        let target = inbox.clone();
        let receive: Closure<dyn FnMut(MessageEvent)> = Closure::new(move |event: MessageEvent| {
            let Ok(buffer) = event.data().dyn_into::<ArrayBuffer>() else {
                return;
            };
            if buffer.byte_length() as usize <= protocol::MAX_FRAME {
                target.borrow_mut().receive(&Uint8Array::new(&buffer).to_vec());
            }
        });
        socket.set_onmessage(Some(receive.as_ref().unchecked_ref()));
        Some(Self {
            socket,
            inbox,
            _receive: receive,
        })
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.socket.set_onmessage(None);
        let _ = self.socket.close();
    }
}

pub(super) struct Live {
    canvas: Element,
    url: String,
    status: Option<Element>,
    session: Option<Session>,
    updates: Sender<UdpUpdate>,
    retry_at: f64,
    last_state: Option<f64>,
}

impl Live {
    fn show(&self, text: &str) {
        if let Some(status) = &self.status {
            status.set_text_content(Some(text));
        }
    }
}

pub(super) fn establish_connection(
    mut commands: Commands,
    mut state: ResMut<NextState<GameLoadState>>,
    mut options: ResMut<Options>,
) {
    let document = web_sys::window().unwrap().document().unwrap();
    let Some(url) = document
        .get_element_by_id("rlviser")
        .and_then(|canvas| canvas.get_attribute("data-stream"))
    else {
        return demo::establish_connection(commands, state);
    };

    // Display the authoritative snapshot immediately, even when only one frame arrives.
    options.packet_smoothing = 0;
    options.calc_ball_rot = false;
    commands.insert_resource(GameSpeed {
        paused: false,
        speed: 1.,
    });
    commands.insert_resource(PacketSmoothing::None);
    commands.insert_resource(CalcBallRot(false));
    let (updates, incoming) = crossbeam_channel::bounded(EVENTS + 1);
    commands.insert_resource(UdpUpdateStream(incoming));
    // Deliberately omit Connection: no control sender, state edits or handshake replies.
    commands.queue(move |world: &mut World| {
        world.insert_non_send_resource(Live {
            canvas: web_sys::window()
                .unwrap()
                .document()
                .unwrap()
                .get_element_by_id("rlviser")
                .unwrap(),
            url,
            status: web_sys::window().unwrap().document().unwrap().get_element_by_id("source"),
            session: None,
            updates,
            retry_at: 0.,
            last_state: None,
        });
    });
    state.set(GameLoadState::FieldExtra);
}

pub(super) fn poll(
    live: Option<NonSendMut<Live>>,
    time: Res<Time<Real>>,
    mut groups: ResMut<RenderGroups>,
    mut options: ResMut<Options>,
    mut speed: ResMut<GameSpeed>,
    mut commands: Commands,
    entities: Query<Entity, Or<(With<Car>, With<BoostPadI>)>>,
    mut states: ResMut<GameStates>,
    mut user_cars: ResMut<UserCarStates>,
) {
    let Some(mut live) = live else { return };
    let now = time.elapsed_secs_f64();
    // Consume a switch before draining callbacks from the previous WebSocket.
    if live.canvas.has_attribute("data-switch") {
        let _ = live.canvas.remove_attribute("data-switch");
        if let Some(url) = live.canvas.get_attribute("data-stream") {
            live.session = None;
            live.url = url;
            live.retry_at = 0.;
            live.last_state = None;
            groups.groups.clear();
            speed.paused = false;
            speed.speed = 1.;
            options.paused = false;
            options.game_speed = 1.;
            // Different simulators can reuse the same car IDs with different bodies/teams.
            for entity in &entities {
                commands.entity(entity).despawn();
            }
            *states = GameStates::default();
            *user_cars = UserCarStates::default();
        }
    }
    if live.session.is_none() {
        if now < live.retry_at {
            return;
        }
        live.session = Session::open(&live.url);
        live.retry_at = now + 2.;
        live.last_state = None;
        live.show(if live.session.is_some() {
            "Waiting for stream"
        } else {
            "Connection failed · retrying"
        });
        return;
    }
    let session = live.session.as_ref().unwrap();
    let pending = std::mem::take(&mut *session.inbox.borrow_mut());
    if pending.overflow || pending.ended || session.socket.ready_state() >= WebSocket::CLOSING {
        live.session = None;
        groups.groups.clear();
        speed.paused = false;
        speed.speed = 1.;
        options.paused = false;
        options.game_speed = 1.;
        if pending.ended {
            live.retry_at = f64::INFINITY;
            live.show("Stream ended");
        } else {
            live.retry_at = now + 2.;
            live.show("Disconnected · retrying");
        }
        return;
    }
    // The chained consumer drains this bounded channel before another poll can run.
    for event in pending.events {
        let _ = live.updates.try_send(event);
    }
    if let Some(state) = pending.latest {
        if live.last_state.is_none() {
            let _ = live.canvas.remove_attribute("data-waiting");
            live.show("Live · read only");
        }
        live.last_state = Some(now);
        let _ = live.updates.try_send(UdpUpdate::State(state));
    } else if live.last_state.is_some_and(|last| now - last > 2.) {
        live.last_state = None;
        live.show("No recent state");
    }
}
