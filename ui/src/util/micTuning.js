// Above: mic presets and plain-language "quick tune" controls.
//
// Values use the GoXLR's own units: gate/compressor times and ratios are step
// indexes (see types/src/lib.rs GateTimes, CompressorRatio, ...), EQ is in dB on
// the Mini's six bands and is spread over the full-size GoXLR's ten bands.

import {store} from "@/store";
import {websocket} from "@/util/sockets";
import {isDeviceMini} from "@/util/util";
import {EqFreqs, EqMiniFreqs} from "@/util/mixerMapping";

// Mini band -> full-size bands it covers
const FULL_BANDS = {
    Equalizer90Hz: ["Equalizer31Hz", "Equalizer63Hz", "Equalizer125Hz"],
    Equalizer250Hz: ["Equalizer250Hz"],
    Equalizer500Hz: ["Equalizer500Hz"],
    Equalizer1KHz: ["Equalizer1KHz", "Equalizer2KHz"],
    Equalizer3KHz: ["Equalizer4KHz"],
    Equalizer8KHz: ["Equalizer8KHz", "Equalizer16KHz"],
};

const eq = (b90, b250, b500, b1k, b3k, b8k) => ({
    Equalizer90Hz: b90, Equalizer250Hz: b250, Equalizer500Hz: b500,
    Equalizer1KHz: b1k, Equalizer3KHz: b3k, Equalizer8KHz: b8k,
});

export const MIC_PRESETS = [
    {
        // Natural and open: gentle gate, light compression, rumble trimmed
        id: "podcast",
        gate: {threshold: -55, attenuation: 40, attack: 1, release: 19, enabled: true},
        compressor: {threshold: -16, ratio: 6, attack: 4, release: 11, makeup_gain: 3},
        eq: eq(-2, 1, -1, 0, 2, 1),
        deess: 30,
    },
    {
        // Radio voice: full low end, forward presence, firm compression
        id: "broadcast",
        gate: {threshold: -42, attenuation: 70, attack: 0, release: 15, enabled: true},
        compressor: {threshold: -20, ratio: 9, attack: 2, release: 10, makeup_gain: 7},
        eq: eq(4, 1, -2, 0, 3, 2),
        deess: 35,
    },
    {
        // Noisy room / loud keyboard: strong gate, tight lows, clear mids
        id: "streaming",
        gate: {threshold: -38, attenuation: 90, attack: 0, release: 12, enabled: true},
        compressor: {threshold: -18, ratio: 9, attack: 1, release: 9, makeup_gain: 6},
        eq: eq(-4, 0, -2, 1, 3, 2),
        deess: 40,
    },
];

function send(command) {
    return websocket.send_command(store.getActiveSerial(), command);
}

// Current state in preset form (EQ always in Mini bands)
export function currentTuning() {
    const device = store.getActiveDevice();
    const mic = device.mic_status;
    let bands;
    if (isDeviceMini()) {
        bands = {...mic.equaliser_mini.gain};
    } else {
        bands = {};
        for (const [mini, full] of Object.entries(FULL_BANDS)) {
            const values = full.map(f => mic.equaliser.gain[f]);
            bands[mini] = Math.round(values.reduce((a, b) => a + b, 0) / values.length);
        }
    }
    return {
        mic: {type: mic.mic_type, gain: mic.mic_gains[mic.mic_type]},
        gate: {...mic.noise_gate},
        compressor: {...mic.compressor},
        eq: bands,
        deess: device.levels.deess,
    };
}

export function matchesPreset(preset, tuning = currentTuning()) {
    const same = (a, b) => Object.keys(a).every(k => a[k] === b[k]);
    return same(preset.gate, tuning.gate)
        && same(preset.compressor, tuning.compressor)
        && same(preset.eq, tuning.eq)
        && preset.deess === tuning.deess
        && (!preset.mic || (preset.mic.type === tuning.mic.type && preset.mic.gain === tuning.mic.gain));
}

