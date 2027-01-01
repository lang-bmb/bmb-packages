# What the proof and the cases each catch

A proof says that the code keeps its contract. It does not say that the contract is worth keeping, and it says nothing of a function without an `ensures`. `mutants.py` shows both: it draws programs that differ from the package's by one wrong edit (`bmb mutate`), and judges each by the proof of the function that was edited and by the package's stored cases.

```
BMB=path/to/bmb tools/mutants/mutants.py packages/punycode 40 --seed 128
```

It prints every program that the proof lets pass, with what the cases say of it (`wrong` and `died` are found, `same` is not), and the counts:

```
the proof refuses 29, the cases find 8 more, 3 give the same answers
```

What is found by the cases alone stands in a function whose contract is silent there; the package's `ORIGIN.md` says so or the contract grows. What gives the same answers either makes no difference (a bound that is looser than it needs to be) or shows a case that is missing. `--unit` draws from one unit, `--jobs` says how many are judged at once (each builds a program and runs a solver), `--out` keeps a line of JSON for each.
