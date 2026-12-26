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
    // All shcore scaling APIs in windows-sys 0.61 return HRESULT. Resolve them
    // at runtime with raw kernel32 imports so this macro also works when expanded
    // inside windows-core, where LoadLibraryA has a different Result-based wrapper.
    (
        "api-ms-win-shcore-scaling-l1-1-1.dll" $abi:literal
        fn $function:ident($($arg:ident : $arg_type:ty),* $(,)?) -> $ret:ty
    ) => (
        #[allow(non_snake_case)]
        pub unsafe extern $abi fn $function(
            $($arg: $arg_type),*
        ) -> $ret {
            #[link(name = "kernel32.dll", kind = "raw-dylib", modifiers = "+verbatim")]
            extern "system" {
                #[link_name = "LoadLibraryA"]
                fn __yapfast_load_library(name: *const u8) -> *mut core::ffi::c_void;
                #[link_name = "GetProcAddress"]
                fn __yapfast_get_proc_address(
                    module: *mut core::ffi::c_void,
                    name: *const u8,
                ) -> Option<unsafe extern "system" fn() -> isize>;
                #[link_name = "FreeLibrary"]
                fn __yapfast_free_library(module: *mut core::ffi::c_void) -> i32;
            }

            let module = unsafe { __yapfast_load_library(b"shcore.dll\0".as_ptr()) };
            if module.is_null() {
                let error: i32 = 0x80004001u32 as i32;
                return unsafe { core::mem::transmute_copy(&error) };
            }
            let symbol_name = concat!(stringify!($function), "\0");
            let Some(address) = (unsafe {
                __yapfast_get_proc_address(module, symbol_name.as_ptr())
            }) else {
                unsafe { __yapfast_free_library(module); }
                let error: i32 = 0x80004001u32 as i32;
                return unsafe { core::mem::transmute_copy(&error) };
            };
            let function: unsafe extern $abi fn(
                $($arg_type),*
            ) -> $ret = unsafe {
                core::mem::transmute(address)
            };
            let result = unsafe { function($($arg),*) };
            unsafe { __yapfast_free_library(module); }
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
