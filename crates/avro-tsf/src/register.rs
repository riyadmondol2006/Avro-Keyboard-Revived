//! Registering the text service with Windows.
//!
//! * `regsvr32 avro_tsf.dll` (run by the installer as administrator) calls
//!   [`register_server`]: COM class + TSF input profiles + capabilities.
//! * The settings app calls [`enable_for_current_user`] to add
//!   "Bangla — Avro Keyboard Revived" to the user's input methods; the
//!   uninstaller removes it again with [`disable_for_current_user`].

use std::ffi::c_void;
use std::path::PathBuf;

use windows::Win32::Foundation::{ERROR_SUCCESS, MAX_PATH};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoUninitialize,
};
use windows::Win32::System::LibraryLoader::{GetModuleFileNameW, GetProcAddress, LoadLibraryW};
use windows::Win32::System::Registry::*;
use windows::Win32::UI::Input::KeyboardAndMouse::HKL;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::TextServices::*;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows_core::{BOOL, GUID, PCWSTR, s, w};

use crate::guids::*;
use crate::util::{wide, wide_z};

const DESCRIPTION: &str = "Avro Keyboard Revived";
/// Keyboard layout used underneath the text service (US English), so
/// English typing and key positions behave as expected.
const PREFERRED_LAYOUT_US: u32 = 0x0000_0409;

const CATEGORIES: [GUID; 4] = [
    GUID_TFCAT_TIP_KEYBOARD,
    GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT,
    GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT,
    GUID_TFCAT_TIPCAP_INPUTMODECOMPARTMENT,
];

pub const PROFILES: [(u16, GUID); 2] =
    [(LANGID_BN_BD, PROFILE_BN_BD), (LANGID_BN_IN, PROFILE_BN_IN)];

fn clsid_key() -> String {
    format!("SOFTWARE\\Classes\\CLSID\\{{{CLSID_TEXT_SERVICE:?}}}")
}

/// Full path of this DLL.
pub fn dll_path() -> windows_core::Result<String> {
    let mut buf = vec![0u16; MAX_PATH as usize * 4];
    let n = unsafe { GetModuleFileNameW(Some(crate::dll_instance().into()), &mut buf) } as usize;
    if n == 0 {
        return Err(windows_core::Error::from_thread());
    }
    Ok(String::from_utf16_lossy(&buf[..n]))
}

fn set_string(key: HKEY, name: Option<&str>, value: &str) -> windows_core::Result<()> {
    let data = wide_z(value);
    let name_w = name.map(wide_z);
    let bytes = unsafe { std::slice::from_raw_parts(data.as_ptr() as *const u8, data.len() * 2) };
    let r = unsafe {
        RegSetValueExW(
            key,
            name_w
                .as_ref()
                .map(|n| PCWSTR(n.as_ptr()))
                .unwrap_or(PCWSTR::null()),
            Some(0),
            REG_SZ,
            Some(bytes),
        )
    };
    if r == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(r.to_hresult().into())
    }
}

fn create_key(parent: HKEY, path: &str) -> windows_core::Result<HKEY> {
    let p = wide_z(path);
    let mut key = HKEY::default();
    let r = unsafe {
        RegCreateKeyExW(
            parent,
            PCWSTR(p.as_ptr()),
            Some(0),
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut key,
            None,
        )
    };
    if r == ERROR_SUCCESS {
        Ok(key)
    } else {
        Err(r.to_hresult().into())
    }
}

struct ComInit(bool);

impl ComInit {
    fn new() -> Self {
        Self(unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok())
    }
}

impl Drop for ComInit {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}

