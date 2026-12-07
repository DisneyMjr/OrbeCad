//! Support and community links: the PIX and TikTok pills in the title bar before Report a bug, the
//! Help menu entries, the About window's buttons and the start page's links all come from [`LINKS`].
//! TikTok opens in the system browser; PIX copies the payment key to the clipboard.
//!
//! The title bar's pills follow two preferences (Preferences › General › Community, both on by
//! default). The small × inside a pill turns its preference off. The Help menu, About and the start
//! page keep their links whatever those preferences say.

use crate::SolveApp;
use crate::prefs::Prefs;

pub const PIX_KEY: &str = "37999129477";
pub const TIKTOK_URL: &str = "https://www.tiktok.com/@disneymkt";

#[derive(Clone, Copy)]
pub enum Action {
    Open(&'static str),
    Donate,
}

/// One link and every place that shows it.
pub struct Link {
    /// The id the Help menu and the start page's links go by.
    pub id: &'static str,
    pub action: Action,
    pub target: &'static str,
    /// The icon master (`crates/look/icons/design/svg/flat`): the service's brand mark.
    pub icon: &'static str,
    /// Message ids: the Help menu entry, the status bar button's short text, the longer text of the
    /// About and start page buttons, the tooltip and the status bar's hide button tooltip.
    pub menu: &'static str,
    pub button: &'static str,
    pub label: &'static str,
    pub tip: &'static str,
    pub hide_tip: &'static str,
    /// Message ids of the accessible names of the pill and of its ×.
    pub name: &'static str,
    pub hide_name: &'static str,
    /// Whether the title bar shows this link's pill, whether it carries its name on a wide bar, and
    /// the switch that stops it.
    pub named: bool,
    pub fill: egui::Color32,
    pub shown: fn(&Prefs) -> bool,
    pub hide: fn(&mut Prefs),
    /// The `ui.prefs` name of that switch (an organization's policy can set it).
    pub pref: &'static str,
}

pub const LINKS: &[Link] = &[
    Link {
        id: "kofi",
        action: Action::Donate,
        target: PIX_KEY,
        icon: "kofi",
        menu: "links.kofi_menu",
        button: "links.kofi_button",
        label: "links.kofi_label",
        tip: "links.kofi_tip",
        hide_tip: "links.kofi_hide",
        name: "links.kofi_name",
        hide_name: "links.kofi_hide_name",
        named: true,
        fill: solidcraft_ui_kit::app_bar::brand::KOFI,
        shown: |p| p.show_donate_button,
        hide: |p| p.show_donate_button = false,
        pref: "show_donate_button",
    },
    Link {
        id: "discord",
        action: Action::Open(TIKTOK_URL),
        target: TIKTOK_URL,
        icon: "tiktok",
        menu: "links.discord_menu",
        button: "links.discord_button",
        label: "links.discord_label",
        tip: "links.discord_tip",
        hide_tip: "links.discord_hide",
        name: "links.discord_name",
        hide_name: "links.discord_hide_name",
        named: false,
        fill: solidcraft_ui_kit::app_bar::brand::DISCORD,
        shown: |p| p.show_discord_button,
        hide: |p| p.show_discord_button = false,
        pref: "show_discord_button",
    },
];

pub fn by_id(id: &str) -> Option<&'static Link> {
    LINKS.iter().find(|l| l.id == id)
}

/// Open `url` in the system browser, as the Help menu's Documentation does.
pub fn open(ctx: &egui::Context, url: &str) {
    if allowed(url) {
        ctx.open_url(egui::OpenUrl::new_tab(url));
    }
}

pub fn allowed(url: &str) -> bool {
    let url = url.to_ascii_lowercase();
    let Some((_, address)) = url.split_once("://") else { return true };
    let authority_end = address.find(['/', '?', '#']).unwrap_or(address.len());
    let authority = &address[..authority_end];
    let host = authority.rsplit('@').next().unwrap_or_default().split(':').next().unwrap_or_default().trim_end_matches('.');
    if host == "solidcraft.io" || host.ends_with(".solidcraft.io") {
        return false;
    }
    let path = &address[authority_end..];
    let repo_path = path.strip_prefix("/repos").unwrap_or(path).split(['?', '#']).next().unwrap_or_default();
    let mut parts = repo_path.trim_start_matches('/').split('/');
    let owner = parts.next().unwrap_or_default();
    let repo = parts.next().unwrap_or_default().trim_end_matches(".git");
    !matches!(host, "github.com" | "www.github.com" | "api.github.com" | "raw.githubusercontent.com")
        || !matches!(owner, "tangency-labs" | "bherbruck")
        || repo != "solidcraft"
}

/// Run the link action; false for an id that is not in [`LINKS`].
pub fn run(ctx: &egui::Context, id: &str) -> bool {
    by_id(id)
        .map(|link| match link.action {
            Action::Open(url) => open(ctx, url),
            Action::Donate => {
                ctx.data_mut(|data| data.insert_temp(egui::Id::unique("orbecad_pix"), true));
            }
        })
        .is_some()
}

