//! The "NEW" bars over the top and bottom of the server rail: shown while a server with mentions is scrolled out of
//! view on that side, and clicked, they scroll it into view (`tS` and the `unreadMentionsIndicator*` of module 54982,
//! the bar of module 173860, stylesheet classes `bar_oJAkDB`, `mention_oJAkDB`, `unreadMentionsIndicator*_5dqHTG`).
//!
//! Only mentions count: the rail's `isUnread` is always false and `isMentioned` asks for high-importance mentions (a
//! closed folder for any of its servers). Which rows are out of view is read from where the rail painted them
//! (`rail_folders::painted_rows`) after layout; a change shows on the next frame, where the client debounces it 200ms.

use super::motion::{self, Ease, css};
use super::rail_folders::{self, RowRect};
use super::{Root, color, shadow_medium};
use dc_state::Id;
use gpui::{
    AnyElement, Bounds, Context, FontWeight, IntoElement, Pixels, canvas, div, point,
    prelude::*, px,
};
use std::cell::Cell;
use std::collections::HashSet;

/// `i9` of module 54982 with the rail's 40px icons and 8px gap: a row with its gap, and the part of it that must be
/// above the bottom edge (less its `bottomInset`) to count as in view.
const ROW_TOTAL: f32 = 48.;
const BADGE_VISIBLE_BUFFER: f32 = ROW_TOTAL - 16.;
const BOTTOM_INSET: f32 = 16.;
/// `scrollIntoViewNode({padding: 24})` when a bar is clicked.
const JUMP_PADDING: f32 = 24.;

/// The row a bar would jump to: the first mentioned row out of view from its edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Target {
    id: Id,
    folder: bool,
}

thread_local! {
    /// The targets of the (top, bottom) bars as last laid out.
    static TARGETS: Cell<(Option<Target>, Option<Target>)> = const { Cell::new((None, None)) };
}

/// What carries a mention: the servers with high-importance mentions, and the closed folders holding one.
struct Mentioned {
    guilds: HashSet<Id>,
    folders: HashSet<Id>,
}

impl Mentioned {
    fn row(&self, row: &RowRect) -> bool {
        if row.folder {
            self.folders.contains(&row.id)
        } else {
            self.guilds.contains(&row.id)
        }
    }
}

/// The bars' targets: scanning from each edge, the first mentioned row before the first row in view (`calculateState`).
fn targets(
    rows: &[RowRect],
    viewport: Bounds<Pixels>,
    mentioned: &Mentioned,
) -> (Option<Target>, Option<Target>) {
    let top = f32::from(viewport.origin.y);
    let bottom = f32::from(viewport.bottom());
    // `isItemVisible`: from the top, a row whose top is in view; from the bottom, one whose row and buffer clear the
    // inset bottom edge.
    let visible_from_top = |row: &RowRect| row.top >= top;
    let visible_from_bottom =
        |row: &RowRect| row.top + ROW_TOTAL + BADGE_VISIBLE_BUFFER <= bottom - BOTTOM_INSET;
    let scan = |rows: &mut dyn Iterator<Item = &RowRect>, visible: &dyn Fn(&RowRect) -> bool| {
        for row in rows {
            if visible(row) {
                break;
            }
            if mentioned.row(row) {
                return Some(Target {
                    id: row.id,
                    folder: row.folder,
                });
            }
        }
        None
    };
    let mut sorted = rows.to_vec();
    sorted.sort_by(|a, b| a.top.total_cmp(&b.top));
    (
        scan(&mut sorted.iter(), &visible_from_top),
        scan(&mut sorted.iter().rev(), &visible_from_bottom),
    )
}

impl Root {
    fn rail_mentioned(&self) -> Mentioned {
        let mut mentioned = Mentioned {
            guilds: HashSet::new(),
            folders: HashSet::new(),
        };
        for guild in self.stores.guilds.iter() {
            if self.guild_rail_counts(guild).high_mentions > 0 {
                mentioned.guilds.insert(guild.id);
            }
        }
        for item in self.stores.folders.roots() {
            if let dc_state::folders::Item::Folder(folder) = item
                && !self.stores.folders.is_expanded(folder.id)
                && folder.guilds.iter().any(|id| mentioned.guilds.contains(id))
            {
                mentioned.folders.insert(folder.id);
            }
        }
        mentioned
    }

