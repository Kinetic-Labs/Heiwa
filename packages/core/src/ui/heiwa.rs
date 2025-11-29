use adw::{prelude::*, Application, ApplicationWindow, HeaderBar, WindowTitle};
use gtk::{
    gdk, gio, glib, pango,
    ColumnView, ColumnViewColumn, FileDialog, ListItem, Orientation, Paned,
    ScrolledWindow, SignalListItemFactory, SingleSelection, TextBuffer, TextView,
    TreeExpander, TreeListModel, TreeListRow
};
use std::cell::{RefCell, Cell};
use std::path::{Path, PathBuf};
use std::rc::Rc;

const APP_ID: &str = "dev.thoq.heiwa";

const RUST_KEYWORDS: &[&str] = &[
    "fn", "let", "mut", "if", "else", "match", "return", "use", "mod", "pub", "struct", "enum",
    "trait", "impl", "for", "while", "loop", "break", "continue", "in", "crate", "super", "self",
    "Self", "as", "where", "type", "const", "static", "async", "await", "move", "ref", "dyn",
    "Box", "Option", "Result", "String", "Vec", "HashMap",
];

mod file_item {
    use glib::prelude::*;
    use glib::subclass::prelude::*;
    use std::cell::RefCell;

    #[derive(Default)]
    pub struct FileItemInner {
        pub icon_name: RefCell<String>,
        pub name: RefCell<String>,
        pub path: RefCell<String>,
        pub is_dir: RefCell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for FileItemInner {
        const NAME: &'static str = "HeiwaFileItem";
        type Type = FileItem;
        type ParentType = glib::Object;
    }

    impl ObjectImpl for FileItemInner {
        fn properties() -> &'static [glib::ParamSpec] {
            use once_cell::sync::Lazy;
            static PROPERTIES: Lazy<Vec<glib::ParamSpec>> = Lazy::new(|| {
                vec![
                    glib::ParamSpecString::builder("icon-name").build(),
                    glib::ParamSpecString::builder("name").build(),
                    glib::ParamSpecString::builder("path").build(),
                    glib::ParamSpecBoolean::builder("is-dir").build(),
                ]
            });
            PROPERTIES.as_ref()
        }

        fn set_property(&self, _id: usize, value: &glib::Value, pspec: &glib::ParamSpec) {
            match pspec.name() {
                "icon-name" => *self.icon_name.borrow_mut() = value.get().unwrap(),
                "name" => *self.name.borrow_mut() = value.get().unwrap(),
                "path" => *self.path.borrow_mut() = value.get().unwrap(),
                "is-dir" => *self.is_dir.borrow_mut() = value.get().unwrap(),
                _ => unimplemented!(),
            }
        }

        fn property(&self, _id: usize, pspec: &glib::ParamSpec) -> glib::Value {
            match pspec.name() {
                "icon-name" => self.icon_name.borrow().to_value(),
                "name" => self.name.borrow().to_value(),
                "path" => self.path.borrow().to_value(),
                "is-dir" => self.is_dir.borrow().to_value(),
                _ => unimplemented!(),
            }
        }
    }

    glib::wrapper! {
        pub struct FileItem(ObjectSubclass<FileItemInner>);
    }

    impl FileItem {
        pub fn new(icon_name: &str, name: &str, path: &str, is_dir: bool) -> Self {
            glib::Object::builder()
                .property("icon-name", icon_name)
                .property("name", name)
                .property("path", path)
                .property("is-dir", is_dir)
                .build()
        }
    }
}

use file_item::FileItem;
use crate::ui::App;

struct UiState {
    window_title: WindowTitle,
    buffer: TextBuffer,
    current_file: RefCell<Option<PathBuf>>,
    language_name: RefCell<String>,
    root_model: gio::ListStore,
    column_view: ColumnView,
    stack: gtk::Stack,
}

