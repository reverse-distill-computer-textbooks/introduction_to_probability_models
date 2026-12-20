"""Exact finite-horizon hitting probabilities with equiprobable edges."""
from itertools import product


def hit(edges, start, goal, horizon):
    n = len(edges)
    if not (all(type(x) is int for x in (start, goal, horizon))
            and 1 <= n <= 16 and 0 <= start < n and 0 <= goal < n and 0 <= horizon <= 30
            and all(len(row) == 2 and all(type(j) is int and 0 <= j < n for j in row)
                    for row in edges)):
        raise ValueError("need 1..16 states, two valid successors per row and horizon 0..30")
    wins = [int(i == goal) for i in range(n)]
    for step in range(1, horizon + 1):
        wins = [2**step if i == goal else wins[a] + wins[b]
                for i, (a, b) in enumerate(edges)]
    return wins[start], 2**horizon


def literal(edges, start, goal, horizon):
    successes = 0
    for trace in range(1 << horizon):
        at, seen = start, start == goal
        for k in range(horizon):
            at = edges[at][(trace >> k) & 1]
            seen |= at == goal
        successes += seen
    return successes


def main():
    fixtures = 0
    for row in product(range(3), repeat=6):
        edges = tuple(zip(row[::2], row[1::2]))
        for start, goal, h in product(range(3), range(3), range(6)):
            assert hit(edges, start, goal, h) == (literal(edges, start, goal, h), 2**h)
            fixtures += 1
    for args in [([], 0, 0, 0), ([(0, 1)], 0, 0, 0), ([(0, 0)], 0, 0, 31), ([(0, 0)], 0, 0, 1.5)]:
        try:
            hit(*args)
        except ValueError:
            continue
        raise AssertionError("accepted invalid input")
    a, b = hit([(0, 1), (0, 2), (0, 0)], 0, 2, 3)
    print(f"hitting fixtures={fixtures} example={a}/{b}")


if __name__ == "__main__":
    main()
