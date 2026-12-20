# How to use this guide

These original notes follow Sheldon M. Ross’s *Introduction to Probability Models*, tenth print edition (Academic Press, ©2010). This is a clearly labeled later-edition companion, not a reconstruction of the requested 1972 first edition. Use the numbered headings to locate your reading in a copy of the tenth edition. See [edition and sources](references.md) for provenance.

![Three ways to select a stochastic model by its clock and memory](../figures/model-map.svg)

## Begin by choosing the right clock

Suppose you monitor a sensor. A Markov chain on minute-by-minute status is useful for the next observed status, but cannot directly tell you the distribution of the first failure between samples. A continuous-time chain can model the time of failure when the waiting law is exponential conditional on the state. A renewal model works for repeated lifetimes after genuine replacement, even if those lifetimes have a nonconstant hazard. Adding age to the state can restore predictability when a coarser status label forgets important history. Treat the branches above as starting points, not a taxonomy: a Poisson process is also a renewal process.

## A reading route

- Start with [probability and events](01.md), [random variables](02.md), and [conditioning](03.md) if you need a common notation. For a calculation, first state the sample space or process and identify what is observed.
- Read [discrete states](04.md), [random arrival times](05.md), [continuous states in time](06.md), and [regeneration](07.md) before choosing a model for a trace. Chapter 6 has discrete states but a continuous clock.
- Connect [queueing](08.md) and [reliability](09.md) to operational measures. Distinguish attempted from admitted arrivals and survival to a horizon from long-run uptime.
- Use [continuous-path and stationary models](10.md) for covariance and scale, then [simulation](11.md) to turn a chosen probabilistic model into an estimator. Diagnose modeling error separately from Monte Carlo uncertainty.
- Run the [Python and Rust labs](labs.md) and use the [model-selection review](review.md) to test your assumptions on new scenarios.

## Before trusting an answer

Write down the units, initial conditions, horizon, and independence assumptions. Test degenerate inputs (zero time, no arrivals, or a component that never fails). Check whether a computed probability lies between zero and one and whether increasing the experiment’s horizon changes it in the expected direction. Compare against a simple independent method on small instances before scaling up.
