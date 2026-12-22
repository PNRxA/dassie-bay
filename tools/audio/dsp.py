"""Signal helpers. Everything that touches a loop is circular, so loops are seamless by construction."""
import subprocess
import wave
import zlib
from pathlib import Path

import numpy as np

SR = 44100
TAU = 2 * np.pi


def rng_for(*key):
    return np.random.default_rng(zlib.crc32("/".join(map(str, key)).encode()))


def db(x):
    return 10 ** (x / 20)


def midi_hz(m):
    return 440.0 * 2 ** ((m - 69) / 12)


def secs(s):
    return np.arange(int(s * SR)) / SR


def smooth_len(n):
    """Next length that transforms quickly (multiple of 4096 with a small cofactor)."""
    k = int(np.ceil(n / 4096))
    while True:
        r = k
        for p in (2, 3, 5, 7):
            while r % p == 0:
                r //= p
        if r == 1:
            return k * 4096
        k += 1


def shape(x, fn, circular=False):
    """Apply a zero-phase magnitude curve fn(freqs) to x (last axis is time)."""
    n = x.shape[-1]
    m = n if circular else smooth_len(n + 2048)
    return np.fft.irfft(np.fft.rfft(x, m) * fn(np.fft.rfftfreq(m, 1 / SR)), m)[..., :n]


def lowpass(fc, order=2):
    return lambda f: 1 / np.sqrt(1 + (f / fc) ** (2 * order))


def highpass(fc, order=2):
    return lambda f: 1 / np.sqrt(1 + (fc / np.maximum(f, 1e-3)) ** (2 * order))


def bandpass(fc, octaves=1.0):
    """Log-gaussian band; `octaves` is the full width at half height."""
    s = octaves / 2.355
    return lambda f: np.exp(-0.5 * (np.log2(np.maximum(f, 1e-3) / fc) / s) ** 2)


def chain(*fns):
    def f(x):
        y = 1.0
        for fn in fns:
            y = y * fn(x)
        return y
    return f


def bell(fc, gain_db, octaves):
    g = db(gain_db) - 1
    b = bandpass(fc, octaves)
    return lambda f: 1 + g * b(f)


def noise(n, rng, fn=None, circular=False):
    x = rng.standard_normal(n)
    if fn is not None:
        x = shape(x, fn, circular)
        x /= np.sqrt(np.mean(x ** 2)) + 1e-12
    return x


def env(t, attack, decay_t60, release_at=None, release=0.06):
    """Percussive envelope with a raised-cosine attack and exponential decay."""
    e = np.exp(-6.908 * t / decay_t60)
    if attack > 0:
        a = np.clip(t / attack, 0, 1)
        e = e * (0.5 - 0.5 * np.cos(np.pi * a))
    if release_at is not None:
        e = e * np.exp(-np.maximum(t - release_at, 0) / release)
    return e


def sustain_env(t, dur, attack, release):
    a = np.clip(t / attack, 0, 1)
    r = np.clip((dur + release - t) / release, 0, 1)
    return (0.5 - 0.5 * np.cos(np.pi * a)) * (0.5 - 0.5 * np.cos(np.pi * r))


def fade_edges(x, a=0.001, b=0.01):
    x = np.array(x, dtype=float)
    na, nb = max(1, int(a * SR)), max(1, int(b * SR))
    x[..., :na] *= np.linspace(0, 1, na)
    x[..., -nb:] *= 0.5 + 0.5 * np.cos(np.linspace(0, np.pi, nb))
    return x


def add_at(buf, x, i, circular=False):
    n, m = buf.shape[-1], x.shape[-1]
    if circular:
        i %= n
        done = 0
        while done < m:
            k = min(m - done, n - i)
            buf[..., i:i + k] += x[..., done:done + k]
            done += k
            i = 0
    else:
        if i < 0:
            x, i, m = x[..., -i:], 0, m + i
        k = min(m, n - i)
        if k > 0:
            buf[..., i:i + k] += x[..., :k]


def pan(x, p):
    """p in -1..1, equal power."""
    a = (p + 1) * np.pi / 4
    return np.stack([x * np.cos(a), x * np.sin(a)])


_IRS = {}


def reverb_ir(kind):
    """Diffuse stereo tails; highs die sooner than lows, onset is softened so plucks stay clear."""
    if kind in _IRS:
        return _IRS[kind]
    t60, dark, pre = {"room": (0.9, 5000, 0.008), "warm": (1.9, 3800, 0.018), "hall": (3.2, 3300, 0.028),
                      "cave": (5.0, 2600, 0.045)}[kind]
    rng = rng_for("ir", kind)
    n = int((t60 * 1.15 + pre) * SR)
    t = np.arange(n) / SR
    out = np.zeros((2, n))
    edges = [90, 250, 600, 1400, 3000, 6500]
    for lo, k in zip(edges, [0.75, 1.0, 1.0, 0.8, 0.55, 0.32]):
        for c in range(2):
            out[c] += noise(n, rng, bandpass(lo * 1.5, 1.4)) * np.exp(-6.908 * t / (t60 * k)) * lowpass(dark, 1)(lo * 1.5)
    out *= 1 - np.exp(-t / 0.012)
    for c in range(2):
        for _ in range(7):
            out[c, int(rng.uniform(0.004, 0.045) * SR)] += rng.choice([-1, 1]) * rng.uniform(1, 3)
    out = np.concatenate([np.zeros((2, int(pre * SR))), fade_edges(out, 0.0001, 0.2)], axis=1)
    out /= np.sqrt((out ** 2).sum(axis=1, keepdims=True))
    _IRS[kind] = out
    return out


