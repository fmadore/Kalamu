//! A page's image as the IIIF Image API serves it (versions 1.1, 2 and 3): the service a canvas
//! names, what its `info.json` or profile allows, and the size Kalamu asks for.
//!
//! Kalamu asks for an image whose long edge is about [`READING_EDGE`] pixels, enough to read
//! small print and far less than a full-resolution master, never more than the image itself,
//! and within the server's `maxWidth`, `maxHeight` and `maxArea`. Each size is asked in the form
//! the service's level must support: `w,` from level 1, a size listed in `sizes` at level 0, or
//! the whole image (`full`, `max` in version 3) when nothing smaller can be asked.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

/// The long edge, in pixels, of the image Kalamu asks for to read a page.
pub const READING_EDGE: u32 = 3000;

/// The long edge of a thumbnail in the list of pages.
pub const THUMBNAIL_EDGE: u32 = 240;

/// An image service, as a manifest names it and its `info.json` describes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImageService {
    /// The service's base address, without a final slash.
    pub id: String,
    /// The Image API's version: 1 (1.1), 2 or 3.
    pub version: u8,
    /// The compliance level, when the profile names one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub level: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub width: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub height: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub max_width: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub max_height: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub max_area: Option<u64>,
    /// The sizes the server lists as available, width and height.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<(u32, u32)>>")]
    pub sizes: Vec<(u32, u32)>,
}

/// What Kalamu asks for a page: the image at a size that suits reading, and the whole image to
/// fall back on when the server refuses that size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    pub url: String,
    pub fallback: Option<String>,
}

fn id_of(value: &Value) -> Option<&str> {
    value
        .get("id")
        .or_else(|| value.get("@id"))
        .and_then(Value::as_str)
}

fn type_of(value: &Value) -> &str {
    value
        .get("type")
        .or_else(|| value.get("@type"))
        .and_then(Value::as_str)
        .unwrap_or_default()
}

fn texts(value: Option<&Value>) -> Vec<&str> {
    match value {
        Some(Value::String(s)) => vec![s.as_str()],
        Some(Value::Array(items)) => items.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    }
}

