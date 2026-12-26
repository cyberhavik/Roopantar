//! A small GTK 4 frontend. All widget pointers belong to the builder on the UI thread.
//! Only owned paths, strings and result data cross the worker boundary.
use std::{
    cell::RefCell, env, ffi::{c_char, c_void, CStr, CString}, io,
    path::PathBuf, ptr::null_mut, sync::{Arc, atomic::{AtomicUsize, Ordering}, mpsc},
};
use roopantar::*;

type W = *mut c_void;
#[link(name="libgtk-4.so.1", kind="dylib", modifiers="+verbatim")]
extern "C" {
    fn gtk_init_check() -> i32;
    fn gtk_builder_new_from_string(xml: *const c_char, length: isize) -> W;
    fn gtk_builder_get_object(builder: W, name: *const c_char) -> W;
    fn gtk_window_present(window: W);
    fn gtk_widget_set_visible(widget: W, visible: i32);
    fn gtk_widget_get_visible(widget: W) -> i32;
    fn gtk_widget_grab_focus(widget: W) -> i32;
    fn gtk_editable_get_text(entry: W) -> *const c_char;
    fn gtk_editable_set_text(entry: W, text: *const c_char);
    fn gtk_label_set_text(label: W, text: *const c_char);
    fn gtk_label_new(text: *const c_char) -> W;
    fn gtk_label_set_xalign(label: W, x: f32);
    fn gtk_widget_set_size_request(widget: W, w: i32, h: i32);
    fn gtk_widget_get_first_child(widget: W) -> W;
    fn gtk_list_box_append(list: W, row: W);
    fn gtk_list_box_remove(list: W, row: W);
    fn gtk_list_box_row_get_index(row: W) -> i32;
    fn gtk_text_view_get_buffer(widget: W) -> W;
    fn gtk_text_buffer_set_text(buffer: W, text: *const c_char, len: i32);
    fn gtk_spinner_set_spinning(widget: W, spinning: i32);
}
#[link(name="libgobject-2.0.so.0", kind="dylib", modifiers="+verbatim")]
extern "C" {
    fn g_signal_connect_data(obj: W, signal: *const c_char, callback: *const (), data: W, destroy: W, flags: u32) -> usize;
}
#[link(name="libglib-2.0.so.0", kind="dylib", modifiers="+verbatim")]
extern "C" {
    fn g_main_context_iteration(context: W, block: i32) -> i32;
    fn g_idle_add(callback: extern "C" fn(W) -> i32, data: W) -> u32;
}

fn c(s: &str) -> CString { CString::new(s.replace('\0', "�")).unwrap() }
const MODES: [&str; 6] = ["System", "Files", "Search", "Largest files", "Processes", "Network"];
const ACTIONS: [&str; 12] = ["system","files","search","large","tasks","network","refresh","home","up","path","query","cancel"];
thread_local! { static EVENTS: RefCell<Vec<usize>> = RefCell::new(Vec::new()); }
extern "C" fn click(_: W, data: W) { EVENTS.with(|q| q.borrow_mut().push(data as usize)); }
extern "C" fn open(_: W, row: W, _: W) {
    let i = unsafe { gtk_list_box_row_get_index(row) };
    if i >= 0 { EVENTS.with(|q| q.borrow_mut().push(100 + i as usize)); }
}
extern "C" fn wake(_: W) -> i32 { 0 }

struct Request { id: usize, mode: usize, root: PathBuf, query: String }
fn worker(rx: mpsc::Receiver<Request>, tx: mpsc::Sender<(usize, io::Result<View>)>, latest: Arc<AtomicUsize>) {
    for req in rx {
        let cancelled = || latest.load(Ordering::Relaxed) != req.id;
        if cancelled() { continue; }
        let result = match req.mode {
            0 => status(),
            1 => files(&req.root, &cancelled),
            2 => scan(&req.root, Some(&req.query), &cancelled),
            3 => scan(&req.root, None, &cancelled),
            4 => processes(),
            _ => network(),
        };
        if !cancelled() && tx.send((req.id, result)).is_ok() {
            // GLib schedules this on the main loop, even if it is currently asleep.
            unsafe { g_idle_add(wake, null_mut()); }
        }
    }
}

