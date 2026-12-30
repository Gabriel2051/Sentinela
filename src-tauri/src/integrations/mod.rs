//! Interfaces de abstração de sistema operacional.
//! Alvo inicial: Windows 11. Preparado para futura expansão ao Linux.

pub mod windows;

pub trait FileMonitor: Send + Sync {
    fn is_supported(&self) -> bool;
    fn platform_name(&self) -> &'static str;
}

pub trait ProcessMonitor: Send + Sync {
    fn is_supported(&self) -> bool;
}

pub trait NetworkMonitor: Send + Sync {
    fn is_supported(&self) -> bool;
}

pub trait ClipboardMonitor: Send + Sync {
    fn is_supported(&self) -> bool;
}

pub trait UsbMonitor: Send + Sync {
    fn is_supported(&self) -> bool;
}

pub trait DeviceAccessMonitor: Send + Sync {
    fn is_supported(&self) -> bool;
}

pub trait FirewallController: Send + Sync {
    fn is_supported(&self) -> bool;
    fn requires_elevation(&self) -> bool;
}
