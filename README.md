# Debata oksfordzka

Zegar i prowadzenie debaty oksfordzkiej: ekran dla publiczności (projektor), panel marszałka i karty sędziów. Jeden plik wykonywalny, działa w sieci lokalnej bez internetu. Czcionka Geist (OFL) jest wbudowana.

## Budowanie

```sh
cd web && bun install && bun run build
cd ../server && cargo build --release
```

Wynik: `server/target/release/debata`. Frontend jest wbudowany w plik, katalog `web/` nie jest potrzebny do uruchomienia.

## Uruchomienie

```sh
./debata
```

Serwer wypisuje swój adres. Na stronie głównej przycisk **Stwórz debatę** zakłada nową debatę, a jej twórca zostaje administratorem. Ekran publiczności otwórz na komputerze podłączonym do projektora (klawisz `F` to pełny ekran, kliknięcie włącza dzwonek).

## Dostęp

Każda debata ma własny adres `#/d/<ID>/panel` (panel) i `#/d/<ID>/ekran` (ekran publiczności). Ekran jest publiczny, nie pokazuje kart sędziów.

- **Administrator** (twórca) ma pełny panel. W zakładce Zaproszenia kopiuje swój link (z kluczem, nie udostępniaj go), link ekranu i tworzy **zaproszenia dla marszałków** (do 50), które może unieważnić. Tylko on może usunąć debatę.
- **Marszałek** prowadzi debatę, ale nie widzi zaproszeń i nie usuwa debaty.
- **Sędzia** dostaje osobny link z zakładki Jury (przycisk przy jego karcie). Widzi tezę, drużyny i wyłącznie własną kartę; nie zmienia ustawień debaty ani cudzych ocen. Usunięcie sędziego unieważnia jego link.
- Kod z zaproszenia można też wpisać na stronie głównej w polu „Mam zaproszenie”. Przeglądarka pamięta do 30 ostatnich debat w sekcji „Moje debaty”; klucz administratora jest tylko tam i w skopiowanym linku.
- Debata, której nikt nie zmieniał przez 30 dni i której nikt nie ogląda, jest usuwana. Debata pozostawiona taka, jak ją utworzono, znika już po dobie. Strona główna sama usuwa z listy debaty, których serwer już nie ma.

Limity serwera: 500 debat, 20 nowych debat na minutę (łącznie, nie na adres IP), 1024 jednoczesnych połączeń. Serwer nie ogranicza prób zgadywania kodów ani tworzenia debat z jednego adresu, więc przed wystawieniem do internetu postaw go za reverse proxy z limitem żądań.

| Zmienna | Domyślnie | Znaczenie |
|---|---|---|
| `DEBATA_ADDR` | `0.0.0.0:8080` | adres nasłuchu |
| `DEBATA_DATA` | `dane` | katalog na debaty, jeden plik na debatę (prawa 0600, katalog 0700) |

Stan zapisuje się po każdej zmianie. Po restarcie serwera debaty trwają dalej, a zegar liczy się według czasu rzeczywistego. Pojedynczy plik `debata.json` ze starszej wersji nie jest wczytywany; `DEBATA_DATA` wskazujące plik kończy start błędem.

## Zasady wbudowane w aplikację

- Mowy na przemian: Propozycja 1, Opozycja 1, Propozycja 2 i dalej.
- Czas chroniony na początku i końcu mowy: wtedy nie można udzielić informacji.
- Ekran publiczności numeruje informacje w bieżącej mowie (Informacja 1, 2…).
- Informacja, ad vocem, odpowiedź na ad vocem i głos z sali, z opcjonalnym limitem ad vocem na stronę.
- Dzwonek: 1 uderzenie na koniec i początek czasu chronionego, 2 na koniec czasu, 3 po tolerancji.
- Głosowanie przed i po debacie, zmiana poparcia, werdykt.
- Panel (zakładka Prowadzenie) pokazuje na żywo podgląd ekranu publiczności. Każda ręczna zmiana tego, co widzi sala, wymaga potwierdzenia.

## Drużyny i losowanie

