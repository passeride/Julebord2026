# Julebord2026

Rust-app for personlige julebordinvitasjoner. Admin oppretter et arrangement med dato, program og inntil fem valgfrie spørsmål. Hver gjest får sin egen lenke og kan endre svaret ved å åpne den igjen.

## Kjør med Docker Compose

Kjør i prosjektmappen:

```sh
cp .env.example .env
```

Sett ADMIN_PASSWORD i .env til et langt, unikt passord (minst 16 tegn). Sett PUBLIC_URL til adressen gjestene skal bruke, uten sti. For lokal testing er standarden http://localhost:8080.

```sh
docker compose up -d --build
```

Åpne http://localhost:8080/admin og logg inn med brukernavnet **admin** og passordet ditt. Opprett et julebord og fyll inn gjestens navn under **Ny invitasjon**. Kopier lenken og send den til gjesten. Den som har lenken kan lese og endre dette svaret.

For tilgang utenfra, bruk en HTTPS-reverseproxy foran port 8080 og sett PUBLIC_URL til den eksterne HTTPS-adressen før oppstart. Compose binder porten til loopback som standard. Gjestene trenger ingen konto. Tilgjengelighet, mathensyn og tilleggssvar vises i admin.

SQLite-databasen ligger i Compose-volumet julebord_data under /data. Vanlig `docker compose down` beholder data. Programmet migrerer databasen ved oppstart. For sikkerhetskopi kan du stoppe appen og kopiere hele /data.

## HTTPS med Nginx og Let’s Encrypt

Pek domenets A-post og eventuell AAAA-post til serveren. Åpne TCP 80 og 443 i brannmuren og videresend begge portene i ruteren hvis serveren står bak NAT. La port 80 være åpen for sertifikatfornyelse. Portene må være ledige på Docker-verten.

Etter at du har satt ADMIN_PASSWORD i .env, kjør fra prosjektmappen på Linux med Docker Compose, Bash og curl:

```sh
./scripts/setup-proxy.sh julebord.dittdomene.no deg@dittdomene.no
```

Bruk ditt eget domene og e-postadresse. Skriptet godtar Let's Encrypts bruksvilkår, starter appen og Nginx, henter sertifikatet og tester HTTPS lokalt. Ved suksess lagres HTTPS-adressen i .env slik at nye invitasjonslenker får riktig domene. Du kan kjøre kommandoen på nytt etter å ha rettet DNS eller portvideresending.

Nginx sender trafikken til `web:8080` på Compose-nettet. Certbot sjekker fornyelse hver 12. time, og Nginx laster endrede sertifikater på nytt. Sertifikater og kontonøkler ligger i volumet `certificates`. Bruk begge Compose-filene når du administrerer installasjonen:

```sh
docker compose -f compose.yaml -f compose.https.yaml ps
docker compose -f compose.yaml -f compose.https.yaml run --rm --entrypoint certbot certbot renew --dry-run
```

## Adresse og kart

Legg inn gateadresse, postnummer og sted når du oppretter julebordet, eller oppdater adressen under arrangementet. Alle personlige lenker viser den nye adressen. Kalenderen bruker mandag som første ukedag.

Som standard vises et gatekart fra OpenStreetMap uten konto, API-nøkkel eller betalingskort. Når stedsdelen nærmer seg skjermen, søker nettleseren etter arrangementsadressen i Kartverkets åpne norske adresseregister. Ved ett treff vises en markør. Ved flere treff eller nettfeil kan gjesten åpne adressen i OpenStreetMap. Bruk gateadresse med husnummer, postnummer og poststed for best treff.

Et valgfritt satellittkart fra Google kan vises øverst på invitasjonen. Aktiver Maps Static API med fakturering, begrens nettlesernøkkelen til nettstedets domene og Maps Static API, og sett `MAPS_STATIC_API_KEY` i .env. Kjør `docker compose up -d web` etterpå. Når kartet er aktivt, sender nettleseren arrangementsadressen til Google for å hente bildet.

## Den interaktive invitasjonen

