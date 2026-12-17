/// Display mapping system for Editor/Input.
///
/// This module implements a layered display mapping architecture:
/// - **WrapMap**: Handles soft-wrapping (buffer → wrap rows)
/// - **FoldMap**: Handles folding (wrap rows → display rows)
/// - **DisplayMap**: Public facade for Editor/Input
///
/// The rendering engine works with buffer lines and display rows without
/// handling the internal wrap/fold layers.
mod display_map;
mod inline_line;
pub(crate) use inline_line::{InlineFragment, InputLine};
mod fold_map;
mod folding;
mod text_wrapper;
mod wrap_map;

// Re-export public API
pub(crate) use self::display_map::DisplayMap;
pub use self::display_map::WrappingIndent;
pub(crate) use self::text_wrapper::LineLayout;

// Re-export FoldRange and extract_fold_ranges
pub(crate) use folding::FoldRange;
