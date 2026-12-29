use windows::Win32::{
    Foundation,
    Graphics::{Direct3D12, Dxgi},
};

pub(crate) trait HResult<O> {
    fn into_device_result(self, description: &str) -> Result<O, crate::DeviceError>;
}
impl<T> HResult<T> for windows::core::Result<T> {
    fn into_device_result(self, description: &str) -> Result<T, crate::DeviceError> {
        #![allow(unreachable_code)]

        self.map_err(|err| {
            log::error!("{description} failed: {err}");

            match err.code() {
                Foundation::E_OUTOFMEMORY => crate::DeviceError::OutOfMemory,
                Dxgi::DXGI_ERROR_DEVICE_RESET | Dxgi::DXGI_ERROR_DEVICE_REMOVED => {
                    #[cfg(feature = "device_lost_panic")]
                    panic!("{description} failed: Device lost ({err})");
                    crate::DeviceError::Lost
                }
                _ => {
                    #[cfg(feature = "unexpected_error_panic")]
                    panic!("{description} failed: {err}");
                    crate::DeviceError::Unexpected
                }
            }
        })
    }
}

pub(crate) fn get_completed_value(
    raw: &Direct3D12::ID3D12Fence,
) -> Result<crate::FenceValue, crate::DeviceError> {
    let value = unsafe { raw.GetCompletedValue() };
    // D3D12 sets every fence to `u64::MAX` when the device is removed.
    if value == u64::MAX {
        log::error!("Device removed: fence completed value is u64::MAX");
        #[cfg(feature = "device_lost_panic")]
        panic!("Device lost");
        #[allow(unreachable_code)]
        return Err(crate::DeviceError::Lost);
    }
    Ok(value)
}
