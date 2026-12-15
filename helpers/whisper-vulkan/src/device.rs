//! Which graphics processor Whisper runs on, of those ggml's Vulkan backend lists. The rules are
//! those of the OCR models' graphics build (`crates/offline/src/device.rs`, measured in
//! `docs/decisions/2026-11-06-ocr-graphics-processor.md`): a graphics card before integrated
//! graphics, Microsoft's Direct3D 12 layer last, and among those of one rank the one with more
//! memory; never a software renderer, a device too small, or Snapdragon's Adreno, where Vulkan
//! computed wrong answers that end normally, so no fallback would catch them. The device the
//! researcher chose in Settings is used when it is one of those.

/// What the Vulkan backend says of one device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    pub name: String,
    /// Its memory in bytes; 0 when the driver does not say.
    pub memory: usize,
}

/// Large v3 Turbo, the largest model offered, takes about 1 GiB on the device: 2 GiB leaves room
/// for the work buffers and for whatever else is drawing on the screen.
const MIN_MEMORY: usize = 2 << 30;

/// Devices known to compute wrongly through Vulkan, by a part of their name.
const READS_WRONGLY: [&str; 1] = ["adreno"];

const SOFTWARE: [&str; 4] = ["basic render", "llvmpipe", "lavapipe", "swiftshader"];

/// The indices of the devices it may run on, best first: by rank, then the one with more memory
/// (a driver that does not say counts as having least), then the first listed. `allow_software`
/// admits software renderers, for tests on machines without a graphics processor.
pub fn ranked(devices: &[Device], allow_software: bool) -> Vec<usize> {
    let mut usable: Vec<usize> = (0..devices.len())
        .filter(|&i| usable(&devices[i], allow_software))
        .collect();
    // A stable sort: among true equals, the order listed.
    usable.sort_by_key(|&i| (rank(&devices[i].name), std::cmp::Reverse(devices[i].memory)));
    usable
}

/// The index of the device to run on, `None` when none fits: the one named `preferred` when it
/// may be used (names compared without regard to case; of two with the same name, the first),
/// else the best ([`ranked`]).
pub fn choose(devices: &[Device], allow_software: bool, preferred: Option<&str>) -> Option<usize> {
    let usable = ranked(devices, allow_software);
    preferred
        .and_then(|name| {
            usable
                .iter()
                .find(|&&i| devices[i].name.eq_ignore_ascii_case(name.trim()))
        })
        .or_else(|| usable.first())
        .copied()
}

fn usable(device: &Device, allow_software: bool) -> bool {
    let name = device.name.to_ascii_lowercase();
    let software = SOFTWARE.iter().any(|s| name.contains(s));
    if software {
        return allow_software;
    }
    let wrong = READS_WRONGLY.iter().any(|s| name.contains(s));
    !wrong && (device.memory == 0 || device.memory >= MIN_MEMORY)
}

