// BSD 3-Clause License
// Copyright (c) 2026, Virtual Cable S.L.
// All rights reserved.
// Authors: Adolfo Gómez, dkmaster at dkmon dot com

pub const TICKET_LENGTH: usize = 48;
// ML-KEM-1024 (FIPS 203, category 5) wire sizes. Must match the broker
// (pqcrypto ml_kem_1024) and the tunnel-server (libcrux mlkem1024).
pub const PRIVATE_KEY_SIZE: usize = 3168;
pub const PUBLIC_KEY_SIZE: usize = 1568;
pub const CIPHERTEXT_SIZE: usize = 1568;

/// Wire suite tag for the KEM-encrypted ticket exchange (KEM + AEAD), carried
/// in the `algorithm` field. Unrecognized tags are rejected (fail closed);
/// this is the agility hook for future suites. Must match the broker
/// (`TICKET_SUITE` in `uds.core.managers.crypto`) and the tunnel-server
/// (`shared::crypt::kem::TICKET_SUITE`) constants byte-for-byte.
pub const TICKET_SUITE: &str = "MLKEM1024-AES-256-GCM";