fn number(value: &Value, key: &str) -> Option<u32> {
    value
        .get(key)
        .and_then(Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
        .filter(|n| *n > 0)
}

impl ImageService {
    /// The first image service among a resource's `service` (an object or a list); `None` when
    /// it names none (a search service, an authentication service, nothing).
    pub fn find(service: Option<&Value>) -> Option<Self> {
        let candidates: Vec<&Value> = match service? {
            Value::Array(items) => items.iter().collect(),
            single => vec![single],
        };
        candidates.into_iter().find_map(Self::read)
    }

    fn read(value: &Value) -> Option<Self> {
        let id = id_of(value)?.trim_end_matches('/').to_string();
        if id.is_empty() {
            return None;
        }
        let kind = type_of(value);
        let contexts = texts(value.get("@context"));
        let profiles: Vec<&str> = match value.get("profile") {
            Some(Value::Array(items)) => items.iter().filter_map(Value::as_str).collect(),
            Some(Value::String(s)) => vec![s.as_str()],
            _ => Vec::new(),
        };
        let says = |needle: &str| {
            kind.contains(needle)
                || contexts.iter().any(|c| c.contains(needle))
                || profiles.iter().any(|p| p.contains(needle))
        };
        let version = if kind == "ImageService3" || says("api/image/3") {
            3
        } else if kind == "ImageService2" || says("api/image/2") {
            2
        } else if kind == "ImageService1" || says("image-api/1") || says("api/image/1") {
            1
        } else if kind.is_empty() && contexts.is_empty() && profiles.is_empty() {
            return None;
        } else if kind.starts_with("ImageService") || profiles.iter().any(|p| p.contains("level")) {
            2
        } else {
            return None;
        };
        let mut service = Self {
            id,
            version,
            level: profiles.iter().find_map(|p| level_in(p)),
            width: None,
            height: None,
            max_width: None,
            max_height: None,
            max_area: None,
            sizes: Vec::new(),
        };
        service.take_limits(value);
        Some(service)
    }

    /// What an `info.json` adds: the image's size, the level, the largest size and area the
    /// server gives, the sizes it lists. Values the manifest already gave are replaced.
    pub fn with_info(mut self, info: &Value) -> Self {
        if let Some(level) = match info.get("profile") {
            Some(Value::String(p)) => level_in(p),
            Some(Value::Array(items)) => items.iter().filter_map(Value::as_str).find_map(level_in),
            _ => None,
        } {
            self.level = Some(level);
        }
        self.take_limits(info);
        self
    }

    fn take_limits(&mut self, value: &Value) {
        self.width = number(value, "width").or(self.width);
        self.height = number(value, "height").or(self.height);
        // Version 3 writes the limits at the top; version 2 in the profile's description.
        let mut places = vec![value];
        if let Some(Value::Array(items)) = value.get("profile") {
            places.extend(items.iter().filter(|i| i.is_object()));
        }
        for place in places {
            self.max_width = number(place, "maxWidth").or(self.max_width);
            self.max_height = number(place, "maxHeight").or(self.max_height);
            if let Some(area) = place
                .get("maxArea")
                .and_then(Value::as_u64)
                .filter(|a| *a > 0)
            {
                self.max_area = Some(area);
            }
        }
        if let Some(Value::Array(sizes)) = value.get("sizes") {
            let listed: Vec<(u32, u32)> = sizes
                .iter()
                .filter_map(|s| Some((number(s, "width")?, number(s, "height")?)))
                .collect();
            if !listed.is_empty() {
                self.sizes = listed;
            }
        }
    }

    fn whole(&self) -> &'static str {
        if self.version == 3 { "max" } else { "full" }
    }

    fn url(&self, size: &str) -> String {
        let quality = if self.version == 1 {
            "native"
        } else {
            "default"
        };
        format!("{}/full/{size}/0/{quality}.jpg", self.id)
    }

    /// The `info.json` address of the service.
    pub fn info_url(&self) -> String {
        format!("{}/info.json", self.id)
    }

    /// The address of the image at a size that suits reading: a long edge of about `edge`
    /// pixels, never more than the image's own (`full`, the canvas's or the image's size from
    /// the manifest, when the service gave none), and within the server's limits.
    pub fn reading(&self, full: Option<(u32, u32)>, edge: u32) -> Asked {
        let whole = self.url(self.whole());
        let dims = match (self.width, self.height) {
            (Some(w), Some(h)) => Some((w, h)),
            _ => full,
        };
        let level = self.level.unwrap_or(1);
        if level == 0 {
            // Only the sizes listed, or the whole image.
            return match self.listed(edge, dims.map(|(w, _)| w)) {
                Some(size) => Asked {
                    url: self.url(&size),
                    fallback: Some(whole),
                },
                None => Asked {
                    url: whole,
                    fallback: None,
                },
            };
        }
        let Some((w, h)) = dims else {
            // Size unknown: a box the image fits in, where the level allows it.
            if level >= 2 {
                let mut e = edge;
                if let Some(mw) = self.max_width {
                    e = e.min(mw);
                }
                if let Some(mh) = self.max_height {
                    e = e.min(mh);
                }
                return Asked {
                    url: self.url(&format!("!{e},{e}")),
                    fallback: Some(whole),
                };
            }
            return Asked {
                url: whole,
                fallback: None,
            };
        };
        let (wf, hf) = (f64::from(w), f64::from(h));
        let mut scale = (f64::from(edge) / wf.max(hf)).min(1.0);
        if let Some(mw) = self.max_width {
            scale = scale.min(f64::from(mw) / wf);
        }
        if let Some(mh) = self.max_height {
            scale = scale.min(f64::from(mh) / hf);
        }
        if let Some(area) = self.max_area {
            scale = scale.min((area as f64 / (wf * hf)).sqrt());
        }
        if scale >= 1.0 {
            return Asked {
                url: whole,
                fallback: None,
            };
        }
        // Rounded down, so the area and the largest sizes are never passed by a pixel.
        let width = ((wf * scale + 1e-6).floor() as u32).max(1);
        Asked {
            url: self.url(&format!("{width},")),
            fallback: Some(whole),
        }
    }

    /// The largest size the server lists within `edge` and its limits, written as the
    /// version asks it; `None` when none fits or it is no smaller than the image.
    fn listed(&self, edge: u32, full_width: Option<u32>) -> Option<String> {
        let fits = |&&(sw, sh): &&(u32, u32)| {
            sw.max(sh) <= edge
                && self.max_width.is_none_or(|m| sw <= m)
                && self.max_height.is_none_or(|m| sh <= m)
                && self
                    .max_area
                    .is_none_or(|a| u64::from(sw) * u64::from(sh) <= a)
        };
        let &(sw, sh) = self
            .sizes
            .iter()
            .filter(fits)
            .max_by_key(|(sw, sh)| u64::from(*sw) * u64::from(*sh))?;
        if full_width.is_some_and(|w| sw >= w) {
            return None;
        }
        Some(if self.version == 3 {
            format!("{sw},{sh}")
        } else {
            format!("{sw},")
        })
    }

    /// A thumbnail's address, when the service can give a small image.
    pub fn thumbnail(&self) -> Option<String> {
        if self.level.unwrap_or(1) >= 1 {
            return Some(self.url(&format!(",{THUMBNAIL_EDGE}")));
        }
        let (sw, sh) = self
            .sizes
            .iter()
            .filter(|(w, h)| (*w).max(*h) >= 100)
            .min_by_key(|(w, h)| u64::from(*w) * u64::from(*h))?;
        Some(self.url(&if self.version == 3 {
            format!("{sw},{sh}")
        } else {
            format!("{sw},")
        }))
    }
}

