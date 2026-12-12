# B · The Extended Euclidean Algorithm

This appendix teaches the arithmetic behind modular inverses, which RSA key generation (chapter 10) and several protocols depend on. Every table below was recomputed with Python.

**Learning outcomes.** After this appendix you can:

- state and prove the key lemma gcd(a, b) = gcd(b, a mod b) and explain why Euclid's algorithm terminates;
- run the extended Euclidean algorithm by hand as a table, maintaining the invariant rᵢ = a·sᵢ + b·tᵢ;
- find integers x, y with ax + by = gcd(a, b) (Bézout coefficients);
- compute a⁻¹ mod n or show that it does not exist;
- solve ax ≡ b (mod n) completely, listing all solutions;
- compute an RSA private exponent d from e and φ(n).

Notation: a mod n is the remainder in {0, …, n−1}; a ≡ b (mod n) means n divides a − b; "g | b" means g divides b; ⌊x⌋ is the floor.

## B.1 Keep common divisors through division

**Division theorem.** For integers a ≥ 0 and b > 0 there are unique q, r with a = q·b + r and 0 ≤ r < b. Here q = ⌊a/b⌋ and r = a mod b.

**Key lemma.** gcd(a, b) = gcd(b, a mod b).

*Proof.* Let r = a − q·b. If d divides a and b, it divides a − q·b = r, so every common divisor of (a, b) is a common divisor of (b, r). Conversely, if d divides b and r, it divides q·b + r = a. The two pairs have exactly the same set of common divisors, so they have the same greatest one. ∎

**Euclid's algorithm.** Set r₀ = a, r₁ = b. While rᵢ ≠ 0, set rᵢ₊₁ = rᵢ₋₁ mod rᵢ. The last nonzero remainder is gcd(a, b).

