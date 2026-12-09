//! A test-only reference monitor for synthetic equipment requests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Request<'a> {
    owner: &'a str,
    pending: bool,
}

#[derive(Clone, Copy)]
enum Action {
    Read,
    Approve,
    Audit,
    Unrecognized,
}

fn allowed(actor: &str, record: Request<'_>, action: Action) -> bool {
    if !matches!(actor, "ava" | "ben" | "cora" | "dana" | "ops") {
        return false;
    }
    let reviewer = matches!(actor, "ava" | "cora");
    match action {
        Action::Read => actor == record.owner || reviewer,
        Action::Approve => reviewer && actor != record.owner && record.pending,
        Action::Audit => actor == "dana",
        Action::Unrecognized => false,
    }
}

fn approve<'a>(actor: &str, record: Request<'a>) -> Request<'a> {
    if allowed(actor, record, Action::Approve) {
        Request { pending: false, ..record }
    } else {
        record
    }
}

#[test]
fn policy_table() {
    use Action::*;
    // Request order: Ava's, Ben's. Bit order: read, approve, audit.
    let expected = [
        ("ava", [b"100", b"110"]),
        ("ben", [b"000", b"100"]),
        ("cora", [b"110", b"110"]),
        ("dana", [b"001", b"001"]),
        ("ops", [b"000", b"000"]),
        ("unknown", [b"000", b"000"]),
    ];
    for (actor, row) in expected {
        for (i, owner) in ["ava", "ben"].into_iter().enumerate() {
            for (j, action) in [Read, Approve, Audit].into_iter().enumerate() {
                assert_eq!(
                    allowed(actor, Request { owner, pending: true }, action),
                    row[i][j] == b'1',
                    "actor {actor}; owner {owner}; action index {j}"
                );
            }
        }
    }
}

#[test]
fn transitions_and_unknown_action() {
    let record = Request { owner: "ava", pending: true };
    assert_eq!(approve("ava", record), record);
    assert_eq!(approve("unknown", record), record);
    let closed = approve("cora", record);
    assert_eq!(closed, Request { owner: "ava", pending: false });
    assert!(!allowed("cora", closed, Action::Approve));
    assert_eq!(approve("cora", closed), closed);
    assert!(!allowed("cora", record, Action::Unrecognized));
}
