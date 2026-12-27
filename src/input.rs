use crate::theme;
use gpui::{
    App, Bounds, ClipboardItem, Context, CursorStyle, Element, ElementId, ElementInputHandler,
    Entity, EntityInputHandler, EventEmitter, FocusHandle, Focusable, GlobalElementId,
    InspectorElementId, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    PaintQuad, Pixels, Point, ShapedLine, SharedString, Style, TextRun, UTF16Selection,
    UnderlineStyle, Window, actions, div, fill, point, prelude::*, px, relative, size,
};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

actions!(
    whaler_input,
    [
        Backspace,
        Delete,
        Left,
        Right,
        SelectLeft,
        SelectRight,
        SelectAll,
        Home,
        End,
        Paste,
        Cut,
        Copy,
        Submit,
        Cancel,
        Up,
        Down,
        ShowCharacterPalette,
    ]
);

#[derive(Clone, Debug)]
pub enum InputEvent {
    Change(String),
    Submit(String),
    Cancel,
    Up,
    Down,
}

pub struct TextInput {
    focus_handle: FocusHandle,
    content: SharedString,
    placeholder: SharedString,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    last_lines: Vec<ShapedLine>,
    last_line_ranges: Vec<(usize, usize)>,
    last_line_height: Pixels,
    last_bounds: Option<Bounds<Pixels>>,
    is_selecting: bool,
    pub monospace: bool,
    pub emit_submit: bool,
    pub masked: bool,
    pub multiline: bool,
}

impl EventEmitter<InputEvent> for TextInput {}

impl TextInput {
    pub fn new(
        cx: &mut Context<Self>,
        placeholder: impl Into<SharedString>,
        initial: impl Into<SharedString>,
    ) -> Self {
        let content: SharedString = initial.into();
        let end = content.len();
        Self {
            focus_handle: cx.focus_handle(),
            content,
            placeholder: placeholder.into(),
            selected_range: end..end,
            selection_reversed: false,
            marked_range: None,
            last_lines: vec![],
            last_line_ranges: vec![],
            last_line_height: px(18.),
            last_bounds: None,
            is_selecting: false,
            monospace: false,
            emit_submit: true,
            masked: false,
            multiline: false,
        }
    }

    pub fn monospace(mut self, yes: bool) -> Self {
        self.monospace = yes;
        self
    }

    pub fn masked(mut self, yes: bool) -> Self {
        self.masked = yes;
        self
    }

    pub fn multiline(mut self, yes: bool) -> Self {
        self.multiline = yes;
        self
    }

    pub fn value(&self) -> String {
        self.content.to_string()
    }

    pub fn set_placeholder(
        &mut self,
        placeholder: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        self.placeholder = placeholder.into();
        cx.notify();
    }

    pub fn set_value(
        &mut self,
        value: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.content = value.into();
        let end = self.content.len();
        self.selected_range = end..end;
        self.selection_reversed = false;
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(InputEvent::Change(self.content.to_string()));
        cx.notify();
    }

