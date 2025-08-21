# SRT FPS Converter

A fast and reliable command-line tool written in Rust for converting SRT subtitle files between different frame rates (FPS).

## 🚀 Features

- **Multi-encoding support**: Automatically handles UTF-8 and Latin-1 (ISO-8859-1) encoded files
- **Precise timing conversion**: Maintains subtitle synchronization accuracy
- **Error handling**: Robust parsing with detailed error messages
- **Cross-platform**: Works on Windows, macOS, and Linux
- **Zero dependencies**: Pure Rust implementation

## 📋 Usage

```bash
srt-fps-converter <input_file.srt> <source_fps> <target_fps>
```

### Examples

Convert from cinema frame rate to PAL:
```bash
srt-fps-converter movie_subtitles.srt 23.976 25
```

Convert from NTSC to cinema:
```bash
srt-fps-converter tv_show.srt 29.97 23.976
```

Convert from PAL to NTSC:
```bash
srt-fps-converter european_film.srt 25 29.97
```

## 🎬 Common Frame Rates

- **23.976 fps**: Cinema/Film (most movies)
- **24 fps**: Cinema/Film (some movies)
- **25 fps**: PAL (European TV standard)
- **29.97 fps**: NTSC (North American TV standard)
- **30 fps**: Some digital content

> **Note**: For cinema content, use 23.976 fps (not 24 fps) for accurate conversion.

## 🔧 Installation

### From Source

1. Make sure you have [Rust installed](https://rustup.rs/)
2. Clone this repository:
   ```bash
   git clone https://github.com/oriaj-nocrala/rust_srt_fps_converter.git
   cd rust_srt_fps_converter
   ```
3. Build the project:
   ```bash
   cargo build --release
   ```
4. The binary will be available at `target/release/srt-fps-converter`

### Running with Cargo

```bash
cargo run -- input.srt 23.976 25
```

## 📁 Output

The tool creates a new file with the converted timestamps, following this naming pattern:
```
original_filename_<source_fps>fps_to_<target_fps>fps.srt
```

For example, converting `movie.srt` from 23.976 to 25 fps creates:
```
movie_23.976fps_to_25fps.srt
```

## 🛡️ Error Handling

The tool provides clear error messages for common issues:
- Invalid file formats
- Malformed timestamps
- Encoding problems
- Invalid FPS values
- File I/O errors

## 🔍 How It Works

1. **File Reading**: Automatically detects and handles different text encodings
2. **SRT Parsing**: Parses subtitle entries with robust error handling
3. **Time Conversion**: Converts timestamps using precise millisecond calculations
4. **FPS Conversion**: Applies the conversion factor: `new_time = old_time × (source_fps / target_fps)`
5. **File Output**: Writes the converted subtitles to a new file

## 📝 SRT Format Support

This tool supports the standard SRT subtitle format:
```
1
00:00:01,000 --> 00:00:03,500
First subtitle line
Second subtitle line

2
00:00:05,000 --> 00:00:07,250
Another subtitle
```

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## 📄 License

This project is open source and available under the [MIT License](LICENSE).

## 🐛 Issues

If you encounter any problems or have feature requests, please [open an issue](https://github.com/oriaj-nocrala/rust_srt_fps_converter/issues) on GitHub.