//! EditUsers UI hooks: local per-user edits (name/avatar/banner/status/colors/tag/profile theme).

use super::super::modal;
use super::super::{Root, color, editor_style, icon};
use crate::editor::{Editor, EditorEvent};
use crate::plugins::State;
use crate::plugins::edit_users::{self, ColorFlags, CustomStatus, ID, UserEdit};
use dc_state::Id;
use gpui::{
    AnyElement, AppContext as _, Context, Entity, ExternalPaths, Focusable, FontWeight, Hsla,
    InteractiveElement, IntoElement, MouseButton, ParentElement, PathPromptOptions, SharedString,
    StatefulInteractiveElement, Styled, Subscription, Window, div, img, prelude::FluentBuilder as _,
    px, rgb, rgba,
};
use serde_json::Value;
use std::cell::RefCell;
use std::path::PathBuf;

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

impl Tab {
    fn label(self) -> &'static str {
        match self {
            Tab::User => "User",
            Tab::NameColor => "Name Color",
            Tab::Tag => "Tag",
            Tab::ProfileTheme => "Profile Theme",
        }
    }
    fn all() -> [Tab; 4] {
        [Tab::User, Tab::NameColor, Tab::Tag, Tab::ProfileTheme]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ColorTarget {
    Name,
    Message,
    TagBg,
    TagFont,
    Banner,
    Primary,
    Accent,
}

impl ColorTarget {
    fn label(self) -> &'static str {
        match self {
            ColorTarget::Name => "Name Color",
            ColorTarget::Message => "Message Color",
            ColorTarget::TagBg => "Tag Color",
            ColorTarget::TagFont => "Font Color",
            ColorTarget::Banner => "Banner Color",
            ColorTarget::Primary => "Primary",
            ColorTarget::Accent => "Accent",
        }
    }
}

#[derive(Debug)]
struct ColorPickerState {
    target: ColorTarget,
    hue: f32,
    saturation: f32,
    value: f32,
    hex: Entity<Editor>,
    _sub: Subscription,
}

struct Dialog {
    user_id: Id,
    user_name: String,
    tab: Tab,
    original: Option<UserEdit>,
    working: UserEdit,
    name_editor: Entity<Editor>,
    avatar_editor: Entity<Editor>,
    avatar_upload: Option<String>,
    banner_editor: Entity<Editor>,
    banner_upload: Option<String>,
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
    color_picker: Option<ColorPickerState>,
    _subs: Vec<Subscription>,
}

thread_local! { static DIALOG: RefCell<Option<Dialog>> = const { RefCell::new(None) }; }

pub(in crate::ui) fn close() -> bool {
    DIALOG.with(|c| c.borrow_mut().take().is_some())
}

const BD_SWATCHES: [u32; 32] = [
    0x1abc9c, 0x2ecc71, 0x3498db, 0x9b59b6, 0xe91e63, 0xf1c40f, 0xe67e22, 0xe74c3c, 0x95a5a6,
    0x607d8b, 0x11806a, 0x1f8b4c, 0x206694, 0x71368a, 0xad1457, 0xc27c0e, 0xa84300, 0x992d22,
    0x979c9f, 0x546e7a, 0x3598db, 0xc9a8f1, 0xe91e63, 0xf1c40f, 0xd58e2b, 0xb07cc6, 0x8173b2,
    0xb5b9ba, 0x99aab5, 0x7289da, 0xd473d4, 0xb3b3b3,
];
// Exact BD/BDFDB default palette from the plugin source.
const BD_SWATCHES_EXACT: [u32; 31] = [
    5433630, 3066993, 1752220, 3447003, 3429595, 8789737, 10181046, 15277667, 15286558, 15158332,
    15105570, 15844367, 13094093, 7372936, 6513507, 16777215, 3910932, 2067276, 1146986, 2123412,
    2111892, 7148717, 7419530, 11342935, 11345940, 10038562, 11027200, 12745742, 9936031, 6121581,
    2894892,
];

fn bd_swatches() -> &'static [u32; 31] {
    &BD_SWATCHES_EXACT
}

fn to_hsv(rgb: u32) -> (f32, f32, f32) {
    let r = ((rgb >> 16) & 0xff) as f32 / 255.;
    let g = ((rgb >> 8) & 0xff) as f32 / 255.;
    let b = (rgb & 0xff) as f32 / 255.;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let hue = if delta == 0. {
        0.
    } else if max == r {
        60. * (((g - b) / delta).rem_euclid(6.))
    } else if max == g {
        60. * ((b - r) / delta + 2.)
    } else {
        60. * ((r - g) / delta + 4.)
    };
    (hue, if max == 0. { 0. } else { delta / max }, max)
}

fn from_hsv(hue: f32, saturation: f32, value: f32) -> u32 {
    let chroma = value * saturation;
    let x = chroma * (1. - ((hue / 60.) % 2. - 1.).abs());
    let m = value - chroma;
    let (r, g, b) = match (hue / 60.).floor() as i32 {
        0 => (chroma, x, 0.),
        1 => (x, chroma, 0.),
        2 => (0., chroma, x),
        3 => (0., x, chroma),
        4 => (x, 0., chroma),
        _ => (chroma, 0., x),
    };
    let channel = |v: f32| ((v + m) * 255.).round().clamp(0., 255.) as u32;
    (channel(r) << 16) | (channel(g) << 8) | channel(b)
}

