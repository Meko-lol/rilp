use crate::network::{KnownNetwork, Network, NetworkConnectionType};
use crate::wlan::Wlan;

mod network;
mod wlan;

#[derive(Debug, Clone)]
pub struct Program {
    pub available_networks: Vec<Network>,
    pub known_networks: Vec<KnownNetwork>,
    pub wlan: Wlan,
    pub network_connection_type: NetworkConnectionType,
}

fn main() {}
