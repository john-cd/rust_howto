<!-- TODO Reviewed 11-17-2026. -->

| Recipe | Crates | Categories |
| --- | --- | --- |
| [`mTLS`][ex~cryptography~mtls] | {{#crate reqwest}} | {{#categories cryptography=Cryptography}} |
| [`rustls`][ex~cryptography~rustls] | {{#crate rustls}} | {{#categories cryptography=Cryptography}} |
| [`native-tls`][ex~cryptography~native-tls] | {{#crate native-tls}} | {{#categories cryptography=Cryptography}} |

Use a maintained TLS implementation instead of assembling cryptographic primitives yourself. This chapter uses `rustls` as the portable Rust default and `native-tls` when an application should use the operating system's TLS stack. These recipes use the AWS-LC provider to prefer hybrid X25519MLKEM768 key exchange with compatible peers. A peer offering only classical groups can still negotiate a classical handshake. With native TLS, available groups depend on the operating system and its TLS library. Higher-level clients choose their TLS backend through Cargo features: `reqwest` 0.13 defaults to Rustls and can enable `native-tls`, while applications using Hyper directly add a TLS connector such as `hyper-rustls` or `hyper-tls`.
