use crate::{Error, Result, Tag};
use ::freefare_sys;
use ::nfc;

/// Namespace for general libfreefare tag-management helpers.
pub struct Freefare;

impl Freefare {
    /// Retrieves the tags associated with an open NFC device.
    pub fn get_tags<'device>(device: &'device nfc::Device<'_>) -> Result<Vec<Tag<'device>>> {
        let raw_tags = unsafe { freefare_sys::freefare_get_tags(device.as_ptr()) };
        if raw_tags.is_null() {
            return Err(Error::new("No tags found."));
        }

        // Each Tag now owns one handle and releases it in Drop.
        Ok(
            unsafe { crate::take_handles(raw_tags, freefare_sys::freefare_free_tags) }
                .into_iter()
                .map(|raw| Tag::from_raw(raw).expect("non-null tag before terminator"))
                .collect(),
        )
    }

    /// Creates a tag wrapper from a raw `nfc_iso14443a_info` target.
    pub fn tag_new<'device>(
        device: &'device nfc::Device<'_>,
        target: nfc::ffi::nfc_iso14443a_info,
    ) -> Result<Tag<'device>> {
        let tag = unsafe { freefare_sys::freefare_tag_new(device.as_ptr(), target) };
        Tag::from_raw(tag).ok_or_else(|| Error::new("Failed to create new tag."))
    }
}
