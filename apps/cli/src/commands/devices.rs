use clap::{Arg, ArgMatches, Command};
use uuid::Uuid;

use ::devices::detection::sync_connected_devices;
use ::devices::list_connected_devices;
use ::devices::repository::{BookDeviceRepository, DeviceRepository};
use ::devices::transfer::send_book_to_kindle;

use crate::commands::{AppCommand, AppContext};

pub struct Devices {}

impl Devices {
    async fn cmd_detect(ctx: AppContext) {
        use ::devices::detection::detect_kindle;

        println!("Scanning for connected devices...");

        // First show raw MTP info so we can verify what was found
        match detect_kindle().await {
            Ok(None) => {
                println!("No devices found.");
                return;
            }
            Ok(Some(ref connected)) => {
                let info = connected.mtp.device_info();
                println!(
                    "Found MTP device: {} {} (serial: {})",
                    info.manufacturer,
                    info.model,
                    connected.serial.as_deref().unwrap_or("unknown")
                );
            }
            Err(e) => {
                eprintln!("Error detecting devices: {}", e);
                return;
            }
        }

        // Register it
        match sync_connected_devices(&*ctx.device_repo).await {
            Ok(devices) => {
                for d in &devices {
                    println!("Registered: {} [{}] (id: {})", d.name, d.device_type, d.id);
                }
            }
            Err(e) => eprintln!("Error registering device: {}", e),
        }
    }

    async fn cmd_list(ctx: AppContext) {
        match ctx.device_repo.list_all().await {
            Ok(devices) if devices.is_empty() => {
                println!("No registered devices. Run `atlas devices detect` to scan.");
            }
            Ok(devices) => {
                println!("{:<38} {:<24} {:<20} {}", "ID", "Name", "Type", "Last Connected");
                println!("{}", "-".repeat(100));
                for d in &devices {
                    let last = d
                        .last_connected
                        .map(|t| t.format("%Y-%m-%d %H:%M").to_string())
                        .unwrap_or_else(|| "never".to_string());
                    println!("{:<38} {:<24} {:<20} {}", d.id, d.name, d.device_type, last);
                }
            }
            Err(e) => eprintln!("Error listing devices: {}", e),
        }
    }

    async fn cmd_info(ctx: AppContext, id: &str) {
        let uuid = match Uuid::parse_str(id) {
            Ok(u) => u,
            Err(_) => {
                eprintln!("Invalid device ID: {}", id);
                return;
            }
        };
        match ctx.device_repo.get(uuid).await {
            Ok(Some(d)) => {
                println!("ID:            {}", d.id);
                println!("Name:          {}", d.name);
                println!("Type:          {}", d.device_type);
                if let Some(s) = &d.serial_number {
                    println!("Serial:        {}", s);
                }
                if let Some(v) = d.vendor_id {
                    println!("Vendor ID:     0x{:04x}", v);
                }
                if let Some(p) = d.product_id {
                    println!("Product ID:    0x{:04x}", p);
                }
                if let Some(cap) = d.storage_capacity {
                    println!("Storage:       {} MB", cap / 1_000_000);
                }
                let last = d
                    .last_connected
                    .map(|t| t.to_string())
                    .unwrap_or_else(|| "never".to_string());
                println!("Last connected: {}", last);
                println!("Registered:    {}", d.created_at);
            }
            Ok(None) => eprintln!("Device not found: {}", id),
            Err(e) => eprintln!("Error: {}", e),
        }
    }

    async fn cmd_library(ctx: AppContext, id: &str) {
        let uuid = match Uuid::parse_str(id) {
            Ok(u) => u,
            Err(_) => {
                eprintln!("Invalid device ID: {}", id);
                return;
            }
        };
        match ctx.device_repo.list_books(uuid).await {
            Ok(entries) if entries.is_empty() => {
                println!("No books tracked on this device.");
            }
            Ok(entries) => {
                println!("{:<38} {:<12} {:<12} {}", "Book ID", "Format", "Sync Status", "Added");
                println!("{}", "-".repeat(90));
                for e in &entries {
                    println!(
                        "{:<38} {:<12} {:<12} {}",
                        e.book_id,
                        e.format
                            .as_ref()
                            .map(|f| format!("{:?}", f))
                            .unwrap_or_else(|| "unknown".to_string()),
                        format!("{:?}", e.sync_status),
                        e.added_date.format("%Y-%m-%d")
                    );
                }
            }
            Err(e) => eprintln!("Error: {}", e),
        }
    }

