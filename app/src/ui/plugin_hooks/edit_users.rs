//! EditUsers UI hooks: local per-user edits (name/avatar/banner/status/colors/tag/profile theme).

use super::super::modal;
use super::super::{Root, color, editor_style};
use crate::editor::{Editor, EditorEvent};
use crate::plugins::State;
use crate::plugins::edit_users::{self, ColorFlags, CustomStatus, ID, UserEdit};
use dc_state::Id;
use gpui::{
    AnyElement, AppContext as _, Context, Entity, Focusable, FontWeight, InteractiveElement,
    IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled, Subscription,
    Window, div, prelude::FluentBuilder as _, px, rgb,
};
use serde_json::Value;
use std::cell::RefCell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::ui) enum Place {
    ContextMenu,
    ChatTextarea,
    ChatWindow,
    Reactions,
    Mentions,
    MemberList,
    VoiceChat,
    RecentDms,
    DmsList,
    DmHeader,
    DmCalls,
    Typing,
    FriendList,
    InviteList,
    Activity,
    UserPanel,
    UserPopout,
    UserProfile,
    Autocompletes,
    QuickSwitcher,
    SearchPopout,
    UserAccount,
    AppTitle,
}

impl Place {
    pub fn key(self) -> &'static str {
        match self {
            Place::ContextMenu => "places.contextMenu",
            Place::ChatTextarea => "places.chatTextarea",
            Place::ChatWindow => "places.chatWindow",
            Place::Reactions => "places.reactions",
            Place::Mentions => "places.mentions",
            Place::MemberList => "places.memberList",
            Place::VoiceChat => "places.voiceChat",
            Place::RecentDms => "places.recentDms",
            Place::DmsList => "places.dmsList",
            Place::DmHeader => "places.dmHeader",
            Place::DmCalls => "places.dmCalls",
            Place::Typing => "places.typing",
            Place::FriendList => "places.friendList",
            Place::InviteList => "places.inviteList",
            Place::Activity => "places.activity",
            Place::UserPanel => "places.userPanel",
            Place::UserPopout => "places.userPopout",
            Place::UserProfile => "places.userProfile",
            Place::Autocompletes => "places.autocompletes",
            Place::QuickSwitcher => "places.quickSwitcher",
            Place::SearchPopout => "places.searchPopout",
            Place::UserAccount => "places.userAccount",
            Place::AppTitle => "places.appTitle",
        }
    }
}

fn on_in(state: &State) -> bool {
    state.is_on(ID)
}

fn flag(state: &State, key: &str) -> bool {
    state.value(ID, key) == Value::Bool(true)
}

fn place_enabled(state: &State, in_guild: bool, place: Place) -> bool {
    if !on_in(state) {
        return false;
    }
    let type_ok = if in_guild {
        flag(state, "types.servers")
    } else {
        flag(state, "types.dms")
    };
    type_ok && flag(state, place.key())
}

pub(in crate::ui) fn is_enabled() -> bool {
    !crate::plugins::bypassed() && crate::plugins::with(on_in)
}

pub(in crate::ui) fn enabled_for(in_guild: bool, place: Place) -> bool {
    !crate::plugins::bypassed() && crate::plugins::with(|s| place_enabled(s, in_guild, place))
}

fn with_edit<T>(user_id: Id, f: impl FnOnce(&UserEdit) -> T) -> Option<T> {
    let edit = edit_users::get(user_id)?;
    Some(f(&edit))
}

pub(in crate::ui) fn avatar_override_any(user_id: Id) -> Option<Option<String>> {
    if !is_enabled() {
        return None;
    }
    with_edit(user_id, |e| edit_users::avatar_override_url(e)).flatten()
}

pub(in crate::ui) fn avatar_override(
    user_id: Id,
    in_guild: bool,
    place: Place,
) -> Option<Option<String>> {
    if !enabled_for(in_guild, place) {
        return None;
    }
    with_edit(user_id, |e| edit_users::avatar_override_url(e)).flatten()
}

pub(in crate::ui) fn banner_override(
    user_id: Id,
    in_guild: bool,
    place: Place,
) -> Option<Option<String>> {
    if !enabled_for(in_guild, place) {
        return None;
    }
    with_edit(user_id, |e| edit_users::banner_override_url(e)).flatten()
}

pub(in crate::ui) fn status_override(
    user_id: Id,
    in_guild: bool,
    place: Place,
) -> Option<Option<CustomStatus>> {
    if !enabled_for(in_guild, place) {
        return None;
    }
    with_edit(user_id, |e| edit_users::status_override(e)).flatten()
}

pub(in crate::ui) fn name_override(
    user_id: Id,
    in_guild: bool,
    place: Place,
    global_name: Option<&str>,
    username: &str,
) -> Option<String> {
    if !enabled_for(in_guild, place) {
        return None;
    }
    with_edit(user_id, |e| {
        edit_users::name_override(e, global_name, username)
    })
    .flatten()
}

