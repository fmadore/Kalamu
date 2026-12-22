# The app's own window on Windows, for the store's screenshots: given its size, then captured
# whole, title bar included, which the DevTools protocol cannot do (it knows the page alone).
#
#   window.ps1 -Action size    -ProcessId <pid> -Width 1920 -Height 1080
#   window.ps1 -Action capture -ProcessId <pid> -Width 1920 -Height 1080 -Out <file.png>
#
# Sizes are the screen's own pixels, of the frame a person sees: Windows keeps a few invisible
# pixels around it to resize by, left out here. The window draws itself (PrintWindow), so
# another window over it does not show. The image has no transparency. Prints the display's
# scaling in percent.
param(
	[Parameter(Mandatory)][ValidateSet('size', 'capture')][string]$Action,
	[Parameter(Mandatory)][int]$ProcessId,
	[Parameter(Mandatory)][int]$Width,
	[Parameter(Mandatory)][int]$Height,
	[string]$Out
)
$ErrorActionPreference = 'Stop'

# One class, so that every call is made on a thread that sees real pixels whatever the scaling.
Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
using System.Threading;

public static class StoreWindow {
	[StructLayout(LayoutKind.Sequential)]
	struct Rect { public int Left, Top, Right, Bottom; }

	[DllImport("user32.dll")] static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
	[DllImport("user32.dll")] static extern uint GetDpiForWindow(IntPtr window);
	[DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr window, out Rect rect);
	[DllImport("user32.dll")] static extern bool ShowWindow(IntPtr window, int command);
	[DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr window, IntPtr after, int x, int y, int width, int height, uint flags);
	[DllImport("user32.dll")] static extern bool PrintWindow(IntPtr window, IntPtr target, uint flags);
	[DllImport("dwmapi.dll")] static extern int DwmGetWindowAttribute(IntPtr window, int attribute, out Rect value, int size);

	const int PerMonitorAwareV2 = -4, ExtendedFrameBounds = 9, Restore = 9;
	const uint NoZOrder = 0x4, NoActivate = 0x10, RenderFullContent = 0x2;

	static void Measure(IntPtr window, out Rect outer, out Rect frame) {
		if (!GetWindowRect(window, out outer)) throw new Exception("the window's place could not be read");
		int failed = DwmGetWindowAttribute(window, ExtendedFrameBounds, out frame, Marshal.SizeOf(typeof(Rect)));
		if (failed != 0) throw new Exception("the window's frame could not be read (" + failed + ")");
	}

	static void Check(Rect frame, int width, int height) {
		int w = frame.Right - frame.Left, h = frame.Bottom - frame.Top;
		if (w != width || h != height)
			throw new Exception("the window is " + w + " x " + h + ", not " + width + " x " + height + ": the screen must be at least that large");
	}

	static uint Scaling(IntPtr window) { return GetDpiForWindow(window) * 100 / 96; }

	public static uint Size(IntPtr window, int width, int height) {
		SetThreadDpiAwarenessContext(new IntPtr(PerMonitorAwareV2));
		Rect outer, frame;
		ShowWindow(window, Restore);
		// Twice: moved to the main screen first, whose scaling may change the invisible edges.
		for (int i = 0; i < 2; i++) {
			Measure(window, out outer, out frame);
			int left = frame.Left - outer.Left, top = frame.Top - outer.Top;
			int right = outer.Right - frame.Right, bottom = outer.Bottom - frame.Bottom;
			SetWindowPos(window, IntPtr.Zero, -left, -top, width + left + right, height + top + bottom, NoZOrder | NoActivate);
			Thread.Sleep(300);
		}
		Measure(window, out outer, out frame);
		Check(frame, width, height);
		return Scaling(window);
	}

	public static uint Capture(IntPtr window, int width, int height, string path) {
		SetThreadDpiAwarenessContext(new IntPtr(PerMonitorAwareV2));
		Rect outer, frame;
		Measure(window, out outer, out frame);
		Check(frame, width, height);
		using (Bitmap whole = new Bitmap(outer.Right - outer.Left, outer.Bottom - outer.Top, PixelFormat.Format32bppRgb))
		using (Bitmap seen = new Bitmap(width, height, PixelFormat.Format24bppRgb)) {
			using (Graphics g = Graphics.FromImage(whole)) {
				IntPtr target = g.GetHdc();
				bool drawn;
				try { drawn = PrintWindow(window, target, RenderFullContent); }
				finally { g.ReleaseHdc(target); }
				if (!drawn) throw new Exception("the window did not draw itself");
			}
			using (Graphics g = Graphics.FromImage(seen))
				g.DrawImage(whole, new Rectangle(0, 0, width, height),
					new Rectangle(frame.Left - outer.Left, frame.Top - outer.Top, width, height), GraphicsUnit.Pixel);
			// A webview that did not draw leaves one flat colour under the title bar.
			Dictionary<int, bool> colours = new Dictionary<int, bool>();
			for (int y = height / 8; y < height; y += 7)
				for (int x = 0; x < width; x += 7) colours[seen.GetPixel(x, y).ToArgb()] = true;
			if (colours.Count < 16) throw new Exception("the window was captured empty (" + colours.Count + " colours)");
			seen.Save(path, ImageFormat.Png);
		}
		return Scaling(window);
	}
}
'@

$window = (Get-Process -Id $ProcessId).MainWindowHandle
if ($window -eq [IntPtr]::Zero) { throw "process $ProcessId shows no window" }
if ($Action -eq 'size') {
	[StoreWindow]::Size($window, $Width, $Height)
} else {
	if (-not $Out) { throw '-Out names the image' }
	[StoreWindow]::Capture($window, $Width, $Height, $Out)
}
