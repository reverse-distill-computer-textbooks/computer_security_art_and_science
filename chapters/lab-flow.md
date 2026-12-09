# Lab · What can the public output reveal?

This finite toy language illustrates [noninterference](09.md) and [information flow](17.md). A Boolean input **L** is public, and **H** is high (private). The only observation in the model is the final public Boolean output. Timing, memory access, I/O, exceptions, and termination are outside the model. It is not a tool for running arbitrary programs.

- [Python version](../examples/python/flow.py)
- [Rust version](../examples/rust/flow.rs)

## Compare a static rule with a semantic oracle

The static rule approves an assignment only if its expression refers to public values. For a branch, it also requires a public guard: a private branch choice can affect the public output even when each branch assigns a public constant.

The oracle fixes **L**, chooses **H** independently for two runs, and compares the final public output. It does this for both possible public inputs, making eight ordered pairs per program. Because this particular state space is finite and fully enumerated, the check is exact **for this model**.

## Read the results

| Static checker | Oracle | Programs |
| --- | --- | ---: |
| Approves | Noninterfering | 52 |
| Approves | Interfering | 0 |
| Rejects | Noninterfering | 75 |
| Rejects | Interfering | 137 |

There are 264 programs and 2,112 paired comparisons. The checker is conservative: for example, **H xor H** is always false, but the syntactic rule still rejects it. A branch with identical public constants behaves similarly. A branch on **H** with different public outputs has an implicit flow and is rejected by both checks. The results do not establish the same guarantee for a richer language.

## Run the lab

```sh
python3 examples/python/flow.py
rustc --edition=2021 --test examples/rust/flow.rs -o /tmp/bishop-flow-tests
/tmp/bishop-flow-tests
```
