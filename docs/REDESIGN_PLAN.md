# Imperifex · Rediseño Arena (plan, 2026-12-03)

> Estado: **aprobado (2026-12-03).** El autor delegó todas las decisiones pendientes («Te dejo que tomes todas las decisiones pendientes»): en la sección 10 cada pregunta queda decidida con la recomendación que traía. El autor puede reabrir cualquiera.
> Encargo y referencia: `design/guia-de-estilos.md` (la «guía») y sus tres imágenes de `design/`. Este plan las sigue en medidas, colores, textos e interacción; donde la guía deja algo «por diseñar» o choca con el código o con una decisión anterior, aquí hay una propuesta y una pregunta.
> **D1 (2026-12-03, el autor):** sin cortes diagonales. Las piezas, medidas y colores de la guía se quedan, pero rectas; la única diagonal es el logo. Cambia la sección 2 de la guía («Cortes diagonales», 5.4 y 6.4 ya no se aplican). Motivo: con el panel de agentes los cortes se acumulan (chips, «Responder», «Ver», «Abrir») y la pantalla deja de ser tranquila.
> Las reglas de trabajo son las de `docs/PLAN.md` («Cómo se usa este plan», reglas 1 a 9) y las de «Siguiente» de `docs/TERMINAL_PLAN.md`. Este plan no las repite: las da por sabidas.

## 1. Resumen

1. **Qué cambia:** todo lo que se ve. Paleta Arena (lienzo azul noche y acento menta `#00E5A8`), escala en rem enteros, Saira Condensed y Iosevka Charon Mono incluidas en el programa, piezas rectas (sin cortes diagonales ni esquinas redondeadas; decisión D1), cabecera de 3rem, bloques con fila de metadatos, editor con fila de contexto, panel de agentes a la derecha, avisos breves y paleta de órdenes.
2. **Qué no cambia:** el motor (cuadrícula, intérprete, ConPTY, historial, reajuste), la arquitectura de capas, los atajos que ya existen y las funciones que ya hay. Ninguna se pierde: lo que no tiene sitio en el diseño se pregunta (sección 3.3).
3. **Qué sale:** la barra de estado y la línea de atajos bajo el editor, una vez que su contenido tenga otro sitio.
4. **Fases:** R0 preparación, R1 tokens y fuentes, R2 cabecera y pestañas, R3 bloques, R4 editor, R5 panel de agentes, R6 paleta e historial, R7 resto de pantallas, R8 tema claro y pulido.
5. **Orden con el plan actual:** el rediseño sustituye a T5.4 y T5.5 y se apoya en T6 (agentes), T8.3 (`Ctrl`+`R`) y T8.7 (paneles divididos). Dónde va respecto al hito de uso diario, T4 y la publicación de `v0.1.0` lo decide el autor (P1).

## 2. Inventario actual

### 2.1 Dónde se dibuja hoy

| Qué | Dónde | Notas |
|---|---|---|
| Colores | `crates/imperifex-domain/src/theme/palette.rs` | **Única** fuente de colores: 15 tokens y 16 ANSI por tema. Guarda `ui_has_no_loose_colours` en `crates/imperifex-domain/tests/architecture.rs` |
| Contraste | `theme/contrast.rs`, `theme/cell_colors.rs` | Pruebas de 4,5:1 y contraste mínimo de celda (T-D17) |
| Espaciado | `crates/imperifex-domain/src/space.rs` | `Space { Xs 4, S 8, M 12, L 16, Xl 24, Xxl 32 }`. `ui/src/layout.rs` solo acepta `Space` |
| Medidas | `crates/imperifex-ui/src/metrics.rs` | ~30 constantes `f32` en px lógicos (barra 40, pestaña 32, radios 4/6/8, letras 12/13/14…), `metrics::px(logical, scale)` |
| Letra | `crates/imperifex-platform/src/text/` | DirectWrite. Interfaz `Segoe UI Variable Text`, iconos `Segoe Fluent Icons`, cuadrícula la de `Settings.font.family` (`Cascadia Mono` 12 pt) o `Consolas`. Sin pesos: `UiFont { Text, Icons, Mono }` |
| Formas | `domain/draw.rs`, `platform/src/instances.rs`, `platform/src/render/shaders.hlsl` | `DrawList { rects, rounded, texts, floating_rects, floating_texts }`. Una instancia por rectángulo o glifo; el sombreador sabe redondear esquinas. **No sabe cortar en diagonal** |
| Composición | `crates/imperifex-ui/src/lib.rs` (`frame`) | Barra de título → salida (con `Space::L` alrededor, 0 en pantalla completa) → editor pegado abajo → barra de estado; encima, búsqueda, menú y ayudas |
| Barra de título y pestañas | `ui/src/titlebar.rs`, `titlebar/tabs.rs`, `tabs/name.rs`, `titlebar/labels.rs` | 40 px; pestañas de 32 con radio 6 e icono del perfil que se vuelve equis; `+`, `⌄` y menú de perfiles; botones de 46×40 |
| Bloques | `domain/blocks.rs`, `domain/row_gaps.rs`, `ui/src/blocks.rs`, `blocks/labels.rs` | Una sola cuadrícula: los bloques son filas con marcas OSC 133. `RowGaps` mete el **mismo** hueco (`S`) sobre la fila de cada prompt. A la derecha de la orden: «Copiar salida», duración y ✓/✗ (T-D27) |
| Editor | `domain/editor.rs`, `ui/src/editor.rs`, `editor/wrap.rs`, `editor/hints.rs` | Caja `raised` con el prompt de la shell, varias líneas, sugerencia en gris; debajo la línea de atajos |
| Barra de estado | `ui/src/statusbar.rs` | 28 px: perfil y avisos (confirmación al cerrar, etc.) |
| Búsqueda | `ui/src/search.rs` | Cuadro flotante arriba a la derecha (`Ctrl`+`Mayús`+`F`) |
| Ajustes | `ui/src/settings.rs`, `domain/settings_page.rs` | Filas con flechas (T3.5) |
| Errores | `ui/src/notice.rs` | Líneas en `error` arriba de la salida |
| Modelo | `domain/view.rs` | `Model`, `Action`, `Pointer`, vistas de cada parte |
| Estado | `crates/imperifex-app/src/window.rs` y `window/*.rs` | `Core`: pestañas, salida, editor, selección, búsqueda, ajustes, zoom |
| Atajos | `apps/imperifex/src/window/translate.rs` (`shortcut`) | Tabla en 2.3 |
| Sistema | `platform/src/appearance.rs`, `language.rs` | Tema e idioma de Windows. No lee reducción de movimiento ni contraste alto |

Precedente útil en la familia: Spectrifex carga una fuente desde memoria con `IDWriteFactory5::CreateInMemoryFontFileLoader` (`spectrifex-platform/src/overlay/letters.rs`) y la recorta con `tools/subset_fonts.py` (fontTools). Sus iconos son Lucide (trazo de 2 px), como pide la guía.

### 2.2 Funciones: estado

| Función (Warp sin IA y guía) | Estado | Dónde / tarea |
|---|---|---|
| Bloques por orden, duración, código de salida | Existe | T5.2 |
| Copiar la salida de un bloque | Existe | T5.2 |
| Fila de metadatos (ruta, rama, hora) | Falta | R3 |
| Duración en vivo de la orden en curso | Falta (la duración la da la shell al terminar) | R3.4 |
| Repetir, Filtrar | Falta | R3.3, R7.1 |
| Navegar bloques con teclado, varios a la vez | Falta | R3.5 |
| Plegar bloques largos | Falta | P20 |
| Editor propio, varias líneas, sugerencia del historial | Existe | T5.6, T-D22, T-D24 |
| `Tab` completa rutas | Existe (sin menú) | T-D29 |
| Menú de autocompletado | Falta | R4.3 |
| Resaltado de sintaxis en el editor | Falta | R4.2 |
| Pestañas, menú de perfiles, cerrar con confirmación | Existe | T3.4 |
| Renombrar pestañas | Existe | T8.2 |
| Zoom de la letra | Existe | T8.1 |
| Buscar en el historial, enlaces | Existe | T3.6 |
| Ajustes | Existe (sin estilo) | T3.5 |
| Tema claro y oscuro, español e inglés | Existe | T2 |
| Paleta de órdenes | Falta | T5.4 → R6.2 |
| `Ctrl`+`R` en las órdenes pasadas | Falta | T8.3 → R6.3 |
| Paneles divididos | Falta | T8.7 |
| Clic en ruta de archivo, otras shells, bloques en SSH | Falta | T8.4 a T8.6 |
| Agentes: detección, estado, panel | Falta (ni A0 se ha corrido) | A0, T6 → R5 |
| Avisos breves | Falta | R2.4 |
| Rama y cambios de git | Falta (T5.3 sin hacer) | R3.1, R3.6 |
| Temas ANSI del usuario, flujos guardados | Fuera por T-D34 | P33 |
| Foco con teclado en la interfaz, nombres accesibles | Falta | R2.6, P14 |
| Reducción de movimiento, contraste alto | Falta | R1.7 |

### 2.3 Atajos que existen y conflictos

| Atajo | Hace | Conflicto con lo nuevo |
|---|---|---|
| `Ctrl`+`C` | Copia con selección; si no, interrumpe | — |
| `Ctrl`+`V`, `Mayús`+`Insert` | Pega | — |
| `Ctrl`+`Mayús`+`C`, `Ctrl`+`Insert` | Copia | — |
| `Ctrl`+`Tab`, `Ctrl`+`Mayús`+`Tab` | Cambia de pestaña | — |
| `Ctrl`+`Mayús`+`T` / `W` | Abre / cierra pestaña | — |
| `Ctrl`+`Mayús`+`E` | Enciende y apaga el editor | — |
| `Ctrl`+`Mayús`+`F` | Buscar | — |
| `Ctrl`+`,` | Ajustes | — |
| `Ctrl`+`+` `=` `-` `0`, `Ctrl`+rueda | Zoom | — |
| `Mayús`+`RePág`/`AvPág` | Desplaza la vista | — |
| `Enter`, `Mayús`+`Enter`, `→`, `↑`, `Tab` en el editor | Ejecuta, línea nueva, acepta sugerencia, historial, completa ruta | La guía dice «`Tab` completa: …» y «`Tab` acepta la sugerencia» (P21) |
| **Nuevo** `Ctrl`+`P` | Paleta | Lo usan bash/readline (orden anterior), vim, Emacs. El plan anterior eligió `Ctrl`+`Mayús`+`P` por eso (P31) |
| **Nuevo** `Ctrl`+`R` | Historial | Lo usan PSReadLine y bash. T8.3 ya decidió: solo con el editor (P31) |
| **Nuevo** `Ctrl`+`Mayús`+`A` | Panel de agentes | Libre en Imperifex. En Windows Terminal es «seleccionar todo» |
| **Nuevo** `Ctrl`+`↑`/`↓` | Bloque anterior / siguiente | Propuesta (P19); solo con el editor activo |
| **Nuevo** `F6` | Pasar el foco entre zonas | Propuesta (P13) |

### 2.4 Lo que el código ya responde de la guía (sección 12)

