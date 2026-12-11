use std::{cell::Cell, rc::Rc};

use gpui::*;

const IDLE_WIDTH: Pixels = px(3.);
const ACTIVE_WIDTH: Pixels = px(7.);
const MIN_THUMB_HEIGHT: Pixels = px(32.);
const RIGHT_INSET: Pixels = px(3.);

pub fn clipboard_scrollbar(
    scroll_handle: ScrollHandle,
    drag_anchor: Rc<Cell<Option<Pixels>>>,
    thumb_color: Hsla,
    view_id: EntityId,
) -> impl IntoElement {
    canvas(
        move |bounds, window, _| {
            let viewport_height = scroll_handle.bounds().size.height;
            let max_scroll = scroll_handle.max_offset().height;
            if max_scroll <= px(0.) || viewport_height <= px(0.) || bounds.size.height <= px(0.) {
                drag_anchor.set(None);
                return None;
            }

            let track_height = bounds.size.height;
            let visible_fraction = viewport_height / (viewport_height + max_scroll);
            let thumb_height = (track_height * visible_fraction)
                .max(MIN_THUMB_HEIGHT)
                .min(track_height - px(1.));
            if thumb_height <= px(0.) {
                drag_anchor.set(None);
                return None;
            }

            let travel = track_height - thumb_height;
            let progress = (-scroll_handle.offset().y / max_scroll).clamp(0., 1.);
            let thumb_top = bounds.top() + travel * progress;
            let hitbox =
                Rc::new(window.insert_hitbox(bounds, HitboxBehavior::BlockMouseExceptScroll));
            Some((
                scroll_handle,
                drag_anchor,
                hitbox,
                max_scroll,
                travel,
                thumb_top,
                thumb_height,
            ))
        },
        move |bounds, state, window, _cx| {
            let Some((
                scroll_handle,
                drag_anchor,
                hitbox,
                max_scroll,
                travel,
                thumb_top,
                thumb_height,
            )) = state
            else {
                return;
            };
            let hovered = window.is_window_hovered() && hitbox.is_hovered(window);
            let active = hovered || drag_anchor.get().is_some();
            let width = if active { ACTIVE_WIDTH } else { IDLE_WIDTH };
            let color = thumb_color.opacity(if active { 0.85 } else { 0.42 });
            let thumb = Bounds::new(
                point(bounds.right() - RIGHT_INSET - width, thumb_top),
                size(width, thumb_height),
            );
            window.paint_quad(fill(thumb, color).corner_radii(width / 2.));
            window.set_cursor_style(CursorStyle::Arrow, &hitbox);

            let scroll_to = Rc::new(move |thumb_y: Pixels| {
                let progress = ((thumb_y - bounds.top()) / travel).clamp(0., 1.);
                let offset = scroll_handle.offset();
                scroll_handle.set_offset(point(offset.x, -max_scroll * progress));
            });

            let down_hitbox = hitbox.clone();
            let down_anchor = drag_anchor.clone();
            let click_scroll = scroll_to.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if !phase.bubble()
                    || event.button != MouseButton::Left
                    || !down_hitbox.is_hovered(window)
                {
                    return;
                }
                cx.stop_propagation();
                let y = event.position.y;
                if y >= thumb_top && y < thumb_top + thumb_height {
                    down_anchor.set(Some(y - thumb_top));
                } else {
                    click_scroll(y - thumb_height / 2.);
                }
                cx.notify(view_id);
            });

            let move_anchor = drag_anchor.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture {
                    return;
                }
                if let Some(anchor) = move_anchor.get() {
                    if event.dragging() {
                        scroll_to(event.position.y - anchor);
                        cx.stop_propagation();
                    } else {
                        move_anchor.set(None);
                    }
                    cx.notify(view_id);
                } else if hovered != (window.is_window_hovered() && hitbox.is_hovered(window)) {
                    cx.notify(view_id);
                }
            });

            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture
                    && event.button == MouseButton::Left
                    && drag_anchor.take().is_some()
                {
                    cx.stop_propagation();
                    cx.notify(view_id);
                }
            });
            window.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture && hovered {
                    cx.notify(view_id);
                }
            });
        },
    )
    .size_full()
}