    async fn cmd_send(ctx: AppContext, book_id: &str, device_id: &str) {
        let book_uuid = match Uuid::parse_str(book_id) {
            Ok(u) => u,
            Err(_) => {
                eprintln!("Invalid book ID: {}", book_id);
                return;
            }
        };
        let device_uuid = match Uuid::parse_str(device_id) {
            Ok(u) => u,
            Err(_) => {
                eprintln!("Invalid device ID: {}", device_id);
                return;
            }
        };

        // Resolve the book file path
        let book = match ctx.book_service.get_book(book_uuid).await {
            Ok(Some(b)) => b,
            Ok(None) => {
                eprintln!("Book not found: {}", book_id);
                return;
            }
            Err(e) => {
                eprintln!("Error fetching book: {}", e);
                return;
            }
        };

        let file_path = match &book.metadata.file_path {
            Some(p) => p.clone(),
            None => {
                eprintln!("Book has no associated file path.");
                return;
            }
        };

        // Verify device exists
        let device = match ctx.device_repo.get(device_uuid).await {
            Ok(Some(d)) => d,
            Ok(None) => {
                eprintln!("Device not found: {}", device_id);
                return;
            }
            Err(e) => {
                eprintln!("Error fetching device: {}", e);
                return;
            }
        };

        // Find the physically connected device
        let connected_devices = match list_connected_devices().await {
            Ok(d) => d,
            Err(e) => {
                eprintln!("Error scanning for connected devices: {}", e);
                return;
            }
        };

        let connected = connected_devices
            .into_iter()
            .find(|c| c.serial.as_deref() == device.serial_number.as_deref());

        let connected = match connected {
            Some(c) => c,
            None => {
                eprintln!(
                    "Device '{}' is not currently connected. Please connect it and try again.",
                    device.name
                );
                return;
            }
        };

        // Read cover data if available
        let cover_data: Option<Vec<u8>> = book
            .metadata
            .cover_path
            .as_ref()
            .and_then(|p| std::fs::read(p).ok());

        println!(
            "Sending '{}' to {}...",
            book.title,
            device.name
        );

        match send_book_to_kindle(&connected, &file_path, cover_data.as_deref()).await {
            Ok(result) => {
                println!(
                    "Done. Wrote {} bytes to {}",
                    result.bytes_written,
                    result.destination_path.display()
                );
                if result.cover_transferred {
                    println!("Cover thumbnail transferred.");
                }
            }
            Err(e) => eprintln!("Transfer failed: {}", e),
        }
    }

    async fn cmd_remove(ctx: AppContext, id: &str) {
        let uuid = match Uuid::parse_str(id) {
            Ok(u) => u,
            Err(_) => {
                eprintln!("Invalid device ID: {}", id);
                return;
            }
        };
        match ctx.device_repo.delete(uuid).await {
            Ok(()) => println!("Device {} removed.", id),
            Err(e) => eprintln!("Error removing device: {}", e),
        }
    }
}

#[async_trait::async_trait]
impl AppCommand for Devices {
    fn command() -> Command {
        Command::new("devices")
            .about("Manage reading devices and send books to them")
            .subcommand(
                Command::new("detect")
                    .about("Scan for USB-connected devices and register them"),
            )
            .subcommand(
                Command::new("list")
                    .about("List all registered devices"),
            )
            .subcommand(
                Command::new("info")
                    .about("Show details for a specific device")
                    .arg(Arg::new("id").required(true).help("Device UUID")),
            )
            .subcommand(
                Command::new("library")
                    .about("List books tracked on a device")
                    .arg(Arg::new("id").required(true).help("Device UUID")),
            )
            .subcommand(
                Command::new("send")
                    .about("Send a book to a connected device")
                    .arg(
                        Arg::new("book")
                            .long("book")
                            .required(true)
                            .help("Book UUID"),
                    )
                    .arg(
                        Arg::new("device")
                            .long("device")
                            .required(true)
                            .help("Device UUID"),
                    ),
            )
            .subcommand(
                Command::new("remove")
                    .about("Remove a device record")
                    .arg(Arg::new("id").required(true).help("Device UUID")),
            )
    }

    async fn handle(ctx: AppContext, matches: &ArgMatches) {
        match matches.subcommand() {
            Some(("detect", _)) => Self::cmd_detect(ctx).await,
            Some(("list", _)) => Self::cmd_list(ctx).await,
            Some(("info", m)) => {
                let id = m.get_one::<String>("id").map(|s| s.as_str()).unwrap_or("");
                Self::cmd_info(ctx, id).await;
            }
            Some(("library", m)) => {
                let id = m.get_one::<String>("id").map(|s| s.as_str()).unwrap_or("");
                Self::cmd_library(ctx, id).await;
            }
            Some(("send", m)) => {
                let book_id = m.get_one::<String>("book").map(|s| s.as_str()).unwrap_or("");
                let device_id = m.get_one::<String>("device").map(|s| s.as_str()).unwrap_or("");
                Self::cmd_send(ctx, book_id, device_id).await;
            }
            Some(("remove", m)) => {
                let id = m.get_one::<String>("id").map(|s| s.as_str()).unwrap_or("");
                Self::cmd_remove(ctx, id).await;
            }
            _ => {
                println!("Usage: atlas devices <SUBCOMMAND>");
                println!("Run `atlas devices --help` for more information.");
            }
        }
    }
}