1. **Funciones de Warp:** tabla 2.2.
2. **Sistemas:** solo Windows (10 build 19041 o posterior, `fexarium.json`). Botones de ventana propios a la derecha, ajuste de Windows sin el menú de diseños (T-D19).
3. **Agentes:** no se detectan todavía. No hay código de agentes; la sonda A0 no se ha corrido. El plan de T6 ya prevé árbol de procesos, ganchos y una tubería (`TERMINAL_PLAN.md`, «Diseño: agentes»).
4. **Temas:** `ThemeChoice { System, Dark, Light }`, cambio sin reiniciar. Cada tema trae sus 16 ANSI fijos; no hay temas del usuario (T-D34). El fondo de la cuadrícula es el token `surface`.
5. a 8.: son del autor (P25, P26, tema claro ya existe, sección 2.3).

## 3. Correspondencia antes y después

### 3.1 Tokens de color

Los nombres del código siguen en inglés, como el resto. Valores: los de la guía, sección 5.3.

| Hoy | Nuevo (guía) | En el código | Notas |
|---|---|---|---|
| `background` | `fondo` | `background` | |
| `surface` | `lienzo` | `canvas` | También es el fondo por defecto de la cuadrícula y la respuesta a OSC 11 |
| `raised` | `panel`, `tarjeta`, `seleccion` | `panel`, `card`, `selected_block` | Tres usos que hoy comparten color |
| `text` | `texto` | `text` | |
| `muted` | `texto-sec` | `text_secondary` | |
| `accent` | `acento` (relleno) y `acento-texto` | `accent`, `accent_text` | En claro, el menta nunca es texto |
| — | `tinta-acento` | `on_accent` | |
| `error` | `error-texto` | `error_text` | |
| — | `apagado` | `dim` | Solo marca de pestaña (forma, no texto) |
| — | `fallo-marca`, `fallo-chip` | `fail_mark`, `fail_chip`, `on_fail_chip` | |
| `suggestion` | — | `text_secondary` | La sugerencia en línea va en `texto-sec` sobre `panel` (7,57:1 oscuro, 7,58:1 claro) |
| `selection` | — (la guía no lo define) | `text_selection` | Fondo del texto seleccionado con el ratón. **Valor nuevo**: menta mezclado con `lienzo` hasta que `text` dé 4,5:1; se mide en R1.1 |
| `line` | Separador de paneles divididos: `fondo` | — | Entre bloques ya no hay línea: los separa el espacio y la fila de metadatos |
| `close_hover`, `on_close_hover` | — | Se quedan si el autor quiere (P7) | La regla «el rojo es solo para fallos» choca con el rojo de cerrar de Windows |
| `ok`, `warning`, `waiting` | — | Se retiran al final (R8.2) | «Correcto» no se destaca; los avisos van en avisos breves; «te espera» es menta |

**Contraste medido el 2026-12-03** (WCAG, con los valores de la guía): en oscuro, `texto`, `texto-sec`, `acento-texto` y `error-texto` dan al menos **6,17:1** sobre `fondo`, `lienzo`, `panel`, `tarjeta` y `seleccion`; en claro, al menos **4,87:1**. `tinta-acento` sobre `acento`, 10,1:1; blanco sobre `fallo-chip`, 5,3:1. `apagado` no es texto (marca): 4,26:1 el peor en oscuro, 3,94:1 en claro sobre `fondo`, suficiente para una forma (3:1). En claro, el relleno menta contra `fondo` da 1,22:1: la pestaña activa se distingue por su texto y su forma, no por el color; se anota y se mira en R8.1.

### 3.2 Piezas

| Hoy | Nuevo | Tarea |
|---|---|---|
| Barra de título de 40 px, nombre a la izquierda | Cabecera de 3rem: pieza izquierda (logo, «IMPERIFEX», pestañas, `+`) y derecha (Agentes, «N te espera», ventana) sobre `fondo` | R2.2 |
| Pestaña con radio 6, icono del perfil, equis al pasar | Pestaña recta de 3rem, sin icono, marca cuadrada opcional; la equis según P11 | R2.5 |
| `⌄` y menú de perfiles | Según P10 | R2.5 |
| Botones de ventana de 46×40 | 3×3rem, iconos de 16 px | R2.2 |
| Ayuda al dejar el ratón sobre un botón | Se queda, con el estilo del aviso breve | R2.2 |
| Barra de estado (perfil y avisos) | **Sale.** Avisos → avisos breves; perfil → P8; confirmación al cerrar → P9 | R2.3 |
| Línea entre bloques (T-D30) | Espacio y fila de metadatos | R3.2 |
| ✓ y duración a la derecha de la orden (T-D27) | Fila de metadatos encima de la orden: ruta, rama, duración, hora, chip «Falló, código N» | R3.3 |
| Bloque elegido con radio 4 en `raised` | Fondo `seleccion` de lado a lado, marca menta, acciones a la derecha | R3.3 |
| «Copiar salida» con icono | Botón de texto «Copiar salida», más «Filtrar» y «Repetir» | R3.3 |
| Prompt de la shell en las filas del bloque | La orden sola en Iosevka 700 (P15) | R3.0 |
| Caja del editor con el prompt de la shell | Fila de contexto (ruta, rama, cambios, «Ctrl+P paleta de comandos») y `›` | R4.1 |
| Línea de atajos bajo el editor | **Sale** (P22); los atajos se ven en la paleta | R4.1 |
| Sugerencia en gris dentro de la línea | Se queda; a la derecha, «Tab completa: …» (P21) | R4.1 |
| Cuadro de búsqueda flotante | Barra compacta de 3rem | R7.1 |
| Ajustes con flechas | Grupos con título de 1,5rem y botones contiguos | R7.2 |
| Errores en rojo arriba de la salida | Estados vacíos y errores con una frase de qué hacer | R7.3 |
| Panel de agentes (no existe) | Columna de 24rem a la derecha | R5 |
| Paleta (no existe) | 40rem a 6rem del borde superior | R6.2 |

### 3.3 Lo que no tiene sitio en el diseño (se pregunta, no se quita)

- Nombre del perfil de la pestaña (hoy en la barra de estado): P8.
- Confirmación al cerrar con procesos vivos (hoy en la barra de estado): P9.
- Menú de perfiles `⌄`: P10.
- Equis para cerrar pestaña: P11.
- Línea de atajos del editor: P22.
- Rojo de cerrar al pasar el ratón: P7.
- El prompt propio del usuario (por ejemplo oh-my-posh) en los bloques y en el editor: P15.

## 4. Sistema de tokens

**Fuente única: `imperifex-domain`.** Allí ya vive la paleta y lo exigen las guardas; `ui` solo lee el `Model`.

| Qué | Dónde | Forma |
|---|---|---|
| Colores | `domain/theme/palette.rs` | `Palette` con los campos de 3.1 y `ansi: [Rgb; 16]`, uno por tema. Sigue siendo el único sitio donde se escribe un color |
| Escala | `domain/scale.rs` (nuevo; sustituye a `space.rs` al final) | `const REM: f32 = 16.0` (la única vez). Tipos cerrados, para que el compilador impida un valor fuera de la escala: `Space { Half, One, Two, Three, Four }` (padding, margin, gap: 0,5 a 4rem); `Height { Chip, Control, TwoLines }` (2, 3, 4rem); `TypeSize { Body, Ui, Lead, Title }` (1, 1,25, 1,5, 2rem); `IconSize { Small, Medium, Large }` (16, 24, 32); `Width::rem(n: u16)` solo enteros (panel 24, paleta 40); `Stroke { Focus, Icon, Split }` (2 px) y `FOCUS_INSET` (6 px), los únicos en px. Cada tipo tiene `px(scale) -> u32` redondeado |
| Letra | `domain/type_style.rs` (nuevo) | `TextStyle` con un valor por fila de la tabla 5.2 de la guía (`PanelTitle`, `ActiveAgent`, `AppName`, `Tab`, `TabActive`, `AgentName`, `Meta`, `SectionLabel`, `Chip`, `Command`, `Output`, `Editor`, `AgentMessage`, `Button`, `Toast`): familia, `TypeSize`, peso, mayúsculas, espaciado entre letras, números de ancho fijo |
| Dibujo | `domain/draw.rs` | Solo rectángulos y texto: `rounded` desaparece en R8.2 (sin esquinas redondeadas) y no hay formas nuevas (D1) |

**Cambio de tema:** igual que hoy (`resolve_theme`, `SystemAppearance::watch`, sin reiniciar). `palette(theme)` devuelve la paleta entera, marco y ANSI.

**Temas ANSI y marco:**
- El **marco** (cabecera, editor, panel, paleta, avisos) usa siempre sus tokens. No cambia con los colores ANSI.
- La **cuadrícula** usa `canvas` como fondo por defecto y `text` como letra por defecto; los programas eligen entre los 16 ANSI de la paleta del tema, el cubo de 256 o color directo.
- Hoy no hay temas ANSI del usuario (T-D34). Si llegan (P33), el lienzo toma el fondo del tema ANSI, como recomienda la guía, y el marco no cambia; el editor y el panel siguen en `panel`, así que una paleta rara solo afecta a la cuadrícula.
- Lo que protege la legibilidad: el contraste mínimo de celda (T-D17) sigue igual, y una prueba exige que los ANSI 1 a 7 y 9 a 15 den 4,5:1 sobre `canvas`, `selected_block` y `panel` en los dos temas.
- La guía pinta las líneas de error de `cargo` en `error-texto`: la terminal no clasifica líneas, así que eso solo ocurre si el ANSI rojo **es** ese color. Propuesta (P5): ANSI 1 = `error-texto` del tema, y el resto se ajusta lo mínimo para pasar la prueba sobre los fondos nuevos, como se hizo en T-D21.

**Valores sueltos:**
- Guardas que ya existen: ningún color ni texto visible suelto en `ui`.
- Guardas nuevas (R8.2): en `crates/imperifex-ui/src` (sin pruebas) no hay literales de coma flotante ni llamadas a `metrics::px`; `metrics.rs` desaparece o solo contiene constantes de los tipos de `scale.rs`. En `domain/scale.rs`, una prueba recorre cada valor y comprueba que está en la tabla 5.1 de la guía. Otra guarda: en `ui` no se usa `Rounded` ni ninguna forma que no sea un rectángulo.
- Guarda del menta (R8.2): `palette.accent` y `palette.accent_text` solo se leen en los archivos de la lista de la sección 4 de la guía (pestaña activa, selección, «te espera», cursor, ruta, prompt, botón principal, chips). Una lista explícita en `architecture.rs`.

## 5. Componentes

Viven en `crates/imperifex-ui/src/parts/` (nuevo). Cada uno es una función pura que recibe el área, el estado y el `Model` (por la paleta y la escala), añade a la `DrawList` y dice qué `Action` pide el ratón. Pruebas con el `TextMeasure` falso de `ui/src/testing.rs`.

