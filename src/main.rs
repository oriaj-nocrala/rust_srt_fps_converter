use std::env;
use std::fs;
use std::io::Write;
use std::process;

#[derive(Debug, Clone)]
struct Timestamp {
    hours: u32,
    minutes: u32,
    seconds: u32,
    milliseconds: u32,
}

impl Timestamp {
    fn from_str(s: &str) -> Result<Self, &'static str> {
        let parts: Vec<&str> = s.split(&[':',','][..]).collect();
        if parts.len() != 4 {
            return Err("Formato de timestamp inválido");
        }
        
        Ok(Timestamp {
            hours: parts[0].parse().map_err(|_| "Error parseando horas")?,
            minutes: parts[1].parse().map_err(|_| "Error parseando minutos")?,
            seconds: parts[2].parse().map_err(|_| "Error parseando segundos")?,
            milliseconds: parts[3].parse().map_err(|_| "Error parseando milisegundos")?,
        })
    }
    
    fn to_milliseconds(&self) -> u64 {
        (self.hours as u64 * 3600 + self.minutes as u64 * 60 + self.seconds as u64) * 1000 + self.milliseconds as u64
    }
    
    fn from_milliseconds(ms: u64) -> Self {
        let hours = ms / (3600 * 1000);
        let remaining = ms % (3600 * 1000);
        let minutes = remaining / (60 * 1000);
        let remaining = remaining % (60 * 1000);
        let seconds = remaining / 1000;
        let milliseconds = remaining % 1000;
        
        Timestamp {
            hours: hours as u32,
            minutes: minutes as u32,
            seconds: seconds as u32,
            milliseconds: milliseconds as u32,
        }
    }
    
    fn convert_fps(&self, source_fps: f64, target_fps: f64) -> Self {
        let ms = self.to_milliseconds();
        let conversion_factor = source_fps / target_fps;
        let new_ms = (ms as f64 * conversion_factor).round() as u64;
        Self::from_milliseconds(new_ms)
    }
}

impl std::fmt::Display for Timestamp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:02}:{:02}:{:02},{:03}", 
               self.hours, self.minutes, self.seconds, self.milliseconds)
    }
}

#[derive(Debug)]
struct SubtitleEntry {
    number: u32,
    start_time: Timestamp,
    end_time: Timestamp,
    text: Vec<String>,
}

impl SubtitleEntry {
    fn convert_fps(&mut self, source_fps: f64, target_fps: f64) {
        self.start_time = self.start_time.convert_fps(source_fps, target_fps);
        self.end_time = self.end_time.convert_fps(source_fps, target_fps);
    }
}

impl std::fmt::Display for SubtitleEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "{}", self.number)?;
        writeln!(f, "{} --> {}", self.start_time, self.end_time)?;
        if self.text.is_empty() {
            writeln!(f)?; // Línea vacía para subtítulos sin texto
        } else {
            for line in &self.text {
                writeln!(f, "{}", line)?;
            }
        }
        writeln!(f)
    }
}

fn parse_srt_file(content: &str) -> Result<Vec<SubtitleEntry>, String> {
    let mut entries = Vec::new();
    
    // Normalizar saltos de línea y dividir por bloques
    let normalized_content = content.replace("\r\n", "\n").replace("\r", "\n");
    let blocks: Vec<&str> = normalized_content.split("\n\n").collect();
    
    for block in blocks {
        let block = block.trim();
        if block.is_empty() {
            continue;
        }
        
        let lines: Vec<&str> = block.lines().collect();
        if lines.len() < 2 {
            continue;
        }
        
        let number: u32 = lines[0].trim().parse()
            .map_err(|_| format!("Error parseando número de subtítulo: {}", lines[0]))?;
        
        let time_line = lines[1];
        let time_parts: Vec<&str> = time_line.split(" --> ").collect();
        if time_parts.len() != 2 {
            return Err(format!("Formato de tiempo inválido: {}", time_line));
        }
        
        let start_time = Timestamp::from_str(time_parts[0].trim())
            .map_err(|e| format!("Error en tiempo de inicio: {}", e))?;
        let end_time = Timestamp::from_str(time_parts[1].trim())
            .map_err(|e| format!("Error en tiempo de fin: {}", e))?;
        
        // Recoger todas las líneas de texto, incluso las vacías
        let text: Vec<String> = if lines.len() > 2 {
            lines[2..].iter().map(|s| s.to_string()).collect()
        } else {
            vec![] // Sin texto (subtítulo vacío)
        };
        
        entries.push(SubtitleEntry {
            number,
            start_time,
            end_time,
            text,
        });
    }
    
    Ok(entries)
}

