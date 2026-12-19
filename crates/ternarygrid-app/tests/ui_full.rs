//! Full application walkthrough: the real `TernaryGridApp` runs in a headless
//! egui_kittest harness and is driven like a user would — clicks on buttons,
//! menus and navigator rows, typing in the editor, keyboard shortcuts. Uses
//! the built-in SQLite sample database (always available) and a throw-away
//! configuration directory; no Keychain, no network.

use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use std::sync::Arc;
use std::time::{Duration, Instant};
use ternarygrid_app::app::TernaryGridApp;
use ternarygrid_app::backend::Backend;
use ternarygrid_app::command::AppCommand;
use ternarygrid_app::conn::{ConnectionManager, DirectNet, MemorySecrets};
use ternarygrid_app::keys::Action;
use ternarygrid_app::services::{Services, Settings};
use ternarygrid_app::tabs::sql_editor::SqlEditorTab;
use ternarygrid_app::toasts::ToastKind;

#[path = "support/fake_ai.rs"]
mod fake_ai;

type H = Harness<'static, TernaryGridApp>;

const CMD: Modifiers = Modifiers { alt: false, ctrl: false, shift: false, mac_cmd: true, command: true };

fn harness(dir: &std::path::Path) -> H {
    let mut settings = Settings::default();
    // The update question would cover part of the window.
    settings.updates.check_automatically = Some(false);
    harness_with(dir, settings)
}

fn harness_with(dir: &std::path::Path, settings: Settings) -> H {
    let conns = ConnectionManager::new(ternarygrid_app::driver_registry(), Arc::new(MemorySecrets::default()), Arc::new(DirectNet));
    harness_conns(dir, settings, conns)
}

fn harness_conns(dir: &std::path::Path, mut settings: Settings, conns: ConnectionManager) -> H {
    let backend = Arc::new(Backend::new().unwrap());
    let services = Services::ephemeral(&dir.join("home"));
    settings.general.restore_session = false;
    // The walkthroughs start at the welcome page, not in the first-start setup.
    settings.general.onboarding_done = true;
    let h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).with_max_steps(400).with_step_dt(1.0 / 60.0).build_eframe(move |cc| {
        ternarygrid_app::theme::setup_fonts(&cc.egui_ctx);
        backend.set_context(cc.egui_ctx.clone());
        TernaryGridApp::new(backend, conns, services, settings)
    });
    // After the harness set its own theme, as eframe's start-up does.
    ternarygrid_app::theme::apply_settings(&h.ctx, &h.state().settings);
    h
}

/// Run frames, giving background tasks a moment between them.
fn frames(h: &mut H, n: usize) {
    for _ in 0..n {
        h.step();
        std::thread::sleep(Duration::from_millis(4));
    }
}

fn wait(h: &mut H, what: &str, mut cond: impl FnMut(&mut H) -> bool) {
    let t0 = Instant::now();
    while !cond(h) {
        assert!(t0.elapsed() < Duration::from_secs(20), "timed out waiting for {what}; labels: {:?}", labels(h));
        h.step();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Let a second of simulated time pass, so the next click is not taken as
/// part of a double / triple click.
fn pause(h: &mut H) {
    let t = h.ctx.input(|i| i.time);
    h.input_mut().time = Some(t + 1.0);
    h.step();
}

fn labels(h: &H) -> Vec<String> {
    h.query_all_by_label_contains("").filter_map(|n| n.accesskit_node().label()).collect()
}

fn has(h: &H, label: &str) -> bool {
    h.query_all_by_label_contains(label).next().is_some()
}

/// Whether `n` lies in the chrome at the top of the window (menu bar, toolbar),
/// as drawn in the last frame.
fn in_top_chrome(h: &H, n: &egui_kittest::Node<'_>) -> bool {
    n.rect().center().y < h.state().chrome.top_bottom()
}

/// Whether `n` is in the window's chrome: the top bar or the icon rail (their
/// buttons repeat items found elsewhere: Settings, AI assistant …).
fn on_toolbar(h: &H, n: &egui_kittest::Node<'_>) -> bool {
    in_top_chrome(h, n) || h.state().chrome.rail.is_some_and(|r| r.contains(n.rect().center()))
}

/// Whether `n` lies in the navigator panel.
fn in_nav(h: &H, n: &egui_kittest::Node<'_>) -> bool {
    h.state().chrome.nav.is_some_and(|r| r.contains(n.rect().center()))
}

/// Click the first widget whose label contains `label`, one outside the
/// main toolbar when there is one (its labels repeat menu items: Export, Connection …).
fn click(h: &mut H, label: &str) {
    pause(h);
    {
        let Some(n) = h.query_all_by_label_contains(label).find(|n| !on_toolbar(h, n)).or_else(|| h.query_all_by_label_contains(label).next()) else {
            panic!("no widget labelled {label:?}; labels: {:?}", labels(h));
        };
        n.click();
    }
    frames(h, 2);
}

/// Fails on any error toast since the last check.
fn no_errors(h: &mut H, step: &str) {
    let errors: Vec<String> =
        h.state_mut().toasts.take_log().into_iter().filter(|t| t.kind == ToastKind::Error).map(|t| format!("{}: {}", t.title, t.detail.unwrap_or_default())).collect();
    assert!(errors.is_empty(), "{step}: {errors:#?}");
}

/// Click into the (first visible) SQL editor text.
fn click_editor(h: &mut H) {
    {
        let n = h.query_all_by_role(egui::accesskit::Role::MultilineTextInput).next().expect("an editor");
        n.click();
    }
    frames(h, 2);
}

fn focus_tab(h: &mut H, title: &str) {
    if let Some(path) = h.state().dock.find_tab_from(|t| t.view.title() == title) {
        let _ = h.state_mut().dock.set_active_tab(path);
        h.state_mut().dock.set_focused_node_and_surface(path.node_path());
        h.step();
    }
}

fn tab_titles(h: &H) -> Vec<String> {
    h.state().dock.iter_all_tabs().map(|(_, t)| t.view.title()).collect()
}

fn focused_editor(h: &mut H) -> &mut SqlEditorTab {
    let (_, tab) = h.state_mut().dock.find_active_focused().expect("a focused tab");
    tab.view.as_any_mut().downcast_mut::<SqlEditorTab>().expect("the focused tab is a SQL editor")
}

struct Dir(std::path::PathBuf, #[allow(dead_code)] std::sync::MutexGuard<'static, ()>);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The walkthroughs share process-wide state (environment): one at a time.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn setup() -> (Dir, H, String) {
    let guard = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let dir = Dir(std::env::temp_dir().join(format!("ternarygrid-ui-{}", uuid::Uuid::new_v4().simple())), guard);
    std::fs::create_dir_all(dir.0.join("Downloads")).unwrap();
    // Exports and backups go to ~/Downloads by default: never the real one.
    // SAFETY: the walkthroughs run one at a time (SERIAL) and nothing else
    // in this test binary reads the environment concurrently.
    // Help › Check for updates… never contacts GitHub from the tests.
    unsafe {
        std::env::set_var("HOME", &dir.0);
        std::env::set_var("USERPROFILE", &dir.0);
        std::env::set_var("TERNARYGRID_UPDATE_URL", "off");
    }
    let mut h = harness(&dir.0);
    frames(&mut h, 3);
    assert!(has(&h, "Create sample database"), "welcome page: {:?}", labels(&h));
    click(&mut h, "Create sample database");
    wait(&mut h, "the sample connection", |h| {
        let app = h.state();
        app.conns.configs().len() == 1 && app.conns.is_connected(&app.conns.configs()[0].id.clone())
    });
    let conn = h.state().conns.configs()[0].id.clone();
    no_errors(&mut h, "sample database");
    (dir, h, conn)
}

#[test]
fn editor_execute_sort_and_edit() {
    let (_dir, mut h, conn) = setup();
    // ⌘] opens an editor on the selected connection.
    h.key_press_modifiers(CMD, Key::CloseBracket);
    frames(&mut h, 3);
    let titles = tab_titles(&h);
    assert_eq!(focused_editor(&mut h).conn.as_deref(), Some(conn.as_str()), "tabs: {titles:?}");
    wait(&mut h, "editor session", |h| focused_editor(h).session_ready());
    h.event(egui::Event::Text("select id, name from customer order by id".into()));
    frames(&mut h, 2);
    assert_eq!(focused_editor(&mut h).text(), "select id, name from customer order by id");
    h.key_press_modifiers(CMD, Key::Enter);
    wait(&mut h, "query result", |h| {
        let e = focused_editor(h);
        !e.is_running() && e.result_count() == 1 && e.result_rows(0).is_some_and(|n| n > 0)
    });
    assert!(!focused_editor(&mut h).result_is_error(0));
    no_errors(&mut h, "execute");
    assert!(has(&h, "Data grid,"), "grid shown: {:?}", labels(&h));

    // A header click selects the column; its sort button sorts: ascending → descending.
    let body = h.query_all_by_label_contains("Data grid,").next().unwrap().rect();
    let header = egui::pos2(body.left() + 12.0, body.top() - 8.0);
    h.event(egui::Event::PointerMoved(header));
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton { pos: header, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
    }
    frames(&mut h, 4);
    assert!(has(&h, "Sort ascending: id"), "the header click did not sort: {:?}", labels(&h));
    for label in ["Sort ascending: id", "Sort descending: id"] {
        h.event(egui::Event::PointerMoved(header));
        frames(&mut h, 2);
        h.query_all_by_label(label).next().unwrap_or_else(|| panic!("{label}: {:?}", labels(&h))).click();
        frames(&mut h, 4);
        std::thread::sleep(Duration::from_millis(400));
        frames(&mut h, 4);
    }
    assert!(has(&h, "Clear sorting: id"), "sorted descending: {:?}", labels(&h));
    no_errors(&mut h, "sort");

    // Back to the editor: format, explain, script execution.
    click_editor(&mut h);
    h.key_press_modifiers(CMD | Modifiers::SHIFT, Key::F);
    frames(&mut h, 3);
    let text = focused_editor(&mut h).text().to_string();
    assert!(text.to_lowercase().contains("order by"), "{text}");
    h.key_press_modifiers(CMD | Modifiers::SHIFT, Key::E);
    wait(&mut h, "explain plan", |h| {
        let e = focused_editor(h);
        !e.is_running() && (0..e.result_count()).any(|i| e.result_is_plan(i))
    });
    no_errors(&mut h, "explain");
}

/// A navigator row (the navigator is the left panel).
fn nav_row<'a>(h: &'a H, label: &'a str) -> Option<egui_kittest::Node<'a>> {
    h.query_all_by_label(label).find(|n| in_nav(h, n))
}

fn nav_double_click(h: &mut H, label: &str) {
    pause(h);
    {
        let n = nav_row(h, label).unwrap_or_else(|| panic!("no navigator row {label:?}; labels: {:?}", labels(h)));
        n.click();
        n.click();
    }
    frames(h, 3);
}

fn label_set(h: &H) -> std::collections::BTreeSet<String> {
    labels(h).into_iter().collect()
}

/// Opens a context menu / menu with `open`, returns the labels it added.
fn menu_items(h: &mut H, open: &dyn Fn(&mut H)) -> Vec<String> {
    let before = label_set(h);
    pause(h);
    open(h);
    frames(h, 2);
    let items: Vec<String> = labels(h).into_iter().filter(|l| !before.contains(l) && !l.trim().is_empty()).collect();
    h.key_press(Key::Escape);
    frames(h, 2);
    items
}

/// Click every item of a (context) menu once, reopening it for each item;
/// sub-menus are walked one level deep. Dialogs that open are closed again.
fn sweep_menu(h: &mut H, name: &str, open: &dyn Fn(&mut H), skip: &[&str]) -> usize {
    let items = menu_items(h, open);
    assert!(!items.is_empty(), "{name}: the menu has items");
    let mut clicked = 0;
    for item in items {
        if skip.iter().any(|s| item.contains(s)) {
            continue;
        }
        pause(h);
        open(h);
        frames(h, 2);
        let before = label_set(h);
        let node = h.query_all_by_label(&item).last().unwrap_or_else(|| panic!("{name}: {item} gone"));
        node.click();
        frames(h, 3);
        // A sub-menu: new items appeared and the menu is still open.
        let sub: Vec<String> = labels(h).into_iter().filter(|l| !before.contains(l) && !l.trim().is_empty()).collect();
        let is_submenu = item.contains('⏵') || item.contains(egui_phosphor::regular::CARET_RIGHT);
        if is_submenu && !sub.is_empty() {
            h.key_press(Key::Escape);
            frames(h, 2);
            for s in sub {
                if skip.iter().any(|k| s.contains(k)) {
                    continue;
                }
                pause(h);
                open(h);
                frames(h, 2);
                let n = h.query_all_by_label(&item).last().unwrap_or_else(|| panic!("{name}: {item} gone"));
                n.click();
                frames(h, 3);
                let n = h.query_all_by_label(&s).last().unwrap_or_else(|| panic!("{name}: {item} › {s} gone"));
                n.click();
                settle(h, &format!("{name} › {item} › {s}"));
                clicked += 1;
            }
            h.key_press(Key::Escape);
            frames(h, 2);
        } else {
            settle(h, &format!("{name} › {item}"));
            clicked += 1;
        }
    }
    clicked
}

/// Let the clicked thing run, fail on error toasts, close dialogs.
fn settle(h: &mut H, step: &str) {
    frames(h, 6);
    let t0 = Instant::now();
    while h.state().ops.running() > 0 && t0.elapsed() < Duration::from_secs(10) {
        frames(h, 2);
    }
    frames(h, 4);
    eprintln!("ok: {step}");
    no_errors(h, step);
    h.key_press(Key::Escape);
    h.state_mut().dialogs = Default::default();
    h.state_mut().tip = None;
    h.state_mut().pending_tx.open = false;
    let popups: Vec<u64> = h.state().popups.iter().map(|t| t.id).collect();
    for id in popups {
        h.state_mut().close_tab(id);
    }
    frames(h, 1);
}

fn sample_db(h: &H, conn: &str) -> std::path::PathBuf {
    h.state().conns.config(conn).and_then(|c| c.file_path.clone()).expect("sample path").into()
}

fn query_one(path: &std::path::Path, sql: &str) -> String {
    let backend = Backend::new().unwrap();
    let mut c = ternarygrid_core::config::ConnectionConfig::new(ternarygrid_core::DbKind::Sqlite, "check");
    c.file_path = Some(path.display().to_string());
    let d = ternarygrid_driver_sqlite::SqliteDriver::new();
    let mut s = backend.block_on(ternarygrid_core::Driver::connect(&d, &ternarygrid_core::ConnectParams::from_config(&c, None))).unwrap();
    let v = backend.block_on(ternarygrid_core::driver::query_scalar(s.as_mut(), sql, &[])).unwrap();
    v.to_text().into_owned()
}

#[test]
fn navigator_data_editing_and_context_menus() {
    let (_dir, mut h, conn) = setup();
    let db = sample_db(&h, &conn);
    wait(&mut h, "Tables folder", |h| nav_row(h, "Tables").is_some());
    nav_double_click(&mut h, "Tables");
    wait(&mut h, "customer table", |h| nav_row(h, "customer").is_some());
    nav_double_click(&mut h, "customer");
    wait(&mut h, "customer data", |h| has(h, "Data grid,") && !has(h, "Data grid, 0 rows"));
    no_errors(&mut h, "open table data");

    // Edit the second cell of the first row, save with ⌘S.
    let body = h.query_all_by_label_contains("Data grid,").next().unwrap().rect();
    let cell = egui::pos2(body.left() + 12.0, body.top() + 9.0);
    h.event(egui::Event::PointerMoved(cell));
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton { pos: cell, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
    }
    frames(&mut h, 3);
    h.key_press(Key::ArrowRight);
    frames(&mut h, 2);
    let selected = labels(&h).into_iter().find(|l| l.starts_with("Data grid,")).unwrap();
    assert!(selected.contains("selected cell: row 1, name = "), "{selected}");
    h.event(egui::Event::Text("Zed".into()));
    frames(&mut h, 2);
    h.event(egui::Event::Text("ka".into()));
    frames(&mut h, 2);
    h.key_press(Key::Enter);
    frames(&mut h, 2);
    let edited = labels(&h).into_iter().find(|l| l.starts_with("Data grid,")).unwrap();
    assert!(edited.contains("name = Zedka"), "{edited}");
    assert!(h.state().dock.iter_all_tabs().any(|(_, t)| t.view.is_dirty()), "the data tab is dirty");
    h.key_press_modifiers(CMD, Key::S);
    wait(&mut h, "saved", |h| !h.state().dock.iter_all_tabs().any(|(_, t)| t.view.is_dirty()));
    no_errors(&mut h, "save data");
    assert_eq!(query_one(&db, "SELECT COUNT(*) FROM customer WHERE name = 'Zedka'"), "1");
    // Keys typed in the grid (clicked last) are the grid's, not the navigator's.
    let selected = h.state().nav.selected.clone();
    assert!(selected.is_some());
    h.key_press(Key::ArrowDown);
    frames(&mut h, 2);
    assert_eq!(h.state().nav.selected, selected, "the navigator's selection stays");

    // Every navigator context menu, on every kind of node.
    let skip = ["Delete", "Drop", "Disconnect", "Duplicate", "Copy name", "Connect", "Hide in navigator"];
    for node in ["ternarygrid-sample.db", "Tables", "customer", "Views"] {
        let label = node.to_string();
        let open = move |h: &mut H| {
            let n = nav_row(h, &label).unwrap_or_else(|| panic!("no navigator row {label:?}"));
            n.click_secondary();
        };
        let n = sweep_menu(&mut h, node, &open, &skip);
        eprintln!("{node}: {n} items");
    }
    nav_double_click(&mut h, "Views");
    wait(&mut h, "order_total view", |h| nav_row(h, "order_total").is_some());
    let open = |h: &mut H| nav_row(h, "order_total").unwrap().click_secondary();
    sweep_menu(&mut h, "order_total", &open, &skip);
    let titles = tab_titles(&h);
    eprintln!("tabs: {titles:?}");
}

/// The grid's label: "Data grid, N rows, M columns, selected cell: row R, column = value".
fn grid_label(h: &H) -> String {
    labels(h).into_iter().find(|l| l.starts_with("Data grid,")).unwrap_or_default()
}

/// Click (with `modifiers`) the grid cell at `x` on the first row.
fn click_first_row(h: &mut H, x: f32, modifiers: Modifiers) {
    pause(h);
    let body = h.query_all_by_label_contains("Data grid,").next().unwrap().rect();
    let p = egui::pos2(x, body.top() + 9.0);
    // Held during the click (egui does not take them from the click's events).
    h.event(egui::Event::ModifiersChanged(modifiers));
    h.event(egui::Event::PointerMoved(p));
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed, modifiers });
    }
    frames(h, 3);
    h.event(egui::Event::ModifiersChanged(Modifiers::NONE));
}

#[test]
fn foreign_key_navigation_keeps_each_tables_columns() {
    let (_dir, mut h, _conn) = setup();
    wait(&mut h, "Tables folder", |h| nav_row(h, "Tables").is_some());
    nav_double_click(&mut h, "Tables");
    wait(&mut h, "product table", |h| nav_row(h, "product").is_some());
    nav_double_click(&mut h, "product");
    wait(&mut h, "product data", |h| grid_label(h).contains(" rows, 5 columns"));
    // The category_id cell of the first row: Cmd+click goes to its category.
    let left = h.query_all_by_label_contains("Data grid,").next().unwrap().rect().left();
    let x = (0..40)
        .map(|i| left + 12.0 + i as f32 * 20.0)
        .find(|&x| {
            click_first_row(&mut h, x, Modifiers::NONE);
            grid_label(&h).contains("row 1, category_id = ")
        })
        .expect("the category_id column");
    click_first_row(&mut h, x, CMD);
    wait(&mut h, "category data", |h| grid_label(h).contains("1 rows, 2 columns"));
    // Back: product has its own columns, not category's order (id, name) first.
    let back = h.query_all_by_label(egui_phosphor::regular::ARROW_LEFT).next().expect("Back button").rect().center();
    h.event(egui::Event::PointerMoved(back));
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton { pos: back, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
    }
    wait(&mut h, "product data again", |h| grid_label(h).contains(" rows, 5 columns"));
    click_first_row(&mut h, left + 12.0, Modifiers::NONE);
    h.key_press(Key::ArrowRight);
    frames(&mut h, 2);
    assert!(grid_label(&h).contains("row 1, category_id = "), "{}", grid_label(&h));
    no_errors(&mut h, "foreign key navigation");
}

/// A lost connection (red) folds without connecting; unfolding it reconnects.
#[test]
fn a_lost_connection_reconnects_only_when_unfolded() {
    let (_dir, mut h, conn) = setup();
    wait(&mut h, "Tables folder", |h| nav_row(h, "Tables").is_some());
    // The server went away: the connection's session is closed.
    let (backend, main) = (h.state().backend.clone(), h.state().conns.live(&conn).unwrap().main.clone());
    backend.block_on(async move { main.close().await });
    let lost = |h: &H| matches!(h.state().conns.status(&conn), ternarygrid_app::conn::ConnStatus::Lost);
    wait(&mut h, "lost", |h| lost(h));
    nav_double_click(&mut h, "ternarygrid-sample.db");
    frames(&mut h, 20);
    assert!(lost(&h), "folding does not reconnect");
    assert!(nav_row(&h, "Tables").is_none(), "folded");
    nav_double_click(&mut h, "ternarygrid-sample.db");
    wait(&mut h, "reconnected", |h| h.state().conns.is_connected(&conn) && !lost(h));
    wait(&mut h, "unfolded", |h| nav_row(h, "Tables").is_some());
}

