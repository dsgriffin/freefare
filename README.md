# freefare

[![Crates.io](https://img.shields.io/crates/v/freefare.svg?maxAge=2592000)](https://crates.io/crates/freefare)
[![Docs.rs](https://docs.rs/freefare/badge.svg)](https://docs.rs/freefare)

Rust bindings for [libfreefare](https://github.com/nfc-tools/libfreefare).
Use an NFC reader to discover tags and work with MIFARE Classic, Ultralight and DESFire cards.

## Installation

Install the native libraries for your platform.

- macOS: `brew install libfreefare libnfc`
- Debian/Ubuntu: `sudo apt install libfreefare-dev libnfc-dev`

Add these dependencies to `Cargo.toml`. The examples use `nfc` to open the reader.

```toml
[dependencies]
freefare = "1.2.0"
nfc = "1.0.0"
```

If the linker cannot find the libraries, set `LIBFREEFARE_LIB_DIR` and
`LIBNFC_LIB_DIR` to the directories containing them.

## List nearby tags

Connect a compatible NFC reader and hold a tag near it. This example opens the
default reader and prints the name and UID of each detected tag.

```rust,no_run
use freefare::Freefare;
use nfc::Context;

fn main() -> freefare::Result<()> {
    let context = Context::new()?;
    let device = context.open(None)?;

    for tag in Freefare::get_tags(&device)? {
        println!("{} ({})", tag.friendly_name()?, tag.uid()?);
    }

    Ok(())
}
```

## Read a MIFARE Classic block

This example reads block 4 without changing the card. Replace the example
Key A with the six-byte key for sector 1 on your card.

```rust,no_run
use freefare::ffi::{FreefareTagType, MifareClassicKeyType};
use freefare::Freefare;
use nfc::Context;

fn main() -> freefare::Result<()> {
    let context = Context::new()?;
    let device = context.open(None)?;

    for tag in Freefare::get_tags(&device)? {
        if !matches!(tag.tag_type(), FreefareTagType::CLASSIC_1K | FreefareTagType::CLASSIC_4K) {
            continue;
        }

        let key_a = [0xff; 6];
        let mut data = [0; 16];

        tag.classic_connect()?;
        tag.classic_authenticate(4, &key_a, MifareClassicKeyType::MFC_KEY_A)?;
        tag.classic_read(4, &mut data)?;
        tag.classic_disconnect()?;

        println!("Block 4: {data:02X?}");
    }

    Ok(())
}
```

## API reference

See the [crate documentation](https://docs.rs/freefare) for tag operations,
DESFire keys, MIFARE Application Directories (MAD) and TLV encoding.

DESFire file numbers range from 0 to 31. For reads, specify a nonzero byte
or record count and provide a buffer large enough for the requested data.

## License

MIT
