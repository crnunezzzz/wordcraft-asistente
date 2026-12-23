//! Optional Android assistant state, integrated into the native ribbon tabs.
#[derive(Default)]
pub struct HostToolbar {
    pub action: Option<&'static str>,
    pub assistant_open: bool,
    pub busy: bool,
    pub status: String,
    /// The newer build the host found among its releases, as «0.17.0 (21)».
    pub update: Option<String>,
}

/// Help › Check for Updates: true when the host checks its own releases instead (a build with
/// the assistant must not be replaced by the original project's, which has none).
pub fn check_for_updates(app: &mut crate::WordApp) -> bool {
    match &mut app.services.host_toolbar {
        Some(host) => {
            host.action = Some("check_update");
            true
        }
        None => false,
    }
}

/// File › Check for Updates: the host's own check when there is one (the IA build looks for its
/// own releases), else the official one. One call from the command table keeps its seam small.
pub fn check_for_updates_or_official(app: &mut crate::WordApp) {
    if !check_for_updates(app) {
        crate::updates_ui::check(app);
    }
}

/// The ribbon tab that opens the host's assistant.
pub const TAB: &str = "Asistente";

/// Put the host's tab after Help (or last), when the host has one. The ribbon's only seams are
/// these two calls, so merging the original project rarely touches them.
pub fn add_tab(app: &crate::WordApp, tabs: &mut Vec<(String, bool)>) {
    if app.services.host_toolbar.is_some() {
        let index = tabs.iter().position(|(name, _)| name == "Help").map_or(tabs.len(), |i| i + 1);
        tabs.insert(index, (TAB.into(), true));
    }
}

/// A click on `tab`: true when it was the host's tab (the host opens its panel).
pub fn clicked(app: &mut crate::WordApp, tab: &str) -> bool {
    if tab != TAB {
        return false;
    }
    if let Some(host) = &mut app.services.host_toolbar {
        host.action = Some("assistant");
    }
    true
}

/// File › Actualizar's label and tooltip, when the host updates itself (`None` without a host).
pub(crate) fn update_row(app: &crate::WordApp) -> Option<(String, String)> {
    let host = app.services.host_toolbar.as_ref()?;
    Some(update_texts(host.update.as_deref(), crate::i18n::current().code().starts_with("es")))
}

/// The File page's «Actualizar» row was clicked: the host updates (or checks) and the page closes.
pub(crate) fn request_update(app: &mut crate::WordApp) {
    if let Some(host) = &mut app.services.host_toolbar {
        host.action = Some("update");
        app.ui.backstage = false;
    }
}

/// The row's label and its tooltip. `update` is the newer build as «0.17.0 (21)».
fn update_texts(update: Option<&str>, spanish: bool) -> (String, String) {
    match (update, spanish) {
        (Some(build), true) => {
            let version = build.split(' ').next().unwrap_or(build);
            (format!("Actualizar a {version}"), format!("Hay una versión nueva: {build}. Se descarga, se instala y la app se vuelve a abrir."))
        }
        (Some(build), false) => {
            let version = build.split(' ').next().unwrap_or(build);
            (format!("Update to {version}"), format!("A new version is available: {build}. It is downloaded and installed, and the app reopens."))
        }
        (None, true) => ("Buscar actualizaciones".into(), "Busca ahora una versión nueva. La app también lo hace sola, dos veces al día.".into()),
        (None, false) => ("Check for Updates".into(), "Look for a new version now. The app also checks by itself, twice a day.".into()),
    }
}

#[cfg(test)]
mod update_row_tests {
    use super::*;

    #[test]
    fn the_row_names_the_new_version_or_offers_a_check() {
        assert_eq!(update_texts(Some("0.17.0 (21)"), true).0, "Actualizar a 0.17.0");
        assert_eq!(update_texts(Some("0.17.0 (21)"), false).0, "Update to 0.17.0");
        assert!(update_texts(Some("0.17.0 (21)"), true).1.contains("0.17.0 (21)"));
        assert_eq!(update_texts(None, true).0, "Buscar actualizaciones");
        assert_eq!(update_texts(None, false).0, "Check for Updates");
    }
}