fn read_file_with_encoding(filename: &str) -> Result<String, Box<dyn std::error::Error>> {
    let bytes = fs::read(filename)?;
    
    // Intentar UTF-8 primero
    match String::from_utf8(bytes.clone()) {
        Ok(content) => Ok(content),
        Err(_) => {
            // Si UTF-8 falla, intentar con Latin-1 (ISO-8859-1)
            let content = bytes.iter()
                .map(|&b| b as char)
                .collect::<String>();
            Ok(content)
        }
    }
}

fn print_usage() {
    println!("Uso: {} <archivo.srt> <fps_origen> <fps_destino>", 
             env::args().next().unwrap_or_else(|| "srt_converter".to_string()));
    println!("Ejemplo: {} subtitulos.srt 23.976 25", 
             env::args().next().unwrap_or_else(|| "srt_converter".to_string()));
    println!("Nota: Para película de cine usa 23.976 fps (no 24)");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 4 {
        eprintln!("Error: Número incorrecto de argumentos");
        print_usage();
        process::exit(1);
    }
    
    let filename = &args[1];
    let source_fps: f64 = match args[2].parse() {
        Ok(fps) => fps,
        Err(_) => {
            eprintln!("Error: FPS de origen debe ser un número válido");
            process::exit(1);
        }
    };
    
    let target_fps: f64 = match args[3].parse() {
        Ok(fps) => fps,
        Err(_) => {
            eprintln!("Error: FPS de destino debe ser un número válido");
            process::exit(1);
        }
    };
    
    if source_fps <= 0.0 || target_fps <= 0.0 {
        eprintln!("Error: Los FPS deben ser números positivos");
        process::exit(1);
    }
    
    // Leer el archivo SRT con manejo de encoding
    let content = match read_file_with_encoding(filename) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("Error leyendo el archivo '{}': {}", filename, e);
            process::exit(1);
        }
    };
    
    // Parsear los subtítulos
    let mut entries = match parse_srt_file(&content) {
        Ok(entries) => entries,
        Err(e) => {
            eprintln!("Error parseando el archivo SRT: {}", e);
            process::exit(1);
        }
    };
    
    // Convertir los FPS
    for entry in &mut entries {
        entry.convert_fps(source_fps, target_fps);
    }
    
    // Generar nombre del archivo de salida
    let output_filename = if filename.ends_with(".srt") {
        format!("{}_{}fps_to_{}fps.srt", 
                &filename[..filename.len()-4], 
                source_fps, 
                target_fps)
    } else {
        format!("{}_{}fps_to_{}fps.srt", 
                filename, 
                source_fps, 
                target_fps)
    };
    
    // Escribir el archivo de salida
    match fs::File::create(&output_filename) {
        Ok(mut file) => {
            for entry in &entries {
                if let Err(e) = write!(file, "{}", entry) {
                    eprintln!("Error escribiendo al archivo: {}", e);
                    process::exit(1);
                }
            }
            println!("Conversión completada exitosamente!");
            println!("Archivo original: {} ({} fps)", filename, source_fps);
            println!("Archivo convertido: {} ({} fps)", output_filename, target_fps);
            println!("Subtítulos procesados: {}", entries.len());
        },
        Err(e) => {
            eprintln!("Error creando el archivo de salida '{}': {}", output_filename, e);
            process::exit(1);
        }
    }
}
