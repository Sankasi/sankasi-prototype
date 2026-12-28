//! Sankasi OS: the whole main menu of Prototype in the desktop's top bar (BL2965 protocol, through the
//! `craft::menu::sankasi` backend of the common layer). The menu is the engine's catalog
//! (`figcraft_engine::catalog::MENU`: menu path, label, command id), so the top bar shows exactly what the
//! in-window main menu showed: submenus, shortcuts (Mac-style), enabled and ticked rows, Open recent.
//! In a Sankasi session the window draws no menu of its own (`figcraft_ui_egui::menus::NATIVE_MENU`).

use craft_keymap::{Chord, CommandRef};
use craft_menu::{Item, ItemRole, LayoutOptions, Menu, MenuBar, MenuRole, NativeMenu, Node, Target};
use figcraft_engine::catalog::{MENU, SEP};
use figcraft_ui_egui::FigApp;
use serde_json::json;

/// The menu bar for the app's present state, and a key that changes when any row's state does.
fn bar(fig: &FigApp) -> (MenuBar, String) {
    let mut key = String::new();
    let mut tops: Vec<(String, Vec<Node>)> = Vec::new();
    for m in MENU.iter() {
        let mut path = m.menu.split('/');
        let top = path.next().unwrap_or("").to_string();
        let subs: Vec<&str> = path.collect();
        let at = match tops.iter().position(|(t, _)| *t == top) {
            Some(i) => i,
            None => {
                tops.push((top.clone(), Vec::new()));
                tops.len() - 1
            }
        };
        let mut level = &mut tops[at].1;
        for s in subs {
            let i = match level.iter().position(|n| matches!(n, Node::Submenu { label, .. } if label.as_str() == figcraft_ui_egui::i18n::tr(s))) {
                Some(i) => i,
                None => {
                    level.push(Node::submenu(figcraft_ui_egui::i18n::tr(s).to_string(), Vec::new()));
                    level.len() - 1
                }
            };
            level = match &mut level[i] {
                Node::Submenu { children, .. } => children,
                _ => unreachable!("a submenu was just found or made"),
            };
        }
        if m.label == SEP {
            level.push(Node::Separator);
            continue;
        }
        if m.id == "file.openRecent" {
            level.push(recent(fig));
            continue;
        }
        let enabled = figcraft_ui_egui::menus::available(m.id);
        let checked = figcraft_engine::cmd::view::checked(&fig.session, m.id);
        let label = figcraft_ui_egui::i18n::menu_item(m.id, m.label).into_owned();
        let mut item = Item::new(m.id, label);
        if m.id == "help.about" {
            item = item.role(ItemRole::About);
        }
        item.enabled = enabled;
        if let Some(on) = checked {
            item = item.check(on);
        }
        // The key as the Mac writes it (Cmd+Shift+K); the top bar shows it that way.
        item.shortcut = figcraft_engine::keymap::primary(m.id, figcraft_engine::keymap::Platform::Mac).and_then(|s| Chord::parse(s).ok());
        key.push(if enabled { '1' } else { '0' });
        key.push(match checked {
            Some(true) => 't',
            Some(false) => 'f',
            None => '-',
        });
        level.push(item.into());
    }
    let menus = tops
        .into_iter()
        .filter_map(|(title, mut children)| {
            while matches!(children.last(), Some(Node::Separator)) {
                children.pop();
            }
            (!children.is_empty()).then(|| {
                let role = match title.as_str() {
                    "File" => Some(MenuRole::File),
                    "Edit" => Some(MenuRole::Edit),
                    "View" => Some(MenuRole::View),
                    "Help" => Some(MenuRole::Help),
                    _ => None,
                };
                let menu = Menu::new(figcraft_ui_egui::i18n::tr(&title).to_string(), children).english(title);
                match role {
                    Some(role) => menu.role(role),
                    None => menu,
                }
            })
        })
        .collect();
    (MenuBar::new(menus), key)
}

/// File ▸ Open recent: the recent files (greyed when gone), then Clear recent.
fn recent(fig: &FigApp) -> Node {
    let mut rows: Vec<Node> = Vec::new();
    let files: Vec<&String> = fig.session.prefs.recent_files.iter().collect();
    for p in files.iter().copied() {
        let path = std::path::Path::new(p);
        let name = path.file_name().map_or_else(|| p.clone(), |f| f.to_string_lossy().into_owned());
        let mut item = Item::new(CommandRef::with_params("file.openRecent", json!({"path": p})), name);
        item.enabled = path.exists();
        rows.push(item.into());
    }
    if !files.is_empty() {
        rows.push(Node::Separator);
    }
    let mut clear = Item::new(CommandRef::with_params("file.openRecent", json!({"clear": true})), figcraft_ui_egui::i18n::tr("Clear recent"));
    clear.enabled = !files.is_empty();
    rows.push(clear.into());
    Node::submenu(figcraft_ui_egui::i18n::tr("Open recent"), rows)
}

fn laid_out(fig: &FigApp) -> craft_menu::Layout {
    let name = figcraft_ui_egui::channel::name();
    craft_menu::layout(&bar(fig).0, Target::current(), &LayoutOptions::new(name))
}

/// The desktop's top bar, when this is a Sankasi session; `None` elsewhere (the window keeps its menu).
pub fn install(ctx: &egui::Context, fig: &FigApp) -> Option<NativeMenu> {
    let menu = craft_menu::sankasi::install(ctx, &laid_out(fig).bar, "sankasi-prototype")?;
    figcraft_ui_egui::menus::NATIVE_MENU.store(true, std::sync::atomic::Ordering::Relaxed);
    Some(menu)
}

/// Keep the top bar in step with the app and run what it sends back.
pub fn tick(menu: &mut NativeMenu, fig: &mut FigApp, ctx: &egui::Context) {
    let modal = ctx.memory(|m| m.top_modal_layer().is_some());
    menu.set_gate(craft_menu::Gate::default().modal(modal));
    let (_, key) = bar(fig);
    let _ = menu.sync_with(&key, || laid_out(fig));
    for cmd in menu.take_clicks(ctx) {
        if cmd.id == "file.openRecent" {
            if fig.run_user("file.openRecent", cmd.params.clone()).is_some_and(|r| r.get("index").is_some()) {
                fig.ui.home = false;
            }
        } else {
            figcraft_ui_egui::menus::invoke(fig, &cmd.id);
        }
    }
}
