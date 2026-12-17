# Appendix A. Logical inference and interpretation

## A.1 Express a reading as a formula
Predicates express properties or relations, variables range over a domain, and quantifiers bind occurrences. "Every drawer holds a tool" allows a different witness for each drawer: $\forall d(Drawer(d)\to\exists t(Tool(t)\land Holds(d,t)))$. Putting the existential outside changes the reading to one shared witness.

## A.2 Distinguish derivation from interpretation
An inference rule licenses a transformation among formulas; evaluation in a model says whether a formula is true there. Modus ponens turns $P$ and $P\to Q$ into $Q$. Reversing the implication is not generally licensed. Distinguish satisfiability in at least one model from entailment in all models that satisfy the premises.

## A.3 Evaluate first-order formulas in a set-based model
Choose a domain, interpret constants as elements and predicates as relations, and use assignments for variables. In a domain with two drawers and two tools, let the holding relation pair each drawer with a different tool. The first reading in A.1 is true in this model and the shared-witness reading is false.

**Self-check.** Does "every scanner works" imply there is a scanner? Not under standard first-order semantics unless existence is asserted separately.
