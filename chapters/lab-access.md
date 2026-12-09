# Lab · Who may approve a request?

Read alongside [the access-control matrix](02.md), [integrity policy](06.md), and [enforcement mechanisms](16.md). This is a stand-alone decision function, not a web server, identity provider, or production authorization library. All records are synthetic.

- [Python version](../examples/python/access.py)
- [Rust version](../examples/rust/access.rs)

## Separate ownership from responsibility

Ava is a reviewer who also owns a request. Ben owns a request but is not a reviewer. Cora reviews without owning these requests. Dana audits; the operator runs infrastructure and is not automatically a reviewer.

Read is permitted to a record owner or reviewer. Approval additionally requires that the reviewer is not the owner and the request is still pending. Audit is a separate permission for reviewing decision evidence, not permission to read the original record. Unknown identities and unrecognized operations are denied. There is no global administrator override.

## Compare the decision function with a policy table

Test 36 decisions: six actors × two pending records × three actions. Expected values come from a separate explicit table, not from another call to the policy. Then check transitions: denied requests leave the input unchanged, an authorized approval closes a pending request, and the closed record cannot be approved again. In a real multi-user service the authorization and state change would need an atomic boundary. This fixture deliberately does not model concurrent updates, identity proof, or storage.

**Worked check.** Can Ava read and approve Ben's pending request? Yes to both. Can Ava approve her own? No, even though she has the same role. Can Dana audit it? Yes, but audit permission does not imply reading the record.

## Run locally

```sh
python3 examples/python/access.py
rustc --edition=2021 --test examples/rust/access.rs -o /tmp/bishop-access-tests
/tmp/bishop-access-tests
```