| Pieza | Interfaz | Estados |
|---|---|---|
| `piece` | `piece(area, color)`: un rectángulo de fondo, para las dos piezas de la cabecera | — |
| `chip` | `chip(at, text, Kind { Accent, Neutral, Fail }) -> Rect` (2rem de alto, estilo `Chip`, padding `0 0.5rem`). No es pulsable | — |
| `button` | `button(area, text_or_icon, Kind { Primary, Neutral, Text, Icon }, state) -> Option<Action>` (3rem) | Normal, ratón encima (opacidad 75 %, sin transición), pulsado, con foco (contorno), oculto (ni se dibuja ni responde) |
| `tab` | `tab(area, name, active, mark: Option<Mark>, state)`; `Mark { Working, Waiting }` | Activa, inactiva, ratón encima, renombrando, con foco |
| `mark` | Cuadrado de 0,5rem en el color que toque | — |
| `focus_ring` | Contorno de 2 px en el color de texto del control, 6 px hacia dentro | — |
| `toast` | `toast(window, text)`: centrado a 4rem del borde superior, colores invertidos, 1,25rem 800 | Visible hasta 2,6 s; no recibe foco ni clics |
| `side_panel` | Columna de ancho fijo con contenido de ancho fijo, recorte para la animación y desplazamiento propio | Abierto, abriendo, cerrando, cerrado, superpuesto |
| `row` | Fila de 3rem (una línea) o 4rem (dos líneas): título, subtítulo, acción a la derecha | Normal, elegida (menta en la paleta; `seleccion` en el autocompletado), con foco |
| `card` | Tarjeta `card` con padding `1rem 2rem` y gap 0,5rem | — |
| `section_label` | «EN CURSO», «INSTALADOS» | — |
| `block_mark` | Barra recta de 0,5×3rem | Fallo, elegido, en curso |

**Formas en el renderizador:** ninguna nueva (D1). Todo es rectángulo o glifo; el sombreador no cambia.

**Logo (R1.3):** flecha inclinada y guion bajo en menta, 24 px, la única diagonal. Se dibuja como el icono de la shell (`domain/prompt_icon.rs`): una regla pura da la cobertura de cada píxel al tamaño pedido y va al atlas como un glifo. Sin cambios en el sombreador.

**Iconos:** P2 (Lucide recortado, como Spectrifex, o Segoe Fluent).

## 6. Pantallas

| Pantalla | Decidido (guía e imágenes) | Falta diseñar o decidir |
|---|---|---|
| Ventana principal, oscuro | Todo lo de las secciones 6 y 7 de la guía | Desborde de pestañas (P12), estado «en curso» del bloque (R3.4: propuesta abajo) |
| Agentes ocultos | Terminal a todo el ancho; «N te espera» sigue | — |
| Tema claro | Tokens de la guía | Revisión de ANSI (P5) |
| Bloque en curso | Marca `acento`, duración en vivo | **Propuesta:** la duración en vivo se dibuja en `texto-sec` y se actualiza una vez por segundo, solo mientras el bloque se ve; sin hora de fin. Se aprueba con su captura en R3.4 |
| Programas a pantalla completa | T-D5: sin bloques ni márgenes, sin editor, cuadrícula en todo el lienzo bajo la cabecera | — |
| Paleta (`Ctrl`+`P`) | Guía, sección 8 | **Captura aprobada por el autor antes de cablearla** (R6.2) |
| Historial (`Ctrl`+`R`) | Mismo patrón | Captura aprobada (R6.3) |
| Autocompletado | Filas de 3rem, activo en `seleccion`, coincidencia en 700 | Captura aprobada (R4.3) |
| Paneles divididos | Separador de 2 px en `fondo`, marca menta discreta en el panel con foco | Se programa con T8.7; captura aprobada antes |
| Buscar y filtrar | Barra de 3rem; resaltado sin tapar texto | Qué hace «Filtrar» (P35); captura aprobada |
| Ajustes | Grupos de 1,5rem, botones contiguos; secciones Apariencia, Terminal, Teclado, Agentes, Acerca de | **Conviene que el autor la diseñe en el lienzo antes** (es la pantalla más grande sin imagen) |
| Temas | Vista previa ANSI sobre un bloque | Fuera por T-D34 salvo que el autor lo cambie (P33) |
| Flujos guardados | Paleta o panel izquierdo | Fuera por T-D34 salvo que el autor lo cambie (P33) |
| Estados vacíos y errores | Una frase de qué hacer | Textos en R7.3; «comando no encontrado» (P36) |
| Primera ejecución | Shell, fuente y tema | P34 |

**Conviene diseñar en el lienzo antes de programar:** Ajustes, y si se aprueban, Temas y Flujos. Para la paleta, el historial, el autocompletado, la búsqueda y el bloque en curso basta con la guía: Sonnet hace la captura (R0.2) y el autor la aprueba antes de cablear la pieza.

## 7. Fases y tareas

Cada tarea es un commit con `tools/ship.ps1`, en orden. **🖥** = abre la ventana (regla 9). **📷** = la tarea termina con capturas de R0.2 que el autor aprueba: hasta entonces la tarea queda «hecha, falta aprobar» y se sigue con la siguiente solo si no depende de su aspecto. **⛔ Pn** = sigue la decisión Pn de la sección 10 (ya tomada); si un hecho medido la contradice, se para y se pregunta. Cada fase termina en **PAUSA**.

Mientras dure el rediseño conviven lo viejo y lo nuevo: una pieza pasa a los tokens nuevos cuando se rediseña. `Space` y los tokens viejos se borran en R8.2. **Nada se queda a medias entre dos commits**: cada commit compila, pasa las pruebas y deja la ventana usable.

### R0 · Preparación

#### R0.1 Las decisiones, al plan (sin código)
Cuando el autor responda la sección 10, quien programa copia cada respuesta a la tabla «Decisiones tomadas» de `docs/TERMINAL_PLAN.md` como T-D35 y siguientes, con la fecha (también D1, sin cortes diagonales), y marca las que cambian: T-D8 (escala), T-D16 (fuente de la salida), T-D20 (paleta, letra, panel de 340 px, radios, orden de estados), T-D27 y T-D30 (rótulos y espacio de bloques), T-D22 (atajos bajo el editor), «Diseño: tema», «Diseño: espaciado» y «Diseño: medidas» pasan a remitir a este plan. «La referencia de diseño» pasa a nombrar las tres imágenes nuevas y la guía.
**Commit:** `docs(plan): the Arena redesign decisions`

#### R0.2 Capturas sin ventana
Para comparar con las imágenes sin abrir la ventana (no es 🖥).
1. `domain/png.rs`: codificador PNG puro (RGBA de 8 bits, deflate sin comprimir en bloques *stored*, CRC-32 y Adler-32 propios). Sin dependencias. Pruebas: los CRC de ejemplos conocidos y la cabecera.
2. `platform/src/render/offscreen.rs`: el `Painter` dibuja en una textura propia (no en la cadena de intercambio), se copia a una textura `STAGING` y se lee. `fn snapshot(list, terminal, size, text) -> Result<Vec<u8>, String>` (RGBA). Sin features nuevas de `windows` salvo las que ya usa el renderizador.
3. `apps/imperifex/examples/snapshot.rs`: arma un `Core` con dobles (sin ConPTY: una shell falsa que escribe los bytes de un guion con marcas OSC 133 y 9;9), aplica un escenario y guarda el PNG. Escenarios en `apps/imperifex/examples/scenes/` (texto plano): `main` (la ventana principal de la imagen), `agents_hidden`, `light`, `full_screen`, `no_integration`, y los que añada cada tarea. Argumentos: `--scene`, `--theme`, `--language`, `--scale` (1.0, 1.25, 1.5, 2.0), `--size 1440x810`, `--out`. **Los datos de ejemplo viven solo en `examples/`**, nunca en el producto.
4. Cómo se compara: Sonnet abre su PNG (a escala 2.0, 2880×1620) y la imagen de `design/` con la herramienta de lectura de imágenes y anota en «Estado» lo que difiere. El autor aprueba las capturas 📷.
**Hecho cuando:** pruebas del PNG; `cargo run --example snapshot -- --scene main --out ...` da una imagen con la ventana de hoy.
**Commit:** `feat(tools): window snapshots without a window, for comparing with the design`

#### R0.3 🖥 Medidas de antes
Con permiso del autor. Con el banco (`imperifex-bench`, órdenes `latency` y `output` contra el perfil de Imperifex; si T4.1 aún no tiene el perfil, se crea aquí con lo mínimo) y `footprint`: latencia de una tecla en el editor y en la shell (p50 y p95), frame con la pantalla entera cambiando (`cmd /c dir /s C:\Windows`), CPU en reposo 60 s. Una ejecución cada una, anotadas en «Hechos medidos» de este plan. Sin permiso: se salta, se anota como pendiente y R8.5 lo hará con la versión vieja y la nueva.
**Commit:** `docs(plan): latency and frames before the redesign`

**PAUSA.**

### R1 · Tokens y fuentes

#### R1.1 La paleta Arena ⛔ P5, P7
1. `theme/palette.rs`: los campos de 3.1, con los valores de la guía. Los campos viejos (`raised`, `muted`, `line`, `ok`, `warning`, `waiting`, `suggestion`) **se quedan** con un valor igual al token nuevo que los sustituye (`raised` = `panel`, `muted` = `text_secondary`, `line` = `background`…) para que lo que aún no se ha rediseñado se vea coherente. Se borran en R8.2.
2. `text_selection`: el menta mezclado con `canvas` al menor porcentaje que dé 4,5:1 con `text` en cada tema; el valor y el contraste, en el commit.
3. ANSI según P5. Prueba: 1 a 7 y 9 a 15, 4,5:1 sobre `canvas`, `selected_block` y `panel`; el 8, 4,0:1.
4. Pruebas de contraste: todos los pares de 3.1, con los números medidos arriba como mínimo.
5. La respuesta a OSC 10 y 11 usa `text` y `canvas`.
**Hecho cuando:** pruebas; 📷 `main` en oscuro y claro.
**Commit:** `feat(theme): the Arena palette`

#### R1.2 La escala en rem
`domain/scale.rs` con los tipos de la sección 4 y sus pruebas (a 1,0, 1,25 y 1,5; que cada valor está en la tabla de la guía). `layout.rs` gana `inset` y `row` con `scale::Space`; los de `space::Space` se quedan hasta R8.2. Sin cambios visibles.
**Commit:** `feat(ui): the rem scale of the Arena style`

#### R1.3 El logo
1. `domain/logo.rs`, como `prompt_icon.rs`: la flecha inclinada y el guion bajo como trazos en una caja de 24, y `coverage(side)` con pruebas (simetría, que a 24, 36 y 48 px los trazos no se cortan).
2. `platform/src/text/mod.rs` lo da como glifo, igual que hoy da el del prompt (`drawn_prompt`). `Icon::Logo` en `domain/draw.rs`.
3. Prueba de que se dibuja a 1,0 y 1,5 en la captura de prueba.
**Commit:** `feat(ui): the logo, drawn at every size`

