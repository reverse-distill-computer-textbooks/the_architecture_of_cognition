"""Bounded, max-based spreading; a toy inspired by Anderson's ACT*."""
import sys

STEPS = 3


def spread(graph, seeds, steps=STEPS):
    """Take the best single path, including length zero, within steps."""
    values = list(seeds)
    for _ in range(steps):
        following = values[:]
        for u, row in enumerate(graph):
            for v, edge in enumerate(row):
                if edge:
                    following[v] = max(following[v], values[u] // 2)
        values = following
    return values


def oracle(graph, seeds, steps):
    """Enumerate bounded walks, independently of the relaxation schedule."""
    scores = [0] * len(graph)

    def visit(u, seed, hops):
        scores[u] = max(scores[u], seed // (2 ** hops))
        if hops < steps:
            for v, edge in enumerate(graph[u]):
                if edge:
                    visit(v, seed, hops + 1)

    for u, seed in enumerate(seeds):
        visit(u, seed, 0)
    return scores


def check():
    count = 0
    for mask in range(512):
        graph = [[bool(mask & (1 << (3 * u + v))) for v in range(3)] for u in range(3)]
        for seeds in ([0, 0, 0], [31, 0, 0], [0, 17, 0], [5, 0, 11]):
            for steps in range(4):
                assert spread(graph, seeds, steps) == oracle(graph, seeds, steps)
                count += 1
    print(f"{count} walk-oracle comparisons passed")


if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        check()
    elif not sys.argv[1:]:
        graph = [[False, True, True], [False, False, True], [False, False, False]]
        for seeds in ([48, 0, 0], [0, 48, 0]):
            scores = spread(graph, seeds, steps=2)
            print(f"panel={scores[0]} latch={scores[1]} gasket={scores[2]}")
    else:
        sys.exit("usage: cue_spread.py [--test]")
