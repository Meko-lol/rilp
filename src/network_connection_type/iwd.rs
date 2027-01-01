use crate::program_files::network::{KnownNetwork, Network, Security};
use std::collections::HashMap;
use std::time::Duration;
use zbus::zvariant::{OwnedObjectPath, OwnedValue};
use zbus::{Connection, Proxy};

const IWD: &str = "net.connman.iwd";
type ManagedObjects = HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedValue>>>;

pub async fn find_networks() -> zbus::Result<Vec<Network>> {
    let conn = Connection::system().await?;
    let station_path = find_station(&conn).await?;
    let station = Proxy::new(&conn, IWD, station_path, "net.connman.iwd.Station").await?;
    scan(&station).await?;

    let networks: Vec<(OwnedObjectPath, i16)> = station.call("GetOrderedNetworks", &()).await?;
    let mut return_vec = Vec::new();
    for (path, signal) in networks {
        let network = Proxy::new(&conn, IWD, path, "net.connman.iwd.Network").await?;
        let kind: String = network.get_property("Type").await?;
        return_vec.push(Network {
            ssid: network.get_property("Name").await?,
            strength: (2 * (signal / 100 + 100)).clamp(0, 100) as u8,
            security: security_from(&kind),
            band: None,           // todo
            ip_address: vec![],   // todo
            bssid: String::new(), // todo
            hidden: false,        // todo
        });
    }
    Ok(return_vec)
}

pub async fn find_known_networks() -> zbus::Result<Vec<KnownNetwork>> {
    let conn = Connection::system().await?;
    let mut return_vec = Vec::new();
    for (path, interfaces) in get_objects(&conn).await? {
        if !interfaces.contains_key("net.connman.iwd.KnownNetwork") {
            continue;
        }
        let known = Proxy::new(&conn, IWD, path, "net.connman.iwd.KnownNetwork").await?;
        let kind: String = known.get_property("Type").await?;
        return_vec.push(KnownNetwork {
            ssid: known.get_property("Name").await?,
            security: security_from(&kind),
            autoconnect: known.get_property("AutoConnect").await?,
            hidden: known.get_property("Hidden").await?,
        });
    }
    Ok(return_vec)
}

async fn get_objects(conn: &Connection) -> zbus::Result<ManagedObjects> {
    let manager = Proxy::new(conn, IWD, "/", "org.freedesktop.DBus.ObjectManager").await?;
    manager.call("GetManagedObjects", &()).await
}

async fn find_station(conn: &Connection) -> zbus::Result<OwnedObjectPath> {
    for (path, interfaces) in get_objects(conn).await? {
        if interfaces.contains_key("net.connman.iwd.Station") {
            return Ok(path);
        }
    }
    Err(zbus::Error::Failure("iwd has no wifi station".into()))
}

fn security_from(kind: &str) -> Security {
    match kind {
        "open" => Security::Open,
        "wep" => Security::Wep,
        "8021x" => Security::Wpa2Enterprise,
        _ => Security::Wpa2, // "psk"
    }
}

async fn scan(station: &Proxy<'_>) -> zbus::Result<()> {
    if !station.get_property::<bool>("Scanning").await? {
        station.call::<_, _, ()>("Scan", &()).await?;
    }
    for _ in 0..50 {
        tokio::time::sleep(Duration::from_millis(200)).await;
        if !station.get_property::<bool>("Scanning").await? {
            break;
        }
    }
    Ok(())
}

struct Agent {
    password: String,
}

#[zbus::interface(name = "net.connman.iwd.Agent")]
impl Agent {
    fn request_passphrase(&self, _network: OwnedObjectPath) -> String {
        self.password.clone()
    }

    fn cancel(&self, _reason: String) {}

    fn release(&self) {}
}

pub async fn connect(ssid: &str, password: Option<String>) -> zbus::Result<()> {
    let conn = Connection::system().await?;

    if let Some(password) = password {
        let path = OwnedObjectPath::try_from("/rilp/agent")?;
        conn.object_server().at(&path, Agent { password }).await?;
        let manager = Proxy::new(
            &conn,
            IWD,
            "/net/connman/iwd",
            "net.connman.iwd.AgentManager",
        )
        .await?;
        manager.call::<_, _, ()>("RegisterAgent", &(path,)).await?;
    }

    let station_path = find_station(&conn).await?;
    let station = Proxy::new(&conn, IWD, station_path, "net.connman.iwd.Station").await?;
    let networks: Vec<(OwnedObjectPath, i16)> = station.call("GetOrderedNetworks", &()).await?;
    for (path, _) in networks {
        let network = Proxy::new(&conn, IWD, path, "net.connman.iwd.Network").await?;
        if network.get_property::<String>("Name").await? == ssid {
            return network.call("Connect", &()).await;
        }
    }
    Err(zbus::Error::Failure(format!("{ssid} was not found")))
}

pub async fn forget(ssid: &str) -> zbus::Result<()> {
    let conn = Connection::system().await?;
    for (path, interfaces) in get_objects(&conn).await? {
        if !interfaces.contains_key("net.connman.iwd.KnownNetwork") {
            continue;
        }
        let known = Proxy::new(&conn, IWD, path, "net.connman.iwd.KnownNetwork").await?;
        if known.get_property::<String>("Name").await? == ssid {
            return known.call("Forget", &()).await;
        }
    }
    Err(zbus::Error::Failure(format!(
        "{ssid} is not a known network"
    )))
}
