use thiserror::Error;

#[derive(Debug, Error)]
pub enum VkError {
    #[error("Vulkan loader is unavailable: {0}")]
    Loader(String),
    #[error("no suitable Vulkan 1.1+ device")]
    NoDevice,
    #[error("Vulkan error: {0}")]
    Vulkan(#[from] ash::vk::Result),
    #[error("{0}")]
    Message(String),
}

pub type Result<T> = std::result::Result<T, VkError>;
