// ArmadaRemote — UPnP (IGD) yardimcisi.
//
// Amac: kontrol edilen taraf (Musteri) her baglantida rastgele bir portta
// dinleyici aciyor; bu portu MODEME (UPnP) actirip modemin dis (public) IP'si ile
// ESLESEN, disaridan ULASILABILIR bir adres uretiyoruz. Boylece karsi taraf
// dogrudan (P2P) baglanabiliyor ve TURN relay'e dusmuyor = en hizli + bedava.
//
// UPnP yoksa/basarisizsa None doner; cagiran taraf eski davranisa (STUN adresi)
// duser. Girdi/mouse/video yollarina HIC dokunmaz; sadece baglanti kurulumunu
// etkiler, bu yuzden guvenli.

// log ve tokio bu projede hbb_common uzerinden re-export edilir (turn_client.rs ile ayni).
use hbb_common::{log, tokio};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, SocketAddrV4};
use std::time::Duration;

lazy_static::lazy_static! {
    // SSDP gateway aramasi yavas oldugundan bulunan modemi cache'liyoruz.
    static ref GATEWAY: std::sync::Mutex<Option<igd::Gateway>> = std::sync::Mutex::new(None);
}

/// Modemde `port`'u ac; SADECE guvenliyse `(gercek_public_ip : port)` doner.
///
/// GUARD (kritik): UPnP'nin modemden aldigi dis IP, STUN'un gordugu GERCEK public
/// IP (`expected_public_ip`) ile AYNI olmali. Ayniysa -> modem internetin ucunda
/// (CGNAT yok), acilan port gercekten disaridan ulasilir -> dogrudan (P2P) baglanti.
/// Farkliysa -> CGNAT var, modemin actigi port ise yaramaz ve yanlis adres relay'i
/// bozar -> None doner, cagiran STUN adresine (relay) duser. Bu guard olmadan
/// cross-network bozuluyordu.
pub async fn try_map_port(
    local_ip: IpAddr,
    port: u16,
    expected_public_ip: IpAddr,
) -> Option<SocketAddr> {
    let (v4, exp_v4) = match (local_ip, expected_public_ip) {
        (IpAddr::V4(a), IpAddr::V4(b)) => (a, b),
        _ => return None, // yalnizca IPv4
    };
    match tokio::task::spawn_blocking(move || map_blocking(v4, port)).await {
        Ok(Some(ext_ip)) => {
            if ext_ip == exp_v4 {
                log::info!(
                    "[upnp] gercek public IP eslesti ({}), dogrudan adres duyurulacak",
                    ext_ip
                );
                Some(SocketAddr::new(IpAddr::V4(ext_ip), port))
            } else {
                log::info!(
                    "[upnp] CGNAT tespit (UPnP dis IP {} != STUN public {}) -> UPnP atlaniyor, relay kullanilacak",
                    ext_ip,
                    exp_v4
                );
                None
            }
        }
        _ => None,
    }
}

fn map_blocking(local_v4: Ipv4Addr, port: u16) -> Option<Ipv4Addr> {
    use igd::{PortMappingProtocol, SearchOptions};

    // Modemi bul (cache'li).
    let gateway = {
        let mut cache = GATEWAY.lock().ok()?;
        if cache.is_none() {
            let opts = SearchOptions {
                timeout: Some(Duration::from_secs(2)),
                ..Default::default()
            };
            match igd::search_gateway(opts) {
                Ok(g) => *cache = Some(g),
                Err(e) => {
                    log::info!("[upnp] modem (IGD) bulunamadi: {}", e);
                    return None;
                }
            }
        }
        cache.clone()?
    };

    // Portu ac (kira 3600 sn; her baglantida yenilenir).
    let internal = SocketAddrV4::new(local_v4, port);
    if let Err(e) = gateway.add_port(
        PortMappingProtocol::TCP,
        port,
        internal,
        3600,
        "ArmadaRemote",
    ) {
        log::info!("[upnp] port {} acilamadi: {}", port, e);
        // Modem bir sonraki sefer degismis olabilir; cache'i temizle.
        if let Ok(mut cache) = GATEWAY.lock() {
            *cache = None;
        }
        return None;
    }

    match gateway.get_external_ip() {
        Ok(ip) => {
            log::info!("[upnp] port {} acildi, modem dis IP {}", port, ip);
            Some(ip)
        }
        Err(e) => {
            log::info!("[upnp] dis IP alinamadi: {}", e);
            None
        }
    }
}
