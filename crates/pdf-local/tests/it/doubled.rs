use crate::words::reads;

#[test]
fn letters_filled_and_then_outlined_are_read_once() {
    let cases = [
        (
            "(The ) Tj 2 Tr (cell wall) Tj 0 Tr ( is) Tj",
            "The cell wall is",
        ),
        ("2 Tr (cell wa) Tj (ll) Tj", "cell wall"),
        ("6 Tr (cell wall) Tj", "cell wall"),
    ];
    reads(&cases);
}

#[test]
fn text_drawn_again_a_little_apart_is_read_once() {
    let cases = [
        ("(Title here) Tj 0.3 0 Td (Title here) Tj", "Title here"),
        (
            "(Title ) Tj (here) Tj 0.3 0 Td (Title ) Tj (here) Tj",
            "Title here",
        ),
        (
            "(one) Tj 0 -20 Td (two) Tj 0.3 20 Td (one) Tj 0 -20 Td (two) Tj",
            "one\ntwo",
        ),
        ("[(Ti) -20 (tle)] TJ 0.3 0 Td [(Ti) -20 (tle)] TJ", "Title"),
        (
            "(H) Tj 0.3 0 Td (H) Tj 8.364 0 Td (o) Tj 0.3 0 Td (o) Tj \
             6.372 0 Td (t) Tj 0.3 0 Td (t) Tj",
            "Hot",
        ),
    ];
    reads(&cases);
}

#[test]
fn three_and_four_copies_and_a_close_shadow_are_read_once() {
    let cases = [
        ("(bold) Tj 0.3 0 Td (bold) Tj 0.3 0 Td (bold) Tj", "bold"),
        (
            "(bold) Tj 0.3 0 Td (bold) Tj 0 0.3 Td (bold) Tj -0.3 0 Td (bold) Tj",
            "bold",
        ),
        ("(Head) Tj 1 -1 Td (Head) Tj", "Head"),
        ("/F1 48 Tf (Big) Tj 2 -2 Td (Big) Tj", "Big"),
    ];
    reads(&cases);
}

#[test]
fn letters_that_really_repeat_are_all_read() {
    let cases = [
        (
            "(had had aa ll 00 ... -----) Tj",
            "had had aa ll 00 ... -----",
        ),
        ("(l) Tj (l) Tj", "ll"),
        ("50 Tz (ll) Tj", "ll"),
        ("40 Tz (ll) Tj", "ll"),
        ("-1 Tc (....) Tj", "...."),
        ("(100) Tj 40 0 Td (100) Tj", "100 100"),
        ("(again) Tj 0 -12 Td (again) Tj", "again\nagain"),
        ("(O) Tj 0 0 Td /F1 8 Tf (O) Tj", "O O"),
        ("(O) Tj 0 0 Td (x) Tj", "O x"),
        ("(-) Tj 0 1 -1 0 20 60 Tm (-) Tj", "-\n-"),
    ];
    reads(&cases);
}
