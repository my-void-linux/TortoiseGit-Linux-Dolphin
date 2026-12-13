use crate::config::{Action, Config};
use crate::migration::{load_config, save_config, validate_config, get_schema_string, get_config_dir};
use std::cell::RefCell;
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};
use std::ptr;

thread_local! {
    static LAST_ERROR: RefCell<String> = RefCell::new(String::new());
}

fn set_last_error(msg: String) {
    LAST_ERROR.with(|e| *e.borrow_mut() = msg);
}

/// Opaque handle for Config
pub struct ConfigHandle {
    config: Config,
}

/// Convert Rust string to C string (caller must free with `togit_config_free_string`)
fn to_c_string(s: String) -> *mut c_char {
    match CString::new(s) {
        Ok(c_str) => c_str.into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

/// Free a C string returned by this library
#[no_mangle]
pub unsafe extern "C" fn togit_config_free_string(s: *mut c_char) {
    if !s.is_null() {
        let _ = CString::from_raw(s);
    }
}

/// Load configuration from default location (~/.config/togit.ai/config.json)
/// Returns opaque handle, or NULL on error
#[no_mangle]
pub extern "C" fn togit_config_load() -> *mut ConfigHandle {
    match load_config() {
        Ok(config) => {
            set_last_error(String::new());
            Box::into_raw(Box::new(ConfigHandle { config }))
        }
        Err(e) => {
            set_last_error(format!("{:?}", e));
            eprintln!("togit_config_load error: {}", e);
            ptr::null_mut()
        }
    }
}

/// Last load error message (caller must free with togit_config_free_string); NULL if none
#[no_mangle]
pub extern "C" fn togit_config_last_error() -> *mut c_char {
    LAST_ERROR.with(|e| {
        let msg = e.borrow();
        if msg.is_empty() {
            ptr::null_mut()
        } else {
            to_c_string(msg.clone())
        }
    })
}

/// Load configuration from specific path
#[no_mangle]
pub extern "C" fn togit_config_load_path(path: *const c_char) -> *mut ConfigHandle {
    let path_str = unsafe {
        if path.is_null() {
            return ptr::null_mut();
        }
        match CStr::from_ptr(path).to_str() {
            Ok(s) => s,
            Err(_) => return ptr::null_mut(),
        }
    };

    // For now, just use default load (could extend to load from specific path)
    togit_config_load()
}

/// Free config handle
#[no_mangle]
pub unsafe extern "C" fn togit_config_free(handle: *mut ConfigHandle) {
    if !handle.is_null() {
        let _ = Box::from_raw(handle);
    }
}

/// Get menu style: 0 = flat, 1 = categorized
#[no_mangle]
pub extern "C" fn togit_config_get_menu_style(handle: *mut ConfigHandle) -> c_int {
    if handle.is_null() {
        return -1;
    }
    let handle = unsafe { &*handle };
    match handle.config.menu_style {
        crate::config::MenuStyle::Flat => 0,
        crate::config::MenuStyle::Categorized => 1,
    }
}

/// Get group name (returns C string, caller must free with togit_config_free_string)
/// Returns NULL if no group name is set
#[no_mangle]
pub extern "C" fn togit_config_get_group_name(handle: *mut ConfigHandle) -> *mut c_char {
    if handle.is_null() {
        return ptr::null_mut();
    }
    let handle = unsafe { &*handle };
    match &handle.config.group_name {
        Some(name) if !name.is_empty() => to_c_string(name.clone()),
        _ => ptr::null_mut(),
    }
}

/// Get tool path by registry key name (returns C string, caller must free with togit_config_free_string)
/// key: tool name as in config.json toolPaths.<key> (e.g. "revisiongraph", "diff", "mytool")
/// Returns NULL if the key is absent or empty in toolPaths
#[no_mangle]
pub extern "C" fn togit_config_get_tool_path_by_name(handle: *mut ConfigHandle, key: *const c_char) -> *mut c_char {
    if handle.is_null() || key.is_null() {
        return ptr::null_mut();
    }
    let handle = unsafe { &*handle };
    let key_str = unsafe {
        match CStr::from_ptr(key).to_str() {
            Ok(s) => s,
            Err(_) => return ptr::null_mut(),
        }
    };
    match handle.config.get_tool_path_by_name(key_str) {
        Some(path) if !path.is_empty() => to_c_string(path.to_string()),
        _ => ptr::null_mut(),
    }
}

/// Check if action is visible
/// action: 0=init, 1=clone, 2=open, 3=fetch, 4=status, 5=log, 6=commit, 7=pull, 8=push,
///         9=diff, 10=repostatus, 11=rebase, 12=stashList, 13=stashPush, 14=stashPop,
///         15=stashDrop, 16=stashApply, 17=branch, 18=merge, 19=cherrypick, 20=gitignore,
///         21=remove, 22=config, 23=revisiongraph, 24=about, 25=settings
#[no_mangle]
pub extern "C" fn togit_config_is_action_visible(handle: *mut ConfigHandle, action: c_int) -> bool {
    if handle.is_null() {
        return false;
    }
    let handle = unsafe { &*handle };

    let action_enum = match action {
        0 => Action::Init,
        1 => Action::Clone,
        2 => Action::Open,
        3 => Action::Fetch,
        4 => Action::Status,
        5 => Action::Log,
        6 => Action::Commit,
        7 => Action::Pull,
        8 => Action::Push,
        9 => Action::Diff,
        10 => Action::Repostatus,
        11 => Action::Rebase,
        12 => Action::StashList,
        13 => Action::StashPush,
        14 => Action::StashPop,
        15 => Action::StashDrop,
        16 => Action::StashApply,
        17 => Action::Branch,
        18 => Action::Merge,
        19 => Action::Cherrypick,
        20 => Action::Gitignore,
        21 => Action::Remove,
        22 => Action::Config,
        23 => Action::RevisionGraph,
        24 => Action::About,
        25 => Action::Settings,
        _ => return false,
    };

    handle.config.is_action_visible(action_enum)
}

/// Get custom commands count
#[no_mangle]
pub extern "C" fn togit_config_get_custom_commands_count(handle: *mut ConfigHandle) -> c_int {
    if handle.is_null() {
        return 0;
    }
    let handle = unsafe { &*handle };
    handle.config.custom_commands.len() as c_int
}

/// Get custom command name at index (caller must free with togit_config_free_string)
#[no_mangle]
pub extern "C" fn togit_config_get_custom_command_name(handle: *mut ConfigHandle, index: c_int) -> *mut c_char {
    if handle.is_null() || index < 0 {
        return ptr::null_mut();
    }
    let handle = unsafe { &*handle };
    let idx = index as usize;
    if idx >= handle.config.custom_commands.len() {
        return ptr::null_mut();
    }
    to_c_string(handle.config.custom_commands[idx].name.clone())
}

/// Get custom command command string at index (caller must free with togit_config_free_string)
#[no_mangle]
pub extern "C" fn togit_config_get_custom_command_cmd(handle: *mut ConfigHandle, index: c_int) -> *mut c_char {
    if handle.is_null() || index < 0 {
        return ptr::null_mut();
    }
    let handle = unsafe { &*handle };
    let idx = index as usize;
    if idx >= handle.config.custom_commands.len() {
        return ptr::null_mut();
    }
    to_c_string(handle.config.custom_commands[idx].command.clone())
}

/// Get custom command icon at index (caller must free with togit_config_free_string)
#[no_mangle]
pub extern "C" fn togit_config_get_custom_command_icon(handle: *mut ConfigHandle, index: c_int) -> *mut c_char {
    if handle.is_null() || index < 0 {
        return ptr::null_mut();
    }
    let handle = unsafe { &*handle };
    let idx = index as usize;
    if idx >= handle.config.custom_commands.len() {
        return ptr::null_mut();
    }
    match &handle.config.custom_commands[idx].icon {
        Some(icon) => to_c_string(icon.clone()),
        None => ptr::null_mut(),
    }
}

/// Get custom command context at index: 0=git-repo, 1=non-git-dir, 2=file-in-repo, 3=always
#[no_mangle]
pub extern "C" fn togit_config_get_custom_command_context(handle: *mut ConfigHandle, index: c_int) -> c_int {
    if handle.is_null() || index < 0 {
        return -1;
    }
    let handle = unsafe { &*handle };
    let idx = index as usize;
    if idx >= handle.config.custom_commands.len() {
        return -1;
    }
    match handle.config.custom_commands[idx].context {
        crate::config::CommandContext::GitRepo => 0,
        crate::config::CommandContext::NonGitDir => 1,
        crate::config::CommandContext::FileInRepo => 2,
        crate::config::CommandContext::Always => 3,
    }
}

/// Get custom command submenu at index (caller must free with togit_config_free_string)
#[no_mangle]
pub extern "C" fn togit_config_get_custom_command_submenu(handle: *mut ConfigHandle, index: c_int) -> *mut c_char {
    if handle.is_null() || index < 0 {
        return ptr::null_mut();
    }
    let handle = unsafe { &*handle };
    let idx = index as usize;
    if idx >= handle.config.custom_commands.len() {
        return ptr::null_mut();
    }
    match &handle.config.custom_commands[idx].submenu {
        Some(submenu) => to_c_string(submenu.clone()),
        None => ptr::null_mut(),
    }
}

/// Save configuration to default location
/// Returns 0 on success, -1 on error
#[no_mangle]
pub extern "C" fn togit_config_save(handle: *mut ConfigHandle) -> c_int {
    if handle.is_null() {
        return -1;
    }
    let handle = unsafe { &*handle };
    match save_config(&handle.config) {
        Ok(_) => 0,
        Err(e) => {
            eprintln!("togit_config_save error: {}", e);
            -1
        }
    }
}

/// Validate JSON config string against schema
/// Returns 0 if valid, -1 if invalid, -2 on schema error
#[no_mangle]
pub extern "C" fn togit_config_validate_json(json: *const c_char) -> c_int {
    if json.is_null() {
        return -1;
    }
    let json_str = unsafe {
        match CStr::from_ptr(json).to_str() {
            Ok(s) => s,
            Err(_) => return -1,
        }
    };

    match serde_json::from_str::<serde_json::Value>(json_str) {
        Ok(value) => {
            match validate_config(&value) {
                Ok(_) => 0,
                Err(_) => -1,
            }
        }
        Err(_) => -1,
    }
}

/// Get schema as JSON string (caller must free with togit_config_free_string)
#[no_mangle]
pub extern "C" fn togit_config_get_schema() -> *mut c_char {
    to_c_string(get_schema_string().to_string())
}

/// Get config directory path (caller must free with togit_config_free_string)
#[no_mangle]
pub extern "C" fn togit_config_get_config_dir() -> *mut c_char {
    match get_config_dir() {
        Ok(dir) => to_c_string(dir.to_string_lossy().to_string()),
        Err(_) => ptr::null_mut(),
    }
}
/// Get number of menu groups
#[no_mangle]
pub extern "C" fn togit_config_get_menu_groups_count(handle: *mut ConfigHandle) -> c_int {
    if handle.is_null() {
        return 0;
    }
    let handle = unsafe { &*handle };
    handle.config.menus.len() as c_int
}

/// Get menu group name at index (caller must free with togit_config_free_string)
#[no_mangle]
pub extern "C" fn togit_config_get_menu_group_name(handle: *mut ConfigHandle, index: c_int) -> *mut c_char {
    if handle.is_null() || index < 0 {
        return ptr::null_mut();
    }
    let handle = unsafe { &*handle };
    let idx = index as usize;
    let keys: Vec<&String> = handle.config.menus.keys().collect();
    if idx >= keys.len() {
        return ptr::null_mut();
    }
    to_c_string(keys[idx].clone())
}

/// Get number of actions in a menu group
#[no_mangle]
pub extern "C" fn togit_config_get_menu_group_action_count(handle: *mut ConfigHandle, group: *const c_char) -> c_int {
    if handle.is_null() || group.is_null() {
        return 0;
    }
    let handle = unsafe { &*handle };
    let group_str = unsafe {
        match CStr::from_ptr(group).to_str() {
            Ok(s) => s,
            Err(_) => return 0,
        }
    };
    match handle.config.menus.get(group_str) {
        Some(actions) => actions.len() as c_int,
        None => 0,
    }
}

/// Get action ID at index in a menu group (caller must free with togit_config_free_string)
#[no_mangle]
pub extern "C" fn togit_config_get_menu_group_action(handle: *mut ConfigHandle, group: *const c_char, index: c_int) -> *mut c_char {
    if handle.is_null() || group.is_null() || index < 0 {
        return ptr::null_mut();
    }
    let handle = unsafe { &*handle };
    let group_str = unsafe {
        match CStr::from_ptr(group).to_str() {
            Ok(s) => s,
            Err(_) => return ptr::null_mut(),
        }
    };
    let idx = index as usize;
    match handle.config.menus.get(group_str) {
        Some(actions) if idx < actions.len() => to_c_string(actions[idx].clone()),
        _ => ptr::null_mut(),
    }
}

/// Get action command template (caller must free with togit_config_free_string)
/// action_id: C string with action ID (e.g., "revisiongraph")
/// Returns C string with command template, or NULL if not configured
#[no_mangle]
pub extern "C" fn togit_config_get_action_command(handle: *mut ConfigHandle, action_id: *const c_char) -> *mut c_char {
    if handle.is_null() || action_id.is_null() {
        return ptr::null_mut();
    }
    let handle = unsafe { &*handle };
    let action_id_str = unsafe {
        match CStr::from_ptr(action_id).to_str() {
            Ok(s) => s,
            Err(_) => return ptr::null_mut(),
        }
    };
    match handle.config.get_action_command(action_id_str) {
        Some(cmd) if !cmd.is_empty() => to_c_string(cmd.to_string()),
        _ => ptr::null_mut(),
    }
}