#### R1.4 Las fuentes, dentro del programa ⛔ P1, P2, P4
1. Archivos: Saira Condensed 500, 600, 700 y 800 (Google Fonts, OFL 1.1); Iosevka Charon Mono 400 y 700 (versión fija del repositorio de Iosevka, OFL 1.1); los iconos según P2. **Antes**, comprobar que el paquete «Iosevka Charon Mono» existe con ese nombre en la versión elegida, y anotar versión, tamaño y SHA-256. Si no existe: **parar** y preguntar.
2. `tools/subset_fonts.py` (como el de Spectrifex): Saira a Latin y Latin-1 Supplement, números, `…`, `›`, comillas y flechas; Iosevka a lo que la cuadrícula necesita (Latin extendido, griego, cirílico, cajas, bloques, braille, flechas, símbolos técnicos y Powerline). Los originales en `assets/fonts/full/`, los recortados en `assets/fonts/`. Lo que falte lo da el respaldo del sistema que ya existe (`text/fallback.rs`), CJK y emoji incluidos.
3. `platform/src/text/`: una colección propia desde memoria (`IDWriteFactory5::CreateInMemoryFontFileLoader`, `IDWriteFontSetBuilder1`, `CreateFontCollectionFromFontSet`), registrada solo para el programa. `UiFont` pasa a `Ui(Weight)`, `Mono { bold }` e `Icons`. La familia de la cuadrícula se busca primero en la colección propia y luego en las del sistema. Si la carga falla: Arial Narrow y Consolas, un `log_warn!` y el aviso que ya existe.
4. Números de ancho fijo (Saira no se puede pedir con `tnum` dibujando letra a letra): en un texto con `tabular`, cada cifra avanza lo que la más ancha. Espaciado entre letras: avance extra por carácter. `TextMeasure::width` los tiene en cuenta.
5. `Settings`: la familia por defecto pasa a `Iosevka Charon Mono`; `version` 2, y un ajuste guardado con `Cascadia Mono` (el valor por defecto de antes) se lee como el nuevo, según P4. La lista de fuentes de Ajustes la incluye.
6. `THIRD_PARTY.md`: las dos licencias OFL (y la de los iconos). `tools/package.ps1` no cambia si van dentro del ejecutable.
7. Medir y anotar: tamaño de `imperifex.exe` antes y después, tiempo de arranque hasta la primera imagen, celda a 12 pt a 100, 125 y 150 %.
**Hecho cuando:** pruebas de la colección (carga desde memoria en una prueba de `platform`, como en Spectrifex), de los números de ancho fijo y de la lectura de ajustes v1; 📷 `main`.
**Commit:** `feat(text): Saira Condensed and Iosevka Charon Mono inside the program`

#### R1.5 Los estilos de letra
`domain/type_style.rs` con la tabla 5.2 de la guía; `TextRun` lleva su `TextStyle` en lugar de `font` y `size`. Las piezas viejas usan los estilos más cercanos (`Meta` donde hoy hay 12 px, `Tab` donde hoy hay 13). Las mayúsculas salen de los textos de `strings!`, no de transformar en `ui`.
**Commit:** `feat(ui): text styles from the guide's type table`

#### R1.6 El interlineado de la salida ⛔ P3
Según P3. Si es 1,5: `cell_size` recibe el factor de interlineado; la letra se centra en la celda. **Comprobar** que las líneas de cajas y los bloques (`▀▄█`, `│─┼`) siguen llenando la celda sin huecos (los dibuja la fuente o el código: mirar `instances/grid.rs` y anotarlo); si dejan huecos, dibujarlos con rectángulos. Anotar cuántas filas se pierden a 960×600.
**Commit:** `feat(grid): line height of the output`

#### R1.7 Movimiento reducido y contraste alto ⛔ P6
Puerto `SystemAppearance` gana `reduced_motion()` (`SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION)`) y `high_contrast()` (`SPI_GETHIGHCONTRAST`), avisados con el mismo `watch`. Features de `windows` necesarias, solo esas. El `Model` los lleva. Con contraste alto, lo que diga P6.
**Commit:** `feat(system): reduced motion and high contrast from Windows`

**PAUSA.**

### R2 · Cabecera y pestañas

#### R2.1 Las piezas
`ui/src/parts/` con `piece`, `chip`, `button`, `mark`, `focus_ring`, `block_mark` y sus pruebas (áreas, padding, que lo oculto no responde, estados). Sin cambios visibles.
**Commit:** `feat(ui): the Arena parts`

#### R2.2 La cabecera
`titlebar.rs` según 6.1 de la guía: 3rem sobre `background`; pieza izquierda (padding `0 3rem 0 2rem`, gap 2rem: logo, «IMPERIFEX», pestañas, `+`), pieza derecha (padding izquierdo 3rem: hueco del botón Agentes, que **no se dibuja** hasta R5.1, y los tres botones de 3×3rem con iconos de 16 px). Se arrastra la ventana desde el `fondo` entre las piezas y desde las piezas fuera de sus controles; doble clic maximiza; clic derecho, menú del sistema. Los bordes de redimensionado y S1/T-D32 no cambian. Texto nuevo: `Text::AppName` en mayúsculas.
**Hecho cuando:** las pruebas de `titlebar` pasan con las medidas nuevas; 📷 `main` y `agents_hidden` contra las imágenes (solo la cabecera).
**Commit:** `feat(ui): the Arena header`

#### R2.3 Sin barra de estado ⛔ P8, P9
Lo que hoy dice la barra de estado pasa a avisos breves (R2.4) o a donde digan P8 y P9; después se borra `statusbar.rs` y la salida gana sus 28 px. Las pruebas de la confirmación al cerrar (T3.4) siguen pasando con el sitio nuevo.
**Commit:** `feat(ui): the status bar goes; its warnings become short notices`

#### R2.4 Avisos breves
`domain`: `Toast { text, shown_at }` y la regla `visible(now)` (2,6 s; uno nuevo sustituye al anterior). `Core` pide `WaitUntil` para quitarlo. `ui/src/parts/toast.rs` según 6.5 de la guía; no responde al ratón (el clic pasa a lo de debajo). Textos: «Salida copiada» al copiar un bloque, y los avisos de la barra de estado. Pruebas del tiempo y de que no tapa clics.
**Commit:** `feat(ui): short notices`

#### R2.5 Pestañas ⛔ P10, P11, P12
`titlebar/tabs.rs`: pestañas de 3rem, padding `0 2rem`, rectas, activa en `accent` con `on_accent` 800, inactiva sin fondo en `text_secondary` 600; hueco para la marca (R5.5). Cierre según P11, desborde según P12, perfiles según P10. El campo de renombrar (T8.2) toma el estilo de la pestaña y **no se queda más angosto que 8rem** (arregla la molestia anotada en T8.2). Botón `+` de 3×3rem.
**Hecho cuando:** pruebas de `tabs` (anchos, desborde con 1, 5 y 20 pestañas a 640 y 1440 px, renombrar); 📷.
**Commit:** `feat(ui): Arena tabs`

#### R2.6 Foco con teclado ⛔ P13, P14
`domain::view::Focus` (zonas: terminal, cabecera, panel, paleta…) en `Core`. Según P13: `F6` pasa entre zonas, dentro de una zona `←`/`→` (o `Tab`) entre controles, `Enter`/`Espacio` activan, `Esc` vuelve a la terminal. Lo oculto no recibe foco. Contorno de foco con `focus_ring`. Cada control de solo icono lleva su `Text` de nombre (para la ayuda y, si P14 lo pide, para UI Automation).
**Commit:** `feat(ui): keyboard focus across the header`

**PAUSA.**

### R3 · Bloques

#### R3.0 Cómo se ve la orden sin el prompt (sonda y decisión) ⛔ P15
Hoy las filas de cada bloque son las de la cuadrícula: «`PS C:\…> cargo build`». La imagen muestra solo la orden. Opciones:
- **(a)** Con el editor encendido, la integración (`integration/powershell.ps1`) devuelve como prompt **solo las marcas**: la shell escribe la orden en la columna 0 y no hay nada que ocultar. Con el editor apagado o sin integración, el prompt del usuario se ve como siempre. Lo que el editor no sabe es si cambió en medio: el prompt se decide al dibujarlo, así que `Ctrl`+`Mayús`+`E` vale desde el prompt siguiente (la integración pregunta un archivo o variable que Imperifex fija; se elige en la sonda).
- **(b)** Ocultar al dibujar las celdas de la marca A a la B y correr la fila de la orden a la izquierda. Toca el renderizador, la selección, la búsqueda y los enlaces (todos cuentan columnas), y no sirve si la orden ocupa varias filas.
- **(c)** Ocultar las filas de A a C y dibujar la orden como texto de la interfaz, leída de la cuadrícula entre B y C. La orden deja de poder seleccionarse con el ratón como el resto.
Recomendación: **(a)**. Sonda desechable (sin ventana, `run --headless`): Windows PowerShell 5.1 con PSReadLine y un prompt vacío salvo marcas, y comprobar que el eco de la orden queda en la columna 0, que las órdenes de varias líneas y `Ctrl`+`C` siguen bien y que PSReadLine no redibuja mal. Anotar en «Hechos medidos» y **parar** para que el autor elija.
**Commit:** `docs(plan): how the command shows without the prompt`

#### R3.1 Datos de cada bloque ⛔ P16
1. `Blocks` guarda por bloque: la carpeta (la última OSC 9;9 u OSC 7 antes de su marca A), la hora de inicio (al recibir C) y el instante monotónico de C para la duración en vivo.
2. Puerto `LocalTime` (`now() -> (hour, minute)` local), con su adaptador (`GetLocalTime`) y un doble. Duración con `decimal` («41,3 s»); más de 60 s, «2 min 5 s» (texto nuevo con plural). Hora en 24 h.
3. Puerto `Repository` (`head(folder) -> Option<String>`): sube de carpeta hasta encontrar `.git` (carpeta o archivo de *worktree*), lee `HEAD` y da la rama o los 7 primeros caracteres del commit. **No lanza procesos.** Se cachea por carpeta y se vuelve a leer al terminar cada orden. Rutas de red (`\\…`): no se leen (como T8.4).
4. Formato de la ruta según P16.
**Hecho cuando:** pruebas de cada regla con dobles; `HEAD` normal, desacoplado, *worktree* y sin repositorio.
**Commit:** `feat(blocks): folder, branch, start time and live duration of each block`

#### R3.2 La anatomía del bloque
1. `RowGaps` pasa de un hueco igual a uno **por fila**: sobre la fila de la orden de cada bloque, `0,5rem` (entre bloques) + `1rem` (abajo del anterior) + `0,5rem` (arriba) + `3rem` (metadatos). Los cálculos de filas que caben, `row_at` y la selección se prueban con huecos distintos.
2. El margen lateral de la cuadrícula pasa a 2rem; arriba y abajo de la lista, 1rem. En pantalla completa, 0 (T-D5).
3. Sin integración (sin marcas): ni huecos ni metadatos; la salida seguida, como hoy.
4. Se mide cuántas filas y columnas quedan a 960×600 y a 1440×810 antes y después, y se anota.
**Commit:** `feat(blocks): room for each block's metadata row`

#### R3.3 Metadatos, estados y acciones ⛔ P17
`ui/src/blocks.rs` según 6.2 de la guía: fila de metadatos (ruta en `accent_text`, rama, duración, hora, chip «Falló, código N»), marca de estado (`block_mark`: `fail_mark` si falló, `accent` si está elegido o en curso), fondo `selected_block` de lado a lado en el elegido, y sus acciones como botones de texto: «Copiar salida» (existe), «Repetir» (según P17) y «Filtrar» (oculto hasta R7.1). El ✓ y los rótulos sobre el texto (T-D27) desaparecen: ya no tapan nada.
**Hecho cuando:** pruebas de `blocks` (cada estado, acciones solo en el elegido, chip solo en el fallido); 📷 `main` contra la imagen.
**Commit:** `feat(ui): Arena blocks`

