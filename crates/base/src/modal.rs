//! Keeps controls behind an open modal inert for assistive technology and focus.
//!
//! Occlusion stops the pointer and the focus trap confines Tab, but native
//! accessibility requests reach a control directly by its node.

use gpui::{
    App, Context, EntityId, FocusHandle, Global, Subscription, WeakEntity, WeakFocusHandle, Window,
    WindowId,
};

/// One rendered modal. Element state owns it, so it exists exactly while its
/// host is mounted and open.
struct Modal {
    scope: FocusHandle,
    _subscriptions: [Subscription; 2],
}

struct OpenModal {
    window: WindowId,
    scope: FocusHandle,
    host: WeakEntity<Modal>,
}

#[derive(Default)]
struct Modals {
    /// In opening order.
    modals: Vec<OpenModal>,
    /// Notifications stay reachable while a modal is open.
    toasts: Vec<WeakFocusHandle>,
}

impl Global for Modals {}

/// Marks `scope` as a modal for as long as its host renders. Call it while
/// rendering the open host.
pub(crate) fn track(host: EntityId, scope: &FocusHandle, window: &mut Window, cx: &mut App) {
    window.use_keyed_state(("modal-scope", host), cx, |window, cx| {
        let open = OpenModal {
            window: window.window_handle().window_id(),
            scope: scope.clone(),
            host: cx.weak_entity(),
        };
        let modals = &mut cx.default_global::<Modals>().modals;
        modals.retain(|modal| modal.host.upgrade().is_some());
        modals.push(open);
        Modal {
            scope: scope.clone(),
            _subscriptions: [
                cx.on_focus_out(scope, window, |_, event, window, cx| {
                    let left = event.blurred.upgrade();
                    // Focus notifications run while drawing.
                    cx.defer_in(window, |modal, window, cx| modal.contain(left, window, cx));
                }),
                // Focus can also be moved while another window is active.
                cx.observe_window_activation(window, |modal, window, cx| {
                    modal.contain(None, window, cx);
                }),
            ],
        }
    });
}

/// Keeps a notification's focus scope reachable while a modal is open.
pub(crate) fn exempt(scope: &FocusHandle, cx: &mut App) {
    let toasts = &mut cx.default_global::<Modals>().toasts;
    toasts.retain(|scope| scope.upgrade().is_some());
    toasts.push(scope.downgrade());
}

/// Whether `control` is behind the window's topmost modal.
pub(crate) fn is_inert(control: &FocusHandle, window: &Window, cx: &App) -> bool {
    let Some(modal) = topmost(window, cx) else {
        return false;
    };
    !modal.scope.contains(control, window)
        && !cx
            .global::<Modals>()
            .toasts
            .iter()
            .filter_map(WeakFocusHandle::upgrade)
            .any(|toast| toast.contains(control, window))
}

fn topmost<'a>(window: &Window, cx: &'a App) -> Option<&'a OpenModal> {
    let window = window.window_handle().window_id();
    cx.try_global::<Modals>()?
        .modals
        .iter()
        .rev()
        .find(|modal| modal.window == window && modal.host.upgrade().is_some())
}

