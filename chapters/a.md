# A · Lattices

Lattices are the mathematical structure behind security labels. Bell-LaPadula (chapter 5), Biba (chapter 6) and Denning's information-flow model (chapter 17) all assume that labels form a lattice, so that any two pieces of information can be combined under a well-defined label.

**Learning outcomes.** After this appendix you can:

- state the properties of a binary relation (reflexive, symmetric, antisymmetric, transitive) and test a relation for each;
- define partial and total orders and draw a Hasse diagram;
- define upper and lower bounds, least upper bound (join) and greatest lower bound (meet), and prove that a lub is unique;
- define a lattice, prove that a given structure is or is not one, and give counterexamples;
- build the security-level lattice of (level, category set) pairs and compute dominance, joins and meets in it.

## A.1 Start with a partial order

**Relations.** A binary relation R on a set S is a set of ordered pairs from S × S; write a R b when (a, b) ∈ R. R is

| Property | Definition | Example on integers |
|---|---|---|
| reflexive | a R a for all a ∈ S | ≤ is; < is not |
| symmetric | a R b ⇒ b R a | = is; ≤ is not |
| antisymmetric | a R b and b R a ⇒ a = b | ≤ is; "same parity" is not |
| transitive | a R b and b R c ⇒ a R c | ≤ is; "differs by 1" is not |

An **equivalence relation** is reflexive, symmetric and transitive (it splits S into classes). A **partial order** is reflexive, antisymmetric and transitive; (S, R) is then a *partially ordered set*, or poset. A partial order need not compare every pair: a and b are *comparable* if a R b or b R a, and *incomparable* otherwise. A **total order** is a partial order in which every pair is comparable.

Standard examples:

- ≤ on the integers: a total order.
- "divides" on the positive integers (a | b if b = ka for some integer k): a partial order; 2 and 3 are incomparable.
- ⊆ on the power set P(X) (all subsets of X): a partial order. Set inclusion is the model for category sets: neither {finance} nor {support} contains the other, yet each is contained in {finance, support}.

**Hasse diagram.** Draw each element once, put b above a when a R b, and draw a line only for *immediate* relations (no element strictly between). Reflexive loops and transitive lines are implied. For P({f, s}) ordered by ⊆:

```text
        {f,s}
        /   \
     {f}     {s}
        \   /
         { }
```

## A.2 Use least upper and greatest lower bounds

Let (S, ≤) be a poset and a, b ∈ S.

- u is an **upper bound** of a and b if a ≤ u and b ≤ u.
- u is a **least upper bound** (lub, join, written a ⊔ b) if it is an upper bound and u ≤ v for *every* upper bound v.
- l is a **lower bound** if l ≤ a and l ≤ b; it is the **greatest lower bound** (glb, meet, a ⊓ b) if v ≤ l for every lower bound v.

**Uniqueness.** If u and u′ are both lubs of a and b, then u ≤ u′ (u is least and u′ is an upper bound) and u′ ≤ u (symmetrically), so u = u′ by antisymmetry. The same argument applies to glbs. So "the" lub is well defined, but it may fail to exist.

**Definition.** A **lattice** is a poset in which every pair of elements has both a lub and a glb.

Two ways a poset can fail to be a lattice:

1. *No upper bound at all.* In {1, 2, 3} under divides, nothing is divisible by both 2 and 3.
2. *Upper bounds but no least one.* In {1, 2, 3, 12, 18, 36} under divides, 2 and 3 have upper bounds 12, 18 and 36, but 12 and 18 are incomparable and neither divides the other, so no upper bound lies below all the rest. (Adding 6 would repair it.)

**Useful facts.**

- In a total order every pair has lub = max and glb = min, so every total order is a lattice.
- A finite nonempty lattice has a greatest element ⊤ (top) and a least element ⊥ (bottom). *Proof sketch:* by induction, a₁ ⊔ … ⊔ aₙ = (a₁ ⊔ … ⊔ aₙ₋₁) ⊔ aₙ exists, and the join of all elements lies above every element. Dually for ⊥.
- Having ⊤ and ⊥ is *not* sufficient: take ⊥ < a, b < c, d < ⊤ with a, b both below both c and d. Then a and b have upper bounds c, d and ⊤, with c and d incomparable, so a ⊔ b does not exist.
- Join and meet are commutative, associative and idempotent (a ⊔ a = a), and a ≤ b ⇔ a ⊔ b = b ⇔ a ⊓ b = a.