#### R3.4 El bloque en curso
Marca menta y duración en vivo (propuesta de la sección 6). `Core` pide un `WaitUntil` al siguiente segundo solo si un bloque en curso se ve; si no, ningún dibujo (T-D6). Prueba: con la ventana quieta y nada en curso, no se piden dibujos.
**Hecho cuando:** 📷 `running`.
**Commit:** `feat(ui): the running block`

#### R3.5 Teclado y varios bloques ⛔ P19
Según P19: con el editor activo, `Ctrl`+`↑`/`↓` eligen el bloque anterior o siguiente y mueven la vista para verlo; `Esc` lo suelta; `Mayús`+clic elige un rango y `Ctrl`+clic añade o quita uno. «Copiar salida» con varios copia las salidas en orden, separadas por una línea en blanco. Desplazarse mientras un bloque escribe: la vista se queda donde el usuario la dejó y vuelve abajo al escribir en el editor (como hoy; se prueba).
**Commit:** `feat(blocks): keyboard and several blocks at once`

#### R3.6 Cambios de git ⛔ P18
Solo si P18 dice que sí: en segundo plano, tras cada orden y al cambiar de carpeta, `git status --porcelain=v1 -uno` con límite de 500 ms (si tarda más, no se muestra y no se vuelve a pedir en esa carpeta hasta la siguiente orden); nunca al escribir. Se apaga en Ajustes. Medir con este repositorio y uno grande, y anotar.
**Commit:** `feat(editor): how many changes the repository has`

**PAUSA.**

### R4 · Editor

#### R4.1 La caja nueva ⛔ P21, P22
`ui/src/editor.rs` según 6.3 de la guía: margen `0 2rem 2rem`, padding `1rem 2rem 1rem 3rem`, fondo `panel`, rectangular. Fila de contexto (ruta, rama, cambios si R3.6; a la derecha «Ctrl+P paleta de comandos», que **no se dibuja** hasta R6.2). Línea de entrada: `›` en `accent_text` 700, texto en Iosevka 700, cursor `accent`, sugerencia en línea en `text_secondary`; a la derecha, «Tab completa: …» según P21 (lo que `Tab` escribiría, con `domain::completion`). La línea de atajos sale (P22). El prompt de la shell no se dibuja en la caja (R3.0).
**Hecho cuando:** pruebas de `editor`; 📷 `main`.
**Commit:** `feat(ui): the Arena command editor`

#### R4.2 Varias líneas y resaltado ⛔ P23, P24
Crece una fila por línea hasta P24, después se desplaza dentro. Resaltado según P23, como regla pura en `domain/editor/highlight.rs` (tokens → estilo), sin mirar el disco ni el `PATH`.
**Commit:** `feat(editor): several lines and highlighting`

#### R4.3 Menú de autocompletado 📷
Con `Tab` y más de una coincidencia: menú pegado encima del editor (debajo si no cabe), filas de 3rem, activa en `selected_block`, lo escrito en 700. `↑`/`↓` eligen, `Tab`/`Enter` aceptan, `Esc` cierra. Como mucho 8 filas visibles. Captura aprobada antes de cablear el teclado.
**Commit:** `feat(editor): the completion menu`

**PAUSA.**

### R5 · Panel de agentes

#### R5.1 El panel, mostrar y ocultar ⛔ P25, P26
1. `ui/src/agents.rs` y `parts/side_panel.rs` según 7.1 de la guía: 24rem, `panel`, padding `1rem 0 2rem`, gap 2rem, encabezado «AGENTES» y botón de flechas, pie. Botón «Agentes» en la cabecera (icono con flecha según el estado, nombre accesible con el estado). `Ctrl`+`Mayús`+`A`.
2. **Animación sin reajustes intermedios:** al abrir, la cuadrícula conserva sus columnas y el panel entra deslizándose por encima, recortado a su ancho del momento (el contenido mide siempre 24rem: el texto no se reordena). Al terminar los 220 ms, se fija el área nueva de la salida y se redimensiona la consola **una vez** con la espera que ya existe (`resize_wait`). Al cerrar, al revés: el panel sale, queda `canvas` a la derecha y al final se redimensiona. Con movimiento reducido, todo inmediato. Curva `cubic-bezier(.2,.9,.2,1)` como función pura con pruebas. Durante la animación se dibuja a la frecuencia de la pantalla y después nada.
3. Ventanas estrechas y recordar el estado según P25 y P26. Oculto: sin foco ni clics; «N te espera» sigue en la cabecera.
**Hecho cuando:** pruebas de la curva, de que la consola recibe un solo tamaño por animación y de que oculto no responde; 🖥 a mano con el autor que el texto no salta.
**Commit:** `feat(ui): the agents panel opens and closes without reflowing the text twice`

#### R5.2 Agentes instalados ⛔ P27, P28
`domain/agents.rs`: lista conocida como dato (nombre, programas a buscar —`claude`, `codex`, `gemini`, `opencode`… con `.exe` y `.cmd` de npm—, orden para abrirlo). Detección con el puerto `Programs` que ya existe, al abrir y al abrir el panel. Filas de 4rem, «+ Abrir» con su nombre accesible. «Abrir» según P27. Un agente que desaparece del `PATH` sale de la lista; sus sesiones abiertas siguen hasta que terminan. Sin agentes: el estado vacío de R7.3.
**Commit:** `feat(agents): installed agents and opening one`

#### R5.3 🖥 A0 · Sondas de agentes
La tarea A0 de `docs/TERMINAL_PLAN.md`, tal cual, con permiso del autor: qué eventos dan los ganchos de Claude Code y la notificación de Codex, cómo se ven en el árbol de procesos, y qué secuencias de notificación (OSC 9, OSC 777, campana) emiten. **Si no se puede saber cuándo un agente espera: parar** y replantear «En curso» con el autor.
**Commit:** `docs(plan): what agents tell a terminal`

#### R5.4 Estados de una sesión
T6.1 a T6.3 de `docs/TERMINAL_PLAN.md` con lo que diga A0 (estado, detección, tubería y `imperifex agent-event`), con sus reglas de seguridad. Estados: «Te espera», «Trabajando», y los de P30.
**Commit:** (los de T6.1 a T6.3)

#### R5.5 «En curso», la cabecera y las pestañas ⛔ P30
Tarjetas según 7.1 y 7.2 de la guía, ordenadas por prioridad; «Pestaña X, hace N min»; último mensaje en Iosevka; «Responder» (principal) y «Ver» (neutro) llevan a la pestaña (y al panel, cuando exista T8.7) y le dan el foco. Chip «N te espera» en la cabecera, también con el panel oculto. Marca cuadrada en la pestaña (`dim` trabajando, `accent_text` esperando, `on_accent` en la activa).
**Hecho cuando:** pruebas del orden y de los textos (plural «1 te espera», «2 te esperan»); 📷 `main` contra la imagen, ahora entera.
**Commit:** `feat(agents): sessions in the panel, the header and the tabs`

**PAUSA.**

### R6 · Paleta e historial

#### R6.1 El registro de órdenes
`domain/commands.rs`: cada acción del programa con su `Text`, su atajo (de la tabla 2.3) y cuándo está disponible. Coincidencia aproximada pura (por iniciales y subcadena, sin distinguir mayúsculas ni acentos) con pruebas. `translate.rs` y la paleta leen el mismo registro: un atajo se escribe una vez.
**Commit:** `feat(commands): one list of what the program can do`

#### R6.2 La paleta ⛔ P31 📷
Guía, sección 8: panel `panel` de 40rem a 6rem del borde superior, campo de 4rem en Saira 1,5rem, filas de 3rem, la elegida en menta, el atajo a la derecha en `text_secondary`. Entradas: órdenes, pestañas abiertas, perfiles (abre una pestaña) y Ajustes. Teclas según P31. Captura aprobada antes de cablear el teclado. Al terminar, aparece «Ctrl+P paleta de comandos» en el editor.
**Commit:** `feat(ui): the command palette`

#### R6.3 Historial (`Ctrl`+`R`, T8.3) ⛔ P32 📷
T8.3 con el patrón de la paleta: órdenes en Iosevka, carpeta y hora en `text_secondary` si P32 dice que se guardan (cambia el formato del archivo de historial: versión nueva y lectura del antiguo sin perder nada, con pruebas). Medir 10 000 órdenes filtradas por tecla: menos de un cuadro.
**Commit:** `feat(history): Ctrl+R over past commands`

**PAUSA.**

### R7 · El resto de pantallas
Cada una: captura aprobada 📷 antes de programar su interacción.

| # | Tarea | Bloqueada por | Hecho cuando |
|---|---|---|---|
| R7.1 | Buscar y filtrar: la búsqueda de T3.6 como barra de 3rem sobre el lienzo; coincidencias con un subrayado o un fondo que no tapa la letra; «Filtrar» del bloque según P35 | P35 | Pruebas de T3.6 sin cambios de comportamiento; 📷 |
| R7.2 | Ajustes: grupos Apariencia (tema, idioma, letra, tamaño, interlineado), Terminal (shell, integración, editor, contraste mínimo, cambios de git), Teclado (tabla de atajos, solo lectura), Agentes (lista, y la integración de T6.5 cuando exista) y Acerca de (versión, licencias). Botones contiguos de 3rem | Diseño del autor | Las pruebas de T3.5; 📷 |
| R7.3 | Estados vacíos y errores: sin shell («No se encontró ninguna shell. Instala PowerShell 7 o elige otra en Ajustes»), sesión cerrada («La shell terminó. Enter abre otra»), sin agentes («No hay agentes en el PATH. Instala uno y vuelve a abrir el panel»), y lo que diga P36. Sustituyen a `notice.rs` | P36 | Textos en los dos idiomas sin cortarse a 640 px; 📷 |
| R7.4 | Primera ejecución | P34 | — |
| R7.5 | Paneles divididos: separador y marca de foco, como parte de T8.7 | T8.7 | 📷 |
| R7.6 | Temas y flujos guardados | P33 | — |

**PAUSA.**

### R8 · Tema claro y pulido

| # | Tarea | Hecho cuando |
|---|---|---|
| R8.1 | Tema claro: 📷 de todas las escenas en claro contra `Tema claro.png`; el menta nunca como texto; la pestaña activa sobre `fondo` (3.1) | Capturas aprobadas |
| R8.2 | Limpieza: se borran `space.rs`, `metrics::px`, `Rounded`, los tokens viejos (`raised`, `muted`, `line`, `ok`, `warning`, `waiting`, `suggestion`) y las constantes que queden; guardas nuevas de la sección 4 (sin flotantes sueltos en `ui`, escala, solo rectángulos, menta), cada una probada rompiéndola una vez | Guardas en verde; ninguna referencia vieja |
| R8.3 | Inglés: todas las escenas en inglés a 640, 960 y 1440 px | Nada se corta |
| R8.4 | 🖥 Con el autor: 100, 125 y 150 %; recorrido solo con teclado; contraste alto; movimiento reducido; dos monitores con distinta escala | Lista anotada en «Estado» |
| R8.5 | 🖥 Medidas de después, iguales a R0.3 | Iguales o mejores, o el autor acepta la diferencia con su número |
| R8.6 | Documentación: `ARCHITECTURE.md` (piezas y `scale`), `README.md` (capturas nuevas), `TERMINAL_PLAN.md` («Diseño: …» remite aquí) | — |

