# Project map

What lives where, and which parts you actually need to touch.

Above GoXLR is a fork of [goxlr-utility](https://github.com/GoXLR-on-Linux/goxlr-utility)
(Rust engine) plus the goxlr-ui web front end (Vue), with our own features added on top.

```
GoXLR (USB)  <->  daemon (Rust)  <--HTTP / websocket :14564-->  ui (Vue, in a browser tab)
                        ^
                        +-- IPC socket --> client (goxlr-client CLI), other tools
```

The daemon owns the device and all state. The UI is a web page the daemon serves
(embedded at compile time from `daemon/web-content/`). Everything the UI can do goes
through the daemon's API.

## Where our work happens

| Area | What it is | Touch it for |
|---|---|---|
| `ui/` | Vue 3 + Vite front end. Screens in `src/components/`, state sync in `src/store.js` and `src/util/sockets.js`, translations in `src/lang/` | Any UI change |
| `daemon/src/device.rs` | Per-device logic: turns commands into USB calls, holds device state. Big (4,400 lines) | New device features |
| `daemon/src/primary_worker.rs` | Main loop: device discovery, routes commands to devices | Wiring new commands |
| `daemon/src/audio_reactive.rs` | **Ours.** Music-reactive lighting | Lighting features |
| `daemon/src/audio.rs` | Sampler/soundboard playback glue | Soundboard |
| `types/src/lib.rs` | Shared types for the API (commands, status) | Adding a new command or status field |
| `ipc/src/lib.rs` | Command definitions sent over IPC/HTTP | Adding a new command |

Adding a feature usually means: a command in `types` / `ipc`, handling in `device.rs`,
then a control in `ui/`.

## Black box: works, rarely needs opening

| Crate | What it is |
|---|---|
| `usb` | Low-level USB protocol for the GoXLR and Mini |
| `profile` | Reading/writing `.goxlr` and mic profile files (10k lines of format details) |
| `audio` | Audio device detection and sample playback/recording |
| `client` | `goxlr-client` command-line tool |
| `initialiser` | Wakes up uninitialised devices (mainly Linux/macOS) |
| `launcher` | Small exe: starts the daemon if it isn't running, then opens the UI |
| `scribbles` | Renders the images for the full-size GoXLR's small fader screens ("scribble strips") |
| `defaults` | Bundled default profiles and mic profiles |
| `daemon/src/platform`, `tray`, `firmware`, `tts` | OS-specific glue, tray icon, firmware updates, text-to-speech |

## Building

- `npm run dev` (root): restarts the daemon via `cargo run` and runs the Vite dev server with hot reload.
- `npm run build` (root): release build, output in `target/release/`.
- `daemon/build.rs` builds the UI (`npm run build` in `ui/`) and copies `ui/dist` into
  `daemon/web-content/` on every daemon build. That folder is generated: it's in
  `.gitignore`, so don't commit it.

## Upstream

The fork starts at upstream commit `426f3000` (2026-06-08), squashed into our
"Initial commit". Upstream is configured as the `upstream` remote:

```
git fetch upstream
git log --oneline 426f3000..upstream/main   # upstream changes we don't have yet
```

Pull a fix in with `git cherry-pick -x <commit>`.
