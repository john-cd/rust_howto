<!-- TODO Reviewed ??-??-2026. -->

# Plan a Post-Quantum Migration

Start by recording what each system protects, who controls its keys and updates, and how long the protection must last. The [NSA's December 2026 advisory][pqc~nsa] directs National Security Systems owners, operators, and vendors to accelerate their transition to CNSA 2.0. Other teams can use the same inventory questions and apply their own protocol, interoperability, and regulatory requirements.

| Inventory item | Question to ask | Evidence to collect |
| --- | --- | --- |
| Confidential connections | Could someone record traffic today and read it while the data is still sensitive? | Negotiated TLS group for each client, server, and TLS-terminating proxy |
| Signed software and firmware | How long must installed devices verify updates, and can their verifier or trust anchor be replaced? | Supported signature formats, trusted keys, update path, and device lifetime |
| Suppliers and hosted services | Which component controls the algorithm, and when can both ends migrate? | Provider version, platform support, interoperability results, and supplier roadmap |

## Protect recorded traffic

In TLS 1.3, hybrid X25519MLKEM768 combines classical X25519 with ML-KEM-768, a post-quantum key encapsulation mechanism. The handshake establishes keys; authenticated symmetric encryption protects the application records. Check the group actually negotiated with each peer. A successful HTTPS request alone tells you little about the selected group. The [TLS recipe](tls.md#rustls) tests negotiation on loopback. [ML-KEM specification][pqc~ml-kem].

The Rustls loopback test reads the group from the established server connection and checks
for X25519MLKEM768:

```rust,editable,noplayground
{{#include ../../../crates/cats/cryptography/examples/tls/rustls.rs:negotiated_hybrid_group}}
```

## Preserve trust in signed updates

Ed25519, ECDSA, and RSA signatures rely on classical public-key assumptions. For systems that must authenticate updates over a long lifetime, evaluate a standardized post-quantum signature such as [ML-DSA][pqc~ml-dsa] within the protocol and verifier you deploy. Inventory boot ROMs and hardware roots of trust before buying devices. A verifier fixed in silicon may require hardware replacement. Test old and upgraded devices, including signature size, storage, and recovery behavior, before changing the signing service.

Track key exchange and authentication separately. A TLS client can negotiate hybrid key exchange while verifying a certificate signed with Ed25519. That handshake protects recorded traffic using the hybrid secret; future authentication still depends on the certificate chain, handshake signatures, and trust anchors. See [Digital signatures](signature.md) and the [Rust Foundation ecosystem review][pqc~rust-foundation].

{{#include ../../refs/link-refs.md}}
