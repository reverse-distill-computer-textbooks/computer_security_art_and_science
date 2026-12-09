"""A test-only reference monitor for synthetic equipment requests."""
from dataclasses import dataclass, replace
from enum import Enum
from itertools import product
import unittest


class Action(Enum):
    READ = 0
    APPROVE = 1
    AUDIT = 2


@dataclass(frozen=True)
class Request:
    owner: str
    pending: bool = True


ROLES = {
    "ava": frozenset({"reviewer"}),
    "ben": frozenset(),
    "cora": frozenset({"reviewer"}),
    "dana": frozenset({"auditor"}),
    "ops": frozenset({"operator"}),
}


def allowed(actor: str, record: Request, action: Action) -> bool:
    roles = ROLES.get(actor)
    if roles is None:
        return False
    if action is Action.READ:
        return actor == record.owner or "reviewer" in roles
    if action is Action.APPROVE:
        return "reviewer" in roles and actor != record.owner and record.pending
    if action is Action.AUDIT:
        return "auditor" in roles
    return False


def approve(actor: str, record: Request) -> Request:
    return replace(record, pending=False) if allowed(actor, record, Action.APPROVE) else record


class Tests(unittest.TestCase):
    def test_policy_table(self):
        # Request order: Ava's, Ben's. Bit order: read, approve, audit.
        rows = {
            "ava": ("100", "110"),
            "ben": ("000", "100"),
            "cora": ("110", "110"),
            "dana": ("001", "001"),
            "ops": ("000", "000"),
            "unknown": ("000", "000"),
        }
        for actor, i, action in product(rows, range(2), Action):
            owner = ("ava", "ben")[i]
            with self.subTest(actor=actor, owner=owner, action=action):
                self.assertEqual(allowed(actor, Request(owner), action),
                                 rows[actor][i][action.value] == "1")

    def test_transitions_and_unknown_action(self):
        record = Request("ava")
        self.assertEqual(approve("ava", record), record)
        self.assertEqual(approve("unknown", record), record)
        self.assertEqual(approve("cora", record), Request("ava", False))
        closed = approve("cora", record)
        self.assertFalse(allowed("cora", closed, Action.APPROVE))
        self.assertEqual(approve("cora", closed), closed)
        self.assertFalse(allowed("cora", record, "unrecognized"))


if __name__ == "__main__":
    unittest.main(verbosity=2)
