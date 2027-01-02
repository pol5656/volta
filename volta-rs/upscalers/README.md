# DLSS, FSR and XeSS

[Català](#català) · [Castellano](#castellano) · [English](#english)

| | Upscaling | Frame generation too |
| --- | --- | --- |
| **NVIDIA DLSS** (GeForce RTX) | `sl.interposer.dll` `sl.common.dll` `sl.dlss.dll` `nvngx_dlss.dll` | `sl.dlss_g.dll` `nvngx_dlssg.dll` `sl.reflex.dll` `sl.pcl.dll` |
| **AMD FSR** | `amd_fidelityfx_loader_dx12.dll` `amd_fidelityfx_upscaler_dx12.dll`, or only `amd_fidelityfx_dx12.dll` | `amd_fidelityfx_framegeneration_dx12.dll`, or the same `amd_fidelityfx_dx12.dll` |
| **Intel XeSS** | `libxess.dll` | `libxess_fg.dll` `libxell.dll` |
| Direct3D 12 shaders (optional) | `dxcompiler.dll` `dxil.dll` | |

## Català

El joc ja porta el seu propi escalat, que va amb totes les gràfiques i no necessita res d’aquí. Això és per a qui, a Windows, vulgui fer servir el del fabricant de la seva. Aquests fitxers són de NVIDIA, d’AMD i d’Intel i no formen part del joc: **copia’ls d’un joc que ja tinguis** a aquesta carpeta. Git no els mira mai.

1. Busca els noms de la taula dins la carpeta d’un joc teu (sovint a `bin`, `Plugins` o al costat del `.exe`) i copia’ls aquí. Els de cada fila han de venir tots del mateix joc, excepte `nvngx_dlss.dll` i `nvngx_dlssg.dll`, que poden ser més nous.
2. Obre el joc, *Opcions, Gràfics, Escalat*, i tria’l. Si el joc es va obrir sense, comença la pròxima vegada.
3. *Generació d’imatges* surt quan hi ha els fitxers de la tercera columna i la gràfica en sap.

Què fa cadascun ho decideixen els seus fitxers i la gràfica. DLSS 4.5 és `nvngx_dlss.dll` 310.5 o posterior; la generació d’imatges vol una RTX 40, i la múltiple (fins a ×6) una RTX 50. FSR 4 surt sol amb una gràfica i un controlador que en sàpiguen (Radeon RX 9000); amb les altres, els mateixos fitxers fan FSR 3. XeSS fa servir els nuclis XMX de les Intel Arc, i a la resta una versió més senzilla. També es pot demanar amb `--upscaler dlss --between 3`.

Amb `dxcompiler.dll` i `dxil.dll` el joc pot traçar la llum amb els circuits de la gràfica també amb Direct3D 12. Sense, la traça pel seu compte, que va més lent. Molts jocs els porten, i també el Windows SDK.

Si el joc es tanca de cop, el pròxim cop s’obre sense. Per tornar enrere, buida la carpeta o tria *Volta* a *Escalat*.

## Castellano

El juego ya trae su propio escalado, que va con todas las gráficas y no necesita nada de aquí. Esto es para quien, en Windows, quiera usar el del fabricante de la suya. Estos ficheros son de NVIDIA, de AMD y de Intel y no forman parte del juego: **cópialos de un juego que ya tengas** a esta carpeta. Git no los mira nunca.

1. Busca los nombres de la tabla en la carpeta de un juego tuyo (a menudo en `bin`, `Plugins` o junto al `.exe`) y cópialos aquí. Los de cada fila deben venir todos del mismo juego, salvo `nvngx_dlss.dll` y `nvngx_dlssg.dll`, que pueden ser más nuevos.
2. Abre el juego, *Opciones, Gráficos, Escalado*, y elígelo. Si el juego se abrió sin él, empieza la próxima vez.
3. *Generación de imágenes* aparece cuando están los ficheros de la tercera columna y la gráfica sabe hacerlo.

Qué hace cada uno lo deciden sus ficheros y la gráfica. DLSS 4.5 es `nvngx_dlss.dll` 310.5 o posterior; la generación de imágenes pide una RTX 40, y la múltiple (hasta ×6) una RTX 50. FSR 4 sale solo con una gráfica y un controlador que sepan hacerlo (Radeon RX 9000); con las demás, los mismos ficheros hacen FSR 3. XeSS usa los núcleos XMX de las Intel Arc, y en el resto una versión más sencilla. También se puede pedir con `--upscaler dlss --between 3`.

Con `dxcompiler.dll` y `dxil.dll` el juego puede trazar la luz con los circuitos de la gráfica también con Direct3D 12. Sin ellos la traza por su cuenta, que va más lento. Muchos juegos los traen, y también el Windows SDK.

Si el juego se cierra de golpe, la próxima vez se abre sin él. Para volver atrás, vacía la carpeta o elige *Volta* en *Escalado*.

## English

The game has its own upscaler, which works on every graphics card and needs nothing from here. This is for those who, on Windows, want to use the one of their card's maker. These files belong to NVIDIA, AMD and Intel and are not part of the game: **copy them from a game you already own** into this folder. Git never looks at them.

1. Look for the names in the table inside the folder of a game of yours (often in `bin`, `Plugins` or next to the `.exe`) and copy them here. Those of one row must all come from the same game, except `nvngx_dlss.dll` and `nvngx_dlssg.dll`, which may be newer.
2. Open the game, *Options, Graphics, Upscaling*, and choose it. If the game was opened without it, it begins the next time.
3. *Frame generation* can be chosen when the files of the third column are there and the card can do it.

What each of them does is up to its files and your card. DLSS 4.5 is `nvngx_dlss.dll` 310.5 or later; frame generation needs an RTX 40, and multi frame generation (up to ×6) an RTX 50. FSR 4 comes by itself with a card and a driver that can do it (Radeon RX 9000); with the others the same files do FSR 3. XeSS uses the XMX cores of Intel Arc cards, and a simpler version elsewhere. `--upscaler dlss --between 3` asks for it too.

With `dxcompiler.dll` and `dxil.dll` the game can trace light with the circuits of the card under Direct3D 12 too. Without them it traces by itself, which is slower. Many games bring them, and so does the Windows SDK.

If the game breaks off, the next time it opens without. To go back, empty the folder or choose *Volta* under *Upscaling*.