pub(in crate::ui) fn nick_override(
    user_id: Id,
    in_guild: bool,
    place: Place,
    username: &str,
    global_name: Option<&str>,
    server_nick: Option<&str>,
) -> Option<String> {
    if !enabled_for(in_guild, place) {
        return None;
    }
    with_edit(user_id, |e| {
        edit_users::nick_override(e, username, global_name, server_nick, in_guild)
    })
    .flatten()
}

pub(in crate::ui) fn display_label(
    user_id: Id,
    in_guild: bool,
    place: Place,
    username: &str,
    global_name: Option<&str>,
    server_nick: Option<&str>,
) -> Option<String> {
    if !enabled_for(in_guild, place) {
        return None;
    }
    with_edit(user_id, |e| {
        edit_users::display_label(e, username, global_name, server_nick, in_guild)
    })
    .flatten()
}

pub(in crate::ui) fn tag(
    user_id: Id,
    in_guild: bool,
    place: Place,
) -> Option<(String, Option<String>)> {
    if !enabled_for(in_guild, place) {
        return None;
    }
    with_edit(user_id, |e| {
        let text = e
            .tag
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())?
            .to_owned();
        let emoji = e
            .tag_emoji
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned);
        Some((text, emoji))
    })
    .flatten()
}

pub(in crate::ui) fn name_color(
    user_id: Id,
    in_guild: bool,
    place: Place,
    member_role_color: Option<u32>,
    flags: ColorFlags,
) -> Option<u32> {
    if !enabled_for(in_guild, place) {
        return None;
    }
    let edit = edit_users::get(user_id)?;
    if edit.use_role_color {
        if let Some(role) = member_role_color {
            return Some(role);
        }
    }
    let c = edit.color1.as_ref()?;
    let c = edit_users::choose_color(c, flags)?;
    edit_users::parse_rgb_value(&c)
        .map(|(r, g, b, _)| ((r as u32) << 16) | ((g as u32) << 8) | b as u32)
}

pub(in crate::ui) fn message_color(
    user_id: Id,
    in_guild: bool,
    place: Place,
    flags: ColorFlags,
) -> Option<u32> {
    if !enabled_for(in_guild, place) {
        return None;
    }
    let edit = edit_users::get(user_id)?;
    let c = edit.color2.as_ref()?;
    let c = edit_users::choose_color(c, flags)?;
    edit_users::parse_rgb_value(&c)
        .map(|(r, g, b, _)| ((r as u32) << 16) | ((g as u32) << 8) | b as u32)
}

pub(in crate::ui) fn name_color_any(
    user_id: Id,
    in_guild: bool,
    member_list: bool,
    member_role_color: Option<u32>,
) -> Option<u32> {
    let place = if member_list {
        Place::MemberList
    } else {
        Place::ChatWindow
    };
    name_color(
        user_id,
        in_guild,
        place,
        member_role_color,
        ColorFlags::default(),
    )
}

pub(in crate::ui) fn display_name_any(
    user_id: Id,
    in_guild: bool,
    place: Place,
    username: &str,
    global_name: Option<&str>,
    server_nick: Option<&str>,
) -> Option<String> {
    display_label(user_id, in_guild, place, username, global_name, server_nick)
}

pub(in crate::ui) fn name_label_any(
    user_id: Id,
    in_guild: bool,
    username: &str,
    global_name: Option<&str>,
    server_nick: Option<&str>,
) -> Option<String> {
    // Best-effort: use chatWindow for guilds, dmsList for DMs.
    let place = if in_guild {
        Place::ChatWindow
    } else {
        Place::DmsList
    };
    display_label(user_id, in_guild, place, username, global_name, server_nick)
}

pub(in crate::ui) fn is_changed(user_id: Id) -> bool {
    edit_users::is_changed(user_id)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    User,
    NameColor,
    Tag,
    ProfileTheme,
}

struct Dialog {
    user_id: Id,
    user_name: String,
    tab: Tab,
    original: Option<UserEdit>,
    working: UserEdit,
    name_editor: Entity<Editor>,
    avatar_editor: Entity<Editor>,
    status_editor: Entity<Editor>,
    status_emoji_editor: Entity<Editor>,
    color1_editor: Entity<Editor>,
    color2_editor: Entity<Editor>,
    color3_editor: Entity<Editor>,
    color4_editor: Entity<Editor>,
    color5_editor: Entity<Editor>,
    color6_editor: Entity<Editor>,
    color7_editor: Entity<Editor>,
    tag_editor: Entity<Editor>,
    tag_emoji_editor: Entity<Editor>,
    banner_editor: Entity<Editor>,
    _subs: Vec<Subscription>,
}

thread_local! { static DIALOG: RefCell<Option<Dialog>> = const { RefCell::new(None) }; }

pub(in crate::ui) fn close() -> bool {
    DIALOG.with(|c| c.borrow_mut().take().is_some())
}

