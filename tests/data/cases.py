"""Tries every combination with exact fractions and writes the best ones to cases.txt."""
import random
from fractions import Fraction as F

def solve(input, m, n, ref, vco, outputs):
    best, depth, any_ref, any_vco = None, 0, False, False
    for a in range(max(1, m[0]), m[1] + 1):
        if not ref[0] <= F(input, a) <= ref[1]:
            continue
        any_ref = True
        for b in range(max(1, n[0]), n[1] + 1):
            f = F(input * b, a)
            if not vco[0] <= f <= vco[1]:
                continue
            any_vco = True
            errors, chosen = [], []
            for kind, target, ppm, dividers in outputs:
                options = []
                for d in dividers:
                    if kind == 'at_most' and f / d > target:
                        continue
                    error = abs(f / d - target)
                    if kind == 'within' and error > F(target * ppm, 10**6):
                        continue
                    options.append((error, -d))
                if not options:
                    break
                errors.append(min(options)[0])
                chosen.append(-min(options)[1])
            depth = max(depth, len(chosen))
            if len(chosen) == len(outputs):
                key = (errors, a, -b)
                if best is None or key < best[0]:
                    best = (key, a, b, chosen)
    if best:
        f = F(input * best[2], best[1])
        hertz = [int(f / d + F(1, 2)) for d in [1] + best[3]]
        return 'ok ' + ' '.join(map(str, [*best[1:3], *best[3], *hertz]))
    return f'output {depth}' if any_vco else 'vco' if any_ref else 'reference'

M = 10**6
def show(kind, target, ppm, dividers):
    return f"{kind}:{target}:{ppm}:{','.join(map(str, dividers))}"

def case(out, *limits, outputs):
    fields = [str(limits[0])] + [f'{a},{b}' for a, b in limits[1:]]
    out.append(';'.join(fields + [' '.join(show(*o) for o in outputs), solve(*limits, outputs)]))

rng, out = random.Random(7), []
stm = ((2, 63), (50, 432), (M, 2 * M), (100 * M, 432 * M))
p, q = [2, 4, 6, 8], list(range(2, 16))
for crystal in (8, 12, 16, 25, 26):
    for f in (168, 84, 120, 100, 72):
        case(out, crystal * M, *stm, outputs=[('within', f * M, 0, p), ('within', 48 * M, 0, q)])
    case(out, crystal * M, *stm, outputs=[('within', 48 * M, 2500, q), ('at_most', 168 * M, 0, p)])
post = sorted({a * b for a in range(1, 8) for b in range(1, 8)})
for f in (125, 133, 48, 200, 150, 65, 270):
    case(out, 12 * M, (1, 63), (16, 320), (5 * M, 1600 * M), (750 * M, 1600 * M), outputs=[('within', f * M, 0, post)])
    case(out, 12 * M, (1, 63), (16, 320), (5 * M, 1600 * M), (750 * M, 1600 * M), outputs=[('at_most', f * M + 1234, 0, post)])
h7 = ((1, 63), (4, 512), (M, 16 * M), (192 * M, 836 * M))
music = [('within', f, 1000, list(range(1, 129))) for f in (12288000, 11289600)]
case(out, 64 * M, *h7, outputs=music)
case(out, 64 * M, *h7, outputs=music[::-1])
for _ in range(700):
    input = rng.choice([rng.randint(1, 60), rng.randint(1, 60) * 1000, rng.randint(10**6, 5 * 10**7)])
    m0, n0 = rng.randint(0, 6), rng.randint(0, 40)
    m, n = (m0, m0 + rng.randint(0, 20)), (n0, n0 + rng.randint(0, 60))
    # Most of the limits leave room for some combination.
    a, b = rng.randint(max(1, m[0]), m[1] + 1), rng.randint(max(1, n[0]), n[1] + 3)
    spread = rng.choice([1, 2, 4, 9])
    r = sorted((F(input, a) / rng.randint(1, spread), F(input, a) * rng.randint(1, spread) + 1))
    v = sorted((F(input * b, a) / rng.randint(1, spread), F(input * b, a) * rng.randint(1, spread) + 1))
    r, v = [int(x) for x in r], [int(x) for x in v]
    f = F(input * b, a)
    outputs = []
    for _ in range(rng.randint(1, 3)):
        kind = rng.choice(['within', 'at_most'])
        dividers = sorted(rng.sample(range(1, 40), rng.randint(1, 12)))
        target = max(1, int(f / rng.choice(dividers + [rng.randint(1, 60)])) + rng.choice([0, 0, 1, rng.randint(0, 99)]))
        outputs.append((kind, target, rng.choice([0, 100, 5000, 50000, 300000]) if kind == 'within' else 0, dividers))
    case(out, input, m, n, tuple(r), tuple(v), outputs=outputs)
open('cases.txt', 'w').write('\n'.join(out) + '\n')
