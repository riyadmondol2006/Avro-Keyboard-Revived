//! # avro-tsf
//!
//! The Windows input method of Avro Keyboard Revived: a Text Services
//! Framework (TSF) text input processor, loaded by Windows into every
//! application that receives keyboard input.
//!
//! Unlike the original Avro Keyboard (a global keyboard hook that typed
//! letters and then deleted and re-typed them with fake Backspaces), this is
//! a real input method: the word being typed is a TSF *composition* that the
//! application itself displays and finally commits. That removes the root
//! cause of the most common complaints: garbled or out-of-order text in
//! browsers and Facebook/Messenger, Word freezing, Excel deleting text, and
//! interference from "keyboard protection" security software.

#![cfg_attr(not(windows), allow(dead_code))]

#[cfg(windows)]
pub mod guids;

#[cfg(windows)]
mod bar_look;
#[cfg(windows)]
mod candidate;
#[cfg(windows)]
mod edit;
#[cfg(windows)]
mod factory;
#[cfg(windows)]
mod hotkey;
#[cfg(windows)]
mod keys;
#[cfg(windows)]
mod langbar;
#[cfg(windows)]
mod menu;
#[cfg(windows)]
mod paint;
#[cfg(windows)]
pub mod register;
#[cfg(windows)]
mod service;
#[cfg(all(windows, feature = "shots"))]
pub mod shots;
#[cfg(windows)]
pub mod topbar;
#[cfg(windows)]
mod util;

#[cfg(windows)]
pub use exports::*;

#[cfg(windows)]
mod exports {
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicPtr, Ordering};

    use windows::Win32::Foundation::{
        CLASS_E_CLASSNOTAVAILABLE, E_POINTER, HINSTANCE, S_FALSE, S_OK,
    };
    use windows::Win32::System::Com::IClassFactory;
    use windows::Win32::System::SystemServices::DLL_PROCESS_ATTACH;
    use windows_core::{BOOL, GUID, HRESULT, Interface};

    use crate::factory::ClassFactory;
    use crate::guids::CLSID_TEXT_SERVICE;

    static DLL_INSTANCE: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());

    /// Module handle of this DLL (for resources and the registry path).
    pub fn dll_instance() -> HINSTANCE {
        HINSTANCE(DLL_INSTANCE.load(Ordering::Relaxed))
    }

    #[unsafe(no_mangle)]
    extern "system" fn DllMain(hinst: HINSTANCE, reason: u32, _reserved: *mut c_void) -> BOOL {
        if reason == DLL_PROCESS_ATTACH {
            DLL_INSTANCE.store(hinst.0, Ordering::Relaxed);
        }
        BOOL(1)
    }

    #[unsafe(no_mangle)]
    extern "system" fn DllGetClassObject(
        rclsid: *const GUID,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> HRESULT {
        if ppv.is_null() || rclsid.is_null() || riid.is_null() {
            return E_POINTER;
        }
        unsafe {
            *ppv = std::ptr::null_mut();
            if *rclsid != CLSID_TEXT_SERVICE {
                return CLASS_E_CLASSNOTAVAILABLE;
            }
            let factory: IClassFactory = ClassFactory.into();
            factory.query(riid, ppv)
        }
    }

    #[unsafe(no_mangle)]
    extern "system" fn DllCanUnloadNow() -> HRESULT {
        // Never unload: TSF objects may still reference our code.
        S_FALSE
    }

    #[unsafe(no_mangle)]
    extern "system" fn DllRegisterServer() -> HRESULT {
        match crate::register::register_server() {
            Ok(()) => S_OK,
            Err(e) => e.code(),
        }
    }

    #[unsafe(no_mangle)]
    extern "system" fn DllUnregisterServer() -> HRESULT {
        match crate::register::unregister_server() {
            Ok(()) => S_OK,
            Err(e) => e.code(),
        }
    }
}
