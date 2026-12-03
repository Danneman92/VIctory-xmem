#!/usr/bin/env python3
"""Works out the layout of the audio DSP's impulse responses from the dumps
`VICTORY_DSP_DUMP=1` writes to local/dsp (crates/victory-hle/src/modules/dsp.rs).

    python3 tools/dsp-ir.py [dir-or-files...] [--wav out-dir]

Each dump is named `<kind>-o<options>-f<frames>-c<channels>-n<floats>-<hash>.<when>.f32`
and holds the raw floats the title handed in. For each one this prints:

* time domain: where the peak is and how the energy falls off, as an impulse
  response recorded or designed in time would;
* partitioned frequency domain: for each guessed layout (partition length,
  complex values interleaved or split, the Nyquist bin packed into bin 0's
  imaginary part or not), the inverse FFT of every partition, and the part of
  the energy that lands in the half of the block that should be zeros for a
  uniformly partitioned overlap-save convolution. A layout near 0 there is
  the one; one near 0.5 is not.

With --wav, the best reading of each dump is written as a 48 kHz WAV to listen
to (a radio or phone speaker should sound like a short, band-limited click).
"""

import re
import sys
import wave
from pathlib import Path

import numpy as np

NAME = re.compile(r"(\d+)-o(\d+)-f(\d+)-c(\d+)-n(\d+)-([0-9a-f]{16})\.(\w+)\.f32$")


def time_domain(x):
    e = x.astype(np.float64) ** 2
    total = e.sum() or 1.0
    n = len(x)
    tenth = max(n // 10, 1)
    return {
        "peak_at": int(np.argmax(np.abs(x))),
        "first_tenth": e[:tenth].sum() / total,
        "last_tenth": e[-tenth:].sum() / total,
    }


def spectra(part, layout, fft):
    """The complex half spectrum of one partition, as `layout` reads it."""
    bins = fft // 2
    if layout == "interleaved":
        z = part[0::2] + 1j * part[1::2]
    elif layout == "split":
        z = part[: len(part) // 2] + 1j * part[len(part) // 2 :]
    else:
        raise ValueError(layout)
    if len(z) == bins:
        # Packed: bin 0's imaginary part carries the Nyquist bin.
        full = np.empty(bins + 1, complex)
        full[0] = z[0].real
        full[bins] = z[0].imag
        full[1:bins] = z[1:]
        return full
    return z[: bins + 1]


def partitioned(x, frames, channels):
    """Every guessed layout: (zero-half energy share, which half, reconstruction)."""
    results = []
    for fft in (frames, 2 * frames, 4 * frames):
        for packed in (True, False):
            length = fft if packed else fft + 2
            if len(x) % (length * channels):
                continue
            for layout in ("interleaved", "split"):
                parts = x.reshape(-1, length).astype(np.float64)
                blocks = np.array([np.fft.irfft(spectra(p, layout, fft), fft) for p in parts])
                e = blocks**2
                total = e.sum() or 1.0
                half = fft // 2
                first, second = e[:, :half].sum() / total, e[:, half:].sum() / total
                zero_half, keep = (second, "first") if second < first else (first, "second")
                kept = blocks[:, :half] if keep == "first" else blocks[:, half:]
                results.append(
                    (round(zero_half, 3), fft != 2 * frames,
                     f"fft {fft} {'packed' if packed else 'n/2+1 bins'} {layout}, data in {keep} half", kept.ravel())
                )
    # Ties go to an FFT of two blocks, overlap-save's usual size.
    return [(share, what, kept) for share, _, what, kept in sorted(results, key=lambda r: r[:2])]


def write_wav(path, x):
    peak = np.abs(x).max() or 1.0
    pcm = (x / peak * 32000).astype("<i2")
    with wave.open(str(path), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(48000)
        w.writeframes(pcm.tobytes())


def main(argv):
    wav = None
    if "--wav" in argv:
        i = argv.index("--wav")
        wav = Path(argv[i + 1])
        wav.mkdir(parents=True, exist_ok=True)
        argv = argv[:i] + argv[i + 2 :]
    paths = []
    for arg in argv or ["local/dsp"]:
        p = Path(arg)
        paths += sorted(p.glob("*.f32")) if p.is_dir() else [p]
    if not paths:
        sys.exit("no dumps: play with `./run.sh play VICTORY_DSP_DUMP=1` first")
    for path in paths:
        m = NAME.search(path.name)
        if not m:
            print(f"{path.name}: not a dump name, skipped")
            continue
        kind, options, frames, channels, floats, h, when = m.groups()
        frames, channels = int(frames), int(channels)
        x = np.fromfile(path, "<f4")
        print(f"\n{path.name}")
        print(
            f"  kind {kind} options {options} frames {frames} channels {channels} floats {len(x)}"
            f" ({len(x) / max(frames * channels, 1):.2f} blocks), peak {np.abs(x).max():.4g},"
            f" rms {np.sqrt(np.mean(x.astype(np.float64) ** 2)):.4g}, non-finite {np.count_nonzero(~np.isfinite(x))}"
        )
        if not np.all(np.isfinite(x)):
            continue
        t = time_domain(x)
        print(
            f"  as time: peak at {t['peak_at']}, energy in first tenth {t['first_tenth']:.3f}, last tenth {t['last_tenth']:.3f}"
        )
        guesses = partitioned(x, frames, channels)
        for share, what, _ in guesses[:4]:
            print(f"  as spectra: {share:.4f} of the energy in the zero half  ({what})")
        if wav:
            best = guesses[0] if guesses and guesses[0][0] < 0.05 else (None, "time", x)
            out = wav / f"{path.stem}.{best[1].split(',')[0].replace(' ', '_')}.wav"
            write_wav(out, best[2])
            print(f"  wrote {out}")


if __name__ == "__main__":
    main(sys.argv[1:])
