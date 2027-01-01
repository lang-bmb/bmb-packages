# Origin of the `idna` package

## Source

- Crate: `idna` 1.1.0 (Rust), "IDNA (Internationalizing Domain Names in Applications) and Punycode".
- Repository: <https://github.com/servo/rust-url>, read as published on crates.io.
- Files read: `src/lib.rs`, `src/uts46.rs` (its public functions and options).
- The rules are those of [Unicode Technical Standard 46](https://www.unicode.org/reports/tr46/) for Unicode 18.0, without the transitional processing, which is deprecated; those for the joiners of RFC 5892, appendix A; those of direction of RFC 5893, section 2.
- Licence of the origin: MIT or Apache-2.0; taken under MIT, kept unchanged in [`LICENSE-MIT-origin`](LICENSE-MIT-origin). The port itself is under the repository's MIT licence.

## What was ported

| Origin (Rust) | Port (BMB) |
| --- | --- |
| `domain_to_ascii(s)`, `Uts46::to_ascii` with an empty deny list | `idna::to_ascii(s, &idna::lax())` |
| `domain_to_ascii_strict(s)` | `idna::to_ascii(s, &idna::strict())` |
| `domain_to_unicode(s)` | `idna::to_unicode(s, &rules)`: the name or an error, not both |
| `Hyphens::Check`, `AsciiDenyList::STD3`, `DnsLength::Verify` | `idna_label::Rules { hyphens, std3, length }` |
| `Errors`, which says nothing | `idna_label::Reason`: which rule refuses the name |

It is put together from `punycode`, `unicode_normalization` and `unicode_category`. Left out: the deny list for addresses of the web, a dot for the root with the rule of the length, the name with marks where it is wrong, and the form for a user interface.

The rule V4 of the standard, that a label must not say another label with `xn--`, holds here with every choice of rules. The origin refuses such a name only by the rule for hyphens, so that it takes `xn--xn---epa` with the least rules.

## Contracts

- **`idna_label::check(v, rules)`** gives no reason exactly when `is_valid(v, rules)`: the criteria of section 4.1, each in its own words (`hyphens_stand`, `is_mark`, `is_letter`, `joins`), the joiners by the letters that they stand between.
- **`idna_bidi::ordered(v)`** is `is_ordered(v)`, the six rules of direction.
- **`idna::label`**: every label that is taken is valid, also one that came from Punycode.
- **`idna::to_ascii`**: an answer is ASCII, and with the rule for the length each label has 1 to 63 bytes and the name at most 253 (`is_fitting`).

Without a contract are the steps between: `mapped`, `letters`, `copied`, `decoded`, `processed`, `spell` and `to_unicode`, and the two choices `lax` and `strict`. That a name has the form that the standard gives is compared, see below; so are the ranges of `is_usual` and `is_far`, which spare a look at the tables.

**Proof cost** (the compiler of 2027-01-01, Z3 4.15.4): 55 definitions, 357 obligations, total rlimit 31,851,896, the largest single query 694,652.

**What the proof refuses.** Of 20 programs made by one wrong edit each in `idna_label` the proof refuses all, of 20 in `idna_bidi` too. Of 20 in `idna`, which has the steps without a contract, the proof refuses 13 and the cases find 5; two give the same answers (a longer way to them, and a label `xn--` that another rule refuses).

## The tables

`tests/reference/tables.py` writes the files of Unicode 18 as Rust tables, and `rust2bmb --tables` makes the five units from them; nothing in them is edited:

```
tables.py IdnaMappingTable.txt DerivedBidiClass.txt DerivedJoiningType.txt > TABLES.rs
rust2bmb --tables -o src TABLES.rs idna_status=STATUS:Valid idna_direction=DIRECTION:L idna_joining=JOINING:U idna_mapped=MAPPED:by_key idna_letters=LETTERS
```

## Speed

300,000 names, both forms of each, one machine, user seconds, here and with the origin: `www.` and a word 0.04 and 0.03, Korean 0.75 and 0.35.

## Tests

`gotgan test` asks for the two forms of every 8th name of Unicode's `IdnaTestV2.txt` (18.0.0), with all rules and with the least.

`tests/reference/cases.py` takes that whole file: 6,398 names, four of them its own, with both choices of rules, no answer differs. `tests/reference/random_.py` draws names of what the rules speak of and gives them to the origin too: of 3,000,000 names, none has another answer. Letters that are new in Unicode 17 and 18 are not drawn, as the data of the origin does not know them.
