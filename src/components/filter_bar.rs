//! `FilterBar`: Official Minecraft Bedrock 1.27 search & filter toolbar (`filterBar`).
//!
//! Matches `menus-theme` (`filterBar_action_default` + `search-field-id` + `filter-button` + `sort-button`):
//! - Recessed dark search bar with leading magnifying-glass pixel glyph, live `Change`/`Submit`
//!   callbacks, one-click clear button (`✕`), optional active filter count badge, and trailing
//!   action slot for Sort/Filter controls.

use nsh_core::{element::is_desktop, prelude::*};

use crate::{
    foundation::{MIN_TOUCH_TARGET_PT, Size},
    theme::theme,
};

/// Props for [`FilterBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FilterBarProps {
    /// Controlled search query value.
    pub value: Prop<Option<SharedString>>,
    /// Uncontrolled initial query value.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Placeholder text inside the search field.
    pub placeholder: Prop<Option<SharedString>>,
    /// Number of active filters (renders a compact green pixel count pill when `> 0`).
    #[prop(default)]
    pub active_filter_count: Prop<u32>,
    /// Optional result summary label (e.g. `"3 个结果"`).
    pub result_count: Prop<Option<SharedString>>,
    /// Disables the search input.
    #[prop(default)]
    pub is_disabled: Prop<bool>,
    /// Enables platform spell-check / auto-correction (default `false` for search queries & filters).
    #[prop(default)]
    pub auto_correct: Prop<bool>,
    /// Optional trailing controls slot (e.g. Sort/Filter `Button` or `Select`).
    pub trailing: Prop<Option<Slot>>,
    /// Accessible label for the search field.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`FilterBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FilterBarEvent {
    /// Emitted whenever the search query changes.
    #[args(value)]
    Change(SharedString),
    /// Emitted when the user submits the search query (`Enter`).
    #[args(value)]
    Submit(SharedString),
    /// Emitted when the clear button (`✕`) is pressed.
    Clear,
}