- *Termination:* b = r₁ > r₂ > r₃ > … ≥ 0 is a strictly decreasing sequence of nonnegative integers, so it reaches 0.
- *Correctness:* by the lemma, gcd(r₀, r₁) = gcd(r₁, r₂) = … = gcd(rₖ, 0) = rₖ.
- *Edge cases:* gcd(a, 0) = a; gcd(0, 0) is conventionally 0 (every integer divides 0, so there is no largest divisor). Use absolute values for negative inputs.
- *Speed:* every two steps at least halve the remainder. If rᵢ₊₁ ≤ rᵢ/2, then rᵢ₊₂ < rᵢ₊₁ ≤ rᵢ/2; if rᵢ₊₁ > rᵢ/2, then rᵢ₊₂ = rᵢ − rᵢ₊₁ < rᵢ/2. So there are at most about 2·log₂ b steps. (Lamé's theorem sharpens this; the worst case is consecutive Fibonacci numbers.) For a 2048-bit RSA modulus that is a few thousand steps, which is why the algorithm is practical.

## B.2 Track a linear representation of each remainder

The extended algorithm carries two extra columns s and t so that each remainder is written as an integer combination of the two inputs.

```text
Initialise:  r0 = a, s0 = 1, t0 = 0
             r1 = b, s1 = 0, t1 = 1
Step i ≥ 1 while ri ≠ 0:
             q      = ⌊r(i-1) / ri⌋
             r(i+1) = r(i-1) − q·ri
             s(i+1) = s(i-1) − q·si
             t(i+1) = t(i-1) − q·ti
Output:      the last nonzero r = gcd(a, b) = a·s + b·t (s, t from that row)
```

**Invariant:** rᵢ = a·sᵢ + b·tᵢ for every row.

*Proof by induction.* Rows 0 and 1: a = a·1 + b·0 and b = a·0 + b·1. If the invariant holds for rows i−1 and i, then

```text
r(i+1) = r(i-1) − q·ri
       = (a·s(i-1) + b·t(i-1)) − q·(a·si + b·ti)
       = a·(s(i-1) − q·si) + b·(t(i-1) − q·ti)
       = a·s(i+1) + b·t(i+1).                      ∎
```

**Bézout's identity** follows: for any a, b not both 0 there exist integers x, y with ax + by = gcd(a, b). The coefficients are not unique: if (x, y) works and g = gcd(a, b), so does (x + k·b/g, y − k·a/g) for every integer k.

#### Worked example 1: gcd(240, 46) and its Bézout coefficients

| i | q | r | s | t | check a·s + b·t |
|---|---|---|---|---|---|
| 0 | – | 240 | 1 | 0 | 240 |
| 1 | – | 46 | 0 | 1 | 46 |
| 2 | 5 | 10 | 1 | −5 | 240 − 230 = 10 |
| 3 | 4 | 6 | −4 | 21 | −960 + 966 = 6 |
| 4 | 1 | 4 | 5 | −26 | 1200 − 1196 = 4 |
| 5 | 1 | 2 | −9 | 47 | −2160 + 2162 = 2 |
| 6 | 2 | 0 | 23 | −120 | 5520 − 5520 = 0 |

The last nonzero remainder is 2, so gcd(240, 46) = 2 = 240·(−9) + 46·47. The final zero row is a free sanity check: its s and t are ±b/g and ∓a/g (23 = 46/2 and −120 = −240/2).

## B.3 Invert only when the residue is a unit

**Definition.** x is an inverse of a modulo n if a·x ≡ 1 (mod n). An a that has one is called a *unit* modulo n.

**Theorem.** a has an inverse modulo n if and only if gcd(a, n) = 1. The inverse is then unique modulo n.

*Proof.* (⇐) Extended Euclid gives a·s + n·t = 1. Reducing mod n, a·s ≡ 1, so x = s mod n works. (⇒) If a·x ≡ 1, then a·x − 1 = n·k for some k, so a·x − n·k = 1. Any common divisor of a and n divides the left side, hence divides 1, so gcd(a, n) = 1. *Uniqueness:* if a·x ≡ a·x′ ≡ 1, multiply a·x′ ≡ 1 by x to get x′ ≡ x·a·x′ ≡ x. ∎

**Procedure.** Run the table on (n, a). If the last nonzero r is not 1, report "no inverse". Otherwise take the coefficient of a and reduce it into {0, …, n−1}; negative coefficients are normal, so add n.

#### Worked example 2: an RSA private exponent

Choose primes p = 43 and q = 59. Then n = 2537 and φ(n) = (p − 1)(q − 1) = 42·58 = 2436. The public exponent must satisfy gcd(e, φ(n)) = 1. e = 7 fails (2436 = 7·348), so take e = 13.

| i | q | r | s (coef. of 2436) | t (coef. of 13) |
|---|---|---|---|---|
| 0 | – | 2436 | 1 | 0 |
| 1 | – | 13 | 0 | 1 |
| 2 | 187 | 5 | 1 | −187 |
| 3 | 2 | 3 | −2 | 375 |
| 4 | 1 | 2 | 3 | −562 |
| 5 | 1 | 1 | −5 | 937 |
| 6 | 2 | 0 | 13 | −2436 |

So 2436·(−5) + 13·937 = 1, giving d = 13⁻¹ mod 2436 = 937. Check: 13·937 = 12181 = 5·2436 + 1. ✓

Test the key pair: encrypting m = 65 gives c = 65¹³ mod 2537 = 1722; decrypting gives 1722⁹³⁷ mod 2537 = 65. ✓ (Real RSA uses primes of 1024 bits or more and padding; this is the arithmetic only.)

**Why RSA needs exactly this.** Decryption works because e·d ≡ 1 (mod φ(n)) implies m^(ed) ≡ m (mod n) (Euler's theorem plus the Chinese remainder theorem). Key generation therefore needs (1) a gcd test to reject a bad e and (2) the inverse d. One run of the extended algorithm gives both. Some implementations use λ(n) = lcm(p − 1, q − 1) instead of φ(n); the computation is identical with λ(n) as the modulus.

## B.4 Count solutions before choosing a representative

**Theorem.** Let g = gcd(a, n). The congruence a·x ≡ b (mod n)

- has **no solution** if g does not divide b;
- has **exactly g solutions modulo n** if g | b, namely x = x₀ + k·(n/g) for k = 0, 1, …, g − 1, where x₀ is the unique solution of (a/g)·x ≡ (b/g) (mod n/g).

*Why.* a·x ≡ b (mod n) means a·x − n·k = b for some k. The left side is always a multiple of g, so g | b is necessary. If g | b, divide everything by g: (a/g)·x ≡ (b/g) (mod n/g). Now gcd(a/g, n/g) = 1, so B.3 gives a unique residue x₀ mod n/g, and each residue mod n/g corresponds to exactly g residues mod n.

**Procedure.**

1. Compute g = gcd(a, n). If g ∤ b, stop: no solution.
2. Reduce: a′ = a/g, b′ = b/g, n′ = n/g.
3. Compute u = a′⁻¹ mod n′ with extended Euclid.
4. x₀ = b′·u mod n′.
5. List x₀, x₀ + n′, …, x₀ + (g − 1)n′, and substitute at least one into the original congruence.

#### Worked example 3: 14x ≡ 30 (mod 100)

1. g = gcd(14, 100) = 2, and 2 | 30, so there are 2 solutions mod 100.
2. Reduced: 7x ≡ 15 (mod 50).
3. 50 = 7·7 + 1, so 1 = 50·1 + 7·(−7). Hence 7⁻¹ ≡ −7 ≡ 43 (mod 50). Check: 7·43 = 301 = 6·50 + 1. ✓
4. x₀ = 15·43 mod 50 = 645 mod 50 = 45.
5. Solutions mod 100: 45 and 95. Check: 14·45 = 630 ≡ 30 and 14·95 = 1330 ≡ 30 (mod 100). ✓

By contrast, 14x ≡ 31 (mod 100) has no solution: 14x − 100k is always even.

## B.5 Verify a toy arithmetic result

Solve 6x ≡ 9 (mod 15). Here g = gcd(6, 15) = 3 and 3 | 9, so expect 3 solutions. Dividing by 3 gives 2x ≡ 3 (mod 5). Since 2·3 = 6 ≡ 1, 2⁻¹ ≡ 3 (mod 5), so x ≡ 3·3 = 9 ≡ 4 (mod 5). The representatives modulo 15 are 4, 9 and 14; substituting gives 24, 54 and 84, each ≡ 9 (mod 15). ✓

#### A reference implementation (Python)

```python
def egcd(a, b):
    """Return (g, s, t) with g = gcd(a, b) = a*s + b*t, for a, b >= 0."""
    r0, s0, t0 = a, 1, 0
    r1, s1, t1 = b, 0, 1
    while r1 != 0:
        q = r0 // r1
        r0, r1 = r1, r0 - q * r1
        s0, s1 = s1, s0 - q * s1
        t0, t1 = t1, t0 - q * t1
    return r0, s0, t0

def inverse(a, n):
    g, s, _ = egcd(a % n, n)
    if g != 1:
        raise ValueError(f"{a} has no inverse mod {n} (gcd = {g})")
    return s % n

def solve(a, b, n):
    """All x in 0..n-1 with a*x = b (mod n)."""
    g, _, _ = egcd(a % n, n)
    if b % g:
        return []
    n2 = n // g
    x0 = (b // g) * inverse(a // g, n2) % n2
    return [x0 + k * n2 for k in range(g)]

print(egcd(240, 46))      # (2, -9, 47)
print(inverse(13, 2436))  # 937
print(solve(14, 30, 100)) # [45, 95]
print(solve(6, 9, 15))    # [4, 9, 14]
```

The printed values match the hand tables. The inverse function signals failure explicitly instead of returning a number that cannot satisfy the equation. Python 3.8 and later also offer `pow(a, -1, n)`.

## Common mistakes and exam traps

- **Swapping the roles of s and t.** Label each column by the input it multiplies, and always finish with the check a·s + b·t = r.
- **Leaving the inverse negative or reading the wrong column.** The conventional answer for 13⁻¹ mod 2436 is 937. −5 is the coefficient of 2436, not of 13.
- **Using the wrong modulus in RSA.** d is the inverse of e modulo φ(n) (or λ(n)), never modulo n.
- **Dividing a congruence without dividing the modulus.** From 6x ≡ 9 (mod 15) you may not conclude 2x ≡ 3 (mod 15); you get 2x ≡ 3 (mod 5).
- **Reporting one solution when there are g.** "x = 4" alone is an incomplete answer to 6x ≡ 9 (mod 15).
- **Assuming every value has an inverse.** Even numbers have no inverse modulo an even n, which is why e must be odd when φ(n) is even.
- **Stopping one row early or late.** The gcd is the last *nonzero* remainder.

## Cheat sheet

```text
gcd(a,b) = gcd(b, a mod b);  gcd(a,0) = a
row update: new = older − q·old   (same q for r, s and t)
invariant:  r_i = a·s_i + b·t_i
a⁻¹ mod n exists  ⇔  gcd(a,n) = 1;  a⁻¹ = (coefficient of a) mod n
ax ≡ b (mod n), g = gcd(a,n):
   g ∤ b → no solution;  g | b → g solutions x0 + k·n/g, k = 0..g−1
RSA: n = pq, φ = (p−1)(q−1), require gcd(e,φ) = 1, d = e⁻¹ mod φ
steps ≤ about 2·log₂(min(a,b))
```

## Practice problems

**1.** Compute gcd(1001, 385) with Euclid's algorithm.

**Solution.** 1001 = 2·385 + 231; 385 = 1·231 + 154; 231 = 1·154 + 77; 154 = 2·77 + 0. The last nonzero remainder is 77. (Check by factoring: 1001 = 7·11·13 and 385 = 5·7·11.)

**2.** Find integers x, y with 899x + 493y = gcd(899, 493).

**Solution.** Rows (r, s, t): (899, 1, 0), (493, 0, 1); q = 1 → (406, 1, −1); q = 1 → (87, −1, 2); q = 4 → (58, 5, −9); q = 1 → (29, −6, 11); q = 2 → (0, 17, −31). gcd = 29 with x = −6, y = 11. Check: −5394 + 5423 = 29. ✓

**3.** Find 17⁻¹ mod 3120, or show that it does not exist.

**Solution.** 3120 = 183·17 + 9; 17 = 1·9 + 8; 9 = 1·8 + 1. The coefficients of 17 run 0, 1, −183, 184, −367 and those of 3120 run 1, 0, 1, −1, 2. So 3120·2 + 17·(−367) = 1 and 17⁻¹ ≡ −367 + 3120 = 2753. Check: 17·2753 = 46801 = 15·3120 + 1. ✓

**4.** Does 21 have an inverse modulo 40? Modulo 42?

**Solution.** gcd(21, 40) = 1, so yes: 40 = 1·21 + 19, 21 = 1·19 + 2, 19 = 9·2 + 1, and back-substitution gives 21⁻¹ ≡ 21 (check: 21·21 = 441 = 11·40 + 1 ✓). gcd(21, 42) = 21 ≠ 1, so there is no inverse modulo 42.

**5.** Solve 81x ≡ 12 (mod 57) completely.

**Solution.** Euclid on (81, 57) gives remainders 24, 9, 6, 3, 0, so g = 3, and 3 | 12: three solutions. Reduce: 27x ≡ 4 (mod 19), i.e. 8x ≡ 4 (mod 19). For 8⁻¹ mod 19: 19 = 2·8 + 3, 8 = 2·3 + 2, 3 = 1·2 + 1, so 1 = 3 − 2 = 3·3 − 8 = 3·19 − 7·8, giving 8⁻¹ ≡ −7 ≡ 12. x₀ = 4·12 = 48 ≡ 10 (mod 19). Solutions mod 57: 10, 29, 48. Check: 81·10 = 810 = 14·57 + 12. ✓

**6.** RSA toy key: p = 47, q = 59, e = 17. Compute n, φ(n) and d.

**Solution.** n = 2773, φ = 46·58 = 2668. 2668 = 156·17 + 16 and 17 = 1·16 + 1, so the coefficients of 17 run 0, 1, −156, 157 and 17·157 − 2668 = 1. d = 157. Check: 17·157 = 2669 = 2668 + 1. ✓

**7.** Does the invariant still hold if the smaller input is given first? What changes?

**Solution.** The invariant proof never uses a ≥ b. If a < b the first quotient is 0, and the first update simply copies row 0 below row 1, after which the run is the same as with the inputs swapped. The gcd is unchanged; s still multiplies a and t still multiplies b, so read the coefficients off with the right labels.

**8.** (Exam check) Why is it not enough to "try values" when an implementation needs an inverse?

**Solution.** Trial search takes time proportional to n, which is astronomically large for cryptographic moduli, while extended Euclid takes O(log n) steps. Equally important, the algorithm *decides* existence: when gcd ≠ 1 it reports failure rather than silently returning a value that cannot satisfy the equation.
