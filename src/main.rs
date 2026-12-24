use crate::network::NetworkConnectionType;
use crate::program::Program;
use crate::wlan::{Wlan, WlanState};

mod network;
mod program;
mod wlan;

#[tokio::main]
async fn main() -> nmrs::Result<()> {
    let mut program = Program {
        available_networks: vec![],
        known_networks: vec![],
        wlan: Wlan {
            wifi: true,
            access_point: false,
            interface: String::from("wlan0"),
            address: String::new(),
            adapter: String::new(),
            state: WlanState::Disconnected,
            network: None,
        },
        network_connection_type: NetworkConnectionType::NetworkManager,
    };
    program.find_networks().await?;
    println!("{:?}", program.available_networks);
    Ok(())
}
