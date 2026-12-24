use std::net::IpAddr;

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

pub enum Band {
    Ghz2_4,
    Ghz5,
    Ghz6,
}

pub enum Status {
    Connected,
    Connecting,
    Disconnected,
    Saved,
    Open,
    NoInternet,
}

pub struct Network {
    pub ssid: String,
    pub strength: u8,
    pub version: u8,
    pub security: Security,
    pub band: Band,
    pub status: Status,
    pub ip_address: Option<IpAddr>,
}

fn main() {}
