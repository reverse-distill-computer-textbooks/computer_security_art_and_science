# E · Symbolic Logic

Formal methods (chapters 20–21), policy specification and protocol analysis all rest on a few logics. This appendix teaches propositional and predicate logic with natural deduction, the temporal logic CTL used in model checking, and (as companion material) the BAN logic of authentication.

**Learning outcomes.** After this appendix you can:

- read and write well-formed formulas and evaluate them with truth tables;
- build natural-deduction proofs, discharging assumptions correctly, and recognise invalid rules;
- use quantifiers with the correct scope and order, respecting the side conditions on ∀I and ∃E;
- state CTL syntax and evaluate CTL formulas on a transition system; distinguish safety and liveness;
- apply the BAN postulates to a short authentication protocol.

## E.1 Model whole assertions before adding objects

**Propositional logic** has atoms (p, q, r, each true or false) and connectives:

| p | q | ¬p | p ∧ q | p ∨ q | p → q | p ↔ q |
|---|---|---|---|---|---|---|
| T | T | F | T | T | T | T |
| T | F | F | F | T | F | F |
| F | T | T | F | T | T | F |
| F | F | T | F | F | T | T |

p → q is false only when p is true and q is false ("material implication"). Example: with a = approved, v = available, u = published, the rule "approval and availability imply publication" is (a ∧ v) → u. Propositional logic cannot say *which* actor approved *which* file; that needs predicate logic (E.2).

### E.1.1 Build a proof using assumptions and discharge

A **sequent** Γ ⊢ φ says that φ can be derived from the premises Γ. In natural deduction a proof is a numbered list of lines; each line is a premise, a temporary **assumption** opening a sub-proof (shown by indentation), or the result of a rule applied to earlier lines. A rule such as →I *discharges* an assumption, closing its sub-proof; lines inside a closed sub-proof may not be used later. The conclusion depends only on the premises and the assumptions still open.

### E.1.2 Use inference rules in the correct direction

| Rule | From | Conclude |
|---|---|---|
| ∧I | φ, ψ | φ ∧ ψ |
| ∧E | φ ∧ ψ | φ (or ψ) |
| ∨I | φ | φ ∨ ψ (any ψ) |
| ∨E (cases) | φ ∨ ψ; sub-proof φ ⊢ χ; sub-proof ψ ⊢ χ | χ |
| →I | sub-proof: assume φ … derive ψ | φ → ψ (discharges φ) |
| →E (modus ponens) | φ → ψ, φ | ψ |
| ¬I | sub-proof: assume φ … derive ⊥ | ¬φ |
| ¬E | φ, ¬φ | ⊥ (contradiction) |
| ⊥E | ⊥ | any φ |
| ¬¬E | ¬¬φ | φ |

**Invalid "rules" to recognise:** from φ → ψ and ψ, conclude φ (*affirming the consequent*); from φ → ψ and ¬φ, conclude ¬ψ (*denying the antecedent*). "If a request is approved it is logged; it was logged; so it was approved" is the first fallacy.

#### Worked proof 1: p → q, q → r ⊢ p → r

```text
1. p → q          premise
2. q → r          premise
3.   p            assumption
4.   q            →E 1,3
5.   r            →E 2,4
6. p → r          →I 3–5 (discharges 3)
```

#### Worked proof 2: p → q, ¬q ⊢ ¬p (modus tollens)

```text
1. p → q          premise
2. ¬q             premise
3.   p            assumption
4.   q            →E 1,3
5.   ⊥            ¬E 4,2
6. ¬p             ¬I 3–5
```

### E.1.3 Treat shorthand rules as justified abbreviations

A **derived rule** is a pattern already provable from the basic rules, used as one step. Proof 1 justifies *hypothetical syllogism* (HS) and proof 2 justifies *modus tollens* (MT). Others: double-negation introduction φ ⊢ ¬¬φ; contraposition φ → ψ ⊢ ¬ψ → ¬φ; De Morgan ¬(φ ∧ ψ) ⊣⊢ ¬φ ∨ ¬ψ and ¬(φ ∨ ψ) ⊣⊢ ¬φ ∧ ¬ψ. A derived rule adds no new assumption, so it cannot make an invalid argument valid.

### E.1.4 Check grammar before interpreting a formula

**Well-formed formulas (wffs)**: every atom is a wff, and ⊤ and ⊥ are wffs; if φ and ψ are wffs then so are ¬φ, (φ ∧ ψ), (φ ∨ ψ), (φ → ψ) and (φ ↔ ψ); nothing else is a wff. To drop parentheses, use the usual precedence ¬ (tightest), then ∧, ∨, →, ↔, with → grouping to the right: p ∧ q → r means ((p ∧ q) → r), and p → q → r means (p → (q → r)). In requirements, write the parentheses anyway.

