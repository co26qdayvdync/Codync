//! `type_login` on Linux: the focused control of the active window, read by the host over AT-SPI
//! (the accessibility bus every Linux desktop runs), so it works without Codync Screen: on X11 and
//! Sway the driver types, elsewhere Codync Screen's portal input.

use super::login::{Field, Outcome, Refused};
use anyhow::{Context, Result, anyhow, bail};
use atspi::connection::AccessibilityConnection;
use atspi::proxy::accessible::{AccessibleProxy, ObjectRefExt};
use atspi::proxy::proxy_ext::ProxyExt;
use atspi::{Role, State};
use std::time::Duration;

/// An app that doesn't answer when its field is read must not hang the bot's turn.
const TIMEOUT: Duration = Duration::from_secs(10);
/// The most controls looked at to find the focused one.
const MAX_NODES: usize = 600;
/// Further from the window than any real page nests its controls.
const MAX_DEPTH: usize = 60;

/// The focused control of the active window: its app, whether it's a password field, and the web
/// page it sits in. A page that doesn't say its address can't be checked, so it refuses.
pub(super) async fn focused_field() -> Result<Field, Refused> {
    let read = tokio::time::timeout(TIMEOUT, read()).await.unwrap_or_else(|_| bail!("the focused app didn't answer"));
    read.map_err(|e| Outcome::Unreadable.refused(e.context("Couldn't read the focused field")))
}

async fn read() -> Result<Field> {
    let a11y = AccessibilityConnection::new().await.context("AT-SPI (accessibility) isn't running")?;
    let conn = a11y.connection();
    for app in a11y.root_accessible_on_registry().await?.get_children().await? {
        let Ok(app) = app.as_accessible_proxy(conn).await else { continue };
        for win in app.get_children().await.unwrap_or_default() {
            let Ok(win) = win.into_accessible_proxy(conn).await else { continue };
            if !win.get_state().await.is_ok_and(|s| s.contains(State::Active)) {
                continue;
            }
            let app = app.name().await.unwrap_or_default();
            let mut budget = MAX_NODES;
            let control = Box::pin(find_focused(conn, win, &mut budget)).await.context("no control has focus")?;
            let secure = control.get_role().await.ok() == Some(Role::PasswordText);
            let pages = page_around(conn, control).await?.into_iter().collect();
            return Ok(Field { app, pid: None, pages, secure });
        }
    }
    Err(anyhow!("no window is active, or its app doesn't expose accessibility"))
}

/// The address of the nearest web page around `control`, if it sits in one.
async fn page_around<'a>(conn: &'a zbus::Connection, mut control: AccessibleProxy<'a>) -> Result<Option<String>> {
    for _ in 0..MAX_DEPTH {
        if control.get_role().await.ok() == Some(Role::DocumentWeb) {
            let url = control.proxies().await?.document().await?.get_attribute_value("DocURL").await?;
            if url.is_empty() {
                bail!("the web page doesn't say its address");
            }
            return Ok(Some(url));
        }
        let Ok(parent) = control.parent().await else { return Ok(None) };
        let Ok(parent) = parent.into_accessible_proxy(conn).await else { return Ok(None) };
        control = parent;
    }
    Ok(None)
}

async fn find_focused<'a>(
    conn: &'a zbus::Connection,
    el: AccessibleProxy<'a>,
    budget: &mut usize,
) -> Option<AccessibleProxy<'a>> {
    if *budget == 0 {
        return None;
    }
    *budget -= 1;
    if el.get_state().await.is_ok_and(|s| s.contains(State::Focused)) {
        return Some(el);
    }
    for child in el.get_children().await.unwrap_or_default() {
        if let Ok(c) = child.into_accessible_proxy(conn).await
            && let Some(found) = Box::pin(find_focused(conn, c, budget)).await
        {
            return Some(found);
        }
    }
    None
}