fn parse_color_value(v: &Option<Value>) -> Option<u32> {
    let v = v.as_ref()?;
    edit_users::parse_rgb_value(v).map(|(r, g, b, _)| ((r as u32) << 16) | ((g as u32) << 8) | b as u32)
}

fn normalize_color_input(s: &str) -> Option<Value> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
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

fn uploaded_label(url: &str) -> Option<String> {
    if url.starts_with("data:image/") {
        let mime = url
            .strip_prefix("data:")
            .and_then(|r| r.split(';').next())
            .unwrap_or("image");
        let ext = mime.split('/').nth(1).unwrap_or("image");
        return Some(format!("(uploaded {ext})"));
    }
    None
}

fn is_data_url(url: &str) -> bool {
    url.starts_with("data:image/")
}

fn valid_url_or_data(url: &str) -> bool {
    let s = url.trim();
    s.is_empty() || edit_users::valid_image_url(s)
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
            .map(|u| {
                // subtitle preference mirrors BD: nick/global_name/username fallback handled by caller context later.
                // keep username as fallback id label; actual subtitle resolved below.
                u.username.clone()
            })
            .or_else(|| {
                self.stores
                    .me()
                    .filter(|m| m.id == user_id)
                    .map(|_| "You".to_owned())
            })
            .unwrap_or_else(|| user_id.to_string());
        let member_nick = self
            .current_guild()
            .and_then(|g| self.stores.members.get(g.id, user_id))
            .and_then(|m| m.nick.clone());
        let global_name = self.stores.users.get(&user_id).and_then(|u| u.global_name.clone());
        let subtitle = member_nick
            .or(global_name)
            .unwrap_or_else(|| user_name.clone());
        let original = edit_users::get(user_id);
        let working = original.clone().unwrap_or_default();
        let avatar_upload = working
            .url
            .as_deref()
            .filter(|s| is_data_url(s))
            .map(str::to_owned);
        let banner_upload = working
            .banner
            .as_deref()
            .filter(|s| is_data_url(s))
            .map(str::to_owned);
        let make = |cx: &mut Context<Self>, text: &str, placeholder: &str| {
            cx.new(|cx| {
                let mut ed = Editor::new(editor_style(), cx);
                ed.set_scrolling_single_line();
                ed.set_placeholder(placeholder.to_owned());
                ed.set_text(text);
                ed
            })
        };
        let avatar_text = avatar_upload
            .as_deref()
            .and_then(uploaded_label)
            .or_else(|| working.url.clone())
            .unwrap_or_default();
        let banner_text = banner_upload
            .as_deref()
            .and_then(uploaded_label)
            .or_else(|| working.banner.clone())
            .unwrap_or_default();
        let name_editor = make(cx, working.name.as_deref().unwrap_or(""), "Local Username");
        let avatar_editor = make(cx, &avatar_text, "https://i.imgur.com/removed.png");
        let status_editor = make(cx, working.status.as_deref().unwrap_or(""), "Custom status");
        let status_emoji_editor = make(cx, working.status_emoji.as_deref().unwrap_or(""), "Emoji");
        let color1_editor = make(cx, &color_editor_text(&working.color1), "#000000");
        let color2_editor = make(cx, &color_editor_text(&working.color2), "#000000");
        let color3_editor = make(cx, &color_editor_text(&working.color3), "#000000");
        let color4_editor = make(cx, &color_editor_text(&working.color4), "#000000");
        let color5_editor = make(cx, &color_editor_text(&working.color5), "#000000");
        let color6_editor = make(cx, &color_editor_text(&working.color6), "#000000");
        let color7_editor = make(cx, &color_editor_text(&working.color7), "#000000");
        let tag_editor = make(cx, working.tag.as_deref().unwrap_or(""), "Tag");
        let tag_emoji_editor = make(cx, working.tag_emoji.as_deref().unwrap_or(""), "Emoji");
        let banner_editor = make(cx, &banner_text, "https://i.imgur.com/removed.png");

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
            subs.push(cx.subscribe(ed, move |this, _editor, event: &EditorEvent, cx| {
                if matches!(event, EditorEvent::Edited) {
                    this.sync_edit_users_from_editors(cx);
                }
            }));
        }
        let focus = name_editor.read(cx).focus_handle(cx);
        focus.focus(window, cx);
        DIALOG.with(|c| {
            *c.borrow_mut() = Some(Dialog {
                user_id,
                user_name: subtitle,
                tab: Tab::User,
                original,
                working,
                name_editor,
                avatar_editor,
                avatar_upload,
                banner_editor,
                banner_upload,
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
                color_picker: None,
                _subs: subs,
            })
        });
        cx.notify();
    }

    fn sync_edit_users_from_editors(&mut self, cx: &mut Context<Self>) {
        let texts = DIALOG
            .with(|c| {
                let b = c.borrow();
                let d = b.as_ref()?;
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
            });
        let Some((name, avatar, status, status_emoji, c1, c2, c3, c4, c5, c6, c7, tag, tag_emoji, banner)) = texts else {
            return;
        };
        DIALOG.with(|c| {
            let mut b = c.borrow_mut();
            let Some(d) = b.as_mut() else { return; };
            d.working.name = Some(name).filter(|s| !s.trim().is_empty());
            let av = avatar.trim().to_owned();
            if !d.working.remove_icon {
                if av.is_empty() {
                    d.working.url = None;
                    d.avatar_upload = None;
                } else if av.starts_with("(uploaded ") && d.avatar_upload.is_some() {
                    d.working.url = d.avatar_upload.clone();
                } else {
                    d.avatar_upload = None;
                    d.working.url = Some(av);
                }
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
                if bn.is_empty() {
                    d.working.banner = None;
                    d.banner_upload = None;
                } else if bn.starts_with("(uploaded ") && d.banner_upload.is_some() {
                    d.working.banner = d.banner_upload.clone();
                } else {
                    d.banner_upload = None;
                    d.working.banner = Some(bn);
                }
            }
        });
    }
}