### E.1.5 Evaluate every valuation for a small rule

A formula with n atoms has 2ⁿ rows. It is a **tautology** if true in every row, a **contradiction** if false in every row, and **satisfiable** if true in at least one. φ and ψ are **equivalent** (φ ≡ ψ) if they agree in every row; one disagreeing row disproves equivalence.

**Soundness and completeness:** propositional natural deduction proves Γ ⊢ φ exactly when every valuation that makes all of Γ true makes φ true. So a truth table can check a claimed proof, and a proof can replace an exponentially large table.

#### Worked example 3: checking rewrites

| p | q | p → q | ¬p ∨ q | q → p |
|---|---|---|---|---|
| T | T | T | T | T |
| T | F | F | F | T |
| F | T | T | T | **F** |
| F | F | T | T | T |

p → q ≡ ¬p ∨ q (columns agree). But p → q is *not* equivalent to its converse q → p: row 3 disagrees.

### E.1.6 Prove base and extension separately

**Mathematical induction:** prove P(0), and prove P(k) ⇒ P(k + 1) for arbitrary k; conclude P(n) for all n ≥ 0. **Structural induction** over wffs: prove the property for atoms, ⊤ and ⊥, and prove that each constructor preserves it.

*Example.* Claim: every wff has equally many "(" and ")". Atoms, ⊤ and ⊥ have none. ¬φ adds no parentheses. (φ ∘ ψ) adds one of each to the counts of φ and ψ, which are equal by the induction hypothesis. Every wff is built by these steps, so the claim holds. Skipping one constructor (say ↔) would leave a gap in the proof.

## E.2 Quantify over a declared domain

**Predicate (first-order) logic** adds a domain of objects, terms (variables x, y and constants alice, f1), predicates (Reviewer(x), Approved(x, y)), and quantifiers ∀x ("for all x") and ∃x ("there exists x"). A variable is *bound* inside the scope of its quantifier and *free* otherwise.

**Order matters.** Over reviewers r and files f:

- ∀r ∃f Approved(r, f): every reviewer approved some file (possibly different files).
- ∃f ∀r Approved(r, f): one file was approved by every reviewer.

The second implies the first, not conversely. **Negation:** ¬∀x φ ≡ ∃x ¬φ and ¬∃x φ ≡ ∀x ¬φ. Restricted forms: "every reviewer approved f" is ∀x (Reviewer(x) → Approved(x, f)); "some reviewer approved f" is ∃x (Reviewer(x) ∧ Approved(x, f)). Swapping → and ∧ here is a classic error.

### E.2.1 Track restrictions on introducing names

| Rule | From | Conclude | Side condition |
|---|---|---|---|
| ∀E | ∀x φ(x) | φ(t) | any term t |
| ∀I | φ(a) | ∀x φ(x) | a is arbitrary: it appears in no premise or open assumption |
| ∃I | φ(t) | ∃x φ(x) | none |
| ∃E | ∃x φ(x); sub-proof assume φ(a) … derive ψ | ψ | a is fresh, and a does not appear in ψ |

The side conditions stop you generalising from one concrete case: knowing that alice may approve f1 does not give ∀x MayApprove(x, f1).

#### Worked proof 4: ∀x (P(x) → Q(x)), ∀x P(x) ⊢ ∀x Q(x)

```text
1. ∀x (P(x) → Q(x))   premise
2. ∀x P(x)            premise
3. P(a) → Q(a)        ∀E 1   (a fresh)
4. P(a)               ∀E 2
5. Q(a)               →E 3,4
6. ∀x Q(x)            ∀I 5   (a occurs in no premise or open assumption)
```

## E.3 State requirements about possible futures

**Temporal logic** describes how truth changes along executions. A model is a **transition system** (Kripke structure): states S, a total transition relation (every state has a successor), and a labelling L(s) of the atoms true in each state. A **path** is an infinite sequence s₀ → s₁ → s₂ → … .

- A **safety** property says something bad never happens ("no unreviewed publication": G ¬(published ∧ ¬reviewed)). A violation has a finite witness.
- A **liveness** property says something good eventually happens ("every valid request eventually gets a response"). No finite prefix refutes it, and it often depends on scheduling or fairness assumptions.

Linear-time operators along one path: **X φ** (next state), **F φ** (eventually, some future state), **G φ** (globally, every state), **φ U ψ** (φ holds until ψ, and ψ does eventually hold).

