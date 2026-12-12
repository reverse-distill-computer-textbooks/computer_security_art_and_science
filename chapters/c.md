# C · Entropy and Uncertainty

Entropy measures uncertainty in bits. Security uses it to say how hard a secret is to guess, how much a ciphertext reveals about its plaintext (perfect secrecy), how much ciphertext a cryptanalyst needs (unicity distance), and how much information a covert channel can carry (chapter 18). All numbers below were recomputed with Python; logarithms are base 2.

**Learning outcomes.** After this appendix you can:

- compute joint, marginal and conditional probabilities and apply Bayes' rule;
- compute H(X) for a distribution and state its bounds;
- compute joint entropy H(X, Y), conditional entropy H(X | Y) and mutual information, and use the chain rule;
- define perfect secrecy, state Shannon's theorem, and prove that the one-time pad is perfectly secret;
- compute redundancy and the unicity distance of a cipher.

## C.1 Define the evidence before computing a probability

For random variables X and Y:

- **Joint probability** p(X = x, Y = y): both events occur.
- **Marginal probability** p(X = x) = ∑ᵧ p(X = x, Y = y).
- **Conditional probability** p(X = x | Y = y) = p(X = x, Y = y) / p(Y = y), defined only when p(Y = y) > 0. It restricts attention to the cases where Y = y.
- **Independence:** p(x, y) = p(x)·p(y) for all x, y, equivalently p(x | y) = p(x).
- **Total probability:** p(x) = ∑ᵧ p(x | y)·p(y).
- **Bayes' rule:** p(x | y) = p(y | x)·p(x) / p(y).

#### Worked example 1: the base-rate trap in intrusion detection

One login in 1000 is an attack: p(A) = 0.001. A detector raises an alarm on 99 % of attacks, p(alarm | A) = 0.99, and on 1 % of legitimate logins, p(alarm | ¬A) = 0.01. What fraction of alarms are real?

```text
p(alarm)     = 0.99·0.001 + 0.01·0.999 = 0.00099 + 0.00999 = 0.01098
p(A | alarm) = 0.00099 / 0.01098 ≈ 0.090
```

Only about 9 % of alarms are attacks, even though the detector is "99 % accurate". Confusing p(alarm | A) with p(A | alarm) makes an operational success rate look far larger than it is in the population of interest.

## C.2 Measure expected information, not worst-case unpredictability

**Definition.** For X taking values x₁, …, xₙ with probabilities p₁, …, pₙ,

```text
H(X) = − ∑ pᵢ · log₂ pᵢ        (terms with pᵢ = 0 contribute 0)
```

The quantity −log₂ pᵢ is the *information* (surprise) of outcome i; H(X) is its average. Units are bits.

**Properties.**

- 0 ≤ H(X) ≤ log₂ n.
- H(X) = 0 exactly when one outcome has probability 1 (no uncertainty).
- H(X) = log₂ n exactly when all n outcomes are equally likely (maximum uncertainty). A uniformly random k-bit key has k bits of entropy.

#### Worked example 2: four distributions

| X | Probabilities | H(X) |
|---|---|---|
| fair coin | ½, ½ | 1 bit |
| biased coin | 0.9, 0.1 | −0.9·log₂0.9 − 0.1·log₂0.1 ≈ 0.137 + 0.332 = 0.469 bits |
| fair die | 1/6 each | log₂ 6 ≈ 2.585 bits |
| four symbols | ½, ¼, ⅛, ⅛ | ½·1 + ¼·2 + ⅛·3 + ⅛·3 = 1.75 bits |

The last line also means an optimal code needs 1.75 bits per symbol on average (codes 0, 10, 110, 111).

**Entropy is an average, not a guarantee.** Suppose half of all users pick one popular password and the other half pick uniformly from 1000 others. Then H ≈ 5.98 bits, yet an attacker succeeds with probability ½ on the *first* guess. For guessing, use **min-entropy** H∞(X) = −log₂ maxᵢ pᵢ, which here is 1 bit. Some security decisions need this worst-case bound instead of Shannon's average.

