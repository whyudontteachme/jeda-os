//! jeda-setup — wizard setup awal (OOBE) Jeda OS, GTK4 + Rust.
//! Form dwibahasa: bahasa, nama, zona waktu, tema. Menyimpan pilihan
//! ke ~/.config/jeda/setup.conf dan menandai setup selesai.
use gtk4::prelude::*;
use gtk4::{Application, ApplicationWindow, Box as GtkBox, Button, CssProvider, DropDown, Entry, Label, Orientation, StringList};
use std::fs;
use std::path::PathBuf;

const CSS: &str = "
    .jeda-title { font-size: 26px; font-weight: bold; color: #f3e8d9; }
    .jeda-sub { font-size: 14px; color: #5a9c73; }
    .jeda-label { font-size: 13px; color: #cfe3d8; }
    button.jeda-primary { background: #3fa9a3; color: white; border-radius: 10px; padding: 8px 18px; }
    button.jeda-primary:hover { background: #5a9c73; }
";

fn config_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/home/jeda".into());
    PathBuf::from(home).join(".config/jeda")
}

fn main() {
    let app = Application::builder().application_id("os.jeda.Setup").build();
    app.connect_activate(build_ui);
    app.run();
}

fn build_ui(app: &Application) {
    let provider = CssProvider::new();
    provider.load_from_data(CSS);
    if let Some(display) = gtk4::gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(&display, &provider, gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION);
    }

    let title = Label::builder().label("Jeda OS Initial Setup").css_classes(["jeda-title"]).build();
    let sub = Label::builder().label("laptop lama, napas baru · Setup awal").css_classes(["jeda-sub"]).build();

    let lang_label = Label::builder().label("Language / Bahasa").css_classes(["jeda-label"]).halign(gtk4::Align::Start).build();
    let lang = DropDown::new(Some(StringList::new(&["English", "Bahasa Indonesia"])), None::<gtk4::Expression>);

    let name_label = Label::builder().label("Your name / Nama kamu").css_classes(["jeda-label"]).halign(gtk4::Align::Start).build();
    let name = Entry::builder().placeholder_text("e.g. Ntbk").build();

    let tz_label = Label::builder().label("Time zone / Zona waktu").css_classes(["jeda-label"]).halign(gtk4::Align::Start).build();
    let tz = DropDown::new(Some(StringList::new(&["Asia/Jakarta", "Asia/Makassar", "Asia/Jayapura", "Asia/Bangkok", "UTC"])), None::<gtk4::Expression>);

    let theme_label = Label::builder().label("Theme / Tema").css_classes(["jeda-label"]).halign(gtk4::Align::Start).build();
    let theme = DropDown::new(Some(StringList::new(&["Dark (Arc-Dark)", "Light (Arc)"])), None::<gtk4::Expression>);

    let status = Label::builder().label("").css_classes(["jeda-label"]).build();
    let done = Button::builder().label("Finish / Selesai").css_classes(["jeda-primary"]).build();

    let form = GtkBox::new(Orientation::Vertical, 8);
    for w in [&lang_label.clone().upcast::<gtk4::Widget>(), &lang.clone().upcast(), &name_label.clone().upcast(), &name.clone().upcast(), &tz_label.clone().upcast(), &tz.clone().upcast(), &theme_label.clone().upcast(), &theme.clone().upcast()] {
        form.append(w);
    }

    let content = GtkBox::new(Orientation::Vertical, 12);
    content.set_margin_top(24); content.set_margin_bottom(24);
    content.set_margin_start(32); content.set_margin_end(32);
    content.append(&title); content.append(&sub); content.append(&form);
    content.append(&done); content.append(&status);

    let window = ApplicationWindow::builder().application(app).title("Jeda OS Setup")
        .default_width(440).default_height(520).child(&content).build();

    let win = window.clone();
    done.connect_clicked(move |_| {
        let bahasa = if lang.selected() == 1 { "id_ID.UTF-8" } else { "en_US.UTF-8" };
        let zona = ["Asia/Jakarta","Asia/Makassar","Asia/Jayapura","Asia/Bangkok","UTC"][tz.selected() as usize];
        let tema = if theme.selected() == 1 { "Arc" } else { "Arc-Dark" };
        let dir = config_dir();
        let _ = fs::create_dir_all(&dir);
        let isi = format!("bahasa={}\nnama={}\nzona_waktu={}\ntema={}\n", bahasa, name.text(), zona, tema);
        let _ = fs::write(dir.join("setup.conf"), isi);
        let _ = fs::write(dir.join("setup-selesai"), "1\n");
        // Terapkan tema XFCE bila memungkinkan
        let _ = std::process::Command::new("jeda-theme")
            .arg(if tema == "Arc" { "light" } else { "dark" }).spawn();
        // Bahasa: tulis ke profil user
        let home = std::env::var("HOME").unwrap_or_else(|_| "/home/jeda".into());
        let profile = PathBuf::from(&home).join(".profile");
        let mut isi_profile = fs::read_to_string(&profile).unwrap_or_default();
        isi_profile.push_str(&format!("\nexport LANG={}\nexport LANGUAGE={}\n", bahasa, bahasa));
        let _ = fs::write(&profile, isi_profile);
        // Zona waktu + nama lengkap (best effort)
        let _ = std::process::Command::new("pkexec").args(["timedatectl","set-timezone",zona]).spawn();
        if !name.text().is_empty() {
            let _ = std::process::Command::new("chfn").args(["-f", name.text().as_str()]).spawn();
        }
        status.set_label("Saved. Enjoy Jeda OS! / Tersimpan. Selamat memakai Jeda OS!");
        let w = win.clone();
        gtk4::glib::timeout_add_seconds_local(2, move || { w.close(); gtk4::glib::ControlFlow::Break });
    });

    window.present();
}
