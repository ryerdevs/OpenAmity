use chacha20poly1305::{
    aead::{Aead, KeyInit},
    Key, XChaCha20Poly1305, XNonce,
};
use redb::{Database, ReadableDatabase, TableDefinition};
use std::path::Path;
use tracing;

fn fill_random(buf: &mut [u8]) {
    getrandom::getrandom(buf).expect("RNG failure");
}

const IDENTITY_TABLE: TableDefinition<&str, &[u8]> = TableDefinition::new("identity");
const PROFILES_TABLE: TableDefinition<&str, &[u8]> = TableDefinition::new("profiles");
const SERVERS_TABLE: TableDefinition<&str, &[u8]> = TableDefinition::new("servers");
const FRIENDS_TABLE: TableDefinition<&str, &[u8]> = TableDefinition::new("friends");

#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    pub display_name: String,
    pub username: String,
    pub avatar: Option<Vec<u8>>,
}

impl Profile {
    pub fn to_bytes(&self) -> Vec<u8> {
        let dn = self.display_name.as_bytes();
        let un = self.username.as_bytes();
        let av = self.avatar.as_deref().unwrap_or(&[]);
        let mut out = Vec::with_capacity(12 + dn.len() + un.len() + av.len());
        out.extend_from_slice(&(dn.len() as u32).to_le_bytes());
        out.extend_from_slice(&(un.len() as u32).to_le_bytes());
        out.extend_from_slice(&(av.len() as u32).to_le_bytes());
        out.extend_from_slice(dn);
        out.extend_from_slice(un);
        out.extend_from_slice(av);
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.len() < 8 {
            return Err("Bytes de perfil demasiado cortos");
        }
        let dn_len = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize;
        let un_len = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;

        let is_old_format = bytes.len() == 8 + dn_len + un_len;
        let has_avatar = !is_old_format && bytes.len() >= 12;

        let header_len: usize = if has_avatar { 12 } else { 8 };
        if bytes.len() < header_len + dn_len + un_len {
            return Err("Bytes de perfil truncados");
        }
        let display_name = String::from_utf8(bytes[header_len..header_len + dn_len].to_vec())
            .map_err(|_| "display_name no es UTF-8 válido")?;
        let username =
            String::from_utf8(bytes[header_len + dn_len..header_len + dn_len + un_len].to_vec())
                .map_err(|_| "username no es UTF-8 válido")?;
        let avatar = if has_avatar {
            let av_len = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
            if bytes.len() < header_len + dn_len + un_len + av_len {
                return Err("Bytes de perfil truncados (avatar)");
            }
            if av_len == 0 {
                None
            } else {
                Some(
                    bytes[header_len + dn_len + un_len..header_len + dn_len + un_len + av_len]
                        .to_vec(),
                )
            }
        } else {
            None
        };

        Ok(Self {
            display_name,
            username,
            avatar,
        })
    }
}

pub struct Storage {
    db: Database,
}

impl Storage {
    /// Crea o abre la base de datos embebida redb
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self, &'static str> {
        let db = Database::create(path).map_err(|e| {
            tracing::error!("redb init error: {e:?}");
            "Error al inicializar redb"
        })?;

        // Inicializamos las tablas vacías si no existen
        let write_txn = db.begin_write().map_err(|_| "Error de transacción")?;
        {
            let _ = write_txn
                .open_table(IDENTITY_TABLE)
                .map_err(|_| "Error al crear tabla identity")?;
            let _ = write_txn
                .open_table(PROFILES_TABLE)
                .map_err(|_| "Error al crear tabla profiles")?;
            let _ = write_txn
                .open_table(SERVERS_TABLE)
                .map_err(|_| "Error al crear tabla servers")?;
            let _ = write_txn
                .open_table(FRIENDS_TABLE)
                .map_err(|_| "Error al crear tabla friends")?;
        }
        write_txn
            .commit()
            .map_err(|_| "Error al confirmar tablas")?;