/// The level a profile names: `level1`, `…/level2.json`, `…compliance.html#level1`.
fn level_in(profile: &str) -> Option<u8> {
    let at = profile.rfind("level")?;
    profile[at + 5..]
        .chars()
        .next()
        .and_then(|c| c.to_digit(10))
        .and_then(|d| u8::try_from(d).ok())
        .filter(|d| *d <= 2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn v2(level: &str) -> ImageService {
        ImageService::find(Some(&json!({
            "@context": "http://iiif.io/api/image/2/context.json",
            "@id": "https://images.example.org/iiif/page1/",
            "profile": format!("http://iiif.io/api/image/2/{level}.json")
        })))
        .unwrap_or_else(|| panic!("a service"))
    }

    #[test]
    fn each_version_names_its_service_and_level() {
        let three = ImageService::find(Some(&json!([
            {"id": "https://example.org/search", "type": "SearchService2"},
            {"id": "https://images.example.org/iiif/3/p1", "type": "ImageService3", "profile": "level2"}
        ])))
        .unwrap_or_else(|| panic!("a service"));
        assert_eq!((three.version, three.level), (3, Some(2)));
        assert_eq!(three.id, "https://images.example.org/iiif/3/p1");

        let one = ImageService::find(Some(&json!({
            "@context": "http://library.stanford.edu/iiif/image-api/1.1/context.json",
            "@id": "https://images.example.org/iiif/ark:/12148/btv1b1/f1",
            "profile": "http://library.stanford.edu/iiif/image-api/1.1/compliance.html#level2"
        })))
        .unwrap_or_else(|| panic!("a service"));
        assert_eq!((one.version, one.level), (1, Some(2)));
        assert_eq!(
            one.reading(Some((6000, 8000)), READING_EDGE).url,
            "https://images.example.org/iiif/ark:/12148/btv1b1/f1/full/2250,/0/native.jpg"
        );

        assert_eq!(v2("level1").level, Some(1));
        assert!(ImageService::find(Some(&json!({"@id": "https://x.example.org/auth"}))).is_none());
    }

    #[test]
    fn a_large_page_is_asked_at_the_reading_size_and_a_small_one_whole() {
        let s = v2("level1");
        let asked = s.reading(Some((4000, 6000)), READING_EDGE);
        assert_eq!(
            asked.url,
            "https://images.example.org/iiif/page1/full/2000,/0/default.jpg"
        );
        assert_eq!(
            asked.fallback.as_deref(),
            Some("https://images.example.org/iiif/page1/full/full/0/default.jpg")
        );
        let small = s.reading(Some((1200, 1800)), READING_EDGE);
        assert_eq!(
            small.url,
            "https://images.example.org/iiif/page1/full/full/0/default.jpg"
        );
        assert_eq!(small.fallback, None);
    }

    #[test]
    fn the_servers_limits_are_kept() {
        // Version 2 writes them in the profile; version 3 at the top.
        let info2 = json!({
            "@id": "https://images.example.org/iiif/page1", "width": 5000, "height": 7000,
            "profile": ["http://iiif.io/api/image/2/level2.json", {"maxWidth": 1000}]
        });
        let s = v2("level1").with_info(&info2);
        assert_eq!(s.level, Some(2));
        assert!(s.reading(None, READING_EDGE).url.contains("/full/1000,/0/"));

        let info3 = json!({"id": "https://images.example.org/iiif/3/p1", "type": "ImageService3",
            "profile": "level1", "width": 4000, "height": 4000, "maxArea": 4_000_000});
        let s3 = ImageService::find(Some(&info3)).unwrap_or_else(|| panic!("a service"));
        assert_eq!(
            s3.reading(None, READING_EDGE).url,
            "https://images.example.org/iiif/3/p1/full/2000,/0/default.jpg"
        );
        // The canvas's size from the manifest stands in when the service gives none.
        let open = ImageService {
            width: None,
            height: None,
            max_area: None,
            ..s3
        };
        assert_eq!(
            open.reading(Some((7000, 1000)), READING_EDGE).url,
            "https://images.example.org/iiif/3/p1/full/3000,/0/default.jpg"
        );
    }

    #[test]
    fn level_0_asks_a_listed_size_or_the_whole_image() {
        let info = json!({"id": "https://static.example.org/iiif/p1", "type": "ImageService3",
            "profile": "level0", "width": 6000, "height": 8000,
            "sizes": [{"width": 750, "height": 1000}, {"width": 1500, "height": 2000},
                      {"width": 3000, "height": 4000}]});
        let s = ImageService::find(Some(&info)).unwrap_or_else(|| panic!("a service"));
        assert_eq!(
            s.reading(None, READING_EDGE).url,
            "https://static.example.org/iiif/p1/full/1500,2000/0/default.jpg"
        );
        assert_eq!(
            s.thumbnail().as_deref(),
            Some("https://static.example.org/iiif/p1/full/750,1000/0/default.jpg")
        );
        let bare = ImageService {
            sizes: Vec::new(),
            ..s
        };
        assert_eq!(
            bare.reading(None, READING_EDGE).url,
            "https://static.example.org/iiif/p1/full/max/0/default.jpg"
        );
        assert_eq!(bare.thumbnail(), None);
    }

    #[test]
    fn a_size_unknown_is_a_box_at_level_2_and_the_whole_image_below() {
        assert_eq!(
            v2("level2").reading(None, READING_EDGE).url,
            "https://images.example.org/iiif/page1/full/!3000,3000/0/default.jpg"
        );
        assert_eq!(
            v2("level1").reading(None, READING_EDGE).url,
            "https://images.example.org/iiif/page1/full/full/0/default.jpg"
        );
        assert_eq!(
            v2("level1").thumbnail().as_deref(),
            Some("https://images.example.org/iiif/page1/full/,240/0/default.jpg")
        );
    }
}
