//! Two independent GUI processes repaint after a shared atomic choice.
//! Uses only disposable settings and GPUI's private headless backend.
use bd_gui::{
    AppWindowSpec, DesktopTheme, FontScale, TypeScale, active_font_scale, active_theme,
    choose_shared_font_scale, choose_shared_theme, start_theme_sync_with_store,
};
use bd_theme::{
    Theme,
    settings::{ThemeStore, Wallpaper},
};
use gpui::{App, AppContext, Context, Window, div, prelude::*};
use std::{
    cell::Cell,
    io::{BufRead, BufReader, Write},
    path::PathBuf,
    process::{Command, Stdio},
    rc::Rc,
    sync::mpsc,
    time::{Duration, Instant},
};

struct Sample {
    painted: Rc<Cell<DesktopTheme>>,
    painted_scale: Rc<Cell<FontScale>>,
    painted_size: Rc<Cell<f32>>,
}
impl gpui::Render for Sample {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme();
        self.painted.set(theme);
        self.painted_scale.set(active_font_scale());
        self.painted_size.set(f32::from(TypeScale::base()));
        div()
            .size_full()
            .bg(bd_gui::canvas_bg())
            .child(bd_gui::button(
                "shared-control",
                theme.label(),
                bd_gui::ButtonVariant::Primary,
            ))
    }
}
fn gui(path: PathBuf, publisher: bool, headless: bool, bundle: bool) {
    let passed = Rc::new(Cell::new(false));
    let result = passed.clone();
    let application = if headless {
        gpui_platform::headless()
    } else {
        bd_gui::application()
    };
    application.run(move |app: &mut App| {
        let store = ThemeStore::at(path);
        start_theme_sync_with_store(app, store.clone(), DesktopTheme::Vesper, None);
        let painted = Rc::new(Cell::new(DesktopTheme::Matrix));
        let marker = painted.clone();
        let painted_scale = Rc::new(Cell::new(FontScale::DEFAULT));
        let painted_size = Rc::new(Cell::new(0.0));
        let scale_marker = painted_scale.clone();
        let size_marker = painted_size.clone();
        let target_scale = FontScale::new(125).unwrap();
        let opening = app.open_window(
            AppWindowSpec::standard("org.babydragon.theme.sync.check")
                .unwrap()
                .options(app),
            |_, cx| {
                cx.new(|_| Sample {
                    painted: marker,
                    painted_scale: scale_marker,
                    painted_size: size_marker,
                })
            },
        );
        app.spawn(async move |cx| {
            let handle = opening.await.unwrap();
            if headless {
                cx.update(|app| {
                    app.update_window(handle.into(), |_, w, app| {
                        w.draw(app).clear(app);
                    })
                })
                .unwrap();
            } else {
                let initial_deadline = Instant::now() + Duration::from_secs(4);
                while painted.get() != DesktopTheme::Vesper && Instant::now() < initial_deadline {
                    cx.background_executor()
                        .timer(Duration::from_millis(25))
                        .await;
                }
                assert_eq!(painted.get(), DesktopTheme::Vesper, "initial Wayland frame");
            }
            println!("READY");
            std::io::stdout().flush().unwrap();
            if publisher {
                if bundle {
                    // Simulate the reviewed Control Center commit on this disposable
                    // store. Both windows must repaint on the same atomic bundle.
                    let expected = store.read_snapshot().unwrap();
                    store
                        .write_bundle(
                            &expected,
                            Theme::Ocean,
                            target_scale,
                            &Wallpaper::Default,
                            "hicolor",
                        )
                        .unwrap();
                    assert_eq!(store.read_icon_theme().unwrap().as_deref(), Some("hicolor"));
                } else {
                    cx.update(|app| choose_shared_theme(app, DesktopTheme::Ocean))
                        .expect("queue shared theme");
                    cx.update(|app| choose_shared_font_scale(app, target_scale))
                        .expect("queue shared font scale");
                }
            }
            let deadline = Instant::now() + Duration::from_secs(6);
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(50))
                    .await;
                // The headless backend has no compositor frame callbacks. Draw
                // only after the independent settings worker observes the change.
                // Real Wayland mode never manually redraws after the first frame.
                if headless
                    && active_theme() == DesktopTheme::Ocean
                    && active_font_scale() == target_scale
                {
                    cx.update(|app| {
                        app.update_window(handle.into(), |_, w, app| {
                            w.draw(app).clear(app);
                        })
                    })
                    .unwrap();
                }
                if painted.get() == DesktopTheme::Ocean
                    && active_theme() == DesktopTheme::Ocean
                    && painted_scale.get() == target_scale
                    && (painted_size.get() - 16.25).abs() < 0.001
                {
                    result.set(true);
                    break;
                }
                if Instant::now() > deadline {
                    eprintln!(
                        "Timed out: active={:?}, painted={:?}",
                        active_theme(),
                        painted.get()
                    );
                    break;
                }
            }
            cx.update(|app| {
                let _ = app.update_window(handle.into(), |_, w, _| w.remove_window());
                app.quit();
            });
        })
        .detach();
    });
    assert!(
        passed.get(),
        "shared palette and font scale must be reflected in an actual window redraw"
    );
    println!("PASS");
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() == 2 {
        gui(
            PathBuf::from(&args[1]),
            args[0].ends_with("publish"),
            !args[0].starts_with("wayland-"),
            args[0].contains("bundle-publish"),
        );
        return;
    }
    let directory =
        std::env::temp_dir().join(format!("bd-theme-cross-process-{}", std::process::id()));
    std::fs::create_dir(&directory).unwrap();
    let path = directory.join("settings.json");
    ThemeStore::at(path.clone()).write(Theme::Vesper).unwrap();
    let exe = std::env::current_exe().unwrap();
    let mut observer = Command::new(&exe)
        .arg("observe")
        .arg(&path)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let (tx, rx) = mpsc::channel();
    let stdout = observer.stdout.take().unwrap();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            let _ = tx.send(line);
        }
    });
    let mut result = Err("Observer failed to start");
    if rx.recv_timeout(Duration::from_secs(5)).ok().as_deref() == Some("READY") {
        let mut publisher = Command::new(&exe)
            .arg("publish")
            .arg(&path)
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(8);
        loop {
            if let Some(status) = publisher.try_wait().unwrap() {
                if status.success()
                    && rx.recv_timeout(Duration::from_secs(5)).ok().as_deref() == Some("PASS")
                {
                    result = Ok(());
                } else {
                    result = Err("Independent apps did not repaint");
                }
                break;
            }
            if Instant::now() > deadline {
                let _ = publisher.kill();
                let _ = publisher.wait();
                result = Err("Publisher timed out");
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    if result.is_err() {
        let _ = observer.kill();
    }
    let _ = observer.wait();
    std::fs::remove_dir_all(directory).unwrap();
    result.unwrap();
    println!(
        "PASS two independent headless GPUI processes repainted from shared explicit palette and UI font-scale choices."
    );
}
