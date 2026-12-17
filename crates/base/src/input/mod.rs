// Modified for GPUI Deck: expose Input while retaining its shared editing engine.
//! Text input: the shared editing engine and the three states built on it.
//!
//! Nothing here should be `pub` unless it is reachable from outside the crate.
//! A `pub` on an item behind a private module says something the module path
//! contradicts, and it hides the real API surface from anyone reading it.
#![warn(unreachable_pub)]

use gpui::App;

/// Character used by masked editor modes.
pub(crate) const MASK_CHAR: char = '•';

#[path = "editor/auto_close.rs"]
mod auto_close;
mod base;
#[path = "base/blink_cursor.rs"]
pub(crate) mod blink_cursor;
#[path = "base/change.rs"]
mod change;
#[path = "base/cursor.rs"]
mod cursor;
#[path = "editor/decorations.rs"]
mod decorations;
#[path = "editor/diagnostics.rs"]
mod diagnostics;
#[path = "editor/display_map/mod.rs"]
mod display_map;
mod editor;
#[path = "base/element.rs"]
mod element;
#[path = "editor/highlighting.rs"]
mod highlighting;
#[path = "editor/indent.rs"]
mod indent;
#[path = "base/inline_tokens.rs"]
mod inline_tokens;
mod input;
#[path = "base/token_presentation.rs"]
mod token_presentation;
pub use inline_tokens::{InlineToken, InlineTokenError, InlineTokenSpan, InputContent};
pub(crate) use token_presentation::InlineTokenPresentation;
pub use token_presentation::{
    InlineTokenClickEvent, InlineTokenClickListener, InlineTokenContext, InlineTokenHoverEvent,
    InlineTokenHoverListener, InlineTokenRenderer,
};
#[path = "base/a11y_text.rs"]
mod a11y_text;
#[path = "base/kind.rs"]
mod kind;
#[path = "editor/language.rs"]
mod language;
#[path = "editor/language_config.rs"]
mod language_config;
#[path = "base/layout.rs"]
mod layout;
#[path = "editor/lsp/mod.rs"]
mod lsp;
#[path = "base/mask_pattern.rs"]
mod mask_pattern;
#[path = "base/mode.rs"]
mod mode;
#[path = "base/movement.rs"]
mod movement;
#[path = "base/native.rs"]
mod native;
#[path = "base/rope_ext.rs"]
mod rope_ext;
mod scrollbar_presentation;
#[path = "editor/search.rs"]
mod search;
#[path = "base/selection.rs"]
mod selection;
#[path = "base/state.rs"]
mod state;
#[path = "base/tab_stops.rs"]
mod tab_stops;
mod textarea;
pub use scrollbar_presentation::{EditorScrollbarContext, EditorScrollbarRenderer};
#[path = "base/touch.rs"]
mod touch;
#[path = "base/undo_manager.rs"]
mod undo_manager;

pub(crate) fn init(cx: &mut App) {
    state::init(cx);
}

pub use base::{InputBase, InputContextMenuCapabilities, InputStyles};
pub use blink_cursor::CursorBlink;
pub use cursor::Selection;
pub(crate) use decorations::{
    GutterDecoration, OverviewRulerDecoration, OverviewRulerLane, RangeDecoration,
    RangeDecorationStyle, TextDecoration,
};
#[cfg(test)]
pub(crate) use decorations::{GutterDecorationCollection, OverviewRulerDecorationCollection};
#[cfg(test)]
pub(crate) use diagnostics::Diagnostic;
pub(crate) use diagnostics::{DiagnosticEntry, DiagnosticSet, DiagnosticSeverity};
pub use display_map::WrappingIndent;
pub(crate) use display_map::{DisplayMap, FoldRange};
#[cfg(test)]
pub(crate) use editor::Editor;
pub(crate) use editor::EditorState;
pub use highlighting::InputEditorStyle;
pub(crate) use highlighting::{
    DiagnosticColors, HighlightStyleResolver, InputHighlighter, InputHighlighterFactory,
    SyntaxContext, SyntaxContextProvider,
};
pub use indent::TabSize;
pub use input::{Input, InputState};
pub(crate) use kind::{EditorExtras, EditorMode};
pub use kind::{InputExtras, InputMode, InputModeKind, MultiLineMode, TextareaMode};
pub(crate) use language::EditorLanguage;
#[cfg(test)]
pub(crate) use language::{LanguageProvider, set_language_config, set_language_provider};
pub(crate) use language_config::LanguageConfig;
#[cfg(test)]
pub(crate) use language_config::{AutoClosingPair, BracketPair, IndentationRules};
#[cfg(test)]
pub(crate) use lsp::CompletionProvider;
pub(crate) use lsp::{HoverPopoverState, InputOverlayKind, Lsp};
pub use lsp_types::Position;
pub use mask_pattern::MaskPattern;
#[cfg(target_os = "macos")]
#[doc(hidden)]
pub use native::set_text_content_type;
pub use native::{NativeMenu, NativeMenuItem};
pub use rope_ext::{InputEdit, Point, RopeExt, RopeLines};
pub use ropey::Rope;
pub use search::{SearchMatcher, SearchSession};
pub use state::*;
pub use textarea::{Textarea, TextareaState};
