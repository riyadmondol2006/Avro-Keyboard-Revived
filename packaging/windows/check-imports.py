#!/usr/bin/env python3
"""Fail if a Windows binary imports anything Windows 7 does not have.

Usage: check-imports.py <llvm-readobj> <file.exe|file.dll>...
A missing import makes Windows refuse to load the file at all, so this runs
in CI on every Windows build.
"""
import re
import subprocess
import sys

# DLLs that do not exist on Windows 7.
BAD_DLL = re.compile(
    r"^(combase\.dll|shcore\.dll|bcryptprimitives\.dll|d3d12\.dll|dcomp\.dll|"
    r"api-ms-win-.*-l1-[2-9]-\d+\.dll|api-ms-win-.*-l[2-9]-\d+-\d+\.dll|api-ms-win-core-winrt.*|ext-ms-.*)$",
    re.I,
)
# Functions added in Windows 8 or later.
BAD_FUNCTIONS = {
    "GetDpiForWindow", "GetDpiForSystem", "GetDpiForMonitor", "GetSystemMetricsForDpi",
    "AdjustWindowRectExForDpi", "EnableNonClientDpiScaling", "SetThreadDpiAwarenessContext",
    "GetThreadDpiAwarenessContext", "SetProcessDpiAwarenessContext", "SetProcessDpiAwareness",
    "GetWindowDpiAwarenessContext", "AreDpiAwarenessContextsEqual", "GetAwarenessFromDpiAwarenessContext",
    "LogicalToPhysicalPointForPerMonitorDPI", "PhysicalToLogicalPointForPerMonitorDPI",
    "GetSystemTimePreciseAsFileTime", "CreateFile2", "CopyFile2", "WaitOnAddress", "WakeByAddressSingle",
    "WakeByAddressAll", "SetThreadDescription", "GetThreadDescription", "ProcessPrng",
    "PrefetchVirtualMemory", "GetCurrentThreadStackLimits", "DiscardVirtualMemory", "OfferVirtualMemory",
    "EnableMouseInPointer", "GetPointerType", "GetPointerInfo", "GetPointerFrameInfo",
    "GetPointerFrameInfoHistory", "GetPointerPenInfo", "GetPointerTouchInfo", "IsImmersiveProcess",
    "GetPackageFamilyName", "GetCurrentPackageFullName", "CompareObjectHandles", "RoInitialize",
    "RoGetActivationFactory", "WindowsCreateString", "CoIncrementMTAUsage", "RoGetAgileReference",
    "CreateDXGIFactory2", "D3D12CreateDevice", "DwmGetUnmetTabRequirements",
}


def imports(readobj, path):
    out = subprocess.run([readobj, "--coff-imports", path], capture_output=True, text=True, check=True).stdout
    dll = None
    for line in out.splitlines():
        line = line.strip()
        if line.startswith("Name: "):
            dll = line[6:]
        elif line.startswith("Symbol: ") and dll:
            yield dll, line[8:].split(" (")[0]


def main():
    readobj, files = sys.argv[1], sys.argv[2:]
    bad = []
    for f in files:
        dlls = set()
        for dll, func in imports(readobj, f):
            dlls.add(dll.lower())
            if BAD_DLL.match(dll) or func in BAD_FUNCTIONS:
                bad.append(f"{f}: {dll}!{func}")
        print(f"{f}: imports {', '.join(sorted(dlls))}")
    if bad:
        print("\nNot available on Windows 7:\n  " + "\n  ".join(bad))
        sys.exit(1)
    print("OK: every import exists on Windows 7")


if __name__ == "__main__":
    main()
