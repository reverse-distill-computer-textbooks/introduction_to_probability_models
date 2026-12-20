# Model-selection review

These are independent checks, not answers to the book's exercise set.

## Inspection bias

**Question.** A device runs in alternating cycles of length one or five hours, each drawn with equal probability independently at each renewal. Is a randomly sampled time equally likely to lie in either kind of cycle?

**Answer.** No. In many cycles, the two types contribute time in the ratio $1:5$. A time sample lies in a five-hour cycle with limiting probability $5/6$ under appropriate long-run sampling. A sample taken only at renewal instants instead sees the ordinary cycle law. The sample protocol belongs in the model.

## Mixing and convergence

**Question.** A chain flips between states A and B deterministically. Is the vector $(1/2,1/2)$ stationary? Does the distribution from A converge to it?

**Answer.** Yes to stationarity because multiplying by the transition matrix just swaps equal weights. No to fixed-time convergence from A because the point mass alternates forever. The empirical proportion of time in A still tends to $1/2$. These claims concern different limits.

## Average load versus service levels

**Question.** Two workloads have the same mean service time and arrival rate. Is their mean wait in a stable single-server queue necessarily the same?

**Answer.** Not even with Poisson arrivals and FIFO. The M/G/1 mean queueing delay depends on $E[S^2]$, not just $E[S]$. The large jobs contribute residual work over more observation times; deterministic service and bursty service can have the same utilization but very different delays.

## Check the simulation against the target

**Question.** Five long runs of a rare-event simulator produce zero failures. Did the system pass a reliability requirement?

**Answer.** The point estimate is zero but cannot certify a nonzero failure-probability threshold. Check the number of effectively independent trials, the exposure/horizon, and a one-sided interval. For genuinely independent Bernoulli trials, observing zero failures in $n$ trials gives the exact one-sided 95% upper bound $1-0.05^{1/n}$, not zero.

## Try next

Change one assumption in the [labs](labs.md), such as making renewal cycles depend on the prior cycle. Predict which recurrence fails before touching the code. Use exhaustion on a tiny model to check the change.
