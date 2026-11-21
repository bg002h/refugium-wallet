#!/usr/bin/env python3
"""plan-grid-units.py: the spec's units and sentences, shared by plan-grid-check.py and plan-grid-cov-gen.py.

A unit is a top-level bullet or numbered item of GR-2..GR-17 (a sub-bullet is its own unit, keyed under its parent),
a GR-18 intro paragraph, a text row, a GR-20 erratum bullet, a GR-22 bullet or a GR-23 TRACE row. A sentence is a
unit's text split by `split_sentences`. Keys: `GR-5.2.s3` (third sub-bullet of item 2), `GR-2.b4` (fourth plain
bullet), `GR-18.T-GR-21`, `GR-20.E-G3`, `GR-23.grid_x`, `GR-22.b1`.
Run directly: prints every unit key and its sentence count.
"""
import re, sys

SECTIONS = ["GR-2", "GR-3", "GR-4", "GR-5", "GR-6", "GR-7", "GR-8", "GR-9", "GR-10", "GR-11", "GR-12", "GR-13",
            "GR-14", "GR-15", "GR-16", "GR-17", "GR-18", "GR-20", "GR-22", "GR-23"]
fold = lambda s: re.sub(r"\s+", " ", s).strip()
SPLIT = re.compile(r"(?<=[.?!)])\s+(?=[A-Z<`\"(*\[])")


def split_sentences(t):
    return [p for p in (fold(x) for x in SPLIT.split(fold(t))) if p]


def sections(spec_lines):
    """-> dict section id -> list of (1-based line number, text)."""
    out, cur = {}, None
    for i, l in enumerate(spec_lines, 1):
        m = re.match(r"^## (GR-\d+)\b", l)
        if m:
            cur = m.group(1)
            out[cur] = []
            continue
        if cur:
            out[cur].append((i, l))
    return out


def units(spec_lines):
    """-> list of (key, first line number, text)."""
    secs = sections(spec_lines)
    res = []
    for sec in SECTIONS:
        lines = secs[sec]
        if sec == "GR-18":
            for ln, l in lines:
                m = re.match(r"^\| (T-GR-\d+) \|", l)
                if m:
                    res.append(("GR-18." + m.group(1), ln, l))
                elif l.strip() and not l.startswith("|"):
                    res.append(("GR-18.p", ln, l))
            continue
        if sec == "GR-23":
            for ln, l in lines:
                m = re.match(r"^\| (grid_\w+) \|", l)
                if m:
                    res.append(("GR-23." + m.group(1), ln, l))
            continue
        if sec == "GR-20":
            for ln, l in lines:
                m = re.match(r"^- \*\*(E-G\d+)\*\*", l)
                if m:
                    res.append(("GR-20." + m.group(1), ln, l))
            continue
        top = None
        nb = ns = 0
        cur = None
        for ln, l in lines:
            if not l.strip():
                continue
            m_num = re.match(r"^(\d+)\. ", l)
            m_bul = re.match(r"^- ", l)
            m_sub = re.match(r"^\s+- ", l)
            if m_num:
                top = m_num.group(1)
                ns = 0
                cur = [sec + "." + top, ln, l]
                res.append(cur)
            elif m_bul:
                nb += 1
                top = "b%d" % nb
                ns = 0
                cur = [sec + "." + top, ln, l]
                res.append(cur)
            elif m_sub:
                ns += 1
                cur = [sec + "." + top + ".s%d" % ns, ln, l] if top else [sec + ".b0.s%d" % ns, ln, l]
                res.append(cur)
            elif l.startswith("|") or l.startswith("#"):
                continue
            elif cur is not None and l.startswith("   "):
                cur[2] += " " + l.strip()
            elif cur is None or not l.startswith("   "):
                # a free paragraph (GR-7) or a continuation line at column 0 of a list: its own unit
                nb += 1
                cur = [sec + ".b%d" % nb, ln, l]
                res.append(cur)
    # the list marker ("3. " or "- ") is not part of the first sentence
    return [(k, ln, re.sub(r"^(?:\d+\. |- )", "", t.lstrip())) if not t.startswith("|") else (k, ln, t) for k, ln, t in res]


def sentences(spec_lines):
    """-> list of (unit key, index, line, quote, sentence): the quote is the sentence's first 12 words and `line` the
    spec line it starts on, found from the unit's first line on in the whole-spec folded text."""
    norm, starts = "", []
    for i, l in enumerate(spec_lines, 1):
        starts.append((len(norm), i))
        norm += fold(l) + " "

    def line_of(off):
        ln = 1
        for s0, i in starts:
            if s0 <= off:
                ln = i
            else:
                break
        return ln

    first = {i: o for o, i in starts}
    out = []
    for key, ln, text in units(spec_lines):
        pos = first[ln]
        for i, s in enumerate(split_sentences(text)):
            q = " ".join(s.split(" ")[:12])
            o = norm.find(q, pos)
            if o < 0:
                o = norm.find(q)
            out.append((key, i, line_of(o), q, s))
            pos = o + 1
    return out, norm, line_of


if __name__ == "__main__":
    spec = open(sys.argv[1], encoding="utf-8").read().split("\n")
    for k, ln, t in units(spec):
        print(k, ln, len(split_sentences(t)), fold(t)[:70])
