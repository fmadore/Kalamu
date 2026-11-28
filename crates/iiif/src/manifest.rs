//! A manifest or a collection read, Presentation 2.1 or 3.0, with no I/O. What libraries serve
//! differs within the standards; the readings below take each shape the standards allow and
//! the variations recorded in `fixtures/` (a string or a list where an object was expected, an
//! older image service inside a version 3 manifest, a page in several images, a choice of
//! images), and leave out what they cannot read rather than fail the whole volume.

use serde_json::Value;

use crate::image::ImageService;
use crate::text::pick;
use crate::{
    Canvas, IiifError, LibraryCollection, LibraryRead, MAX_CANVASES, PageImage, Pair, Part, Rights,
    Volume, described,
};

/// Reads the JSON `body` fetched from `address`, its labels in the first of `languages` they
/// have.
pub fn read(body: &[u8], address: &str, languages: &[String]) -> Result<LibraryRead, IiifError> {
    let json: Value = serde_json::from_slice(body).map_err(|_| IiifError::NotAManifest)?;
    read_value(&json, address, languages)
}

fn read_value(json: &Value, address: &str, languages: &[String]) -> Result<LibraryRead, IiifError> {
    let kind = kind_of(json);
    let version = version_of(json);
    match kind {
        "sc:Manifest" | "Manifest" => {
            let volume = if version == 3 {
                volume_3(json, address, languages)?
            } else {
                volume_2(json, address, languages)?
            };
            Ok(LibraryRead::Volume(volume))
        }
        "sc:Collection" | "Collection" => Ok(LibraryRead::Collection(collection(
            json, address, version, languages,
        ))),
        _ => Err(IiifError::NotAManifest),
    }
}

fn kind_of(v: &Value) -> &str {
    v.get("type")
        .or_else(|| v.get("@type"))
        .and_then(Value::as_str)
        .unwrap_or_default()
}

fn id_of(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        _ => v
            .get("id")
            .or_else(|| v.get("@id"))
            .and_then(Value::as_str)
            .map(str::to_string),
    }
    .filter(|s| !s.trim().is_empty())
}

fn version_of(v: &Value) -> u8 {
    let contexts: Vec<&str> = match v.get("@context") {
        Some(Value::String(s)) => vec![s.as_str()],
        Some(Value::Array(items)) => items.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    };
    if contexts.iter().any(|c| c.contains("presentation/3")) {
        3
    } else if contexts.iter().any(|c| c.contains("presentation/2")) {
        2
    } else if v.get("type").is_some() {
        3
    } else {
        2
    }
}

fn list(v: Option<&Value>) -> Vec<&Value> {
    match v {
        Some(Value::Array(items)) => items.iter().collect(),
        Some(Value::Null) | None => Vec::new(),
        Some(one) => vec![one],
    }
}

