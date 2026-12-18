//! Community and project links: the Discord button (app bar) and the URLs About and Home list.
//! Icons are Lucide's (ISC); Discord's own logo is a trademark, so the button uses a chat icon
//! on Discord's colour with the word "Discord".

use craft::behavior::IconId;
use craft::ui::buttons::Button;
use craft::ui::contract::{Props, Show};
use craft::ui::primitives::IconSpec;
use craft::ui::style::DataColor;
use egui::{Color32, Ui};

use crate::SnipeVectorApp;

/// Discord's brand colour (a colour, not a logo).
const DISCORD: Color32 = Color32::from_rgb(0x58, 0x65, 0xF2);

/// The Discord button: the app's filled push button with no edge, as production's app bar drew it, with Discord's colour
/// on its icon alone. It opens the community link.
pub fn discord_button(app: &mut SnipeVectorApp, ui: &mut Ui) {
    let icon = IconSpec::svg(IconId::new("message-circle")).data_color(DataColor::new(DISCORD));
    let shown = Button::new(tl!("Discord")).icon(icon).tooltip(tl!("Join the community on Discord")).show(ui);
    if shown.clicks > 0 {
        app.open_link("help.discord");
    }
}

/// The website, app page and GitHub links as (English label, URL), in that order: the one source
/// About and Home list them from.
pub fn link_urls(app: &mut SnipeVectorApp) -> [(&'static str, String); 4] {
    let l = app.session.execute("help.links", &serde_json::json!({})).unwrap_or_default();
    let url = |k: &str| l[k].as_str().unwrap_or("").to_string();
    [
        (tl!("Snipe Vector website"), url("website")),
        (tl!("Snipe Vector on the web"), url("appPage")),
        (tl!("Support forums"), url("forum")),
        (tl!("Source code on GitHub"), url("github")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The URLs the frame after `app`'s last action asked to open.
    fn opened_in_frame(app: &mut SnipeVectorApp, ctx: &egui::Context) -> Vec<String> {
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| app.tick(ui.ctx()));
        out.textures_delta.clear();
        out.platform_output
            .commands
            .into_iter()
            .filter_map(|c| match c {
                egui::OutputCommand::OpenUrl(open) => Some(open.url),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn link_clicks_open_the_right_urls() {
        let mut app = SnipeVectorApp::new(snipevector_engine::Session::new(), Default::default());
        let ctx = crate::testing::ui_context();
        let mut opened = vec![];
        for id in ["help.discord", "help.forum", "help.website", "help.appPage", "help.github"] {
            crate::menus::invoke(&mut app, id, serde_json::json!({}));
            opened.extend(opened_in_frame(&mut app, &ctx));
        }
        assert_eq!(
            opened,
            [
                "https://discord.gg/vs3eh5YhX",
                "https://snipesearch.proboards.com/board/11/snipevector",
                "https://github.com/steve12345585/SnipeVector",
                "https://github.com/steve12345585/SnipeVector",
                "https://github.com/steve12345585/SnipeVector"
            ]
        );
        // The control channel / MCP path returns the URL without opening a browser.
        let v = app.run("help.discord", serde_json::json!({})).unwrap();
        assert_eq!(v["url"], "https://discord.gg/vs3eh5YhX");
        assert!(opened_in_frame(&mut app, &ctx).is_empty(), "nothing more is opened");
    }

    #[test]
    fn link_urls_reads_the_three_help_links() {
        crate::i18n::set_current(crate::i18n::Lang::EN);
        let mut app = SnipeVectorApp::new(snipevector_engine::Session::new(), Default::default());
        let links = link_urls(&mut app);
        assert_eq!(links.each_ref().map(|(label, _)| *label), ["Snipe Vector website", "Snipe Vector on the web", "Source code on GitHub"]);
        for (label, url) in &links {
            assert!(url.starts_with("https://"), "{label}: {url}");
        }
        assert_eq!(links, link_urls(&mut app), "the order is stable");
    }
}
