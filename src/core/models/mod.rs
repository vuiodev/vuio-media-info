pub mod attachment;
pub mod audio;
pub mod bitstream_node;
pub mod general;
pub mod menu;
pub mod report;
pub mod text;
pub mod video;

pub use attachment::Attachment;
pub use audio::AudioTrack;
pub use bitstream_node::BitstreamNode;
pub use general::GeneralTrack;
pub use menu::{Chapter, MenuTrack};
pub use report::MediaReport;
pub use text::TextTrack;
pub use video::VideoTrack;

use std::collections::{BTreeMap, HashMap};

/// Returns a free-form string map's entries ordered by key.
///
/// The report's `extra` and `tags` maps are `HashMap`s, whose iteration order changes from
/// run to run, so the same file printed different text and XML each time. Everything that
/// emits those maps in sequence goes through here so output is stable.
pub(crate) fn sorted_entries(map: &HashMap<String, String>) -> BTreeMap<&str, &str> {
    map.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect()
}

/// `serialize_with` for those maps: the same entries, with keys in sorted order.
pub(crate) fn serialize_sorted<S: serde::Serializer>(
    map: &HashMap<String, String>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_map(sorted_entries(map))
}
