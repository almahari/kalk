#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod highlight;
mod session;
mod view;
#[cfg(windows)]
mod windows;

use eframe::egui::{self, *};
use kalk_engine::Engine;
use session::Session;
use std::{
    io,
    path::PathBuf,
    time::{Duration, Instant},
};

fn main() -> eframe::Result {
    #[cfg(windows)]
    windows::set_identity();
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([960., 680.])
            .with_min_inner_size([450., 370.])
            .with_icon(icon()),
        ..Default::default()
    };
    let result = eframe::run_native(
        "Kalk",
        options,
        Box::new(|_ctx| {
            #[cfg(windows)]
            windows::set_taskbar_icon(_ctx);
            Ok(Box::new(Kalk::new()))
        }),
    );
    #[cfg(windows)]
    if let Err(error) = &result
        && let Some(log) = std::env::var_os("KALK_STARTUP_LOG")
    {
        let _ = std::fs::write(log, format!("{error:?}"));
    }
    result
}

fn icon() -> IconData {
    let mut rgba = Vec::new();
    for y in 0i32..64 {
        for x in 0i32..64 {
            let edge = |n: i32| (n - n.clamp(14, 49)).abs();
            let pixel = if edge(x).pow(2) + edge(y).pow(2) > 196 {
                [0; 4]
            } else if (14..50).contains(&x) && ((21..28).contains(&y) || (36..43).contains(&y)) {
                [255; 4]
            } else {
                [89, 69, 205, 255]
            };
            rgba.extend(pixel);
        }
    }
    IconData {
        rgba,
        width: 64,
        height: 64,
    }
}

#[derive(Clone, Copy)]
enum Action {
    New,
    Examples,
    Open,
    Save,
    SaveAs,
    Settings,
    Close(usize),
    Select(usize),
}

struct Preferences {
    definitions: String,
    online: bool,
    error: String,
}

struct Kalk {
    state: Session,
    engine: Engine,
    answers: Vec<Result<String, String>>,
    evaluated: Option<Instant>,
    pending: Option<Instant>,
    path: Option<PathBuf>,
    error: Option<String>,
    toast: Option<(String, Instant)>,
    prefs: Option<Preferences>,
    closing: Option<usize>,
    focus: bool,
    reveal: bool,
}

