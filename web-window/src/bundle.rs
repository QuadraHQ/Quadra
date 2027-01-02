use gtk::{gio, glib};
use std::env;
use std::ffi::{CStr, CString, OsStr, OsString, c_char};
use std::fs;
use std::io;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::LazyLock;

const WEB_PROCESS: &str = "WebKitWebProcess";
const WEBKIT_PROCESSES: [&str; 3] = [WEB_PROCESS, "WebKitNetworkProcess", "WebKitGPUProcess"];
const SANDBOX: &str = "bwrap";
const SANDBOX_PROGRAMS: [&str; 2] = [SANDBOX, "xdg-dbus-proxy"];
const SPAWN: &CStr = c"g_subprocess_launcher_spawnv";

type Spawn = unsafe extern "C" fn(
    *mut gio::ffi::GSubprocessLauncher,
    *const *const c_char,
    *mut *mut glib::ffi::GError,
) -> *mut gio::ffi::GSubprocess;

static BUNDLE: LazyLock<Option<Bundle>> = LazyLock::new(Bundle::beside_this_program);

#[used]
static KEEP_SPAWN_IN_THE_PROGRAM: Spawn = g_subprocess_launcher_spawnv;

struct Bundle {
    directory: PathBuf,
}

pub unsafe fn use_bundled_webkit() -> io::Result<()> {
    let Some(bundle) = BUNDLE.as_ref() else {
        return Ok(());
    };
    let media_cache = glib::user_cache_dir().join("quadra/web-window");
    fs::create_dir_all(&media_cache)?;

    unsafe {
        for variable in [
            "GIO_EXTRA_MODULES",
            "GST_PLUGIN_PATH",
            "GST_PLUGIN_PATH_1_0",
        ] {
            env::remove_var(variable);
        }
        env::set_var("GIO_MODULE_DIR", bundle.directory.join("gio-modules"));
        env::set_var(
            "WEBKIT_INJECTED_BUNDLE_PATH",
            bundle.directory.join("injected-bundle"),
        );
        env::set_var(
            "GST_PLUGIN_SYSTEM_PATH_1_0",
            bundle.directory.join("gstreamer-1.0"),
        );
        env::set_var("GST_REGISTRY", media_cache.join("gstreamer.bin"));
        env::set_var("GST_REGISTRY_FORK", "no");
    }
    Ok(())
}

impl Bundle {
    fn beside_this_program() -> Option<Self> {
        let directory = env::current_exe().ok()?.parent()?.to_owned();
        directory
            .join(WEB_PROCESS)
            .is_file()
            .then_some(Self { directory })
    }

    fn usr_directory(&self) -> &Path {
        self.directory.ancestors().nth(2).unwrap_or(&self.directory)
    }

    fn relocate(&self, command: Vec<OsString>) -> io::Result<Vec<OsString>> {
        let runs_in_sandbox = command.first().is_some_and(|program| is(program, SANDBOX));
        if !runs_in_sandbox {
            return Ok(self.bundled_programs(command).collect());
        }

        let mut relocated = Vec::new();
        let mut arguments = command.into_iter();
        while let Some(argument) = arguments.next() {
            if argument == "--" {
                let usr_directory = self.usr_directory().as_os_str();
                relocated.extend([
                    "--ro-bind".into(),
                    usr_directory.into(),
                    usr_directory.into(),
                ]);
                relocated.push(argument);
                break;
            }
            if argument == "--args" {
                let descriptor = arguments.next().unwrap_or_default();
                let sandbox_arguments = fs::read(Path::new("/proc/self/fd").join(descriptor))?;
                relocated.extend(self.bundled_programs(nul_separated(&sandbox_arguments)));
            } else {
                relocated.extend(self.bundled_programs([argument]));
            }
        }
        relocated.extend(self.bundled_programs(arguments));
        Ok(relocated)
    }

    fn bundled_programs(
        &self,
        arguments: impl IntoIterator<Item = OsString>,
    ) -> impl Iterator<Item = OsString> {
        arguments
            .into_iter()
            .map(|argument| self.bundled_program(&argument).unwrap_or(argument))
    }

    fn bundled_program(&self, argument: &OsStr) -> Option<OsString> {
        let path = Path::new(argument);
        let name = path.file_name()?;
        let must_match_webkit = WEBKIT_PROCESSES.iter().any(|program| name == *program);
        let is_missing_here =
            SANDBOX_PROGRAMS.iter().any(|program| name == *program) && !path.exists();
        (path.is_absolute() && (must_match_webkit || is_missing_here))
            .then(|| self.directory.join(name).into_os_string())
    }
}

fn is(program: &OsStr, name: &str) -> bool {
    Path::new(program).file_name() == Some(OsStr::new(name))
}

