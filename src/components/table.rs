//! `Table`, `TableHeader`, `TableRow`, & `TableCell`: OreUI structured data table (`ore-table`).
//!
//! Supports structured semantic subcomponents (`TableHeader`, `TableRow` with hover/selection,
//! `TableCell` with alignment & flex sizing), arbitrary custom children, keyboard row navigation
//! in Rust SSOT state, and Unicode box-drawing grid rendering on Terminal.

use nsh_core::prelude::*;

use crate::theme::theme;

/// Horizontal cell content alignment in [`TableCell`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TableAlign {
    /// Align content to the start (left in LTR).
    #[default]
    Start,
    /// Center content horizontally.
    Center,
    /// Align content to the end (right in LTR, useful for numbers/ping).
    End,
}

/// Pure Rust keyboard row-navigation state machine for [`Table`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableState {
    /// Total number of data rows.
    pub row_count: usize,
    /// Currently focused / selected row index.
    pub active_row: Option<usize>,
}

impl TableState {
    /// Create a table state for `row_count` rows.
    pub fn new(row_count: usize) -> Self {
        Self {
            row_count,
            active_row: if row_count > 0 { Some(0) } else { None },
        }
    }

    /// Move row focus up (`-1`) or down (`+1`).
    pub fn move_row(&mut self, delta: isize) -> Option<usize> {
        if self.row_count == 0 {
            self.active_row = None;
            return None;
        }
        let cur = self.active_row.unwrap_or(0) as isize;
        let next = (cur + delta).clamp(0, (self.row_count - 1) as isize) as usize;
        self.active_row = Some(next);
        self.active_row
    }
}

/// Props for [`Table`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableProps {
    /// Accessible caption / label for the table.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Table header / rows / children.
    pub children: Prop<Children>,
}

/// OreUI bordered data table container.
#[component]
pub fn Table(props: TableProps) -> impl IntoElement {
    let t = theme();
    let st = t.component.surface;

    view()
        .flex_col()
        .w_full()
        .bg(st.bg)
        .border(px(st.border_width))
        .border_color(st.border)
        .role(AccessibilityRole::Table)
        .optional_label(props.accessibility_label)
        .child(props.children)
}

/// Props for [`TableHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableHeaderProps {
    /// Header cells (`TableCell`).
    pub children: Prop<Children>,
}

/// OreUI distinct raised header row for [`Table`].
#[component]
pub fn TableHeader(props: TableHeaderProps) -> impl IntoElement {
    let t = theme();
    let st = t.component.surface;

    view()
        .flex_row()
        .items_center()
        .w_full()
        .px(px(st.padding))
        .py(px(t.semantic.space_step * 2.0))
        .bg(st.bg_sunken)
        .border_b(px(st.border_width))
        .border_color(st.border)
        .role(AccessibilityRole::Row)
        .child(props.children)
}

/// Props for [`TableRow`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableRowProps {
    /// Whether this row is currently selected / highlighted.
    #[prop(default)]
    pub is_selected: Prop<bool>,
    /// Whether hovering or clicking the row is interactive.
    #[prop(default)]
    pub interactive: Prop<bool>,
    /// Row cells (`TableCell`) or content.
    pub children: Prop<Children>,
}

/// Events emitted by [`TableRow`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TableRowEvent {
    /// Emitted when an interactive row is pressed.
    Press,
}

/// OreUI data row inside [`Table`] with hover and selection highlight support.
#[component]
pub fn TableRow(props: TableRowProps, cx: Scope<TableRowEvent>) -> impl IntoElement {
    let t = theme();
    let st = t.component.surface;
    let ot = t.component.overlay;
    let selected_prop = props.is_selected;
    let interactive_prop = props.interactive;
    let hovered = signal(false);

    view()
        .flex_row()
        .items_center()
        .w_full()
        .px(px(st.padding))
        .py(px(t.semantic.space_step * 2.5))
        .border_b(px(t.semantic.unit * 0.5))
        .border_color(st.divider)
        .role(AccessibilityRole::Row)
        .cursor(move || {
            if interactive_prop.get() {
                Cursor::Pointer
            } else {
                Cursor::Auto
            }
        })
        .bg(move || {
            if selected_prop.get() || (interactive_prop.get() && hovered.get()) {
                ot.item_hover_bg
            } else {
                st.bg
            }
        })
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .on_press(move |_: &()| {
            if interactive_prop.get() {
                cx.emit(TableRowEvent::Press);
            }
        })
        .child(props.children)
}

