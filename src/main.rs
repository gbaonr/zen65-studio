// GUI app: no console window on launch. CLI flags (--probe etc.) re-attach to the parent console below.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod fx;
mod hid_client;
mod layout;
mod picker;
mod protocol;
mod theme;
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

    if let Some(pos) = args.iter().position(|a| a == "--restore") {
        let in_path = args
            .get(pos + 1)
            .ok_or_else(|| "--restore requires a file path".to_string())?;
        let text = std::fs::read_to_string(in_path).map_err(|e| e.to_string())?;
        let b: crate::protocol::KeyboardBackup =
            serde_json::from_str(&text).map_err(|e| e.to_string())?;
        client.write_function(&b.function)?;
        for (layer, slots) in b.key_layers.iter().enumerate().take(4) {
            client.write_layer(layer as u8, slots)?;
        }
        client.write_key_colors(&b.key_colors)?;
        if !b.macros.is_empty() {
            client.write_macros(&b.macros)?;
        }
        println!("Restored backup from {in_path}");
    }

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
        // Safe hardware round-trip test across all 5 categories:
        // saves original state, changes one field per test, reads back from device, and restores.
        let orig_fn = state.function.clone();
        let orig_fn3 = state.key_layers[3].clone();
        let orig_colors = state.key_colors.clone();
        let orig_macros = state.macros.clone();

        // 1. Light: mode=2 (mode 3), brightness=20%, speed=2, colorful=false, rgb=#00FF80
        let mut test_fn = orig_fn.clone();
        for z in &mut test_fn.zones {
            z.mode = 2;
            z.set_brightness_pct(20);
            z.speed = 2;
            z.colorful = false;
            z.r = 0x00;
            z.g = 0xFF;
            z.b = 0x80;
        }
        client.write_function(&test_fn)?;
        let r1 = client.read_all()?;
        assert_eq!(r1.function.zones[0], test_fn.zones[0], "light roundtrip failed");
        println!("PASS [1/5]: Light mode/brightness/speed/color write + readback");

        // 2. Other: toggle win_lock + wasd_swap + key_sensitivity=2
        let mut test_other = orig_fn.clone();
        test_other.win_lock = !orig_fn.win_lock;
        test_other.wasd_swap = !orig_fn.wasd_swap;
        test_other.key_sensitivity = 2;
        client.write_function(&test_other)?;
        let r2 = client.read_all()?;
        assert_eq!(r2.function.win_lock, test_other.win_lock, "win_lock roundtrip failed");
        assert_eq!(r2.function.wasd_swap, test_other.wasd_swap, "wasd_swap roundtrip failed");
        assert_eq!(r2.function.key_sensitivity, 2, "key_sensitivity roundtrip failed");
        client.write_function(&orig_fn)?;
        let r2_rest = client.read_all()?;
        assert_eq!(r2_rest.function.to_bytes(), orig_fn.to_bytes(), "function restore failed");
        println!("PASS [2/5]: Other settings write + readback + restore");

        // 3. Per-key custom RGB (0x23): set LED 0 (Esc) to #123456 -> readback -> restore
        let mut test_colors = orig_colors.clone();
        test_colors[0] = [0x12, 0x34, 0x56];
        client.write_key_colors(&test_colors)?;
        let r3 = client.read_all()?;
        assert_eq!(r3.key_colors[0], [0x12, 0x34, 0x56], "key_colors roundtrip failed");
        client.write_key_colors(&orig_colors)?;
        let r3_rest = client.read_all()?;
        assert_eq!(r3_rest.key_colors, orig_colors, "key_colors restore failed");
        println!("PASS [3/5]: Custom RGB (0x23) write + readback + restore");

        // 4. Keys FN3 slot 0 (Esc -> A -> readback -> restore)
        let mut test_fn3 = orig_fn3.clone();
        test_fn3[0] = [0x10, 0x00, 0x04];
        client.write_layer(3, &test_fn3)?;
        let r4 = client.read_all()?;
        assert_eq!(r4.key_layers[3][0], [0x10, 0x00, 0x04], "FN3 key write failed");
        client.write_layer(3, &orig_fn3)?;
        let r4_rest = client.read_all()?;
        assert_eq!(r4_rest.key_layers[3], orig_fn3, "FN3 restore failed");
        println!("PASS [4/5]: KeyMatrix FN3 write + readback + restore");

        // 5. Macro (0x2D): write 1 macro (tap A) -> readback -> restore
        let test_macros = vec![crate::protocol::MacroItem {
            name: "M0".into(),
            actions: vec![
                crate::protocol::MacroAction { delay_ms: 20, is_press: true, action_type: 0, hid_usage: 0x04 },
                crate::protocol::MacroAction { delay_ms: 20, is_press: false, action_type: 0, hid_usage: 0x04 },
            ],
        }];
        client.write_macros(&test_macros)?;
        let r5 = client.read_all()?;
        assert_eq!(r5.macros, test_macros, "macro roundtrip failed");
        client.write_macros(&orig_macros)?;
        let r5_rest = client.read_all()?;
        assert_eq!(r5_rest.macros, orig_macros, "macro restore failed");
        println!("PASS [5/5]: Macro (0x2D) write + readback + restore");
    }

    Ok(())
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    #[cfg(windows)]
    {
        // ponytail: raw FFI instead of a crate; lets --probe print into the terminal that launched us
        extern "system" {
            fn AttachConsole(process_id: u32) -> i32;
        }
        unsafe { AttachConsole(0xFFFF_FFFF) }; // ATTACH_PARENT_PROCESS
    }
    if args
        .iter()
        .any(|a| a == "--probe" || a == "--backup" || a == "--self-test" || a == "--restore")
    {
        if let Err(e) = run_cli_probe(&args) {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
        return Ok(());
    }

    let snap_dir = args
        .iter()
        .position(|a| a == "--snap-dir")
        .and_then(|i| args.get(i + 1))
        .map(std::path::PathBuf::from);

    let icon = image::load_from_memory(include_bytes!("../assets/logo-256.png")).ok().map(|i| {
        let i = i.to_rgba8();
        eframe::egui::IconData { width: i.width(), height: i.height(), rgba: i.into_raw() }
    });
    let mut viewport = eframe::egui::ViewportBuilder::default();
    if let Some(icon) = icon {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport: viewport
            .with_inner_size([1120.0, 900.0])
            .with_min_inner_size([960.0, 700.0])
            .with_title("Zen65 Studio"),
        ..Default::default()
    };
    eframe::run_native(
        "Zen65 Studio",
        options,
        Box::new(move |cc| Ok(Box::new(ui::Zen65StudioApp::new(cc, snap_dir)))),
    )
}
