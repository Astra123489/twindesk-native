// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Windows DPAPI helpers: encrypt/decrypt data blobs for the current Windows user.
// Used to keep clipboard history encrypted at rest in data.json. Only the same
// Windows user on the same machine can decrypt; on other systems these return an error.
#[cfg(windows)]
pub fn protect(plain: &[u8]) -> Result<Vec<u8>, String> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{CryptProtectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB};
    unsafe {
        let mut input = CRYPT_INTEGER_BLOB { cbData: plain.len() as u32, pbData: plain.as_ptr() as *mut u8 };
        let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
        let ok = CryptProtectData(&input, std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut out);
        if ok == 0 {
            return Err(format!("CryptProtectData failed: {}", std::io::Error::last_os_error()));
        }
        let slice = std::slice::from_raw_parts(out.pbData, out.cbData as usize);
        let vec = slice.to_vec();
        LocalFree(out.pbData as *mut core::ffi::c_void);
        Ok(vec)
    }
}

#[cfg(windows)]
pub fn unprotect(cipher: &[u8]) -> Result<Vec<u8>, String> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB};
    unsafe {
        let mut input = CRYPT_INTEGER_BLOB { cbData: cipher.len() as u32, pbData: cipher.as_ptr() as *mut u8 };
        let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
        let ok = CryptUnprotectData(&input, std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut out);
        if ok == 0 {
            return Err(format!("CryptUnprotectData failed: {}", std::io::Error::last_os_error()));
        }
        let slice = std::slice::from_raw_parts(out.pbData, out.cbData as usize);
        let vec = slice.to_vec();
        LocalFree(out.pbData as *mut core::ffi::c_void);
        Ok(vec)
    }
}

#[cfg(not(windows))]
pub fn protect(_plain: &[u8]) -> Result<Vec<u8>, String> {
    Err("DPAPI encryption is only available on Windows".into())
}

#[cfg(not(windows))]
pub fn unprotect(_cipher: &[u8]) -> Result<Vec<u8>, String> {
    Err("DPAPI decryption is only available on Windows".into())
}

/// Prefix used in data.json for encrypted clipboard text entries.
pub const PREFIX: &str = "dpapi:";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dpapi_roundtrip_and_tamper() {
        #[cfg(windows)]
        {
            let plain = b"secret clipboard text 123";
            let cipher = protect(plain).expect("protect should work for the current user");
            assert_ne!(cipher, plain.to_vec());
            assert!(cipher.len() >= plain.len());
            let back = unprotect(&cipher).expect("unprotect should work");
            assert_eq!(back, plain.to_vec());
            assert!(unprotect(b"not a valid dpapi blob").is_err());
            // Empty input still round-trips.
            let empty = protect(b"").unwrap();
            assert_eq!(unprotect(&empty).unwrap(), Vec::<u8>::new());
        }
        #[cfg(not(windows))]
        {
            assert!(protect(b"x").is_err());
            assert!(unprotect(b"x").is_err());
        }
    }
}
