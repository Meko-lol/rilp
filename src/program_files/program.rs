use crate::network_connection_type::{iwd, network_manager, wpa_supplicant};
use crate::program_files::network::{KnownNetwork, Network, NetworkConnectionType};
use crate::program_files::wlan::Wlan;

#[derive(Debug, Clone)]
pub struct Program {
    pub available_networks: Vec<Network>,
    pub known_networks: Vec<KnownNetwork>,
    pub wlan: Wlan,
    pub network_connection_type: NetworkConnectionType,
}

impl Program {
    pub async fn find_networks(&mut self) -> nmrs::Result<()> {
        self.available_networks = match self.network_connection_type {
            NetworkConnectionType::NetworkManager => network_manager::find_networks().await?,
            NetworkConnectionType::Iwd => iwd::find_networks().await?,
            NetworkConnectionType::WpaSupplicant => wpa_supplicant::find_networks().await?,
        };
        Ok(())
    }
}
