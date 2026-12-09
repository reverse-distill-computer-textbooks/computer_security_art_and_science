"""Finite information-flow checker for a Boolean classroom language."""
from dataclasses import dataclass
from enum import Enum
from itertools import product
import unittest


class Expr(Enum):
    ZERO = 0
    ONE = 1
    LOW = 2
    HIGH = 3
    XOR_LH = 4
    XOR_HH = 5
    NOT_L = 6
    NOT_H = 7

    @property
    def public(self):
        return self in {Expr.ZERO, Expr.ONE, Expr.LOW, Expr.NOT_L}

    def evaluate(self, low, high):
        index = self.value
        return (False, True, low, high, low ^ high, high ^ high, not low, not high)[index]


@dataclass(frozen=True)
class Assign:
    expr: Expr

    def approves(self):
        return self.expr.public

    def evaluate(self, low, high):
        return self.expr.evaluate(low, high)


@dataclass(frozen=True)
class Branch:
    guard: Expr
    yes: Expr
    no: Expr

    def approves(self):
        return self.guard.public and self.yes.public and self.no.public

    def evaluate(self, low, high):
        branch = self.yes if self.guard.evaluate(low, high) else self.no
        return branch.evaluate(low, high)


def programs():
    yield from (Assign(expr) for expr in Expr)
    guards = (Expr.ZERO, Expr.ONE, Expr.LOW, Expr.HIGH)
    yield from (Branch(g, a, b) for g, a, b in product(guards, Expr, Expr))


def paired_check(program):
    comparisons = tuple(
        program.evaluate(low, h1) == program.evaluate(low, h2)
        for low, h1, h2 in product((False, True), repeat=3)
    )
    return all(comparisons), len(comparisons)


class Tests(unittest.TestCase):
    def test_exhaustive_classification(self):
        counts = {(a, n): 0 for a, n in product((False, True), repeat=2)}
        comparisons = 0
        corpus = tuple(programs())
        self.assertEqual(len(set(corpus)), 264)
        for prog in corpus:
            noninterference, checked = paired_check(prog)
            counts[(prog.approves(), noninterference)] += 1
            comparisons += checked
        self.assertEqual(comparisons, 2112)
        self.assertEqual(counts, {(True, True): 52, (True, False): 0,
                                  (False, True): 75, (False, False): 137})

    def test_implicit_flow_and_conservatism(self):
        for prog, want in (
            (Branch(Expr.HIGH, Expr.ONE, Expr.ZERO), False),
            (Branch(Expr.HIGH, Expr.ONE, Expr.ONE), True),
            (Assign(Expr.XOR_HH), True),
        ):
            self.assertFalse(prog.approves())
            self.assertEqual(paired_check(prog), (want, 8))


if __name__ == "__main__":
    unittest.main(verbosity=2)
