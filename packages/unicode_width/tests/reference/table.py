#!/usr/bin/env python3
"""Asks the origin's own functions, private ones too, what they say of every code point, and writes the two tables of it as
Rust source for `tools/rust2bmb`: which class a code point has, and what is so of the code points of a class.

usage: table.py ORIGIN_DIR > CLASSES.rs; rust2bmb --tables -o ../../src CLASSES.rs unicode_width_classes=CLASSES:0 unicode_width_facts=FACTS"""
import os
import subprocess
import sys
import tempfile

MAIN = '''#![allow(dead_code, unused)]
#[path = "@/lookup.rs"] mod lookup;
#[path = "@/props.rs"] mod props;
#[path = "@/gen/tables.rs"] mod tables;
#[path = "@/width_info.rs"] mod width_info;
fn info(i: width_info::WidthInfo) -> u16 { unsafe { std::mem::transmute(i) } }
fn main() {
    for c in 0..0x110000u32 {
        let Some(c) = char::from_u32(c) else { println!("-"); continue };
        let (n, c1) = (lookup::lookup_width(c), lookup::lookup_width_cjk(c));
        println!("{} {} {} {} {}", n.0, info(n.1), c1.0, info(c1.1),
            props::starts_emoji_presentation_seq(c) as u8 | (props::starts_non_ideographic_text_presentation_seq(c) as u8) << 1
            | (props::is_emoji_modifier_base(c) as u8) << 2 | (props::is_solidus_transparent(c) as u8) << 3
            | (props::is_transparent_zero_width(c) as u8) << 4 | (props::is_ligature_transparent(c) as u8) << 5
            | (props::is_joining_group_lam(c) as u8) << 6);
    }
}
'''


def main():
    with tempfile.TemporaryDirectory(prefix="width-") as d:
        with open(d + "/main.rs", "w") as f:
            f.write(MAIN.replace("@", os.path.abspath(sys.argv[1]) + "/src"))
        subprocess.run(["rustc", "--edition", "2021", "-O", "--cap-lints", "allow", "--cfg", 'feature="cjk"', "-o", d + "/main", d + "/main.rs"], check=True)
        lines = subprocess.run([d + "/main"], check=True, capture_output=True, text=True).stdout.split("\n")[:-1]
    for i in range(0xD800, 0xE000):
        lines[i] = lines[0xFFFD]
    count = {}
    for l in lines:
        count[l] = count.get(l, 0) + 1
    classes = sorted(count, key=lambda l: (-count[l], l))
    number = {l: i for i, l in enumerate(classes)}
    rows = []
    for c, l in enumerate(lines):
        if rows and rows[-1][2] == number[l]:
            rows[-1][1] = c
        else:
            rows.append([c, c, number[l]])
    print("const CLASSES: &[(char, char, u8)] = &[%s];" % ", ".join("(%d, %d, %d)" % tuple(r) for r in rows if r[2]))
    print("const FACTS: &[(u8, u16, u8, u16, u8)] = &[%s];" % ", ".join("(%s)" % l.replace(" ", ", ") for l in classes))


main()
