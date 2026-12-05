//! The "Legal & privacy" window: privacy, terms and credits, readable offline. Opened from the
//! small link at the bottom left and from About.

use egui::{RichText, Ui, Vec2};
use sedge_kit as kit;

pub const UPDATED: &str = "December 5, 2026";
pub const SITE: &str = "https://webhookstudioapps.netlify.app";

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Tab {
    #[default]
    Privacy,
    Terms,
    Credits,
}

/// A heading, then paragraphs. Lines starting with "• " are bullets.
struct Section {
    heading: &'static str,
    body: &'static [&'static str],
}

const PRIVACY: &[Section] = &[
    Section {
        heading: "The short version",
        body: &["Cocoon converts files on your computer. Nothing you convert is uploaded anywhere. It has no accounts, no ads, no analytics and no tracking, and it never connects to the internet on its own."],
    },
    Section {
        heading: "What Cocoon keeps on your computer",
        body: &[
            "• Your settings: the last format and options for each kind of file, where results go, the window size and the look (settings.json in Cocoon's settings folder).",
            "• Work in progress, in Cocoon's cache folder. It is removed when each conversion ends. LibreOffice also keeps its own settings for Cocoon there, apart from your own LibreOffice settings.",
            "Cocoon reads the files you give it and writes new files beside them, or in the folder you choose. It never changes or deletes your originals, and never replaces a file that's already there.",
        ],
    },
    Section {
        heading: "Programs Cocoon runs",
        body: &[
            "• FFmpeg, for video and sound. It comes with Cocoon on Windows and Mac; on Linux it is your system's copy.",
            "• LibreOffice, for documents, slides and spreadsheets, if you have it installed. Cocoon runs it in the background, on your computer.",
            "Both only read and write files on your computer while Cocoon uses them.",
        ],
    },
    Section {
        heading: "Picture details",
        body: &["Pictures Cocoon saves don't carry the camera details of the original, such as where a photo was taken or the camera model."],
    },
    Section {
        heading: "Links",
        body: &["Links in Cocoon (the website, reporting a problem, getting LibreOffice) open in your web browser only when you click them. Those sites' own policies apply there."],
    },
    Section {
        heading: "Changes",
        body: &["If this changes, the date at the top changes too, and the update ships with a new version of Cocoon."],
    },
];

const TERMS: &[Section] = &[
    Section {
        heading: "Free software",
        body: &["Cocoon is free software released under the GNU General Public License, version 2 or later (GPL-2.0-or-later). You may use, study, share and change it under that license. Its source code is on GitHub."],
    },
    Section {
        heading: "No warranty",
        body: &["As the license says, Cocoon is provided “as is”, without warranty of any kind, express or implied, including fitness for a particular purpose. Keep your originals until you have checked the results. To the extent the law allows, webhookstudios is not liable for any loss or damage from using it."],
    },
    Section {
        heading: "Your files",
        body: &["You are responsible for having the right to convert the files you give Cocoon. Converting a file doesn't change who owns it or what its license allows."],
    },
    Section {
        heading: "Names",
        body: &["FFmpeg is a trademark of Fabrice Bellard. LibreOffice is a trademark of The Document Foundation. Other names belong to their owners. webhookstudios is an independent project and is not affiliated with or endorsed by them."],
    },
];

const CREDITS: &[Section] = &[
    Section {
        heading: "Cocoon",
        body: &["© webhookstudios. Licensed under GPL-2.0-or-later."],
    },
    Section {
        heading: "Programs",
        body: &[
            "• FFmpeg (GPL), by the FFmpeg developers: video and sound. The copy that comes with Cocoon on Windows and Mac is an unchanged build; where its source code is available is listed in the licenses folder beside Cocoon.",
            "• LibreOffice (MPL-2.0), by The Document Foundation: office files. Not included; Cocoon uses your installed copy.",
        ],
    },
    Section {
        heading: "Libraries built into Cocoon",
        body: &[
            "• egui and eframe (MIT or Apache-2.0): the window.",
            "• image (MIT or Apache-2.0), with libwebp (BSD), rav1e and ravif (BSD-2-Clause): pictures.",
            "• resvg (Apache-2.0 or MIT): drawings (SVG). jxl-oxide (MIT or Apache-2.0): JPEG XL.",
            "• hayro (Apache-2.0 or MIT): drawing PDF pages. lopdf (MIT) and pdf-writer (MIT or Apache-2.0): reading and writing PDFs.",
            "• calamine (MIT), rust_xlsxwriter (MIT or Apache-2.0), csv (MIT or Unlicense): spreadsheets.",
            "• pulldown-cmark (MIT), quick-xml (MIT), zip (MIT): documents.",
            "• rfd (MIT): the system's file and folder pickers. serde (MIT or Apache-2.0).",
            "The full license texts ship with Cocoon's source code.",
        ],
    },
    Section {
        heading: "Fonts and icons",
        body: &[
            "• Young Serif, by Bastien Sozeau, under the SIL Open Font License 1.1.",
            "• Public Sans, by the U.S. Web Design System, under the SIL Open Font License 1.1.",
            "• Phosphor Icons, under the MIT License.",
        ],
    },
];

fn section(ui: &mut Ui, s: &Section) {
    let p = kit::palette(ui.ctx());
    ui.add_space(10.0);
    ui.label(kit::display(s.heading, 16.5));
    ui.add_space(2.0);
    for para in s.body {
        if let Some(b) = para.strip_prefix("• ") {
            ui.horizontal_top(|ui| {
                ui.label(RichText::new("•").color(p.muted));
                ui.add(egui::Label::new(b).wrap());
            });
        } else {
            ui.add(egui::Label::new(*para).wrap());
            ui.add_space(2.0);
        }
    }
}

/// The window body. Returns a web address to open, if a link was clicked.
pub fn show(ui: &mut Ui, tab: &mut Tab) -> Option<String> {
    let p = kit::palette(ui.ctx());
    let mut open = None;
    ui.set_width(520.0_f32.min(ui.ctx().content_rect().width() - 60.0));
    ui.horizontal(|ui| {
        for (t, label) in [(Tab::Privacy, "Privacy"), (Tab::Terms, "Terms"), (Tab::Credits, "Credits")] {
            if ui.add(egui::Button::new(label).selected(*tab == t).min_size(Vec2::new(90.0, 30.0))).clicked() {
                *tab = t;
            }
        }
    });
    ui.add_space(4.0);
    ui.label(RichText::new(format!("Last updated {UPDATED}")).size(12.5).color(p.muted));
    egui::ScrollArea::vertical().max_height(420.0).auto_shrink([false, true]).show(ui, |ui| {
        let list = match tab {
            Tab::Privacy => PRIVACY,
            Tab::Terms => TERMS,
            Tab::Credits => CREDITS,
        };
        for s in list {
            section(ui, s);
        }
        ui.add_space(8.0);
    });
    ui.separator();
    ui.horizontal(|ui| {
        ui.label(RichText::new("The website's policies:").size(13.0).color(p.muted));
        for (label, page) in [("Privacy", "privacy"), ("Terms", "terms"), ("Accessibility", "accessibility")] {
            if ui.link(RichText::new(label).size(13.0)).clicked() {
                open = Some(format!("{SITE}/{page}.html"));
            }
        }
    });
    open
}