fn get_language_name(path: &PathBuf) -> String {
    match path.extension().and_then(|s| s.to_str()) {
        Some("rs") => "Rust", Some("py") => "Python", Some("js") => "JavaScript", Some("ts") => "TypeScript",
        Some("c") => "C", Some("cpp") | Some("cc") | Some("cxx") | Some("c++") => "C++",
        Some("h") | Some("hpp") => "C/C++ Header", Some("go") => "Go", Some("java") => "Java",
        Some("md") => "Markdown", Some("toml") => "TOML", Some("json") => "JSON",
        Some("yaml") | Some("yml") => "YAML", Some("xml") => "XML", Some("html") | Some("htm") => "HTML",
        Some("css") => "CSS", Some("sh") => "Shell", Some("bash") => "Bash", Some("zsh") => "Zsh",
        Some("lua") => "Lua", Some("rb") => "Ruby", Some("php") => "PHP", Some("swift") => "Swift",
        Some("kt") | Some("kts") => "Kotlin", Some("scala") => "Scala", Some("r") => "R",
        Some("m") => "Objective-C", Some("mm") => "Objective-C++", Some("cs") => "C#", Some("fs") => "F#",
        Some("ex") | Some("exs") => "Elixir", Some("vim") => "VimScript", Some("dart") => "Dart",
        Some("jl") => "Julia", Some("cr") => "Crystal", Some("nim") => "Nim", Some("v") => "V",
        Some("zig") => "Zig", Some("scm") | Some("lisp") | Some("cl") => "Lisp", Some("ml") => "OCaml",
        _ => "Text",
    }.to_string()
}

pub struct Heiwa {
    app: Application,
}

impl App for Heiwa {
    fn new() -> Self {
        Self {
            app: Application::builder().application_id(APP_ID).build(),
        }
    }

    fn run(&self) {
        self.app.connect_activate(|app| {
            Self::build_ui(app);
        });
        self.app.run();
    }
}