## C.3 Separate uncertainty about pairs and uncertainty after observation

Two variables may each be uncertain yet share information. Joint entropy counts their uncertainty together; conditional entropy measures what is left of one after observing the other. Keeping them apart prevents double-counting correlated sources.

### C.3.1 Sum over the joint distribution

```text
H(X, Y) = − ∑ₓ ∑ᵧ p(x, y) · log₂ p(x, y)
```

Always H(X, Y) ≤ H(X) + H(Y), with equality exactly when X and Y are independent. *Why equality for independent variables:* log₂ p(x)p(y) = log₂ p(x) + log₂ p(y), and summing p(x)p(y)·log₂ p(x) over y leaves ∑ₓ p(x) log₂ p(x). So add marginal entropies only after checking independence; two sensors that sample the same event are not independent evidence.

### C.3.2 Average remaining uncertainty over possible evidence

```text
H(X | Y = y) = − ∑ₓ p(x | y) · log₂ p(x | y)
H(X | Y)     = ∑ᵧ p(y) · H(X | Y = y)
Chain rule:    H(X, Y) = H(Y) + H(X | Y) = H(X) + H(Y | X)
Mutual information: I(X; Y) = H(X) − H(X | Y) = H(X) + H(Y) − H(X, Y) ≥ 0
```

*Chain-rule derivation:* p(x, y) = p(y)·p(x | y), so −log₂ p(x, y) = −log₂ p(y) − log₂ p(x | y); take the expectation of both sides.

Conditioning never increases entropy *on average*: H(X | Y) ≤ H(X), with equality iff X and Y are independent. A particular observation, however, can increase uncertainty (H(X | Y = y) > H(X) is possible), so say which quantity you mean.

#### Worked example 3: joint and conditional entropy

X is the account type (admin a, regular r) and Y is whether the login happens at night (y, n):

| | Y = y | Y = n | p(x) |
|---|---|---|---|
| X = a | 0.3 | 0.1 | 0.4 |
| X = r | 0.2 | 0.4 | 0.6 |
| p(y) | 0.5 | 0.5 | 1 |

```text
H(X)    = H(0.4, 0.6)            ≈ 0.971 bits
H(Y)    = H(0.5, 0.5)            = 1 bit
H(X,Y)  = H(0.3, 0.1, 0.2, 0.4)  ≈ 1.846 bits
p(x | y) = (0.6, 0.4) → H ≈ 0.971;  p(x | n) = (0.2, 0.8) → H ≈ 0.722
H(X | Y) = 0.5·0.971 + 0.5·0.722 ≈ 0.846 bits
Check: H(X,Y) − H(Y) = 1.846 − 1 = 0.846 ✓
I(X;Y) = 0.971 − 0.846 ≈ 0.125 bits
```

Learning the time of the login removes about 0.125 bits of the 0.971 bits of uncertainty about the account type. Observing a night login leaves *exactly as much* uncertainty (0.971) as before, because p(a | y) = 0.6 just mirrors the prior; the average falls only because a day login is informative.

### C.3.3 State the ideal secrecy property exactly

Let M, K and C be the message, key and ciphertext, with the key chosen independently of the message.

**Definition (perfect secrecy).** A cipher is perfectly secret if p(M = m | C = c) = p(M = m) for every m and every c with p(c) > 0. Equivalently H(M | C) = H(M), or I(M; C) = 0: the ciphertext tells an attacker with unlimited computing power nothing new.

**Shannon's theorem.**

1. Perfect secrecy requires at least as many keys as messages: |K| ≥ |M| (and H(K) ≥ H(M)).
2. If |M| = |C| = |K|, the cipher is perfectly secret **if and only if** every key is used with probability 1/|K| and, for every m and c, exactly one key encrypts m to c.

*Proof sketch of (1).* Fix a ciphertext c with p(c) > 0. Decrypting c under every key gives at most |K| plaintexts. If |K| < |M|, some message m with p(m) > 0 is never produced, so p(m | c) = 0 ≠ p(m).