- Zakładka Drużyny: dowolna liczba drużyn (do 32, po 1 do 6 mówców), przypisanie do stanowisk Propozycja i Opozycja, zamiana stron.
- Kolejność mówców zmienia się przeciąganiem uchwytu albo strzałkami góra/dół na uchwycie. Mówca, który już przemawiał, ma swoje miejsce zablokowane.
- Wszystkie drużyny są w jednej sekcji: dwie w debacie, pod nimi pozostałe. Mówcę można przeciągnąć do dowolnej innej drużyny (albo przenieść strzałką w lewo lub prawo na uchwycie do sąsiedniej); przy krawędzi okna strona sama się przewija. Całą drużynę przeciąga się za belkę u góry jej karty na drużynę w debacie: zamieniają się miejscami. Drużyny w debacie przyjmują i oddają mówców tylko przed startem; oceny sędziów idą za mówcą, kolejność wystąpień układa się od nowa.
- Do czasu rzutu monetą (albo ręcznego ustalenia stron w zakładce Drużyny) ekrany nie nazywają drużyn Propozycją ani Opozycją.
- Rzut monetą jest w zakładce Prowadzenie, obok podglądu ekranu publiczności, i losuje, która z dwóch wybranych drużyn jest Propozycją. Animacja jest zsynchronizowana z ekranem publiczności. Losowanie i zmiany stron działają tylko przed rozpoczęciem debaty.
- Czas na przygotowanie (Prowadzenie): odliczanie w minutach albo do wybranej godziny (np. 16:00), widoczne pod tezą na ekranie „Teza i składy”. Start pierwszej mowy je usuwa.
- Losowanie składów: wpisz osoby (po jednej w linii), liczbę drużyn (do 32) i limit osób w drużynie (do 6), a serwer przetasuje osoby i rozda je po równo, w losowej kolejności mówców. Najpierw zapełnia drużyny w debacie, potem kolejne z listy, a brakujące tworzy. Nazwy istniejących drużyn zostają, ich dotychczasowi mówcy są zastępowani po potwierdzeniu.

## Język

- Interfejs po polsku i angielsku. Panel, sędzia i strona główna mają przełącznik PL/EN w nagłówku; wybór zapamiętuje urządzenie, a bez wyboru decyduje język przeglądarki.
- Język debaty (Ustawienia) ustala język ekranu publiczności i domyślnych nazw drużyn i mówców. Nowa debata dostaje język interfejsu, w którym ją utworzono. Zmiana języka przetłumaczy nazwy drużyn, których nikt nie zmienił.
- Strefy czasowe nie mają znaczenia: serwer liczy czas w milisekundach od epoki, a godzinę startu („do 16:00”) przelicza na sekundy przeglądarka organizatora według swojego zegara.

## Jury

Zakładka Jury, trzy tryby:

- **Bardzo prosty**: każdy sędzia wskazuje tylko zwycięzcę.
- **Prosty**: każda drużyna 0 do 10 pkt za interpretację tezy, spójność, argumentację, kontrargumentację i pytania (razem 50 pkt), bez ocen mówców.
- **Zaawansowany**: pełna karta oceniania. Każdy mówca 0 do 5 pkt za prezentację treści i 0 do 5 za wypełnienie roli; każda drużyna 0 do 10 pkt za interpretację tezy, spójność, argumentację, kontrargumentację i pytania (przy 4 mówcach razem 90 pkt). Kartę wygrywa strona z większą sumą; przy remisie punktowym lub niepełnej karcie liczy się wskazanie sędziego (w obu trybach z punktacją).

Werdykt jury to większość głosów sędziów, przycisk „Ustaw werdykt według jury” przenosi go do werdyktu debaty. Wszystkie karty widzi tylko panel, sędzia widzi własną; ekran publiczności pokazuje liczbę głosów (i średnie punkty w trybach z punktacją) dopiero na ekranie wyników. Reset przebiegu czyści oceny, sędziowie zostają.

## Rozwój

```sh
cd server && cargo run                     # API na :8080
cd web && bun run dev                      # Vite z proxy /api
cd server && cargo test
cd web && bun run check
```

## Kontener

```sh
podman build -t debata .
podman run -d -p 127.0.0.1:8080:8080 -v debata-dane:/data debata
```

Obraz zawiera jeden statyczny plik wykonywalny z wbudowaną aplikacją webową. Debaty są w `/data`, po jednym pliku JSON na debatę. Przed serwerem warto postawić reverse proxy z TLS (np. Caddy); WebSocket idzie pod `/api/d/{id}/ws`.

## Licencja

[AGPL-3.0-or-later](LICENSE).