impl Heiwa {
    fn build_ui(app: &Application) {
        let root_model = gio::ListStore::new::<FileItem>();

        let window_title = WindowTitle::new(env!("CARGO_PKG_DESCRIPTION"), "Text");
        let buffer = TextBuffer::new(None);
        let column_view = ColumnView::default();

        column_view.add_css_class("compact-tree");

        let placeholder = gtk::Box::new(Orientation::Vertical, 12);
        placeholder.set_halign(gtk::Align::Center);
        placeholder.set_valign(gtk::Align::Center);
        placeholder.set_margin_start(24);
        placeholder.set_margin_end(24);

        let placeholder_icon = gtk::Image::from_icon_name("folder-symbolic");
        placeholder_icon.set_pixel_size(64);
        placeholder_icon.add_css_class("dim-label");

        let placeholder_label = gtk::Label::new(Some("Open a folder to start"));
        placeholder_label.add_css_class("dim-label");
        placeholder_label.add_css_class("title-4");

        placeholder.append(&placeholder_icon);
        placeholder.append(&placeholder_label);

        let stack = gtk::Stack::new();
        stack.add_child(&placeholder);

        let ui_state = Rc::new(UiState {
            window_title,
            buffer,
            current_file: RefCell::new(None),
            language_name: RefCell::new("Text".to_string()),
            root_model: root_model.clone(),
            column_view: column_view.clone(),
            stack: stack.clone(),
        });

        let paned = Paned::builder().orientation(Orientation::Horizontal).build();
        paned.set_position(250);

        let sidebar = ScrolledWindow::new();
        sidebar.set_min_content_width(300);
        sidebar.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
        paned.set_start_child(Some(&sidebar));

        stack.add_child(&column_view);
        ui_state.column_view.set_visible(false);

        sidebar.set_child(Some(&stack));

        let tree_model = TreeListModel::new(
            root_model.clone(),
            false,
            false,
            move |item| {
                let file_item = item.downcast_ref::<FileItem>().unwrap();
                if file_item.property::<bool>("is-dir") {
                    let path = PathBuf::from(file_item.property::<String>("path"));
                    let children = gio::ListStore::new::<FileItem>();
                    Self::populate_model(&children, &path);
                    Some(children.upcast())
                } else {
                    None
                }
            },
        );

        let selection = SingleSelection::new(Some(tree_model));
        ui_state.column_view.set_model(Some(&selection));

        let icon_factory = SignalListItemFactory::new();
        icon_factory.connect_setup(|_, list_item| {
            let list_item = list_item.downcast_ref::<ListItem>().unwrap();
            let expander = TreeExpander::new();
            let image = gtk::Image::new();
            expander.set_child(Some(&image));
            expander.set_margin_start(4);
            list_item.set_child(Some(&expander));
        });
        icon_factory.connect_bind(|_, list_item| {
            let list_item = list_item.downcast_ref::<ListItem>().unwrap();
            let item = list_item.item().and_downcast::<TreeListRow>().unwrap();
            let file_item = item.item().and_downcast::<FileItem>().unwrap();
            let icon_name: String = file_item.property("icon-name");
            let expander = list_item.child().and_downcast::<TreeExpander>().unwrap();
            expander.set_list_row(Some(&item));
            let image = expander.child().and_downcast::<gtk::Image>().unwrap();
            image.set_icon_name(Some(&icon_name));
            image.set_pixel_size(16);
        });

        let icon_column = ColumnViewColumn::new(None, Some(icon_factory));
        icon_column.set_expand(false);
        ui_state.column_view.append_column(&icon_column);

        let name_factory = SignalListItemFactory::new();
        name_factory.connect_setup(|_, list_item| {
            let list_item = list_item.downcast_ref::<ListItem>().unwrap();
            let label = gtk::Label::new(None);
            label.set_xalign(0.0);
            label.set_ellipsize(pango::EllipsizeMode::End);
            list_item.set_child(Some(&label));
        });
        name_factory.connect_bind(|_, list_item| {
            let list_item = list_item.downcast_ref::<ListItem>().unwrap();
            let item = list_item.item().and_downcast::<TreeListRow>().unwrap();
            let file_item = item.item().and_downcast::<FileItem>().unwrap();
            let name: String = file_item.property("name");
            let label = list_item.child().and_downcast::<gtk::Label>().unwrap();
            label.set_text(&name);
        });

        let name_column = ColumnViewColumn::new(None, Some(name_factory));
        name_column.set_expand(true);
        ui_state.column_view.append_column(&name_column);
        ui_state.column_view.set_hexpand(true);

        let content = gtk::Box::new(Orientation::Vertical, 0);
        let header = HeaderBar::builder().title_widget(&ui_state.window_title).build();
        let open_button = gtk::Button::from_icon_name("document-open-symbolic");
        open_button.set_tooltip_text(Some("Open Folder"));
        header.pack_start(&open_button);
        content.append(&header);

        let scrolled_window = ScrolledWindow::new();
        scrolled_window.set_hexpand(true);
        scrolled_window.set_vexpand(true);
        content.append(&scrolled_window);

        let text_view = TextView::new();
        text_view.set_monospace(true);
        text_view.set_vexpand(true);
        text_view.set_hexpand(true);
        text_view.set_accepts_tab(true);
        text_view.add_css_class("editor-text-view");
        text_view.set_buffer(Some(&ui_state.buffer));

        let provider = gtk::CssProvider::new();
        provider.load_from_string(
            include_str!("./css/main.css")
        );
        gtk::style_context_add_provider_for_display(
            &gdk::Display::default().expect("Display not found"),
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );

        scrolled_window.set_child(Some(&text_view));
        paned.set_end_child(Some(&content));
        paned.set_resize_end_child(true);
        paned.set_shrink_end_child(false);

        Self::create_tags(&ui_state.buffer);
        ui_state.buffer.set_text(include_str!("./templates/rust.heiwa"));
        *ui_state.language_name.borrow_mut() = "Rust".to_string();
        Self::apply_syntax_highlighting(&ui_state.buffer, "Rust");

        let window = ApplicationWindow::builder()
            .application(app)
            .content(&paned)
            .default_width(1280) // todo: scale to half the screen size
            .default_height(800)
            .build();

        open_button.set_action_name(Some("app.open"));

        let highlight_scheduled = Rc::new(RefCell::new(None::<glib::SourceId>));
        let highlight_generation = Rc::new(Cell::new(0u64));
        let ui_state_clone = ui_state.clone();
        let highlight_scheduled_sel = highlight_scheduled.clone();
        let highlight_generation_sel = highlight_generation.clone();
        let selection = ui_state.column_view.model().unwrap().downcast::<SingleSelection>().unwrap();
        selection.connect_selection_changed(move |selection, _, _| {
            if let Some(item) = selection.selected_item() {
                let row = item.downcast::<TreeListRow>().unwrap();
                let file_item = row.item().and_downcast::<FileItem>().unwrap();
                let is_dir: bool = file_item.property("is-dir");

                if !is_dir {
                    let path: String = file_item.property("path");
                    let path_buf = PathBuf::from(path);

                    match std::fs::read_to_string(&path_buf) {
                        Ok(content) => {
                            let _ = highlight_scheduled_sel.borrow_mut().take();
                            let new_gen = highlight_generation_sel.get().wrapping_add(1);
                            highlight_generation_sel.set(new_gen);

                            let lang_name = get_language_name(&path_buf);

                            *ui_state_clone.language_name.borrow_mut() = lang_name.clone();
                            ui_state_clone.buffer.set_text(&content);
                            ui_state_clone.window_title.set_subtitle(&lang_name);
                            *ui_state_clone.current_file.borrow_mut() = Some(path_buf);

                            Self::apply_syntax_highlighting(&ui_state_clone.buffer, &lang_name);
                        }
                        Err(e) => {
                            eprintln!("Failed to read file: {}", e);
                        }
                    }
                }
            }
        });

        let language_name_clone = ui_state.language_name.clone();
        let gen_for_changed = highlight_generation.clone();
        let scheduled_for_changed = highlight_scheduled.clone();

        ui_state.buffer.connect_changed(move |buf| {
            let _ = scheduled_for_changed.borrow_mut().take();

            let buffer_for_highlight = buf.clone();
            let lang = language_name_clone.borrow().clone();
            let my_gen = gen_for_changed.get().wrapping_add(1);
            gen_for_changed.set(my_gen);
            let gen_for_timer = gen_for_changed.clone();
            let scheduled_for_timer = scheduled_for_changed.clone();

            let source_id = glib::timeout_add_local_once(
                std::time::Duration::from_millis(200),
                move || {
                    if gen_for_timer.get() == my_gen {
                        Self::apply_syntax_highlighting(&buffer_for_highlight, &lang);
                    }
                    let _ = scheduled_for_timer.borrow_mut().take();
                },
            );

            *scheduled_for_changed.borrow_mut() = Some(source_id);
        });

        let window_weak_for_actions = window.downgrade();
        let open_action = gio::SimpleAction::new("open", None);
        let ui_state_for_open = ui_state.clone();
        open_action.connect_activate(move |_, _| {
            if let Some(window) = window_weak_for_actions.upgrade() {
                let file_dialog = FileDialog::builder()
                    .title("Open Folder")
                    .modal(true)
                    .build();
                let value = ui_state_for_open.clone();
                file_dialog.select_folder(
                    Some(&window),
                    None::<&gio::Cancellable>,
                    move |result| {
                        if let Ok(folder) = result {
                            if let Some(path) = folder.path() {
                                value.root_model.remove_all();
                                Self::populate_model(&value.root_model, &path);
                                value.column_view.set_visible(true);
                                value.stack.set_visible_child(&value.column_view);
                            }
                        }
                    },
                );
            }
        });
        app.add_action(&open_action);
        app.set_accels_for_action("app.open", &["<Control>o", "<Meta>o"]);

        let save_action = gio::SimpleAction::new("save", None);
        let ui_state_for_save = ui_state.clone();
        let window_weak_for_save = window.downgrade();
        save_action.connect_activate(move |_, _| {
            let start_iter = ui_state_for_save.buffer.start_iter();
            let end_iter = ui_state_for_save.buffer.end_iter();
            let text = ui_state_for_save
                .buffer
                .text(&start_iter, &end_iter, true)
                .to_string();

            if let Some(path) = ui_state_for_save.current_file.borrow().clone() {
                if let Err(e) = std::fs::write(&path, text) {
                    eprintln!("Failed to save file '{}': {}", path.display(), e);
                }
            } else if let Some(window) = window_weak_for_save.upgrade() {
                let file_dialog = FileDialog::builder()
                    .title("Save File")
                    .modal(true)
                    .build();
                let ui_state_clone = ui_state_for_save.clone();
                file_dialog.save(
                    Some(&window),
                    None::<&gio::Cancellable>,
                    move |result| {
                        match result {
                            Ok(file) => {
                                if let Some(path) = file.path() {
                                    if let Err(e) = std::fs::write(&path, &text) {
                                        eprintln!("Failed to save file '{}': {}", path.display(), e);
                                    } else {
                                        *ui_state_clone.current_file.borrow_mut() = Some(path.clone());
                                        let lang = get_language_name(&path);
                                        *ui_state_clone.language_name.borrow_mut() = lang.clone();
                                        ui_state_clone.window_title.set_subtitle(&lang);
                                    }
                                }
                            }
                            Err(err) => {
                                eprintln!("Save dialog error: {}", err);
                            }
                        }
                    },
                );
            }
        });
        app.add_action(&save_action);
        app.set_accels_for_action("app.save", &["<Control>s", "<Meta>s"]);

        let action = gio::SimpleAction::new("quit", None);
        let app_clone = app.clone();
        action.connect_activate(move |_, _| {
            app_clone.quit();
        });
        app.add_action(&action);
        app.set_accels_for_action("app.quit", &["<Control>q", "<Meta>q"]);

        window.present();
    }