Gjesten ruller fra velkomst til sted, kalender og svar. Ved ja til både oppmøte og matbidrag kan gjesten trykke på globusen. Invitasjonslenken bestemmer trekningen, og «Lagre svar» registrerer retten i gjestelisten. Trekningen bruker oppskriftene som er merket for julebord i Mealie. Globusen bruker lokale kystlinjer fra [Natural Earth](https://www.naturalearthdata.com/) og fungerer uten kartnøkkel. Ved redusert bevegelse vises landingen med en gang.

Etter at gjesten har svart, kan de bruke kamera eller velge en lokal bildefil til juleportrettet. Bildet deles først etter forhåndsvisning og eget samtykke. Andre inviterte til samme arrangement som har svart, kan se det på programsiden. Gjesten kan fjerne sitt bilde der. Portrettet lagres i SQLite, og slettes sammen med invitasjonen. Kamera og mobilsensorer krever vanligvis HTTPS i nettleseren.

## Verifisering

Med appen i gang kan du kjøre `ADMIN_PASSWORD='ditt passord' python3 tests/smoke.py` mot localhost:8080. Testen oppretter et eget arrangement og en testgjest.

## Mealie på skygut

Mealie kjører ved siden av Julebord med en egen SQLite-database i volumet `mealie_data`. Pek DNS for `oppskrifter.xn--langy-yua.com` til samme server som Julebord. Start Mealie og oppdater Julebord. Skriptet tar vare på gamle valg ved å hente det forrige rettbiblioteket fra Git-historikken én gang:

```sh
./scripts/start-mealie.sh
```

Fullfør førstegangsoppsettet lokalt før du gjør tjenesten offentlig. Fra egen maskin kan du åpne `http://localhost:8081` via denne SSH-tunnelen:

```sh
ssh -N -L 8081:127.0.0.1:8081 bruker@skygut
```

Bytt Mealie-installasjonens eventuelle standardpassord. På Debian/Ubuntu med eksisterende Nginx som systemtjeneste kan du så installere den medfølgende konfigurasjonen og utstede sertifikatet:

```sh
sudo install -m 0644 deploy/mealie/nginx.conf /etc/nginx/sites-available/mealie
sudo ln -s /etc/nginx/sites-available/mealie /etc/nginx/sites-enabled/mealie
sudo nginx -t && sudo systemctl reload nginx
sudo certbot --nginx -d oppskrifter.xn--langy-yua.com --redirect
```

Logg inn på [oppskrifter.langøy.com](https://oppskrifter.xn--langy-yua.com) og opprett et API-token for katalogoppdatering og sett `MEALIE_API_TOKEN` i `.env`. `MEALIE_GROUP` er gruppens URL-navn i Mealie, for eksempel `home` hvis URL-en inneholder `/g/home/`.

### Bevar API-token ved omstart

Mealie lagrer signeringsnøklene i datavolumet. Ved oppstart tar Compose-oppsettet også vare på dem i den lokale mappen `.mealie-secrets/`. Ved første oppstart kopieres de eksisterende nøklene fra datavolumet, hvis de finnes. Ved senere oppstart gjenopprettes eventuelle manglende nøkkelfiler fra kopien. Hvis kopien og datavolumet inneholder ulike nøkler, stopper oppstarten med en melding i loggen.

Ta sikkerhetskopi av både `mealie_data` og `.mealie-secrets/`, og oppbevar begge privat. API-token utstedt med en signeringsnøkkel som allerede er gått tapt må erstattes.

### Velg juleretter i Mealie

Gi oppskriften følgende metadata i Mealie:

- Taggen **Jul** eller **Julebord**.
- Nøyaktig én av **Smårett**, **Hovedrett** og **Dessert**, som kategori eller tagg.
- Én landtagg som **Land: NO**. Bruk en ISO-landkode som `NO`, `IT` eller `JP`.

Julebord leser Mealie omtrent hvert minutt og oppdaterer admin og globus uten omstart. Mealie-oppskrifter får delingslenker som kan åpnes uten konto. Valgene kan filtreres på land i rettbiblioteket og gjennom Einart. Ved nedetid i Mealie beholder Julebord forrige katalog. Retter som mister julemerkingen går ut av trekningen, og gjester som allerede har fått dem kan fortsatt se dem.

Oppskrifter som ble importert tidligere, kan merkes direkte i Mealie. Det lokale arkivet brukes for å slå opp eldre trekninger. Det deltar ikke i nye trekninger. Ta med `data/mealie-catalogue.json` og `data/mealie-legacy.json` ved backup.

### Merk oppskriftene fra den eksisterende juleeksporten

Skriptet oppdaterer tagger på de 40 oppskriftene i den opprinnelige Mealie-eksporten. Det sjekker oppskriftens ID og kildelenke før oppdatering, og ber om et Mealie API-token med tilgang til å redigere oppskrifter og opprette tagger.

```sh
python3 scripts/merk-mealie-oppskrifter.py
python3 scripts/merk-mealie-oppskrifter.py --apply
```

Første kommando viser planlagte endringer. Andre kommando lagrer dem i Mealie. Ufullstendige importer får «Mangler oppskrift» og holdes utenfor trekningen. På skygut kan du legge til `--url http://127.0.0.1:8081` for å kontakte Mealie direkte.

### Einart via MCP

Opprett et eget Mealie-token til MCP og sett `MEALIE_MCP_API_TOKEN` i `.env`. Sett også `MEALIE_MCP_KEY` til en egen nøkkel, for eksempel fra `openssl rand -hex 32`.

```sh
docker compose -f compose.yaml -f compose.mealie.yaml up -d --build mealie-mcp
```

I Einart legger du inn en MCP-server med **Streamable HTTP**, URL `http://127.0.0.1:8082/mcp` og header `Authorization: Bearer <MEALIE_MCP_KEY>`. URL-en gjelder for Einart som kjører på skygut direkte. Fra en annen maskin kan du opprette en SSH-tunnel og bruke samme lokale URL:

```sh
ssh -N -L 8082:127.0.0.1:8082 bruker@skygut
```

Hvis Einart kjører i en container, koble den til samme Docker-nettverk og bruk `http://mealie-mcp:8000/mcp` med samme header. MCP tilbyr `search_recipes`, `search_christmas_recipes` med valgfri landkode, og `get_recipe`. Oppretting og endring skjer i Mealie.

Landnavn og koordinater er et utdrag fra [mledoze/countries](https://github.com/mledoze/countries), tilgjengelig under [ODbL](deploy/mealie/countries.LICENSE).