    /// The two bars, laid over the rail's scroller (`list` is `rail_scroll`'s element). Placed after the scroller so the
    /// rows are painted, and so recorded, before they are read.
    pub(super) fn rail_mention_bars(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mentioned = self.rail_mentioned();
        let scroll = self.rail_scroll.clone();
        let probe = canvas(
            move |_, window, _| {
                let found = targets(&rail_folders::painted_rows(), scroll.bounds(), &mentioned);
                if TARGETS.with(|targets| targets.replace(found)) != found {
                    window.request_animation_frame();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_0()
        .into_any_element();
        let (top, bottom) = TARGETS.with(Cell::get);
        vec![
            probe,
            self.rail_mention_bar(false, top, cx),
            self.rail_mention_bar(true, bottom, cx),
        ]
    }

    /// One bar (`unreadMentionsIndicatorTop/Bottom_5dqHTG` around `bar_oJAkDB mention_oJAkDB`): 24px tall, 8px in from
    /// the rail's sides, 8px below the top or 24px above the bottom. It slides out past its edge (`translateY` to
    /// ±180%, a spring of friction 10 and tension 300, here eased over 300ms) and comes back after 100ms.
    fn rail_mention_bar(
        &self,
        reverse: bool,
        target: Option<Target>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let hidden = motion::value(
            motion::key(&("rail-mention-bar", reverse)),
            f32::from(target.is_none()),
            css(300., Ease::EaseOut),
        );
        let shift = px(24. * 1.8 * hidden * if reverse { 1. } else { -1. });
        let bar = div()
            .id(if reverse {
                "rail-mention-bar-bottom"
            } else {
                "rail-mention-bar-top"
            })
            .relative()
            .top(shift)
            .h(px(24.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(12.))
            .border_1()
            .border_color(color("--border-subtle"))
            .bg(color("--background-feedback-notification"))
            .shadow(vec![shadow_medium()])
            .text_size(px(12.))
            .line_height(px(16.))
            .font_weight(FontWeight(600.))
            .text_color(color("--text-overlay-light"))
            .child(dc_intl::tr("new").to_uppercase());
        let bar = match target {
            // `pointer-events: auto` on the bar alone: the row under it takes no part of the click.
            Some(target) => bar
                .occlude()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.jump_to_rail_row(target);
                    cx.notify();
                })),
            None => bar,
        };
        let edge = div()
            .absolute()
            .left_0()
            .w(px(72.))
            .px(px(8.))
            .overflow_hidden();
        let edge = if reverse {
            edge.bottom_0().pt(px(8.)).pb(px(24.))
        } else {
            edge.top_0().pt(px(8.)).pb(px(8.))
        };
        // `visibility: hidden` once out, so the rows under it take the pointer again.
        edge.when(hidden < 1., |edge| edge.child(bar))
            .into_any_element()
    }

    /// Scrolls the rail so `target` is in view with 24px to spare (`scrollToGuild`).
    fn jump_to_rail_row(&self, target: Target) {
        let Some(row) = rail_folders::painted_rows()
            .into_iter()
            .find(|row| row.id == target.id && row.folder == target.folder)
        else {
            return;
        };
        let scroll = &self.rail_scroll;
        let viewport = scroll.bounds();
        let (top, bottom) = (f32::from(viewport.origin.y), f32::from(viewport.bottom()));
        let offset = f32::from(scroll.offset().y);
        let shift = if row.top < top + JUMP_PADDING {
            top + JUMP_PADDING - row.top
        } else if row.top + row.height > bottom - JUMP_PADDING {
            bottom - JUMP_PADDING - (row.top + row.height)
        } else {
            0.
        };
        let max = f32::from(scroll.max_offset().y);
        scroll.set_offset(point(px(0.), px((offset + shift).clamp(-max, 0.))));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, size};

    fn row(id: Id, top: f32) -> RowRect {
        RowRect {
            id,
            folder: false,
            parent: None,
            top,
            height: 40.,
        }
    }

    fn mentioned(guilds: &[Id]) -> Mentioned {
        Mentioned {
            guilds: guilds.iter().copied().collect(),
            folders: HashSet::new(),
        }
    }

    #[test]
    fn a_mention_scrolled_past_either_edge_shows_that_edges_bar() {
        let viewport = Bounds::new(point(px(0.), px(100.)), size(px(72.), px(400.)));
        let rows: Vec<_> = (0..12).map(|i| row(i + 1, 4. + 48. * i as f32)).collect();
        let target = |id| Some(Target { id, folder: false });
        // Rows 1 and 2 start above the viewport; row 12 sits at 532, past 500 - 16 - the buffer.
        assert_eq!(targets(&rows, viewport, &mentioned(&[1, 12])), (target(1), target(12)));
        // The first row in view stops the scan: a mention below it from the top is not "above".
        assert_eq!(targets(&rows, viewport, &mentioned(&[5])), (None, None));
        // Nearest the edge first, as the scan goes.
        assert_eq!(targets(&rows, viewport, &mentioned(&[2, 1])), (target(1), None));
    }

    #[test]
    fn a_row_near_the_bottom_still_counts_as_out_of_view() {
        let viewport = Bounds::new(point(px(0.), px(0.)), size(px(72.), px(400.)));
        // 340 + 48 + 32 > 400 - 16: the row is drawn, but its badge would be under the edge.
        assert_eq!(
            targets(&[row(1, 340.)], viewport, &mentioned(&[1])).1,
            Some(Target { id: 1, folder: false })
        );
        assert_eq!(targets(&[row(1, 300.)], viewport, &mentioned(&[1])).1, None);
    }
}