/// The connection was dropped (the laptop slept): it connects again by itself
/// and turns green, without unfolding or Reconnect.
#[test]
fn a_dropped_connection_connects_again_by_itself() {
    let (_dir, mut h, conn) = setup();
    wait(&mut h, "Tables folder", |h| nav_row(h, "Tables").is_some());
    let (backend, main) = (h.state().backend.clone(), h.state().conns.live(&conn).unwrap().main.clone());
    let dropped = main.clone();
    backend.block_on(async move { dropped.close_from_server().await });
    assert!(main.is_lost());
    wait(&mut h, "connected again", |h| {
        matches!(h.state().conns.status(&conn), ternarygrid_app::conn::ConnStatus::Connected) && !h.state().conns.live(&conn).unwrap().main.same(&main)
    });
    assert!(nav_row(&h, "Tables").is_some(), "still unfolded");
    // The new session works.
    let main = h.state().conns.live(&conn).unwrap().main.clone();
    assert!(backend.block_on(async move { main.ping().await }).is_ok());
}

/// The status bar tells a lost connection apart from a connected one: red "Connection
/// lost" instead of the server's version in green.
#[test]
fn the_status_bar_tells_a_lost_connection() {
    let (_dir, mut h, conn) = setup();
    wait(&mut h, "Tables folder", |h| nav_row(h, "Tables").is_some());
    assert!(has(&h, "SQLite"), "the server in the status bar: {:?}", labels(&h));
    assert!(!has(&h, "Connection lost"));
    let (backend, main) = (h.state().backend.clone(), h.state().conns.live(&conn).unwrap().main.clone());
    backend.block_on(async move { main.close().await });
    wait(&mut h, "the status bar to say so", |h| has(h, "Connection lost, reconnecting…"));
}

/// The text field on the same row as (to the right of) a label.
fn field_right_of(h: &mut H, label: &str, text: &str) {
    pause(h);
    {
        let l = h.query_all_by_label(label).last().unwrap_or_else(|| panic!("no label {label:?}; labels: {:?}", labels(h)));
        let lr = l.rect();
        let f = h
            .query_all_by_role(egui::accesskit::Role::TextInput)
            .find(|n| n.rect().left() > lr.left() && (n.rect().center().y - lr.center().y).abs() < 12.0)
            .unwrap_or_else(|| panic!("no field next to {label:?}"));
        f.click();
    }
    frames(h, 2);
    h.key_press_modifiers(CMD, Key::A);
    h.event(egui::Event::Text(text.into()));
    frames(h, 2);
}

fn exec_sql(h: &mut H, sql: &str) {
    let conn = h.state().nav.selected.as_ref().and_then(|n| n.connection()).map(str::to_string);
    h.state_mut().push_command(AppCommand::NewSqlEditor { connection: conn, schema: None, text: Some(sql.into()) });
    frames(h, 3);
    wait(h, "editor session", |h| focused_editor(h).session_ready());
    click_editor(h);
    h.key_press_modifiers(Modifiers::ALT, Key::X);
    wait(h, "script", |h| {
        let e = focused_editor(h);
        !e.is_running() && e.stats_len() > 0
    });
    no_errors(h, sql);
}

#[test]
fn menus_actions_commands_and_dialogs() {
    let (dir, mut h, conn) = setup();
    let db = sample_db(&h, &conn);

    // Menu bar: every item of every menu.
    let skip = ["Open script", "Quit", "Import connections", "Disconnect all", "Create sample database"];
    for menu in ["File", "Database", "Tools", "View", "Help"] {
        let open = move |h: &mut H| h.query_all_by_label(menu).next().expect("menu").click();
        let n = sweep_menu(&mut h, menu, &open, &skip);
        eprintln!("{menu}: {n} items");
    }
    // View › Toggle navigator ran an odd number of times? Make sure it is shown.
    if nav_row(&h, "ternarygrid-sample.db").is_none() {
        h.state_mut().push_command(AppCommand::ToggleNavigator);
        frames(&mut h, 3);
    }
    // View › Properties panel too: its labels would be taken for navigator rows.
    h.state_mut().settings.navigator.show_properties = false;

    // Every action, with an editor focused and with a table data tab focused.
    // Quit closes the window; LoadExecutionPlan opens a native file dialog.
    let skip_actions = [Action::Quit, Action::Disconnect, Action::CloseTab, Action::LoadExecutionPlan];
    h.state_mut().nav.select(ternarygrid_app::nav::NavNode::Connection(conn.clone()));
    h.state_mut().push_command(AppCommand::NewSqlEditor { connection: Some(conn.clone()), schema: None, text: Some("select * from product;\nselect 1;".into()) });
    frames(&mut h, 3);
    wait(&mut h, "editor session", |h| focused_editor(h).session_ready());
    for &a in Action::ALL.iter().filter(|a| !skip_actions.contains(a)) {
        let ctx = h.ctx.clone();
        h.state_mut().dispatch_action(&ctx, a);
        settle(&mut h, &format!("editor action {a:?}"));
        // Some actions open other tabs: go back to the editor.
        let eid = h.state().dock.iter_all_tabs().filter(|(_, t)| t.view.as_any().is::<SqlEditorTab>()).map(|(_, t)| t.id).last().unwrap();
        let path = h.state().dock.find_tab_from(|t| t.id == eid).unwrap();
        let _ = h.state_mut().dock.set_active_tab(path);
        h.state_mut().dock.set_focused_node_and_surface(path.node_path());
        frames(&mut h, 2);
    }
    h.state_mut().push_command(AppCommand::OpenObject {
        connection: conn.clone(),
        object: ternarygrid_core::ObjectRef::table(Some("main".into()), "product"),
        page: ternarygrid_app::command::ObjectPage::Data,
    });
    wait(&mut h, "product data", |h| has(h, "Data grid,") && h.state_mut().dock.find_active_focused().is_some_and(|(_, t)| t.view.title() == "product"));
    for &a in Action::ALL.iter().filter(|a| !skip_actions.contains(a)) {
        let ctx = h.ctx.clone();
        h.state_mut().dispatch_action(&ctx, a);
        settle(&mut h, &format!("data action {a:?}"));
        if let Some(path) = h.state().dock.find_tab_from(|t| t.view.title() == "product") {
            let _ = h.state_mut().dock.set_active_tab(path);
            h.state_mut().dock.set_focused_node_and_surface(path.node_path());
        }
        frames(&mut h, 2);
    }

    // Keyboard: command palette, run a command from it.
    pause(&mut h);
    assert!(!has(&h, "Test connection"), "a connection dialog is open after the actions");
    h.key_press_modifiers(CMD | Modifiers::SHIFT, Key::P);
    frames(&mut h, 3);
    assert!(h.state().dialogs.palette_open, "palette open");
    h.event(egui::Event::Text("Query History".into()));
    frames(&mut h, 2);
    h.key_press(Key::Enter);
    frames(&mut h, 4);
    assert!(tab_titles(&h).iter().any(|t| t.contains("history") || t.contains("History")), "{:?}", tab_titles(&h));
    no_errors(&mut h, "palette");
    assert!(!has(&h, "Test connection"), "a connection dialog is open after the palette");

    // Drop a table through the navigator and the confirmation dialog.
    exec_sql(&mut h, "CREATE TABLE zz_drop_me (id INTEGER PRIMARY KEY);");
    h.state_mut().push_command(AppCommand::RefreshMetadata { connection: conn.clone(), object: None, schema: None });
    frames(&mut h, 5);
    if nav_row(&h, "zz_drop_me").is_none() && nav_row(&h, "customer").is_none() {
        nav_double_click(&mut h, "Tables");
    }
    wait(&mut h, "zz_drop_me in the navigator", |h| nav_row(h, "zz_drop_me").is_some());
    pause(&mut h);
    nav_row(&h, "zz_drop_me").unwrap().click_secondary();
    frames(&mut h, 2);
    click(&mut h, "Drop…");
    assert!(has(&h, "Drop object"), "drop dialog: {:?}", labels(&h));
    pause(&mut h);
    // The button names the verb and the object.
    h.query_all_by_label("Drop table").last().unwrap().click();
    wait(&mut h, "dropped", |h| nav_row(h, "zz_drop_me").is_none());
    no_errors(&mut h, "drop");
    assert_eq!(query_one(&db, "SELECT COUNT(*) FROM sqlite_master WHERE name = 'zz_drop_me'"), "0");

    // New SQLite connection through the dialog: test, save and connect.
    let other = dir.0.join("other.db");
    std::fs::write(&other, b"").unwrap();
    pause(&mut h);
    h.query_all_by_label("Database").next().unwrap().click();
    frames(&mut h, 2);
    click(&mut h, "New connection…");
    wait(&mut h, "connection dialog", |h| has(h, "SQLite"));
    // A new window settles its size in its first frames.
    frames(&mut h, 5);
    pause(&mut h);
    h.query_all_by_label_contains("SQLite").last().unwrap().click();
    frames(&mut h, 3);
    field_right_of(&mut h, "Connection name", "Second db");
    field_right_of(&mut h, "Database file", &other.display().to_string());
    click(&mut h, "Test connection");
    wait(&mut h, "test result", |h| has(h, "Connected:"));
    click(&mut h, "Save and connect");
    wait(&mut h, "second connection", |h| {
        let app = h.state();
        app.conns.configs().iter().any(|c| c.name == "Second db" && app.conns.is_connected(&c.id))
    });
    no_errors(&mut h, "new connection");
    assert!(nav_row(&h, "Second db").is_some());

    // Duplicate, then delete the duplicate through the confirmation.
    pause(&mut h);
    nav_row(&h, "Second db").unwrap().click_secondary();
    frames(&mut h, 2);
    click(&mut h, "Duplicate");
    frames(&mut h, 4);
    let n = h.state().conns.configs().len();
    assert_eq!(n, 3, "duplicated: {:?}", h.state().conns.configs().iter().map(|c| c.name.clone()).collect::<Vec<_>>());
    let dup = h.state().conns.configs().iter().find(|c| c.name != "Second db" && c.name.starts_with("Second db")).map(|c| c.name.clone()).expect("the copy");
    pause(&mut h);
    nav_row(&h, &dup).unwrap().click_secondary();
    frames(&mut h, 2);
    click(&mut h, "Delete connection…");
    frames(&mut h, 2);
    let delete_buttons: Vec<String> = labels(&h).into_iter().filter(|l| l.contains("Delete")).collect();
    pause(&mut h);
    h.query_all_by_label_contains("Delete").last().unwrap_or_else(|| panic!("{delete_buttons:?}")).click();
    frames(&mut h, 4);
    assert_eq!(h.state().conns.configs().len(), 2, "deleted the copy");
    no_errors(&mut h, "delete connection");

    // Disconnect all, then connect again from the navigator.
    pause(&mut h);
    h.query_all_by_label("Database").next().unwrap().click();
    frames(&mut h, 2);
    click(&mut h, "Disconnect all");
    frames(&mut h, 4);
    assert!(!h.state().conns.is_connected(&conn));
    pause(&mut h);
    nav_row(&h, "ternarygrid-sample.db").unwrap().click_secondary();
    frames(&mut h, 2);
    click(&mut h, " Connect");
    wait(&mut h, "reconnected", |h| h.state().conns.is_connected(&conn));
    no_errors(&mut h, "reconnect");

    // Unsaved changes ask before quitting.
    h.state_mut().push_command(AppCommand::NewSqlEditor { connection: Some(conn.clone()), schema: None, text: None });
    frames(&mut h, 3);
    click_editor(&mut h);
    h.event(egui::Event::Text("select 42".into()));
    frames(&mut h, 2);
    h.state_mut().push_command(AppCommand::Quit);
    h.step();
    let close = |h: &H| h.output().viewport_output.get(&egui::ViewportId::ROOT).is_some_and(|v| v.commands.contains(&egui::ViewportCommand::Close));
    assert!(close(&h), "Quit asks the window to close");
    // The platform answers with a close request: TernaryGrid cancels it and asks.
    h.input_mut().viewports.entry(egui::ViewportId::ROOT).or_default().events.push(egui::ViewportEvent::Close);
    h.step();
    let cancelled = h.output().viewport_output.get(&egui::ViewportId::ROOT).is_some_and(|v| v.commands.contains(&egui::ViewportCommand::CancelClose));
    assert!(cancelled, "close cancelled while a tab is dirty");
    frames(&mut h, 2);
    assert!(has(&h, "Quit TernaryGrid") && has(&h, "Quit without saving"), "quit confirmation: {:?}", labels(&h));
    no_errors(&mut h, "quit");
}

/// Click the combo box on the row of `label`, then the option `option`.
#[allow(dead_code)]
fn combo_pick(h: &mut H, label: &str, option: &str) {
    pause(h);
    {
        let l = h.query_all_by_label(label).last().unwrap_or_else(|| panic!("no label {label:?}; labels: {:?}", labels(h)));
        let lr = l.rect();
        let c = h
            .query_all_by_role(egui::accesskit::Role::ComboBox)
            .find(|n| n.rect().left() > lr.left() && (n.rect().center().y - lr.center().y).abs() < 12.0)
            .unwrap_or_else(|| panic!("no combo box next to {label:?}"));
        c.click();
    }
    frames(h, 3);
    click(h, option);
    frames(h, 3);
}

