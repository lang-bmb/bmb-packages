# Origin of the `quick_xml` package

## Source

- Crate: `quick-xml` 0.43.0 (crates.io), "High performance xml reader and writer".
- Repository: <https://github.com/tafia/quick-xml>, commit `c454ec19de406fa4e880828a43af8d864131f400` (from the crate's `.cargo_vcs_info.json`).
- Files read: `src/reader/mod.rs`, `src/reader/state.rs`, `src/reader/slice_reader.rs`, `src/parser/*.rs`, `src/utils.rs`, `src/events/attributes.rs`, `src/escape.rs`.
- Licence of the origin: `MIT`. Its text is kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB, `src/quick_xml.bmb`) |
| --- | --- |
| `Reader::read_event` on a slice | `event(s, at)`: the event that begins at a place in the text |
| `Event` and its `BytesStart`, `BytesEnd`, `BytesText`.. | `Event`: a `Sort` and places in the text, nothing copied |
| `BytesStart::name`, `BytesPI::target` | `Event::from` up to `Event::name` |
| reading to `Event::Eof` with the names of closing tags checked | `document(s)`, which also gives each tag its mate |
| `BytesStart::attributes`, `BytesDecl`'s attributes | `quick_xml_attr::attributes(s, e)`: for each attribute the place of its name and of its value |
| `escape::escape`, and `escape_attribute` of the writer | `quick_xml_escape::escape(s, attribute)` |

The reader works as the origin does when nothing is configured. `quick_xml_ref::character` is `BytesRef::resolve_char_ref` and `escape::resolve_xml_entity`: the character that a reference stands for. Not ported: the writer but for this, attributes in the manner of HTML (with no value or no quotes), namespaces, the rest of `escape` (`partial_escape`, `minimal_escape`, `unescape`, the names of HTML), reading from a stream, other encodings than UTF-8, `serde`.

## Contracts

- `event` gives exactly what `event_of` says, the specification of the format. An event holds at least one byte and its parts stand in order inside of it.
- `document` gives events that cover the text: the first begins at its beginning (behind a byte order mark), each begins where the one before it ends, and the last ends at the end (`read`). Nothing of a text is passed over without an event that says so.
- `quick_xml_ref::character` gives what `code_of` says: the five names of XML, and the numbers that are characters.
- `quick_xml_attr::attributes` gives the attributes one behind the other, each the one that the specification finds behind the quote of the one before it (`chain`), and no two with the same name (`apart`). `wrong` says what stands behind the last of them (`stops`): nothing but white space, or what is wrong there and where. So an attribute is never passed over.
- `quick_xml_escape::escape` gives for each byte of the text, one behind the other, what stands for it (`gives`): the byte itself, which is then neither `&` nor `<`, or a reference that is read as this byte (`read_back`, which goes back to the specification of `character`). So what is written is read as the same text, and no tag begins in it.
- Each closing tag has a mate before it, a tag that opens and has the same name, byte for byte, and whose mate it is (`mated`). Between the two every event has its mate there too, and every tag that opens is closed (`nested`). So what stands between a tag and its mate is a whole piece of the text.

**What the contracts do not say.** That the text is well-formed XML. Like the origin, the port accepts tags that stay open at the end (their mate is then the tag itself), more than one root or none, attributes of any form (`document` does not look at them, `attributes` does), and names of any bytes. An error says what is wrong and where, but only for `event` is it proved to be what the specification says.

**What the proof costs.** 72 definitions, 927 obligations, rlimit 7,344,775 (the largest query 501,147), all proved.

**Wrong versions.** Of the 830 one-place changes `bmb mutate` makes of `quick_xml`, 40 were drawn: the proof refuses every one. So it does with 30 of the 99 changes of `quick_xml_attr` and with all 29 of `quick_xml_escape`.

## Differences

None was found in the events. `<!-`, `<![x` and the like are `Mark` here; the origin says of them that a comment or the like does not end. The origin counts positions from behind a byte order mark, the port from the beginning of the text.

The origin can go on behind an attribute that is wrong; the port stops there, and gives the attributes before it. Names are compared with all the names before them. The origin does the same up to 32 attributes and has a table of hashes beyond, so a tag with thousands of attributes takes the port longer.

## Tests

- `tests/cases.txt`: 1,600 short texts, drawn from pieces of markup, from small well-formed documents and from tags with attributes, and what the origin gives for each.
- `tests/reference` prints what the origin gives for the texts of the standard input. On 80,000 more drawn texts, 37,644 without an error, and on 2,999 XML, SVG and plist files found on a machine, with 877,878 events, the two give the same: the same events at the same places, or the same error. So they do for the attributes of 60,000 more drawn tags and declarations, 32,000 of them with something wrong in every way the origin knows, and for the 397,394 attributes in those files.
- `tests/escape.txt`: 180 texts of what has to be escaped, as text and as the value of an attribute. On 100,000 more drawn texts the port and the origin give the same.
