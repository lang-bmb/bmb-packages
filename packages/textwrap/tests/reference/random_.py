"""Writes random cases for ../driver.bmb: `random_.py N SEED > cases`."""
import random
import sys

ATOMS = ["a", "b", "foo", "word", "longer", "x1", "-", "-", "--", ",", ".", "한", "日本", "é", "e\u0301", "🎉", "ß", "٣", "²", "\u00a0", "\t",
         "\x1b[31m", "\x1b[0m", "\x1b]8;;u\x1b\\", "\x1bé", "\u200b",
         # The first and the last of each run of letters, what stands beside them, and the ends of a sequence.
         *"09azAZ/:@[`{", *(f"{c}-{d}" for c in "09azAZ/:@[`{" for d in "b9:"), "\x1b[1\x7fm", "\x1b[@", "\x1b[1~", "\x1b[?;"]
INDENTS = ["", "", "", "  ", "* ", "> ", ">", "한", "      "]


def main():
    r = random.Random(int(sys.argv[2]))
    for _ in range(int(sys.argv[1])):
        text = ""
        for _ in range(r.choice([0, 1, 3, 10, 30])):
            text += "".join(r.choice(ATOMS) for _ in range(r.choice([1, 1, 2, 3, 6]))) + r.choice([" ", " ", " ", "  ", "   ", "\n", "\n\n", ""])
        width = r.choice([0, 1, 2, 3, 5, 8, 10, 15, 20, 40, 80])
        first, rest, cut = r.choice(INDENTS), r.choice(INDENTS), r.randrange(2)
        if "\n" in text or not text:
            # Where the crate and the package differ: see ORIGIN.md.
            rest = first
            cut = 0 if first else cut
        sys.stdout.write(f"{width} {cut} {r.randrange(2)} {r.randrange(2)}|{first}|{rest}\n{text}\x1e")


main()