/// The links whose title bar pill is on.
pub fn title_bar(app: &SolveApp) -> impl Iterator<Item = &'static Link> + '_ {
    LINKS.iter().filter(|l| (l.shown)(&app.preferences))
}

/// The title bar's pills, left to right; `wide` gives the named ones their name.
pub fn pills(app: &SolveApp, wide: bool) -> Vec<solidcraft_ui_kit::app_bar::Pill<'static>> {
    title_bar(app)
        .map(|l| solidcraft_ui_kit::app_bar::Pill {
            id: l.id,
            icon: l.icon,
            label: if l.named { solidcraft_ui_text::tr(l.button) } else { "" },
            labelled: l.named && wide,
            tip: solidcraft_ui_text::tr(l.tip),
            hide_tip: solidcraft_ui_text::tr(l.hide_tip),
            name: solidcraft_ui_text::tr(l.name),
            hide_name: solidcraft_ui_text::tr(l.hide_name),
            fill: l.fill,
            ink: egui::Color32::WHITE,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orbe_blocks_upstream_links_and_keeps_whatsapp() {
        assert!(!allowed("https://tickets.solidcraft.io/d/example"));
        assert!(!allowed("https://docs.solidcraft.io/"));
        assert!(!allowed("https://api.github.com/repos/tangency-labs/solidcraft/releases/latest"));
        assert!(!allowed("https://github.com/tangency-labs/solidcraft/issues/new"));
        assert!(allowed("https://wa.me/5537999129477"));
    }

    #[test]
    fn each_link_runs_its_action_and_only_that() {
        crate::i18n::install();
        let ctx = egui::Context::default();
        assert_eq!(LINKS.iter().map(|l| l.target).collect::<Vec<_>>(), [PIX_KEY, TIKTOK_URL]);

        ctx.begin_pass(egui::RawInput::default());
        assert!(run(&ctx, "kofi"));
        let mut out = ctx.end_pass();
        out.textures_delta.clear();
        assert!(ctx.data(|data| data.get_temp::<bool>(egui::Id::unique("orbecad_pix")).unwrap_or(false)));
        assert!(out.platform_output.commands.iter().all(|command| !matches!(command, egui::OutputCommand::OpenUrl(_))));

        ctx.begin_pass(egui::RawInput::default());
        assert!(run(&ctx, "discord"));
        let mut out = ctx.end_pass();
        out.textures_delta.clear();
        assert!(out.platform_output.commands.iter().any(|command| matches!(command, egui::OutputCommand::OpenUrl(url) if url.url == TIKTOK_URL)));
        assert!(out.platform_output.commands.iter().all(|command| !matches!(command, egui::OutputCommand::CopyText(_))));

        ctx.begin_pass(egui::RawInput::default());
        assert!(!run(&ctx, "nothing"));
        let mut out = ctx.end_pass();
        out.textures_delta.clear();
        assert!(out.platform_output.commands.is_empty());
    }

    #[test]
    fn every_link_has_text_and_an_icon_in_the_catalog() {
        crate::i18n::install();
        for link in LINKS {
            for id in [link.menu, link.button, link.label, link.tip, link.hide_tip, link.name, link.hide_name] {
                assert_ne!(solidcraft_ui_text::tr(id), id, "{id} has no English text");
            }
            assert!(solidcraft_look::icons::SET.has_master(link.icon), "{}", link.icon);
        }
    }

    #[test]
    fn both_buttons_are_on_by_default_and_the_switches_hide_only_their_own() {
        let mut app = SolveApp::new(Default::default(), Default::default());
        assert_eq!(title_bar(&app).map(|l| l.id).collect::<Vec<_>>(), ["kofi", "discord"]);
        (LINKS[0].hide)(&mut app.preferences);
        assert_eq!(title_bar(&app).map(|l| l.id).collect::<Vec<_>>(), ["discord"]);
        (LINKS[1].hide)(&mut app.preferences);
        assert_eq!(title_bar(&app).count(), 0);
        // The links themselves stay: the Help menu, About and the start page list all of LINKS.
        assert_eq!(LINKS.len(), 2);
    }
}

pub fn show_donation(ctx: &egui::Context) {
    let id = egui::Id::unique("orbecad_pix");
    if !ctx.data(|data| data.get_temp::<bool>(id).unwrap_or(false)) {
        return;
    }
    let (closed, _) = crate::ui_kit::Window::new(id, "help", "Doar via Pix")
        .actions("", "Close", None)
        .show(ctx, true, |ui| {
            ui.label("Chave Pix");
            ui.monospace(PIX_KEY);
            if crate::ui_kit::button(ui, "Copiar chave Pix", crate::ui_kit::Button::Normal).clicked() {
                ctx.copy_text(PIX_KEY.to_owned());
            }
        });
    if closed {
        ctx.data_mut(|data| data.insert_temp(id, false));
    }
}