/// `DllRegisterServer`.
pub fn register_server() -> windows_core::Result<()> {
    let path = dll_path()?;
    unsafe {
        let key = create_key(HKEY_LOCAL_MACHINE, &clsid_key())?;
        set_string(key, None, DESCRIPTION)?;
        let _ = RegCloseKey(key);
        let key = create_key(
            HKEY_LOCAL_MACHINE,
            &format!("{}\\InprocServer32", clsid_key()),
        )?;
        set_string(key, None, &path)?;
        set_string(key, Some("ThreadingModel"), "Apartment")?;
        let _ = RegCloseKey(key);
    }
    let _com = ComInit::new();
    unsafe {
        let mgr: ITfInputProcessorProfileMgr =
            CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?;
        let desc = wide(DESCRIPTION);
        let icon = wide(&path);
        for (lang, profile) in PROFILES {
            mgr.RegisterProfile(
                &CLSID_TEXT_SERVICE,
                lang,
                &profile,
                &desc,
                &icon,
                0,
                HKL::default(),
                PREFERRED_LAYOUT_US,
                true,
                0,
            )?;
        }
        let cats: ITfCategoryMgr =
            CoCreateInstance(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)?;
        for cat in CATEGORIES {
            cats.RegisterCategory(&CLSID_TEXT_SERVICE, &cat, &CLSID_TEXT_SERVICE)?;
        }
    }
    Ok(())
}

/// `DllUnregisterServer`.
pub fn unregister_server() -> windows_core::Result<()> {
    {
        let _com = ComInit::new();
        unsafe {
            if let Ok(mgr) = CoCreateInstance::<_, ITfInputProcessorProfileMgr>(
                &CLSID_TF_InputProcessorProfiles,
                None,
                CLSCTX_INPROC_SERVER,
            ) {
                for (lang, profile) in PROFILES {
                    let _ = mgr.UnregisterProfile(&CLSID_TEXT_SERVICE, lang, &profile, 0);
                }
            }
            if let Ok(cats) = CoCreateInstance::<_, ITfCategoryMgr>(
                &CLSID_TF_CategoryMgr,
                None,
                CLSCTX_INPROC_SERVER,
            ) {
                for cat in CATEGORIES {
                    let _ = cats.UnregisterCategory(&CLSID_TEXT_SERVICE, &cat, &CLSID_TEXT_SERVICE);
                }
            }
        }
    }
    let k = wide_z(&clsid_key());
    unsafe {
        let _ = RegDeleteTreeW(HKEY_LOCAL_MACHINE, PCWSTR(k.as_ptr()));
    }
    Ok(())
}

/// Is the COM class registered (the input method is installed)?
pub fn is_installed() -> bool {
    let k = wide_z(&format!("{}\\InprocServer32", clsid_key()));
    let mut key = HKEY::default();
    let r = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(k.as_ptr()),
            Some(0),
            KEY_READ,
            &mut key,
        )
    };
    if r == ERROR_SUCCESS {
        unsafe {
            let _ = RegCloseKey(key);
        }
        true
    } else {
        false
    }
}

/// Is "Bangla — Avro Keyboard Revived" in the current user's input methods?
pub fn is_enabled_for_current_user() -> bool {
    PROFILES
        .iter()
        .any(|(lang, profile)| is_profile_enabled(*lang, profile))
}

/// Is this one profile (Bangladesh or India) in the user's input methods?
fn is_profile_enabled(lang: u16, profile: &GUID) -> bool {
    let _com = ComInit::new();
    unsafe {
        let Ok(profiles) = CoCreateInstance::<_, ITfInputProcessorProfiles>(
            &CLSID_TF_InputProcessorProfiles,
            None,
            CLSCTX_INPROC_SERVER,
        ) else {
            return false;
        };
        profiles
            .IsEnabledLanguageProfile(&CLSID_TEXT_SERVICE, lang, profile)
            .is_ok_and(|b| b.as_bool())
    }
}

type InstallLayoutOrTipFn = unsafe extern "system" fn(PCWSTR, u32) -> BOOL;

/// `InstallLayoutOrTip` flag: remove instead of add.
const ILOT_UNINSTALL: u32 = 0x0000_0001;

/// `InstallLayoutOrTip` from input.dll (looked up at run time: it is not in
/// any import library).
fn install_layout_or_tip() -> windows_core::Result<InstallLayoutOrTipFn> {
    unsafe {
        let lib = LoadLibraryW(w!("input.dll"))?;
        let Some(f) = GetProcAddress(lib, s!("InstallLayoutOrTip")) else {
            return Err(windows_core::Error::from_thread());
        };
        Ok(std::mem::transmute::<
            unsafe extern "system" fn() -> isize,
            InstallLayoutOrTipFn,
        >(f))
    }
}

