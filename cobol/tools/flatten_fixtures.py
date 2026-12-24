"""Turns tests/fixtures/values.tsv into a flat file for the COBOL replay: one number on each line.
Use: python3 -I cobol/tools/flatten_fixtures.py values.tsv out.dat
The first line of a row is: code dim sign s1 s2 s3 n_points n_targets n_values n_std n_std_points n_want scale
(code 1 type 1, 2 type 2, 3 type 3, 4 type 1 with uncertainties). The numbers that follow are the points,
the targets, the values, the std values, the std points and the wanted result.
"""
import sys

CODES = {"type1": 1, "type2": 2, "type3": 3}


def nums(text):
    return [x for x in text.replace(";", ",").split(",") if x != ""]


rows = []
with open(sys.argv[1], encoding="utf-8") as src:
    lines = src.readlines()
for line in lines:
    if line.startswith(("#", "function")):
        continue
    f = line.rstrip("\n").split("\t")
    fn, args, want, scale = f[0], f[1].split(";"), nums(f[3]), f[4]
    if fn == "polar":
        continue
    if fn == "type1_1d_u":
        n, pts, vals, sd, spts = args
        head = [4, 1, 1, int(n), 1, 1]
        body = [nums(pts), [], nums(vals), nums(sd), nums(spts), want]
    else:
        code, dim = CODES[fn[:5]], int(fn[6])
        sign = 1 if args[0] == "1" else -1
        if fn == "type1_1d":
            shape = [int(args[1]), 1, 1]
        elif code == 3 or dim == 1:
            shape = [1, 1, 1]
        else:
            shape = [int(x) for x in args[1].split(",")] + [1] * (3 - dim)
        head = [code, dim, sign] + shape
        body = [nums(args[2]), nums(args[1]) if code == 3 else [], nums(args[3]), [], [], want]
    rows.append((head, body, scale))
with open(sys.argv[2], "w", encoding="utf-8", newline="\n") as o:
    for head, body, scale in rows:
        o.write(" ".join(str(x) for x in head + [len(b) for b in body] + [scale]) + "\n")
        for b in body:
            o.writelines(x + "\n" for x in b)
