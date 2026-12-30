//! UI lifecycle hooks and settings panel for the built-in `McpServer` plugin.

use super::super::Root;
use crate::net::Request;
use crate::plugins::mcp_server::{
    AccountInfo, AccountsSnapshot, Config, FOLDERS_UPDATED_KEY, ID, STATUS_KEY, ServerMsg,
    format_id_set, format_name_set, parse_id_set, parse_name_set,
    tools::{TOOLS, is_destructive},
};
use gpui::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use tokio::sync::mpsc::UnboundedSender;

#[derive(Default)]
struct Bridge {
    /// Active server's listening port and control channel; `None` while disabled.
    running: Option<(u16, UnboundedSender<ServerMsg>)>,
    last_config: Option<Config>,
    last_accounts: Option<AccountsSnapshot>,
    /// Last status reported by the server task (`listening`, `error`, `stopped`).
    status: Option<Value>,
}

thread_local! {
    static BRIDGE: RefCell<Bridge> = RefCell::new(Bridge::default());
}

impl Root {
    fn mcp_accounts_snapshot(&self) -> AccountsSnapshot {
        let mut accounts = Vec::new();
        let active_account_id = self.stores.current_user.as_ref().map(|u| u.id);
        let mut seen = BTreeSet::new();

        for acct in &self.account_switcher.accounts.users {
            if seen.insert(acct.id) {
                accounts.push(AccountInfo {
                    id: acct.id,
                    username: acct.username.clone(),
                    discriminator: acct.discriminator.clone(),
                });
            }
        }
        if let Some(me) = &self.stores.current_user
            && seen.insert(me.id)
        {
            accounts.push(AccountInfo {
                id: me.id,
                username: me.username.clone(),
                discriminator: me.discriminator.clone(),
            });
        }
        AccountsSnapshot {
            active_account_id,
            accounts,
        }
    }

    /// Starts, stops, or updates the local MCP server task to match current plugin settings.
    pub(in crate::ui) fn mcp_server_ensure(&mut self) {
        let config = if crate::plugins::bypassed() {
            None
        } else {
            crate::plugins::with(Config::from_state)
        };
        let accounts = self.mcp_accounts_snapshot();

        BRIDGE.with(|bridge| {
            let mut bridge = bridge.borrow_mut();
            let Some(cfg) = config else {
                if let Some((_, tx)) = bridge.running.take() {
                    let _ = tx.send(ServerMsg::Stop);
                }
                bridge.last_config = None;
                bridge.last_accounts = None;
                return;
            };

            let needs_restart = bridge
                .running
                .as_ref()
                .is_none_or(|(port, _)| *port != cfg.port);

            if needs_restart {
                if let Some((_, tx)) = bridge.running.take() {
                    let _ = tx.send(ServerMsg::Stop);
                }
                crate::plugins::note(ID);
                let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
                let _ = self.requests.send(Request::PluginMcpServer {
                    port: cfg.port,
                    initial_config: cfg.clone(),
                    initial_accounts: accounts.clone(),
                    control: rx,
                });
                bridge.running = Some((cfg.port, tx));
                bridge.last_config = Some(cfg);
                bridge.last_accounts = Some(accounts);
                bridge.status = Some(json!({ "state": "starting", "port": bridge.running.as_ref().map(|(p, _)| *p) }));
                return;
            }

            if let Some((_, tx)) = bridge.running.as_ref().map(|(p, tx)| (*p, tx.clone())) {
                if bridge.last_config.as_ref() != Some(&cfg) {
                    let _ = tx.send(ServerMsg::Config(cfg.clone()));
                    bridge.last_config = Some(cfg);
                }
                if bridge.last_accounts.as_ref() != Some(&accounts) {
                    let _ = tx.send(ServerMsg::Accounts(accounts.clone()));
                    bridge.last_accounts = Some(accounts);
                }
            }
        });
    }

    pub(in crate::ui) fn mcp_server_fetched(
        &mut self,
        key: &str,
        body: &Value,
        cx: &mut Context<Self>,
    ) -> bool {
        if key == STATUS_KEY {
            BRIDGE.with(|bridge| {
                bridge.borrow_mut().status = Some(body.clone());
            });
            cx.notify();
            return true;
        }
        if key == FOLDERS_UPDATED_KEY {
            cx.notify();
            return true;
        }
        false
    }

