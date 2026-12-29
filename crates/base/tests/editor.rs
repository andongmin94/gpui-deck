//! A consumer supplies its own parser and can change languages without reloading the text.
#![cfg(feature = "components")]

use std::{cell::RefCell, ops::Range, rc::Rc};

use gpui::{AppContext as _, Context, HighlightStyle, SharedString, TestAppContext, Window};
use gpui_deck::{
    Root,
    input::{
        EditorState, FoldRange, HighlightStyleResolver, InputEdit, InputHighlighter,
        InputHighlighterFactory, Rope,
    },
};

struct Parser {
    language: SharedString,
    parsed: Rc<RefCell<String>>,
}

impl InputHighlighter for Parser {
    fn language(&self) -> SharedString {
        self.language.clone()
    }

    fn update(
        &mut self,
        _: Option<InputEdit>,
        text: &Rope,
        _: bool,
        _: &mut Window,
        _: &mut Context<EditorState>,
    ) {
        *self.parsed.borrow_mut() = format!("{}:{text}", self.language);
    }

    fn styles(
        &self,
        range: &Range<usize>,
        _: &dyn HighlightStyleResolver,
    ) -> Vec<(Range<usize>, HighlightStyle)> {
        vec![(range.clone(), HighlightStyle::default())]
    }

    fn fold_ranges(&self, _: &Rope) -> Vec<FoldRange> {
        Vec::new()
    }
}

#[gpui::test]
fn changing_language_reparses_the_same_document(cx: &mut TestAppContext) {
    cx.update(gpui_deck::init);
    let parsed = Rc::new(RefCell::new(String::new()));
    let output = parsed.clone();
    let factory: InputHighlighterFactory = Rc::new(move |name| {
        Some(Box::new(Parser {
            language: name.to_owned().into(),
            parsed: output.clone(),
        }))
    });
    let (root, cx) = cx.add_window_view(move |window, cx| {
        let editor = cx.new(|cx| {
            let mut state = EditorState::new(window, cx).language("latex");
            state.set_highlighter_factory(factory, cx);
            state.set_value("원고", window, cx);
            state
        });
        Root::new(editor, window, cx)
    });
    let editor = root
        .read_with(cx, |root, _| root.view().clone())
        .downcast::<EditorState>()
        .expect("editor content");
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(&*parsed.borrow(), "latex:원고");

    cx.update(|window, cx| {
        editor.update(cx, |state, cx| state.set_highlighter("markdown", cx));
        window.draw(cx).clear(cx);
    });
    assert_eq!(&*parsed.borrow(), "markdown:원고");
}