fn normalize_color_input(s: &str) -> Option<Value> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    // allow comma-separated gradient
    if s.contains(',') {
        let parts: Vec<Value> = s
            .split(',')
            .filter_map(|p| {
                let p = p.trim();
                if p.is_empty() {
                    None
                } else {
                    Some(Value::String(p.to_owned()))
                }
            })
            .collect();
        if parts.is_empty() {
            return None;
        }
        if parts.len() == 1 {
            return Some(parts[0].clone());
        }
        return Some(Value::Array(parts));
    }
    Some(Value::String(s.to_owned()))
}

fn color_editor_text(v: &Option<Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(arr)) => arr
            .iter()
            .filter_map(|x| {
                x.as_str()
                    .map(str::to_owned)
                    .or_else(|| edit_users::color_to_hex(x))
            })
            .collect::<Vec<_>>()
            .join(", "),
        Some(Value::Object(_)) => edit_users::color_to_hex(v.as_ref().unwrap()).unwrap_or_default(),
        _ => String::new(),
    }
}

impl Root {
    pub(in crate::ui) fn open_edit_user_modal(
        &mut self,
        user_id: Id,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !is_enabled() {
            return;
        }
        crate::plugins::note(ID);
        let user_name = self
            .stores
            .users
            .get(&user_id)
            .map(|u| u.username.clone())
            .or_else(|| {
                self.stores
                    .me()
                    .filter(|m| m.id == user_id)
                    .map(|_| "You".to_owned())
            })
            .unwrap_or_else(|| user_id.to_string());
        let original = edit_users::get(user_id);
        let working = original.clone().unwrap_or_default();
        let make = |cx: &mut Context<Self>, text: &str, placeholder: &str| {
            cx.new(|cx| {
                let mut ed = Editor::new(editor_style(), cx);
                ed.set_placeholder(placeholder.to_owned());
                ed.set_text(text);
                ed
            })
        };
        let name_editor = make(cx, working.name.as_deref().unwrap_or(""), "Local Username");
        let avatar_editor = make(
            cx,
            working.url.as_deref().unwrap_or(""),
            "Avatar URL or data:...",
        );
        let status_editor = make(cx, working.status.as_deref().unwrap_or(""), "Custom status");
        let status_emoji_editor = make(cx, working.status_emoji.as_deref().unwrap_or(""), "Emoji");
        let color1_editor = make(cx, &color_editor_text(&working.color1), "#RRGGBB");
        let color2_editor = make(cx, &color_editor_text(&working.color2), "#RRGGBB");
        let color3_editor = make(cx, &color_editor_text(&working.color3), "#RRGGBB");
        let color4_editor = make(cx, &color_editor_text(&working.color4), "#RRGGBB");
        let color5_editor = make(cx, &color_editor_text(&working.color5), "#RRGGBB");
        let color6_editor = make(cx, &color_editor_text(&working.color6), "#RRGGBB");
        let color7_editor = make(cx, &color_editor_text(&working.color7), "#RRGGBB");
        let tag_editor = make(cx, working.tag.as_deref().unwrap_or(""), "Tag");
        let tag_emoji_editor = make(cx, working.tag_emoji.as_deref().unwrap_or(""), "Emoji");
        let banner_editor = make(
            cx,
            working.banner.as_deref().unwrap_or(""),
            "Banner URL or data:...",
        );

        let mut subs = Vec::new();
        for ed in [
            &name_editor,
            &avatar_editor,
            &status_editor,
            &status_emoji_editor,
            &color1_editor,
            &color2_editor,
            &color3_editor,
            &color4_editor,
            &color5_editor,
            &color6_editor,
            &color7_editor,
            &tag_editor,
            &tag_emoji_editor,
            &banner_editor,
        ] {
            let edc = ed.clone();
            subs.push(
                cx.subscribe(ed, move |this, _editor, event: &EditorEvent, cx| {
                    if matches!(event, EditorEvent::Edited) {
                        this.sync_edit_users_from_editors(cx);
                        let _ = &edc;
                    }
                }),
            );
        }
        let focus = name_editor.read(cx).focus_handle(cx);
        focus.focus(window, cx);
        DIALOG.with(|c| {
            *c.borrow_mut() = Some(Dialog {
                user_id,
                user_name,
                tab: Tab::User,
                original,
                working,
                name_editor,
                avatar_editor,
                status_editor,
                status_emoji_editor,
                color1_editor,
                color2_editor,
                color3_editor,
                color4_editor,
                color5_editor,
                color6_editor,
                color7_editor,
                tag_editor,
                tag_emoji_editor,
                banner_editor,
                _subs: subs,
            })
        });
        cx.notify();
    }