def reverb(x, kind, circular=False):
    """Wet signal only. x: (n,) or (2, n)."""
    if x.ndim == 1:
        x = np.stack([x, x])
    ir = reverb_ir(kind)
    n = x.shape[1]
    m = n if circular else smooth_len(n + ir.shape[1])
    if circular and ir.shape[1] > n:
        ir = ir[:, :n]
    y = np.fft.irfft(np.fft.rfft(x, m) * np.fft.rfft(ir, m), m)[:, :n]
    # Keep some centre so mono speakers do not lose the tail.
    return y * 0.85 + y[::-1] * 0.15


def echo(x, time, feedback, tone=2500, taps=5):
    """Circular ping-pong echo, wet only, x: (2, n)."""
    out = np.zeros_like(x)
    y = x
    for k in range(1, taps + 1):
        y = shape(y, lowpass(tone, 1), True)[::-1] * feedback
        out += np.roll(y, int(k * time * SR), axis=1)
    return out


def warp(x, depth, cycles):
    """Circular time wobble: `cycles` whole periods over the loop, depth in seconds."""
    n = x.shape[-1]
    pos = np.arange(n) + depth * SR * np.sin(TAU * cycles * np.arange(n) / n)
    i = np.floor(pos).astype(int)
    f = pos - i
    a, b, c, d = (x[..., (i + k) % n] for k in (-1, 0, 1, 2))
    return b + 0.5 * f * (c - a + f * (2 * a - 5 * b + 4 * c - d + f * (3 * (b - c) + d - a)))


def chorus(x, depth=0.0022, rate=0.55, mix=0.5):
    n = x.shape[-1]
    c = max(1, round(rate * n / SR))
    wet = np.stack([warp(np.roll(x[0], int(.012 * SR)), depth, c), warp(np.roll(x[1], int(.015 * SR)), -depth, c)])
    return x * (1 - mix * 0.4) + wet * mix


# --- Loudness -------------------------------------------------------------------------------------------------------

def _k_weight(f):
    """BS.1770 K-weighting magnitude at 44.1 kHz."""
    def bq(b, a):
        z = np.exp(-1j * TAU * f / SR)
        return np.abs((b[0] + b[1] * z + b[2] * z * z) / (a[0] + a[1] * z + a[2] * z * z))
    k = np.tan(np.pi * 1681.974450955533 / SR)
    q, vh = 0.7071752369554196, 10 ** (3.999843853973347 / 20)
    vb = vh ** 0.4996667741545416
    a0 = 1 + k / q + k * k
    shelf = bq([(vh + vb * k / q + k * k) / a0, 2 * (k * k - vh) / a0, (vh - vb * k / q + k * k) / a0],
               [1, 2 * (k * k - 1) / a0, (1 - k / q + k * k) / a0])
    k = np.tan(np.pi * 38.13547087602444 / SR)
    q = 0.5003270373238773
    a0 = 1 + k / q + k * k
    return shelf * bq([1, -2, 1], [1, 2 * (k * k - 1) / a0, (1 - k / q + k * k) / a0])


