use std::io::Write;
use unicode_general_category::get_general_category;
// Writes the category of every code point, two bytes each: `Cs` for the surrogates, which are no char.
fn main() {
    let mut o = Vec::new();
    for c in 0..0x110000u32 {
        o.extend_from_slice(char::from_u32(c).map_or("Cs", |c| get_general_category(c).abbreviation()).as_bytes());
    }
    std::io::stdout().write_all(&o).unwrap();
}
