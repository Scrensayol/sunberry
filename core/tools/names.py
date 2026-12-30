# names.py PROJECTS LUAUC DC: writes core/src/names.bin, what people call their variables (see guess.rs)
#
# PROJECTS: a folder with a folder for each project, named owner__project, of Luau source. LUAUC compiles
# one file (`luauc 2 in.luau out.luauc 1`: with debug names, -O1); DC is this crate's example dc, which with
# SUNBERRY_LEARN set lists every variable the bytecode names, and the clues about it.
#
# names.bin only has counts: which names come with a clue, in how large a part of the variables that
# have it. A clue or a name counts at most three times for one owner, and only if three owners have it.
import collections, hashlib, os, re, struct, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor

MOST, OWNERS, DOUBT, LEAST = 3, 3, 3.0, 0.02
canon = lambda n: n.replace('_', '').lower()


def files(projects):
    seen = set()
    for project in sorted(os.listdir(projects)):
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


def variables(projects, luauc, dc):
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
        for owner, text in pool.map(learn, enumerate(files(projects))):
            for line in text.splitlines():
                row = line.split('\t')
                if len(row) >= 5 and row[2] in ('p', 'v') and row[0] not in ('_', 'self', '_self', '__'):
                    yield owner, row[0], row[4:]


def fnv(text):
    h = 0xcbf29ce484222325
    for b in text.encode():
        h = (h ^ b) * 0x100000001b3 & 2**64 - 1
    return h & 2**32 - 1


def main():
    counts, totals = collections.defaultdict(collections.Counter), collections.Counter()
    owners, per = collections.defaultdict(set), collections.Counter()
    spelled, rules = collections.defaultdict(collections.Counter), collections.defaultdict(lambda: [0, 0])
    for owner, name, clues in variables(*sys.argv[1:4]):
        plain = canon(name)
        spelled[plain][name] += 1
        for clue in clues:
            if clue.startswith('r:') and '=' in clue:
                rule, _, made = clue.rpartition('=')
                if per[owner, rule] < 200:
                    per[owner, rule] += 1
                    rules[rule][0] += canon(made) == plain
                    rules[rule][1] += 1
            elif per[owner, clue, plain] < MOST:
                per[owner, clue, plain] += 1
                counts[clue][plain] += 1
                totals[clue] += 1
                owners[clue, plain].add(owner)
    # (a single letter says nothing, but for the few everyone reads right)
    fine = lambda n: n in 'ijkvxyzabt' if len(n) == 1 else n and not re.search(r'[a-z]\d+$', n) and len(n) <= 32
    keywords = 'and break do else elseif end false for function if in local nil not or repeat return then true until while'.split()
    table, names = {}, {}
    for clue, found in counts.items():
        out = []
        for name, n in sorted(found.items(), key=lambda e: (-e[1], e[0]))[:12]:
            share = n / (totals[clue] + DOUBT)
            if share >= LEAST and len(owners[clue, name]) >= OWNERS and fine(name) and name not in keywords:
                out.append((name, share))
        if out:
            table[fnv(clue)] = [(names.setdefault(n, len(names)), s) for n, s in out]
    for rule, (right, all) in rules.items():
        if all >= 8 and right / (all + 4) >= 0.004:
            table[fnv(rule)] = [(0xffff, right / (all + 4))]
    spelling = lambda n: min(spelled[n].items(), key=lambda e: (-e[1], e[0]))[0].lstrip('_')
    out, starts, entries = sorted(table), [0], b''
    for clue in out:
        for name, share in table[clue]:
            entries += struct.pack('<HB', name, max(1, min(250, round(share * 255))))
        starts.append(len(entries) // 3)
    data = struct.pack('<II', len(out), len(entries) // 3) + struct.pack(f'<{len(out)}I', *out) + struct.pack(f'<{len(starts)}I', *starts) + entries
    data += '\n'.join(spelling(n) for n in names).encode()
    open(os.path.join(os.path.dirname(__file__), '../src/names.bin'), 'wb').write(data)
    print(f'{sum(totals.values())} clues counted; {len(out)} kept, {len(entries) // 3} entries, {len(names)} names, {len(data)} bytes')


main()
