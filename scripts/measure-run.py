"""Runs a program with its output and errors written to files, then prints the seconds it took
and the most memory it held at once, in MiB (its peak working set on Windows, its maximum
resident set elsewhere), and exits with the program's own exit code. Used by
.github/workflows/llama.yml to time the OCR models; the standard library only, on every runner.

    python scripts/measure-run.py <answer file> <log file> <program> [arguments...]
"""

import os
import subprocess
import sys
import time


def peak_windows(process):
    """The peak working set of a process that has ended, read through its handle."""
    import ctypes
    from ctypes import wintypes

    class Counters(ctypes.Structure):
        _fields_ = [
            ("cb", wintypes.DWORD),
            ("PageFaultCount", wintypes.DWORD),
            ("PeakWorkingSetSize", ctypes.c_size_t),
            ("WorkingSetSize", ctypes.c_size_t),
            ("QuotaPeakPagedPoolUsage", ctypes.c_size_t),
            ("QuotaPagedPoolUsage", ctypes.c_size_t),
            ("QuotaPeakNonPagedPoolUsage", ctypes.c_size_t),
            ("QuotaNonPagedPoolUsage", ctypes.c_size_t),
            ("PagefileUsage", ctypes.c_size_t),
            ("PeakPagefileUsage", ctypes.c_size_t),
        ]

    counters = Counters()
    counters.cb = ctypes.sizeof(Counters)
    get = ctypes.windll.kernel32.K32GetProcessMemoryInfo
    get.argtypes = [wintypes.HANDLE, ctypes.POINTER(Counters), wintypes.DWORD]
    if not get(wintypes.HANDLE(int(process._handle)), ctypes.byref(counters), counters.cb):
        return None
    return counters.PeakWorkingSetSize


def main():
    answer, log, *command = sys.argv[1:]
    # Windows starts a program named by a relative path with forward slashes only in full.
    if os.path.exists(command[0]):
        command[0] = os.path.abspath(command[0])
    started = time.monotonic()
    with open(answer, "wb") as out, open(log, "wb") as err:
        process = subprocess.Popen(command, stdout=out, stderr=err)
        if sys.platform == "win32":
            code = process.wait()
            peak = peak_windows(process)
        else:
            # The usage of this one child: kilobytes on Linux, bytes on macOS.
            _, status, usage = os.wait4(process.pid, 0)
            process.returncode = code = os.waitstatus_to_exitcode(status)
            peak = usage.ru_maxrss * (1 if sys.platform == "darwin" else 1024)
    seconds = time.monotonic() - started
    mib = "?" if peak is None else str(round(peak / 1024 / 1024))
    print(f"{seconds:.1f} {mib}")
    sys.exit(code)


main()
