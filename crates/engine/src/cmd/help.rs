//! Help → community and project links (the community Discord, website, this app's page and its
//! GitHub repository). The commands return the URL; the frontend opens it.

use serde_json::{Value, json};

use super::{CommandSpec, Result, always, cmd};

/// The app's id on the website and GitHub.
pub const APP_ID: &str = "snipevector";
pub const DISCORD_URL: &str = "https://discord.gg/vs3eh5YhX";
/// This app's board on the Snipe support forums.
pub const FORUM_URL: &str = "https://snipesearch.proboards.com/board/11/snipevector";
pub const WEBSITE_URL: &str = "https://github.com/steve12345585/SnipeVector";

/// This app's page on the website.
pub fn app_page_url() -> String {
    format!("{WEBSITE_URL}")
}

/// This app's source repository.
pub fn github_url() -> String {
    format!("https://github.com/steve12345585/SnipeVector")
}

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(query "help.discord", "Join Our Discord", ["Help"], None, "{} → {url} the community Discord", always, |_, _| url(DISCORD_URL.into())),
        cmd!(query "help.forum", "Support Forums", ["Help"], None, "{} → {url} this app's support forum", always, |_, _| url(FORUM_URL.into())),
        cmd!(query "help.website", "Snipe Vector Website", ["Help"], None, "{} → {url}", always, |_, _| url(WEBSITE_URL.into())),
        cmd!(query "help.appPage", "Snipe Vector on the Web", ["Help"], None, "{} → {url} this app's page", always, |_, _| url(app_page_url())),
        cmd!(query "help.github", "Snipe Vector on GitHub", ["Help"], None, "{} → {url} source code, issues and releases", always, |_, _| url(github_url())),
        cmd!(query "help.links", "Links", [], None, "{} → {discord, forum, website, appPage, github}", always, |_, _| {
            Ok(json!({ "discord": DISCORD_URL, "forum": FORUM_URL, "website": WEBSITE_URL, "appPage": app_page_url(), "github": github_url() }))
        }),
    ]
}

fn url(u: String) -> Result<Value> {
    Ok(json!({ "url": u }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Session;

    #[test]
    fn links() {
        let mut s = Session::new();
        assert_eq!(s.execute("help.discord", &json!({})).unwrap()["url"], "https://discord.gg/vs3eh5YhX");
        assert_eq!(s.execute("help.forum", &json!({})).unwrap()["url"], "https://snipesearch.proboards.com/board/11/snipevector");
        assert_eq!(s.execute("help.appPage", &json!({})).unwrap()["url"], "https://github.com/steve12345585/SnipeVector");
        assert_eq!(s.execute("help.github", &json!({})).unwrap()["url"], "https://github.com/steve12345585/SnipeVector");
        assert_eq!(s.execute("help.links", &json!({})).unwrap()["website"], "https://github.com/steve12345585/SnipeVector");
    }
}
