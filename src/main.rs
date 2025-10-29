use regex::Regex;
use std::{
    fs,
    io::{self, BufRead},
    path::PathBuf,
};
use tokio::{fs::File, io::AsyncWriteExt};
use zip::ZipArchive;

use reqwest::Client;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();

    // Get WoW AddOns path
    let addons_path = get_wow_path().unwrap_or_else(|| {
        PathBuf::from(r"C:\Program Files (x86)\World of Warcraft\_retail_\Interface\AddOns")
    });

    let toc_path = addons_path.join("ElvUI").join("ElvUI_Mainline.toc");

    // Fetch web and local versions concurrently
    let web_content = client
        .get("https://api.tukui.org/v1/addon/elvui")
        .send()
        .await?
        .text()
        .await?;

    let web_version = get_web_version(&web_content);
    let local_version = get_local_version(&toc_path);

    println!("Website Version: {web_version}");
    println!("Installed Version: {local_version}");

    if web_version == "none" || local_version == "none" {
        println!("Error checking versions.");
        return Ok(());
    }

    if web_version == local_version {
        println!("Matched Versions — ElvUI is up to date!");
        return Ok(());
    }

    // Get download link
    let zip_url = get_zip_url(&web_content);
    if zip_url == "none" {
        println!("Could not find download URL.");
        return Ok(());
    }

    // Remove old folders before extracting
    for folder in ["ElvUI", "ElvUI_Libraries", "ElvUI_Options"] {
        let path = addons_path.join(folder);
        if path.exists() {
            println!("Deleting {folder}...");
            if let Err(e) = fs::remove_dir_all(&path) {
                eprintln!("Failed to delete {folder}: {e}");
            }
        }
    }

    println!("Downloading and extracting new version...");

    let zip_bytes = client.get(&zip_url).send().await?.bytes().await?;
    let mut zip_cursor = std::io::Cursor::new(zip_bytes);
    let mut archive = ZipArchive::new(&mut zip_cursor)?;

    archive.extract(&addons_path)?;

    println!("✅ ElvUI updated successfully!");
    Ok(())
}

fn get_web_version(response_body: &str) -> String {
    let re = Regex::new(r#""version"\s*:\s*"([\d\.]+)""#).unwrap();
    re.captures(response_body)
        .and_then(|cap| cap.get(1))
        .map(|m| m.as_str().to_string())
        .unwrap_or_else(|| "none".into())
}

fn get_zip_url(response_body: &str) -> String {
    let re = Regex::new(r#""url"\s*:\s*"([^"]+)""#).unwrap();
    re.captures(response_body)
        .and_then(|cap| cap.get(1))
        .map(|m| m.as_str().to_string())
        .unwrap_or_else(|| "none".into())
}

fn get_local_version(toc_path: &PathBuf) -> String {
    if !toc_path.exists() {
        println!("TOC file not found at {:?}", toc_path);
        return "none".into();
    }

    let file = fs::File::open(toc_path);
    if let Ok(file) = file {
        let reader = io::BufReader::new(file);
        for line in reader.lines().flatten() {
            if line.starts_with("## Version:") {
                return line.replace("## Version: v", "").trim().to_string();
            }
        }
    }
    "none".into()
}

fn get_wow_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        use winreg::RegKey;
        use winreg::enums::*;

        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey("SOFTWARE\\WOW6432Node\\Blizzard Entertainment\\World of Warcraft")
            .ok()?;

        if let Ok(install_path) = hklm.get_value::<String, _>("InstallPath") {
            let mut path = PathBuf::from(install_path);

            // Avoid duplicate "_retail_"
            if !path.to_string_lossy().contains("_retail_") {
                path = path.join("_retail_");
            }

            path = path.join("Interface").join("AddOns");
            return Some(path);
        }
    }

    // fallback for non-Windows or registry not found
    Some(PathBuf::from(
        r"C:\Program Files (x86)\World of Warcraft\_retail_\Interface\AddOns",
    ))
}