### E.3.1 Read branch and time operators together

**CTL** (computation tree logic) pairs each temporal operator with a path quantifier, **A** (on all paths from here) or **E** (on some path):

```text
φ ::= p | ⊤ | ¬φ | φ ∧ φ | AX φ | EX φ | AF φ | EF φ | AG φ | EG φ | A[φ U ψ] | E[φ U ψ]
```

| Formula | Meaning at state s |
|---|---|
| EX φ | some successor satisfies φ |
| AX φ | every successor satisfies φ |
| EF φ | φ is reachable on some path |
| AF φ | every path eventually reaches φ |
| EG φ | some path keeps φ forever |
| AG φ | φ holds in every reachable state (invariant) |
| A[φ U ψ] | on every path, φ holds until ψ holds |

Useful dualities: AG φ ≡ ¬EF ¬φ, AF φ ≡ ¬EG ¬φ, EF φ ≡ E[⊤ U φ]. A typical response requirement is AG(request → AF response).

### E.3.2 Evaluate a temporal formula on a transition model

Evaluate bottom-up: first the atoms, then each subformula as the set of states where it holds.

#### Worked example 5: a request server

```text
states and labels:  s0 {req}   s1 {req, acc}   s2 {done}
transitions:        s0 → s0,  s0 → s1,  s1 → s2,  s2 → s0
```

- **EF acc:** s1 has acc; s0 can step to s1; s2 → s0 → s1. True in all three states.
- **AF acc at s0:** the path s0 → s0 → s0 → … never reaches acc, so AF acc is false at s0 (and at s2, which leads to s0). It is true at s1.
- **AG(acc → AX done):** the only acc state is s1, whose only successor s2 has done. True everywhere.
- **AG(req → AF acc):** false, because of s0's self-loop.

If the real scheduler guarantees that s0 cannot loop forever, add that as a *fairness* assumption (consider only paths that leave s0 infinitely often); AG(req → AF acc) then holds. Add fairness only when the real system justifies it.

## E.4 Distinguish possibility from a guarantee

A request may be accepted on one execution but postponable forever on another. EF accepted can hold while AF accepted fails, exactly as at s0 above. An existence claim suffices to show reachability; it does not prove that every permitted execution serves the request.

## BAN logic for authentication protocols (companion material)

The BAN logic (Burrows, Abadi and Needham, 1989) reasons about what honest principals may come to *believe* when a protocol runs. It ignores secrecy and the details of cryptography, and the analysis is only as good as the "idealized" protocol it starts from.

**Notation** (P, Q principals; X a message or statement; K a key):

| Notation | Read as |
|---|---|
| P \|≡ X | P believes X (acts as if X is true) |
| P ◁ X | P sees X (received a message containing X) |
| P \|~ X | P once said X (sent it at some time) |
| P ⇒ X | P has jurisdiction over X (is an authority on X) |
| #(X) | X is fresh (never sent before this run) |
| P ↔K Q | K is a good shared key for P and Q |
| {X}K | X encrypted under K |

**Main postulates** (premises ⟹ conclusion):

- *Message meaning:* P |≡ P ↔K Q and P ◁ {X}K ⟹ P |≡ Q |~ X (if P did not send it).
- *Nonce verification:* P |≡ #(X) and P |≡ Q |~ X ⟹ P |≡ Q |≡ X.
- *Jurisdiction:* P |≡ Q ⇒ X and P |≡ Q |≡ X ⟹ P |≡ X.
- *Freshness:* P |≡ #(X) ⟹ P |≡ #(X, Y).
- *Decomposition:* P |≡ Q |≡ (X, Y) ⟹ P |≡ Q |≡ X; P ◁ (X, Y) ⟹ P ◁ X; and P ◁ {X}K with P |≡ P ↔K Q ⟹ P ◁ X.

#### Worked example 6: a two-message key update

A and B share a long-term key Kab. A sends a fresh nonce; B replies with a new session key K bound to it:

```text
1. A → B : Na
2. B → A : {Na, K}Kab        idealized:  {Na, A ↔K B}Kab
```

Assumptions: (a) A |≡ A ↔Kab B, (b) A |≡ #(Na), (c) A |≡ B ⇒ A ↔K B (A trusts B to choose session keys).

```text
1. A ◁ {Na, A↔K B}Kab               message 2
2. A |≡ B |~ (Na, A↔K B)            message meaning, (a), 1
3. A |≡ #(Na, A↔K B)                freshness, (b)
4. A |≡ B |≡ (Na, A↔K B)            nonce verification, 3, 2
5. A |≡ B |≡ A↔K B                  decomposition, 4
6. A |≡ A↔K B                       jurisdiction, (c), 5
```