**Why security needs this.** When information labelled a is combined with information labelled b (a report quoting two files, or a variable assigned x + y), the result must be labelled with something at least as restrictive as both, i.e. an upper bound. The *least* upper bound is the most permissive label that is still safe, and it is unique, so the system never has to choose one arbitrarily. Denning's model labels the result of an operation with the join of its inputs' labels; the glb gives the highest label from which both originals could legitimately be read.

#### Worked example 1: divisors of 12

S = {1, 2, 3, 4, 6, 12} under divides. For any a, b ∈ S, lcm(a, b) and gcd(a, b) are also divisors of 12, so they lie in S. The lcm is an upper bound, and every common multiple is a multiple of the lcm, so the lcm is the least upper bound; dually, the gcd is the glb. Hence S is a lattice with ⊤ = 12 and ⊥ = 1. For example 4 ⊔ 6 = 12 and 4 ⊓ 6 = 2. Remove 12 and the poset {1, 2, 3, 4, 6} is no longer a lattice: 3 and 4 have no common multiple in the set.

A short checker confirms such claims by brute force:

```python
from itertools import product

def is_lattice(S, le):
    """True if every pair in S has a unique lub and glb under le."""
    for a, b in product(S, S):
        ub = [c for c in S if le(a, c) and le(b, c)]
        lb = [c for c in S if le(c, a) and le(c, b)]
        lub = [c for c in ub if all(le(c, d) for d in ub)]
        glb = [c for c in lb if all(le(d, c) for d in lb)]
        if len(lub) != 1 or len(glb) != 1:
            return False, (a, b)
    return True, None

divides = lambda a, b: b % a == 0
print(is_lattice([1, 2, 3, 4, 6, 12], divides))       # (True, None)
print(is_lattice([1, 2, 3, 4, 6], divides))           # (False, (3, 4))
print(is_lattice([1, 2, 3, 12, 18, 36], divides))     # (False, (2, 3))
```

## A.3 Compute the combined category

**The security-level lattice.** Let the levels be totally ordered, for example Unclassified (U) < Confidential (C) < Secret (S) < Top Secret (TS), and let K be a set of categories (compartments), here K = {finance, support, legal}. A **security label** is a pair (L, C) with L a level and C ⊆ K. Define

```text
(L1, C1) dom (L2, C2)   ⇔   L2 ≤ L1  and  C2 ⊆ C1
lub((L1,C1),(L2,C2)) = (max(L1,L2), C1 ∪ C2)
glb((L1,C1),(L2,C2)) = (min(L1,L2), C1 ∩ C2)
```

There are 4 · 2³ = 32 labels; ⊤ = (TS, K) and ⊥ = (U, ∅).

**Proof that (labels, dom) is a lattice.**

1. *Partial order.* Reflexive: L ≤ L and C ⊆ C. Antisymmetric: if each label dominates the other, then L1 ≤ L2 ≤ L1 and C1 ⊆ C2 ⊆ C1, so the labels are equal. Transitive: ≤ and ⊆ are each transitive, and dom requires both.
2. *The proposed lub is an upper bound:* max(L1, L2) ≥ L1, L2 and C1 ∪ C2 ⊇ C1, C2.
3. *It is least:* if (L, C) dominates both labels, then L ≥ L1 and L ≥ L2, so L ≥ max(L1, L2); and C ⊇ C1 and C ⊇ C2, so C ⊇ C1 ∪ C2. Hence (L, C) dom (max, ∪).
4. *glb:* the same argument with min and ∩.

In general, the componentwise product of two lattices is a lattice; here it is the product of a total order and a power set.

**Combining categories.** With category sets ordered by inclusion, combine {finance} and {support}. The join is {finance, support}; their meet is ∅. A label containing only finance does not dominate both inputs, so it is not a safe upward label for their combined contents.

#### Worked example 2: comparing and combining labels

Let A = (S, {finance}) and B = (C, {finance, support}).

- Does A dom B? S ≥ C holds, but {finance, support} ⊄ {finance}. No.
- Does B dom A? C ≥ S fails. No. A and B are **incomparable**.
- A ⊔ B = (max(S, C), {finance} ∪ {finance, support}) = (S, {finance, support}).
- A ⊓ B = (min(S, C), {finance}) = (C, {finance}).

Consequences under Bell-LaPadula's simple security condition (a subject may read an object only if the subject's label dominates it): a subject cleared at (TS, {finance}) may read A but not B, because it lacks the support category. A report quoting both A and B must be labelled at least A ⊔ B = (S, {finance, support}). A subject at A ⊓ B = (C, {finance}) may write into both A and B under the *-property, since both dominate it.

