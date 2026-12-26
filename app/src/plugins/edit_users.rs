//! EditUsers (BetterDiscord `EditUsers.plugin.js` by DevilBro, ported natively):
//! local per-user overrides for name, avatar, banner, status, colors, tag, and profile theme.

use dc_state::Id;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex};

const STORE_KEY: &str = "plugin-edit-users";
pub const ID: &str = "EditUsers";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserEdit {
    pub name: Option<String>,
    #[serde(rename = "showAccountName")]
    pub show_account_name: bool,
    #[serde(rename = "showServerNick")]
    pub show_server_nick: bool,
    #[serde(rename = "useServerNick")]
    pub use_server_nick: bool,
    #[serde(rename = "removeIcon")]
    pub remove_icon: bool,
    pub url: Option<String>,
    #[serde(rename = "removeStatus")]
    pub remove_status: bool,
    pub status: Option<String>,
    #[serde(rename = "statusEmoji")]
    pub status_emoji: Option<String>,
    pub color1: Option<Value>,
    pub color2: Option<Value>,
    pub color3: Option<Value>,
    pub color4: Option<Value>,
    pub color5: Option<Value>,
    pub color6: Option<Value>,
    pub color7: Option<Value>,
    #[serde(rename = "useRoleColor")]
    pub use_role_color: bool,
    pub tag: Option<String>,
    #[serde(rename = "tagEmoji")]
    pub tag_emoji: Option<String>,
    #[serde(rename = "ignoreTagColor")]
    pub ignore_tag_color: bool,
    #[serde(rename = "removeBanner")]
    pub remove_banner: bool,
    pub banner: Option<String>,
}

impl UserEdit {
    pub fn is_empty(&self) -> bool {
        !self.show_account_name
            && !self.show_server_nick
            && !self.use_server_nick
            && !self.remove_icon
            && !self.remove_status
            && !self.use_role_color
            && !self.ignore_tag_color
            && !self.remove_banner
            && self.name.as_deref().map(str::trim).unwrap_or("").is_empty()
            && self.url.as_deref().map(str::trim).unwrap_or("").is_empty()
            && self
                .status
                .as_deref()
                .map(str::trim)
                .unwrap_or("")
                .is_empty()
            && self
                .status_emoji
                .as_deref()
                .map(str::trim)
                .unwrap_or("")
                .is_empty()
            && self.tag.as_deref().map(str::trim).unwrap_or("").is_empty()
            && self
                .tag_emoji
                .as_deref()
                .map(str::trim)
                .unwrap_or("")
                .is_empty()
            && self
                .banner
                .as_deref()
                .map(str::trim)
                .unwrap_or("")
                .is_empty()
            && is_empty_color(&self.color1)
            && is_empty_color(&self.color2)
            && is_empty_color(&self.color3)
            && is_empty_color(&self.color4)
            && is_empty_color(&self.color5)
            && is_empty_color(&self.color6)
            && is_empty_color(&self.color7)
    }

    pub fn cleaned(mut self) -> Option<Self> {
        fn clean_opt(v: &mut Option<String>) {
            if v.as_deref().map(str::trim).unwrap_or("").is_empty() {
                *v = None;
            } else if let Some(s) = v.as_mut() {
                *s = s.trim().to_owned();
            }
        }
        clean_opt(&mut self.name);
        clean_opt(&mut self.url);
        clean_opt(&mut self.status);
        clean_opt(&mut self.status_emoji);
        clean_opt(&mut self.tag);
        clean_opt(&mut self.tag_emoji);
        clean_opt(&mut self.banner);
        for c in [
            &mut self.color1,
            &mut self.color2,
            &mut self.color3,
            &mut self.color4,
            &mut self.color5,
            &mut self.color6,
            &mut self.color7,
        ] {
            if is_empty_color(c) {
                *c = None;
            }
        }
        if self.remove_icon {
            self.url = Some(String::new());
        }
        if self.remove_status {
            self.status = Some(String::new());
            self.status_emoji = None;
        }
        if self.remove_banner {
            self.banner = Some(String::new());
        }
        (!self.is_empty()).then_some(self)
    }
}

