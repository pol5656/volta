# Volta Enhanced

**Català** · [Castellano](README.es.md) · [English](README.en.md)

**Barcelona sencera, oberta i viva, en un joc natiu fet amb Rust.** Agafa un Bicing, baixa les escales del metro, compra una rosa per Sant Jordi o vola-hi per sobre fet un colom.

![La plaça de Catalunya i l’Eixample des de l’aire, a última hora de la tarda, amb Collserola al fons](docs/fotos/ciutat.webp)

Volta Enhanced és un port a Rust de [Volta](https://github.com/jcllobet/volta/), el joc de navegador de jcllobet, amb moltes millores noves. Dibuixa amb wgpu (Vulkan, Metal o DirectX 12), sense navegador, i traça la llum amb raigs en qualsevol targeta gràfica, encara que no tingui circuits per fer-ho.

## Una ciutat que segueix el calendari

El joc sap quin dia i quina hora és a Barcelona, i la ciutat canvia amb ells. Pots avançar el temps i triar el dia que vulguis.

<table>
<tr>
<td width="33%" valign="top"><img src="docs/fotos/sant-jordi.webp" alt="Sant Jordi. Parades de roses per tota la ciutat, amb gent que ven, que tria i que passeja amb una rosa."><br><strong>Sant Jordi.</strong> Parades de roses per tota la ciutat, amb gent que ven, que tria i que passeja amb una rosa.</td>
<td width="33%" valign="top"><img src="docs/fotos/llibreria.webp" alt="Llibres al carrer. El 23 d’abril les llibreries treuen taula a la porta."><br><strong>Llibres al carrer.</strong> El 23 d’abril les llibreries treuen taula a la porta.</td>
<td width="33%" valign="top"><img src="docs/fotos/sant-joan.webp" alt="Sant Joan. La foguera a la platja de la Barceloneta."><br><strong>Sant Joan.</strong> La foguera a la platja de la Barceloneta.</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/fotos/concert.webp" alt="La Mercè. Concert a la plaça Reial, amb banda i escenari."><br><strong>La Mercè.</strong> Concert a la plaça Reial, amb banda i escenari.</td>
<td width="33%" valign="top"><img src="docs/fotos/reis.webp" alt="La nit de Reis. Ses Majestats saluden a la plaça de Sant Jaume."><br><strong>La nit de Reis.</strong> Ses Majestats saluden a la plaça de Sant Jaume.</td>
<td width="33%" valign="top"><img src="docs/fotos/castellers.webp" alt="Castellers. Mira com pugen, o fes tu d’enxaneta."><br><strong>Castellers.</strong> Mira com pugen, o fes tu d’enxaneta.</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/fotos/sardana.webp" alt="Sardanes davant de la Catedral: dona les mans i compta."><br><strong>Sardanes</strong> davant de la Catedral: dona les mans i compta.</td>
<td width="33%" valign="top"><img src="docs/fotos/beatbox.webp" alt="Rap i beatbox al carrer; altres hores, violí."><br><strong>Rap i beatbox</strong> al carrer; altres hores, violí.</td>
<td width="33%" valign="top"><img src="docs/fotos/skaters.webp" alt="Skaters al MACBA, amb salts i qui se’ls mira."><br><strong>Skaters al MACBA</strong>, amb salts i qui se’ls mira.</td>
</tr>
</table>

També hi ha correfoc, gegants, els Tres Tombs, les castanyeres, la fira de Santa Llúcia, el raïm de Cap d’Any, petanca, swing, casaments i Canaletes quan guanya el Barça.

Del 22 de novembre a la nit de Reis s’encenen els **llums de Nadal**: cada barri té els seus, a passeig de Gràcia hi ha arcs amb estrelles i papallones, a la plaça de Catalunya un arbre de llum on es pot entrar, i als balcons cadascú hi posa el que vol. Del 10 al 23 de juny hi ha **casetes de petards** on el districte les sol autoritzar, i la nit de Sant Joan tothom en tira: amb `E` en compres i els encens.

## Una hora lliure

<table>
<tr>
<td width="33%" valign="top"><img src="docs/fotos/barques.webp" alt="Barques a la Ciutadella. Un rem amb cada mà, i mitja hora per fer la volta al llac."><br><strong>Barques a la Ciutadella.</strong> Un rem amb cada mà, i mitja hora per fer la volta al llac.</td>
<td width="33%" valign="top"><img src="docs/fotos/tres-tombs.webp" alt="Els Tres Tombs. Cavalls a la plaça de Catalunya, un dissabte de gener."><br><strong>Els Tres Tombs.</strong> Cavalls a la plaça de Catalunya, un dissabte de gener.</td>
<td width="33%" valign="top"><img src="docs/fotos/cinema.webp" alt="Cinema a la fresca. Una pel·lícula muda al castell de Montjuïc, i tres preguntes."><br><strong>Cinema a la fresca.</strong> Una pel·lícula muda al castell de Montjuïc, i tres preguntes.</td>
</tr>
</table>

Amb `J`, *Una hora lliure*, tens la llista amb els horaris i el camí. També hi ha vòlei platja a Sant Sebastià, el túnel d’escalada de la Foixarda, la patinada dels divendres, els colors de la Font Màgica, els cromos de Sant Antoni, la subhasta dels Encants, ping-pong i el laberint d’Horta. Tot comença amb `E`.

Els llocs i els dies són els de la ciutat; algunes hores són aproximades. Mira l’horari oficial abans d’anar-hi de debò: el laberint, per exemple, es replanta fins al 2027.

## Els detalls petits

<table>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/gos.webp" alt="Gossos i gats. Gossos amb la corretja, i gats arran de paret. Acosta-t’hi a poc a poc i acarona’ls amb E."><br><strong>Gossos i gats.</strong> Gossos amb la corretja, i gats arran de paret. Acosta-t’hi a poc a poc i acarona’ls amb <code>E</code>.</td>
<td width="50%" valign="top"><img src="docs/fotos/balcons.webp" alt="Balcons amb vida. Roba estesa que es mou amb el vent, geranis i veïns que surten a mirar el carrer."><br><strong>Balcons amb vida.</strong> Roba estesa que es mou amb el vent, geranis i veïns que surten a mirar el carrer.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/paraigues.webp" alt="Quan plou. S’obren els paraigües, les gotes fan anells als bassals i els fanals queden envoltats de llum."><br><strong>Quan plou.</strong> S’obren els paraigües, les gotes fan anells als bassals i els fanals queden envoltats de llum.</td>
<td width="50%" valign="top"><img src="docs/fotos/lluna.webp" alt="La lluna de debò. És on toca i amb la fase que toca, i il·lumina el mar i els carrers."><br><strong>La lluna de debò.</strong> És on toca i amb la fase que toca, i il·lumina el mar i els carrers.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/mati.webp" alt="Matí a la Rambla. El sol passa entre les fulles i les façanes queden a l’ombra fresca."><br><strong>Matí a la Rambla.</strong> El sol passa entre les fulles i les façanes queden a l’ombra fresca.</td>
<td width="50%" valign="top"><img src="docs/fotos/migdia.webp" alt="Migdia a la Barceloneta. Sol fort, ombres que s’estoven amb la distància i núvols amb volum."><br><strong>Migdia a la Barceloneta.</strong> Sol fort, ombres que s’estoven amb la distància i núvols amb volum.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/rambla.webp" alt="Nit a la Rambla. Els fanals il·luminen el terra i les façanes, i la llum rebota sota els plàtans."><br><strong>Nit a la Rambla.</strong> Els fanals il·luminen el terra i les façanes, i la llum rebota sota els plàtans.</td>
<td width="50%" valign="top"><img src="docs/fotos/pluja.webp" alt="Pluja i nit, amb reflexos a l’asfalt."><br><strong>Pluja i nit</strong>, amb reflexos a l’asfalt.</td>
</tr>
</table>

També hi ha falciots que xisclen al vespre d’abril a agost, gavines, cotorres, fulles i flors de xicranda que cauen, cigales i grills a l’estiu, el butaner, l’esmolador i el soroll de plats a l’hora de dinar.

## Mou-te com vulguis

<table>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/metro.webp" alt="Metro, Rodalies, FGC, tram i bus amb els horaris de les companyies. Baixa a peu o amb ascensor fins a l’andana i puja al tren, sense pantalles de càrrega."><br><strong>Metro, Rodalies, FGC, tram i bus</strong> amb els horaris de les companyies. Baixa a peu o amb ascensor fins a l’andana i puja al tren, sense pantalles de càrrega.</td>
<td width="50%" valign="top"><img src="docs/fotos/andana.webp" alt="A l’andana, la gent deixa baixar qui arriba, entra per la porta i busca lloc."><br><strong>A l’andana,</strong> la gent deixa baixar qui arriba, entra per la porta i busca lloc.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/rodalies.webp" alt="Rodalies per les seves vies i amb els horaris de Renfe, també a cel obert."><br><strong>Rodalies</strong> per les seves vies i amb els horaris de Renfe, també a cel obert.</td>
<td width="50%" valign="top"><img src="docs/fotos/moto.webp" alt="Motos que s’inclinen als revolts. Si xoques, surts disparat."><br><strong>Motos</strong> que s’inclinen als revolts. Si xoques, surts disparat.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/cotxe.webp" alt="Cotxes i barques per conduir, amb ràdio."><br><strong>Cotxes i barques</strong> per conduir, amb ràdio.</td>
<td width="50%" valign="top"><img src="docs/fotos/teleferic.webp" alt="El telefèric del port, amb la ciutat als peus."><br><strong>El telefèric del port</strong>, amb la ciutat als peus.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/colom.webp" alt="Colom. Prem Tab i vola: des de dalt es veuen les línies de metro i els seus trens."><br><strong>Colom.</strong> Prem <code>Tab</code> i vola: des de dalt es veuen les línies de metro i els seus trens.</td>
<td width="50%" valign="top"><img src="docs/fotos/xoc.webp" alt="Xocs amb física. Conductor i vehicle cauen, i després la gent s’aixeca."><br><strong>Xocs amb física.</strong> Conductor i vehicle cauen, i després la gent s’aixeca.</td>
</tr>
</table>

## Entra i mira

<table>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/sagrada-familia.webp" alt="La Sagrada Família per dins, i molts altres edificis amb els seus horaris."><br><strong>La Sagrada Família per dins</strong>, i molts altres edificis amb els seus horaris.</td>
<td width="50%" valign="top"><img src="docs/fotos/sala.webp" alt="Una sala de concerts plena un dissabte a la nit."><br><strong>Una sala de concerts</strong> plena un dissabte a la nit.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/parc.webp" alt="Parcs amb xicrandes i gespa, i 14 821 arbres afegits d’OpenStreetMap."><br><strong>Parcs amb xicrandes</strong> i gespa, i 14 821 arbres afegits d’OpenStreetMap.</td>
<td width="50%" valign="top"><img src="docs/fotos/mapa.webp" alt="El mapa marca el camí, el metro, els encàrrecs i què passa ara."><br><strong>El mapa</strong> marca el camí, el metro, els encàrrecs i què passa ara.</td>
</tr>
</table>

## Cel, mar i tempesta

Els núvols tenen volum i ombra, l’aigua onades de moltes mides, i de tant en tant cau un xàfec. Els llamps només venen amb algunes tempestes, i el tro arriba més tard com més lluny han caigut.

<table>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/nuvols.webp" alt="Per sobre dels núvols. El colom hi puja i els travessa."><br><strong>Per sobre dels núvols.</strong> El colom hi puja i els travessa.</td>
<td width="50%" valign="top"><img src="docs/fotos/llamp.webp" alt="Tempesta a la Barceloneta. Fes-la venir amb K."><br><strong>Tempesta a la Barceloneta.</strong> Fes-la venir amb <code>K</code>.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/port.webp" alt="El port al capvespre. Iots amarrats i gent que passeja abans de sopar."><br><strong>El port al capvespre.</strong> Iots amarrats i gent que passeja abans de sopar.</td>
<td width="50%" valign="top"><img src="docs/fotos/estornells.webp" alt="Estornells sobre els llums de Nadal, els vespres d’hivern."><br><strong>Estornells sobre els llums de Nadal,</strong> els vespres d’hivern.</td>
</tr>
</table>

## Les quatre estacions

La ciutat canvia amb la data: cada espècie d’arbre brota, floreix, es torna rossa i es despulla quan toca, la gent es vesteix pel temps que fa i la música toca les mateixes cançons d’una altra manera. Prem `9` per passar a l’estació següent.

<table>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/primavera.webp" alt="Primavera. Fulles tendres, flors, borrissol dels plàtans, papallones i merles. La banda sona com una cobla."><br><strong>Primavera.</strong> Fulles tendres, flors, borrissol dels plàtans, papallones i merles. La banda sona com una cobla.</td>
<td width="50%" valign="top"><img src="docs/fotos/estiu.webp" alt="Estiu. Ombra espessa, màniga curta, barrets de palla i para-sols a la platja. Rumba de dia i bossa nova de nit."><br><strong>Estiu.</strong> Ombra espessa, màniga curta, barrets de palla i para-sols a la platja. Rumba de dia i bossa nova de nit.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/fotos/tardor.webp" alt="Tardor. Plàtans daurats, fulles per terra i jaquetes. Les cançons passen a menor, amb violoncel i piano."><br><strong>Tardor.</strong> Plàtans daurats, fulles per terra i jaquetes. Les cançons passen a menor, amb violoncel i piano.</td>
<td width="50%" valign="top"><img src="docs/fotos/hivern.webp" alt="Hivern. Branques nues, abrics, bufandes i gorres, llums de Nadal, estols d’estornells al vespre i, amb <code>K</code>, neu. Capsa de música, trompa i cascavells."><br><strong>Hivern.</strong> Branques nues, abrics, bufandes i gorres, llums de Nadal, estols d’estornells al vespre i, amb <code>K</code>, neu. Capsa de música, trompa i cascavells.</td>
</tr>
</table>

## Què hi ha de nou respecte a l’original

- **Quatre estacions:** arbres, llum, temps, roba, carrer i música canvien amb la data; `9` passa a la següent.
- **Plantes de Barcelona:** 76.000 arbres de parcs i zones verdes amb la seva espècie real, rosers a Cervantes, cactus a Costa i Llobera, tamarius a la platja, buguenvíl·lees als murs i flors als escocells. Cada una floreix quan li toca i es mou amb el vent a la seva manera.
- **Programa natiu** en Rust, amb llum traçada, reflexos i ombres dels fanals.
- **Llum traçada amb raigs:** la llum rebota de paret a paret, i cada carrer té la seva ombra i el seu color segons l’hora.
- **Llum de cine:** sol càlid, ombres blavoses que s’estoven amb la distància, núvols amb volum i raigs entre les fulles dels plàtans. Si la targeta gràfica no hi arriba, baixa de nivell sola.
- **Cel viu:** núvols amb volum que el colom pot travessar, i un xàfec de tant en tant. Els llamps i els trons només venen amb algunes tempestes, i el tro arriba més tard com més lluny cau el llamp.
- **Aigua de port i de mar:** onades de moltes mides que es calmen amb la distància, reflexos, i cercles quan plou.
- **Ocells de cada època:** una trentena d’espècies que arriben i marxen quan toca. De març a octubre hi ha orenetes i falciots; a l’hivern, pit-roigs, cotxes fumades, cueretes, estornells i corbs marins; i, de pas, cigonyes, aligots vespers i abellerols. Cadascuna té la seva veu, i la sents des d’on és l’ocell.
- **Coloms de barri:** al centre no s’espanten, s’aparten. Quan un s’enlaira, els altres se n’adonen i el segueixen amb voltes que no es repeteixen; després tornen, baixen a una altra plaça o marxen. Si ets un colom i t’enlaires al seu costat, et segueixen a tu.
- **La senyora dels coloms:** cada dia que no plou, de 12 a 13 h, a la plaça de Catalunya, amb més de dos-cents coloms als peus i gent que s’atura a mirar-ho.
- **Cotorres:** estols que criden entre les palmeres, i nius de branquetes on viuen.
- **Música pròpia que segueix l’hora:** jazz tranquil a la nit, amb piano elèctric, contrabaix i escombretes, i tonades alegres d’ocarina durant el dia. Quan el colom puja per sobre dels terrats, flautes, oboè i trompa porten a una cançó pròpia per volar: major de dia i menor de nit.
- **Rondes i túnels:** 37 km de vies sota terra, i carrers sense bonys.
- **Més ciutat:** 3 865 cases i 110 esglésies que faltaven, la Carretera de les Aigües i les línies de tram T1 a T6.
- **Gent amb vida pròpia:** cadascú té nom, edat, feina i un pla per al dia. Segueix-los amb `F`, fins i tot dins del metro.
- **Gent que sap on va:** camina per la vorera, gira les cantonades sense fregar les parets, mira el telèfon o truca, i al metro puja i baixa per les portes.
- **Colom amb caràcter:** tria el rumb amb el ratolí, plega les ales per caure en picat a 165 km/h i remunta arran de terra. La gent s’ajup, t’espanta amb la mà i es queixa si li passes fregant, i t’esquiva quan camines entre els seus peus.
- **Maneres de carrer:** la gent es fa lloc en creuar-se i gira les espatlles, saluda els coneguts, puja i baixa les escales graó a graó i obre el paraigua quan plou. Si hi xoques, trontolleu tots dos i algú demana perdó.
- **Conductors diferents** a cada bici i moto, i el teu personatge quan hi puges tu. Les motos s’inclinen als revolts i, si xoques, surts disparat.
- **Busos amb seny:** paren als semàfors, fan cua i no travessen ningú, i igualment arriben a l’hora.
- **Física de cossos:** la gent cau, rodola i s’aixeca, i cadires, papereres i senyals surten volant.
- **Activitats per jugar:** fer un castell, ballar sardanes, petanca, tocar el violí, ronda de tapes i un àlbum de quinze fotos.
- **Una hora lliure:** deu coses que la gent fa de debò a Barcelona, cadascuna al seu lloc i a la seva hora.
- **Proeses:** salts en paracaigudes, penals al Camp Nou, el cop al banc i repartir menjar amb moto.
- **Detalls que donen vida:** animals, balcons, palmeres que es gronxen amb el vent, paraigües, fulles, lluna i oficis que encara criden pel carrer.
- **So nou:** veus amb entonació, passes segons el terra, ràdio i una música que segueix el que fas.
- **So en 3D:** cada cosa se sent des d’on és, també a dalt i al darrere, i les cases tapen i retornen el so ([Steam Audio](https://valvesoftware.github.io/steam-audio/)). La música, la ràdio i la teva bici queden com sempre. Millor amb auriculars.
- **Menú i opcions:** en obrir el joc surt un menú sobre la ciutat, amb gràfics, so, controls i idioma. `Esc` el torna a obrir.
- **Escalat per a totes les gràfiques:** la ciutat es dibuixa més petita i s’amplia a partir d’unes quantes imatges, com fan DLSS o FSR, però amb qualsevol gràfica. A Windows també pots fer servir [DLSS, FSR o XeSS](volta-rs/upscalers/README.md), amb els fitxers d’un joc que ja tinguis.
- **Tres llengües:** català, castellà i anglès, amb `I`.

## Instal·la’l i juga

Necessites [Node](https://nodejs.org) 22.12 o posterior, [Rust](https://rustup.rs) i uns quants GB de disc. A Linux, també les capçaleres d’ALSA (`alsa-lib-devel` a Fedora, `libasound2-dev` a Debian i Ubuntu).

### Windows

Baixa el repositori amb `git clone https://github.com/pol5656/volta-enhanced` i fes doble clic a [`run.bat`](run.bat). Cada vegada baixa l’última versió (si tens Git), prepara el que hagi canviat, compila el joc i l’obre. Si falta algun programa, et diu quin és i com instal·lar-lo; si un pas falla, s’atura i t’ensenya l’error. El que hi afegeixis al darrere va al joc: `run.bat --time night`.

Necessites el que diu el paràgraf de sobre i les eines de C++ de Visual Studio. La primera vegada triga una bona estona.

### Linux, macOS o a mà

```sh
git clone https://github.com/pol5656/volta-enhanced && cd volta-enhanced
npm ci
git clone https://github.com/jcllobet/volta ../volta-original && (cd ../volta-original && git checkout 66a9fe82 && npm ci)
VOLTA_JS=../volta-original node volta-rs/bake/bake.mjs
cargo run --release --manifest-path volta-rs/Cargo.toml
```

El tercer pas baixa el joc original: alguns interiors i edificis surten del seu codi i no són en aquest repositori. Només s’hi llegeix. El quart converteix els models i ocupa uns 1 GB; només cal repetir-lo si canvien. A PowerShell, el quart pas és `$env:VOLTA_JS="../volta-original"; node volta-rs/bake/bake.mjs`.

## Controls

| | |
| --- | --- |
| W A S D | anar amb bici, caminar, conduir |
| `E` | el que digui la línia de sota: pujar, entrar, parlar, comprar |
| `Shift`, `Espai` | córrer, saltar (fre de mà al cotxe) |
| `Z`, `Tab` | baixar de la bici, volar fet un colom |
| Fet un colom | ratolí o `A` `D` giren, `W` aleteja, `Espai` puja, `Shift` cau en picat, `S` frena i aterra, `E` o clic deixa un regal |
| `V`, ratolí | canviar de vista, mirar al voltant |
| `T` `,` `.` `G` `U` | moure l’hora, passar de dia, tornar a l’hora real |
| `K`, `L` | temps (pluja, tempesta, neu a l’hivern, sec), qualitat de la llum |
| `O`, `F4` | volum, so per a auriculars o altaveus |
| `9` | l’estació següent |
| `M`, `J` | mapa, diari amb activitats i missions |
| `F`, `P` | seguir algú, càmera de fotos |
| Clic dret | mantén-lo premut per mirar enrere |
| `Esc` | el menú, amb les opcions |
| `I`, `F1` | llengua, ajuda |

## Què falta

No s’hi pot jugar amb altres persones, i les entrevistes de feina són només en anglès. De l’original encara falten el mirador Talaia, els cotxes esportius, les persecucions de policia i les motos d’aigua.

## Com és per dins

- [`volta-rs/`](volta-rs/README.md): el joc, i la guia tècnica (en anglès).
- `volta-rs/bake/`: converteix els models i les dades per al joc.
- `public/`: dades de la ciutat, textures, música i sons.
- `src/`: del joc original només en queden els models i el codi que el bake fa servir.

Per portar novetats de l’original, actualitza la còpia de `../volta-original` i torna a fer el bake. Aquesta versió s’ha provat amb el commit [`66a9fe82`](https://github.com/jcllobet/volta/commit/66a9fe824dafe3325cd4a6dfb3d0fbe340c4aa12).

## Crèdits i llicència

**Volta Enhanced existeix gràcies a [Volta](https://github.com/jcllobet/volta/), de jcllobet i les persones que hi han contribuït.** D’allà vénen la idea, els models, les dades preparades de la ciutat i bona part dels continguts. Pots jugar l’original al navegador: [tourbarcelona.live](https://tourbarcelona.live/). Volta, al seu torn, va néixer com un fork de [Boris Bikes](https://github.com/terminum-labs/boris-bikes).

El codi es publica amb la [llicència MIT](LICENSE) de l’original. Les dades de carrers, vies, túnels i arbres inclouen © col·laboradors d’OpenStreetMap (ODbL), en part a través d’Overture Maps. Horaris de Rodalies: Renfe Operadora ([data.renfe.com](https://data.renfe.com), CC BY 4.0), adaptats. Espècies dels arbres dels parcs: Ajuntament de Barcelona ([Open Data BCN](https://opendata-ajuntament.barcelona.cat), CC BY 4.0), adaptades. Models, textures, música i lletres tenen les seves pròpies llicències: [`public/licences.txt`](public/licences.txt), [`src/credits/`](src/credits) i [`docs/licences/`](docs/licences).

Els partits i les escenes del joc són inventats. El projecte no té cap vincle amb les empreses, clubs o institucions que hi surten.