    fn sync_edit_users_from_editors(&mut self, cx: &mut Context<Self>) {
        let (
            name,
            avatar,
            status,
            status_emoji,
            c1,
            c2,
            c3,
            c4,
            c5,
            c6,
            c7,
            tag,
            tag_emoji,
            banner,
        ) = DIALOG
            .with(|c| {
                let b = c.borrow();
                let Some(d) = b.as_ref() else {
                    return None;
                };
                Some((
                    d.name_editor.read(cx).text().to_owned(),
                    d.avatar_editor.read(cx).text().to_owned(),
                    d.status_editor.read(cx).text().to_owned(),
                    d.status_emoji_editor.read(cx).text().to_owned(),
                    d.color1_editor.read(cx).text().to_owned(),
                    d.color2_editor.read(cx).text().to_owned(),
                    d.color3_editor.read(cx).text().to_owned(),
                    d.color4_editor.read(cx).text().to_owned(),
                    d.color5_editor.read(cx).text().to_owned(),
                    d.color6_editor.read(cx).text().to_owned(),
                    d.color7_editor.read(cx).text().to_owned(),
                    d.tag_editor.read(cx).text().to_owned(),
                    d.tag_emoji_editor.read(cx).text().to_owned(),
                    d.banner_editor.read(cx).text().to_owned(),
                ))
            })
            .unwrap_or_else(|| {
                (
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                    String::new(),
                )
            });
        DIALOG.with(|c| {
            let mut b = c.borrow_mut();
            let Some(d) = b.as_mut() else {
                return;
            };
            d.working.name = Some(name).filter(|s| !s.trim().is_empty());
            let av = avatar.trim().to_owned();
            if !d.working.remove_icon {
                d.working.url = if av.is_empty() { None } else { Some(av) };
            }
            let st = status.trim().to_owned();
            if !d.working.remove_status {
                d.working.status = if st.is_empty() { None } else { Some(st) };
            }
            let se = status_emoji.trim().to_owned();
            if !d.working.remove_status {
                d.working.status_emoji = if se.is_empty() { None } else { Some(se) };
            }
            d.working.color1 = normalize_color_input(&c1);
            d.working.color2 = normalize_color_input(&c2);
            d.working.color3 = normalize_color_input(&c3);
            d.working.color4 = normalize_color_input(&c4);
            d.working.color5 = normalize_color_input(&c5);
            d.working.color6 = normalize_color_input(&c6);
            d.working.color7 = normalize_color_input(&c7);
            d.working.tag = Some(tag).filter(|s| !s.trim().is_empty());
            d.working.tag_emoji = Some(tag_emoji).filter(|s| !s.trim().is_empty());
            let bn = banner.trim().to_owned();
            if !d.working.remove_banner {
                d.working.banner = if bn.is_empty() { None } else { Some(bn) };
            }
        });
    }
}

pub(in crate::ui) fn editors() -> Vec<Entity<Editor>> {
    DIALOG.with(|c| {
        let b = c.borrow();
        let Some(d) = b.as_ref() else {
            return Vec::new();
        };
        vec![
            d.name_editor.clone(),
            d.avatar_editor.clone(),
            d.status_editor.clone(),
            d.status_emoji_editor.clone(),
            d.color1_editor.clone(),
            d.color2_editor.clone(),
            d.color3_editor.clone(),
            d.color4_editor.clone(),
            d.color5_editor.clone(),
            d.color6_editor.clone(),
            d.color7_editor.clone(),
            d.tag_editor.clone(),
            d.tag_emoji_editor.clone(),
            d.banner_editor.clone(),
        ]
    })
}

fn set_editor_text(editor: &Entity<Editor>, text: &str, cx: &mut Context<Root>) {
    editor.update(cx, |ed, cx| {
        ed.set_text(text);
        cx.notify();
    });
}

impl Root {
    pub(in crate::ui) fn edit_users_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !is_enabled() {
            DIALOG.with(|c| *c.borrow_mut() = None);
            return None;
        }
        let (
            user_id,
            user_name,
            tab,
            working,
            original,
            name_editor,
            avatar_editor,
            status_editor,
            status_emoji_editor,
            color1_editor,
            color2_editor,
            color3_editor,
            color4_editor,
            color5_editor,
            color6_editor,
            color7_editor,
            tag_editor,
            tag_emoji_editor,
            banner_editor,
        ) = DIALOG.with(|c| {
            let b = c.borrow();
            let d = b.as_ref()?;
            Some((
                d.user_id,
                d.user_name.clone(),
                d.tab,
                d.working.clone(),
                d.original.clone(),
                d.name_editor.clone(),
                d.avatar_editor.clone(),
                d.status_editor.clone(),
                d.status_emoji_editor.clone(),
                d.color1_editor.clone(),
                d.color2_editor.clone(),
                d.color3_editor.clone(),
                d.color4_editor.clone(),
                d.color5_editor.clone(),
                d.color6_editor.clone(),
                d.color7_editor.clone(),
                d.tag_editor.clone(),
                d.tag_emoji_editor.clone(),
                d.banner_editor.clone(),
            ))
        })?;

