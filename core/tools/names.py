# names.py PROJECTS LUAUC DC WEIGH [learn | score]: writes core/src/names.bin, what people call their
# variables (see guess.rs)
#
# PROJECTS: a folder with a folder for each project, named owner__project, of Luau source. LUAUC compiles
# one file (`luauc 2 in.luau out.luauc 1`: with debug names, -O1). DC and WEIGH are this crate's examples
# dc, which with SUNBERRY_LEARN set lists every variable the bytecode names and the clues about it, and
# weigh_names, which works out what they are worth.
#
# To see how good it is: `learn` leaves out one in eight owners, and `score`, with DC built again, says how
# the names it gives their variables compare with the real ones.
import collections, hashlib, os, re, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor

canon = lambda n: n.replace('_', '').lower()


held = lambda project: fnv(project.split('__')[0]) % 8 == 0


def files(projects, only):
    seen = set()
    for project in sorted(p for p in os.listdir(projects) if only is None or held(p) == only):
        for folder, _, names in sorted(os.walk(f'{projects}/{project}')):
            for name in sorted(names):
                path = f'{folder}/{name}'
                if not name.endswith(('.lua', '.luau')) or name.endswith('.d.luau') or os.path.islink(path):
                    continue
                data = open(path, 'rb').read()
                same = hashlib.md5(b''.join(data.split())).digest()
                if not 80 <= len(data) <= 400000 or same in seen or max(map(len, data.split(b'\n'))) > 4000:
                    continue
                seen.add(same)
                # (decompiled, minified or obfuscated code has no names to learn from)
                locals = re.findall(rb'\blocal (?:function )?(\w+)', data)
                nameless = rb'[a-zA-Z]?_?\d*|[vuplaV]+_?\d+(_\w*)?|[Il1O0]{4,}|_0x\w+|\w*?_upvr\d*|v_u_\d+|\w{24,}'
                if len(locals) < 4 or sum(re.fullmatch(nameless, l) is not None for l in locals) <= len(locals) * .3:
                    yield project.split('__')[0], path


def variables(projects, luauc, dc, only):
    env = dict(os.environ, RAYON_NUM_THREADS='1', SUNBERRY_LEARN='1')
    with tempfile.TemporaryDirectory(dir=os.environ.get('TMPDIR')) as tmp, ThreadPoolExecutor() as pool:
        def learn(job):
            i, (owner, path) = job
            out = f'{tmp}/{i}'
            try:
                if subprocess.run([luauc, '2', path, out, '1'], capture_output=True, timeout=30).returncode:
                    return owner, ''
                run = subprocess.run([dc, out], capture_output=True, env=env, timeout=30)
                return owner, '' if run.returncode else run.stdout.decode('utf8', 'replace')
            except subprocess.TimeoutExpired:
                return owner, ''
            finally:
                if os.path.exists(out):
                    os.remove(out)
        for owner, text in pool.map(learn, enumerate(files(projects, only))):
            for line in text.splitlines():
                row = line.split('\t')
                if len(row) >= 6 and row[2] in ('p', 'v') and row[0] not in ('_', 'self', '_self', '__'):
                    yield owner, row[0], row[1], row[2], row[4], row[5:]


def fnv(text):
    h = 0xcbf29ce484222325
    for b in text.encode():
        h = (h ^ b) * 0x100000001b3 & 2**64 - 1
    return h & 2**32 - 1


def words(name):
    return {w.lower() for w in re.findall(r'[A-Z]+(?![a-z])|[A-Z]?[a-z]+', name)}


def close(a, b):
    a, b = sorted((canon(a), canon(b)), key=len), (words(a), words(b))
    return a[0] == a[1] or len(a[0]) >= 3 and a[0] in a[1] or any(len(w) > 2 for w in b[0] & b[1])


def score():
    count = collections.defaultdict(lambda: [0] * 7)
    for _, name, before, kind, now, _ in variables(*sys.argv[1:4], True):
        c = count[kind]
        c[0] += 1
        for i, guess in (1, before), (4, now):
            c[i] += guess != '-'
            c[i + 1] += canon(guess) == canon(name)
            c[i + 2] += guess != '-' and close(guess, name)
    for kind, (n, *c) in sorted(count.items()):
        say = lambda c: f'{100 * c[0] / n:.1f}% named, of those {100 * c[1] / c[0]:.1f}% right and {100 * c[2] / c[0]:.1f}% close'
        print({'p': 'parameters', 'v': 'locals'}[kind], n, '| by rules:', say(c[:3]), '| with names.bin:', say(c[3:]))


def main():
    here = os.path.dirname(os.path.abspath(__file__))
    weigh = subprocess.Popen([sys.argv[4], f'{here}/../src/names.bin'], stdin=subprocess.PIPE)
    for owner, name, before, kind, _, clues in variables(*sys.argv[1:4], False if sys.argv[5:] == ['learn'] else None):
        weigh.stdin.write('\t'.join([owner, name, before, kind, *clues, 'P' if kind == 'p' else 'V', '\n']).encode())
    weigh.stdin.close()
    sys.exit(weigh.wait())


score() if sys.argv[5:] == ['score'] else main()
