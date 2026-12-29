//! Private fonts for tests that count cache hits.

use rune::text::{FontConfig, TextSystem, lend};

/// Runs `f` with a font store of its own, so a font another test loads can't clear its caches.
pub(crate) fn with_private_fonts<R>(f: impl FnOnce() -> R) -> R {
    let mut text = TextSystem::with_config(FontConfig::new().families("Inter", "ui-monospace"));
    lend(&mut text, f)
}
