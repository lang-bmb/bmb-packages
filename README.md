# bmb-packages

The official packages of the BMB language.

BMB is a language with a Rust-shaped surface whose functions carry contracts that an SMT solver proves before any code is built. The packages here are ports of widely used Rust crates and of a few programs. Each one keeps the origin's tests and published test vectors as data, and its public functions carry functional contracts where an exact one is short.

**Status.** For now these packages are working material for the language's own development and measurement: they are written to find where the language, the compiler and the tools fall short, and to measure the cost of proof on real code. They are not yet declared usable by others, and their interfaces will change. A package may call the standard library (`std::NAME::f`) and other packages of this repository (`hex::encode(..)`). It declares the packages it calls by the paths of their directories, in `deps.packages` of `package.json` (`"packages": { "hex": { "path": "../hex" } }`); there are no versions and no registry. gotgan proves and builds a package together with the packages it depends on. A library's units are named after the package, `NAME` or `NAME_...`, because the units of all the packages share one namespace. See [gotgan's README](https://github.com/lang-bmb/gotgan#dependencies). `percent_encoding` uses `hex`'s digit functions this way.

## Packages

| Package | Origin | What it is |
| --- | --- | --- |
| [`hex`](packages/hex) | the Rust crate `hex` 0.4.3 | bytes as hexadecimal text and back (RFC 4648 base16), with a proved round trip |
| [`sha1`](packages/sha1) | the Rust crate `sha1_smol` 1.0.1 | SHA-1 (FIPS 180-4), proved to be the digest of the specification, for protocols that ask for it: WebSocket, Git |
| [`siphash`](packages/siphash) | the Rust crate `siphasher` 1.0.4 | SipHash-2-4 and SipHash-1-3, 64- and 128-bit output, one-shot and incremental, with writing in pieces proved equal to writing the whole |
| [`hmac`](packages/hmac) | the Rust crate `hmac` 0.13.0 | HMAC-SHA256 on top of `std::sha256`, proved to be HMAC in terms of the SHA-256 specification |
| [`semver`](packages/semver) | the Rust crate `semver` 1.0.28 | semantic versions and Cargo's version requirements: parsing, the SemVer precedence order (proved antisymmetric and reflexive) and matching, reading and printing, stated exactly |
| [`percent_encoding`](packages/percent_encoding) | the Rust crate `percent-encoding` 2.3.2 | percent-encoding under a set of ASCII bytes and lenient decoding, specified byte by byte, with a proved round trip |
| [`fluent_uri`](packages/fluent_uri) | the Rust crate `fluent-uri` 0.4.1 | addresses (URI references, RFC 3986) taken apart: which texts are addresses, and where the scheme, the user, the host, the port, the path, the query and the fragment stand, proved to be the only answer; and the address that a reference such as `../a` has against another one |
| [`form_urlencoded`](packages/form_urlencoded) | the Rust crate `form_urlencoded` 1.2.2 | the text of HTML forms and queries (`a=1&b=2`): names and values read from it, and written so that they are proved to be read back as the same |
| [`calendar`](packages/calendar) | the Rust crate `time` 0.3.55 (its date arithmetic) | dates from the year -9999 to 9999 as calendar, ordinal and ISO week dates and Julian day numbers, with every conversion proved exact and the inverse of its own |
| [`inflate`](packages/inflate) | the Rust crate `miniz_oxide` 0.9.1 (its decompression) | decoding of deflate (RFC 1951) and zlib (RFC 1950) data, proved to give exactly the output the formats define, and the right error exactly when there is none |
| [`deflate`](packages/deflate) | the Rust crate `miniz_oxide` 0.9.1 (its compression) | compressing to deflate data (RFC 1951), with codes that fit the data where they are shorter, proved to be read back by `inflate` as what was put in, for every input of up to 4 GiB |
| [`gzip`](packages/gzip) | the Rust crate `flate2` 1.2.0 (its gzip) | the members of gzip data (RFC 1952) in memory, on `inflate`: a member is given exactly when its header, its compressed data, its checksum and its length are right; and writing a member, compressed or not, proved to be read back |
| [`shlex`](packages/shlex) | the Rust crate `shlex` 2.0.1 | splitting a line into words as the POSIX shell does, specified for every text, and quoting words so that they read back and every byte special to a shell is in quotes |
| [`indexmap`](packages/indexmap) | the Rust crate `indexmap` 2.15.0 | a hash map that keeps its entries in the order they were put in, for numbers and texts as keys; its contracts speak of the entries alone |
| [`unicode_ident`](packages/unicode_ident) | the Rust crate `unicode-ident` 1.0.27 | whether a character may begin a name or stand in one (Unicode 18), proved to be what a table says that a reader can check |
| [`unicode_segmentation`](packages/unicode_segmentation) | the Rust crate `unicode-segmentation` 1.14.0 and Unicode Standard Annex 29 | where the letters a reader sees (grapheme clusters) and the words of a text end, proved to be the first place where no rule of the annex holds on (Unicode 18) |
| [`idna`](packages/idna) | the Rust crate `idna` 1.1.0 and Unicode Technical Standard 46 | domain names with letters beyond ASCII, `한국.kr` and `xn--3e0b707e.kr`: when a label is valid, the rules for joiners and for writing from right to left, and the length of an answer are proved to be what the standard says, the whole forms are compared |
| [`commonmark`](packages/commonmark) | the specification CommonMark 0.31.2 and its reference implementation, in the place of the Rust crate `pulldown-cmark` | Markdown to HTML: all 652 examples of the specification, and the tables, strikes and tasks of GitHub when asked; the page of a text that nobody trusts is proved to hold no tag, attribute or address but those allowed |
| [`github_slugger`](packages/github_slugger) | the anchors of the Rust crate `comrak` 1.5.0, which are those of the npm package of this name | the names by which `#name` finds the headings of a Markdown text; proved that no heading gets a name that another has |
| [`html_escape`](packages/html_escape) | the Rust crate `html-escape` 0.3.1 and the HTML standard | text in and out of HTML: what a place cannot hold is written as `&lt;` or `&#x27;`, and references are read as browsers read them, by the standard's 2,231 names; what is written is proved to be read back as it was |
| [`url`](packages/url) | the Rust crate `url` 2.5.9 and the URL standard of the WHATWG | addresses of the web, read as browsers read them, alone or against a base: every part is proved to hold only what cannot be taken for its end, and no path to lead out of its root; the answers are compared with the tests of the web platform and the standard's reference implementation |
| [`unicode_normalization`](packages/unicode_normalization) | the Rust crate `unicode-normalization` 0.1.26 and Unicode Standard Annex 15 | the normal forms NFC, NFD, NFKC and NFKD (Unicode 18); what a letter is made of, the order of the marks and which letters go together are each proved to be what the annex says over the tables, the whole forms are compared |
| [`unicode_width`](packages/unicode_width) | the Rust crate `unicode-width` 0.2.3 | how many columns of a terminal a letter or a text takes, emoji and ligatures included (Unicode 18); that the sum never goes below nothing and stays within three for each byte is proved, the widths are compared |
| [`strsim`](packages/strsim) | the Rust crate `strsim` 0.11.1 | how different two texts are: Hamming, Levenshtein and optimal string alignment distances, each proved to be what its recurrence defines |
| [`similar`](packages/similar) | the Rust crate `similar` 2.7.0 | what differs between two sequences: the steps from the one to the other by Myers' algorithm, proved to lead there, and the unified form (`diff -u`) of two texts |
| [`csv`](packages/csv) | the Rust crate `csv-core` 0.1.13 | tables as comma-separated text (RFC 4180): reading any text, and writing proved to be read back as the same table |
| [`humantime`](packages/humantime) | the Rust crate `humantime` 2.4.0 | moments as text (RFC 3339) and lengths of time (`2h 37min`): reading, and writing proved to be read back as the same |
| [`uuid`](packages/uuid) | the Rust crate `uuid` 1.30.0 | universally unique identifiers (RFC 9562) as text: reading each of the four forms, and writing proved to be read back as the same |
| [`png`](packages/png) | the Rust crate `png` 0.18.1 | PNG images in memory: the parts of a file with their checksums, and the picture (interlaced or not), proved to be the one that the filtered lines stand for; and writing a file, proved to be read back as the picture that was put in |
| [`textwrap`](packages/textwrap) | the Rust crate `textwrap` 0.16.2 | a text broken into lines of so many columns of a terminal: no byte but spaces is left out, no way of breaking needs fewer lines, and with even lines none costs less |
| [`qr_code`](packages/qr_code) | the Rust crate `qrcodegen` 1.8.0 | QR codes: a text as a square of dark and light squares, proved to be read back as that text and to hold the words that mend it |
| [`quick_xml`](packages/quick_xml) | the Rust crate `quick-xml` 0.43.0 (its reader) | the events of an XML text in memory, each a place in the text, proved to cover it from the beginning to the end and to be what a specification of the format gives; and the whole text read with each closing tag paired with the tag it closes, pairs inside one another; and the attributes of a tag, no name twice |
| [`zip`](packages/zip) | the Rust crate `zip` 9.10.1 | the entries of a ZIP archive in memory, with ZIP64 sizes, and the data of an entry, stored or deflate, proved to have the size and the CRC-32 that the archive says; and writing an archive, proved to be read back as what was put in |
| [`httpdate`](packages/httpdate) | the Rust crate `httpdate` 1.0.4 | the dates of HTTP (RFC 9110) as text: reading the three forms, and writing proved to be read back as the same moment |
| [`httparse`](packages/httparse) | the Rust crate `httparse` 1.10.1 | the head of an HTTP/1 request or response, header lines alone, and the line before a chunk, read in place; "wrong" is proved to stay wrong whatever follows |
| [`chunked_transfer`](packages/chunked_transfer) | the Rust crate `chunked_transfer` 1.6.0 | the chunked bodies of HTTP/1.1 (RFC 9112): reading one that comes in pieces, wherever they are cut, and writing one proved to be read back |
| [`http1`](packages/http1) | the Rust crate `hyper` 1.13.1, its server and client for HTTP/1 | messages of HTTP/1.1 read whole (RFC 9112), requests and responses: where the body ends, proved to be one place that no later byte changes, and whether the connection stays open; and both written so that they are proved to be read back |
| [`jsonwebtoken`](packages/jsonwebtoken) | the Rust crate `jsonwebtoken` 12.0.0 | JSON Web Tokens (RFC 7519) with HS256: a token is opened only when it is proved to be signed with the key, its times, whom it is for, and tokens written |
| [`toml`](packages/toml) | the Rust crate `toml` 1.2.3 | TOML 1.1 read: a text is read exactly when it is what the grammar says, each name stands once in its table, the tables walked in their order, strings with their escapes and integers |
| [`json_writer`](packages/json_writer) | the Rust crate `json-writer` 0.4.0 | a JSON text written value after value, with no tree of it in memory: what is written is proved to be JSON, and calls in a wrong order are refused |
| [`toml2json`](packages/toml2json) | the program `toml2json` of the Rust crate `toml` 1.2.3 | a program: a TOML file written as JSON, its tables in the order of the file and its numbers digit for digit |
| [`gron`](packages/gron) | the Go program `gron` 0.7.1 | a program: each value of a JSON text on a line of its own behind the path to it, and such lines put together to JSON again, proved to leave nothing out and to add nothing |
| [`unicode_category`](packages/unicode_category) | the Rust crate `unicode-general-category` 1.1.0 | the general category of a character (Unicode 16.0) and the characters of a category, both proved to be what the table says |
| [`json_path`](packages/json_path) | the Rust crate `serde_json_path` 0.7.2 | questions to JSON documents (JSONPath, RFC 9535): every value that a query selects and none beside them, which is proved, in the order of the standard |
| [`json_patch`](packages/json_patch) | the Rust crate `json-patch` 6.0.0 | changes to JSON documents written as JSON (RFC 6902), their places named by JSON Pointers (RFC 6901): applying a patch, making the patch between two documents. Each change is proved to touch the place that the pointer names and to leave every other byte as it was |
| [`diffy`](packages/diffy) | the Rust crate `diffy` 0.4.2 | patches in the unified form: reading one, applying it, making one of two texts. Every line of the patch is done where it fits and nothing else changes; a patch that is made gives the new text |
| [`punycode`](packages/punycode) | the module `punycode` of the Rust crate `idna` 1.1.0 | text of any characters as the ASCII letters that names of hosts need (RFC 3492): reading gives exactly the text that the standard says, and what is written reads back to the text |
| [`sd`](packages/sd) | the Rust program `sd` 1.0.0 | a program: what a pattern matches in files replaced, proved to change nothing outside the matches and to pass over none |
| [`patch`](packages/patch) | none; compared with `git apply` | a program: the changes of a patch applied to the files below a directory, all of them or none, with no name in it that leads out |
| [`rewrite_file`](packages/rewrite_file) | the Rust program `sd` 1.0.0 and the Python program `jsonpatch` 1.49, the writing of files | a file changed in place so that the old bytes stand whole at each step, in the file or in a copy beside it; tested with every step failing |
| [`jsonpatch`](packages/jsonpatch) | the Python programs `jsonpatch` and `jsondiff` 1.49 and `jsonpointer` 3.13 | a program: JSON files changed by JSON Patch with every other byte as it was, the patch between two, and what a pointer names or a JSONPath query selects, proved to be all of it |
| [`ripgrep`](packages/ripgrep) | the Rust program `ripgrep` 16.0.0 | a program: the lines of files and directories that a pattern matches, proved to leave none out; a small part of the origin's options |
| [`markdown`](packages/markdown) | nothing; the program to `commonmark` | `markdown [--unsafe] [--plain] [FILE]`, a program that writes the HTML of a Markdown text: a text is not trusted unless the command line says so, and the page is then proved to be one of those that `commonmark` allows; 1,681 READMEs and other texts give the same page as with `comrak` |
| [`md2docx`](packages/md2docx) | nothing; it stands on `commonmark`, `document_text` and `zip` | `md2docx MARKDOWN DOCX`, a program that writes a Markdown text as a `.docx` file; the text is proved to be read back as it was put in |
| [`docx2md`](packages/docx2md) | nothing; it stands on `commonmark`, `quick_xml` and `zip` | `docx2md FILE`, a program that writes the text of a `.docx` file as Markdown; each line is proved to be read with the letters, looks and links that it has in the document, or the program says so |
| [`linkcheck`](packages/linkcheck) | nothing; it stands on `commonmark` and `github_slugger` | `linkcheck [NAME..]`, a program that finds the links in Markdown files that lead to no file or to no heading of it, without the net |
| [`unzip`](packages/unzip) | nothing; it stands on `zip` and `tar` | `unzip [-l \| -t] ARCHIVE [DIRECTORY]`, a program that lists, tests and unpacks ZIP archives; a path is proved to be the directory and a name that does not lead out of it |
| [`zip_pack`](packages/zip_pack) | nothing; it stands on `zip` and `tar` | `zip ARCHIVE PATH..`, a program that packs files and directories into a new ZIP archive, the same files always into the same bytes |
| [`document_text`](packages/document_text) | nothing; it stands on `quick_xml` | the text of a `.docx` or `.odt` document from its XML, a line for each paragraph; the text of the paragraphs is proved to stand in it byte for byte and in order |
| [`doctext`](packages/doctext) | nothing; it stands on `zip` and `document_text` | `doctext FILE`, a program that prints the text of a `.docx` or `.odt` file, a line for each paragraph; the text of the paragraphs is proved to stand in the output byte for byte and in order |
| [`xlsx`](packages/xlsx) | nothing; it stands on `quick_xml` and `csv` | the cells of a sheet of an `.xlsx` file and the table they stand in: every cell is proved to stand in the row and the column it names, and every other field to be empty |
| [`csv2xlsx`](packages/csv2xlsx) | nothing; it stands on `csv`, `xlsx` and `zip` | `csv2xlsx CSV XLSX [SHEET]`, a program that writes a CSV file as an `.xlsx` file; a field is a number only when it would be written again as it stands |
| [`qr`](packages/qr) | nothing; it stands on `qr_code` and `png` | `qr [-l L\|M\|Q\|H] TEXT [PNG]`, a program that prints a text as a QR code or writes it as a PNG file; each pixel is proved to have the shade of its square |
| [`xlsx2csv`](packages/xlsx2csv) | nothing; it stands on `zip`, `xlsx` and `csv` | `xlsx2csv [-n] FILE [SHEET]`, a program that prints a sheet of an `.xlsx` file as CSV, dates as `2027-01-02` |
| [`lexopt`](packages/lexopt) | the Rust crate `lexopt` 0.3.2 | the arguments of a command line one after another: letters after `-`, names after `--` and their values, each proved to be the very bytes of its argument |
| [`tungstenite`](packages/tungstenite) | the Rust crate `tungstenite` 0.30.0 | the WebSocket protocol (RFC 6455) without the socket: the opening handshake, and frames proved to be read as they were written, whose pieces make messages |
| [`tungstenite_echo`](packages/tungstenite_echo) | the example `autobahn-server` of the Rust crate `tungstenite` 0.30.0 | a program: an echo server of WebSocket for one connection on standard input and output; every message goes back with the bytes it came with, as is proved |
| [`ureq_proto`](packages/ureq_proto) | the Rust crate `ureq-proto` 0.7.3 | the request that follows a redirect (RFC 9110, section 15.4): the method, the address and the fields that go on, and a secret is proved to go nowhere but where it was given for |
| [`httpbin`](packages/httpbin) | the Python package `httpbin` 0.10.4 | a program: the requests of one connection on standard input, each told back at once as JSON on standard output (its query, headers, cookies, forms, files and body) |
| [`memchr`](packages/memchr) | the Rust crate `memchr` 2.8.4 | bytes and texts found fast: one byte or any of two or three, from the front or the back, and a text prepared once and looked for many times, each proved to be the first |
| [`aho_corasick`](packages/aho_corasick) | the Rust crate `aho-corasick` 1.1.5 | many texts looked for at once in one pass: what is found is proved to be the first by the rule asked for, and none is missed |
| [`mime`](packages/mime) | the Rust crate `mime` 0.3.17 | media types such as `text/html; charset=utf-8` (RFC 9110): reading one or a list of them, and building one whose text is proved to be read back as the same |
| [`multer`](packages/multer) | the Rust crate `multer` 3.1.0 | forms with files, `multipart/form-data`: the parts of a body read in place, the same in whatever pieces it comes, and a form written so that it is proved to be read back |
| [`cookie`](packages/cookie) | the Rust crate `cookie` 0.18.4 | the Set-Cookie lines of HTTP (RFC 6265): reading the cookie of a line, and writing proved to be read back as the same cookie |
| [`cookie_store`](packages/cookie_store) | the Rust crate `cookie_store` 0.22.1 | the cookies that a client of HTTP keeps (RFC 6265, section 5): which it takes, how they are kept, and the Cookie line of a request, proved to be read back as the cookies that go with it |
| [`tar`](packages/tar) | the Rust crate `tar` 0.4.47 | the members of a tar archive in memory, with their GNU and pax long names, proved to be exactly what a specification of the format gives, and whether a name stays inside a directory; and writing files and directories into one, proved to be read back as what was put in |
| [`glob`](packages/glob) | the Rust crate `glob` 0.3.3 | names matched against shell patterns with `*`, `**`, `?` and `[a-z]`, proved to answer what the pattern says |
| [`ignore`](packages/ignore) | the Rust crate `ignore` 0.4.25, the reading of `.gitignore` | which files a `.gitignore` leaves out: proved that the last line that matches decides, that a line matches what `gitignore(5)` says it does, and that nothing below a directory left out is kept |
| [`regex_lite`](packages/regex_lite) | the Rust crate `regex-lite` 0.1.9 | regular expressions: what is found is proved to be a match in the textbook's sense, and no match before it is missed; where its groups matched, and replacing; the time is proportional to the text |

## Layout of a package

```
packages/<name>/
  package.json    name, version, summary, units, deps (the std units and the packages, by path, its units use),
                  origin (crate, version, repository, licence),
                  and the test suites (tests: the test units and the case files)
  src/<unit>.bmb  one file per unit, in normal form (bmb fmt)
  tests/          the test program (tests/driver.bmb) and the origin's tests and vectors as data, in gotgan's
                  case format ARGS|STDIN|STDOUT (cases.txt, reference.txt); tests/reference/ (when present) is
                  the Cargo program that computed tests/reference.txt with the origin crate
  ORIGIN.md       where it comes from, its licence and attribution, what was changed in porting and why, what was left out
```

The packages are checked, proved and tested with [gotgan](https://github.com/lang-bmb/gotgan), the BMB package manager, which reads `package.json`. Each package is accepted when:

1. `gotgan verify --no-cache` passes: `bmb verify` proves every definition of the package and of the packages it depends on, with no escape hatch (no `assume`, no `#[external_body]`), no trusted definition and no unproved termination, and `deps.std` and `deps.packages` are exactly the standard library units and the packages its units use;
2. `gotgan check` passes: its sources and its test units are in normal form (`bmb fmt --check`) and check;
3. `gotgan test` passes: for each test suite of `package.json`, it builds the driver with `bmb build` (which proves it first) and runs every case of the case files through it; a case passes when the driver exits with 0 and writes exactly the expected bytes.

## Checking

```
BMB=/path/to/bmb GOTGAN=/path/to/gotgan scripts/check.sh          # every package
BMB=/path/to/bmb GOTGAN=/path/to/gotgan scripts/check.sh hex      # one package
```

`scripts/check.sh` runs `gotgan check`, `gotgan verify --no-cache` and `gotgan test` on each package, one after another, prints one summary line per command (definitions and obligations proved, cases passed and failed, taken from gotgan's JSON rows) and every failing case in full, and exits non-zero if any command fails. `BMB` and `GOTGAN` default to `bmb` and `gotgan` on `PATH`. gotgan is built from its repository with `bmb build src/*.bmb -o gotgan` (see its README). Building executables needs `clang` and `llc`, and proving needs `z3`. By hand, for one package:

```
gotgan --package packages/hex check
gotgan --package packages/hex verify
gotgan --package packages/hex test
```

Results are JSON rows on standard output; gotgan writes the test drivers to `packages/<name>/target/gotgan/`. gotgan keeps what was proved in `packages/<name>/.bmb-cache/`, so a repeated `verify` or `test` proves only what changed; `verify --no-cache` proves everything again, and is how `scripts/check.sh` runs it.

## Tools

[`tools/rust2bmb`](tools/rust2bmb) rewrites a Rust source file into the shape of a BMB unit and reports, with file and line, every construct it does not rewrite. It writes no contracts. It is the first step of a port, and its reports measure which Rust idioms fall outside the BMB surface; the numbers for each port are in the tool's README and in the package's `ORIGIN.md`. It also writes, from the origin's signatures, the two programs that are asked the same questions, and [`tools/reference`](tools/reference) draws the questions, compares the answers and stores them as cases. [`tools/mutants`](tools/mutants) makes wrong programs of a package and counts which of them its proof refuses and which its cases find.

## Licence

MIT (see [LICENSE](LICENSE)). A package ported from another project also keeps that project's licence texts and notices in its directory; see its `ORIGIN.md`.
