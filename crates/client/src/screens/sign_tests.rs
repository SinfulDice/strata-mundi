use super::*;
use strata_core::sign_text::SIGN_LINES;

fn state() -> SignState {
    let mut text = SignText::default();
    text.0[1] = "Pain".into();
    SignState::new(BlockPos::new(1, 2, 3), text)
}

#[test]
fn lines_are_typed_within_their_length() {
    let mut state = state();
    state.type_line("line_1", " frais\u{8}\u{8}");
    assert_eq!(state.text.0[1], "Pain fra");
    state.type_line("line_0", &"é".repeat(100));
    assert_eq!(state.text.0[0].chars().count(), SIGN_LINE_LENGTH);
    state.type_line("line_2", "<c:red>\n\u{202E}{x}");
    assert_eq!(
        state.text.0[2], "<c:red>{x}",
        "kept as typed, unprintable left out"
    );
    state.type_line("line_9", "nowhere");
    state.type_line("title", "nowhere");
    assert_eq!(state.text.0[SIGN_LINES - 1], "");
}

#[test]
fn only_a_changed_text_goes_to_the_server() {
    let mut state = state();
    assert_eq!(state.written(), None);
    state.type_line("line_3", "!");
    assert!(matches!(
        state.written(),
        Some(UiAction::WriteSign { pos, text }) if pos == state.pos && text == state.text
    ));
}
