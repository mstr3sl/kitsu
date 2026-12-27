mod menu;
mod pty;
mod settings;
use arboard::Clipboard;
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use pty::Session;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{borrow::Cow, collections::HashMap};
use tao::{
    dpi::{LogicalPosition, LogicalSize},
    event::{Event as TaoEvent, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    platform::macos::WindowBuilderExtMacOS,
    window::{Theme, WindowBuilder},
};
use wry::{
    WebView, WebViewBuilder,
    http::{Response, header::CONTENT_TYPE},
};

type Proxy = EventLoopProxy<Event>;

#[derive(Deserialize, Debug)]
#[serde(tag = "op", rename_all = "camelCase")]
enum Action {
    Ready,
    Start {
        id: u32,
        cols: u16,
        rows: u16,
        from: Option<u32>,
        custom: bool,
    },
    Write {
        id: u32,
        data: String,
    },
    Ack {
        id: u32,
        n: usize,
    },
    Directory {
        id: u32,
    },
    Resize {
        id: u32,
        cols: u16,
        rows: u16,
    },
    Check {
        ids: Vec<u32>,
        quit: bool,
    },
    Close {
        id: u32,
    },
    Save {
        prefs: Value,
    },
    Image {
        kind: String,
        data: String,
    },
    Copy {
        data: String,
    },
    Paste,
    Drag,
    Zoom,
    Quit,
    Error {
        message: String,
    },
}
#[derive(Debug)]
enum Event {
    Action(Action),
    Output(u32, Vec<u8>),
    Menu(String),
    Exited(u32, i32),
}

fn asset(path: &str) -> Response<Cow<'static, [u8]>> {
    macro_rules! files {
        ($($p:literal => $ty:literal),+) => {match path {
            $(concat!("/",$p) => ($ty,include_bytes!(concat!("../ui/",$p)).as_slice()),)+
            _=>return Response::builder().status(404).body(Cow::Borrowed(&[][..])).unwrap(),
        }}
    }
    let (kind, data) = files!(
        "index.html"=>"text/html; charset=utf-8","app.js"=>"text/javascript; charset=utf-8","style.css"=>"text/css",
        "art/fox.png"=>"image/png","art/sundown.png"=>"image/png","art/glacier.png"=>"image/png","art/canopy.png"=>"image/png","art/orchid.png"=>"image/png","art/symbols.woff2"=>"font/woff2",
        "vendor/xterm.css"=>"text/css","vendor/xterm.js"=>"text/javascript",
        "vendor/addon-fit.js"=>"text/javascript","vendor/addon-unicode11.js"=>"text/javascript",
        "vendor/addon-search.js"=>"text/javascript","vendor/jb400.woff2"=>"font/woff2","vendor/jb700.woff2"=>"font/woff2"
    );
    Response::builder().header(CONTENT_TYPE,kind).header("Access-Control-Allow-Origin","*")
    .header("Content-Security-Policy","default-src 'none'; script-src kitsu:; style-src kitsu: 'unsafe-inline'; font-src kitsu:; img-src kitsu: data: blob:; base-uri 'none'; form-action 'none'")
    .body(Cow::Borrowed(data)).unwrap()
}
fn send(view: &WebView, payload: Value) {
    if let Err(e) = view.evaluate_script(&format!("window.kitsu?.({payload})")) {
        eprintln!("{e}");
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoopBuilder::<Event>::with_user_event().build();
    let store = settings::Storage::new();
    let width = 1090_f64;
    let height = 716_f64;
    let mut builder = WindowBuilder::new()
        .with_title("Kitsu")
        .with_inner_size(LogicalSize::new(width, height))
        .with_min_inner_size(LogicalSize::new(500., 350.))
        .with_title_hidden(true)
        .with_fullsize_content_view(true)
        .with_automatic_window_tabbing(false)
        .with_titlebar_transparent(true)
        .with_theme(Some(Theme::Dark))
        .with_traffic_light_inset(LogicalPosition::new(18., 18.))
        .with_background_color((16, 17, 31, 255));
    if let Some(screen) = event_loop.primary_monitor() {
        let dims = screen.size().to_logical::<f64>(screen.scale_factor());
        let w = width.min(dims.width - 42.);
        let h = height.min(dims.height - 98.);
        builder = builder
            .with_inner_size(LogicalSize::new(w, h))
            .with_position(LogicalPosition::new(
                (dims.width - w) / 2.,
                (dims.height - h) / 2.,
            ));
    }
    let window = builder.build(&event_loop)?;
    let menu = menu::install(event_loop.create_proxy())?;
    let bridge = event_loop.create_proxy();
    let proxy = event_loop.create_proxy();
    let view = WebViewBuilder::new()
        .with_custom_protocol("kitsu".into(), |_, req| asset(req.uri().path()))
        .with_url("kitsu://localhost/index.html")
        .with_navigation_handler(|s| s == "kitsu://localhost/index.html")
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
        .with_ipc_handler(move |req| {
            if let Ok(action) = serde_json::from_str(req.body()) {
                let _ = bridge.send_event(Event::Action(action));
            }
        })
        .with_background_color((16, 17, 31, 255))
        .with_accept_first_mouse(true)
        .with_devtools(false)
        .with_incognito(true)
        .build(&window)?;
    let mut sessions = HashMap::<u32, Session>::new();
    let mut ready = false;
    event_loop.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        let _keep_menu = &menu;
        let emit = |v| send(&view, v);
        let report = |e: String| emit(json!({"event":"error","message":e}));
        let action = |name: &str| emit(json!({"event":"action","name":name}));
        let directory = |id| {
            sessions
                .get(&id)
                .and_then(Session::directory)
                .unwrap_or_else(|| store.home.clone())
        };
        match event {
            TaoEvent::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if ready && !sessions.is_empty() {
                    action("quit")
                } else {
                    *flow = ControlFlow::Exit
                }
            }
            TaoEvent::WindowEvent {
                event: WindowEvent::Focused(true),
                ..
            } => {
                if ready {
                    action("focus")
                }
            }
            TaoEvent::UserEvent(msg) => match msg {
                Event::Menu(name) => action(&name),
                Event::Output(id, buf) => {
                    if sessions.contains_key(&id) {
                        let encoded = B64.encode(buf);
                        let _ = view.evaluate_script(&format!("window.receive({id},'{encoded}')"));
                    }
                }
                Event::Exited(id, status) => {
                    if let Some(mut sh) = sessions.remove(&id) {
                        sh.reaped();
                        emit(json!({"event":"exit","id":id,"status":status}));
                    }
                }
                Event::Action(a) => match a {
                    Action::Ready => {
                        ready = true;
                        emit(json!({"event":"ready","system":store.load()}));
                    }
                    Action::Start {
                        id,
                        cols,
                        rows,
                        from,
                        custom,
                    } => {
                        if sessions.contains_key(&id) {
                            return;
                        }
                        let cwd = from
                            .map(directory)
                            .filter(|p| p.is_dir())
                            .unwrap_or_else(|| store.home.clone());
                        match Session::start(
                            id,
                            cols,
                            rows,
                            &cwd,
                            &store.prompt(),
                            custom,
                            proxy.clone(),
                        ) {
                            Ok(session) => {
                                sessions.insert(id, session);
                                emit(json!({"event":"cwd","id":id,"path":cwd}));
                            }
                            Err(e) => {
                                emit(json!({"event":"failed","id":id,"message":e.to_string()}))
                            }
                        }
                    }
                    Action::Directory { id } => {
                        if sessions.contains_key(&id) {
                            emit(json!({"event":"cwd","id":id,"path":directory(id)}))
                        }
                    }
                    Action::Check { ids, quit } => {
                        let busy = ids
                            .iter()
                            .any(|id| sessions.get(id).is_some_and(Session::busy));
                        emit(json!({"event":"checked","ids":ids,"busy":busy,"quit":quit}))
                    }
                    Action::Close { id } => {
                        sessions.remove(&id);
                    }
                    Action::Quit => {
                        sessions.clear();
                        *flow = ControlFlow::Exit
                    }
                    Action::Write { id, data } => {
                        if let Some(s) = sessions.get(&id) {
                            s.write(data.into_bytes())
                        }
                    }
                    Action::Ack { id, n } => {
                        if let Some(s) = sessions.get(&id) {
                            s.ack(n)
                        }
                    }
                    Action::Resize { id, cols, rows } => {
                        if let Some(s) = sessions.get(&id) {
                            s.resize(cols, rows)
                        }
                    }
                    Action::Save { prefs } => {
                        if let Err(e) = store.save(&prefs) {
                            report(format!("Could not save preferences. {e}"))
                        }
                    }
                    Action::Image { kind, data } => {
                        if let Err(e) = store.image(&kind, &data) {
                            report(e.to_string())
                        }
                    }
                    Action::Copy { data } => {
                        if let Err(e) = Clipboard::new().and_then(|mut c| c.set_text(data)) {
                            report(e.to_string())
                        }
                    }
                    Action::Paste => {
                        if let Ok(text) = Clipboard::new().and_then(|mut c| c.get_text()) {
                            emit(json!({"event":"paste","text":text}))
                        }
                    }
                    Action::Drag => {
                        let _ = window.drag_window();
                    }
                    Action::Zoom => window.set_maximized(!window.is_maximized()),
                    Action::Error { message } => eprintln!("UI: {message}"),
                },
            },
            TaoEvent::LoopDestroyed => sessions.clear(),
            _ => {}
        }
    })
}