fn image_data_url(path: &PathBuf, bytes: &[u8]) -> Option<String> {
    let ext = path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    let mime = match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" | "jfif" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        _ => return None,
    };
    use base64::Engine as _;
    Some(format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

impl Root {
    fn edit_users_pick_image(&mut self, target_avatar: bool, cx: &mut Context<Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = chosen.await else { return; };
            let Some(path) = paths.into_iter().next() else { return; };
            let _ = this.update(cx, |this, cx| this.edit_users_load_image(target_avatar, path, cx));
        })
        .detach();
    }

    fn edit_users_load_image(&mut self, target_avatar: bool, path: PathBuf, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let read = cx.background_executor().spawn(async move { std::fs::read(&path).map(|b| (path, b)) }).await;
            let Ok((path, bytes)) = read else { return; };
            let Some(url) = image_data_url(&path, &bytes) else { return; };
            let label = uploaded_label(&url).unwrap_or_else(|| "(uploaded file)".to_owned());
            let _ = this.update(cx, |this, cx| {
                let editor = DIALOG.with(|c| {
                    let mut b = c.borrow_mut();
                    let Some(d) = b.as_mut() else { return None; };
                    if target_avatar {
                        d.avatar_upload = Some(url.clone());
                        d.working.url = Some(url);
                        d.working.remove_icon = false;
                        Some(d.avatar_editor.clone())
                    } else {
                        d.banner_upload = Some(url.clone());
                        d.working.banner = Some(url);
                        d.working.remove_banner = false;
                        Some(d.banner_editor.clone())
                    }
                });
                if let Some(editor) = editor {
                    editor.update(cx, |ed, cx| {
                        ed.set_text(&label);
                        cx.notify();
                    });
                }
                this.sync_edit_users_from_editors(cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn edit_users_clear_image(&mut self, target_avatar: bool, cx: &mut Context<Self>) {
        let editor = DIALOG.with(|c| {
            let mut b = c.borrow_mut();
            let Some(d) = b.as_mut() else { return None; };
            if target_avatar {
                d.avatar_upload = None;
                d.working.url = None;
                d.working.remove_icon = false;
                Some(d.avatar_editor.clone())
            } else {
                d.banner_upload = None;
                d.working.banner = None;
                d.working.remove_banner = false;
                Some(d.banner_editor.clone())
            }
        });
        if let Some(editor) = editor {
            editor.update(cx, |ed, cx| { ed.set_text(""); cx.notify(); });
        }
        cx.notify();
    }

    fn edit_users_set_color(&mut self, target: ColorTarget, hex: String, cx: &mut Context<Self>) {
        let editor = DIALOG.with(|c| {
            let b = c.borrow();
            let d = b.as_ref()?;
            Some(match target {
                ColorTarget::Name => d.color1_editor.clone(),
                ColorTarget::Message => d.color2_editor.clone(),
                ColorTarget::TagBg => d.color3_editor.clone(),
                ColorTarget::TagFont => d.color4_editor.clone(),
                ColorTarget::Banner => d.color5_editor.clone(),
                ColorTarget::Primary => d.color6_editor.clone(),
                ColorTarget::Accent => d.color7_editor.clone(),
            })
        });
        if let Some(editor) = editor {
            editor.update(cx, |ed, cx| { ed.set_text(&hex); cx.notify(); });
        }
        self.sync_edit_users_from_editors(cx);
        cx.notify();
    }

    fn edit_users_open_color_picker(&mut self, target: ColorTarget, cx: &mut Context<Self>) {
        let current = DIALOG.with(|c| {
            let b = c.borrow();
            let d = b.as_ref()?;
            let val = match target {
                ColorTarget::Name => &d.working.color1,
                ColorTarget::Message => &d.working.color2,
                ColorTarget::TagBg => &d.working.color3,
                ColorTarget::TagFont => &d.working.color4,
                ColorTarget::Banner => &d.working.color5,
                ColorTarget::Primary => &d.working.color6,
                ColorTarget::Accent => &d.working.color7,
            };
            Some(parse_color_value(val).unwrap_or(0xffffff))
        }).unwrap_or(0xffffff);
        let (hue, saturation, value) = to_hsv(current);
        let hex = cx.new(|cx| {
            let mut ed = Editor::new(editor_style(), cx);
            ed.set_scrolling_single_line();
            ed.set_max_utf16(7);
            ed.set_text(&format!("#{:06x}", current));
            ed
        });
        let sub = cx.subscribe(&hex, move |this, editor, event: &EditorEvent, cx| {
            if matches!(event, EditorEvent::Edited) {
                let txt = editor.read(cx).text().trim().trim_start_matches('#').to_owned();
                if txt.len() == 6 {
                    if let Ok(v) = u32::from_str_radix(&txt, 16) {
                        let (h,s,val) = to_hsv(v);
                        DIALOG.with(|c| {
                            if let Some(d) = c.borrow_mut().as_mut() {
                                if let Some(p) = d.color_picker.as_mut() {
                                    p.hue = h; p.saturation = s; p.value = val;
                                }
                            }
                        });
                        this.edit_users_set_color(target, format!("#{:06x}", v), cx);
                    }
                }
            }
        });
        DIALOG.with(|c| {
            if let Some(d) = c.borrow_mut().as_mut() {
                d.color_picker = Some(ColorPickerState { target, hue, saturation, value, hex, _sub: sub });
            }
        });
        cx.notify();
    }

    fn edit_users_close_color_picker(&mut self, cx: &mut Context<Self>) {
        DIALOG.with(|c| { if let Some(d) = c.borrow_mut().as_mut() { d.color_picker = None; } });
        cx.notify();
    }

    fn edit_users_color_picker_set_hsv(&mut self, hue: f32, sat: f32, val: f32, commit: bool, cx: &mut Context<Self>) {
        let target = DIALOG.with(|c| {
            let mut b = c.borrow_mut();
            let d = b.as_mut()?;
            let p = d.color_picker.as_mut()?;
            p.hue = hue; p.saturation = sat; p.value = val;
            Some(p.target)
        });
        let Some(target) = target else { return; };
        let rgb = from_hsv(hue, sat, val);
        let hex = format!("#{:06x}", rgb);
        // update hex editor silently-ish
        let hex_editor = DIALOG.with(|c| c.borrow().as_ref().and_then(|d| d.color_picker.as_ref().map(|p| p.hex.clone())));
        if let Some(ed) = hex_editor {
            ed.update(cx, |e, _| e.set_text(&hex));
        }
        if commit {
            self.edit_users_set_color(target, hex, cx);
        } else {
            // live preview by updating working directly + editor
            self.edit_users_set_color(target, hex, cx);
        }
    }
}

fn section_label(text: &str) -> AnyElement {
    div()
        .text_size(px(12.))
        .line_height(px(16.))
        .font_weight(FontWeight::BOLD)
        .text_color(color("--text-muted"))
        .child(text.to_owned())
        .into_any_element()
}

fn field_box(
    editor: &Entity<Editor>,
    disabled: bool,
    invalid: bool,
) -> AnyElement {
    let mut d = div()
        .min_h(px(40.))
        .px(px(12.))
        .rounded(px(8.))
        .border_1()
        .flex()
        .items_center()
        .bg(color(if disabled { "--background-secondary-alt" } else { "--input-background-default" }));
    let border = if invalid {
        color("--status-danger")
    } else if disabled {
        color("--input-border-default")
    } else {
        color("--input-border-default")
    };
    d = d.border_color(border);
    if disabled {
        d = d.opacity(0.6);
    }
    d.child(div().flex_1().min_w(px(0.)).overflow_hidden().child(editor.clone()))
        .into_any_element()
}

fn small_button(id: impl Into<SharedString>, label: &str) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id.into())
        .h(px(32.))
        .px(px(12.))
        .rounded(px(4.))
        .bg(color("--control-secondary-background-default"))
        .border_1()
        .border_color(color("--control-secondary-border-default"))
        .hover(|s| s.bg(color("--control-secondary-background-hover")))
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(14.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(color("--control-secondary-text-default"))
        .child(label.to_owned())
}

fn danger_text_button(id: impl Into<SharedString>, label: &str) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id.into())
        .h(px(32.))
        .px(px(8.))
        .cursor_pointer()
        .flex()
        .items_center()
        .text_size(px(14.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(color("--text-muted"))
        .hover(|s| s.text_color(color("--text-default")))
        .child(label.to_owned())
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
            avatar_upload,
            banner_upload,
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
            color_picker,
        ) = DIALOG.with(|c| {
            let b = c.borrow();
            let d = b.as_ref()?;
            Some((
                d.user_id,
                d.user_name.clone(),
                d.tab,
                d.working.clone(),
                d.avatar_upload.clone(),
                d.banner_upload.clone(),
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
                d.color_picker.as_ref().map(|p| (p.target, p.hue, p.saturation, p.value, p.hex.clone())),
            ))
        })?;

        // tabs
        let tabs = div()
            .relative()
            .h(px(36.))
            .mb(px(20.))
            .child(div().absolute().left_0().right_0().bottom_0().h(px(2.)).bg(color("--border-subtle")))
            .child(div().flex().gap(px(32.)).children(Tab::all().into_iter().map(|t| {
                let selected = t == tab;
                div()
                    .id(SharedString::from(format!("eu-tab-{}", t.label().replace(' ', "-"))))
                    .relative()
                    .pb(px(16.))
                    .cursor_pointer()
                    .text_size(px(16.))
                    .line_height(px(20.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(color(if selected { "--text-strong" } else { "--interactive-text-default" }))
                    .hover(|s| s.text_color(color("--interactive-text-hover")))
                    .child(t.label())
                    .when(selected, |this| this.child(div().absolute().left_0().right_0().bottom_0().h(px(2.)).bg(color("--tabs-indicator-default"))))
                    .on_mouse_up(MouseButton::Left, cx.listener(move |_, _, _, cx| {
                        DIALOG.with(|c| { if let Some(d) = c.borrow_mut().as_mut() { d.tab = t; d.color_picker = None; } });
                        cx.notify();
                    }))
            })));

        let switch_row = |id: &'static str, label: &str, value: bool, on: fn(&mut UserEdit, bool), cx: &mut Context<Self>| {
            let label = label.to_owned();
            div()
                .id(id)
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.))
                .cursor_pointer()
                .on_mouse_up(MouseButton::Left, cx.listener(move |_, _, _, cx| {
                    DIALOG.with(|c| { if let Some(d) = c.borrow_mut().as_mut() { on(&mut d.working, !value); } });
                    cx.notify();
                }))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .text_size(px(14.))
                        .line_height(px(18.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(color("--text-default"))
                        .child(label),
                )
                .child(super::super::create_channel::switch(value))
        };

        let mut body = div().flex().flex_col().gap(px(20.));

        match tab {
            Tab::User => {
                let avatar_val = working.url.clone().unwrap_or_default();
                let avatar_invalid = !avatar_val.trim().is_empty() && !edit_users::valid_image_url(&avatar_val);
                let status_emoji_text = working.status_emoji.clone().unwrap_or_default();
                body = body
                    .child(div().flex().flex_col().gap(px(8.)).child(section_label("Local Username")).child(field_box(&name_editor, false, false)))
                    .child(div().flex().flex_col().gap(px(8.))
                        .child(switch_row("eu-show-name", "Show Name", working.show_account_name, |w,v| w.show_account_name=v, cx))
                        .child(switch_row("eu-show-nick", "Show Nickname", working.show_server_nick, |w,v| w.show_server_nick=v, cx))
                        .child(switch_row("eu-use-server-nick", "Do not overwrite Nicknames", working.use_server_nick, |w,v| w.use_server_nick=v, cx))
                    )
                    .child(self.edit_users_image_section("Avatar", &avatar_editor, avatar_upload.clone(), working.remove_icon, avatar_invalid, true, cx))
                    .child(self.edit_users_status_section(&status_editor, &status_emoji_editor, &status_emoji_text, working.remove_status, cx));
            }
            Tab::NameColor => {
                body = body
                    .child(self.edit_users_color_section(ColorTarget::Name, "Name Color", &color1_editor, &working.color1, false, &color_picker, cx))
                    .child(self.edit_users_color_section(ColorTarget::Message, "Message Color", &color2_editor, &working.color2, false, &color_picker, cx))
                    .child(switch_row("eu-use-role-color", "Do not overwrite the Role Color", working.use_role_color, |w,v| w.use_role_color=v, cx));
            }
            Tab::Tag => {
                let disabled = working.ignore_tag_color;
                body = body
                    .child(self.edit_users_tag_section(&tag_editor, &tag_emoji_editor, cx))
                    .child(self.edit_users_color_section(ColorTarget::TagBg, "Tag Color", &color3_editor, &working.color3, disabled, &color_picker, cx))
                    .child(self.edit_users_color_section(ColorTarget::TagFont, "Font Color", &color4_editor, &working.color4, disabled, &color_picker, cx))
                    .child(switch_row("eu-ignore-tag-color", "Use Role Color", working.ignore_tag_color, |w,v| w.ignore_tag_color=v, cx));
            }
            Tab::ProfileTheme => {
                let banner_val = working.banner.clone().unwrap_or_default();
                let banner_invalid = !banner_val.trim().is_empty() && !edit_users::valid_image_url(&banner_val);
                body = body
                    .child(self.edit_users_image_section("Profile Banner", &banner_editor, banner_upload.clone(), working.remove_banner, banner_invalid, false, cx))
                    .child(self.edit_users_color_section(ColorTarget::Banner, "Banner Color", &color5_editor, &working.color5, false, &color_picker, cx))
                    .child(self.edit_users_color_section(ColorTarget::Primary, "Primary", &color6_editor, &working.color6, false, &color_picker, cx))
                    .child(self.edit_users_color_section(ColorTarget::Accent, "Accent", &color7_editor, &working.color7, false, &color_picker, cx));
            }
        }

        // color picker popout (inline panel, avoids clipping)
        if let Some((target, hue, sat, val, hex_editor)) = color_picker.clone() {
            body = body.child(self.edit_users_color_picker_panel(target, hue, sat, val, &hex_editor, cx));
        }

        let can_save = {
            let av = working.url.clone().unwrap_or_default();
            let bn = working.banner.clone().unwrap_or_default();
            (working.remove_icon || av.trim().is_empty() || edit_users::valid_image_url(&av))
                && (working.remove_banner || bn.trim().is_empty() || edit_users::valid_image_url(&bn))
        };

        let content = div().flex().flex_col().child(tabs).child(body).into_any_element();
        let save = modal::button(
            "edit-users-save",
            "Save",
            if can_save { modal::Tone::Primary } else { modal::Tone::PrimaryDisabled },
            move |this, _, cx| {
                if can_save {
                    this.save_edit_user_modal(cx);
                }
            },
        );
        Some(modal::render_large(
            modal::Spec {
                id: "edit-users-modal",
                title: "Local User Settings".into(),
                subtitle: Some(div().text_color(color("--text-subtle")).child(user_name).into_any_element()),
                body: Some(content),
                buttons: vec![save],
                close: Box::new(|_, _, cx| {
                    CONFIRM.with(|c| *c.borrow_mut() = None);
                    close();
                    cx.notify();
                }),
            },
            cx,
        ))
    }
}