fn is_empty_color(v: &Option<Value>) -> bool {
    match v {
        None | Some(Value::Null) => true,
        Some(Value::String(s)) => s.trim().is_empty(),
        Some(Value::Array(a)) => {
            a.is_empty()
                || a.iter().all(|x| {
                    matches!(x, Value::Null) || x.as_str().map(str::trim).unwrap_or("").is_empty()
                })
        }
        Some(Value::Object(o)) => o.is_empty(),
        _ => false,
    }
}

fn store() -> &'static Mutex<BTreeMap<String, UserEdit>> {
    static CACHE: LazyLock<Mutex<BTreeMap<String, UserEdit>>> = LazyLock::new(|| {
        let initial = crate::storage::get(STORE_KEY)
            .and_then(|v| parse_store(&v))
            .unwrap_or_default();
        Mutex::new(initial)
    });
    &CACHE
}

fn parse_store(value: &Value) -> Option<BTreeMap<String, UserEdit>> {
    let obj = value.as_object()?;
    let mut out = BTreeMap::new();
    for (id, raw) in obj {
        if let Ok(edit) = serde_json::from_value::<UserEdit>(raw.clone()) {
            if let Some(clean) = edit.cleaned() {
                out.insert(id.clone(), clean);
            }
        }
    }
    Some(out)
}

fn persist(map: &BTreeMap<String, UserEdit>) {
    let mut obj = Map::new();
    for (id, edit) in map {
        if let Ok(v) = serde_json::to_value(edit) {
            obj.insert(id.clone(), v);
        }
    }
    crate::storage::set(STORE_KEY, Value::Object(obj));
}

pub fn get(user_id: Id) -> Option<UserEdit> {
    store().lock().ok()?.get(&user_id.to_string()).cloned()
}

pub fn set(user_id: Id, edit: Option<UserEdit>) {
    if let Ok(mut map) = store().lock() {
        match edit.and_then(UserEdit::cleaned) {
            Some(clean) => {
                map.insert(user_id.to_string(), clean);
            }
            None => {
                map.remove(&user_id.to_string());
            }
        }
        persist(&map);
    }
}

pub fn reset(user_id: Id) {
    set(user_id, None);
}

pub fn reset_all() {
    if let Ok(mut map) = store().lock() {
        map.clear();
        persist(&map);
    }
}

pub fn changed_users() -> Vec<(Id, UserEdit)> {
    let mut out = Vec::new();
    if let Ok(map) = store().lock() {
        for (id, edit) in map.iter() {
            if let Ok(parsed) = id.parse::<u64>() {
                out.push((parsed, edit.clone()));
            }
        }
    }
    out
}

pub fn is_changed(user_id: Id) -> bool {
    store()
        .lock()
        .ok()
        .map(|m| m.contains_key(&user_id.to_string()))
        .unwrap_or(false)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ColorFlags {
    pub mentions: bool,
    pub focused: bool,
    pub hovered: bool,
    pub selected: bool,
    pub unread: bool,
    pub has_unread_messages: bool,
    pub speaking: bool,
    pub muted: bool,
    pub locked: bool,
}

pub fn on_in(state: &crate::plugins::State) -> bool {
    state.is_on(ID)
}

fn flag(state: &crate::plugins::State, key: &str) -> bool {
    state.value(ID, key) == Value::Bool(true)
}

pub fn place_enabled(state: &crate::plugins::State, is_dm: bool, place_key: &str) -> bool {
    if !on_in(state) {
        return false;
    }
    let type_ok = if is_dm {
        flag(state, "types.dms")
    } else {
        flag(state, "types.servers")
    };
    type_ok && flag(state, place_key)
}

pub fn context_menu_enabled(state: &crate::plugins::State, is_dm: bool) -> bool {
    place_enabled(state, is_dm, "places.contextMenu")
}

pub fn valid_image_url(input: &str) -> bool {
    let s = input.trim();
    if s.is_empty() {
        return true;
    }
    if let Some(rest) = s.strip_prefix("data:") {
        let rest = rest.to_ascii_lowercase();
        return rest.starts_with("image/") && rest.contains(',');
    }
    let lower = s.to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return false;
    }
    // Flexible local validation: accept any http(s) URL; original checked by probing image load.
    // We deliberately avoid network probing.
    true
}