    pub fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.set_value("", window, cx);
    }

    /// Update the content without needing a `Window` (used when switching pages/engines).
    pub fn set_value_silent(&mut self, value: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.content = value.into();
        let end = self.content.len();
        self.selected_range = end..end;
        self.selection_reversed = false;
        self.marked_range = None;
        self.last_lines.clear();
        self.last_line_ranges.clear();
        self.last_bounds = None;
        self.is_selecting = false;
        cx.emit(InputEvent::Change(self.content.to_string()));
        cx.notify();
    }

    fn left(&mut self, _: &Left, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.previous_boundary(self.cursor_offset()), window, cx);
        } else {
            self.move_to(self.selected_range.start, window, cx)
        }
    }

    fn right(&mut self, _: &Right, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.next_boundary(self.selected_range.end), window, cx);
        } else {
            self.move_to(self.selected_range.end, window, cx)
        }
    }

    fn select_left(&mut self, _: &SelectLeft, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.previous_boundary(self.cursor_offset()), window, cx);
    }

    fn select_right(&mut self, _: &SelectRight, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.next_boundary(self.cursor_offset()), window, cx);
    }

    fn select_all(&mut self, _: &SelectAll, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, window, cx);
        self.select_to(self.content.len(), window, cx)
    }

    fn home(&mut self, _: &Home, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiline {
            let offset = self.cursor_offset().min(self.content.len());
            let start = self.content[..offset]
                .rfind('\n')
                .map(|i| i + 1)
                .unwrap_or(0);
            self.move_to(start, window, cx);
        } else {
            self.move_to(0, window, cx);
        }
    }

    fn end(&mut self, _: &End, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiline {
            let offset = self.cursor_offset().min(self.content.len());
            let end = self.content[offset..]
                .find('\n')
                .map(|i| offset + i)
                .unwrap_or(self.content.len());
            self.move_to(end, window, cx);
        } else {
            self.move_to(self.content.len(), window, cx);
        }
    }

    fn move_vertical(&mut self, delta: isize, window: &mut Window, cx: &mut Context<Self>) {
        let offset = self.cursor_offset().min(self.content.len());
        let line_start = self.content[..offset]
            .rfind('\n')
            .map(|i| i + 1)
            .unwrap_or(0);
        let line_end = self.content[offset..]
            .find('\n')
            .map(|i| offset + i)
            .unwrap_or(self.content.len());
        let column = offset.saturating_sub(line_start);
        let (target_start, target_end) = if delta < 0 {
            if line_start == 0 {
                return;
            }
            let prev_end = line_start - 1;
            let prev_start = self.content[..prev_end]
                .rfind('\n')
                .map(|i| i + 1)
                .unwrap_or(0);
            (prev_start, prev_end)
        } else {
            if line_end >= self.content.len() {
                return;
            }
            let next_start = line_end + 1;
            let next_end = self.content[next_start..]
                .find('\n')
                .map(|i| next_start + i)
                .unwrap_or(self.content.len());
            (next_start, next_end)
        };
        let mut target = (target_start + column).min(target_end);
        while target > target_start && !self.content.is_char_boundary(target) {
            target -= 1;
        }
        self.move_to(target, window, cx);
    }

    fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            let prev = self.previous_boundary(self.cursor_offset());
            if self.cursor_offset() == prev {
                window.play_system_bell();
                return;
            }
            self.select_to(prev, window, cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            let next = self.next_boundary(self.cursor_offset());
            if self.cursor_offset() == next {
                window.play_system_bell();
                return;
            }
            self.select_to(next, window, cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.is_selecting = true;
        window.focus(&self.focus_handle, cx);
        window.request_virtual_keyboard();
        if event.modifiers.shift {
            self.select_to(self.index_for_mouse_position(event.position), window, cx);
        } else {
            self.move_to(self.index_for_mouse_position(event.position), window, cx)
        }
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _window: &mut Window, _cx: &mut Context<Self>) {
        self.is_selecting = false;
    }

    fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_selecting {
            self.select_to(self.index_for_mouse_position(event.position), window, cx);
        }
    }

    fn show_character_palette(
        &mut self,
        _: &ShowCharacterPalette,
        window: &mut Window,
        _: &mut Context<Self>,
    ) {
        window.show_character_palette();
    }

    fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            let clean = if self.multiline {
                text.replace("\r\n", "\n").replace('\r', "\n")
            } else {
                text.replace(['\n', '\r'], " ")
            };
            self.replace_text_in_range(None, &clean, window, cx);
        }
    }

    fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
        }
    }

    fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
            self.replace_text_in_range(None, "", window, cx)
        }
    }

    fn submit(&mut self, _: &Submit, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiline {
            self.replace_text_in_range(None, "\n", window, cx);
        } else if self.emit_submit {
            cx.emit(InputEvent::Submit(self.content.to_string()));
        }
    }

    fn cancel(&mut self, _: &Cancel, _window: &mut Window, cx: &mut Context<Self>) {
        cx.emit(InputEvent::Cancel);
    }

    fn up(&mut self, _: &Up, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiline {
            self.move_vertical(-1, window, cx);
        } else {
            cx.emit(InputEvent::Up);
        }
    }

    fn down(&mut self, _: &Down, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiline {
            self.move_vertical(1, window, cx);
        } else {
            cx.emit(InputEvent::Down);
        }
    }

    fn move_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        self.selected_range = offset..offset;
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify()
    }

    fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        let Some(bounds) = self.last_bounds.as_ref() else {
            return 0;
        };
        if self.last_lines.is_empty() || self.last_line_ranges.is_empty() {
            return 0;
        }
        if position.y < bounds.top() {
            return 0;
        }
        if position.y > bounds.bottom() {
            return self.content.len();
        }
        let line_height = self.last_line_height.as_f32().max(1.0);
        let line_idx = (((position.y.as_f32() - bounds.top().as_f32()) / line_height)
            .floor()
            .max(0.0) as usize)
            .min(self.last_lines.len() - 1);
        let line = &self.last_lines[line_idx];
        let (start, end) = self.last_line_ranges[line_idx];
        let local = line.closest_index_for_x(position.x - bounds.left());
        start + local.min(end.saturating_sub(start))
    }

    fn select_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        if self.selection_reversed {
            self.selected_range.start = offset
        } else {
            self.selected_range.end = offset
        };
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify()
    }

    fn offset_from_utf16(&self, offset: usize) -> usize {
        let mut utf8_offset = 0;
        let mut utf16_count = 0;
        for ch in self.content.chars() {
            if utf16_count >= offset {
                break;
            }
            utf16_count += ch.len_utf16();
            utf8_offset += ch.len_utf8();
        }
        utf8_offset
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        let mut utf16_offset = 0;
        let mut utf8_count = 0;
        for ch in self.content.chars() {
            if utf8_count >= offset {
                break;
            }
            utf8_count += ch.len_utf8();
            utf16_offset += ch.len_utf16();
        }
        utf16_offset
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range_utf16: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range_utf16.start)..self.offset_from_utf16(range_utf16.end)
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .rev()
            .find_map(|(idx, _)| (idx < offset).then_some(idx))
            .unwrap_or(0)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .find_map(|(idx, _)| (idx > offset).then_some(idx))
            .unwrap_or(self.content.len())
    }
}

