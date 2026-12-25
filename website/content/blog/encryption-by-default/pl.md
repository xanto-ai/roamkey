---
title: "Szyfrowanie domyślnie: co RoamKey chroni, a czego nie"
description: RoamKey szyfruje każde połączenie między Twoimi komputerami. Co to obejmuje, na co pozwala automatyczne dołączanie, a na co nie, i jakie zagrożenia pozostają.
author: team
published: 2026-12-24
updated: 2026-12-24
coverAlt: Tytuł tego wpisu obok logo RoamKey
topic: t008
related: [docs/encryption, docs/who-may-control, guides/computers-cannot-connect]
---

Program do współdzielenia klawiatury przenosi z jednego komputera na drugi wszystko, co wpisujesz, także hasła. RoamKey szyfruje cały ten ruch. Szyfrowanie jest częścią jednej darmowej edycji; nie jest dodatkiem i nic nie kosztuje. Ten wpis opisuje, co jest chronione, jak komputery dołączają do siebie nawzajem i jakie zagrożenia pozostają.

## Co jest szyfrowane

- **Dane z klawiatury i myszy** płyną przez DTLS. RoamKey używa implementacji DTLS z [WebRTC.rs](https://github.com/webrtc-rs/webrtc).
- **Pliki** płyną przez TLS. Tekst ze schowka korzysta z tego samego połączenia co klawiatura i mysz albo, gdy jest długi, z tego samego co pliki.
- **Tapeta na kafelku.** Komputer główny pobiera zmniejszoną kopię tapety każdego komputera przez zaszyfrowane połączenie i tylko z komputera, z którym jest połączony.

Każdy komputer ma własny certyfikat, a odcisk certyfikatu to sposób, w jaki komputery się rozpoznają.

Komputer, który dołączył do komputera głównego automatycznie, jest chroniony dokładnie tak samo jak ten, który skonfigurowano ręcznie. Dołączenie decyduje tylko o tym, jaki odcisk trafia na listę autoryzowanych komputerów. Szyfrowanie jest takie samo.

![Naciśnięcia klawiszy i zawartość schowka przesyłane są między komputerem głównym a pozostałymi komputerami szyfrowanymi połączeniami w sieci lokalnej; żadna linia nie prowadzi do chmury na zewnątrz](/media/local-only.webp)

## Co jest publiczne w Twojej sieci

Zanim dwa komputery się połączą, muszą się znaleźć. Każdy komputer ogłasza się w sieci lokalnej, a te ogłoszenia są publiczne i nieuwierzytelnione. Widzi je każde urządzenie w tej samej sieci i każde urządzenie może je wysłać.

Ogłoszenie zawiera nazwę i adresy komputera, jego system i rolę, odcisk jego certyfikatu oraz 40 średnich kolorów jego tapety, których komputer główny używa do rozmytego kafelka. Z 40 bloków koloru nie da się odczytać tekstu ani twarzy, ale inne urządzenia w sieci mogą je zobaczyć.

## Na co pozwala automatyczne dołączanie

RoamKey konfiguruje się sam, bez wpisywania adresów. Dwie zasady ograniczają to, na co to pozwala.

**Komputer główny nie łączy się z nowym komputerem sam.** Komputer, który ogłasza, że należy do Twojego komputera głównego, jest tylko pokazywany jako karta w sekcji **Komputery czekające na dodanie**. Dopóki nie przeciągniesz go do układu, komputer główny nie łączy się z nim, nie wysyła mu danych z klawiatury i myszy, tekstu ze schowka ani powiadomień o plikach i nie pozwala mu zmieniać schowka komputera głównego.

![Okno komputera głównego z jednym połączonym komputerem na planszy i kartami dwóch nowych poniżej, czekających na dodanie](/media/window-allow.en.webp)

**Sterowany komputer dołącza sam tylko w jednym przypadku.** Nigdy nie dołączył do żadnego komputera głównego i od uruchomienia RoamKey widział dokładnie jeden komputer główny. We wszystkich innych przypadkach pyta Cię albo nic nie robi. Komputer, który już należy do komputera głównego, nigdy nie pozwala, by sterował nim inny komputer główny, bez Twojej odpowiedzi na tym komputerze. Zmiana komputera głównego jest obsługiwana osobno: stary komputer główny ogłasza ją przez swoje zaszyfrowane połączenie, tylko komputerom, które do niego należą, a sterowany komputer idzie tylko za takim nowym komputerem głównym, który jest w zapisanym przez niego układzie.

Gdy komputer główny łączy się z komputerem, który do niego dołączył, sprawdza, czy odcisk certyfikatu jest tym, który ten komputer ogłosił. Jeśli nie jest, komputer główny zamyka połączenie, kafelek pokazuje Offline, a w dzienniku zapisywane jest ostrzeżenie.

## Przed czym nie chroni

- **Dodanie niewłaściwego komputera.** Nazwa i adres na karcie mogą być sfałszowane. Odcisku sfałszować się nie da, ale karta go nie pokazuje. Gdy dodasz ten komputer, od razu dostaje on dane z Twojej klawiatury i myszy oraz współdzieli schowek i pliki, a może też zostawić Twój wskaźnik uwięziony u siebie, dopóki nie naciśniesz skrótu zwalniania albo nie odepchniesz wskaźnika z powrotem.
- **Fałszywy komputer główny, który pojawi się pierwszy.** Komputer, który nigdy nie dołączył do żadnego komputera głównego, dołącza do jedynego, jaki widzi. Jeśli komputer główny atakującego pojawi się przed Twoim albo Twój nie będzie mógł się pojawić, komputer dołączy do komputera atakującego. Gdy widzi dwa lub więcej komputerów głównych, zapyta, ale chroni to tylko wtedy, gdy zauważysz to pytanie.
- **Zakłócenia w sieci, której nie ufasz.** Urządzenie może sprawić, że komputer będzie wyglądał na offline, albo zapełnić sekcję **Komputery czekające na dodanie** kartami. To odmowa usługi, a nie przejęcie kontroli. Kontrole w RoamKey zmniejszają szkody; nie sprawiają, że taka sieć jest bezpieczna.
- **Komputery dodane po adresie IP.** Takie połączenie nie ma zapisanego odcisku, więc komputer główny nie sprawdza, który komputer odpowiada, i łączy się, nie czekając, aż dodasz ten komputer.
- **Ataki czasowe.** Obecnie nie ma zabezpieczeń przed atakami z kanałów bocznych opartymi na pomiarze czasu.

## Co możesz zrobić

- Używaj RoamKey tylko w sieci, której ufasz.
- Dodawaj tylko komputery, które rozpoznajesz. Jeśli nie masz pewności, zamknij kartę (**Nie dodawaj**).
- Na komputerze, który nigdy nie powinien sam dołączać do komputera głównego, włącz w Ustawieniach, w sekcji Połączenia przychodzące, opcję **Pytaj przed dołączeniem do komputera głównego**. Wtedy aplikacja najpierw pyta o każdy nowy komputer główny.
- Jeśli omyłkowo dodano komputer, usuń go w Ustawieniach, w sekcji Połączenia wychodzące. Usunięcie nie jest trwałe: jeśli to urządzenie nadal ogłasza, że należy do Ciebie, pojawi się ponownie w sekcji **Komputery czekające na dodanie**, gdy naciśniesz **Wyszukaj** lub znów ustawisz ten komputer jako główny, i trzeba je dodać ponownie. Restart go nie przywraca. Na sterowanym komputerze usunięcie komputera głównego z listy autoryzowanych komputerów od razu zamyka jego połączenie.

Pełne zasady są w dokumentacji: [Szyfrowanie](/docs/encryption/) i [Kto może sterować komputerem](/docs/who-may-control/). Krótkie odpowiedzi na częste pytania są w [FAQ](/faq/).
