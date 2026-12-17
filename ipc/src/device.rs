use crate::{ColourWay, FirmwareSource, GoXLRCommand, LogLevel, UpdateState};
use enum_map::EnumMap;
use goxlr_types::MuteState::Unmuted;
use goxlr_types::{
    AnimationMode, Button, ButtonColourOffStyle, ChannelName, CompressorAttackTime,
    CompressorRatio, CompressorReleaseTime, DeviceType, DisplayMode, DriverInterface, EchoStyle,
    EffectBankPresets, EncoderColourTargets, EqFrequencies, FaderDisplayStyle, FaderName,
    FirmwareDetails, FirmwareVersions, GateTimes, GenderStyle, HardTuneSource, HardTuneStyle,
    InputDevice, MegaphoneStyle, MicrophoneType, MiniEqFrequencies, Mix, MuteFunction, MuteState,
    OutputDevice, PitchStyle, ReactiveMode, ReactiveSettings, ReverbStyle, RobotStyle, SampleBank,
    SampleButtons, SamplePlayOrder, SamplePlaybackMode, SamplerColourTargets, SimpleColourTargets,
    SubMixChannelName, VersionNumber, VodMode, WaterfallDirection,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DaemonStatus {
    pub config: DaemonConfig,
    pub firmware: HashMap<String, FirmwareStatus>,
    pub mixers: HashMap<String, MixerStatus>,
    pub paths: Paths,
    pub files: Files,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DaemonConfig {
    pub http_settings: HttpSettings,
    pub daemon_version: String,
    pub driver_interface: DriverDetails,
    pub latest_firmware: Option<EnumMap<DeviceType, Option<FirmwareDetails>>>,
    pub locale: Locale,
    pub activation: Activation,
    pub autostart_enabled: bool,
    pub show_tray_icon: bool,
    pub tts_enabled: Option<bool>,
    pub allow_network_access: bool,
    pub log_level: LogLevel,
    pub firmware_source: FirmwareSource,
    pub open_ui_on_launch: bool,
    pub platform: String,
    pub handle_macos_aggregates: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DriverDetails {
    pub interface: DriverInterface,
    pub version: Option<VersionNumber>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Locale {
    pub user_locale: Option<String>,
    pub system_locale: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Activation {
    pub active_path: Option<String>,
    pub app_path: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HttpSettings {
    pub enabled: bool,
    pub bind_address: String,
    pub cors_enabled: bool,
    pub port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MixerStatus {
    pub hardware: HardwareStatus,
    pub shutdown_commands: Vec<GoXLRCommand>,
    pub sleep_commands: Vec<GoXLRCommand>,
    pub wake_commands: Vec<GoXLRCommand>,
    pub fader_status: EnumMap<FaderName, FaderStatus>,
    pub mic_status: MicSettings,
    pub levels: Levels,
    pub router: EnumMap<InputDevice, EnumMap<OutputDevice, bool>>,
    pub cough_button: CoughButton,
    pub lighting: Lighting,
    pub effects: Option<Effects>,
    pub sampler: Option<Sampler>,
    pub settings: Settings,
    pub button_down: EnumMap<Button, bool>,
    pub profile_name: String,
    pub mic_profile_name: String,

    // Above: reactive lighting state, so the UI shows the real state after a reload.
    // `default` keeps older status payloads deserialising.
    #[serde(default)]
    pub reactive_lighting: ReactiveLighting,

    // Above: soundboard files currently playing (file names, no duplicates).
    #[serde(default)]
    pub soundboard_playing: Vec<String>,

    // Above: configurable long-hold button actions, and their live state.
    #[serde(default)]
    pub button_actions: ButtonActionSettings,
    #[serde(default)]
    pub fader_layer_active: bool,
    #[serde(default)]
    pub soundboard_mode_active: bool,

    // Above: profile has changes that aren't saved to disk yet, and whether
    // they're saved automatically.
    #[serde(default)]
    pub soundboard: SoundboardSettings,

    #[serde(default)]
    pub profile_dirty: bool,
    #[serde(default)]
    pub autosave: bool,
}

// ---------------------------------------------------------------------------
// Above: button actions
//
// Every part is optional and off by default: with `enabled: false` (the default)
// the GoXLR behaves exactly like upstream.
// ---------------------------------------------------------------------------

/// The physical buttons that can be given a long-hold action (all exist on the Mini).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ActionButton {
    Fader1Mute,
    Fader2Mute,
    Fader3Mute,
    Fader4Mute,
    Bleep,
    MicrophoneMute,
}

/// What a long hold does.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ButtonAction {
    #[default]
    None,
    /// Switch the faders between the normal layer and the second layer.
    ToggleFaderLayer,
    /// While on, the four fader mute buttons play the soundboard pads.
    ToggleSoundboardMode,
    /// Stop everything the soundboard is playing.
    SoundboardStop,
    /// Press a keyboard shortcut, e.g. "ctrl+shift+space".
    PressShortcut(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ButtonBinding {
    pub enabled: bool,
    pub action: ButtonAction,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FaderLayerSettings {
    /// Channels on the second layer, for faders A, B, C, D.
    pub channels: [ChannelName; 4],
    /// Fader light colour while the second layer is active ("RRGGBB").
    pub colour: String,
}

impl Default for FaderLayerSettings {
    fn default() -> Self {
        Self {
            channels: [
                ChannelName::Game,
                ChannelName::Console,
                ChannelName::Sample,
                ChannelName::LineIn,
            ],
            colour: String::from("1E90FF"),
        }
    }
}

/// Above: how one soundboard sound is shown and played.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SoundboardPad {
    /// Path relative to the samples folder, e.g. "Soundboard/Airhorn.wav".
    pub file: String,
    /// Display name (None = file name without extension).
    pub label: Option<String>,
    /// Emoji or short text shown on the pad.
    pub icon: Option<String>,
    /// Hex colour without '#'.
    pub colour: Option<String>,
    /// Playback volume, 0-100.
    pub volume: u8,
    pub hidden: bool,
}

impl Default for SoundboardPad {
    fn default() -> Self {
        Self {
            file: String::new(),
            label: None,
            icon: None,
            colour: None,
            volume: 100,
            hidden: false,
        }
    }
}

/// Above: soundboard layout. Pads are listed in display order; sound files
/// without an entry are shown after them with default settings.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SoundboardSettings {
    pub pads: Vec<SoundboardPad>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ButtonActionSettings {
    /// Master switch for everything below.
    pub enabled: bool,
    /// How long a button must be held to trigger its action, in ms.
    pub hold_ms: u16,
    /// Stop the Bleep button from bleeping (so it can be used for an action instead).
    pub bleep_disabled: bool,
    pub bindings: HashMap<ActionButton, ButtonBinding>,
    pub layer: FaderLayerSettings,
    /// Sound files (from the samples folder) for the four pads in soundboard mode.
    pub soundboard_pads: [Option<String>; 4],
}

impl Default for ButtonActionSettings {
    fn default() -> Self {
        // Suggested bindings, each still switched off until the user enables it.
        let mut bindings = HashMap::new();
        bindings.insert(
            ActionButton::Fader4Mute,
            ButtonBinding {
                enabled: false,
                action: ButtonAction::ToggleFaderLayer,
            },
        );
        bindings.insert(
            ActionButton::Bleep,
            ButtonBinding {
                enabled: false,
                action: ButtonAction::ToggleSoundboardMode,
            },
        );
        bindings.insert(
            ActionButton::MicrophoneMute,
            ButtonBinding {
                enabled: false,
                action: ButtonAction::PressShortcut(String::new()),
            },
        );

        Self {
            enabled: false,
            hold_ms: 2000,
            bleep_disabled: false,
            bindings,
            layer: FaderLayerSettings::default(),
            soundboard_pads: [None, None, None, None],
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReactiveLighting {
    pub enabled: bool,
    pub mode: ReactiveMode,
    pub settings: ReactiveSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirmwareStatus {
    pub state: UpdateState,
    pub progress: u8,
    pub error: Option<String>,
}

impl MixerStatus {
    pub fn get_fader_status(&self, fader: FaderName) -> &FaderStatus {
        &self.fader_status[fader]
    }

    pub fn get_channel_volume(&self, channel: ChannelName) -> u8 {
        self.levels.volumes[channel]
    }

    pub fn set_channel_volume(&mut self, channel: ChannelName, volume: u8) {
        self.levels.volumes[channel] = volume;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareStatus {
    pub versions: FirmwareVersions,
    pub serial_number: String,
    pub manufactured_date: String,
    pub device_type: DeviceType,
    pub colour_way: ColourWay,
    pub usb_device: UsbProductInformation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FaderStatus {
    pub channel: ChannelName,
    pub mute_type: MuteFunction,
    pub scribble: Option<Scribble>,
    pub mute_state: MuteState,
}

#[derive(Debug, Clone, Serialize, Deserialize, Copy)]
pub struct CoughButton {
    pub is_toggle: bool,
    pub mute_type: MuteFunction,
    pub state: MuteState,
}

impl Default for FaderStatus {
    fn default() -> Self {
        FaderStatus {
            channel: ChannelName::Mic,
            mute_type: MuteFunction::All,
            scribble: None,
            mute_state: Unmuted,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MicSettings {
    pub mic_type: MicrophoneType,
    pub mic_gains: EnumMap<MicrophoneType, u16>,

    pub equaliser: Equaliser,
    pub equaliser_mini: EqualiserMini,
    pub noise_gate: NoiseGate,
    pub compressor: Compressor,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Levels {
    pub submix_supported: bool,
    pub output_monitor: OutputDevice,
    pub volumes: EnumMap<ChannelName, u8>,
    pub submix: Option<Submixes>,
    pub bleep: i8,
    pub deess: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Submixes {
    pub inputs: EnumMap<SubMixChannelName, Submix>,
    pub outputs: EnumMap<OutputDevice, Mix>,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Submix {
    pub volume: u8,
    pub linked: bool,
    pub ratio: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Equaliser {
    pub gain: HashMap<EqFrequencies, i8>,
    pub frequency: HashMap<EqFrequencies, f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EqualiserMini {
    pub gain: HashMap<MiniEqFrequencies, i8>,
    pub frequency: HashMap<MiniEqFrequencies, f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoiseGate {
    pub threshold: i8,
    pub attack: GateTimes,
    pub release: GateTimes,
    pub enabled: bool,
    pub attenuation: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Compressor {
    pub threshold: i8,
    pub ratio: CompressorRatio,
    pub attack: CompressorAttackTime,
    pub release: CompressorReleaseTime,
    pub makeup_gain: i8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lighting {
    pub animation: AnimationLighting,
    pub faders: HashMap<FaderName, FaderLighting>,
    pub buttons: HashMap<Button, ButtonLighting>,
    pub simple: HashMap<SimpleColourTargets, OneColour>,
    pub sampler: HashMap<SamplerColourTargets, SamplerLighting>,
    pub encoders: HashMap<EncoderColourTargets, ThreeColours>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnimationLighting {
    pub supported: bool,
    pub mode: AnimationMode,
    pub mod1: u8,
    pub mod2: u8,
    pub waterfall_direction: WaterfallDirection,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ButtonLighting {
    pub off_style: ButtonColourOffStyle,
    pub colours: TwoColours,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SamplerLighting {
    pub off_style: ButtonColourOffStyle,
    pub colours: ThreeColours,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FaderLighting {
    pub style: FaderDisplayStyle,
    pub colours: TwoColours,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OneColour {
    pub colour_one: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TwoColours {
    pub colour_one: String,
    pub colour_two: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThreeColours {
    pub colour_one: String,
    pub colour_two: String,
    pub colour_three: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Effects {
    pub is_enabled: bool,
    pub active_preset: EffectBankPresets,
    pub preset_names: HashMap<EffectBankPresets, String>,
    pub current: ActiveEffects,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveEffects {
    pub reverb: Reverb,
    pub echo: Echo,
    pub pitch: Pitch,
    pub gender: Gender,
    pub megaphone: Megaphone,
    pub robot: Robot,
    pub hard_tune: HardTune,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reverb {
    pub style: ReverbStyle,
    pub amount: u8,
    pub decay: u16,
    pub early_level: i8,
    pub tail_level: i8,
    pub pre_delay: u8,
    pub lo_colour: i8,
    pub hi_colour: i8,
    pub hi_factor: i8,
    pub diffuse: i8,
    pub mod_speed: i8,
    pub mod_depth: i8,
    pub raw_encoder: i8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Echo {
    pub style: EchoStyle,
    pub amount: u8,
    pub feedback: u8,
    pub tempo: u16,
    pub delay_left: u16,
    pub delay_right: u16,
    pub feedback_left: u8,
    pub feedback_right: u8,
    pub feedback_xfb_l_to_r: u8,
    pub feedback_xfb_r_to_l: u8,
    pub raw_encoder: i8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pitch {
    pub style: PitchStyle,
    pub amount: i8,
    pub character: u8,
    pub raw_encoder: i8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Gender {
    pub style: GenderStyle,
    pub amount: i8,
    pub raw_encoder: i8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Megaphone {
    pub is_enabled: bool,
    pub style: MegaphoneStyle,
    pub amount: u8,
    pub post_gain: i8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Robot {
    pub is_enabled: bool,
    pub style: RobotStyle,
    pub low_gain: i8,
    pub low_freq: u8,
    pub low_width: u8,
    pub mid_gain: i8,
    pub mid_freq: u8,
    pub mid_width: u8,
    pub high_gain: i8,
    pub high_freq: u8,
    pub high_width: u8,
    pub waveform: u8,
    pub pulse_width: u8,
    pub threshold: i8,
    pub dry_mix: i8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardTune {
    pub is_enabled: bool,
    pub style: HardTuneStyle,
    pub amount: u8,
    pub rate: u8,
    pub window: u16,
    pub source: HardTuneSource,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sampler {
    pub processing_state: SampleProcessState,
    pub active_bank: SampleBank,
    pub clear_active: bool,
    pub record_buffer: u16,
    pub banks: HashMap<SampleBank, HashMap<SampleButtons, SamplerButton>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SampleProcessState {
    pub progress: Option<u8>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SamplerButton {
    pub function: SamplePlaybackMode,
    pub order: SamplePlayOrder,
    pub samples: Vec<Sample>,
    pub is_playing: bool,
    pub is_recording: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sample {
    pub name: String,
    pub start_pct: f32,
    pub stop_pct: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub display: Display,
    pub mute_hold_duration: u16,
    pub vc_mute_also_mute_cm: bool,
    pub enable_monitor_with_fx: bool,
    pub reset_sampler_on_clear: bool,
    pub lock_faders: bool,
    pub fade_duration: u32,
    pub vod_mode: VodMode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Display {
    pub gate: DisplayMode,
    pub compressor: DisplayMode,
    pub equaliser: DisplayMode,
    pub equaliser_fine: DisplayMode,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Paths {
    pub profile_directory: PathBuf,
    pub mic_profile_directory: PathBuf,
    pub samples_directory: PathBuf,
    pub presets_directory: PathBuf,
    pub icons_directory: PathBuf,
    pub logs_directory: PathBuf,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Files {
    pub profiles: Vec<String>,
    pub mic_profiles: Vec<String>,
    pub presets: Vec<String>,
    pub samples: BTreeMap<String, SampleFile>,
    pub icons: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SampleFile {
    pub name: String,
    pub gain_pct: u8,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq)]
pub struct Scribble {
    pub file_name: Option<String>,
    pub bottom_text: Option<String>,
    pub left_text: Option<String>,
    pub inverted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsbProductInformation {
    pub manufacturer_name: String,
    pub product_name: String,
    pub version: (u8, u8, u8),
    pub bus_number: u8,
    pub address: u8,
    pub identifier: Option<String>,
}
