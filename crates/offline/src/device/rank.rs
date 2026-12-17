//! Which graphics processor a build reads on: the devices it may use, best first, and the one
//! the researcher chose in Settings when it is among them.

use crate::llama::Device;

/// Below this, a graphics processor cannot hold a model, its image encoder and a page's context
/// (LightOnOCR-3 at Q8_0 needs about two and a half gigabytes).
const MIN_MEMORY_MIB: u64 = 2048;

/// The graphics processors the Vulkan build may read on, best first: a discrete one before an
/// integrated one (llama.cpp's own preference), a translation layer last, and among those of
/// one rank the one with more memory (a driver that does not say counts as having least), then
/// the first listed. Software renderers, devices too small for the models and those known to
/// read wrongly never: Settings does not offer them either.
pub(crate) fn ranked(devices: &[Device]) -> Vec<&Device> {
    let mut usable: Vec<&Device> = devices.iter().filter(|d| usable(d)).collect();
    // A stable sort: among true equals, the order listed.
    usable.sort_by_key(|d| (rank(&d.name), std::cmp::Reverse(d.memory_mib)));
    usable
}

/// The best of the graphics processors the Vulkan build lists ([`ranked`]), `None` when none
/// fits.
#[cfg(test)]
fn choose(devices: &[Device]) -> Option<&Device> {
    ranked(devices).into_iter().next()
}

/// The device to read on, of those a build may use (`usable`, best first): the one the
/// researcher prefers when it is among them, else the best. Names are compared without regard
/// to case; of two cards with the same name, the first.
pub(super) fn in_use<'a>(usable: &'a [Device], preferred: Option<&str>) -> Option<&'a Device> {
    preferred
        .and_then(|name| {
            usable
                .iter()
                .find(|d| d.name.eq_ignore_ascii_case(name.trim()))
        })
        .or_else(|| usable.first())
}

/// Devices measured to read wrongly through Vulkan, by a part of their name. A wrong reading ends
/// normally, so the fallback after a failure would not catch it: these never get a page.
/// Snapdragon's Adreno (X1-85, driver 31.0.152.1, measured with llama.cpp b12110, not yet with
/// 1.2.0): encoding the sample page took six times as long as on the processor, and both models
/// then wrote nonsense (docs/decisions/2026-11-06-ocr-graphics-processor.md).
const READS_WRONGLY: [&str; 1] = ["adreno"];

fn usable(device: &Device) -> bool {
    let name = device.name.to_ascii_lowercase();
    let software = ["basic render", "llvmpipe", "lavapipe", "swiftshader"]
        .iter()
        .any(|s| name.contains(s));
    let wrong = READS_WRONGLY.iter().any(|s| name.contains(s));
    !software && !wrong && enough_memory(device)
}

fn enough_memory(device: &Device) -> bool {
    device.memory_mib == 0 || device.memory_mib >= MIN_MEMORY_MIB
}

/// Through OpenCL, Snapdragon's Adreno only: the one device it was measured correct on, with
/// Qualcomm's own kernels. Elsewhere the Vulkan build covers the graphics processor.
pub(super) fn adreno(devices: &[Device]) -> Vec<&Device> {
    devices
        .iter()
        .filter(|d| d.name.to_ascii_lowercase().contains("adreno") && enough_memory(d))
        .collect()
}

