use crate::network::{KnownNetwork, Network, NetworkConnectionType};
use crate::wlan::Wlan;
use nmrs::{NetworkManager, WifiSecurity};

#[derive(Debug, Clone)]
pub struct Program {
    pub available_networks: Vec<Network>,
    pub known_networks: Vec<KnownNetwork>,
    pub wlan: Wlan,
    pub network_connection_type: NetworkConnectionType,
}

impl Program {
    fn find_networks(&self) -> Vec<Network> {
        match self.network_connection_type {
            NetworkConnectionType::NetworkManager => {
                let nm = NetworkManager::new().await?;
                let networks = nm.list_networks(None).await?;
                let return_vec: Vec<Network>;
                for net in &networks {}
                return return_vec;
            }
        }
    }
}
