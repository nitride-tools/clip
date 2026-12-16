//! Who this app is, for the Nitride hand-off (`suite.rs`). Keep `TOOL.name` equal to
//! `productName` in tauri.conf.json and `TOOL.accepts` equal to Clip's entry in `suite::CATALOGUE`.
//! The repo is `nitride-tools/clip` (`update::REPO_URL`).

use crate::suite::{ActionDef, Kinds, Tool};

pub const TOOL: Tool = Tool {
    id: "clip",
    name: "Nitride Clip",
    // Every video Clip opens (`VIDEO_EXTS` in src/lib/api.ts).
    accepts: Kinds {
        ext: &["mp4", "mkv", "mov", "webm", "avi", "m4v", "ts", "mts", "m2ts", "wmv", "flv", "mpg", "mpeg", "3gp", "ogv"],
        folders: false,
        urls: false,
        single: false,
    },
    actions: &[ActionDef { id: "open", label: "Open in Clip", ext: &[] }],
    public: true,
};

#[cfg(test)]
mod tests {
    use super::TOOL;
    use crate::suite::CATALOGUE;

    #[test]
    fn same_as_the_catalogue_and_the_repo() {
        let c = CATALOGUE.iter().find(|t| t.id == TOOL.id).expect("clip in the catalogue");
        assert_eq!((c.name, c.public), (TOOL.name, TOOL.public));
        let mut a = c.accepts.ext.to_vec();
        let mut b = TOOL.accepts.ext.to_vec();
        a.sort_unstable();
        b.sort_unstable();
        assert_eq!(a, b);
        assert_eq!(c.actions.iter().map(|x| (x.id, x.label)).collect::<Vec<_>>(), TOOL.actions.iter().map(|x| (x.id, x.label)).collect::<Vec<_>>());
        assert_eq!(crate::update::REPO_URL, format!("https://github.com/nitride-tools/{}", TOOL.id));
        let conf: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        assert_eq!(conf["productName"], TOOL.name);
    }
}