    fn populate_model(store: &gio::ListStore, path: &Path) {
        if let Ok(entries) = std::fs::read_dir(path) {
            let mut entries: Vec<_> = entries.filter_map(Result::ok)
                .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
                .collect();

            entries.sort_by_key(|e| {
                let is_dir = e.path().is_dir();
                (std::cmp::Reverse(is_dir), e.file_name())
            });

            for entry in entries {
                let path = entry.path();
                let is_dir = path.is_dir();
                let name = entry.file_name().to_string_lossy().to_string();
                let full_path = path.to_string_lossy().to_string();

                let icon_name = if is_dir {
                    "folder-symbolic"
                } else {
                    "text-x-generic-symbolic"
                };

                let file_item = FileItem::new(&icon_name, &name, &full_path, is_dir);
                store.append(&file_item);
            }
        }
    }

    fn create_tags(buffer: &TextBuffer) {
        let tag_table = buffer.tag_table();

        let keyword_tag = gtk::TextTag::new(Some("keyword"));
        keyword_tag.set_foreground_rgba(Some(&gdk::RGBA::new(0.8706, 0.6471, 0.5176, 1.0)));
        keyword_tag.set_weight(700);
        tag_table.add(&keyword_tag);

        let string_tag = gtk::TextTag::new(Some("string"));
        string_tag.set_foreground_rgba(Some(&gdk::RGBA::new(0.416, 0.671, 0.451, 1.0)));
        tag_table.add(&string_tag);

        let comment_tag = gtk::TextTag::new(Some("comment"));
        comment_tag.set_foreground_rgba(Some(&gdk::RGBA::new(0.478, 0.494, 0.522, 1.0)));
        comment_tag.set_style(pango::Style::Italic);
        tag_table.add(&comment_tag);

        let number_tag = gtk::TextTag::new(Some("number"));
        number_tag.set_foreground_rgba(Some(&gdk::RGBA::new(0.169, 0.671, 0.722, 1.0)));
        tag_table.add(&number_tag);
    }

