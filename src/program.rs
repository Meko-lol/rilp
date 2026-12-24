use crate::network::{Band, KnownNetwork, Network, NetworkConnectionType, Security};
use crate::wlan::Wlan;
use nmrs::NetworkManager;

#[derive(Debug, Clone)]
pub struct Program {
    pub available_networks: Vec<Network>,
    pub known_networks: Vec<KnownNetwork>,
    pub wlan: Wlan,
    pub network_connection_type: NetworkConnectionType,
}

impl Program {
    pub async fn find_networks(&mut self) -> nmrs::Result<()> {
        match self.network_connection_type {
            NetworkConnectionType::NetworkManager => {
                let nm = NetworkManager::new().await?;
                let networks = nm.list_networks(None).await?;
                let mut return_vec = Vec::new();
                for network in networks {
                    return_vec.push(Network {
                        ssid: network.ssid,
                        strength: network.strength.unwrap_or(0),
                        security: Security::Wpa2, //todo
                        band: network.frequency.and_then(Band::from_mhz),
                        ip_address: vec![], // todo
                        bssid: network.best_bssid,
                        hidden: false, // todo
                    });
                }
                self.available_networks = return_vec;
                Ok(())
            }
            NetworkConnectionType::Iwd => todo!(),
            NetworkConnectionType::WpaSupplicant => todo!(),
        }
    }
}
