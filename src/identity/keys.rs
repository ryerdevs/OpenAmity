use argon2::Argon2;
use bip39::{Language, Mnemonic};
use ed25519_dalek::SigningKey;
use zeroize::{Zeroize, ZeroizeOnDrop};

fn fill_random(buf: &mut [u8]) {
    getrandom::getrandom(buf).expect("RNG failure");
}

#[derive(Zeroize, ZeroizeOnDrop)]
pub struct SecureRootKey {
    bytes: [u8; 32],
}

#[derive(Zeroize, ZeroizeOnDrop)]
pub struct SessionKey {
    bytes: [u8; 32],
}

impl SessionKey {
    pub fn new(bytes: [u8; 32]) -> Self {
        Self { bytes }
    }
    pub fn expose(&self) -> &[u8; 32] {
        &self.bytes
    }
}

pub fn generate_new_seed_phrase() -> String {
    let mut entropy = [0u8; 16]; // 16 bytes = 12 words
    fill_random(&mut entropy);

    // Generar mnemonic usando la API de bip39 1.2+
    let mnemonic = Mnemonic::from_entropy_in(Language::English, &entropy)
        .expect("Failed to generate mnemonic");

    // En bip39, la representación en String suele ser implementando Display, pero por si acaso usamos el trait o un método
    format!("{}", mnemonic)
}

pub fn is_valid_seed(phrase: &str) -> bool {
    Mnemonic::parse_in_normalized(Language::English, phrase).is_ok()
}

/// Deriva la clave raíz a partir de la frase semilla.
pub fn derive_root_key(phrase: &str) -> Result<SecureRootKey, &'static str> {
    let mnemonic = Mnemonic::parse_in_normalized(Language::English, phrase)
        .map_err(|_| "Frase semilla inválida")?;

    // Generar la semilla (entropía). Contraseña opcional vacía por defecto.
    // Usamos el format! para evitar problemas de tipos de retorno entre distintas versiones de la librería
    let seed = mnemonic.to_seed("");

    // Usamos los primeros 32 bytes de la semilla derivada para crear la llave Ed25519
    let mut key_bytes = [0u8; 32];
    key_bytes.copy_from_slice(&seed[0..32]);

    Ok(SecureRootKey { bytes: key_bytes })
}

/// Deriva una llave criptográfica fuerte de 32-bytes a partir del PIN usando Argon2id.
/// El salt es estático porque la base de datos redb es estrictamente local y aislada.
pub fn derive_encryption_key(pin: &str) -> Result<[u8; 32], &'static str> {
    let argon2 = Argon2::default();
    let mut key = [0u8; 32];

    // Usamos un salt estático para la base de datos local
    argon2
        .hash_password_into(pin.as_bytes(), b"OpenAmityLocalSalt123", &mut key)
        .map_err(|_| "Error al aplicar Argon2 al PIN")?;

    Ok(key)
}

/// Genera una nueva Device Key efímera para esta instalación.
pub fn generate_device_key() -> SigningKey {
    // Generamos 32 bytes de entropía segura manualmente para evitar el problema de features (rand_core)
    let mut secret_bytes = [0u8; 32];
    fill_random(&mut secret_bytes);

    // Creamos la llave a partir de los bytes (SecretKey es un alias de [u8; 32])
    SigningKey::from_bytes(&secret_bytes)
}