**PAUSA final.** Criterios de la sección 14 de la guía; el de los cortes pasa a «no hay cortes ni esquinas redondeadas, salvo el logo» (D1).

## 8. Comprobación

| Fase | Cómo |
|---|---|
| Todas | `tools/check.ps1` (formato, clippy, pruebas, guardas) y la CI. Ninguna prueba existente se borra sin decirlo en el commit |
| Aspecto | Capturas de R0.2 a escala 2.0 (1440×810 lógicos) junto a las imágenes, en oscuro y claro, español e inglés; el autor aprueba (📷) |
| Medidas | Pruebas de `ui` que comprueban las áreas en px a 1,0 y 1,5 contra la tabla de la guía (cabecera 48/72, pestaña 48/72, panel 384/576, editor…) |
| Rendimiento | R0.3 y R8.5 con el banco; además, en cada tarea que dibuja más (R1.3, R3.2, R5.1), que una ventana quieta no pide dibujos (el contador de T2.9) |
| Teclado y escala | R2.6, R8.4: sin ratón se llega a todo; a 150 % nada se corta |
| Funciones | La tabla 2.2 al final de R8: ninguna «Existe» pasó a «Falta» |

## 9. Riesgos

| Riesgo | Mitigación |
|---|---|
| El panel y su animación reajustan la consola varias veces y el texto salta (con ConPTY, además, un reajuste con un programa en pantalla completa repinta mal: S2) | Un solo reajuste al final de la animación (R5.1), con prueba; la animación solo recorta |
| Ocultar el prompt rompe la selección, la búsqueda o PSReadLine | Sonda R3.0 antes de elegir; la opción (a) no toca la cuadrícula |
| Fuentes incluidas: el ejecutable crece y el arranque se alarga | Recorte con fontTools; medir en R1.4; P1 |
| Iosevka Charon Mono no existe con ese nombre o cambia de métricas | Comprobación en R1.4 y parada |
| Interlineado 1,5 quita filas y abre huecos en las cajas | P3; comprobación en R1.6 |
| `Ctrl`+`P` y `Ctrl`+`R` quitan teclas a bash, vim o PSReadLine | Solo con el editor activo (P31) |
| Los ANSI de siempre se leen mal sobre el lienzo nuevo | Prueba de contraste sobre los tres fondos (R1.1) |
| Lanzar `git` frena la escritura | Solo tras cada orden, con límite, apagable (R3.6), o no hacerlo (P18) |
| El panel depende de A0 y T6, que pueden decir que «te espera» no se sabe | R5.1 y R5.2 sirven solos; R5.3 para antes de seguir |
| Regresiones en pestañas, renombrar, confirmación al cerrar, búsqueda, enlaces | Sus pruebas actuales siguen; se cambia el dibujo, no el `Core` |
| La guía y el plan viejo se contradicen (T-D8, T-D16, T-D20, T-D22, T-D27, T-D30, T-D34) | R0.1 registra qué decisión gana; mientras no esté, manda la guía en lo visual y el plan viejo en lo funcional |

## 10. Decisiones (antes preguntas)

Tomadas por Claude el 2026-12-03 por delegación del autor: en cada una vale lo que dice **Decidido**. Agrupadas por la fase a la que afectan. P15 depende además de la sonda R3.0: si la opción (a) falla, se para y se pregunta.

- **P26, concretado:** la ventana abre a 1280×800 lógicos (no recuerda su tamaño todavía), y el panel se superpone a la terminal por debajo de 70rem de ancho.

**General**
- **P1.** ¿Cuándo va el rediseño: antes de publicar `v0.1.0`, después, o después del hito de un día de uso? **Decidido:** publicar `v0.1.0` como está, usarla el día del hito y empezar R0 y R1 en paralelo (no cambian el comportamiento).

**R1 · Tokens y fuentes**
- **P2.** Iconos: ¿Lucide recortado dentro del programa (trazo de 2 px, igual que Spectrifex) o Segoe Fluent Icons de Windows (hoy)? **Decidido:** Lucide, por la familia y el trazo que pide la guía.
- **P3.** Interlineado de 1,5 en la salida: a 16 px son celdas de 24 px en lugar de ~20, unas 4 filas menos a 600 px de alto. ¿1,5 como la guía, y un ajuste «Interlineado» en Ajustes? **Decidido:** sí, 1,5 por defecto y ajustable de 1,0 a 2,0.
- **P4.** Fuentes dentro del ejecutable (recortadas, ~1 a 3 MB más) o en una carpeta `fonts\` junto a él. Y tu `settings.json` guarda `Cascadia Mono` porque era el valor por defecto: ¿lo pasamos a Iosevka? **Decidido:** dentro del ejecutable; y sí, cambiar solo si el valor guardado es el antiguo por defecto.
- **P5.** ANSI: ¿el rojo (1) pasa a ser `error-texto` (`#FF8A80` / `#B3261E`) y el resto se ajusta lo mínimo para dar 4,5:1 sobre los fondos nuevos? **Decidido:** sí.
- **P6.** Con el contraste alto de Windows activo: ¿el marco usa los colores del sistema? **Decidido:** sí para el marco; la cuadrícula conserva sus ANSI con el contraste mínimo siempre encendido.
- **P7.** Cerrar se pone rojo al pasar el ratón (como Windows) y la guía dice que el rojo es solo para fallos. **Decidido:** conservar el rojo de Windows en cerrar.

**R2 · Cabecera y pestañas**
- **P8.** La barra de estado sale. ¿Dónde se ve el perfil de la pestaña (PowerShell, WSL…)? **Decidido:** en la ayuda al dejar el ratón sobre la pestaña y en la paleta; no en la cabecera.
- **P9.** La confirmación al cerrar con procesos vivos hoy se lee en la barra de estado. **Decidido:** aviso breve «Se terminará cargo. Vuelve a cerrar para confirmar»; la confirmación vale mientras se ve el aviso.
- **P10.** El diseño no tiene `⌄` (menú de perfiles) ni la entrada «Ajustes». **Decidido:** clic derecho en `+` abre el menú de perfiles; perfiles y Ajustes también en la paleta; `Ctrl`+`,` sigue.
- **P11.** Cerrar una pestaña: ¿una equis que aparece al pasar el ratón donde va la marca, además del botón central y `Ctrl`+`Mayús`+`W`? **Decidido:** sí.
- **P12.** Muchas pestañas: **Decidido:** se estrechan hasta 8rem con `…`; las que no caben van a un botón «N más» al final, con una lista.
- **P13.** Foco con teclado en la interfaz: **Decidido:** `F6` pasa entre cabecera, terminal y panel (convención de Windows); `Esc` vuelve a la terminal.
- **P14.** Los «nombres accesibles» de la guía solo sirven a un lector de pantalla si Imperifex habla UI Automation, que hoy no hace (dependencia nueva, p. ej. `accesskit`). **Decidido:** dejarlo para después del rediseño; los nombres ya quedan escritos en `Text`.

**R3 · Bloques**
- **P15.** Cómo se ve la orden sin el prompt (opciones de R3.0). Con (a), **tu prompt de PowerShell no se ve mientras el editor está encendido** (la ruta y la rama las pone Imperifex). **Decidido:** (a), tras la sonda.
- **P16.** La ruta: `~\code\imperifex` (barras de Windows y `~` por tu carpeta de usuario) o `~/code/imperifex` como la imagen. **Decidido:** `~\code\imperifex`.
- **P17.** «Repetir»: ¿ejecuta otra vez la orden, o la pone en el editor para que pulses `Enter`? **Decidido:** la pone en el editor y la ejecuta solo si el editor está activo (shell esperando); si no, aviso breve «No se puede repetir mientras corre otra orden».
- **P18.** «2 cambios» necesita lanzar `git status`. **Decidido:** sí, solo al terminar cada orden, con límite de 500 ms y apagable; si no quieres procesos de fondo, no se muestra.
- **P19.** Teclas de bloques: **Decidido:** `Ctrl`+`↑`/`↓` con el editor activo; `Mayús`+clic y `Ctrl`+clic para varios.
- **P20.** Bloques muy largos (plegar y límite de altura): **Decidido:** fuera de este rediseño; se diseña aparte en el lienzo.

**R4 · Editor**
- **P21.** La guía: «`Tab` completa: …» a la derecha y «`Tab` acepta la sugerencia». Hoy `→` acepta la sugerencia del historial y `Tab` completa rutas (T-D29). **Decidido:** sin cambios de teclas; el texto de la derecha dice qué escribiría `Tab` (la ruta), y la sugerencia del historial sigue en gris dentro de la línea con `→`.
- **P22.** La línea de atajos bajo el editor desaparece. **Decidido:** sí; los atajos se ven en la paleta y en Ajustes → Teclado.
- **P23.** Resaltado de sintaxis: **Decidido:** mínimo y sin mirar el disco: la orden en `text` 700, cadenas en `accent_text`, parámetros (`-x`, `--x`) en `text_secondary`.
- **P24.** Altura máxima del editor: **Decidido:** 10 líneas; más, con desplazamiento dentro.

**R5 · Panel de agentes**
- **P25.** ¿Recordar si el panel estaba abierto? **Decidido:** sí, en `settings.json`.
- **P26.** Ventanas de menos de 70rem (1120 px): el panel se superpone. La ventana abre hoy a 960×600, así que **siempre** se superpondría. **Decidido:** superponer por debajo de 70rem y abrir la ventana a 1280×800 (o recordar su tamaño).
- **P27.** «+ Abrir» un agente: no hay paneles divididos hasta T8.7. **Decidido:** pestaña nueva en la carpeta de la pestaña actual; con T8.7, panel nuevo.
- **P28.** Qué agentes se buscan: **Decidido:** lista fija (Claude Code, Codex, Gemini CLI, OpenCode, Aider, Copilot CLI) y, más adelante, añadir otros en Ajustes → Agentes.
- **P29.** ¿Se puede correr ya A0 (sonda de solo lectura, con un proyecto de prueba, sin tocar tu configuración)? **Decidido:** sí, en cuanto apruebes el plan; decide si el panel puede tener «En curso».
- **P30.** Estados «Terminado» y «Falló» (por diseñar). **Decidido:** Terminado: chip neutro «Terminó», botón «Ver resultado», sale al verlo o a los 10 min. Falló: chip rojo «Falló», botón «Ver», prioridad alta (después de «Te espera»).

**R6 · Paleta e historial**
- **P31.** `Ctrl`+`P` y `Ctrl`+`R` chocan con bash, vim y PSReadLine. **Decidido:** `Ctrl`+`P` y `Ctrl`+`R` solo con el editor activo; con un programa corriendo van al programa. `Ctrl`+`Mayús`+`P` abre la paleta siempre.
- **P32.** ¿El historial guarda también carpeta y hora de cada orden (lo muestra el diseño; cambia el archivo)? **Decidido:** sí, con lectura del formato viejo.