impl Kalk {
    fn new() -> Self {
        let (mut path, cache) = session::paths();
        let mut error = None;
        let state = match &path {
            Some(p) => match Session::restore(p) {
                Ok(s) => s,
                Err(e) if e.kind() == io::ErrorKind::NotFound => Session::default(),
                Err(e) => {
                    error = Some(format!(
                        "Cannot restore session ({e}). Autosave disabled to protect it."
                    ));
                    path = None;
                    Session::default()
                }
            },
            None => {
                error = Some("No local session directory. Save your notes to files.".into());
                Session::default()
            }
        };
        let mut engine = Engine::new(cache);
        if let Err(e) = engine.configure(&state.definitions, state.online) {
            error = Some(e);
        }
        let mut app = Self {
            state,
            engine,
            answers: vec![],
            evaluated: None,
            pending: None,
            path,
            error,
            toast: None,
            prefs: None,
            closing: None,
            focus: true,
            reveal: true,
        };
        for path in std::env::args_os()
            .skip(1)
            .map(PathBuf::from)
            .filter(|p| p.is_file())
        {
            app.open(path);
        }
        app
    }
    fn changed(&mut self) {
        self.pending = Some(Instant::now());
        self.evaluated = None;
    }
    fn persist(&mut self) {
        self.pending = None;
        if let Some(p) = &self.path
            && let Err(e) = self.state.persist(p)
        {
            self.error = Some(format!("Could not autosave session: {e}"));
            self.pending = Some(Instant::now());
        }
    }
    fn notify(&mut self, text: &str) {
        self.toast = Some((text.to_owned(), Instant::now()));
    }
    fn open(&mut self, path: PathBuf) {
        let path = std::path::absolute(&path).unwrap_or(path);
        if let Err(e) = self.state.open(path) {
            self.error = Some(format!("Could not open file: {e}"));
        }
        self.switch();
    }
    fn save_file(&mut self, as_new: bool) -> bool {
        let note = self.state.current();
        let explicit = as_new || note.path.is_none();
        let path = if explicit {
            rfd::FileDialog::new()
                .set_file_name(if note.path.is_some() {
                    note.title.clone()
                } else {
                    format!("{}.txt", note.title)
                })
                .save_file()
        } else {
            note.path.clone()
        };
        let Some(path) = path else { return false };
        if let Err(e) = self.state.save(path, explicit) {
            self.error = Some(format!("Could not save: {e}"));
            return false;
        }
        self.changed();
        self.notify("File saved");
        true
    }
    fn switch(&mut self) {
        self.changed();
        self.focus = true;
        self.reveal = true;
    }
    fn act(&mut self, a: Action) {
        match a {
            Action::New => self.state.blank(),
            Action::Examples => self.state.examples(),
            Action::Select(i) => self.state.active = i,
            Action::Open => {
                if let Some(files) = rfd::FileDialog::new().pick_files() {
                    for path in files {
                        self.open(path);
                    }
                }
                return;
            }
            Action::Save | Action::SaveAs => {
                self.save_file(matches!(a, Action::SaveAs));
                return;
            }
            Action::Close(i) => {
                if self.state.notes[i].dirty {
                    self.state.active = i;
                    self.closing = Some(i);
                } else {
                    self.state.remove(i);
                }
            }
            Action::Settings => {
                self.prefs = Some(Preferences {
                    definitions: self.state.definitions.clone(),
                    online: self.state.online,
                    error: String::new(),
                });
                return;
            }
        }
        self.switch();
    }
    fn shortcuts(&mut self, ctx: &Context) {
        for (key, shift, action) in [
            (Key::S, true, Action::SaveAs),
            (Key::S, false, Action::Save),
            (Key::O, false, Action::Open),
            (Key::N, false, Action::New),
            (Key::T, false, Action::New),
            (Key::Comma, false, Action::Settings),
            (Key::W, false, Action::Close(self.state.active)),
        ] {
            let modifiers = if shift {
                Modifiers::COMMAND | Modifiers::SHIFT
            } else {
                Modifiers::COMMAND
            };
            if ctx.input_mut(|i| i.consume_key(modifiers, key)) {
                self.act(action);
                break;
            }
        }
        for file in ctx.input(|i| i.raw.dropped_files.clone()) {
            if let Some(path) = file.path {
                self.open(path);
            }
        }
    }
}
impl eframe::App for Kalk {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        if self.prefs.is_none() && self.closing.is_none() {
            self.shortcuts(ctx);
        }
        self.draw(ctx);
        if let Some(t) = self.pending {
            let delay = Duration::from_millis(450);
            if t.elapsed() >= delay {
                self.persist();
            } else {
                ctx.request_repaint_after(delay.saturating_sub(t.elapsed()));
            }
        }
        ctx.request_repaint_after(Duration::from_secs(1));
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        if self.pending.is_some() {
            self.persist();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn live_edit_and_click_to_copy() {
        let dir = tempfile::tempdir().unwrap();
        let ctx = Context::default();
        let mut app = Kalk {
            state: Session::default(),
            engine: Engine::new(dir.path().into()),
            answers: vec![],
            evaluated: None,
            pending: None,
            path: None,
            error: None,
            toast: None,
            prefs: None,
            closing: None,
            focus: true,
            reveal: true,
        };
        app.act(Action::New);
        let draw = |app: &mut Kalk, events: Vec<Event>| {
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(450., 370.))),
                    events,
                    ..Default::default()
                },
                |ctx| app.draw(ctx),
            )
        };
        draw(&mut app, vec![]);
        draw(&mut app, vec![Event::Text("6 * 7".into())]);
        assert_eq!(app.answers, [Ok("42".into())]);
        let pos = pos2(400., 155.);
        let click = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        draw(&mut app, vec![Event::PointerMoved(pos), click(true)]);
        let output = draw(&mut app, vec![click(false)]);
        assert!(
            output
                .platform_output
                .commands
                .iter()
                .any(|cmd| matches!(cmd,OutputCommand::CopyText(text) if text=="42"))
        );
        app.act(Action::Select(0));
        draw(&mut app, vec![]);
        assert_eq!(app.answers.len(), session::EXAMPLES.split('\n').count());
        assert!(app.answers.iter().all(Result::is_ok), "{:?}", app.answers);
    }
}
