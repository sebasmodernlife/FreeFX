fn main() {
    let devs = freefx_audio::list_audio_devices();
    println!("Default Input : {:?}", devs.default_input);
    println!("Default Output: {:?}", devs.default_output);
    println!("\n=== INPUTS ({}) ===", devs.inputs.len());
    for d in &devs.inputs {
        println!("  - {} ({} ch){}", d.name, d.channels, if d.is_default { " [DEFAULT]" } else { "" });
    }
    println!("\n=== OUTPUTS ({}) ===", devs.outputs.len());
    for d in &devs.outputs {
        println!("  - {} ({} ch){}", d.name, d.channels, if d.is_default { " [DEFAULT]" } else { "" });
    }
}