**R7 · Resto**
- **P33.** La guía pide Temas y Flujos guardados; T-D34 los dejó fuera. ¿Siguen fuera? **Decidido:** fuera de este rediseño.
- **P34.** ¿Primera ejecución? **Decidido:** no; los valores por defecto bastan y todo está en Ajustes.
- **P35.** «Filtrar» en un bloque: **Decidido:** la barra de búsqueda limitada a ese bloque, que muestra solo sus líneas que coinciden hasta cerrarla.
- **P36.** «Comando no encontrado» solo se sabría leyendo la salida, y el plan prohíbe adivinar por el texto de la pantalla. **Decidido:** no detectarlo; el bloque fallido ya lo dice con su código.

## Hechos medidos

R0.3, R1.4, R1.6, R3.0, R3.2, R3.6, R5.3, R6.3 y R8.5 anotan aquí, con fecha y condiciones.

### R0.3 · Antes del rediseño (2026-12-03, 23:42 a 23:49; lanzadas por el autor desde su PowerShell)

Release con el código de `2fe80c2` y el perfil `imperifex`; Windows PowerShell (PowerShell 7 no está instalado); Ryzen 5 3600X, GTX 1660 Ti, monitor principal 1920×1080 a 144 Hz; datos de Imperifex en carpetas temporales; las ventanas de tecla y de salida, a 1280×720. **Una ejecución cada una.** Informes en `bench/results/2026-12-03-imperifex-1` a `-4`.

| Medida | Resultado |
|---|---|
| Tecla en el editor (n = 200) | p50 8,4 ms · p95 9,0 · máx 10,4 |
| Tecla en la shell, editor apagado (n = 200) | p50 8,5 ms · p95 9,0 · máx 9,7 |
| Tecla en un programa (n = 200) | p50 8,6 ms · p95 9,0 · máx 10,3 |
| Salida `ascii`, 100 MiB (**n = 1**) | vista 10 064 ms · consumida 10,3 MB/s · CPU 140 % de un núcleo |
| Reposo, 60 muestras de 1 s | CPU p50 y p95 0,0 % (media 0,1; máx 3,1) · GPU 0,0 % · memoria privada 58,8 MB · de trabajo 56,1 MB |

- Ninguna pulsación se quedó sin muestra ni juntó presentaciones. La ventana estuvo lista a los 0,6 s. La ventana del reposo dibujó 3 cuadros en toda su vida.
- En reposo se leyeron 2 procesos; la shell no cuenta, como en el perfil de Warp.
- **Sin medir:** el tiempo por frame con la pantalla entera cambiando (`cmd /c dir /s`): el banco no lo mide (T4.final). La carga `ascii` es lo más cercano.
- **Para T4, no es la línea base:** en la tanda de Warp del 2026-11-26 (6.10, en otras condiciones) `ascii` se consumió a 22,6 MB/s (p50 de 3) y se vio en 4872 ms: el doble de rápido que aquí. La tecla en el prompt fue parecida (p50 8,1 ms).
- Sin comprobar a ojo que el cambio detectado sea la letra, ni que el último sea el final de la salida.

**Sonda R3.0 (2026-12-04, sin ventana, una ejecución con cada ajuste; Windows PowerShell 5.1 sin perfil, PSReadLine 2.0.0, consola de 60×40):** con un `prompt` que devuelve solo las marcas `A` y `B`, la orden se escribe en la columna 0 y las órdenes normales, las partidas en dos líneas, `Ctrl`+`C` y las que no caben en una fila quedan bien. **Pero** con los ajustes de fábrica, al quedar la orden a medias (comilla abierta, paréntesis suelto) PSReadLine repinta su `PromptText` (`> `) **en las dos últimas columnas de la fila anterior** y deja allí las dos primeras letras de la orden. Con `Set-PSReadLineOption -PromptText ''` no pasa: todo limpio. La segunda línea de una orden de varias sigue empezando con `>> ` (el prompt de continuación). Conclusión: la opción (a) de P15 vale **si la integración fija `PromptText` vacío**; falta probarla con el perfil del autor, con PowerShell 7 y con la forma de saber si el editor está encendido.

## Estado

- [ ] Plan escrito (2026-12-03, Opus). Falta: que el autor lo apruebe y responda P1 a P36.
- [x] D1 (2026-12-03): sin cortes diagonales salvo el logo; R1.3 pasa a ser solo el logo.
- [x] P1 a P36 decididas (2026-12-03, Claude por delegación del autor): las recomendaciones de la sección 10. Plan aprobado.
- [x] R0.1 (2026-12-03): decisiones copiadas a `docs/TERMINAL_PLAN.md` como T-D35 y T-D36.
- [ ] Pendiente del autor (👤, no lo hace Sonnet): subir `design/` (la guía y las tres imágenes nuevas; borra las siete viejas) antes de la primera tarea, porque `tools/ship.ps1` hace `git add -A`.
- [x] R0.2 (2026-12-03): `domain::png`, `platform::snapshot` (`render/offscreen.rs`, que usan también las pruebas del renderizador) y `cargo run -p imperifex --example snapshot -- --scene main --scale 2.0 --out …`. Escenarios en `apps/imperifex/examples/scenes/` (`main`, `agents_hidden`, `light`, `full_screen`, `no_integration`); sus órdenes están descritas en `snapshot/scene.rs`. `tools/check.ps1` en verde (814 pruebas) y el `clippy` de Linux de `domain` y `platform`. Sin dependencias nuevas. Los escenarios no mandan `OSC 9;9`: nada lo lee todavía (R3). `agents_hidden` es igual a `main` hasta R5. Sin hora ni rama en los bloques: no existen aún.
  - **`main` a escala 2.0 frente a «Ventana principal, agentes visibles»** (la ventana de hoy): cabecera gris sin logo ni nombre, pestañas redondeadas con icono de shell, sin marcas, con `⌄` y sin «Agentes»; paleta gris en vez de azul noche; letra Cascadia y Segoe; bloques separados por línea, con el prompt delante de la orden y duración y ✓/✗ a la derecha, sin fila de metadatos, sin fondo del fallido ni sus acciones; salida del mismo color que la orden; editor en caja redondeada con borde de acento, prompt y línea de atajos; barra de estado; sin panel de agentes. Las otras imágenes aún no se han comparado.
- [ ] Bloqueo (2026-12-03, 23:38): R0.3, con permiso del autor. Añadido el perfil `imperifex` a `bench/terminals.json` (lo mínimo de T4.1; el ejecutable se dice con `IMPERIFEX_EXE`). La primera medida (`latency imperifex --mode both`, release de `2fe80c2` más el perfil, lanzada por la sesión de Claude Code en segundo plano, datos en carpetas temporales) abortó con «la ventana no llegó al primer plano: no se sigue», antes de escribir nada: **ninguna medida**. Causa probable, sin comprobar: Windows no deja a un proceso en segundo plano traer al frente la ventana de otro, y `focus` es solo `SetForegroundWindow` (1.4). Con Warp la ventana nueva tomaba el primer plano sola. Propuesta: que el autor lance las medidas desde su propia ventana de PowerShell. Aparte, el banco no mide el tiempo por frame (T4.final): `output` solo da lo visto, lo consumido y la CPU.
- [x] R0.3 (2026-12-03): medida, salvo el tiempo por frame (ver «Hechos medidos»). El bloqueo se resolvió lanzando las medidas el autor desde su ventana: desde una sesión en segundo plano la ventana nueva no pasa al primer plano. **R0 completo. PAUSA.**
- [ ] R1.1 hecha, falta aprobar 📷 (2026-12-04): paleta Arena en `theme/palette.rs`; `surface`, `selection` y `error` pasan a `canvas`, `text_selection` y `error_text`. `check.ps1` en verde. Capturas `main` en oscuro y claro, a escala 2.0.
  - `text_selection`: la regla escrita («el menor porcentaje que dé 4,5:1») no acota nada en claro (el menta puro ya la cumple). Se usó el menor que además se ve (1,3): oscuro 20 % (`#083C36`, texto 11,46:1; 1,53 sobre `canvas`, 1,31 sobre `panel`), claro 55 % (`#6DEDCC`, texto 12,3:1; 1,32 sobre `canvas`).
  - ANSI: el 1 es `error_text`; en claro, el 9 pasa a `#C0342A` y el 10 a `#427500`; en oscuro los demás no cambian.
  - El paso 5 (OSC 10 y 11) no aplica: nunca se programó porque ConPTY borra la consulta (`TERMINAL_PLAN.md`, «Hechos medidos»).
  - Lo viejo con menta: prompt, borde del editor y borde de la búsqueda usan `accent_text`; los cursores, `accent` (la letra bajo el cursor de bloque, `on_accent`). Lo que se encendía con `line` en Ajustes y en la equis de pestaña usa `card`, porque en oscuro `line` = `canvas`.
  - Para mirar al aprobar: en oscuro ya no se ven las líneas entre bloques (las quita R3.2); en claro el cursor menta sobre blanco se ve tenue (lo pide la guía; unos 1,6:1).
- [x] R1.2 (2026-12-04): `domain/scale.rs`; `layout::inset` y `row` aceptan las dos escalas con el rasgo `Step`. Sin cambios visibles.
- [x] R1.3 (2026-12-04): `domain/logo.rs` (flecha y guion bajo rellenos en una caja de 24, medidos sobre la imagen principal) e `Icon::Logo`; lo coloca R2.2. La prueba de dibujo a 1,0 y 1,5 es de `platform/src/text` (todavía no sale en ninguna captura).
- [ ] R1.4 hecha, falta aprobar 📷 (2026-12-04): Saira Condensed, Iosevka Charon Mono y Lucide dentro del programa (`platform/src/text/embedded.rs`), de `google/fonts` en `4662aa00` y `lucide-static` 1.85.0. `UiFont` es `Ui(Weight)`, `Mono { bold }`, `Icons`; las cifras de Saira avanzan todas lo que la más ancha; ajustes en versión 2.
  - **Saira va sin recortar:** su licencia reserva el nombre para la fuente sin cambios (las cuatro suman 385 KB). Iosevka se recorta (297 y 296 KB; originales de 1,4 MB en `assets/fonts/full/`).
  - Windows agrupa Saira Condensed en la familia «Saira», como anchura condensada.
  - El espaciado entre letras queda para R1.5, que es quien trae los estilos. Las cifras anchas se aplican a todo texto en Saira y quedan a la izquierda de su hueco: se ve en «0,1 s» (para mirar al aprobar).
  - Los iconos de los botones de ventana y de `+` pasan de 10 y 12 a 16 px (Lucide a 10 px se ve diminuto).
  - Medido: `imperifex.exe` 2 057 728 bytes, de los que unos 980 KB son fuentes. Celda a 12 pt: 8×20 a 100 %, 10×26 a 125 %, 12×31 a 150 % (Cascadia Mono daba 9×19, 12×23 y 14×28). **Sin medir:** el arranque hasta la primera imagen, que abre la ventana (🖥).
- [x] R1.5 (2026-12-04): `domain/type_style.rs` con la tabla 5.2. Las piezas viejas pasan a los tamaños de la guía (13→20, 12→16, título 20→24 px lógicos) y la pestaña vista va en 800.
  - **Distinto de lo escrito:** `TextRun` conserva `font` y `size` en vez de llevar un `TextStyle`: los iconos y el texto a la letra de la cuadrícula no son filas de la tabla. El espaciado entre letras (solo `SectionLabel`) se añade con el panel (R5.1).
