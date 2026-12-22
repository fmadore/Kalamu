// The app's own window on a Mac, for the store's screenshots: captured whole, title bar and
// buttons included, which nothing in the app can do. The app gives it its size itself
// (`src-tauri/src/test_overrides/stage.rs`).
//
//   swift window.swift <pid> <width> <height> <file.png>
//
// The size is the picture's, in pixels. Another window over it does not show, and its shadow is
// left out. The store takes no transparency, so what shows behind the rounded corners is painted
// white. The app this runs in (Terminal, or the editor) needs macOS's leave to record the screen.
import AppKit
import ImageIO
import UniformTypeIdentifiers

func stop(_ why: String) -> Never {
	FileHandle.standardError.write(Data((why + "\n").utf8))
	exit(1)
}

let given = CommandLine.arguments
guard given.count == 5, let pid = Int(given[1]), let width = Int(given[2]), let height = Int(given[3])
else { stop("window.swift <pid> <width> <height> <file.png>") }

guard CGPreflightScreenCaptureAccess() else {
	stop(
		"macOS does not let this app record the screen: allow it in System Settings › Privacy & Security › Screen & System Audio Recording, then start it again"
	)
}

// In front, or its title bar is drawn grey: someone working at the Mac meanwhile takes the front.
func inFront() -> Bool { NSWorkspace.shared.frontmostApplication?.processIdentifier == pid_t(pid) }
let patience = Date(timeIntervalSinceNow: 10)
while !inFront() {
	guard Date() < patience else {
		stop("the app did not come to the front: leave the Mac alone while the pictures are taken")
	}
	NSRunningApplication(processIdentifier: pid_t(pid))?.activate()
	RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.25))
}
// The title bar takes a moment to be drawn as the front window's.
RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.3))

// Its ordinary windows, not the menu bar's icon: the largest is the main one.
let windows = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
func area(_ window: [String: Any]) -> Double {
	let bounds = window[kCGWindowBounds as String] as? [String: Double] ?? [:]
	return (bounds["Width"] ?? 0) * (bounds["Height"] ?? 0)
}
let own = windows.filter {
	$0[kCGWindowOwnerPID as String] as? Int == pid && $0[kCGWindowLayer as String] as? Int == 0
}
guard let window = own.max(by: { area($0) < area($1) }), let id = window[kCGWindowNumber as String] as? Int
else { stop("process \(pid) shows no window") }

let raw = FileManager.default.temporaryDirectory.appendingPathComponent("kalamu-window-\(pid).png")
defer { try? FileManager.default.removeItem(at: raw) }
let capture = Process()
capture.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture")
capture.arguments = ["-x", "-o", "-t", "png", "-l\(id)", raw.path]
try capture.run()
capture.waitUntilExit()

guard capture.terminationStatus == 0,
	let source = CGImageSourceCreateWithURL(raw as CFURL, nil),
	let image = CGImageSourceCreateImageAtIndex(source, 0, nil)
else { stop("the window was not captured") }
guard image.width == width, image.height == height else {
	stop("the window is \(image.width) x \(image.height), not \(width) x \(height)")
}

let space = image.colorSpace?.model == .rgb ? image.colorSpace! : CGColorSpace(name: CGColorSpace.sRGB)!
guard
	let sheet = CGContext(
		data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: 0, space: space,
		bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue)
else { stop("the picture could not be made") }
let whole = CGRect(x: 0, y: 0, width: width, height: height)
sheet.setFillColor(CGColor(gray: 1, alpha: 1))
sheet.fill(whole)
sheet.draw(image, in: whole)

// A webview that did not draw leaves one flat colour under the title bar.
var colours = Set<UInt32>()
let pixels = sheet.data!.assumingMemoryBound(to: UInt32.self)
for y in stride(from: height / 8, to: height, by: 7) {
	for x in stride(from: 0, to: width, by: 7) { colours.insert(pixels[y * sheet.bytesPerRow / 4 + x]) }
}
guard colours.count >= 16 else { stop("the window was captured empty (\(colours.count) colours)") }

let out = URL(fileURLWithPath: given[4])
guard let picture = sheet.makeImage(),
	let file = CGImageDestinationCreateWithURL(out as CFURL, UTType.png.identifier as CFString, 1, nil)
else { stop("the picture could not be made") }
CGImageDestinationAddImage(file, picture, nil)
guard CGImageDestinationFinalize(file) else { stop("\(out.path) could not be written") }
