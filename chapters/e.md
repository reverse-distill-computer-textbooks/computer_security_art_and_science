# E · Symbolic Logic

## E.1 Model whole assertions before adding objects

Propositional logic combines truth-valued variables with connectives. It can express a simple rule such as approval and availability imply publication. It does not itself capture individuals or relationships; represent those separately when policy depends on which particular actor and resource are involved.

### E.1.1 Build a proof using assumptions and discharge

Natural deduction allows temporary assumptions within subproofs and applies rules with stated side conditions. A proof establishes a conclusion from its open premises. Keep track of discharged assumptions so an intermediate claim is not mistaken for an unconditional guarantee.

### E.1.2 Use inference rules in the correct direction

For implication elimination, combine an implication and its antecedent to conclude its consequent. Inferring the antecedent from the consequent is not that rule. When reviewing a policy argument, write premises and conclusion explicitly to expose this common confusion.

### E.1.3 Treat shorthand rules as justified abbreviations

A derived rule saves repeated proof steps because it can be shown from more basic rules. It does not add an unchecked assumption. Document which derivation is being abbreviated so that changing the proof system does not silently invalidate its use.

### E.1.4 Check grammar before interpreting a formula

A well-formed formula is constructed according to explicit rules for atoms, connectives and grouping. Decide operator precedence or show parentheses where readability matters. An ambiguous-looking formula is a poor requirements artifact even if one particular parser happens to accept it.

### E.1.5 Evaluate every valuation for a small rule

Truth tables show whether expressions agree for all assignments. They are useful for auditing a handful of Boolean conditions but grow exponentially in the number of variables. A single disagreeing row disproves equivalence, which can save time reviewing an incorrect rewrite.

### E.1.6 Prove base and extension separately

Induction establishes a base case and shows that the desired property survives an extension. For recursive syntax, use structural induction on construction steps. An invariant proof fails if it skips a constructor or silently assumes a stronger hypothesis than the one stated.

## E.2 Quantify over a declared domain

Predicate logic represents properties and relationships among objects and can quantify over them. “Every reviewer approved some file” does not imply approval of one common file. State the domain and argument order in advance so quantifiers express the intended policy.

### E.2.1 Track restrictions on introducing names

Quantifier rules require care about what a name represents and which assumptions mention it. A fresh name used to reason about an arbitrary object cannot also carry a special property from a fixed example. Such restrictions prevent generalizing one concrete authorization into a universal claim.

## E.3 State requirements about possible futures

Temporal logic expresses properties of transitions and paths rather than isolated snapshots. Distinguish a safety condition, such as avoiding unreviewed publication, from a liveness condition that a valid request eventually gets a result. The latter depends on model assumptions such as scheduling.

### E.3.1 Read branch and time operators together

CTL combines path quantification with operators for next, eventual, always and until. A property may hold on some paths while failing on others. Spell out path quantification in words before writing a formula so a policy is not accidentally weakened.

### E.3.2 Evaluate a temporal formula on a transition model

Interpret each atomic property in a state and each modal property over the paths that start there. If the model permits infinite waiting, an eventuality may fail even when a successful successor exists. Add fairness assumptions only when the real system justifies them.

## E.4 Distinguish possibility from a guarantee

A request may be accepted on one execution but postponable forever on another. EF accepted can hold while AF accepted fails. An existence claim suffices to show reachability; it does not prove that every permitted execution serves the request.