A ends believing that K is a good, current key and that B believes so too. B gains nothing: message 1 is unauthenticated and B never learns that A received K. The analysis exposes this one-sided guarantee; a third message such as A → B : {K, Nb}Kab, with B's own fresh Nb, would be needed for B. Without the nonce, step 4 fails: an old {K}Kab could be replayed, which is exactly the freshness flaw BAN was designed to catch.

## Common mistakes and exam traps

- **Affirming the consequent** or denying the antecedent.
- **Using a line from a closed sub-proof** after its assumption is discharged.
- **Applying ∀I to a name in an open assumption,** or letting the ∃E name escape into the conclusion.
- **Swapping quantifier order** or using ∧ with ∀ (∀x (R(x) ∧ A(x)) says everything is a reviewer).
- **Confusing EF with AF** (possible versus inevitable) or AG with EG.
- **Treating BAN results as secrecy proofs.** BAN says nothing about who else learns K.

## Cheat sheet

```text
p → q ≡ ¬p ∨ q;  ¬(p∧q) ≡ ¬p∨¬q;  ¬(p∨q) ≡ ¬p∧¬q;  p→q ≡ ¬q→¬p (not q→p)
→I discharges an assumption;  →E = modus ponens;  ¬I: assume φ, reach ⊥
∀I: name arbitrary (in no open assumption);  ∃E: fresh name, absent from conclusion
¬∀x φ ≡ ∃x ¬φ;  ∃y∀x R ⇒ ∀x∃y R (not conversely)
safety: bad never happens (finite counterexample);  liveness: good eventually happens
CTL: A/E paired with X, F, G, U;  AG φ ≡ ¬EF¬φ;  AF φ ≡ ¬EG¬φ
BAN: meaning (key) → said;  + fresh → believes;  + jurisdiction → own belief
```

## Practice problems

**1.** Prove p ∧ q ⊢ q ∧ p.

**Solution.** 1. p ∧ q (premise); 2. p (∧E 1); 3. q (∧E 1); 4. q ∧ p (∧I 3, 2).

**2.** Use a truth table to decide whether (p → q) ∧ (q → r) → (p → r) is a tautology.

**Solution.** The only way p → r is false is p = T, r = F. Then if q = T, q → r is false; if q = F, p → q is false. Either way the antecedent is false, so the whole formula is true in every row: a tautology (it is hypothetical syllogism).

**3.** Prove p ∨ q, ¬p ⊢ q.

**Solution.** 1. p ∨ q; 2. ¬p; 3. assume p; 4. ⊥ (¬E 3, 2); 5. q (⊥E 4); 6. assume q; 7. q (copy); 8. q (∨E 1, 3–5, 6–7).

**4.** Formalise "no student can read every grade file" with Student(x), GradeFile(y) and Reads(x, y), and push the negation inward.

**Solution.** ¬∃x (Student(x) ∧ ∀y (GradeFile(y) → Reads(x, y))) ≡ ∀x (Student(x) → ∃y (GradeFile(y) ∧ ¬Reads(x, y))): every student has some grade file they cannot read.

**5.** Explain why the following "proof" of ∃x P(x) ⊢ ∀x P(x) is invalid: assume P(a) from ∃E, then apply ∀I to get ∀x P(x).

**Solution.** Inside the ∃E sub-proof, a occurs in the open assumption P(a), so a is not arbitrary and ∀I is forbidden there. (∃E's own condition would be met, since ∀x P(x) does not mention a; the error is the ∀I step.) One element with property P says nothing about all elements.

**6.** In worked example 5, add a transition s0 → s2. Does AF acc now hold at s0? Does EF done?

**Solution.** AF acc still fails: the self-loop path s0 → s0 → … remains. EF done holds at s0 (s0 → s2 directly).

**7.** In worked example 6, which assumption does B lack to conclude B |≡ A ↔K B, and how could the protocol give it to B?

**Solution.** B chose K, so B believes it is good, but B has no evidence that A holds K or that A's message is fresh; B cannot derive B |≡ A |≡ A ↔K B. A third message {Nb, K}Kab, or A replying with {Nb}K to a nonce Nb from B, gives B message meaning plus nonce verification.

**8.** (Exam check) Why can EF accepted hold when AF accepted fails?

**Solution.** EF needs one path reaching accepted; AF needs every path to reach it. A model with an infinite waiting loop has a successful path and an unsuccessful one at the same state.
