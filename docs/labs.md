# Exact probability labs

These original examples use bounded integer arithmetic to give Python and Rust the same answer without a random seed, tolerance, or external package. Run the examples from the repository root.

## Markov-chain hitting within a deadline

[Python source](../examples/hit.py) · [Rust source](../examples/hit.rs)

A machine's diagnostic state changes at each clock tick. From each state, one fair binary choice selects one of two listed destinations. Repeating a destination makes that transition deterministic. We want the probability of seeing a specific state at least once by a deadline, including at time zero. This is not the probability of being there at the deadline.

Let $C_t(i)$ count favorable binary strings of length $t$ starting at state $i$. At the target, every string qualifies: $C_t(g)=2^t$. At another state with successors $a,b$, condition on the first bit: $C_t(i)=C_{t-1}(a)+C_{t-1}(b)$. Start with $C_0(i)=1$ exactly at the target. The algorithm takes time proportional to states × horizon, with one vector per layer. This version only supports two equiprobable listed edges per state and at most 30 ticks.

In the built-in example, the target occurs if the route uses two consecutive 1 choices by tick three, so 011, 110, and 111 succeed. Although the target's actual outgoing transitions go back to the starting state, later exits cannot undo an earlier hit.

```sh
python3 examples/hit.py
rustc --edition=2021 -D warnings examples/hit.rs -o /tmp/ross-hit
/tmp/ross-hit
```

Both programs enumerate every ordered two-successor assignment on three states, all starting and target states, and horizons zero through five. The reference plays out each bit string and tracks actual visits; it does not evaluate the recurrence.

```text
hitting fixtures=39366 example=3/8
```

## Completed-cycle renewal rewards

[Python source](../examples/renewal.py) · [Rust source](../examples/renewal.rs)

An idle workstation starts a new job immediately after completing the prior one. Each job independently selects a duration/reward pair uniformly from the same list. Credit the reward only if the job completes by the deadline. Duration and reward within one pair may be correlated; rewards may be negative.

For $m$ equally likely pairs, $S_t$ is the sum of rewards over all $m^t$ padded choice sequences of length $t$. With positive integer duration $d$, a finished first job contributes $r m^{t-1}$ and leaves a suffix that contributes $m^{d-1}S_{t-d}$. The factor $m^{d-1}$ counts unused padding choices. A job too long to finish contributes zero. The exact expectation is $S_t/m^t$; the algorithm visits the possible first outcomes at each deadline. It does not calculate a long-run average or award partial credit for the job still running.

For equal chances of $(1,2)$ and $(3,5)$, the expected reward is $98/16=6.125$ at tick four. At tick one it is exactly $1$, since only the first outcome can finish and receives reward 2 with probability one half.

```sh
python3 examples/renewal.py
rustc --edition=2021 -D warnings examples/renewal.rs -o /tmp/ross-renewal
/tmp/ross-renewal
```

Both programs compare the recurrence with literal trajectories for every ordered one-, two-, or three-pair model built from durations 1–3 and rewards −2, 0, and 3, across six deadlines. Input limits of 20 ticks, four outcomes, and absolute reward at most 10,000 keep signed 64-bit arithmetic comfortably in range.

```text
renewal fixtures=4914 example=98/16
```