    /// Custom settings controls for the `McpServer` plugin card: live status, account exposure toggles,
    /// and per-tool enable/disable toggles grouped by category.
    pub(in crate::ui) fn mcp_server_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        let state = crate::plugins::snapshot();
        let plugin_on = state.enabled(ID);
        let exposed_raw = state
            .value(ID, "exposedAccounts")
            .as_str()
            .unwrap_or("")
            .to_owned();
        let disabled_raw = state
            .value(ID, "disabledTools")
            .as_str()
            .unwrap_or("")
            .to_owned();
        let exposed = parse_id_set(&exposed_raw);
        let disabled = parse_name_set(&disabled_raw);
        let accounts = self.mcp_accounts_snapshot();
        let status = BRIDGE.with(|bridge| bridge.borrow().status.clone());

        let listening_url = if plugin_on
            && status.as_ref().and_then(|s| s["state"].as_str()) == Some("listening")
        {
            Some(
                status
                    .as_ref()
                    .and_then(|s| s["url"].as_str())
                    .unwrap_or("http://127.0.0.1:3737/mcp")
                    .to_owned(),
            )
        } else {
            None
        };

        let (status_text, status_color) = match status.as_ref().and_then(|s| s["state"].as_str()) {
            _ if !plugin_on => ("Stopped (enable plugin to start)".to_owned(), gpui::rgb(0x949BA4)),
            Some("listening") => {
                let url = listening_url
                    .as_deref()
                    .unwrap_or("http://127.0.0.1:3737/mcp");
                (format!("Listening on {url}"), gpui::rgb(0x23A55A))
            }
            Some("starting") => ("Starting listener on 127.0.0.1...".to_owned(), gpui::rgb(0xF0B232)),
            Some("error") => {
                let err = status
                    .as_ref()
                    .and_then(|s| s["error"].as_str())
                    .unwrap_or("unknown bind error");
                (format!("Error: {err}"), gpui::rgb(0xF23F43))
            }
            _ => ("Stopped".to_owned(), gpui::rgb(0x949BA4)),
        };

        let mut account_section = div().flex().flex_col().gap(px(6.)).child(
            div()
                .text_size(px(12.))
                .font_weight(FontWeight::BOLD)
                .text_color(gpui::rgb(0xB5BAC1))
                .child("EXPOSED ACCOUNTS (no credentials are ever shared)"),
        );
        if accounts.accounts.is_empty() {
            account_section = account_section.child(
                div()
                    .text_size(px(13.))
                    .text_color(gpui::rgb(0x949BA4))
                    .child("Sign in to at least one account to expose it here."),
            );
        } else {
            let mut chips = div().flex().flex_wrap().gap(px(6.));
            for acct in &accounts.accounts {
                let aid = acct.id;
                let is_on = exposed.contains(&aid);
                let label = if acct.discriminator == "0" || acct.discriminator.is_empty() {
                    format!("{} ({})", acct.username, acct.id)
                } else {
                    format!("{}#{} ({})", acct.username, acct.discriminator, acct.id)
                };
                let chip_id = SharedString::from(format!("mcp-acct-{aid}"));
                chips = chips.child(
                    super::action_chip(chip_id, &label, is_on, false).on_click(cx.listener(
                        move |this, _, _, cx| {
                            crate::plugins::update(|st| {
                                let cur = st
                                    .value(ID, "exposedAccounts")
                                    .as_str()
                                    .unwrap_or("")
                                    .to_owned();
                                let mut set = parse_id_set(&cur);
                                if !set.remove(&aid) {
                                    set.insert(aid);
                                }
                                st.set_value(ID, "exposedAccounts", &Value::String(format_id_set(&set)));
                            });
                            this.mcp_server_ensure();
                            cx.notify();
                        },
                    )),
                );
            }
            account_section = account_section.child(chips);
        }

