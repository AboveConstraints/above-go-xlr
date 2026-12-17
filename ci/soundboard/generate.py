"""Generate the bundled Above GoXLR soundboard sounds.

Every sound is synthesised here from scratch (oscillators, noise and
envelopes), so the files are original and free to ship. Run:

    python ci/soundboard/generate.py

Output: daemon/resources/soundboard/*.wav (48 kHz, 16-bit, mono).
"""

import os
import wave

import numpy as np

SR = 48000
OUT = os.path.join(os.path.dirname(__file__), "..", "..", "daemon", "resources", "soundboard")
rng = np.random.default_rng(7)


def t(seconds):
    return np.arange(int(SR * seconds)) / SR


def env(n, attack=0.005, release=0.05, sustain=1.0):
    """Linear attack, hold, exponential-ish release."""
    e = np.full(n, sustain, dtype=np.float64)
    a = max(1, int(SR * attack))
    r = max(1, int(SR * release))
    e[:a] *= np.linspace(0, 1, a)
    if r < n:
        e[-r:] *= np.linspace(1, 0, r) ** 2
    return e


def decay(n, tau):
    return np.exp(-np.arange(n) / (SR * tau))


def saw(freq, tt):
    phase = np.cumsum(np.broadcast_to(freq, tt.shape) / SR)
    return 2 * (phase % 1) - 1


def square(freq, tt, duty=0.5):
    phase = np.cumsum(np.broadcast_to(freq, tt.shape) / SR)
    return np.where(phase % 1 < duty, 1.0, -1.0)


def sine(freq, tt):
    phase = np.cumsum(np.broadcast_to(freq, tt.shape) / SR)
    return np.sin(2 * np.pi * phase)


def noise(n):
    return rng.uniform(-1, 1, n)


def lowpass(x, cutoff):
    """One-pole low-pass, cutoff in Hz (scalar or per-sample array)."""
    cutoff = np.broadcast_to(cutoff, x.shape)
    a = 1 - np.exp(-2 * np.pi * cutoff / SR)
    y = np.empty_like(x)
    acc = 0.0
    for i in range(len(x)):
        acc += a[i] * (x[i] - acc)
        y[i] = acc
    return y


def highpass(x, cutoff):
    return x - lowpass(x, cutoff)


def pad(x, start, total):
    out = np.zeros(total)
    end = min(total, start + len(x))
    out[start:end] += x[: end - start]
    return out


def place(parts, seconds):
    total = int(SR * seconds)
    out = np.zeros(total)
    for at, sig in parts:
        out += pad(sig, int(SR * at), total)
    return out


