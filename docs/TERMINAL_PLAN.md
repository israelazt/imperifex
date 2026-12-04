# Imperifex · La terminal y su diseño (plan, 2026-11-25)

> Estado (2026-11-28, `main` = `0b70ef3`): **T1 completo.** **T2.1 a T2.9 hechas**; de T2 quedan pasos con el autor (T2.8 a otra escala, paso 6 de T2.10, paso 2 de T2.11). **En T3:** T3.3 y T3.4 publicadas, sin que el autor las haya usado; de T3.1 falta `AltGr` y teclas muertas en el PC real. Adelantados y publicados: desplazamiento, teclado y `Ctrl`+`C`, T5.1 y T5.6 (solo PowerShell), T5.2 y T-D30. **Lo siguiente está en «Siguiente», justo abajo.** Las demás decisiones abiertas (tabla «Decisiones abiertas») esperan confirmación antes de su bloque.
> Sustituye al resumen «Fase T» de `docs/PLAN.md`. La línea base de Warp **se aplaza hasta T4** (T-D10).
> Las reglas de trabajo son las de `docs/PLAN.md` («Cómo se usa este plan») y D11.
> **Rediseño Arena (2026-12-03):** `design/` tiene una referencia nueva (`guia-de-estilos.md` y tres imágenes) que sustituye a las siete imágenes de «La referencia de diseño». Su plan, **aprobado**, está en `docs/REDESIGN_PLAN.md`; las decisiones que cambian están en T-D35 y T-D36. Donde «Diseño: tema», «Diseño: espaciado» y «Diseño: medidas» contradigan ese plan, manda el plan.

## Siguiente (orden del autor, 2026-11-28)

Para quien programa: hazlas **en este orden, una tarea = un commit** con `tools/ship.ps1`, y mira la CI después. Antes de empezar, relee este archivo y `git log`: otra sesión puede haberlos cambiado. Las tareas 🖥 abren la ventana: **no las corras sin el permiso del autor en esa sesión** (regla 9 de `docs/PLAN.md`); sin permiso, para en las pruebas y deja la prueba a mano anotada en «Estado» como pendiente. El disco C: está casi lleno: compila con `CARGO_INCREMENTAL=0` y, si falta espacio, avisa en vez de borrar nada. Al terminar cada una, marca su casilla aquí con la fecha y añade su línea a «Estado».

- [x] **S1 · El borde en pantalla completa** (hecha el 2026-11-28; falta que el autor la vea con Claude Code) (fallo (a) de «Hechos medidos», T3.3 y T3.4). En pantalla completa (`Model::full_screen`, `crates/imperifex-ui/src/lib.rs`), la salida no tiene margen, y la franja de 8 px para redimensionar (`metrics::RESIZE_EDGE`, `titlebar::edge`) tapa casi toda la primera columna: arrastrar desde ahí cambia el tamaño en vez de seleccionar. **Hecho cuando:** dentro de la zona de la salida, el ratón es de la salida (seleccionar, o el programa si pidió el ratón) y solo redimensiona en la franja que queda fuera de ella. Si esa franja se queda en 0 px por algún lado, el autor decide si basta con los otros lados: `Bloqueo` y pregunta. Prueba de `ui` con `full_screen: true` para un punto de la primera columna y otro del borde. 🖥 Ver a mano con Claude Code en pantalla completa.
- [x] **S2 · La duración perdida al cambiar el tamaño** (cerrada el 2026-11-28 como límite conocido, sin cambios de código) (fallo (c)). Una orden que corría mientras la ventana cambió de tamaño quedó sin su duración ni su ✓. Se vio una vez. **Primero reprodúcelo con una prueba:** marcas OSC 133 `C` y luego un reajuste de la cuadrícula (`crates/imperifex-domain/src/grid/resize.rs` y `reflow.rs`), y después `133;D;0;1234`. Mira si la marca de bloque de la fila de la orden sobrevive al reajuste y si el `D` encuentra su bloque. Si la prueba no falla, prueba con el repintado que manda ConPTY tras un cambio de tamaño (borra y reescribe la pantalla). **Hecho cuando:** la prueba falla sin el arreglo y pasa con él; si no se logra reproducir, anota en «Estado» qué se probó y **para**.
  - **Resuelto el 2026-11-28: salida (a).** El autor delegó las decisiones («te dejo que tomes las mejores decisiones») y Claude eligió la recomendada; el autor puede reabrirlo. **Lo que fue el bloqueo:** Reproducido: solo ocurre si la ventana se angosta **con un programa en pantalla completa** (con una orden normal, o sin cambiar de ancho, no). La causa es el repintado de ConPTY (ver «Hechos medidos», S2). **No se subió código:** dos reglas en `grid/marks.rs` y `grid/reflow.rs` hacían pasar pruebas del dominio, pero en la ventana real no cambiaban lo que se ve. Salidas, para que el autor elija:
    - **(a) Dejarlo anotado** como límite de Windows (recomendada): pasa solo en ese caso, la orden se ejecuta bien y `cls` limpia la pantalla (y el historial).
    - **(b) Usar la consola de Windows Terminal** (`conpty.dll` y `OpenConsole.exe`, de Microsoft) en vez de la de Windows. Es una dependencia que se reparte con Imperifex, y no está probado que no tenga el mismo fallo: antes haría falta una sonda.
    - **(c) Reinterpretar el repintado** en Imperifex para volver a colocar el texto y las marcas. Toca cómo se lee todo repintado, y el texto que ConPTY ya perdió no vuelve.
- [x] **S3 · Buscar dónde se pierde el historial al cambiar el tamaño** (hecha el 2026-11-28; además **se arregló**, T-D33: la causa estaba en nuestro reajuste y no en cómo se lee el repintado, y el autor había delegado las decisiones; falta verlo en la ventana) (lo apuntado en «Hechos medidos», T2.9: al encoger y volver a agrandar, queda un hueco abajo). **Solo investigar, sin arreglar:** primero comprueba si se pierden filas de verdad o si solo se dibujan mal. Usa la rueda (ya hay desplazamiento) o una prueba de la ventana con shell falsa que imite el repintado de ConPTY. Anota en «Hechos medidos» qué filas se pierden, en qué paso y por qué, con los números. Si la causa es el repintado de ConPTY, propón el arreglo como `Bloqueo` y espera al autor: tocar cómo se interpreta el repintado afecta a todo. Puede ir en el mismo commit que S2 si la causa es la misma.
- [ ] **S4 · T3.5, la pantalla de Ajustes** (programada el 2026-11-28; falta verla en la ventana y que el autor confirme los pasos). El plan no trae pasos: **antes de programar**, escribe aquí los pasos (qué se ve, dónde se abre, qué atajo y qué campos de `Settings` usa) siguiendo el lienzo de `design/` y lo que hace Windows Terminal donde el lienzo no dice nada. Márcalos «para que el autor lo confirme», como en T3.3 y T3.4, y **para hasta que confirme**. Hecho cuando: lo que dice la tabla de T3.
- [ ] **S5 · T3.6, búsqueda en el historial y enlaces** (programada el 2026-11-28; falta verla en la ventana y que el autor confirme los pasos). Igual que S4: primero los pasos y que el autor los confirme; después el programa.

**Visto en la ventana** (S3 a S5, el 2026-11-28 ya con la pantalla desbloqueada; ver «Hechos medidos»): historial al cambiar el tamaño, Ajustes, búsqueda y enlaces funcionan. Sus menciones de «falta verlo en la ventana» quedan cerradas; en S4 y S5 falta que el autor confirme los pasos.

