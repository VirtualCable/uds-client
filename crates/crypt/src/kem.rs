// BSD 3-Clause License
// Copyright (c) 2026, Virtual Cable S.L.
// All rights reserved.
// Authors: Adolfo Gómez, dkmaster at dkmon dot com

use anyhow::Result;

use rand::{prelude::*, rngs::StdRng};

// reexport Ciphertext, PrivateKey, decapsulate, generate_keypair
pub use libcrux_ml_kem::mlkem1024::{
    MlKem1024Ciphertext as CipherText, MlKem1024PrivateKey as PrivateKey, decapsulate,
};

use libcrux_ml_kem::mlkem1024::generate_key_pair as ml_kem_generate_key_pair;

// Note, changes to kem size (1024, 768 or 512) will need to update also PRIVATE_KEY_SIZE,
// PUBLIC_KEY_SIZE and CIPHERTEXT_SIZE in consts.rs, plus the TICKET_SUITE wire tag.

/// Generate a new KEM keypair (private key and public key)
pub fn generate_key_pair() -> Result<(Vec<u8>, Vec<u8>)> {
    let mut rng: StdRng = rand::make_rng();
    let mut randomness = [0u8; 64];
    rng.fill_bytes(&mut randomness);
    let keypair = ml_kem_generate_key_pair(randomness);
    Ok((
        keypair.private_key().as_slice().to_vec(),
        keypair.public_key().as_slice().to_vec(),
    ))
}