def save(name, x, peak=0.89):
    x = np.asarray(x, dtype=np.float64)
    x = x / (np.max(np.abs(x)) + 1e-9) * peak
    # 10 ms fade at both ends so nothing clicks
    f = int(SR * 0.01)
    x[:f] *= np.linspace(0, 1, f)
    x[-f:] *= np.linspace(1, 0, f)
    data = (x * 32767).astype("<i2")
    os.makedirs(OUT, exist_ok=True)
    with wave.open(os.path.join(OUT, name + ".wav"), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(SR)
        w.writeframes(data.tobytes())
    print(f"{name}.wav  {len(x) / SR:.2f}s")


# ---------------------------------------------------------------- sounds

def airhorn():
    def blast(length):
        tt = t(length)
        vib = 1 + 0.004 * np.sin(2 * np.pi * 6 * tt)
        x = sum(saw(f * vib, tt) * g for f, g in [(440, 1), (443, 0.8), (554, 0.7), (659, 0.6), (880, 0.3)])
        x = lowpass(x, 3500)
        return x * env(len(tt), 0.01, 0.06)
    return place([(0, blast(0.18)), (0.24, blast(0.18)), (0.48, blast(0.9))], 1.45)


def rimshot():
    def tom(freq, length=0.25):
        tt = t(length)
        f = freq * (1 + 0.6 * np.exp(-tt * 30))
        return sine(f, tt) * decay(len(tt), 0.09) + 0.3 * lowpass(noise(len(tt)), 2000) * decay(len(tt), 0.02)

    def cymbal(length=1.2):
        n = int(SR * length)
        x = highpass(noise(n), 6000) + 0.4 * highpass(square(5400 + 700 * np.sin(np.arange(n) / 90), t(length)), 4000)
        return x * decay(n, 0.35) * env(n, 0.002, 0.2)
    return place([(0, tom(190)), (0.17, tom(140)), (0.36, 0.8 * tom(170)), (0.36, 0.7 * cymbal())], 1.6)


def sad_trombone():
    notes = [(0.0, 0.42, 311), (0.45, 0.42, 294), (0.9, 0.42, 277), (1.35, 1.3, 262)]
    parts = []
    for at, length, f in notes:
        tt = t(length)
        last = length > 1
        vib = 1 + (0.012 * np.sin(2 * np.pi * 5 * tt) * np.clip(tt * 2, 0, 1) if last else 0)
        x = saw(f * vib, tt) + 0.5 * saw(f * 2 * vib, tt)
        # "wah": opening filter on each note
        cutoff = 500 + 1600 * np.clip(tt / 0.2, 0, 1)
        if last:
            cutoff = cutoff * (1 - 0.5 * np.clip((tt - 0.6) / 0.7, 0, 1))
        parts.append((at, lowpass(x, cutoff) * env(len(tt), 0.03, 0.12 if not last else 0.5)))
    return place(parts, 2.8)


def applause(length=3.0):
    n = int(SR * length)
    out = np.zeros(n)
    for _ in range(2600):
        at = int(rng.uniform(0, n - 3000))
        clap_len = int(SR * rng.uniform(0.008, 0.02))
        c = noise(clap_len) * decay(clap_len, 0.004)
        out[at:at + clap_len] += c * rng.uniform(0.3, 1.0)
    out = lowpass(highpass(out, 500), 6000)
    shape = np.clip(np.arange(n) / (SR * 0.4), 0, 1) * np.clip((n - np.arange(n)) / (SR * 1.0), 0, 1)
    return out * shape


def drumroll():
    length = 2.2
    n = int(SR * length)
    out = np.zeros(n)
    hit = 0.0
    i = 0
    while hit < 1.7:
        h = int(SR * 0.06)
        s = (lowpass(noise(h), 4500) * 0.8 + sine(np.full(h, 200), t(0.06)) * 0.5) * decay(h, 0.02)
        out[int(SR * hit): int(SR * hit) + h] += s * (0.35 + 0.65 * hit / 1.7) * (1 if i % 2 else 0.85)
        hit += 0.045
        i += 1
    crash_len = n - int(SR * 1.72)
    crash = highpass(noise(crash_len), 3500) * decay(crash_len, 0.25)
    kick = sine(60 * (1 + np.exp(-t(0.4) * 20)), t(0.4)) * decay(int(SR * 0.4), 0.12)
    return out + pad(crash * 0.9, int(SR * 1.72), n) + pad(kick, int(SR * 1.72), n)


def ding():
    tt = t(1.6)
    x = sum(sine(np.full(len(tt), 1318 * r), tt) * g * decay(len(tt), d)
            for r, g, d in [(1, 1, 0.5), (2.01, 0.45, 0.3), (3.0, 0.25, 0.2), (4.2, 0.12, 0.12)])
    return place([(0, x * env(len(tt), 0.001, 0.3))], 1.6)


def buzzer():
    tt = t(0.9)
    x = square(np.full(len(tt), 110), tt) + 0.6 * square(np.full(len(tt), 116), tt)
    return lowpass(x, 1800) * env(len(tt), 0.005, 0.08)


def boom():
    tt = t(1.8)
    f = 38 + 90 * np.exp(-tt * 9)
    body = sine(f, tt) * decay(len(tt), 0.55)
    click = lowpass(noise(len(tt)), 1200) * decay(len(tt), 0.025)
    sub = np.tanh(2.2 * (body + 0.35 * click))
    return sub * env(len(tt), 0.001, 0.4)


def record_scratch():
    tt = t(0.7)
    # back-and-forth "platter" motion modulates a band of noise
    speed = np.sin(2 * np.pi * 3.2 * tt) * np.exp(-tt * 1.5)
    cutoff = 400 + 3800 * np.abs(speed)
    x = lowpass(highpass(noise(len(tt)), 300), cutoff) * (0.25 + np.abs(speed))
    tone = sine(250 + 900 * np.abs(speed), tt) * 0.25 * np.abs(speed)
    return (x + tone) * env(len(tt), 0.003, 0.08)


def tada():
    def brass(f, length):
        tt = t(length)
        x = saw(f, tt) + 0.6 * saw(f * 1.003, tt) + 0.3 * saw(f * 2, tt)
        cutoff = 900 + 2600 * np.clip(tt / 0.08, 0, 1)
        return lowpass(x, cutoff) * env(len(tt), 0.02, 0.25)
    chord = [523, 659, 784, 1047]
    parts = [(0.0, brass(392, 0.14)), (0.16, brass(523, 0.14))]
    parts += [(0.34, 0.8 * brass(f, 1.3)) for f in chord]
    return place(parts, 1.8)


def countdown():
    def beep(f, length):
        tt = t(length)
        return sine(np.full(len(tt), f), tt) * env(len(tt), 0.004, 0.03)
    return place([(0, beep(880, 0.16)), (1.0, beep(880, 0.16)), (2.0, beep(880, 0.16)), (3.0, beep(1760, 0.7))], 3.8)


def laser():
    tt = t(0.45)
    f = 2600 * np.exp(-tt * 9) + 180
    x = square(f, tt, 0.3) * 0.6 + sine(f * 0.5, tt) * 0.5
    return lowpass(x, 6000) * env(len(tt), 0.002, 0.1)


def crickets():
    length = 3.0
    n = int(SR * length)
    out = np.zeros(n)
    for start in np.arange(0.1, length - 0.3, 0.62):
        for k in range(3):
            chirp_len = int(SR * 0.03)
            tt = t(0.03)
            c = sine(np.full(chirp_len, 4400), tt) * np.sin(np.pi * np.arange(chirp_len) / chirp_len)
            at = int(SR * (start + k * 0.045 + rng.uniform(-0.004, 0.004)))
            out[at:at + chirp_len] += c
    return out * (0.9 + 0.1 * np.sin(np.arange(n) / SR * 0.7))


def bonk():
    tt = t(0.4)
    f = 520 * (1 + 0.5 * np.exp(-tt * 60))
    x = sine(f, tt) * decay(len(tt), 0.06) + 0.5 * sine(f * 2.76, tt) * decay(len(tt), 0.03)
    hit = lowpass(noise(len(tt)), 3000) * decay(len(tt), 0.004)
    return x + 0.6 * hit


def whoosh():
    length = 0.9
    tt = t(length)
    shape = np.sin(np.pi * np.clip(tt / length, 0, 1)) ** 2
    cutoff = 300 + 3500 * shape
    return lowpass(highpass(noise(len(tt)), 150), cutoff) * shape


SOUNDS = {
    "Airhorn": airhorn,
    "Rimshot": rimshot,
    "Sad Trombone": sad_trombone,
    "Applause": applause,
    "Drumroll": drumroll,
    "Ding": ding,
    "Buzzer": buzzer,
    "Boom": boom,
    "Record Scratch": record_scratch,
    "Ta-Da": tada,
    "Countdown": countdown,
    "Laser": laser,
    "Crickets": crickets,
    "Bonk": bonk,
    "Whoosh": whoosh,
}

if __name__ == "__main__":
    for name, make in SOUNDS.items():
        save(name, make())
