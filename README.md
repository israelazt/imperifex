# Imperifex

The development terminal of the Fexarium family

## Instalar

Con [Fexarium](https://github.com/israelazt/fexarium), **cuando Imperifex tenga su primera versión publicada** y esté en el catálogo:

```
fexarium install imperifex
```

Queda el comando `imperifex` y el acceso **Fexarium › Imperifex** del menú Inicio. Para actualizarlo o quitarlo (`fexarium update imperifex`, `fexarium uninstall imperifex`), hazlo desde **otra** terminal: Fexarium no cambia un programa que está abierto.

## Compilar y ejecutar

```
cargo build --release
target\release\imperifex.exe help
```

Se compilan dos programas: `imperifex.exe`, el de la terminal (órdenes y ventana), e `imperifexw.exe`, que solo abre la ventana, sin consola: es el que usa el menú Inicio. Si se abre desde su propia carpeta, las shells empiezan en la del usuario.

El paquete de una versión: `powershell -File tools/package.ps1` y `powershell -File tools/check_install.ps1`. Una etiqueta `v<versión>` publica la Release.

Antes de cada commit: `powershell -File tools/check.ps1` (formato, clippy sin avisos y tests, guardas incluidas). `tools/ship.ps1 -Message "..."` hace el commit y el push solo si todo está en verde. Para contribuir, lee `CONTRIBUTING.md`.

## Dónde guarda sus cosas

Los ajustes (`settings.json`) y el historial de órdenes, en `%LOCALAPPDATA%\Fexarium\Imperifex`. Hasta la 0.1.0 estaban en `%APPDATA%\Imperifex`: la primera vez que se abre, se copian a la carpeta nueva; los originales no se tocan. Si la carpeta nueva se borra, se vuelven a copiar los antiguos.

## Órdenes

| Orden | Hace |
|---|---|
| `imperifex` o `imperifex window` | Abre la ventana: barra de título propia, tema claro u oscuro según Windows (o `settings.json`). Por ahora no hay shell dentro |
| `imperifex status [--json]` | Ejemplo: dice que la app funciona y cuánto tardó |
| `imperifex run --headless [--columns N] [--rows N] [--timeout S] [--history] -- <programa> [argumentos]` | Corre un programa en una consola sin ventana (ConPTY) y escribe la pantalla que deja; con `--history`, también lo que salió por arriba. Sale con 0 solo si el programa salió con 0. Nunca termina un proceso: al agotarse el tiempo cierra su consola. Probada con `cmd` y Windows PowerShell el 2026-11-26. Desde Git Bash, las opciones como `/c` necesitan `MSYS_NO_PATHCONV=1` |
| `imperifex run --headless --profile <perfil> [opciones] -- "<orden>"` | Lo mismo con la orden escrita para una shell: `pwsh`, `powershell`, `cmd` o `wsl`. Probados `powershell` y `cmd`; `pwsh` y `wsl` no estaban instalados |
| `imperifex help` | La ayuda |

## El banco de medidas

| Orden | Hace |
|---|---|
| `imperifex-bench emit <carga> --out <archivo.json> [--mib N] [--seed S]` | Manda una carga a la terminal en la que corre y mide cuánto tarda en aceptarla |
| `imperifex-bench footprint <terminal> [--seconds N] [--out archivo.json]` | Memoria, CPU y GPU de una terminal ya abierta. Solo lee. Para medir en reposo, no la uses mientras corre |
| `imperifex-bench startup <terminal> [--runs N] [--cold] [--out archivo.json]` | **Abre y cierra ventanas** de la terminal (10 veces) y mide cuánto tarda cada una en verse, en mostrar su primer contenido y en estar lista (3 s sin cambios). Para los dos últimos tiene que abrir entera en el monitor principal. El informe dice cuánto se movió cada tiempo de la primera a la última muestra. No uses el PC mientras corre |
| `imperifex-bench latency <terminal> [--presses 200] [--mode prompt\|program\|both]` | **Abre una ventana y escribe en ella**: cuánto tarda una tecla en verse, mirando solo su zona, que aprende con 5 pulsaciones previas que no cuentan. Antes de escribir espera a que la ventana esté lista, y para eso tiene que abrir entera en el monitor principal. Probada en el PC real el 2026-11-26, cada modo por separado, todavía sin la zona |
| `imperifex-bench output <terminal> [--load carga\|all] [--repeats 3]` | **Abre ventanas y escribe en ellas**: cuánto tarda en verse una carga, a qué velocidad y con cuánta CPU. Espera igual que `latency`. Probada en el PC real el 2026-11-26 |
| `imperifex-bench memory <terminal>` | **Abre una ventana, escribe y abre pestañas** (tras 90 s sin abrir nada): memoria del historial y por pestaña. Espera igual que `latency`. Probada una vez en el PC real el 2026-11-26 |
| `imperifex-bench echo` | Repite cada tecla hasta la `q`; lo usa `latency` |
| `imperifex-bench all <terminal> [--out-dir carpeta]` | **Toda la línea base** (unos 30 min, medidos por partes el 2026-11-26): no toques el PC. Deja un `report.json`; si una parte falla, sigue y lo anota. Sin probar aún |
| `imperifex-bench report <carpeta>... --md docs/BASELINE.md` | Escribe las tablas a partir de los `report.json` de esas carpetas |
| `imperifex-bench help` | La ayuda |

### Órdenes que abren ventanas

Se pueden lanzar desde cualquier carpeta, también desde la del repo. La ventana nueva abre siempre en `$env:TEMP\imperifex-bench\home` (el banco la crea), para que todas las tandas se midan en la misma carpeta, sin Git. El banco solo se niega si esa carpeta queda dentro de un repositorio.

```
.\target\release\imperifex-bench.exe startup warp --out "$env:TEMP\imperifex-bench\startup-warm.json"
```

Mientras corren no se toca el PC. Cada ventana cerrada deja sus procesos cerca de un minuto y el banco los espera (hasta 90 s), así que 10 tandas llevan unos 10 minutos. Nunca fuerza el cierre de nada; si Warp pide confirmar un cierre, se detiene.

### Arranque en frío

Necesita que la terminal no esté abierta, así que no se puede lanzar desde ella:

1. Compila antes (`cargo build --release -p imperifex-bench`) y apunta la ruta completa de `target\release\imperifex-bench.exe`.
2. Guarda lo que tengas a medias y **cierra Warp del todo** (también las sesiones que corran dentro). Comprueba en el Administrador de tareas que no quede `warp.exe`.
3. Abre PowerShell desde el menú Inicio.
4. Corre la orden con la ruta completa y no toques el PC hasta que termine:
   ```
   & "<carpeta del repo>\target\release\imperifex-bench.exe" startup warp --cold --runs 10 --out "$env:TEMP\imperifex-bench\startup-cold.json"
   ```
5. Vuelve a abrir Warp.

La orden se niega si Warp sigue abierto. Si tras cerrar su única ventana Warp no sale, el banco lo espera (hasta 90 s y después 120 s más) y se detiene: no lo fuerza. **El caso en frío aún no se ha probado con Warp.**

## Arquitectura

Ver `ARCHITECTURE.md`. El plan de trabajo está en `docs/PLAN.md`.