impl Modal {
    /// Returns focus that moved behind this modal, preferably to where it was.
    fn contain(&mut self, left: Option<FocusHandle>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(focused) = window.focused(cx) else {
            return;
        };
        if !window.is_window_active()
            || topmost(window, cx).is_none_or(|modal| modal.host != cx.weak_entity())
            // A removed control keeps its focus without a place in the tree.
            || left.as_ref() == Some(&focused)
            || !is_inert(&focused, window, cx)
        {
            return;
        }
        left.filter(|left| self.scope.contains(left, window))
            .unwrap_or_else(|| self.scope.clone())
            .focus(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Button, Dialog, DialogPopup, DialogState, Toast, ToastState};
    use gpui::{
        AppContext as _, Entity, IntoElement, ParentElement as _, Render, Styled as _,
        TestAppContext, VisualTestContext, div, prelude::FluentBuilder as _,
    };

    struct Harness {
        dialogs: [Entity<DialogState>; 2],
        toast: Entity<ToastState>,
        behind: FocusHandle,
        inside: [FocusHandle; 2],
        mounted: bool,
    }

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .child(Button::new("behind").track_focus(&self.behind))
                .child(Toast::new("toast", &self.toast).child("Saved"))
                .when(self.mounted, |this| {
                    this.children([0, 1].map(|index| {
                        Dialog::new(&self.dialogs[index]).popup(
                            DialogPopup::new().child(
                                Button::new(("inside", index)).track_focus(&self.inside[index]),
                            ),
                        )
                    }))
                })
        }
    }

    fn settle(cx: &mut VisualTestContext) {
        for _ in 0..2 {
            cx.update(|window, cx| window.draw(cx).clear(cx));
            cx.run_until_parked();
        }
    }

    fn harness(cx: &mut TestAppContext) -> (Entity<Harness>, &mut VisualTestContext) {
        cx.update(crate::init);
        let (view, cx) = cx.add_window_view(|window, cx| Harness {
            dialogs: [(); 2].map(|_| cx.new(DialogState::new)),
            toast: cx.new(|cx| ToastState::new(window, cx)),
            behind: cx.focus_handle(),
            inside: [(); 2].map(|_| cx.focus_handle()),
            mounted: true,
        });
        cx.update(|window, _| window.activate_window());
        settle(cx);
        (view, cx)
    }

    fn open(view: &Entity<Harness>, index: usize, cx: &mut VisualTestContext) {
        cx.update(|window, cx| {
            let dialog = view.read(cx).dialogs[index].clone();
            dialog.update(cx, |dialog, cx| dialog.open(window, cx));
        });
        settle(cx);
    }

    /// Moves focus as an accessibility client does, then reports who has it.
    fn focus(handle: &FocusHandle, cx: &mut VisualTestContext) -> Option<FocusHandle> {
        cx.update(|window, cx| handle.focus(window, cx));
        settle(cx);
        cx.update(|window, cx| window.focused(cx))
    }

    #[gpui::test]
    fn focus_behind_the_topmost_dialog_returns_to_it(cx: &mut TestAppContext) {
        let (view, cx) = harness(cx);
        let (behind, inside, dialogs) = view.read_with(cx, |view, _| {
            (
                view.behind.clone(),
                view.inside.clone(),
                view.dialogs.clone(),
            )
        });
        assert_eq!(focus(&behind, cx), Some(behind.clone()));

        open(&view, 0, cx);
        assert_eq!(focus(&inside[0], cx), Some(inside[0].clone()));
        cx.update(|window, cx| {
            assert!(is_inert(&behind, window, cx));
            assert!(!is_inert(&inside[0], window, cx));
        });
        assert_eq!(focus(&behind, cx), Some(inside[0].clone()));

        // A second dialog opened beside the first one takes over, then hands back.
        open(&view, 1, cx);
        let second = dialogs[1].read_with(cx, |dialog, _| dialog.focus_handle().clone());
        assert_eq!(focus(&inside[0], cx), Some(second));
        cx.update(|window, cx| {
            assert!(is_inert(&inside[0], window, cx));
            dialogs[1].update(cx, |dialog, cx| dialog.close(window, cx));
        });
        settle(cx);
        cx.update(|window, cx| assert!(!is_inert(&inside[0], window, cx)));

        cx.update(|window, cx| {
            dialogs[0].update(cx, |dialog, cx| dialog.close(window, cx));
        });
        settle(cx);
        assert_eq!(focus(&behind, cx), Some(behind.clone()));
        cx.update(|window, cx| assert!(!is_inert(&behind, window, cx)));
    }

    #[gpui::test]
    fn focus_moved_in_an_inactive_window_returns_on_activation(cx: &mut TestAppContext) {
        let (view, cx) = harness(cx);
        let behind = view.read_with(cx, |view, _| view.behind.clone());
        open(&view, 0, cx);
        cx.deactivate_window();
        settle(cx);
        assert_eq!(focus(&behind, cx), Some(behind.clone()));
        cx.update(|window, _| window.activate_window());
        settle(cx);
        cx.update(|window, cx| {
            let dialog = view.read(cx).dialogs[0].read(cx).focus_handle();
            assert!(dialog.contains_focused(window, cx));
        });
    }

    #[gpui::test]
    fn toasts_and_unmounted_dialogs_do_not_block(cx: &mut TestAppContext) {
        let (view, cx) = harness(cx);
        let (behind, toast) =
            view.read_with(cx, |view, _| (view.behind.clone(), view.toast.clone()));
        open(&view, 0, cx);
        cx.update(|window, cx| toast.update(cx, |toast, cx| toast.show(window, cx)));
        settle(cx);
        let toast = toast.read_with(cx, |toast, _| toast.focus_handle().clone());
        assert_eq!(focus(&toast, cx), Some(toast.clone()));

        // The page holding the dialog is gone, although its state stays open.
        view.update(cx, |view, cx| {
            view.mounted = false;
            cx.notify();
        });
        settle(cx);
        cx.update(|window, cx| assert!(!is_inert(&behind, window, cx)));
        assert_eq!(focus(&behind, cx), Some(behind.clone()));
    }
}
