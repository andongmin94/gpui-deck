//! A command menu opened at a window position on behalf of another control.

use gpui::{
    AnyElement, App, ElementId, Entity, IntoElement, RenderOnce, SharedString, Window, div,
    prelude::FluentBuilder as _,
};

use crate::{MenuState, Popover};

/// A menu without a trigger, opened by [`MenuState::open_for`].
///
/// Use it where another control asks for a menu, such as
/// [`crate::input::InputBaseState::on_context_menu`]. Commands, navigation,
/// dismissal and submenus use the same MenuState and Popover lifecycle as
/// DropdownMenu. Supply [`crate::MenuOption`] children in collection order.
///
/// Keep it mounted while closed. For controls inside a [`crate::Dialog`], mount
/// it inside that dialog's popup.
#[derive(IntoElement)]
pub struct PopupMenu {
    id: ElementId,
    state: Entity<MenuState>,
    label: Option<SharedString>,
    content: Option<AnyElement>,
}

impl PopupMenu {
    pub fn new(id: impl Into<ElementId>, state: &Entity<MenuState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            label: None,
            content: None,
        }
    }

    /// Names the menu.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }
}

impl RenderOnce for PopupMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state.read(cx);
        let popover = state.popover.clone();
        let position = state.position();
        let content = crate::menu::menu_content(&self.state, self.label, self.content, window, cx);
        Popover::new(self.id, &popover)
            .supplied_trigger(div())
            .content_role(None)
            .when_some(position, |popover, position| popover.at_position(position))
            .content(content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        InputState, MenuEvent, MenuItem, MenuOption, Root,
        input::{Copy, SelectAll},
    };
    use gpui::{
        AppContext as _, ClipboardItem, Context, Focusable as _, Modifiers, MouseButton,
        ParentElement as _, Render, Styled as _, Subscription, TestAppContext, VisualTestContext,
        px,
    };

    struct Editor {
        inputs: [Entity<InputState>; 2],
        menu: Entity<MenuState>,
        _subscription: Subscription,
    }

    impl Editor {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            let menu = cx.new(|cx| {
                MenuState::new(
                    [
                        MenuItem::new("copy", "Copy"),
                        MenuItem::new("all", "Select all"),
                    ],
                    cx,
                )
            });
            let inputs = ["first", "second"].map(|text| {
                let input = cx.new(|cx| InputState::new(window, cx).default_value(text));
                let (menu, focus) = (menu.clone(), input.focus_handle(cx));
                input.update(cx, |input, _| {
                    input.on_context_menu(move |capabilities, position, window, cx| {
                        menu.update(cx, |menu, cx| {
                            menu.set_item_disabled(0, !capabilities.is_copyable(), window, cx);
                            menu.open_for(&focus, position, window, cx);
                        });
                    });
                });
                input
            });
            let subscription = cx.subscribe_in(&menu, window, |_, _, event, window, cx| {
                let MenuEvent::Action(command) = event;
                match command.as_ref() {
                    "copy" => window.dispatch_action(Box::new(Copy), cx),
                    _ => window.dispatch_action(Box::new(SelectAll), cx),
                }
            });
            Self {
                inputs,
                menu,
                _subscription: subscription,
            }
        }
    }

    impl Render for Editor {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .children(
                    self.inputs
                        .iter()
                        .map(|input| div().h(px(40.)).w(px(200.)).child(input.clone())),
                )
                .child(
                    PopupMenu::new("edit-menu", &self.menu)
                        .accessibility_label("Edit")
                        .content(div().children(
                            [0, 1].map(|index| MenuOption::new(&self.menu, index).h(px(24.))),
                        )),
                )
        }
    }

    fn settle(cx: &mut VisualTestContext) {
        for _ in 0..2 {
            cx.update(|window, cx| window.draw(cx).clear(cx));
            cx.run_until_parked();
        }
    }

    #[gpui::test]
    fn one_menu_serves_several_inputs_and_returns_focus(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (root, cx) = cx.add_window_view(|window, cx| {
            let editor = cx.new(|cx| Editor::new(window, cx));
            Root::new(editor, window, cx)
        });
        let editor = root
            .read_with(cx, |root, _| root.view().clone())
            .downcast::<Editor>()
            .unwrap();
        let (inputs, menu) =
            editor.read_with(cx, |editor, _| (editor.inputs.clone(), editor.menu.clone()));
        cx.update(|window, cx| {
            window.activate_window();
            cx.write_to_clipboard(ClipboardItem::new_string("before".into()));
            inputs[0].update(cx, |input, cx| input.focus(window, cx));
        });
        settle(cx);

        // Nothing is selected: Copy is skipped and Select all runs in the input.
        cx.simulate_keystrokes("shift-f10");
        settle(cx);
        menu.read_with(cx, |menu, cx| {
            assert!(menu.is_open(cx));
            assert_eq!(menu.highlighted_index(), Some(1));
        });
        cx.simulate_keystrokes("enter");
        settle(cx);
        cx.update(|window, cx| {
            assert!(!menu.read(cx).is_open(cx));
            assert!(inputs[0].focus_handle(cx).is_focused(window));
            assert_eq!(inputs[0].read(cx).selected_range(), 0..5);
        });

        // A right click on the other input reuses the menu and returns there.
        let second = inputs[1].clone();
        cx.update(|window, cx| {
            second.update(cx, |input, cx| {
                input.focus(window, cx);
                input.select_all(window, cx);
            });
        });
        settle(cx);
        let position = gpui::point(px(4.), px(50.));
        cx.simulate_mouse_down(position, MouseButton::Right, Modifiers::default());
        cx.simulate_mouse_up(position, MouseButton::Right, Modifiers::default());
        settle(cx);
        menu.read_with(cx, |menu, _| {
            assert_eq!(menu.position(), Some(position));
            assert_eq!(menu.highlighted_index(), Some(0));
        });
        cx.simulate_keystrokes("enter");
        settle(cx);
        cx.update(|window, cx| {
            assert!(second.focus_handle(cx).is_focused(window));
            let copied = cx.read_from_clipboard().and_then(|item| item.text());
            assert_eq!(copied.as_deref(), Some("second"));
        });

        cx.simulate_keystrokes("shift-f10");
        settle(cx);
        cx.simulate_keystrokes("escape");
        settle(cx);
        cx.update(|window, cx| {
            assert!(!menu.read(cx).is_open(cx));
            assert!(second.focus_handle(cx).is_focused(window));
        });
    }
}