pub fn normalize_image_url_input(input: &str) -> Option<String> {
    let s = input.trim();
    if s.is_empty() {
        return None;
    }
    valid_image_url(s).then(|| s.to_owned())
}

fn clamp_u8(v: f64) -> u8 {
    v.round().clamp(0.0, 255.0) as u8
}

pub fn parse_rgb_value(value: &Value) -> Option<(u8, u8, u8, f32)> {
    match value {
        Value::String(s) => parse_rgb_str(s),
        Value::Object(o) => {
            let r = o
                .get("r")
                .or_else(|| o.get("red"))
                .and_then(Value::as_f64)?;
            let g = o
                .get("g")
                .or_else(|| o.get("green"))
                .and_then(Value::as_f64)?;
            let b = o
                .get("b")
                .or_else(|| o.get("blue"))
                .and_then(Value::as_f64)?;
            let a = o
                .get("a")
                .or_else(|| o.get("alpha"))
                .and_then(Value::as_f64)
                .unwrap_or(1.0) as f32;
            Some((clamp_u8(r), clamp_u8(g), clamp_u8(b), a))
        }
        Value::Array(arr) => arr.iter().find_map(parse_rgb_value),
        _ => None,
    }
}

pub fn parse_rgb_str(raw: &str) -> Option<(u8, u8, u8, f32)> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    let hex = s.strip_prefix('#').unwrap_or(s);
    if hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        return Some((r, g, b, 1.0));
    }
    if hex.len() == 3 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
        let r = u8::from_str_radix(&hex[0..1].repeat(2), 16).ok()?;
        let g = u8::from_str_radix(&hex[1..2].repeat(2), 16).ok()?;
        let b = u8::from_str_radix(&hex[2..3].repeat(2), 16).ok()?;
        return Some((r, g, b, 1.0));
    }
    if hex.len() == 8 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        let a = u8::from_str_radix(&hex[6..8], 16).ok()? as f32 / 255.0;
        return Some((r, g, b, a));
    }
    let lower = s.to_ascii_lowercase();
    if let Some(inner) = lower.strip_prefix("rgb(").and_then(|x| x.strip_suffix(')')) {
        let parts: Vec<_> = inner.split(',').map(|p| p.trim()).collect();
        if parts.len() == 3 {
            return Some((
                parts[0].parse().ok()?,
                parts[1].parse().ok()?,
                parts[2].parse().ok()?,
                1.0,
            ));
        }
    }
    if let Some(inner) = lower
        .strip_prefix("rgba(")
        .and_then(|x| x.strip_suffix(')'))
    {
        let parts: Vec<_> = inner.split(',').map(|p| p.trim()).collect();
        if parts.len() == 4 {
            return Some((
                parts[0].parse().ok()?,
                parts[1].parse().ok()?,
                parts[2].parse().ok()?,
                parts[3].parse().ok()?,
            ));
        }
    }
    None
}

pub fn rgb_to_hex((r, g, b, _a): (u8, u8, u8, f32)) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

pub fn color_to_hex(value: &Value) -> Option<String> {
    parse_rgb_value(value).map(rgb_to_hex)
}

pub fn color_to_css(value: &Value) -> Option<String> {
    color_to_hex(value)
}

pub fn is_gradient(value: &Value) -> bool {
    matches!(value, Value::Array(a) if a.len() > 1)
}

pub fn gradient_css(value: &Value) -> Option<String> {
    let Value::Array(arr) = value else {
        return None;
    };
    let colors: Vec<String> = arr.iter().filter_map(color_to_css).collect();
    if colors.len() < 2 {
        return None;
    }
    Some(format!("linear-gradient(90deg, {})", colors.join(", ")))
}

