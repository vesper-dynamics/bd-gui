//! Exercise actual native multiline input on GPUI's private headless platform.
use bd_gui::{AppWindowSpec, document::DocumentField};
use gpui::{
    App, AppContext, EntityInputHandler, Focusable, KeyDownEvent, KeyUpEvent, Keystroke,
    PlatformInput, Window,
};
use std::{cell::Cell, rc::Rc};

fn press(w: &mut Window, app: &mut App, key: &'static str) {
    let stroke = Keystroke::parse(key).unwrap();
    w.dispatch_event(
        PlatformInput::KeyDown(KeyDownEvent {
            keystroke: stroke.clone(),
            is_held: false,
            prefer_character_input: false,
        }),
        app,
    );
    w.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke: stroke }), app);
}
fn main() {
    let percent = std::env::args()
        .nth(1)
        .map_or(100, |arg| arg.parse::<u16>().unwrap());
    let scale = bd_gui::FontScale::new(percent).unwrap();
    let directory = std::env::temp_dir().join(format!(
        "bd-gui-scaled-document_check-{}",
        std::process::id()
    ));
    std::fs::create_dir(&directory).unwrap();
    let store = bd_theme::settings::ThemeStore::at(directory.join("settings.json"));
    store.write_font_scale(scale).unwrap();
    let passed = Rc::new(Cell::new(false));
    let result = passed.clone();
    gpui_platform::headless().run(move |cx: &mut App| {
        bd_gui::start_theme_sync_with_store(cx, store, bd_gui::DesktopTheme::Vesper, None);
        assert_eq!(bd_gui::active_font_scale(), scale);
        let opening = cx.open_window(
            AppWindowSpec::standard("org.babydragon.document.check")
                .unwrap()
                .options(cx),
            |_, cx| {
                cx.new(|cx| {
                    DocumentField::try_new("Synthetic document", "first\n😀second", 1024, cx)
                        .unwrap()
                })
            },
        );
        cx.spawn(async move |cx| {
            let handle = opening.await.unwrap();
            cx.update(|app| {
                app.update_window(handle.into(), |root, w, app| {
                    let field = root.downcast::<DocumentField>().unwrap();
                    let focus = field.read(app).focus_handle(app);
                    w.focus(&focus, app);
                    w.draw(app).clear(app);
                    field.update(app, |this, cx| {
                        this.set_selected_text_range(6..8, w, cx);
                        this.replace_and_mark_text_in_range(None, "かな", None, w, cx);
                        assert_eq!(this.snapshot().revision(), 0);
                    });
                    w.draw(app).clear(app);
                    field.update(app, |this, cx| {
                        let range = this.marked_text_range(w, cx).unwrap();
                        let bounds = this
                            .bounds_for_range(range.clone(), gpui::Bounds::default(), w, cx)
                            .unwrap();
                        assert!(
                            (f32::from(bounds.size.height) - 22. * scale.factor()).abs() < 0.01
                        );
                        let inside = gpui::point(bounds.left(), bounds.bottom() - gpui::px(1.));
                        let hit = this.character_index_for_point(inside, w, cx).unwrap();
                        assert!(
                            hit >= range.start && hit <= range.end,
                            "scaled row hit must use the painted line height"
                        );
                        this.replace_text_in_range(None, "かな", w, cx);
                    });
                    w.draw(app).clear(app);
                    press(w, app, "enter");
                    w.draw(app).clear(app);
                    let s = field.read(app).snapshot();
                    assert_eq!(s.read(0..s.bytes()).as_deref(), Some("first\nかな\nsecond"));
                    press(w, app, "ctrl-z");
                    w.draw(app).clear(app);
                    let s = field.read(app).snapshot();
                    assert_eq!(s.read(0..s.bytes()).as_deref(), Some("first\nかなsecond"));
                    assert_eq!(s.revision(), 3);
                    // The optional code surface reserves a measured gutter and
                    // uses the same underlying document/keymap and undo history.
                    let x = field.update(app, |this, cx| {
                        this.bounds_for_range(0..0, gpui::Bounds::default(), w, cx)
                            .unwrap()
                            .left()
                    });
                    field.update(app, |this, cx| {
                        this.set_code_presentation(
                            bd_gui::document::CodePresentation::default(),
                            cx,
                        );
                        this.set_keymap(bd_editor::document::bindings::Keymap::Vim, w, cx);
                        this.select_range(s.revision(), 0..0, w, cx).unwrap();
                    });
                    w.draw(app).clear(app);
                    let new_x = field.update(app, |this, cx| {
                        this.bounds_for_range(0..0, gpui::Bounds::default(), w, cx)
                            .unwrap()
                            .left()
                    });
                    assert!(new_x > x + gpui::px(20.));
                    // Normal mode deliberately ignores a stale native input callback.
                    field.update(app, |this, cx| {
                        this.replace_text_in_range(None, "forbidden", w, cx)
                    });
                    assert_eq!(field.read(app).snapshot().revision(), s.revision());
                    press(w, app, "d");
                    press(w, app, "w");
                    w.draw(app).clear(app);
                    let edited = field.read(app).snapshot();
                    assert_eq!(
                        edited.read(0..edited.bytes()).as_deref(),
                        Some("かなsecond")
                    );
                    press(w, app, "u");
                    w.draw(app).clear(app);
                    let restored = field.read(app).snapshot();
                    assert_eq!(
                        restored.read(0..restored.bytes()).as_deref(),
                        Some("first\nかなsecond")
                    );
                    field.update(app, |this, cx| {
                        assert!(
                            this.replace_range(s.revision(), 0..1, "stale", w, cx)
                                .is_err()
                        );
                    });
                    press(w, app, "i");
                    field.update(app, |this, cx| this.replace_text_in_range(None, "X", w, cx));
                    press(w, app, "escape");
                    assert_eq!(field.read(app).mode_label(), "Normal");

                    result.set(true);
                    w.remove_window();
                })
                .unwrap();
            });
            cx.update(|app| app.quit());
        })
        .detach();
    });
    std::fs::remove_dir_all(directory).unwrap();
    assert!(passed.get());
    println!("Native multiline IME, visible range geometry, newline and undo passed.");
}
