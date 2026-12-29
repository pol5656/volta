# Música dinámica de Volta

Guarda tus pistas en `public/music/` y reinicia `python3 tools/dev.py` para que se detecten al compilar. Puedes usar MP3, OGG o WAV. Si hay varias versiones con el mismo nombre se elige la primera en ese orden. Usa bucles con niveles similares y sin silencios al principio ni al final. Los archivos de esta carpeta se incluyen en la web al compilar, así que guarda allí solo las versiones que quieras distribuir.

| Nombre de ejemplo | Cuándo suena |
| --- | --- |
| `chase.mp3` | Huida de un ladrón, búsqueda policial o persecución en coche |
| `party.mp3` | A menos de 65 m del encuentro de viernes en la Plaça Reial o de sábado en la Plaça del Sol de Gràcia, de 21 h a 3 h |
| `tension.mp3` | Al acechar un ladrón, con el antifaz puesto o en una zona elegida |
| `jazz.mp3` | De 21 h a 7 h |
| `day.mp3` | Durante el día y como alternativa si faltan las demás |
| `beat.mp3` | Reemplaza la base del rapero. Puede incluir voz. Sus gestos siguen 96 BPM |
| `violin.mp3` | Reemplaza el solo de violín |

El juego escoge la primera pista de fondo disponible según el orden de la tabla. Hace un fundido rápido al comenzar una persecución y uno más lento al salir. Los dos últimos archivos son actuaciones locales. Se escuchan al acercarse y bajan el volumen de la música de fondo. El volumen general controla toda la mezcla.

Para definir zonas de tensión edita [zones.json](../public/music/zones.json). Cada entrada lleva latitud, longitud y radio en metros. Por ejemplo, para probar un círculo de 80 m en la Plaça de Catalunya usa `[[41.38701, 2.17004, 80]]`. El valor inicial `[]` deja la tensión ligada a lo que sucede durante la partida.

## Agenda

Las horas siguen el reloj de Barcelona del juego. A las 04 h empieza el siguiente día de servicio. Los dos artistas se turnan cada dos horas entre la calle y el metro de 09 a 23 h. El dúo de corredores sale por el Port Vell de 06 a 10 h. El vóley empieza a las 16 h entre semana y a las 09 h el fin de semana, y acaba a las 20 h. La lluvia cancela estas actividades al aire libre y vacía las terrazas.

Los destinos cambian a las 14 h. Puedes modificar los horarios y las coordenadas en [week.js](../src/people/week.js). La simulación activa solo los grupos cercanos. Al cambiar de destino reaparecen allí cuando el jugador se acerca.
