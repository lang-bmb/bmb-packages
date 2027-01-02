"""Writes ../cases.txt: `cases.py REFERENCE < cases > ../cases.txt`, with the crate's answers and a few of its own."""
import subprocess
import sys

# Where the package differs from the crate on purpose (see ORIGIN.md): the answers are the package's.
OWN = [
    ("10 1 0 0||      \na\nbbb ccc", "a\n      bbb\n      ccc"),
    ("10 1 0 0|> |> \na\n\nb", "> a\n\n> b"),
    ("10 1 0 0|> |> \n", ""),
    ("3 1 0 0||\nab\xffcd", "ab\xff\ncd"),
]


def escaped(data):
    return "".join(chr(b) if 32 <= b < 127 and b not in (92, 124) else {92: "\\\\", 10: "\\n"}.get(b, f"\\x{b:02x}") for b in data)


def main():
    data = sys.stdin.buffer.read()
    texts = data.split(b"\x1e")[:-1]
    answers = subprocess.run([sys.argv[1]], input=data, capture_output=True, check=True).stdout.split(b"\x1e")[:-1]
    print("# Texts of `random_.py 700 1`, 50 to a line, and what the crate answers; then what the package answers where it differs on purpose")
    for i in range(0, len(texts), 50):
        print("|" + escaped(b"".join(t + b"\x1e" for t in texts[i:i + 50])) + "|" + escaped(b"".join(t + b"\x1e" for t in answers[i:i + 50])))
    for text, answer in OWN:
        print("|" + escaped(text.encode("latin-1") + b"\x1e") + "|" + escaped(answer.encode("latin-1").replace(b"\xff", b"\xef\xbf\xbd") + b"\x1e"))


main()
