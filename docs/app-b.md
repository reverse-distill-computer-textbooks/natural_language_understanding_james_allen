# Appendix B. Computing with symbolic structures

## B.1 Give terms explicit structure
Represent atoms, variables, and compound terms separately. A nested term such as `slot(shelf(2), left)` keeps the slot relation distinct from its shelf argument. Use structural comparisons and explicit variable identity rather than relying on the printed strings of terms.

## B.2 Match a pattern consistently
Matching is directional: bind variables in the designated pattern to make it equal to a target. `pair(X,X)` matches `pair(a,a)` with X bound to a, but not `pair(a,b)`. Repeated variables are equality constraints, not independent wildcards.

## B.3 Search for a Horn-clause proof
Backward chaining unifies a goal with a rule head, then attempts the rule's body goals. To prove `available(X)`, try rules for known devices that are both ready and unreserved in the toy domain. Freshen rule variables on each use; retain only the bindings of a successful branch. A depth-first search can loop even when an answer exists, so operational ordering matters.

## B.4 Solve equations between terms by unification
Both inputs may contain variables. Decompose matching function symbols into argument equations and propagate each binding through the remaining constraints. Contradictory symbols fail. With finite acyclic terms, reject an equation like `X = f(X)`; a finite tree cannot contain itself. For `edge(X,b)` and `edge(a,Y)`, the result is X mapped to a and Y to b.

**Self-check.** Unify `pair(X,a)` and `pair(b,X)` with distinct atoms a and b. The equations require X to be both b and a, so unification fails.
