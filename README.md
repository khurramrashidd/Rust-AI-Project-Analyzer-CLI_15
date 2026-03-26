# 🦀 Rust AI Project Analyzer CLI

A powerful **Command Line AI Tool written in Rust** that analyzes entire project folders and provides insights using the **Google Gemini API (gemini-3-flash-preview model)**.

This tool scans multiple file types across a project and generates a comprehensive report including summary, issues, and improvement suggestions.

This project is part of my **Rust learning journey (Day 15 Project)**.

---

## 🚀 Features

* Analyze entire project folders (not limited to Rust)
* Supports multiple file types:
  - `.rs`, `.py`, `.js`, `.ts`, `.java`, `.cpp`, `.c`
  - `.html`, `.css`, `.txt`, `.md`
* Automatically skips:
  - `target/`, `.git/` directories
  - Large files (>100KB)
* Provides:
  - 🧠 Project Summary
  - 🐞 Bugs / Issues
  - 🚀 Improvement Suggestions
* Uses **Gemini 3 Flash Preview model**
* Secure API key handling using `.env`
* Lightweight and fast CLI tool

---

## 🛠 Built With

* **Rust**
* `reqwest` (HTTP requests)
* `serde_json`
* `dotenv` (environment variables)
* `walkdir` (directory traversal)
* Google Gemini API

---

## 📂 Project Structure

```text
ai_project_analyzer_15/
│
├── src/
│   └── main.rs
├── Cargo.toml
├── Cargo.lock
│
├── .gitignore
├── .env          # (not pushed)
├── .env.example  # (shared safely)
```

---

## ⚙️ Installation

### 1. Clone the repository

```bash
git clone https://github.com/yourusername/rust-ai-project-analyzer.git
```

### 2. Navigate into the folder

```bash
cd rust-ai-project-analyzer
```

### 3. Build the project

```bash
cargo build
```

---

## 🔑 Setup API Key

Create a `.env` file in the root directory:

```env
GEMINI_API_KEY=your_actual_api_key_here
```

⚠️ Do NOT commit this file.

---

## ▶️ Usage

Run the program:

```bash
cargo run
```

Enter the full project folder path when prompted:

```
D:\Projects\MyApp
```

---

## 📸 Example

```
Enter project path:
D:\Projects\MyApp

Project Analysis:
- Summary: This project implements...
- Issues: Missing error handling...
- Improvements: Use modular structure...
```

---

## 🧠 Concepts Practiced

* Directory traversal using `walkdir`
* Multi-file processing
* Multi-language code analysis
* AI integration with Rust
* Secure environment variable handling
* CLI tool design

---

## 🔐 Security Best Practices

* API keys stored in `.env`
* `.env` excluded via `.gitignore`
* `.env.example` provided for safe sharing

---

## 🔮 Future Improvements

* Add CLI arguments (`--path`, `--lang`)
* Export report to file
* Add project metrics (LOC, complexity)
* Support more file types
* Add interactive mode

---

## 📜 License

This project is open source and available under the **MIT License**.

---

## 👨‍💻 Author

**Khurram Rashid**  
B.Tech Computer Science Engineering  
Amity University Mumbai