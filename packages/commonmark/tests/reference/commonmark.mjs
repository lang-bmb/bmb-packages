// Answers as `tests/driver.bmb` does, with commonmark.js, whose directory is named first.
import { readFileSync } from "node:fs";
const { Parser, HtmlRenderer } = await import(process.argv[2] + "/lib/index.js");
const data = readFileSync(0);
const parser = new Parser();
const any = new HtmlRenderer();
const safe = new HtmlRenderer({ safe: true });
let out = "";
let a = 0;
while (a < data.length) {
  const b = data.indexOf(255, a);
  const t = data.toString("utf8", a + 1, b);
  const r = (data[a] === 115 ? safe : any).render(parser.parse(t));
  out += r.replaceAll("\\", "\\\\").replaceAll("\n", "\\n") + "\n";
  a = b + 1;
}
process.stdout.write(out);
