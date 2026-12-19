//! The few Text Input Source Services functions (Carbon / HIToolbox,
//! `TextInputSources.h`) needed to register, enable, select and disable the
//! input method.

use std::ffi::c_void;
use std::path::Path;
use std::ptr::NonNull;

use objc2_core_foundation::{
    CFArray, CFBoolean, CFDictionary, CFRetained, CFString, CFType, CFURL,
};

type OSStatus = i32;

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    static kTISPropertyBundleID: &'static CFString;
    static kTISPropertyInputSourceID: &'static CFString;
    static kTISPropertyInputSourceIsEnabled: &'static CFString;
    static kTISPropertyInputSourceIsEnableCapable: &'static CFString;
    static kTISPropertyInputSourceIsSelectCapable: &'static CFString;

    /// `CFArrayRef TISCreateInputSourceList(CFDictionaryRef properties, Boolean includeAllInstalled)`
    fn TISCreateInputSourceList(
        properties: *const c_void,
        include_all_installed: u8,
    ) -> *mut c_void;
    /// `void *TISGetInputSourceProperty(TISInputSourceRef, CFStringRef)` (Get rule)
    fn TISGetInputSourceProperty(source: *const c_void, key: *const c_void) -> *const c_void;
    fn TISRegisterInputSource(location: *const c_void) -> OSStatus;
    fn TISEnableInputSource(source: *const c_void) -> OSStatus;
    fn TISDisableInputSource(source: *const c_void) -> OSStatus;
    fn TISSelectInputSource(source: *const c_void) -> OSStatus;
}

fn ptr<T: ?Sized>(r: &T) -> *const c_void {
    (r as *const T).cast()
}

/// One input source (`TISInputSourceRef`).
pub struct Source(CFRetained<CFType>);

impl Source {
    fn raw(&self) -> *const c_void {
        ptr::<CFType>(&self.0)
    }

    fn property(&self, key: &CFString) -> Option<&CFType> {
        // SAFETY: valid source and key; the result is owned by the source
        // (Get rule), so it lives as long as `self`.
        let p = unsafe { TISGetInputSourceProperty(self.raw(), ptr(key)) };
        // SAFETY: a CFTypeRef or NULL.
        unsafe { p.cast::<CFType>().as_ref() }
    }

    fn bool_property(&self, key: &CFString) -> Option<bool> {
        self.property(key)?
            .downcast_ref::<CFBoolean>()
            .map(CFBoolean::as_bool)
    }

    pub fn id(&self) -> String {
        // SAFETY: Carbon constant.
        let key = unsafe { kTISPropertyInputSourceID };
        self.property(key)
            .and_then(|p| p.downcast_ref::<CFString>())
            .map(|s| s.to_string())
            .unwrap_or_default()
    }

    pub fn is_enabled(&self) -> bool {
        // SAFETY: Carbon constant.
        self.bool_property(unsafe { kTISPropertyInputSourceIsEnabled })
            .unwrap_or(false)
    }

    pub fn is_enable_capable(&self) -> bool {
        // SAFETY: Carbon constant.
        self.bool_property(unsafe { kTISPropertyInputSourceIsEnableCapable })
            .unwrap_or(true)
    }

    pub fn is_select_capable(&self) -> bool {
        // SAFETY: Carbon constant.
        self.bool_property(unsafe { kTISPropertyInputSourceIsSelectCapable })
            .unwrap_or(false)
    }

    pub fn enable(&self) -> Result<(), OSStatus> {
        // SAFETY: valid source.
        check(unsafe { TISEnableInputSource(self.raw()) })
    }

    pub fn disable(&self) -> Result<(), OSStatus> {
        // SAFETY: valid source.
        check(unsafe { TISDisableInputSource(self.raw()) })
    }

    pub fn select(&self) -> Result<(), OSStatus> {
        // SAFETY: valid source.
        check(unsafe { TISSelectInputSource(self.raw()) })
    }
}

fn check(status: OSStatus) -> Result<(), OSStatus> {
    if status == 0 { Ok(()) } else { Err(status) }
}

/// All input sources (enabled or not) of the bundle `bundle_id`.
pub fn sources_of_bundle(bundle_id: &str) -> Vec<Source> {
    let value = CFString::from_str(bundle_id);
    // SAFETY: Carbon constant.
    let key: &CFString = unsafe { kTISPropertyBundleID };
    let filter: CFRetained<CFDictionary<CFString, CFString>> =
        CFDictionary::from_slices(&[key], &[&*value]);
    // SAFETY: valid dictionary; returns a +1 CFArrayRef (Create rule) or NULL.
    let list =
        unsafe { TISCreateInputSourceList(ptr::<CFDictionary<CFString, CFString>>(&filter), 1) };
    let Some(list) = NonNull::new(list.cast::<CFArray<CFType>>()) else {
        return Vec::new();
    };
    // SAFETY: we own the +1 reference returned by a Create function.
    let list: CFRetained<CFArray<CFType>> = unsafe { CFRetained::from_raw(list) };
    list.iter().map(Source).collect()
}

/// Make a bundle known to the Text Input Sources system.
pub fn register(bundle: &Path) -> Result<(), String> {
    let url = CFURL::from_directory_path(bundle)
        .ok_or_else(|| format!("invalid path {}", bundle.display()))?;
    // SAFETY: valid CFURLRef.
    check(unsafe { TISRegisterInputSource(ptr::<CFURL>(&url)) })
        .map_err(|s| format!("TISRegisterInputSource failed with status {s}"))
}
