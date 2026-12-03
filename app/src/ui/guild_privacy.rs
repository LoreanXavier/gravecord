//! The server menu's Privacy Settings: the small "Privacy Settings—<server>" dialog of module 632038 (`O`), with the
//! server's own entries of the account's privacy lists. Direct Messages (`b`), Message requests (`y`), Share my
//! activity (`p`) and Activity joining (`I`), each a switch with its note, then the Community Servers safety line and
//! Done. Each switch puts the server in or takes it out of its list in the settings proto (module 253932), the same
//! lists Data & Privacy edits.

use super::create_channel::switch;
use super::settings::privacy::with_guild;
use super::{Root, color, modal};
use dc_proto::settings::{
    ACTIVITY_JOINING_RESTRICTED_GUILDS, ACTIVITY_RESTRICTED_GUILDS, DM_RESTRICTED_GUILDS, IdList,
    MESSAGE_REQUEST_RESTRICTED_GUILDS,
};
use dc_state::Id;
use gpui::{
    AnyElement, Context, FontWeight, HighlightStyle, InteractiveText, IntoElement, SharedString,
    StyledText, div, prelude::*, px,
};

/// `MVz.MESSAGE_REQUESTS` and `MVz.ACTIVITY_STATUS_SETTINGS` (`getArticleURL`), and the `policyLink` of `LNsV04`.
const REQUESTS_ARTICLE: &str = "https://support.discord.com/hc/en-us/articles/7924992471191";
const ACTIVITY_ARTICLE: &str = "https://support.discord.com/hc/en-us/articles/7931156448919";
const POLICY: &str = "https://discord.com/safety/360043709612-our-policies";

/// What the four switches show for a server: (on, disabled).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Switches {
    pub dms: bool,
    pub requests: (bool, bool),
    pub activity: bool,
    pub joining: bool,
}

/// `b`, `y`, `p` and `I` for a server (not "All servers"): each on unless the server is in its list; Message requests
/// is off and disabled while the server takes no direct messages.
pub(super) fn switches(
    guild: Id,
    dms: &[Id],
    requests: &[Id],
    activity: &[Id],
    joining: &[Id],
) -> Switches {
    let dms_off = dms.contains(&guild);
    Switches {
        dms: !dms_off,
        requests: (!dms_off && !requests.contains(&guild), dms_off),
        activity: !activity.contains(&guild),
        joining: !joining.contains(&guild),
    }
}

impl Root {
    pub(super) fn open_guild_privacy(&mut self, guild: Id, cx: &mut Context<Self>) {
        self.guild_privacy = Some(guild);
        cx.notify();
    }

    /// A switch was pressed: the server goes into `list` (switched off) or out of it.
    fn guild_privacy_toggled(&mut self, list: &IdList, guild: Id, on: bool) {
        let next = with_guild(&self.stores.proto_ids(list), guild, !on);
        self.set_ids(list, &next);
    }