/// 0 for a name that reads as a discrete graphics card, 2 for Microsoft's Direct3D 12 layer
/// (Dozen), which runs Vulkan over another driver, 1 otherwise. The listing does not say whether
/// a device is integrated, so the names tell: every NVIDIA card is discrete, AMD's are the
/// Radeon RX and Pro, Intel's the Arc A and B series (Intel's integrated graphics are also
/// called Arc, without a model letter).
fn rank(name: &str) -> u8 {
    let name = name.to_ascii_lowercase();
    if name.contains("direct3d12") {
        return 2;
    }
    let intel_card = ["arc(tm) ", "arc "].iter().any(|prefix| {
        name.split_once(prefix).is_some_and(|(_, model)| {
            let mut chars = model.chars();
            matches!(chars.next(), Some('a' | 'b'))
                && chars.next().is_some_and(|c| c.is_ascii_digit())
        })
    });
    let discrete = [
        "nvidia",
        "geforce",
        "quadro",
        "radeon rx",
        "radeon pro",
        "radeon vii",
    ]
    .iter()
    .any(|s| name.contains(s));
    if discrete || intel_card { 0 } else { 1 }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::device::Backend;
    use crate::device::testing::device;

    #[test]
    fn a_graphics_card_comes_before_integrated_graphics() {
        let laptop = [
            device("Vulkan0", "Intel(R) Arc(TM) Graphics", 16384),
            device("Vulkan1", "NVIDIA GeForce RTX 4060 Laptop GPU", 8188),
        ];
        assert_eq!(choose(&laptop).unwrap().id, "Vulkan1");
        let intel = [
            device("Vulkan0", "Intel(R) UHD Graphics 770", 8192),
            device("Vulkan1", "Intel(R) Arc(TM) A770 Graphics", 16256),
        ];
        assert_eq!(choose(&intel).unwrap().id, "Vulkan1");
        let amd = [
            device("Vulkan0", "AMD Radeon(TM) Graphics", 4096),
            device("Vulkan1", "AMD Radeon RX 7800 XT", 16368),
        ];
        assert_eq!(choose(&amd).unwrap().id, "Vulkan1");
        // Lunar Lake's integrated graphics are an Arc with a number, not a letter.
        assert_eq!(rank("Intel(R) Arc(TM) 140V GPU (16GB)"), 1);
        assert_eq!(rank("Intel(R) Arc(TM) B580 Graphics"), 0);
    }

    #[test]
    fn integrated_graphics_are_used_when_alone() {
        let intel = [device("Vulkan0", "Intel(R) Arc(TM) Graphics", 16384)];
        assert_eq!(choose(&intel).unwrap().id, "Vulkan0");
    }

    #[test]
    fn snapdragon_uses_opencl_not_vulkan() {
        // As each build's `--list-devices` prints it on a Snapdragon X Elite.
        let vulkan = [device("Vulkan0", "Qualcomm(R) Adreno(TM) X1-85 GPU", 12086)];
        assert!(Backend::Vulkan.usable(&vulkan).is_empty());
        let opencl = [device(
            "GPUOpenCL",
            "Qualcomm(R) Adreno(TM) X1-85 GPU",
            7990,
        )];
        assert_eq!(Backend::OpenCl.usable(&opencl)[0].id, "GPUOpenCL");
        // OpenCL elsewhere is not measured: Vulkan covers it.
        let nvidia = [device("GPUOpenCL", "NVIDIA GeForce RTX 3060", 12288)];
        assert!(Backend::OpenCl.usable(&nvidia).is_empty());
    }

    #[test]
    fn software_and_small_devices_are_left_out() {
        assert_eq!(
            choose(&[
                device("Vulkan0", "Microsoft Basic Render Driver", 8192),
                device("Vulkan1", "llvmpipe (LLVM 17.0.6, 256 bits)", 8192),
                device("Vulkan2", "NVIDIA GeForce GT 710", 1024),
            ]),
            None
        );
        // A translation layer only when nothing else is there.
        let layered = [
            device(
                "Vulkan0",
                "Microsoft Direct3D12 (AMD Radeon(TM) Graphics)",
                0,
            ),
            device("Vulkan1", "AMD Radeon(TM) Graphics", 4096),
        ];
        assert_eq!(choose(&layered).unwrap().id, "Vulkan1");
        assert!(choose(&[]).is_none());
    }

    #[test]
    fn of_two_graphics_cards_the_one_with_more_memory_comes_first() {
        // A tester's computer: the Radeon drives the screens, the NVIDIA card is the larger.
        let radeon = device("Vulkan0", "AMD Radeon RX 6600", 8176);
        let nvidia = device("Vulkan1", "NVIDIA GeForce RTX 4070", 12282);
        assert_eq!(
            choose(&[radeon.clone(), nvidia.clone()]).unwrap().id,
            "Vulkan1"
        );
        let listed_the_other_way = [
            device("Vulkan0", "NVIDIA GeForce RTX 4070", 12282),
            device("Vulkan1", "AMD Radeon RX 6600", 8176),
        ];
        assert_eq!(choose(&listed_the_other_way).unwrap().id, "Vulkan0");
        // The same memory: the first listed.
        let twins = [
            device("Vulkan0", "NVIDIA GeForce RTX 3060", 12288),
            device("Vulkan1", "NVIDIA GeForce RTX 3060", 12288),
        ];
        assert_eq!(choose(&twins).unwrap().id, "Vulkan0");
        // A driver that does not say how much it has loses to one that does.
        let unknown = [
            device("Vulkan0", "AMD Radeon RX 7800 XT", 0),
            device("Vulkan1", "NVIDIA GeForce RTX 3050", 6144),
        ];
        assert_eq!(choose(&unknown).unwrap().id, "Vulkan1");
    }

    #[test]
    fn a_graphics_card_comes_before_larger_integrated_graphics() {
        let devices = [
            device("Vulkan0", "AMD Radeon(TM) 890M Graphics", 18432),
            device(
                "Vulkan1",
                "Microsoft Direct3D12 (NVIDIA GeForce RTX 3050)",
                32768,
            ),
            device("Vulkan2", "NVIDIA GeForce RTX 3050", 4096),
            device("Vulkan3", "Microsoft Basic Render Driver", 65536),
            device("Vulkan4", "Intel(R) UHD Graphics 770", 1024),
        ];
        let order: Vec<&str> = ranked(&devices).iter().map(|d| d.id.as_str()).collect();
        assert_eq!(order, ["Vulkan2", "Vulkan0", "Vulkan1"]);
    }

    #[test]
    fn the_device_chosen_in_settings_is_used_when_it_can_be() {
        let devices = [
            device("Vulkan0", "AMD Radeon RX 6600", 8176),
            device("Vulkan1", "NVIDIA GeForce RTX 4070", 12282),
            device("Vulkan2", "AMD Radeon(TM) Graphics", 512),
            device("Vulkan3", "llvmpipe (LLVM 17.0.6, 256 bits)", 8192),
        ];
        let usable: Vec<Device> = ranked(&devices).into_iter().cloned().collect();
        let used = |preferred: Option<&str>| in_use(&usable, preferred).map(|d| d.id.as_str());
        assert_eq!(used(None), Some("Vulkan1"));
        assert_eq!(used(Some("AMD Radeon RX 6600")), Some("Vulkan0"));
        assert_eq!(used(Some("amd radeon rx 6600")), Some("Vulkan0"));
        // Gone, too small or never read on: Kalamu's own choice.
        assert_eq!(used(Some("NVIDIA GeForce RTX 2080")), Some("Vulkan1"));
        assert_eq!(used(Some("AMD Radeon(TM) Graphics")), Some("Vulkan1"));
        assert_eq!(
            used(Some("llvmpipe (LLVM 17.0.6, 256 bits)")),
            Some("Vulkan1")
        );
        assert_eq!(in_use(&[], Some("AMD Radeon RX 6600")), None);
        // Two cards of one name: the first.
        let twins = [
            device("Vulkan0", "NVIDIA GeForce RTX 3060", 12288),
            device("Vulkan1", "NVIDIA GeForce RTX 3060", 12288),
        ];
        assert_eq!(
            in_use(&twins, Some("NVIDIA GeForce RTX 3060")).unwrap().id,
            "Vulkan0"
        );
    }

    /// On Linux the names are Mesa's or the proprietary drivers', with the driver's own words
    /// after the card's: the same rules hold.
    #[test]
    fn linux_names_are_ranked_alike() {
        let desktop = [
            device("Vulkan0", "AMD Radeon Graphics (RADV RENOIR)", 16384),
            device("Vulkan1", "AMD Radeon RX 6600 (RADV NAVI23)", 8176),
            device("Vulkan2", "NVIDIA GeForce RTX 3060", 12288),
            device("Vulkan3", "llvmpipe (LLVM 17.0.6, 256 bits)", 32768),
        ];
        let order: Vec<&str> = ranked(&desktop).iter().map(|d| d.id.as_str()).collect();
        assert_eq!(order, ["Vulkan2", "Vulkan1", "Vulkan0"]);
        // The RADV card first when it is the larger.
        let larger_radeon = [
            device("Vulkan0", "NVIDIA GeForce RTX 3050", 6144),
            device("Vulkan1", "AMD Radeon RX 7800 XT (RADV NAVI32)", 16368),
        ];
        assert_eq!(choose(&larger_radeon).unwrap().id, "Vulkan1");
        let intel = [
            device("Vulkan0", "Intel(R) Graphics (ADL GT2)", 16384),
            device("Vulkan1", "Intel(R) Arc(tm) A770 Graphics (DG2)", 16288),
        ];
        assert_eq!(choose(&intel).unwrap().id, "Vulkan1");
        assert_eq!(rank("Intel(R) Graphics (ADL GT2)"), 1);
        assert_eq!(choose(&desktop[3..]), None);
        // A choice saved under the Linux name finds the card, in any case.
        let usable: Vec<Device> = ranked(&desktop).into_iter().cloned().collect();
        let used = |name| in_use(&usable, Some(name)).map(|d| d.id.as_str());
        assert_eq!(used("AMD Radeon RX 6600 (RADV NAVI23)"), Some("Vulkan1"));
        assert_eq!(used("amd radeon rx 6600 (radv navi23)"), Some("Vulkan1"));
        // The same card saved under its Windows name is not found here: Kalamu's own choice.
        assert_eq!(used("AMD Radeon RX 6600"), Some("Vulkan2"));
        assert_eq!(used("llvmpipe (LLVM 17.0.6, 256 bits)"), Some("Vulkan2"));
    }
}
