# Local acceptance checks

Run from the repository root on Linux with Rust 1.89 or later, Cargo, rustfmt, Python 3.11+, OpenSSL 3, GNU coreutils, tar and prlimit.

    sh contracts/acceptance/check-all.sh /path/to/archives
    python3 contracts/acceptance/traceability.py > test-trace.csv

Supply uuid.crate, stats.crate, redb-5.0.1.crate and libc-0.2.192.crate as described in the Foundation and storage/disk fixture directories. Their runners verify checksums before use. The combined runner exits on failure and disables the optional loopback transport. No GitHub workflow or branch policy is configured by these scripts.

The CSV records each declared file-contract test, the source line and SHA-256, and links from case catalogs. Missing IDs, duplicate IDs or unrecognized links fail the check. A blank catalog column can indicate separate inline examples. A catalog link alone establishes neither execution nor product acceptance.

The combined command covers agents, networking, scheduling, distributed transfer, configuration, CLI and storage models, Foundation including assignments, and disk recovery. Expected compiler rejections are part of the privacy checks. Independent semantic review, complete application integration, live service checks and release qualification remain separate.
