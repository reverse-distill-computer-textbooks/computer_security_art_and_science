//! Finite information-flow checker for a Boolean classroom language.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Expr {
    Zero,
    One,
    Low,
    High,
    XorLH,
    XorHH,
    NotL,
    NotH,
}

use Expr::*;

const EXPRESSIONS: [Expr; 8] = [Zero, One, Low, High, XorLH, XorHH, NotL, NotH];

impl Expr {
    fn public(self) -> bool {
        matches!(self, Zero | One | Low | NotL)
    }

    fn evaluate(self, low: bool, high: bool) -> bool {
        match self {
            Zero => false,
            One => true,
            Low => low,
            High => high,
            XorLH => low ^ high,
            // Both operands name the same high input.
            XorHH => {
                let (left, right) = (high, high);
                left ^ right
            }
            NotL => !low,
            NotH => !high,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Program {
    Assign(Expr),
    Branch { guard: Expr, yes: Expr, no: Expr },
}

impl Program {
    fn approves(self) -> bool {
        match self {
            Self::Assign(expr) => expr.public(),
            Self::Branch { guard, yes, no } => guard.public() && yes.public() && no.public(),
        }
    }

    fn evaluate(self, low: bool, high: bool) -> bool {
        let expr = match self {
            Self::Assign(expr) => expr,
            Self::Branch { guard, yes, no } => {
                if guard.evaluate(low, high) { yes } else { no }
            }
        };
        expr.evaluate(low, high)
    }
}

fn programs() -> Vec<Program> {
    let mut corpus: Vec<_> = EXPRESSIONS.into_iter().map(Program::Assign).collect();
    for guard in [Zero, One, Low, High] {
        for yes in EXPRESSIONS {
            for no in EXPRESSIONS {
                corpus.push(Program::Branch { guard, yes, no });
            }
        }
    }
    corpus
}

fn paired_check(program: Program) -> (bool, usize) {
    let mut eq = true;
    let mut checked = 0;
    for low in [false, true] {
        for h1 in [false, true] {
            for h2 in [false, true] {
                eq &= program.evaluate(low, h1) == program.evaluate(low, h2);
                checked += 1;
            }
        }
    }
    (eq, checked)
}

#[test]
fn exhaustive_classification() {
    let mut counts = [[0; 2]; 2];
    let corpus = programs();
    assert_eq!(corpus.len(), 264);
    assert_eq!(corpus.iter().collect::<std::collections::HashSet<_>>().len(), 264);
    let mut comparisons = 0;
    for program in corpus {
        let (noninterference, checked) = paired_check(program);
        counts[usize::from(program.approves())][usize::from(noninterference)] += 1;
        comparisons += checked;
    }
    assert_eq!(comparisons, 2112);
    assert_eq!(counts, [[137, 75], [0, 52]]);
}

#[test]
fn implicit_flow_and_conservatism() {
    for (program, want) in [
        (Program::Branch { guard: High, yes: One, no: Zero }, false),
        (Program::Branch { guard: High, yes: One, no: One }, true),
        (Program::Assign(XorHH), true),
    ] {
        assert!(!program.approves());
        assert_eq!(paired_check(program), (want, 8));
    }
}
