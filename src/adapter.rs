//! What this adapter says it is, and the kit that serves its contracts.

use std::sync::Arc;

use adapter_kit_music::curator::Curator as Music;
use adapter_kit_servarr::client::Servarr;
use adapter_kit_servarr::curator::{Curator, Files, NO_PULL, TELLS_NOTHING};
use lemonfiber_adapter_kit::credential::Holding;
use lemonfiber_adapter_kit::{Kit, Readiness};
use lemonfiber_contract::adapter::{About, Release, Statement};
use lemonfiber_contract::capabilities::{indexer, library, music};
use lemonfiber_contract::{Named, Reasoned, Spoken};
use lemonfiber_ports::http::Http;

use crate::formats::Formats;

/// Where Lidarr answers, by its service id and the port it listens on.
pub const ADDRESS: &str = "http://lidarr:8686";

/// The upstream this adapter fronts, as its project names itself.
pub const UPSTREAM: &str = "Lidarr";

include!(concat!(env!("OUT_DIR"), "/fronted.rs"));

/// What every failure is blamed on.
pub const SERVICE: &str = "lidarr";

/// The version of Lidarr's API this adapter speaks.
pub const API_VERSION: u32 = 1;

/// The minor of `indexer.pull` it knows every operation and field up to.
pub const PULL_MINOR: u32 = 1;

/// The minor of `music.curate` it knows every operation and field up to.
pub const MUSIC_MINOR: u32 = 3;

/// Why nothing asked of a series or a film alone is offered.
const MUSIC_ALONE: &str = "Lidarr files music, and this asks of a series or a film";

/// Each operation of `indexer.pull` Lidarr never does.
const NOT_PULLED: &[Reasoned] = &[Reasoned {
    operation: indexer::pull::pull::OPERATION,
    why: NO_PULL,
}];

/// Each operation of `indexer.pull` no recording shows.
const NOT_SHOWN: &[Reasoned] = &[Reasoned {
    operation: indexer::pull::add_aggregator::OPERATION,
    why: "The case names Prowlarr, and Lidarr adds the aggregator it reads as a Newznab indexer, NZBHydra2, which no case names",
}];

/// Each operation of `library.curate` Lidarr never does.
const NOT_CURATED: &[Reasoned] = &[
    of_no_music(library::curate::lookup::OPERATION),
    of_no_music(library::curate::add_plan::OPERATION),
    of_no_music(library::curate::add::OPERATION),
    of_no_music(library::curate::catalogued::OPERATION),
    of_no_music(library::curate::held_title::OPERATION),
    of_no_music(library::curate::request::OPERATION),
    of_no_music(library::curate::remove::OPERATION),
    of_no_music(library::curate::files::OPERATION),
    of_no_music(library::curate::delete_files::OPERATION),
    Reasoned {
        operation: library::curate::events::OPERATION,
        why: TELLS_NOTHING,
    },
];

/// Each contract this adapter speaks, and what it offers of it.
const SPEAKS: &[Spoken] = &[
    indexer::pull::speaking(PULL_MINOR)
        .without(NOT_PULLED)
        .unshown(NOT_SHOWN),
    library::curate::speaking(lemonfiber_ports::service::TEXT_IDS).without(NOT_CURATED),
    music::curate::speaking(MUSIC_MINOR),
];

/// `operation`, which asks of a series or a film alone.
const fn of_no_music(operation: Named) -> Reasoned {
    Reasoned {
        operation,
        why: MUSIC_ALONE,
    }
}

/// What this adapter states of itself: what it speaks and offers, and the release it supports.
fn statement() -> Statement {
    Statement {
        speaks: SPEAKS,
        upstream: UPSTREAM,
        releases: vec![Release {
            version: RELEASE.to_owned(),
            digest: DIGEST.to_owned(),
        }],
    }
}

/// What this adapter says it is.
#[must_use]
pub fn about() -> About {
    statement().about()
}

/// One Lidarr, as each contract the adapter speaks asks it.
pub struct Lidarr {
    /// Lidarr as `library.curate` asks it.
    pub library: Arc<Curator<Formats>>,
    /// Lidarr as `music.curate` asks it.
    pub music: Arc<Music>,
}

/// The Lidarr reached at `base` over `http`, curating music with the key `held`
/// supplies.
#[must_use]
pub fn lidarr(http: Arc<dyn Http>, base: impl Into<String>, held: Arc<dyn Holding>) -> Lidarr {
    let base = base.into();
    let music = Servarr::new(
        Arc::clone(&http),
        base.clone(),
        Arc::clone(&held),
        SERVICE,
        API_VERSION,
    );
    Lidarr {
        library: Arc::new(Curator::new(
            Servarr::new(http, base, held, SERVICE, API_VERSION),
            Files::MUSIC,
            Formats,
        )),
        music: Arc::new(Music::new(music)),
    }
}

/// The contracts, served from `lidarr` under `key`, ready while Lidarr answers.
#[must_use]
pub fn kit(key: String, lidarr: Lidarr) -> Kit {
    let asked = Arc::clone(&lidarr.library);
    let ready: Readiness = Arc::new(move || {
        let asked = Arc::clone(&asked);
        Box::pin(async move { asked.servarr().answers().await })
    });
    Kit::new(key, statement())
        .ready_when(ready)
        .serving(indexer::pull::served(Arc::clone(&lidarr.library)))
        .serving(library::curate::served(lidarr.library))
        .serving(music::curate::served(lidarr.music))
}

#[cfg(test)]
mod tests;