// Apply any subset of a tuning, updating the local store straight away so the
// faders move without waiting for the next status patch.
export function applyTuning(t) {
    const device = store.getActiveDevice();
    const mic = device.mic_status;

    if (t.mic) {
        send({SetMicrophoneType: t.mic.type});
        send({SetMicrophoneGain: [t.mic.type, t.mic.gain]});
        mic.mic_type = t.mic.type;
        mic.mic_gains[t.mic.type] = t.mic.gain;
    }

    if (t.gate) {
        const g = t.gate;
        const map = {threshold: "SetGateThreshold", attenuation: "SetGateAttenuation", attack: "SetGateAttack",
            release: "SetGateRelease", enabled: "SetGateActive"};
        for (const [key, command] of Object.entries(map)) {
            if (g[key] !== undefined && g[key] !== mic.noise_gate[key]) {
                send({[command]: g[key]});
                mic.noise_gate[key] = g[key];
            }
        }
    }

    if (t.compressor) {
        const c = t.compressor;
        const map = {threshold: "SetCompressorThreshold", ratio: "SetCompressorRatio", attack: "SetCompressorAttack",
            release: "SetCompressorReleaseTime", makeup_gain: "SetCompressorMakeupGain"};
        for (const [key, command] of Object.entries(map)) {
            if (c[key] !== undefined && c[key] !== mic.compressor[key]) {
                send({[command]: c[key]});
                mic.compressor[key] = c[key];
            }
        }
    }

    if (t.eq) {
        for (const [band, gain] of Object.entries(t.eq)) {
            if (isDeviceMini()) {
                if (mic.equaliser_mini.gain[band] !== gain) {
                    send({SetEqMiniGain: [band, gain]});
                    mic.equaliser_mini.gain[band] = gain;
                }
            } else {
                for (const full of FULL_BANDS[band]) {
                    if (mic.equaliser.gain[full] !== gain) {
                        send({SetEqGain: [full, gain]});
                        mic.equaliser.gain[full] = gain;
                    }
                }
            }
        }
    }

    if (t.deess !== undefined && t.deess !== device.levels.deess) {
        send({SetDeeser: t.deess});
        device.levels.deess = t.deess;
    }
}

const clamp = (v, lo, hi) => Math.min(hi, Math.max(lo, v));
const lerp = (a, b, p) => a + (b - a) * p;

// Plain-language controls, 0-100. Each maps to several real settings, and can be
// read back from the current settings so the slider shows where things are.
export const QUICK_CONTROLS = [
    {
        id: "noise",
        to: p => ({gate: {
            enabled: p > 0,
            threshold: Math.round(lerp(-60, -30, p / 100)),
            attenuation: Math.round(lerp(30, 100, p / 100)),
        }}),
        from: t => t.gate.enabled ? clamp(Math.round((t.gate.threshold + 60) / 30 * 100), 0, 100) : 0,
    },
    {
        id: "warmth",
        to: p => {
            const bass = Math.round(lerp(-6, 6, p / 100));
            return {eq: {Equalizer90Hz: bass, Equalizer250Hz: Math.round(bass * 0.6)}};
        },
        from: t => clamp(Math.round((t.eq.Equalizer90Hz + 6) / 12 * 100), 0, 100),
    },
    {
        id: "clarity",
        to: p => {
            const high = Math.round(lerp(-4, 6, p / 100));
            return {eq: {
                Equalizer3KHz: high,
                Equalizer8KHz: Math.round(high * 0.7),
                Equalizer500Hz: Math.round(lerp(1, -3, p / 100)),
            }};
        },
        from: t => clamp(Math.round((t.eq.Equalizer3KHz + 4) / 10 * 100), 0, 100),
    },
    {
        id: "evenness",
        to: p => {
            const threshold = Math.round(lerp(0, -28, p / 100));
            return {compressor: {
                threshold,
                ratio: Math.round(lerp(3, 10, p / 100)),
                makeup_gain: Math.round(-threshold * 0.35),
            }};
        },
        from: t => clamp(Math.round(t.compressor.threshold / -28 * 100), 0, 100),
    },
    {
        id: "sibilance",
        to: p => ({deess: Math.round(p)}),
        from: t => clamp(t.deess, 0, 100),
    },
];

// "Custom": the user's own settings, remembered before a preset replaces them
const CUSTOM_KEY = "above.micCustom";

export function saveCustomTuning(tuning = currentTuning()) {
    localStorage.setItem(CUSTOM_KEY, JSON.stringify(tuning));
}

export function loadCustomTuning() {
    try {
        return JSON.parse(localStorage.getItem(CUSTOM_KEY));
    } catch {
        return null;
    }
}