def lufs(x, block=0.4, integrated=True):
    """Integrated (gated) loudness, or the loudest block when integrated=False. x: (ch, n)."""
    x = np.atleast_2d(x)
    if x.shape[0] == 1:
        x = np.repeat(x, 2, axis=0) * 0.7071  # as heard from a centred mono source at equal power
    n = int(block * SR)
    if x.shape[1] < n:
        x = np.pad(x, ((0, 0), (0, n - x.shape[1])))
    p = np.cumsum(np.pad((shape(x, _k_weight) ** 2).sum(axis=0), (1, 0)))
    i = np.arange(0, len(p) - n, max(1, n // 4))
    e = np.maximum((p[i + n] - p[i]) / n, 1e-12)
    to_l = lambda v: -0.691 + 10 * np.log10(v)
    if not integrated:
        return float(to_l(e.max()))
    e = e[to_l(e) > -70]
    if len(e) == 0:
        return -70.0
    e = e[to_l(e) > to_l(e.mean()) - 10]
    return float(to_l(e.mean()))


def glue(x, threshold_db=-14, ratio=2.0, window=0.12):
    """Gentle circular bus compression with a symmetric, zero-lag detector."""
    p = np.maximum(shape((x ** 2).mean(axis=0), lowpass(1 / window, 1), True), 1e-9)
    over = np.maximum(10 * np.log10(p) - threshold_db, 0)
    return x * db(-over * (1 - 1 / ratio))


def limit(x, ceiling=0.8):
    """Circular look-ahead limiter: minimum gain over ±4 ms, smoothed."""
    peak = np.abs(x).max(axis=0)
    g = np.minimum(1, ceiling / np.maximum(peak, 1e-9))
    if g.min() >= 1:
        return x
    w = int(0.004 * SR)
    step = 1
    m = g
    while step < w:
        s = min(step, w - step)
        m = np.minimum(np.minimum(m, np.roll(m, s)), np.roll(m, -s))
        step += s
    k = np.zeros(len(g))
    h = np.hanning(2 * w - 1)
    k[:w] = h[w - 1:]
    k[-(w - 1):] = h[:w - 1]
    return x * np.fft.irfft(np.fft.rfft(m) * np.fft.rfft(k / k.sum()), len(g))


def tape(x, drive=1.2):
    """Soft saturation with a touch of even harmonics, unity gain for small signals."""
    b = 0.06
    y = np.tanh(drive * x + b) - np.tanh(b)
    return y / (drive * (1 - np.tanh(b) ** 2))


def master(x, target, circular=True, ceiling=0.80, drive=1.1, tilt=None):
    x = shape(x, chain(highpass(32, 2), lowpass(15000, 3), *([tilt] if tilt else [])), circular)
    x = x * db(-17 - lufs(x))
    x = tape(glue(x), drive)
    for _ in range(3):
        x = limit(x * db(target - lufs(x)), ceiling)
    x -= x.mean(axis=1, keepdims=True)
    return x


# --- Files ----------------------------------------------------------------------------------------------------------

def _pcm(x, rng):
    x = np.atleast_2d(x)
    dither = rng.random(x.shape) - rng.random(x.shape)
    return np.clip(np.round(x * 32767 + dither), -32768, 32767).astype("<i2").T


def write_wav(path, x):
    x = np.atleast_2d(x)
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    # No dither on effects: their tails must reach true silence.
    pcm = np.clip(np.round(x * 32767), -32768, 32767).astype("<i2").T
    with wave.open(str(path), "wb") as w:
        w.setnchannels(x.shape[0])
        w.setsampwidth(2)
        w.setframerate(SR)
        w.writeframes(pcm.tobytes())


def write_ogg(path, x, quality=4):
    x = np.atleast_2d(x)
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "s16le", "-ar", str(SR), "-ac", str(x.shape[0]), "-i", "-",
                    "-fflags", "+bitexact", "-flags:a", "+bitexact", "-map_metadata", "-1", "-c:a", "libvorbis", "-q:a", str(quality),
                    str(path)], input=_pcm(x, rng_for("dither", path.stem)).tobytes(), check=True)


def read_audio(path):
    ch = int(subprocess.run(["ffprobe", "-v", "error", "-show_entries", "stream=channels", "-of", "csv=p=0", str(path)],
                            capture_output=True, text=True, check=True).stdout.strip().split("\n")[0])
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", str(path), "-f", "f32le", "-"], capture_output=True, check=True).stdout
    return np.frombuffer(raw, "<f4").reshape(-1, ch).T.astype(float)


# --- Pitch ----------------------------------------------------------------------------------------------------------

def pitch_track(x, lo=80, hi=1600, hop=0.01, win=0.04):
    """Frame-wise normalised autocorrelation: (times, hz, clarity 0..1, rms)."""
    w = int(win * SR)
    pos = np.arange(0, max(1, len(x) - 2 * w), int(hop * SR))
    f0, cl, rms = [], [], []
    a, b = int(SR / hi), int(SR / lo)
    for i in pos:
        s = x[i:i + 2 * w]
        if len(s) < 2 * w:
            s = np.pad(s, (0, 2 * w - len(s)))
        n = 4 * w
        c = np.fft.irfft(np.conj(np.fft.rfft(s[:w], n)) * np.fft.rfft(s, n), n)[:w]
        e = np.cumsum(np.pad(s ** 2, (1, 0)))
        r = c[:min(b, w)] / np.sqrt(e[w] * (e[w:w + min(b, w)] - e[:min(b, w)]) + 1e-12)
        k = np.arange(a, len(r) - 1)
        peaks = k[(r[k] >= r[k - 1]) & (r[k] > r[k + 1])]
        if len(peaks) == 0 or r[peaks].max() <= 0:
            f0.append(0), cl.append(0)
        else:
            top = r[peaks].max()
            p = peaks[r[peaks] > .9 * top][0]
            d = (r[p - 1] - r[p + 1]) / (2 * (r[p - 1] - 2 * r[p] + r[p + 1]) + 1e-12)
            f0.append(SR / (p + d)), cl.append(r[p])
        rms.append(np.sqrt(e[w] / w))
    return pos / SR, np.array(f0), np.array(cl), np.array(rms)
