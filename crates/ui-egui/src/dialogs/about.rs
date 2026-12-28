//! Help ▸ About: single-page About Patronus PDF dialog (without Contributors or AI Models tabs).

use std::cell::RefCell;

use craft::behavior::IconId;
use craft::theme::Variant;
use craft::ui::buttons::Button;
use craft::ui::contract::{Bind, Gap, Props as _, RowAlign, Show as _, ShowContainer as _};
use craft::ui::dialog::{Dialog, DialogId, DialogResult, DialogStack, StackDialog, dialog_id};
use craft::ui::display::{PictureSize, Shade, Text};
use craft::ui::layout_components::{Row, Stack};
use craft::ui::list::ThumbSize;
use craft::ui::patterns::form_dialogs::{AboutImage, AboutInfo, AboutLink, AboutTab};
use craft::ui::sections::{DialogRole, FooterButton};
use egui::Ui;

use crate::PatronusPdfApp;

/// The Patronus PDF icon mark.
const MARK: &[u8] = include_bytes!("../../../../assets/app-icon/patronuspdf.svg");

/// The address of the About window's Copy button. The link row reports an activated link's
/// address and the app acts on it; this one is no web address, so it is never opened.
const COPY_LINK: &str = "patronuspdf:copy-version-info";

/// What the About window shows: Patronus PDF's name, blurb and version, the Patronus mark, and the
/// Request Support link with the Copy version info action after it. `version` is the one the
/// running app gives for itself, so the window shows the version that Copy version info copies.
fn info(version: Option<&str>) -> AboutInfo {
    let info =
        AboutInfo::new("Patronus PDF", tl!("A native PDF application written in Rust."), patronuspdf_engine::build_info::version_reported(version))
            .mark(AboutImage::svg("Patronus", MARK))
            .built_with("Rendering: hayro (bootstrap) · UI: egui · Icons: Lucide (ISC) · Fonts: Inter, JetBrains Mono, Dancing Script (OFL)");
    let copy = AboutLink::new(tl!("Copy version info").to_string(), COPY_LINK).icon(IconId::new("copy"));
    info.links(
        patronuspdf_engine::links::LINKS
            .iter()
            .map(|l| AboutLink::new(tl!(l.label).to_string(), l.url).icon(IconId::new(l.icon)))
            .chain(std::iter::once(copy)),
    )
}

/// Single-page About Patronus PDF dialog without the Contributors or AI Models tabs.
struct PatronusAboutDialog {
    id: DialogId,
    info: AboutInfo,
    link: Option<String>,
    open: bool,
}

impl PatronusAboutDialog {
    fn new(info: AboutInfo) -> Self {
        Self { id: dialog_id("help.about"), info, link: None, open: true }
    }

    fn take_link(&mut self) -> Option<String> {
        self.link.take()
    }
}

impl StackDialog for PatronusAboutDialog {
    type Result = ();

    fn id(&self) -> DialogId {
        self.id
    }

    fn key(&self) -> Option<&str> {
        Some("help.about")
    }

    fn confirm(&mut self, _: &egui::Context) -> Option<Self::Result> {
        Some(())
    }

    fn show(&mut self, ui: &mut Ui, _: &DialogStack) -> Option<DialogResult<()>> {
        let activated = RefCell::new(None::<String>);
        let info = &self.info;
        let title = format!("{} {}", tl!("About"), info.app_name.as_str());
        let shown = Dialog::new(title)
            .automation_key("about")
            .opened(Bind::bound(&mut self.open))
            .close_on_enter(true)
            .buttons([FooterButton::new(tl!("OK").to_string(), DialogRole::Accept)])
            .show(ui, |ui, _| {
                Stack::new().gap(Gap::Section).fill_width().show(ui, |ui, _| {
                    Row::new().fill_width().align(RowAlign::Center).show(ui, |ui, _| {
                        crate::brand::mark(ui, PictureSize::Thumb(ThumbSize::Small));
                    });
                    Stack::new().show(ui, |ui, _| {
                        Text::new(info.blurb.clone()).show(ui);
                        Text::new(format!("{} {}", tl!("Version"), info.version.as_str())).show(ui);
                    });
                    if !info.links.is_empty() {
                        Row::new().fill_width().align(RowAlign::Center).show(ui, |ui, _| {
                            for (at, item) in info.links.iter().enumerate() {
                                let mut button = Button::new(item.label.clone()).variant(Variant::GHOST).id_salt(("about_link", at));
                                if let Some(icon) = &item.icon {
                                    button = button.icon(icon.clone());
                                }
                                if button.show(ui).clicked() {
                                    *activated.borrow_mut() = Some(item.url.clone());
                                }
                            }
                        });
                    }
                    Text::new(info.built_with.clone()).shade(Shade::Faint).show(ui);
                });
            });
        if let Some(url) = activated.into_inner() {
            self.link = Some(url);
        }
        if !self.open || shown.output.closed.is_some() || shown.output.picked.is_some() { Some(DialogResult::Ok(())) } else { None }
    }
}

