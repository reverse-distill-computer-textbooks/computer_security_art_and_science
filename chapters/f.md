# F · The Encryption Standards

This appendix describes the internal structure of the two U.S. federal block-cipher standards: DES (1977) and AES (2001). Chapter 10 treats them as black boxes and chapter 12 covers modes of operation; here you learn what happens inside one block encryption. Never deploy DES; use AES only through a vetted library and an authenticated mode.

**Learning outcomes.** After this appendix you can:

- describe a Feistel network and prove that it is invertible whatever the round function;
- list the parts of a DES round (expansion, key mixing, S-boxes, permutation) and the DES key schedule;
- explain DES's weaknesses and why triple DES uses the EDE form;
- describe the AES state, the four round operations and the number of rounds for each key size;
- perform GF(2⁸) arithmetic for MixColumns and SubBytes by hand;
- state the AES key-expansion rule and explain the equivalent inverse cipher.

## F.1 Read a legacy block cipher historically

**DES at a glance.** The Data Encryption Standard (FIPS 46, 1977, derived from IBM's Lucifer with NSA input) encrypts a **64-bit block** under a **56-bit key** (supplied as 64 bits, every eighth bit a parity bit) in **16 rounds**.

```text
64-bit plaintext → IP → (L0, R0) → 16 Feistel rounds → swap → IP⁻¹ → ciphertext
```

IP and IP⁻¹ are fixed bit shuffles with no cryptographic value. DES matters today as legacy and as the classic Feistel cipher.

### F.1.1 Recognize the purpose of successive rounds

**Feistel network.** Split the block into halves L and R. Round i, with round key Kᵢ, computes

```text
Lᵢ = Rᵢ₋₁
Rᵢ = Lᵢ₋₁ ⊕ f(Rᵢ₋₁, Kᵢ)
```

**Invertibility theorem.** Given (Lᵢ, Rᵢ) and Kᵢ, the previous halves are Rᵢ₋₁ = Lᵢ and Lᵢ₋₁ = Rᵢ ⊕ f(Lᵢ, Kᵢ), whatever f is. *Proof:* Rᵢ ⊕ f(Rᵢ₋₁, Kᵢ) = Lᵢ₋₁ ⊕ f(Rᵢ₋₁, Kᵢ) ⊕ f(Rᵢ₋₁, Kᵢ) = Lᵢ₋₁, since x ⊕ x = 0. The round function is only ever *computed*, never inverted, so it need not be one-to-one. With the final swap, decryption is the same circuit run with the round keys in reverse order (K₁₆ first).

**The DES round function f(R, K)** on a 32-bit half and a 48-bit round key:

1. **Expansion E:** 32 → 48 bits. The half is cut into eight 4-bit groups; each group borrows the neighbouring bit on each side, giving eight 6-bit groups. Some input bits therefore affect two S-boxes, which speeds diffusion.
2. **Key mixing:** XOR with the 48-bit round key Kᵢ.
3. **S-boxes:** eight fixed tables S₁ … S₈, each mapping 6 bits to 4 bits. For input b₁b₂b₃b₄b₅b₆, the **outer bits b₁b₆ choose the row** (0–3) and the **middle bits b₂b₃b₄b₅ choose the column** (0–15); each row is a permutation of 0–15. Example: input 011011 selects row 01₂ = 1, column 1101₂ = 13.
4. **Permutation P:** a fixed 32-bit shuffle that spreads each S-box's output over several S-boxes in the next round.

**Role of the S-boxes.** Everything else in DES is linear over GF(2) (bit permutations and XOR). The S-boxes are the only nonlinear part, so they provide all the *confusion*; a DES with linear S-boxes could be broken by solving linear equations. Their design criteria (published in 1994) included: no output bit is close to a linear function of the inputs, and changing one input bit changes at least two output bits. They turned out to resist differential cryptanalysis, which IBM knew about but which became public only in 1990.

### F.1.2 Distinguish the master secret from its round material

**DES key schedule.**

1. **PC-1** discards the 8 parity bits and permutes the remaining 56 bits, which are split into two 28-bit registers C₀ and D₀.
2. In each round, C and D are each **rotated left by 1 bit** (rounds 1, 2, 9, 16) **or 2 bits** (the other twelve rounds). The total is 4·1 + 12·2 = 28, so C₁₆ = C₀ and D₁₆ = D₀, which makes reverse-order generation for decryption easy (rotate right instead).
3. **PC-2** selects and permutes 48 of the 56 bits to form Kᵢ.

Each round key is a different subset of the master key bits, so one 56-bit secret yields sixteen 48-bit round keys. Derived round keys are as sensitive as the master key.

**Weaknesses of DES.**

- **Key length.** 2⁵⁶ ≈ 7.2 × 10¹⁶ keys. In 1998 a purpose-built machine costing about US$250 000 found a key in about 56 hours; a 1999 effort combined with distributed computing took under a day.
- **Complementation property.** Writing ¬ for bitwise complement, E_¬K(¬P) = ¬E_K(P). A chosen-plaintext brute-force search therefore needs only 2⁵⁵ trials (practice problem 6).
- **Weak and semi-weak keys.** 4 weak keys make encryption an involution (E_K(E_K(P)) = P); 6 pairs of semi-weak keys satisfy E_K₁(E_K₂(P)) = P.
- **Analytic attacks.** Differential cryptanalysis needs about 2⁴⁷ chosen plaintexts, linear cryptanalysis about 2⁴³ known plaintexts: better than brute force on paper, impractical in data.
- **64-bit block.** By the birthday bound, ciphertext blocks repeat after about 2³² blocks (32 GB), leaking plaintext relations in common modes; this also affects triple DES.

**Double and triple DES.** Double encryption C = E_K₂(E_K₁(P)) does *not* give 112-bit security: a **meet-in-the-middle** attack encrypts P under all 2⁵⁶ K₁, stores the results, decrypts C under all 2⁵⁶ K₂ and looks for a match, costing about 2⁵⁷ operations plus 2⁵⁶ memory. **Triple DES** uses the EDE form

```text
C = E_K3( D_K2( E_K1(P) ) )        P = D_K1( E_K2( D_K3(C) ) )
```

With three independent keys (168 key bits) meet-in-the-middle limits security to about 112 bits; with K₁ = K₃ (112 key bits) it is lower. Using D in the middle means that setting K₁ = K₂ = K₃ reduces to single DES, giving backward compatibility. Triple DES is slow and has the 64-bit block problem; NIST has withdrawn it for new encryption.

#### Worked example 1: a toy Feistel cipher (Python)

An 8-bit block with 4-bit halves and four rounds. The round function is deliberately **not invertible** (several inputs give the same output), yet decryption still works, which demonstrates the theorem above. This is a teaching toy with no security.

```python
# Toy Feistel cipher: 8-bit block, two 4-bit halves, 4 rounds.
# The round function F is deliberately NOT invertible.
S = [0x3, 0x3, 0x7, 0x1, 0x0, 0x9, 0x9, 0x4,
     0xC, 0x5, 0x5, 0xE, 0x2, 0x8, 0x8, 0x6]   # repeated values

def F(r, k):
    return S[r ^ k]

def round_keys(key, rounds=4):
    """Round i uses the low nibble of the 8-bit key rotated left by i."""
    out = []
    for i in range(1, rounds + 1):
        rot = ((key << i) | (key >> (8 - i))) & 0xFF
        out.append(rot & 0xF)
    return out

def encrypt(block, keys, trace=False):
    L, R = block >> 4, block & 0xF
    for i, k in enumerate(keys, 1):
        L, R = R, L ^ F(R, k)
        if trace:
            print(f"  round {i}: K={k:X}  L={L:X} R={R:X}")
    return (R << 4) | L          # final swap, as in DES

def decrypt(block, keys):
    return encrypt(block, list(reversed(keys)))

key = 0xB6
keys = round_keys(key)
print("round keys:", [f"{k:X}" for k in keys])
p = 0x4D
c = encrypt(p, keys, trace=True)
print(f"plaintext {p:02X} -> ciphertext {c:02X} -> decrypted {decrypt(c, keys):02X}")
assert all(decrypt(encrypt(x, keys), keys) == x for x in range(256))
print("all 256 blocks decrypt correctly")
```

Output:

```text
round keys: ['D', 'A', '5', 'B']
  round 1: K=D  L=D R=7
  round 2: K=A  L=7 R=5
  round 3: K=5  L=5 R=4
  round 4: K=B  L=4 R=3
plaintext 4D -> ciphertext 34 -> decrypted 4D
all 256 blocks decrypt correctly
```

**Check by hand.** Key 0xB6 = 1011 0110; rotations by 1–4 give 0x6D, 0xDA, 0xB5, 0x6B, whose low nibbles are D, A, 5, B. Start with L₀ = 4, R₀ = D.

- Round 1: f(D, D) = S[0] = 3, so R₁ = 4 ⊕ 3 = 7, L₁ = D.
- Round 2: f(7, A) = S[D] = 8, so R₂ = D ⊕ 8 = 5, L₂ = 7.
- Round 3: f(5, 5) = S[0] = 3, so R₃ = 7 ⊕ 3 = 4, L₃ = 5.
- Round 4: f(4, B) = S[F] = 6, so R₄ = 5 ⊕ 6 = 3, L₄ = 4.

After the swap the ciphertext is R₄L₄ = 0x34. ✓

## F.2 Separate an AES primitive from a complete service

AES transforms one 128-bit block under a key. A secure service also needs a mode (preferably authenticated, such as GCM), nonce rules, key management and error handling, which this appendix does not cover.

### F.2.1 Read the standard in its original design context

NIST ran an open competition (1997–2000). Fifteen candidates were analysed publicly; the five finalists were MARS, RC6, Rijndael, Serpent and Twofish. Rijndael, by Joan Daemen and Vincent Rijmen, was chosen in October 2000 for its combination of security margin, speed on many platforms (8-bit smart cards to 64-bit processors) and implementation flexibility, and was published as FIPS 197 in November 2001. AES is Rijndael restricted to a 128-bit block.

| Key size | Key words Nk | Rounds Nr | Round-key words 4(Nr + 1) |
|---|---|---|---|
| 128 bits | 4 | 10 | 44 |
| 192 bits | 6 | 12 | 52 |
| 256 bits | 8 | 14 | 60 |

AES is a **substitution-permutation network**, not a Feistel cipher: every round transforms the whole block, so each step must itself be invertible.

### F.2.2 Understand that a state changes by distinct transformations

The 16 input bytes fill a 4 × 4 **state** column by column: byte n goes to row n mod 4, column ⌊n/4⌋. Bytes are elements of the field GF(2⁸): addition is XOR, and multiplication is polynomial multiplication modulo m(x) = x⁸ + x⁴ + x³ + x + 1 (hex 11B).

```text
AddRoundKey(w[0..3])
for round = 1 .. Nr−1:
    SubBytes; ShiftRows; MixColumns; AddRoundKey(round key)
final round: SubBytes; ShiftRows; AddRoundKey      (no MixColumns)
```

- **SubBytes:** replace every byte a by S(a): take the multiplicative inverse a⁻¹ in GF(2⁸) (0 maps to 0), then apply a fixed affine map, bᵢ′ = bᵢ ⊕ bᵢ₊₄ ⊕ bᵢ₊₅ ⊕ bᵢ₊₆ ⊕ bᵢ₊₇ ⊕ cᵢ (indices mod 8, c = 63 hex). The inverse gives strong nonlinearity (confusion); the affine step removes simple algebraic structure and ensures that no byte maps to itself.
- **ShiftRows:** rotate row r left by r bytes (row 0 unchanged, row 3 by three). This moves the bytes of each column into four different columns.
- **MixColumns:** multiply each column by a fixed matrix over GF(2⁸):

```text
[s0']   [02 03 01 01] [s0]
[s1'] = [01 02 03 01] [s1]
[s2']   [01 01 02 03] [s2]
[s3']   [03 01 01 02] [s3]
```

  Every output byte depends on all four input bytes of the column. ShiftRows plus MixColumns give full diffusion: after two rounds every state byte depends on every input byte.
- **AddRoundKey:** XOR the state with four round-key words. It is the only step that uses the key.

The final round omits MixColumns; this makes encryption and decryption structurally symmetric (F.2.5) and costs no security, because a final linear step could be peeled off by an attacker anyway.

#### Worked example 2: GF(2⁸) arithmetic for MixColumns

Multiplying by 02 ("xtime") is a left shift, followed by XOR with 1B if a bit fell off the top. Multiplying by 03 is xtime(a) ⊕ a.

Compute the first output byte for the column (db, 13, 53, 45): s₀′ = 02·db ⊕ 03·13 ⊕ 53 ⊕ 45.

```text
02·db: db = 1101 1011 → shift → 1 1011 0110 (top bit out) → b6 ⊕ 1b = ad
03·13: 02·13 = 26 (no overflow); 26 ⊕ 13 = 35
s0' = ad ⊕ 35 ⊕ 53 ⊕ 45 = 98 ⊕ 53 ⊕ 45 = cb ⊕ 45 = 8e
```

The full column becomes (8e, 4d, a1, bc), which matches a Python implementation and the widely published test value.

#### Worked example 3: one S-box entry by hand

S(01): the inverse of 01 is 01 = 0000 0001, so only b₀ = 1. In the affine map, bit i picks up b₀ when one of i, i+4, i+5, i+6, i+7 ≡ 0 (mod 8), i.e. for i = 0, 4, 3, 2, 1. So the result before adding c is 0001 1111 = 1F, and 1F ⊕ 63 = 7C. Hence S(01) = 7C. (Similarly S(00) = 63, because 0 maps to 0 before the affine step.)

### F.2.3 Test behavior at the documented API boundary

**Decryption (the inverse cipher)** applies inverse operations in reverse order, using the round keys from last to first:

```text
AddRoundKey(round Nr key)
for round = Nr−1 down to 1:
    InvShiftRows; InvSubBytes; AddRoundKey(round key); InvMixColumns
final: InvShiftRows; InvSubBytes; AddRoundKey(w[0..3])
```

InvShiftRows rotates row r right by r; InvSubBytes uses the inverse table; InvMixColumns multiplies by the matrix with rows (0e 0b 0d 09), (09 0e 0b 0d), (0d 09 0e 0b), (0b 0d 09 0e). AddRoundKey is its own inverse. An implementation is tested with published known-answer vectors at its interface; passing them shows a correct single-block transform, not that messages are protected.

### F.2.4 Protect internal material derived from the key

**Key expansion** produces 4(Nr + 1) 32-bit words w[0], w[1], … . The first Nk words are the key itself. For i ≥ Nk:

```text
temp = w[i−1]
if i mod Nk == 0:            temp = SubWord(RotWord(temp)) ⊕ Rcon[i/Nk]
else if Nk == 8 and i mod 8 == 4:   temp = SubWord(temp)
w[i] = w[i−Nk] ⊕ temp
```

RotWord turns (a₀, a₁, a₂, a₃) into (a₁, a₂, a₃, a₀); SubWord applies the S-box to each byte; Rcon[j] = (x^(j−1), 00, 00, 00), i.e. 01, 02, 04, 08, 10, 20, 40, 80, 1b, 36. Round r uses words 4r … 4r + 3. The S-box makes the schedule nonlinear and Rcon breaks symmetry between rounds. Expanded keys are as sensitive as the key.

### F.2.5 Compare inverse implementations by their specified behavior

The **equivalent inverse cipher** reorders decryption so that it has the same sequence of steps as encryption (Sub, Shift, Mix, AddKey), which suits table-driven and hardware implementations. Two facts make this possible:

1. InvSubBytes and InvShiftRows commute: one acts on byte values, the other on byte positions.
2. InvMixColumns is linear: InvMixColumns(state ⊕ k) = InvMixColumns(state) ⊕ InvMixColumns(k). So AddRoundKey and InvMixColumns can swap places if the round key is replaced by InvMixColumns(k).

The decryption key schedule therefore applies InvMixColumns to round keys 1 … Nr − 1. The result is functionally identical to the inverse cipher; test vectors distinguish a byte-ordering bug from a genuine change.

**Security status.** No practical attack on full AES is known (the best key-recovery attacks on AES-128 save about a factor of four over brute force). Real risks are side channels such as cache timing, hence constant-time code or hardware instructions, and misuse of modes and nonces.

## F.3 Practice evaluating a narrow claim

An integration passes a public AES block test. Can the team claim rejection of altered messages? No. That behaviour depends on the complete authenticated construction and error handling; use documented test fixtures at the message API to confirm the property independently.

## Common mistakes and exam traps

- **Saying DES has a 64-bit key.** It has 64 key bits of which 56 are effective.
- **Thinking the Feistel f must be invertible.** It need not be; AES's steps, by contrast, must each be invertible.
- **Calling AES a Feistel cipher.** It is a substitution-permutation network.
- **Wrong round counts.** AES: 10/12/14 for 128/192/256-bit keys; the block is always 128 bits. DES: 16 rounds.
- **Forgetting the missing MixColumns** in the last AES round, or the initial AddRoundKey.
- **Claiming 2DES gives 112-bit security** (meet-in-the-middle) or 3DES gives 168-bit security.
- **Explaining EDE as "stronger than EEE".** The point of EDE is compatibility with single DES.

## Cheat sheet

```text
Feistel: L_i = R_{i-1};  R_i = L_{i-1} ⊕ f(R_{i-1}, K_i);  decrypt = same, keys reversed
DES: 64-bit block, 56-bit key, 16 rounds; f = E(32→48) ⊕ K_i → 8 S-boxes(6→4) → P
     S-box row = outer bits, column = middle 4 bits; S-boxes = only nonlinearity
     key: PC-1 → C,D (28+28) → rotate 1 or 2 (total 28) → PC-2 (48 bits)
     weak: 56-bit key, complement property, weak keys, 64-bit block
2DES ≈ 2^57 (MITM);  3DES = E_K3 D_K2 E_K1, ~112-bit max
AES: 128-bit block; Nr = 10/12/14 for 128/192/256; round keys 44/52/60 words
     round = SubBytes, ShiftRows, MixColumns, AddRoundKey; last round no MixColumns
     GF(2^8) mod 11B; xtime = shift, ⊕1B on overflow; 03·a = xtime(a) ⊕ a
     key expansion: every Nk-th word gets SubWord(RotWord) ⊕ Rcon (AES-256: extra SubWord at i mod 8 = 4)
```

## Practice problems

**1.** Write the two-round Feistel decryption equations and show that they recover (L₀, R₀) from (L₂, R₂).

**Solution.** R₁ = L₂ and L₁ = R₂ ⊕ f(L₂, K₂) = R₂ ⊕ f(R₁, K₂). Then R₀ = L₁ and L₀ = R₁ ⊕ f(L₁, K₁) = R₁ ⊕ f(R₀, K₁). Each step cancels the XOR added in encryption, using f in the forward direction only.

**2.** Which row and column does the DES S-box input 101100 select?

**Solution.** Outer bits b₁b₆ = 1, 0 give row 10₂ = 2; middle bits 0110₂ give column 6.

**3.** Compute 02·c3 and 03·c3 in GF(2⁸).

**Solution.** c3 = 1100 0011; shifting gives 1 1000 0110, the top bit overflows, so 86 ⊕ 1b = 9d. Then 03·c3 = 9d ⊕ c3 = 5e.

**4.** For AES-192, how many round-key words are produced and for which indices i is SubWord(RotWord(·)) applied?

**Solution.** 4(12 + 1) = 52 words, w[0] … w[51]. The rule applies when i mod 6 = 0 with i ≥ 6: i = 6, 12, 18, 24, 30, 36, 42, 48 (eight times). The extra SubWord rule is only for 256-bit keys.

**5.** Explain the cost of a meet-in-the-middle attack on double DES given one known plaintext-ciphertext pair.

**Solution.** Encrypt P under every K₁ (2⁵⁶ operations) and store E_K₁(P) in a table; decrypt C under every K₂ (2⁵⁶ operations) and look each result up. Matches are candidate key pairs, about 2¹¹²/2⁶⁴ = 2⁴⁸ false ones, eliminated with a second pair. Total about 2⁵⁷ cipher operations and 2⁵⁶ table entries, far below 2¹¹².

**6.** Use the complementation property to show that a chosen-plaintext key search on DES needs at most 2⁵⁵ encryptions.

**Solution.** Obtain C₁ = E_K(P) and C₂ = E_K(¬P). For each key k in one half of the key space (one key from each complementary pair), compute E_k(P). If it equals C₁, k is a candidate; if it equals ¬C₂, then E_¬k(¬P) = ¬E_k(P) = C₂, so ¬k is a candidate. One encryption tests two keys, so 2⁵⁵ encryptions cover all 2⁵⁶ keys.

**7.** (Exam check) An integration passes the AES known-answer tests. Can the team claim that altered messages are rejected?

**Solution.** No. Known-answer tests verify the block transform only. Rejecting altered messages needs an authenticated mode or a MAC with correct verification and error handling, which must be tested separately at the message interface.