fn dimension(v: &Value, key: &str) -> Option<u32> {
    v.get(key)
        .and_then(Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
        .filter(|n| *n > 0)
}

fn metadata(v: &Value, languages: &[String]) -> Vec<Pair> {
    list(v.get("metadata"))
        .into_iter()
        .filter_map(|entry| {
            let label = pick(entry.get("label")?, languages);
            let value = pick(entry.get("value")?, languages);
            (!label.is_empty() && !value.is_empty()).then_some(Pair { label, value })
        })
        .collect()
}

fn texts_joined(v: Option<&Value>) -> Option<String> {
    let found: Vec<String> = list(v).into_iter().filter_map(id_of).collect();
    (!found.is_empty()).then(|| found.join("; "))
}

fn rights_2(v: &Value, languages: &[String]) -> Rights {
    let statement = v
        .get("attribution")
        .map(|a| pick(a, languages))
        .filter(|s| !s.is_empty())
        .map(|value| Pair {
            label: "attribution".into(),
            value,
        });
    Rights {
        licence: texts_joined(v.get("license")),
        statement,
    }
}

fn rights_3(v: &Value, languages: &[String]) -> Rights {
    let statement = v.get("requiredStatement").and_then(|r| {
        let value = pick(r.get("value")?, languages);
        (!value.is_empty()).then(|| Pair {
            label: r
                .get("label")
                .map(|l| pick(l, languages))
                .unwrap_or_default(),
            value,
        })
    });
    Rights {
        licence: v
            .get("rights")
            .and_then(Value::as_str)
            .map(str::to_string)
            .filter(|s| !s.trim().is_empty()),
        statement,
    }
}

fn check_count(count: usize) -> Result<(), IiifError> {
    if count > MAX_CANVASES {
        return Err(IiifError::TooManyPages(count));
    }
    Ok(())
}

fn finish(mut volume: Volume, providers: Vec<String>) -> Result<Volume, IiifError> {
    if volume.pages.is_empty() {
        return Err(IiifError::NoPages);
    }
    volume.offered = described::offered(&volume, &providers);
    Ok(volume)
}

fn volume_2(v: &Value, address: &str, languages: &[String]) -> Result<Volume, IiifError> {
    // Only the first sequence is the volume's order; others, rarely given, are other orders.
    let sequence = list(v.get("sequences")).into_iter().next();
    let canvases = sequence
        .map(|s| list(s.get("canvases")))
        .unwrap_or_default();
    check_count(canvases.len())?;
    let pages = canvases
        .into_iter()
        .enumerate()
        .map(|(i, c)| canvas_2(c, i, languages))
        .collect();
    finish(
        Volume {
            address: address.to_string(),
            version: 2,
            label: pick(v.get("label").unwrap_or(&Value::Null), languages),
            summary: v
                .get("description")
                .map(|d| pick(d, languages))
                .filter(|s| !s.is_empty()),
            rights: rights_2(v, languages),
            metadata: metadata(v, languages),
            offered: Vec::new(),
            pages,
        },
        Vec::new(),
    )
}

fn label_or_number(c: &Value, index: usize, languages: &[String]) -> String {
    let label = c
        .get("label")
        .map(|l| pick(l, languages))
        .unwrap_or_default();
    if label.is_empty() {
        (index + 1).to_string()
    } else {
        label
    }
}

/// Whether an annotation paints only part of its canvas: a target with `#xywh=`, or a
/// version 3 target that is a selector on the canvas.
fn partial(target: Option<&Value>) -> bool {
    match target {
        Some(Value::String(s)) => s.contains("#xywh="),
        Some(Value::Object(o)) => {
            o.contains_key("selector")
                || o.get("id")
                    .or_else(|| o.get("@id"))
                    .and_then(Value::as_str)
                    .is_some_and(|s| s.contains("#xywh="))
        }
        _ => false,
    }
}

/// The image of a resource or body: a choice gives its default (version 2) or first item.
fn image_of(resource: &Value) -> Option<PageImage> {
    let kind = kind_of(resource);
    if kind == "oa:Choice" || kind == "Choice" {
        let chosen = resource
            .get("default")
            .or_else(|| list(resource.get("item")).into_iter().next())
            .or_else(|| list(resource.get("items")).into_iter().next())?;
        return image_of(chosen);
    }
    let service = ImageService::find(resource.get("service"));
    let resource_id = id_of(resource);
    if service.is_none() && resource_id.is_none() {
        return None;
    }
    Some(PageImage {
        resource: resource_id,
        format: resource
            .get("format")
            .and_then(Value::as_str)
            .map(str::to_string),
        width: dimension(resource, "width"),
        height: dimension(resource, "height"),
        service,
    })
}

/// Of a canvas's painted images, the one read: the first covering the whole canvas, or the
/// first; and how many there are.
fn choose(painted: Vec<(Option<PageImage>, bool)>) -> (Option<PageImage>, u32) {
    let count = painted.iter().filter(|(i, _)| i.is_some()).count() as u32;
    let mut first = None;
    for (image, part) in painted {
        let Some(image) = image else { continue };
        if !part {
            return (Some(image), count);
        }
        first.get_or_insert(image);
    }
    (first, count)
}

fn thumbnail(c: &Value, image: Option<&PageImage>) -> Option<String> {
    let given = list(c.get("thumbnail")).into_iter().next().and_then(|t| {
        // A thumbnail with a service of its own is asked small from it.
        ImageService::find(t.get("service"))
            .and_then(|s| s.thumbnail())
            .or_else(|| id_of(t))
    });
    given.or_else(|| image?.service.as_ref()?.thumbnail())
}

fn canvas_2(c: &Value, index: usize, languages: &[String]) -> Canvas {
    let painted = list(c.get("images"))
        .into_iter()
        .map(|a| (a.get("resource").and_then(image_of), partial(a.get("on"))))
        .collect();
    let (image, images) = choose(painted);
    Canvas {
        index: index as u32 + 1,
        id: id_of(c).unwrap_or_default(),
        label: label_or_number(c, index, languages),
        width: dimension(c, "width"),
        height: dimension(c, "height"),
        thumbnail: thumbnail(c, image.as_ref()),
        image,
        images,
    }
}

fn volume_3(v: &Value, address: &str, languages: &[String]) -> Result<Volume, IiifError> {
    let canvases: Vec<&Value> = list(v.get("items"))
        .into_iter()
        .filter(|c| kind_of(c) == "Canvas")
        .collect();
    check_count(canvases.len())?;
    let pages = canvases
        .into_iter()
        .enumerate()
        .map(|(i, c)| canvas_3(c, i, languages))
        .collect();
    let providers = list(v.get("provider"))
        .into_iter()
        .filter_map(|p| p.get("label").map(|l| pick(l, languages)))
        .filter(|l| !l.is_empty())
        .collect();
    finish(
        Volume {
            address: address.to_string(),
            version: 3,
            label: pick(v.get("label").unwrap_or(&Value::Null), languages),
            summary: v
                .get("summary")
                .map(|d| pick(d, languages))
                .filter(|s| !s.is_empty()),
            rights: rights_3(v, languages),
            metadata: metadata(v, languages),
            offered: Vec::new(),
            pages,
        },
        providers,
    )
}

fn canvas_3(c: &Value, index: usize, languages: &[String]) -> Canvas {
    let mut painted = Vec::new();
    for page in list(c.get("items")) {
        for annotation in list(page.get("items")) {
            let motivation = list(annotation.get("motivation"));
            if !motivation.iter().any(|m| m.as_str() == Some("painting")) {
                continue;
            }
            for body in list(annotation.get("body")) {
                painted.push((image_of(body), partial(annotation.get("target"))));
            }
        }
    }
    let (image, images) = choose(painted);
    Canvas {
        index: index as u32 + 1,
        id: id_of(c).unwrap_or_default(),
        label: label_or_number(c, index, languages),
        width: dimension(c, "width"),
        height: dimension(c, "height"),
        thumbnail: thumbnail(c, image.as_ref()),
        image,
        images,
    }
}

fn collection(v: &Value, address: &str, version: u8, languages: &[String]) -> LibraryCollection {
    let mut parts = Vec::new();
    let mut take = |item: &Value| {
        let kind = kind_of(item);
        let collection = match kind {
            "sc:Manifest" | "Manifest" => false,
            "sc:Collection" | "Collection" => true,
            _ => return,
        };
        let Some(id) = id_of(item) else { return };
        let label = item
            .get("label")
            .map(|l| pick(l, languages))
            .unwrap_or_default();
        if parts.iter().any(|p: &Part| p.address == id) {
            return;
        }
        parts.push(Part {
            label: if label.is_empty() { id.clone() } else { label },
            address: id,
            collection,
        });
    };
    if version == 3 {
        list(v.get("items")).into_iter().for_each(&mut take);
    } else {
        for key in ["manifests", "members", "collections"] {
            list(v.get(key)).into_iter().for_each(&mut take);
        }
    }
    parts.truncate(MAX_CANVASES);
    LibraryCollection {
        address: address.to_string(),
        version,
        label: pick(v.get("label").unwrap_or(&Value::Null), languages),
        rights: if version == 3 {
            rights_3(v, languages)
        } else {
            rights_2(v, languages)
        },
        parts,
    }
}

#[cfg(test)]
#[path = "manifest/tests.rs"]
mod tests;