/// Official Bedrock 1.27 `FilterBar` combining search input, clear button, active filter badge, and trailing actions.
#[component]
pub fn FilterBar(props: FilterBarProps, cx: Scope<FilterBarEvent>) -> impl IntoElement {
    let t = theme();
    let it = t.component.input;
    let st = t.component.surface;
    let unit = t.semantic.unit;
    let scale = t.semantic.ui_scale;
    let space_step = t.semantic.space_step;
    let desktop = is_desktop();

    let value_prop = props.value;
    let placeholder_prop = props.placeholder;
    let filter_cnt_prop = props.active_filter_count;
    let result_cnt_prop = props.result_count;
    let disabled_prop = props.is_disabled;
    let auto_correct_prop = props.auto_correct;
    let trailing_prop = props.trailing;

    let internal = signal(props.default_value.get());
    let focused = signal(false);
    let clear_hovered = signal(false);
    let clear_pressed = signal(false);

    let current = move || value_prop.get().unwrap_or_else(|| internal.get());

    let caret_color: Hsla = it.caret.into();
    let selection_color: Hsla = it.selection_bg.into();
    let placeholder_active: Hsla = it.placeholder.into();
    let placeholder_disabled: Hsla = t.semantic.text_disabled.into();
    let disabled_bg = t.semantic.disabled_bg;
    let active_bg = it.bg;
    let active_shadow = it.inner_shadow;
    let disabled_shadow = it.disabled_inner_shadow;
    let border_default = it.border;
    let border_disabled = t.semantic.border_disabled;
    let focus_ring = t.semantic.border_focus;
    let fg_active = it.fg;
    let fg_disabled = t.semantic.text_disabled;
    let text_muted = t.semantic.text_muted;
    let clear_hover_bg = it.clear_hover_bg;
    let clear_pressed_bg = it.clear_pressed_bg;
    let badge_bg = t.semantic.primary.bg;
    let badge_fg = t.semantic.primary.fg;
    let transparent = crate::theme::primitive::TRANSPARENT;

    let body_font = t.semantic.font_size_body;
    let sm_font = t.semantic.font_size_sm;
    let bar_h = if desktop {
        (Size::Md.scaled_height(true, scale) - unit).max(44.0 * scale)
    } else {
        (48.0_f32 * scale).max(MIN_TOUCH_TARGET_PT)
    };

    let inp = nsh_core::element::input()
        .flex_1()
        .w_full()
        .h_full()
        .value(move || current().to_string())
        .placeholder(move || {
            placeholder_prop
                .get()
                .unwrap_or_else(|| SharedString::from("Search..."))
                .to_string()
        })
        .placeholder_color(move || {
            if disabled_prop.get() {
                placeholder_disabled
            } else {
                placeholder_active
            }
        })
        .caret_color(caret_color)
        .selection_color(selection_color)
        .disabled(move || disabled_prop.get())
        .auto_correct(move || auto_correct_prop.get())
        .cursor(move || {
            if disabled_prop.get() {
                Cursor::NotAllowed
            } else {
                Cursor::Text
            }
        })
        .text_color(move || {
            if disabled_prop.get() {
                fg_disabled
            } else {
                fg_active
            }
        })
        .text_size(px(body_font))
        .optional_label(props.accessibility_label)
        .on_change(move |next: &str| {
            let shared = SharedString::from(next.to_owned());
            internal.set(shared.clone());
            cx.emit(FilterBarEvent::Change(shared));
        })
        .on_submit(move |submitted: &str| {
            cx.emit(FilterBarEvent::Submit(SharedString::from(
                submitted.to_owned(),
            )));
        });

    let search_box = view()
        .relative()
        .flex_1()
        .flex_row()
        .items_center()
        .h(px(bar_h))
        .pl(px(unit * 6.0))
        .pr(px(unit * 5.0))
        .pt(px(unit * 2.0))
        .gap(px(space_step * 2.0))
        .bg(move || {
            if disabled_prop.get() {
                disabled_bg
            } else {
                active_bg
            }
        })
        .border(px(it.border_width))
        .border_color(move || {
            if disabled_prop.get() {
                border_disabled
            } else {
                border_default
            }
        })
        .cursor(move || {
            if disabled_prop.get() {
                Cursor::NotAllowed
            } else {
                Cursor::Text
            }
        })
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .h(px(unit * 2.0))
                .pointer_events(PointerEvents::None)
                .bg(move || {
                    if disabled_prop.get() {
                        disabled_shadow
                    } else {
                        active_shadow
                    }
                }),
        )
        .child(
            text("⌕")
                .text_color(move || {
                    if disabled_prop.get() {
                        fg_disabled
                    } else {
                        text_muted
                    }
                })
                .text_size(px(body_font)),
        )
        .child(inp)
        .child(when(
            move || !disabled_prop.get() && !current().is_empty(),
            move || {
                nsh_base::button()
                    .focusable(false)
                    .cursor_pointer()
                    .accessibility_label(SharedString::from("Clear search"))
                    .on_mouse_enter(move |_: &MouseEvent| clear_hovered.set(true))
                    .on_mouse_leave(move |_: &MouseEvent| {
                        clear_hovered.set(false);
                        clear_pressed.set(false);
                    })
                    .on_press_down(move |_: &()| clear_pressed.set(true))
                    .on_press_up(move |_: &()| clear_pressed.set(false))
                    .on_press(move |_: &()| {
                        clear_pressed.set(false);
                        let empty = SharedString::from("");
                        internal.set(empty.clone());
                        cx.emit(FilterBarEvent::Change(empty));
                        cx.emit(FilterBarEvent::Clear);
                    })
                    .child(
                        view()
                            .px(px(unit * 2.0))
                            .py(px(unit))
                            .bg(move || {
                                if clear_pressed.get() {
                                    clear_pressed_bg
                                } else if clear_hovered.get() {
                                    clear_hover_bg
                                } else {
                                    transparent
                                }
                            })
                            .child(text("✕").text_color(text_muted).text_size(px(sm_font))),
                    )
            },
        ));

    let focused_search = crate::foundation::bind_view_focus(
        view()
            .flex_1()
            .flex_col()
            .border(px(unit))
            .border_color(move || {
                if !disabled_prop.get() && focused.get() {
                    focus_ring
                } else {
                    transparent
                }
            })
            .child(search_box),
        focused,
        move || disabled_prop.get(),
    );

    view()
        .flex_row()
        .items_center()
        .w_full()
        .p(px(space_step * 2.0))
        .gap(px(space_step * 2.5))
        .bg(st.bg_raised)
        .border(px(unit))
        .border_color(st.border)
        .child(focused_search)
        .child(when(
            move || filter_cnt_prop.get() > 0,
            move || {
                view()
                    .flex_row()
                    .items_center()
                    .justify_center()
                    .px(px(space_step * 2.0))
                    .py(px(unit))
                    .bg(badge_bg)
                    .border(px(unit))
                    .border_color(border_default)
                    .flex_shrink_0()
                    .child(
                        text(move || format!("筛选 {}", filter_cnt_prop.get()))
                            .text_color(badge_fg)
                            .text_size(px(sm_font))
                            .font_weight(FontWeight::BOLD),
                    )
            },
        ))
        .child(when(
            move || result_cnt_prop.get().is_some(),
            move || {
                text(move || result_cnt_prop.get().unwrap_or_default())
                    .text_color(text_muted)
                    .text_size(px(sm_font))
            },
        ))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(space_step * 2.0))
                .flex_shrink_0()
                .child(trailing_prop.get().map(Slot::element)),
        )
}

/// Terminal (Cells) representation of [`FilterBar`].
pub fn terminal_filter_bar_snapshot(query: &str, active_filters: u32) -> String {
    let q = if query.is_empty() { "Search..." } else { query };
    if active_filters > 0 {
        format!("[⌕ {q}] (Filters: {active_filters})")
    } else {
        format!("[⌕ {q}]")
    }
}
