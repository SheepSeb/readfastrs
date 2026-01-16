# readfastrs

<img src="assets/favicon.svg" alt="readfastrs icon" width="32" height="32">

**A fast, open-source speed reading application for academic papers and research PDFs.** Read arXiv papers and PDF documents faster using RSVP (Rapid Serial Visual Presentation) technology. Built with Rust and Leptos for high performance.

![readfastrs interface](assets/image.png)

## Features

- **Speed Reading with RSVP** - Display words one at a time with adjustable WPM (words per minute) for faster reading
- **arXiv Integration** - Directly load papers from arXiv URLs or PDF links
- **PDF Text Extraction** - Automatically extracts and processes text from PDF documents
- **Center Letter Highlighting** - Focus on the center letter of each word to improve reading speed and comprehension
- **Section Navigation** - Automatically detects document sections (Introduction, Methods, Results, etc.) for easy navigation
- **Clean Text Processing** - Removes references, citations, and formatting noise for distraction-free reading
- **Adjustable Reading Speed** - Customize your reading pace from slow to very fast (WPM control)
- **PDF Viewer** - View the original PDF alongside the speed reader for context

## Use Cases

- Reading research papers faster
- Studying academic documents efficiently
- Processing large volumes of scientific literature
- Improving reading speed with RSVP technique
- Quick paper reviews and summaries

## Quick Start

### Installation

1. Install Rust (nightly toolchain):
```bash
rustup toolchain install nightly --allow-downgrade
rustup target add wasm32-unknown-unknown
```

2. Install cargo-leptos:
```bash
cargo install cargo-leptos --locked
```

3. Install Sass (for stylesheet compilation):
```bash
npm install -g sass
```

### Running the Application

```bash
cargo leptos watch
```

Then open `http://localhost:3000` in your browser.

### Usage

1. Enter an arXiv URL (e.g., `https://arxiv.org/abs/1706.03762`) or a direct PDF URL
2. Click "Load Paper" to fetch and extract the text
3. Adjust the WPM (words per minute) to your preferred reading speed
4. Click "Play" to start speed reading
5. Use section navigation to jump between document sections

## Technology Stack

- **Rust** - High-performance systems programming language
- **Leptos** - Modern, full-stack Rust web framework
- **WebAssembly (WASM)** - Fast client-side execution
- **Actix Web** - Server-side web framework
- **PDF Extraction** - Text extraction from PDF documents

## Keywords

Speed reading, RSVP reader, academic paper reader, PDF speed reader, arXiv reader, research paper tool, rapid serial visual presentation, reading speed improvement, scientific paper reader, PDF text extraction, Rust web application, Leptos framework, academic document reader, fast reading tool

## Disclaimer

This was vibe coded. I don't care about maintaining it. Use at your own risk. If it breaks, fix it yourself or don't use it. No promises, no guarantees, no support.

## License

See LICENSE file.