impl TextInput {
    fn line_position(&self, offset: usize, bounds: &Bounds<Pixels>) -> Option<(Pixels, Pixels)> {
        if self.last_lines.is_empty() || self.last_line_ranges.is_empty() {
            return None;
        }
        if self.last_line_ranges.last().map(|(_, e)| *e).unwrap_or(0) != self.content.len() {
            return None;
        }
        let offset = offset.min(self.content.len());
        let mut idx = self
            .last_line_ranges
            .iter()
            .rposition(|(start, _)| offset >= *start)
            .unwrap_or(0);
        idx = idx.min(self.last_lines.len() - 1);
        let (start, end) = self.last_line_ranges[idx];
        let local = offset
            .saturating_sub(start)
            .min(end.saturating_sub(start))
            .min(self.last_lines[idx].text.len());
        let x = bounds.left() + self.last_lines[idx].x_for_index(local);
        let y = px(bounds.top().as_f32() + self.last_line_height.as_f32() * idx as f32);
        Some((x, y))
    }
}

impl EntityInputHandler for TextInput {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual_range.replace(self.range_to_utf16(&range));
        Some(self.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected_range),
            reversed: self.selection_reversed,
        })
    }

    fn set_selected_text_range(
        &mut self,
        range_utf16: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selected_range = self.range_from_utf16(&range_utf16);
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn text_length_utf16(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.content.encode_utf16().count())
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());
        self.content =
            (self.content[0..range.start].to_owned() + new_text + &self.content[range.end..])
                .into();
        self.selected_range = range.start + new_text.len()..range.start + new_text.len();
        self.selection_reversed = false;
        self.marked_range.take();
        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(InputEvent::Change(self.content.to_string()));
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());
        self.content =
            (self.content[0..range.start].to_owned() + new_text + &self.content[range.end..])
                .into();
        if !new_text.is_empty() {
            self.marked_range = Some(range.start..range.start + new_text.len());
        } else {
            self.marked_range = None;
        }
        let insertion_start_utf16 = self.offset_to_utf16(range.start);
        let inserted_length_utf16 = new_text.encode_utf16().count();
        self.selected_range = new_selected_range_utf16
            .map(|selected| {
                self.range_from_utf16(
                    &(insertion_start_utf16 + selected.start.min(inserted_length_utf16)
                        ..insertion_start_utf16 + selected.end.min(inserted_length_utf16)),
                )
            })
            .unwrap_or_else(|| range.start + new_text.len()..range.start + new_text.len());
        self.selection_reversed = false;
        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(InputEvent::Change(self.content.to_string()));
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let range = self.range_from_utf16(&range_utf16);
        let (x1, y1) = self.line_position(range.start, &bounds)?;
        let (x2, y2) = self.line_position(range.end, &bounds)?;
        Some(Bounds::from_corners(
            point(x1, y1),
            point(x2, y2 + self.last_line_height),
        ))
    }

    fn selection_bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Vec<Bounds<Pixels>> {
        let range = self.range_from_utf16(&range_utf16);
        let Some((x1, y1)) = self.line_position(range.start, &bounds) else {
            return vec![];
        };
        let Some((x2, y2)) = self.line_position(range.end, &bounds) else {
            return vec![];
        };
        let mut out = vec![];
        if (y1.as_f32() - y2.as_f32()).abs() < 0.5 {
            out.push(Bounds::from_corners(
                point(x1, y1),
                point(x2, y2 + self.last_line_height),
            ));
            return out;
        }
        let lh = self.last_line_height.as_f32().max(1.0);
        let top_idx = (((y1.as_f32() - bounds.top().as_f32()) / lh)
            .floor()
            .max(0.0) as usize)
            .min(self.last_lines.len().saturating_sub(1));
        let bottom_idx = (((y2.as_f32() - bounds.top().as_f32()) / lh)
            .floor()
            .max(0.0) as usize)
            .min(self.last_lines.len().saturating_sub(1));
        for idx in top_idx..=bottom_idx {
            let line = &self.last_lines[idx];
            let y = px(bounds.top().as_f32() + lh * idx as f32);
            let left_x = if idx == top_idx { x1 } else { bounds.left() };
            let right_x = if idx == bottom_idx {
                x2
            } else {
                bounds.left() + line.width()
            };
            out.push(Bounds::from_corners(
                point(left_x, y),
                point(right_x, y + self.last_line_height),
            ));
        }
        out
    }

    fn character_index_for_point(
        &mut self,
        point: gpui::Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let last_bounds = self.last_bounds?;
        if self.last_lines.is_empty() || self.last_line_ranges.is_empty() {
            return None;
        }
        if self.last_line_ranges.last().map(|(_, e)| *e).unwrap_or(0) != self.content.len() {
            return None;
        }
        let line_point = last_bounds.localize(&point)?;
        let lh = self.last_line_height.as_f32().max(1.0);
        let idx = (((line_point.y.as_f32()) / lh).floor().max(0.0) as usize)
            .min(self.last_lines.len() - 1);
        let line = &self.last_lines[idx];
        let (start, end) = self.last_line_ranges[idx];
        let local = line
            .closest_index_for_x(line_point.x)
            .min(end.saturating_sub(start))
            .min(line.text.len());
        Some(self.offset_to_utf16(start + local))
    }
}

