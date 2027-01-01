use renabar_media::{MediaGateway, platform_media};
use renabar_notify::{Notifier, platform_notifier};

pub struct Ports {
    pub media: Box<dyn MediaGateway>,
    pub notifier: Box<dyn Notifier>,
}

pub fn production_ports() -> Ports {
    Ports { media: platform_media(), notifier: platform_notifier() }
}
