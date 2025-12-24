# File Tagger

A CLI tool to tag and categorize files using custom metadata.

## Features
- Add/remove tags to files
- Search files by tags
- Export/import tag metadata

## Installation

### From Crates.io
```sh
cargo install file-tagger
```

### From Source
```sh
git clone https://github.com/yourusername/file-tagger.git
cd file-tagger
cargo build --release
```

The binary will be available at `target/release/file-tagger`.

## Usage

### Add Tags to a File
```sh
file-tagger add --file path/to/file --tags tag1,tag2,tag3
```

### Remove Tags from a File
```sh
file-tagger remove --file path/to/file --tags tag1,tag2
```

### Search Files by Tags
```sh
file-tagger search --tags tag1,tag2
```

### Export Tag Metadata
```sh
file-tagger export --output path/to/export.json
```

### Import Tag Metadata
```sh
file-tagger import --input path/to/import.json
```

## License

MIT