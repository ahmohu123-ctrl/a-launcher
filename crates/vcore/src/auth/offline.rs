use md5::{Digest, Md5};
use crate::error::{Error, Result};

/// Offline identity: no network, no Mojang account. Same UUID derivation the
/// vanilla server uses for cracked players, so skins/worlds line up.
#[derive(Debug, Clone, PartialEq)]
pub struct OfflineAccount {
    pub username: String,
    pub uuid: String,
    pub access_token: String,
}

pub fn offline_uuid(username: &str) -> String {
    let mut hasher = Md5::new();
    hasher.update(format!("OfflinePlayer:{username}").as_bytes());
    let mut digest: [u8; 16] = hasher.finalize().into();
    digest[6] = (digest[6] & 0x0f) | 0x30; // version 3
    digest[8] = (digest[8] & 0x3f) | 0x80; // RFC 4122 variant
    let h = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
    format!(
        "{}-{}-{}-{}-{}",
        h(&digest[0..4]), h(&digest[4..6]), h(&digest[6..8]), h(&digest[8..10]), h(&digest[10..16])
    )
}

/// Mojang's rules for a profile name: 3-16 chars, letters, digits, underscore.
pub fn validate_username(name: &str) -> Result<()> {
    if !(3..=16).contains(&name.chars().count()) {
        return Err(Error::Invalid("username must be 3 to 16 characters".into()));
    }
    if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err(Error::Invalid("username may only contain letters, digits and underscore".into()));
    }
    Ok(())
}

pub fn create(username: &str) -> Result<OfflineAccount> {
    validate_username(username)?;
    let uuid = offline_uuid(username);
    Ok(OfflineAccount {
        username: username.to_string(),
        access_token: format!("offline:{}", uuid.replace('-', "")),
        uuid,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uuid_matches_java_name_uuid_from_bytes() {
        assert_eq!(offline_uuid("Notch"), "b50ad385-829d-3141-a216-7e7d7539ba7f");
        assert_eq!(offline_uuid("Ahmed"), "687cad8b-23fb-3b61-8792-5f1bfe64cb32");
    }

    #[test]
    fn uuid_is_version_3_and_stable() {
        let a = offline_uuid("Ahmed");
        let b = offline_uuid("Ahmed");
        assert_eq!(a, b);
        assert_eq!(a.as_bytes()[14] as char, '3');
    }

    #[test]
    fn rejects_bad_names() {
        assert!(validate_username("ab").is_err());
        assert!(validate_username("this_name_is_way_too_long").is_err());
        assert!(validate_username("bad name").is_err());
        assert!(validate_username("Good_Name9").is_ok());
    }

    #[test]
    fn account_has_token() {
        let acc = create("Ahmed").unwrap();
        assert!(acc.access_token.starts_with("offline:"));
        assert_eq!(acc.username, "Ahmed");
    }
}
