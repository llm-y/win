use super::*;

#[test]
fn lines_are_cut_at_every_kind_of_end() {
    assert_eq!(split("a\r\nb\nc\rd"), ["a", "b", "c", "d"]);
    assert_eq!(split("a\n"), ["a", ""]);
    assert_eq!(split(""), [""]);
}

#[test]
fn operations_keep_the_last_line_end_as_it_was() {
    let go = |s, op| apply(s, "\n", op);
    assert_eq!(go("b\na\nC", Op::Sort), "a\nb\nC");
    assert_eq!(go("b\na\nC\n", Op::Sort), "a\nb\nC\n");
    assert_eq!(go("b\na\nC", Op::SortDown), "C\nb\na");
    assert_eq!(go("10 x\n9 y\nz\n-1", Op::SortNumbers), "-1\n9 y\n10 x\nz");
    assert_eq!(go("a\nb\na", Op::Unique), "a\nb");
    assert_eq!(go("a\n \n\nb\n", Op::NoEmpty), "a\nb\n");
    assert_eq!(go("a \t\n b ", Op::Trim), "a\n b");
    assert_eq!(go("1\n2\n3", Op::Reverse), "3\n2\n1");
    assert_eq!(apply("a\nb\n", "\r\n", Op::Sort), "a\r\nb\r\n");
}

#[test]
fn tabs_and_spaces_keep_the_columns() {
    assert_eq!(apply("\ta\tb", "\n", Op::ToSpaces(4)), "    a   b");
    assert_eq!(apply("      a  b", "\n", Op::ToTabs(4)), "\t  a  b");
    assert_eq!(apply("  \ta", "\n", Op::ToTabs(4)), "\ta");
}

#[test]
fn commenting_twice_changes_nothing() {
    for (s, mark, want) in [("  a\n    b\n\n", "//", "  // a\n  //   b\n\n"), ("x", "rem ", "rem x"), ("\tя", "#", "\t# я")] {
        let on = comment(s, "\n", mark);
        assert_eq!(on, want);
        assert_eq!(comment(&on, "\n", mark), s);
    }
    assert_eq!(comment("//a\nb", "\n", "//"), "// //a\n// b", "one line without the mark: all get it");
    assert_eq!(comment("  a\nЖb", "\n", "#"), "#   a\n# Жb");
}

#[test]
fn titles_sequences_and_escapes() {
    assert_eq!(title("hELLO wORLD, привет don't"), "Hello World, Привет Don't");
    assert_eq!((0..3).map(|i| sequence("7", i)).collect::<Vec<_>>(), ["7", "8", "9"]);
    assert_eq!((0..3).map(|i| sequence("010,5", i)).collect::<Vec<_>>(), ["010", "015", "020"]);
    assert_eq!(sequence("a,b", 4), "a,b");
    assert_eq!(unescape(r"a\tb\\n\x41\q\"), "a\tb\\nA\\q\\");
}

#[test]
fn words_are_offered_once_and_not_the_typed_one() {
    assert_eq!(complete("print printer Print пример при 12ab", "private", "pri", 9), ["Print", "print", "printer", "private"]);
    assert_eq!(complete("пример при", "", "при", 9), ["пример"]);
    assert_eq!(complete("aaa1 aaa2 aaa3", "", "aaa", 2).len(), 2);
}

#[test]
fn masks_match_like_windows() {
    for (m, n, yes) in [("*.txt", "A.TXT", true), ("*.txt", "a.txt.bak", false), ("*.*", "noext", true), ("a?c*", "abcd", true), ("*", "", true), ("a", "b", false)] {
        assert_eq!(wild(m, n), yes, "{m} {n}");
    }
}
