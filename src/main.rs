use reqwest::blocking::Client;
use serde_json::json;
use std::env;
use std::error::Error;
use std::fs;
use std::io;
use dotenv::dotenv;
use walkdir::WalkDir;

fn main() -> Result<(), Box<dyn Error>> {
    dotenv().ok();

    println!("🧠 Rust AI Project Analyzer (Multi-Language)");

    let api_key = env::var("GEMINI_API_KEY")
        .expect("API key not found in .env");

    println!("Enter project folder path:");
    let mut path = String::new();
    io::stdin().read_line(&mut path)?;
    let path = path.trim();

    let mut combined_code = String::new();

    // ✅ Allowed file extensions
    let allowed_extensions = [
        "rs", "py", "js", "ts", "java", "cpp", "c",
        "html", "css", "txt", "md"
    ];

    for entry in WalkDir::new(path)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let file_path = entry.path();

        // ❌ Skip unwanted directories
        if file_path.to_string_lossy().contains("target")
            || file_path.to_string_lossy().contains(".git")
        {
            continue;
        }

        if file_path.is_file() {
            if let Some(ext) = file_path.extension().and_then(|e| e.to_str()) {
                if allowed_extensions.contains(&ext) {
                    // ⚠️ Avoid very large files
                    if let Ok(metadata) = fs::metadata(file_path) {
                        if metadata.len() > 100_000 {
                            continue; // skip large files (>100KB)
                        }
                    }

                    if let Ok(content) = fs::read_to_string(file_path) {
                        combined_code.push_str(&format!(
                            "\n\n// FILE: {}\n{}\n",
                            file_path.display(),
                            content
                        ));
                    }
                }
            }
        }
    }

    if combined_code.is_empty() {
        println!("❌ No valid files found.");
        return Ok(());
    }

    let prompt = format!(
        "Analyze this project (multi-language) and provide:\n\
        1. Summary\n\
        2. Bugs/issues\n\
        3. Improvements\n\n{}",
        combined_code
    );

    let client = Client::new();

    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-3-flash-preview:generateContent?key={}",
        api_key
    );

    let body = json!({
        "contents": [{
            "parts": [{
                "text": prompt
            }]
        }]
    });

    let response = client
        .post(&url)
        .json(&body)
        .send()?
        .json::<serde_json::Value>()?;

    let reply = response["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .unwrap_or("No response");

    println!("\n🧠 Project Analysis:\n{}", reply);

    Ok(())
}