mod hub;
fn main() {
    // Choose the low-memory renderer before GTK or any worker threads start.
    if env::var_os("GSK_RENDERER").is_none() { env::set_var("GSK_RENDERER", "cairo"); }
    // GTK owns the widget tree until exit. Hiding the window ends the loop
    // without freeing widgets while queued signals are being processed.
    unsafe {
        if gtk_init_check() == 0 {
            eprintln!("No graphical display. Run roopantar for terminal tools.");
            std::process::exit(1);
        }
        hub::load_style();
        if !env::args().any(|a| matches!(a.as_str(),"--tools"|"--browse"|"--search"|"--processes"|"--smoke-test")) { hub::run(); return; }
        let xml = include_str!("desktop.ui");
        let builder = gtk_builder_new_from_string(xml.as_ptr().cast(), xml.len() as isize);
        let get = |id: &str| {
            let w = gtk_builder_get_object(builder, c(id).as_ptr());
            assert!(!w.is_null(), "Missing widget {id}");
            w
        };
        let label = |id: &str, s: &str| gtk_label_set_text(get(id), c(s).as_ptr());
        let entry = |id: &str| CStr::from_ptr(gtk_editable_get_text(get(id))).to_string_lossy().into_owned();
        let show = |id: &str, yes: bool| gtk_widget_set_visible(get(id), yes as i32);
        let busy = |yes: bool| {
            show("cancel", yes);
            gtk_spinner_set_spinning(get("spinner"), yes as i32);
        };
        for (i, id) in ACTIONS.iter().enumerate() {
            let signal = if matches!(i, 9 | 10) { "activate" } else { "clicked" };
            g_signal_connect_data(get(id), c(signal).as_ptr(), click as *const (), i as W, null_mut(), 0);
        }
        let list = get("list");
        g_signal_connect_data(list, c("row-activated").as_ptr(), open as *const (), null_mut(), null_mut(), 0);
        let buffer = gtk_text_view_get_buffer(get("output"));
        let window = get("window");
        hub::tool_style(window);
        let home = env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"));
        let mut root = home.clone();
        let mut mode = 0;
        let mut rows = Vec::<(bool, PathBuf)>::new();
        let generation = Arc::new(AtomicUsize::new(0));
        let latest = generation.clone();
        let (send, requests) = mpsc::channel();
        let (results, recv) = mpsc::channel();
        std::thread::spawn(move || worker(requests, results, latest));
        let smoke = env::args().any(|a| a == "--smoke-test");
        if smoke {
            root = env::current_dir().unwrap();
            gtk_editable_set_text(get("query"), c("main.rs").as_ptr());
        }
        gtk_window_present(window);
        let initial=env::args().find_map(|a|match a.as_str(){"--browse"=>Some(1),"--search"=>Some(2),"--processes"=>Some(4),_=>None}).unwrap_or(0);
        click(null_mut(), initial as W);
        while gtk_widget_get_visible(window) != 0 {
            let actions = EVENTS.with(|q| std::mem::take(&mut *q.borrow_mut()));
            for action in actions {
                match action {
                    0..=5 => mode = action,
                    7 => root = home.clone(),
                    8 => { if !root.pop() { root = PathBuf::from("/"); } }
                    9 => {
                        let path = PathBuf::from(entry("path"));
                        root = if path.is_absolute() { path } else { root.join(path) };
                    }
                    100.. => match rows.get(action - 100) {
                        Some((false, p)) => root = p.clone(),
                        _ => continue,
                    },
                    _ => {}
                }
                let id = generation.fetch_add(1, Ordering::Relaxed) + 1;
                busy(false);
                if action == 11 { label("note", "Cancelled"); continue; }
                for (i,id) in ACTIONS[..6].iter().enumerate(){hub::highlight(get(id),i==mode)}
                label("title", MODES[mode]);
                show("location", (1..=3).contains(&mode));
                show("query", mode == 2);
                show("folders", mode == 1);
                show("report", mode != 1);
                gtk_editable_set_text(get("path"), c(&root.to_string_lossy()).as_ptr());
                gtk_text_buffer_set_text(buffer, c("").as_ptr(), 0);
                rows.clear();
                loop {
                    let child = gtk_widget_get_first_child(list);
                    if child.is_null() { break; }
                    gtk_list_box_remove(list, child);
                }
                let query = entry("query");
                if mode == 2 && query.is_empty() {
                    gtk_widget_grab_focus(get("query"));
                    label("note", "Enter a name and press Return to search");
                    continue;
                }
                busy(true);
                label("note", "Reading…");
                send.send(Request { id, mode, root: root.clone(), query }).unwrap();
            }
            while let Ok((id, result)) = recv.try_recv() {
                if id != generation.load(Ordering::Relaxed) { continue; }
                busy(false);
                match result {
                    Err(e) => {
                        if smoke { panic!("{e}"); }
                        label("note", &e.to_string());
                    }
                    Ok(view) => {
                        if smoke {
                            assert!(!view.text.is_empty() || !view.files.is_empty());
                            println!("{} ready", MODES[mode]);
                        }
                        rows = view.files;
                        for (file, path) in &rows {
                            let name = clean(&path.file_name().unwrap_or_default().to_string_lossy());
                            let text = format!("  {}  {name}", if *file { "·" } else { "▸" });
                            let row = gtk_label_new(c(&text).as_ptr());
                            gtk_label_set_xalign(row, 0.);
                            gtk_widget_set_size_request(row, -1, 30);
                            gtk_list_box_append(list, row);
                        }
                        let text = if view.text.is_empty() { "No results" } else { &view.text };
                        gtk_text_buffer_set_text(buffer, c(text).as_ptr(), -1);
                        label("note", if view.note.is_empty() { "Read-only snapshot   ·   Refresh to update" } else { &view.note });
                        if smoke {
                            if mode == 5 { return; }
                            click(null_mut(), (mode + 1) as W);
                            g_idle_add(wake, null_mut());
                        }
                    }
                }
            }
            g_main_context_iteration(null_mut(), 1);
        }
    }
}