fn nul_separated(arguments: &[u8]) -> Vec<OsString> {
    let arguments = arguments.strip_suffix(&[0]).unwrap_or(arguments);
    arguments
        .split(|byte| *byte == 0)
        .map(|argument| OsString::from_vec(argument.to_vec()))
        .collect()
}

#[unsafe(no_mangle)]
unsafe extern "C" fn g_subprocess_launcher_spawnv(
    launcher: *mut gio::ffi::GSubprocessLauncher,
    command: *const *const c_char,
    error: *mut *mut glib::ffi::GError,
) -> *mut gio::ffi::GSubprocess {
    let spawn = unsafe {
        std::mem::transmute::<*mut libc::c_void, Spawn>(libc::dlsym(
            libc::RTLD_NEXT,
            SPAWN.as_ptr(),
        ))
    };
    let relocated = BUNDLE
        .as_ref()
        .and_then(|bundle| relocated_command(bundle, unsafe { arguments_in(command) }));
    let Some(relocated) = relocated else {
        return unsafe { spawn(launcher, command, error) };
    };
    let pointers: Vec<*const c_char> = relocated
        .iter()
        .map(|argument| argument.as_ptr())
        .chain([ptr::null()])
        .collect();
    unsafe { spawn(launcher, pointers.as_ptr(), error) }
}

fn relocated_command(bundle: &Bundle, command: Vec<OsString>) -> Option<Vec<CString>> {
    let relocated = bundle.relocate(command).and_then(|command| {
        command
            .into_iter()
            .map(|argument| CString::new(argument.into_vec()).map_err(io::Error::from))
            .collect()
    });
    relocated
        .inspect_err(|error| {
            eprintln!("quadra-web-window: couldn't use the bundled WebKitGTK: {error}");
        })
        .ok()
}

unsafe fn arguments_in(command: *const *const c_char) -> Vec<OsString> {
    (0..)
        .map(|index| unsafe { *command.add(index) })
        .take_while(|argument| !argument.is_null())
        .map(|argument| {
            OsStr::from_bytes(unsafe { CStr::from_ptr(argument) }.to_bytes()).to_owned()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::os::fd::AsRawFd;

    const SYSTEM_WEBKIT: &str = "/usr/lib/debian/webkitgtk-6.0";
    const BUNDLED_WEBKIT: &str = "/app/usr/lib/quadra-web-window";

    fn bundle() -> Bundle {
        Bundle {
            directory: BUNDLED_WEBKIT.into(),
        }
    }

    fn relocated(command: &[&str]) -> Vec<OsString> {
        bundle()
            .relocate(command.iter().map(OsString::from).collect())
            .unwrap()
    }

    #[test]
    fn webkit_runs_its_bundled_processes() {
        assert_eq!(
            relocated(&[&format!("{SYSTEM_WEBKIT}/WebKitNetworkProcess"), "7", "12"]),
            [
                format!("{BUNDLED_WEBKIT}/WebKitNetworkProcess").as_str(),
                "7",
                "12"
            ]
        );
    }

    #[test]
    fn the_sandbox_can_see_the_bundle() {
        let mut sandbox_arguments = tempfile();
        sandbox_arguments
            .write_all(b"--unshare-pid\0--ro-bind\0/missing/xdg-dbus-proxy\0/missing/xdg-dbus-proxy\0--setenv\0EMPTY\0\0")
            .unwrap();
        let descriptor = sandbox_arguments.as_raw_fd().to_string();
        let bundled_proxy = format!("{BUNDLED_WEBKIT}/xdg-dbus-proxy");

        assert_eq!(
            relocated(&[
                "/missing/bwrap",
                "--args",
                &descriptor,
                "--",
                &format!("{SYSTEM_WEBKIT}/WebKitWebProcess"),
                "7",
                "--",
            ]),
            [
                &format!("{BUNDLED_WEBKIT}/bwrap"),
                "--unshare-pid",
                "--ro-bind",
                &bundled_proxy,
                &bundled_proxy,
                "--setenv",
                "EMPTY",
                "",
                "--ro-bind",
                "/app/usr",
                "/app/usr",
                "--",
                &format!("{BUNDLED_WEBKIT}/WebKitWebProcess"),
                "7",
                "--",
            ]
        );
    }

    #[test]
    fn the_computers_own_sandbox_is_preferred() {
        let directory = env::temp_dir().join(format!("quadra-sandbox-{}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        let installed = directory.join(SANDBOX);
        fs::write(&installed, "").unwrap();

        let command = bundle().relocate(vec![installed.clone().into()]).unwrap();
        fs::remove_dir_all(&directory).unwrap();

        assert_eq!(command, [installed.as_os_str()]);
    }

    fn tempfile() -> fs::File {
        let path = env::temp_dir().join(format!("quadra-arguments-{}", std::process::id()));
        let file = fs::File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(&path)
            .unwrap();
        fs::remove_file(path).unwrap();
        file
    }
}
