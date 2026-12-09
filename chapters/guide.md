# Reading map

This is an original companion for Matt Bishop's second edition (Addison-Wesley, ©2019), arranged against the [publisher's numbered contents](https://nob.cs.ucdavis.edu/book/book-aands2/files/ComputerSecurity2e_TOC.pdf). Use the numbers to find a topic in the print edition. The accompanying exercises are new, not solutions to the publisher's exercises.

![A policy is translated into a decision and checked with evidence](../images/assurance.svg)

## Follow one system through nine parts

Imagine a university lending lab where researchers submit equipment requests, coordinators approve them, and an auditor reviews decisions. Ask whether a bad outcome violates confidentiality, integrity, or availability. Then decide who can act, which evidence supports the decision, and what happens when the normal service is unavailable.

| Part | Start here | Bring this question |
| --- | --- | --- |
| I · Introduction | [Security goals](01.md) | Which promise would users notice if it failed? |
| II · Foundations | [Access control matrix](02.md) | What should this subject be able to do to that object? |
| III · Policy | [Security policies](04.md) | What rule should remain true when the system changes? |
| IV · Cryptography | [Basic cryptography](10.md) | Which keys, identities, and authenticity claims do we trust? |
| V · Systems | [Design principles](14.md) | At which boundary does the rule become an enforceable decision? |
| VI · Assurance | [Introduction to assurance](19.md) | What evidence would persuade a reviewer, and what is outside its scope? |
| VII · Special topics | [Malware defenses](23.md) | Which controls contain an incident and which evidence guides recovery? |
| VIII · Practicum | [Network security](28.md) | Which layers carry distinct promises? |
| IX · Appendices | [Lattices](a.md) | What structure or notation clarifies the policy argument? |

## Check two different kinds of claim

Run the [access lab](lab-access.md) to check one decision at a time: allow, deny, or require more evidence. Run the [information flow lab](lab-flow.md) to compare pairs of executions that differ only in a high input. Neither type of check replaces the other. A request can be correctly denied while an observable outcome still varies with information the observer should not learn.

## Make evidence match the promise

An access review can show whether a policy table reflects the intended roles. It cannot show that every application operation calls the reference monitor. A test can show whether a sample request reaches that monitor, but may miss another path. State the boundary and the scope of each result. Then write an independent check whose failure you can explain without seeing a single real secret.
