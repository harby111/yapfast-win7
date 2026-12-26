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
    // at runtime: Windows 7 does not provide the API-set import library.
    (
        "api-ms-win-shcore-scaling-l1-1-1.dll" $abi:literal
        fn $function:ident($($arg:ident : $arg_type:ty),* $(,)?) -> $ret:ty
    ) => (
        #[allow(non_snake_case)]
        pub unsafe extern $abi fn $function(
            $($arg: $arg_type),*
        ) -> $ret {
            let module = unsafe {
                crate::Win32::System::LibraryLoader::LoadLibraryA(
                    b"shcore.dll\0".as_ptr()
                )
            };
            if module.is_null() {
                return 0x80004001u32 as $ret;
            }
            let symbol_name = concat!(stringify!($function), "\0");
            let Some(address) = (unsafe {
                crate::Win32::System::LibraryLoader::GetProcAddress(
                    module,
                    symbol_name.as_ptr()
                )
            }) else {
                unsafe {
                    crate::Win32::System::LibraryLoader::FreeLibrary(module);
                }
                return 0x80004001u32 as $ret;
            };
            let function: unsafe extern $abi fn(
                $($arg_type),*
            ) -> $ret = unsafe {
                core::mem::transmute(address)
            };
            let result = unsafe { function($($arg),*) };
            unsafe {
                crate::Win32::System::LibraryLoader::FreeLibrary(module);
            }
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
