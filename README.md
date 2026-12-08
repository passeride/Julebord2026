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

Gjesten ruller fra velkomst til sted, kalender og svar. Ved ja til både oppmøte og matbidrag kan gjesten trykke på globusen. Invitasjonslenken bestemmer trekningen, og «Lagre svar» registrerer retten i gjestelisten. Utvalget består av tradisjonelle juleretter fra elleve land. Globusen bruker lokale kystlinjer fra [Natural Earth](https://www.naturalearthdata.com/) og fungerer uten kartnøkkel. Ved redusert bevegelse vises landingen med en gang.

Etter at gjesten har svart, kan de bruke kamera eller velge en lokal bildefil til juleportrettet. Bildet deles først etter forhåndsvisning og eget samtykke. Andre inviterte til samme arrangement som har svart, kan se det på programsiden. Gjesten kan fjerne sitt bilde der. Portrettet lagres i SQLite, og slettes sammen med invitasjonen. Kamera og mobilsensorer krever vanligvis HTTPS i nettleseren.

## Verifisering

Med appen i gang kan du kjøre `ADMIN_PASSWORD='ditt passord' python3 tests/smoke.py` mot localhost:8080. Testen oppretter et eget arrangement og en testgjest.

## Endre rettbiblioteket

Rettene ligger i `data/dishes.json`. Kategorien er `small`, `main` eller `dessert`. Gi hver ny rett en unik `id`, og behold eksisterende ID-er så gjestenes lagrede rett fortsatt kan slås opp.

Etter den første oppdateringen til dette oppsettet kan du endre JSON-filen på serveren og kjøre `docker compose restart web`. Appen leser rettene ved oppstart, og Compose monterer katalogen direkte inn i containeren.
