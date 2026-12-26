
windows_link::link!("ole32.dll" "system" fn CoTaskMemAlloc(cb : usize) -> *mut core::ffi::c_void);
windows_link::link!("ole32.dll" "system" fn CoTaskMemFree(pv : *const core::ffi::c_void));
windows_link::link!("kernel32.dll" "system" fn EncodePointer(ptr : *const core::ffi::c_void) -> *mut core::ffi::c_void);
windows_link::link!("kernel32.dll" "system" fn FreeLibrary(hlibmodule : HMODULE) -> BOOL);
windows_link::link!("kernel32.dll" "system" fn GetProcAddress(hmodule : HMODULE, lpprocname : PCSTR) -> FARPROC);
windows_link::link!("kernel32.dll" "system" fn LoadLibraryExA(lplibfilename : PCSTR, hfile : HANDLE, dwflags : LOAD_LIBRARY_FLAGS) -> HMODULE);

windows_link::link!("rpcrt4.dll" "system" fn UuidCreate(uuid : *mut GUID) -> RPC_STATUS);


// Keep WinRT entry points optional: Windows 7 has neither combase.dll nor
// the WinRT API-set DLL. The Windows 8+ path is resolved only when a caller
// actually asks for a WinRT activation factory.
unsafe fn resolve_optional<T: Copy>(library: &[u8], symbol: &[u8]) -> Option<T> {
    let module = unsafe {
        LoadLibraryExA(library.as_ptr(), core::ptr::null_mut(), 0)
    };
    if module.is_null() {
        return None;
    }
    let address = unsafe { GetProcAddress(module, symbol.as_ptr()) }?;
    // Keep the module loaded: the function pointer and any returned COM
    // factory may outlive this call.
    Some(unsafe { core::mem::transmute_copy(&address) })
}

#[allow(non_snake_case)]
pub unsafe fn CoIncrementMTAUsage(cookie: *mut CO_MTA_USAGE_COOKIE) -> HRESULT {
    type Function = unsafe extern "system" fn(*mut CO_MTA_USAGE_COOKIE) -> HRESULT;
    let function = unsafe {
        resolve_optional::<Function>(b"combase.dll\0", b"CoIncrementMTAUsage\0")
            .or_else(|| resolve_optional::<Function>(b"ole32.dll\0", b"CoIncrementMTAUsage\0"))
    };
    match function {
        Some(function) => unsafe { function(cookie) },
        None => 0x80004001u32 as HRESULT, // E_NOTIMPL
    }
}

#[allow(non_snake_case)]
pub unsafe fn RoGetActivationFactory(
    activatableclassid: HSTRING,
    iid: *const GUID,
    factory: *mut *mut core::ffi::c_void,
) -> HRESULT {
    type Function = unsafe extern "system" fn(
        HSTRING,
        *const GUID,
        *mut *mut core::ffi::c_void,
    ) -> HRESULT;
    let function = unsafe {
        resolve_optional::<Function>(
            b"api-ms-win-core-winrt-l1-1-0.dll\0",
            b"RoGetActivationFactory\0",
        )
        .or_else(|| {
            resolve_optional::<Function>(b"combase.dll\0", b"RoGetActivationFactory\0")
        })
    };
    match function {
        Some(function) => unsafe { function(activatableclassid, iid, factory) },
        None => 0x80004001u32 as HRESULT, // E_NOTIMPL (WinRT is unavailable)
    }
}

pub type BOOL = i32;
pub type CO_MTA_USAGE_COOKIE = *mut core::ffi::c_void;
pub type FARPROC = Option<unsafe extern "system" fn() -> isize>;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GUID {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}
impl GUID {
    pub const fn from_u128(uuid: u128) -> Self {
        Self {
            data1: (uuid >> 96) as u32,
            data2: (uuid >> 80 & 0xffff) as u16,
            data3: (uuid >> 64 & 0xffff) as u16,
            data4: (uuid as u64).to_be_bytes(),
        }
    }
}
pub type HANDLE = *mut core::ffi::c_void;
pub type HINSTANCE = *mut core::ffi::c_void;
pub type HMODULE = *mut core::ffi::c_void;
pub type HRESULT = i32;
pub type LOAD_LIBRARY_FLAGS = u32;
pub const LOAD_LIBRARY_SEARCH_DEFAULT_DIRS: LOAD_LIBRARY_FLAGS = 4096u32;
pub type PCSTR = *const u8;
pub type RPC_STATUS = i32;
pub const RPC_S_UUID_LOCAL_ONLY: RPC_STATUS = 1824i32;
pub type HSTRING = *mut core::ffi::c_void;
