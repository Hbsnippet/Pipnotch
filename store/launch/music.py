"""Cuts the owner's song to the film -> assets/sound.wav (48 kHz stereo) + assets/bars.json (the bars in the picture).   python3 music.py [song file]
The song is NOT in git (it is somebody else's music and this repo is public): put it at assets/music.mp4 first.
It is ONE unbroken piece, nothing skipped or mixed in: a singer comes in after the drop and every possible join would cut a word."""
import subprocess, sys, os, wave, json, numpy as np
os.chdir(os.path.dirname(os.path.abspath(__file__)))
SONG = sys.argv[1] if len(sys.argv) > 1 else 'assets/music.mp4'
if not os.path.exists(SONG): sys.exit(f'No song at {SONG}. Put the owner\'s track there (it is kept out of git on purpose).')
R, FPS, FR = 48000, 60, 1090; DUR = FR / FPS
# Measured from the song: one kick every 0.44153 s (135.9 BPM), the drop at 14.0706 s. The film has it at DROP, so the first frame is a kick too
# and the last kick plays 0.5 s before the end. film.js uses the same BEAT and DROP.
BEAT, SONG_DROP, DROP = .44153, 14.0706, 3.1
START = SONG_DROP - DROP
a = np.frombuffer(subprocess.run(['ffmpeg', '-v', 'error', '-i', SONG, '-vn', '-ac', '2', '-ar', str(R), '-f', 'f32le', '-'], capture_output=True, check=True).stdout, np.float32).reshape(-1, 2).astype(float)
N = round(DUR * R); i0 = round(START * R); out = a[i0:i0 + N].copy(); assert len(out) == N, 'the song file is too short'
t = np.arange(N) / R; last = DROP + 34 * BEAT - .012       # one more kick would start here, 60 ms before the end: be silent by then
out *= np.minimum(1, t / .004)[:, None]                    # no click at the start
out *= np.cos(np.clip((t - (last - .30)) / .30, 0, 1) * np.pi / 2)[:, None] ** 1.5
# The song is mastered past full scale. Only turned down (no squashing) until the true peak is safe for MP4 sound.
m = subprocess.run(['ffmpeg', '-f', 'f32le', '-ar', str(R), '-ac', '2', '-i', '-', '-af', 'ebur128=peak=true', '-f', 'null', '-'], input=out.astype('<f4').tobytes(), capture_output=True).stderr.decode()
gain = -1.8 - float(m.rsplit('Peak:', 1)[1].split()[0]); out *= 10 ** (gain / 20)
with wave.open('assets/sound.wav', 'wb') as w: w.setnchannels(2); w.setsampwidth(2); w.setframerate(R); w.writeframes((np.clip(out, -1, 1) * 32767).round().astype('<i2').tobytes())
# 48 bars per frame, 0-99: real loudness of the song from 60 Hz to 9 kHz, each bar against its own quiet and loud moments.
n, B = 4096, 48; mono = np.pad(out.mean(1), (n // 2, n)); f = np.fft.rfftfreq(n, 1 / R); e = np.geomspace(60, 9000, B + 1); win = np.hanning(n)
S = np.array([np.abs(np.fft.rfft(mono[int(k * R / FPS):][:n] * win)) for k in range(FR)])
V = np.array([S[:, np.unique(np.clip(np.searchsorted(f, [lo, hi]), 1, len(f) - 1))[0]:max(np.searchsorted(f, hi), np.searchsorted(f, lo) + 1)].max(1) for lo, hi in zip(e, e[1:])]).T
V = 20 * np.log10(V + 1e-6); lo, hi = np.percentile(V, 12, axis=0), np.percentile(V, 99, axis=0); V = np.clip((V - lo) / (hi - lo), 0, 1)
for k in range(1, FR): V[k] = np.maximum(V[k], V[k - 1] - .07)      # bars fall slowly, like on a real player
json.dump((V * 99).round().astype(int).tolist(), open('assets/bars.json', 'w'), separators=(',', ':'))
print(f'assets/sound.wav {DUR:.3f} s, song {START:.3f}-{START + DUR:.3f} s, turned down {-gain:.1f} dB')