#### Worked example 3: a small Hasse diagram

Levels Low < High and one category f give four labels:

```text
           (High,{f})
           /        \
   (High,{})        (Low,{f})
           \        /
            (Low,{})
```

(High, {}) and (Low, {f}) are incomparable: one is higher in level, the other wider in categories. Their join is (High, {f}) and their meet is (Low, {}). This picture is the smallest case of why a pure "level number" cannot replace a lattice.

## Common mistakes and exam traps

- **Confusing antisymmetric with "not symmetric".** = is both symmetric and antisymmetric; "same parity" is symmetric but not antisymmetric.
- **Calling a strict order a partial order.** < is irreflexive, so it is a strict (not a reflexive) partial order.
- **Picking any upper bound.** The join must lie below *every* upper bound; (TS, K) is an upper bound of anything but rarely the join.
- **Assuming ⊤ and ⊥ make a lattice.** The diamond-with-crossed-middle example has both and is not a lattice.
- **Comparing labels by level alone.** Dominance needs both the level and the category condition.
- **Forgetting category intersection for the meet.** glb of (S, {finance}) and (TS, {support}) is (S, ∅), not (S, {finance}).

## Cheat sheet

```text
partial order = reflexive + antisymmetric + transitive
total order   = partial order + every pair comparable
lub a⊔b: upper bound, ≤ every upper bound   (unique if it exists)
glb a⊓b: lower bound, ≥ every lower bound
lattice = poset where every pair has lub and glb
labels (L,C): (L1,C1) dom (L2,C2) ⇔ L2 ≤ L1 ∧ C2 ⊆ C1
   join = (max L, C1 ∪ C2), meet = (min L, C1 ∩ C2)
   count = (#levels)·2^(#categories);  ⊤ = (top, all), ⊥ = (bottom, ∅)
divisors of n under | : join = lcm, meet = gcd
```

## Practice problems

**1.** Which properties does "a is an ancestor of b or a = b" have on a set of people? Is it a partial order?

**Solution.** Reflexive (a = a), antisymmetric (if a is an ancestor of b, b cannot be an ancestor of a, so mutual relation forces a = b), and transitive (an ancestor of an ancestor is an ancestor). It is a partial order but not total: siblings are incomparable.

**2.** In the divisors of 36 under divides, compute 4 ⊔ 9, 4 ⊓ 9, 12 ⊔ 18 and 12 ⊓ 18.

**Solution.** Join = lcm, meet = gcd: lcm(4, 9) = 36, gcd(4, 9) = 1, lcm(12, 18) = 36, gcd(12, 18) = 6. All results are divisors of 36, as required.

**3.** With 4 levels and 5 categories, how many labels are there, and how many dominate (C, {a})?

**Solution.** 4 · 2⁵ = 128 labels. A dominating label needs a level in {C, S, TS} (3 choices) and a category set containing a (any subset of the other 4 categories added: 2⁴ = 16). So 3 · 16 = 48.

**4.** Compute lub and glb of (S, {finance}) and (TS, {support}). Can a subject at (TS, {support}) read an object at (S, {finance})?

**Solution.** lub = (TS, {finance, support}); glb = (S, ∅). The subject cannot read the object: TS ≥ S, but {finance} ⊄ {support}.

**5.** Prove that if a ≤ b in a lattice then a ⊔ b = b.

**Solution.** b is an upper bound of a and b (a ≤ b, b ≤ b). Any upper bound v satisfies b ≤ v. So b is an upper bound below every upper bound, i.e. the lub; by uniqueness a ⊔ b = b.

**6.** Let S = {⊥, a, b, c, d, ⊤} with ⊥ below everything, ⊤ above everything, and a ≤ c, a ≤ d, b ≤ c, b ≤ d (no other relations). Is S a lattice?

**Solution.** No. Upper bounds of a and b are c, d and ⊤. c and d are incomparable, so neither is below the other; ⊤ is not below c. No upper bound is least, so a ⊔ b does not exist (dually c ⊓ d does not exist).

**7.** (Exam check) Why is a label containing only {finance} unsafe for a document that merges a {finance} file and a {support} file?

**Solution.** The merged document contains support information. A label without the support category would allow a subject with no support clearance to read it, leaking support data. The safe label must dominate both inputs; the least such category set is {finance} ∪ {support}.
