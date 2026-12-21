//! jeda-welcome — welcome app Jeda OS (GUI GTK4).
//!
//! Komponen Rust pertama Jeda OS: menyambut pengguna saat login pertama,
//! menampilkan info sistem ringkas, dan memberi jalan pintas ke update,
//! pengaturan XFCE, dan tips hemat RAM untuk laptop low-end.

use gtk4::prelude::*;
use gtk4::{
    Application, ApplicationWindow, Box as GtkBox, Button, CheckButton, CssProvider, Label,
    MessageDialog, Orientation,
};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const APP_ID: &str = "os.jeda.Welcome";

fn id_lang() -> bool {
    std::env::var("LANG").map(|l| l.starts_with("id")).unwrap_or(false)
}
fn t(en: &'static str, id: &'static str) -> &'static str {
    if id_lang() { id } else { en }
}

const CSS: &str = "
    .jeda-title { font-size: 28px; font-weight: bold; color: #f3e8d9; }
    .jeda-tagline { font-size: 14px; color: #5a9c73; }
    .jeda-info { font-size: 13px; color: #cfe3d8; }
    button.jeda-primary {
        background: #3fa9a3; color: white; border-radius: 10px; padding: 8px 16px;
    }
    button.jeda-primary:hover { background: #5a9c73; }
";

fn main() {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run();
}

fn build_ui(app: &Application) {
    load_css();

    let title = Label::builder()
        .label(t("Welcome to Jeda OS", "Selamat datang di Jeda OS"))
        .css_classes(["jeda-title"])
        .build();

    let tagline = Label::builder()
        .label("laptop lama, napas baru")
        .css_classes(["jeda-tagline"])
        .build();

    let info = Label::builder()
        .label(system_info())
        .css_classes(["jeda-info"])
        .justify(gtk4::Justification::Center)
        .build();

    let update_btn = Button::builder()
        .label(t("Check & install updates", "Cek & pasang update"))
        .css_classes(["jeda-primary"])
        .build();
    update_btn.connect_clicked(|_| {
        spawn(
            "xfce4-terminal",
            &["--hold", "--command=bash -c 'sudo apt update && sudo apt upgrade; echo; echo Done. Close this window when finished. / Selesai. Tutup jendela ini bila sudah.'"],
        );
    });

    let settings_btn = Button::with_label(t("Open XFCE settings", "Buka pengaturan XFCE"));
    settings_btn.connect_clicked(|_| spawn("xfce4-settings-manager", &[]));

    let tips_btn = Button::with_label(t("RAM saving tips", "Tips hemat RAM"));
    tips_btn.connect_clicked(show_tips);

    let tema_btn = Button::with_label(t("Light/dark theme", "Tema terang/gelap"));
    tema_btn.connect_clicked(|_| {
        let home = PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let light = ["theme", "tema"].iter().any(|f| {
            std::fs::read_to_string(home.join(".config/jeda").join(f))
                .map(|v| matches!(v.trim(), "light" | "terang")).unwrap_or(false)
        });
        spawn("jeda-theme", &[if light { "dark" } else { "light" }]);
    });

    let autostart = CheckButton::with_label(t("Show at login", "Tampilkan saat login"));
    autostart.set_active(autostart_enabled());
    autostart.connect_toggled(|check| set_autostart(check.is_active()));

    let potato_btn = Button::with_label(t("Potato Mode on/off", "Mode Kentang on/off"));
    potato_btn.connect_clicked(|_| {
        let on = std::fs::read_to_string(
            PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".config/jeda/potato"),
        ).map(|v| v.trim() == "on").unwrap_or(false);
        spawn("jeda-potato", &[if on { "off" } else { "on" }]);
    });

    let clean_btn = Button::with_label(t("Clean caches", "Bersihkan cache"));
    clean_btn.connect_clicked(|_| {
        spawn("xfce4-terminal", &["--hold", "--command=jeda-clean"]);
    });

    let buttons = GtkBox::new(Orientation::Horizontal, 8);
    buttons.set_halign(gtk4::Align::Center);
    buttons.append(&update_btn);
    buttons.append(&settings_btn);
    buttons.append(&tips_btn);
    buttons.append(&tema_btn);

    let buttons2 = GtkBox::new(Orientation::Horizontal, 8);
    buttons2.set_halign(gtk4::Align::Center);
    buttons2.append(&potato_btn);
    buttons2.append(&clean_btn);

    let content = GtkBox::new(Orientation::Vertical, 12);
    content.set_margin_top(28);
    content.set_margin_bottom(28);
    content.set_margin_start(32);
    content.set_margin_end(32);
    content.append(&title);
    content.append(&tagline);
    content.append(&info);
    content.append(&buttons);
    content.append(&buttons2);
    content.append(&autostart);

    let window = ApplicationWindow::builder()
        .application(app)
        .title("Jeda OS")
        .default_width(560)
        .default_height(400)
        .resizable(false)
        .child(&content)
        .build();
    window.present();
}

fn load_css() {
    let provider = CssProvider::new();
    provider.load_from_data(CSS);
    if let Some(display) = gtk4::gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

fn spawn(program: &str, args: &[&str]) {
    if let Err(err) = Command::new(program).args(args).spawn() {
        eprintln!("failed to run {program}: {err}");
    }
}

fn show_tips(button: &Button) {
    let Some(parent) = button
        .root()
        .and_then(|root| root.downcast::<ApplicationWindow>().ok())
    else {
        return;
    };
    let dialog = MessageDialog::builder()
        .transient_for(&parent)
        .modal(true)
        .message_type(gtk4::MessageType::Info)
        .buttons(gtk4::ButtonsType::Ok)
        .text(t("RAM saving tips for potato laptops", "Tips hemat RAM buat laptop kentang"))
        .secondary_text(t(
            "• Close unused browser tabs, they eat the most RAM.\n\
             • Turn on Potato Mode to disable compositing and shadows.\n\
             • Use the lightweight Jeda OS apps (Mousepad, Thunar, Ristretto).\n\
             • Under 4 GB RAM, consider a 2 GB swapfile.",
            "• Tutup tab browser yang nggak dipakai, itu pemakan RAM terbesar.\n\
             • Nyalakan Mode Kentang buat matikan compositing dan bayangan.\n\
             • Pakai aplikasi ringan bawaan Jeda OS (Mousepad, Thunar, Ristretto).\n\
             • Kalau RAM di bawah 4 GB, pertimbangkan tambah swapfile 2 GB.",
        ))
        .build();
    dialog.connect_response(|dialog, _| dialog.close());
    dialog.present();
}

/// Info sistem ringkas dari /proc, tanpa dependensi tambahan.
fn system_info() -> String {
    let hostname = fs::read_to_string("/etc/hostname")
        .unwrap_or_else(|_| "jeda".to_string())
        .trim()
        .to_string();
    let ram_gb = mem_total_kb() as f64 / 1_048_576.0;
    let uptime_min = uptime_seconds() / 60;
    if id_lang() { format!("Mesin: {hostname}  •  RAM: {ram_gb:.1} GB  •  Nyala: {uptime_min} menit") } else { format!("Machine: {hostname}  •  RAM: {ram_gb:.1} GB  •  Up: {uptime_min} min") }
}

fn mem_total_kb() -> u64 {
    let Ok(meminfo) = fs::read_to_string("/proc/meminfo") else {
        return 0;
    };
    for line in meminfo.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            return rest
                .split_whitespace()
                .next()
                .and_then(|value| value.parse().ok())
                .unwrap_or(0);
        }
    }
    0
}

fn uptime_seconds() -> u64 {
    fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|text| {
            text.split_whitespace()
                .next()
                .and_then(|value| value.parse::<f64>().ok())
        })
        .map(|seconds| seconds as u64)
        .unwrap_or(0)
}

fn autostart_path() -> Option<PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(config.join("autostart").join("jeda-welcome.desktop"))
}

fn autostart_enabled() -> bool {
    autostart_path().is_some_and(|path| path.exists())
}

fn set_autostart(enabled: bool) {
    let Some(path) = autostart_path() else {
        return;
    };
    if enabled {
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let entry = "[Desktop Entry]\n\
                     Type=Application\n\
                     Name=Jeda Welcome\n\
                     Comment=Jeda OS welcome screen\n\
                     Exec=jeda-welcome\n\
                     X-GNOME-Autostart-enabled=true\n";
        let _ = fs::write(&path, entry);
    } else {
        let _ = fs::remove_file(&path);
    }
}