struct TextElement {
    input: Entity<TextInput>,
}

struct PrepaintState {
    lines: Vec<ShapedLine>,
    cursor: Option<PaintQuad>,
    selection: Vec<PaintQuad>,
    line_ranges: Vec<(usize, usize)>,
    line_height: Pixels,
}

impl Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = PrepaintState;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let input = self.input.read(cx);
        let line_count = if input.multiline {
            if input.content.is_empty() {
                input.placeholder.split('\n').count().max(1)
            } else {
                input.content.split('\n').count().max(1)
            }
        } else {
            1
        };
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        let line_height = window.line_height();
        style.size.height = px(line_height.as_f32() * line_count as f32).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let input = self.input.read(cx);
        let content = input.content.clone();
        let empty = content.is_empty();
        let selected_range = input.selected_range.clone();
        let cursor = input.cursor_offset().min(content.len());
        let style = window.text_style();
        let line_height = window.line_height();

        let (display_text, text_color): (SharedString, gpui::Hsla) = if empty {
            (input.placeholder.clone(), theme::faint().into())
        } else if input.masked {
            let masked: String = content
                .bytes()
                .map(|b| if b == b'\n' { '\n' } else { '*' })
                .collect();
            (SharedString::from(masked), style.color)
        } else {
            (content.clone(), style.color)
        };

        let line_ranges: Vec<(usize, usize)> = if empty {
            vec![(0, 0); display_text.split('\n').count().max(1)]
        } else {
            let mut ranges = vec![];
            let mut start = 0;
            for (i, b) in content.bytes().enumerate() {
                if b == b'\n' {
                    ranges.push((start, i));
                    start = i + 1;
                }
            }
            ranges.push((start, content.len()));
            ranges
        };

        let font_size = style.font_size.to_pixels(window.rem_size());
        let mut lines: Vec<ShapedLine> = vec![];
        let mut line_start = 0usize;
        for seg in display_text.split('\n') {
            let seg_len = seg.len();
            let line_end = line_start + seg_len;
            let base_run = TextRun {
                len: seg_len,
                font: style.font(),
                color: text_color,
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let runs: Vec<TextRun> = if seg_len == 0 {
                vec![]
            } else if let Some(marked_range) = input.marked_range.as_ref() {
                let ms = marked_range.start.saturating_sub(line_start).min(seg_len);
                let me = marked_range.end.saturating_sub(line_start).min(seg_len);
                if marked_range.end > line_start && marked_range.start < line_end && ms < me {
                    vec![
                        TextRun {
                            len: ms,
                            ..base_run.clone()
                        },
                        TextRun {
                            len: me - ms,
                            underline: Some(UnderlineStyle {
                                color: Some(base_run.color),
                                thickness: px(1.0),
                                wavy: false,
                            }),
                            ..base_run.clone()
                        },
                        TextRun {
                            len: seg_len - me,
                            ..base_run.clone()
                        },
                    ]
                    .into_iter()
                    .filter(|run| run.len > 0)
                    .collect()
                } else {
                    vec![base_run]
                }
            } else {
                vec![base_run]
            };
            let line = window.text_system().shape_line(
                SharedString::from(seg.to_string()),
                font_size,
                &runs,
                None,
            );
            lines.push(line);
            line_start = line_end + 1;
        }

        let y_for = |idx: usize| -> Pixels {
            px(bounds.top().as_f32() + line_height.as_f32() * idx as f32)
        };

        // Cursor position
        let cursor_line = line_ranges
            .iter()
            .rposition(|(start, _)| cursor >= *start)
            .unwrap_or(0)
            .min(lines.len().saturating_sub(1));
        let (c_start, c_end) = line_ranges.get(cursor_line).copied().unwrap_or((0, 0));
        let c_local = cursor
            .saturating_sub(c_start)
            .min(c_end.saturating_sub(c_start))
            .min(lines.get(cursor_line).map(|l| l.text.len()).unwrap_or(0));
        let cursor_x = lines
            .get(cursor_line)
            .map(|l| l.x_for_index(c_local))
            .unwrap_or(px(0.));
        let cursor_y = y_for(cursor_line);
        let cursor_quad = if selected_range.is_empty() {
            Some(fill(
                Bounds::new(
                    point(bounds.left() + cursor_x, cursor_y + px(1.)),
                    size(px(1.5), line_height - px(2.)),
                ),
                theme::accent(),
            ))
        } else {
            None
        };

        // Selection quads per line
        let mut selection_quads = vec![];
        if !selected_range.is_empty() {
            for (idx, (line_start, line_end)) in line_ranges.iter().enumerate() {
                let Some(line) = lines.get(idx) else {
                    break;
                };
                let sel_start = selected_range.start.max(*line_start);
                let sel_end = selected_range.end.min(*line_end);
                if sel_start > sel_end {
                    continue;
                }
                if sel_start == sel_end
                    && !(selected_range.start <= *line_start && selected_range.end >= *line_end)
                {
                    continue;
                }
                let x1_local = sel_start.saturating_sub(*line_start).min(line.text.len());
                let x2_local = sel_end.saturating_sub(*line_start).min(line.text.len());
                let x1 = bounds.left() + line.x_for_index(x1_local);
                let x2 = bounds.left() + line.x_for_index(x2_local);
                let y = y_for(idx);
                selection_quads.push(fill(
                    Bounds::from_corners(point(x1, y), point(x2, y + line_height)),
                    theme::accent().opacity(0.35),
                ));
            }
        }
        PrepaintState {
            lines,
            cursor: cursor_quad,
            selection: selection_quads,
            line_ranges,
            line_height,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.input.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.input.clone()),
            cx,
        );
        for quad in prepaint.selection.drain(..) {
            window.paint_quad(quad);
        }
        let line_height = prepaint.line_height;
        for (idx, line) in prepaint.lines.iter().enumerate() {
            let origin = point(
                bounds.left(),
                px(bounds.top().as_f32() + line_height.as_f32() * idx as f32),
            );
            line.paint(origin, line_height, gpui::TextAlign::Left, None, window, cx)
                .unwrap();
        }
        if focus_handle.is_focused(window) {
            if let Some(cursor) = prepaint.cursor.take() {
                window.paint_quad(cursor);
            }
        }
        let lines = std::mem::take(&mut prepaint.lines);
        let line_ranges = std::mem::take(&mut prepaint.line_ranges);
        self.input.update(cx, |input, _cx| {
            input.last_lines = lines;
            input.last_line_ranges = line_ranges;
            input.last_line_height = line_height;
            input.last_bounds = Some(bounds);
        });
    }
}

impl Render for TextInput {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut root = div()
            .flex()
            .key_context("WhalerInput")
            .track_focus(&self.focus_handle(cx))
            .cursor(CursorStyle::IBeam)
            .w_full()
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::home))
            .on_action(cx.listener(Self::end))
            .on_action(cx.listener(Self::show_character_palette))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(Self::submit))
            .on_action(cx.listener(Self::cancel))
            .on_action(cx.listener(Self::up))
            .on_action(cx.listener(Self::down))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .child(TextElement { input: cx.entity() });
        if self.multiline {
            root = root.items_start();
        } else {
            root = root.items_center().h(px(22.));
        }
        root
    }
}

impl Focusable for TextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl TextInput {
    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        window.focus(&self.focus_handle, cx);
    }
}
