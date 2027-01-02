//! # LibraryAir::Security::SecureStorage::SecureStorageStruct::New: storage construction, password key derivation, store/retrieve and credential encryption

#[path = "New/New.rs"]
pub mod New;

#[path = "New/DeriveKeyFromPassword.rs"]
pub mod DeriveKeyFromPassword;

#[path = "New/Store.rs"]
pub mod Store;

#[path = "New/Retrieve.rs"]
pub mod Retrieve;

#[path = "New/EncryptCredential.rs"]
pub mod EncryptCredential;

#[path = "New/DecryptCredential.rs"]
pub mod DecryptCredential;
