//! Support link: the Request Support button is one click away everywhere; Help menu, About dialog
//! and home screen open the user's email app addressed to Patronus Support.

use std::sync::{Arc, Mutex};

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use patronuspdf_engine::links;
use patronuspdf_ui_egui::{Dialog, PatronusPdfApp};

fn harness(setup: impl FnOnce(&mut PatronusPdfApp) + 'static) -> Harness<'static, PatronusPdfApp> {
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(move |_cc| {
        let mut app = PatronusPdfApp::new();
        app.set_option("language", "en").unwrap();
        setup(&mut app);
        app
    });
    h.run_steps(4);
    h
}

#[test]
fn request_support_button_in_the_top_bar_opens_support_email() {
    let pdf = b"%PDF-1.7\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF";
    let opened = Arc::new(Mutex::new(Vec::new()));
    let opened_hook = opened.clone();
    let mut h = harness(move |app| {
        app.open_bytes("one.pdf", None, pdf.to_vec()).unwrap();
        app.set_mailto_opener(move |url| {
            opened_hook.lock().unwrap().push(url.to_string());
            true
        });
    });
    h.get_by_label("Request Support").click();
    h.run_steps(2);
    assert_eq!(h.state().last_opened_url.as_deref(), Some(links::SUPPORT));
    assert_eq!(links::SUPPORT, "mailto:support@patronusuk.com");
    assert_eq!(opened.lock().unwrap().as_slice(), [links::SUPPORT]);
}

#[test]
fn home_screen_links() {
    let mut h = harness(|_| {});
    h.get_by_label("Patronus Support");
    assert!(h.query_by_label("Join the discussion").is_none());
    assert!(h.query_by_label("Patronus PDF on GitHub").is_none());
    assert!(h.query_by_label("Patronus on GitHub").is_none());
    // Home card plus top bar both offer Request Support; click the home card pill.
    let buttons: Vec<_> = h.query_all_by_label("Request Support").collect();
    assert_eq!(buttons.len(), 2, "top bar and home card each show Request Support");
    buttons[1].click();
    h.run_steps(2);
    assert_eq!(h.state().last_opened_url.as_deref(), Some(links::SUPPORT));
}

#[test]
fn home_community_card_closes_for_this_run() {
    let mut h = harness(|_| {});
    h.get_by_label("Patronus Support");
    h.get_by_label("Close").click();
    h.run_steps(2);
    assert!(h.state().community_card_closed);
    assert!(h.query_by_label("Patronus Support").is_none());
    // Only the top-bar Request Support button remains after closing the home card.
    assert_eq!(h.query_all_by_label("Request Support").count(), 1);
    // Not remembered: a fresh app shows the card again.
    assert!(!PatronusPdfApp::new().community_card_closed);
}

#[test]
fn about_dialog_shows_the_brand_and_links() {
    let pdf = b"%PDF-1.7\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF";
    // With a document open, so the home screen's own links are not on screen.
    let mut h = harness(move |app| {
        app.open_bytes("one.pdf", None, pdf.to_vec()).unwrap();
        app.dialog = Some(Dialog::About);
    });
    assert!(h.query_all_by_label("Patronus").count() >= 1, "the wordmark");
    assert!(h.query_by_label("Patronus PDF on GitHub").is_none());
    let buttons: Vec<_> = h.query_all_by_label("Request Support").collect();
    assert_eq!(buttons.len(), 2, "top bar and About dialog each show Request Support");
    buttons[1].click();
    h.run_steps(2);
    assert_eq!(h.state().last_opened_url.as_deref(), Some(links::SUPPORT));
}

#[test]
fn help_commands_open_each_link() {
    assert_eq!(links::LINKS.len(), 1);
    for l in links::LINKS {
        let mut h = harness(|_| {});
        assert!(h.state_mut().execute(l.command), "{}", l.command);
        assert_eq!(h.state().last_opened_url.as_deref(), Some(l.url));
        assert_eq!(patronuspdf_engine::commands::command(l.command).unwrap().menu, Some("Help"));
    }
    for removed in ["help.discord", "help.app_page", "help.github", "help.website"] {
        assert!(patronuspdf_engine::commands::command(removed).is_none(), "{removed} should be removed");
    }
}

/// Runs frames until the node labelled `label` exists and has stopped moving, then returns it.
///
/// The About dialog is a modal centred on its own size, and switching tabs changes that size, so
/// for a few frames afterwards the modal grows and recentres and every control in it moves. A
/// fixed number of frames is a guess at how long that takes: it was too few after the 0.5.0
/// contributors refresh (78 names instead of 5) on some machines, the click on Table landed where
/// the button had been, and the table never opened (#671).
fn settled<'a>(h: &'a mut Harness<'static, PatronusPdfApp>, label: &'a str) -> egui_kittest::Node<'a> {
    let mut last = None;
    for _ in 0..60 {
        h.run_steps(1);
        let now = h.query_by_label(label).map(|n| n.rect());
        if now.is_some() && now == last {
            return h.get_by_label(label);
        }
        last = now;
    }
    panic!("{label:?} never appeared or never stopped moving");
}

#[test]
fn about_dialog_has_contributors_and_models_tabs() {
    let mut h = harness(|app| app.dialog = Some(Dialog::About));
    settled(&mut h, "Contributors").click();
    // The owner is always in the compiled-in credits (contributors/contributors.json), shown by username.
    settled(&mut h, "@echelon");
    settled(&mut h, "Table").click();
    settled(&mut h, "PRs");
    settled(&mut h, "Display name").click();
    settled(&mut h, "Brandon Thomas");
    settled(&mut h, "Models").click();
    h.run_steps(4);
    assert!(h.query_all_by_label("Anthropic").count() >= 1);
}