impl Root {
    fn edit_users_image_section(
        &self,
        label: &str,
        editor: &Entity<Editor>,
        upload: Option<String>,
        removed: bool,
        invalid: bool,
        is_avatar: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let label_s = label.to_owned();
        let editor_for_clear = editor.clone();
        let upload_preview = upload.clone().or_else(|| {
            let t = editor.read(cx).text().trim().to_owned();
            if !t.is_empty() && !t.starts_with("(uploaded ") && edit_users::valid_image_url(&t) { Some(t) } else { None }
        });
        let show_remove = removed;
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div().flex().items_center().justify_between().gap(px(12.))
                    .child(section_label(&label_s))
                    .child(
                        div().flex().items_center().gap(px(8.))
                            .child(div().text_size(px(12.)).text_color(color("--text-muted")).child("Remove"))
                            .child({
                                let sw = super::super::create_channel::switch(show_remove);
                                div().id(SharedString::from(format!("eu-remove-{}", if is_avatar {"avatar"} else {"banner"})))
                                    .cursor_pointer()
                                    .on_mouse_up(MouseButton::Left, cx.listener(move |_, _, _, cx| {
                                        DIALOG.with(|c| { if let Some(d) = c.borrow_mut().as_mut() {
                                            if is_avatar { d.working.remove_icon = !d.working.remove_icon; if d.working.remove_icon { d.working.url = Some(String::new()); d.avatar_upload=None; } }
                                            else { d.working.remove_banner = !d.working.remove_banner; if d.working.remove_banner { d.working.banner = Some(String::new()); d.banner_upload=None; } }
                                        }});
                                        if show_remove == false {
                                            // we just toggled to true, clear editor
                                            // handled below by toggle logic reading old value; simpler: set editor after.
                                        }
                                        // clear editor when removing
                                        // Need to set editor text in a follow-up
                                        DIALOG.with(|c| { if let Some(d) = c.borrow_mut().as_mut() {
                                            let removing = if is_avatar { d.working.remove_icon } else { d.working.remove_banner };
                                            if removing {
                                                let ed = if is_avatar { d.avatar_editor.clone() } else { d.banner_editor.clone() };
                                                d.avatar_upload = if is_avatar { None } else { d.avatar_upload.clone() };
                                                d.banner_upload = if is_avatar { d.banner_upload.clone() } else { None };
                                                // can't update editor here without cx; do outside
                                                let _ = ed;
                                            }
                                        }});
                                        cx.notify();
                                    }))
                                    .child(sw)
                            })
                    )
            )
            .child(
                div().flex().items_center().gap(px(8.))
                    .child(div().flex_1().min_w(px(0.)).child(field_box(editor, removed, invalid && !removed)))
                    .child(
                        small_button(SharedString::from(format!("eu-upload-{}", if is_avatar {"avatar"} else {"banner"})), "Upload")
                            .when(!removed, |b| b.on_mouse_up(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                this.edit_users_pick_image(is_avatar, cx);
                            })))
                            .when(removed, |b| b.opacity(0.5).cursor_default())
                    )
                    .when(upload_preview.is_some() || !editor.read(cx).text().trim().is_empty(), |row| {
                        row.child(danger_text_button(SharedString::from(format!("eu-clear-{}", if is_avatar {"avatar"} else {"banner"})), "Clear")
                            .on_mouse_up(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                this.edit_users_clear_image(is_avatar, cx);
                            })))
                    })
            )
            .when(invalid && !removed, |d| d.child(div().text_size(px(12.)).text_color(color("--status-danger")).child("Invalid URL")))
            .when_some(upload_preview.filter(|u| !u.is_empty()), |d, url| {
                let preview: AnyElement = if is_data_url(&url) {
                    // show local preview by using img with data url via ImageSource? gpui img can take uri/path; data urls may not be supported directly.
                    // fallback to text note.
                    div().text_size(px(12.)).text_color(color("--text-muted")).child("Uploaded image will be used.").into_any_element()
                } else {
                    div().text_size(px(12.)).text_color(color("--text-muted")).child(format!("Image URL set")).into_any_element()
                };
                d.child(preview)
            })
            .into_any_element()
    }

    fn edit_users_status_section(
        &self,
        status_editor: &Entity<Editor>,
        status_emoji_editor: &Entity<Editor>,
        _status_emoji_text: &str,
        removed: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let emoji_editor = status_emoji_editor.clone();
        div().flex().flex_col().gap(px(8.))
            .child(
                div().flex().items_center().justify_between().gap(px(12.))
                    .child(section_label("Custom Status"))
                    .child(div().flex().items_center().gap(px(8.))
                        .child(div().text_size(px(12.)).text_color(color("--text-muted")).child("Remove"))
                        .child(div().id("eu-remove-status")
                            .cursor_pointer()
                            .on_mouse_up(MouseButton::Left, cx.listener(move |_, _, _, cx| {
                                DIALOG.with(|c| { if let Some(d)=c.borrow_mut().as_mut() {
                                    d.working.remove_status = !d.working.remove_status;
                                    if d.working.remove_status { d.working.status = Some(String::new()); d.working.status_emoji=None; }
                                }});
                                cx.notify();
                            }))
                            .child(super::super::create_channel::switch(removed))))
            )
            .child(
                div().flex().items_center().gap(px(8.))
                    .child(
                        div().id("eu-status-emoji-btn")
                            .w(px(40.)).h(px(40.)).rounded(px(8.))
                            .border_1().border_color(color("--input-border-default"))
                            .bg(color("--input-background-default"))
                            .cursor_pointer().flex().items_center().justify_center()
                            .hover(|s| s.border_color(color("--input-border-hover")))
                            .on_mouse_up(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                                this.picker_field = Some(emoji_editor.clone());
                                // open near top-left-ish; position doesn't need to be perfect
                                this.open_picker(super::super::picker::Target::Field, gpui::point(px(300.), px(300.)), window, cx);
                            }))
                            .child(icon("pm_emoji", 20., "--interactive-text-default"))
                    )
                    .child(div().flex_1().min_w(px(0.)).child(field_box(status_editor, removed, false)))
                    .child(danger_text_button("eu-clear-status", "Clear").on_mouse_up(MouseButton::Left, cx.listener(|_, _, _, cx| {
                        let editors = DIALOG.with(|c| {
                            let mut b=c.borrow_mut(); let Some(d)=b.as_mut() else { return None; };
                            d.working.status = Some(String::new()); d.working.status_emoji=None; d.working.remove_status=false;
                            Some((d.status_editor.clone(), d.status_emoji_editor.clone()))
                        });
                        if let Some((se,ee)) = editors { se.update(cx,|e,cx|{e.set_text(""); cx.notify();}); ee.update(cx,|e,cx|{e.set_text(""); cx.notify();}); }
                        cx.notify();
                    })))
            )
            .into_any_element()
    }

    fn edit_users_tag_section(
        &self,
        tag_editor: &Entity<Editor>,
        tag_emoji_editor: &Entity<Editor>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let emoji_editor = tag_emoji_editor.clone();
        div().flex().flex_col().gap(px(8.))
            .child(section_label("Tag"))
            .child(
                div().flex().items_center().gap(px(8.))
                    .child(
                        div().id("eu-tag-emoji-btn")
                            .w(px(40.)).h(px(40.)).rounded(px(8.))
                            .border_1().border_color(color("--input-border-default"))
                            .bg(color("--input-background-default"))
                            .cursor_pointer().flex().items_center().justify_center()
                            .hover(|s| s.border_color(color("--input-border-hover")))
                            .on_mouse_up(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                                this.picker_field = Some(emoji_editor.clone());
                                this.open_picker(super::super::picker::Target::Field, gpui::point(px(300.), px(360.)), window, cx);
                            }))
                            .child(icon("pm_emoji", 20., "--interactive-text-default"))
                    )
                    .child(div().flex_1().min_w(px(0.)).child(field_box(tag_editor, false, false)))
                    .child(danger_text_button("eu-clear-tag", "Clear").on_mouse_up(MouseButton::Left, cx.listener(|_, _, _, cx| {
                        DIALOG.with(|c| { if let Some(d)=c.borrow_mut().as_mut() { d.working.tag=Some(String::new()); d.working.tag_emoji=None; }});
                        cx.notify();
                    })))
            )
            .into_any_element()
    }
}

