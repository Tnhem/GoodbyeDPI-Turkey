//! Detects whether Tailscale is currently this PC's DNS resolver.

use std::ptr::null;

use windows_sys::Win32::Foundation::{ERROR_BUFFER_OVERFLOW, NO_ERROR};
use windows_sys::Win32::NetworkManagement::IpHelper::*;
use windows_sys::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows_sys::Win32::Networking::WinSock::{AF_INET, SOCKADDR_IN};

/// Tailscale's DNS server address, the same on every tailnet.
const TAILSCALE_DNS: [u8; 4] = [100, 100, 100, 100];

pub fn tailscale_handles_dns() -> bool {
    let flags = GAA_FLAG_SKIP_UNICAST | GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST;
    let mut size = 16 * 1024u32;
    // u64 elements keep the buffer aligned for the structs inside it.
    let mut buf: Vec<u64> = Vec::new();
    let mut result = ERROR_BUFFER_OVERFLOW;
    for _ in 0..3 {
        buf.resize((size as usize).div_ceil(8), 0);
        result = unsafe { GetAdaptersAddresses(AF_INET as u32, flags, null(), buf.as_mut_ptr().cast(), &mut size) };
        if result != ERROR_BUFFER_OVERFLOW {
            break;
        }
    }
    if result != NO_ERROR {
        return false;
    }

    let mut adapter = buf.as_mut_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
    while !adapter.is_null() {
        let a = unsafe { &*adapter };
        let mut dns = a.FirstDnsServerAddress;
        while a.OperStatus == IfOperStatusUp && !dns.is_null() {
            let server = unsafe { &*dns };
            let sockaddr = server.Address.lpSockaddr;
            if unsafe { (*sockaddr).sa_family } == AF_INET {
                let ip = unsafe { (*sockaddr.cast::<SOCKADDR_IN>()).sin_addr.S_un.S_addr };
                if ip.to_ne_bytes() == TAILSCALE_DNS {
                    return true;
                }
            }
            dns = server.Next;
        }
        adapter = a.Next;
    }
    false
}
