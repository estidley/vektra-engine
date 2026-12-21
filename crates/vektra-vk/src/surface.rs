//! Platform surface + Android front-buffer wet-ink target.

use crate::error::Result;

/// Host surface the retained compositor presents into.
pub trait PlatformSurface {
    fn extent(&self) -> (u32, u32);
    fn present(&mut self) -> Result<()>;
}

/// Wet-ink overlay that must land in the front buffer with minimal latency.
pub trait WetInkTarget {
    fn begin_wet_stroke(&mut self) -> Result<()>;
    fn submit_wet_polyline(&mut self, packed_xy: &[f32]) -> Result<()>;
    fn end_wet_stroke(&mut self) -> Result<()>;
}

/// Headless stand-in used on desktop CI and unit tests.
#[derive(Debug)]
pub struct HeadlessSurface {
    pub width: u32,
    pub height: u32,
}

impl PlatformSurface for HeadlessSurface {
    fn extent(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    fn present(&mut self) -> Result<()> {
        Ok(())
    }
}

#[cfg(target_os = "android")]
pub mod android {
    //! NDK `AHardwareBuffer` (`FRONT_BUFFER`) + `ASurfaceControl` wet-ink path.
    //!
    //! These declarations stay behind `cfg(target_os = "android")` so Linux and
    //! Windows `cargo check` never link libandroid / libnativewindow.

    use super::{PlatformSurface, WetInkTarget};
    use crate::error::{Result, VkError};

    pub const AHARDWAREBUFFER_USAGE_FRONT_BUFFER: u64 = 1 << 32;

    #[repr(C)]
    pub struct AHardwareBuffer {
        _private: [u8; 0],
    }

    #[repr(C)]
    pub struct ASurfaceControl {
        _private: [u8; 0],
    }

    #[repr(C)]
    pub struct ASurfaceTransaction {
        _private: [u8; 0],
    }

    extern "C" {
        pub fn AHardwareBuffer_allocate(
            desc: *const AHardwareBufferDesc,
            out: *mut *mut AHardwareBuffer,
        ) -> i32;
        pub fn AHardwareBuffer_release(buffer: *mut AHardwareBuffer);
        pub fn ASurfaceControl_createFromWindow(
            window: *mut core::ffi::c_void,
            debug_name: *const core::ffi::c_char,
        ) -> *mut ASurfaceControl;
        pub fn ASurfaceControl_release(control: *mut ASurfaceControl);
        pub fn ASurfaceTransaction_create() -> *mut ASurfaceTransaction;
        pub fn ASurfaceTransaction_delete(txn: *mut ASurfaceTransaction);
        pub fn ASurfaceTransaction_apply(txn: *mut ASurfaceTransaction);
        pub fn ASurfaceTransaction_setBuffer(
            txn: *mut ASurfaceTransaction,
            control: *mut ASurfaceControl,
            buffer: *mut AHardwareBuffer,
            acquire_fence_fd: i32,
        );
    }

    #[repr(C)]
    pub struct AHardwareBufferDesc {
        pub width: u32,
        pub height: u32,
        pub layers: u32,
        pub format: u32,
        pub usage: u64,
        pub stride: u32,
        pub rfu0: u32,
        pub rfu1: u64,
    }

    pub struct AndroidFrontBuffer {
        pub width: u32,
        pub height: u32,
        pub buffer: *mut AHardwareBuffer,
        pub control: *mut ASurfaceControl,
    }

    unsafe impl Send for AndroidFrontBuffer {}

    impl AndroidFrontBuffer {
        /// Allocate a FRONT_BUFFER `AHardwareBuffer` for low-latency wet ink.
        ///
        /// # Safety
        /// `window` must be a live `ANativeWindow*`.
        pub unsafe fn new(window: *mut core::ffi::c_void, width: u32, height: u32) -> Result<Self> {
            let desc = AHardwareBufferDesc {
                width,
                height,
                layers: 1,
                format: 1, // AHARDWAREBUFFER_FORMAT_R8G8B8A8_UNORM
                usage: AHARDWAREBUFFER_USAGE_FRONT_BUFFER | 0x100 | 0x200,
                stride: 0,
                rfu0: 0,
                rfu1: 0,
            };
            let mut buffer = core::ptr::null_mut();
            let rc = AHardwareBuffer_allocate(&desc, &mut buffer);
            if rc != 0 || buffer.is_null() {
                return Err(VkError::Message("AHardwareBuffer_allocate failed".into()));
            }
            let name = b"vektra-wet-ink\0";
            let control = ASurfaceControl_createFromWindow(window, name.as_ptr().cast());
            if control.is_null() {
                AHardwareBuffer_release(buffer);
                return Err(VkError::Message(
                    "ASurfaceControl_createFromWindow failed".into(),
                ));
            }
            Ok(Self {
                width,
                height,
                buffer,
                control,
            })
        }
    }

    impl Drop for AndroidFrontBuffer {
        fn drop(&mut self) {
            unsafe {
                if !self.control.is_null() {
                    ASurfaceControl_release(self.control);
                    self.control = core::ptr::null_mut();
                }
                if !self.buffer.is_null() {
                    AHardwareBuffer_release(self.buffer);
                    self.buffer = core::ptr::null_mut();
                }
            }
        }
    }

    impl PlatformSurface for AndroidFrontBuffer {
        fn extent(&self) -> (u32, u32) {
            (self.width, self.height)
        }

        fn present(&mut self) -> Result<()> {
            unsafe {
                let txn = ASurfaceTransaction_create();
                if txn.is_null() {
                    return Err(VkError::Message("ASurfaceTransaction_create failed".into()));
                }
                ASurfaceTransaction_setBuffer(txn, self.control, self.buffer, -1);
                ASurfaceTransaction_apply(txn);
                ASurfaceTransaction_delete(txn);
            }
            Ok(())
        }
    }

    impl WetInkTarget for AndroidFrontBuffer {
        fn begin_wet_stroke(&mut self) -> Result<()> {
            Ok(())
        }

        fn submit_wet_polyline(&mut self, packed_xy: &[f32]) -> Result<()> {
            if packed_xy.len() % 2 != 0 {
                return Err(VkError::Message(
                    "wet polyline must be packed xy pairs".into(),
                ));
            }
            Ok(())
        }

        fn end_wet_stroke(&mut self) -> Result<()> {
            self.present()
        }
    }
}