    fn apply_syntax_highlighting(buffer: &TextBuffer, language: &str) {
        let start_iter = buffer.start_iter();
        let end_iter = buffer.end_iter();

        buffer.remove_all_tags(&start_iter, &end_iter);

        Self::highlight_strings(buffer);
        Self::highlight_comments(buffer);
        Self::highlight_numbers(buffer);

        if language == "Rust" {
            Self::highlight_keywords(buffer, RUST_KEYWORDS);
        }
    }

    fn highlight_keywords(buffer: &TextBuffer, keywords: &[&str]) {
        for keyword in keywords {
            let mut search_start = buffer.start_iter();

            loop {
                if let Some((match_start, match_end)) = search_start.forward_search(
                    keyword,
                    gtk::TextSearchFlags::CASE_INSENSITIVE,
                    None,
                ) {
                    if match_start.starts_word() && match_end.ends_word() {
                        buffer.apply_tag_by_name("keyword", &match_start, &match_end);
                    }

                    search_start = match_end;
                } else {
                    break;
                }
            }
        }
    }

    fn highlight_strings(buffer: &TextBuffer) {
        let text = buffer
            .text(&buffer.start_iter(), &buffer.end_iter(), true)
            .to_string();
        let mut in_string = false;
        let mut string_start = None;
        let mut escaped = false;

        for (i, ch) in text.char_indices() {
            if escaped {
                escaped = false;
                continue;
            }

            if ch == '\\' {
                escaped = true;
                continue;
            }

            if ch == '"' {
                if !in_string {
                    in_string = true;
                    string_start = Some(i);
                } else if let Some(start) = string_start {
                    let start_iter = buffer.iter_at_offset(start as i32);
                    let end_iter = buffer.iter_at_offset((i + 1) as i32);
                    buffer.apply_tag_by_name("string", &start_iter, &end_iter);
                    in_string = false;
                    string_start = None;
                }
            }
        }
    }