        // Group tools by category preserving insertion order via BTreeMap.
        let mut by_category: BTreeMap<&'static str, Vec<&'static str>> = BTreeMap::new();
        for spec in TOOLS {
            by_category.entry(spec.category).or_default().push(spec.name);
        }

        let enabled_count = TOOLS
            .iter()
            .filter(|spec| !disabled.contains(spec.name))
            .count();

        let mut tools_section = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(12.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(gpui::rgb(0xB5BAC1))
                            .child(format!("TOOLS ({enabled_count}/{} enabled)", TOOLS.len())),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(6.))
                            .child(
                                super::action_chip("mcp-tools-read-only", "Read-only", false, false)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let mutating: BTreeSet<String> = TOOLS
                                            .iter()
                                            .filter(|s| !s.read_only)
                                            .map(|s| s.name.to_owned())
                                            .collect();
                                        crate::plugins::update(|st| {
                                            st.set_value(
                                                ID,
                                                "disabledTools",
                                                &Value::String(format_name_set(&mutating)),
                                            );
                                        });
                                        this.mcp_server_ensure();
                                        cx.notify();
                                    })),
                            )
                            .child(
                                super::action_chip("mcp-tools-non-destructive", "Non-destructive", false, false)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let destructive: BTreeSet<String> = TOOLS
                                            .iter()
                                            .filter(|s| is_destructive(s.name))
                                            .map(|s| s.name.to_owned())
                                            .collect();
                                        crate::plugins::update(|st| {
                                            st.set_value(
                                                ID,
                                                "disabledTools",
                                                &Value::String(format_name_set(&destructive)),
                                            );
                                        });
                                        this.mcp_server_ensure();
                                        cx.notify();
                                    })),
                            )
                            .child(
                                super::action_chip("mcp-tools-enable-all", "Enable all", false, false)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        crate::plugins::update(|st| {
                                            st.set_value(ID, "disabledTools", &Value::String(String::new()));
                                        });
                                        this.mcp_server_ensure();
                                        cx.notify();
                                    })),
                            )
                            .child(
                                super::action_chip("mcp-tools-disable-all", "Disable all", false, false)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let all: BTreeSet<String> =
                                            TOOLS.iter().map(|s| s.name.to_owned()).collect();
                                        crate::plugins::update(|st| {
                                            st.set_value(
                                                ID,
                                                "disabledTools",
                                                &Value::String(format_name_set(&all)),
                                            );
                                        });
                                        this.mcp_server_ensure();
                                        cx.notify();
                                    })),
                            ),
                    ),
            );

        for (category, names) in by_category {
            let mut row = div().flex().flex_wrap().gap(px(6.));
            for name in names {
                let enabled = !disabled.contains(name);
                let chip_id = SharedString::from(format!("mcp-tool-{name}"));
                row = row.child(
                    super::action_chip(chip_id, name, enabled, false).on_click(cx.listener(
                        move |this, _, _, cx| {
                            crate::plugins::update(|st| {
                                let cur = st
                                    .value(ID, "disabledTools")
                                    .as_str()
                                    .unwrap_or("")
                                    .to_owned();
                                let mut set = parse_name_set(&cur);
                                if !set.remove(name) {
                                    set.insert(name.to_owned());
                                }
                                st.set_value(ID, "disabledTools", &Value::String(format_name_set(&set)));
                            });
                            this.mcp_server_ensure();
                            cx.notify();
                        },
                    )),
                );
            }
            tools_section = tools_section.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(gpui::rgb(0x949BA4))
                            .child(category),
                    )
                    .child(row),
            );
        }

        let mut status_row = div().flex().items_center().gap(px(8.)).child(
            div()
                .text_size(px(13.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(status_color)
                .child(status_text),
        );
        if let Some(url) = listening_url {
            status_row = status_row.child(
                super::action_chip("mcp-copy-url", "Copy URL", false, false).on_click(
                    cx.listener(move |this, _, _, cx| {
                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(url.clone()));
                        this.show_toast(
                            "Copied MCP endpoint URL",
                            super::super::saved::ToastIcon::Bookmark,
                            cx,
                        );
                    }),
                ),
            );
        }

        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(status_row)
            .child(account_section)
            .child(tools_section)
            .into_any_element()
    }
}
