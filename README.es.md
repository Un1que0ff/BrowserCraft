# BrowserCraft

<a href="https://www.buymeacoffee.com/Un1que0ff"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-violet.png" alt="Buy me a coffee" height="50"></a>

[English](README.md) · [Русский](README.ru.md) · [Deutsch](README.de.md) · **Español** · [中文](README.zh.md)

*Antes se llamaba **Suppa Browser**: pasó a llamarse BrowserCraft en la versión 0.15. Al actualizar se conserva todo: ajustes, pestañas, contraseñas, pestañas guardadas y extensiones se trasladan solos.*

**Un navegador web pequeño, rápido y privado para Windows (y ahora Linux): un único `.exe` de 3 MB con bloqueador de anuncios, extensiones de Chrome, grupos de pestañas y una interfaz totalmente personalizable.**

Escrito en Rust sobre Microsoft **WebView2**, el motor Chromium que ya forma parte de Windows 10/11: las páginas se ven exactamente igual que en Chrome/Edge, mientras BrowserCraft sigue siendo muy pequeño.

![BrowserCraft - tema oscuro](docs/screenshots/main-dark.png)

---

## Lo más destacado

- **Diminuto**: un `BrowserCraft.exe` de unos **3 MB**. Sin DLL ni servicios en segundo plano. Usa el pequeño instalador opcional o simplemente ejecuta el exe.
- **Rápido**: la ventana y la barra están listas en unos **0,2 s**; el bloqueador de anuncios, en **25 ms**.
- **Ligero con la CPU y la RAM**: las pestañas en segundo plano se suspenden y descargan solas; en reposo, cerca del **0,1 % de un núcleo**.
- **Privado**: sin cuenta, sin telemetría, sin analítica. BrowserCraft nunca envía nada sobre ti a ninguna parte (detalles abajo).
- **Bloqueador de anuncios y rastreadores integrado**: el motor de Brave con EasyList, EasyPrivacy, filtros y arreglos rápidos de uBlock, listas para avisos de cookies y tus propias reglas.
- **Sin el muro antibloqueadores de YouTube**: el reproductor pide los vídeos como YouTube los reproduce en la página de un canal, donde no hay anuncios, así que YouTube no envía ninguno y no tiene nada que notar: sin el mensaje «Los bloqueadores de anuncios infringen las Condiciones del Servicio de YouTube», con el bloqueador activo. Si el muro aparece igualmente (puede llegar ya con la página), BrowserCraft vuelve a cargar el vídeo y quita lo que queda del muro.
- **Anuncios de YouTube saltados**: los que se cuelan se silencian, se adelantan hasta el final y se pulsa su botón **Omitir** por ti (con un clic real, que YouTube acepta); los espacios publicitarios del feed y junto a los vídeos se ocultan.
- **Avisos de cookies resueltos**: por defecto **solo las cookies necesarias** («Rechazar todo»), o «Aceptar todo» si lo prefieres (Ajustes → Privacidad; se puede desactivar).
- **Direcciones, tarjetas y PayPal**: guarda varias direcciones, tarjetas de pago y cuentas de PayPal (en Ajustes o desde un formulario que envíes) y rellénalas con un clic; las tarjetas piden antes Windows Hello y los códigos de seguridad nunca se guardan.
- **Contraseñas seguras**: los formularios de registro reciben una contraseña generada como `A%$3G&8^ga12Kq` que BrowserCraft rellena y guarda para ese sitio.
- **Sincronizar y compartir con Dropbox o Google Drive** (opcional): contraseñas, direcciones, tarjetas y pestañas guardadas (marcadores) en un archivo cifrado con tu frase, a través de la app de Dropbox o Google Drive; cada PC, tu teléfono con AndroidCraft y cada persona con el mismo archivo y la misma frase los recibe.
- **Reproductor y volumen por pestaña**: un botón de reproductor junto a las descargas muestra lo que suena (portada del álbum de Spotify / Tidal, una pequeña vista previa del vídeo de YouTube) con reproducir / pausa, siguiente y un control de volumen para cada pestaña, independiente del volumen de Windows. Las pestañas muestran un altavoz: un clic las silencia.
- **Guardar vídeo / MP3**: clic derecho en un vídeo (o en una página de YouTube) para guardarlo, o solo su sonido como MP3.
- **Mantener una pestaña activa**: las pestañas que elijas nunca se suspenden en segundo plano.
- **Extensiones de Chrome**: instálalas desde la Chrome Web Store con **Add to BrowserCraft**, con botones y ventanas emergentes junto a la barra de direcciones.
- **Grupos de pestañas**: arrastra una pestaña sobre otra y mantenla: forman un grupo de color que se puede plegar.
- **Barra de pestañas guardadas** con carpetas y arrastrar y soltar; una ☆ guarda un sitio con un clic.
- **Tu diseño**: pestañas, barra de direcciones y pestañas guardadas donde quieras: arriba, abajo o en una columna a la izquierda/derecha (p. ej. la barra de direcciones arriba y las pestañas y guardadas a la izquierda).
- **Tu idioma**: inglés, ruso, alemán, español o chino (por defecto el idioma de Windows; Ajustes → Apariencia → Idioma).
- **Tu aspecto**: temas OLED (negro puro) / más oscuro / oscuro / claro / más claro, un tinte sobre toda la interfaz, cualquier color de acento (o el de Windows), cualquier color de la interfaz, esquinas redondas o squircle, qué esquinas de las pestañas se redondean, cinco estilos de iconos, escala de la interfaz, pestañas con relleno / contorno / subrayado y su ancho, brillo y sombras, animaciones activadas o no.
- **Pestañas de incógnito**, ordenar pestañas, sacar una pestaña a una ventana nueva, recuperación tras un fallo, copia de seguridad y restauración, importación de marcadores.
- **Gestor de contraseñas**: ver, buscar, copiar y eliminar contraseñas guardadas (antes se pide Windows Hello o tu contraseña de Windows); importarlas desde Firefox, Chrome, Edge o Brave y exportarlas a un archivo `.csv`.
- **Historial, descargas y accesos directos**: una página de historial con búsqueda, un botón de descargas junto a la barra de direcciones que se llena con tu color de acento mientras descarga, y tus sitios más visitados con sus iconos en una página de inicio con tu tema.
- **Iconos de sitios acordes a tu tema**: en pestañas, pestañas guardadas, historial y página de inicio; los iconos blancos se oscurecen en el tema claro y los negros se aclaran en el oscuro.
- **Se actualiza solo**: consulta GitHub una vez al día; instalado con el instalador, se actualiza con un clic y muestra las novedades.
- **Traducir**: clic derecho en un texto seleccionado → *Traducir*, o ≡ → **Traducir página**: las palabras cambian en la propia página, nada se recarga y el sitio conserva su aspecto (también GitHub y YouTube); púlsalo otra vez para ver el original.
- **Más seguro y cómodo**: un aviso antes de sitios sin HTTPS (BrowserCraft prueba primero la dirección segura), notificaciones de sitios web y de descargas terminadas, y la fuente y el tamaño de texto de la interfaz que prefieras.
- **También para Linux**: el mismo navegador sobre GTK + WebKitGTK con historial, descargas, reproductor, guardar vídeo, traducción y actualización automática ([Linux](#linux)).
- **PDF y Flash**: los PDF se abren en la propia pestaña (Windows: el visor del motor; Linux: [PDF.js](https://mozilla.github.io/pdf.js/) by [Mozilla](https://github.com/mozilla/pdf.js) (Apache-2.0)), y los juegos y animaciones Flash antiguos vuelven a funcionar con [Ruffle](https://ruffle.rs/) ([ruffle-rs/ruffle](https://github.com/ruffle-rs/ruffle), MIT / Apache-2.0).
- **Permisos de sitios**: la cámara, el micrófono, la ubicación, las notificaciones y las ventanas emergentes se preguntan por sitio y se recuerdan (Permitir / Bloquear); Ajustes → Privacidad → Permisos de sitios los muestra y los cambia. Las videollamadas (Meet, Discord, Zoom) ahora funcionan también en Linux. Las ventanas emergentes que una página abre por sí sola se bloquean hasta que las permitas para ese sitio.
- **Modo lectura y búsqueda de pestañas**: `F9` convierte un artículo en texto limpio con tu tema y tu fuente (también con Traducir página); `Ctrl+Shift+A` encuentra mientras escribes cualquier pestaña abierta o cerrada hace poco, o una página del historial.
- **Modificable**: toda la interfaz es HTML/CSS/JS sencillo en una carpeta junto al exe; edítala y pulsa **Update**.

---

## Capturas de pantalla

| | |
|---|---|
| ![Tema oscuro](docs/screenshots/main-dark.png) | ![Tema claro](docs/screenshots/main-light.png) |
| **Tema oscuro** (acento azul): grupo de pestañas «Reading», barra de pestañas guardadas, botón de descargas junto a la barra de direcciones | **Tema claro** (acento índigo): los iconos de los sitios se adaptan al tema |
| ![Menú](docs/screenshots/menu.png) | ![Reproductor](docs/screenshots/player.png) |
| **El menú ≡** (acento naranja): un icono en cada opción, Traducir página, Buscar actualizaciones, Ayuda y comentarios | **Reproductor** (acento azul): vista previa del vídeo en directo, barra de avance, Guardar vídeo / MP3 y un volumen solo para esta pestaña |
| ![Descargas](docs/screenshots/downloads.png) | ![Ajustes](docs/screenshots/settings.png) |
| **Descargas** (acento verde): la ventana emergente con un botón para detener una descarga en curso y la página de descargas | **Ajustes** (acento amarillo): iconos en cada página; Aspecto con fuente y tamaño de texto |
| ![Aviso de sitio no seguro](docs/screenshots/https-warning.png) | ![Barra lateral](docs/screenshots/side-tabs.png) |
| **Sitios sin HTTPS** (acento rojo): BrowserCraft prueba primero la dirección segura y pregunta antes de abrir un sitio no seguro | **Barra a la izquierda** (acento lima): pestañas verticales, dirección y pestañas guardadas en una columna |
| ![Carpeta de pestañas guardadas](docs/screenshots/saved-folder.png) | ![Gestor de contraseñas](docs/screenshots/passwords.png) |
| **Pestañas guardadas** (acento rosa): las carpetas se abren como menús; arrastra para ordenar | **Gestor de contraseñas** (acento rojo, entradas de ejemplo): buscar, mostrar, copiar, borrar; importar y exportar `.csv` |
| ![Historial](docs/screenshots/history.png) | ![Página de inicio y descargas](docs/screenshots/downloads-start.png) |
| **Historial** (`Ctrl+H`, acento morado): agrupado por días, con iconos de los sitios y búsqueda | **Página de inicio** (acento verde azulado): tus sitios más visitados con sus iconos y una descarga llenando el botón de descargas |
| ![Pestañas a la izquierda, tinte rojo](docs/screenshots/layout-tint.png) | ![Colores personalizados](docs/screenshots/settings-colors.png) |
| **Tu diseño y tu aspecto** (acento rosado): pestañas a la izquierda, barra de direcciones arriba, tema oscuro con un 20 % de tinte rojo | **Colores personalizados** (acento cian): cambia cada color de la interfaz, por separado para el tema claro y el oscuro |

*Las capturas del menú, el reproductor, las descargas, los ajustes y el aviso HTTPS son de BrowserCraft 0.14 (la versión para Linux muestra la misma interfaz), con páginas de demostración locales.*

---

## Velocidad y memoria

Medido en Windows 10 (WebView2 157), BrowserCraft 0.4, una página abierta, 60 s después del inicio:

| | |
|---|---|
| Tamaño del programa | **3,0 MB** (`BrowserCraft.exe`, todo incluido) |
| Ventana + barra listas | **~0,19 s** tras el inicio |
| Bloqueador de anuncios listo | **25 ms** tras el inicio (motor de filtros en caché, 1-2 ms en el hilo de la interfaz) |
| CPU en reposo | **63 ms de CPU por minuto** para todos los procesos de BrowserCraft juntos (≈ **0,1 %** de un núcleo) |
| Memoria del propio `BrowserCraft.exe` | **13 MB** |
| Navegador completo (todos los procesos del motor, 1 página) | **~270 MB** de memoria privada, 8 procesos |

Por qué se mantiene ligero:

- **Pestañas dormidas**: las pestañas que no has mirado en 5 minutos se congelan (0 % de CPU); a los 30 minutos se descargan y liberan su memoria. Al hacer clic en la pestaña se vuelve a cargar. Las pestañas que reproducen sonido y las que mantienes activas nunca se suspenden. (Los tiempos se cambian en Ajustes.)
- **Restauración diferida**: las pestañas de tu última sesión solo se cargan cuando haces clic en ellas.
- **Inicio rápido**: al arrancar, el hilo de la interfaz solo hace lo que necesita la primera página: las reglas de «Enlaces limpios» y el motor de filtros del bloqueador de anuncios se cargan en hilos en segundo plano, el motor se inicia primero y la ventana del menú se crea después de la primera página. BrowserCraft 0.17.8 arranca alrededor de un 25 % más rápido que 0.17.7 (medido en Linux con el bloqueador activado: barra lista a los 264 ms en lugar de 349 ms, primera página cargada a los 279 ms en lugar de 394 ms).
- **Bloqueador de anuncios rápido**: cada solicitud se comprueba en unos 2,5 µs (el motor adblock-rust de Brave, compilado con optimización completa, ~30 % más rápido que antes de 0.17.8); en Linux, WebKit aplica las reglas de red por sí mismo.
- **Procesos compartidos**: las pestañas del mismo sitio comparten un proceso de renderizado; la barra y los menús comparten otro.
- **Nada en segundo plano**: los cambios de archivos se detectan con notificaciones del sistema (Windows; inotify en Linux) en lugar de sondeos; una ventana minimizada no dibuja nada.
- **Dibujo rápido**: las páginas se dibujan con 4 hilos de rasterizado y en la tarjeta gráfica; las descargas grandes usan varias conexiones.

La mayor parte de la memoria es del propio motor Chromium (renderizado de páginas, proceso de GPU, red). BrowserCraft añade unos 13 MB.

---

## Privacidad

**BrowserCraft no recopila ningún dato.** En el código de BrowserCraft no hay cuenta, telemetría, analítica, informes de fallos ni «llamadas a casa». Todo se queda en tu PC, en `%LOCALAPPDATA%\BrowserCraft`.

Las únicas conexiones que hace BrowserCraft por sí mismo:

| Cuándo | A dónde | Para qué |
|---|---|---|
| Al primer inicio y luego cada 4 días | easylist.to, ublockorigin.github.io, secure.fanboy.co.nz, raw.githubusercontent.com (y las listas que actives: filters.adtidy.org, pgl.yoyo.org, malware-filter.gitlab.io, easylist-downloads.adblockplus.org) | descargar las listas de filtros de anuncios |
| Al primer inicio y luego cada 4 días; los archivos solo cuando uBlock Origin tiene una versión nueva | api.github.com (o data.jsdelivr.com), raw.githubusercontent.com | leer el número de la versión más nueva de uBlock Origin y descargar sus scriptlets y archivos de redirección, que usan las listas de uBlock (por ejemplo contra el muro antibloqueadores de YouTube) |
| Solo cuando pulsas **Add to BrowserCraft** | clients2.google.com | descargar esa extensión de la Chrome Web Store |
| Una vez al día (se desactiva en Ajustes → Actualizaciones y archivos) y cuando pulsas **Buscar actualizaciones** | api.github.com, github.com | leer el número de la versión más reciente y sus notas; descargar la actualización cuando pulsas **Actualizar ahora** |
| Lo que escribes en la barra de direcciones | el buscador que elegiste (Google, DuckDuckGo, Bing, Brave) | tu búsqueda |
| Solo con **Sugerencias de búsqueda al escribir** activadas (Ajustes → Inicio y búsqueda, activadas por defecto), mientras escribes en la barra de direcciones | el servicio de sugerencias de tu buscador (suggestqueries.google.com, duckduckgo.com, api.bing.com, search.brave.com) | lo que llevas escrito, para sugerir búsquedas (las pestañas y el historial se sugieren solo en tu ordenador) |
| Al primer inicio y luego cada 4 días, con **Enlaces limpios** activado | raw.githubusercontent.com | descargar las reglas de ClearURLs (qué partes de una dirección son de rastreo) |
| Solo cuando usas **Traducir** o **Traducir página** | translate.googleapis.com, translate.google.com | el texto seleccionado o el texto de la página se envía a Google Traductor para traducirlo |
| Solo en una página con contenido Flash, con **Reproducir contenido Flash** activado | cdn.jsdelivr.net | cargar Ruffle (el emulador de Flash, una versión fija comprobada con su hash) |
| Solo la primera vez que usas **Guardar vídeo / MP3** (se te pregunta antes) y luego, como mucho una vez por semana al guardar algo, una comprobación de actualizaciones de yt-dlp | github.com | descargar yt-dlp y FFmpeg en la carpeta de datos de BrowserCraft (`tools\`) |

**La sincronización con Dropbox / Google Drive** (desactivada hasta que la actives) no hace ninguna conexión por sí misma: BrowserCraft escribe un archivo en tu carpeta de Dropbox o Google Drive y la app de Dropbox o Google Drive lo sincroniza. El archivo está cifrado con tu frase (PBKDF2-SHA256 + AES-256-GCM), así que Dropbox y Google no pueden leerlo.

Privacidad extra integrada: se bloquean anuncios y rastreadores, las peticiones de seguimiento `<a ping>` están desactivadas, los extras de Edge (compras, traductor, SmartScreen) están desactivados y las pestañas de incógnito no guardan nada al cerrarse.

*Las páginas web las muestra el runtime WebView2 de Microsoft (parte de Windows). Como cualquier componente de Windows, sigue la configuración de datos de diagnóstico de Windows (Configuración → Privacidad → Diagnóstico y comentarios): eso es entre Windows y Microsoft, no BrowserCraft.*

---

## Funciones

### Pestañas
- **Nueva / cerrar / reabrir**: `Ctrl+T` (o `Ctrl+N`), `Ctrl+W` o clic central; `Ctrl+Shift+T` reabre la última pestaña cerrada en su sitio.
- **Ordenar**: arrastra una pestaña a izquierda/derecha y las demás se apartan. Animaciones suaves; las pestañas solo se estrechan cuando la fila está llena.
- **Grupos de pestañas**: arrastra una pestaña y **mantenla sobre el centro de otra** → forman un grupo (o la pestaña se une al grupo de la otra). Cada grupo tiene una etiqueta de color: clic para plegar/desplegar, clic derecho para renombrar, cambiar el color, desagrupar o cerrar el grupo. Las pestañas agrupadas se tiñen con el color del grupo. Clic derecho en una pestaña → *Añadir a un grupo nuevo / Quitar del grupo / Desagrupar*. Los grupos se guardan con la sesión.
- **Ventana nueva**: arrastra una pestaña fuera de la ventana y suéltala: se abre en una ventana nueva (con las mismas sesiones y extensiones).
- **Vuelven todas las ventanas**: cada ventana (pestañas sacadas a su propia ventana, también en otros monitores) recuerda sus pestañas, su lugar y su tamaño. Cerrar la ventana principal cierra BrowserCraft con todas sus ventanas, y la próxima vez (o tras una actualización) cada una se vuelve a abrir donde estaba. Una ventana extra cerrada por separado se olvida.
- **Incógnito**: `Ctrl+Shift+N`, un perfil privado aparte; no se guarda nada.
- **Búsqueda de pestañas**: `Ctrl+Shift+A` (≡ → Buscar en pestañas e historial): escribe unas letras para encontrar pestañas abiertas, pestañas cerradas hace poco y páginas del historial; las flechas y Enter (o un clic) cambian a la pestaña o abren la página. Sin escribir, está elegida la pestaña anterior, así que `Ctrl+Shift+A`, `Enter` alterna entre las dos.
- **Sugerencias en la barra de direcciones**: al escribir, `git` se completa a `github.com` (con los sitios que más visitas; sigue escribiendo para reemplazarlo), y una lista bajo la barra de direcciones con el tema de BrowserCraft muestra pestañas abiertas (*Cambiar a la pestaña*), páginas del historial y búsquedas de tu buscador. ↑/↓ eligen, Enter abre, Esc cierra. El cuadro de búsqueda de la página de inicio sugiere igual (y una dirección escrita allí abre el sitio). Las sugerencias de búsqueda se pueden desactivar: Ajustes → Inicio y búsqueda.
- **Recuperación tras un fallo**: las pestañas abiertas y los grupos se guardan 2 segundos después de cada cambio y siempre vuelven tras un fallo. Si se detiene el propio motor WebView2 (visto tras horas con el PC sin usar: toda la ventana se quedaba negra), BrowserCraft se reinicia solo con las mismas pestañas.
- **Las páginas colgadas se recuperan solas**: si el proceso de una página deja de responder (carga sin fin y Recargar no ayuda), recibe uno nuevo automáticamente; Recargar, Atrás y Adelante hacen lo mismo si la página no responde en 3 segundos, sin cerrar y volver a abrir la pestaña. Una pestaña dormida en segundo plano siempre despierta al cambiar a ella.
- **Desplazamiento de píxeles contra el quemado OLED** (Ajustes → Apariencia → Cuidado de la pantalla, funciona con cualquier tema): el texto y los iconos que nunca se mueven desgastan poco a poco los píxeles de debajo en una pantalla OLED. Con el desplazamiento activado, se mueven de píxel en píxel dentro de un pequeño cuadrado (cada 30 segundos a 1 hora, por defecto 1 minuto; 1–4 px, por defecto 2), demasiado poco para notarlo, como en monitores y televisores OLED. Las páginas web pueden moverse con ellos.

### Pestañas guardadas (marcadores)
- La ☆ al final de la barra de direcciones guarda el sitio actual (★ = guardado, otro clic lo quita), o clic derecho en una pestaña → *Guardar*.
- Arrastra para ordenar. Suelta un elemento sobre el centro de otro → una carpeta con ambos. Suelta sobre una carpeta → entra en ella. Arrastra un enlace de una carpeta abierta a la barra para sacarlo.
- Clic derecho para *Abrir en pestaña nueva / de incógnito, Renombrar, Eliminar, Carpeta nueva*.
- Con la **sincronización con Dropbox / Google Drive** activada (Ajustes → Contraseñas) son las mismas en cada PC, en el mismo archivo cifrado que las contraseñas.

### Bloqueador de anuncios y avisos de cookies
- Bloqueo de red, ocultación cosmética y scriptlets antianuncios (motor `adblock-rust` de Brave).
- ≡ → *Bloqueador de anuncios*: cuántas peticiones se bloquearon, permitir anuncios en un sitio, actualizar listas y qué scriptlets de uBlock Origin están cargados (las listas de uBlock los usan en otros sitios).
- Tus propias reglas: `scripts\filters\*.txt` (sintaxis de uBlock / AdBlock).
- **Enlaces limpios** (Ajustes → Privacidad, activado por defecto): las partes de rastreo se quitan de las direcciones antes de abrir una página (`utm_…`, `fbclid`, `gclid`, en Google `ei` / `ved` / `sca_esv`…), y las redirecciones de rastreo como `google.com/url?q=…` van directo a su destino, así que la barra de direcciones muestra direcciones limpias. Con las reglas de [ClearURLs](https://github.com/ClearURLs/Rules).
- Los avisos de cookies se responden automáticamente (en muchos idiomas): por defecto **solo las necesarias** («Rechazar todo» / «Solo necesarias», o la × del aviso si no tiene ese botón), o **aceptar todo**: Ajustes → Privacidad. Allí también se desactiva.
- YouTube: YouTube muestra el muro «Los bloqueadores de anuncios infringen las Condiciones del Servicio de YouTube» cuando su reproductor nota que falta algo. Por eso en YouTube las listas de filtros (y tus propias reglas) no bloquean nada, no ocultan nada y no ejecutan scriptlets; allí solo funciona el propio script de BrowserCraft (`youtube.js`). Pide cada vídeo como YouTube lo reproduce en la página de un canal (sin anuncios); si YouTube responde igualmente con el muro (puede llegar ya con la página), vuelve a cargar el vídeo: primero tal cual, luego de las otras formas, cada una una vez por vídeo, y quita lo que queda del muro sobre el reproductor. Además descarta el aviso de «anomalía» del reproductor (el que muestra el muro), acorta la espera de 17 segundos que YouTube pone antes de los vídeos a quien usa bloqueador, quita de los datos del reproductor los anuncios que aún lleguen, salta los anuncios insertados en el propio flujo de vídeo y oculta los huecos de anuncios del feed.
- YouTube: los anuncios de vídeo que aún llegan se silencian, se adelantan al final y se pulsa el botón **Omitir** con un clic de ratón real (de confianza), así que nunca tienes que pulsarlo tú.
- **Más listas de filtros**: Ajustes → Privacidad → *Listas de filtros* activa más listas por grupos: anuncios y rastreadores (uBlock Privacy y Unbreak, AdGuard Base y Tracking Protection, lista de Peter Lowe), molestias (Fanboy Annoyance y Social, AdGuard Annoyances), seguridad (uBlock Badware y Resource abuse, Malicious URL Blocklist) y regionales (alemán, ruso, español, chino). YouTube: *Saltar los anuncios de YouTube que se cuelan* y *Ocultar YouTube Shorts*.
- **Spotify** (reproductor web, activado por defecto): se bloquean sus solicitudes de anuncios, un anuncio que aun así suena se silencia y se salta, y se ocultan los banners y recuadros de «Mejorar» (Ajustes → Privacidad → *Bloquear los anuncios de Spotify*). Va contra las condiciones de uso de Spotify; las aplicaciones no se ven afectadas.

### Direcciones, pagos y contraseñas
- **Ajustes → Direcciones y pagos**: añade tantas direcciones (Casa, Trabajo...), tarjetas de pago y cuentas de PayPal como quieras, o deja que BrowserCraft ofrezca guardarlas cuando envías un formulario. Todo se cifra para tu cuenta de Windows (`vault.dat`).
- En los formularios web aparece un pequeño **botón de llave** en los campos de dirección, tarjeta, PayPal y contraseña. Abre el menú propio de BrowserCraft (la página nunca ve lo que guardaste) y rellena solo lo que elijas. Las tarjetas se rellenan tras Windows Hello; el código de seguridad (CVC) nunca se guarda. Si una tienda también acepta PayPal, el menú incluye **Pagar con PayPal**; en la página de acceso de PayPal rellena tu correo de PayPal.
- **Contraseñas seguras**: en un formulario de registro, el botón de llave ofrece una contraseña generada (mayúsculas y minúsculas, cifras, símbolos). BrowserCraft la escribe en ambos campos de contraseña, la guarda para el sitio y la añade al almacén de contraseñas del propio navegador en el siguiente inicio. Ajustes → Contraseñas también tiene un generador (`Ctrl+Shift+G` copia una).
- **Sincronizar y compartir con Dropbox o Google Drive** (Ajustes → Contraseñas, desactivado por defecto): un archivo, `suppa-vault.json`, en `Dropbox\Apps\BrowserCraft` o en `Mi unidad\BrowserCraft` en Google Drive (BrowserCraft encuentra solo la carpeta de la app de Dropbox o de Google Drive para ordenadores), cifrado con tu frase. Cada PC con la misma frase, tu teléfono con AndroidCraft (elige allí ese archivo una vez) y quien comparta la carpeta contigo reciben las mismas contraseñas, direcciones, tarjetas y pestañas guardadas (marcadores, con sus carpetas y su orden); los cambios se combinan por entrada y los borrados se transmiten, así que un sitio guardado o quitado en un PC se guarda o se quita en los demás. El formato del archivo está en [docs/sync-file.md](docs/sync-file.md). En su lugar se puede elegir cualquier otra carpeta sincronizada (OneDrive, una memoria USB).

### Multimedia
- **Botón del reproductor** junto al botón de descargas (≡ → Aspecto y barra → Mostrar el botón del reproductor) mientras una pestaña reproduce: portada del álbum (Spotify, Tidal, SoundCloud, YouTube Music...) o una pequeña vista previa en vivo del vídeo (YouTube y la mayoría de sitios de vídeo), reproducir / pausa, anterior / siguiente, silenciar y un **control de volumen solo para esa pestaña**; el volumen de Windows no cambia. Clic en el título para ir a la pestaña. `Ctrl+Shift+M` lo abre.
- Las pestañas que reproducen muestran **barras animadas** (en segundo plano, con el color de acento; un altavoz tachado si está silenciada). Haz clic en ellas, o clic derecho en la pestaña, para **silenciar y un control de volumen** de esa pestaña en el propio menú; `Ctrl+M` silencia. Una pestaña que reproduce nunca se suspende, tampoco durante 3 minutos tras su último sonido (pausa entre canciones).
- **Guardar vídeo / MP3**: clic derecho en un vídeo o audio (o en cualquier parte de una página de YouTube, Vimeo, SoundCloud...), el reproductor o ≡ → Esta página. Los archivos de vídeo normales se descargan directamente; los sitios de streaming y los MP3 usan los programas gratuitos yt-dlp y FFmpeg, que BrowserCraft descarga una vez después de preguntar. Los archivos van a tu carpeta de Descargas. (Guarda solo lo que tengas permitido.)
- **Mantener activa**: clic derecho en una pestaña → *Mantener activa* (o ≡ → Esta página): nunca se congela ni se descarga en segundo plano (aparece un pequeño sol en la pestaña).
- Las **emisiones en directo** muestran una etiqueta *LIVE* en lugar de la barra de avance y no se pueden guardar; la vista previa del vídeo va a la velocidad de fotogramas del propio vídeo (hasta 30 fps).
- **Archivos PDF**: se abren en la pestaña. Windows usa el visor de PDF del propio motor; Linux tiene un visor basado en [PDF.js](https://mozilla.github.io/pdf.js/) by [Mozilla](https://github.com/mozilla/pdf.js) (Apache-2.0) con zoom, número de página, selección de texto, Guardar e Imprimir (los archivos de PDF.js vienen incluidos, no se descarga nada).
- **Contenido Flash** (juegos y animaciones `.swf` antiguos): se reproduce con [Ruffle](https://ruffle.rs/) ([ruffle-rs/ruffle](https://github.com/ruffle-rs/ruffle), MIT / Apache-2.0), un emulador de Flash de código abierto; el Flash Player de Adobe dejó de existir en 2020. Ruffle solo se carga en páginas con contenido Flash (Ajustes → Inicio y búsqueda → Reproducir contenido Flash, activado por defecto).

### Extensiones
- Abre una extensión en la Chrome Web Store y pulsa **Add to BrowserCraft** (BrowserCraft la descarga e instala él mismo).
- Los botones de las extensiones aparecen a la derecha de la barra de direcciones: clic = ventana emergente de la extensión bajo el botón, clic derecho = opciones / ocultar / quitar.
- ≡ → *Extensiones* las muestra todas (activar/desactivar, opciones, mostrar en la barra, quitar) y puede cargar una carpeta descomprimida.

### Aspecto y diseño (Ajustes)
- **Idioma**: English, Русский, Deutsch, Español o 中文: menús, Ajustes, la barra y las páginas de BrowserCraft. *Automático* (por defecto) usa el idioma de Windows, o inglés si BrowserCraft no lo tiene. Las traducciones están en `scripts\lang.json`.
- **Tema**: **Sistema** (claro u oscuro como Windows, por defecto), más oscuro (negro), oscuro, claro, más claro (blanco); **tinte**: cualquier color sobre toda la interfaz, 0-60 % (p. ej. oscuro con un 20 % de rojo). Color de acento: arcoíris por pestaña, 8 predefinidos, cualquier color o **el color de acento de Windows** (por defecto); texto sobre el acento: auto / negro / blanco.
- **Escala de la interfaz** 75–150 % (las páginas mantienen su propio zoom), **redondez de las esquinas** 0–20 px, **estilo de esquinas** redondas o **squircle** (esquinas suaves de superelipse en todas partes, menús incluidos).
- **Esquinas de las pestañas**: elige cuáles de las cuatro esquinas de una pestaña se redondean (o Auto).
- **Estilo de iconos**: Línea, Grueso, Nítido, Relleno o Bitono (barra, pestañas guardadas, botones de ventana).
- **Ajustes → Colores personalizados**: cualquier color de la interfaz, por tema.
- **Diseño**: cada fila (pestañas, barra de direcciones, pestañas guardadas) **arriba, abajo, a la izquierda o a la derecha**, o todas a la vez; las filas de la izquierda/derecha comparten una columna con pestañas verticales (arrastra su borde para cambiar el ancho). Las filas del mismo borde siguen el **orden** elegido. Si no hay ninguna fila arriba, los botones de ventana flotan sobre la esquina superior derecha de la página.
- Arrastra la línea fina bajo una fila para cambiar su altura; ≡ → *Bloquear tamaños de las barras* evita accidentes.
- La ventana no tiene barra de título de Windows: la fila de pestañas *es* la barra de título (arrastra para mover, doble clic para maximizar).

### Contraseñas, copia de seguridad e importación
- Las contraseñas y los datos de formularios se guardan y se rellenan (se puede desactivar).
- **Gestor de contraseñas**: Ajustes → Contraseñas muestra todas las contraseñas guardadas con búsqueda, Mostrar, Copiar, Abrir y Eliminar (la eliminación se aplica al reiniciar BrowserCraft; el motor mantiene bloqueado su almacén mientras funciona). **Exportar** las escribe todas en un archivo `.csv` que otros navegadores pueden importar. Mostrar, Copiar y Exportar piden antes a Windows que confirme quién eres (**Windows Hello**: PIN, huella o cara, o tu contraseña de Windows); una comprobación vale un minuto.
- **Copia de seguridad**: un `.zip` con ajustes, tamaños de barras, pestañas guardadas y abiertas, scripts, extensiones, contraseñas guardadas, datos de formularios e inicios de sesión de sitios. **Restaurar** la aplica en el siguiente inicio. (Windows cifra las contraseñas para tu cuenta, así que se restauran en la misma cuenta de Windows.)
- **Importar marcadores** desde Chrome, Edge, Brave, Vivaldi, Opera o Firefox (se encuentran automáticamente) o desde un archivo de marcadores `.html` exportado.
- **Importar contraseñas** desde una exportación de contraseñas de Firefox, Chrome, Edge o Brave (`.csv`): Ajustes → Contraseñas → Importar, o ≡ → Copia de seguridad e importación → Importar contraseñas desde un archivo. En Brave: brave://password-manager/settings → Export passwords. En Firefox: about:logins → ⋯ → Exportar inicios de sesión. Las contraseñas se cifran al momento para tu cuenta de Windows y pasan al almacén de BrowserCraft al reiniciar; después BrowserCraft ofrece eliminar el archivo exportado (contiene las contraseñas en texto sin cifrar).

### Traducción, seguridad y notificaciones
- **Traducir página** (≡): BrowserCraft reúne el texto de la página, obtiene él mismo la traducción de Google Traductor y la pone en lugar de las palabras: nada se recarga, el diseño, los enlaces y tu sesión se mantienen, y funciona en sitios que bloquean scripts externos (GitHub, YouTube). El texto que aparece después también se traduce; pulsa **Traducir página** otra vez para volver. Al idioma de la interfaz.
- **Traducir una selección**: clic derecho en un texto seleccionado → *Traducir* lo abre en Google Traductor.
- **Sitios sin HTTPS**: una dirección `http://` se prueba primero como `https://`; si el sitio no tiene versión segura, BrowserCraft pregunta antes de abrirlo (*Continuar* / *Cerrar*). Las direcciones de tu red local (router, NAS) no generan aviso. Ajustes → Privacidad.
- **Notificaciones**: los sitios web pueden pedir mostrar notificaciones (como notificaciones de Windows o del escritorio), y BrowserCraft avisa cuando termina una descarga mientras está en segundo plano. Se desactivan en Ajustes → Privacidad.
- **Fuente y tamaño de texto** de la barra, los menús, Ajustes y las páginas de BrowserCraft: Ajustes → Aspecto → Texto (cualquier fuente instalada en tu PC).
- **Solo web** en Google (Ajustes → Inicio y búsqueda): un botón junto al cuadro de búsqueda de Google (en tu color de acento, con una explicación al pasar el ratón) cambia a resultados web sencillos, sin AI Overview y sin anuncios. BrowserCraft lo recuerda: mientras está activado, cada búsqueda en Google muestra solo resultados web, hasta que lo desactives. La idea del botón viene de [New Google Unlocked](https://github.com/momenbasel/new-google-unlocked) de [momenbasel](https://github.com/momenbasel); BrowserCraft tiene su propio código.
- **Modo lectura** (`F9`, ≡ → Modo lectura): el artículo de la página como texto limpio con tu tema, sin menús, anuncios ni barras laterales, con su tiempo de lectura; fuente con o sin serifa y A− / A+ (también en Ajustes → Inicio y búsqueda → Modo lectura). `Esc` o `F9` vuelve a la página. Traducir página también funciona aquí. El artículo lo encuentra [Readability](https://github.com/mozilla/readability) de [Mozilla](https://github.com/mozilla), igual que la Vista de lectura de Firefox.
- **Permisos de sitios**: cuando un sitio quiere tu cámara, micrófono, ubicación o notificaciones, o abre una ventana emergente por sí solo (no tras un clic), BrowserCraft pregunta: **Permitir** o **Bloquear**, y lo recuerda para ese sitio. **Ajustes → Privacidad → Permisos de sitios** muestra cada sitio con Preguntar / Permitir / Bloquear para cada permiso; puedes añadir un sitio, quitarlo u olvidarlos todos. Las pestañas de incógnito guardan sus respuestas hasta que se cierra BrowserCraft.

### Historial y descargas
- **Historial** (`Ctrl+H`, ≡ → Historial): cada página abierta en una pestaña normal, agrupada por días, con búsqueda; elimina páginas sueltas, la última hora o todo. El primer inicio copia el historial que ya tenía el motor. Las pestañas de incógnito nunca se registran.
- **Accesos directos de la página de inicio**: la página de inicio de BrowserCraft muestra tus 8 sitios más visitados de los últimos 90 días con los iconos de sus pestañas (una letra de color si el sitio no tiene); la × quita uno. La página de inicio usa tu tema y tu color de acento y muestra la versión de BrowserCraft. Las pestañas guardadas y el historial muestran los mismos iconos, así que los marcadores importados obtienen el suyo en cuanto visitas el sitio.
- **Descargas**: adiós a la ventana de descargas de Edge. Cuando empieza una descarga se abre una ventana emergente con su progreso, y el botón de descargas junto a la barra de direcciones se llena con el color de acento en el sentido de las agujas del reloj (se oculta en ≡ → Mostrar el botón de descargas). Clic = abrir / pausar / reanudar, clic derecho = Mostrar en la carpeta, Cancelar, Volver a descargar, Quitar. La **página de descargas** (`Ctrl+J`) muestra todas las descargas con búsqueda, Abrir, Mostrar en la carpeta, Pausar / Reanudar y Cancelar.
- La ventana emergente de descargas tiene **botones de pausa / reanudar y detener** en cada descarga en curso (Linux: detener).

### Actualizaciones
- Una vez al día BrowserCraft pregunta a GitHub por la versión más reciente (solo el número de versión; se desactiva en Ajustes → Actualizaciones y archivos). ≡ → **Buscar actualizaciones** pregunta al momento.
- Instalado con el instalador: **Actualizar ahora** descarga el nuevo `BrowserCraftSetup.exe` y lo ejecuta en silencio; BrowserCraft se cierra, se actualiza y se vuelve a abrir con tus pestañas. Una copia portable abre en su lugar la página de descargas.
- Tras una actualización, **Novedades** muestra las notas de esa versión desde GitHub (también en Ajustes → Actualizaciones y archivos).
- **Linux**: BrowserCraft consulta GitHub igual y se actualiza con un clic (el programa y su carpeta `scripts`; tus reglas de filtro y scripts de usuario se conservan).

### Todo lo demás
- Menús con el tema del navegador en todas partes (≡, pestañas, pestañas guardadas, clic derecho en páginas) y diálogos a juego. Clic derecho en una página → **Inspeccionar** abre las herramientas para desarrolladores en ese elemento.
- Haz de BrowserCraft tu **navegador predeterminado** (en Ajustes o con la pregunta del primer inicio).
- Recuerda el tamaño y la posición de la ventana; pantalla completa (`F11`), imprimir, herramientas para desarrolladores, administrador de tareas.
- Tus propios scripts de usuario: `scripts\userscripts\*.js` (con patrones `// @match`).
- **Ayuda y comentarios** (≡): atajos de teclado, novedades, **¿Quieres una función nueva? Escríbeme** y **Informar de un error** (abren un formulario de GitHub ya preparado), Acerca de. **Buy me a coffee** al final del menú ≡ (se oculta en Ajustes → Aspecto → Menú).
- Información emergente (el nombre completo de una pestaña, los nombres de los botones) con los colores y la fuente de BrowserCraft.

---

## Atajos de teclado

Las mismas teclas que en Chrome, Edge y Firefox. `F1` (≡ → Ayuda y comentarios → Atajos de teclado) los muestra todos en BrowserCraft.

| Teclas | Acción |
|---|---|
| `Ctrl+T` / `Ctrl+N` | Nueva pestaña |
| `Ctrl+Shift+N` | Nueva pestaña de incógnito |
| `Ctrl+W`, `Ctrl+F4` / `Ctrl+Shift+W` | Cerrar pestaña / cerrar la ventana |
| `Ctrl+Shift+T` | Reabrir pestaña cerrada |
| `Ctrl+Tab`, `Ctrl+AvPág` / `Ctrl+Shift+Tab`, `Ctrl+RePág` | Pestaña siguiente / anterior |
| `Ctrl+Shift+RePág` / `Ctrl+Shift+AvPág` | Mover la pestaña a la izquierda / derecha |
| `Ctrl+1` … `Ctrl+9` | Ir a la pestaña 1…8 / a la última |
| `Ctrl+M` | Silenciar / activar el sonido de la pestaña |
| `Ctrl+L`, `Alt+D`, `F6`, `Ctrl+E`, `Ctrl+K` | Barra de direcciones (`Ctrl+Enter` convierte `nombre` en `www.nombre.com`) |
| `F5`, `Ctrl+R` / `Ctrl+F5`, `Ctrl+Shift+R` | Recargar / recargar sin caché |
| `Alt+Izquierda` / `Alt+Derecha` / `Alt+Inicio` | Atrás / adelante / página de inicio |
| `Ctrl+D` / `Ctrl+Shift+B` | Guardar la página en la barra de pestañas guardadas / mostrar u ocultar esa barra |
| `Ctrl++` / `Ctrl+-` / `Ctrl+0` | Acercar / alejar / restablecer zoom |
| `Alt+S`, `Ctrl+,` | Ajustes |
| `Alt+F`, `Alt+E`, `F10` | Abrir el menú ≡ |
| `F11` | Pantalla completa |
| `Ctrl+H` / `Ctrl+J` / `Shift+Esc` | Historial / descargas / administrador de tareas |
| `Ctrl+Shift+A` / `F9` | Buscar en pestañas abiertas, cerradas e historial / modo lectura |
| `Ctrl+Shift+M` / `Ctrl+Shift+G` | Reproductor / copiar una contraseña segura nueva |
| `Ctrl+O` / `Ctrl+U` | Abrir un archivo / código fuente de la página |
| `Ctrl+Shift+Supr` | Borrar datos de navegación |
| `Ctrl+P`, `Ctrl+F`, `F12`, `Ctrl+Shift+I` | Imprimir, buscar, herramientas para desarrolladores |
| `F1` | Lista de atajos |

`Ctrl+D`, `Ctrl+E`, `Ctrl+K`, `Ctrl+M` y `Ctrl+U` llegan primero a la página, como en Chrome: un editor que los usa (un enlace con `Ctrl+K`, subrayado con `Ctrl+U`) los conserva.

---

## Instalación

**Requisitos:** Windows 10 u 11 (64 bits) con Microsoft Edge WebView2 Runtime (ya incluido en Windows 10/11 actualizado).

**Instalador (recomendado):** descarga **`BrowserCraftSetup.exe`** de la página [Releases](../../releases) y ejecútalo.
- Instala solo para tu cuenta de Windows, sin permisos de administrador, en `%LOCALAPPDATA%\Programs\BrowserCraft`.
- Añade accesos directos en el menú Inicio y el escritorio y una entrada en **Configuración de Windows → Aplicaciones**, desde donde puedes desinstalarlo.
- Si falta WebView2 Runtime, ofrece descargarlo e instalarlo desde Microsoft.
- BrowserCraft se actualiza solo (Ajustes → Actualizaciones y archivos), o ejecuta un `BrowserCraftSetup.exe` más reciente: se conservan tus pestañas, ajustes, reglas de filtros propias y scripts de usuario.
- La ventana del instalador sigue tu tema de BrowserCraft, tu color de acento y la redondez de las esquinas.
- Uso silencioso: `BrowserCraftSetup.exe /S` instala, `BrowserCraftSetup.exe --uninstall /S` desinstala (tus datos se conservan).

**Portable:** descarga el `.zip` de la página [Releases](../../releases), descomprímelo donde quieras y ejecuta `BrowserCraft.exe`.

**Compílalo tú mismo:** haz doble clic en **`build.bat`**. Instala lo que falte (Rust, las Microsoft C++ Build Tools, el runtime WebView2) y luego genera `dist\BrowserCraft.exe` (con la carpeta `scripts` al lado) y `dist\BrowserCraftSetup.exe`.


### Pruebas

Cada push ejecuta en GitHub [Tests](.github/workflows/tests.yml): pruebas unitarias en Windows y Linux, la autoprueba del programa en un Windows real (la interfaz y una página cargan en WebView2, y una página colgada vuelve tras Recargar) y en Linux, el instalador actualizando una instalación de Suppa Browser y desinstalando (`tests/windows/setup-test.ps1`), y las páginas de la interfaz en Chromium (`tests/pages/run.js`).

### Linux

BrowserCraft para Linux es el mismo navegador sobre **GTK + WebKitGTK** (el motor de GNOME Web) en lugar de WebView2. Usa la misma carpeta `scripts`, así que la barra, los menús, Ajustes, temas, diseños, pestañas guardadas, grupos de pestañas, bloqueador de anuncios, avisos de cookies, pestañas de incógnito, recuperación tras fallos y el botón Update funcionan igual.

**Requisitos:** un escritorio Linux de 64 bits con WebKitGTK 4.1 (preinstalado en la mayoría de escritorios GNOME; si no, `sudo apt install libwebkit2gtk-4.1-0`, `sudo dnf install webkit2gtk4.1` o `sudo pacman -S webkit2gtk-4.1`).

**Descarga:** obtén `BrowserCraft-<version>-linux-x64.tar.gz` de la página [Releases](../../releases), descomprímelo y ejecuta:

```sh
sh install.sh
```

Se instala solo para tu usuario (sin root): el programa en `~/.local/share/browsercraft`, un comando `browsercraft` en `~/.local/bin` y una entrada de menú con el icono. `sh install.sh --uninstall` lo elimina; tus ajustes y pestañas se quedan en `~/.local/share/BrowserCraft`.

**Compílalo tú mismo:** `sh linux/build.sh` instala lo que falte (Rust, los archivos de desarrollo de WebKitGTK) y luego genera `dist/linux/` con `browsercraft`, `scripts/` e `install.sh`.

Lo que (aún) no tiene la versión para Linux: extensiones de Chrome (WebKitGTK no admite extensiones), la sincronización con Dropbox / Google Drive, copias de seguridad e importación de marcadores, el instalador (`install.sh` lo instala y después BrowserCraft se actualiza solo), la congelación de pestañas en segundo plano (en su lugar se descargan pasado el tiempo fijado) y el tinte de la interfaz. Tiene historial, descargas con progreso y botón de detener, el reproductor con volumen para cada pestaña, guardar vídeo / MP3, PDF en la pestaña, Flash, traducción, **contraseñas, direcciones y tarjetas** (se guardan al iniciar sesión y se rellenan con el botón de llave; cifradas, con la clave en el llavero del escritorio, GNOME Keyring / KWallet, o en un archivo que solo tú puedes leer), el aviso de sitios sin HTTPS, notificaciones, los cinco idiomas, fuente y tamaño de texto y actualizaciones desde GitHub. En escritorios Wayland, BrowserCraft funciona mediante XWayland para poder colocar sus menús con exactitud.

---

## Personalizar sin recompilar

Todo lo que hay en `scripts\` junto a `BrowserCraft.exe` se puede editar:

| Archivo | Qué controla |
|---|---|
| `ui.html`, `ui.css`, `ui.js` | la barra: pestañas, botones de ventana, barra de direcciones, pestañas guardadas, colores |
| `menu.html` | todos los menús, diálogos y el reproductor emergente |
| `settings.html` | la pestaña de Ajustes (secciones a la izquierda) |
| `lang.json`, `i18n.js` | las traducciones de la interfaz (ruso, alemán, español, chino) |
| `cookies.js` | qué botones de cookies se pulsan |
| `youtube.js` | el único bloqueador en YouTube: quita los datos de anuncios, salta anuncios y oculta los huecos de anuncios del feed (funciona en youtube.com mientras el bloqueador esté activo allí) |
| `forms.js` | el botón de llave en formularios: direcciones, tarjetas, PayPal, contraseñas |
| `media.js` | los datos del reproductor y el volumen por pestaña |
| `text.js` | la fuente y el tamaño de texto de la interfaz |
| `webonly.js` | el botón Solo web en Google |
| `flash.js` | contenido Flash con Ruffle |
| `pdf.html`, `pdfjs\` | el visor de PDF en Linux (PDF.js de Mozilla) |
| `reader.js`, `readability\` | el modo lectura (Readability de Mozilla encuentra el artículo) |
| `webstore.js` | el ayudante «Add to BrowserCraft» de la Chrome Web Store |
| `newtab.html` | la página de inicio opcional de BrowserCraft (búsqueda y sitios más visitados) |
| `history.html`, `downloads.html` | las páginas de historial y descargas |
| `userscripts\*.js` | tus propios scripts para páginas web |
| `filters\*.txt` | tus propias reglas de bloqueo de anuncios |

Cuando cambia un archivo, el botón **≡** se convierte en **Update ≡**: pulsa Update y BrowserCraft se reinicia con tus cambios (las pestañas vuelven). Si cambias el código Rust de la carpeta del proyecto, Update vuelve a compilar `BrowserCraft.exe` primero.

---

## Estructura del código

| Archivo | Qué hace |
|---|---|
| `src/main.rs` | Punto de entrada y lista de módulos |
| `src/app.rs` | Estado compartido, pestañas, grupos, ID de comandos |
| `src/window.rs` | Ventana principal, bucle de mensajes, comandos, marco, actualizar/reiniciar, recuperación tras fallos |
| `src/ui.rs` | Barra HTML, disposición de la barra y la página (cada fila arriba/abajo/izquierda/derecha), escala, colores del tema y tinte, icono de la ventana |
| `src/pixel_shift.rs` | Desplazamiento de píxeles (compartido con Linux): el recorrido de un píxel por paso sobre un pequeño cuadrado, con pruebas |
| `src/winbtn.rs` | Botones de ventana flotando sobre la página cuando no hay ninguna fila arriba |
| `src/tabs.rs` / `src/groups.rs` | Pestañas (abrir, cerrar, ordenar, separar) / grupos de pestañas |
| `src/webview.rs` | Configuración de WebView2, eventos de página, interceptación de peticiones, menús contextuales de páginas |
| `src/adblock.rs` | Listas de filtros, bloqueo de red, CSS cosmético, scriptlets |
| `src/extensions.rs` / `src/extpopup.rs` | Extensiones de Chrome / ventana emergente de extensiones |
| `src/popup.rs` | Menús y diálogos con el tema del navegador |
| `src/saved.rs` | Barra de pestañas guardadas, carpetas, estrella |
| `src/settings.rs` / `src/settings_page.rs` | settings.ini, sesión / la pestaña de Ajustes |
| `src/backup.rs` / `src/import.rs` | Copia de seguridad y restauración / importación de marcadores |
| `src/passwords.rs` / `src/auth.rs` | Gestor de contraseñas: listar, mostrar, copiar, eliminar, importar y exportar (`.csv`) con el almacén cifrado del motor / comprobación con Windows Hello o la contraseña de la cuenta |
| `src/history.rs` / `src/downloads.rs` / `src/pages.rs` | Historial y accesos de la página de inicio / lista y ventana de descargas / páginas de historial y descargas |
| `src/updater.rs` | Actualizaciones desde los releases de GitHub, Novedades |
| `src/sqlite.rs` | El SQLite propio de Windows, para los archivos de contraseñas e historial del motor |
| `src/sleeper.rs` | Suspensión y descarga de pestañas en segundo plano (excepto las mantenidas activas) |
| `src/vault.rs` / `src/sync.rs` | Direcciones, tarjetas, PayPal, contraseñas generadas y relleno de formularios (`scripts/forms.js`) / sincronizar y compartir con Dropbox o Google Drive (las pestañas guardadas, con `src/bookmark_sync.rs`) |
| `src/i18n.rs` | Idioma de la interfaz para menús y diálogos (`scripts/i18n.js` traduce las páginas; ambos usan `scripts/lang.json`) |
| `src/media.rs` / `src/savemedia.rs` | Botón y ventana del reproductor, volumen por pestaña (`scripts/media.js`) / guardar vídeo y MP3 |
| `src/scripts.rs` | La carpeta scripts, detección de cambios, recompilación |
| `src/default_browser.rs`, `src/shortcuts.rs`, `src/menu.rs`, `src/util.rs` | Navegador predeterminado, atajos, menú ≡, utilidades |
| `build.rs` | Incrusta el manifiesto y dibuja el icono desde `assets/icon.svg`: blanco sobre fondo transparente para un tema oscuro de Windows y negro para uno claro (BrowserCraft cambia con Windows) |
| `installer/` | `BrowserCraftSetup.exe`: instalar, actualizar y desinstalar, en una ventana con el estilo de BrowserCraft |
| `linux/` | BrowserCraft para Linux (GTK + WebKitGTK): los mismos scripts, el mismo código de ajustes (`src/settings.rs`), su propia ventana, pestañas, menús y código del bloqueador; `linux/build.sh`, `linux/install.sh` |
| `.github/workflows/release.yml` | Compila `BrowserCraftSetup.exe`, el zip y el tar.gz en GitHub y publica el release |

---

## Limitaciones conocidas

- La versión para Linux tiene menos funciones que la de Windows (ver [Linux](#linux)).
- La mayoría de extensiones de Chrome funcionan; algunas que necesitan API exclusivas de Chrome pueden no cargar.
- Las contraseñas se importan desde la exportación `.csv` del otro navegador, no se leen directamente de sus archivos (Chrome y Edge los bloquean para sí mismos).

## Créditos

BrowserCraft lo hace [Un1que0ff](https://github.com/Un1que0ff). Se basa en estos proyectos, los usa o tomó ideas de ellos; gracias a sus autores:

- [adblock-rust](https://github.com/brave/adblock-rust) – el motor del bloqueador de anuncios – [Brave](https://github.com/brave) (MPL-2.0)
- [EasyList, EasyPrivacy](https://easylist.to/) ([easylist](https://github.com/easylist/easylist)), [uBlock Origin filters](https://github.com/uBlockOrigin/uAssets) ([Raymond Hill](https://github.com/gorhill) y colaboradores), [Fanboy's lists](https://www.fanboy.co.nz/) – las listas de filtros
- [uBlock Origin](https://github.com/gorhill/uBlock) – [Raymond Hill](https://github.com/gorhill) y colaboradores (GPL-3.0, descargado de su versión más nueva, no incluido) – los scriptlets y archivos de redirección que usan las listas de uBlock (no en YouTube, donde solo funciona `youtube.js`)
- [ReVanced](https://github.com/ReVanced) – la idea de quitar los anuncios de los datos del reproductor de YouTube antes de que el reproductor los lea (BrowserCraft tiene su propio código, en `youtube.js`)
- [Filtros de uBlock Origin](https://github.com/uBlockOrigin/uAssets) – [Raymond Hill](https://github.com/gorhill) y los responsables de los filtros de uBlock (GPL-3.0) – las ideas de `youtube.js` contra el muro antibloqueadores de YouTube: pedir los vídeos como en la página de un canal, las otras formas de probar, descartar el aviso de anomalía, acortar la espera (de sus arreglos rápidos para YouTube; BrowserCraft tiene su propio código, no se copió nada)
- [ClearURLs Rules](https://github.com/ClearURLs/Rules) – [Kevin Röbert](https://github.com/KevinRoebert) and contributors (LGPL-3.0, downloaded, not bundled) – las reglas de ClearURLs, la función Enlaces limpios
- Optional filter lists: [AdGuard filters](https://github.com/AdguardTeam/AdguardFilters) ([AdGuard](https://adguard.com/)), [Peter Lowe's list](https://pgl.yoyo.org/adservers/), [Malicious URL Blocklist](https://gitlab.com/malware-filter/urlhaus-filter) ([curbengh](https://gitlab.com/curbengh), data from [URLhaus](https://urlhaus.abuse.ch/)), [EasyList Germany, EasyList Spanish, EasyList China](https://easylist.to/), [RU AdList](https://easylist-downloads.adblockplus.org/advblock+cssfixes.txt) – las listas adicionales que puedes activar
- [Spotify Ad Skipper](https://github.com/devycx/spotify-ad-skipper) by [devycx](https://github.com/devycx) (after [simonwep](https://github.com/simonwep)'s original) and [Spotify Ad Shield](https://github.com/YASMANTH-VEMALA/spotify-ad-blocker) by Yasmanth Vemula (MIT) – qué partes del reproductor web de Spotify muestran un anuncio
- [Microsoft Edge WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) (el motor en Windows), [webview2-com](https://github.com/wravery/webview2-rs) – [Bill Avery](https://github.com/wravery), [windows-rs](https://github.com/microsoft/windows-rs) – [Microsoft](https://github.com/microsoft)
- [WebKitGTK](https://webkitgtk.org/) (el motor en Linux), [gtk-rs](https://github.com/gtk-rs/gtk3-rs), [webkit2gtk-rs](https://github.com/tauri-apps/webkit2gtk-rs) – [gtk-rs](https://gtk-rs.org/), [Tauri](https://github.com/tauri-apps)
- [serde_json](https://github.com/serde-rs/json) – [David Tolnay](https://github.com/dtolnay), [base64](https://github.com/marshallpierce/rust-base64) – [Marshall Pierce](https://github.com/marshallpierce), [png](https://github.com/image-rs/image-png) – [image-rs](https://github.com/image-rs)
- [yt-dlp](https://github.com/yt-dlp/yt-dlp) – [yt-dlp](https://github.com/yt-dlp), [FFmpeg](https://ffmpeg.org/) ([FFmpeg-Builds](https://github.com/yt-dlp/FFmpeg-Builds)) – Guardar vídeo / MP3 (se descargan la primera vez que lo usas)
- [aes-gcm](https://github.com/RustCrypto/AEADs) – [RustCrypto](https://github.com/RustCrypto) (MIT / Apache-2.0), [libsecret](https://gitlab.gnome.org/GNOME/libsecret) `secret-tool` – [GNOME](https://www.gnome.org/) – contraseñas en Linux
- [Playwright](https://github.com/microsoft/playwright) – [Microsoft](https://github.com/microsoft) (Apache-2.0) – las pruebas automáticas de páginas
- [PDF.js](https://mozilla.github.io/pdf.js/) by [Mozilla](https://github.com/mozilla/pdf.js) (Apache-2.0) – el visor de PDF en Linux
- [Readability](https://github.com/mozilla/readability) – [Mozilla](https://github.com/mozilla) (Apache-2.0) – modo lectura
- [Ruffle](https://ruffle.rs/) ([ruffle-rs/ruffle](https://github.com/ruffle-rs/ruffle), MIT / Apache-2.0) – colaboradores de Ruffle – contenido Flash
- [New Google Unlocked](https://github.com/momenbasel/new-google-unlocked) by [momenbasel](https://github.com/momenbasel) – la idea del botón *Solo web* en Google (BrowserCraft tiene su propio código)
- [Google Translate](https://translate.google.com/) – usado por Traducir

## Licencia

[MIT](LICENSE)
