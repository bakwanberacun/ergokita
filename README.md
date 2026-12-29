# ErgoKita

ErgoKita is a Rust-based ergonomic assessment toolkit that combines a desktop application with a command-line interface. It provides posture and angle analysis, established workplace ergonomics methods, local data storage, and report export capabilities.

> **AI-assisted project:** ErgoKita was developed with the assistance of AI for design, coding, and documentation support.

## Screenshots

<p align="center">
  <img src=".github/workflows/Screenshot%20From%202026-12-29%2014-39-24.png" alt="ErgoKita desktop application screenshot" width="48%">
  <img src=".github/workflows/Screenshot%20From%202026-12-29%2014-39-58.png" alt="ErgoKita ergonomic assessment screenshot" width="48%">
</p>

## Features

### Desktop application

- A native graphical interface built with `egui` and `eframe`
- Image-based posture analysis and ergonomic angle measurement
- Interactive posture diagrams
- Local assessment history and data storage
- CSV and PDF report output
- English and Indonesian interface text

### Assessment methods

ErgoKita includes implementations of commonly used occupational ergonomics screening methods:

- **RULA** - Rapid Upper Limb Assessment
- **REBA** - Rapid Entire Body Assessment
- **OWAS** - Ovako Working Posture Analysis System
- **NIOSH lifting equation** - single-task and composite lifting assessment
- **Strain Index** - repetitive hand and wrist task assessment
- **OSHA noise assessment** - time-weighted average and noise dose calculation
- **WBGT** - indoor and outdoor heat stress screening

### Command-line interface

The CLI can run each supported method from a JSON input file and is useful for automation, scripting, and verification.

## Safety notice

ErgoKita is a screening and educational tool. Its results do not replace the judgment of a certified ergonomics professional, occupational health practitioner, or physician. Workplace decisions should consider local regulations, workplace observations, measurement quality, and professional review.

## Prerequisites

- Rust stable toolchain
- Cargo
- A desktop environment for the graphical application

On Debian or Ubuntu, the Linux desktop build may require:

```bash
sudo apt-get update
sudo apt-get install -y \\
  libxcb-render0-dev \\
  libxcb-shape0-dev \\
  libxcb-xfixes0-dev \\
  libxkbcommon-dev \\
  libssl-dev \\
  libgtk-3-dev
```

## Getting started

Clone the repository:

```bash
git clone https://github.com/bakwanberacun/ergokita.git
cd ergokita
```

Build the workspace:

```bash
cargo build
```

Run the desktop application:

```bash
cargo run -p ergo-app
```

Run the CLI verification demo:

```bash
cargo run -p ergo-cli -- --verify-golden
```

Running `ergo-cli` without arguments also executes the verification demo.

## CLI usage

Build or run the CLI with:

```bash
cargo run -p ergo-cli -- <method> <input.json>
```

Supported methods:

```text
rula
reba
owas
niosh
niosh-cli
strain
noise
wbgt
```

For example:

```bash
cargo run -p ergo-cli -- rula input/rula.json
cargo run -p ergo-cli -- reba input/reba.json
cargo run -p ergo-cli -- niosh input/niosh.json
```

### RULA JSON example

```json
{
  "upper_arm": 3,
  "lower_arm": 2,
  "wrist": 3,
  "wrist_twist": 1,
  "neck": 3,
  "trunk": 3,
  "legs": 1,
  "muscle_a": 1,
  "load_a": 0,
  "muscle_b": 1,
  "load_b": 0
}
```

The CLI returns formatted JSON for data-driven method inputs and prints ErgoKita's screening disclaimer after each assessment.

## Building release binaries

Build the desktop application in release mode:

```bash
cargo build --release -p ergo-app
```

The generated executables are located in:

- `target/release/ergo-app.exe` on Windows
- `target/release/ergo-app` on Linux

The repository also includes a GitHub Actions workflow that builds Windows and Linux desktop binaries when a `v*` tag is pushed or the workflow is started manually.

## Instalasi & Keamanan (Windows / Linux)

Binary rilis Windows dan Linux dibuat otomatis oleh GitHub Actions. Unduh binary serta `SHA256SUMS.txt` dari bagian **Releases** di GitHub.

Untuk memverifikasi integritas file, tempatkan binary sesuai struktur folder yang tercantum di `SHA256SUMS.txt` (`ErgoKita-Windows-x64/ergo-app.exe` dan `ErgoKita-Linux-x64/ergo-app`) di folder yang sama dengan file checksum, lalu jalankan:

```bash
sha256sum -c SHA256SUMS.txt
```

Pastikan hasil verifikasi menunjukkan `OK` untuk setiap file. Checksum membantu memastikan file yang diunduh cocok dengan manifest rilis, tetapi bukan bukti bahwa program bebas dari malware.

Di Windows, peringatan Smart App Control atau Microsoft Defender dapat muncul karena binary belum ditandatangani dengan sertifikat code-signing berbayar. Untuk pemeriksaan tambahan, Anda dapat memindai binary melalui [VirusTotal](https://www.virustotal.com/) atau membangun binary sendiri dari source code:

```bash
cargo build --release -p ergo-app
```

## Testing

Run all workspace tests:

```bash
cargo test --workspace
```

For property-based tests, ensure the workspace dependencies are available and run the same command again if generated test data changes.

## Project structure

```text
ergokita/
├── crates/
│   ├── ergo-app/       # egui/eframe desktop UI
│   ├── ergo-cli/       # command-line interface
│   ├── ergo-core/      # shared types, geometry, and validation
│   ├── ergo-methods/   # RULA, REBA, OWAS, NIOSH, and other methods
│   ├── ergo-report/    # CSV and PDF report generation
│   ├── ergo-storage/   # SQLite-backed local storage
│   └── ergo-vision/    # image-based angle analysis support
├── .github/workflows/  # automated binary builds
├── Cargo.toml          # Rust workspace configuration
└── README.md
```

## Technology

- Rust 2021 edition
- `egui` / `eframe` for the desktop UI
- `serde` / `serde_json` for structured data
- `rusqlite` for local SQLite storage
- `printpdf` and `csv` for reporting
- `image` and `rfd` for image and file operations

## Contributing

Contributions are welcome. Before submitting a change:

1. Create a focused branch for this change.
2. Run `cargo fmt --all`.
3. Run `cargo test --workspace`.
4. Describe the motivation and validation steps in the pull request.

Please keep ergonomics formulas, validation rules, and disclaimers accurate and cite relevant standards or source material when introducing a method or changing an existing calculation.

## License

The workspace configuration declares ErgoKita as licensed under either the MIT License or the Apache License 2.0, at your option.

Repository: https://github.com/bakwanberacun/ergokita
