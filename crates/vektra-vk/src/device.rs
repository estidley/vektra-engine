//! Vulkan 1.1+ instance / device / queue bootstrap via `ash`.

use ash::{vk, Entry};

use crate::error::{Result, VkError};

pub struct VkDeviceContext {
    pub entry: Entry,
    pub instance: ash::Instance,
    pub physical: vk::PhysicalDevice,
    pub device: ash::Device,
    pub queue: vk::Queue,
    pub queue_family: u32,
}

impl VkDeviceContext {
    /// Load the Vulkan loader and pick the first graphics-capable 1.1+ device.
    ///
    /// # Safety
    /// Creates raw Vulkan handles. Caller must keep the context alive while using them.
    pub unsafe fn new() -> Result<Self> {
        let entry = Entry::load().map_err(|e| VkError::Loader(e.to_string()))?;
        let app_name = c"vektra-engine";
        let app_info = vk::ApplicationInfo::default()
            .application_name(app_name)
            .application_version(vk::make_api_version(0, 0, 1, 0))
            .engine_name(app_name)
            .engine_version(vk::make_api_version(0, 0, 1, 0))
            .api_version(vk::API_VERSION_1_1);
        let instance_info = vk::InstanceCreateInfo::default().application_info(&app_info);
        let instance = entry.create_instance(&instance_info, None)?;
        match Self::bind_device(&instance) {
            Ok((physical, queue_family, device, queue)) => Ok(Self {
                entry,
                instance,
                physical,
                device,
                queue,
                queue_family,
            }),
            Err(err) => {
                instance.destroy_instance(None);
                Err(err)
            }
        }
    }

    unsafe fn bind_device(
        instance: &ash::Instance,
    ) -> Result<(vk::PhysicalDevice, u32, ash::Device, vk::Queue)> {
        let physicals = instance.enumerate_physical_devices()?;
        let mut chosen = None;
        for physical in physicals {
            let props = instance.get_physical_device_properties(physical);
            if props.api_version < vk::API_VERSION_1_1 {
                continue;
            }
            let families = instance.get_physical_device_queue_family_properties(physical);
            if let Some((index, _)) = families
                .iter()
                .enumerate()
                .find(|(_, f)| f.queue_flags.contains(vk::QueueFlags::GRAPHICS))
            {
                chosen = Some((physical, index as u32));
                break;
            }
        }
        let (physical, queue_family) = chosen.ok_or(VkError::NoDevice)?;
        let priorities = [1.0f32];
        let queue_info = vk::DeviceQueueCreateInfo::default()
            .queue_family_index(queue_family)
            .queue_priorities(&priorities);
        let queue_infos = [queue_info];
        let device_info = vk::DeviceCreateInfo::default().queue_create_infos(&queue_infos);
        let device = instance.create_device(physical, &device_info, None)?;
        let queue = device.get_device_queue(queue_family, 0);
        Ok((physical, queue_family, device, queue))
    }
}

impl Drop for VkDeviceContext {
    fn drop(&mut self) {
        unsafe {
            self.device.destroy_device(None);
            self.instance.destroy_instance(None);
        }
    }
}

/// Probe whether a Vulkan 1.1 loader + device exist. Safe to call on CI hosts.
pub fn vulkan_available() -> bool {
    unsafe { VkDeviceContext::new().is_ok() }
}
