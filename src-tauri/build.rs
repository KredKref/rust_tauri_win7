fn main() {
    tauri_build::build();
	//[cfg(target_family = "windows")] {
    //     oldwin::overwrite_subsystem(oldwin::Subsystem::Console);
    //     oldwin::inject();
    //}
}
