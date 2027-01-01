use crate::network_connection_type::{iwd, network_manager, wpa_supplicant};
use crate::program_files::network::{KnownNetwork, Network, NetworkConnectionType, Security};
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

    pub async fn find_known_networks(&mut self) -> nmrs::Result<()> {
        self.known_networks = match self.network_connection_type {
            NetworkConnectionType::Iwd => iwd::find_known_networks().await?,
            _ => todo!(),
        };
        Ok(())
    }

    pub async fn connect(&self, ssid: &str, password: Option<String>) -> nmrs::Result<()> {
        match self.network_connection_type {
            NetworkConnectionType::Iwd => iwd::connect(ssid, password).await?,
            _ => todo!(),
        }
        Ok(())
    }

    pub async fn forget(&self, ssid: &str) -> nmrs::Result<()> {
        match self.network_connection_type {
            NetworkConnectionType::Iwd => iwd::forget(ssid).await?,
            _ => todo!(),
        }
        Ok(())
    }

    // true if we have to ask the user for a password
    pub fn needs_password(&self, ssid: &str) -> bool {
        let known = self.known_networks.iter().any(|n| n.ssid == ssid);
        let open = self
            .available_networks
            .iter()
            .any(|n| n.ssid == ssid && n.security == Security::Open);
        !known && !open
    }
}
