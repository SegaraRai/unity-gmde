# global-metadata.dat extractor (unity-gmde)

A fast command-line tool for extracting global-metadata.dat files from memory dumps.

## Installation

```bash
cargo build --release
```

## Usage

### Basic Usage

```bash
# Extract metadata from a memory dump
unity-gmde memory_dump.bin

# Preview what would be extracted (dry run)
unity-gmde --dry-run memory_dump.bin

# Enable verbose logging for debugging
unity-gmde --verbose memory_dump.bin
```

### Advanced Options

```bash
# Set custom size warning threshold (50MB)
unity-gmde --max-size 52428800 memory_dump.bin

# Use smaller chunks for memory-constrained systems (16MB)
unity-gmde --chunk-size 16 memory_dump.bin

# Combine options
unity-gmde --verbose --dry-run --max-size 10000000 --chunk-size 8 memory_dump.bin
```

### Command Line Options

| Option         | Short | Default   | Description                                           |
| -------------- | ----- | --------- | ----------------------------------------------------- |
| `--dry-run`    | `-d`  | false     | Show what would be extracted without writing files    |
| `--max-size`   |       | 104857600 | Size threshold in bytes for warnings (default: 100MB) |
| `--chunk-size` |       | 32        | Chunk size for file reading in MB                     |
| `--verbose`    | `-v`  | false     | Enable verbose logging                                |
| `--help`       | `-h`  |           | Show help information                                 |

## How It Works

1. **Signature Search**: Scans the input file for Unity metadata magic bytes (`AF 1B B1 FA`)
2. **Metadata Validation**:
   - Verifies magic bytes
   - Checks version is less than 1000
   - Parses offset/size table structure
3. **Size Calculation**: Determines exact metadata file size by analyzing the internal structure
4. **Extraction**: Writes complete metadata files to the current directory

## Output Files

- First metadata: `global-metadata.dat`
- Additional metadata: `global-metadata.001.dat`, `global-metadata.002.dat`, etc.

## Technical Details

### Search Algorithm

- **Algorithm**: Boyer-Moore-Horspool for fast pattern matching
- **Optimization**: Uses lookup table for O(1) bad character shifts
- **Memory**: Chunked reading with overlap to handle signatures across chunk boundaries

### Metadata Structure

The tool validates Unity metadata files by checking:

- Magic bytes: `AF 1B B1 FA`
- Version field (little-endian, \< 1000)
- Offset/size table entries until termination conditions are met

### Performance

- **Large Files**: Efficiently processes multi-GB memory dumps
- **Memory Usage**: Configurable chunk size keeps memory usage bounded
- **Speed**: BMH algorithm provides optimal search performance for binary patterns

## License

This project is licensed under the MIT License. See the [LICENSE](LICENSE) file for details.
