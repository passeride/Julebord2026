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

## Verifisering

Med appen i gang kan du kjøre `ADMIN_PASSWORD='ditt passord' python3 tests/smoke.py` mot localhost:8080. Testen oppretter et eget arrangement og en testgjest.
