// Answers as `tests/driver.bmb` does, with the URL of Node.js (the library ada) or of the module named first (whatwg-url), U+FFFD for every error.
const { URL } = process.argv[2] ? require(process.argv[2]) : globalThis;
const data = require("fs").readFileSync(0);
let out = "";
let a = 0;
while (a < data.length) {
  const m = data.indexOf(254, a);
  const e = data.indexOf(255, m);
  const base = data.toString("utf8", a, m);
  const text = data.toString("utf8", m + 1, e);
  a = e + 1;
  try {
    const u = base === "" ? new URL(text) : new URL(text, base);
    out += [u.href, u.protocol.slice(0, -1), u.username, u.password, u.hostname, u.port, u.pathname, u.search, u.hash].join("\t") + "\n";
  } catch {
    out += "\ufffd\n";
  }
}
process.stdout.write(out);
