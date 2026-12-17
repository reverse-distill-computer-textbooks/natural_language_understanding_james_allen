"""Two scope readings of a fixed sentence over a finite relation."""
def readings(m, n, pairs):
    shared = set(range(n))
    separate = True
    for i in range(m):
        choices = {j for j in range(n) if (i, j) in pairs}
        separate &= bool(choices)
        shared &= choices
    return separate, bool(shared)

def test():
    cases = 0
    for m in range(4):
        for n in range(4):
            for mask in range(1 << (m*n)):
                pairs = {(i, j) for i in range(m) for j in range(n)
                         if mask & (1 << (i*n+j))}
                expected = (len({i for i, _ in pairs}) == m,
                            any(sum(j == k for _, j in pairs) == m
                                for k in range(n)))
                actual = readings(m, n, pairs)
                assert actual == expected
                assert not actual[1] or actual[0]
                cases += 1
    print(f"passed {cases} finite relations")

if __name__ == "__main__":
    import sys
    if sys.argv[1:] == ["--test"]:
        test()
    else:
        for label,m,n,p in [("split",2,2,{(0,0),(1,1)}),
                            ("empty reviewers",0,2,set()),
                            ("empty papers",2,0,set()),
                            ("both empty",0,0,set())]:
            a,b=readings(m,n,p)
            print(f"{label}: separate={int(a)} shared={int(b)}")
