+++
category = "bug-fixes"
area = "dx12"
+++

A removed device is now reported as device loss by DX12 fence waits and fence value queries, and by waits in the DXGI swapchain on Vulkan, instead of all submissions appearing to have completed. As on Vulkan, `Device::poll` now panics after DX12 device removal instead of returning `Ok`.