/// Props for [`TableCell`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableCellProps {
    /// Horizontal content alignment (`start` | `center` | `end`).
    #[prop(default)]
    pub align: Prop<TableAlign>,
    /// Fixed width in points (scaled by `ui_scale`); when omitted, fills proportionally (`flex_1`).
    pub width: Prop<Option<f32>>,
    /// Renders bold header typography (`TableHeader` cell).
    #[prop(default)]
    pub header: Prop<bool>,
    /// Cell content.
    pub children: Prop<Children>,
}

/// OreUI aligned cell inside [`TableHeader`] or [`TableRow`].
#[component]
pub fn TableCell(props: TableCellProps) -> impl IntoElement {
    let t = theme();
    let scale = t.semantic.ui_scale;
    let align_prop = props.align;
    let width_prop = props.width;
    let header_prop = props.header;
    let fg_header = t.semantic.text_secondary;
    let fg_body = t.semantic.text_primary;
    let sm_font = t.semantic.font_size_sm;
    let body_font = t.semantic.font_size_body;

    view()
        .flex_row()
        .items_center()
        .role(move || {
            if header_prop.get() {
                AccessibilityRole::ColumnHeader
            } else {
                AccessibilityRole::Cell
            }
        })
        .style_with(move |mut s| {
            s = match align_prop.get() {
                TableAlign::Start => s.justify_start(),
                TableAlign::Center => s.justify_center(),
                TableAlign::End => s.justify_end(),
            };
            if let Some(w) = width_prop.get() {
                s.w(px(w * scale)).flex_shrink_0()
            } else {
                s.flex_1()
            }
        })
        .children_each(props.children, move |child, _| {
            if child.__is_string() {
                let mut lbl = text("")
                    .text_color(move || {
                        if header_prop.get() {
                            fg_header
                        } else {
                            fg_body
                        }
                    })
                    .text_size(move || {
                        px(if header_prop.get() {
                            sm_font
                        } else {
                            body_font
                        })
                    });
                if header_prop.get() {
                    lbl = lbl.font_weight(FontWeight::BOLD);
                }
                lbl.child(child).into_element()
            } else {
                child.into_element()
            }
        })
}

/// Terminal (Cells) Unicode grid snapshot of [`Table`].
pub fn terminal_table_snapshot(headers: &[&str], rows: &[&[&str]]) -> String {
    let col_count = headers.len();
    let mut widths = vec![0usize; col_count];
    for (c, h) in headers.iter().enumerate() {
        widths[c] = widths[c].max(h.chars().count());
    }
    for row in rows {
        for (c, cell) in row.iter().take(col_count).enumerate() {
            widths[c] = widths[c].max(cell.chars().count());
        }
    }

    let format_row = |cells: &[&str]| -> String {
        let inner: Vec<String> = (0..col_count)
            .map(|c| {
                let s = cells.get(c).copied().unwrap_or("");
                format!(" {:width$} ", s, width = widths[c])
            })
            .collect();
        format!("│{}│", inner.join("│"))
    };

    let border_line = |left: char, mid: char, right: char| -> String {
        let segs: Vec<String> = widths.iter().map(|w| "─".repeat(w + 2)).collect();
        format!("{left}{}{right}", segs.join(&mid.to_string()))
    };

    let mut out = Vec::new();
    out.push(border_line('┌', '┬', '┐'));
    out.push(format_row(headers));
    out.push(border_line('├', '┼', '┤'));
    for row in rows {
        out.push(format_row(row));
    }
    out.push(border_line('└', '┴', '┘'));
    out.join("\n")
}
