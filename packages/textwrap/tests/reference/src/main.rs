//! Runs the crate on the cases of ../driver.bmb: the same input, the same output.
use std::io::{Read, Write};
use textwrap::{wrap, LineEnding, Options, WordSeparator, WordSplitter, WrapAlgorithm};

fn main() {
    let mut s = Vec::new();
    std::io::stdin().read_to_end(&mut s).unwrap();
    let s = String::from_utf8(s).unwrap();
    let mut out = String::new();
    for case in s.split_terminator('\x1e') {
        let (head, text) = case.split_once('\n').unwrap();
        let mut parts = head.split('|');
        let mut numbers = parts.next().unwrap().split(' ');
        let width = numbers.next().unwrap().parse().unwrap();
        let options = Options::new(width)
            .break_words(numbers.next() == Some("1"))
            .word_splitter(if numbers.next() == Some("1") { WordSplitter::HyphenSplitter } else { WordSplitter::NoHyphenation })
            .word_separator(WordSeparator::AsciiSpace)
            .wrap_algorithm(if numbers.next() == Some("1") { WrapAlgorithm::new_optimal_fit() } else { WrapAlgorithm::FirstFit })
            .line_ending(LineEnding::LF)
            .initial_indent(parts.next().unwrap())
            .subsequent_indent(parts.next().unwrap());
        out.push_str(&wrap(text, options).join("\n"));
        out.push('\x1e');
    }
    std::io::stdout().write_all(out.as_bytes()).unwrap();
}
