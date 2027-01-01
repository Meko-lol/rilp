use crate::program_files::network::Network;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WlanState {
    Disconnected,
    Connecting,
    Connected,
    NoInternet,
}

#[derive(Debug, Clone)]
pub struct Wlan {
    pub wifi: bool,
    pub access_point: bool,
    pub interface: String,
    pub address: String,
    pub adapter: String,
    pub state: WlanState,
    pub network: Option<Network>,
}
