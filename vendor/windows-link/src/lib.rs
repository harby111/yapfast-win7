#![doc = include_str!("../readme.md")]
#![no_std]

/// Defines external functions to import, with Windows 7 fallbacks for APIs
/// introduced in later Windows releases when the win7-compat feature is set.
#[cfg(all(windows, not(target_arch = "x86"), feature = "win7-compat"))]
#[macro_export]
macro_rules! link {
    ("combase.dll" "system" fn CoTaskMemAlloc($cb:ident : usize) -> *mut core::ffi::c_void) => (
        $crate::link!("ole32.dll" "system" fn CoTaskMemAlloc($cb : usize) -> *mut core::ffi::c_void);
    );
    ("combase.dll" "system" fn CoTaskMemFree($pv:ident : *const core::ffi::c_void)) => (
        $crate::link!("ole32.dll" "system" fn CoTaskMemFree($pv : *const core::ffi::c_void));
    );
    (
        "api-ms-win-shcore-scaling-l1-1-1.dll" "system"
        fn GetDpiForMonitor(
            $hmonitor:ident : $monitor_type:ty,
            $dpitype:ident : $dpi_type:ty,
            $dpix:ident : $dpi_x_type:ty,
            $dpiy:ident : $dpi_y_type:ty
        ) -> $ret:ty
    ) => (
        #[link(name = "kernel32.dll", kind = "raw-dylib", modifiers = "+verbatim")]
        extern "system" {
            #[link_name = "LoadLibraryA"]
            fn __yapfast_win7_dpi_LoadLibraryA(name: *const u8) -> *mut core::ffi::c_void;
            #[link_name = "GetProcAddress"]
            fn __yapfast_win7_dpi_GetProcAddress(
                module: *mut core::ffi::c_void,
                name: *const u8,
            ) -> Option<unsafe extern "system" fn() -> isize>;
            #[link_name = "FreeLibrary"]
            fn __yapfast_win7_dpi_FreeLibrary(module: *mut core::ffi::c_void) -> i32;
        }

        #[allow(non_snake_case)]
        pub unsafe extern "system" fn GetDpiForMonitor(
            $hmonitor: $monitor_type,
            $dpitype: $dpi_type,
            $dpix: $dpi_x_type,
            $dpiy: $dpi_y_type,
        ) -> $ret {
            let module = unsafe { __yapfast_win7_dpi_LoadLibraryA(b"shcore.dll\0".as_ptr()) };
            if module.is_null() {
                return 0x80004001u32 as $ret;
            }
            let Some(address) = (unsafe {
                __yapfast_win7_dpi_GetProcAddress(module, b"GetDpiForMonitor\0".as_ptr())
            }) else {
                unsafe { __yapfast_win7_dpi_FreeLibrary(module); }
                return 0x80004001u32 as $ret;
            };
            let function: unsafe extern "system" fn(
                $monitor_type,
                $dpi_type,
                $dpi_x_type,
                $dpi_y_type,
            ) -> $ret = unsafe { core::mem::transmute(address) };
            let result = unsafe { function($hmonitor, $dpitype, $dpix, $dpiy) };
            unsafe { __yapfast_win7_dpi_FreeLibrary(module); }
            result
        }
    );
    (
        "api-ms-win-shcore-scaling-l1-1-1.dll" "system"
        fn GetScaleFactorForMonitor(
            $hmon:ident : $monitor_type:ty,
            $pscale:ident : $scale_type:ty
        ) -> $ret:ty
    ) => (
        #[link(name = "kernel32.dll", kind = "raw-dylib", modifiers = "+verbatim")]
        extern "system" {
            #[link_name = "LoadLibraryA"]
            fn __yapfast_win7_scale_LoadLibraryA(name: *const u8) -> *mut core::ffi::c_void;
            #[link_name = "GetProcAddress"]
            fn __yapfast_win7_scale_GetProcAddress(
                module: *mut core::ffi::c_void,
                name: *const u8,
            ) -> Option<unsafe extern "system" fn() -> isize>;
            #[link_name = "FreeLibrary"]
            fn __yapfast_win7_scale_FreeLibrary(module: *mut core::ffi::c_void) -> i32;
        }

        #[allow(non_snake_case)]
        pub unsafe extern "system" fn GetScaleFactorForMonitor(
            $hmon: $monitor_type,
            $pscale: $scale_type,
        ) -> $ret {
            let module = unsafe { __yapfast_win7_scale_LoadLibraryA(b"shcore.dll\0".as_ptr()) };
            if module.is_null() {
                return 0x80004001u32 as $ret;
            }
            let Some(address) = (unsafe {
                __yapfast_win7_scale_GetProcAddress(module, b"GetScaleFactorForMonitor\0".as_ptr())
            }) else {
                unsafe { __yapfast_win7_scale_FreeLibrary(module); }
                return 0x80004001u32 as $ret;
            };
            let function: unsafe extern "system" fn($monitor_type, $scale_type) -> $ret =
                unsafe { core::mem::transmute(address) };
            let result = unsafe { function($hmon, $pscale) };
            unsafe { __yapfast_win7_scale_FreeLibrary(module); }
            result
        }
    );
    ($library:literal $abi:literal $($link_name:literal)? fn $($function:tt)*) => (
        #[link(name = $library, kind = "raw-dylib", modifiers = "+verbatim")]
        extern $abi {
            $(#[link_name=$link_name])?
            pub fn $($function)*;
        }
    )
}

/// Defines an external function to import.
#[cfg(all(windows, not(target_arch = "x86"), not(feature = "win7-compat")))]
#[macro_export]
macro_rules! link {
    ($library:literal $abi:literal $($link_name:literal)? fn $($function:tt)*) => (
        #[link(name = $library, kind = "raw-dylib", modifiers = "+verbatim")]
        extern $abi {
            $(#[link_name=$link_name])?
            pub fn $($function)*;
        }
    )
}

/// Defines an external function to import.
#[cfg(all(windows, target_arch = "x86"))]
#[macro_export]
macro_rules! link {
    ($library:literal $abi:literal $($link_name:literal)? fn $($function:tt)*) => (
        #[link(name = $library, kind = "raw-dylib", modifiers = "+verbatim", import_name_type = "undecorated")]
        extern $abi {
            $(#[link_name=$link_name])?
            pub fn $($function)*;
        }
    )
}

/// Defines an external function to import.
#[cfg(not(windows))]
#[macro_export]
macro_rules! link {
    ($library:literal $abi:literal $($link_name:literal)? fn $($function:tt)*) => (
        extern $abi {
            pub fn $($function)*;
        }
    )
}
