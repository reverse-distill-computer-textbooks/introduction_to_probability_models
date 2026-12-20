"""Exact expected reward for completed independent discrete cycles."""
from itertools import product


def renewal(outcomes, horizon):
    m = len(outcomes)
    if not (type(horizon) is int and 1 <= m <= 4 and 0 <= horizon <= 20
            and all(len(pair) == 2 and all(type(x) is int for x in pair)
                    and 1 <= pair[0] <= 100 and abs(pair[1]) <= 10_000 for pair in outcomes)):
        raise ValueError("need 1..4 outcomes, lengths 1..100, rewards ±10,000, horizon 0..20")
    total = [0]
    for t in range(1, horizon + 1):
        total.append(sum(r * m**(t - 1) + total[t - d] * m**(d - 1)
                         for d, r in outcomes if d <= t))
    return total[horizon], m**horizon


def literal(outcomes, horizon):
    reward = 0
    for trace in product(outcomes, repeat=horizon):
        elapsed = 0
        for duration, value in trace:
            elapsed += duration
            if elapsed > horizon:
                break
            reward += value
    return reward


def main():
    alphabet = tuple(product(range(1, 4), (-2, 0, 3)))
    fixtures = 0
    for count in range(1, 4):
        for outcomes in product(alphabet, repeat=count):
            for h in range(6):
                assert renewal(outcomes, h) == (literal(outcomes, h), count**h)
                fixtures += 1
    for args in [([], 0), ([(0, 1)], 3), ([(1, 10001)], 0), ([(1, 1)], 21), ([(1, 0.5)], 1)]:
        try:
            renewal(*args)
        except ValueError:
            continue
        raise AssertionError("accepted invalid input")
    a, b = renewal([(1, 2), (3, 5)], 4)
    print(f"renewal fixtures={fixtures} example={a}/{b}")


if __name__ == "__main__":
    main()
