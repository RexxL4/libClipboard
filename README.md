# Clipboard Library

A simple Rust library for cross-platform clipboard access.

## Installation

Build the library:

`make`


Install system-wide:


`sudo make install`



## Usage

Add this library to your Rust project as a dependency (if published) or link to the installed library.

Example:

```
extern crate clipboard;

use clipboard::ClipboardContext;
use clipboard::ClipboardProvider;

fn main() {
    let mut ctx: ClipboardContext = ClipboardProvider::new().unwrap();
    ctx.set_contents("Hello, world!".to_string()).unwrap();
    println!("Clipboard content: {}", ctx.get_contents().unwrap());
}
```

## License

This library is released under the [Unlicense](UNLICENSE) – completely public domain. Use it freely.