**One-time pad.** For n-bit messages, choose K uniformly from all n-bit strings and set C = M ⊕ K. For any m and c there is exactly one key, k = m ⊕ c, so p(c | m) = 2⁻ⁿ for every m. Then p(c) = ∑ₘ p(m)·2⁻ⁿ = 2⁻ⁿ, and by Bayes p(m | c) = p(c | m)·p(m)/p(c) = p(m). ∎ The proof breaks if a key is reused (C₁ ⊕ C₂ = M₁ ⊕ M₂) or is not uniform.

#### Worked example 4: one-bit pad, fair and biased key

Message bit M with p(M = 0) = 0.75; C = M ⊕ K.

- Fair key, p(K = 0) = 0.5: p(C = 0) = 0.75·0.5 + 0.25·0.5 = 0.5, and p(M = 0 | C = 0) = (0.75·0.5)/0.5 = 0.75 = p(M = 0). Perfect secrecy holds.
- Biased key, p(K = 0) = 0.7: p(C = 0) = 0.75·0.7 + 0.25·0.3 = 0.6, and p(M = 0 | C = 0) = 0.525/0.6 = 0.875 ≠ 0.75. Seeing C = 0 makes M = 0 more likely: secrecy is no longer perfect.

Perfect secrecy is a property of the mathematical model, stronger than "breaking it is computationally hard". It says nothing about stolen keys, faulty devices or other disclosure channels.

#### Redundancy and unicity distance

How much ciphertext does an attacker need before only one key is plausible?

- **Absolute rate** of a language with L symbols: R = log₂ L (for 26 letters, R ≈ 4.70 bits per letter).
- **Actual rate** r: the true information per symbol of meaningful text. For English, estimates are about 1.0–1.5 bits per letter.
- **Redundancy** D = R − r (with r = 1.5, D ≈ 3.2 bits per letter).
- **Unicity distance** U ≈ H(K) / D symbols. Intuition: each ciphertext symbol rules out key candidates at a rate of about D bits, so after H(K)/D symbols only about one key yields sensible plaintext. It is an estimate of the *information-theoretic* minimum; it says nothing about how much work finding the key takes.

#### Worked example 5: unicity distances (D ≈ 3.2 bits per letter)

| Cipher | H(K) | U ≈ H(K)/D |
|---|---|---|
| Shift (Caesar) | log₂ 26 ≈ 4.70 | ≈ 1.5 letters |
| Vigenère, 5 random letters | 5·log₂ 26 ≈ 23.5 | ≈ 7.3 letters |
| Simple substitution | log₂ 26! ≈ 88.4 | ≈ 27.6, about 28 letters |
| DES on 8-bit ASCII English | 56 | D = 8 − 1.5 = 6.5 per byte, so U ≈ 8.6 bytes |

The DES line shows why a known-language plaintext lets a brute-force searcher recognise the right key from just two 64-bit blocks. A one-time pad has H(K) growing with the message, so U is never reached.

## C.4 Check what repeated evidence adds

Let X be a fair bit and Y an exact copy. Then p(0, 0) = p(1, 1) = ½, so H(X, Y) = 1 bit, not 2; and H(X | Y) = 0, since each conditional distribution is certain. I(X; Y) = 1 bit. Copying the bit creates another observation, not another independent source of randomness. This is the same mistake as believing that hashing a 20-bit secret yields a 256-bit secret: H(f(X)) ≤ H(X) for any function f.

## Common mistakes and exam traps

- **p(A | B) versus p(B | A).** Use Bayes' rule; mind the base rate.
- **Natural log instead of log₂.** Bits need log₂; log₂ x = ln x / ln 2.
- **Adding entropies of dependent variables.** H(X, Y) = H(X) + H(Y) only under independence.
- **Using Shannon entropy for guessing risk.** A skewed distribution can have high H but low min-entropy.
- **"Perfect secrecy means the ciphertext is random-looking."** It means p(m | c) = p(m); a reused pad looks random and still leaks.
- **Treating unicity distance as an attack cost.** It counts ciphertext needed in principle, not work.