impl PatronusPdfApp {
    /// Opens the About window as a single About page (Help ▸ About, `help.about`), without the
    /// Contributors or AI Models tabs.
    pub(crate) fn open_about(&mut self, _tab: AboutTab) {
        crate::dialogs::host::open(self, PatronusAboutDialog::new(info(self.build_version.as_deref())));
    }

    /// Opens the link the user activated in the About window, the way the `help.*` link commands do.
    pub(crate) fn about_pass(&mut self, _ctx: &egui::Context) {
        let Some(url) = self.dialogs.get_mut::<PatronusAboutDialog>().and_then(PatronusAboutDialog::take_link) else {
            return;
        };
        if url == COPY_LINK {
            self.copy_about_text();
        } else {
            self.open_url(&url);
        }
    }

    /// Puts the version, build, machine and renderer on the clipboard and says so.
    fn copy_about_text(&mut self) {
        let text = patronuspdf_engine::build_info::about_text_here(
            self.build_version.as_deref(),
            self.build_commit.as_deref(),
            self.build_date.as_deref(),
            self.renderer.as_deref(),
        );
        self.cancel_text_copies();
        if self.put_text(&text) {
            self.notify_tr("Copied the version info");
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use craft::host::queue::{JobQueue, Priority, QueueOptions};
    use craft::host::{ManualJobs, Wake};
    use craft::platform::clipboard::{Clipboard, EventClipboard};

    use super::PatronusPdfApp;

    #[test]
    fn about_community_links_keep_their_icons_and_destinations() {
        let info = super::info(None);
        let blurb = info.blurb.as_str().to_ascii_lowercase();
        assert!(!blurb.contains("open-source") && !blurb.contains("open source"), "About blurb must not mention open source: {blurb}");
        assert_eq!(info.links.len(), patronuspdf_engine::links::LINKS.len() + 1);
        for (shown, expected) in info.links.iter().zip(patronuspdf_engine::links::LINKS) {
            assert_eq!(shown.url, expected.url);
            assert_eq!(shown.icon, Some(craft::behavior::IconId::new(expected.icon)));
        }
    }

    #[test]
    fn about_copy_keeps_the_report_when_an_older_document_copy_finishes() {
        for finished in [false, true] {
            let recorded = Arc::new(Mutex::new(Vec::new()));
            let writes = recorded.clone();
            let mut app = PatronusPdfApp::for_unit_tests();
            app.clipboard = Clipboard::new(EventClipboard::new(
                || 0,
                move |flavors| {
                    writes.lock().unwrap().push(flavors[0].data.clone());
                    Ok(0)
                },
            ));
            app.create_blank();
            app.text_copies = JobQueue::new(Arc::new(ManualJobs::new()), Wake::none(), QueueOptions::default());
            let id = app.views[0].id;
            app.text_copies.submit(id, Priority::BACKGROUND, |_| crate::state::CopyStep::Done("Older document text".into()));
            if finished {
                assert!(app.text_copies.finish(std::time::Duration::from_secs(1)));
            }
            app.copy_about_text();
            assert!(app.text_copies.finish(std::time::Duration::from_secs(1)));
            app.drain_text_copies(&egui::Context::default());
            let writes = recorded.lock().unwrap();
            assert_eq!(writes.len(), 1);
            assert!(std::str::from_utf8(&writes[0]).unwrap().starts_with("Patronus PDF "));
        }
    }
}