- [ ] R1.6 hecha, falta aprobar 📷 (2026-12-04): interlineado 1,5 por defecto, `font.line_height` en los ajustes (1,0 a 2,0) y fila «Interlineado» al final de Ajustes. La celda es `letra × interlineado`, con la letra centrada (`CellSize::natural` y `padding`).
  - Con Iosevka las cajas dejaban huecos entre líneas: las líneas finas y gruesas, las medias, las esquinas redondas, los bloques y los cuadrantes se dibujan por programa al tamaño de la celda (`domain/box_drawing.rs`). Las dobles, discontinuas, diagonales y tramas siguen siendo de la fuente, estiradas al alto de la celda.
  - A 960×600 y 100 %: filas de 24 px en lugar de 20; en los 500 px de salida caben 20 filas en vez de 25.
- [ ] R1.7 hecha (2026-12-04), falta verla con el contraste alto de Windows encendido (👤): `SystemAppearance::reduced_motion` y `high_contrast`; el `Model` lleva `reduced_motion` y `high_contrast`. Con contraste alto, el marco se pinta con los colores del sistema (`theme/high_contrast.rs`) y el contraste mínimo de las celdas queda encendido (P6). Se vigila además la clave `Control Panel` del usuario. En las piezas viejas la pestaña activa no se distingue por el fondo con contraste alto; lo arregla R2.5.
- **PAUSA de R1:** el autor pidió seguir sin pausas (2026-12-04).
- [x] R2.1 (2026-12-04): `ui/src/parts/` con `piece`, `chip`, `button`, `mark`, `focus_ring` y `block_mark`, y `theme::faded` para el 75 % con el ratón encima. Sin cambios visibles.
- [ ] R2.2 hecha (2026-12-04), falta aprobar 📷: cabecera de 48 px con las dos piezas, logo, «IMPERIFEX», pestañas y `+` (`titlebar/brand.rs`). Las pestañas ya toman la forma de la guía (rectas, 32 px a cada lado, activa en menta, la equis en el hueco de la derecha al pasar el ratón); a R2.5 le quedan el mínimo de 8rem, «N más», los perfiles y la ayuda. El `⌄` de perfiles sigue junto al `+` hasta R2.5. El campo de renombrar escribe con los colores de la pestaña.
- [x] R2.4 (2026-12-04), hecha antes que R2.3 porque esta depende de ella: `domain/src/toast.rs` (2,6 s), `parts/toast.rs` y `window/notices.rs`. «Salida copiada» al copiar un bloque; los avisos de la barra de estado pasan a avisos breves, y lo que pedía repetirse (cerrar con procesos, cerrar la ventana, pegar varias líneas) vale solo mientras se ve (P9). El texto de pegar sigue la misma regla.
- [ ] R2.3 hecha (2026-12-04), falta que el autor confirme una decisión: sin barra de estado, la salida llega abajo. En pantalla completa no hay barra inferior de donde tomar el borde, así que **los 8 px de abajo siguen cambiando el tamaño** (borde sur y esquinas), sobre la última fila del programa; los lados junto a la salida siguen siendo del programa (T-D32). El editor queda a 16 px del borde inferior hasta R4. El perfil de la pestaña se ve en su ayuda desde R2.5 (P8).
- [ ] R2.5 hecha (2026-12-04), falta aprobar 📷: las pestañas se estrechan hasta 8rem y las que no caben van a «N más» con su lista, quedando siempre a la vista la activa (`titlebar/tabs/fit.rs`); el `⌄` sale y los perfiles se abren con clic derecho en `+` (P10); el ratón quieto sobre una pestaña dice su perfil (P8), sobre la equis y el `+` qué hacen; la pestaña que se renombra nunca mide menos de 8rem. **Añadido sin pedirlo la guía:** por debajo de 800 px lógicos de ventana se oculta «IMPERIFEX» (queda el logo), porque a 640 no cabía ni una pestaña. La lista de «N más» no se desplaza: con muchísimas pestañas sale de la ventana (lo cubre la paleta).
- [ ] R2.6 hecha (2026-12-04), falta probarla en la ventana (🖥): `F6` pasa de la terminal a la cabecera y vuelve; `←`/`→` o `Tab`/`Mayús`+`Tab` recorren pestañas, `+` y los tres botones; `Enter`/espacio activan; `Esc` y un clic vuelven a la terminal (`window/focus.rs`, `view::Focus`). Pasar por las pestañas las va mostrando, así la que tiene el foco siempre se ve. **Dos decisiones a confirmar:** con un programa en pantalla completa `F6` es del programa; el menú de perfiles y «N más» no se abren con teclado (los cubrirá la paleta). El panel entra en el ciclo cuando exista (R5).
- **PAUSA de R2:** el autor pidió seguir sin pausas (2026-12-04).
- [x] R3.1 (2026-12-04), hecha antes que la sonda R3.0 porque no depende de ella: cada bloque guarda carpeta (OSC 9;9 y ahora también OSC 7), rama, hora de inicio e instante de arranque; puertos `LocalTime` (`GetLocalTime`) y `Repository` (lee `HEAD` sin lanzar procesos; rutas de red no); carpeta del usuario escrita `~` (P16). La duración sobre 60 s ya salía como «2 min 5 s». **Distinto del plan:** en vez de cachear la rama por carpeta, cada bloque la lee una vez al empezar su orden y se la queda (así cada bloque dice la rama en la que corrió); la rama «de ahora» para el editor se leerá en R4.1. Aún no se dibuja nada de esto (R3.3).
- [x] R3.0 (2026-12-04): sonda hecha, la opción (a) vale con un ajuste (ver «Hechos medidos»). P15 ya decide (a); **no está cableada todavía**: hasta entonces la fila de la orden sigue mostrando el prompt.
- [x] R3.2 (2026-12-04): `RowGaps` lleva un hueco por fila; sobre la primera fila de cada bloque 80 px (16 bajo el anterior, 8 entre bloques, 8 y 48 de la fila de metadatos) y sobre la salida 8 (guía 6.2, no estaba en la lista de la tarea); margen de la cuadrícula 32 a los lados y 16 arriba y abajo. En la captura `main` las órdenes quedan a la misma distancia que en la imagen. **Medido** (calculado con la celda de 8×24 de 12 pt a 100 %): a 960×600, 116×21 antes y 112×21 después; a 1440×810, 176×30 y 172×30; cada bloque a la vista cuesta además 88 px (unas 3,7 filas). **Sin integración o con el editor apagado no hay huecos** (como hoy), así que ahí tampoco habrá metadatos.
- [ ] R3.3 hecha (2026-12-04), falta aprobar 📷: fila de metadatos (carpeta, rama, duración, hora, chip «Falló, código N»), marca de estado, fondo del elegido de lado a lado y acciones «Copiar salida» y «Repetir»; salen el ✓, los rótulos sobre el texto y la línea entre bloques. «Repetir» solo aparece en órdenes enviadas desde el editor; **distinto de P17:** no pisa lo que se esté escribiendo en el editor, la envía aparte. Un bloque cuyo principio quedó fuera de la vista no muestra fila ni acciones (como antes, que hacía falta ver la orden). La escena `main` gana `folder` y `choose`, con hora y rama de mentira. La orden todavía muestra el prompt (R3.0 sin cablear).
- [ ] R3.4 hecha (2026-12-04), falta aprobar 📷 `running`: marca menta y duración en segundos enteros («42,0 s»); `Core` pide despertar al segundo siguiente solo si la fila de una orden en curso está a la vista; con la ventana quieta no se pide nada (probado). Escena `running` con la orden `after SEGUNDOS`. En la captura se ve el cursor de la terminal bajo la salida (es el de la shell). **Arreglo aparte** (`3122586`): la CI de Linux fallaba desde R3.1 porque `local_time.rs` no estaba bajo `cfg(windows)`.
- [x] R3.5 (2026-12-04): con el editor activo, `Ctrl`+`↑`/`↓` eligen el bloque anterior o siguiente y mueven la vista hasta ver su fila; pasar del más nuevo suelta y vuelve abajo; `Esc` suelta (sin borrar lo escrito); `Mayús`+clic toma el rango y `Ctrl`+clic añade o quita (sobre un enlace, `Ctrl`+clic sigue abriéndolo; con texto seleccionado, `Mayús`+clic sigue extendiéndolo). «Copiar salida» de uno elegido copia las de todos los elegidos, separadas por una línea en blanco. Escribir en el editor vuelve la vista abajo (probado). Sin atajo de teclado para copiar los elegidos: P19 no lo pide.
- [x] R3.6 (2026-12-04): puerto `ChangeCounts` con `GitStatus` (un hilo por consulta, límite 500 ms), pedido una vez por prompt nuevo y solo donde hay repositorio; ajuste «Cambios de git» (`git_changes`, activo). El dato llega a `EditorView.changes`; **se dibuja en R4.1**. **Medido:** `git status` en este repositorio (402 archivos) 48-64 ms; en uno sintético de 20 000 archivos 53-67 ms (recién creado, con la caché caliente; un repositorio real grande y frío falta). Se lanza con `--no-optional-locks` (no deja `index.lock` en medio de las órdenes del usuario) y `core.fsmonitor=false`. **Riesgo que queda, para decidir:** un repositorio ajeno con filtros (`filter.*.clean`) en su `.git/config` puede hacer que `git status` ejecute un programa solo con entrar en la carpeta; es lo mismo que hacen los prompts con git y los editores, y se evita apagando el ajuste.
- [ ] R4.1 hecha (2026-12-04), falta aprobar 📷 `main`: panel recto (D1) con 32 de margen y 16/32/16/48 de relleno; fila de contexto (carpeta, rama, «N cambios», y a la derecha por qué no se envió una orden); línea `›` y orden en Iosevka 700; «Tab completa: …» solo si no tapa la orden, con los nombres de la carpeta leídos una vez por prompt y nunca en rutas de red; salen el prompt de la shell (queda solo si la shell no dijo su carpeta), el borde de foco, la línea que separaba y la línea de atajos. En la captura no aparecen cambios porque la escena no tiene contador, ni «Tab completa» porque «historial» no es un archivo.
- [x] R4.2 (2026-12-04): crecer una fila por línea y desplazarse pasadas 10 ya existía (P24, con pruebas en `editor/wrap`); resaltado P23 en `domain/editor/highlight.rs`: cadenas entre comillas (también de varias líneas) en `accent_text`, palabras que empiezan con guion en `text_secondary`, el resto en `text`.
- [x] R6.1 (2026-12-04), **adelantada** porque no depende de R4.3 ni de R5: `domain/commands.rs` con las 14 órdenes que hoy tienen atajo (nombre, teclas, cuándo se puede), `commands/matching.rs` (principio, palabra, iniciales, trozo; sin mayúsculas ni acentos) y `Core::perform`; la ventana lee las teclas de la lista y `zoom_key` sale. Mismas teclas que antes, probadas. Los nombres están en `i18n/command_names.rs` (`strings.rs` no cabía en 400 líneas). Abrir la paleta, el historial y el panel se añadirán cuando existan.
- [ ] R4.3 y R5 en adelante: sin hacer. R4.3 pide captura aprobada antes del teclado; R5.1 tiene una comprobación 🖥; R5.3 es la sonda 🖥 de la que dependen R5.4 y R5.5.
