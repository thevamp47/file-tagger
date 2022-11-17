# file-tagger

A CLI tool to tag and categorize files using custom metadata stored in file extended attributes. Helps users organize files by adding searchable tags and metadata directly to file attributes.

## Installation

1. Ensure you have Rust installed (1.60+ recommended):
   ```sh
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. Clone this repository and build:
   ```sh
   git clone https://github.com/yourusername/file-tagger.git
   cd file-tagger
   cargo build --release
   ```

3. (Optional) Install globally:
   ```sh
   cargo install --path .
   ```

## Usage

### Add tags to a file
```sh
file-tagger add --file mydocument.pdf --tags "important,work,2023"
```

### Remove tags from a file
```sh
file-tagger remove --file mydocument.pdf --tags "work,2023"
```

### Search files by tags
```sh
file-tagger search --tags "important" --dir ~/Documents
```

### List all tags on a file
```sh
file-tagger list --file mydocument.pdf
```

### Export tag metadata
```sh
file-tagger export --file metadata.json
```

### Import tag metadata
```sh
file-tagger import --file metadata.json
```

## Features
- Add/remove tags to files using extended attributes
- Search files by tags within directories
- Export/import tag metadata for backup or transfer
- Cross-platform support (Linux/macOS initially)

## Platform Notes
- Linux: Uses xattr for extended attributes
- macOS: Uses xattr (native support)
- Windows: Limited support (may require WSL)

## License
MIT