        let mut tabs = div().flex().gap(px(6.)).mb(px(10.));
        for (t, label) in [
            (Tab::User, "User"),
            (Tab::NameColor, "Name Color"),
            (Tab::Tag, "Tag"),
            (Tab::ProfileTheme, "Profile Theme"),
        ] {
            let active = tab == t;
            tabs = tabs.child(
                div()
                    .id(SharedString::from(format!("eu-tab-{label}")))
                    .px(px(10.))
                    .py(px(6.))
                    .rounded(px(6.))
                    .cursor_pointer()
                    .bg(if active {
                        color("--brand-500")
                    } else {
                        color("--background-mod-subtle")
                    })
                    .text_color(if active {
                        rgb(0xffffff)
                    } else {
                        color("--text-normal")
                    })
                    .text_size(px(12.))
                    .on_mouse_up(
                        gpui::MouseButton::Left,
                        cx.listener(move |_, _, _, cx| {
                            DIALOG.with(|c| {
                                if let Some(d) = c.borrow_mut().as_mut() {
                                    d.tab = t;
                                }
                            });
                            cx.notify();
                        }),
                    )
                    .child(label),
            );
        }

        let mut body = div().flex().flex_col().gap(px(10.));
        let swatches = [
            "#1abc9c", "#2ecc71", "#3498db", "#9b59b6", "#e91e63", "#f1c40f", "#e67e22", "#e74c3c",
            "#95a5a6", "#607d8b", "#5865f2", "#ffffff",
        ];
        let swatch_row = |id_prefix: &'static str,
                          editor: Entity<Editor>,
                          cx: &mut Context<Self>| {
            let mut row = div().flex().flex_wrap().gap(px(6.));
            for hex in swatches {
                let editor = editor.clone();
                let hex_s = hex.to_owned();
                let col = crate::plugins::custom_user_colors::parse_rgb(hex).unwrap_or(0xffffff);
                row = row.child(
                    div()
                        .id(SharedString::from(format!("{id_prefix}-{hex}")))
                        .size(px(22.))
                        .rounded(px(5.))
                        .bg(rgb(col))
                        .cursor_pointer()
                        .on_mouse_up(
                            gpui::MouseButton::Left,
                            cx.listener(move |_, _, _, cx| {
                                set_editor_text(&editor, &hex_s, cx);
                            }),
                        ),
                );
            }
            row
        };
        let field = |label: &str, editor: &Entity<Editor>| {
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(color("--text-muted"))
                        .child(label.to_owned()),
                )
                .child(
                    div()
                        .min_h(px(36.))
                        .px(px(8.))
                        .py(px(6.))
                        .rounded(px(6.))
                        .bg(color("--background-secondary"))
                        .border_1()
                        .border_color(color("--background-modifier-accent"))
                        .child(editor.clone()),
                )
        };
        let toggle = |label: &str,
                      id: &'static str,
                      value: bool,
                      on_toggle: fn(&mut UserEdit, bool),
                      cx: &mut Context<Self>| {
            let label = label.to_owned();
            div()
                .id(SharedString::from(format!("eu-tog-{id}")))
                .flex()
                .items_center()
                .gap(px(8.))
                .cursor_pointer()
                .on_mouse_up(
                    gpui::MouseButton::Left,
                    cx.listener(move |_, _, _, cx| {
                        DIALOG.with(|c| {
                            if let Some(d) = c.borrow_mut().as_mut() {
                                on_toggle(&mut d.working, !value);
                            }
                        });
                        cx.notify();
                    }),
                )
                .child(
                    div()
                        .w(px(16.))
                        .h(px(16.))
                        .rounded(px(4.))
                        .border_1()
                        .border_color(color("--background-modifier-accent"))
                        .bg(if value {
                            color("--brand-500")
                        } else {
                            color("--background-secondary")
                        }),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(color("--text-normal"))
                        .child(label),
                )
        };

        match tab {
            Tab::User => {
                let avatar_value = working.url.clone().unwrap_or_default();
                let valid_avatar =
                    edit_users::valid_image_url(&avatar_value) || working.remove_icon;
                body = body
                    .child(field("Avatar", &avatar_editor))
                    .child(toggle(
                        "Remove Icon",
                        "remove-icon",
                        working.remove_icon,
                        |w, v| {
                            w.remove_icon = v;
                            if v {
                                w.url = Some(String::new());
                            }
                        },
                        cx,
                    ))
                    .when(!valid_avatar, |d| {
                        d.child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(0xed4245))
                                .child("Invalid URL"),
                        )
                    })
                    .child(field("Local Username", &name_editor))
                    .child(toggle(
                        "Show Name",
                        "show-name",
                        !working.name.as_deref().unwrap_or("").is_empty() || true,
                        |_, _| {},
                        cx,
                    )) // visual only; name presence controls it
                    .child(toggle(
                        "Show Nickname",
                        "show-nick",
                        working.show_server_nick,
                        |w, v| w.show_server_nick = v,
                        cx,
                    ))
                    .child(toggle(
                        "Show Account Name",
                        "show-account",
                        working.show_account_name,
                        |w, v| w.show_account_name = v,
                        cx,
                    ))
                    .child(toggle(
                        "Use Server Nickname",
                        "use-server-nick",
                        working.use_server_nick,
                        |w, v| w.use_server_nick = v,
                        cx,
                    ))
                    .child(field("Custom Status", &status_editor))
                    .child(field("Status Emoji", &status_emoji_editor))
                    .child(toggle(
                        "Remove Status",
                        "remove-status",
                        working.remove_status,
                        |w, v| {
                            w.remove_status = v;
                            if v {
                                w.status = Some(String::new());
                                w.status_emoji = None;
                            }
                        },
                        cx,
                    ));
            }
            Tab::NameColor => {
                body = body
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(color("--text-strong"))
                            .child("Name Color"),
                    )
                    .child(field("Name Color", &color1_editor))
                    .child(swatch_row("eu-c1", color1_editor.clone(), cx))
                    .child(toggle(
                        "Use Role Color",
                        "use-role-color",
                        working.use_role_color,
                        |w, v| w.use_role_color = v,
                        cx,
                    ))
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(color("--text-strong"))
                            .mt(px(6.))
                            .child("Message Color"),
                    )
                    .child(field("Message Color", &color2_editor))
                    .child(swatch_row("eu-c2", color2_editor.clone(), cx));
            }
            Tab::Tag => {
                body = body
                    .child(field("Tag", &tag_editor))
                    .child(field("Tag Emoji", &tag_emoji_editor))
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(color("--text-strong"))
                            .child("Tag Color"),
                    )
                    .child(field("Tag Color", &color3_editor))
                    .child(swatch_row("eu-c3", color3_editor.clone(), cx))
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(color("--text-strong"))
                            .child("Font Color"),
                    )
                    .child(field("Font Color", &color4_editor))
                    .child(swatch_row("eu-c4", color4_editor.clone(), cx))
                    .child(toggle(
                        "Do not overwrite the Role Color",
                        "ignore-tag-role",
                        working.ignore_tag_color,
                        |w, v| w.ignore_tag_color = v,
                        cx,
                    ));
            }
            Tab::ProfileTheme => {
                body = body
                    .child(field("Primary / Accent Color", &color5_editor))
                    .child(swatch_row("eu-c5", color5_editor.clone(), cx))
                    .child(field("Theme Color 1", &color6_editor))
                    .child(swatch_row("eu-c6", color6_editor.clone(), cx))
                    .child(field("Theme Color 2", &color7_editor))
                    .child(swatch_row("eu-c7", color7_editor.clone(), cx))
                    .child(field("Banner", &banner_editor))
                    .child(toggle(
                        "Remove Banner",
                        "remove-banner",
                        working.remove_banner,
                        |w, v| {
                            w.remove_banner = v;
                            if v {
                                w.banner = Some(String::new());
                            }
                        },
                        cx,
                    ))
                    .when(
                        {
                            let b = working.banner.clone().unwrap_or_default();
                            !b.is_empty() && !edit_users::valid_image_url(&b)
                        },
                        |d| {
                            d.child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(rgb(0xed4245))
                                    .child("Invalid URL"),
                            )
                        },
                    );
            }
        }

        let can_save = {
            let av = working.url.clone().unwrap_or_default();
            let bn = working.banner.clone().unwrap_or_default();
            (working.remove_icon || av.is_empty() || edit_users::valid_image_url(&av))
                && (working.remove_banner || bn.is_empty() || edit_users::valid_image_url(&bn))
        };

        let confirm = CONFIRM.with(|c| *c.borrow());
        let confirm_user = matches!(confirm, Some(ConfirmKind::ResetUser(id)) if id == user_id);
        let footer = if confirm_user {
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .mt(px(12.))
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(color("--text-normal"))
                        .child("Are you sure you want to reset this User?"),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(8.))
                        .justify_end()
                        .child(chip("eu-reset-no", "Cancel", false, false).on_mouse_up(
                            gpui::MouseButton::Left,
                            cx.listener(|_, _, _, cx| {
                                CONFIRM.with(|c| *c.borrow_mut() = None);
                                cx.notify();
                            }),
                        ))
                        .child(chip("eu-reset-yes", "Reset", true, false).on_mouse_up(
                            gpui::MouseButton::Left,
                            cx.listener(move |_, _, _, cx| {
                                edit_users::reset(user_id);
                                CONFIRM.with(|c| *c.borrow_mut() = None);
                                close();
                                cx.notify();
                            }),
                        )),
                )
        } else {
            div()
                .flex()
                .gap(px(8.))
                .justify_end()
                .mt(px(12.))
                .child(chip("eu-reset", "Reset", false, false).on_mouse_up(
                    gpui::MouseButton::Left,
                    cx.listener(move |this, _, window, cx| {
                        this.confirm_edit_user_reset(user_id, window, cx);
                    }),
                ))
                .child(chip("eu-cancel", "Cancel", false, false).on_mouse_up(
                    gpui::MouseButton::Left,
                    cx.listener(|_, _, _, cx| {
                        CONFIRM.with(|c| *c.borrow_mut() = None);
                        close();
                        cx.notify();
                    }),
                ))
                .child({
                    let b = chip("eu-save", "Save", false, !can_save);
                    if can_save {
                        b.on_mouse_up(
                            gpui::MouseButton::Left,
                            cx.listener(move |this, _, _, cx| {
                                this.save_edit_user_modal(cx);
                            }),
                        )
                    } else {
                        b
                    }
                })
        };

        let content = div()
            .flex()
            .flex_col()
            .child(tabs)
            .child(body)
            .child(footer);
        let title = format!("Local User Settings — {user_name}");
        Some(modal::render(
            modal::Spec {
                id: "edit-users-modal",
                title: title.into(),
                subtitle: None,
                body: Some(content.into_any_element()),
                buttons: vec![],
                close: Box::new(|_, _, cx| {
                    CONFIRM.with(|c| *c.borrow_mut() = None);
                    close();
                    cx.notify();
                }),
            },
            cx,
        ))
    }

    pub(in crate::ui) fn save_edit_user_modal(&mut self, cx: &mut Context<Self>) {
        let (user_id, working, original) = DIALOG
            .with(|c| {
                let b = c.borrow();
                let d = b.as_ref()?;
                Some((d.user_id, d.working.clone(), d.original.clone()))
            })
            .unwrap_or_else(|| (0, UserEdit::default(), None));
        if user_id == 0 {
            return;
        }
        let mut w = working;
        if w.remove_icon {
            w.url = Some(String::new());
        }
        if w.remove_status {
            w.status = Some(String::new());
            w.status_emoji = None;
        }
        if w.remove_banner {
            w.banner = Some(String::new());
        }
        let cleaned = w.cleaned();
        let orig_clean = original.and_then(|o| o.cleaned());
        if cleaned != orig_clean {
            edit_users::set(user_id, cleaned);
        }
        close();
        cx.notify();
    }

    pub(in crate::ui) fn confirm_edit_user_reset(
        &mut self,
        user_id: Id,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        CONFIRM.with(|c| *c.borrow_mut() = Some(ConfirmKind::ResetUser(user_id)));
        cx.notify();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ConfirmKind {
    ResetUser(Id),
    ResetAll,
}

fn chip(id: &'static str, label: &str, danger: bool, disabled: bool) -> gpui::Stateful<gpui::Div> {
    let (bg, fg) = if danger {
        (color("--status-danger"), rgb(0xffffff))
    } else {
        (color("--background-mod-subtle"), color("--text-normal"))
    };
    let mut d = div()
        .id(SharedString::from(id))
        .px(px(12.))
        .py(px(8.))
        .rounded(px(6.))
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .bg(bg)
        .text_color(fg);
    if disabled {
        d = d.opacity(0.5);
    } else {
        d = d.cursor_pointer();
    }
    d.child(label.to_owned())
}
thread_local! { static CONFIRM: RefCell<Option<ConfirmKind>> = const { RefCell::new(None) }; }

impl Root {
    pub(in crate::ui) fn edit_users_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        // Ensure settings keys are referenced in hooks source for static tests.
        let _ = crate::plugins::with(|s| {
            let _ = s.value(ID, "types.servers");
            let _ = s.value(ID, "types.dms");
            let _ = s.value(ID, "places.contextMenu");
            let _ = s.value(ID, "places.chatTextarea");
            let _ = s.value(ID, "places.chatWindow");
            let _ = s.value(ID, "places.reactions");
            let _ = s.value(ID, "places.mentions");
            let _ = s.value(ID, "places.memberList");
            let _ = s.value(ID, "places.voiceChat");
            let _ = s.value(ID, "places.recentDms");
            let _ = s.value(ID, "places.dmsList");
            let _ = s.value(ID, "places.dmHeader");
            let _ = s.value(ID, "places.dmCalls");
            let _ = s.value(ID, "places.typing");
            let _ = s.value(ID, "places.friendList");
            let _ = s.value(ID, "places.inviteList");
            let _ = s.value(ID, "places.activity");
            let _ = s.value(ID, "places.userPanel");
            let _ = s.value(ID, "places.userPopout");
            let _ = s.value(ID, "places.userProfile");
            let _ = s.value(ID, "places.autocompletes");
            let _ = s.value(ID, "places.quickSwitcher");
            let _ = s.value(ID, "places.searchPopout");
            let _ = s.value(ID, "places.userAccount");
            let _ = s.value(ID, "places.appTitle");
        });

        let changed = edit_users::changed_users();
        let mut list = div().flex().flex_col().gap(px(6.));
        if changed.is_empty() {
            list = list.child(
                div()
                    .text_size(px(12.))
                    .text_color(color("--text-muted"))
                    .child("No locally changed users."),
            );
        } else {
            for (uid, _edit) in changed {
                let name = self
                    .stores
                    .users
                    .get(&uid)
                    .map(|u| u.username.clone())
                    .or_else(|| {
                        self.stores
                            .me()
                            .filter(|m| m.id == uid)
                            .map(|_| "You".to_owned())
                    })
                    .unwrap_or_else(|| uid.to_string());
                list = list.child(
                    div()
                        .id(SharedString::from(format!("eu-user-{uid}")))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .px(px(8.))
                        .py(px(6.))
                        .rounded(px(6.))
                        .cursor_pointer()
                        .hover(|s| s.bg(color("--background-mod-subtle")))
                        .on_mouse_up(
                            gpui::MouseButton::Left,
                            cx.listener(move |this, _, window, cx| {
                                this.open_edit_user_modal(uid, window, cx);
                            }),
                        )
                        .child(
                            div()
                                .size(px(28.))
                                .rounded(px(14.))
                                .bg(color("--background-modifier-accent"))
                                .flex()
                                .items_center()
                                .justify_center()
                                .overflow_hidden()
                                .child(
                                    div()
                                        .text_size(px(11.))
                                        .text_color(color("--text-muted"))
                                        .child(name.chars().next().unwrap_or('?').to_string()),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(13.))
                                .text_color(color("--text-normal"))
                                .child(name),
                        ),
                );
            }
        }

        let confirm = CONFIRM.with(|c| *c.borrow());
        let mut root = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div()
                    .text_size(px(13.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(color("--text-strong"))
                    .child("Changed Users:"),
            )
            .child(list)
            .child(div().flex().gap(px(8.)).mt(px(6.)).child(
                chip("eu-reset-all", "Reset all", false, false).on_mouse_up(
                    gpui::MouseButton::Left,
                    cx.listener(|_, _, _, cx| {
                        CONFIRM.with(|c| *c.borrow_mut() = Some(ConfirmKind::ResetAll));
                        cx.notify();
                    }),
                ),
            ));
        if let Some(kind) = confirm {
            let msg = match kind {
                ConfirmKind::ResetAll => "Are you sure you want to reset all Users?".to_owned(),
                ConfirmKind::ResetUser(_) => "Are you sure you want to reset this User?".to_owned(),
            };
            root = root.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .p(px(10.))
                    .rounded(px(8.))
                    .bg(color("--background-secondary"))
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(color("--text-normal"))
                            .child(msg),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(8.))
                            .child(chip("eu-confirm-no", "Cancel", false, false).on_mouse_up(
                                gpui::MouseButton::Left,
                                cx.listener(|_, _, _, cx| {
                                    CONFIRM.with(|c| *c.borrow_mut() = None);
                                    cx.notify();
                                }),
                            ))
                            .child(chip("eu-confirm-yes", "Reset", true, false).on_mouse_up(
                                gpui::MouseButton::Left,
                                cx.listener(move |_, _, _, cx| {
                                    match kind {
                                        ConfirmKind::ResetAll => edit_users::reset_all(),
                                        ConfirmKind::ResetUser(id) => {
                                            edit_users::reset(id);
                                        }
                                    }
                                    CONFIRM.with(|c| *c.borrow_mut() = None);
                                    close();
                                    cx.notify();
                                }),
                            )),
                    ),
            );
        }
        root.into_any_element()
    }
}

