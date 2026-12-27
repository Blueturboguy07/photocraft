//! Help › Report a Bug. A test binary of its own: the page is one switch for the whole process.

use std::cell::RefCell;
use std::rc::Rc;

use photocraft_ui_egui::native_menu::{self, Backend, Event, MenuBar, NativeMenu};
use photocraft_ui_egui::{PhotocraftApp, discard_ui, menus};
use serde_json::{Value, json};

struct Mac(Rc<RefCell<Vec<MenuBar>>>, Vec<Event>);

impl Backend for Mac {
    fn sync(&mut self, bar: &MenuBar) {
        self.0.borrow_mut().push(bar.clone());
    }
    fn drain(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.1)
    }
}

#[test]
fn the_menu_opens_the_page_and_the_question_about_unsaved_work_closes_it() {
    let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), Default::default());
    let ctx = egui::Context::default();
    let item = menus::menu_items(&app).into_iter().find(|i| i.id == "help.reportIssue").unwrap();
    assert_eq!((item.label.as_str(), item.enabled), ("Report a Bug", true));
    menus::invoke(&mut app, &ctx, "help.reportIssue", json!({})).unwrap();
    assert!(craft_publik::report::is_open());

    // Edit > Paste in the menu bar of a Mac is Cmd+V for the page. The rows for the picture are grey.
    let bars = Rc::new(RefCell::new(Vec::new()));
    app.services.native_menu = Some(NativeMenu::new(Box::new(Mac(bars.clone(), vec![Event::Click("edit.paste".into()), Event::Click("edit.fill".into())]))));
    native_menu::sync(&mut app, &ctx);
    let on = |id: &str| bars.borrow().last().unwrap().find(id).unwrap().enabled;
    assert_eq!(["edit.cut", "edit.copy", "edit.paste", "select.all", "file.exit", "file.new"].map(on), [true, true, true, true, true, false]);
    let mut raw = egui::RawInput::default();
    app.services.native_menu.as_mut().unwrap().raw_input(&mut raw);
    let paste = |e: &egui::Event| matches!(e, egui::Event::Key { key: egui::Key::V, pressed: true, modifiers, .. } if modifiers.command);
    assert!(raw.events.len() == 1 && paste(&raw.events[0]), "{:?}", raw.events);

    let size = photocraft_doc::Size::new(4, 4);
    app.session.add_document(photocraft_doc::Document::new("a.psd", size, photocraft_doc::ColorMode::Rgb, photocraft_doc::SampleType::U8), None);
    app.session.active_mut().unwrap().revision += 1;
    assert!(discard_ui::intercept(&mut app, "file.exit", &Value::Null));
    assert!(!craft_publik::report::is_open());
}
