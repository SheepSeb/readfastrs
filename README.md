# readfastrs

A speed reading tool for arXiv papers and PDFs. Built with Rust (Leptos) to help you read academic papers faster using RSVP (Rapid Serial Visual Presentation) - displaying words one at a time with center letter highlighting.

## What it does

- Fetches PDFs from arXiv URLs (or accepts direct PDF URLs)
- Extracts text from PDFs
- Displays words one at a time at an adjustable speed (WPM)
- Highlights the center letter of each word to help maintain focus
- Automatically detects and navigates document sections
- Removes references and citations for cleaner reading

## How to run

```bash
cargo leptos watch
```

Then open `http://localhost:3000` in your browser.

## Requirements

- Rust (nightly)
- `cargo-leptos` - install with `cargo install cargo-leptos --locked`
- `wasm32-unknown-unknown` target - `rustup target add wasm32-unknown-unknown`
- `sass` - `npm install -g sass` (for SCSS compilation)

## Disclaimer

This was vibe coded. I don't care about maintaining it. Use at your own risk. If it breaks, fix it yourself or don't use it. No promises, no guarantees, no support.

## License

See LICENSE file.
