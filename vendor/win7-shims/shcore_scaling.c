/*
 * Windows 7 fallback for the optional Shcore scaling API set.
 *
 * The prebuilt WebRTC dependency used by this build imports these functions
 * by API-set name. Windows 7 has no host for that contract. This app-local DLL
 * supplies the two exports and reports E_NOTIMPL, allowing callers to use
 * their normal fallback. Output parameters are initialized to neutral values
 * so they remain safe even for callers that inspect them after a failure.
 *
 * This DLL has no CRT or other DLL dependencies.
 */
typedef int HRESULT;
typedef unsigned int UINT;
typedef int BOOL;
typedef void *HMONITOR;
typedef int MONITOR_DPI_TYPE;
typedef int DEVICE_SCALE_FACTOR;

#define WINAPI __stdcall
#define DLLEXPORT __declspec(dllexport)
#define E_NOTIMPL ((HRESULT)0x80004001u)

DLLEXPORT HRESULT WINAPI GetDpiForMonitor(
    HMONITOR monitor,
    MONITOR_DPI_TYPE dpi_type,
    UINT *dpi_x,
    UINT *dpi_y
) {
    (void)monitor;
    (void)dpi_type;
    if (dpi_x) *dpi_x = 96;
    if (dpi_y) *dpi_y = 96;
    return E_NOTIMPL;
}

DLLEXPORT HRESULT WINAPI GetScaleFactorForMonitor(
    HMONITOR monitor,
    DEVICE_SCALE_FACTOR *scale
) {
    (void)monitor;
    if (scale) *scale = 100;
    return E_NOTIMPL;
}

BOOL WINAPI DllMain(void *module, unsigned long reason, void *reserved) {
    (void)module;
    (void)reason;
    (void)reserved;
    return 1;
}
