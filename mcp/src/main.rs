//! Above GoXLR MCP server.
//!
//! Speaks the Model Context Protocol over stdio (newline-delimited JSON-RPC 2.0)
//! so an AI assistant can read the GoXLR's state and tweak the mic, lighting,
//! volumes, mutes and profiles. It talks to the running daemon over the same
//! local socket as `goxlr-client`, or over HTTP with `--http <url>`.
//!
//! Changes go through the daemon like any other client, so the daemon's
//! autosave keeps the profile and mic profile on disk up to date.

use anyhow::{Context, Result, anyhow, bail};
use goxlr_ipc::client::Client;
use goxlr_ipc::clients::ipc::ipc_client::IPCClient;
use goxlr_ipc::clients::ipc::ipc_socket::Socket;
use goxlr_ipc::clients::web::web_client::WebClient;
use goxlr_ipc::{DaemonRequest, DaemonResponse, GoXLRCommand};
use interprocess::local_socket::tokio::prelude::LocalSocketStream;
use interprocess::local_socket::traits::tokio::Stream;
use interprocess::local_socket::{GenericFilePath, GenericNamespaced, ToFsName, ToNsName};
use serde_json::{Map, Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

static SOCKET_PATH: &str = "/tmp/goxlr.socket";
static NAMED_PIPE: &str = "@goxlr.socket";
const PROTOCOL_VERSION: &str = "2025-06-18";

const INSTRUCTIONS: &str = "Controls a TC-Helicon GoXLR / GoXLR Mini through the Above GoXLR daemon. \
Call get_status first to see the device, current mic tuning, volumes, mutes, colours and the available profiles. \
Mic values use the GoXLR's own units (see each tool's description). Changes apply live and the daemon autosaves them \
to the active profile and mic profile a couple of seconds later.";

// Mini EQ band -> the full-size GoXLR bands it covers (same mapping as the UI)
const FULL_BANDS: [(&str, &[&str]); 6] = [
    (
        "Equalizer90Hz",
        &["Equalizer31Hz", "Equalizer63Hz", "Equalizer125Hz"],
    ),
    ("Equalizer250Hz", &["Equalizer250Hz"]),
    ("Equalizer500Hz", &["Equalizer500Hz"]),
    ("Equalizer1KHz", &["Equalizer1KHz", "Equalizer2KHz"]),
    ("Equalizer3KHz", &["Equalizer4KHz"]),
    ("Equalizer8KHz", &["Equalizer8KHz", "Equalizer16KHz"]),
];

const CHANNELS: [&str; 11] = [
    "Mic",
    "LineIn",
    "Console",
    "System",
    "Game",
    "Chat",
    "Sample",
    "Music",
    "Headphones",
    "MicMonitor",
    "LineOut",
];

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        eprintln!("goxlr-mcp [--http <url>] [--device <serial>]");
        eprintln!("MCP server over stdio for the Above GoXLR daemon.");
        return Ok(());
    }
    let arg = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1).cloned())
    };

    let mut server = Server {
        client: connect(arg("--http")).await?,
        device: arg("--device"),
    };

    let mut lines = BufReader::new(tokio::io::stdin()).lines();
    let mut stdout = tokio::io::stdout();

    while let Some(line) = lines.next_line().await? {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(line) {
            Ok(message) => server.handle(message).await,
            Err(e) => Some(rpc_error(Value::Null, -32700, &format!("Parse error: {e}"))),
        };
        if let Some(reply) = reply {
            let mut out = serde_json::to_string(&reply)?;
            out.push('\n');
            stdout.write_all(out.as_bytes()).await?;
            stdout.flush().await?;
        }
    }
    Ok(())
}

async fn connect(http: Option<String>) -> Result<Box<dyn Client + Send>> {
    if let Some(url) = http {
        let url = url.trim_end_matches('/');
        return Ok(Box::new(WebClient::new(format!("{url}/api/command"))));
    }

    let path = if cfg!(windows) {
        NAMED_PIPE.to_ns_name::<GenericNamespaced>()
    } else {
        SOCKET_PATH.to_fs_name::<GenericFilePath>()
    }
    .map_err(|e| anyhow!("Unable to process socket path: {e}"))?;

    let connection = LocalSocketStream::connect(path)
        .await
        .context("Unable to connect to the GoXLR daemon (is it running?)")?;
    let socket: Socket<DaemonResponse, DaemonRequest> = Socket::new(connection);
    Ok(Box::new(IPCClient::new(socket)))
}