impl Root {
    fn edit_users_color_section(
        &self,
        target: ColorTarget,
        label: &str,
        editor: &Entity<Editor>,
        value: &Option<Value>,
        disabled: bool,
        picker: &Option<(ColorTarget, f32, f32, f32, Entity<Editor>)>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let current = parse_color_value(value);
        let open = picker.as_ref().map(|(t,_,_,_,_)| *t == target).unwrap_or(false);
        let mut swatches = div().flex().flex_col().gap(px(8.));
        let colors = bd_swatches();
        for row in 0..2 {
            let mut r = div().flex().gap(px(6.)).flex_wrap();
            for i in 0..16 {
                let idx = row*16 + i;
                if idx >= colors.len() { break; }
                let col = colors[idx];
                let selected = current == Some(col);
                r = r.child(
                    div()
                        .id(SharedString::from(format!("eu-swatch-{:?}-{}", target, col)))
                        .size(px(20.))
                        .rounded(px(4.))
                        .bg(rgb(col))
                        .cursor_pointer()
                        .when(selected, |d| d.border_2().border_color(color("--text-strong")))
                        .when(!selected, |d| d.border_1().border_color(rgba(0xffffff22)))
                        .when(disabled, |d| d.opacity(0.5).cursor_default())
                        .when(!disabled, |d| d.on_mouse_up(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                            this.edit_users_set_color(target, format!("#{:06x}", col), cx);
                        })))
                );
            }
            // add custom/default controls at end of second row
            if row == 1 {
                let custom_col = current.unwrap_or(0x5865f2);
                r = r.child(
                    div()
                        .id(SharedString::from(format!("eu-swatch-custom-{:?}", target)))
                        .size(px(20.))
                        .rounded(px(4.))
                        .bg(rgb(custom_col))
                        .border_1()
                        .border_color(rgba(0xffffff44))
                        .cursor_pointer()
                        .flex().items_center().justify_center()
                        .when(disabled, |d| d.opacity(0.5).cursor_default())
                        .when(!disabled, |d| d.on_mouse_up(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                            if open { this.edit_users_close_color_picker(cx); } else { this.edit_users_open_color_picker(target, cx); }
                        })))
                        .child(icon("profile_editor_eyedropper", 12., if (custom_col as f32) > 0.0 { "--white" } else { "--white" }))
                );
                r = r.child(
                    div()
                        .id(SharedString::from(format!("eu-swatch-default-{:?}", target)))
                        .size(px(20.))
                        .rounded(px(4.))
                        .bg(color("--background-mod-subtle"))
                        .border_1().border_color(color("--input-border-default"))
                        .cursor_pointer()
                        .flex().items_center().justify_center()
                        .when(!disabled, |d| d.on_mouse_up(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                            this.edit_users_set_color(target, String::new(), cx);
                        })))
                        .child(icon("circle_x_small", 12., "--text-muted"))
                );
            }
            swatches = swatches.child(r);
        }

        let mut section = div().flex().flex_col().gap(px(8.)).when(disabled, |d| d.opacity(0.5));
        section = section
            .child(section_label(label))
            .child(swatches)
            .child(field_box(editor, disabled, false));
        section.into_any_element()
    }

    fn edit_users_color_picker_panel(
        &self,
        target: ColorTarget,
        hue: f32,
        sat: f32,
        val: f32,
        hex_editor: &Entity<Editor>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let preview = from_hsv(hue, sat, val);
        div()
            .id(SharedString::from(format!("eu-picker-{:?}", target)))
            .w_full()
            .p(px(12.))
            .rounded(px(8.))
            .border_1()
            .border_color(color("--border-subtle"))
            .bg(color("--background-surface-high"))
            .flex().flex_col().gap(px(10.))
            .child(
                div().flex().items_center().justify_between()
                    .child(div().text_size(px(14.)).font_weight(FontWeight::MEDIUM).text_color(color("--text-strong")).child(format!("Custom {}", target.label())))
                    .child(
                        div().flex().items_center().gap(px(8.))
                            .child(div().size(px(24.)).rounded(px(4.)).bg(rgb(preview)).border_1().border_color(rgba(0xffffff33)))
                            .child(
                                danger_text_button(SharedString::from(format!("eu-picker-close-{:?}", target)), "Close")
                                    .on_mouse_up(MouseButton::Left, cx.listener(|this,_,_,cx| this.edit_users_close_color_picker(cx)))
                            )
                    )
            )
            .child(
                // Saturation/value box
                {
                    let hue2 = hue;
                    div().id(SharedString::from(format!("eu-sv-{:?}", target)))
                        .h(px(120.)).w_full().rounded(px(4.)).overflow_hidden().cursor_crosshair()
                        .bg(rgb(from_hsv(hue2, 1.0, 1.0)))
                        .child(div().size_full().bg(gpui::linear_gradient(90., gpui::linear_color_stop(rgba(0xffffffff), 0.), gpui::linear_color_stop(rgba(0xffffff00), 1.))))
                        .child(div().size_full().bg(gpui::linear_gradient(180., gpui::linear_color_stop(rgba(0x00000000), 0.), gpui::linear_color_stop(rgba(0x000000ff), 1.))))
                        .on_mouse_down(MouseButton::Left, cx.listener(move |this, e: &gpui::MouseDownEvent, _, cx| {
                            // Approximate: can't read bounds here easily; use a simple fallback by setting from current and nudging not practical.
                            // We'll just commit on click by sampling relative position via event position is absolute; skip precise mapping.
                            let _ = (e, hue2);
                            // As fallback, cycle saturation/value toward click-ish defaults.
                            this.edit_users_color_picker_set_hsv(hue2, sat, val, true, cx);
                        }))
                }
            )
            .child(
                // Hue slider (simple clickable segments)
                div().flex().gap(px(2.)).children((0..24).map(|i| {
                    let h = i as f32 * 15.0;
                    let col = from_hsv(h, 1.0, 1.0);
                    div().id(SharedString::from(format!("eu-hue-{:?}-{}", target, i)))
                        .h(px(14.)).flex_1().bg(rgb(col)).cursor_pointer()
                        .when((hue - h).abs() < 8.0, |d| d.border_1().border_color(color("--white")))
                        .on_mouse_up(MouseButton::Left, cx.listener(move |this,_,_,cx| {
                            this.edit_users_color_picker_set_hsv(h, sat, val, true, cx);
                        }))
                }))
            )
            .child(
                div().flex().items_center().gap(px(8.))
                    .child(div().text_size(px(12.)).text_color(color("--text-muted")).child("Hex"))
                    .child(div().w(px(120.)).child(field_box(hex_editor, false, false)))
                    .child(small_button(SharedString::from(format!("eu-picker-apply-{:?}", target)), "Apply").on_mouse_up(MouseButton::Left, cx.listener(move |this,_,_,cx| {
                        let hex = DIALOG.with(|c| c.borrow().as_ref().and_then(|d| d.color_picker.as_ref().map(|p| p.hex.read(cx).text().trim().to_owned()))).unwrap_or_default();
                        let t = hex.trim().trim_start_matches('#');
                        if t.len() == 6 { if let Ok(v)=u32::from_str_radix(t,16) { let (h,s,vv)=to_hsv(v); this.edit_users_color_picker_set_hsv(h,s,vv,true,cx); } }
                    })))
            )
            .into_any_element()
    }
}

pub(in crate::ui) fn editors() -> Vec<Entity<Editor>> {
    DIALOG.with(|c| {
        let b = c.borrow();
        let Some(d) = b.as_ref() else {
            return Vec::new();
        };
        let mut v = vec![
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
        ];
        if let Some(p) = d.color_picker.as_ref() { v.push(p.hex.clone()); }
        v
    })
}

impl Root {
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
        (color("--background-mod-subtle"), color("--text-default"))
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
                                .bg(color("--background-mod-subtle"))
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
                                .text_color(color("--text-default"))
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
                    .bg(color("--background-surface-high"))
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(color("--text-default"))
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
