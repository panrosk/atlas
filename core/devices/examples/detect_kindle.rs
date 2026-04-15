use mtp_rs::mtp::MtpDevice;

#[tokio::main]
async fn main() {
    println!("=== Kindle Documents Browser ===\n");
    
    match MtpDevice::open_first().await {
        Ok(device) => {
            let info = device.device_info();
            println!("Device: {} {}\n", info.manufacturer, info.model);
            
            match device.storages().await {
                Ok(storages) => {
                    for storage in &storages {
                        let sinfo = storage.info();
                        println!("Storage: {} ({:.1} GB free)", 
                            sinfo.description, 
                            sinfo.free_space_bytes as f64 / 1_073_741_824.0
                        );
                        
                        // Find documents folder
                        match storage.list_objects(None).await {
                            Ok(root) => {
                                let docs_folder = root.iter().find(|o| o.is_folder() && o.filename == "documents");
                                
                                if let Some(docs) = docs_folder {
                                    println!("\n/documents/ contents:\n");
                                    match storage.list_objects(Some(docs.handle)).await {
                                        Ok(files) => {
                                            let mut sorted: Vec<_> = files.iter().collect();
                                            sorted.sort_by(|a, b| a.filename.cmp(&b.filename));
                                            
                                            for obj in sorted {
                                                if obj.is_folder() {
                                                    println!("  [DIR]  {}", obj.filename);
                                                } else {
                                                    println!("         {} ({})", obj.filename, format_size(obj.size));
                                                }
                                            }
                                            println!("\n  {} items total", files.len());
                                        }
                                        Err(e) => println!("  Error: {:?}", e),
                                    }
                                }
                            }
                            Err(e) => println!("Error: {:?}", e),
                        }
                    }
                }
                Err(e) => println!("Error: {:?}", e),
            }
        }
        Err(e) => {
            println!("No device: {:?}", e);
            println!("\nQuit the Kindle app first: killall Kindle");
        }
    }
}

fn format_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{} B", bytes)
    } else if bytes < 1024 * 1024 {
        format!("{:.0} KB", bytes as f64 / 1024.0)
    } else if bytes < 1024 * 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / 1_048_576.0)
    } else {
        format!("{:.1} GB", bytes as f64 / 1_073_741_824.0)
    }
}
