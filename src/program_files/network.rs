use std::net::IpAddr;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Security {
    Open,           // no password
    Owe,            // open encrypted
    Wep,            // old
    Wpa,            // outdated
    Wpa2,           // common
    Wpa3,           // better common
    WpaEnterprise,  // wpa with something
    Wpa2Enterprise, // user + password (certificates, eduroam etc)
    Wpa3Enterprise, // better Wpa2Enterprise
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Band {
    Ghz2_4,
    Ghz5,
    Ghz6,
}

impl Band {
    pub fn from_mhz(mhz: u32) -> Option<Band> {
        match mhz {
            2400..=2500 => Some(Band::Ghz2_4),
            5150..=5895 => Some(Band::Ghz5),
            5925..=7125 => Some(Band::Ghz6),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Network {
    pub ssid: String,
    pub strength: u8,
    pub security: Security,
    pub band: Option<Band>,
    pub ip_address: Vec<IpAddr>,
    pub bssid: String,
    pub hidden: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct KnownNetwork {
    pub ssid: String,
    pub security: Security,
    pub autoconnect: bool,
    pub hidden: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NetworkConnectionType {
    NetworkManager,
    Iwd,
    WpaSupplicant,
}