fn adjust_brightness((r, g, b, a): (u8, u8, u8, f32), delta: f32) -> (u8, u8, u8, f32) {
    let adj = |c: u8| -> u8 {
        let c = c as f32 / 255.0;
        let c = if delta > 0.0 {
            c + (1.0 - c) * delta
        } else {
            c + c * delta
        };
        clamp_u8((c * 255.0) as f64)
    };
    (adj(r), adj(g), adj(b), a)
}

pub fn choose_color(value: &Value, flags: ColorFlags) -> Option<Value> {
    let delta = if flags.mentions
        || flags.focused
        || flags.hovered
        || flags.selected
        || flags.unread
        || flags.has_unread_messages
        || flags.speaking
    {
        0.5
    } else if flags.muted || flags.locked {
        -0.5
    } else {
        0.0
    };
    if delta == 0.0 {
        return Some(value.clone());
    }
    match value {
        Value::Array(arr) => {
            let out: Vec<Value> = arr
                .iter()
                .map(|v| choose_color(v, flags).unwrap_or_else(|| v.clone()))
                .collect();
            Some(Value::Array(out))
        }
        _ => {
            let rgb = parse_rgb_value(value)?;
            let rgb = adjust_brightness(rgb, delta);
            Some(Value::String(rgb_to_hex(rgb)))
        }
    }
}

pub fn choose_color_hex(value: &Value, flags: ColorFlags) -> Option<String> {
    choose_color(value, flags).and_then(|v| color_to_hex(&v))
}

pub fn avatar_override_url(edit: &UserEdit) -> Option<Option<String>> {
    if edit.remove_icon {
        return Some(None);
    }
    let url = edit.url.as_deref().map(str::trim).unwrap_or("");
    if !url.is_empty() {
        return Some(Some(url.to_owned()));
    }
    None
}

pub fn banner_override_url(edit: &UserEdit) -> Option<Option<String>> {
    if edit.remove_banner {
        return Some(None);
    }
    let url = edit.banner.as_deref().map(str::trim).unwrap_or("");
    if !url.is_empty() {
        return Some(Some(url.to_owned()));
    }
    None
}

#[derive(Clone, Debug)]
pub struct CustomStatus {
    pub state: String,
    pub emoji: Option<String>,
}

pub fn status_override(edit: &UserEdit) -> Option<Option<CustomStatus>> {
    if edit.remove_status {
        return Some(None);
    }
    let status = edit.status.as_deref().map(str::trim).unwrap_or("");
    let emoji = edit
        .status_emoji
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    if status.is_empty() && emoji.is_none() {
        return None;
    }
    Some(Some(CustomStatus {
        state: status.to_owned(),
        emoji,
    }))
}

/// Returns the display name to show for a user in non-nick-specific contexts.
/// Mirrors getUserData's name/globalName/username override.
pub fn name_override<'a>(
    edit: &'a UserEdit,
    global_name: Option<&'a str>,
    username: &'a str,
) -> Option<String> {
    let name = edit
        .name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())?;
    // If there was a global name, original replaced globalName; else replaced username.
    // For display purposes return the custom name.
    let _ = (global_name, username);
    Some(name.to_owned())
}

/// Computes nick/display text like original getUserNick.
pub fn nick_override(
    edit: &UserEdit,
    username: &str,
    global_name: Option<&str>,
    server_nick: Option<&str>,
    in_guild: bool,
) -> Option<String> {
    if edit.use_server_nick {
        if in_guild {
            return Some(server_nick.unwrap_or("").to_owned());
        }
        return server_nick.map(str::to_owned);
    }
    let custom = edit
        .name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let has_any = custom.is_some()
        || server_nick
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .is_some();
    if custom.is_some()
        || (server_nick.is_some() && (edit.show_server_nick || edit.show_account_name))
    {
        let mut names: Vec<String> = Vec::new();
        if let Some(c) = custom {
            names.push(c.to_owned());
        }
        if edit.show_server_nick {
            if let Some(n) = server_nick.map(str::trim).filter(|s| !s.is_empty()) {
                names.push(format!("({n})"));
            }
        }
        if edit.show_account_name {
            let u = username.trim();
            if !u.is_empty() {
                names.push(format!("({u})"));
            }
        }
        if !names.is_empty() {
            return Some(names.join(" "));
        }
        // fallback to globalName/username
        return Some(global_name.unwrap_or(username).to_owned());
    }
    if in_guild {
        // original: return (guild && guild.id && userData.nick) || ""
        // no custom name composition; keep server nick if present
        return server_nick.map(str::to_owned);
    }
    let _ = has_any;
    None
}