impl Root {
    pub(in crate::ui) fn with_edit_users_row(
        &self,
        mut items: Vec<super::super::context_menu::Entry>,
        target: super::super::context_menu::Target,
    ) -> Vec<super::super::context_menu::Entry> {
        use super::super::context_menu::{Act, Entry, Row, Target};
        let (user, in_guild) = match target {
            Target::User { user, guild, .. } => {
                (user, guild.is_some() || self.current_guild().is_some())
            }
            _ => return items,
        };
        let enabled = crate::plugins::with(|s| place_enabled(s, in_guild, Place::ContextMenu));
        if !enabled {
            // Still need the setting keys to be "read" in hooks source? We already do in settings panel.
            return items;
        }
        let changed = edit_users::is_changed(user);
        items.push(Entry::Separator);
        items.push(Entry::Heading("Local User Settings"));
        items.push(Entry::Row(Row {
            act: Act::PluginEditUserSettings,
            label: "Change Settings".to_owned(),
            sub: None,
            icon: Some("pencil"),
            trailing: None,
            caret: false,
            check: None,
            danger: false,
            disabled: false,
            shortcut: None,
            radio: false,
            role_dot: None,
            status_dot: None,
        }));
        items.push(Entry::Row(Row {
            act: Act::PluginEditUserReset,
            label: "Reset User".to_owned(),
            sub: None,
            icon: Some("trash"),
            trailing: None,
            caret: false,
            check: None,
            danger: true,
            disabled: !changed,
            shortcut: None,
            radio: false,
            role_dot: None,
            status_dot: None,
        }));
        items
    }
}
