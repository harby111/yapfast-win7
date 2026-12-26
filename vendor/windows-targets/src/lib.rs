/*!
Learn more about Rust for Windows here: <https://github.com/microsoft/windows-rs>
*/

#![no_std]

/// Defines an external function to import.
#[cfg(all(windows_raw_dylib, target_arch = "x86"))]
#[macro_export]
macro_rules! link {
    ($library:literal $abi:literal $($link_name:literal)? $(#[$doc:meta])? fn $($function:tt)*) => (
        #[link(name = $library, kind = "raw-dylib", modifiers = "+verbatim", import_name_type = "undecorated")]
        extern $abi {
            $(#[link_name=$link_name])?
            pub fn $($function)*;
        }
    )
}

/// Defines an external function to import.
    (
        "api-ms-win-shcore-scaling-l1-1-1.dll" $abi:literal
        $($link_name:literal)?
        $(#[$doc:meta])?
        fn $function:ident($($arg:ident : $arg_type:ty),* $(,)?) -> $ret:ty
    ) => (
        #[allow(non_snake_case)]
        unsafe extern $abi fn $function($($arg: $arg_type),*) -> $ret {
            #[link(name = "kernel32.dll", kind = "raw-dylib", modifiers = "+verbatim")]
            extern "system" {
                #[link_name = "LoadLibraryA"]
                fn __yapfast_shcore_load_library(name: *const u8) -> *mut core::ffi::c_void;
                #[link_name = "GetProcAddress"]
                fn __yapfast_shcore_get_proc_address(
                    module: *mut core::ffi::c_void,
                    name: *const u8,
                ) -> Option<unsafe extern "system" fn() -> isize>;
                #[link_name = "FreeLibrary"]
                fn __yapfast_shcore_free_library(module: *mut core::ffi::c_void) -> i32;
            }

            let module = unsafe {
                __yapfast_shcore_load_library(b"shcore.dll\0".as_ptr())
            };
            if module.is_null() {
                let error: i32 = 0x80004001u32 as i32;
                return unsafe { core::mem::transmute_copy(&error) };
            }
            let symbol_name = concat!(stringify!($function), "\0");
            let Some(address) = (unsafe {
                __yapfast_shcore_get_proc_address(module, symbol_name.as_ptr())
            }) else {
                unsafe { __yapfast_shcore_free_library(module); }
                let error: i32 = 0x80004001u32 as i32;
                return unsafe { core::mem::transmute_copy(&error) };
            };
            let function: unsafe extern $abi fn($($arg_type),*) -> $ret =
                unsafe { core::mem::transmute(address) };
            let result = unsafe { function($($arg),*) };
            unsafe { __yapfast_shcore_free_library(module); }
            result
        }
    );
#[cfg(all(windows_raw_dylib, not(target_arch = "x86")))]
#[macro_export]
macro_rules! link {
    ($library:literal $abi:literal $($link_name:literal)? $(#[$doc:meta])? fn $($function:tt)*) => (
        #[link(name = $library, kind = "raw-dylib", modifiers = "+verbatim")]
        extern "C" {
            $(#[link_name=$link_name])?
            pub fn $($function)*;
        }
    )
}

/// Defines an external function to import.
    (
        "api-ms-win-shcore-scaling-l1-1-1.dll" $abi:literal
        $($link_name:literal)?
        $(#[$doc:meta])?
        fn $function:ident($($arg:ident : $arg_type:ty),* $(,)?) -> $ret:ty
    ) => (
        #[allow(non_snake_case)]
        unsafe extern $abi fn $function($($arg: $arg_type),*) -> $ret {
            #[link(name = "kernel32.dll", kind = "raw-dylib", modifiers = "+verbatim")]
            extern "system" {
                #[link_name = "LoadLibraryA"]
                fn __yapfast_shcore_load_library(name: *const u8) -> *mut core::ffi::c_void;
                #[link_name = "GetProcAddress"]
                fn __yapfast_shcore_get_proc_address(
                    module: *mut core::ffi::c_void,
                    name: *const u8,
                ) -> Option<unsafe extern "system" fn() -> isize>;
                #[link_name = "FreeLibrary"]
                fn __yapfast_shcore_free_library(module: *mut core::ffi::c_void) -> i32;
            }

            let module = unsafe {
                __yapfast_shcore_load_library(b"shcore.dll\0".as_ptr())
            };
            if module.is_null() {
                let error: i32 = 0x80004001u32 as i32;
                return unsafe { core::mem::transmute_copy(&error) };
            }
            let symbol_name = concat!(stringify!($function), "\0");
            let Some(address) = (unsafe {
                __yapfast_shcore_get_proc_address(module, symbol_name.as_ptr())
            }) else {
                unsafe { __yapfast_shcore_free_library(module); }
                let error: i32 = 0x80004001u32 as i32;
                return unsafe { core::mem::transmute_copy(&error) };
            };
            let function: unsafe extern $abi fn($($arg_type),*) -> $ret =
                unsafe { core::mem::transmute(address) };
            let result = unsafe { function($($arg),*) };
            unsafe { __yapfast_shcore_free_library(module); }
            result
        }
    );
#[cfg(all(windows, not(windows_raw_dylib)))]
#[macro_export]
macro_rules! link {
    ($library:literal $abi:literal $($link_name:literal)? $(#[$doc:meta])? fn $($function:tt)*) => (
        #[link(name = "windows.0.52.0")]
        extern $abi {
            $(#[link_name=$link_name])?
            pub fn $($function)*;
        }
    )
}

/// Defines an external function to import.
#[cfg(all(not(windows), not(windows_raw_dylib)))]
#[macro_export]
macro_rules! link {
    ($library:literal $abi:literal $($link_name:literal)? $(#[$doc:meta])? fn $($function:tt)*) => (
        extern $abi {
            pub fn $($function)*;
        }
    )
}
