#!/usr/bin/env python3
"""Fail if a Windows binary imports anything Windows 7 does not have.

Usage: check-imports.py <llvm-readobj> <file.exe|file.dll>...
A missing import makes Windows refuse to load the file at all, so this runs
in CI on every Windows build. Delay-loaded imports are only looked up when
first called, so only the ones known never to be called on Windows 7 are
allowed.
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


# Delay-loaded imports that are never called on Windows 7: the `windows`
# crate's IMarshal support for weak references (our COM objects are not
# agile, and nothing asks a weak reference for IMarshal).
ALLOWED_DELAYED = {("combase.dll", "CoCreateFreeThreadedMarshaler")}


def imports(readobj, path):
    """Yield (dll, function, delayed) for every import of `path`."""
    out = subprocess.run([readobj, "--coff-imports", path], capture_output=True, text=True, check=True).stdout
    stack = []
    dll = None
    for line in out.splitlines():
        line = line.strip()
        if line.endswith("{"):
            stack.append(line[:-1].strip())
            continue
        if line == "}":
            if stack:
                stack.pop()
            continue
        if not stack:
            continue
        if line.startswith("Name: ") and len(stack) == 1:
            dll = line[6:]
        elif line.startswith("Symbol: ") and dll:
            yield dll, line[8:].split(" (")[0], stack[0] == "DelayImport"


def main():
    readobj, files = sys.argv[1], sys.argv[2:]
    bad = []
    for f in files:
        dlls, delayed = set(), set()
        for dll, func, is_delayed in imports(readobj, f):
            (delayed if is_delayed else dlls).add(dll.lower())
            if is_delayed and (dll.lower(), func) in ALLOWED_DELAYED:
                continue
            if BAD_DLL.match(dll) or func in BAD_FUNCTIONS:
                kind = " (delay-loaded)" if is_delayed else ""
                bad.append(f"{f}: {dll}!{func}{kind}")
        print(f"{f}: imports {', '.join(sorted(dlls))}")
        if delayed:
            print(f"{f}: loads on first use {', '.join(sorted(delayed))}")
    if bad:
        print("\nNot available on Windows 7:\n  " + "\n  ".join(bad))
        sys.exit(1)
    print("OK: every import exists on Windows 7")


if __name__ == "__main__":
    main()
