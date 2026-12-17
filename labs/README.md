# Scope changes the witness

Treat “Every reviewer read a paper” as two logical forms. The separate reading asks whether each reviewer has at least one witness paper (possibly different papers). The shared reading asks whether one paper is a witness for every reviewer. With two reviewers reading different papers, only the separate reading is true.

The input is a finite set of indexed reviewers and papers; each relation pair must name existing indices. The lab evaluates both forms directly, rather than parsing a sentence or deciding which reading is intended. With no reviewers, the separate reading is vacuously true. The shared reading still needs at least one paper. With reviewers but no papers, both are false.

```sh
python3 labs/scope.py
python3 labs/scope.py --test
rustc --edition=2021 -D warnings labs/scope.rs -o /tmp/scope
/tmp/scope
/tmp/scope --test
```

The implementation intersects each reviewer's choices while tracking whether any reviewer has no choices. The test oracle instead counts reviewer coverage and counts readers per paper, checking every possible relation up to three reviewers and three papers. As a follow-up, construct the smallest relation with both readings true and at least two distinct possible shared witnesses.
