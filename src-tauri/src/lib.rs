use screenshots::Screen;
use std::time::{SystemTime, UNIX_EPOCH};
use std::fs; // Tambahkan ini untuk membuat folder
use open;

#[tauri::command]
fn capture_screenshot() -> String {
    // 1. Ambil semua layar
    let screens = Screen::all().expect("Gagal mendapatkan info layar");
    let screen = screens.get(0).expect("Tidak ada layar ditemukan"); 
    
    // 2. Ambil gambar
    let screenshot_image = screen.capture().expect("Gagal mengambil gambar");

    // 3. Pastikan folder tujuan ada (Penting!)
    let dir_path = "/tmp/screenshot";
    fs::create_dir_all(dir_path).expect("Gagal membuat direktori");

    // 4. Tentukan nama file
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    
    let file_path = format!("{}/screenshot_{}.png", dir_path, timestamp);
    
    // 5. SIMPAN DULU (Paling Penting!)
    screenshot_image.save(&file_path).expect("Gagal menyimpan file");

    // 6. BARU BUKA (Setelah file dipastikan ada di disk)
    // Kita gunakan .ok() agar jika gagal buka, aplikasi tidak crash
    let _ = open::that(&file_path);

    format!("Berhasil! Tersimpan di: {}", file_path)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![capture_screenshot])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}