fn rpc_result(id: Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn rpc_error(id: Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

struct Server {
    client: Box<dyn Client + Send>,
    device: Option<String>,
}

impl Server {
    async fn handle(&mut self, message: Value) -> Option<Value> {
        let id = message.get("id").cloned();
        let method = message.get("method").and_then(Value::as_str).unwrap_or("");
        let params = message.get("params").cloned().unwrap_or(json!({}));

        // Notifications (no id) never get a reply
        let id = id?;

        Some(match method {
            "initialize" => {
                let version = params
                    .get("protocolVersion")
                    .and_then(Value::as_str)
                    .unwrap_or(PROTOCOL_VERSION);
                rpc_result(
                    id,
                    json!({
                        "protocolVersion": version,
                        "capabilities": {"tools": {}},
                        "serverInfo": {"name": "above-goxlr", "version": env!("CARGO_PKG_VERSION")},
                        "instructions": INSTRUCTIONS,
                    }),
                )
            }
            "ping" => rpc_result(id, json!({})),
            "tools/list" => rpc_result(id, json!({"tools": tools()})),
            "tools/call" => {
                let name = params.get("name").and_then(Value::as_str).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or(json!({}));
                let result = match self.call(name, &args).await {
                    Ok(text) => {
                        json!({"content": [{"type": "text", "text": text}], "isError": false})
                    }
                    Err(e) => {
                        json!({"content": [{"type": "text", "text": format!("Error: {e:#}")}], "isError": true})
                    }
                };
                rpc_result(id, result)
            }
            _ => rpc_error(id, -32601, &format!("Method not found: {method}")),
        })
    }

    // ---- daemon helpers

    async fn status(&mut self) -> Result<Value> {
        self.client.poll_status().await?;
        Ok(serde_json::to_value(self.client.status())?)
    }

    async fn serial(&mut self) -> Result<String> {
        let status = self.status().await?;
        let mixers = status["mixers"].as_object().cloned().unwrap_or_default();
        if let Some(serial) = &self.device {
            if mixers.contains_key(serial) {
                return Ok(serial.clone());
            }
            bail!("Device {serial} is not connected");
        }
        match mixers.keys().next() {
            Some(serial) => Ok(serial.clone()),
            None => bail!("No GoXLR is connected"),
        }
    }

    async fn mixer(&mut self) -> Result<(String, Value, Value)> {
        let serial = self.serial().await?;
        let status = self.status().await?;
        let mixer = status["mixers"][&serial].clone();
        Ok((serial, mixer, status))
    }

    /// Sends a command written as the daemon's JSON form, e.g. {"SetDeeser": 30}
    async fn send(&mut self, serial: &str, command: Value) -> Result<()> {
        let parsed: GoXLRCommand = serde_json::from_value(command.clone())
            .with_context(|| format!("Not a valid GoXLR command: {command}"))?;
        self.client
            .command(serial, parsed)
            .await
            .with_context(|| format!("The daemon refused {command}"))
    }

    // ---- tools

    async fn call(&mut self, name: &str, args: &Value) -> Result<String> {
        match name {
            "get_status" => self.get_status().await,
            "set_mic" => self.set_mic(args).await,
            "apply_mic_preset" => self.apply_mic_preset(args).await,
            "set_volume" => self.set_volume(args).await,
            "set_fader_mute" => self.set_fader_mute(args).await,
            "set_colours" => self.set_colours(args).await,
            "load_profile" => {
                let serial = self.serial().await?;
                let name = str_arg(args, "name")?;
                self.send(&serial, json!({"LoadProfile": [name, true]}))
                    .await?;
                Ok(format!("Loaded profile \"{name}\""))
            }
            "load_mic_profile" => {
                let serial = self.serial().await?;
                let name = str_arg(args, "name")?;
                self.send(&serial, json!({"LoadMicProfile": [name, true]}))
                    .await?;
                Ok(format!("Loaded mic profile \"{name}\""))
            }
            "load_colours_from_profile" => {
                let serial = self.serial().await?;
                let name = str_arg(args, "name")?;
                self.send(&serial, json!({"LoadProfileColours": name}))
                    .await?;
                Ok(format!("Applied the lighting from \"{name}\""))
            }
            "save" => {
                let serial = self.serial().await?;
                self.send(&serial, json!({"SaveProfile": []})).await?;
                self.send(&serial, json!({"SaveMicProfile": []})).await?;
                Ok("Saved the profile and the mic profile".into())
            }
            "run_command" => {
                let serial = self.serial().await?;
                let command = args
                    .get("command")
                    .cloned()
                    .ok_or_else(|| anyhow!("Missing \"command\""))?;
                self.send(&serial, command).await?;
                Ok("Ok".into())
            }
            _ => bail!("Unknown tool: {name}"),
        }
    }

    async fn get_status(&mut self) -> Result<String> {
        let (serial, m, status) = self.mixer().await?;
        let mic = &m["mic_status"];
        let mini = m["hardware"]["device_type"] == "Mini";
        let percent = |v: &Value| {
            v.as_u64()
                .map(|v| ((v as f64) / 255.0 * 100.0).round() as u64)
        };

        let volumes: Map<String, Value> = m["levels"]["volumes"]
            .as_object()
            .map(|o| {
                o.iter()
                    .map(|(k, v)| (k.clone(), json!(percent(v))))
                    .collect()
            })
            .unwrap_or_default();

        let faders: Map<String, Value> = m["fader_status"]
            .as_object()
            .map(|o| {
                o.iter()
                    .map(|(k, v)| {
                        (
                            k.clone(),
                            json!({
                                "channel": v["channel"],
                                "mute_state": v["mute_state"],
                                "mute_to": v["mute_type"],
                                "colours": m["lighting"]["faders"][k]["colours"],
                            }),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();

        let summary = json!({
            "serial": serial,
            "device": m["hardware"]["device_type"],
            "profile": m["profile_name"],
            "mic_profile": m["mic_profile_name"],
            "unsaved_changes": m["profile_dirty"],
            "second_fader_layer_active": m["fader_layer_active"],
            "faders": faders,
            "volumes_percent": volumes,
            "mic": {
                "type": mic["mic_type"],
                "gain": mic["mic_gains"][mic["mic_type"].as_str().unwrap_or("Dynamic")],
                "gate": mic["noise_gate"],
                "compressor": mic["compressor"],
                "eq": if mini { mic["equaliser_mini"]["gain"].clone() } else { mic["equaliser"]["gain"].clone() },
                "deesser": m["levels"]["deess"],
            },
            "colours": {
                "global": m["lighting"]["simple"]["Global"]["colour_one"],
                "accent": m["lighting"]["simple"]["Accent"]["colour_one"],
            },
            "available": {
                "profiles": status["files"]["profiles"],
                "mic_profiles": status["files"]["mic_profiles"],
            },
        });
        Ok(serde_json::to_string_pretty(&summary)?)
    }

    async fn set_mic(&mut self, args: &Value) -> Result<String> {
        let (serial, m, _) = self.mixer().await?;
        let mini = m["hardware"]["device_type"] == "Mini";
        let mut done = vec![];

        if let Some(kind) = args.get("mic_type").and_then(Value::as_str) {
            self.send(&serial, json!({"SetMicrophoneType": kind}))
                .await?;
            done.push(format!("mic type {kind}"));
        }
        if let Some(gain) = args.get("gain").and_then(Value::as_u64) {
            let kind = args
                .get("mic_type")
                .and_then(Value::as_str)
                .or(m["mic_status"]["mic_type"].as_str())
                .unwrap_or("Dynamic")
                .to_string();
            self.send(&serial, json!({"SetMicrophoneGain": [kind, gain]}))
                .await?;
            done.push(format!("gain {gain}"));
        }

        if let Some(gate) = args.get("gate") {
            for (key, command) in [
                ("enabled", "SetGateActive"),
                ("threshold", "SetGateThreshold"),
                ("attenuation", "SetGateAttenuation"),
                ("attack", "SetGateAttack"),
                ("release", "SetGateRelease"),
            ] {
                if let Some(v) = gate.get(key) {
                    self.send(&serial, json!({command: v})).await?;
                    done.push(format!("gate {key} {v}"));
                }
            }
        }

        if let Some(comp) = args.get("compressor") {
            for (key, command) in [
                ("threshold", "SetCompressorThreshold"),
                ("ratio", "SetCompressorRatio"),
                ("attack", "SetCompressorAttack"),
                ("release", "SetCompressorReleaseTime"),
                ("makeup_gain", "SetCompressorMakeupGain"),
            ] {
                if let Some(v) = comp.get(key) {
                    self.send(&serial, json!({command: v})).await?;
                    done.push(format!("compressor {key} {v}"));
                }
            }
        }

        if let Some(eq) = args.get("eq").and_then(Value::as_object) {
            for (band, gain) in eq {
                let gain = gain
                    .as_i64()
                    .ok_or_else(|| anyhow!("EQ gain for {band} must be a whole number"))?
                    .clamp(-9, 9);
                self.set_eq_band(&serial, mini, band, gain).await?;
                done.push(format!("eq {band} {gain}"));
            }
        }

        if let Some(v) = args.get("deesser").and_then(Value::as_u64) {
            self.send(&serial, json!({"SetDeeser": v.min(100)})).await?;
            done.push(format!("de-esser {}", v.min(100)));
        }

        if done.is_empty() {
            bail!(
                "Nothing to change: pass at least one of mic_type, gain, gate, compressor, eq, deesser"
            );
        }
        Ok(format!("Applied: {}", done.join(", ")))
    }

    // Mini band names work on both devices (spread over the full-size bands);
    // full-size band names work on the full-size GoXLR only.
    async fn set_eq_band(&mut self, serial: &str, mini: bool, band: &str, gain: i64) -> Result<()> {
        let covered = FULL_BANDS.iter().find(|(b, _)| *b == band).map(|(_, f)| *f);
        match (mini, covered) {
            (true, Some(_)) => {
                self.send(serial, json!({"SetEqMiniGain": [band, gain]}))
                    .await
            }
            (true, None) => bail!(
                "{band} is not a GoXLR Mini band (use {})",
                FULL_BANDS.map(|(b, _)| b).join(", ")
            ),
            (false, Some(full)) => {
                for f in full {
                    self.send(serial, json!({"SetEqGain": [f, gain]})).await?;
                }
                Ok(())
            }
            (false, None) => self.send(serial, json!({"SetEqGain": [band, gain]})).await,
        }
    }

    async fn apply_mic_preset(&mut self, args: &Value) -> Result<String> {
        let preset = str_arg(args, "preset")?;
        // Same presets as the UI's Quick view (ui/src/util/micTuning.js)
        let (gate, comp, eq, deess) = match preset.as_str() {
            "podcast" => (
                [-55, 40, 1, 19],
                [-16, 6, 4, 11, 3],
                [-2, 1, -1, 0, 2, 1],
                30,
            ),
            "broadcast" => (
                [-42, 70, 0, 15],
                [-20, 9, 2, 10, 7],
                [4, 1, -2, 0, 3, 2],
                35,
            ),
            "noisy_room" => (
                [-38, 90, 0, 12],
                [-18, 9, 1, 9, 6],
                [-4, 0, -2, 1, 3, 2],
                40,
            ),
            _ => bail!("Unknown preset {preset}: use podcast, broadcast or noisy_room"),
        };
        let bands: Map<String, Value> = FULL_BANDS
            .iter()
            .zip(eq)
            .map(|((b, _), g)| (b.to_string(), json!(g)))
            .collect();
        let tuning = json!({
            "gate": {"enabled": true, "threshold": gate[0], "attenuation": gate[1], "attack": gate[2], "release": gate[3]},
            "compressor": {"threshold": comp[0], "ratio": comp[1], "attack": comp[2], "release": comp[3], "makeup_gain": comp[4]},
            "eq": bands,
            "deesser": deess,
        });
        self.set_mic(&tuning).await?;
        Ok(format!(
            "Applied the {preset} preset to the active mic profile"
        ))
    }

    async fn set_volume(&mut self, args: &Value) -> Result<String> {
        let serial = self.serial().await?;
        let channel = channel_arg(args)?;
        let percent = args
            .get("percent")
            .and_then(Value::as_f64)
            .ok_or_else(|| anyhow!("Missing \"percent\" (0-100)"))?
            .clamp(0.0, 100.0);
        let value = (percent / 100.0 * 255.0).round() as u64;
        self.send(&serial, json!({"SetVolume": [channel, value]}))
            .await?;
        Ok(format!("{channel} volume set to {percent:.0}%"))
    }

    async fn set_fader_mute(&mut self, args: &Value) -> Result<String> {
        let (serial, m, _) = self.mixer().await?;
        let muted = args
            .get("muted")
            .and_then(Value::as_bool)
            .ok_or_else(|| anyhow!("Missing \"muted\" (true/false)"))?;

        // Accept a fader letter or the channel that sits on it
        let wanted = str_arg(args, "fader")?;
        let fader = if ["A", "B", "C", "D"].contains(&wanted.as_str()) {
            wanted.clone()
        } else {
            ["A", "B", "C", "D"]
                .into_iter()
                .find(|f| m["fader_status"][f]["channel"] == wanted.as_str())
                .map(str::to_string)
                .ok_or_else(|| {
                    anyhow!("{wanted} is not on a fader right now; only fader channels have a hardware mute (use set_volume 0 instead)")
                })?
        };
        let state = if muted { "MutedToX" } else { "Unmuted" };
        self.send(&serial, json!({"SetFaderMuteState": [fader, state]}))
            .await?;
        Ok(format!(
            "Fader {fader} {}",
            if muted { "muted" } else { "unmuted" }
        ))
    }

    async fn set_colours(&mut self, args: &Value) -> Result<String> {
        let serial = self.serial().await?;
        let target = str_arg(args, "target")?;
        let colour = hex_arg(args, "colour")?;
        let colour2 = match args.get("colour2") {
            Some(_) => hex_arg(args, "colour2")?,
            None => "000000".to_string(),
        };

        match target.as_str() {
            "global" => {
                self.send(&serial, json!({"SetGlobalColour": colour}))
                    .await?
            }
            "accent" => {
                self.send(&serial, json!({"SetSimpleColour": ["Accent", colour]}))
                    .await?
            }
            "all_faders" => {
                self.send(&serial, json!({"SetAllFaderColours": [colour2, colour]}))
                    .await?
            }
            "A" | "B" | "C" | "D" => {
                self.send(
                    &serial,
                    json!({"SetFaderColours": [target, colour2, colour]}),
                )
                .await?
            }
            _ => bail!("Unknown target {target}: use global, accent, all_faders or a fader A-D"),
        }
        Ok(format!("Set {target} to #{colour}"))
    }
}

fn str_arg(args: &Value, key: &str) -> Result<String> {
    args.get(key)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| anyhow!("Missing \"{key}\""))
}

fn hex_arg(args: &Value, key: &str) -> Result<String> {
    let raw = str_arg(args, key)?;
    let hex = raw.trim_start_matches('#').to_uppercase();
    if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        bail!("\"{key}\" must be a hex colour like #FF2D55, got {raw}");
    }
    Ok(hex)
}

fn channel_arg(args: &Value) -> Result<String> {
    let channel = str_arg(args, "channel")?;
    CHANNELS
        .iter()
        .find(|c| c.eq_ignore_ascii_case(&channel))
        .map(|c| c.to_string())
        .ok_or_else(|| {
            anyhow!(
                "Unknown channel {channel}: use one of {}",
                CHANNELS.join(", ")
            )
        })
}

fn tools() -> Value {
    let empty = json!({"type": "object", "properties": {}});
    let name_arg = |what: &str| json!({"type": "object", "properties": {"name": {"type": "string", "description": what}}, "required": ["name"]});
    json!([
        {
            "name": "get_status",
            "description": "Read the GoXLR's current state: device, active profile and mic profile, faders and mutes, volumes (%), mic tuning (gate, compressor, EQ, de-esser), colours, and the profiles available to load.",
            "inputSchema": empty,
            "annotations": {"readOnlyHint": true},
        },
        {
            "name": "set_mic",
            "description": "Tune the microphone. Pass only what you want to change. Units are the GoXLR's own: \
    gain 0-72 dB; gate.threshold -59..0 dB, gate.attenuation 0-100 %, gate.attack/release are step indexes 0-45 (0 = 10 ms, 19 = 200 ms); \
    compressor.threshold -40..0 dB, compressor.ratio index 0-14 (0 = 1:1, 6 = 2:1, 8 = 3.2:1, 9 = 4:1, 14 = 64:1), compressor.attack index 0-19 (0 = 0 ms), \
    compressor.release index 0-19 (9 = 100 ms), compressor.makeup_gain 0..24 dB; eq gains -9..9 dB keyed by band: \
    Equalizer90Hz, Equalizer250Hz, Equalizer500Hz, Equalizer1KHz, Equalizer3KHz, Equalizer8KHz (these work on both models; the full-size GoXLR also accepts \
    Equalizer31Hz, 63Hz, 125Hz, 2KHz, 4KHz, 16KHz); deesser 0-100.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "mic_type": {"type": "string", "enum": ["Dynamic", "Condenser", "Jack"]},
                    "gain": {"type": "integer", "minimum": 0, "maximum": 72},
                    "gate": {"type": "object", "properties": {
                        "enabled": {"type": "boolean"},
                        "threshold": {"type": "integer", "minimum": -59, "maximum": 0},
                        "attenuation": {"type": "integer", "minimum": 0, "maximum": 100},
                        "attack": {"type": "integer", "minimum": 0, "maximum": 45},
                        "release": {"type": "integer", "minimum": 0, "maximum": 45}}},
                    "compressor": {"type": "object", "properties": {
                        "threshold": {"type": "integer", "minimum": -40, "maximum": 0},
                        "ratio": {"type": "integer", "minimum": 0, "maximum": 14},
                        "attack": {"type": "integer", "minimum": 0, "maximum": 19},
                        "release": {"type": "integer", "minimum": 0, "maximum": 19},
                        "makeup_gain": {"type": "integer", "minimum": 0, "maximum": 24}}},
                    "eq": {"type": "object", "additionalProperties": {"type": "integer", "minimum": -9, "maximum": 9}},
                    "deesser": {"type": "integer", "minimum": 0, "maximum": 100},
                },
            },
        },
        {
            "name": "apply_mic_preset",
            "description": "Apply one of Above GoXLR's mic presets to the active mic profile: podcast (natural, gentle gate), broadcast (radio voice, firm compression) or noisy_room (strong gate for keyboards and fans).",
            "inputSchema": {"type": "object", "properties": {"preset": {"type": "string", "enum": ["podcast", "broadcast", "noisy_room"]}}, "required": ["preset"]},
        },
        {
            "name": "set_volume",
            "description": "Set a channel's volume in percent.",
            "inputSchema": {"type": "object", "properties": {
                "channel": {"type": "string", "enum": CHANNELS},
                "percent": {"type": "number", "minimum": 0, "maximum": 100}}, "required": ["channel", "percent"]},
        },
        {
            "name": "set_fader_mute",
            "description": "Mute or unmute a fader, by letter (A-D) or by the channel currently on it. Uses the fader's own mute setting. Channels that aren't on a fader have no hardware mute: use set_volume 0.",
            "inputSchema": {"type": "object", "properties": {
                "fader": {"type": "string", "description": "A, B, C, D, or a channel name such as Music"},
                "muted": {"type": "boolean"}}, "required": ["fader", "muted"]},
        },
        {
            "name": "set_colours",
            "description": "Change the lighting. target: global (everything), accent, all_faders, or a single fader A-D. colour is a hex colour; for faders it is the top colour and colour2 (optional, default black) the bottom.",
            "inputSchema": {"type": "object", "properties": {
                "target": {"type": "string", "enum": ["global", "accent", "all_faders", "A", "B", "C", "D"]},
                "colour": {"type": "string", "description": "Hex colour, e.g. #FF2D55"},
                "colour2": {"type": "string", "description": "Fader bottom colour (hex)"}}, "required": ["target", "colour"]},
        },
        {
            "name": "load_profile",
            "description": "Load a saved main profile (routing, faders, lighting, effects). Names come from get_status.available.profiles.",
            "inputSchema": name_arg("Profile name"),
        },
        {
            "name": "load_mic_profile",
            "description": "Load a saved mic profile. Names come from get_status.available.mic_profiles.",
            "inputSchema": name_arg("Mic profile name"),
        },
        {
            "name": "load_colours_from_profile",
            "description": "Apply only the lighting from another saved profile, keeping everything else.",
            "inputSchema": name_arg("Profile name"),
        },
        {
            "name": "save",
            "description": "Save the active profile and mic profile now (the daemon also autosaves a couple of seconds after changes).",
            "inputSchema": empty,
        },
        {
            "name": "run_command",
            "description": "Advanced: send any daemon command in its JSON form, e.g. {\"SetDeeser\": 30} or {\"SetFaderMuteState\": [\"A\", \"Unmuted\"]}. See GoXLRCommand in ipc/src/lib.rs for the full list.",
            "inputSchema": {"type": "object", "properties": {"command": {"type": "object"}}, "required": ["command"]},
        },
    ])
}
