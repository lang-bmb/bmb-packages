// Answers as `tests/driver.bmb` does for the manners of a browser, with the module `entities`, whose directory is named first.
import { readFileSync } from "node:fs";
const e = await import(process.argv[2]);
const data = readFileSync(0);
let out = "";
let a = 0;
while (a < data.length) {
  const b = data.indexOf(255, a);
  const t = data.toString("utf8", a + 1, b);
  const r = data[a] === 65 ? e.decodeHTMLAttribute(t) : e.decodeHTML(t);
  out += r.replaceAll("\\", "\\\\").replaceAll("\n", "\\n") + "\n";
  a = b + 1;
}
process.stdout.write(out);
