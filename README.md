## RocketSim Visualizer

[![forthebadge](https://forthebadge.com/images/badges/made-with-rust.svg)](https://forthebadge.com)

A lightweight visualizer for [rocketsim-rs](https://github.com/VirxEC/rocketsim-rs) binds that listens for UDP packets.

Any language can communicate with the visualizer by sending UDP packets in the correct format, but `rocketsim-rs` has a `GameState.to_bytes()` function that does this automatically.

![image](https://github.com/VirxEC/rlviser/assets/35614515/47613661-754a-4549-bcef-13df399645be)

### Offline browser demo

The WASM target displays a synthetic moving ball in the Soccar stadium using the existing Bevy renderer and embedded cache. It needs WebGL 2. Desktop builds still use UDP. The browser demo has no live connection, car simulation, state editing, free-flight camera or persistent settings.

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