/// Add the input method to the current user's language list (adds the
/// Bangla language if needed).
pub fn enable_for_current_user() -> windows_core::Result<()> {
    let f = install_layout_or_tip()?;
    let tip = wide_z(&layout_or_tip_string(LANGID_BN_BD, &PROFILE_BN_BD));
    unsafe {
        if f(PCWSTR(tip.as_ptr()), 0).as_bool() {
            Ok(())
        } else {
            Err(windows_core::Error::from_thread())
        }
    }
}

/// Take the input method out of the current user's language list (run by
/// the uninstaller), so no dead "Bangla" entry is left behind.
pub fn disable_for_current_user() -> windows_core::Result<()> {
    let f = install_layout_or_tip()?;
    let mut result = Ok(());
    for (lang, profile) in PROFILES {
        if !is_profile_enabled(lang, &profile) {
            continue;
        }
        let tip = wide_z(&layout_or_tip_string(lang, &profile));
        if unsafe { !f(PCWSTR(tip.as_ptr()), ILOT_UNINSTALL).as_bool() } {
            result = Err(windows_core::Error::from_thread());
        }
    }
    result
}

/// Start a program the way Explorer does: if it needs administrator rights,
/// Windows shows its usual prompt (starting it directly fails with error
/// 740 instead).
pub fn shell_open(file: &str, params: &str) -> Result<(), String> {
    let f = wide_z(file);
    let p = wide_z(params);
    let r = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            PCWSTR(f.as_ptr()),
            PCWSTR(p.as_ptr()),
            None,
            SW_SHOWNORMAL,
        )
    };
    // Values above 32 mean success.
    if r.0 as isize > 32 {
        Ok(())
    } else {
        Err(format!(
            "Windows could not start it (code {})",
            r.0 as isize
        ))
    }
}

/// Start the settings app (installed next to the `tsf` folder).
pub fn launch_settings_app() {
    let Ok(dll) = dll_path() else { return };
    let mut p = PathBuf::from(dll);
    // <install>\tsf\<version>\avro_tsf_x64.dll -> <install>\AvroKeyboardRevived.exe
    for _ in 0..3 {
        p.pop();
        let exe = p.join("AvroKeyboardRevived.exe");
        if exe.exists() {
            let exe_w = wide_z(&exe.to_string_lossy());
            unsafe {
                ShellExecuteW(
                    None,
                    w!("open"),
                    PCWSTR(exe_w.as_ptr()),
                    None,
                    None,
                    SW_SHOWNORMAL,
                );
            }
            return;
        }
    }
    let _: *const c_void = std::ptr::null();
}

type RtlGetVersionFn = unsafe extern "system" fn(*mut OsVersionInfo) -> i32;

#[repr(C)]
struct OsVersionInfo {
    size: u32,
    major: u32,
    minor: u32,
    build: u32,
    platform: u32,
    csd: [u16; 128],
}

/// The real Windows version as (major, minor, build), e.g. (6, 1, 7601) for
/// Windows 7 SP1 and (10, 0, 22631) for Windows 11.
pub fn windows_version() -> (u32, u32, u32) {
    unsafe {
        let Ok(ntdll) = windows::Win32::System::LibraryLoader::GetModuleHandleW(w!("ntdll.dll"))
        else {
            return (10, 0, 0);
        };
        let Some(f) = GetProcAddress(ntdll, s!("RtlGetVersion")) else {
            return (10, 0, 0);
        };
        let f: RtlGetVersionFn =
            std::mem::transmute::<unsafe extern "system" fn() -> isize, RtlGetVersionFn>(f);
        let mut v = OsVersionInfo {
            size: std::mem::size_of::<OsVersionInfo>() as u32,
            major: 0,
            minor: 0,
            build: 0,
            platform: 0,
            csd: [0; 128],
        };
        if f(&mut v) == 0 {
            (v.major, v.minor, v.build)
        } else {
            (10, 0, 0)
        }
    }
}

/// Windows 7 (or Vista): no Windows+Space switching, no Settings app.
pub fn is_windows7_or_older() -> bool {
    let (major, minor, _) = windows_version();
    major < 6 || (major == 6 && minor <= 1)
}
