use rust2bmb::tables::read;

const SRC: &str = r#"
pub mod m {
    pub enum Cat { C_Any, C_InCB_Linker, C_Ext }
    const cats: &[(char, char, Cat)] = &[('a', 'c', C_Ext), ('d', 'd', C_Ext), ('f', 'f', C_InCB_Linker)];
}
const MORE: &[(char, char)] = &[('\u{5}', '\u{c}'), ('\u{d}', '\u{d}')];
const SET: [(char, char); 2] = [('\u{0}', '\u{9}'), ('\u{10}', '\u{10FFFF}')];
static ROOT: Align128<[[u8; 2]; 2]> = Align128([[1, 2], [3, 0x10]]);
static PAIRS: [([u8; 2], u16); 2] = [([1, 2], 3), ([4, 5], 600)];
const WORDS: &[(&str, &[&str])] = &[("a\u{d}b", &["a", "\u{d}b"])];
const MANY: [u8; 3] = [7; 3];
const MADE: &[u8] = &[f(1, 2)];
"#;

#[test]
fn every_table_is_listed_with_its_shape() {
    let t = read(SRC).unwrap();
    let l: Vec<String> = t
        .tables
        .iter()
        .map(|t| format!("{} {}", t.name, t.shape()))
        .collect();
    assert_eq!(
        l,
        [
            "m::cats 3 ranges with a value (char, char, Cat)",
            "MORE 2 ranges (char, char)",
            "SET 2 ranges (char, char)",
            "ROOT 2 rows (u8)",
            "PAIRS 2 rows (u8, u16)",
            "WORDS 1 rows (str, str)",
            "MANY 3 rows (u8)",
        ]
    );
    assert_eq!(t.left.len(), 1, "{:?}", t.left);
}

#[test]
fn ranges_become_rows_that_leave_nothing_out() {
    let t = read(SRC).unwrap();
    let u = t.unit(t.find("cats").unwrap(), "u", Some("C_Any")).unwrap();
    for l in [
        "    const INCB_LINKER: u8 = 1;\n",
        "    const KINDS: [u8; 5] = [0, 2, 0, 1, 0];\n",
        "    const STARTS: [u32; 5] = [0, 97, 101, 102, 103];\n",
        "return 1114111;",
    ] {
        assert!(u.contains(l), "{l}{u}");
    }
    assert!(!u.contains('@'), "{u}");
    assert!(t.unit(t.find("cats").unwrap(), "u", None).is_err());
    let u = t.unit(t.find("SET").unwrap(), "u", None).unwrap();
    assert!(u.contains("KINDS: [u8; 3] = [1, 0, 1]"), "{u}");
    assert!(u.contains("STARTS: [u32; 3] = [0, 10, 16]"), "{u}");
    let u = t.unit(&t.union("SET+MORE").unwrap(), "u", None).unwrap();
    assert!(u.contains("STARTS: [u32; 3] = [0, 14, 16]"), "{u}");
    assert!(t.union("SET+ROOT").is_err());
}

#[test]
fn other_rows_become_one_array_for_each_column() {
    let t = read(SRC).unwrap();
    let u = t.unit(t.find("ROOT").unwrap(), "u", None).unwrap();
    assert!(u.contains("VALUES: [u8; 4] = [1, 2, 3, 16]"), "{u}");
    let u = t.unit(t.find("PAIRS").unwrap(), "u", None).unwrap();
    assert!(u.contains("VALUES_1: [u8; 2] = [2, 5]"), "{u}");
    assert!(u.contains("VALUES_2: [u16; 2] = [3, 600]"), "{u}");
    assert!(t.unit(t.find("WORDS").unwrap(), "u", None).is_err());
    assert_eq!(t.find("WORDS").unwrap().json(), r#"[["a\rb",["a","\rb"]]]"#);
}

#[test]
fn rows_are_found_by_a_rising_first_column() {
    let t = read("const M: &[(u64, char)] = &[(5, 'a'), (7, 'b')]; const N: [(u8, u8); 2] = [(2, 1), (1, 1)];").unwrap();
    let u = t.unit(t.find("M").unwrap(), "u", Some("by_key")).unwrap();
    for l in [
        "const KEYS: [u64; 2] = [5, 7];",
        "const VALUES_1: [u32; 2] = [97, 98];",
        "fn find(c: u64)",
    ] {
        assert!(u.contains(l), "{l}{u}");
    }
    assert!(
        !u.contains("value_0") && !u.contains("VALUES_0") && !u.contains('@'),
        "{u}"
    );
    assert!(t.unit(t.find("N").unwrap(), "u", Some("by_key")).is_err());
}

#[test]
fn rows_are_found_by_a_rising_text() {
    let t = read(r#"const M: &[(&str, u32)] = &[("a", 5), ("ab", 7), ("b;", 9)]; const N: [(&str, u8); 2] = [("b", 1), ("ab", 1)];"#).unwrap();
    let u = t.unit(t.find("M").unwrap(), "u", Some("by_key")).unwrap();
    for l in [
        "const STARTS: [u32; 4] = [0, 1, 3, 5];",
        "const TEXT: [u8; 5] = [97, 97, 98, 98, 59];",
        "fn find(s: &[u8], a: usize, b: usize) -> (r: Option<usize>)",
    ] {
        assert!(u.contains(l), "{l}{u}");
    }
    assert!(!u.contains('@'), "{u}");
    assert!(t.unit(t.find("N").unwrap(), "u", Some("by_key")).is_err());
}
