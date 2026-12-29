//! The resolvers of the network HarmonyOS is on now, as the system names them
//! (`OH_NetConn_GetConnectionProperties`): its apps have no `/etc/resolv.conf`. Only the
//! addresses come from here; `dns` asks them itself, as on Linux and the Mac.
//!
//! Needs the app's `ohos.permission.GET_NETWORK_INFO`; without it the lookup is an error.

use std::ffi::{c_char, c_int};
use std::net::IpAddr;

use anyhow::{Result, bail};

// Sizes from `network/netmanager/net_connection_type.h` (API 11 and later).
const TEXT: usize = 256;
const ADDRESSES: usize = 32;
/// Room for what follows the resolvers (routes, the HTTP proxy), which is not read: about
/// 116 KB as the header has it now.
const REST: usize = 256 * 1024;

#[repr(C)]
struct NetHandle {
    id: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Address {
    family: u8,
    prefix: u8,
    port: u8,
    text: [u8; TEXT],
}

/// `NetConn_ConnectionProperties` up to its resolvers.
#[repr(C)]
struct Properties {
    interface: [c_char; TEXT],
    domain: [c_char; TEXT],
    tcp_buffers: [c_char; TEXT],
    mtu: u16,
    addresses: [Address; ADDRESSES],
    address_count: i32,
    resolvers: [Address; ADDRESSES],
    resolver_count: i32,
    rest: [u64; REST / 8],
}

#[link(name = "net_connection")]
unsafe extern "C" {
    fn OH_NetConn_GetDefaultNet(handle: *mut NetHandle) -> c_int;
    fn OH_NetConn_GetConnectionProperties(
        handle: *mut NetHandle,
        properties: *mut Properties,
    ) -> c_int;
}

/// The addresses of the current network's resolvers, in the system's order.
pub(super) fn resolvers() -> Result<Vec<IpAddr>> {
    let mut handle = NetHandle { id: 0 };
    // SAFETY: `handle` is valid for the call, which only writes to it.
    let status = unsafe { OH_NetConn_GetDefaultNet(&mut handle) };
    if status != 0 {
        bail!("the system did not name its network (error {status})");
    }
    let mut properties = Box::<Properties>::new_uninit();
    // SAFETY: all zeros is a value of every field (integers and arrays of them).
    let mut properties = unsafe {
        properties.as_mut_ptr().write_bytes(0, 1);
        properties.assume_init()
    };
    // SAFETY: both are valid for the call; `properties` starts as the system's struct does
    // and is larger, so the call writes inside it.
    let status = unsafe { OH_NetConn_GetConnectionProperties(&mut handle, &mut *properties) };
    if status != 0 {
        bail!("the system did not name its DNS resolvers (error {status})");
    }
    let count = usize::try_from(properties.resolver_count).unwrap_or(0);
    Ok(properties
        .resolvers
        .iter()
        .take(count)
        .filter_map(|address| {
            let end = address.text.iter().position(|byte| *byte == 0)?;
            std::str::from_utf8(&address.text[..end]).ok()?.parse().ok()
        })
        .collect())
}
