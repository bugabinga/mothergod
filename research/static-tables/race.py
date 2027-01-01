"""race.py <dir> <decode rounds> <name=encode cmd=>decode cmd>...: one process at a time, file on stdin, stdout to tmpfs."""
import os, subprocess, sys, time, resource
d, rounds, rows = sys.argv[1], int(sys.argv[2]), sys.argv[3:]
files = sorted(os.listdir(d)); T = '/dev/shm/race'; os.makedirs(T, exist_ok=True)
def run(cmd, i, o):
    with open(i, 'rb') as a, open(o, 'wb') as b:
        t = time.perf_counter(); subprocess.run(cmd.split(), stdin=a, stdout=b, check=True); return time.perf_counter() - t
for r in rows:
    name, rest = r.split('=', 1); enc, dec = rest.split('=>'); n = size = 0; te = td = 0.0; per = []
    for f in files:
        p = f'{d}/{f}'; m = os.path.getsize(p); e = run(enc, p, T + '/c'); c = os.path.getsize(T + '/c')
        x = min(run(dec, T + '/c', T + '/o') for _ in range(rounds))
        if subprocess.run(['cmp', '-s', p, T + '/o']).returncode: sys.exit(f'{name} {f}: decode differs')
        n += m; size += c; te += e; td += x; per.append(f'{f}:{c}:{e:.2f}:{x:.3f}')
    print(f'{name:<14} {size:>10} {size * 8 / n:.6f} enc {n / 1e6 / te:8.3f} dec {n / 1e6 / td:8.1f}', flush=True)
    with open('/tmp/race.log', 'a') as l: l.write(name + ' ' + ' '.join(per) + '\n')