/// For places that just need a single display label (DM list etc).
pub fn display_label(
    edit: &UserEdit,
    username: &str,
    global_name: Option<&str>,
    server_nick: Option<&str>,
    in_guild: bool,
) -> Option<String> {
    if let Some(n) = nick_override(edit, username, global_name, server_nick, in_guild) {
        if !n.is_empty() {
            return Some(n);
        }
        // useServerNick with empty nick in guild means show nothing custom? original returns "".
        if edit.use_server_nick && in_guild {
            return Some(String::new());
        }
    }
    name_override(edit, global_name, username)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn url_validation_accepts_data_and_http() {
        assert!(valid_image_url(""));
        assert!(valid_image_url("https://example.com/a.png"));
        assert!(valid_image_url("http://example.com/a.png"));
        assert!(valid_image_url("data:image/png;base64,AAAA"));
        assert!(!valid_image_url("ftp://example.com/a.png"));
        assert!(!valid_image_url("javascript:alert(1)"));
    }

    #[test]
    fn save_prunes_empty_record() {
        let e = UserEdit::default();
        assert!(e.cleaned().is_none());
        let mut e = UserEdit::default();
        e.name = Some("  ".into());
        assert!(e.cleaned().is_none());
        let mut e = UserEdit::default();
        e.name = Some("Bob".into());
        assert!(e.cleaned().is_some());
    }

    #[test]
    fn nick_override_respects_flags() {
        let mut e = UserEdit::default();
        e.name = Some("Local".into());
        e.show_server_nick = true;
        e.show_account_name = true;
        let got = nick_override(&e, "user", Some("Global"), Some("Nick"), true).unwrap();
        assert_eq!(got, "Local (Nick) (user)");
        e.use_server_nick = true;
        let got = nick_override(&e, "user", Some("Global"), Some("Nick"), true).unwrap();
        assert_eq!(got, "Nick");
    }

    #[test]
    fn color_choose_brightens_and_dims() {
        let c = json!("#804020");
        let bright = choose_color_hex(
            &c,
            ColorFlags {
                hovered: true,
                ..Default::default()
            },
        )
        .unwrap();
        let dim = choose_color_hex(
            &c,
            ColorFlags {
                muted: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert_ne!(bright, dim);
        assert_ne!(bright, "#804020");
    }

    #[test]
    fn avatar_and_banner_overrides() {
        let mut e = UserEdit::default();
        e.remove_icon = true;
        assert_eq!(avatar_override_url(&e), Some(None));
        e.remove_icon = false;
        e.url = Some("https://x.test/a.png".into());
        assert_eq!(
            avatar_override_url(&e),
            Some(Some("https://x.test/a.png".into()))
        );
        let mut b = UserEdit::default();
        b.remove_banner = true;
        assert_eq!(banner_override_url(&b), Some(None));
    }

    #[test]
    fn status_override_works() {
        let mut e = UserEdit::default();
        e.remove_status = true;
        assert_eq!(status_override(&e), Some(None));
        let mut e = UserEdit::default();
        e.status = Some("hi".into());
        e.status_emoji = Some("😀".into());
        let s = status_override(&e).unwrap().unwrap();
        assert_eq!(s.state, "hi");
        assert_eq!(s.emoji.as_deref(), Some("😀"));
    }

    #[test]
    fn gradient_color_parses() {
        let v = json!(["#ff0000", "#00ff00"]);
        assert!(is_gradient(&v));
        assert!(gradient_css(&v).unwrap().contains("linear-gradient"));
        let chosen = choose_color(
            &v,
            ColorFlags {
                selected: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(is_gradient(&chosen));
    }
}
