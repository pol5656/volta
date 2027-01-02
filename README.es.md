# Volta Enhanced

[Català](README.md) · **Castellano** · [English](README.en.md)

**Barcelona entera, abierta y viva, en un juego nativo hecho con Rust.** Coge un Bicing, baja las escaleras del metro, compra una rosa por Sant Jordi o sobrevuélala convertido en paloma.

![La plaza de Catalunya y el Eixample desde el aire, a última hora de la tarde, con Collserola al fondo](docs/fotos/ciutat.webp)

Volta Enhanced es un port a Rust de [Volta](https://github.com/jcllobet/volta/), el juego de navegador de jcllobet, con muchas mejoras nuevas. Dibuja con wgpu (Vulkan, Metal o DirectX 12), sin navegador, y traza la luz con rayos en cualquier tarjeta gráfica, aunque no tenga circuitos para hacerlo.

## Una ciudad que sigue el calendario

El juego sabe qué día y qué hora es en Barcelona, y la ciudad cambia con ellos. Puedes adelantar el tiempo y elegir el día que quieras.

<table>
<tr>
<td width="33%" valign="top"><img src="docs/fotos/sant-jordi.webp" alt="Sant Jordi. Puestos de rosas por toda la ciudad, con gente que vende, que elige y que pasea con una rosa."><br><strong>Sant Jordi.</strong> Puestos de rosas por toda la ciudad, con gente que vende, que elige y que pasea con una rosa.</td>
<td width="33%" valign="top"><img src="docs/fotos/llibreria.webp" alt="Libros en la calle. El 23 de abril las librerías sacan mesa a la puerta."><br><strong>Libros en la calle.</strong> El 23 de abril las librerías sacan mesa a la puerta.</td>
<td width="33%" valign="top"><img src="docs/fotos/sant-joan.webp" alt="San Juan. La hoguera en la playa de la Barceloneta."><br><strong>San Juan.</strong> La hoguera en la playa de la Barceloneta.</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/fotos/concert.webp" alt="La Mercè. Concierto en la plaza Reial, con banda y escenario."><br><strong>La Mercè.</strong> Concierto en la plaza Reial, con banda y escenario.</td>
<td width="33%" valign="top"><img src="docs/fotos/reis.webp" alt="La noche de Reyes. Sus Majestades saludan en la plaza de Sant Jaume."><br><strong>La noche de Reyes.</strong> Sus Majestades saludan en la plaza de Sant Jaume.</td>
<td width="33%" valign="top"><img src="docs/fotos/castellers.webp" alt="Castellers. Mira cómo suben, o haz tú de enxaneta."><br><strong>Castellers.</strong> Mira cómo suben, o haz tú de enxaneta.</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/fotos/sardana.webp" alt="Sardanas frente a la Catedral: da las manos y cuenta."><br><strong>Sardanas</strong> frente a la Catedral: da las manos y cuenta.</td>
<td width="33%" valign="top"><img src="docs/fotos/beatbox.webp" alt="Rap y beatbox en la calle; a otras horas, violín."><br><strong>Rap y beatbox</strong> en la calle; a otras horas, violín.</td>
<td width="33%" valign="top"><img src="docs/fotos/skaters.webp" alt="Skaters en el MACBA, con saltos y quien los mira."><br><strong>Skaters en el MACBA</strong>, con saltos y quien los mira.</td>
</tr>
</table>

También hay correfoc, gigantes, los Tres Tombs, las castañeras, la feria de Santa Llúcia, las uvas de Nochevieja, petanca, swing, bodas y Canaletes cuando gana el Barça.

Del 22 de noviembre a la noche de Reyes se encienden las **luces de Navidad**: cada barrio tiene las suyas, en el paseo de Gràcia hay arcos con estrellas y mariposas, en la plaza de Cataluña un árbol de luz en el que se puede entrar, y en los balcones cada cual pone lo que quiere. Del 10 al 23 de junio hay **casetas de petardos** donde el distrito las suele autorizar, y la noche de Sant Joan todo el mundo los tira: con `E` los compras y los enciendes.

## Una hora libre

<table>
<tr>
<td width="33%" valign="top"><img src="docs/fotos/barques.webp" alt="Barcas en la Ciutadella. Un remo en cada mano, y media hora para dar la vuelta al lago."><br><strong>Barcas en la Ciutadella.</strong> Un remo en cada mano, y media hora para dar la vuelta al lago.</td>
<td width="33%" valign="top"><img src="docs/fotos/tres-tombs.webp" alt="Los Tres Tombs. Caballos en la plaza de Catalunya, un sábado de enero."><br><strong>Los Tres Tombs.</strong> Caballos en la plaza de Catalunya, un sábado de enero.</td>
<td width="33%" valign="top"><img src="docs/fotos/cinema.webp" alt="Cine al aire libre. Una película muda en el castillo de Montjuïc, y tres preguntas."><br><strong>Cine al aire libre.</strong> Una película muda en el castillo de Montjuïc, y tres preguntas.</td>
</tr>
</table>

Con `J`, *Una hora libre*, tienes la lista con los horarios y el camino. También hay vóley playa en Sant Sebastià, el túnel de escalada de la Foixarda, la patinada de los viernes, los colores de la Fuente Mágica, los cromos de Sant Antoni, la subasta de los Encants, ping-pong y el laberinto de Horta. Todo empieza con `E`.

Los sitios y los días son los de la ciudad; algunas horas son aproximadas. Mira el horario oficial antes de ir de verdad: el laberinto, por ejemplo, se está replantando hasta 2027.

## Los detalles pequeños

<table>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/gos.webp" alt="Perros y gatos. Perros con correa, y gatos junto a la pared. Acércate despacio y acarícialos con E."><br><strong>Perros y gatos.</strong> Perros con correa, y gatos junto a la pared. Acércate despacio y acarícialos con <code>E</code>.</td>
<td width="50%" valign="top"><img src="docs/fotos/balcons.webp" alt="Balcones con vida. Ropa tendida que se mueve con el viento, geranios y vecinos que salen a mirar la calle."><br><strong>Balcones con vida.</strong> Ropa tendida que se mueve con el viento, geranios y vecinos que salen a mirar la calle.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/paraigues.webp" alt="Cuando llueve. Se abren los paraguas, las gotas hacen anillos en los charcos y las farolas quedan rodeadas de luz."><br><strong>Cuando llueve.</strong> Se abren los paraguas, las gotas hacen anillos en los charcos y las farolas quedan rodeadas de luz.</td>
<td width="50%" valign="top"><img src="docs/fotos/lluna.webp" alt="La luna de verdad. Está donde toca y en la fase que toca, e ilumina el mar y las calles."><br><strong>La luna de verdad.</strong> Está donde toca y en la fase que toca, e ilumina el mar y las calles.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/mati.webp" alt="Mañana en la Rambla. El sol pasa entre las hojas y las fachadas quedan a la sombra fresca."><br><strong>Mañana en la Rambla.</strong> El sol pasa entre las hojas y las fachadas quedan a la sombra fresca.</td>
<td width="50%" valign="top"><img src="docs/fotos/migdia.webp" alt="Mediodía en la Barceloneta. Sol fuerte, sombras que se suavizan con la distancia y nubes con volumen."><br><strong>Mediodía en la Barceloneta.</strong> Sol fuerte, sombras que se suavizan con la distancia y nubes con volumen.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/rambla.webp" alt="Noche en la Rambla. Las farolas iluminan el suelo y las fachadas, y la luz rebota bajo los plátanos."><br><strong>Noche en la Rambla.</strong> Las farolas iluminan el suelo y las fachadas, y la luz rebota bajo los plátanos.</td>
<td width="50%" valign="top"><img src="docs/fotos/pluja.webp" alt="Lluvia y noche, con reflejos en el asfalto."><br><strong>Lluvia y noche</strong>, con reflejos en el asfalto.</td>
</tr>
</table>

También hay vencejos que chillan al atardecer de abril a agosto, gaviotas, cotorras, hojas y flores de jacaranda que caen, cigarras y grillos en verano, el butanero, el afilador y el ruido de platos a la hora de comer.

## Muévete como quieras

<table>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/metro.webp" alt="Metro, Rodalies, FGC, tranvía y bus con los horarios de las compañías. Baja a pie o en ascensor hasta el andén y sube al tren, sin pantallas de carga."><br><strong>Metro, Rodalies, FGC, tranvía y bus</strong> con los horarios de las compañías. Baja a pie o en ascensor hasta el andén y sube al tren, sin pantallas de carga.</td>
<td width="50%" valign="top"><img src="docs/fotos/andana.webp" alt="En el andén, la gente deja bajar a quien llega, entra por la puerta y busca sitio."><br><strong>En el andén,</strong> la gente deja bajar a quien llega, entra por la puerta y busca sitio.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/rodalies.webp" alt="Rodalies por sus propias vías y con los horarios de Renfe, también a cielo abierto."><br><strong>Rodalies</strong> por sus propias vías y con los horarios de Renfe, también a cielo abierto.</td>
<td width="50%" valign="top"><img src="docs/fotos/moto.webp" alt="Motos que se inclinan en las curvas. Si chocas, sales disparado."><br><strong>Motos</strong> que se inclinan en las curvas. Si chocas, sales disparado.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/cotxe.webp" alt="Coches y barcas para conducir, con radio."><br><strong>Coches y barcas</strong> para conducir, con radio.</td>
<td width="50%" valign="top"><img src="docs/fotos/teleferic.webp" alt="El teleférico del puerto, con la ciudad a los pies."><br><strong>El teleférico del puerto</strong>, con la ciudad a los pies.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/colom.webp" alt="Paloma. Pulsa Tab y vuela: desde lo alto se ven las líneas de metro y sus trenes."><br><strong>Paloma.</strong> Pulsa <code>Tab</code> y vuela: desde lo alto se ven las líneas de metro y sus trenes.</td>
<td width="50%" valign="top"><img src="docs/fotos/xoc.webp" alt="Choques con física. Conductor y vehículo caen, y después la gente se levanta."><br><strong>Choques con física.</strong> Conductor y vehículo caen, y después la gente se levanta.</td>
</tr>
</table>

## Entra y mira

<table>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/sagrada-familia.webp" alt="La Sagrada Família por dentro, y muchos otros edificios con sus horarios."><br><strong>La Sagrada Família por dentro</strong>, y muchos otros edificios con sus horarios.</td>
<td width="50%" valign="top"><img src="docs/fotos/sala.webp" alt="Una sala de conciertos llena un sábado por la noche."><br><strong>Una sala de conciertos</strong> llena un sábado por la noche.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/parc.webp" alt="Parques con jacarandas y césped, y 14 821 árboles añadidos de OpenStreetMap."><br><strong>Parques con jacarandas</strong> y césped, y 14 821 árboles añadidos de OpenStreetMap.</td>
<td width="50%" valign="top"><img src="docs/fotos/mapa.webp" alt="El mapa marca el camino, el metro, los encargos y qué pasa ahora."><br><strong>El mapa</strong> marca el camino, el metro, los encargos y qué pasa ahora.</td>
</tr>
</table>

## Cielo, mar y tormenta

Las nubes tienen volumen y sombra, el agua olas de muchos tamaños, y de vez en cuando cae un chaparrón. Los rayos solo llegan con algunas tormentas, y el trueno tarda más cuanto más lejos han caído.

<table>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/nuvols.webp" alt="Por encima de las nubes. La paloma sube hasta ellas y las atraviesa."><br><strong>Por encima de las nubes.</strong> La paloma sube hasta ellas y las atraviesa.</td>
<td width="50%" valign="top"><img src="docs/fotos/llamp.webp" alt="Tormenta en la Barceloneta. Hazla venir con K."><br><strong>Tormenta en la Barceloneta.</strong> Hazla venir con <code>K</code>.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/port.webp" alt="El puerto al atardecer. Yates amarrados y gente que pasea antes de cenar."><br><strong>El puerto al atardecer.</strong> Yates amarrados y gente que pasea antes de cenar.</td>
<td width="50%" valign="top"><img src="docs/fotos/estornells.webp" alt="Estorninos sobre las luces de Navidad, las tardes de invierno."><br><strong>Estorninos sobre las luces de Navidad,</strong> las tardes de invierno.</td>
</tr>
</table>

## Las cuatro estaciones

La ciudad cambia con la fecha: cada especie de árbol brota, florece, amarillea y se desnuda cuando toca, la gente se viste según el tiempo que hace y la música toca las mismas canciones de otra manera. Pulsa `9` para pasar a la estación siguiente.

<table>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/primavera.webp" alt="Primavera. Hojas tiernas, flores, pelusa de los plátanos, mariposas y mirlos. La banda suena como una cobla."><br><strong>Primavera.</strong> Hojas tiernas, flores, pelusa de los plátanos, mariposas y mirlos. La banda suena como una cobla.</td>
<td width="50%" valign="top"><img src="docs/fotos/estiu.webp" alt="Verano. Sombra espesa, manga corta, sombreros de paja y sombrillas en la playa. Rumba de día y bossa nova de noche."><br><strong>Verano.</strong> Sombra espesa, manga corta, sombreros de paja y sombrillas en la playa. Rumba de día y bossa nova de noche.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/tardor.webp" alt="Otoño. Plátanos dorados, hojas por el suelo y chaquetas. Las canciones pasan a menor, con violonchelo y piano."><br><strong>Otoño.</strong> Plátanos dorados, hojas por el suelo y chaquetas. Las canciones pasan a menor, con violonchelo y piano.</td>
<td width="50%" valign="top"><img src="docs/fotos/hivern.webp" alt="Invierno. Ramas desnudas, abrigos, bufandas y gorros, luces de Navidad, bandadas de estorninos al atardecer y, con <code>K</code>, nieve. Caja de música, trompa y cascabeles."><br><strong>Invierno.</strong> Ramas desnudas, abrigos, bufandas y gorros, luces de Navidad, bandadas de estorninos al atardecer y, con <code>K</code>, nieve. Caja de música, trompa y cascabeles.</td>
</tr>
</table>

## Qué hay de nuevo respecto al original

- **Cuatro estaciones:** árboles, luz, tiempo, ropa, calle y música cambian con la fecha; `9` pasa a la siguiente.
- **Plantas de Barcelona:** 76.000 árboles de parques y zonas verdes con su especie real, rosales en Cervantes, cactus en Costa i Llobera, tamariscos en la playa, buganvillas en los muros y flores en los alcorques. Cada una florece cuando le toca y se mueve con el viento a su manera.
- **Programa nativo** en Rust, con luz trazada, reflejos y sombras de las farolas.
- **Luz trazada con rayos:** la luz rebota de pared en pared, y cada calle tiene su sombra y su color según la hora.
- **Luz de cine:** sol cálido, sombras azuladas que se suavizan con la distancia, nubes con volumen y rayos entre las hojas de los plátanos. Si la tarjeta gráfica no llega, baja de nivel sola.
- **Cielo vivo:** nubes con volumen que la paloma puede atravesar, y un chaparrón de vez en cuando. Los rayos y los truenos solo llegan con algunas tormentas, y el trueno tarda más cuanto más lejos cae el rayo.
- **Agua de puerto y de mar:** olas de muchos tamaños que se calman con la distancia, reflejos, y círculos cuando llueve.
- **Aves de cada época:** una treintena de especies que llegan y se van cuando toca. De marzo a octubre hay golondrinas y vencejos; en invierno, petirrojos, colirrojos, lavanderas, estorninos y cormoranes; y, de paso, cigüeñas, abejeros y abejarucos. Cada una tiene su voz, y la oyes desde donde está el ave.
- **Palomas de barrio:** en el centro no se asustan, se apartan. Cuando una despega, las demás se dan cuenta y la siguen con vueltas que no se repiten; después vuelven, bajan a otra plaza o se van. Si eres una paloma y despegas a su lado, te siguen a ti.
- **La señora de las palomas:** cada día que no llueve, de 12 a 13 h, en la plaza de Catalunya, con más de doscientas palomas a sus pies y gente que se para a mirarlo.
- **Cotorras:** bandadas que gritan entre las palmeras, y los nidos de ramitas donde viven.
- **Música propia que sigue la hora:** jazz tranquilo de noche, con piano eléctrico, contrabajo y escobillas, y melodías alegres de ocarina durante el día. Cuando la paloma sube por encima de los tejados, flautas, oboe y trompa llevan a una canción propia para volar: mayor de día y menor de noche.
- **Rondas y túneles:** 37 km de vías bajo tierra, y calles sin baches.
- **Más ciudad:** 3 865 casas y 110 iglesias que faltaban, la Carretera de les Aigües y las líneas de tranvía T1 a T6.
- **Gente con vida propia:** cada persona tiene nombre, edad, trabajo y un plan para el día. Síguelas con `F`, incluso dentro del metro.
- **Gente que sabe adónde va:** camina por la acera, dobla las esquinas sin rozar las paredes, mira el teléfono o llama, y en el metro sube y baja por las puertas.
- **Paloma con carácter:** elige el rumbo con el ratón, pliega las alas para caer en picado a 165 km/h y remonta a ras de suelo. La gente se agacha, te espanta con la mano y se queja si pasas rozándola, y te esquiva cuando andas entre sus pies.
- **Modales de calle:** la gente se hace sitio al cruzarse y gira los hombros, saluda a sus conocidos, sube y baja las escaleras peldaño a peldaño y abre el paraguas cuando llueve. Si chocas con alguien, os tambaleáis los dos y alguien pide perdón.
- **Conductores distintos** en cada bici y moto, y tu personaje cuando subes tú. Las motos se inclinan en las curvas y, si chocas, sales disparado.
- **Autobuses con cabeza:** paran en los semáforos, hacen cola y no atraviesan a nadie, y aun así llegan a su hora.
- **Física de cuerpos:** la gente cae, rueda y se levanta, y sillas, papeleras y señales salen volando.
- **Actividades para jugar:** subir un castell, bailar sardanas, petanca, tocar el violín, ronda de tapas y un álbum de quince fotos.
- **Una hora libre:** diez cosas que la gente hace de verdad en Barcelona, cada una en su sitio y a su hora.
- **Proezas:** saltos en paracaídas, penaltis en el Camp Nou, el golpe al banco y repartir comida en moto.
- **Detalles que dan vida:** animales, balcones, palmeras que se mecen con el viento, paraguas, hojas, luna y oficios que aún se anuncian por la calle.
- **Sonido nuevo:** voces con entonación, pasos según el suelo, radio y una música que sigue lo que haces.
- **Sonido en 3D:** cada cosa se oye desde donde está, también arriba y detrás, y las casas tapan y devuelven el sonido ([Steam Audio](https://valvesoftware.github.io/steam-audio/)). La música, la radio y tu bici quedan como siempre. Mejor con auriculares.
- **Menú y opciones:** al abrir el juego sale un menú sobre la ciudad, con gráficos, sonido, controles e idioma. `Esc` lo vuelve a abrir.
- **Escalado para todas las gráficas:** la ciudad se dibuja más pequeña y se amplía a partir de varias imágenes, como hacen DLSS o FSR, pero con cualquier gráfica. En Windows también puedes usar [DLSS, FSR o XeSS](volta-rs/upscalers/README.md), con los ficheros de un juego que ya tengas.
- **Tres idiomas:** catalán, castellano e inglés, con `I`.

## Instálalo y juega

Necesitas [Node](https://nodejs.org) 22.12 o posterior, [Rust](https://rustup.rs) y unos cuantos GB de disco. En Linux, también las cabeceras de ALSA (`alsa-lib-devel` en Fedora, `libasound2-dev` en Debian y Ubuntu).

### Windows

Descarga el repositorio con `git clone https://github.com/pol5656/volta-enhanced` y haz doble clic en [`run.bat`](run.bat). Cada vez descarga la última versión (si tienes Git), prepara lo que haya cambiado, compila el juego y lo abre. Si falta algún programa, te dice cuál es y cómo instalarlo; si un paso falla, se detiene y te enseña el error. Sus mensajes están en catalán. Lo que añadas detrás va al juego: `run.bat --time night`.

Necesitas lo que dice el párrafo de arriba y las herramientas de C++ de Visual Studio. La primera vez tarda un buen rato.

### Linux, macOS o a mano

```sh
git clone https://github.com/pol5656/volta-enhanced && cd volta-enhanced
npm ci
git clone https://github.com/jcllobet/volta ../volta-original && (cd ../volta-original && git checkout 66a9fe82 && npm ci)
VOLTA_JS=../volta-original node volta-rs/bake/bake.mjs
cargo run --release --manifest-path volta-rs/Cargo.toml
```

El tercer paso descarga el juego original: algunos interiores y edificios salen de su código y no están en este repositorio. Solo se lee. El cuarto convierte los modelos y ocupa unos 1 GB; solo hay que repetirlo si cambian. En PowerShell, el cuarto paso es `$env:VOLTA_JS="../volta-original"; node volta-rs/bake/bake.mjs`.

## Controles

| | |
| --- | --- |
| W A S D | ir en bici, caminar, conducir |
| `E` | lo que diga la línea de abajo: subir, entrar, hablar, comprar |
| `Shift`, `Espacio` | correr, saltar (freno de mano en el coche) |
| `Z`, `Tab` | bajar de la bici, volar como paloma |
| Como paloma | ratón o `A` `D` giran, `W` aletea, `Espacio` sube, `Shift` cae en picado, `S` frena y aterriza, `E` o clic suelta un regalo |
| `V`, ratón | cambiar de vista, mirar alrededor |
| `T` `,` `.` `G` `U` | mover la hora, pasar de día, volver a la hora real |
| `K`, `L` | tiempo (lluvia, tormenta, nieve en invierno, seco), calidad de la luz |
| `O`, `F4` | volumen, sonido para auriculares o altavoces |
| `9` | la estación siguiente |
| `M`, `J` | mapa, diario con actividades y misiones |
| `F`, `P` | seguir a alguien, cámara de fotos |
| Clic derecho | mantenlo pulsado para mirar atrás |
| `Esc` | el menú, con las opciones |
| `I`, `F1` | idioma, ayuda |

## Qué falta

No se puede jugar con otras personas, y las entrevistas de trabajo están solo en inglés. Del original aún faltan el mirador Talaia, los coches deportivos, las persecuciones de policía y las motos de agua.

## Cómo es por dentro

- [`volta-rs/`](volta-rs/README.md): el juego, y la guía técnica (en inglés).
- `volta-rs/bake/`: convierte los modelos y los datos para el juego.
- `public/`: datos de la ciudad, texturas, música y sonidos.
- `src/`: del juego original solo quedan los modelos y el código que usa el bake.

Para traer novedades del original, actualiza la copia de `../volta-original` y vuelve a hacer el bake. Esta versión se ha probado con el commit [`66a9fe82`](https://github.com/jcllobet/volta/commit/66a9fe824dafe3325cd4a6dfb3d0fbe340c4aa12).

## Créditos y licencia

**Volta Enhanced existe gracias a [Volta](https://github.com/jcllobet/volta/), de jcllobet y las personas que han contribuido.** De ahí vienen la idea, los modelos, los datos preparados de la ciudad y buena parte de los contenidos. Puedes jugar al original en el navegador: [tourbarcelona.live](https://tourbarcelona.live/). Volta, a su vez, nació como un fork de [Boris Bikes](https://github.com/terminum-labs/boris-bikes).

El código se publica con la [licencia MIT](LICENSE) del original. Los datos de calles, vías, túneles y árboles incluyen © colaboradores de OpenStreetMap (ODbL), en parte a través de Overture Maps. Horarios de Rodalies: Renfe Operadora ([data.renfe.com](https://data.renfe.com), CC BY 4.0), adaptados. Especies de los árboles de los parques: Ajuntament de Barcelona ([Open Data BCN](https://opendata-ajuntament.barcelona.cat), CC BY 4.0), adaptadas. Modelos, texturas, música y letras tienen sus propias licencias: [`public/licences.txt`](public/licences.txt), [`src/credits/`](src/credits) y [`docs/licences/`](docs/licences).

Los partidos y las escenas del juego son inventados. El proyecto no tiene ningún vínculo con las empresas, clubes o instituciones que aparecen.