## Cheat sheet

```text
p(x|y) = p(x,y)/p(y);   Bayes: p(x|y) = p(y|x)p(x)/p(y)
H(X) = −∑ p log₂ p,   0 ≤ H ≤ log₂ n;   H∞ = −log₂ max p
H(X,Y) = −∑∑ p(x,y) log₂ p(x,y) ≤ H(X) + H(Y)
H(X|Y) = ∑_y p(y) H(X|Y=y) = H(X,Y) − H(Y) ≤ H(X)
I(X;Y) = H(X) − H(X|Y)
perfect secrecy: p(m|c) = p(m) ⇔ H(M|C) = H(M); needs |K| ≥ |M|
OTP: uniform key, used once, C = M ⊕ K
R = log₂ L,  D = R − r,  U ≈ H(K)/D
```

## Practice problems

**1.** A biased coin lands heads with probability 0.99. Compute its entropy and min-entropy.

**Solution.** H = −0.99·log₂0.99 − 0.01·log₂0.01 ≈ 0.0144 + 0.0664 ≈ 0.081 bits. H∞ = −log₂ 0.99 ≈ 0.0145 bits.

**2.** X is a fair die roll and Y tells you whether X is even. Compute H(X), H(X | Y) and I(X; Y).

**Solution.** H(X) = log₂ 6 ≈ 2.585. Given either value of Y, X is uniform over 3 outcomes, so H(X | Y) = ½·log₂3 + ½·log₂3 = log₂3 ≈ 1.585. I(X; Y) = 2.585 − 1.585 = 1 bit, which equals H(Y): Y is a function of X.

**3.** p(attack) = 0.01, p(alarm | attack) = 0.95, p(alarm | no attack) = 0.05. Compute p(attack | alarm).

**Solution.** p(alarm) = 0.95·0.01 + 0.05·0.99 = 0.0095 + 0.0495 = 0.059. p(attack | alarm) = 0.0095/0.059 ≈ 0.161.

**4.** A one-letter message is encrypted with a shift cipher whose key is uniform on {0, …, 25}. Show perfect secrecy. Does it survive encrypting two letters with the same key?

**Solution.** For each plaintext letter m and ciphertext letter c exactly one shift maps m to c, |M| = |K| = |C| = 26, and keys are uniform, so Shannon's theorem gives perfect secrecy. With two letters there are 676 messages but only 26 keys, so |K| < |M| and perfect secrecy fails; concretely, the difference of the two ciphertext letters equals that of the plaintext letters.

**5.** Compare the entropy of a uniformly random 10-letter lowercase password with a uniformly random 8-character password over 94 printable ASCII characters.

**Solution.** 10·log₂26 ≈ 47.0 bits versus 8·log₂94 ≈ 52.4 bits. The shorter password over the larger alphabet has more entropy, *provided* the characters really are chosen uniformly; human choices are not.

**6.** Prove that H(X, Y) = H(X) + H(Y) if X and Y are independent.

**Solution.** H(X, Y) = −∑∑ p(x)p(y)[log₂ p(x) + log₂ p(y)] = −∑ₓ p(x) log₂ p(x)·∑ᵧ p(y) − ∑ᵧ p(y) log₂ p(y)·∑ₓ p(x) = H(X) + H(Y), using ∑ p = 1.

**7.** Estimate the unicity distance of a cipher with a uniformly random 40-bit key applied to English letters, taking D ≈ 3.2.

**Solution.** U ≈ 40/3.2 = 12.5, so about 13 letters of ciphertext determine the key in principle.

**8.** (Exam check) X is a fair bit and Y a copy. Why is H(X, Y) one bit?

**Solution.** Only (0, 0) and (1, 1) occur, each with probability ½, so H(X, Y) = 1. Equivalently H(X, Y) = H(X) + H(Y | X) = 1 + 0. The copy adds no new uncertainty.
