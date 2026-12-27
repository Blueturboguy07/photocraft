//! Help › Report a Bug. A test binary of its own: the page is one switch for the whole process.

use photocraft_ui_egui::{PhotocraftApp, discard_ui, menus};
use serde_json::{Value, json};

#[test]
fn the_menu_opens_the_page_and_the_question_about_unsaved_work_closes_it() {
    let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), Default::default());
    let ctx = egui::Context::default();
    let item = menus::menu_items(&app).into_iter().find(|i| i.id == "help.reportIssue").unwrap();
    assert_eq!((item.label.as_str(), item.enabled), ("Report a Bug", true));
    menus::invoke(&mut app, &ctx, "help.reportIssue", json!({})).unwrap();
    assert!(craft_publik::report::is_open());

    let size = photocraft_doc::Size::new(4, 4);
    app.session.add_document(photocraft_doc::Document::new("a.psd", size, photocraft_doc::ColorMode::Rgb, photocraft_doc::SampleType::U8), None);
    app.session.active_mut().unwrap().revision += 1;
    assert!(discard_ui::intercept(&mut app, "file.exit", &Value::Null));
    assert!(!craft_publik::report::is_open());
}