Pendiente del autor (no lo hace Sonnet; se le recuerda al terminar S1 a S3): usar T3.3 y T3.4, también con Claude Code, y confirmar las decisiones de sus secciones; probar clics, pegar y «Copiar salida»; `AltGr` y teclas muertas (á, ñ, @, `\`); paso 6 de T2.10 y paso 2 de T2.11. Con T3 cerrado viene el **hito de un día de uso** y después T4.

## Objetivo

Una terminal que el autor use a diario en lugar de Warp, con el aspecto de las imágenes de `design/` (T-D20), tema claro y oscuro, español e inglés, un panel que diga qué hacen sus agentes de consola, y lo que el autor usa de Warp sin su IA (T-D34, bloque T8). Más rápida que Warp en cada medida de T4.

## La referencia de diseño (desde el 2026-11-27)

Siete imágenes en `design/`, exportadas del lienzo de diseño del autor «Imperifex — terminal para Windows». Sustituyen a la primera imagen, `design/screen.png`, que se borró. Para eso se escribió la sección siguiente, y el diseño nuevo ya aplica lo que esa sección decide.

| Imagen | Muestra |
|---|---|
| `Oscuro · español · panel de agentes.png` | La ventana completa: pestañas, barra de contexto, bloques pegados abajo, editor de órdenes (T-D22), panel abierto y barra de estado |
| `Claro · español.png` | Lo mismo en tema claro |
| `Light · English.png` | Lo mismo en inglés |
| `Sin integración con la shell terminal normal.png` | Sin OSC 133: la salida seguida, sin bloques ni márgenes entre órdenes |
| `Pantalla completa (vim) todo el ancho.png` | Pantalla alternativa: sin margen alrededor de la salida (T-D5) |
| `Panel de agentes estados.png` | Las cinco tarjetas, en los dos temas |
| `Color, espaciado y letra.png` | Los tokens, los ANSI, la escala y la letra |

Los números exactos (colores, tamaños) están en «Diseño: tema» y «Diseño: medidas». Las imágenes son 1280×800 lógicos exportados a 2×: un píxel de las imágenes es medio píxel lógico.

## Qué se queda y qué se va de la primera imagen

La imagen era la referencia de estilo, no una especificación.

### Se queda

| Parte | Cómo queda |
|---|---|
| Barra de título con pestañas y botones de ventana | Una sola franja, con el botón de pestaña nueva y su menú de perfiles (PowerShell, WSL…) |
| «Search & Palette» (`Ctrl+Shift+P`) | Paleta de órdenes, pestañas y ajustes. `Ctrl+P` no: lo usan las shells |
| Carpeta, botón de copiar, rama y commits por subir | Barra de contexto de la pestaña activa; se oculta lo que no se sabe |
| Bloques por orden: prompt, orden, duración y resultado | Resultado = bien o código de salida |
| Panel de agentes | Con datos reales; oculto por defecto, con atajo y un contador en la barra de estado |
| Paleta oscura con acento cian y fuente monoespaciada | Como tokens de tema, más su versión clara. Desde T-D20, gris neutro con acento verde menta |
| Barra de estado | Mínima: perfil de la pestaña, agentes (trabajando / esperando) y avisos |

### Se va

| Parte | Motivo |
|---|---|
| Tabla de `cargo test`, «4 passed», rendimiento, «LLVM», «Zero-Copy Pool» | La terminal recibe texto, no datos. Habría que interpretar cada herramienta. La salida se muestra tal como llega |
| Sugerencia propia y caja «Tab to complete» | PSReadLine y las shells ya sugieren; `Tab` es de la shell. Su sugerencia se dibuja como la envíen. **Cambiado por T-D22:** el diseño nuevo sí tiene editor y sugerencia propios, abajo |
| «GPU Accel (Vulkan)» | No es algo que el usuario decida |
| «Create PR» | Es un producto aparte; `gh` ya lo hace |
| Versiones de Rust y Node | Habría que detectarlas por proyecto y aportan poco |
| CPU, MEM, FPS, IPC | Solo en un modo de diagnóstico (T4). No se redibuja para mostrar un contador |
| «runtime», «UTF-8», «LF», «xterm-256color», «Synced» | Ruido, o sin significado definido |
| Icono de usuario | No hay cuentas |
| Versión junto al nombre | Va en Ajustes → Acerca de |
| «Agent Topology Settings», nombres y descripciones de ejemplo | Se cambia por Ajustes → Agentes; el panel muestra los agentes que existan |
| Pestaña «Swarm» | El panel lateral basta |
| Márgenes grandes y tarjeta alrededor de la salida | Quitan filas y columnas |
| Línea blanca sobre la barra de estado | Se toma como un defecto de la imagen |

## Decisiones tomadas (2026-11-25)

| # | Decisión | Motivo |
|---|---|---|
| T-D1 | Los agentes son **los que el autor ya usa** (Claude Code, Codex y otros de consola). El panel observa, avisa y salta a su pestaña. No llama a ninguna IA, no guarda claves y no les escribe | Elegido por el autor |
| T-D2 | Tema: `Sistema` (por defecto), `Oscuro` o `Claro`, desde Ajustes, **sin reiniciar** | Pedido del autor |
| T-D3 | Idioma: `Sistema` (por defecto), `Español (Latinoamérica)` o `English`, desde Ajustes, sin reiniciar. Con `Sistema`: Windows en español → español; cualquier otro → inglés | Pedido del autor; `Sistema` como valor inicial es propuesta de este plan |
| T-D4 | Tema e idioma existen **antes** de la primera pantalla: ningún color ni texto suelto en `ui` | Añadirlos después obliga a tocar todo |
| T-D5 | Las aplicaciones de pantalla alternativa (vim, monitores) usan todo el ancho, sin bloques ni márgenes | Necesitan la cuadrícula exacta |
| T-D6 | La terminal dibuja solo cuando algo cambia | Consumo en reposo |
| T-D7 | El motor funciona sin ventana antes de pintar nada | Se prueba y se confía en él primero |
| T-D8 | El espaciado de la interfaz usa una escala con **base 16**, como el `rem` de CSS: 4, 8, 12, 16, 24 y 32 (ver «Diseño: espaciado») | Pedido del autor: da aire parejo a todo |
| T-D9 | **Todo nativo**, como en Luminifex y Purifex: Rust y las API del sistema. Sin WebView, Electron, HTML, CSS, JavaScript ni motor web. La imagen del diseño es solo una referencia visual | Pedido del autor: rendimiento |
| T-D10 | **La terminal se programa ya; la línea base de Warp se aplaza hasta T4** (2026-11-26). B.1, B.4, la 7.3 y los fallos del banco sin explicar quedan pendientes en `docs/PLAN.md` y se cierran en T4.0 | Pedido del autor. Los números de Warp solo se necesitan para comparar, y no hay nada que comparar hasta que Imperifex se pueda medir |
| T-D11 | El intérprete de secuencias es el crate **`vte`**, detrás de un puerto propio (cierra A1). Antes de usarlo en T1.3 se revisa su `unsafe` | Aprobado por el autor (2026-11-26) |
| T-D12 | El ancho de cada carácter lo da el crate **`unicode-width`**, usado solo en `domain` | Aprobado por el autor (2026-11-26). Prohíbe `unsafe`; mantener tablas propias es más fácil de equivocar |
| T-D13 | Se dibuja con **Direct3D 11**, como Luminifex; no Vulkan (cierra A2) | Elegido por el autor (2026-11-27). Por ahora solo hay Windows |
| T-D14 | El texto lo rasteriza **DirectWrite**, en `platform`; la medida del texto llega a `ui` por un puerto (cierra A3). Se aparta de la skill `fexarium-rust`, que pone `cosmic-text` en `ui` | Elegido por el autor (2026-11-27) |
| T-D15 | La ventana se crea con **`winit`**, tras una sonda que confirme que permite la barra de título propia (cierra A4). Si no lo permite, se vuelve a preguntar | Elegido por el autor (2026-11-27). Menos `unsafe` propio |
| T-D16 | La fuente por defecto es **`Cascadia Mono`** (de `github.com/microsoft/cascadia-code`; sin ligaduras, porque la cuadrícula dibuja celda a celda), no JetBrains Mono (cierra A5). **No va incluida:** se busca por nombre en las fuentes instaladas (Windows 11 la trae en `C:\Windows\Fonts\CascadiaMono.ttf`; DirectWrite ve también las del usuario). Si no está, se usa `Consolas` y se avisa. Se puede cambiar en Ajustes | El autor respondió con el enlace (2026-11-27) y eligió variante y la fuente instalada el mismo día. Al no repartirla, no hay que llevar la licencia OFL |
| T-D17 | **Contraste mínimo en la cuadrícula:** si la letra y el fondo de una celda contrastan menos de **2:1**, el color de la letra se acerca al blanco o al negro (el que más contraste dé con ese fondo) hasta llegar a **3:1**. Por encima de 2:1, los colores son los del programa. Se puede apagar (`Settings`; pantalla en T3.5) | Elegido por el autor (2026-11-27). Ejemplo: la sugerencia de PSReadLine (`ESC[97;2;3m`, blanco brillante atenuado) no se vería sobre el fondo claro |
| T-D18 | **Entrada mínima provisional en T2** (T2.9): el texto tal como lo da Windows, Enter, Retroceso, Tab, Esc y las flechas. Lo demás (`AltGr`, teclas muertas, IME, atajos) sigue en T3.1, que la sustituye | Elegido por el autor (2026-11-27): sin escribir no se puede ver PSReadLine ni Claude Code reales, que A7 necesita |
| T-D19 | La barra de título propia **no tendrá el menú de diseños de ajuste** de Windows 11 (el que sale al dejar el ratón sobre maximizar). No se reemplaza el procedimiento de ventana de winit. T-D15 queda confirmada: se usa `winit` | Elegido por el autor (2026-11-27), tras la sonda T2.6. Ajustar arrastrando y con `Win`+flechas sí funciona |
| T-D20 | **El diseño nuevo de `design/` es la referencia** (ver «La referencia de diseño»). Trae: paleta gris neutra con acento **verde menta** en lugar del cian; **ANSI nuevos**, con el «blanco» (7 y 15) **gris oscuro en el tema claro**; la interfaz en **Segoe UI Variable** (13 px; 12 px los secundarios) y la salida en Cascadia Mono; el panel de agentes de 340 px **quita columnas** a la salida; las pestañas llevan el icono del agente que espera o terminó; el panel ordena Esperando, Trabajando, Terminado, Inactivo, Desconocido | Elegido por el autor (2026-11-27): «Este va a ser el nuevo diseño» |
| T-D21 | Para que la paleta nueva pase la prueba de 4,5:1 en el tema claro, dos ANSI se oscurecen lo mínimo: 9 `#C9372C` → **`#C2352A`** y 10 `#467A00` → **`#437600`** (4,52 y 4,53:1 sobre `raised`; antes 4,26 y 4,29). A simple vista no cambian | Propuesta del planificador (2026-11-27), aplicando la regla de contraste del plan; el autor puede volver a los del lienzo |
| T-D22 | **Editor de órdenes propio** (actualización del diseño, 2026-11-27). Con integración de la shell (OSC 133), y mientras la shell espera una orden, se escribe en una caja de Imperifex bajo la salida, no en la línea de la shell. La caja tiene el prompt arriba, varias líneas, una sugerencia en gris y estos atajos: `Enter` ejecuta, `Mayús`+`Enter` añade una línea, `→` acepta la sugerencia, `↑` trae el historial. La salida queda **pegada abajo**, junto a la caja. **Sin integración**, o con un programa corriendo (Claude Code, `ssh`, un REPL), no hay caja y las teclas van a la shell como siempre (imagen «Sin integración»). Deja sin efecto la fila «Sugerencia propia» de «Se va» | Elegido por el autor al actualizar el diseño (2026-11-27). Las preguntas que el dibujo no responde son A11 a A14 |
| T-D23 | Antes A11. En el editor, **`Tab` inserta 4 espacios**: no hay completado todavía; preguntárselo a la shell sería una tarea propia | Elegido por el autor (2026-11-27) |
| T-D24 | Antes A12. **Historial propio por perfil** en `%APPDATA%\Imperifex\history\<perfil>.txt`, hasta 10 000 órdenes; la sugerencia es la más reciente que empieza por lo escrito. No se leen los de PSReadLine ni bash. No se guarda lo que empieza por espacio, ni una orden igual a la anterior | Elegido por el autor (2026-11-27) |
| T-D25 | Antes A13. El editor viene **encendido**; `command_editor` en `settings.json` lo apaga, y **`Ctrl`+`Mayús`+`E`** lo apaga y enciende en la ventana. `shell_integration` apaga la integración | Elegido por el autor (2026-11-27); el atajo concreto lo puso Claude |
| T-D26 | Antes A14. Varias líneas van como **pegado delimitado** si la shell lo pidió; si no, a PowerShell **con `Mayús`+`Enter` reales** entre líneas (modo de entrada de ConPTY); a otra shell no se envían y el editor lo dice | Elegido por el autor (2026-11-27), tras la sonda: Windows PowerShell 5.1 no admite el pegado delimitado |
| T-D27 | Antes A9. La duración, el resultado y «Copiar salida» **nunca tapan texto** sin que se pida: se dibujan si sus celdas están vacías; si no, solo con el ratón sobre el bloque, encima y con el fondo del bloque | Elegido por el autor (2026-11-27) |
| T-D28 | Antes A10. Entre bloques **solo una línea**, en el borde entre dos filas; el bloque elegido ocupa filas enteras | Elegido por el autor (2026-11-27) |
| T-D30 | Cambia T-D28, tras verlo en uso. **Entre bloques hay espacio, como en el lienzo:** `S` (8 px) a cada lado de la línea, y el fondo del bloque elegido sobresale `S` arriba y abajo. No hay línea sobre un bloque sin nada escrito antes, ni sobre el elegido. La consola conserva sus filas y columnas: las que ya no caben salen por arriba y se ven con la rueda. El espacio existe mientras la salida va pegada abajo; con el editor apagado no hay (se saldrían filas por abajo) | Pedido del autor (2026-11-28): la línea quedaba pegada a las letras |
| T-D31 | Antes A8. Cada pestaña lleva **el título que pone el programa** (OSC 0); si no pone ninguno, el nombre del perfil | Elegido por el autor (2026-11-28) |
| T-D32 | Junto a la salida de un programa en pantalla completa **el ratón es del programa y los lados no cambian el tamaño** (ahí quedaban 0 px fuera de la salida). El ancho se cambia desde los lados y esquinas de las barras de título y de estado | Elegido por el autor (2026-11-28) |
| T-D33 | **Al cambiar el tamaño, las filas del historial no bajan a la pantalla.** Al crecer, quedan filas vacías debajo de lo que había; con la salida pegada abajo (T-D22) el historial se sigue viendo encima. Cambia lo que hacía T1.5. Motivo: ConPTY no guarda historial, toma esas filas por vacías y repinta encima, y lo bajado se perdía | Claude, por delegación del autor (2026-11-28); el autor puede revisarlo |
| T-D34 | Cierra A6. **Lo que se añade de Warp** (bloque T8): paneles divididos, `Ctrl`+`R` en las órdenes pasadas, renombrar pestañas, bloques dentro de SSH y de subshells, clic en una ruta de archivo para abrirla, zoom de la letra y otras shells. **Quedan fuera:** la IA de Warp, Warp Drive (no lo usa) y, de momento, los temas propios. Imperifex es para el autor, aunque se publique como código abierto | Elegido por el autor (2026-11-28) |
| T-D29 | `Tab` en el editor **completa rutas** desde la carpeta de la shell (`OSC 9;9`); sin palabra delante, inserta 4 espacios (cambia T-D23). No completa órdenes ni parámetros | Elegido por el autor (2026-11-27) |
| T-D35 | **Rediseño Arena** (`design/guia-de-estilos.md`, plan en `docs/REDESIGN_PLAN.md`): paleta Arena con acento menta `#00E5A8`, escala en rem enteros (0,5 a 4rem), Saira Condensed y Iosevka Charon Mono dentro del programa, cabecera de 3rem, bloques con fila de metadatos, editor con fila de contexto, panel de agentes de 24rem a la derecha, avisos breves y paleta. **Sustituye** a T-D8 (escala), T-D16 (Cascadia Mono), T-D20 (paleta gris, Segoe UI, panel de 340 px, radios), T-D27 y T-D30 (rótulos y espacio entre bloques) y a la línea de atajos de T-D22; la barra de estado sale. Las decisiones de detalle son P1 a P36 de ese plan | El autor entregó la guía (2026-12-03); las de detalle, Claude por delegación del autor el mismo día |
| T-D36 | **Sin cortes diagonales ni esquinas redondeadas**, salvo el logo: las piezas de la guía se quedan, rectas | Elegido por el autor (2026-12-03): con el panel de agentes los cortes se acumulan y la pantalla deja de ser tranquila |

## Decisiones abiertas (cada una se cierra antes de su bloque)

| # | Pregunta | Recomendación | Antes de |
|---|---|---|---|
| A7 | ¿Qué ancho damos a lo que ConPTY cuenta distinto (acentos sueltos, emojis compuestos, banderas)? Ver «Hechos medidos», T1.6 | Antes de decidir, ver en T2 qué pasa con PSReadLine y Claude Code reales. Candidata: contar como ConPTY, que es quien coloca el cursor en Windows; falta comprobar qué hacen los programas de WSL | T3 |
| A6 | ~~¿Qué otras funciones de Warp necesitas?~~ **Cerrada por T-D34** (2026-11-28). Lo que el día de uso del hito descubra que falta se añade a T8 | — | — |

## Fuera de este plan

- Motor de agentes propio, llamadas a API de modelos, claves y costos.
- Lanzar o definir agentes desde Imperifex, y responderles desde el panel.
- Sincronización, cuentas y telemetría.
- La IA de Warp: el modo agente, pedir órdenes en lenguaje natural, explicar errores (T-D34).
- Warp Drive: flujos de trabajo, cuadernos y variables guardados en la nube y compartidos (T-D34).
- Linux y macOS (la arquitectura no les cierra la puerta). WSL sí entra, como un perfil de shell.
- Temas hechos por el usuario, de momento (T-D34).

## Lo que dijo el bloque 1 del banco sobre el diseño (2026-11-25)

Los datos están en «Hechos medidos» de `docs/PLAN.md`. Esto es lo que toca a la terminal; ninguna decisión cambia todavía.

| Observado | Qué implica |
|---|---|
| La entrada de Warp la dibuja su propio editor, no el prompt de la shell | Con la shell nativa, cada tecla de Imperifex va y vuelve por ConPTY y PSReadLine. Su latencia al escribir en el prompt puede no ser comparable con la de Warp. **Decidir antes de T4 cuál es la vara**: la tecla en el prompt (lo que siente el usuario), la tecla dentro de un programa (compara el dibujo), o las dos (recomiendo las dos) |
| Warp muestra una sugerencia atenuada al escribir | En Imperifex la sugerencia la pone la shell (T-D1 no cambia; la caja propia sigue fuera). T3 comprueba que la de PSReadLine se ve bien en ambos temas. **Cambiado por T-D22:** con integración, Imperifex tiene su propio editor, como Warp. Así la latencia de escribir en el prompt sí se compara con la de Warp (T4) |
| Al abrir una ventana, Warp lanzó muchos procesos cortos de `powershell`, `git` y `gh` (se supone que para sus avisos de carpeta y rama; no comprobado) | T5.3: la barra de contexto no lanza procesos al abrir ni en cada prompt sin medir su coste |
| Al cerrar una ventana, su shell siguió viva cerca de un minuto | T3.4: al cerrar una pestaña, Imperifex decide y dice qué pasa con sus procesos; el panel de agentes no muestra los de pestañas cerradas |
| La pantalla principal presenta a 144 Hz y la duplicación entrega los frames en menos de 0,2 ms (p95) | Sirve para medir T-D6 y la latencia de Imperifex con la misma herramienta |

## Conceptos nuevos

| Tipo (en `imperifex-domain`) | Qué es |
|---|---|
| `Grid`, `Cell`, `Scrollback` | La pantalla y su historial |
| `TerminalEvent` | Lo que el motor avisa: título, carpeta, marca de orden, notificación |
| `ShellProfile` | Cómo se abre una shell, como dato |
| `CommandBlock` | Orden, filas que ocupa, duración y código de salida |
| `Settings` | Tema, idioma, fuente, perfiles, atajos; con `Default` |
| `ThemeChoice`, `Palette` | Lo elegido, y los colores resultantes |
| `Space` | Un paso de la escala de espaciado |
| `LanguageChoice`, `Language`, `strings!` | Lo elegido, el idioma resultante y los textos |
| `AgentSession`, `AgentState`, `AgentEvent` | Un agente en una pestaña y lo que le pasa |
| `Model`, `Action` | Lo que dibuja `ui` y lo que `ui` pide |

Crate nuevo: `imperifex-ui` (depende solo de `domain`), añadido a la tabla de la guarda.

## Diseño: tema

Regla pura: `resolve_theme(choice, system) -> Theme`. El sistema llega por un puerto (`SystemAppearance`), que también avisa cuando cambia.

Valores del diseño nuevo (T-D20), copiados del código del lienzo el 2026-11-27. Los de antes (cian, `#131315`…) quedan en el historial de git.

| Token | Oscuro | Claro | Uso |
|---|---|---|---|
| `background` | `#202020` | `#F4F4F5` | Ventana, barras, panel |
| `surface` | `#1A1A1A` | `#FFFFFF` | Salida |
| `raised` | `#2D2D2D` | `#E9E9EC` | Pestaña activa, tarjetas, bloque elegido, botón de la paleta |
| `text` | `#E4E4E4` | `#18181B` | Texto |
| `muted` | `#A6A6A6` | `#55555E` | Texto secundario, iconos de la barra |
| `accent` | `#6EE7C0` | `#006B54` | Prompt (si lo pinta Imperifex), cursor, selección |
| `ok` | `#A5D66F` | `#3D6B00` | Bien, trabajando |
| `warning` | `#F5C451` | `#7A5200` | Aviso |
| `error` | `#FF7B72` | `#B3261E` | Falló |
| `waiting` | `#C4A7FF` | `#6A3FC0` | El agente espera al autor |
| `selection` (nuevo, T3.3) | `#2F5B4D` | `#BFE1D9` | Fondo del texto seleccionado: `accent` mezclado con `surface`. `text` da al menos 4,5:1 sobre él; la letra de un programa que baje de 3:1 se cambia por `text` |
| `line` (nuevo) | `#383838` | `#DEDEE2` | Separador entre bloques y borde del panel. Es decoración: no lleva texto |
| `close_hover` (nuevo) | `#C42B1C` | `#C42B1C` | Fondo de cerrar al pasar el ratón, con la equis en `#FFFFFF` (5,66:1), como en Windows |
| `suggestion` (nuevo, T-D22) | `#949494` | `#686870` | Sugerencia en gris del editor, sobre `raised`. El lienzo trae `#858585` y `#74747D` (3,73 y 3,82:1); se ajustan lo mínimo para llegar a 4,5:1 (4,54 y 4,56), como en T-D21 |

Medido el 2026-11-27 con la fórmula de WCAG sobre los tres fondos de cada tema (`background`, `surface`, `raised`): los siete colores de texto dan **al menos 5,25:1** (el peor, `ok` claro). La prueba sigue exigiendo 4,5:1. El cursor (letra `surface` sobre `accent`) da 11,5:1 en oscuro y 6,5:1 en claro.

**ANSI del diseño nuevo** (sustituyen a los de los pasos de T2.2; con T-D21 aplicada):

| Índice | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
|---|---|---|---|---|---|---|---|---|
| Oscuro | `#5C5C5C` | `#FF7B72` | `#A5D66F` | `#F5C451` | `#7AA7FF` | `#E08BF0` | `#4CD7F6` | `#CACACA` |
| Claro | `#18181B` | `#B3261E` | `#3D6B00` | `#7A5200` | `#1F4FBF` | `#8A2E9E` | `#006781` | `#55555E` |

| Índice | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 |
|---|---|---|---|---|---|---|---|---|
| Oscuro | `#8C8C8C` | `#FFA198` | `#C2E89A` | `#FFD97A` | `#A5C3FF` | `#EDB1F7` | `#8BE6FA` | `#F4F4F5` |
| Claro | `#6B6B74` | `#C2352A` | `#437600` | `#8A5D00` | `#2B5FD9` | `#9E3BB3` | `#00708C` | `#3F3F46` |

Contraste medido (el peor de los tres fondos): índices 1 a 7 y 9 a 15, **al menos 4,52:1** en los dos temas; el 8, 4,10:1 en oscuro y 4,35:1 en claro. El 0 oscuro (`#5C5C5C`, 2,06:1) es el «negro», que se usa sobre todo como fondo. **El blanco del tema claro es gris oscuro** (T-D20): lo que un programa escribe en blanco se lee sobre blanco. Lo que pinta «negro sobre blanco» a propósito (`ESC[30;47m`) queda negro sobre gris oscuro, y lo sostiene el contraste mínimo (T-D17).

El estado nunca se dice solo con color: lleva también icono o palabra.

Además, cada tema tiene sus 16 colores ANSI. Los programas que mandan color de 24 bits suelen suponer un fondo: la terminal responde a la consulta del color de fondo (OSC 10/11) para que puedan adaptarse. Qué programas la usan se comprueba en T2.

## Diseño: espaciado

La idea se toma del `rem` de CSS, y **solo la idea** (T-D9): una base, normalmente 16, de la que salen las demás medidas. En Imperifex es código Rust: la base se define **una sola vez**, los pasos salen de ella y al dibujar son píxeles.

| Paso | En `rem` | Valor | Uso orientativo |
|---|---|---|---|
| `xs` | 0,25 | 4 | Entre un icono y su texto |
| `s` | 0,5 | 8 | Entre elementos relacionados |
| `m` | 0,75 | 12 | Relleno de botones y pestañas |
| `l` | 1 | **16 (base)** | Relleno de paneles, tarjetas y salida |
| `xl` | 1,5 | 24 | Entre grupos |
| `xxl` | 2 | 32 | Entre secciones, como en Ajustes |

- **Unidad:** píxeles lógicos, multiplicados por la escala de Windows (a 150 %, la base son 24 píxeles físicos). El resultado se redondea a píxel entero para que nada se vea borroso, y cambia al pasar la ventana a un monitor con otra escala.
- **En el código:** un `enum Space` en `domain`; `ui` no escribe márgenes ni rellenos como números sueltos. Si hace falta un paso más (48, 64), se añade a la escala.
- **No es espaciado:** bordes de 1 px, radios, iconos y tamaño de letra tienen sus propios valores.
- **La cuadrícula queda fuera:** dentro de la salida mandan las celdas, cuyo ancho y alto vienen de la fuente. La escala se aplica alrededor, no entre filas ni columnas. Lo que sobre al dividir el área en celdas queda como margen abajo y a la derecha.
- **Coste en la salida:** 16 a cada lado quita unas 3,5 columnas (celdas de 9 px a 100 %, medidas en T2.8). La pantalla alternativa sigue sin márgenes (T-D5).

## Diseño: medidas (del lienzo, 2026-11-27)

En píxeles lógicos a 100 %. Lo que es espacio usa `Space` (entre paréntesis); el resto son constantes con nombre en `ui/src/metrics.rs`.

| Parte | Medidas |
|---|---|
| Letra | Interfaz: `Segoe UI Variable Text` (si no está, `Segoe UI`), 13 px; secundarios y atajos, 12 px; títulos del panel, 14 px en peso 600. Salida: Cascadia Mono, 12 pt = 16 px, celda de 9×19. Iconos: Segoe Fluent Icons; el código de cada glifo se elige mirando la fuente y se anota en el commit |
| Barra de título | 40 de alto, fondo `background`, sangría izquierda (`S`). Pestaña: 32 de alto, radio 6, relleno lateral (`M`), letra de 12 px e icono de 14 (pedido del autor, 2026-11-28; el lienzo trae 13 y 16) a (`S`) del nombre, (`Xs`) entre pestañas. La activa va en `raised` con `text`; las demás, sin fondo y en `muted`. Icono de agente a la derecha del nombre: `waiting` si espera, `ok` si terminó. `+` de 32×32 y `⌄` de 24×32, juntos. Botón de la paleta: 28 de alto, `raised`, texto `muted` de 12 px con el atajo, relleno (`M`), a (`M`) de los botones de ventana. Botones de ventana: 46×40, iconos de 10 |
| Barra de contexto | 32 de alto, relleno lateral (`L`), (`Xl`) entre grupos, 12 px `muted`. Carpeta en Cascadia y en `text`, botón de copiar de 28×28 con radio 6. Rama y `↑N` en `text`; sin repositorio no se muestran |
| Salida | Fondo `surface`, (`L`) alrededor; en la pantalla alternativa, 0 |
| Bloques | Separador de 1 px en `line`, con (`S`) a cada lado (T-D30). Bloque elegido: fondo `raised`, radio 4, sobresale (`S`) a cada lado. En la fila de la orden, a la derecha y separados por (`M`): «Copiar salida» (solo en el elegido; 24 de alto, radio 4, fondo `surface`), la duración (12 px `muted`, coma decimal en español) y ✓ en `ok`, o ✗ y el código en `error` y en Cascadia. Ver A9 y A10. Con el editor (T-D22), la salida va **pegada abajo**: si sobran filas, el hueco queda arriba |
| Editor de órdenes (T-D22) | Bajo la salida y separado por 1 px en `line`, relleno (`M`) arriba y abajo y (`L`) a los lados, (`S`) entre la caja y los atajos. Caja: fondo `raised`, radio 8, relleno (`M`), (`S`) entre el prompt y el texto, borde de 1 px en `accent` cuando tiene el foco. El prompt en `accent` y en Cascadia 16/19 px, como la salida (lo sabe la integración: A de OSC 133 hasta B). El texto en `text`, el cursor en `accent`, la sugerencia en `suggestion`, y crece una fila por línea. Debajo, los atajos en 12 px `muted`, con la tecla en `text` y (`L`) entre uno y otro: «`Enter` ejecutar · `Mayús+Enter` línea nueva · `→` aceptar sugerencia · `↑` historial» |
| Panel de agentes | 340 de ancho, fondo `background`, borde izquierdo de 1 px en `line`, relleno (`L`), (`M`) entre partes. Cabecera: «Agentes», el atajo `Ctrl+Shift+A` y cerrar (28×28). Tarjetas a (`S`) entre sí: relleno (`M`), radio 8, fondo `raised`, y un borde de 1 px en `waiting` si espera. Dentro, a (`S`): nombre (600) con el estado a la derecha (icono de 16 y palabra, 12 px, 600, en su color: `waiting`, `ok`, `text`, `muted`, `muted`); «pestaña · carpeta» (12 px `muted`, carpeta en Cascadia); el aviso en `text` («sin datos» en `muted`); desde cuándo (12 px `muted`). Abajo, el enlace «Ajustes → Agentes» |
| Barra de estado | 28 de alto, relleno lateral (`L`), (`Xl`) entre grupos, 12 px `muted`. Izquierda: icono y perfil de la pestaña. Derecha: el botón de los contadores (trabajando en `ok`, esperando en `waiting`, el número en `text`; 24 de alto, radio 4, fondo `raised` con el panel abierto), que abre el panel, y los avisos con su campana |

## Diseño: idioma

- `domain::i18n` con la macro `strings!`: una clave sin los dos textos **no compila**.
- Regla pura: `resolve_language(choice, system_locale) -> Language`.
- Se traduce la interfaz: menús, ajustes, panel, avisos y errores que ve el usuario. La salida de los programas no se toca. Nombres propios y órdenes, tampoco.
- Plurales y números con función propia y pruebas (1 agente, 2 agentes).
- La CLI de la terminal usa el mismo idioma. El banco de medidas sigue en español.
- La interfaz se prueba con los dos textos: ninguno se corta al ancho mínimo de ventana.

## Diseño: agentes

### Qué muestra el panel

Una tarjeta por agente: nombre, pestaña, carpeta, estado, desde cuándo y su último aviso.

| Estado | Significa |
|---|---|
| `Working` | Está trabajando |
| `Waiting` | Pide una respuesta o un permiso |
| `Done` | Terminó su turno y no se ha visto |
| `Idle` | Abierto, sin nada pendiente |
| `Unknown` | Se detectó el proceso, pero no informa su estado |
| (desaparece) | El proceso salió |

Orden (T-D20): Esperando, Trabajando, Terminado, Inactivo, Desconocido. La pestaña del agente lleva también su icono cuando espera o terminó, para verlo con el panel cerrado. Un clic lleva a su pestaña. Abrir el panel quita columnas a la salida, como cambiar el tamaño de la ventana (con la espera de T2.9). Si la ventana no está a la vista, `Waiting` y `Done` pueden avisar en Windows (se apaga en Ajustes).

### De dónde salen los datos (sin verificar: lo confirma la sonda A0)

1. **Detección:** en el árbol de procesos de cada pestaña, las imágenes conocidas (lista como dato). Da «hay un agente», con estado `Unknown`. Los agentes que corren como `node` necesitan además su línea de órdenes; los de WSL pueden no verse.
2. **Avisos del propio agente:** sus ganchos (*hooks* de Claude Code; la notificación de Codex) ejecutan `imperifex agent-event`, que manda el evento a la ventana por una tubería con nombre. Cada pestaña define `IMPERIFEX_TAB` para saber de dónde viene.
3. **Respaldo:** campana y notificaciones por secuencias de la terminal, para agentes sin ganchos.

**Nunca** se adivina el estado leyendo el texto de la pantalla.

### Seguridad

- Activar la integración cambia la configuración del agente: se muestra el cambio exacto antes, se guarda copia, se lee de vuelta y se puede deshacer sin pisar cambios hechos después.
- El gancho no frena ni rompe al agente: si Imperifex no está, sale bien y en silencio.
- La tubería es solo para el usuario actual. Lo que llega es dato no confiable: tamaño máximo, formato estricto; solo cambia el estado de una tarjeta y nunca ejecuta nada.
- Del evento solo se toma tipo, pestaña y un aviso corto. No se guardan conversaciones.

---

## Bloques

Aquí quedan las tareas y su criterio. Antes de empezar cada bloque, el planificador añade sus pasos exactos (archivos, tipos y API) con lo que digan las sondas y la línea base. Una tarea = un commit; cada bloque termina en **PAUSA**.

### A0 · Sondas de agentes (se pueden adelantar; solo lectura)
| # | Tarea | Hecho cuando |
|---|---|---|
| A0.1 | Qué eventos dan los ganchos de la versión instalada de Claude Code y la notificación de Codex, qué datos traen y cuánto tardan. Se prueba con configuración temporal de un proyecto de prueba, sin tocar la del usuario | Tabla «evento → `AgentState`» con lo observado |
| A0.2 | Cómo se ve cada agente en el árbol de procesos (nativo, `node`, WSL) | Lista de reglas de detección, con lo que no se puede detectar |

Si no se puede saber cuándo un agente espera, **parar** y replantear el panel.

### T1 · Motor sin ventana

#### Pasos de T1.1 · `crates/imperifex-platform/examples/probe_conpty.rs`
Sonda desechable: no es código del producto y no abre ventanas.
1. Features nuevas de `windows` en `imperifex-platform`, solo estas: `Win32_System_Console`, `Win32_System_Pipes`, `Win32_System_Threading`, `Win32_Security` (la pide la firma de `CreatePipe` y `CreateProcessW`).
2. Crear: dos tuberías, `CreatePseudoConsole` de 80×25, lista de atributos con `PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE` y `CreateProcessW` con `EXTENDED_STARTUPINFO_PRESENT`. Se pone `STARTF_USESTDHANDLES` con manejadores vacíos: sin eso, una shell lanzada desde un proceso con la salida redirigida puede escribir en la del padre y no en la consola falsa (sin comprobar: lo dirá la sonda).
3. Leer en un hilo aparte desde antes de lanzar y hasta el fin de la tubería.
4. Casos, cada uno con su veredicto: (a) `cmd` y Windows PowerShell escriben una marca y se lee; (b) escribir en la tubería de entrada una orden y leer su resultado; (c) cambiar el tamaño y que la shell vea el nuevo; (d) OSC 7, OSC 133 (A, B, C y D con código de salida) y OSC 9, con final BEL y con final ESC `\`, cada una entre marcas de texto: ¿llegan intactas y en su orden respecto al texto?; (e) cerrar: la shell sale sola, cuánto tarda y que la lectura termina.
5. Imprimir también lo que ConPTY manda por su cuenta al arrancar (por si pregunta algo y espera respuesta).
6. **Nunca** `TerminateProcess`. Si una shell no sale al cerrar la consola en 5 s, la sonda lo dice con su pid.
7. Anotar los resultados en «Hechos medidos» de este plan.

#### Pasos de T1.2 · `crates/imperifex-domain/src/grid/`
Solo la pantalla visible, sin colores. Atributos, pantalla alternativa, regiones, insertar y borrar líneas o caracteres: T1.4. Historial, cambiar de tamaño y recordar qué filas se cortaron solas: T1.5.
1. `cell.rs`: `Cell`: un carácter, las marcas que no ocupan columna (sin reservar memoria si no hay) y si ocupa una columna, dos, o es la segunda de uno doble. Vacía = un espacio.
2. `mod.rs`: `Grid::new(columns, rows)`, con cada medida entre 1 y 1000. Cursor desde 0.
3. `print(c)`:
   - ancho según `unicode-width`; los caracteres de control no hacen nada;
   - ancho 0: se une a la celda recién escrita (si es la segunda de un doble, a la primera); sin ninguna a su izquierda en la fila, se descarta. Como mucho 8 marcas por celda: la entrada no es de fiar;
   - al escribir en la última columna el cursor no salta: queda el salto **pendiente** y lo hace el siguiente carácter. Mover el cursor lo anula;
   - un doble que no cabe en lo que queda de la fila salta antes y deja esa columna vacía; en una cuadrícula de 1 columna se descarta;
   - escribir sobre media letra doble borra también la otra mitad.
4. Movimientos: `carriage_return`, `line_feed` (baja; en la última fila desplaza todo y la de arriba se pierde), `backspace`, `tab` (cada 8, sin pasar de la última columna), `move_to(row, column)` recortado a la cuadrícula.
5. `erase_in_line` y `erase_in_display` con `Erase::{ToEnd, ToStart, All}`, incluida la celda del cursor. No mueven el cursor y nunca dejan media letra doble.
6. Lectura: `cell(row, column)`, `row_text(row)` sin los espacios del final y `text()`.
7. Pruebas de cada punto, y una con miles de operaciones al azar (semilla fija) tras las cuales ninguna fila tiene media letra doble y el cursor está dentro.

**Sin comprobar, para T1.6:** el ancho se calcula carácter a carácter. Los emojis compuestos (unidos con ZWJ, o con el selector `U+FE0F`) pueden ocupar en ConPTY otras columnas que aquí y descuadrar el cursor.

**Commit:** `feat(terminal): the grid: writing, cursor, scrolling and wide and combining characters`

#### Pasos de T1.3 · el intérprete
`vte` solo **parte** los bytes en trozos con forma. **Qué significa** cada uno lo decide `domain`, con pruebas que no necesitan `vte`.
1. Dependencia: `vte = { version = "0.15", default-features = false }`, usada solo en `imperifex-platform`. **Sin `std` a propósito:** con ella, una secuencia OSC sin final crece en memoria sin límite; sin ella se corta a 1024 bytes.
2. `domain/sequence.rs`: `Sequence`: carácter, control, CSI (parámetros, marcas intermedias y letra final), ESC y OSC. Puerto `SequenceParser` en `ports.rs`: los bytes llegan cortados por cualquier sitio y nada es un error.
3. `domain/interpret.rs`: `apply(grid, sequence)`:
   - controles: BS, HT, LF (VT y FF igual) y CR;
   - CSI sin marcas: `A B C D E F G d H f` (mover; un 0 o nada cuenta como 1 y las posiciones empiezan en 1), `J K` (borrar, 0 a 2) y `X` (borrar caracteres);
   - ESC `D` (bajar) y `E` (nueva línea);
   - **todo lo demás se ignora sin fallar**, incluidos color, `?9001`, `?1004` y `?25`. Color, modos, regiones, insertar, borrar y desplazar son T1.4; los eventos OSC, T5 y T6.
4. `platform/parser.rs`: `VteParser`, portátil. Una secuencia que `vte` marca como incompleta no se entrega. DCS se descarta.
5. Pruebas: bytes → cuadrícula, con el arranque de `cmd` visto en T1.1 (sin rutas personales); cortar la entrada en cualquier byte da lo mismo; bytes al azar no hacen fallar nada; una OSC de 1 MB llega recortada.

**Revisión de `unsafe` de `vte` 0.15.0 (2026-11-26):** cinco usos en `lib.rs`, correctos: un arreglo de `MaybeUninit` sin iniciar; su lectura solo hasta donde se llenó (16 como máximo); y tres conversiones de texto hasta donde la validación UTF-8 dijo que era válido. No se revisó el `unsafe` de sus dependencias `arrayvec` y `memchr`.

**Commit:** `feat(terminal): the bytes of a shell reach the grid, through vte behind our own port`

#### Pasos de T1.4 · estilos, pantalla alternativa, regiones y modos
1. `grid/style.rs`: `Color` (por defecto, índice 0 a 255 o RGB) y `Style` (color de letra, de fondo y atributos: negrita, tenue, cursiva, subrayado, parpadeo, inverso, oculto y tachado). Cada `Cell` guarda el suyo; la cuadrícula tiene el estilo con el que escribe. **Lo que se vacía queda con el color de fondo en uso**, como en xterm.
2. `Sequence::Csi` conserva los sub-parámetros (`38:2::r:g:b`) en un tipo `Params`.
3. `interpret/sgr.rs`: SGR (`m`), con los colores de 16, 256 y 24 bits en sus dos escrituras (`;` y `:`). El color del subrayado (58) se lee y se descarta.
4. Región de desplazamiento (`r`), con el desplazamiento al bajar y al subir (`ESC M`) y las órdenes `S T L M`; subir y bajar el cursor se detiene en sus bordes. Insertar y borrar caracteres (`@ P`), sin dejar media letra doble.
5. Guardar y recuperar el cursor con su estilo (`ESC 7`, `ESC 8`, `CSI s`, `CSI u`). Reinicio total (`ESC c`).
6. `domain/terminal.rs`: `Terminal`, la pantalla activa, la principal guardada mientras se usa la alternativa y los modos que lee la ventana. `interpret::apply` pasa a actuar sobre él.
7. Modos: `?1` (teclas de cursor de aplicación), `?6` (origen), `?7` (salto automático), `?25` (cursor visible), `?47`, `?1047`, `?1048`, `?1049` (pantalla alternativa y cursor), `?2004` (pegado delimitado) y `4` (insertar). La pantalla alternativa empieza vacía cada vez. Ratón y foco: T3.
8. Fuera: tabuladores configurables, juegos de caracteres de dibujo (`ESC ( 0`; sin comprobar que ConPTY los deje pasar, se verá en T1.6) y las respuestas a consultas (las contesta ConPTY; no se vio ninguna dirigida a la terminal).

**Commit:** `feat(terminal): colours and styles, the alternate screen, scroll regions and modes`

#### Pasos de T1.5 · historial y reajuste
1. Cada fila recuerda si su línea **sigue** en la siguiente porque no cupo, y si dejó vacía la última celda porque un carácter doble no entraba.
2. `grid/history.rs`: el historial **no guarda celdas**: cada línea es su texto, sus tramos de estilo y si sigue; una línea que termina pierde sus celdas vacías del final. Tiene límite (10 000 filas por defecto) y olvida lo más viejo.
3. Entra en el historial lo que sale **por arriba de la pantalla** al desplazarse (también con una región que empieza en la primera fila); no lo borrado con `ESC[M` ni lo que sale de una región más baja. `ESC[3J` lo vacía. La pantalla alternativa no tiene.
4. Reajuste (`resize`): une las líneas que siguen y las corta al ancho nuevo, historial incluido, sin tener nunca todo el historial como celdas. El cursor se queda en su texto; las filas vacías bajo el cursor no empujan texto al historial. La pantalla alternativa solo se recorta o se amplía.
5. Pruebas, una de ellas con texto al azar por una cadena de anchos que debe volver igual.
6. `examples/measure_history.rs` en `platform` (feature `Win32_System_ProcessStatus`): memoria privada y tiempos con un millón de líneas.

**Commit:** `feat(terminal): a history with a limit, and long lines that are cut again when the width changes`

#### Pasos de T1.6 · la sesión
1. Puertos `PtyLauncher` y `Pty` en `domain`: leer con espera, escribir, cambiar tamaño, saber si salió y con qué código, y cerrar la consola. **Nunca** se termina un proceso: cerrar la consola es lo que le pide salir.
2. `domain/command_line.rs`: juntar programa y argumentos en una línea de órdenes de Windows, con sus reglas de comillas y pruebas.
3. `app/session.rs`: `Session` une la consola, el intérprete y el `Terminal`: avanzar, escribir y cambiar el tamaño (de los dos). `app/headless.rs`: correr hasta que el programa salga, esperar 200 ms sin salida, cerrar y leer hasta el final; con un tiempo máximo, tras el cual se cierra la consola y se dice. Si sigue vivo 5 s después, se dice con su número de proceso.
4. `platform/pty`: el adaptador ConPTY, partiendo de la sonda T1.1. Un hilo lee y entrega por un canal con límite; `ClosePseudoConsole` va en otro hilo, para que se pueda seguir leyendo mientras cierra.
5. Orden `imperifex run --headless [--columns N] [--rows N] [--timeout S] [--history] -- <programa> [argumentos]`: escribe la pantalla (con `--history`, también el historial). Sale con 0 solo si el programa salió con 0.
6. Comprobar con programas reales: que 5000 líneas lleguen todas y en orden; **qué ancho da ConPTY a los emojis compuestos** frente al nuestro (`examples/probe_widths.rs`); y si deja pasar los dibujos de `ESC ( 0`.

**Commit:** `feat(terminal): a real shell in a pseudoconsole, and run --headless prints its screen`

#### Pasos de T1.7 · perfiles de shell
1. `domain/shell.rs`: `ShellProfile` como tabla de datos (`pwsh`, `powershell`, `cmd`, `wsl`): programa, lo que va antes de una orden y cómo se le entrecomilla. `cmd` no sigue las reglas comunes: va con `/s /c` y la orden entre comillas, sin escapar.
2. `run --headless --profile <perfil> -- "<orden>"`: una sola orden, escrita para esa shell. Un perfil desconocido dice cuáles hay; una shell que no arranca se nombra.
3. Cómo se abre cada una **sin** orden (la sesión interactiva) se añade en T3.4, que es quien lo usa.
4. Correr cada perfil instalado, con comillas, una tubería y un código de salida.

**Commit:** `feat(terminal): shell profiles as data, and run --headless --profile`
| # | Tarea | Hecho cuando |
|---|---|---|
| T1.1 | Sonda ConPTY: crear, leer, escribir, cambiar tamaño, cerrar; ¿pasan intactas y en orden las secuencias OSC 7, 133 y 9? | Hechos anotados. Si OSC 133 no sirve, se replantea T5 **antes** de seguir |
| T1.2 | `Grid` y `Cell`: escritura, cursor, desplazamiento, anchos dobles y combinados | Pruebas |
| T1.3 | Puerto del intérprete y su adaptador (A1) | Secuencias de ejemplo dan la cuadrícula esperada; entradas basura no hacen caer el programa |
| T1.4 | Atributos y colores, pantalla alternativa, regiones y modos | Pruebas |
| T1.5 | Historial con límite y reajuste de líneas | Pruebas; memoria medida con 1 millón de líneas |
| T1.6 | Adaptador ConPTY y servicio de sesión | `imperifex run --headless` vuelca la pantalla de una orden real |
| T1.7 | Perfiles de shell como datos: PowerShell 7, Windows PowerShell, cmd, WSL | Cada uno que esté instalado corre en `--headless` |

### T2 · Ventana, dibujo, tema e idioma

Pasos escritos el 2026-11-27 (Opus), con T1 terminado y A2 a A5 cerradas (T-D13 a T-D18).

**Cómo encaja (vale para todo el bloque):**

```
 binario (winit: ventana y bucle; solo traduce eventos y conecta)
   │  eventos de winit → tipos de domain (Pointer, KeyInput, tamaño, escala)
   ▼
 app::window::Core ── tick() / model() / apply(Action)   (servicios, solo puertos)
   │ Model                          ▲ Action
   ▼                                │
 ui::frame(&Model, &Pointer, &dyn TextMeasure) → Frame { draw: DrawList, actions, terminal_area }
   │
   ▼
 platform: D3dRenderer (puerto Renderer): DrawList de la interfaz + la cuadrícula del Terminal
           DirectWriteText (puerto TextMeasure, y rasteriza glifos para el atlas)
```

- `ui` no dibuja la cuadrícula celda a celda: dice **dónde** va (`terminal_area`) y el renderizador la lee del `Terminal`. Una lista de 12 000 textos por frame sería el cuello de botella.
- Los colores de una celda (índice, por defecto, inverso, atenuado, oculto, contraste mínimo) los decide una función pura de `domain`; el renderizador solo la llama.
- La ventana dibuja solo cuando algo cambia (T-D6): `ControlFlow::Wait`, y se pide un redibujo solo por salida de la shell, entrada, tamaño, escala o tema.
- Las tareas **🖥** abren ventanas: regla 9 de `docs/PLAN.md` (permiso del autor en esa sesión y aviso antes).

#### Pasos de T2.1 · `crates/imperifex-domain/src/i18n/`
1. `mod.rs`: `LanguageChoice { System, Spanish, English }` (con `Default` = `System`) y `Language { Spanish, English }`. Regla pura `resolve_language(choice, system_locale: Option<&str>) -> Language`: con `System`, una etiqueta que empiece por `es` (sin distinguir mayúsculas: `es`, `es-MX`, `es-419`, `es-ES`) da español; cualquier otra, o ninguna, inglés.
2. `strings.rs`: la macro `strings!` declara `pub enum Text` y `pub fn text(language, Text) -> &'static str`. Cada entrada es `Clave { es: "…", en: "…" }`: si falta uno de los dos, **no compila** (el patrón de la macro exige los dos). Una prueba `compile_fail` en la documentación lo demuestra.
3. Textos de T2, y solo esos: el nombre de la app; los cuatro botones de la ventana (`Minimizar`, `Maximizar`, `Restaurar`, `Cerrar`); los avisos de ajustes dañados y de fuente no encontrada (T2.3, T2.8); la shell que no arranca (T2.9).
4. `plural.rs`: `count(language, n, Noun) -> String` («1 agente», «2 agentes», «0 agentes»; «1 agent», «2 agents»). En T2 solo existe `Noun::Agent`, para probar la regla.
5. `number.rs`: `decimal(language, value, digits) -> String`: coma en español, punto en inglés (como escribe este plan). Sin separador de miles.
6. Pruebas de cada regla. Una prueba recorre todas las claves y comprueba que ningún texto está vacío.

**Commit:** `feat(terminal): texts in Spanish and English, and the rule that picks one`

#### Pasos de T2.2 · tema, colores y espaciado (`domain`)
1. `theme/mod.rs`: `ThemeChoice { System, Dark, Light }` (`Default` = `System`), `Theme { Dark, Light }` y `resolve_theme(choice, system_dark: Option<bool>) -> Theme`; si no se sabe el del sistema, oscuro.
2. `theme/palette.rs`: `Rgb(u8, u8, u8)` y `Palette` con los diez tokens de «Diseño: tema» y `ansi: [Rgb; 16]`. `palette(theme) -> &'static Palette`, con estos ANSI (propuestos el 2026-11-27; medidos con la fórmula de WCAG: los índices 1 a 6 y 9 a 14 dan al menos **5,0:1** sobre los tres fondos de su tema, y el 8, al menos 3,2:1):

   | Índice | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
   |---|---|---|---|---|---|---|---|---|
   | Oscuro | `#1C1C1F` | `#FF7B72` | `#4ADE9B` | `#F5C451` | `#6CA8FF` | `#C4A7FF` | `#4CD7F6` | `#C8C8CE` |
   | Claro | `#18181B` | `#B3261E` | `#0F6B42` | `#7A5200` | `#1F5FBF` | `#6A3FC0` | `#006781` | `#E4E4E7` |

   | Índice | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 |
   |---|---|---|---|---|---|---|---|---|
   | Oscuro | `#6B6B75` | `#FFA198` | `#7EEDB8` | `#FFD97A` | `#9CC5FF` | `#DCCBFF` | `#8BE6FA` | `#F4F4F5` |
   | Claro | `#55555E` | `#9E1F18` | `#0B5C38` | `#664400` | `#1A50A3` | `#5A33A8` | `#00576E` | `#FFFFFF` |

   Negro (0) y blanco (7, 15) conservan su sentido en los dos temas: hay programas que pintan «blanco sobre negro» a propósito. Lo ilegible lo arregla el paso 4.
3. `theme/contrast.rs`: `luminance(Rgb)` y `contrast(a, b) -> f32` (WCAG 2). Prueba: los siete tokens de texto dan al menos 4,5:1 sobre los tres fondos de su tema; los ANSI, lo del paso 2.
4. `theme/cell_colors.rs`: `cell_colors(style, palette, adjust_contrast: bool) -> (Rgb, Rgb)` (letra, fondo): por defecto = `text` y `surface`; índices 0 a 15 de la paleta, 16 a 255 del cubo de xterm y los grises; inverso cambia letra y fondo; atenuado mezcla la letra al 50 % con el fondo; oculto = letra igual al fondo. Después, **T-D17**: por debajo de 2:1 la letra se acerca al blanco o al negro hasta 3:1 (no con oculto). Pruebas: cada caso, el de PSReadLine en tema claro (`97` atenuado sobre `#FFFFFF` acaba en 3:1 o más) y que un par con 2:1 o más no cambia.
5. `space.rs`: `enum Space { Xs, S, M, L, Xl, Xxl }`, `const BASE: f32 = 16.0` (la única vez que aparece), `Space::rem()` (0,25 a 2) y `Space::px(scale) -> u32`, redondeado. Pruebas a 1,0, 1,25 y 1,5 (`L`: 16, 20, 24; `Xs`: 4, 5, 6).

**Commit:** `feat(terminal): dark and light palettes with their ANSI colours, a minimum contrast, and the spacing scale`

#### Pasos de T2.3 · `Settings`
1. `domain/settings.rs`: `Settings { theme, language, font: FontSettings { family: String, size: f32 }, shell: Option<String>, adjust_contrast: bool }`, `Default` = `System`, `System`, `Cascadia Mono` a **12 pt** (como Windows Terminal), sin shell elegida (T2.9 prueba `pwsh` y luego `powershell`) y contraste mínimo encendido. Serde con `#[serde(default)]` en cada campo, y un campo `version: u32` (hoy 1).
2. Lectura tolerante, pura: `Settings::read(text) -> Read { settings, damaged: bool }`. JSON inválido → `Default` y `damaged`. Un campo de tipo equivocado o un valor fuera de rango (tamaño fuera de 6 a 72, tema desconocido) se cambia por su valor por defecto **y el resto se conserva**: se lee campo a campo desde `serde_json::Value`. Los campos desconocidos se ignoran. `Settings::write() -> String`, con sangría.
3. Puerto `SettingsStore` en `ports.rs`: `load() -> Result<Option<String>, String>` (`None` = no existe), `save(text)`, `keep_damaged(text) -> Result<String, String>` (devuelve dónde la guardó).
4. `app/settings.rs`: `SettingsService::load(store) -> (Settings, Option<Notice>)`: dañado → copia y aviso; ausente → valores por defecto sin escribir nada. `save` solo escribe si algo cambió. Pruebas con un doble que anota lo que le piden.
5. `platform/settings_file.rs`, solo `std`: `%APPDATA%\Imperifex\settings.json` (la carpeta se crea). Escritura atómica: `settings.json.tmp`, `sync_all`, `std::fs::rename` (en Windows es `MoveFileExW` con reemplazo). La copia dañada va a `settings.damaged.json`, o `settings.damaged-2.json` y siguientes, sin pisar ninguna. Pruebas en una carpeta temporal propia, nunca en `%APPDATA%`.

**Commit:** `feat(terminal): settings with defaults, read leniently and written atomically`

#### Pasos de T2.4 · el sistema: tema e idioma
1. Puertos: `SystemAppearance { fn dark(&self) -> Result<bool, String>; fn watch(&self, changed: Wake) -> Result<(), String> }` y `SystemLanguage { fn locale(&self) -> Option<String> }`. `Wake = Arc<dyn Fn() + Send + Sync>` va en `ports.rs` (lo usa también T2.9).
2. `platform/appearance.rs`: lee `AppsUseLightTheme` (DWORD) de `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize` con `RegGetValueW`; si no existe, oscuro. `watch`: un hilo con `RegNotifyChangeKeyValue` sobre esa clave (`REG_NOTIFY_CHANGE_LAST_SET`, con evento), que llama a `changed` y vuelve a esperar; la clave se cierra con un `Drop`. No depende de la ventana: winit tiene su `ThemeChanged`, pero solo si no se fija el tema de la ventana, y se probaría tarde.
3. `platform/language.rs`: el primer idioma de `GetUserPreferredUILanguages(MUI_LANGUAGE_NAME)` (el de la interfaz de Windows, no el formato regional). La lista doble terminada en nulo se decodifica en código portátil con pruebas.
4. Features nuevas de `windows`: `Win32_System_Registry` y `Win32_Globalization`. Comprobar las firmas (regla 6).
5. La CLI usa el idioma (`docs/TERMINAL_PLAN.md`, «Diseño: idioma»): `HELP` y los errores de `Command::parse` y `run` pasan a `strings!`; `Command::run` recibe el `Language`, resuelto en el binario con `Settings` (T2.3) y `SystemLanguage`. Las pruebas actuales de la CLI siguen en español pasándole `Language::Spanish`; una nueva comprueba la ayuda en inglés.
6. `examples/watch_appearance.rs` en `platform`: imprime el tema y el idioma, y cada cambio durante 60 s. **A mano:** cambiar de oscuro a claro en Ajustes de Windows y anotar cuánto tarda en llegar.

**Commit:** `feat(terminal): the system's light or dark mode and language, and the command line speaks it`

#### Pasos de T2.5 · `crates/imperifex-ui`
1. Crate nuevo, solo con `imperifex-domain`; `#![forbid(unsafe_code)]` y `[lints] workspace = true`. Fila en la guarda: `("imperifex-ui", &["imperifex-domain"])`. El binario podrá depender de él y de `winit` (fila del binario: `+ "imperifex-ui", "winit"`).
2. Tipos que cruzan capas, en `domain`:
   - `draw.rs`: `Rect { x, y, width, height }` en píxeles físicos (`i32`/`u32`), `DrawList { rects: Vec<(Rect, Rgb)>, texts: Vec<TextRun> }` y `TextRun { x, y, text, color, font: UiFont }`, con `UiFont { Text, Icons }`.
   - `view.rs`: `Model { title, language, palette: &'static Palette, scale, window: (u32, u32), maximized, focused }`, `Action { Minimize, ToggleMaximize, Close, Drag, Resize(Edge), SystemMenu }`, `Edge` (ocho bordes) y `Pointer { position: Option<(i32, i32)>, pressed, released, double_click, right_click }`.
   - Puerto `TextMeasure`: `width(&self, text, UiFont, scale) -> u32` y `line_height(UiFont, scale) -> u32`.
3. `ui/src/lib.rs`: `frame(&Model, &Pointer, &dyn TextMeasure) -> Frame { draw, actions, terminal_area: Rect, cursor: CursorIcon }`. En T2.5 solo existe una función de prueba que arma un rectángulo con relleno `Space::L`: la barra de título real es T2.7.
4. `ui/src/layout.rs`: `inset(rect, Space, scale)` y `row(...)`: **toda** función de márgenes y rellenos recibe `Space`, nunca un número, para que lo impida el compilador. Los tamaños que no son espacio (alto de la barra, ancho de un botón, borde de 1 px) son constantes con nombre en `ui/src/metrics.rs`, en píxeles lógicos.
5. Guardas nuevas en `architecture.rs`, cada una probada rompiéndola una vez a mano (y anotado en el commit):
   - `ui_has_no_loose_colours`: en el código de producción de `ui` no aparecen `Rgb(`, `#` seguido de 6 dígitos hexadecimales ni `0x` con 6 u 8.
   - `ui_has_no_loose_visible_text`: en `ui` no hay literales de texto salvo `""`; los textos llegan por `Text` o del `Model`.
6. Pruebas de `layout` y de que `frame` no da acciones sin puntero.

**Commit:** `feat(terminal): the interface crate, with guards against loose colours and texts`

#### Pasos de T2.6 · 🖥 sonda de winit (T-D15)
Sonda desechable en `apps/imperifex/examples/probe_titlebar.rs`, con la técnica de Luminifex (`with_decorations(false)`, `with_undecorated_shadow(true)`, `drag_window`, `drag_resize_window`, `show_window_menu`). Dependencia nueva: `winit = "0.30"` en `[workspace.dependencies]`, usada solo por el binario (`raw-window-handle` llega reexportado por winit: no es una dependencia más). La sonda no dibuja nada: basta con que se vean el borde y la sombra de la ventana.
1. Una ventana sin barra del sistema; una franja de 40 px lógicos arriba hace de barra (arrastrar = `drag_window`, doble clic = maximizar o restaurar, clic derecho = `show_window_menu`) y 8 px en cada borde redimensionan.
2. Lista, con veredicto «sí / no / parcial» y lo que se vio:
   - (a) mover; (b) arrastrar al borde de la pantalla y a una esquina ajusta la ventana (Aero Snap); (c) `Win`+flechas; (d) **menú de diseños de ajuste** al pasar el ratón sobre el botón de maximizar (Windows 11). Se espera **no**: winit 0.30.13 no responde a `WM_NCHITTEST` con `HTMAXBUTTON` (leído en su código el 2026-11-27);
   - (e) maximizada ocupa justo el área de trabajo, sin tapar la barra de tareas ni dejar píxeles fuera; (f) minimizar y restaurar desde la barra de tareas; (g) `Alt`+`Espacio`;
   - (h) pasar a `\\.\DISPLAY2` y volver; si los dos monitores tienen la misma escala, cambiar la de uno al 125 % solo durante la prueba y anotar si llega `ScaleFactorChanged` con el tamaño propuesto;
   - (i) la sombra y las esquinas redondeadas de Windows 11.
3. Anotar en «Hechos medidos».
4. **Si algo de (a) a (i) falla**, parar y preguntar al autor (T-D15). Si solo falla (d), la propuesta es reemplazar el procedimiento de la ventana de winit (`SetWindowLongPtrW` con `GWLP_WNDPROC`, llamando al de winit con `CallWindowProcW`) para responder `HTMAXBUTTON` sobre el botón: unas pocas líneas de `unsafe` en `platform`. La otra opción es vivir sin ese menú.

**Commit:** `docs(plan): what winit allows for our own title bar` (con la sonda).

#### Pasos de T2.7 · 🖥 la ventana con su barra
1. `platform/render/`: `D3dRenderer`, que implementa el puerto `Renderer` (`resize(width, height)`, `draw(&DrawList, Option<TerminalPicture>) -> Result<(), String>`; `TerminalPicture` se usa desde T2.9). Recibe la ventana como `isize` (el `HWND` que el binario saca de `raw-window-handle` vía winit). Partir de `dockview-platform/src/render` y `ui_gpu.rs`: dispositivo D3D11, cadena de intercambio `FLIP_DISCARD` con 2 búferes, `ResizeBuffers` al cambiar el tamaño, `Present(1, 0)`, y sombreadores HLSL compilados al arrancar con `D3DCompile`.
2. Dibujo por instancias: un rectángulo = una instancia (posición, tamaño, color, coordenadas en el atlas y si es glifo); el sombreador de vértices lo abre en 4 esquinas con `SV_VertexID`. Mezcla alfa normal. El atlas (T2.8) ya existe vacío: textura `R8_UNORM` de 2048×2048.
3. Features nuevas de `windows`: `Win32_Graphics_Direct3D`, `Win32_Graphics_Direct3D_Fxc`, `Win32_Graphics_Direct3D11`, `Win32_Graphics_Dxgi`, `Win32_Graphics_Dxgi_Common`, `Win32_Graphics_Dwm` (esquinas y borde, como `set_window_frame` de Luminifex).
4. `ui/src/titlebar.rs`: la franja (tokens `background` y `raised`), el espacio de las pestañas (vacío hasta T3.4) y los tres botones (46 × 40 px lógicos; cerrar se pone rojo `error` al pasar). Devuelve `Action::Drag` al pulsar en la franja, `ToggleMaximize` con doble clic, `SystemMenu` con clic derecho y `Resize(edge)` en los 8 px del borde (sin borde si está maximizada). Los iconos llegan en T2.8; hasta entonces, rectángulos.
5. `app/window.rs`: `Core` con `Settings`, `Theme` y `Language` resueltos, tamaño, escala, `maximized` y `focused`; `model()`, `apply(Action) -> Vec<WindowCommand>` (lo que el binario pide a winit) y `system_theme_changed()`. Pruebas con dobles: un cambio de tema del sistema con `ThemeChoice::System` cambia la paleta del `Model`; con `Dark`, no.
6. Binario: con `imperifex` sin argumentos (o `imperifex window`; hoy sin argumentos es la ayuda: pasa a abrir la ventana, y `help` sigue) se abre la ventana. `src/window/` traduce eventos de winit a `Pointer`, tamaño y escala, llama a `ui::frame` y al renderizador, y ejecuta los `WindowCommand`. `EventLoopProxy` lleva a la ventana el aviso de `SystemAppearance::watch`. Tamaño mínimo: 640 × 400 lógicos.
7. Se dibuja solo con un evento que lo pida; anotar el uso de CPU con la ventana quieta 60 s (Administrador de tareas o `footprint` del banco).
8. Comprobar a mano (a) a (i) de T2.6 con la barra real (salvo (d), T-D19), más: cambiar el tema de Windows con la ventana abierta y verla cambiar sin reiniciar.

**Commit:** `feat(terminal): a window with its own title bar, drawn with Direct3D 11 only when something changes`

#### Pasos de T2.8 · 🖥 texto con DirectWrite
1. `platform/text/`: `DirectWriteText`, que implementa `TextMeasure` y da al renderizador los glifos. Feature nueva: `Win32_Graphics_DirectWrite`.
   - Fuente: `GetSystemFontCollection` y `FindFamilyName("Cascadia Mono")` (o la de `Settings`); si no está, `Consolas` y el aviso de T2.1, una vez. Negrita y cursiva con `GetFirstMatchingFont` (en Windows 11 es una fuente variable: comprobar que da las caras negrita y cursiva, y anotarlo).
   - Iconos: `Segoe Fluent Icons` (en Windows 11, `SegoeIcons.ttf`), y si no está, `Segoe MDL2 Assets`. Minimizar `U+E921`, maximizar `U+E922`, restaurar `U+E923`, cerrar `U+E8BB`.
   - Carácter que no está en la fuente: `IDWriteFactory2::GetSystemFontFallback` y `MapCharacters`. Los emojis se dibujan **en un color**, el de la letra: el color de los emojis queda fuera de T2 (anotado para T5.5).
2. Medida de la celda, pura y probada en `domain` (`cell_size(metrics, size_pt, scale) -> CellSize { width, height, baseline }`), con los datos de `DWRITE_FONT_METRICS` y el avance del glifo `0`: tamaño en px = puntos × escala × 96 / 72; ancho, alto (`ascent + descent + lineGap`) y línea base redondeados a píxel entero.
3. Rasterizado: `IDWriteFactory2::CreateGlyphRunAnalysis` con antialias en **escala de grises** (`DWRITE_TEXT_ANTIALIAS_MODE_GRAYSCALE`, modo `NATURAL_SYMMETRIC`) y `CreateAlphaTexture` con `DWRITE_TEXTURE_ALIASED_1x1`: un byte por píxel, que va al atlas. ClearType queda fuera: depende del fondo, y la sombra y los temas lo complican.
4. Atlas (`domain/atlas.rs`, puro): `GlyphKey { glyph, font_face, bold, italic, size }` → lugar en la textura, por estantes (*shelf packing*). Lleno: se vacía entero y se rehace en el siguiente frame (se anota con `log_info!`). Pruebas del empaquetado y del vaciado.
5. La barra de título usa el texto: nombre de la app e iconos de los botones, cada botón con su texto de ayuda en el idioma elegido (`Text::Minimize`…) dibujado al pasar el ratón 600 ms; si cuesta, la ayuda pasa a T3 y se dice.
6. Al cambiar de escala (otro monitor) se mide de nuevo la celda y se vacía el atlas.

**Commit:** `feat(terminal): text and icons with DirectWrite, in a glyph atlas`

#### Pasos de T2.9 · 🖥 la shell en la ventana
1. **Refactor primero, con las pruebas sin tocar salvo la construcción:** `Session` pasa a tener su propio `Box<dyn SequenceParser>` (no un `&mut` con vida), y `Shells` da una fábrica `new_parser: &dyn Fn() -> Box<dyn SequenceParser>`: cada pestaña de T3.4 tendrá el suyo.
2. `PtyLauncher::start` recibe un `Wake` (T2.4). El adaptador ConPTY lo llama tras dejar salida en el canal, **solo si no hay ya un aviso pendiente** (`AtomicBool` que `read` baja): una ráfaga no inunda la ventana de avisos. `headless` pasa uno que no hace nada.
3. Daños en `Grid`: `take_damage() -> Damage { rows: Vec<bool> }` (o `all`), puesto por cada escritura, borrado, desplazamiento, cambio de tamaño y cambio de pantalla. Prueba al azar (semilla fija): tras cada operación, toda fila cuyo contenido cambió está marcada.
4. `app/window.rs`, `Core::tick(clock)`: lee la salida hasta que no haya más o hasta **8 ms**; si quedó salida, pide otro `tick` justo después del dibujo. El dibujo se pide solo si hubo daños o se movió el cursor.
5. Abrir la shell: `Settings.shell`, o si no hay, `pwsh` y luego `powershell`, con solo su programa (sin orden). Eso es lo mínimo que T2 necesita; argumentos, carpeta y variables de la pestaña siguen en T3.4. Si no arranca ninguna, el aviso de T2.1 dentro de la ventana.
6. Cambio de tamaño: la ventana se redibuja al momento (la cuadrícula vieja recortada, o con fondo `surface` donde sobra), y el `Terminal` y la consola se ajustan cuando el tamaño lleva **100 ms** sin cambiar (regla pura en `domain/resize_wait.rs`, con pruebas; el `Core` pide un `WaitUntil`). Medir cuánto tarda `Terminal::resize` con las 10 000 filas por defecto llenas, y anotarlo.
7. Renderizador: `TerminalPicture { terminal, area, palette, adjust_contrast, cell }`. Una instancia por fondo distinto del de la ventana y una por glifo. Las instancias de cada fila se guardan y solo se rehacen las de las filas dañadas; se sube todo con `Map(WRITE_DISCARD)`. Los anchos dobles ocupan dos celdas. Subrayado y tachado como rectángulos de 1 px por escala. Cursor: bloque `accent` con el carácter encima en `surface`; hueco si la ventana no tiene el foco; nada si `?25` lo ocultó. **Sin parpadeo** (T-D6).
8. La cuadrícula va dentro de `terminal_area` con `Space::L` alrededor; en la pantalla alternativa sin márgenes (T-D5). Lo que sobre al dividir en celdas queda abajo y a la derecha.
9. **Entrada mínima (T-D18)**: el binario traduce `KeyEvent` de winit a `domain::input::KeyInput { text: Option<String>, key: Option<NamedKey> }`, y la regla pura `bytes(KeyInput, Modes) -> Vec<u8>` da: el texto en UTF-8; Enter `\r`; Retroceso `\x7f`; Tab `\t`; Esc `\x1b`; flechas `ESC[A`… o `ESCOA`… con `application_cursor_keys`. Nada más. Pruebas de la tabla.
10. Con la ventana quieta y la shell en reposo, ningún dibujo (contarlos con un contador en `log_info!` al cerrar, o el uso de CPU durante 60 s, anotado).

**Commit:** `feat(terminal): a shell in the window: damaged rows, cursor, colours, a minimal keyboard and a resize that waits`

#### Pasos de T2.10 · 🖥 el diseño nuevo en lo ya hecho (T-D20, T-D21)
Va después del commit de T2.9 y antes de mirar programas reales: así T2.11 los mira ya con los colores definitivos.
1. `domain/theme/palette.rs`: los tokens y los ANSI de «Diseño: tema». Tokens nuevos `line` y `close_hover`, y la letra blanca de cerrar como token `on_close_hover`: la guarda prohíbe colores sueltos en `ui`.
2. Pruebas de contraste (`theme/contrast.rs`): los tokens de texto siguen en 4,5:1. Los ANSI 1 a 7 y 9 a 15 pasan de exigir 5,0 a exigir **4,5:1** sobre los tres fondos de su tema, y el 8 pasa de 3,2 a **4,0**. Lo que se mide cambia (el 7 y el 15 del tema claro ya no son blancos), así que cambiar los umbrales es parte de la tarea y se dice en el commit. Una prueba nueva: con la paleta clara, `ESC[37m` sobre `surface` se lee sin que actúe T-D17.
3. Letra de la interfaz: `Segoe UI Variable Text`, con `Segoe UI` de reserva (hoy es `Segoe UI`, en `platform/src/text`). Tamaños de «Diseño: medidas» como constantes de `ui/src/metrics.rs`.
4. `ui/src/titlebar.rs` según «Diseño: medidas»: la pestaña de la shell abierta (icono y nombre del perfil, en `raised`), y cerrar en `close_hover`. Lo que aún no hace nada **no se dibuja**: `+`, `⌄` y el botón de la paleta llegan con T3.4 y T5.4. Con eso no hay botones muertos.
5. Barra de estado mínima (28 px, abajo): solo el icono y el nombre del perfil. Los contadores de agentes llegan con T6.4 y los avisos con su tarea. Así el área de la salida ya tiene su alto definitivo.
6. A mano, con el autor: la ventana junto a `Oscuro · español · panel de agentes.png`, `Claro · español.png` y `Light · English.png`, mirando solo lo que existe (barra de título, salida, barra de estado). Lo que difiera se arregla o se anota en «Hechos medidos».

**Commit:** `feat(terminal): the new design's colours, type and bars`

#### Pasos de T2.11 · 🖥 programas reales y la respuesta del color de fondo
1. OSC 10 y 11 con `?`: `Terminal` guarda respuestas pendientes (`take_replies() -> Vec<u8>`), `interpret` responde `ESC]11;rgb:rrrr/gggg/bbbb ESC\` con el `surface` del tema (y `text` para el 10), y `Core` las escribe en la consola. El `Terminal` recibe los dos colores al crearse y al cambiar el tema. **Antes**, comprobar con `run --headless` y un `printf` de la consulta si ConPTY la deja pasar hasta nosotros; si la contesta él o la borra, no se programa y se anota.
2. Mirar con el autor, en los dos temas: el prompt y la sugerencia de PSReadLine, `git log --color`, `Get-ChildItem` en color, una aplicación de pantalla completa (`edit`, o `vim` si está) y **Claude Code**. Anotar en «Hechos medidos» lo que se ve mal, y para A7 si el cursor se descuadra con textos de la tabla de T1.6 (emojis, banderas, acentos sueltos).
3. Medidas anotadas, una ejecución cada una: CPU y memoria en reposo 60 s; frame con la pantalla entera cambiando (`cmd /c dir /s C:\Windows` unos segundos); `Terminal::resize` de T2.9.
4. `ARCHITECTURE.md`: `imperifex-ui` en la tabla y el dibujo de capas; «Estado».

**Commit:** `feat(terminal): answer the background colour query, and what real programs look like`

| # | Tarea | Hecho cuando |
|---|---|---|
| T2.1 | `i18n` con `strings!` y `resolve_language` | Pruebas de la regla y de plurales |
| T2.2 | `Palette`, tokens, ANSI, `resolve_theme`, colores de una celda con contraste mínimo y la escala `Space` | Pruebas, incluidas la de contraste y la de la escala a 100, 125 y 150 % |
| T2.3 | `Settings` con `Default`, lectura tolerante y escritura atómica en `%APPDATA%\Imperifex\settings.json` | Un archivo dañado o antiguo no impide arrancar; se conserva copia |
| T2.4 | Puertos y adaptadores de apariencia e idioma del sistema, con aviso de cambios; la CLI en el idioma | Cambiar el tema de Windows llega como evento (probado a mano) |
| T2.5 | Crate `imperifex-ui` y su fila en las guardas | Una guarda falla si `ui` tiene un color o un texto visible suelto (probada rompiéndola). Los márgenes y rellenos reciben `Space`, no números, para que lo impida el compilador |
| T2.6 🖥 | Sonda de winit para la barra de título propia (T-D15) | Veredicto de (a) a (i); si falla algo, el autor decide antes de T2.7 |
| T2.7 🖥 | Ventana con barra de título propia: mover, maximizar, ajuste de Windows, varios monitores y DPI | Lista de comprobación en el PC real; el tema de Windows cambia la ventana sin reiniciar |
| T2.8 🖥 | Texto e iconos con DirectWrite y el atlas de glifos | La barra muestra su texto e iconos a 100 % y a otra escala |
| T2.9 🖥 | La cuadrícula en la ventana, con daños, cursor, fuente, entrada mínima y reajuste con espera | Se ve y se usa una shell; sin cambios no se dibuja (número anotado) |
| T2.10 🖥 | El diseño nuevo (T-D20) en la paleta, la letra, la barra de título y una barra de estado mínima | Pruebas de contraste con los umbrales nuevos; comparada a ojo con tres imágenes de `design/` |
| T2.11 🖥 | OSC 10/11 y revisión con programas reales, Claude Code incluido | Hechos anotados, también para A7 |

### T3 · Uso diario
| # | Tarea | Hecho cuando |
|---|---|---|
| T3.1 | Teclado a secuencias, incluidas `AltGr` y teclas muertas (teclado en español) | Pruebas de la tabla; á, ñ, @, `\` en el PC real |
| T3.2 | IME y pegado seguro (pegado delimitado, aviso con varias líneas) | Probado a mano |
| T3.3 | Ratón, selección, copiar y pegar | Probado en shell y en pantalla completa |
| T3.4 | Pestañas y menú de perfiles; confirmar al cerrar con procesos vivos | Pruebas del servicio |
| T3.5 | Pantalla de Ajustes: tema, idioma, fuente, tamaño y shell por defecto | **Tema e idioma cambian sin reiniciar** y se recuerdan |
| T3.6 | Búsqueda en el historial y enlaces | Pruebas y uso real |

#### T3.3 · Ratón y selección (2026-11-28)
El plan no traía pasos. Donde no decía nada se sigue lo que hace Windows Terminal, **para que el autor lo confirme:**
- Arrastrar selecciona por caracteres (la celda entra al pasar su mitad); doble clic, una palabra (rutas y direcciones enteras; las comillas, paréntesis y líneas de cajas cortan); triple clic, la línea entera; `Mayús`+clic alarga. Arrastrar fuera de la salida mueve la vista una fila cada 50 ms.
- `Ctrl`+`C` **con algo seleccionado copia** y quita la selección; sin selección interrumpe como antes. `Ctrl`+`Mayús`+`C` y `Ctrl`+`Insert` copian. `Esc` solo quita la selección. Escribir o pegar la quita y sigue. No se copia al soltar.
- **Clic derecho:** copia si hay selección; si no, pega.
- Un programa que pidió el ratón (`?1000`, `?1002`, `?1003`) recibe clics, arrastres y movimientos según lo que pidió, también con el botón central y el derecho. Con `Mayús`, el ratón es de la ventana.
- Un bloque se elige **al soltar** un clic que no seleccionó nada (antes, al apretar). Un clic que quita una selección no elige bloque.
- La selección se pierde si el programa escribe encima de ella o cambia el tamaño o la pantalla.
- **Fuera de T3.3 por ahora:** seleccionar dentro de la caja del editor.

#### T3.4 · Pestañas y perfiles (2026-11-28)
El plan no traía pasos. Donde no decía nada se sigue lo que hace Windows Terminal, **para que el autor lo confirme:**
- Cada pestaña tiene su shell, lo escrito en su editor, su selección y su bloque elegido. Todas se leen aunque no se vean y todas toman el tamaño de la ventana.
- **Barra:** las pestañas, `+` (la shell de siempre) y `⌄` (menú con los perfiles instalados, buscados en el `PATH`; **WSL, además, solo si tiene alguna distribución** en el registro, porque `wsl.exe` viene con Windows también sin WSL). Si no caben, se estrechan y el nombre acaba en `…`; las que ni así caben no se dibujan. Se dejan 24 px de franja para mover la ventana.
- **Cerrar una pestaña:** con el ratón encima, su icono pasa a ser una equis (el lienzo no trae equis, y así no cambia el ancho); también el botón central y `Ctrl`+`Mayús`+`W`. Cerrar la última cierra Imperifex. Una shell que termina se lleva su pestaña.
- **Atajos:** `Ctrl`+`Mayús`+`T` abre, `Ctrl`+`Tab` y `Ctrl`+`Mayús`+`Tab` cambian (ya no llegan al programa). `Esc` cierra el menú.
- **Confirmar:** si de la shell cuelga algún proceso (sin contar la consola), la primera vez la barra de estado dice cuáles se terminarán y hay que repetir; cualquier otra cosa es un no. Al cerrar la ventana (también `Alt`+`F4`), igual, con cuántas pestañas tienen algo. Imperifex no termina procesos: cierra la consola y Windows se lo pide.
- **Nombre (T-D31):** Windows pone al principio como título la ruta del programa (visto con `powershell` y `cmd`); un título que es la ruta del propio programa no cuenta; `cmd`, mientras corre algo, pone «ruta - orden», y la pestaña dice la orden.
- Una pestaña nueva arranca en la carpeta desde la que se abrió Imperifex, como la primera. **Fuera de T3.4 por ahora:** reordenar pestañas, saltar a una por su número, el icono de agente y que cada pestaña recuerde su carpeta o variables.
- El historial de órdenes se lee al abrir la pestaña: lo ejecutado después en otra no aparece hasta abrir una nueva.

#### T3.5 · La pantalla de Ajustes (pasos escritos el 2026-11-28, **para que el autor los confirme**)
El lienzo no la dibuja. Claude escribió los pasos y la programó en la misma sesión porque el autor delegó las decisiones; todo se puede cambiar.
1. **Cómo se abre:** `Ctrl`+`,` (como Windows Terminal) o «Ajustes», al final del menú `⌄`. Se cierra con `Esc`, la equis o yendo a una pestaña; abrir una pestaña también la cierra.
2. **Dónde:** ocupa el lugar de la salida (no es una pestaña); las barras se quedan. Mientras está, las teclas, la rueda, pegar y el ratón de la salida no llegan a la shell. La consola no cambia de tamaño.
3. **Qué se ve:** el título, y una fila por ajuste con su valor entre dos flechas, centrada y de 640 px como mucho; la fila elegida, en `raised`. Debajo, las teclas, el aviso de lo que se aplica a pestañas nuevas y la versión (el «Acerca de» del diseño).
4. **Filas** (campo de `Settings`): Tema (`theme`: Sistema, Oscuro, Claro); Idioma (`language`: Sistema, Español (Latinoamérica), English); Fuente (`font.family`: las instaladas de una lista de monoespaciadas, y la escrita a mano si hay otra); Tamaño (`font.size`: de punto en punto, 6 a 72); Shell (`shell`: Automática y las instaladas); Contraste mínimo (`adjust_contrast`); Integración (`shell_integration`); Editor de órdenes (`command_editor`).
5. **Con el teclado:** `↑` `↓` (o `Tab`) eligen fila; `←` `→` (o `Enter`) la cambian. **Con el ratón:** las flechas, o el valor para el siguiente.
6. **Cuándo se aplica:** todo al instante, menos la shell y su integración (pestañas nuevas). Cada cambio se guarda; si no se puede, se dice en la pantalla y el cambio vale hasta cerrar.
- **Fuera por ahora:** escribir un valor a mano, listar todas las fuentes del sistema y la pestaña «Agentes» (T6). Los controles son todos iguales (flechas); botones segmentados o interruptores quedan para el repaso visual (T5.5).

#### T3.6 · Búsqueda en el historial y enlaces (pasos escritos el 2026-11-28, **para que el autor los confirme**)
El lienzo no los dibuja. Como en S4, Claude escribió los pasos y los programó en la misma sesión porque el autor delegó las decisiones.
1. **Abrir:** `Ctrl`+`Mayús`+`F` (como Windows Terminal), y lo mismo la cierra. Un cuadro flota arriba a la derecha de la salida, con lo buscado, «3/17» o «Sin resultados», y los botones anterior (más antigua), siguiente y cerrar.
2. **Buscar:** en el historial y la pantalla de la pestaña vista, sin distinguir mayúsculas; una línea cortada por no caber se busca entera. Cada tecla busca y va a la coincidencia **más reciente**. `Enter` o `↑`, a una más antigua; `Mayús`+`Enter` o `↓`, a una más reciente; da la vuelta. `Retroceso` borra; pegar escribe la primera línea; `Esc` cierra. Con el cuadro abierto, el teclado no llega a la shell.
3. **La coincidencia vista** se resalta como una selección (solo esa) y la vista se mueve para enseñarla hacia el centro. Con más de 10.000, se guardan las más recientes. Se vuelve a buscar en cada salto, no con cada salida del programa.
4. **Enlaces:** con `Ctrl` pulsado, la dirección bajo el ratón se subraya y el puntero es una mano; `Ctrl`+clic la abre en el navegador. **Solo `http://` y `https://`** (nunca archivos ni otros esquemas: lo que escribe un programa no es de fiar), hasta 2048 caracteres, sin el punto ni el paréntesis que cierran la frase; una dirección cortada entre filas es una. Se comprueba otra vez justo antes de pedírselo a Windows. Un programa que pidió el ratón recibe el `Ctrl`+clic.
- **Fuera por ahora:** resaltar todas las coincidencias a la vez, expresiones regulares, distinguir mayúsculas, y los enlaces que un programa declara con OSC 8.
- **Medido** (2026-11-28, en release, 10.000 líneas de unos 110 caracteres en 120 columnas, mediana de 7): buscar algo que no está, 13,6 ms; una frase que está en todas, 13,7 ms. Es el coste de cada tecla en el cuadro con el historial lleno.

**Hito:** el autor trabaja un día completo en Imperifex, incluido Claude Code, y anota lo que falta (A6).

### T4 · Medir y optimizar
| # | Tarea | Hecho cuando |
|---|---|---|
| T4.0 | La línea base de Warp aplazada (T-D10): los fallos del banco sin explicar, B.1, B.4 y 7.3 de `docs/PLAN.md` | `docs/BASELINE.md`, con la versión de Warp medida |
| T4.1 | Perfil `imperifex` en `bench/terminals.json` y `all imperifex` | Informe junto al de Warp |
| T4.2+ | Una tarea por cada medida peor que Warp | Iguala o mejora, o el autor acepta la diferencia con su número |
| T4.final | Modo de diagnóstico (CPU, memoria, tiempo por frame), apagado por defecto | Apagado no cuesta redibujos |

### T5 · El diseño: contexto, bloques y paleta
| # | Tarea | Hecho cuando |
|---|---|---|
| T5.1 | Integración con la shell (OSC 133 y 7) para PowerShell y bash de WSL, cargada al abrir la pestaña **sin editar el perfil del usuario** | Convive con su perfil y su prompt; se apaga en Ajustes |
| T5.2 | `CommandBlock`: bloques con duración y código de salida; saltar entre ellos y copiar su salida | Sin integración, la terminal se ve y funciona normal |
| T5.3 | Barra de contexto: carpeta, copiar, rama y commits por subir, sin frenar el prompt | Un repo grande no retrasa la escritura; fuera de un repo no muestra rama |
| T5.4 | Paleta `Ctrl+Shift+P` | Órdenes, pestañas y ajustes en el idioma elegido |
| T5.5 | Repaso visual contra las imágenes de `design/` (T-D20): los dos temas, los dos idiomas, sin integración y pantalla completa | Capturas aprobadas por el autor |
| T5.6 | Editor de órdenes propio (T-D22), tras cerrar A11 a A14. Solo aparece con integración y con la shell esperando una orden. Las filas del prompt que dibuja la shell (de A a B en OSC 133) no se pintan mientras está la caja, para que el prompt no salga dos veces. Al ejecutar, la orden se envía a la shell y queda en el bloque como siempre. Si la integración se pierde o un programa toma la terminal, la caja desaparece y las teclas van a la shell | Pruebas del editor (texto, varias líneas, sugerencia, historial), y con PowerShell y bash de WSL reales: la orden llega entera, una sola vez y bien entrecomillada. Sin integración, la terminal funciona como antes. La latencia de una tecla en la caja se mide en T4 |

### T8 · Lo que falta de Warp (T-D34)
Ninguna tarea trae pasos todavía. **Antes de programar cada una**, quien programa escribe sus pasos debajo de esta tabla: qué se ve, qué atajos usa, qué cambia en `Settings` y qué hace Warp o Windows Terminal donde el lienzo de `design/` no dice nada. Los marca «para que el autor lo confirme», como en T3.3 y T3.4, y **para hasta que confirme**. Una tarea = un commit. T8.1 y T8.2 no dependen de nada y pueden adelantarse; el resto, en este orden.

| # | Tarea | Hecho cuando |
|---|---|---|
| T8.1 | **Zoom de la letra:** `Ctrl`+`=` agranda, `Ctrl`+`-` achica, `Ctrl`+`0` vuelve al tamaño de Ajustes, y `Ctrl`+rueda (si el programa no pidió el ratón). Se recalcula la celda, todas las pestañas toman el tamaño nuevo y ConPTY recibe las filas y columnas nuevas. Decidir con el autor si el zoom se guarda en `font.size` o dura solo la sesión (Windows Terminal: solo la sesión) | Pruebas de los límites (mínimo y máximo) y del reajuste; a mano, nítido a 100, 125 y 150 % |
| T8.2 | **Renombrar pestañas:** doble clic en la pestaña o una entrada del menú de la pestaña; el nombre puesto gana al título del programa (T-D31) hasta que se borre, y un nombre vacío vuelve al automático | Pruebas del servicio de pestañas: el nombre sobrevive a los cambios de título y al reajuste |
| T8.3 | **`Ctrl`+`R` en las órdenes pasadas:** una lista sobre el editor con las órdenes de `CommandHistory` (T-D24) que contienen lo escrito, la más reciente primero; `↑` y `↓` eligen, `Enter` la pone en el editor **sin ejecutarla**, `Esc` cancela. Solo con el editor encendido; sin él, `Ctrl`+`R` sigue yendo a la shell (PSReadLine tiene el suyo). Decidir con el autor si se guardan también la carpeta, la fecha y el resultado de cada orden: cambia el formato del archivo de historial y la carpeta pide leer OSC 7 | Pruebas del filtro y del teclado; 10 000 órdenes filtradas por tecla en menos de un cuadro (medido) |
| T8.4 | **Clic en una ruta de archivo:** con `Ctrl`, una ruta que existe (absoluta, o relativa a la carpeta de la shell; también `ruta:línea:columna`) se subraya como los enlaces de T3.6 y `Ctrl`+clic la abre: con el programa de Windows, o con el editor de Ajustes si hay uno (p. ej. `code -g`). Se comprueba que existe justo antes de abrirla. **Solo se abren los tipos de una lista de permitidos** (texto, código, imágenes y PDF; la lista exacta va en los pasos), y se mira el tipo del archivo al que lleva la ruta; de todo lo demás, incluido lo que no tiene extensión, `.html` y `.svg`, se abre su carpeta, con y sin editor de Ajustes. Una lista de prohibidos dejaría pasar tipos que ejecutan (`.lnk`, `.vbs`, `.msi`, `.hta`…). **Las rutas de red (`\\equipo\…`) ni se subrayan ni se comprueban:** solo comprobar si existen ya conecta con ese equipo y puede enviarle las credenciales de Windows. La ruta se pasa como un argumento, nunca a través de una shell. Requiere saber la carpeta de cada bloque (OSC 7 u `OSC 9;9`) | Pruebas de qué cuenta como ruta, de que fuera de la lista de permitidos nada se abre y de que una ruta de red no se comprueba; a mano con la salida de `cargo` y de `git` |
| T8.5 | **Otras shells:** PowerShell 7 (`pwsh`, hoy sin probar), bash de Git, y bash, zsh y fish de WSL. Cada una, en el menú solo si está instalada, y con integración (OSC 133 y 7) cargada **sin editar el perfil del usuario**, como T5.1. Lo que no esté instalado en este PC se anota como sin probar, no se da por bueno | Cada shell instalada: se abre, el editor y los bloques funcionan, y su prompt y su perfil no cambian |
| T8.6 | **Bloques dentro de SSH y de subshells:** al escribir `ssh`, `wsl`, `bash`, `zsh` o `fish` desde una shell con integración, la barra de estado ofrece activar los bloques ahí. Si se acepta, se envía la integración de T8.5 **solo a esa sesión**: nada se escribe en archivos del equipo remoto. Se recuerda por equipo solo si el autor lo pide. Al salir de la subshell vuelve la integración de la de fuera | Pruebas con una shell falsa que anida; a mano con una subshell de WSL y un SSH a un equipo de prueba |
| T8.7 | **Paneles divididos:** cada pestaña es un árbol de paneles y cada panel tiene su shell, su editor, su selección y sus bloques (lo que hoy es de la pestaña). Dividir a lo ancho y a lo alto, mover el foco, cambiar el tamaño arrastrando la línea o con el teclado, y cerrar un panel con la misma confirmación que una pestaña (T3.4). Atajos como Windows Terminal salvo que el autor diga otra cosa. El lienzo no dibuja paneles: **el autor aprueba antes una captura** de cómo se ven la línea y el panel con el foco | Pruebas del árbol (dividir, cerrar, tamaños, foco); cada panel le da a ConPTY su tamaño; a mano con tres paneles y Claude Code en uno |

T8.7 cambia de qué es cada cosa: T6 (agentes) debe saltar al **panel** del agente, no solo a su pestaña. Por eso T8 va antes de T6.

#### T8.1 · Zoom de la letra (pasos escritos y programados el 2026-11-28)
El autor contestó «dale con lo que sigue» cuando se le pidió confirmar estos pasos con la recomendación (el zoom dura solo la sesión); Claude lo tomó como confirmación. El autor puede cambiarlo.
1. **Teclas:** agrandar con `Ctrl` y `+` o `=` (en el teclado latinoamericano `+` tiene tecla propia y `=` pide `Mayús`), achicar con `Ctrl`+`-`, volver con `Ctrl`+`0`; también las del teclado numérico. Con `Alt` pulsado no cuentan (`AltGr` escribe). Estas teclas dejan de llegar al programa; `Ctrl`+`_` sigue llegando.
2. **Rueda:** con `Ctrl`, un punto por muesca, hacia arriba agranda; lo que no llega a una muesca se guarda (panel táctil). **Si el programa pidió el ratón, la rueda es suya.** En pantalla completa sin ratón, `Ctrl`+rueda hace zoom en vez de enviar flechas. `Core` tiene que recibir si `Ctrl` está pulsado: hoy la rueda no se lo dice.
3. **Tamaño:** de punto en punto, entre los mismos límites que Ajustes (6 a 72 pt), sin dar la vuelta, con la misma regla de `domain`. Cambian la cuadrícula y el editor de órdenes; las pestañas, las barras y Ajustes no.
4. **Cuánto dura (recomendado, falta que el autor lo decida):** solo la sesión, y no se escribe en el archivo. `Settings.font.size` no cambia; `Core` guarda el zoom aparte, y **todo** lo que hoy lee `font.size` para medir o dibujar pasa por un solo método. Es para todas las pestañas, las nuevas también. Cambiar el tamaño en Ajustes quita el zoom. Sin indicador en pantalla.
5. **Con Ajustes abierto**, ni las teclas ni la rueda hacen zoom. Con el cuadro de búsqueda abierto, sí.
6. **La consola** recibe filas y columnas con la misma espera que al cambiar el tamaño de la ventana, para que varias muescas seguidas sean un solo cambio. La selección y la búsqueda se comportan como al cambiar el tamaño de la ventana.
- **Límite que hereda (S2):** agrandar la letra quita columnas, y eso con un programa en pantalla completa es el caso en que ConPTY repinta mal.
- **Hecho cuando:** pruebas de las teclas (las dos distribuciones y `AltGr`), de la rueda (con y sin ratón pedido, y fracciones), de los límites, de que `Ctrl`+`0` vuelve al tamaño de Ajustes y de que el archivo no cambia; a mano, recorrer todos los tamaños (el atlas de letras se vacía si se llena: ver que el texto sigue bien) y mirar la nitidez a 100, 125 y 150 %.

#### T8.2 · Renombrar pestañas (pasos escritos y programados el 2026-11-28; confirmados igual que T8.1)
1. **Empezar:** doble clic sobre la pestaña (no sobre su equis); el primer clic la selecciona, como hoy. **No se añade un menú de pestaña:** hoy no existe, y con el doble clic basta para T8.2.
2. **El campo:** ocupa el nombre dentro de la pestaña, sin cambiar su ancho. Empieza con el nombre actual seleccionado: escribir lo reemplaza y `Retroceso` lo borra entero. Después, como en el cuadro de búsqueda, se escribe y se borra solo al final. Si no cabe, se ve el final. Pegar toma la primera línea. Hasta 64 caracteres, sin caracteres de control. Mientras está abierto, el teclado no llega a la shell.
3. **Terminar:** `Enter` acepta y `Esc` cancela. Pulsar fuera, cambiar de pestaña o abrir otra cosa acepta; si la pestaña se cierra, se descarta.
4. **Qué nombre gana:** el puesto a mano gana al título del programa (T-D31). **Aceptar sin haber cambiado nada no fija el nombre:** la pestaña sigue el título del programa. Aceptarlo vacío, o solo con espacios, vuelve al automático.
5. **Cuánto dura:** lo que dure la pestaña. No se guarda, porque Imperifex no recupera las pestañas al abrir. Sin cambios en `Settings`.
- **Fuera por ahora:** menú de la pestaña, atajo de teclado para renombrar, color por pestaña y mover el cursor dentro del nombre.
- **Hecho cuando:** pruebas del servicio de pestañas (el nombre sobrevive a los cambios de título, al reajuste y al cambiar de pestaña; aceptar sin cambios no lo fija; vacío vuelve al automático; el teclado no llega a la shell) y de la interfaz (doble clic, campo largo, pestaña estrecha); a mano, con acentos escritos con teclas muertas.

### T6 · Agentes (requiere A0)
| # | Tarea | Hecho cuando |
|---|---|---|
| T6.1 | `AgentSession` y la regla `next_state(state, event)` | Pruebas de cada paso y de eventos tardíos, repetidos o de pestañas cerradas |
| T6.2 | Detección por árbol de procesos | Aparece y desaparece con el agente real |
| T6.3 | Tubería y orden `imperifex agent-event` | Pruebas con mensajes hostiles; sin Imperifex sale en silencio |
| T6.4 | Panel, contador en la barra de estado, atajo y salto a la pestaña | Con tres agentes se distingue cuál espera |
| T6.5 | Activar y desactivar la integración desde Ajustes → Agentes | Vista previa, copia y deshacer; pruebas solo en carpetas de prueba |
| T6.6 | Avisos de Windows | Solo con la ventana fuera de la vista; se apagan |
| T6.7 | Medir el coste del panel | Número anotado; comparado con la línea base sin panel |

### T7 · Distribución
**Adelantado en parte el 2026-12-03, por orden del autor: instalable con Fexarium** (el contrato es el `MANIFEST.md` de ese repo; la guarda, `crates/imperifex-domain/tests/install_contract.rs`).
- Hecho: `fexarium.json`, `--version`, `LICENSE`, `THIRD_PARTY.md`, `tools/package.ps1`, `tools/check_install.ps1` y el flujo `release.yml`.
- Los ajustes y el historial pasan a `%LOCALAPPDATA%\Fexarium\Imperifex` (decisión del autor): los de `%APPDATA%\Imperifex` se copian una vez y no se tocan. Las pruebas a mano con datos aparte cambian ahora `%LOCALAPPDATA%`, no `%APPDATA%`.
- `imperifexw.exe` abre la ventana sin consola (menú Inicio); `imperifex.exe` sigue siendo el comando. Si se arranca desde su carpeta, las shells empiezan en la del usuario.
- **Visto en la ventana** (2026-12-03, con permiso; `imperifexw.exe` del zip de release, una ejecución, abierto por la *junction* `current` de una instalación en el *sandbox* de Fexarium, con `%LOCALAPPDATA%`, `%APPDATA%` y `%USERPROFILE%` temporales): abre su ventana de 960×600 sin ninguna ventana de consola; arranca Windows PowerShell (sin PowerShell 7 instalado, avisa y usa esa), que empieza en la carpeta del usuario y no en la del programa; los datos antiguos se copian y los originales siguen. `fexarium uninstall` se niega con la ventana abierta; con `--close` se cierra en 150 ms (código 0) y no quedan procesos hijos. Para la prueba, el `imperifexw.exe` ocupó el lugar del programa de Spectrifex, porque Imperifex aún no tiene Release. **Sin probar:** abrirlo con un clic desde el menú Inicio, anclarlo a la barra y cerrarlo con un programa en marcha.
- Pendiente 👤: etiqueta `v0.1.0` y la entrada en el catálogo de Fexarium.
- Límite conocido: con una orden en marcha en una pestaña, la ventana pregunta antes de cerrarse, así que `--close` desiste a los 10 s (correcto: no se pierde nada). Un fallo de `imperifexw` no se ve; `imperifex` desde una terminal lo dice.

Zip en Releases, bucket de Scoop, y terminal predeterminada de Windows como una orden que se puede deshacer. README en español e inglés.

---

## Orden y dependencias

```
T1 → T2 → T3 → [hito: uso diario] → T4 → T5 → T8 → T6 → T7
A0 (en cualquier momento) ───────────────────────────────────────────→ T6
```

Camino más corto a algo que se vea: T1 → T2. A algo que se use: hasta T3. Si prefieres los agentes antes que el diseño completo, T6 puede ir antes de T5: no depende de los bloques por orden.

## Criterios de aceptación

1. El autor usa Imperifex como terminal principal durante una semana.
2. Tema e idioma siguen al sistema, se cambian en Ajustes sin reiniciar y se recuerdan. Las cuatro combinaciones se revisan a ojo.
3. Con tres agentes reales, el panel muestra su estado correcto y lleva a la pestaña; sin integración dice «sin datos», no inventa.
4. Activar y desactivar la integración deja la configuración del agente como estaba.
5. Cada medida de la línea base: igual o mejor que Warp, o diferencia aceptada con su número.
6. `tools/check.ps1` y la CI en verde; ninguna ruta personal en el repo.

## Riesgos

| Riesgo | Mitigación |
|---|---|
| El motor VT es el trabajo más grande y sus errores se notan en programas reales | `vte` (A1), motor sin ventana, casos grabados de programas reales sin datos personales |
| ConPTY altera u omite secuencias | Sonda T1.1 antes de depender de ellas |
| Los ganchos de un agente cambian con una actualización | Tabla de eventos en un solo lugar; un evento desconocido no cambia el estado; queda la detección |
| La integración rompe la configuración del agente | Vista previa, copia, lectura de vuelta y deshacer |
| La barra de título propia pierde funciones de Windows | Sonda T2.6 antes de programar la ventana; lista de comprobación en T2.7 |
| El teclado en español (`AltGr`, teclas muertas) falla | Tarea propia con pruebas (T3.1) |
| En tema claro, programas que suponen fondo oscuro se leen mal | OSC 10/11, ANSI propio por tema; evaluar contraste mínimo en T2 |
| El diseño y los agentes retrasan una terminal usable | Hito de uso diario antes de T5 y T6 |

## Hechos medidos

### S3 a S5 · En la ventana real (2026-11-28, `imperifex window` en release con el código de `a9bfdcc`, 1000×640 a 100 %, Windows PowerShell integrado, una ejecución por caso; ajustes e historial en un `%APPDATA%` temporal)

- **Historial (S3):** tras `1..60`, la ventana pasó a 400 de alto, volvió a 640, subió a 1000 y volvió a 640. Con la rueda se ven la orden y los números del 1 al 60, sin huecos.
- **Ajustes (S4):** `Ctrl`+`,` abre la pantalla. Tema claro, inglés, `Cascadia Code` y 16 pt se aplicaron sin reiniciar, con teclado y con clic en las flechas; la consola quedó en 74×21 y siguió respondiendo. Tras cerrar y volver a abrir, los cuatro se recuerdan.
- **Búsqueda (S5):** «aguja» dio 4 coincidencias sin mirar mayúsculas, empezando en la más reciente; `Enter` fue a las anteriores y `Mayús`+`Enter` volvió; sin coincidencias dice «No results»; el botón de cerrar devuelve el teclado a la caja de órdenes.
- **Enlaces (S5):** con `Ctrl` se subraya la dirección `https`, sin el punto final; una `file:///` no se subraya y `Ctrl`+clic sobre ella no cambió nada. `Ctrl`+clic en la `https` trajo Edge al frente con «Example Domain».
- **Sin probar en la ventana:** `Esc` en el cuadro de búsqueda, cambiar en Ajustes la shell, el contraste, la integración y el editor, y una dirección cortada entre dos filas.

### S3 · El historial que se perdía al cambiar el tamaño (2026-11-28, sonda desechable: Windows PowerShell en ConPTY con el intérprete y el `Terminal` de Imperifex; 100×28, 60 filas numeradas salvo donde se dice, una ejecución por caso; con y sin integración da lo mismo)

Después de **nuestro** reajuste nunca faltaba ninguna fila; faltaban **después del repintado de ConPTY**. Al crecer, Imperifex bajaba filas del historial a la pantalla; ConPTY no guarda historial, ponía vacías esas filas y repintaba encima: se perdían de la pantalla y del historial.

| Caso | Filas perdidas antes | Con T-D33 |
|---|---|---|
| 28 → 12 → 28 filas | 16 | 0 |
| 28 → 45 → 28 filas (como maximizar y restaurar) | 17 | 0 |
| 28 → 8 → 28 filas, con 10 filas escritas | 3 | 0 |
| 100 → 40 → 100 columnas | 1 | 0 |

Con T-D33, en los cuatro casos el cursor de Imperifex queda en la misma fila antes y después del repintado.

**Corrección (2026-11-28, al probar T8.1): quedaba un caso que sí perdía texto.** Las filas de la sonda eran cortas. Una línea larga que, estrecho, quedaba con el principio en el historial y el final en la pantalla se juntaba entera en la pantalla al ensanchar; la pantalla de ConPTY empieza en mitad de esa línea, repintaba esa fila solo con el final y **el principio se perdía**. Ahora la línea se queda cortada donde acaba el historial: se ve en dos filas, y al copiar o buscar sigue siendo una; cuando su final también pasa al historial, un cambio de tamaño la vuelve a juntar. En la ventana (6 líneas de 100 caracteres, letra de 12 pt a 28 pt y vuelta): antes faltaba el principio de la tercera; con el arreglo está entera, y lo mismo tras estrechar la ventana a 640 y volver.

**Visto y sin arreglar (ya pasaba antes):** tras ese viaje de la letra, la orden siguiente se pinta mal: queda el aviso solo en una fila y el eco de la orden varias filas más abajo y desplazado a la derecha; su salida y su ✓ son correctos. Pasa igual con la versión de antes del arreglo (`2be5eb1`) y **sin ningún programa en pantalla completa**. Causa sin investigar; parece que el cursor de ConPTY y el nuestro no coinciden. Si se arregla tocando cómo se lee el repintado, decide el autor. **Cada programa de pantalla completa** cambiaba las filas (sin márgenes, T-D5), así que también por ahí se perdían.


### S2 · La duración perdida al cambiar el tamaño (2026-11-28, Windows 10.0.26200.9974: sondas desechables con Windows PowerShell integrado y `imperifex window` en release; una ejecución por caso)

| Caso | Visto |
|---|---|
| Orden normal (`Start-Sleep 3`) y la consola pasa de 110 a 70 columnas | El bloque conserva orden, duración y resultado |
| Programa de Node en pantalla completa, sin cambiar de tamaño o solo con menos filas | Lo mismo |
| El mismo, y la ventana pasa de 1000 a 640 px de ancho | La orden queda sin duración ni ✓ en la ventana. El resultado sí se guarda |

La ventana cambia el tamaño de la consola cuatro veces: a 111×30 al entrar en pantalla completa (sin márgenes, T-D5), a 71×30 al angostarla, a 67×28 al salir, y a 107×28 al ensancharla. Con esa misma secuencia en una sonda:

1. En 71 columnas la orden (80 caracteres) ocupa dos filas. Al salir de la pantalla completa, ConPTY la escribe entera pero **no cuenta la segunda fila**: manda el cursor a `ESC[4;1H`, una fila más arriba.
2. PowerShell escribe ahí su prompt, **encima del final de la orden**: `e-alt.js` se pierde dentro de ConPTY.
3. En los repintados siguientes ConPTY entrega la orden y el prompt **seguidos, como una sola línea** (`…\imperifPS C:\…>`), sin marcas OSC 133. Las marcas de Imperifex se quedan en sus filas mientras el texto cambia de fila.


### T3.3 y T3.4 · En la ventana real (2026-11-28, `imperifex window` en release, 1000×640 y 640×640 a 100 %, Windows 10.0.26200.9974, una ejecución por caso; ajustes e historial en un `%APPDATA%` temporal)

| Probado | Visto |
|---|---|
| Doble clic en una ruta, arrastre de dos líneas, triple clic | Copian la ruta entera, las dos líneas y la línea, con `Ctrl`+`C`, `Ctrl`+`Mayús`+`C` y el botón derecho |
| Botón derecho sin selección; clic en un bloque | Pega en el editor; el bloque se elige y sale «Copiar salida» (no se pulsó) |
| Programa de Node en pantalla completa con `?1000`, `?1002` y `?1006` | Le llegan el clic y el arrastre en SGR, en su celda. Arrastrando con `Mayús` se selecciona y se copia |
| **ConPTY y las peticiones de ratón** (sonda desechable) | Las entrega **solo si el programa activó antes el modo «raw»**: pedidas antes, se las queda y solo pasa `?1049h`. Los informes que le escribimos llegan en los dos casos |
| Menú, pestaña de `cmd`, `Ctrl`+`Tab` | Cada pestaña conserva lo escrito en su editor |
| Cerrar con `ping` corriendo (`Ctrl`+`Mayús`+`W` y `Alt`+`F4`) | La primera vez avisa; la segunda no deja ningún proceso (0 de 12 con la ventana entera) |
| `Ctrl`+`C` sin selección, con `ping` | Lo interrumpe |
| Siete pestañas; equis y botón central | Se estrechan por igual y queda franja; las dos formas cierran |
| WSL, sin instalar | Salía en el menú porque `wsl.exe` está en el `PATH`; al abrirlo, **`wsl.exe` ofrece instalarlo con cualquier tecla**. Arreglado después: sin distribuciones no sale |
| Rueda tras varios bloques | Llega a la primera línea del historial y vuelve |

Visto y sin arreglar entonces: (a) en pantalla completa no hay margen, y los 8 px del borde de la ventana tapan casi toda la primera columna: arrastrar desde ahí cambia el tamaño (**arreglado después, S1**); (b) con 640 px y seis pestañas, de los nombres solo queda «…»; (c) una orden que se estaba ejecutando mientras la ventana cambió de tamaño quedó sin su duración ni su ✓ (una vez; sin investigar); (d) a 12 px, algún espacio de un nombre de pestaña casi no se ve (el texto sin kerning de T2.8).

### T2.11 · La consulta del color de fondo y las medidas (2026-11-27, `imperifex window` en release, 960×600 a 100 %, Windows 10.0.26200, una ejecución cada una)

- **OSC 10 y 11 con `?`: ConPTY las borra.** Sonda desechable: un programa de Node escribe las consultas (10 terminada en `ESC \`; 11 con `ESC \` y con `BEL`) entre dos textos. A la terminal llegan los dos textos y **ninguna consulta**, y el programa no recibe respuesta de ConPTY. Una respuesta escrita a mano en la consola tampoco le llega. Como dice el paso 1, **no se programa**: un programa no puede preguntarnos el color de fondo con este ConPTY (el de Windows; no se probó otro).
- **Reposo 60 s:** 46,9 ms de CPU, 56,7 MB privados, 46,1 MB de conjunto de trabajo, 25 hilos; 3 dibujos en toda la ejecución.
- **Pantalla entera cambiando** (`dir /s C:\Windows` como shell, 8 s, con cronómetros temporales que luego se quitaron): 1171 cuadros. Preparar las instancias: mediana 0,54 ms, p95 0,84, máximo 4,18 (mediana de 865 instancias, máximo 1920). El cuadro entero, de leer el modelo a volver de `Present(1, 0)`, que espera a la pantalla: mediana 5,75 ms, p95 6,11. El máximo, 358 ms, es **el primer cuadro** (crea el renderizador, abre la shell y rasteriza los primeros glifos); los siguientes más lentos, 54, 38 y 21 ms. La ventana respondía; 2,9 s de CPU en 8 s; 60,2 MB privados.
- **`Terminal::resize`** con 10 000 filas, repetida: 5 ms sin color; 7 a 8 ms con color.

### T3.1 en parte · El teclado y `Ctrl`+`C` (2026-11-27, sonda desechable y `imperifex window` en release)

El autor vio que `Ctrl`+`C` no servía con Claude Code abierto. Eran **dos fallos**:
- `KeyEvent::text` de `winit` **ignora `Ctrl`** (lo dice su documentación): todas las combinaciones con `Ctrl` mandaban la letra. Con `Ctrl` pulsado se usa `text_with_all_modifiers`. Las pruebas no lo veían porque daban la interrupción ya hecha.
- Un proceso puede heredar que se ignore `Ctrl`+`C` y pasarlo a la shell: un `ping` seguía aunque le llegara. Con `SetConsoleCtrlHandler(None, false)` antes de lanzarla, se detiene.

Por ConPTY llegan intactas a un programa en modo crudo: `0x03`, `0x12`, `0x0F`, `0x0C`, `ESC[Z`, `ESC v`, `ESC CR`, `ESC[1;5D`, `0x08`, `ESC[5~`, `ESC O Q` y `@`; y su `?2004h` llega a la terminal. En la ventana, con las teclas modificadoras puestas solo para su hilo (`AttachThreadInput` y `SetKeyboardState`): un programa de Node recibió bien `Ctrl`+`C`, `R` y `O`, `Mayús`+`Tab`, `Alt`+`V`, `Ctrl`+`←` y `Mayús`+`Enter`; `Ctrl`+`C` detuvo un `ping`; en el editor, `Ctrl`+`←` saltó una palabra, `Ctrl`+`C` lo vació, `Mayús`+`Enter` añadió una línea (las dos corrieron en orden) y `Ctrl`+`Mayús`+`E` lo apagó. Una orden detenida así queda con `✗ -1073741510`, el código de Windows para `Ctrl`+`C`. `AltGr` y las teclas muertas **no se probaron en la ventana** con un teclado real.

### T5.2 · Pegar, completar y bloques (2026-11-27, `imperifex window` en release, una ejecución por caso)

- En la ventana: `Tab` completó `cd claud` a `cd claude\` en la carpeta temporal; cada orden es un bloque con su línea; `start-sleep 1` muestra `1,0 s ✓` y un `git` con una orden que no existe, `✗ 1`; `cls` los borra. Con una orden que llena su fila, las etiquetas van a la derecha de su segunda fila, que está libre. En reposo 60 s con bloques: 62,5 ms de CPU.
- **Un fallo visto solo en la ventana, corregido:** una orden que no escribe nada perdía su duración y su ✓, porque el prompt siguiente caía en la fila que marcaba su salida. La marca del prompt recuerda ahora la del bloque anterior.
- Portapapeles real: la **lectura** funciona (el del autor tenía una imagen y dio «sin texto»). La **escritura no se probó** para no borrar esa imagen.
- **No probado en la ventana:** los clics (elegir un bloque, «Copiar salida», mover el cursor del editor), porque Windows descarta el ratón simulado con el puntero real fuera; ni pegar. Todo ello está en pruebas.

### T5.1 y T5.6 · Integración y editor con Windows PowerShell 5.1 (2026-11-27, sonda desechable y `imperifex window` en release, una ejecución por caso)

- El guion de integración pasado con `-NoExit -Command` corre **después** del perfil y no lo edita. Las marcas `133;A`, `B`, `C` y `D;código` llegan en orden (códigos 0 y 7 vistos). Con `-Command`, PowerShell **no escribe su saludo** («Windows PowerShell 5.1…»).
- **Pegado delimitado:** no lo pide, y si se le envía, dos líneas se ejecutan **al revés** (el salto de línea inserta una línea encima). **`Mayús`+`Enter` en modo de entrada de ConPTY** (`ESC[13;28;13;1;16;1_` y su subida) añade línea y las ejecuta en orden.
- En la ventana: la orden escrita en la caja llega entera y una vez; la sugerencia sale del historial, `→` la acepta y `↑` trae la anterior; la salida queda pegada abajo; con `cmd` abierto dentro, la caja desaparece y las teclas van directas, y al salir vuelve; `exit` cierra la ventana. En reposo con la caja: 3 dibujos en toda la ejecución, 46,9 ms de CPU en 60 s.
- **No probado en la ventana** (el guion no puede mantener teclas): `Mayús`+`Enter`, `Ctrl`+`Mayús`+`E` y `Ctrl`+`C`; están en pruebas. WSL no se probó.

### T2.9 · Las líneas de cajas (2026-11-27)

Los glifos `U+2500`–`U+259F` de `Cascadia Mono` sobresalen de su celda para unirse con la fila vecina. Sin recortar, en pantalla alternativa pisaban unos 3 px la barra de título (lo vio el autor en Claude Code) y donde dos se solapaban quedaba una banda más clara cada 19 px. Ahora esos caracteres se recortan a su celda y **toda la cuadrícula a su área**.

### Desplazamiento · El ratón a través de ConPTY (2026-11-27, sonda desechable, Windows 10.0.26200, una ejecución por caso)

- Un programa de Node que escribe `?1049h ?1000h ?1002h ?1006h`: las cuatro **llegan** a la terminal. Los informes SGR de rueda escritos en la consola le llegan **tal cual**.
- Las mismas órdenes escritas con `type` desde `cmd` (más `?1007h`): solo llegó `?1049h`.

### T2.9 · La shell en la ventana (2026-11-27, `imperifex window` en release, 960×600 a 100 %, Windows PowerShell; PowerShell 7 no está instalado)

- **Reposo:** con la ventana abierta y la shell esperando, cerrar sin espera o tras 60 s da **los mismos 4 dibujos** (dos parejas de ejecuciones): en reposo no se dibuja. CPU en 60 s quieta: 62,5 ms en una ejecución y 109 ms en otra anterior (en T2.7, sin shell, 47 ms). 59,7 MB privados, 47,6 MB de conjunto de trabajo, 26 hilos.
- **Ráfaga:** durante `1..20000` la ventana siguió respondiendo y dibujando, y acabó en la línea 20000. `exit` la cerró con código 0; al cerrar con la shell abierta o tras `exit` no quedó ningún proceso hijo.
- **Minimizar:** winit entrega `Resized(160×28)` con `is_minimized() == true`, no cero. Sin tratarlo, el terminal se reajustaba a 14 columnas y se perdía casi toda la pantalla. Minimizada, la ventana cuenta ahora como 0×0.
- **Marcas sueltas:** en `Cascadia Mono` y `Consolas`, U+0301 y U+0303 se dibujan **dentro** de la celda desde el lápiz de la letra (en `Cascadia Mono` con avance 0); U+20D7, de otra fuente, cuelga a la izquierda del lápiz.
- **Vistos en capturas:** negrita, cursiva, subrayado, tachado, los 16 colores en los dos temas, 24 bits, inverso, atenuado, caracteres anchos, cajas y bloques, la pantalla alternativa sin márgenes y el aviso cuando la shell no arranca. Los emojis salen en un color, como estaba previsto.
- **Pendiente de mirar (inferido de capturas, sin comprobar en el historial):** al encoger la ventana y volver a agrandarla, queda un hueco abajo en vez de volver las filas de arriba. `Grid::resize` sí las trae del historial, así que parece que el repintado de ConPTY escribe encima; si es así, esas filas se pierden del historial. Hay que comprobarlo cuando haya desplazamiento (T3) o antes con una sonda.

### T2.9 · Reajuste con el historial por defecto (2026-11-27, `measure_history` en release, una ejecución por caso, 80×25, 10 000 filas)

| | 40 caracteres sin color | 86 caracteres con 4 colores |
|---|---|---|
| Reajustar a 100, 60 y 80 columnas | 5, 5 y 5 ms | 7, 8 y 9 ms |
| Memoria privada de más / pico del proceso | 1 a 2 MB / 4 MB | 2 MB / 5 MB |

### T2.7 · La ventana en reposo (2026-11-27, `imperifex window` en release, una ejecución)

La abrió un script, esperó 5 s, midió 60 s y la cerró pidiéndoselo (`CloseMainWindow`); salió con código 0. No se registró si tenía el foco ni dónde estaba el ratón.

| Medida | Valor |
|---|---|
| CPU en los 60 s | 46,875 ms (un 0,08 % de un núcleo) |
| CPU en los 5 s anteriores, arranque incluido | 390,625 ms |
| Cuadros dibujados en toda la ejecución, el de antes de mostrarla incluido | **2** |
| Memoria privada / conjunto de trabajo | 57,5 MB / 44,1 MB (MB = 1 048 576 bytes), 24 hilos |

### T2.6 · Barra de título propia con winit (2026-11-27, `probe_titlebar` en debug, winit 0.30.13, Windows 10.0.26200, dos monitores de 1920×1080; el autor hizo las pruebas)

«Registro» es lo que imprimió la sonda; «autor», lo que él vio.

| Punto | Veredicto | Con qué se sabe |
|---|---|---|
| (a) mover y redimensionar | sí | Autor. El registro solo tiene redimensiones desde la esquina superior izquierda |
| (b) ajuste al arrastrar | sí | Autor |
| (c) `Win`+flechas | sí | Autor; en la primera apertura el registro muestra las mitades de 960×1032 en los dos monitores |
| (d) menú de diseños de ajuste | **no** | Autor: no aparece. Coincide con el código de winit, que no responde `HTMAXBUTTON`. T-D19 |
| (e) maximizada | sí | Registro: área interior en 0,0 y 1920×1032, igual que el área de trabajo leída aparte (a 100 %). Al 125 %, en el segundo monitor: 1920,0 y 1920×1020 (esa área de trabajo no se leyó aparte) |
| (f) minimizar y restaurar | sí | Autor y registro |
| (g) menú de la ventana | sí | Autor; el clic derecho está en el registro |
| (h) otro monitor y escala | sí | Autor y registro: llega `ScaleFactorChanged` con 1.25 y al volver con 1. Se probó maximizada: al pasar a 125 % el tamaño cambió después de 1920×1032 a 1920×1020. No se vio el tamaño propuesto sin maximizar |
| (i) sombra y esquinas | sí | Autor |

- **El plan se equivocaba en que la sonda no necesitaba dibujar:** sin pintar, la ventana se vio como un cuadro blanco sobre negro que cambiaba al redimensionar y acababa desapareciendo, y no se podía juzgar. Se pintó con GDI, con `windows` como dependencia **de desarrollo** del binario, solo para la sonda (aprobado por el autor). Para T2.7: la ventana tiene que dibujarse desde el principio.
- El doble clic lo detecta la sonda por tiempo (400 ms): winit no lo avisa.

### T1.7 · Perfiles (2026-11-26, en release, una ejecución)

| Perfil | Resultado |
|---|---|
| `powershell` | Instalado. Orden simple, comillas dobles con tubería y `exit 5`: bien |
| `cmd` | Instalado. Orden simple, comillas con tubería y `exit 6`: bien |
| `pwsh` | **No instalado, sin probar.** El error dice «PowerShell 7 (¿está instalado?)» |
| `wsl` | **Sin probar:** está `wsl.exe` pero no el subsistema. No se ejecutó el perfil, para no arrancar una instalación (sin comprobar que la ofrezca) |

### T1.6 · Una shell real (2026-11-26, `imperifex run --headless` y `probe_widths` en release, una ejecución, Windows 10.0.26200, `cmd` y Windows PowerShell)

- **5000 líneas** escritas por PowerShell llegaron **las 5000, iguales y en orden** (pantalla más historial).
- Al agotarse el tiempo con `cmd` abierto, cerrar la consola bastó para que saliera. Un programa que no existe da el error de Windows. El código de salida 7 llega.
- **`ESC ( 0`** (dibujos de líneas): ConPTY los entrega ya dibujados (`┌──┐`). No hace falta en el motor, al menos para lo que escribe PowerShell.
- **Anchos.** «Consola» es la columna que Windows PowerShell lee con `[Console]::CursorLeft` tras escribir el texto desde la columna 0; «nuestra», la de la cuadrícula:

| Texto | Consola | Nuestra |
|---|---|---|
| `e` + `U+0301` | 2 | 1 |
| `漢字` | 4 | 4 |
| `🚀` | 2 | 2 |
| Familia unida con ZWJ (3 personas) | 8 | 6 |
| `❤` + `U+FE0F` / sin él | 2 / 1 | 1 / 1 |
| Bandera (2 indicadores) | 4 | 2 |
| Pulgar con tono de piel | 4 | 4 |
| `1` + `U+FE0F` + `U+20E3` | 3 | 1 |
| `→±…│` | 4 | 4 |

- Por los números, la consola parece dar columna propia a lo que para `unicode-width` mide 0 (inferencia). Tras un texto de los que difieren, lo que la consola coloque por posición caería en otra columna que en nuestra cuadrícula (sin comprobar con un programa real). Decisión abierta **A7**.

### T1.5 · Memoria y tiempo con un millón de líneas (2026-11-26, `measure_history` en release, una ejecución por caso, 80×25)

| | 40 caracteres sin color | 86 caracteres con 4 colores (2 filas de 80) |
|---|---|---|
| Filas en el historial | 1 000 000 | 1 000 000 (unas 500 000 líneas) |
| Memoria privada de más | 89 MB | 128 MB |
| Reajustar a 100, 60 y 80 columnas | 596, 576 y 610 ms (otra corrida: 646, 633 y 618) | 826, 937 y 994 ms (otra corrida: 835, 952 y 1225) |
| Memoria privada de más tras cada reajuste | 91, 91 y 91 MB | 104, 154 y 138 MB |
| Pico de memoria privada del proceso | 192 MB | 239 MB |
| Llenarlo (incluye generar las líneas) | 1,59 s | 3,12 s |

- MB = 1 048 576 bytes. A 100 columnas el caso con color queda en 499 988 filas: cada línea ya cabe en una.
- El llenado incluye generar cada línea en la propia sonda y no dibuja nada: **no se compara** con las medidas de Warp.
- **Para T2:** reajustar un millón de filas tarda entre 0,6 y 1,2 s; no se puede hacer en cada paso de un arrastre de la ventana. Con el límite por defecto (10 000) no se midió.

### T1.1 · ConPTY (2026-11-26, `probe_conpty` en release, una ejecución, Windows 10.0.26200; `cmd` y Windows PowerShell; PowerShell 7 no está instalado y WSL no se probó)

| Caso | Visto |
|---|---|
| Crear, escribir y leer | Las dos shells escriben su marca y salen solas (778 y 983 ms, desde antes de crear la consola). Con la shell abierta, una orden escrita en la tubería de entrada da su resultado en 21 ms (`cmd`) y 60 ms (PowerShell); una sola muestra cada una |
| Cambiar tamaño | PowerShell ve 80 columnas antes y 100 después |
| Cerrar | Con la shell abierta, al cerrar la consola sale sola en 5 ms (`cmd`) y 16 a 17 ms (PowerShell), y la lectura termina. No hizo falta terminar nada |
| OSC 133 (A, B, C, D con código) | **Intactas y en su sitio** entre las marcas de texto, con final BEL y con final ESC `\` |
| 200 líneas con desplazamiento, cada una entre 133;A y 133;D | **200 de 200** en orden |
| OSC 7, OSC 9 y OSC 9;9 | Intactas, con los dos finales, pero **adelantadas** a texto escrito antes que ellas. En esta prueba, OSC 7 llegó antes incluso del borrado inicial de pantalla |
| Lo que ConPTY manda por su cuenta | `ESC[?9001h` (entrada en modo Win32) y `ESC[?1004h` (avisos de foco) al empezar, y los apaga al salir; borra la pantalla y manda el título (OSC 0). No se vio ninguna consulta que esperara respuesta |

**Qué implica:**
- OSC 133 sirve: T5 no se replantea.
- **La posición de OSC 7 y OSC 9 no es de fiar.** OSC 7 se trata como «la carpeta actual» y OSC 9 como un aviso, sin ligarlos a una fila. Un bloque toma la carpeta al llegar su 133;A (T5). Sin comprobar: si se adelantan también a texto que la consola ya había entregado.
- El motor (T1.3, T1.4) tiene que aceptar `?9001` y `?1004` sin romperse. Escribir texto normal y `
` en la entrada funcionó con `?9001` activo.
- La sonda usa `STARTF_USESTDHANDLES` con manejadores vacíos, lanzada con la salida redirigida, y todo llegó por la consola falsa. No se probó sin eso.

## Estado

- [ ] **T8.2** (2026-11-28): programada, con `tools/check.ps1` y el `clippy` de Linux de las capas portables en verde; pruebas del dominio, de la ventana y de la interfaz. En la ventana (release, 1000×640 a 100 %): doble clic, escribir con `á` y `ñ`, `Enter`; el nombre gana al título que puso el programa; vacío vuelve a ese título; pulsar fuera acepta y `Esc` cancela. **Falta, con el autor:** acentos con teclas muertas. **Molestia vista:** el campo mide lo que el nombre que había, así que sobre un nombre corto (p. ej. `web`) solo se ven unas 3 letras de lo que se escribe; ensanchar la pestaña mientras se escribe cambiaría el paso 2.
- [x] **Historial, segunda parte de S3** (2026-11-28): arreglada la pérdida del principio de una línea larga al ensanchar, con prueba del dominio que falla sin el arreglo, y vista en la ventana (ver «Hechos medidos», S3). Queda sin arreglar el eco mal colocado de la orden siguiente.
- [ ] **T8.1** (2026-11-28): programada, con `tools/check.ps1` y el `clippy` de Linux de las capas portables en verde. En la ventana (release, 1000×640 a 100 %): con `Ctrl`+`+` (tecla y teclado numérico) la consola pasó de 107×28 a 74×21 y con `Ctrl`+`0` volvió; `Ctrl`+rueda achica y agranda; no se escribió el archivo de ajustes. **Falta, con el autor:** recorrer todos los tamaños y mirar la nitidez a 100, 125 y 150 %. Al probarlo apareció **texto perdido al volver de una letra grande** (el principio de una línea que a ese ancho quedaba entre el historial y la pantalla): se trata aparte.
- [ ] **T8.1 y T8.2, pasos escritos** (2026-11-28): sin programar; **esperan que el autor los confirme** y que diga cuánto dura el zoom. T8.4 cambia de lista de prohibidos a lista de permitidos y deja fuera las rutas de red. Sigue sin decidir la meta de velocidad: «Objetivo» pide ser más rápida que Warp en cada medida y T4 admite igualar o aceptar una diferencia.
- [ ] **T8 añadido** (2026-11-28, T-D34): el autor eligió qué falta de Warp. Sin pasos todavía: cada tarea los escribe y los confirma el autor antes de programar. Va tras T5 y antes de T6; T8.1 y T8.2 pueden adelantarse.
- [x] **S3 a S5 en la ventana** (2026-11-28): probadas sin fallos (ver «Hechos medidos»). Cierra los «falta verlo en la ventana» de las tres entradas siguientes. S4 y S5 siguen a la espera de que el autor confirme los pasos.
- [ ] **S5 · T3.6** (2026-11-28): programada, con `tools/check.ps1` y el `clippy` de Linux de las capas portables en verde; pruebas del dominio, de la ventana y de la interfaz. Abrir un enlace solo se probó con un abridor falso: **no se abrió ningún navegador**. Dependencias: solo `ShellExecuteW`, de `windows`. **Falta verla en la ventana** y que el autor confirme «T3.6».
- [ ] **S4 · T3.5** (2026-11-28): programada, con `tools/check.ps1` y el `clippy` de Linux de las capas portables en verde; pruebas del dominio, de la ventana (tema e idioma cambian al instante y se guardan) y de la interfaz. **Falta verla en la ventana** (la pantalla del equipo estaba bloqueada), el cambio de fuente en caliente incluido, y que el autor confirme «T3.5 · La pantalla de Ajustes».
- [x] **S3** (2026-11-28): causa hallada y arreglada (T-D33), con prueba del dominio que falla sin el arreglo y la sonda con shells reales (ver «Hechos medidos»). **Pendiente: verlo en la ventana** (encoger, agrandar y subir con la rueda); la pantalla estaba bloqueada.
- [x] **S2** (2026-11-28): reproducida y con causa (repintado de ConPTY); **cerrada como límite conocido** (salida (a), decisión delegada por el autor). Sin cambios de código.
- [x] **S1** (2026-11-28, T-D32): con prueba de `ui` y vista en la ventana real con un programa de Node en pantalla completa (1000×640 a 100 %, una ejecución): arrastrar desde la primera columna llega al programa en la columna 1 y la ventana no cambia; un clic en el lado derecho le llega; con `Mayús` se copia desde la primera letra; la esquina de la barra de estado sigue cambiando el tamaño. **Falta que el autor la vea con Claude Code** en pantalla completa.
- [ ] **T3.4** (2026-11-28): programada, con `tools/check.ps1` y el `clippy` de Linux de las capas portables en verde. Las pestañas y el cierre, con pruebas del servicio y de la interfaz. Con shells reales y sin ventana (sonda desechable, `powershell` y `cmd`, una ejecución): en reposo no cuelga nada de la shell; con `ping` corriendo se ve `PING`; al soltar la consola, la shell y `ping` terminan en unos 115 ms. Probadas en la ventana real por Claude el 2026-11-28, con permiso del autor (ver «Hechos medidos»); de ahí salieron dos arreglos: el nombre de una pestaña de `cmd` con una orden corriendo, y el borde del menú en una ventana estrecha. **Falta que el autor las use** y confirme las decisiones de «T3.4 · Pestañas y perfiles». Los perfiles `pwsh` y `wsl` siguen sin probar. Dependencias: solo una función más de `windows` (la lista de procesos).
- [x] **Espacio entre bloques** (T-D30, 2026-11-28): programado, con `tools/check.ps1` y el `clippy` de Linux de las capas portables en verde. El autor lo probó en su Imperifex: «Funciona y se ve bien», sin detalle por caso. Publicado en `20f6daf`, con la CI en verde. Qué filas caben lo decide `domain::row_gaps`, y de ahí leen el dibujo, el ratón y los bloques.
- [ ] **T3.3** (2026-11-28): programada, con `tools/check.ps1` y el `clippy` de Linux de las capas portables en verde. Probada solo con pruebas (dominio, ventana con shell falsa y el dibujo de la selección). Probada en la ventana real por Claude el 2026-11-28, con permiso del autor (ver «Hechos medidos», T3.3 y T3.4). **Falta probarla con Claude Code.** También falta que el autor confirme las decisiones de «T3.3 · Ratón y selección». Piezas: `domain::selection`, `domain::mouse_report` (de ahí sale ahora también la rueda), `app::window::pointing`; `Action::Output` sustituye a `Action::SelectBlock`. Sin dependencias nuevas.
- 2026-11-27: **actualización del diseño:** editor de órdenes propio bajo la salida (T-D22), con la salida pegada abajo. Tres imágenes de `design/` cambian (oscuro, claro, inglés). El token nuevo `suggestion` se ajusta a 4,5:1. Las preguntas del editor quedan abiertas (A11 a A14), con su tarea T5.6. **T2 no cambia:** el editor necesita la integración de T5.1.
- 2026-11-27: **diseño nuevo** (T-D20): siete imágenes en `design/`, del lienzo del autor; `design/screen.png` se borra. Paleta, ANSI y medidas en «Diseño: tema» y «Diseño: medidas»; T-D21 oscurece dos ANSI del tema claro; nuevas decisiones abiertas A8 a A10. T2 gana una tarea: **T2.10** aplica el diseño a lo ya hecho, y la revisión con programas reales pasa a **T2.11**. Lo que T2.8 y T2.9 llevan programado no cambia de pasos: se terminan, se suben y después va T2.10.
- [ ] **Teclado (parte de T3.1) y `Ctrl`+`C`** (2026-11-27). Programado, con `tools/check.ps1` y el `clippy` de Linux en verde, y probado en la ventana (ver «Hechos medidos»). El autor confirmó en su Imperifex que ahora sí funciona (2026-11-28). Publicado. Teclas con modificadores como las escribe xterm, `F1` a `F12`, `Insert`, `RePág` y `AvPág`; `Alt` antepone `ESC`; `AltGr` solo escribe; `Alt`+`F4` y `Alt`+`Espacio` son de Windows. `Mayús`+`Enter` manda `ESC CR` solo a un programa que pide pegado delimitado (como Claude Code). **De T3.1 falta:** probar `AltGr` y teclas muertas en el PC real.
- [ ] **Lo que faltaba del editor, y T5.2** (2026-11-27), pedido por el autor. Programado, con `tools/check.ps1` y el `clippy` de Linux de las capas portables en verde; publicado a petición del autor (2026-11-28); **falta que pruebe los clics, pegar y «Copiar salida»**. **Pegar** (`Ctrl`+`V`, `Ctrl`+`Mayús`+`V`, `Mayús`+`Insert`; de T3.2): en el editor solo escribe; a un programa va delimitado si lo pidió, y si no y son varias líneas, la barra de estado avisa y hay que pegar otra vez; pegar nunca manda el último salto de línea. **Editor:** `Ctrl`+flechas, `Ctrl`+`Retroceso` y `Ctrl`+`Supr` van por palabras; el clic mueve el cursor; `Tab` completa rutas (T-D29) y `Mayús`+`Tab` vuelve. **Bloques (T5.2):** línea, duración (la mide la integración y va en `133;D;código;ms`), ✓ o ✗ con el código, elegir con un clic y «Copiar salida»; las marcas van en las filas y pasan al historial y por el reajuste. Dependencias: solo dos funciones más de `windows` (portapapeles y memoria global). Decidido al programar: pegar y los bloques no piden la integración para lo primero y sí para lo segundo; un bloque se deja de elegir al ejecutar otra orden. **Falta:** de T5.2, **saltar entre bloques**; seleccionar texto con el ratón y copiarlo (T3.3); IME (T3.2); completar órdenes y parámetros; y **bash de WSL** (T5.1): WSL no está instalado en este PC.
- [ ] **T5.1 y T5.6, adelantadas** (2026-11-27) porque el autor quiere ver ya el editor del diseño. T2 sigue sin cerrar. Programado, con `tools/check.ps1` y el `clippy` de Linux de las capas portables en verde; **falta que el autor lo use** y el commit. **De T5.1 solo PowerShell:** bash de WSL no tiene integración todavía, ni se lee OSC 7. Piezas: `domain::integration` (guion y envío), `domain::shell_state` (marcas), `domain::editor`, `domain::command_history` y el puerto `CommandHistory`, `app::window::typing`, `ui/src/editor`. Decidido al programar, **para que el autor lo confirme**: (a) la consola **no cambia de tamaño** al aparecer la caja (si no, PowerShell se reajustaría en cada orden): la caja tapa filas de abajo y la salida se dibuja encima de ella, sin las filas del prompt; las que no caben se ven con la rueda; (b) con la integración y el editor encendidos, la salida sigue pegada abajo también mientras corre una orden; (c) una orden vacía solo pide otro prompt; `Ctrl`+`C` o `Esc` vacían la caja, y `Ctrl`+`C` con la caja vacía va a la shell; (d) la caja muestra como mucho 10 filas, y las líneas largas se parten; (e) el cursor de la caja es una barra de 2 px que no parpadea. **Falta frente a T5.6 y el diseño:** pegar texto (T3.2), mover el cursor con el ratón, saltar por palabras, completado, y los bloques de T5.2. La latencia de una tecla se mide en T4.
- [ ] T2.11 (2026-11-27): hechos los pasos 1 (**no se programa**: ConPTY borra la consulta), 3 (medidas) y 4 (`ARCHITECTURE.md`). **Falta el paso 2, con el autor**, y su commit; el mensaje previsto («answer the background colour query…») ya no describe lo hecho.
- 2026-11-27: publicados en `main`, con permiso del autor, T2.8 (`61f6d5f`), T2.9 (`63007dd`), T2.10 (`d7c82c2`) y el desplazamiento (`973f6d2`). Cada commit pasó `tools/check.ps1` y el `clippy` de Linux por separado; la CI del último, en verde en Windows y Linux. El autor probó la rueda en Claude Code: funciona.
- [x] **Desplazamiento, adelantado de T3** (2026-11-27): el autor probó la rueda en Claude Code y funciona. Publicado en su propio commit, el cuarto de esta tanda. Se hizo porque el autor ya usa Imperifex y no podía desplazarse en Claude Code. Programado, con `tools/check.ps1` y el `clippy` de Linux de las capas portables en verde; Claude no abrió Claude Code. La rueda, según el programa: si pidió el ratón (`?1000`, `?1002` o `?1003`), un informe por muesca en la celda bajo el puntero, en SGR si pidió `?1006`; si no, en la pantalla alternativa, tres flechas por muesca; si no, tres filas del historial. `Mayús`+`RePág`/`AvPág` mueven una pantalla. Mirando atrás, la vista se queda en su texto aunque llegue salida, y escribir o cambiar de tamaño la devuelve abajo. Sin barra de desplazamiento (el diseño no la tiene). **No incluye** clics ni arrastres para los programas, ni selección y copia: siguen en T3.3. Probado en la ventana real: 200 líneas de PowerShell, hasta arriba y de vuelta; y un programa de Node en pantalla alternativa recibió `ESC[<64;…M` y `ESC[<65;…M`. `Mayús`+`RePág` solo en pruebas. El `settings.json` de Claude Code del autor tiene `tui = fullscreen`.
- [ ] T2.10 (2026-11-27): pasos 1 a 5 programados, con `tools/check.ps1` y el `clippy` de Linux de las capas portables en verde; publicado con permiso del autor en su propio commit; **falta el paso 6 con el autor**. Capturas de Claude a 1280×800 y 100 %, comparadas a ojo: la pestaña y las barras caen donde en el lienzo. **El icono de la pestaña y de la barra de estado lo dibuja el programa**, por decisión del autor (2026-11-27): Segoe Fluent Icons no trae el `>_` suelto del lienzo (`U+E756` lleva marco y `C:`). Es la única excepción a «Iconos: Segoe Fluent Icons»: `domain::prompt_icon` lo calcula al tamaño pedido, con las medidas tomadas de la imagen (caja de 16: trazos de 1,5 con puntas redondas; `>` por (3, 4), (7, 8) y (3, 12); `_` de (8,75, 12) a (13,25, 12)); en la ventana a 100 % ocupa las mismas columnas que en el lienzo. **Difiere:** (b) las letras de la interfaz quedan algo desiguales («Power Shell»), la limitación anotada en T2.8; (c) sin PowerShell 7, la pestaña dice «Windows PowerShell». No visto en la ventana: cerrar en rojo al pasar el ratón (solo en pruebas). Cambia en las pruebas de contraste lo que dice el paso 2 (umbrales 4,5 y 4,0; el 7 y el 15 entran), y la de la sugerencia de PSReadLine: con el blanco gris del tema claro ya se lee sin T-D17, que ahora se prueba con un blanco de 24 bits. Añadido que los pasos no decían: `DrawList.rounded` y esquinas suavizadas en el sombreador (probadas leyendo píxeles), porque la pestaña pide radio 6; `TextMeasure` recibe el tamaño de letra en píxeles, para que los tamaños vivan en `ui/src/metrics.rs`; el nombre de la pestaña lo decide `shell::tab_name` («Símbolo del sistema» se traduce); la pestaña no hace nada al pulsarla (mueve la ventana, como la franja) y no se dibuja si no cabe. `Segoe UI Variable Text` está instalada y da los mismos avances que `Segoe UI` con otros dibujos.
- [x] T2.9 (2026-11-27): **programada y conectada a la ventana**, con `tools/check.ps1` y el `clippy` de Linux de las capas portables en verde; publicada con permiso del autor, que ya la usa. Probada en la ventana real por Claude, con permiso del autor: teclas enviadas solo a esa ventana y capturas solo de ella (ver «Hechos medidos»); ajustes de prueba en un `%APPDATA%` temporal. Decidido al programar (el autor autorizó publicarlo; no dio un sí por separado a cada punto): (a) el fondo `surface` ocupa toda la zona bajo la barra y la cuadrícula va dentro, a `Space::L` (antes `surface` era solo `terminal_area`: la letra habría tocado su borde); (b) **al terminar la shell se cierra la ventana**; (c) mientras hay un dibujo pendiente no se lee más salida, para que un programa que no para de escribir no deje la ventana sin turno para dibujar. Añadido que los pasos no decían: ConPTY no cierra su salida cuando el programa sale, así que el adaptador vigila el proceso y avisa; `DrawList` tiene una capa que flota, para que la cuadrícula no tape la ayuda de la barra; una marca suelta se coloca según dónde está su dibujo, no según su avance. Dos fallos que solo se vieron en la ventana, corregidos: minimizar cortaba las líneas a 14 columnas, y los acentos sueltos salían a la derecha de su letra.
- [ ] T2.8 (2026-11-27): programada, con `tools/check.ps1` en verde; publicada con permiso del autor; **falta anotar la prueba a mano a otra escala** (a 100 % el autor ya la usa). Comprobado sin ventana: se dibujó `ui::frame` en una textura y se miró la imagen (temas oscuro y claro, escalas 100, 125 y 150 %, español e inglés, maximizada y la ayuda sin salirse); y una prueba nueva del renderizador lee los píxeles de un rectángulo y una letra (necesita tarjeta gráfica; se salta en la CI). En este PC, `Cascadia Mono` está instalada y sus cuatro caras salen **sin simulación** y distintas entre sí. Su celda a 12 pt: 9×19 px a 100 %, 12×23 a 125 % y 14×28 a 150 %. La ayuda de los botones se programó (no pasa a T3). Decidido al programar: **dependencia nueva `windows-core`** (la que nombra `#[implement]`, para la fuente de reserva; aprobada por el autor el 2026-11-27); el texto se coloca letra a letra, sin kerning, y cada glifo empieza en un píxel entero, así que el espacio entre letras puede variar hasta medio píxel (en las capturas se nota un poco en «Minimizar» a 100 %); `GlyphKey` es cara, glifo y tamaño, porque negrita y cursiva ya son caras distintas; si el atlas se llena, se vacía y se rehace **el mismo** cuadro; el aviso de fuente no encontrada sale solo en el registro (la ventana aún no tiene dónde mostrar avisos); la celda se mide con `DirectWriteText::cell`, que nada usa hasta T2.9.
- [x] T2.7 (2026-11-27): programada, con `tools/check.ps1` en verde. A mano: el autor probó la ventana en su PC y dijo «Todo funciona como es esperado», en respuesta a la lista de diez puntos (barra, mover y redimensionar, ajuste de Windows, maximizar y minimizar, menú, otro monitor y escala, sombra y esquinas, cambio de tema sin reiniciar); no dio detalle por punto. CPU en reposo medida (ver «Hechos medidos»). **Sigue T2.8 🖥.** Cambios respecto a los pasos: `Renderer::draw` aún no recibe `TerminalPicture` (llega con T2.9); `ui::frame` ya no recibe `TextMeasure` hasta T2.8, para no poner un doble en el binario; no se usa `Win32_Graphics_Dwm`: lo de Luminifex sirve para volver de pantalla completa, que aquí no hay (en la sonda las esquinas ya salían redondeadas; falta verlo en la ventana real); los botones actúan al soltar, si se pulsó en el mismo (`Pointer::held_from`); el doble clic lo decide `domain::mouse`; cerrar se dibuja como un cuadro lleno, porque con rectángulos no sale una equis.
- [x] T2.6 (2026-11-27): sonda de winit. Pasa todo menos el menú de diseños de ajuste, y el autor decide vivir sin él (T-D19). **Sigue T2.7 🖥.**
- [x] T2.5 (2026-11-27): crate `imperifex-ui` con `layout`, los tipos que cruzan capas en `domain` y las dos guardas nuevas, que fallaron al meter a mano un color y un texto sueltos en `ui`. `frame` solo pone el fondo y el lugar de la salida. **Sigue T2.6 🖥:** necesita el permiso del autor.
- [x] T2.4 (2026-11-27): programada y probada. La CLI habla español o inglés; los textos con datos usan `{}` y `i18n::fill`. En este PC se leyó `es-MX` y tema oscuro, y la vigilancia arrancó. A mano: el autor cambió el tema de Windows y confirmó que los cambios llegan; no se midió cuánto tardan. Siguen en español los errores que vienen de `platform` y el nombre «Símbolo del sistema» (se ve en el menú de T3.4).
- [x] T2.3 (2026-11-27): `Settings`, lectura campo a campo, `SettingsService` y el archivo (probado en carpetas temporales; nada lo usa todavía). Decidido al programar: si el archivo no se puede leer o copiar, **no se escribe sobre él** (texto `SettingsLocked`); una copia dañada igual a una anterior no se repite; `SettingsService::load` devuelve el servicio, no solo los ajustes.
- [x] T2.2 (2026-11-27): `domain::theme` (tema, paletas, contraste, colores de una celda) y `domain::space`. Las pruebas confirman los contrastes que dice el plan.
- [x] T2.1 (2026-11-27): `domain::i18n` (regla del idioma, `strings!`, plurales y números). La prueba `compile_fail` y su gemela que sí compila pasan.
- [x] T1.7 (2026-11-26): perfiles como datos; `powershell` y `cmd` probados; `pwsh` y `wsl` sin probar. **T1 completo. PAUSA:** antes de T2 se cierran A2 a A5 y el planificador escribe sus pasos.
- 2026-11-27: A2 a A5 cerradas (T-D13 a T-D16). Faltan los pasos de T2.
- 2026-11-27: pasos de T2 escritos (Opus). T-D16 confirmada (`Cascadia Mono`, la instalada, `Consolas` si falta); nuevas T-D17 (contraste mínimo) y T-D18 (entrada mínima en T2). T2 pasa de 7 a 10 tareas: la sonda de winit (T2.6), el texto (T2.8) y los programas reales (T2.10) van aparte. Sigue T2.1.
- [x] T1.6 (2026-11-26): ConPTY, sesión y `run --headless`, probados con `cmd` y Windows PowerShell. Los anchos difieren en 5 de 10 casos: A7.
- [x] T1.5 (2026-11-26): historial con límite y reajuste. Un millón de filas: 89 MB sin color y 128 MB con color; reajustarlo, de 0,6 a 1,2 s. La prueba al azar encontró que se perdía texto al reajustar dos veces un carácter doble cortado; corregido, con su prueba.
- [x] T1.4 (2026-11-26): estilos, SGR, pantalla alternativa, regiones, insertar y borrar y los modos, en `domain`. Probado con pruebas.
- [x] T1.3 (2026-11-26): `vte` 0.15.0 sin `std` tras el puerto `SequenceParser`; el significado, en `domain::interpret`. Probado con pruebas; todavía no le llega ninguna shell. La prueba del límite de OSC se vio fallar con `std` activado (guardó 1 048 577 bytes).
- [x] T1.2 (2026-11-26): la cuadrícula en `imperifex-domain`, probada solo con pruebas; ningún programa real escribe aún en ella.
- [x] T1.1 (2026-11-26): sonda ConPTY; resultados en «Hechos medidos».
- 2026-11-26: el autor aplaza la línea base hasta T4 y aprueba `vte` (T-D10, T-D11). Empieza T1.
- 2026-11-25: plan escrito a partir de `design/screen.png`. Nada programado. Nada de A0 ni de las sondas de este plan verificado.