/// 0 for a name that reads as a discrete graphics card, 2 for Microsoft's Direct3D 12 layer
/// (Dozen), which runs Vulkan over another driver, 1 otherwise. The names tell: every NVIDIA card
/// is discrete, AMD's are the Radeon RX and Pro, Intel's the Arc A and B series (Intel's
/// integrated graphics are also called Arc, without a model letter).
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

    const GIB: usize = 1 << 30;

    fn device(name: &str, memory: usize) -> Device {
        Device {
            name: name.into(),
            memory,
        }
    }

    #[test]
    fn a_graphics_card_comes_before_integrated_graphics() {
        let laptop = [
            device("Intel(R) Arc(TM) Graphics", 16 * GIB),
            device("NVIDIA GeForce RTX 4060 Laptop GPU", 8 * GIB),
        ];
        assert_eq!(choose(&laptop, false, None), Some(1));
        let amd = [
            device("AMD Radeon(TM) Graphics", 4 * GIB),
            device("AMD Radeon RX 7800 XT", 16 * GIB),
        ];
        assert_eq!(choose(&amd, false, None), Some(1));
        // Lunar Lake's integrated graphics are an Arc with a number, not a letter.
        assert_eq!(rank("Intel(R) Arc(TM) 140V GPU (16GB)"), 1);
        assert_eq!(rank("Intel(R) Arc(TM) B580 Graphics"), 0);
    }

    #[test]
    fn integrated_graphics_are_used_when_alone_and_dozen_comes_last() {
        assert_eq!(
            choose(
                &[device("Intel(R) Arc(TM) Graphics", 16 * GIB)],
                false,
                None
            ),
            Some(0)
        );
        let layered = [
            device("Microsoft Direct3D12 (AMD Radeon(TM) Graphics)", 4 * GIB),
            device("AMD Radeon(TM) Graphics", 4 * GIB),
        ];
        assert_eq!(choose(&layered, false, None), Some(1));
    }

    #[test]
    fn software_small_and_wrong_devices_are_left_out() {
        let none = [
            device("Microsoft Basic Render Driver", 8 * GIB),
            device("llvmpipe (LLVM 17.0.6, 256 bits)", 8 * GIB),
            device("NVIDIA GeForce GT 710", GIB),
            device("Qualcomm(R) Adreno(TM) X1-85 GPU", 12 * GIB),
        ];
        assert_eq!(choose(&none, false, None), None);
        assert_eq!(choose(&[], false, None), None);
        // A driver that does not say how much memory it has is given the benefit of the doubt.
        assert_eq!(
            choose(&[device("AMD Radeon RX 6600", 0)], false, None),
            Some(0)
        );
        // The tests' software renderer, when asked for.
        assert_eq!(choose(&none[1..2], true, None), Some(0));
        assert_eq!(choose(&none[3..], true, None), None);
    }

    #[test]
    fn of_two_graphics_cards_the_one_with_more_memory_comes_first() {
        // A tester's computer: the Radeon drives the screens, the NVIDIA card is the larger.
        let two = [
            device("AMD Radeon RX 6600", 8 * GIB),
            device("NVIDIA GeForce RTX 4070", 12 * GIB),
        ];
        assert_eq!(choose(&two, false, None), Some(1));
        let listed_the_other_way = [
            device("NVIDIA GeForce RTX 4070", 12 * GIB),
            device("AMD Radeon RX 6600", 8 * GIB),
        ];
        assert_eq!(choose(&listed_the_other_way, false, None), Some(0));
        // The same memory: the first listed.
        let twins = [
            device("NVIDIA GeForce RTX 3060", 12 * GIB),
            device("NVIDIA GeForce RTX 3060", 12 * GIB),
        ];
        assert_eq!(choose(&twins, false, None), Some(0));
        // A driver that does not say how much it has loses to one that does.
        let unknown = [
            device("AMD Radeon RX 7800 XT", 0),
            device("NVIDIA GeForce RTX 3050", 6 * GIB),
        ];
        assert_eq!(choose(&unknown, false, None), Some(1));
    }

    #[test]
    fn a_graphics_card_comes_before_larger_integrated_graphics() {
        let devices = [
            device("AMD Radeon(TM) 890M Graphics", 18 * GIB),
            device("Microsoft Direct3D12 (NVIDIA GeForce RTX 3050)", 32 * GIB),
            device("NVIDIA GeForce RTX 3050", 4 * GIB),
            device("Microsoft Basic Render Driver", 64 * GIB),
            device("Intel(R) UHD Graphics 770", GIB),
        ];
        assert_eq!(ranked(&devices, false), [2, 0, 1]);
    }

    #[test]
    fn the_device_chosen_in_settings_is_used_when_it_can_be() {
        let devices = [
            device("AMD Radeon RX 6600", 8 * GIB),
            device("NVIDIA GeForce RTX 4070", 12 * GIB),
            device("AMD Radeon(TM) Graphics", GIB / 2),
            device("llvmpipe (LLVM 17.0.6, 256 bits)", 8 * GIB),
        ];
        let used = |preferred| choose(&devices, false, preferred);
        assert_eq!(used(None), Some(1));
        assert_eq!(used(Some("AMD Radeon RX 6600")), Some(0));
        assert_eq!(used(Some("amd radeon rx 6600")), Some(0));
        // Gone, too small or never run on: the helper's own choice.
        assert_eq!(used(Some("NVIDIA GeForce RTX 2080")), Some(1));
        assert_eq!(used(Some("AMD Radeon(TM) Graphics")), Some(1));
        assert_eq!(used(Some("llvmpipe (LLVM 17.0.6, 256 bits)")), Some(1));
        assert_eq!(choose(&[], false, Some("AMD Radeon RX 6600")), None);
        // Two cards of one name: the first.
        let twins = [
            device("NVIDIA GeForce RTX 3060", 12 * GIB),
            device("NVIDIA GeForce RTX 3060", 12 * GIB),
        ];
        assert_eq!(
            choose(&twins, false, Some("NVIDIA GeForce RTX 3060")),
            Some(0)
        );
    }

    /// On Linux the names are Mesa's or the proprietary drivers', with the driver's own words
    /// after the card's: the same rules hold.
    #[test]
    fn linux_names_are_ranked_alike() {
        let desktop = [
            device("AMD Radeon Graphics (RADV RENOIR)", 16 * GIB),
            device("AMD Radeon RX 6600 (RADV NAVI23)", 8 * GIB),
            device("NVIDIA GeForce RTX 3060", 12 * GIB),
            device("llvmpipe (LLVM 17.0.6, 256 bits)", 32 * GIB),
        ];
        assert_eq!(ranked(&desktop, false), [2, 1, 0]);
        // The RADV card first when it is the larger.
        let larger_radeon = [
            device("NVIDIA GeForce RTX 3050", 6 * GIB),
            device("AMD Radeon RX 7800 XT (RADV NAVI32)", 16 * GIB),
        ];
        assert_eq!(choose(&larger_radeon, false, None), Some(1));
        let intel = [
            device("Intel(R) Graphics (ADL GT2)", 16 * GIB),
            device("Intel(R) Arc(tm) A770 Graphics (DG2)", 16 * GIB),
        ];
        assert_eq!(choose(&intel, false, None), Some(1));
        assert_eq!(rank("Intel(R) Graphics (ADL GT2)"), 1);
        assert_eq!(choose(&desktop[3..], false, None), None);
        // A choice saved under the Linux name finds the card, in any case.
        let used = |name| choose(&desktop, false, Some(name));
        assert_eq!(used("AMD Radeon RX 6600 (RADV NAVI23)"), Some(1));
        assert_eq!(used("amd radeon rx 6600 (radv navi23)"), Some(1));
        // The same card saved under its Windows name is not found here: the helper's own choice.
        assert_eq!(used("AMD Radeon RX 6600"), Some(2));
        assert_eq!(used("llvmpipe (LLVM 17.0.6, 256 bits)"), Some(2));
    }
}
