//! Lanzar programas desde el taller sin sorpresas.
//!
//! - **Sin ventana negra:** la app de escritorio no tiene consola, así que Windows abriría una para
//!   cada `rustc` que lanzamos. Con `CREATE_NO_WINDOW` no la abre.
//! - **Con límites desde el primer instante:** `rustc` nace **en pausa**, se mete en el Job Object y
//!   solo entonces empieza a correr. Si entrara ya en marcha, habría un hueco de unos milisegundos
//!   en el que podría lanzar otro proceso fuera de los límites (plan 6.10.5).

use std::process::{Child, Command};

/// Crea el proceso sin abrir una ventana de consola. Fuera de Windows no hace nada.
pub(crate) fn sin_ventana(orden: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        orden.creation_flags(windows_sys::Win32::System::Threading::CREATE_NO_WINDOW);
    }
    orden
}

/// Un proceso lanzado con límites. Al soltarlo, él y sus hijos se cierran.
pub(crate) struct Limitado {
    pub hijo: Child,
    // El orden importa: los campos se sueltan de arriba abajo.
    #[cfg(windows)]
    _trabajo: windows::Trabajo,
}

/// Lanza `orden` dentro de un Job Object con esa memoria (en bytes) y ese número de procesos.
pub(crate) fn lanzar_limitado(
    mut orden: Command,
    memoria: usize,
    procesos: u32,
) -> Result<Limitado, String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use windows_sys::Win32::System::Threading::{CREATE_NO_WINDOW, CREATE_SUSPENDED};
        orden.creation_flags(CREATE_NO_WINDOW | CREATE_SUSPENDED);
        let mut hijo = orden.spawn().map_err(|e| e.to_string())?;
        let preparado = windows::Trabajo::para(&hijo, memoria, procesos)
            .and_then(|trabajo| windows::reanudar(hijo.id()).map(|()| trabajo));
        match preparado {
            Ok(trabajo) => Ok(Limitado {
                hijo,
                _trabajo: trabajo,
            }),
            Err(error) => {
                // Sigue en pausa: si no se cierra, se quedaría así para siempre.
                let _ = hijo.kill();
                let _ = hijo.wait();
                Err(error)
            }
        }
    }
    #[cfg(not(windows))]
    {
        // El juego solo se reparte en Windows; en Linux, la CI pasa las pruebas sin estos límites.
        let _ = (memoria, procesos);
        let hijo = orden.spawn().map_err(|e| e.to_string())?;
        Ok(Limitado { hijo })
    }
}

#[cfg(windows)]
mod windows {
    use std::os::windows::io::AsRawHandle;
    use std::process::Child;

    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
    };
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_ACTIVE_PROCESS,
        JOB_OBJECT_LIMIT_JOB_MEMORY, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
        SetInformationJobObject,
    };
    use windows_sys::Win32::System::Threading::{OpenThread, ResumeThread, THREAD_SUSPEND_RESUME};

    /// Un *handle* de Windows que se cierra solo, una vez.
    struct Agarrado(HANDLE);

    impl Drop for Agarrado {
        fn drop(&mut self) {
            // SAFETY: el handle es válido (se comprueba al crearlo) y solo se cierra aquí.
            unsafe {
                CloseHandle(self.0);
            }
        }
    }

    /// El Job Object: mientras exista, el proceso y sus hijos están limitados; al soltarlo, mueren.
    pub struct Trabajo(#[allow(dead_code)] Agarrado);

    impl Trabajo {
        pub fn para(hijo: &Child, memoria: usize, procesos: u32) -> Result<Trabajo, String> {
            // SAFETY: llamadas a la API de Windows con punteros válidos durante la llamada.
            unsafe {
                let trabajo = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if trabajo.is_null() {
                    return Err("no se pudo crear el Job Object".into());
                }
                let trabajo = Agarrado(trabajo);
                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_JOB_MEMORY
                    | JOB_OBJECT_LIMIT_ACTIVE_PROCESS
                    | JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                info.BasicLimitInformation.ActiveProcessLimit = procesos;
                info.JobMemoryLimit = memoria;
                let ok = SetInformationJobObject(
                    trabajo.0,
                    JobObjectExtendedLimitInformation,
                    (&raw const info).cast(),
                    size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                );
                if ok == 0 {
                    return Err("no se pudieron fijar los límites del Job Object".into());
                }
                if AssignProcessToJobObject(trabajo.0, hijo.as_raw_handle() as HANDLE) == 0 {
                    return Err("no se pudo meter el proceso en el Job Object".into());
                }
                Ok(Trabajo(trabajo))
            }
        }
    }

    /// Pone en marcha un proceso creado en pausa. La biblioteca estándar no da el *handle* de su hilo
    /// principal, así que se busca en la lista de hilos del sistema: recién creado, solo tiene ese.
    pub fn reanudar(proceso: u32) -> Result<(), String> {
        // SAFETY: llamadas a la API de Windows. `entrada` vive durante todo el recorrido y lleva su
        // tamaño puesto, como exige `Thread32First`; los handles se cierran solos.
        unsafe {
            let lista = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
            if lista == INVALID_HANDLE_VALUE {
                return Err("no se pudo leer la lista de hilos".into());
            }
            let lista = Agarrado(lista);
            let mut entrada: THREADENTRY32 = std::mem::zeroed();
            entrada.dwSize = size_of::<THREADENTRY32>() as u32;
            let mut reanudados = 0;
            let mut queda = Thread32First(lista.0, &raw mut entrada);
            while queda != 0 {
                if entrada.th32OwnerProcessID == proceso {
                    let hilo = OpenThread(THREAD_SUSPEND_RESUME, 0, entrada.th32ThreadID);
                    if !hilo.is_null() {
                        let hilo = Agarrado(hilo);
                        if ResumeThread(hilo.0) != u32::MAX {
                            reanudados += 1;
                        }
                    }
                }
                queda = Thread32Next(lista.0, &raw mut entrada);
            }
            match reanudados {
                0 => Err("no se pudo poner en marcha el proceso".into()),
                _ => Ok(()),
            }
        }
    }
}