#[test]
fn settings_grid_menu_and_editor_helpers() {
    let (_dir, mut h, conn) = setup();

    // Settings: every section, then Indonesian and the dark theme.
    h.state_mut().push_command(AppCommand::OpenSettings);
    frames(&mut h, 3);
    for section in [
        "SQL editor",
        "Result sets",
        "Execution",
        "Query history",
        "Navigator",
        "Keyboard shortcuts",
        "Connection types",
        "Network profiles",
        "AI assistant",
        "Security",
        "Accessibility",
        "General",
    ] {
        pause(&mut h);
        // The section's own row (the rail and the top bar have some of the same names).
        let Some(n) = h.query_all_by_label(section).find(|n| !on_toolbar(&h, n)) else {
            panic!("settings section {section:?}; labels: {:?}", labels(&h));
        };
        n.click();
        frames(&mut h, 3);
        no_errors(&mut h, section);
    }
    // The theme is a segmented control.
    pause(&mut h);
    h.query_all_by_label("Dark").find(|n| !on_toolbar(&h, n)).expect("the Dark theme segment").click();
    frames(&mut h, 3);
    assert_eq!(h.ctx.theme(), egui::Theme::Dark, "dark theme applied");
    assert!(!has(&h, "Language"), "English only, no language choice: {:?}", labels(&h));
    no_errors(&mut h, "settings");

    // Result grid context menu on a table data tab.
    h.state_mut().push_command(AppCommand::OpenObject {
        connection: conn.clone(),
        object: ternarygrid_core::ObjectRef::table(Some("main".into()), "product"),
        page: ternarygrid_app::command::ObjectPage::Data,
    });
    wait(&mut h, "product data", |h| has(h, "Data grid,") && !has(h, "Data grid, 0 rows"));
    // Its keys are read in the background: the footer's row buttons show once it is editable.
    // (Add row and the other row actions are in the footer's ⋯ menu.)
    wait(&mut h, "product editable", |h| {
        let (_, tab) = h.state_mut().dock.find_active_focused().expect("a focused tab");
        tab.view
            .as_any_mut()
            .downcast_mut::<ternarygrid_app::tabs::object::ObjectEditorTab>()
            .and_then(|o| o.data.as_mut())
            .and_then(|d| d.panel.as_ref())
            .is_some_and(|p| p.model.is_editable())
    });
    let body = h.query_all_by_label_contains("Data grid,").next().unwrap().rect();
    let cell = egui::pos2(body.left() + 40.0, body.top() + 30.0);
    let open = move |h: &mut H| {
        focus_tab(h, "product");
        h.event(egui::Event::PointerMoved(cell));
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton { pos: cell, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        }
    };
    let n = sweep_menu(&mut h, "grid", &open, &["Delete", "Paste", "Save", "Filter by value", "Columns"]);
    eprintln!("grid menu: {n} items");
    let rows_label = |h: &H| labels(h).into_iter().find(|l| l.starts_with("Data grid,")).unwrap_or_default();
    // "Hide column" ran: Columns › Show all brings it back.
    assert!(rows_label(&h).contains("4 columns"), "{}", rows_label(&h));
    pause(&mut h);
    open(&mut h);
    frames(&mut h, 2);
    // The menu's Columns (the object's page tabs have a "Columns" too).
    pause(&mut h);
    h.query_all_by_label_contains("Columns").last().expect("the menu's Columns").click();
    frames(&mut h, 2);
    click(&mut h, "Show all");
    assert!(rows_label(&h).contains("5 columns"), "{}", rows_label(&h));
    // Filter by value, then clear filter and order from the grid toolbar.
    let all = rows_label(&h).split(',').nth(1).unwrap_or_default().to_string();
    pause(&mut h);
    open(&mut h);
    frames(&mut h, 2);
    click(&mut h, "Filter by value");
    // The cell's value (`id = 5`), or for the sweep's new row (its id NULL: Generate UUID is
    // offered on uuid and text columns only) `id IS NULL`.
    let eq = labels(&h)
        .into_iter()
        .find(|l| {
            let l = l.trim_start_matches(egui_phosphor::regular::SQUARE).trim_start();
            l.starts_with("id = ") || l == "id IS NULL"
        })
        .unwrap_or_else(|| panic!("{:?}", labels(&h)));
    click(&mut h, &eq);
    // The menu sweep left pending edits: reloading asks first, and discarding them
    // drops the new row the filter may name.
    let discarded = has(&h, "Discard and reload");
    let mut all = all;
    if discarded {
        click(&mut h, "Discard and reload");
    }
    wait(&mut h, "filtered", |h| rows_label(h).starts_with("Data grid, 1 rows") || (discarded && rows_label(h).starts_with("Data grid, 0 rows")));
    no_errors(&mut h, "filter by value");
    // The filter bar's ⋯ menu has Clear filter and order.
    click(&mut h, "Filter options");
    click(&mut h, "Clear filter and order");
    wait(&mut h, "filter cleared", |h| {
        let n = rows_label(h).split(',').nth(1).unwrap_or_default().to_string();
        if discarded { n.trim().split(' ').next().and_then(|c| c.parse::<usize>().ok()).is_some_and(|c| c > 1) } else { n == all }
    });
    all = rows_label(&h).split(',').nth(1).unwrap_or_default().to_string();
    no_errors(&mut h, "clear filter");

    // Column menu (▾ in the header): order, disable the order, filters.
    // The "Generated SQL" window of the menu sweep would cover the header.
    if has(&h, "Close window") {
        click(&mut h, "Close window");
    }
    let column_menu = |h: &mut H| {
        pause(h);
        h.query_all_by_label("Column menu: id").next().unwrap_or_else(|| panic!("no ▾ for id: {:?}", labels(h))).click();
        frames(h, 3);
        assert!(has(h, "Order by id ASC"), "column menu: {:?}", labels(h));
    };
    // The id of the first row, through the grid's selected cell.
    let first_id = |h: &mut H| -> String {
        let body = h.query_all_by_label_contains("Data grid,").next().unwrap().rect();
        let p = egui::pos2(body.left() + 20.0, body.top() + 8.0);
        pause(h);
        h.event(egui::Event::PointerMoved(p));
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
        }
        frames(h, 2);
        let l = rows_label(h);
        l.split("id = ").nth(1).map(|v| v.split(',').next().unwrap_or("").trim().to_string()).unwrap_or_default()
    };
    let ascending = first_id(&mut h);
    column_menu(&mut h);
    click(&mut h, "Order by id DESC");
    wait(&mut h, "ordered by id DESC", |h| {
        let id = first_id(h);
        !id.is_empty() && id != ascending
    });
    column_menu(&mut h);
    click(&mut h, "Disable order by id");
    wait(&mut h, "order removed", |h| first_id(h) == ascending);
    column_menu(&mut h);
    let eq = labels(&h)
        .into_iter()
        .find(|l| l.trim_start_matches(egui_phosphor::regular::SQUARE).trim_start().starts_with("id = '"))
        .unwrap_or_else(|| panic!("cell value filters: {:?}", labels(&h)));
    click(&mut h, &eq);
    wait(&mut h, "filtered by the cell value", |h| rows_label(h).starts_with("Data grid, 1 rows"));
    column_menu(&mut h);
    click(&mut h, "Remove all filters and orderings");
    wait(&mut h, "filters removed", |h| rows_label(h).split(',').nth(1).unwrap_or_default() == all);
    // Custom: the condition goes into the filter box for the value.
    column_menu(&mut h);
    click(&mut h, "id > …");
    let filter = h.query_all_by_role(egui::accesskit::Role::TextInput).filter_map(|n| n.accesskit_node().value()).find(|v| v.contains("id") && v.trim_end().ends_with('>'));
    assert!(filter.is_some(), "filter box: {:?}", h.query_all_by_role(egui::accesskit::Role::TextInput).filter_map(|n| n.accesskit_node().value()).collect::<Vec<_>>());
    settle(&mut h, "column menu");

    // Tab: the selected row as a record (column → value), Tab again: the grid.
    let _ = first_id(&mut h);
    h.key_press(Key::Tab);
    frames(&mut h, 3);
    wait(&mut h, "record view", |h| has(h, "Record view, row 1 of"));
    assert!(!has(&h, "Data grid,"), "the grid is replaced by the record view");
    assert!(h.query_all_by_label("name").next().is_some() && h.query_all_by_label("price").next().is_some(), "{:?}", labels(&h));
    h.key_press(Key::ArrowRight);
    frames(&mut h, 2);
    assert!(has(&h, "Record view, row 2 of"), "→ shows the next row: {:?}", labels(&h));
    h.key_press(Key::Tab);
    frames(&mut h, 3);
    wait(&mut h, "grid again", |h| has(h, "Data grid,"));
    // Several rows selected: side by side, one column per row.
    h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowDown);
    h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowDown);
    frames(&mut h, 2);
    h.key_press(Key::Tab);
    frames(&mut h, 3);
    wait(&mut h, "rows side by side", |h| has(h, "Record view, 3 rows"));
    // The record view renders directly without its former top filter/row-navigation bar.
    assert!(!has(&h, "Hide empty"), "record view top bar removed");
    assert!(!has(&h, "Filter columns"), "record view top bar removed");
    // Drag a column border: wider; double-click it: fitted to the values.
    let handle = |h: &H| h.query_all_by_label_contains("Resize Row #").next().map(|n| n.rect()).unwrap_or_else(|| panic!("{:?}", labels(h)));
    let start = handle(&h).center();
    pause(&mut h);
    h.event(egui::Event::PointerMoved(start));
    h.event(egui::Event::PointerButton { pos: start, button: egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    frames(&mut h, 1);
    for dx in [20.0, 40.0, 80.0] {
        h.event(egui::Event::PointerMoved(egui::pos2(start.x + dx, start.y)));
        frames(&mut h, 1);
    }
    h.event(egui::Event::PointerButton { pos: egui::pos2(start.x + 80.0, start.y), button: egui::PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    frames(&mut h, 2);
    let dragged = handle(&h).center().x;
    assert!((dragged - start.x - 80.0).abs() < 6.0, "dragged from {} to {dragged}", start.x);
    pause(&mut h);
    for _ in 0..2 {
        let p = handle(&h).center();
        h.event(egui::Event::PointerMoved(p));
        h.event(egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
        h.event(egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
        frames(&mut h, 1);
    }
    frames(&mut h, 2);
    assert!((handle(&h).center().x - dragged).abs() > 6.0, "double-click fits the column");
    h.key_press(Key::Tab);
    frames(&mut h, 3);
    wait(&mut h, "grid after the rows", |h| has(h, "Data grid,"));
    settle(&mut h, "record view");

    // Editor helpers: autocomplete, parameters, find, comment toggling.
    h.state_mut().push_command(AppCommand::NewSqlEditor { connection: Some(conn.clone()), schema: None, text: None });
    frames(&mut h, 3);
    wait(&mut h, "editor session", |h| focused_editor(h).session_ready());
    click_editor(&mut h);
    h.event(egui::Event::Text("select * from cust".into()));
    frames(&mut h, 2);
    h.key_press_modifiers(Modifiers::CTRL, Key::Space);
    wait(&mut h, "completion popup", |h| h.query_all_by_label("customer").any(|n| !in_nav(h, &n)));
    h.key_press(Key::Enter);
    frames(&mut h, 3);
    assert!(focused_editor(&mut h).text().contains("customer"), "{}", focused_editor(&mut h).text());
    let ctx = h.ctx.clone();
    focused_editor(&mut h).set_text(&ctx, "select * from customer where id = :id");
    frames(&mut h, 2);
    click_editor(&mut h);
    h.key_press_modifiers(CMD, Key::Enter);
    wait(&mut h, "parameter prompt", |h| focused_editor(h).pending_params().is_some());
    assert!(has(&h, "id"), "parameter dialog shown");
    // The value field has the focus: type and press Enter.
    h.event(egui::Event::Text("1".into()));
    frames(&mut h, 2);
    h.key_press(Key::Enter);
    wait(&mut h, "parameterised result", |h| {
        let e = focused_editor(h);
        !e.is_running() && e.result_count() == 1 && e.result_rows(0) == Some(1)
    });
    no_errors(&mut h, "parameters");
    click_editor(&mut h);
    h.key_press_modifiers(CMD, Key::Slash);
    frames(&mut h, 2);
    assert!(focused_editor(&mut h).text().starts_with("--"), "{}", focused_editor(&mut h).text());
    h.key_press_modifiers(CMD, Key::F);
    frames(&mut h, 3);
    assert!(has(&h, "Aa") && has(&h, ".*"), "find bar: {:?}", labels(&h));
    no_errors(&mut h, "editor helpers");
}

/// Text field by its hint text.
fn field_with_hint(h: &mut H, hint: &str, text: &str) {
    pause(h);
    {
        let f = h
            .query_all_by_role(egui::accesskit::Role::TextInput)
            .find(|n| n.accesskit_node().placeholder().is_some_and(|p| p.contains(hint)))
            .unwrap_or_else(|| panic!("no field with hint {hint:?}"));
        f.click();
    }
    frames(h, 2);
    h.key_press_modifiers(CMD, Key::A);
    h.event(egui::Event::Text(text.into()));
    frames(h, 2);
}

fn wait_file(h: &mut H, dir: &std::path::Path, what: &str, pred: impl Fn(&str) -> bool) -> std::path::PathBuf {
    let mut found = None;
    wait(h, what, |_| {
        found = std::fs::read_dir(dir)
            .ok()
            .and_then(|d| d.flatten().map(|e| e.path()).find(|p| p.file_name().is_some_and(|n| pred(&n.to_string_lossy())) && p.metadata().is_ok_and(|m| m.len() > 0)));
        found.is_some()
    });
    found.unwrap()
}

/// The label of the navigator menu's Tools submenu (its text and the chevron after it).
const TOOLS: &str = concat!("Tools ", "\u{E13A}");

fn nav_menu(h: &mut H, row: &str, items: &[&str]) {
    pause(h);
    nav_row(h, row).unwrap_or_else(|| panic!("no navigator row {row:?}")).click_secondary();
    frames(h, 2);
    for item in items {
        click(h, item);
    }
    frames(h, 4);
}

#[test]
fn tool_tabs_run() {
    let (dir, mut h, conn) = setup();
    let db = sample_db(&h, &conn);
    let downloads = dir.0.join("Downloads");
    nav_double_click(&mut h, "Tables");
    wait(&mut h, "tables", |h| nav_row(h, "customer").is_some());

    // Export the customer table to CSV (default format) in ~/Downloads.
    nav_menu(&mut h, "customer", &["Export data"]);
    // A pop-up window, not a tab, that keeps its size and fits the window.
    assert_eq!(h.state().popups.len(), 1);
    assert!(!tab_titles(&h).iter().any(|t| t.starts_with("Export")), "{:?}", tab_titles(&h));
    let popup_rect = |h: &H| h.ctx.memory(|m| m.area_rect(egui::Id::new(("ternarygrid_popup", h.state().popups[0].id)))).expect("pop-up drawn");
    let r0 = popup_rect(&h);
    frames(&mut h, 10);
    assert_eq!(popup_rect(&h), r0, "the pop-up keeps its size");
    let screen = h.ctx.content_rect();
    assert!(screen.contains_rect(r0), "{r0:?} inside {screen:?}");
    // The window's close button (× in its header) closes it; opening export again shows a new one.
    pause(&mut h);
    h.query_all_by_label("Close").find(|n| r0.contains(n.rect().center())).expect("the pop-up's ×").click();
    frames(&mut h, 2);
    assert!(h.state().popups.is_empty());
    nav_menu(&mut h, "customer", &["Export data"]);
    assert_eq!(h.state().popups.len(), 1);
    // The defaults: Next to the last page, which runs it.
    assert!(!has(&h, "Run export"), "run on the last page only");
    for _ in 0..3 {
        click(&mut h, "Next");
    }
    click(&mut h, "Run export");
    // Named database (SQLite: the file) _ table _ date _ time.
    let date = chrono::Local::now().format("%Y%m%d").to_string();
    let csv = wait_file(&mut h, &downloads, "export file", |n| n.starts_with(&format!("ternarygrid-sample_customer_{date}_")) && n.ends_with(".csv"));
    let lines = std::fs::read_to_string(&csv).unwrap().lines().count();
    assert!(lines > 10, "{} has {lines} lines", csv.display());
    // Done: the pop-up closes by itself; the toast names the file and offers the Finder.
    wait(&mut h, "export pop-up closed", |h| h.state().popups.is_empty());
    let toasts = h.state_mut().toasts.take_log();
    assert!(toasts.iter().any(|t| t.reveal.as_deref() == Some(csv.as_path())), "{:?}", toasts.iter().map(|t| &t.title).collect::<Vec<_>>());
    settle(&mut h, "export");

    // Backup of the SQLite database (with the sqlite3 tool, which Windows lacks).
    if std::process::Command::new("sqlite3").arg("-version").output().is_ok() {
        nav_menu(&mut h, "ternarygrid-sample.db", &[TOOLS, "Backup"]);
        click(&mut h, "Start backup");
        let backup = wait_file(&mut h, &dir.0, "backup file", |n| n.starts_with("ternarygrid-sample") && n.ends_with(".sql"));
        let dump = std::fs::read_to_string(&backup).unwrap();
        assert!(dump.contains("CREATE TABLE customer") && dump.contains("INSERT INTO"), "{}", &dump[..dump.len().min(400)]);
        wait(&mut h, "backup pop-up closed", |h| h.state().popups.is_empty());
        settle(&mut h, "backup");
    }

    // Maintenance (the default operation) on customer.
    nav_menu(&mut h, "customer", &["Maintenance"]);
    click(&mut h, "Run");
    settle(&mut h, "maintenance");

    // Mock data: 'Generate' asks, then inserts.
    let before: i64 = query_one(&db, "SELECT COUNT(*) FROM category").parse().unwrap();
    nav_menu(&mut h, "category", &["Generate mock data"]);
    click(&mut h, "Generate");
    if has(&h, "Delete and generate") || h.query_all_by_label_contains("Generate").count() > 1 {
        pause(&mut h);
        h.query_all_by_label_contains("Generate").last().unwrap().click();
        frames(&mut h, 3);
    }
    wait(&mut h, "mock rows", |_| query_one(&db, "SELECT COUNT(*) FROM category").parse::<i64>().unwrap() > before);
    settle(&mut h, "mock data");

    // Metadata search.
    nav_menu(&mut h, "ternarygrid-sample.db", &[TOOLS, "Search metadata"]);
    field_with_hint(&mut h, "Name or pattern", "cust*");
    click(&mut h, "Search");
    wait(&mut h, "search results", |h| h.query_all_by_label_contains("customer").count() > 2);
    settle(&mut h, "search");

    // Data and schema compare of the database with itself: no differences.
    nav_menu(&mut h, "customer", &["Compare data"]);
    click(&mut h, "Compare");
    settle(&mut h, "data compare");
    nav_menu(&mut h, "Tables", &["Compare schema"]);
    click(&mut h, "Compare");
    settle(&mut h, "schema compare");

    // Table designer: a new table with one column.
    nav_menu(&mut h, "Tables", &["Create table"]);
    frames(&mut h, 3);
    field_with_hint(&mut h, "table name", "zz_designed");
    // The designer starts with an "id INTEGER" primary key column: rename it.
    pause(&mut h);
    {
        let name = h.query_all_by_role(egui::accesskit::Role::TextInput).find(|n| n.value().as_deref() == Some("id")).expect("column name field");
        name.click();
    }
    frames(&mut h, 2);
    h.key_press_modifiers(CMD, Key::A);
    h.event(egui::Event::Text("code".into()));
    frames(&mut h, 2);
    click(&mut h, "Create table…");
    // The confirmation's button is named after what it does.
    assert!(h.query_all_by_label("Create table").next().is_some(), "designer confirmation: {:?}", labels(&h));
    pause(&mut h);
    h.query_all_by_label("Create table").last().unwrap().click();
    wait(&mut h, "table created", |_| query_one(&db, "SELECT COUNT(*) FROM sqlite_master WHERE name = 'zz_designed'") == "1");
    settle(&mut h, "table designer");
    let ddl = query_one(&db, "SELECT sql FROM sqlite_master WHERE name = 'zz_designed'");
    assert!(ddl.contains("code"), "{ddl}");
}

#[test]
fn themes_whats_new_and_updates() {
    let guard = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let dir = Dir(std::env::temp_dir().join(format!("ternarygrid-ui-{}", uuid::Uuid::new_v4().simple())), guard);
    // An existing installation: a settings file from an older version.
    let paths = ternarygrid_config::AppPaths::with_root(dir.0.join("home"));
    paths.ensure_dirs().unwrap();
    std::fs::write(paths.settings_file(), "{}").unwrap();
    let mut settings = Settings::default();
    settings.general.theme = ternarygrid_config::settings::Theme::Light;
    let mut h = harness_with(&dir.0, settings);
    frames(&mut h, 3);
    let version = ternarygrid_app::updates::current_version();

    // "What's new" for this version, then the one-time question.
    assert!(has(&h, &format!("What's new in TernaryGrid {version}")), "{:?}", labels(&h));
    assert_eq!(h.state().settings.updates.last_seen_version.as_deref(), Some(version));
    assert!(!has(&h, "Check for updates automatically?"), "one popup at a time");
    // egui centres a modal with the size of the previous frame: let the
    // long notes settle before clicking.
    frames(&mut h, 8);
    click(&mut h, "Continue");
    assert!(!has(&h, "What's new in TernaryGrid"));
    assert!(has(&h, "Check for updates automatically?"), "{:?}", labels(&h));
    click(&mut h, "Don't check");
    assert_eq!(h.state().settings.updates.check_automatically, Some(false));
    assert!(!has(&h, "Check for updates automatically?"));
    // Help › What's new shows the notes again.
    pause(&mut h);
    h.query_all_by_label("Help").next().unwrap().click();
    frames(&mut h, 2);
    click(&mut h, "What's new");
    assert!(has(&h, &format!("What's new in TernaryGrid {version}")));
    h.key_press(Key::Escape);
    frames(&mut h, 2);
    assert!(!has(&h, "What's new in TernaryGrid"));

    // Themes: View › Theme, the status bar button, the command palette.
    assert_eq!(h.ctx.theme(), egui::Theme::Light);
    pause(&mut h);
    h.query_all_by_label("View").next().unwrap().click();
    frames(&mut h, 2);
    click(&mut h, "Theme");
    click(&mut h, "Dark");
    assert_eq!(h.ctx.theme(), egui::Theme::Dark);
    assert_eq!(h.state().settings.general.theme, ternarygrid_config::settings::Theme::Dark);
    pause(&mut h);
    h.key_press(Key::Escape);
    frames(&mut h, 2);
    click(&mut h, "Switch to the light theme");
    assert_eq!(h.ctx.theme(), egui::Theme::Light);
    click(&mut h, "Switch to the dark theme");
    assert_eq!(h.ctx.theme(), egui::Theme::Dark);
    pause(&mut h);
    h.key_press_modifiers(CMD | Modifiers::SHIFT, Key::P);
    frames(&mut h, 3);
    h.event(egui::Event::Text("Toggle Light".into()));
    frames(&mut h, 2);
    h.key_press(Key::Enter);
    frames(&mut h, 3);
    assert_eq!(h.ctx.theme(), egui::Theme::Light);
    // The choice is saved.
    let saved = ternarygrid_config::settings::load(&paths);
    assert_eq!(saved.general.theme, ternarygrid_config::settings::Theme::Light);

    // A newer release: skip it, be reminded later, download.
    let release = ternarygrid_app::updates::Release {
        version: "99.0.0".into(),
        url: "https://github.com/ilhamnadhif/ternarygrid/releases/tag/v99.0.0".into(),
        download_url: Some("https://github.com/ilhamnadhif/ternarygrid/releases/download/v99.0.0/TernaryGrid-99.0.0.dmg".into()),
        notes: "### New\n- Everything".into(),
        ..Default::default()
    };
    h.state_mut().updates.available = Some(release.clone());
    frames(&mut h, 2);
    assert!(has(&h, "A new version of TernaryGrid is available"), "{:?}", labels(&h));
    click(&mut h, "Remind me later");
    assert!(!has(&h, "A new version of TernaryGrid is available"));
    assert_eq!(h.state().settings.updates.skipped_version, None);
    h.state_mut().updates.available = Some(release.clone());
    frames(&mut h, 2);
    click(&mut h, "Skip this version");
    assert_eq!(h.state().settings.updates.skipped_version.as_deref(), Some("99.0.0"));
    h.state_mut().updates.available = Some(release.clone());
    frames(&mut h, 2);
    pause(&mut h);
    h.query_all_by_label_contains("Download").last().unwrap().click();
    let mut opened = None;
    for _ in 0..6 {
        h.step();
        for c in &h.output().platform_output.commands {
            if let egui::OutputCommand::OpenUrl(u) = c {
                opened = Some(u.url.clone());
            }
        }
    }
    assert!(!has(&h, "A new version of TernaryGrid is available"));
    assert_eq!(opened.as_deref(), release.download_url.as_deref());
    // A release found by a later check lights up the toolbar's Update button.
    h.state_mut().updates.found = Some(release.clone());
    frames(&mut h, 2);
    click(&mut h, "Update 99.0.0");
    assert!(has(&h, "Skip this version"), "{:?}", labels(&h));
    // Not installed in /Applications (a test binary): offered as a download.
    assert!(!has(&h, "Install update"));
    click(&mut h, "Remind me later");
    h.state_mut().updates.found = None;
    // Help › Check for updates… (offline in tests) reports the result.
    pause(&mut h);
    h.query_all_by_label("Help").next().unwrap().click();
    frames(&mut h, 2);
    click(&mut h, "Check for updates");
    wait(&mut h, "update check result", |h| !h.state().updates.checking());
    frames(&mut h, 2);
    no_errors(&mut h, "updates");
}

#[test]
fn catalog_folders_in_the_navigator() {
    let (_dir, mut h, _conn) = setup();
    // SQLite: Administer › Settings opens as a table of pragmas.
    wait(&mut h, "Administer group", |h| nav_row(h, "Administer").is_some());
    nav_double_click(&mut h, "Administer");
    wait(&mut h, "Settings folder", |h| nav_row(h, "Settings").is_some());
    nav_double_click(&mut h, "Settings");
    wait(&mut h, "settings table", |h| {
        let e = h
            .state_mut()
            .dock
            .find_active_focused()
            .and_then(|(_, t)| t.view.as_any_mut().downcast_mut::<SqlEditorTab>().map(|e| (e.is_running(), e.result_count(), e.result_rows(0))));
        matches!(e, Some((false, 1, Some(n))) if n > 5)
    });
    no_errors(&mut h, "sqlite settings");
    // Context menu of a folder: View as table, Refresh.
    let n = sweep_menu(&mut h, "Settings", &|h: &mut H| nav_row(h, "Settings").unwrap().click_secondary(), &[]);
    assert_eq!(n, 2);

    // PostgreSQL: Security › Roles › <role> opens the role with its DDL.
    let Ok(url) = std::env::var("TERNARYGRID_TEST_PG") else { return };
    let (mut cfg, password) = ternarygrid_config::parse_connection_url(&url).unwrap();
    cfg.name = "pg-catalog".into();
    let user = cfg.user.clone().unwrap();
    let id = cfg.id.clone();
    {
        let app = h.state_mut();
        app.conns.upsert(cfg);
        let backend = app.backend.clone();
        let creds = ternarygrid_app::conn::Credentials { password: password.clone(), ..Default::default() };
        app.conns.connect(&backend, &id, creds).unwrap();
    }
    wait(&mut h, "pg connected", |h| h.state().conns.is_connected(&id));
    h.state_mut().nav.expand(ternarygrid_app::nav::NavNode::Connection(id.clone()));
    wait(&mut h, "Security group", |h| nav_row(h, "Security").is_some());
    nav_double_click(&mut h, "Security");
    wait(&mut h, "Roles folder", |h| nav_row(h, "Roles").is_some());
    nav_double_click(&mut h, "Roles");
    // The role (the database has the same name: the role row is the last one).
    wait(&mut h, "role row", |h| h.query_all_by_label(&user).filter(|n| in_nav(h, n)).count() >= 2);
    pause(&mut h);
    {
        let n = h.query_all_by_label(&user).rfind(|n| in_nav(&h, n)).unwrap();
        n.click();
        n.click();
    }
    frames(&mut h, 3);
    type RoleTab = (Option<String>, Vec<(String, String)>);
    let role_tab = |h: &mut H| -> Option<RoleTab> {
        h.state_mut()
            .dock
            .iter_all_tabs_mut()
            .find_map(|(_, t)| t.view.as_any_mut().downcast_mut::<ternarygrid_app::tabs::catalog::CatalogObjectTab>().map(|c| (c.ddl_text().map(str::to_string), c.properties())))
    };
    wait(&mut h, "role DDL and properties", |h| role_tab(h).is_some_and(|(ddl, props)| ddl.is_some() && !props.is_empty()));
    let (ddl, props) = role_tab(&mut h).unwrap();
    let ddl = ddl.unwrap();
    assert!(ddl.contains(&format!("CREATE ROLE {user}")) || ddl.contains(&format!("CREATE ROLE \"{user}\"")), "{ddl}");
    assert!(props.iter().any(|(k, _)| k == "can_login"), "{props:?}");
    let titles = tab_titles(&h);
    assert!(titles.iter().any(|t| t == &user), "{titles:?}");
    no_errors(&mut h, "pg role");
}

#[test]
fn editor_commands_from_dbeaver() {
    let (_dir, mut h, conn) = setup();
    h.state_mut().push_command(AppCommand::NewSqlEditor { connection: Some(conn.clone()), schema: None, text: None });
    frames(&mut h, 3);
    wait(&mut h, "editor session", |h| focused_editor(h).session_ready());
    let ctx = h.ctx.clone();
    let script = "select * from customer;\n\nselect id, name   \nfrom product;  \n";
    focused_editor(&mut h).set_text(&ctx, script);
    focused_editor(&mut h).set_cursor(&ctx, 0);
    frames(&mut h, 2);
    click_editor(&mut h);
    focused_editor(&mut h).set_cursor(&ctx, 0);
    frames(&mut h, 1);
    // Next / previous statement (Cmd+Alt+Down / Up).
    h.key_press_modifiers(CMD | Modifiers::ALT, Key::ArrowDown);
    frames(&mut h, 2);
    let second = script.find("select id").unwrap();
    assert_eq!(focused_editor(&mut h).editor_cursor(), second);
    h.key_press_modifiers(CMD | Modifiers::ALT, Key::ArrowUp);
    frames(&mut h, 2);
    assert_eq!(focused_editor(&mut h).editor_cursor(), 0);
    let run = |h: &mut H, a: Action| {
        let ctx = h.ctx.clone();
        h.state_mut().dispatch_action(&ctx, a);
        frames(h, 2);
    };
    // Copy the current statement.
    run(&mut h, Action::CopyStatement);
    // Count rows of the statement under the cursor.
    run(&mut h, Action::SelectRowCount);
    wait(&mut h, "row count", |h| {
        let e = focused_editor(h);
        !e.is_running() && e.result_count() == 1 && e.result_rows(0) == Some(1)
    });
    // Evaluate the selected expression.
    let expr = "select 6 * 7 as answer";
    focused_editor(&mut h).set_text(&ctx, expr);
    focused_editor(&mut h).select_range(&ctx, 7..12);
    run(&mut h, Action::EvaluateExpression);
    wait(&mut h, "evaluated", |h| {
        let e = focused_editor(h);
        !e.is_running() && e.result_count() == 2 && e.result_rows(1) == Some(1)
    });
    // Morph to a delimited list, trim trailing spaces.
    focused_editor(&mut h).set_text(&ctx, "Ani\nBudi\nO'Neil");
    focused_editor(&mut h).select_range(&ctx, 0..15);
    run(&mut h, Action::MorphToDelimited);
    assert_eq!(focused_editor(&mut h).text(), "'Ani', 'Budi', 'O''Neil'");
    focused_editor(&mut h).set_text(&ctx, "select 1   \nfrom t\t\n");
    focused_editor(&mut h).set_cursor(&ctx, 0);
    run(&mut h, Action::TrimTrailingSpaces);
    assert_eq!(focused_editor(&mut h).text(), "select 1\nfrom t\n");
    // Open declaration (F3) on a table name.
    focused_editor(&mut h).set_text(&ctx, "select * from product");
    wait(&mut h, "completion catalog", |h| focused_editor(h).has_catalog());
    focused_editor(&mut h).set_cursor(&ctx, 16);
    run(&mut h, Action::OpenDeclaration);
    frames(&mut h, 3);
    assert!(tab_titles(&h).iter().any(|t| t == "product"), "{:?}", tab_titles(&h));
    // Execution plans: explain, save as JSON, load it back.
    focus_tab(&mut h, "Script-1");
    focused_editor(&mut h).set_text(&ctx, "select * from customer where id > 2");
    focused_editor(&mut h).set_cursor(&ctx, 0);
    let before = focused_editor(&mut h).result_count();
    run(&mut h, Action::ExplainPlan);
    wait(&mut h, "plan", |h| {
        let e = focused_editor(h);
        !e.is_running() && e.result_count() == before + 1 && e.result_is_plan(before)
    });
    let json = focused_editor(&mut h).plan_json(before).expect("plan json");
    assert!(json.contains("\"ternarygrid_plan\"") && json.contains("customer"), "{json}");
    focused_editor(&mut h).load_plan_json(&json).unwrap();
    assert!(focused_editor(&mut h).result_is_plan(before + 1));
    assert!(focused_editor(&mut h).load_plan_json("{\"x\": 1}").is_err());
    // Formatter choices: compact, the statement under the cursor only, an external command.
    {
        use ternarygrid_config::settings::FormatterKind;
        h.state_mut().settings.editor.format.formatter = FormatterKind::Compact;
        h.state_mut().settings.editor.format.statement_only = true;
        focused_editor(&mut h).set_text(&ctx, "select id, name from customer where id > 1 and name like 'A%';\nselect 1;");
        focused_editor(&mut h).set_cursor(&ctx, 0);
        run(&mut h, Action::FormatSql);
        let t = focused_editor(&mut h).text().to_string();
        assert!(t.starts_with("SELECT id, name"), "{t}");
        assert!(t.ends_with("select 1;"), "only the first statement: {t}");
        if cfg!(unix) {
            h.state_mut().settings.editor.format.formatter = FormatterKind::External;
            h.state_mut().settings.editor.format.external_command = "tr a-z A-Z".into();
            h.state_mut().settings.editor.format.statement_only = false;
            focused_editor(&mut h).set_text(&ctx, "select 2 from t;");
            run(&mut h, Action::FormatSql);
            wait(&mut h, "external formatter", |h| focused_editor(h).text() == "SELECT 2 FROM T;");
        }
        h.state_mut().settings.editor.format = Default::default();
    }
    // Folding: collapse all statements, expand them again.
    focus_tab(&mut h, "Script-1");
    focused_editor(&mut h).set_text(&ctx, "select *\nfrom customer;\n\nselect *\nfrom product\nwhere id > 1;\n");
    frames(&mut h, 3);
    assert_eq!(focused_editor(&mut h).fold_regions(), vec![(0, 1), (3, 5)]);
    run(&mut h, Action::CollapseAllFolds);
    frames(&mut h, 2);
    assert_eq!(focused_editor(&mut h).folded_lines(), vec![0, 3]);
    run(&mut h, Action::ExpandAllFolds);
    frames(&mut h, 2);
    assert!(focused_editor(&mut h).folded_lines().is_empty());
    // Results layout toggles between below and right.
    let before = h.state().settings.results.layout;
    run(&mut h, Action::ToggleResultsLayout);
    assert_ne!(h.state().settings.results.layout, before);
    run(&mut h, Action::ToggleResultsLayout);
    assert_eq!(h.state().settings.results.layout, before);
    no_errors(&mut h, "editor commands");
}

/// Navigator › routine › Execute…: a script that calls the routine with
/// parameters, run through the parameter dialog (PostgreSQL).
#[test]
fn execute_routine_script() {
    let Ok(url) = std::env::var("TERNARYGRID_TEST_PG") else { return };
    let (_dir, mut h, _sqlite) = setup();
    let (cfg, password) = ternarygrid_config::parse_connection_url(&url).unwrap();
    let id = cfg.id.clone();
    {
        let app = h.state_mut();
        app.conns.upsert(cfg);
        let backend = app.backend.clone();
        app.conns.connect(&backend, &id, ternarygrid_app::conn::Credentials { password, ..Default::default() }).unwrap();
    }
    wait(&mut h, "pg connected", |h| h.state().conns.is_connected(&id));
    let fname = format!("ternarygrid_add_{}", &uuid::Uuid::new_v4().simple().to_string()[..6]);
    {
        let app = h.state();
        let s = app.conns.live(&id).unwrap().main.clone();
        let sql = format!("CREATE FUNCTION public.{fname}(a integer, b integer) RETURNS integer LANGUAGE sql AS 'SELECT a + b'");
        app.backend.block_on(async move { s.execute_update(&sql, &[]).await }).unwrap();
    }
    let routine = ternarygrid_core::ObjectRef::new(ternarygrid_core::ObjectKind::Function, Some("public".into()), fname.clone()).with_signature("(integer, integer)");
    h.state_mut().push_command(AppCommand::ExecuteRoutine { connection: id.clone(), routine });
    wait(&mut h, "call script", |h| {
        h.state_mut().dock.find_active_focused().and_then(|(_, t)| t.view.as_any().downcast_ref::<SqlEditorTab>().map(|e| e.text().contains(&fname))).unwrap_or(false)
    });
    let text = focused_editor(&mut h).text().to_string();
    assert!(text.contains(&format!("SELECT * FROM public.{fname}(:a, :b);")), "{text}");
    wait(&mut h, "editor session", |h| focused_editor(h).session_ready());
    let ctx = h.ctx.clone();
    let at = text.find("SELECT").unwrap();
    focused_editor(&mut h).set_cursor(&ctx, at);
    click_editor(&mut h);
    focused_editor(&mut h).set_cursor(&ctx, at);
    frames(&mut h, 1);
    h.key_press_modifiers(CMD, Key::Enter);
    wait(&mut h, "parameter prompt", |h| focused_editor(h).pending_params().is_some());
    h.event(egui::Event::Text("2".into()));
    frames(&mut h, 2);
    h.key_press(Key::Tab);
    frames(&mut h, 2);
    h.event(egui::Event::Text("40".into()));
    frames(&mut h, 2);
    h.key_press(Key::Enter);
    wait(&mut h, "result", |h| {
        let e = focused_editor(h);
        !e.is_running() && e.result_count() == 1 && e.result_rows(0) == Some(1) && !e.result_is_error(0)
    });
    assert!(labels(&h).iter().any(|l| l.starts_with("Data grid, 1 rows")), "{:?}", labels(&h));
    no_errors(&mut h, "execute routine");
    {
        let app = h.state();
        let s = app.conns.live(&id).unwrap().main.clone();
        let sql = format!("DROP FUNCTION public.{fname}(integer, integer)");
        app.backend.block_on(async move { s.execute_update(&sql, &[]).await }).unwrap();
    }
}

#[test]
fn navigator_behaviour_from_dbeaver() {
    let (dir, mut h, conn) = setup();
    wait(&mut h, "Tables", |h| nav_row(h, "Tables").is_some());
    nav_double_click(&mut h, "Tables");
    wait(&mut h, "customer", |h| nav_row(h, "customer").is_some());
    // Hide an object, then clear the navigator filter of the folder.
    nav_menu_item(&mut h, "customer", "Hide in navigator");
    wait(&mut h, "customer hidden", |h| nav_row(h, "customer").is_none());
    assert!(h.state().conns.config(&conn).unwrap().filters.tables.exclude.contains(&"customer".to_string()));
    nav_menu_item(&mut h, "Tables", "Clear navigator filter");
    wait(&mut h, "customer back", |h| nav_row(h, "customer").is_some());
    // Column › Create index…: DDL in a new editor.
    {
        let id = conn.clone();
        let table = ternarygrid_core::ObjectRef::table(Some("main".into()), "customer");
        h.state_mut().nav.expand(ternarygrid_app::nav::NavNode::Object { conn: id.clone(), obj: table.clone() });
        h.state_mut().nav.expand(ternarygrid_app::nav::NavNode::ChildFolder { conn: id, parent: table, kind: ternarygrid_core::ObjectKind::Column });
    }
    wait(&mut h, "columns", |h| nav_row(h, "email").is_some());
    nav_menu_item(&mut h, "email", "Create index…");
    wait(&mut h, "index DDL", |h| {
        h.state_mut().dock.find_active_focused().and_then(|(_, t)| t.view.as_any().downcast_ref::<SqlEditorTab>().map(|e| e.text().starts_with("CREATE INDEX"))).unwrap_or(false)
    });
    let ddl = focused_editor(&mut h).text().to_string();
    assert!(ddl.contains("customer") && ddl.contains("email"), "{ddl}");
    // Link with editor: the active tab's table is selected in the navigator.
    h.state_mut().settings.navigator.link_with_editor = true;
    h.state_mut().push_command(AppCommand::OpenObject {
        connection: conn.clone(),
        object: ternarygrid_core::ObjectRef::table(Some("main".into()), "product"),
        page: ternarygrid_app::command::ObjectPage::Data,
    });
    wait(&mut h, "product selected", |h| matches!(&h.state().nav.selected, Some(ternarygrid_app::nav::NavNode::Object { obj, .. }) if obj.name == "product"));
    h.state_mut().settings.navigator.link_with_editor = false;
    // A second connection: order and "Disconnect others".
    let other = dir.0.join("warehouse.db");
    std::fs::write(&other, b"").unwrap();
    h.state_mut().open_path(&other, false);
    wait(&mut h, "second connected", |h| h.state().conns.configs().len() == 2 && h.state().conns.configs().iter().all(|c| h.state().conns.is_connected(&c.id)));
    let names = |h: &H| -> Vec<String> {
        let mut v: Vec<(Option<u32>, String)> = h.state().conns.configs().iter().map(|c| (c.sort_index, c.name.clone())).collect();
        v.sort_by_key(|(i, n)| (i.unwrap_or(u32::MAX), n.to_lowercase()));
        v.into_iter().map(|(_, n)| n).collect()
    };
    assert_eq!(names(&h), vec!["ternarygrid-sample.db", "warehouse.db"]);
    let other_id = h.state().conns.configs().iter().find(|c| c.name == "warehouse.db").unwrap().id.clone();
    h.state_mut().push_command(AppCommand::MoveConnection { id: other_id.clone(), to: ternarygrid_app::command::MovePos::Top });
    frames(&mut h, 2);
    assert_eq!(names(&h), vec!["warehouse.db", "ternarygrid-sample.db"]);
    nav_menu_item(&mut h, "warehouse.db", "Disconnect others");
    wait(&mut h, "sample disconnected", |h| !h.state().conns.is_connected(&conn));
    assert!(h.state().conns.is_connected(&other_id));
    // Projects: create, switch, back.
    {
        let pm = h.state().services.projects.clone().unwrap();
        pm.create("Reports").unwrap();
    }
    h.state_mut().push_command(AppCommand::SetActiveProject("Reports".into()));
    frames(&mut h, 2);
    assert_eq!(h.state().services.projects.as_ref().unwrap().active_name(), "Reports");
    h.state_mut().push_command(AppCommand::SetActiveProject("General".into()));
    frames(&mut h, 2);
    // Open Database Object (Cmd+Shift+D) opens the palette.
    pause(&mut h);
    h.key_press_modifiers(CMD | Modifiers::SHIFT, Key::D);
    frames(&mut h, 2);
    assert!(h.state().dialogs.palette_open);
    h.key_press(Key::Escape);
    frames(&mut h, 2);
    no_errors(&mut h, "navigator behaviour");
}

/// Right-click a navigator row and click a menu item.
fn nav_menu_item(h: &mut H, row: &str, item: &str) {
    pause(h);
    nav_row(h, row).unwrap_or_else(|| panic!("no navigator row {row:?}")).click_secondary();
    frames(h, 2);
    click(h, item);
    frames(h, 3);
}

#[test]
fn workspace_from_dbeaver() {
    let (dir, mut h, conn) = setup();
    let run = |h: &mut H, a: Action| {
        let ctx = h.ctx.clone();
        h.state_mut().dispatch_action(&ctx, a);
        frames(h, 3);
    };
    let name = h.state().conns.config(&conn).unwrap().name.clone();

    // Tip of the day: next tip, turn off the tips on start, close.
    run(&mut h, Action::TipOfTheDay);
    let first = h.state().tip.as_ref().expect("tip window").index;
    assert!(has(&h, ternarygrid_app::tips::TIPS[first]), "{:?}", labels(&h));
    click(&mut h, "Next tip");
    let second = h.state().tip.as_ref().unwrap().index;
    assert_eq!(second, (first + 1) % ternarygrid_app::tips::TIPS.len());
    assert!(has(&h, ternarygrid_app::tips::TIPS[second]));
    click(&mut h, "Show tips on start");
    assert!(!h.state().settings.general.show_tips);
    h.state_mut().settings.general.show_tips = true;
    settle(&mut h, "tip of the day");
    assert!(h.state().tip.is_none());

    // The top bar and the rail.
    // No tab is open: the start page fills the editor area.
    assert_eq!(h.state().dock.iter_all_tabs().count(), 0);
    assert!(has(&h, "Create sample database"));
    // Running, explaining, transactions are the SQL editor's own commands.
    assert!(h.query_all_by_label_contains(egui_phosphor::regular::PLAY).all(|n| !in_top_chrome(&h, &n)), "no Run in the top bar");
    // The search box opens the command palette.
    click(&mut h, "Search or run a command");
    assert!(h.state().dialogs.palette_open, "the search box opens the command palette");
    settle(&mut h, "search box");
    // The rail shows the projects, then the navigator again.
    click(&mut h, "Projects and scripts");
    assert!(has(&h, "Scripts"), "the projects view: {:?}", labels(&h));
    click(&mut h, "Database navigator");
    wait(&mut h, "the navigator", |h| nav_row(h, "Tables").is_some() || has(h, "Database navigator"));
    // A SQL editor: its connection in the top bar, its transaction mode in the status bar, the
    // result in the results' footer.
    h.state_mut().push_command(AppCommand::NewSqlEditor { connection: Some(conn.clone()), schema: None, text: Some("select * from customer".into()) });
    frames(&mut h, 3);
    wait(&mut h, "editor session", |h| focused_editor(h).session_ready());
    let ctx = h.ctx.clone();
    h.state_mut().dispatch_action(&ctx, Action::ExecuteStatement);
    wait(&mut h, "the result", |h| !focused_editor(h).is_running() && focused_editor(h).result_count() > 0);
    frames(&mut h, 2);
    assert!(has(&h, "Auto-commit"), "transaction mode in the status bar: {:?}", labels(&h));
    assert!(labels(&h).iter().any(|l| l.contains(" rows")), "the result in the footer: {:?}", labels(&h));
    settle(&mut h, "top bar, rail and status bar");

    // Production: reading runs without a question, changing data asks.
    {
        let mut cfg = h.state().conns.config(&conn).unwrap().clone();
        cfg.connection_type = "prod".into();
        h.state_mut().conns.upsert(cfg);
    }
    h.state_mut().push_command(AppCommand::NewSqlEditor { connection: Some(conn.clone()), schema: None, text: None });
    frames(&mut h, 3);
    wait(&mut h, "editor session", |h| focused_editor(h).session_ready());
    let ctx = h.ctx.clone();
    focused_editor(&mut h).set_text(&ctx, "select count(*) from customer");
    let run_stmt = |h: &mut H| {
        let ctx = h.ctx.clone();
        h.state_mut().dispatch_action(&ctx, Action::ExecuteStatement);
        frames(h, 3);
    };
    run_stmt(&mut h);
    assert!(focused_editor(&mut h).pending_confirmation().is_none(), "no question for a SELECT on production");
    wait(&mut h, "select result", |h| !focused_editor(h).is_running() && focused_editor(h).result_count() == 1);
    focused_editor(&mut h).set_text(&ctx, "update customer set name = name where id = 1");
    run_stmt(&mut h);
    let reasons = focused_editor(&mut h).pending_confirmation().expect("a question before changing data");
    assert!(reasons.iter().any(|r| r.contains("change data or schema")), "{reasons:?}");
    {
        let mut cfg = h.state().conns.config(&conn).unwrap().clone();
        cfg.connection_type = "dev".into();
        h.state_mut().conns.upsert(cfg);
    }
    settle(&mut h, "production confirmation");

    // Error log: errors of the session, filtered by level.
    ternarygrid_app::applog::push(tracing::Level::ERROR, "ternarygrid::test", "probe failure 42");
    ternarygrid_app::applog::push(tracing::Level::INFO, "ternarygrid::test", "probe info 43");
    run(&mut h, Action::ShowErrorLog);
    wait(&mut h, "error log entry", |h| has(h, "probe failure 42"));
    assert!(!has(&h, "probe info 43"), "info entries are hidden by default");
    {
        let (_, tab) = h.state_mut().dock.find_active_focused().unwrap();
        tab.view.as_any_mut().downcast_mut::<ternarygrid_app::tabs::errorlog::ErrorLogTab>().expect("error log tab").set_level(tracing::Level::INFO);
    }
    frames(&mut h, 2);
    assert!(has(&h, "probe info 43"));

    // Properties panel of the selected navigator object.
    run(&mut h, Action::ToggleProperties);
    assert!(h.state().settings.navigator.show_properties);
    pause(&mut h);
    nav_row(&h, &name).expect("connection row").click();
    frames(&mut h, 3);
    assert!(has(&h, "Database type") && has(&h, "SQLite"), "{:?}", labels(&h));
    wait(&mut h, "Tables", |h| nav_row(h, "Tables").is_some());
    nav_double_click(&mut h, "Tables");
    wait(&mut h, "customer", |h| nav_row(h, "customer").is_some());
    pause(&mut h);
    nav_row(&h, "customer").unwrap().click();
    frames(&mut h, 3);
    assert!(has(&h, "Schema") && h.query_all_by_label("customer").count() >= 2, "{:?}", labels(&h));
    settle(&mut h, "properties panel");

    // Pending transactions: an editor in manual commit mode with an insert.
    h.state_mut().push_command(AppCommand::NewSqlEditor { connection: Some(conn.clone()), schema: None, text: None });
    frames(&mut h, 3);
    wait(&mut h, "editor session", |h| focused_editor(h).session_ready());
    run(&mut h, Action::ToggleAutoCommit);
    let ctx = h.ctx.clone();
    // Reads alone (manual commit opens a transaction for them too) leave nothing to commit:
    // nothing pending in the status bar or in Pending transactions.
    focused_editor(&mut h).set_text(&ctx, "select 1;");
    frames(&mut h, 2);
    run(&mut h, Action::ExecuteStatement);
    wait(&mut h, "a select in manual commit", |h| {
        let e = focused_editor(h);
        !e.is_running() && e.result_count() == 1
    });
    frames(&mut h, 2);
    assert!(ternarygrid_app::pending_tx::collect(&h.state().dock, &h.state().conns).is_empty());
    assert!(has(&h, "Manual commit") && h.query_all_by_label_contains("Manual commit ·").next().is_none(), "{:?}", labels(&h));
    focused_editor(&mut h).set_text(&ctx, "create table tx_probe (id integer);\ninsert into tx_probe values (1);");
    frames(&mut h, 2);
    run(&mut h, Action::ExecuteScript);
    wait(&mut h, "uncommitted insert", |h| {
        let app = h.state();
        !ternarygrid_app::pending_tx::collect(&app.dock, &app.conns).is_empty()
    });
    frames(&mut h, 2);
    assert!(has(&h, "Manual commit · 2 changes pending"), "{:?}", labels(&h));
    run(&mut h, Action::PendingTransactions);
    assert!(has(&h, "Pending transactions") && has(&h, "Commit all"), "{:?}", labels(&h));
    assert!(h.query_all_by_label(&name).count() >= 2, "the connection is listed: {:?}", labels(&h));
    click(&mut h, "Commit all");
    wait(&mut h, "committed", |h| {
        let app = h.state();
        ternarygrid_app::pending_tx::collect(&app.dock, &app.conns).is_empty()
    });
    frames(&mut h, 2);
    assert!(has(&h, "No connection has uncommitted changes."));
    assert_eq!(query_one(&sample_db(&h, &conn), "select count(*) from tx_probe"), "1");
    settle(&mut h, "pending transactions");

    // Collect diagnostic info: a zip in ~/Downloads without identifying data.
    run(&mut h, Action::CollectDiagnostics);
    let zip_path = wait_file(&mut h, &dir.0.join("Downloads"), "diagnostic zip", |n| n.starts_with("ternarygrid-diagnostics-") && n.ends_with(".zip"));
    wait(&mut h, "diagnostics done", |h| !h.state().collecting_diagnostics());
    let mut zip = zip::ZipArchive::new(std::fs::File::open(&zip_path).unwrap()).unwrap();
    let mut all = String::new();
    for i in 0..zip.len() {
        std::io::Read::read_to_string(&mut zip.by_index(i).unwrap(), &mut all).unwrap();
    }
    assert!(all.contains("SQLite") && all.contains("probe failure 42"), "{all}");
    let db_file = sample_db(&h, &conn).display().to_string();
    assert!(!all.contains(&name) && !all.contains(&db_file), "no connection name or file path");
    settle(&mut h, "diagnostics");

    // Reset settings (the update choices are kept).
    h.state_mut().settings.navigator.link_with_editor = true;
    run(&mut h, Action::OpenSettings);
    click(&mut h, "Reset all settings");
    pause(&mut h);
    h.query_all_by_label("Reset").next().expect("confirm button").click();
    frames(&mut h, 3);
    let s = &h.state().settings;
    assert!(!s.navigator.link_with_editor && !s.navigator.show_properties);
    assert_eq!(s.updates.check_automatically, Some(false));
    settle(&mut h, "reset settings");

    // A tip on start of an existing installation.
    let mut settings = Settings::default();
    settings.updates.check_automatically = Some(false);
    settings.updates.last_seen_version = Some(ternarygrid_app::updates::current_version().to_string());
    let mut h2 = harness_with(&dir.0, settings);
    h2.state_mut().existing_install = true;
    frames(&mut h2, 3);
    assert!(h2.state().tip.is_some(), "tip on start");
}

/// The application connected to the PostgreSQL server of `TERNARYGRID_TEST_PG` (none
/// without it), its database row shown: the directory, the harness, the connection's
/// configuration, its password and its current database.
type PgHarness = (Dir, H, ternarygrid_core::ConnectionConfig, Option<ternarygrid_core::Secret>, String);

fn pg_harness(settings: impl FnOnce(&mut Settings)) -> Option<PgHarness> {
    let url = std::env::var("TERNARYGRID_TEST_PG").ok().filter(|u| !u.trim().is_empty())?;
    let guard = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let dir = Dir(std::env::temp_dir().join(format!("ternarygrid-ui-{}", uuid::Uuid::new_v4().simple())), guard);
    std::fs::create_dir_all(&dir.0).unwrap();
    // SAFETY: the walkthroughs run one at a time (SERIAL).
    unsafe {
        std::env::set_var("HOME", &dir.0);
        std::env::set_var("USERPROFILE", &dir.0);
        std::env::set_var("TERNARYGRID_UPDATE_URL", "off");
    }
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let (mut cfg, password) = ternarygrid_config::parse_connection_url(&url).unwrap();
    cfg.name = "pg-test".into();
    cfg.save_password = true;
    let current = cfg.database.clone().unwrap_or_else(|| "postgres".into());
    let secrets = Arc::new(MemorySecrets::default());
    if let Some(pw) = &password {
        ternarygrid_app::conn::SecretSource::set(secrets.as_ref(), &ternarygrid_core::config::secret_key(&cfg.id, ternarygrid_core::config::SecretSlot::Password), pw).unwrap();
    }
    let mut conns = ConnectionManager::new(ternarygrid_app::driver_registry(), secrets, Arc::new(DirectNet));
    let id = cfg.id.clone();
    conns.upsert(cfg.clone());
    let mut s = Settings::default();
    s.updates.check_automatically = Some(false);
    settings(&mut s);
    let mut h = harness_conns(&dir.0, s, conns);
    frames(&mut h, 3);
    h.state_mut().push_command(AppCommand::Connect(id.clone()));
    wait(&mut h, "connected", |h| h.state().conns.is_connected(&id));
    wait(&mut h, "current database", |h| nav_row(h, &current).is_some());
    Some((dir, h, cfg, password, current))
}

/// New database… from the navigator on PostgreSQL (TERNARYGRID_TEST_PG): the
/// dialog, CREATE DATABASE and the new database in the tree.
#[test]
fn create_database_from_the_navigator() {
    let Some((_dir, mut h, cfg, password, current)) = pg_harness(|_| {}) else { return };
    let id = cfg.id.clone();
    // A schema belongs to a database: not on the connection, on the database.
    pause(&mut h);
    nav_row(&h, "pg-test").unwrap().click_secondary();
    frames(&mut h, 2);
    assert!(has(&h, "New database…") && !has(&h, "New schema…"), "connection menu: {:?}", labels(&h));
    h.key_press(Key::Escape);
    frames(&mut h, 2);
    pause(&mut h);
    nav_row(&h, &current).unwrap().click_secondary();
    frames(&mut h, 2);
    assert!(has(&h, "New schema…"), "database menu: {:?}", labels(&h));
    h.key_press(Key::Escape);
    frames(&mut h, 2);
    // Right-click the database: New database…
    let name = format!("ternarygrid_ui_{}", &uuid::Uuid::new_v4().simple().to_string()[..8]);
    pause(&mut h);
    nav_row(&h, &current).unwrap().click_secondary();
    frames(&mut h, 2);
    click(&mut h, "New database…");
    wait(&mut h, "dialog", |h| has(h, "Show all databases in the navigator"));
    frames(&mut h, 2);
    h.event(egui::Event::Text(name.clone()));
    frames(&mut h, 2);
    let preview = |h: &H| {
        h.query_all_by_label_contains("")
            .chain(h.query_all_by_role(egui::accesskit::Role::MultilineTextInput))
            .filter_map(|n| n.accesskit_node().value().or(n.accesskit_node().label()))
            .any(|t| t.contains(&format!("CREATE DATABASE {name}")))
    };
    assert!(preview(&h), "statement preview: {:?}", labels(&h));
    // The dialog keeps its size: the button is where it was a frame ago.
    let label = "Create".to_string();
    frames(&mut h, 2);
    let before = h.query_all_by_label(&label).next().expect("Create button").rect();
    frames(&mut h, 5);
    assert_eq!(h.query_all_by_label(&label).next().unwrap().rect(), before, "the dialog does not grow");
    pause(&mut h);
    h.query_all_by_label(&label).next().expect("Create button").click();
    frames(&mut h, 2);
    // Created, and listed because "Show all databases" was turned on.
    wait(&mut h, "new database in the navigator", |h| nav_row(h, &name).is_some());
    assert!(h.state().conns.config(&id).unwrap().init.show_all_databases);
    no_errors(&mut h, "create database");
    // Clean up on a separate session.
    let backend = Backend::new().unwrap();
    let driver = ternarygrid_app::driver_registry().get(ternarygrid_core::DbKind::Postgres).unwrap();
    let params = ternarygrid_core::ConnectParams::from_config(&cfg, password);
    let mut s = backend.block_on(driver.connect(&params)).unwrap();
    backend
        .block_on(ternarygrid_core::driver::query_all(
            s.as_mut(),
            &format!("SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE datname = '{name}' AND pid <> pg_backend_pid()"),
            &[],
        ))
        .unwrap();
    backend.block_on(ternarygrid_core::driver::execute_update(s.as_mut(), &format!("DROP DATABASE {name}"), &[])).unwrap();
}

/// The size the navigator shows for the table or partition `name` of `schema`, from its listing.
fn listed_size(h: &H, conn: &str, schema: &str, name: &str) -> Option<i64> {
    let meta = &h.state().conns.live(conn)?.meta;
    meta.objects
        .values()
        .chain(meta.children.values())
        .filter_map(|l| l.get())
        .flatten()
        .find(|o| o.obj.name == name && o.obj.schema.as_deref() == Some(schema))
        .and_then(|o| o.size_bytes)
}

/// Truncate… on a partition in the navigator (charges_2026_02 of charges): its size there,
/// and its table's (the sum of its partitions'), are read again at once — they stayed at the
/// old gigabytes until a Refresh — and its row stays on screen meanwhile. TRUNCATE in a SQL
/// editor too.
#[test]
fn truncate_updates_the_navigator_sizes() {
    let Some((_dir, mut h, cfg, _password, _current)) = pg_harness(|s| s.execution.confirm_dangerous_statements = false) else { return };
    let id = cfg.id.clone();
    let schema = format!("ternarygrid_sizes_{}", &uuid::Uuid::new_v4().simple().to_string()[..8]);
    let session = h.state().conns.live(&id).unwrap().main.clone();
    let run = |h: &H, sql: &str| {
        let (s, owned) = (session.clone(), sql.to_string());
        h.state().backend.block_on(async move { s.execute_update(&owned, &[]).await }).unwrap_or_else(|e| panic!("{sql}: {}", e.full_text()));
    };
    for sql in [
        format!("CREATE SCHEMA {schema}"),
        format!("CREATE TABLE {schema}.charges (id int, at date NOT NULL, pad text) PARTITION BY RANGE (at)"),
        format!("CREATE TABLE {schema}.charges_2026_01 PARTITION OF {schema}.charges FOR VALUES FROM ('2026-01-01') TO ('2026-02-01')"),
        format!("CREATE TABLE {schema}.charges_2026_02 PARTITION OF {schema}.charges FOR VALUES FROM ('2026-02-01') TO ('2026-03-01')"),
        format!("INSERT INTO {schema}.charges SELECT g, DATE '2026-01-01' + (g % 59), repeat('x', 200) FROM generate_series(1, 20000) g"),
        format!("CREATE TABLE {schema}.ledger (id int, pad text)"),
        format!("INSERT INTO {schema}.ledger SELECT g, repeat('x', 200) FROM generate_series(1, 20000) g"),
        format!("CREATE TABLE {schema}.journal AS SELECT * FROM {schema}.ledger"),
    ] {
        run(&h, &sql);
    }
    // Made outside the application: a Refresh shows the schema, then its partitions are unfolded.
    h.state_mut().push_command(AppCommand::RefreshMetadata { connection: id.clone(), object: None, schema: None });
    frames(&mut h, 2);
    {
        let app = h.state_mut();
        app.nav.reveal(&id, &ternarygrid_core::ObjectRef::table(Some(schema.clone()), "charges"), &app.conns);
    }
    wait(&mut h, "charges", |h| nav_row(h, "charges").is_some() && nav_row(h, "ledger").is_some());
    let parent = {
        let meta = &h.state().conns.live(&id).unwrap().meta;
        meta.objects.values().filter_map(|l| l.get()).flatten().find(|o| o.obj.name == "charges" && o.obj.schema.as_deref() == Some(&schema)).unwrap().obj.clone()
    };
    h.state_mut().nav.expand(ternarygrid_app::nav::NavNode::Object { conn: id.clone(), obj: parent.clone() });
    h.state_mut().nav.expand(ternarygrid_app::nav::NavNode::ChildFolder { conn: id.clone(), parent, kind: ternarygrid_core::ObjectKind::Partition });
    wait(&mut h, "partitions", |h| nav_row(h, "charges_2026_02").is_some());
    let part = listed_size(&h, &id, &schema, "charges_2026_02").expect("the partition's size");
    let table = listed_size(&h, &id, &schema, "charges").expect("the table's size");
    assert!(part > 1 << 20 && table > part, "partition {part}, table {table}");
    // Its data open in a tab.
    let partition = {
        let meta = &h.state().conns.live(&id).unwrap().meta;
        meta.children.values().filter_map(|l| l.get()).flatten().find(|o| o.obj.name == "charges_2026_02").unwrap().obj.clone()
    };
    h.state_mut().push_command(AppCommand::OpenObject { connection: id.clone(), object: partition, page: ternarygrid_app::command::ObjectPage::Data });
    wait(&mut h, "the partition's rows", |h| grid_label(h).contains(" rows, 3 columns") && !grid_label(h).contains(" 0 rows"));

    // Right-click the partition: Truncate…, then the window's button.
    nav_menu(&mut h, "charges_2026_02", &["Truncate…"]);
    click(&mut h, "Truncate charges_2026_02");
    wait(&mut h, "the partition's new size in the navigator", |h| {
        assert!(nav_row(h, "charges_2026_02").is_some(), "the partition's row stays while its size is read");
        listed_size(h, &id, &schema, "charges_2026_02").is_some_and(|s| s < part / 10)
    });
    wait(&mut h, "the table's new size in the navigator", |h| listed_size(h, &id, &schema, "charges").is_some_and(|s| s <= table - part / 2));
    // The open data tab reads again: the rows are gone.
    wait(&mut h, "the emptied partition's data tab", |h| grid_label(h).contains("Data grid, 0 rows, 3 columns"));
    no_errors(&mut h, "truncate");

    // TRUNCATE in a SQL editor.
    let ledger = listed_size(&h, &id, &schema, "ledger").expect("the table's size");
    exec_sql(&mut h, &format!("TRUNCATE {schema}.ledger"));
    wait(&mut h, "the truncated table's new size in the navigator", |h| listed_size(h, &id, &schema, "ledger").is_some_and(|s| s < ledger / 10));

    // In a transaction (manual commit): the new size shows once committed.
    let journal = listed_size(&h, &id, &schema, "journal").expect("the table's size");
    h.state_mut().push_command(AppCommand::NewSqlEditor { connection: Some(id.clone()), schema: None, text: Some(format!("TRUNCATE {schema}.journal")) });
    frames(&mut h, 3);
    wait(&mut h, "editor session", |h| focused_editor(h).session_ready());
    let ctx = h.ctx.clone();
    h.state_mut().dispatch_action(&ctx, Action::ToggleAutoCommit);
    frames(&mut h, 5);
    click_editor(&mut h);
    h.key_press_modifiers(Modifiers::ALT, Key::X);
    wait(&mut h, "TRUNCATE in a transaction", |h| {
        let e = focused_editor(h);
        !e.is_running() && e.stats_len() > 0 && e.in_transaction()
    });
    frames(&mut h, 10);
    // Not committed: the navigator's session is not left waiting for the TRUNCATE's lock.
    let s = session.clone();
    let free = h.state().backend.block_on(async move { tokio::time::timeout(Duration::from_secs(5), s.execute_update("SELECT 1", &[])).await });
    assert!(free.is_ok(), "the navigator's session waits for the uncommitted TRUNCATE");
    assert_eq!(listed_size(&h, &id, &schema, "journal"), Some(journal));
    h.state_mut().dispatch_action(&ctx, Action::Commit);
    wait(&mut h, "the committed table's new size in the navigator", |h| listed_size(h, &id, &schema, "journal").is_some_and(|s| s < journal / 10));
    no_errors(&mut h, "commit");
    run(&h, &format!("DROP SCHEMA {schema} CASCADE"));
}

/// A query that reads a table twice (a self-join) is read-only even when no column shows
/// twice: the row key (`e.id`) is not the row of `m.name`, and saving renamed the employee
/// instead of the manager. A query of the table once stays editable.
#[test]
fn a_self_join_result_is_read_only() {
    let (_dir, mut h, _conn) = setup();
    exec_sql(&mut h, "CREATE TABLE emp (id INTEGER PRIMARY KEY, name TEXT, manager_id INTEGER); INSERT INTO emp VALUES (1, 'Boss', NULL), (2, 'Ann', 1);");
    let state = |h: &mut H| {
        let p = focused_editor(h).result_panel(0).map(|p| (p.model.row_count(), p.model.is_editable(), p.model.read_only_reason().cloned()));
        p.unwrap_or((0, false, None))
    };
    exec_sql(&mut h, "SELECT id, name FROM emp");
    wait(&mut h, "editable rows of one table", |h| matches!(state(h), (2, true, _)));
    exec_sql(&mut h, "SELECT e.id, m.name AS manager FROM emp e JOIN emp m ON m.id = e.manager_id");
    wait(&mut h, "the self-join read-only", |h| matches!(state(h), (1, false, Some(ternarygrid_grid::ReadOnlyReason::MultipleTables))));
    frames(&mut h, 20);
    assert!(!focused_editor(&mut h).result_panel(0).unwrap().model.is_editable());
    no_errors(&mut h, "self-join");
}

/// The "Confirm execution" question takes the keyboard (Enter typed under it replaced the
/// selection), and what runs is what was confirmed: text changed under it is asked about again.
#[test]
fn typing_under_the_confirm_question_runs_nothing_unconfirmed() {
    let (dir, mut h, conn) = setup();
    exec_sql(&mut h, "CREATE TABLE junk (id INTEGER); INSERT INTO junk VALUES (1), (2); CREATE TABLE keep (id INTEGER); INSERT INTO keep VALUES (1);");
    let db = sample_db(&h, &conn);
    h.state_mut().push_command(AppCommand::NewSqlEditor { connection: Some(conn.clone()), schema: None, text: Some("DELETE FROM junk".into()) });
    frames(&mut h, 3);
    wait(&mut h, "editor session", |h| focused_editor(h).session_ready());
    click_editor(&mut h);
    h.key_press_modifiers(Modifiers::ALT, Key::X);
    wait(&mut h, "the question", |h| has(h, "Confirm execution"));
    h.key_press(Key::Enter);
    frames(&mut h, 3);
    assert_eq!(focused_editor(&mut h).text(), "DELETE FROM junk", "Enter went to the question, not the text");
    // The text changes anyway (as typing under the question did): Execute asks again.
    let ctx = h.ctx.clone();
    focused_editor(&mut h).set_text(&ctx, "DELETE FROM keep");
    frames(&mut h, 2);
    click(&mut h, "Execute");
    frames(&mut h, 10);
    assert!(has(&h, "Confirm execution"), "asked again about the new text");
    assert_eq!(query_one(&db, "SELECT COUNT(*) FROM keep"), "1", "nothing ran unconfirmed");
    assert_eq!(query_one(&db, "SELECT COUNT(*) FROM junk"), "2");
    click(&mut h, "Execute");
    wait(&mut h, "the confirmed statement", |_| query_one(&db, "SELECT COUNT(*) FROM keep") == "0");
    assert_eq!(query_one(&db, "SELECT COUNT(*) FROM junk"), "2");
    drop(dir);
}

/// A script opened from outside the project's Scripts folder is saved where it is (the
/// project refused its path, and the automatic save then showed an error every frame).
#[test]
fn a_script_from_elsewhere_saves_in_place() {
    let (dir, mut h, _conn) = setup();
    let file = dir.0.join("Downloads").join("report.sql");
    std::fs::write(&file, "SELECT 1;\n").unwrap();
    h.state_mut().open_path(&file, false);
    frames(&mut h, 3);
    let ctx = h.ctx.clone();
    focused_editor(&mut h).set_text(&ctx, "SELECT 2;\n");
    frames(&mut h, 2);
    pause(&mut h);
    h.key_press_modifiers(CMD, Key::S);
    frames(&mut h, 3);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "SELECT 2;\n");
    no_errors(&mut h, "save outside the project");
}

/// Booleans in the record view are check boxes: a click toggles, nothing is typed.
#[test]
fn boolean_check_boxes_in_the_record_view() {
    let (_dir, mut h, conn) = setup();
    exec_sql(&mut h, "CREATE TABLE flags (id INTEGER PRIMARY KEY, active BOOLEAN NOT NULL); INSERT INTO flags VALUES (1, 0), (2, 1);");
    h.state_mut().push_command(AppCommand::RefreshMetadata { connection: conn.clone(), object: None, schema: None });
    h.state_mut().push_command(AppCommand::OpenObject {
        connection: conn.clone(),
        object: ternarygrid_core::ObjectRef::table(Some("main".into()), "flags"),
        page: ternarygrid_app::command::ObjectPage::Data,
    });
    wait(&mut h, "flags data", |h| has(h, "Data grid, 2 rows"));
    let body = h.query_all_by_label_contains("Data grid,").next().unwrap().rect();
    let p = egui::pos2(body.left() + 20.0, body.top() + 8.0);
    pause(&mut h);
    h.event(egui::Event::PointerMoved(p));
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
    }
    frames(&mut h, 2);
    h.key_press(Key::Tab);
    wait(&mut h, "record view", |h| has(h, "Record view, row 1 of"));
    let boxes = |h: &H| h.query_all_by_role(egui::accesskit::Role::CheckBox).filter_map(|n| n.accesskit_node().label()).collect::<Vec<_>>();
    assert!(boxes(&h).iter().any(|l| l == "false"), "a check box for active: {:?}", boxes(&h));
    pause(&mut h);
    h.query_all_by_role(egui::accesskit::Role::CheckBox).find(|n| n.accesskit_node().label().as_deref() == Some("false")).unwrap().click();
    frames(&mut h, 3);
    assert!(boxes(&h).iter().any(|l| l == "true"), "toggled: {:?}", boxes(&h));
    let pending = h
        .state_mut()
        .dock
        .find_active_focused()
        .and_then(|(_, tab)| tab.view.as_any_mut().downcast_mut::<ternarygrid_app::tabs::object::ObjectEditorTab>())
        .and_then(|o| o.data.as_mut())
        .and_then(|d| d.panel.as_ref())
        .map(|p| p.model.pending_counts().total());
    assert_eq!(pending, Some(1), "one pending change recorded in model");
    let save = h.query_all_by_label("Save").next().expect("Save button on footer");
    assert!(!save.accesskit_node().is_disabled(), "Save becomes enabled after toggling checkbox");
    assert!(h.query_all_by_role(egui::accesskit::Role::TextInput).all(|n| n.accesskit_node().value().as_deref() != Some("false")), "no text field for a boolean");
}

#[test]
fn connection_folders() {
    let (_dir, mut h, conn) = setup();
    let folder_of = |h: &H| h.state().conns.config(&conn).and_then(|c| c.folder.clone());
    // New folder: the name field has the focus, Enter creates it.
    h.state_mut().push_command(AppCommand::NewFolder { parent: None });
    frames(&mut h, 3);
    h.event(egui::Event::Text("Servers".into()));
    frames(&mut h, 2);
    h.key_press(Key::Enter);
    frames(&mut h, 3);
    assert!(h.state().conns.folders().iter().any(|f| f == "Servers"), "{:?}", h.state().conns.folders());
    // A connection moved into it.
    h.state_mut().push_command(AppCommand::MoveToFolder { id: conn.clone(), folder: Some("Servers".into()) });
    frames(&mut h, 2);
    assert_eq!(folder_of(&h).as_deref(), Some("Servers"));
    // Renamed: the connection follows.
    h.state_mut().push_command(AppCommand::RenameFolder("Servers".into()));
    frames(&mut h, 3);
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.event(egui::Event::Text("Prod".into()));
    frames(&mut h, 2);
    h.key_press(Key::Enter);
    frames(&mut h, 3);
    assert_eq!(folder_of(&h).as_deref(), Some("Prod"));
    // Deleted: the connection moves to the top level, nothing else is lost.
    h.state_mut().push_command(AppCommand::DeleteFolder("Prod".into()));
    frames(&mut h, 3);
    // The footer's button (the dialog's title says the same).
    pause(&mut h);
    h.query_all_by_label("Delete folder").last().expect("Delete folder button").click();
    frames(&mut h, 2);
    assert!(h.state().conns.folders().is_empty(), "{:?}", h.state().conns.folders());
    assert_eq!(folder_of(&h), None);
    assert!(h.state().conns.config(&conn).is_some(), "the connection is kept");
}

#[test]
fn filter_box_suggests_columns() {
    let (_dir, mut h, _conn) = setup();
    nav_double_click(&mut h, "Tables");
    wait(&mut h, "tables", |h| nav_row(h, "customer").is_some());
    nav_double_click(&mut h, "customer");
    wait(&mut h, "customer data", |h| has(h, "Data grid,"));
    // The only field with text (its hint is gone once something is typed).
    let where_box = |h: &H| -> Option<String> { h.query_all_by_role(egui::accesskit::Role::TextInput).filter_map(|n| n.accesskit_node().value()).find(|v| !v.is_empty()) };
    // "na" offers the column "name"; Tab takes it.
    field_with_hint(&mut h, "status = 'open'", "na");
    frames(&mut h, 2);
    assert!(has(&h, " name"), "the column is offered: {:?}", labels(&h));
    h.key_press(Key::Tab);
    frames(&mut h, 2);
    assert_eq!(where_box(&h).as_deref(), Some("name"), "Tab takes the suggestion");
    // A condition, then a keyword: "name = 'x' an" offers AND.
    h.event(egui::Event::Text(" = 'Ann' an".into()));
    frames(&mut h, 2);
    h.key_press(Key::Enter);
    frames(&mut h, 2);
    assert_eq!(where_box(&h).as_deref(), Some("name = 'Ann' AND"), "Enter takes the keyword, not the filter");
    // Inside a string literal nothing is offered: Enter applies the filter.
    no_errors(&mut h, "filter suggestions");
}

/// The AI assistant is a panel at the right of the tabs: its button shows and
/// hides it, and its conversation stays while it is hidden.
#[test]
fn ai_assistant_is_a_side_panel() {
    let (_dir, mut h, _conn) = setup();
    // Enabled, with a key (never used: nothing is sent), so that the conversation shows.
    h.state_mut().settings.ai.enabled = true;
    let provider = h.state().settings.ai.provider.id().to_string();
    h.state().services.secrets.read().set_ai_api_key(&provider, Some(&ternarygrid_core::Secret::new("test"))).unwrap();
    let ctx = h.ctx.clone();
    h.state_mut().dispatch_action(&ctx, Action::AiAssistant);
    frames(&mut h, 3);
    assert!(h.state().ai_open && h.state().ai_panel.is_some());
    assert!(!tab_titles(&h).iter().any(|t| t.contains("AI assistant")), "not a tab: {:?}", tab_titles(&h));
    assert!(has(&h, "AI assistant"), "{:?}", labels(&h));
    // A query the assistant ran shows above its answer; the answer's SQL runs
    // in a new editor (with the editor's confirmations).
    let ai = h.state_mut().ai_panel.as_mut().unwrap();
    ai.push_exchange(ternarygrid_app::tabs::ai::QuickAction::Chat, "How many customers?", "There are 5.\n\n```sql\nSELECT count(*) AS customers FROM customer\n```");
    ai.push_step(ternarygrid_app::tabs::ai_agent::ToolStep {
        kind: Default::default(),
        sql: "SELECT count(*) FROM customer".into(),
        ok: true,
        summary: "1 rows".into(),
        for_model: String::new(),
        columns: vec!["count(*)".into()],
        rows: vec![vec!["5".into()]],
    });
    frames(&mut h, 3);
    assert!(has(&h, "Ran a query · 1 rows"), "{:?}", labels(&h));
    // Folded, its SQL's Run goes away: the Run left is the answer's.
    click(&mut h, "Ran a query · 1 rows");
    click(&mut h, "Run");
    wait(&mut h, "the query run in a new editor", |h| tab_titles(h).iter().any(|t| t.starts_with("Script-")) && has(h, "Data grid, 1 rows"));
    no_errors(&mut h, "Run from the assistant");
    // The conversation is kept: after a new one, the history opens it again.
    h.state_mut().ai_panel.as_mut().unwrap().reset();
    frames(&mut h, 2);
    assert!(h.state().ai_panel.as_ref().unwrap().turns().is_empty());
    let history = "Conversation history";
    {
        let button = h.query_all_by_label(history).max_by(|a, b| a.rect().left().total_cmp(&b.rect().left())).expect("history button");
        button.click();
    }
    frames(&mut h, 3);
    assert!(has(&h, "Clear history"), "{:?}", labels(&h));
    click(&mut h, "How many customers?");
    frames(&mut h, 2);
    let turns = h.state().ai_panel.as_ref().unwrap().turns();
    assert_eq!(turns.len(), 1);
    assert_eq!(turns[0].steps.len(), 1, "with the query it ran");
    assert!(has(&h, "Ran a query · 1 rows"), "{:?}", labels(&h));
    h.state_mut().dispatch_action(&ctx, Action::AiAssistant);
    frames(&mut h, 2);
    assert!(!h.state().ai_open && h.state().ai_panel.is_some(), "hidden, kept");
}

/// A click at `p`, as egui reads it from the window.
fn click_at(h: &mut H, p: egui::Pos2) {
    pause(h);
    h.event(egui::Event::PointerMoved(p));
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
    }
    frames(h, 4);
}

/// The wheel at `at`, as a trackpad reports it: at once (time stands still in these tests, and
/// egui spreads a mouse wheel's big steps over time).
fn wheel(h: &mut H, at: egui::Pos2, delta: egui::Vec2) {
    let event = |delta, phase| egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta, phase, modifiers: Modifiers::NONE };
    h.event(egui::Event::PointerMoved(at));
    frames(h, 2);
    h.event(event(egui::Vec2::ZERO, egui::TouchPhase::Start));
    h.event(event(delta, egui::TouchPhase::Move));
    frames(h, 2);
    h.event(event(egui::Vec2::ZERO, egui::TouchPhase::End));
    frames(h, 4);
}

/// The tab titled `title`.
fn tab_id(h: &H, title: &str) -> u64 {
    h.state().dock.iter_all_tabs().find(|(_, t)| t.view.title() == title).map(|(_, t)| t.id).unwrap_or_else(|| panic!("no tab {title:?}: {:?}", tab_titles(h)))
}

/// Where the × of the tab `id` is.
fn tab_close_button(h: &H, id: u64) -> egui::Pos2 {
    let r = h.state().tab_rect(id).expect("the tab's button");
    egui::pos2(r.right() - 21.0, r.center().y)
}

fn focused_title(h: &mut H) -> String {
    h.state_mut().dock.find_active_focused().map(|(_, t)| t.view.title()).unwrap_or_default()
}

fn new_editor(h: &mut H, conn: &str, title: &str) {
    h.state_mut().push_command(AppCommand::NewSqlEditor { connection: Some(conn.to_string()), schema: None, text: None });
    frames(h, 4);
    focused_editor(h).set_title(title);
    frames(h, 2);
}

#[test]
fn every_open_tab_can_be_closed_and_the_open_one_stays() {
    let (_dir, mut h, conn) = setup();
    for title in ["one.sql", "two.sql", "three.sql"] {
        new_editor(&mut h, &conn, title);
    }
    focus_tab(&mut h, "one.sql");
    frames(&mut h, 4);
    assert_eq!(focused_title(&mut h), "one.sql");
    // The × of a tab in the background: that tab goes, the open one stays open and focused.
    let (two, three) = (tab_id(&h, "two.sql"), tab_id(&h, "three.sql"));
    let at = tab_close_button(&h, three);
    click_at(&mut h, at);
    assert!(!tab_titles(&h).iter().any(|t| t == "three.sql"), "{:?}", tab_titles(&h));
    assert_eq!(focused_title(&mut h), "one.sql");
    let at = tab_close_button(&h, two);
    click_at(&mut h, at);
    assert!(!tab_titles(&h).iter().any(|t| t == "two.sql"), "{:?}", tab_titles(&h));
    assert_eq!(focused_title(&mut h), "one.sql");
    // The open tab's own ×.
    let one = tab_id(&h, "one.sql");
    let at = tab_close_button(&h, one);
    click_at(&mut h, at);
    assert!(!tab_titles(&h).iter().any(|t| t == "one.sql"), "{:?}", tab_titles(&h));
}

#[test]
fn a_tab_has_the_usual_pointer_and_still_moves() {
    let (_dir, mut h, conn) = setup();
    new_editor(&mut h, &conn, "one.sql");
    new_editor(&mut h, &conn, "two.sql");
    let r = h.state().tab_rect(tab_id(&h, "one.sql")).unwrap();
    h.event(egui::Event::PointerMoved(r.center()));
    frames(&mut h, 3);
    assert_eq!(h.output().platform_output.cursor_icon, egui::CursorIcon::Default);
    // Dragged, it shows the closed hand and changes places.
    let target = h.state().tab_rect(tab_id(&h, "two.sql")).unwrap().center();
    h.event(egui::Event::PointerButton { pos: r.center(), button: egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    frames(&mut h, 2);
    for t in [0.3_f32, 0.6, 1.0] {
        h.event(egui::Event::PointerMoved(r.center().lerp(target, t)));
        frames(&mut h, 2);
    }
    assert_eq!(h.output().platform_output.cursor_icon, egui::CursorIcon::Grabbing);
    h.event(egui::Event::PointerButton { pos: target, button: egui::PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    frames(&mut h, 4);
    assert_eq!(tab_titles(&h), vec!["two.sql", "one.sql"]);
}

#[test]
fn a_long_title_is_never_cut() {
    let (_dir, mut h, conn) = setup();
    let long = "reminder_delivery_resolutions_of_every_customer_in_the_last_ninety_days.sql";
    new_editor(&mut h, &conn, long);
    new_editor(&mut h, &conn, "other.sql");
    frames(&mut h, 4);
    let tab = h.state().tab_rect(tab_id(&h, long)).unwrap();
    let text = h.ctx.fonts_mut(|f| f.layout_no_wrap(long.to_string(), egui::FontId::proportional(13.0), egui::Color32::WHITE)).size().x;
    assert!(tab.width() > text, "{} wide for a title of {text}", tab.width());
}

#[test]
fn tabs_that_do_not_fit_scroll_and_are_listed() {
    let (_dir, mut h, conn) = setup();
    assert!(!has(&h, "All tabs"));
    h.set_size(egui::vec2(900.0, 700.0));
    let titles: Vec<String> = (0..10).map(|i| format!("monthly_revenue_per_customer_{i}.sql")).collect();
    for t in &titles {
        new_editor(&mut h, &conn, t);
    }
    frames(&mut h, 6);
    assert!(has(&h, "All tabs"), "{:?}", labels(&h));
    assert!(has(&h, "New SQL editor"), "+ stays");
    // The focused tab was brought into view.
    let bar = h.state().chrome.nav.expect("the navigator").right()..=900.0;
    let last = h.state().tab_rect(tab_id(&h, &titles[9])).unwrap();
    assert!(last.right() <= *bar.end() && last.left() >= *bar.start(), "{last:?} {bar:?}");
    // The list reaches a tab scrolled away; choosing it brings it back.
    click(&mut h, "All tabs");
    frames(&mut h, 3);
    click(&mut h, &titles[0]);
    frames(&mut h, 6);
    assert_eq!(focused_title(&mut h), titles[0]);
    let first = h.state().tab_rect(tab_id(&h, &titles[0])).unwrap();
    assert!(first.left() >= *bar.start() && first.right() <= *bar.end(), "{first:?} {bar:?}");
    // Wheeling the bar stays where it was put: the focused tab is not pulled back.
    wheel(&mut h, first.center(), egui::vec2(-300.0, 0.0));
    let moved = h.state().tab_rect(tab_id(&h, &titles[0])).unwrap();
    assert!(moved.left() < first.left() - 100.0, "{moved:?} {first:?}");
}

#[test]
fn a_connection_stays_at_the_top_of_its_rows() {
    let (_dir, mut h, _conn) = setup();
    h.set_size(egui::vec2(1200.0, 420.0));
    let name = h.state().conns.configs()[0].name.clone();
    // Many rows under the connection: every table unfolded.
    nav_double_click(&mut h, "Tables");
    wait(&mut h, "tables", |h| nav_row(h, "customer").is_some());
    for table in ["product", "order_line", "order", "customer", "category"] {
        nav_double_click(&mut h, table);
        frames(&mut h, 4);
    }
    frames(&mut h, 10);
    let nav = h.state().chrome.nav.unwrap();
    let real_top = nav_row(&h, &name).unwrap().rect().top();
    let tables_top = nav_row(&h, "Tables").unwrap().rect().top();
    wheel(&mut h, nav.center(), egui::vec2(0.0, -180.0));
    // The rows scrolled by; the connection stays at the top of the tree, over them.
    let tables_now = nav_row(&h, "Tables").map(|n| n.rect().top());
    assert!(tables_now.is_none_or(|t| t <= tables_top - 40.0), "the tree did not scroll: {tables_now:?} from {tables_top}");
    let pinned = nav_row(&h, &name).expect("the connection stays in view").rect();
    assert!((pinned.top() - real_top).abs() <= 1.0, "pinned at {pinned:?}, the top is {real_top}");
    // Its caret folds the connection and shows it where it is.
    let caret = egui::pos2(pinned.left() + 20.0, pinned.center().y);
    click_at(&mut h, caret);
    frames(&mut h, 6);
    assert!(nav_row(&h, "Tables").is_none(), "folded: {:?}", labels(&h));
    let row = nav_row(&h, &name).expect("the connection, not the rows after it").rect();
    assert!((row.top() - real_top).abs() <= 1.0, "{row:?}");
}

/// The assistant open on `conn`, answering through `replies`.
fn assistant(h: &mut H, conn: &str, replies: Vec<String>) -> std::sync::Arc<std::sync::Mutex<Vec<String>>> {
    let (base, requests) = fake_ai::serve(replies);
    let ai = &mut h.state_mut().settings.ai;
    ai.enabled = true;
    ai.provider = ternarygrid_config::settings::AiProvider::OpenAiCompatible;
    ai.base_url = Some(base);
    ai.model = "fake".into();
    let provider = ai.provider.id().to_string();
    h.state().services.secrets.read().set_ai_api_key(&provider, Some(&ternarygrid_core::Secret::new("test"))).unwrap();
    h.state_mut().push_command(AppCommand::OpenAiAssistant { connection: Some(conn.to_string()) });
    frames(h, 4);
    requests
}

/// The assistant finished with `text` at the end of its answer.
fn answered(h: &H, text: &str) -> bool {
    h.state().ai_panel.as_ref().and_then(|a| a.last_answer()).is_some_and(|a| a.trim_end().ends_with(text))
}

/// Ask the assistant `question`.
fn ask(h: &mut H, question: &str) {
    h.state_mut().ai_panel.as_mut().unwrap().set_input(ternarygrid_app::tabs::ai::QuickAction::Chat, question, "");
    frames(h, 2);
    click(h, "Send");
    frames(h, 2);
}

#[test]
fn the_panel_switches_reading_rows_for_every_connection() {
    let (_dir, mut h, conn) = setup();
    assistant(&mut h, &conn, Vec::new());
    assert!(!h.state().settings.ai.agent_queries, "off until asked for");
    click(&mut h, "Cannot read data");
    frames(&mut h, 3);
    assert!(h.state().settings.ai.agent_queries);
    assert!(has(&h, "Can read data"), "{:?}", labels(&h));
    click(&mut h, "Can read data");
    frames(&mut h, 3);
    assert!(!h.state().settings.ai.agent_queries);
}

#[test]
fn the_assistant_reads_rows_only_when_allowed() {
    let (_dir, mut h, conn) = setup();
    let requests =
        assistant(&mut h, &conn, vec![fake_ai::text("Run this yourself."), fake_ai::tool_call("run_query", "SELECT count(*) FROM customer"), fake_ai::text("There are 200.")]);
    ask(&mut h, "How many customers?");
    wait(&mut h, "the first answer", |h| answered(h, "Run this yourself."));
    assert!(!requests.lock().unwrap()[0].contains("run_query"), "no tools without the permission");
    click(&mut h, "Cannot read data");
    frames(&mut h, 3);
    ask(&mut h, "How many customers?");
    wait(&mut h, "the second answer", |h| answered(h, "There are 200."));
    assert!(requests.lock().unwrap()[1].contains("run_query"));
    assert!(requests.lock().unwrap()[2].contains("200"), "the rows went back to the model");
    assert!(labels(&h).iter().any(|l| l.starts_with("Ran a query")), "{:?}", labels(&h));
}

#[test]
fn the_assistant_asks_before_changing_data() {
    let (_dir, mut h, conn) = setup();
    let path = sample_db(&h, &conn);
    let city = || query_one(&path, "SELECT city FROM customer WHERE id = 1");
    let before = city();
    let update = "UPDATE customer SET city = 'Changed' WHERE id = 1";
    let replies =
        vec![fake_ai::tool_call("execute_statement", update), fake_ai::text("Left as it was."), fake_ai::tool_call("execute_statement", update), fake_ai::text("Changed it.")];
    let requests = assistant(&mut h, &conn, replies);
    click(&mut h, "Cannot read data");
    frames(&mut h, 3);
    // Declined: nothing runs, and the model is told.
    ask(&mut h, "Move the first customer");
    wait(&mut h, "the question", |h| has(h, "Run statement"));
    assert_eq!(city(), before, "nothing runs before the answer");
    click(&mut h, "Don't run");
    wait(&mut h, "the answer", |h| answered(h, "Left as it was."));
    assert_eq!(city(), before);
    assert!(requests.lock().unwrap()[1].contains("the user declined"));
    assert!(!has(&h, "Run statement"), "the question is gone");
    // Allowed: it runs, and is committed.
    ask(&mut h, "Move the first customer");
    wait(&mut h, "the question", |h| has(h, "Run statement"));
    assert_eq!(city(), before);
    click(&mut h, "Run statement");
    wait(&mut h, "the answer", |h| answered(h, "Changed it."));
    assert_eq!(city(), "Changed");
    assert!(labels(&h).iter().any(|l| l.starts_with("Ran a statement")), "{:?}", labels(&h));
    no_errors(&mut h, "the statement");
}

/// The connection the assistant works on.
fn ai_connection(h: &H) -> Option<String> {
    h.state().ai_panel.as_ref().and_then(|a| ternarygrid_app::tabs::TabView::connection_id(a).map(str::to_string))
}

/// Focus the tab `id`, as a click on it does.
fn focus_tab_id(h: &mut H, id: u64) {
    h.state_mut().push_command(AppCommand::FocusTab(id));
    frames(h, 3);
}

/// The ids of the open tabs, oldest first.
fn tab_ids(h: &H) -> Vec<u64> {
    h.state().dock.iter_all_tabs().map(|(_, t)| t.id).collect()
}

#[test]
fn the_assistant_works_where_the_tab_in_use_works() {
    let (_dir, mut h, conn) = setup();
    // A second connection, on a copy of the sample database.
    let path = sample_db(&h, &conn);
    let copy = path.with_file_name("second.sqlite");
    std::fs::copy(&path, &copy).unwrap();
    let mut cfg = ternarygrid_core::config::ConnectionConfig::new(ternarygrid_core::DbKind::Sqlite, "second");
    cfg.file_path = Some(copy.display().to_string());
    let other = cfg.id.clone();
    {
        let app = h.state_mut();
        app.conns.upsert(cfg);
        let backend = app.backend.clone();
        app.conns.connect(&backend, &other, Default::default()).unwrap();
    }
    wait(&mut h, "the second connection", |h| h.state().conns.is_connected(&other));
    h.state_mut().push_command(AppCommand::NewSqlEditor { connection: Some(conn.clone()), schema: None, text: None });
    frames(&mut h, 3);
    h.state_mut().push_command(AppCommand::NewSqlEditor { connection: Some(other.clone()), schema: None, text: None });
    frames(&mut h, 3);
    let tabs = tab_ids(&h);
    // Opened for the navigator's connection: the tab in use wins.
    assistant(&mut h, &conn, Vec::new());
    assert_eq!(ai_connection(&h).as_deref(), Some(other.as_str()));
    // It moves with the tabs, while the panel stays open.
    focus_tab_id(&mut h, tabs[0]);
    assert_eq!(ai_connection(&h).as_deref(), Some(conn.as_str()));
    focus_tab_id(&mut h, tabs[1]);
    assert_eq!(ai_connection(&h).as_deref(), Some(other.as_str()));
    // A tab without a connection leaves it where it is.
    h.state_mut().push_command(AppCommand::OpenSettings);
    frames(&mut h, 3);
    assert_eq!(ai_connection(&h).as_deref(), Some(other.as_str()));
    no_errors(&mut h, "following the tabs");
}

#[test]
fn a_narrow_editor_stays_beside_the_assistant() {
    let (_dir, mut h, conn) = setup();
    h.state_mut().push_command(AppCommand::NewSqlEditor { connection: Some(conn.clone()), schema: None, text: Some("select 1".into()) });
    frames(&mut h, 3);
    assistant(&mut h, &conn, Vec::new());
    // The navigator, the assistant at its smallest and less room than the editor's toolbar needs.
    h.set_size(egui::vec2(980.0, 900.0));
    frames(&mut h, 8);
    let panel = h.query_all_by_label("Can read data").chain(h.query_all_by_label("Cannot read data")).next().expect("the assistant").rect().left();
    let editor = h.query_all_by_role(egui::accesskit::Role::MultilineTextInput).find(|n| n.rect().left() < panel).expect("the editor").rect();
    assert!(editor.right() <= panel, "the editor reaches {} over the assistant at {panel}", editor.right());
}

/// Choose `name` in the select at the top of the assistant, the `index`th from the left.
fn ai_select(h: &mut H, index: usize, name: &str) {
    pause(h);
    {
        // The panel, not the editor's selects at the left of it.
        let mut selects = h.query_all_by_role(egui::accesskit::Role::ComboBox).filter(|n| n.rect().left() > 900.0);
        selects.nth(index).unwrap_or_else(|| panic!("no select {index}: {:?}", labels(h))).click();
    }
    frames(h, 3);
    pause(h);
    {
        let item = h.query_all_by_label(name).rfind(|n| !in_nav(h, n));
        item.unwrap_or_else(|| panic!("no item {name:?}: {:?}", labels(h))).click();
    }
    frames(h, 3);
}

/// The assistant on a real PostgreSQL server with two databases (TERNARYGRID_TEST_PG): it works in
/// the database of the tab in use, describes all of its schemas, and reads and writes there.
#[test]
fn the_assistant_reads_and_writes_in_the_database_of_the_tab() {
    let Some(url) = std::env::var("TERNARYGRID_TEST_PG").ok().filter(|u| !u.trim().is_empty()) else { return };
    let guard = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let dir = Dir(std::env::temp_dir().join(format!("ternarygrid-ui-{}", uuid::Uuid::new_v4().simple())), guard);
    std::fs::create_dir_all(&dir.0).unwrap();
    // SAFETY: the walkthroughs run one at a time (SERIAL).
    unsafe {
        std::env::set_var("HOME", &dir.0);
        std::env::set_var("USERPROFILE", &dir.0);
        std::env::set_var("TERNARYGRID_UPDATE_URL", "off");
    }
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let (mut cfg, password) = ternarygrid_config::parse_connection_url(&url).unwrap();
    cfg.name = "pg-ai".into();
    cfg.save_password = true;
    let own = cfg.database.clone().unwrap_or_else(|| "postgres".into());

    // The other database: a row in a schema that is not `public`.
    let db = format!("ternarygrid_ai_{}", &uuid::Uuid::new_v4().simple().to_string()[..8]);
    let backend = Backend::new().unwrap();
    let driver = ternarygrid_app::driver_registry().get(ternarygrid_core::DbKind::Postgres).unwrap();
    let mut admin = backend.block_on(driver.connect(&ternarygrid_core::ConnectParams::from_config(&cfg, password.clone()))).unwrap();
    backend.block_on(ternarygrid_core::driver::execute_update(admin.as_mut(), &format!("CREATE DATABASE {db}"), &[])).unwrap();
    let mut there = cfg.clone();
    there.database = Some(db.clone());
    let mut s = backend.block_on(driver.connect(&ternarygrid_core::ConnectParams::from_config(&there, password.clone()))).unwrap();
    for sql in
        ["CREATE SCHEMA sales", "CREATE TABLE sales.orders (id int PRIMARY KEY, total int)", "INSERT INTO sales.orders VALUES (1, 4242)", "CREATE TABLE public.notes (id int)"]
    {
        backend.block_on(ternarygrid_core::driver::execute_update(s.as_mut(), sql, &[])).unwrap();
    }
    let total = |s: &mut Box<dyn ternarygrid_core::Session>| {
        backend.block_on(ternarygrid_core::driver::query_scalar(s.as_mut(), "SELECT total FROM sales.orders WHERE id = 1", &[])).unwrap().to_text().into_owned()
    };

    let secrets = Arc::new(MemorySecrets::default());
    if let Some(pw) = &password {
        ternarygrid_app::conn::SecretSource::set(secrets.as_ref(), &ternarygrid_core::config::secret_key(&cfg.id, ternarygrid_core::config::SecretSlot::Password), pw).unwrap();
    }
    let mut conns = ConnectionManager::new(ternarygrid_app::driver_registry(), secrets, Arc::new(DirectNet));
    let id = cfg.id.clone();
    conns.upsert(cfg.clone());
    let mut settings = Settings::default();
    settings.updates.check_automatically = Some(false);
    let mut h = harness_conns(&dir.0, settings, conns);
    frames(&mut h, 3);
    h.state_mut().push_command(AppCommand::Connect(id.clone()));
    wait(&mut h, "connected", |h| h.state().conns.is_connected(&id));

    // A tab in each database.
    h.state_mut().push_command(AppCommand::NewSqlEditor { connection: Some(id.clone()), schema: None, text: None });
    frames(&mut h, 3);
    let schema = ternarygrid_core::meta::SchemaRef::new(Some(db.clone()), Some("sales".into()));
    h.state_mut().push_command(AppCommand::NewSqlEditor { connection: Some(id.clone()), schema: Some(schema), text: None });
    frames(&mut h, 3);
    let tabs = tab_ids(&h);
    let database = |h: &H| h.state().ai_panel.as_ref().and_then(|a| a.scope()).and_then(|s| s.database.clone());
    let replies = vec![
        fake_ai::tool_call("run_query", "SELECT total FROM sales.orders"),
        fake_ai::text("It is 4242."),
        fake_ai::tool_call("execute_statement", "UPDATE sales.orders SET total = 5 WHERE id = 1"),
        fake_ai::text("Changed it."),
        fake_ai::text("Add an index."),
    ];
    let requests = assistant(&mut h, &id, replies);
    click(&mut h, "Cannot read data");

    // Opened on the tab's database, without a schema to pick; all its schemas are read.
    wait(&mut h, "the tab's database", |h| database(h).as_deref() == Some(db.as_str()));
    assert_eq!(h.state().ai_panel.as_ref().unwrap().scope().unwrap().schema, None);
    assert!(!has(&h, "Schema…"), "{:?}", labels(&h));
    wait(&mut h, "both schemas", |h| has(h, "Schema context: 2 tables"));
    // It moves with the tabs.
    focus_tab_id(&mut h, tabs[0]);
    wait(&mut h, "the connection's database", |h| database(h).as_deref() == Some(own.as_str()));
    focus_tab_id(&mut h, tabs[1]);
    wait(&mut h, "the tab's database again", |h| database(h).as_deref() == Some(db.as_str()));
    wait(&mut h, "both schemas again", |h| has(h, "Schema context: 2 tables"));

    // The question goes with the structure of that database, and the query runs there.
    ask(&mut h, "What is the total?");
    wait(&mut h, "the answer", |h| answered(h, "It is 4242."));
    {
        let sent = requests.lock().unwrap();
        assert!(sent[0].contains(&format!("-- Database: {db}")), "{}", sent[0]);
        assert!(sent[0].contains("sales.orders") && sent[0].contains("public.notes"), "{}", sent[0]);
        assert!(sent[1].contains("4242"), "the row of the other database: {}", sent[1]);
    }
    // A change asks, says where, and is made there.
    ask(&mut h, "Set it to 5");
    wait(&mut h, "the question", |h| has(h, "Run statement"));
    assert!(has(&h, &format!("On pg-ai / {db}, committed at once.")), "{:?}", labels(&h));
    assert_eq!(total(&mut s), "4242");
    click(&mut h, "Run statement");
    wait(&mut h, "the change", |h| answered(h, "Changed it."));
    assert_eq!(total(&mut s), "5");
    // A plan comes from that database too: the table is not in the connection's own.
    h.state_mut().ai_panel.as_mut().unwrap().set_input(ternarygrid_app::tabs::ai::QuickAction::Optimize, "SELECT total FROM sales.orders", "");
    frames(&mut h, 2);
    click(&mut h, "Send");
    wait(&mut h, "the advice", |h| answered(h, "Add an index."));
    assert!(requests.lock().unwrap().last().unwrap().contains("Seq Scan"), "the plan went with the question");

    // A conversation keeps its database, a new one follows again.
    focus_tab_id(&mut h, tabs[0]);
    frames(&mut h, 3);
    assert_eq!(database(&h).as_deref(), Some(db.as_str()));
    h.state_mut().ai_panel.as_mut().unwrap().reset();
    wait(&mut h, "the tab in use", |h| database(h).as_deref() == Some(own.as_str()));
    // Chosen by hand, it stays when the tab changes.
    wait(&mut h, "the list of databases", |h| has(h, "Schema context:"));
    ai_select(&mut h, 1, &db);
    assert_eq!(database(&h).as_deref(), Some(db.as_str()));
    focus_tab_id(&mut h, tabs[1]);
    focus_tab_id(&mut h, tabs[0]);
    frames(&mut h, 3);
    assert_eq!(database(&h).as_deref(), Some(db.as_str()));
    no_errors(&mut h, "the assistant's database");

    // Clean up on a separate session.
    drop(s);
    drop(h);
    backend
        .block_on(ternarygrid_core::driver::query_all(
            admin.as_mut(),
            &format!("SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE datname = '{db}' AND pid <> pg_backend_pid()"),
            &[],
        ))
        .unwrap();
    backend.block_on(ternarygrid_core::driver::execute_update(admin.as_mut(), &format!("DROP DATABASE {db}"), &[])).unwrap();
}

/// The API key's section of the settings, `width` points wide, with a saved key.
fn api_key_settings(h: &mut H, width: f32) {
    let provider = h.state().settings.ai.provider.id().to_string();
    h.state().services.secrets.read().set_ai_api_key(&provider, Some(&ternarygrid_core::Secret::new("test"))).unwrap();
    h.set_size(egui::vec2(width, 900.0));
    h.state_mut().push_command(AppCommand::OpenSettings);
    frames(h, 4);
    click(h, "AI assistant");
    frames(h, 6);
}

#[test]
fn the_api_key_buttons_stay_inside_the_window() {
    let (_dir, mut h, _conn) = setup();
    api_key_settings(&mut h, 900.0);
    // Beside the field, under it, and one above the other.
    for width in [1400.0_f32, 1040.0, 900.0] {
        h.set_size(egui::vec2(width, 900.0));
        frames(&mut h, 6);
        let remove = h.query_all_by_label("Remove API key").next().unwrap_or_else(|| panic!("no Remove API key: {:?}", labels(&h))).rect();
        let save = h.query_all_by_label("Save API key").next().expect("Save API key").rect();
        assert!(remove.right() <= width, "{width} wide: Remove API key ends at {}", remove.right());
        assert!(!remove.intersects(save), "{width} wide: {remove:?} {save:?}");
    }
}

#[test]
fn creating_a_project_leaves_the_side_panel_as_it_is() {
    let (_dir, mut h, _conn) = setup();
    click(&mut h, "Projects and scripts");
    frames(&mut h, 4);
    let panel = h.state().chrome.nav.expect("the side panel");
    assert_eq!(panel.width(), 273.0, "the panel's default width");
    // The project's select box, the only one in the panel.
    pause(&mut h);
    h.get_by_role(egui::accesskit::Role::ComboBox).click();
    frames(&mut h, 3);
    click(&mut h, "New project…");
    frames(&mut h, 30);
    let now = h.state().chrome.nav.expect("the side panel");
    assert_eq!(now.width(), panel.width(), "the form widened the panel");
    // The form stays inside the panel, with the same inset as the rest.
    let cancel = h.query_all_by_label("Cancel").next().unwrap_or_else(|| panic!("no Cancel: {:?}", labels(&h))).rect();
    assert!(cancel.right() <= panel.right() - 8.0, "{cancel:?} in {panel:?}");
    // Typing a name moves nothing either, and Create makes the project.
    h.query_all_by_role(egui::accesskit::Role::TextInput).find(|n| (n.rect().center().y - cancel.center().y).abs() < 12.0).expect("the name field").focus();
    frames(&mut h, 3);
    h.event(egui::Event::Text("A project with a rather long name".into()));
    frames(&mut h, 10);
    assert_eq!(h.state().chrome.nav.unwrap().width(), panel.width());
    click(&mut h, "Create");
    frames(&mut h, 6);
    assert_eq!(h.state().services.projects.as_ref().unwrap().active_name(), "A project with a rather long name");
    assert!(!h.query_all_by_label("Cancel").any(|_| true), "the form closed");
    assert_eq!(h.state().chrome.nav.unwrap().width(), panel.width());
}

#[test]
fn the_ai_panel_keeps_its_width() {
    let (_dir, mut h, conn) = setup();
    assistant(&mut h, &conn, Vec::new());
    frames(&mut h, 6);
    let row = h.query_all_by_label("Cannot read data").next().expect("the permission button").rect();
    // As wide as this window lets it be (the tabs keep 640 points), not its smallest, 320.
    assert!(1400.0 - row.left() > 400.0, "the panel starts near {}", row.left());
}

/// Drag the side panel's right edge by `dx`.
fn drag_panel_edge(h: &mut H, dx: f32) {
    let panel = h.state().chrome.nav.expect("the side panel");
    let from = egui::pos2(panel.right(), panel.center().y);
    let to = from + egui::vec2(dx, 0.0);
    pause(h);
    h.event(egui::Event::PointerMoved(from));
    frames(h, 2);
    h.event(egui::Event::PointerButton { pos: from, button: egui::PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    frames(h, 2);
    for t in [0.4_f32, 0.8, 1.0] {
        h.event(egui::Event::PointerMoved(from.lerp(to, t)));
        frames(h, 2);
    }
    h.event(egui::Event::PointerButton { pos: to, button: egui::PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    frames(h, 4);
}

#[test]
fn the_side_panel_still_resizes_by_hand() {
    let (_dir, mut h, _conn) = setup();
    let start = h.state().chrome.nav.expect("the side panel").width();
    drag_panel_edge(&mut h, 60.0);
    let wider = h.state().chrome.nav.unwrap().width();
    assert!((wider - start - 60.0).abs() <= 2.0, "{start} → {wider}");
    drag_panel_edge(&mut h, -120.0);
    let narrower = h.state().chrome.nav.unwrap().width();
    assert!((narrower - wider + 120.0).abs() <= 2.0, "{wider} → {narrower}");
    frames(&mut h, 20);
    assert_eq!(h.state().chrome.nav.unwrap().width(), narrower, "it stays where it was left");
}

#[test]
fn tab_process_status_background_completion_error_attention_and_stable_width() {
    use ternarygrid_app::tabs::TabBadge;

    let (_dir, mut h, conn) = setup();

    // Open a SQL editor tab (Tab A) and a second table tab (Tab B).
    let tab_a = h.state_mut().open_tab(Box::new(SqlEditorTab::new(
        Some(conn.clone()),
        None,
        "with recursive n(i) as (select 1 union all select i + 1 from n where i < 2000000) select count(*) from n;".into(),
        None,
        false,
        "report.sql".into(),
    )));
    wait(&mut h, "sql editor session ready", |h| {
        h.state().dock.iter_all_tabs().find(|(_, t)| t.id == tab_a).and_then(|(_, t)| t.view.as_any().downcast_ref::<SqlEditorTab>()).is_some_and(|e| e.session_ready())
    });
    let badge_of = |h: &H, id: u64| -> TabBadge { h.state().dock.iter_all_tabs().find(|(_, t)| t.id == id).map(|(_, t)| t.status.badge(Instant::now())).expect("tab exists") };
    let tip_of = |h: &H, id: u64| -> Option<String> { h.state().dock.iter_all_tabs().find(|(_, t)| t.id == id).and_then(|(_, t)| t.status.tooltip_line(Instant::now())) };

    let tab_b = h.state_mut().open_tab(Box::new(SqlEditorTab::new(Some(conn.clone()), None, "select 1;".into(), None, false, "scratch.sql".into())));
    // Measure Tab A's width while inactive and idle (same font/padding as background Done/Error).
    frames(&mut h, 6);
    assert_eq!(badge_of(&h, tab_a), TabBadge::None);
    let idle_width = h.state().tab_rect(tab_a).expect("tab A rect").width();

    h.state_mut().push_command(AppCommand::FocusTab(tab_a));
    frames(&mut h, 4);

    // 1. Start query in Tab A, immediately switch to Tab B, and verify background polling
    //    finishes the query and shows Done ✓ without switching back.
    let ctx = h.ctx.clone();
    h.state_mut().dispatch_action(&ctx, Action::ExecuteStatement);
    h.step();
    h.state_mut().push_command(AppCommand::FocusTab(tab_b));
    frames(&mut h, 3);

    wait(&mut h, "background query finishes with Done badge", |h| badge_of(h, tab_a) == TabBadge::Done);
    let done_width = h.state().tab_rect(tab_a).expect("tab A rect when Done").width();
    assert!((done_width - idle_width).abs() <= 0.5, "tab width must not jump on Done: idle={idle_width}, done={done_width}");
    let done_tip = tip_of(&h, tab_a).expect("Done tooltip");
    assert!(done_tip.contains("Completed"), "unexpected Done tooltip: {done_tip}");

    // Switching back to Tab A immediately clears the unread Done badge.
    h.state_mut().push_command(AppCommand::FocusTab(tab_a));
    frames(&mut h, 4);
    assert_eq!(badge_of(&h, tab_a), TabBadge::None, "visiting Tab A clears Done badge");
    assert_eq!(tip_of(&h, tab_a), None);

    // 2. Failing query in background surfaces Error badge on Tab A while Tab B stays active.
    if let Some((_, t)) = h.state_mut().dock.iter_all_tabs_mut().find(|(_, t)| t.id == tab_a)
        && let Some(ed) = t.view.as_any_mut().downcast_mut::<SqlEditorTab>()
    {
        ed.set_text(&ctx, "select * from nonexistent_table_for_tab_status;");
    }
    frames(&mut h, 2);
    h.state_mut().dispatch_action(&ctx, Action::ExecuteStatement);
    h.step();
    h.state_mut().push_command(AppCommand::FocusTab(tab_b));
    wait(&mut h, "background query fails with Error badge", |h| badge_of(h, tab_a) == TabBadge::Error);
    frames(&mut h, 3);
    let err_width = h.state().tab_rect(tab_a).expect("tab A rect when Error").width();
    assert!((err_width - idle_width).abs() <= 0.5, "tab width must not jump on Error: idle={idle_width}, err={err_width}");

    // 3. Query needing parameters triggers Attention badge.
    h.state_mut().push_command(AppCommand::FocusTab(tab_a));
    frames(&mut h, 3);
    if let Some((_, t)) = h.state_mut().dock.iter_all_tabs_mut().find(|(_, t)| t.id == tab_a)
        && let Some(ed) = t.view.as_any_mut().downcast_mut::<SqlEditorTab>()
    {
        ed.set_text(&ctx, "select :user_id as id;");
    }
    frames(&mut h, 2);
    h.state_mut().dispatch_action(&ctx, Action::ExecuteStatement);
    frames(&mut h, 4);
    assert_eq!(badge_of(&h, tab_a), TabBadge::Attention, "parameter prompt shows Attention badge");

    // 4. Foreground completion stays clean (never triggers unread Done).
    h.key_press(Key::Escape);
    frames(&mut h, 3);
    if let Some((_, t)) = h.state_mut().dock.iter_all_tabs_mut().find(|(_, t)| t.id == tab_a)
        && let Some(ed) = t.view.as_any_mut().downcast_mut::<SqlEditorTab>()
    {
        ed.set_text(&ctx, "select 42 as answer;");
    }
    frames(&mut h, 2);
    h.state_mut().dispatch_action(&ctx, Action::ExecuteStatement);
    wait(&mut h, "foreground query completes", |h| {
        h.state().dock.iter_all_tabs().find(|(_, t)| t.id == tab_a).and_then(|(_, t)| t.view.as_any().downcast_ref::<SqlEditorTab>()).is_some_and(|e| !e.is_running())
    });
    frames(&mut h, 4);
    assert_eq!(badge_of(&h, tab_a), TabBadge::None, "foreground run must not leave unread Done badge");
}

#[test]
fn object_editor_properties_layout_and_geometry() {
    use ternarygrid_app::command::ObjectPage;
    use ternarygrid_app::conn::Credentials;
    use ternarygrid_core::config::{AuthMethod, ConnectionConfig};
    use ternarygrid_core::meta::ObjectKind;
    use ternarygrid_core::{ConnectParams, DbKind, ExecOptions, ObjectRef};

    let dir = tempfile::tempdir().unwrap();
    let db_path = dir.path().join("obj_layout.db");
    {
        let backend = Backend::new().unwrap();
        backend.block_on(async {
            let mut cfg = ConnectionConfig::new(DbKind::Sqlite, "layout-db");
            cfg.file_path = Some(db_path.display().to_string());
            cfg.auth = AuthMethod::None;
            let drv = ternarygrid_app::driver_registry().get(DbKind::Sqlite).unwrap();
            let mut s = drv.connect(&ConnectParams::from_config(&cfg, None)).await.unwrap();
            let opts = ExecOptions::default();
            s.execute("CREATE TABLE orgs (id INTEGER PRIMARY KEY, name TEXT NOT NULL)", &[], &opts).await.unwrap();
            s.execute("INSERT INTO orgs (id, name) VALUES (1, 'Acme')", &[], &opts).await.unwrap();
            let mut cols = vec![
                "id INTEGER PRIMARY KEY".to_string(),
                "org_id INTEGER REFERENCES orgs(id)".to_string(),
                "email TEXT NOT NULL UNIQUE".to_string(),
                "status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'disabled'))".to_string(),
            ];
            for i in 0..22 {
                cols.push(format!("extra_col_{i:02} TEXT"));
            }
            let create_users = format!("CREATE TABLE users ({})", cols.join(", "));
            s.execute(&create_users, &[], &opts).await.unwrap();
            s.execute("CREATE INDEX idx_users_email ON users (email)", &[], &opts).await.unwrap();
            s.execute("CREATE TRIGGER trg_users_audit AFTER INSERT ON users BEGIN SELECT 1; END", &[], &opts).await.unwrap();
            for i in 0..25 {
                let sql = format!("CREATE TABLE child_{i:02} (id INTEGER PRIMARY KEY, user_id INTEGER REFERENCES users(id))");
                s.execute(&sql, &[], &opts).await.unwrap();
            }
            s.execute("CREATE VIEW v_users AS SELECT id, email, status FROM users", &[], &opts).await.unwrap();
            s.execute("INSERT INTO users (id, org_id, email) VALUES (1, 1, 'alice@example.com')", &[], &opts).await.unwrap();
            let _ = s.close().await;
        });
    }

    let open_harness = |size: egui::Vec2| -> (H, String) {
        let mut settings = Settings::default();
        settings.updates.check_automatically = Some(false);
        settings.general.restore_session = false;
        settings.general.onboarding_done = true;
        let conns = ConnectionManager::new(ternarygrid_app::driver_registry(), Arc::new(MemorySecrets::default()), Arc::new(DirectNet));
        let backend = Arc::new(Backend::new().unwrap());
        let services = Services::ephemeral(&dir.path().join(format!("home_{}x{}", size.x as u32, size.y as u32)));
        let mut h = Harness::builder().with_size(size).with_max_steps(400).with_step_dt(1.0 / 60.0).build_eframe(move |cc| {
            ternarygrid_app::theme::setup_fonts(&cc.egui_ctx);
            backend.set_context(cc.egui_ctx.clone());
            TernaryGridApp::new(backend, conns, services, settings)
        });
        ternarygrid_app::theme::apply_settings(&h.ctx, &h.state().settings);
        let mut cfg = ConnectionConfig::new(DbKind::Sqlite, "layout-db");
        cfg.file_path = Some(db_path.display().to_string());
        cfg.auth = AuthMethod::None;
        let conn_id = cfg.id.clone();
        h.state_mut().conns.upsert(cfg);
        let b = h.state().backend.clone();
        h.state_mut().conns.connect(&b, &conn_id, Credentials::default()).unwrap();
        wait(&mut h, "connected layout-db", |h| h.state().conns.is_connected(&conn_id));
        (h, conn_id)
    };

    // Helper: find a widget inside the main editor area (right of navigator, below top chrome).
    let pane_rect = |h: &H, label: &str| -> egui::Rect {
        let nav_right = h.state().chrome.nav.map_or(0.0, |r| r.right());
        let top_bottom = h.state().chrome.top_bottom();
        h.query_all_by_label(label)
            .map(|n| n.rect())
            .find(|r| r.left() >= nav_right - 1.0 && r.top() >= top_bottom - 1.0 && r.width() > 0.0 && r.height() > 0.0)
            .unwrap_or_else(|| panic!("expected visible widget {label:?} in editor pane; labels: {:?}", labels(h)))
    };

    let pane_rect_contains = |h: &H, needle: &str| -> egui::Rect {
        let nav_right = h.state().chrome.nav.map_or(0.0, |r| r.right());
        let top_bottom = h.state().chrome.top_bottom();
        h.query_all_by_label_contains(needle)
            .map(|n| n.rect())
            .find(|r| r.left() >= nav_right - 1.0 && r.top() >= top_bottom - 1.0 && r.width() > 0.0 && r.height() > 0.0)
            .unwrap_or_else(|| panic!("expected visible widget containing {needle:?} in editor pane; labels: {:?}", labels(h)))
    };

    let click_in_pane = |h: &mut H, label: &str| {
        pause(h);
        let nav_right = h.state().chrome.nav.map_or(0.0, |r| r.right());
        let top_bottom = h.state().chrome.top_bottom();
        {
            let node = h
                .query_all_by_label(label)
                .find(|n| {
                    let r = n.rect();
                    r.left() >= nav_right - 1.0 && r.top() >= top_bottom - 1.0
                })
                .unwrap_or_else(|| panic!("clickable {label:?} in editor pane; labels: {:?}", labels(h)));
            node.click();
        }
        frames(h, 4);
    };

    // 1. Standard desktop viewport (1400 x 900) on table `users` (25 columns, 25 incoming FKs).
    let (mut h, conn) = open_harness(egui::vec2(1400.0, 900.0));
    h.state_mut().push_command(AppCommand::OpenObject { connection: conn.clone(), object: ObjectRef::table(Some("main".into()), "users"), page: ObjectPage::Properties });
    wait(&mut h, "users columns rendered", |h| has(h, "Add column") && !has(h, "Edit table"));
    frames(&mut h, 3);

    let viewport = h.ctx.content_rect();
    let props_tab = pane_rect(&h, "Properties");
    let cols_pill = pane_rect(&h, "Columns");
    let edit_btn = pane_rect(&h, "Save");

    // Sub-page pill bar MUST sit immediately below header (never vertically centered mid-screen!).
    let sub_gap = cols_pill.top() - props_tab.bottom();
    assert!((0.0..=30.0).contains(&sub_gap), "Properties sub-bar drifted from header: props_tab={props_tab:?}, cols_pill={cols_pill:?}, gap={sub_gap}");
    assert!(
        (edit_btn.center().y - cols_pill.center().y).abs() <= 4.0 && edit_btn.left() > cols_pill.right(),
        "Save must align on the same row to the right of pills: cols_pill={cols_pill:?}, edit_btn={edit_btn:?}"
    );

    // Columns table header & rows MUST render directly below the sub-bar and inside the viewport.
    let col_hdr = pane_rect(&h, "Data type");
    let email_field =
        |h: &H| h.query_all_by_role(egui::accesskit::Role::TextInput).find(|n| n.accesskit_node().value().as_deref() == Some("email")).expect("editable email column").rect();
    let email_row = email_field(&h);
    assert!(
        col_hdr.top() > cols_pill.bottom() && col_hdr.top() - cols_pill.bottom() <= 60.0,
        "Columns header must start right under sub-bar: cols_pill={cols_pill:?}, col_hdr={col_hdr:?}"
    );
    assert!(
        email_row.top() > col_hdr.bottom() && email_row.bottom() <= viewport.bottom() && email_row.height() >= 12.0,
        "Columns row must be visible inside viewport: col_hdr={col_hdr:?}, email_row={email_row:?}, viewport={viewport:?}"
    );

    // Visit every Properties sub-page and verify pinned sub-bar + visible content below it.
    let sub_checks: &[(&str, &str)] = &[
        ("Keys", "Primary key"),
        ("Checks", "Add check"),
        ("Foreign keys", "Add foreign key"),
        ("References", "child_00"),
        ("Indexes", "Add index"),
        ("Triggers", "Add trigger"),
        ("Partitions", "No partitions."),
        ("Virtual model", "Virtual key"),
    ];
    for (pill, expected_content) in sub_checks {
        click_in_pane(&mut h, pill);
        let p_tab = pane_rect(&h, "Properties");
        let c_pill = pane_rect(&h, "Columns");
        let gap = c_pill.top() - p_tab.bottom();
        assert!((0.0..=30.0).contains(&gap), "sub-bar drifted on {pill}: gap={gap}");
        let content = pane_rect_contains(&h, expected_content);
        assert!(
            content.top() > c_pill.bottom() && content.bottom() <= viewport.bottom() && content.height() >= 10.0,
            "content {expected_content:?} on {pill} must be visible below sub-bar: sub_bar={c_pill:?}, content={content:?}, viewport={viewport:?}"
        );
    }
    // Virtual model has 25 columns; Save button exists inside the scrollable area (no clipping panic).
    assert!(has(&h, "Save virtual model"), "Virtual model renders Save button");

    // Top-level object pages: DDL, Dependencies, Statistics, Data.
    click_in_pane(&mut h, "DDL");
    wait(&mut h, "DDL loaded", |h| has(h, "Open in SQL editor"));
    let ddl_bar = pane_rect(&h, "Open in SQL editor");
    let ddl_box = h
        .query_all_by_role(egui::accesskit::Role::MultilineTextInput)
        .find(|n| n.accesskit_node().value().is_some_and(|v| v.contains("CREATE TABLE")))
        .expect("DDL text editor contains CREATE TABLE")
        .rect();
    assert!(ddl_box.top() > ddl_bar.bottom() && ddl_box.height() >= 40.0, "DDL code area below toolbar: bar={ddl_bar:?}, box={ddl_box:?}");

    for (page, expected) in [("Dependencies", "child_00"), ("Statistics", "Row count"), ("Data", "Data grid,")] {
        click_in_pane(&mut h, page);
        wait(&mut h, page, |h| has(h, expected));
        let content = pane_rect_contains(&h, expected);
        assert!(content.bottom() <= viewport.bottom(), "{page} content inside viewport: {content:?}");
    }
    no_errors(&mut h, "users object pages");

    // 2. View object (`!is_table_like()`): no Edit table button, sub-bar still pinned at top, columns visible.
    h.state_mut().push_command(AppCommand::OpenObject {
        connection: conn.clone(),
        object: ObjectRef::new(ObjectKind::View, Some("main".into()), "v_users"),
        page: ObjectPage::Properties,
    });
    wait(&mut h, "view columns rendered", |h| has(h, "email") && !has(h, "Edit table"));
    frames(&mut h, 3);
    let v_props = pane_rect(&h, "Properties");
    let v_cols = pane_rect(&h, "Columns");
    let v_email = pane_rect(&h, "email");
    assert!((0.0..=30.0).contains(&(v_cols.top() - v_props.bottom())), "view sub-bar gap: {}", v_cols.top() - v_props.bottom());
    assert!(v_email.top() > v_cols.bottom() && v_email.bottom() <= viewport.bottom(), "view column visible: {v_email:?}");
    click_in_pane(&mut h, "Foreign keys");
    let empty_fk = pane_rect(&h, "No foreign keys.");
    assert!(empty_fk.top() > v_cols.bottom() && empty_fk.bottom() <= viewport.bottom(), "empty FK message visible: {empty_fk:?}");
    // Metadata cache (`request_table_def`, used by Query Builder / Transfer / Data Compare)
    // loads view definitions cleanly via `view_definition` without failing.
    let v_obj = ObjectRef::new(ObjectKind::View, Some("main".into()), "v_users");
    {
        let backend = h.state().backend.clone();
        let live = h.state_mut().conns.live_mut(&conn).unwrap();
        let session = live.ensure_session(&backend, v_obj.database.as_deref()).unwrap();
        live.meta.request_table_def(&backend, &session, &v_obj);
    }
    wait(&mut h, "view table_def cached", |h| h.state().conns.live(&conn).and_then(|l| l.meta.table_def(&v_obj)).is_some());
    let v_def = h.state().conns.live(&conn).and_then(|l| l.meta.table_def(&v_obj)).unwrap();
    let v_col_names: Vec<&str> = v_def.columns.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(v_col_names, vec!["id", "email", "status"], "view columns loaded into metadata cache");
    no_errors(&mut h, "view properties and metadata cache");

    // 3. Narrow viewport (760 x 700, navigator visible → ~480 px tab pane): sub-bar scrolls horizontally
    //    without pushing Save off-screen or hiding the Columns table below.
    let (mut nh, nconn) = open_harness(egui::vec2(760.0, 700.0));
    nh.state_mut().push_command(AppCommand::OpenObject { connection: nconn, object: ObjectRef::table(Some("main".into()), "users"), page: ObjectPage::Properties });
    wait(&mut nh, "narrow users columns rendered", |h| has(h, "Add column") && !has(h, "Edit table"));
    frames(&mut nh, 3);
    let nview = nh.ctx.content_rect();
    let nprops = pane_rect(&nh, "Properties");
    let ncols = pane_rect(&nh, "Columns");
    let nedit = pane_rect(&nh, "Save");
    let nemail = email_field(&nh);
    assert!((0.0..=30.0).contains(&(ncols.top() - nprops.bottom())), "narrow sub-bar gap: {}", ncols.top() - nprops.bottom());
    assert!((nedit.center().y - ncols.center().y).abs() <= 4.0 && nedit.right() <= nview.right(), "narrow Save rect={nedit:?}, view={nview:?}");
    assert!(
        nemail.top() > ncols.bottom() && nemail.top() - ncols.bottom() <= 140.0 && nemail.bottom() <= nview.bottom(),
        "narrow Columns row must stay visible near top: ncols={ncols:?}, nemail={nemail:?}, nview={nview:?}"
    );
    no_errors(&mut nh, "narrow object properties");
}

#[test]
fn postgres_column_edits_stay_in_the_object_tab() {
    use ternarygrid_app::command::ObjectPage;
    use ternarygrid_core::driver::{execute_update, query_scalar};
    let Some((_dir, mut h, cfg, password, current)) = pg_harness(|_| {}) else { return };
    let backend = Backend::new().unwrap();
    let driver = ternarygrid_app::driver_registry().get(ternarygrid_core::DbKind::Postgres).unwrap();
    let params = ternarygrid_core::ConnectParams::from_config(&cfg, password);
    let mut db = backend.block_on(driver.connect(&params)).unwrap();
    let name = format!("tg_edit_{}", uuid::Uuid::new_v4().simple());
    backend.block_on(execute_update(db.as_mut(), &format!("CREATE TABLE public.{name} (id bigserial PRIMARY KEY, created_at timestamptz DEFAULT now())"), &[])).unwrap();
    let table = ternarygrid_core::ObjectRef::table(Some("public".into()), name.clone()).with_database(Some(current));
    let open = |page| AppCommand::OpenObject { connection: cfg.id.clone(), object: table.clone(), page };
    h.state_mut().push_command(open(ObjectPage::Properties));
    wait(&mut h, "editable columns", |h| has(h, "Add column"));
    let tabs = tab_titles(&h);
    click(&mut h, "Add column");
    wait(&mut h, "dirty schema", |h| has(h, "Revert"));
    click(&mut h, "Revert");
    assert!(!h.state().dock.iter_all_tabs().any(|(_, t)| t.view.is_dirty()));
    h.query_all_by_role(egui::accesskit::Role::TextInput).find(|n| n.accesskit_node().value().as_deref() == Some("created_at")).expect("editable date column").click();
    frames(&mut h, 2);
    h.key_press_modifiers(CMD, Key::A);
    h.event(egui::Event::Text("updated_at".into()));
    frames(&mut h, 2);
    click(&mut h, "Add column");
    h.state_mut().push_command(open(ObjectPage::Ddl));
    wait(&mut h, "DDL", |h| has(h, "Open in SQL editor"));
    h.state_mut().push_command(AppCommand::EditTable { connection: cfg.id.clone(), table });
    wait(&mut h, "draft restored", |h| has(h, "Revert") && has(h, "Add column"));
    assert_eq!(tab_titles(&h), tabs);
    h.key_press_modifiers(CMD, Key::S);
    wait(&mut h, "SQL preview", |h| has(h, "Apply changes"));
    click(&mut h, "Cancel");
    pause(&mut h);
    h.query_all_by_label("Save").next().expect("Save").click();
    wait(&mut h, "confirm save", |h| has(h, "Apply changes"));
    pause(&mut h);
    h.query_all_by_label("Apply changes").next().expect("Apply changes").click();
    wait(&mut h, "saved schema", |h| !h.state().dock.iter_all_tabs().any(|(_, t)| t.view.is_dirty()) && has(h, "Add column"));
    assert_eq!(tab_titles(&h), tabs);
    let sql = format!("SELECT count(*) FROM information_schema.columns WHERE table_schema='public' AND table_name='{name}'");
    let count = backend.block_on(query_scalar(db.as_mut(), &sql, &[])).unwrap();
    backend.block_on(execute_update(db.as_mut(), &format!("INSERT INTO public.{name} (updated_at) VALUES ('2001-01-01')"), &[])).unwrap();
    h.query_all_by_label("Data").next().expect("Data page").click();
    wait(&mut h, "saved columns in Data", |h| grid_label(h).contains("1 row") && grid_label(h).contains("3 columns"));
    let left = h.query_all_by_label_contains("Data grid,").next().unwrap().rect().left();
    click_first_row(&mut h, left + 12.0, Modifiers::NONE);
    h.key_press(Key::ArrowRight);
    frames(&mut h, 2);
    assert!(grid_label(&h).contains("updated_at"), "{}", grid_label(&h));
    h.event(egui::Event::Paste("now()".into()));
    frames(&mut h, 3);
    assert!(h.state().dock.iter_all_tabs().any(|(_, t)| t.view.is_dirty()));
    h.key_press_modifiers(CMD, Key::S);
    wait(&mut h, "timestamp saved", |h| !h.state().dock.iter_all_tabs().any(|(_, t)| t.view.is_dirty()));
    let sql = format!("SELECT count(*) FROM public.{name} WHERE updated_at BETWEEN now() - interval '5 minutes' AND now()");
    let recent = backend.block_on(query_scalar(db.as_mut(), &sql, &[])).unwrap();
    h.state_mut().conns.disconnect_all(&backend);
    backend.block_on(execute_update(db.as_mut(), &format!("DROP TABLE public.{name}"), &[])).unwrap();
    assert_eq!(count.to_text(), "3");
    assert_eq!(recent.to_text(), "1");
}

#[test]
fn connection_picker_shows_drivers_then_searches_compatible_products() {
    let (_dir, mut h, _) = setup();
    let ctx = h.ctx.clone();
    h.state_mut().dispatch_action(&ctx, Action::NewConnection);
    frames(&mut h, 20);
    assert!(has(&h, "PostgreSQL") && has(&h, "MySQL"));
    assert!(!has(&h, "Supabase") && !has(&h, "PlanetScale"));
    field_with_hint(&mut h, "Filter databases", "supabase");
    assert!(has(&h, "Supabase"));
    click(&mut h, "Supabase");
    assert!(has(&h, "Save and connect"));
}