    fn highlight_comments(buffer: &TextBuffer) {
        let text = buffer
            .text(&buffer.start_iter(), &buffer.end_iter(), true)
            .to_string();

        for (line_idx, line) in text.lines().enumerate() {
            if let Some(pos) = line.find("//") {
                if let Some(start_iter) =
                    buffer.iter_at_line_offset(line_idx as i32, pos as i32)
                {
                    let mut end_iter = start_iter.clone();
                    end_iter.forward_to_line_end();
                    buffer.apply_tag_by_name("comment", &start_iter, &end_iter);
                }
            }
        }
    }

    fn highlight_numbers(buffer: &TextBuffer) {
        let text = buffer
            .text(&buffer.start_iter(), &buffer.end_iter(), true)
            .to_string();

        for (line_idx, line) in text.lines().enumerate() {
            let chars: Vec<char> = line.chars().collect();
            let mut i = 0;

            while i < chars.len() {
                if chars[i].is_ascii_digit() {
                    let start = i;
                    while i < chars.len() && chars[i].is_ascii_digit() {
                        i += 1;
                    }

                    if let (Some(start_iter), Some(end_iter)) = (
                        buffer.iter_at_line_offset(line_idx as i32, start as i32),
                        buffer.iter_at_line_offset(line_idx as i32, i as i32),
                    ) {
                        buffer.apply_tag_by_name("number", &start_iter, &end_iter);
                    }
                } else {
                    i += 1;
                }
            }
        }
    }
}