    pub(super) fn guild_privacy_modal(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let guild = self.guild_privacy?;
        let name = self.stores.guild(guild)?.name.clone();
        let state = switches(
            guild,
            &self.stores.proto_ids(&DM_RESTRICTED_GUILDS),
            &self.stores.proto_ids(&MESSAGE_REQUEST_RESTRICTED_GUILDS),
            &self.stores.proto_ids(&ACTIVITY_RESTRICTED_GUILDS),
            &self.stores.proto_ids(&ACTIVITY_JOINING_RESTRICTED_GUILDS),
        );
        let requests_note = linked_note("guild-privacy-requests-link", "wkm9a3", REQUESTS_ARTICLE, cx);
        let joining_note = linked_note("guild-privacy-joining-link", "jXKQCu", ACTIVITY_ARTICLE, cx);
        let policy = linked_runs("guild-privacy-policy", "LNsV04", POLICY, cx);
        let row = |id: &'static str,
                   title: SharedString,
                   note: AnyElement,
                   (on, disabled): (bool, bool),
                   list: &'static IdList| {
            div()
                .id(id)
                .flex()
                .gap(px(24.))
                .when(!disabled, |row| row.cursor_pointer())
                .when(disabled, |row| row.opacity(0.5))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if !disabled {
                        this.guild_privacy_toggled(list, guild, !on);
                    }
                    cx.notify();
                }))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_size(px(16.))
                                .line_height(px(20.))
                                .font_weight(FontWeight(500.))
                                .text_color(color("--text-strong"))
                                .child(title),
                        )
                        .child(note),
                )
                .child(switch(on))
        };
        let body = div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(row(
                "guild-privacy-dms",
                dc_intl::string("RAQUSN").into_owned().into(),
                note_text(dc_intl::string("G7c3Xo").into_owned()),
                (state.dms, false),
                &DM_RESTRICTED_GUILDS,
            ))
            .child(row(
                "guild-privacy-requests",
                dc_intl::string("3o2ojh").into_owned().into(),
                requests_note,
                state.requests,
                &MESSAGE_REQUEST_RESTRICTED_GUILDS,
            ))
            .child(row(
                "guild-privacy-activity",
                dc_intl::string("WhdCGP").into_owned().into(),
                note_text(dc_intl::string("UQ9RHJ").into_owned()),
                (state.activity, false),
                &ACTIVITY_RESTRICTED_GUILDS,
            ))
            .child(row(
                "guild-privacy-joining",
                dc_intl::string("T+nevN").into_owned().into(),
                joining_note,
                (state.joining, false),
                &ACTIVITY_JOINING_RESTRICTED_GUILDS,
            ))
            .child(
                div()
                    .text_size(px(14.))
                    .line_height(px(18.))
                    .text_color(color("--text-default"))
                    .child(policy),
            )
            .into_any_element();
        let title = format!("{}\u{2014}{name}", dc_intl::string("BayiAo"));
        Some(modal::render_small(
            modal::Spec {
                id: "guild-privacy-modal",
                title: title.into(),
                subtitle: None,
                body: Some(body),
                buttons: vec![modal::button(
                    "guild-privacy-done",
                    dc_intl::string("i4jeWR").into_owned(),
                    modal::Tone::Primary,
                    |this, _, _| this.guild_privacy = None,
                )],
                close: Box::new(|this, _, _| this.guild_privacy = None),
            },
            cx,
        ))
    }
}

/// A switch's note (`note` of the form switch): 14px in `--text-subtle`, 4px under the title.
fn note_text(text: String) -> AnyElement {
    div()
        .mt(px(4.))
        .text_size(px(14.))
        .line_height(px(18.))
        .text_color(color("--text-subtle"))
        .child(text)
        .into_any_element()
}

fn linked_note(
    id: &'static str,
    key: &str,
    url: &'static str,
    cx: &mut Context<Root>,
) -> AnyElement {
    div()
        .mt(px(4.))
        .text_size(px(14.))
        .line_height(px(18.))
        .text_color(color("--text-subtle"))
        .child(linked_runs(id, key, url, cx))
        .into_any_element()
}

/// The message `key` with its `$link` run in `--text-link`, opening `url`.
fn linked_runs(id: &'static str, key: &str, url: &'static str, cx: &mut Context<Root>) -> AnyElement {
    let mut text = String::new();
    let mut links = Vec::new();
    let mut highlights = Vec::new();
    for (run, tag) in dc_intl::format_runs(key, &[]) {
        let start = text.len();
        text.push_str(&run);
        if tag.as_deref() == Some("$link") {
            links.push(start..text.len());
            highlights.push((
                start..text.len(),
                HighlightStyle {
                    color: Some(color("--text-link").into()),
                    ..Default::default()
                },
            ));
        }
    }
    let open = cx.listener(move |this, _: &usize, _, cx| this.follow_link(url, "", cx));
    InteractiveText::new(id, StyledText::new(text).with_highlights(highlights))
        .on_click(links, move |index, window, cx| open(&index, window, cx))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_switch_reads_its_own_list_and_requests_follow_direct_messages() {
        assert_eq!(
            switches(5, &[], &[], &[], &[]),
            Switches {
                dms: true,
                requests: (true, false),
                activity: true,
                joining: true
            }
        );
        let restricted = switches(5, &[5], &[], &[5], &[7]);
        assert!(!restricted.dms);
        assert_eq!(restricted.requests, (false, true), "no DMs, no requests");
        assert!(!restricted.activity);
        assert!(restricted.joining, "another server's entry");
        assert_eq!(switches(5, &[], &[5], &[], &[5]).requests, (false, false));
    }
}
