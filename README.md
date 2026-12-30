## RocketSim Visualizer

[![forthebadge](https://forthebadge.com/images/badges/made-with-rust.svg)](https://forthebadge.com)

A lightweight visualizer for [rocketsim-rs](https://github.com/VirxEC/rocketsim-rs) binds that listens for UDP packets.

Any language can communicate with the visualizer by sending UDP packets in the correct format, but `rocketsim-rs` has a `GameState.to_bytes()` function that does this automatically.

![image](https://github.com/VirxEC/rlviser/assets/35614515/47613661-754a-4549-bcef-13df399645be)

### Browser viewer

The `wasm` branch of this fork adds client-side rendering to upstream revision `a4e5240`. The fork's `master` branch retains the upstream baseline. Keep new browser work on `wasm` and merge upstream changes there after native and web checks pass.

For live playback use [rlviser-bridge](https://github.com/danerb/rlviser-bridge) on `main`. The [standalone sender](https://github.com/danerb/rocketsim-test) on `main` exercises the same UDP stream without a trainer. The multi-stream setup was tested with viewer `46c4b72`, bridge `309a807` and sender `d75ccb6` using rocketsim_rs 0.37.0.

Build locally. The inherited cache.zip is unchanged. The source code license does not establish redistribution rights for third-party game assets. No browser build or extracted game files are published by this branch's checks.

By default the WASM target displays a synthetic moving ball in the Soccar stadium using the existing Bevy renderer and embedded cache. It needs WebGL 2. Desktop builds still use UDP. The browser supports read-only WebSocket streams. State editing, free-flight camera and persistent settings are unavailable in this build.

With Rust, Bash and Python 3 installed, run from the repository root:

```sh
rustup component add rustfmt
rustup target add wasm32-unknown-unknown
cargo install --locked wasm-bindgen-cli --version 0.2.123
bash web/build.sh
python3 -m http.server 8000 --bind 127.0.0.1 --directory target/web
```

Open <http://127.0.0.1:8000/>. The first build fetches the pinned Planus Git dependency. Match the bindgen CLI to Cargo.lock when updating dependencies. If you set CARGO_TARGET_DIR, serve its web subdirectory instead. The generated directory contains the embedded assets. Check permissions before redistributing it.

To check playback, watch the ball and clock, press Escape to toggle the menu, then press P twice to pause and resume. Resize the window to check that the canvas follows its parent. The WebGL 2 profile omits atmospheric scattering, HDR and multisampling. The atmosphere pipeline requires fragment storage buffers unavailable in WebGL 2.

#### Read-only streams

Open the viewer with `?stream=local` to select live playback. For example, `https://host/viewer/?stream=local` connects to `wss://host/viewer/streams/local/ws`. HTTP uses plain WS for local testing. Serve the page from a directory URL ending in a slash or its index.html. Stream names take 1–64 ASCII letters, digits, underscores or hyphens. If your server supplies a sibling `streams.json` containing a JSON array of names such as `["alpha","beta"]`, the **Simulation** selector switches live streams in place. This updates the URL and supports Back and Forward. It closes the old WebSocket, discards pending updates, clears stream-specific entities and waits for the next snapshot. The simulation continues regardless of browser selection. Changing between offline and live playback reloads the page. Without a catalog you can still use direct links. The static Python server above only supports offline playback.

Supply one complete RLViser UDP datagram per binary WebSocket message. Keep the 8-byte big-endian payload length and Planus packet intact. The bridge is external and owns any required simulator handshake. Use trusted sources. The decoder checks framing, tick rate and speed but does not validate all scene data.

The browser shows the last state received between frames without interpolation. It preserves event order within a budget of 128 non-state events and 1 MiB of event frames per drain. On overflow or disconnect it clears debug groups and retries after two seconds. The bridge should send a fresh snapshot and current events on subscription. A gap of two seconds in active playback marks the scene stale and leaves the last frame visible. Quit ends the current session until you reload or switch streams. Live mode sends no controls.

For a loopback test, run a bridge listening on UDP 127.0.0.1:45243, then start this synthetic sender in another terminal. It sends a moving ball at about 20 Hz with a clock starting at 1:00.

```sh
cargo run --locked --no-default-features --example send_state
```

Run the decoder and inbox tests with `cargo test --locked --no-default-features`. To exercise the desktop UDP handshake on ephemeral loopback ports, also run `cargo test --locked --no-default-features desktop_udp_handshake_and_updates -- --ignored`.

### Usage

To see an example of how to communicate with the visualizer, see the [example](https://github.com/VirxEC/rocketsim-rs/blob/master/examples/rlviser_socket.rs) in the [rocketsim-rs](https://github.com/VirxEC/rocketsim-rs) repository.

You can also choose to use the integrated support in [RLGym 2.0](https://github.com/lucas-emery/rocket-league-gym) and [RLGym-PPO](https://github.com/AechPro/rlgym-ppo) or use the [RLViser-Py](https://pypi.org/project/rlviser-py/) library to interface directly from Python via [RocketSim](https://pypi.org/project/RocketSim/) classes.

### Controls

**NOTICE:** These controls WON'T WORK until you've toggled the menu off. The menu is open by default upon launch.

| Key | Action |
| --- | --- |
| `Esc` | Toggle menu |
| `1` - `8` | Change car camera focus |
| `9` | Director camera |
| `0` | Free camera |
| `W` | Move forward |
| `A` | Move left |
| `S` | Move backward |
| `D` | Move right |
| `Space` | Move up |
| `Left Ctrl` | Move down |
| `Left Shift` | Slow |
| `R` | State set ball towards goal |
| `P` | Toggle pause/play |
| `+` | Increase game speed +0.5x |
| `-` | Decrease game speed -0.5x |
| `=` | Set game speed to 1x |
| `Left click`<sup>1</sup> | Drag cars and ball |

<sup>1</sup> - Requires the menu toggled ON to free the cursor, you can drag cars and the ball to move them in the world. Requires the agent on the other side to support state setting.

## Modes

Currently, both standard soccer and hoops are supported.

![image](https://github.com/VirxEC/rlviser/assets/35614515/d804d7e5-b78e-4a0a-9133-38e5aed0681d)
