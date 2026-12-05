mod hid_client;
mod layout;
mod protocol;
mod ui;

use hid_client::Zen65Client;

fn run_cli_probe(args: &[String]) -> Result<(), String> {
    let mut client = Zen65Client::connect()?;
    let state = client.read_all()?;
    println!(
        "Connected: {} | VID=0x{:04X} PID=0x{:04X} FW=0x{:04X}",
        state.product_name, state.basic_info.vid, state.basic_info.pid, state.basic_info.fw_rev
    );
    let z0 = state.function.zones[0];
    println!(
        "Zone0: mode={} bright={} ({}%) speed={} colorful={} rgb=#{:02X}{:02X}{:02X}",
        z0.mode,
        z0.brightness,
        z0.brightness_pct(),
        z0.speed,
        z0.colorful,
        z0.r,
        z0.g,
        z0.b
    );
    println!(
        "Other: nkro={} mac={} win_lock={} wasd={} sens={} sleep1={}s sleep2={}s",
        state.function.anti_ghosting,
        state.function.mac_mode,
        state.function.win_lock,
        state.function.wasd_swap,
        state.function.key_sensitivity,
        state.function.stage1_sleep_sec,
        state.function.stage2_sleep_sec
    );

    if let Some(pos) = args.iter().position(|a| a == "--backup") {
        let out_path = args
            .get(pos + 1)
            .ok_or_else(|| "--backup requires a file path".to_string())?;
        let backup = Zen65Client::build_backup(&state);
        let json = serde_json::to_string_pretty(&backup).map_err(|e| e.to_string())?;
        std::fs::write(out_path, json).map_err(|e| e.to_string())?;
        println!("Saved backup to {out_path}");
    }

    if args.iter().any(|a| a == "--self-test") {
        // Safe hardware round-trip test: saves original state, tests changing one field
        // on Zone0 & FN3 Esc, verifies read-back matches, and immediately restores original.
        let orig_fn = state.function.clone();
        let orig_fn3 = state.key_layers[3].clone();

        // 1. Test lighting brightness change (20% -> read back -> restore)
        let mut test_fn = orig_fn.clone();
        test_fn.zones[0].set_brightness_pct(20);
        client.write_function(&test_fn)?;
        let read1 = client.read_all()?;
        assert_eq!(read1.function.zones[0].brightness_pct(), 20, "brightness roundtrip failed");

        // Restore lighting immediately
        client.write_function(&orig_fn)?;
        let read2 = client.read_all()?;
        assert_eq!(read2.function.to_bytes(), orig_fn.to_bytes(), "function restore failed");
        println!("PASS: Function/Light write + verify + restore");

        // 2. Test FN3 slot 0 (Esc -> A -> read back -> restore)
        let mut test_fn3 = orig_fn3.clone();
        test_fn3[0] = [0x10, 0x00, 0x04]; // A
        client.write_layer(3, &test_fn3)?;
        let read3 = client.read_all()?;
        assert_eq!(read3.key_layers[3][0], [0x10, 0x00, 0x04], "FN3 key write failed");

        // Restore FN3 immediately
        client.write_layer(3, &orig_fn3)?;
        let read4 = client.read_all()?;
        assert_eq!(read4.key_layers[3], orig_fn3, "FN3 restore failed");
        println!("PASS: KeyMatrix FN3 write + verify + restore");
    }

    Ok(())
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--probe" || a == "--backup" || a == "--self-test") {
        if let Err(e) = run_cli_probe(&args) {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
        return Ok(());
    }

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1040.0, 740.0])
            .with_min_inner_size([900.0, 640.0])
            .with_title("Zen65 Studio"),
        ..Default::default()
    };
    eframe::run_native(
        "Zen65 Studio",
        options,
        Box::new(|cc| Ok(Box::new(ui::Zen65StudioApp::new(cc)))),
    )
}
