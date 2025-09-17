// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::error::Error;
use utils::signaling_message::SignalingMessage;
use tauri::utils as tauri_utils;
use crate::connection_manager::start_screen_streaming;
use crate::screen_preview::{get_available_screen, get_screen_count};
use crate::webrtc_connection::WebRtcConnection;

mod connection_manager;

mod webrtc_connection;
mod thread_command;
mod vp8_encoder;
mod screen_preview;
mod input_listener;

// Learn more about Tauri commands at https://v1.tauri.app/v1/guides/features/command
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tokio::main]
async fn main() -> Result<(), String> {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            greet,
            get_screen_count,
            get_available_screen,
            start_screen_streaming,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");

    Ok(())
}