        Ok(Self { db })
    }

    pub fn has_encrypted_seed(&self) -> bool {
        if let Ok(read_txn) = self.db.begin_read() {
            if let Ok(table) = read_txn.open_table(IDENTITY_TABLE) {
                if let Ok(entry) = table.get("encrypted_seed") {
                    return entry.is_some();
                }
            }
        }
        false
    }

    pub fn save_servers_json(&self, json_bytes: &[u8]) -> Result<(), &'static str> {
        let write_txn = self.db.begin_write().map_err(|_| "Error de transacción")?;
        {
            let mut table = write_txn
                .open_table(SERVERS_TABLE)
                .map_err(|_| "Error abriendo tabla servers")?;
            table
                .insert("servers_list", json_bytes)
                .map_err(|_| "Error guardando en BD")?;
        }
        write_txn.commit().map_err(|_| "Error commiteando")?;
        Ok(())
    }

    pub fn load_servers_json(&self) -> Result<Vec<u8>, &'static str> {
        let read_txn = self.db.begin_read().map_err(|_| "Error tx read")?;
        let table = read_txn
            .open_table(SERVERS_TABLE)
            .map_err(|_| "Error tabla")?;
        if let Some(entry) = table.get("servers_list").map_err(|_| "Error reading")? {
            Ok(entry.value().to_vec())
        } else {
            Ok(Vec::new())
        }
    }

    pub fn save_friends_json(&self, json_bytes: &[u8]) -> Result<(), &'static str> {
        let write_txn = self.db.begin_write().map_err(|_| "Error de transacción")?;
        {
            let mut table = write_txn
                .open_table(FRIENDS_TABLE)
                .map_err(|_| "Error abriendo tabla friends")?;
            table
                .insert("friends_list", json_bytes)
                .map_err(|_| "Error guardando en BD")?;
        }
        write_txn.commit().map_err(|_| "Error commiteando")?;
        Ok(())
    }

    pub fn load_friends_json(&self) -> Result<Vec<u8>, &'static str> {
        let read_txn = self.db.begin_read().map_err(|_| "Error tx read")?;
        let table = read_txn
            .open_table(FRIENDS_TABLE)
            .map_err(|_| "Error tabla")?;
        if let Some(entry) = table.get("friends_list").map_err(|_| "Error reading")? {
            Ok(entry.value().to_vec())
        } else {
            Ok(Vec::new())
        }
    }

    /// Guarda la frase semilla cifrada con XChaCha20-Poly1305 usando la llave de 32 bytes provista
    pub fn save_encrypted_seed(
        &self,
        encryption_key: &[u8; 32],
        seed_phrase: &str,
    ) -> Result<(), &'static str> {
        let cipher = XChaCha20Poly1305::new(Key::from_slice(encryption_key));

        // El Nonce debe ser aleatorio y único por cada cifrado
        let mut nonce_bytes = [0u8; 24];
        fill_random(&mut nonce_bytes);
        let nonce = XNonce::from_slice(&nonce_bytes);

        let mut ciphertext = cipher
            .encrypt(nonce, seed_phrase.as_bytes())
            .map_err(|_| "Error cifrando la semilla")?;

        // Guardamos el nonce (24 bytes) pegado al inicio del texto cifrado
        let mut data_to_store = nonce_bytes.to_vec();
        data_to_store.append(&mut ciphertext);

        let write_txn = self.db.begin_write().map_err(|_| "Error de transacción")?;
        {
            let mut table = write_txn
                .open_table(IDENTITY_TABLE)
                .map_err(|_| "Error abriendo tabla")?;
            table
                .insert("encrypted_seed", data_to_store.as_slice())
                .map_err(|_| "Error guardando en BD")?;
        }
        write_txn
            .commit()
            .map_err(|_| "Error commiteando escritura")?;

        Ok(())
    }

    /// Lee y descifra la frase semilla. Si falla (PIN incorrecto) devuelve un Err.
    pub fn load_decrypted_seed(&self, encryption_key: &[u8; 32]) -> Result<String, &'static str> {
        let read_txn = self
            .db
            .begin_read()
            .map_err(|_| "Error de transacción de lectura")?;
        let table = read_txn
            .open_table(IDENTITY_TABLE)
            .map_err(|_| "Error abriendo tabla")?;

        let entry = table
            .get("encrypted_seed")
            .map_err(|_| "Error leyendo BD")?;
        let data = entry.ok_or("No existe semilla guardada")?;
        let data_bytes = data.value();

        if data_bytes.len() < 24 {
            return Err("Datos corruptos en BD");
        }

        let (nonce_bytes, ciphertext) = data_bytes.split_at(24);
        let cipher = XChaCha20Poly1305::new(Key::from_slice(encryption_key));
        let nonce = XNonce::from_slice(nonce_bytes);

        let plaintext_bytes = cipher
            .decrypt(nonce, ciphertext)
            .map_err(|_| "PIN incorrecto o datos corruptos")?;

        String::from_utf8(plaintext_bytes).map_err(|_| "La semilla no es UTF-8 válido")
    }

    /// Guarda el perfil cifrado con XChaCha20-Poly1305. Sobrescribe cualquier perfil previo.
    pub fn save_profile(
        &self,
        encryption_key: &[u8; 32],
        profile: &Profile,
    ) -> Result<(), &'static str> {
        let plaintext = profile.to_bytes();

        let cipher = XChaCha20Poly1305::new(Key::from_slice(encryption_key));
        let mut nonce_bytes = [0u8; 24];
        fill_random(&mut nonce_bytes);
        let nonce = XNonce::from_slice(&nonce_bytes);

        let mut ciphertext = cipher
            .encrypt(nonce, plaintext.as_slice())
            .map_err(|_| "Error cifrando perfil")?;

        let mut data_to_store = nonce_bytes.to_vec();
        data_to_store.append(&mut ciphertext);

        let write_txn = self.db.begin_write().map_err(|_| "Error de transacción")?;
        {
            let mut table = write_txn
                .open_table(PROFILES_TABLE)
                .map_err(|_| "Error abriendo tabla profiles")?;
            table
                .insert("self", data_to_store.as_slice())
                .map_err(|_| "Error guardando perfil")?;
        }
        write_txn
            .commit()
            .map_err(|_| "Error commiteando escritura del perfil")?;

        Ok(())
    }

    /// Lee y descifra el perfil. Devuelve Ok(None) si no hay perfil guardado.
    pub fn load_profile(&self, encryption_key: &[u8; 32]) -> Result<Option<Profile>, &'static str> {
        let read_txn = self
            .db
            .begin_read()
            .map_err(|_| "Error de transacción de lectura")?;
        let table = read_txn
            .open_table(PROFILES_TABLE)
            .map_err(|_| "Error abriendo tabla profiles")?;

        let entry = table.get("self").map_err(|_| "Error leyendo perfil")?;
        let Some(data) = entry else {
            return Ok(None);
        };
        let data_bytes = data.value();

        if data_bytes.len() < 24 {
            return Err("Datos del perfil corruptos");
        }

        let (nonce_bytes, ciphertext) = data_bytes.split_at(24);
        let cipher = XChaCha20Poly1305::new(Key::from_slice(encryption_key));
        let nonce = XNonce::from_slice(nonce_bytes);

        let plaintext_bytes = cipher
            .decrypt(nonce, ciphertext)
            .map_err(|_| "PIN incorrecto o datos del perfil corruptos")?;

        let profile = Profile::from_bytes(&plaintext_bytes)?;

        Ok(Some(profile))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_db_path() -> PathBuf {
        let seq = SEQ.fetch_add(1, Ordering::SeqCst);
        let mut p = std::env::temp_dir();
        p.push(format!(
            "openamity_test_{}_{}.redb",
            std::process::id(),
            seq
        ));
        let _ = std::fs::remove_file(&p);
        p
    }

    // given a freshly opened Storage and a Profile,
    // when save_profile then load_profile,
    // then the loaded Profile equals the original.
    #[test]
    fn profile_round_trip_via_save_load() {
        let path = temp_db_path();
        let storage = Storage::new(&path).expect("storage open");
        let key = [42u8; 32];
        let original = Profile {
            display_name: "CyberPunk99".to_string(),
            username: "cyberpunk99".to_string(),
            avatar: None,
        };
        storage.save_profile(&key, &original).expect("save");
        let loaded = storage.load_profile(&key).expect("load");
        assert_eq!(loaded, Some(original));
        let _ = std::fs::remove_file(&path);
    }

    // given an empty Storage,
    // when load_profile is called before any save,
    // then Ok(None) is returned.
    #[test]
    fn load_profile_returns_none_when_empty() {
        let path = temp_db_path();
        let storage = Storage::new(&path).expect("storage open");
        let key = [42u8; 32];
        let loaded = storage.load_profile(&key).expect("load");
        assert_eq!(loaded, None);
        let _ = std::fs::remove_file(&path);
    }

    // given wrong enc_key vs the one used to save,
    // when load_profile is called,
    // then Err is returned (decrypt fails).
    #[test]
    fn load_profile_fails_with_wrong_key() {
        let path = temp_db_path();
        let storage = Storage::new(&path).expect("storage open");
        let save_key = [42u8; 32];
        let wrong_key = [99u8; 32];
        let original = Profile {
            display_name: "Alice".to_string(),
            username: "alice".to_string(),
            avatar: None,
        };
        storage.save_profile(&save_key, &original).expect("save");
        let result = storage.load_profile(&wrong_key);
        assert!(result.is_err(), "expected Err for wrong key");
        let _ = std::fs::remove_file(&path);
    }

    // given a Profile with avatar data,
    // when to_bytes then from_bytes,
    // then the round-tripped Profile matches the original, including avatar.
    #[test]
    fn profile_round_trip_with_avatar() {
        let original = Profile {
            display_name: "Bob".to_string(),
            username: "bob123".to_string(),
            avatar: Some(vec![0x89, 0x50, 0x4E, 0x47]),
        };
        let bytes = original.to_bytes();
        let decoded = Profile::from_bytes(&bytes).expect("deserialize");
        assert_eq!(original, decoded);
    }
}
