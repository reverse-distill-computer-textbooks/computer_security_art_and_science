# B · The Extended Euclidean Algorithm

## B.1 Keep common divisors through division

Replacing a larger nonnegative integer by its remainder modulo a positive smaller one preserves the set of common divisors. Repetition strictly decreases the positive remainder until the last nonzero value gives the greatest common divisor. Define behavior on zero inputs before implementing arithmetic helpers.

## B.2 Track a linear representation of each remainder

Carry coefficients that express each remainder as an integer combination of the starting pair. Apply every subtraction and quotient update to the coefficients as well as to the remainders. This gives a directly checkable identity for the gcd, useful in exact arithmetic tests.

## B.3 Invert only when the residue is a unit

An inverse modulo n exists exactly when the number and n are coprime. A Bézout identity equaling one supplies the inverse coefficient; reducing it modulo n picks a conventional representative. Defining failure explicitly prevents silent substitution of a value that cannot satisfy the equation.

## B.4 Count solutions before choosing a representative

For a times x congruent to b modulo n, gcd(a,n) must divide b. Divide by that gcd when it does, solve the reduced coprime equation, and lift the resulting residue class to the original modulus. Multiple solutions are mathematically valid rather than an ambiguity to conceal.

## B.5 Verify a toy arithmetic result

Solve 6x congruent to 9 modulo 15. Dividing by three gives 2x congruent to 3 modulo 5, so x is 4 modulo 5. Representatives modulo 15 are 4, 9, and 14; substituting each gives remainder 9.

