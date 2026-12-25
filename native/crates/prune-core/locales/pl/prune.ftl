### Prune UI text. Generated from Prune 3.x by native/tools/convert-catalog.mjs,
### then kept by hand: 3.x's catalog is frozen and this file is the source now.

nav-reportBug = Zgłoś błąd
nav-dashboard = Panel
nav-diskMap = Mapa dysku
nav-applications = Aplikacje
nav-quarantine = Kwarantanna
nav-settings = Ustawienia
nav-startup = Autostart
nav-duplicates = Duplikaty
nav-deepClean = Głębokie czyszczenie
nav-freeUpSpace = Zwolnij miejsce
modeChoice-title = Jak ma wyglądać Prune?
modeChoice-intro = Możesz to w każdej chwili zmienić w Ustawieniach.
modeChoice-simple = Prosty
modeChoice-simpleAbout = Pulpit, Aplikacje i Zwolnij miejsce, prostymi słowami.
modeChoice-full = Pełny
modeChoice-fullAbout = Wszystkie ekrany i wszystkie narzędzia.
modeChoice-continue = Dalej
nav-landmark = Główna
settings-language-title = Język
settings-language-description = Język, w którym wyświetlane są własne ekrany Prune.
settings-tabs-general = Ogólne
settings-tabs-uninstall = Odinstalowywanie
settings-tabs-cleanup = Czyszczenie
settings-tabs-about = O programie
settings-title = Ustawienia
settings-loading = Wczytywanie ustawień…
settings-loadError = Nie udało się wczytać ustawień: { $error }
settings-saveError = Nie udało się zapisać: { $error }
settings-appearance-title = Wygląd
settings-appearance-description = Wybierz Jasny lub Ciemny albo System, aby motyw zgadzał się z ustawieniami Windows.
settings-interfaceMode-title = Tryb
settings-interfaceMode-description = Prosty pokazuje ekrany na co dzień. Pełny pokazuje wszystkie ekrany i narzędzia.
settings-minimizeToTray-title = Minimalizuj do zasobnika systemowego
settings-minimizeToTray-description = Zamknięcie okna wysyła Prune do zasobnika systemowego zamiast go zamykać.
settings-lowPowerMode-title = Tryb niskiego poboru mocy
settings-lowPowerMode-description = Wstrzymuje animację w tle, zamienia półprzezroczyste szklane panele na jednolite i skraca przejścia niemal do natychmiastowych. Włączany automatycznie podczas instalacji, jeśli wygląda na to, że ten komputer na tym skorzysta; możesz to tutaj zmienić w dowolnym momencie.
settings-updateCheck-title = Sprawdzaj aktualizacje
settings-updateCheck-description = Raz dziennie Prune pyta api.github.com, czy istnieje nowsza wersja. To jedyne żądanie, które Prune wysyła gdziekolwiek poza tym komputerem, a GitHub widzi Twój adres IP tak, jak zrobiłaby to każda strona internetowa. Gdy jest nowa wersja, na dole paska bocznego pojawia się przycisk aktualizacji i nic nie jest pobierane ani instalowane, dopóki go nie klikniesz.
settings-autoInstallUpdates-title = Instaluj aktualizacje automatycznie
settings-autoInstallUpdates-description = Pobiera nową wersję w tle i instaluje ją przy następnym zamknięciu Prune, zamiast czekać, aż klikniesz przycisk aktualizacji. Wymaga powyższego sprawdzania aktualizacji.
settings-updateStatus-checking = Sprawdzanie…
settings-updateStatus-loadError = Nie udało się sprawdzić aktualizacji: { $error }
settings-updateStatus-newerAvailable = Dostępna jest wersja Prune { $version }.
settings-updateStatus-openDownloadPage = Otwórz stronę pobierania
settings-updateStatus-upToDate = Masz najnowszą wersję ({ $version }).
settings-updateStatus-openPageError = Nie udało się otworzyć strony: { $error }
settings-showFreeSpace-title = Pokaż wolne miejsce na Mapie dysku
settings-showFreeSpace-description = Rysuje wolne miejsce dysku jako jeszcze jeden blok podczas skanowania całego dysku, dzięki czemu każdy folder jest odczytywany jako udział dysku, a nie zajętego miejsca.
settings-deepCleanRemoval-title = Co Głębokie czyszczenie robi z plikami
settings-deepCleanRemoval-quarantine-label = Przenieś do kwarantanny (możesz je przywrócić)
settings-deepCleanRemoval-quarantine-description = Nic nie jest usuwane. Pliki trafiają do kwarantanny Prune, a miejsce na dysku zwolni się po jej opróżnieniu.
settings-deepCleanRemoval-delete-label = Usuń od razu (zwalnia miejsce, nie można cofnąć)
settings-deepCleanRemoval-delete-description = Pliki są usuwane zaraz po potwierdzeniu, więc miejsce zwalnia się natychmiast. Moduły powodujące utratę danych nadal najpierw pytają.
settings-deepCleanRemoval-deleteWarning = Przy opcji „Usuń od razu” czyszczenia nie można cofnąć. Zaplanowane czyszczenia nadal przenoszą pliki do kwarantanny.
settings-deepCleanRemoval-autoQuarantineNote = Nie ma zastosowania, gdy Głębokie czyszczenie usuwa pliki od razu.
settings-autoQuarantine-title = Automatyczna kwarantanna
settings-autoQuarantine-description = Głębokie czyszczenie przenosi to, co usuwa, do kwarantanny Prune, skąd możesz to przywrócić. Wyłącz to, a zamiast tego trafi do Kosza Windows — nadal do odzyskania, tylko w miejscu, które już umiesz opróżnić.
settings-skipRecent-title = Zostaw niedawne pliki w spokoju
settings-skipRecent-description = Pomija wszystko, co zostało zmodyfikowane w ciągu ostatnich kilku godzin. W folderze tymczasowym plik zapisywany właśnie teraz wygląda dokładnie tak samo jak porzucony dwa lata temu — to właśnie zapobiega zmiataniu niedokończonej instalacji. 0 wyłącza tę funkcję.
settings-skipRecent-hoursUnit = godz.
settings-skipRecent-ariaLabel = Godziny, przez które zostawiać niedawne pliki w spokoju
settings-restorePointCleanup-title = Punkt przywracania przed usunięciem pozostałości
settings-restorePointCleanup-description = Tworzony, zanim Prune usunie wybrane przez Ciebie pozostałe pliki i klucze rejestru, także po wymuszonym usunięciu. Domyślnie włączone; nic nie robi, jeśli Ochrona systemu jest wyłączona.
settings-hideUnavailable-title = Ukryj moduły czyszczenia, które nie mają zastosowania
settings-hideUnavailable-description = Większość listy dotyczy oprogramowania, którego nie ma na tym komputerze. Ukrycie ich pozostawia tylko to, co rzeczywiście tu jest.
settings-quarantineRetention-title = Jak długo przechowywać elementy kwarantanny
settings-quarantineRetention-description = Wszystko, co usuwa Prune, trafia najpierw do kwarantanny i pozostaje tam, dopóki jej nie opróżnisz. Ustaw liczbę dni, aby odrzucać kopie zapasowe starsze niż to. Pozostaw puste, aby przechowywać je na zawsze.
settings-quarantineRetention-neverPlaceholder = Nigdy
settings-quarantineRetention-daysUnit = dni
settings-quarantineRetention-ariaLabel = Dni przechowywania kopii zapasowych kwarantanny
settings-quarantineMaxSize-title = Limit rozmiaru kwarantanny
settings-quarantineMaxSize-description = Limit dla całego folderu kwarantanny. Powyżej niego najstarsze kopie zapasowe znikają jako pierwsze — najnowsza nigdy nie jest odrzucana, więc coś dużego, co właśnie zostało usunięte, pozostaje do odzyskania, nawet jeśli samo w sobie jest większe od limitu. Pozostaw puste, aby nie było limitu.
settings-quarantineMaxSize-noLimitPlaceholder = Bez limitu
settings-quarantineMaxSize-gbUnit = GB
settings-quarantineMaxSize-ariaLabel = Maksymalny rozmiar kwarantanny w gigabajtach
settings-exclusions-title = Wykluczenia
settings-exclusions-description = Foldery i typy plików, które Prune zostawi w spokoju — pomijane przez Głębokie czyszczenie i wykluczone z Mapy dysku — oprócz tych, które już chroni: System Volume Information, kwarantanny antywirusowe, magazyn składników i tuzin innych. Foldery i klucze rejestru wymienione tutaj nie są też nigdy proponowane jako pozostałości po odinstalowaniu.
settings-exclusions-ariaLabel = Ścieżka folderu, typ pliku lub klucz rejestru do wykluczenia
settings-exclusions-add = Dodaj
settings-exclusions-invalidFormat = Wpisz pełną ścieżkę folderu (D:\Games), typ pliku (*.iso) lub klucz rejestru (HKCU\Software\Vendor).
settings-exclusions-formatHint = Pełna ścieżka folderu, typ pliku zapisany jako *.iso lub klucz rejestru, na przykład HKCU\Software\Vendor
settings-exclusions-none = Nic nie jest wykluczone.
settings-exclusions-typeBadge = Typ
settings-exclusions-folderBadge = Folder
settings-exclusions-registryBadge = Rejestr
settings-exclusions-removeAriaLabel = Przestań wykluczać { $value }
settings-cookiesToPreserve-title = Ciasteczka do zachowania
settings-cookiesToPreserve-description = Wszystko inne w pliku ciasteczek przeglądarki znika w chwili czyszczenia. Przeskanuj, aby zobaczyć, co naprawdę tam jest, i zaznacz to, co warto zachować.
settings-cookiesToPreserve-scanButton = Skanuj w poszukiwaniu ciasteczek
settings-cookiesToPreserve-scanning = Skanowanie…
settings-cookiesToPreserve-filterPlaceholder = Filtruj domeny…
settings-cookiesToPreserve-countSuffix =
    { $count ->
        [one] { $count } ciasteczko
        [few] { $count } ciasteczka
       *[other] { $count } ciasteczek
    }
settings-cookiesToPreserve-none = Nie znaleziono ciasteczek.
settings-cookiesToPreserve-staleBadge = Niewidoczne podczas tego skanowania
settings-cookiesToPreserve-scanErrorPrefix = Nie udało się przeskanować ciasteczek: { $message }
settings-cookiesToPreserve-fileErrorsNote =
    { $count ->
        [one] Nie udało się odczytać { $count } pliku, więc został pominięty.
       *[other] Nie udało się odczytać { $count } plików, więc zostały pominięte.
    }
settings-cookiesToPreserve-checkboxAriaLabel = Zachowaj ciasteczka z { $domain }
settings-sandboxTest-title = Test piaskownicy
settings-sandboxTest-description = Uruchamia prawdziwy silnik czyszczący tylko wobec jednorazowego katalogu tymczasowego — nigdy wobec twojego prawdziwego Temp, Temp Windows, ani pamięci podręcznej miniatur — aby udowodnić, że skanowanie i usuwanie naprawdę działają, zanim zaufasz im na prawdziwych plikach.
settings-sandboxTest-run = Uruchom test piaskownicy
settings-sandboxTest-running = Trwa…
settings-sandboxTest-allPassed = Wszystkie kontrole zaliczone
settings-sandboxTest-failed = Test piaskownicy nie powiódł się
settings-warningConfirmations-title = Potwierdzenia ostrzeżeń
settings-warningConfirmations-allAsk = Każdy moduł czyszczenia, który utraci dane, pyta przed uruchomieniem.
settings-warningConfirmations-someSet = Ostrzeżenia czyszczenia z wyłączonym ponownym pytaniem: { $count }.
settings-warningConfirmations-reset = Zresetuj potwierdzenia ostrzeżeń
settings-uninstallTab-beforeHeading = Przed odinstalowaniem
settings-uninstallTab-restorePointUninstall-title = Punkt przywracania przed uruchomieniem dezinstalatora
settings-uninstallTab-restorePointUninstall-description = Tworzony, zanim uruchomi się własny dezinstalator programu. Wymaga uruchomienia Prune jako administrator, a Windows pozwala na jeden dziennie, więc gdy nie można go utworzyć, odinstalowanie przebiega dalej, a okno o tym informuje.
settings-uninstallTab-registryBackup-title = Utwórz kopię zapasową rejestru przed odinstalowaniem
settings-uninstallTab-registryBackup-description = Eksportuje HKLM\SOFTWARE i HKCU\Software, zwykle kilkaset MB, i zachowuje 3 najnowsze kopie. Jeśli nie można utworzyć kopii zapasowej, odinstalowanie nie jest uruchamiane.
settings-uninstallTab-deleteLockedFiles-title = Usuń zablokowane pliki przy następnym ponownym uruchomieniu
settings-uninstallTab-deleteLockedFiles-description = Pliki, które nadal ma otwarte inny program, zostaną usunięte przy następnym ponownym uruchomieniu komputera, zamiast być jedynie zgłaszane jako pominięte. Wymaga uprawnień administratora, w przeciwnym razie nadal będą tylko zgłaszane jako pominięte.
settings-uninstallTab-afterHeading = Po odinstalowaniu
settings-uninstallTab-scanLeftovers-title = Skanuj w poszukiwaniu pozostałości po odinstalowaniu
settings-uninstallTab-scanLeftovers-description = Szuka plików, kluczy rejestru i zaplanowanych zadań pozostawionych przez dezinstalator. Wyłączone, Prune po prostu uruchamia własny dezinstalator programu i tam się zatrzymuje.
settings-uninstallTab-preselect-title = Domyślnie zaznaczaj każdą pozostałość
settings-uninstallTab-preselect-description = Przegląd otwiera się ze wszystkim, co znaleziono, zaznaczonym. Wyłączone, otwiera się bez niczego zaznaczonego i wybierasz samodzielnie.
settings-uninstallTab-keepHistory-title = Prowadź historię odinstalowań
settings-uninstallTab-keepHistory-description = Lista pulpitu nawigacyjnego niedawnych usunięć i miejsca, które uwolniły. Wyłączone, nic nowego nie jest rejestrowane.
settings-uninstallTab-destinationHeading = Pozostałości trafiają do
settings-uninstallTab-leftoverOptions-quarantine-label = Kwarantanna
settings-uninstallTab-leftoverOptions-quarantine-description = Przeniesione do własnej kopii zapasowej Prune i możliwe do przywrócenia z ekranu Kwarantanny. Domyślne.
settings-uninstallTab-leftoverOptions-recycle-label = Kosz
settings-uninstallTab-leftoverOptions-recycle-description = Możliwe do przywrócenia z własnego kosza Windows i zwalniane po jego opróżnieniu.
settings-uninstallTab-leftoverOptions-permanent-label = Usuń trwale
settings-uninstallTab-leftoverOptions-permanent-description = Usunięte całkowicie. Nic do przywrócenia.
settings-uninstallTab-permanentWarning = Pozostałości zostaną usunięte całkowicie i nie można ich przywrócić ani z kwarantanny, ani z żadnego innego miejsca. Sprawdź listę przed jej potwierdzeniem.
settings-uninstallTab-registryNote = Klucze rejestru są eksportowane do kwarantanny przed ich usunięciem, niezależnie od wyboru.
settings-about-reportTitle = Zgłoś błąd
settings-about-reportDescription = Otwiera w serwisie GitHub gotowe, wypełnione zgłoszenie. Prune sam niczego nie wysyła, a wszystko zobaczysz, zanim gdziekolwiek trafi.
settings-about-reportButton = Zgłoś błąd
settings-about-description = Lokalne narzędzie offline do odinstalowywania i czyszczenia w Windows — wymuszone usuwanie ze skanowaniem pozostałości, bezpieczna kwarantanna przed usunięciem, mapa dysku i czyszczenie, które przed usunięciem czegokolwiek pokazuje podgląd.
settings-automation-title = Automatyzacja
settings-automation-description = Działa, dopóki Prune jest otwarte. Nie może obudzić uśpionego komputera — okno czasowe, które mija, gdy komputer jest wyłączony, jest zgłaszane jako pominięte, a nie po cichu przeoczone, i nadrabiane przy następnym otwarciu aplikacji.
settings-automation-scheduled = Zaplanowane
settings-automation-off = Wyłączone
settings-automation-howOften = Jak często
settings-automation-day = Dzień
settings-automation-at = O
settings-automation-whatItDoes = Co robi
settings-automation-everyDay = Codziennie
settings-automation-everyWeek = Co tydzień
settings-automation-measureOnly = Tylko zmierz
settings-automation-clean = Czyść
settings-automation-cleanWarning = To usuwa pliki bez niczyjego nadzoru. Czyści reguły, które zaleca Głębokie czyszczenie i które faktycznie coś zawierają, a wszystko nadal trafia do kwarantanny — więc sprawdź powyższe ustawienie przechowywania, zanim zostawisz to włączone.
settings-automation-nextRun = Następne uruchomienie:
settings-automation-lastRun = Ostatnie uruchomienie:
settings-automation-weekdays-sunday = Niedziela
settings-automation-weekdays-monday = Poniedziałek
settings-automation-weekdays-tuesday = Wtorek
settings-automation-weekdays-wednesday = Środa
settings-automation-weekdays-thursday = Czwartek
settings-automation-weekdays-friday = Piątek
settings-automation-weekdays-saturday = Sobota
dashboard-scheduleBadge-missed =
    { $count ->
        [one] Pominięto { $count } zaplanowane uruchomienie, gdy ten komputer był wyłączony
        [few] Pominięto { $count } zaplanowane uruchomienia, gdy ten komputer był wyłączony
       *[other] Pominięto { $count } zaplanowanych uruchomień, gdy ten komputer był wyłączony
    }
dashboard-scheduleBadge-due = Nadszedł czas zaplanowanego uruchomienia
dashboard-systemHealth-driveDetailHeading = Szczegóły dysku
dashboard-driveHealth-title = Stan dysku
dashboard-driveHealth-error = Nie udało się odczytać stanu dysku: { $message }
dashboard-driveHealth-loading = Odczytywanie stanu dysku…
dashboard-driveHealth-unknownStatus = Nieznany
dashboard-driveHealth-lifeRemaining = { $percent }% pozostałej żywotności
dashboard-driveHealth-poweredOn = Czas pracy: { $hours } godz.
dashboard-driveHealth-reportsStatus = Windows zgłasza stan tego dysku jako { $status }.
dashboard-driveHealth-statusUnknown = stan nieznany
dashboard-driveHealth-needsAdmin = Zużycie, temperatura i czas pracy wymagają uprawnień administratora — Prune nie pokaże w zamian zmyślonej liczby.
dashboard-driveHealth-readWear = Odczytaj zużycie dysku (administrator)
dashboard-driveHealth-waitingApproval = Oczekiwanie na zatwierdzenie…
dashboard-driveHealth-notApproved = Nie zatwierdzono — nadal pokazuje to, co zgłasza Windows.
dashboard-driveHealth-noWearData = Ten dysk nie zgłasza danych o zużyciu, nawet jako administrator.
dashboard-driveHealth-uncorrectedErrors = Nienaprawione błędy odczytu: { $read } · zapisu: { $write }
dashboard-smart-header = Według samego dysku
dashboard-smart-powerOnHours = Czas pracy (godz.)
dashboard-smart-powerCycles = Cykle zasilania
dashboard-smart-dataWritten = Zapisane dane
dashboard-smart-dataRead = Odczytane dane
dashboard-smart-spareBlocks = Bloki zapasowe
dashboard-smart-unsafeShutdowns = Niebezpieczne wyłączenia
dashboard-smart-mediaErrors = Błędy nośnika
dashboard-smart-errorLogEntries = Wpisy dziennika błędów
dashboard-measuring = mierzenie…
dashboard-space-drive = Dysk { $letter }:
dashboard-space-heading = Gdzie znika moje miejsce?
dashboard-space-summary = Użyto { $used } z { $total } · wolne: { $free }
dashboard-space-loading = Odczytywanie miejsca na dysku…
dashboard-space-barLabel = Miejsce na dysku: zainstalowane programy { $programs }, wszystko inne { $other }, wolne { $free }.
dashboard-space-barLabelMeasuring = Miejsce na dysku: użyto { $used }, wolne { $free }. Zainstalowane programy są nadal mierzone.
dashboard-space-legendPrograms = Zainstalowane programy
dashboard-space-legendOther = Wszystko inne
dashboard-space-legendUsed = Użyte
dashboard-space-legendFree = Wolne
dashboard-space-unsized = Programy bez rozmiaru: { $count }
dashboard-space-exceedsUsed = Rozmiary programów sumują się do więcej, niż jest użyte na tym dysku.
dashboard-largest-heading = Największe programy
dashboard-largest-openApplications = Otwórz Aplikacje
dashboard-largest-installedCount = Zainstalowano: { $count }
dashboard-largest-measuring = Mierzenie rozmiarów programów…
dashboard-largest-none = Żaden program nie ma jeszcze zmierzonego rozmiaru.
dashboard-largest-notInList = Pozostałe { $size } nie ma na liście programów.
dashboard-largest-seeDiskMap = Zobacz to w Mapie dysku.
dashboard-quiet-scoreOf = { $score } na 100
dashboard-quiet-driveDetails = Szczegóły dysku
dashboard-quiet-junkTitle = Zbędne pliki
dashboard-quiet-junkNotMeasured = Nie zmierzono
dashboard-quiet-junkMeasure = Zmierz
dashboard-quiet-junkProgress = Mierzenie… { $scanned } z { $total }
dashboard-quiet-junkMeasuring = Mierzenie…
dashboard-quiet-junkBasis = Z zalecanych czyszczeń: { $count }
dashboard-quiet-junkError = Nie udało się zmierzyć zbędnych plików: { $message }
dashboard-quiet-openDeepClean = Otwórz Głębokie czyszczenie
dashboard-quiet-leftTitle = Pozostałości
dashboard-quiet-leftCount = Programy: { $count }
dashboard-quiet-leftNone = Brak pozostałości.
dashboard-quiet-leftReview = Przejrzyj
dashboard-recentActivity-title = Ostatnia aktywność
dashboard-recentActivity-empty = Jeszcze żadnych odinstalowań.
dashboard-recentActivity-freed = zwolniono
diskMap-title = Mapa dysku
diskMap-unscannedLabel = Nieprzeskanowane
diskMap-aggregateCell = Mniejszych elementów: { $count }
diskMap-subtitle = Wykorzystanie dysku: co zajmuje miejsce na tym dysku i gdzie.
diskMap-fastIndexSummary = Odczytano plików i folderów z własnego indeksu dysku: { $count }.
diskMap-browsingInstant = Przeglądanie stąd jest natychmiastowe.
diskMap-indexIncomplete = Nie udało się odczytać części indeksu, więc sumy są dolną granicą.
diskMap-scanningDrive = Skanowanie dysku…
diskMap-readingDrive = Odczytywanie dysku…
diskMap-rescanButton = Skanuj dysk ponownie (administrator)
diskMap-fastScanButton = Szybkie skanowanie (administrator)
diskMap-loading-heading = Odczytywanie każdego folderu w
diskMap-loading-note = Jeden katalog naraz, co jest jedynym sposobem, by zrobić to bez uprawnień administratora. Cały dysk może zająć minutę i może się nie zakończyć.
diskMap-loading-indexButton = Zamiast tego odczytaj indeks dysku (administrator)
diskMap-driveRootPrompt-heading = Odczytaj cały dysk
diskMap-driveRootPrompt-fastTitle = Szybkie skanowanie
diskMap-driveRootPrompt-recommended = Zalecane
diskMap-driveRootPrompt-fastExplain = Odczytuje własny indeks plików dysku: wszystkie pliki na { $path } w kilka sekund.
diskMap-driveRootPrompt-fastNeeds = Wymaga uprawnień administratora, więc Windows wyświetli monit UAC.
diskMap-driveRootPrompt-crawlTitle = Przeglądanie folderów
diskMap-driveRootPrompt-crawlExplain = Otwiera foldery jeden po drugim. Nie są potrzebne żadne uprawnienia.
diskMap-driveRootPrompt-crawlLimit = Dobre dla jednego folderu. Całego dysku w ten sposób nie da się przejść, więc większość zostanie pokazana jako nieprzeskanowana.
diskMap-driveRootPrompt-crawlButton = Zamiast tego przejdź przez foldery
diskMap-scanProgress-scanning = Skanowanie { $path }
diskMap-scanProgress-filesProcessed = Przeskanowano plików: { $files } · { $size }
diskMap-scanProgress-noTotalNote = Łączny rozmiar tego skanowania nie jest znany, więc nie ma wartości procentowej — liczniki pokazują, ile już odczytano.
diskMap-scanProgress-indexNote = Podczas odczytu indeksu dysku Windows nie zgłasza postępu, więc nie ma wartości procentowej — tylko czas, który upłynął.
diskMap-scanProgress-elapsed = Upłynęło { $time }
diskMap-scanProgress-complete = Skanowanie zakończone
diskMap-scanProgress-completeCounts = Skanowanie zakończone — plików: { $files }, { $size }
diskMap-scanProgress-stoppedEarly = Skanowanie zatrzymane przed ukończeniem
diskMap-scanProgress-stoppedEarlyCounts = Skanowanie zatrzymane przed ukończeniem — dotąd plików: { $files }, { $size }
diskMap-scanProgress-upToLeft = Pozostało najwyżej { $time }
diskMap-scanProgress-aboutLeft = Pozostało około { $time } — na podstawie ostatniego skanowania
diskMap-scanProgress-takingLonger = Trwa dłużej niż poprzednio
diskMap-scanProgress-indexNoteEstimate = Podczas odczytu indeksu dysku Windows nie zgłasza postępu, więc nie ma wartości procentowej — szacunek odpowiada czasowi poprzedniego skanowania.
diskMap-scanProgress-durationSeconds = { $n } s
diskMap-scanProgress-durationMinutes = { $m } min { $s } s
diskMap-scanProgress-stopping = Zatrzymywanie…
diskMap-scanProgress-scanAgain = Skanuj ponownie
diskMap-scanProgress-retry = Spróbuj ponownie
diskMap-scanProgress-barLabel = Postęp skanowania
diskMap-scanFailure = Nie udało się przeskanować „{ $path }”: { $error }
diskMap-fastScanDeclined = Nie zatwierdzono — nadal używane jest skanowanie folder po folderze.
diskMap-truncated-withCoverage = Temu skanowaniu zabrakło czasu: zmierzyło { $measured } z { $used } wykorzystanych ({ $percent }%). To, co zmierzyło, jest prawdziwe; reszta jest pokazywana jako nieprzeskanowana, a nie jako pusta.
diskMap-truncated-withoutCoverage = Temu skanowaniu zabrakło czasu, zanim zdążyło przejść cały dysk. Wszystko, co faktycznie zmierzyło, jest prawdziwe, ale foldery, do których nigdy nie dotarło, są pokazywane jako nieprzeskanowane, a nie puste — nie odczytuj tego jako pełnego obrazu tego, co zajmuje Twoje miejsce.
diskMap-truncated-stoppedWithCoverage = Skanowanie zostało przez Ciebie zatrzymane: zmierzono { $a } z { $b } używanych ({ $c }%). To, co zmierzono, jest prawdziwe; reszta jest pokazana jako nieprzeskanowana, a nie jako pusta.
diskMap-truncated-stoppedWithoutCoverage = Skanowanie zostało przez Ciebie zatrzymane przed ukończeniem. To, co zmierzono, jest prawdziwe; foldery, do których nie dotarło, są pokazane jako nieprzeskanowane, a nie jako puste. To nie jest pełny obraz tego, co zajmuje miejsce.
diskMap-truncated-rescanLink = Zamiast tego uruchom szybkie skanowanie
diskMap-view-tree = Drzewo
diskMap-view-files = Pliki
diskMap-folderTable-empty = Nic do wyświetlenia w tym folderze.
diskMap-folderTable-rowLabel = Otwórz { $a }, { $b }
diskMap-folderTable-notScanned = Nieprzeskanowane
diskMap-folderTable-columns-folder = Folder
diskMap-folderTable-columns-size = Rozmiar
diskMap-folderTable-columns-items = Elementy
diskMap-folderTable-columns-files = Pliki
diskMap-folderTable-columns-folders = Foldery
diskMap-folderTable-columns-modified = Zmodyfikowano
diskMap-extensionPanel-header = Według typu pliku
diskMap-extensionPanel-typeCount = Typów: { $n }
diskMap-extensionPanel-noType = brak typu
diskMap-extensionPanel-footer = { $bytes }, plików: { $count }
diskMap-extensionPanel-unopenedFolders = {" "}· { $bytes } w folderach, których skanowanie nie otworzyło
diskMap-largestFiles-empty = Skanowanie nie znalazło plików do wyświetlenia.
diskMap-tooltip-notMeasured = { $bytes } niezmierzone
diskMap-tooltip-aggregated = Najmniejsze wpisy w tym folderze, pogrupowane razem.
diskMap-tooltip-unscanned = Skanowanie zatrzymało się, zanim dotarło tutaj. Rzeczywisty rozmiar jest nieznany.
diskMap-rowActionsLabel = Działania dla: { $a }
diskMap-cellOpenLabel = Otwórz { $name }
diskMap-contextMenu-openInExplorer = Otwórz w Eksploratorze
diskMap-contextMenu-copyPath = Kopiuj ścieżkę
diskMap-contextMenu-moveToQuarantineMenu = Przenieś do kwarantanny…
diskMap-toasts-moved = Przeniesiono do kwarantanny: { $name }
diskMap-toasts-restoreHint = Przywróć to z ekranu Kwarantanna.
diskMap-toasts-pathCopied = Ścieżka skopiowana.
diskMap-toasts-copyFailed = Nie udało się skopiować tej ścieżki.
diskMap-toasts-moveFailed = Nie udało się tego przenieść.
diskMap-removeModal-label = Przenieś do kwarantanny
diskMap-removeModal-heading = Przenieść to do kwarantanny?
diskMap-removeModal-note = Zostaje przeniesione, a nie usunięte — przywróć to w dowolnym momencie z ekranu Kwarantanna.
diskMap-removeModal-folder = Folder
diskMap-removeModal-file = Plik
diskMap-removeModal-cancel = Anuluj
applications-loading = Odczytywanie zainstalowanych programów…
applications-loadError = Nie udało się wczytać programów: { $error }
applications-search-placeholder = Szukaj aplikacji…
applications-search-label = Szukaj aplikacji
applications-filters-all = Wszystkie
applications-filters-unused = Nieużywane
applications-filters-store = Sklep
applications-filters-extensions = Rozszerzenia
applications-filters-broken = Pozostałości
applications-filters-storeCount = Sklep ({ $n })
applications-filters-extensionsCount = Rozszerzenia ({ $n })
applications-filters-brokenCount = Pozostałości ({ $n })
applications-filters-chocolatey = Chocolatey
applications-filters-unregistered = Niezarejestrowany
applications-filters-windows = Windows
applications-filters-chocolateyCount = Chocolatey ({ $n })
applications-filters-unregisteredCount = Niezarejestrowany ({ $n })
applications-filters-windowsCount = Windows ({ $n })
applications-filters-unsigned = Niepodpisany
applications-filters-unsignedCount = Niepodpisany ({ $n })
applications-filters-otherUsers = Inne konta
applications-filters-otherUsersCount = Inne konta ({ $n })
applications-columns-application = Aplikacja
applications-columns-size = Rozmiar
applications-columns-version = Wersja
applications-columns-type = Typ
applications-columns-installed = Zainstalowano
applications-columns-new = Nowe
applications-columns-company = Firma
applications-columns-website = Strona internetowa
applications-badges-broken = Pozostałości
applications-badges-running = Uruchomione
applications-badges-store = Sklep
applications-badges-disabled = Wyłączone
applications-badges-unused = Nieużywane
applications-selectRow = Zaznacz { $name }
applications-selectAll = Zaznacz wszystkie wyświetlane
applications-clearSelection = Wyczyść zaznaczenie
applications-retry = Spróbuj ponownie
applications-reveal-button = Folder
applications-reveal-notFound = Nie znaleziono
applications-reveal-ariaLabel = Otwórz folder aplikacji { $name }
applications-viaBrowser = przez przeglądarkę
applications-inWindows-button = W Windows
applications-inWindows-ariaLabel = Otwórz ustawienia Windows — Windows nie pozwala usunąć { $name } stąd
applications-uninstall = Odinstaluj
applications-forceRemove = Wymuś usunięcie
applications-openFolder = Otwórz folder
applications-copyUninstallCommand = Kopiuj polecenie odinstalowania
applications-commandCopied = Skopiowano polecenie odinstalowania.
applications-unusedDefinition = Oznaczone jako niedawno nieużywane. Prune nie prowadzi własnej historii uruchomień, więc sprawdź, zanim usuniesz cokolwiek z tej listy.
applications-copyFailed = Nie udało się skopiować.
applications-empty-plain = Nic nie pasuje.
applications-empty-noPrograms = Nie udało się znaleźć żadnych zainstalowanych programów. To niezwykłe na prawdziwej instalacji Windows — spróbuj ponownie.
applications-empty-withQuery = Nic nie pasuje do „{ $query }”.
applications-empty-withFilter = Nic nie pasuje w { $filterLabel }.
applications-empty-withQueryAndFilter = Nic nie pasuje do „{ $query }” w { $filterLabel }.
applications-empty-hiddenCount = Wpisów ukrytych przez bieżący filtr: { $count }.
applications-empty-clear = Wyczyść wyszukiwanie i filtry
applications-footer-selected = Zaznaczono: { $count }
applications-footer-unknownSizes = + { $count } o nieznanym rozmiarze
applications-footer-clear = Wyczyść
applications-footer-uninstallCount =
    { $count ->
        [one] Odinstaluj { $count } program
        [few] Odinstaluj { $count } programy
       *[other] Odinstaluj { $count } programów
    }
applications-footer-installations = Instalacje: { $count }
applications-footer-showingOf = Wyświetlono { $shown } z { $total }
applications-footer-newInDays = Nowych w ciągu { $days } dni: { $count }
applications-footer-total = razem
applications-batchReasons-orphaned = Jego dezinstalator jest uszkodzony — użyj zamiast tego opcji Wymuś usunięcie.
applications-batchReasons-extension = Rozszerzenia przeglądarki są usuwane z samej przeglądarki.
applications-batchReasons-storeNoPackage = Ta aplikacja ze sklepu nie ma nazwy pakietu do usunięcia.
applications-batchReasons-storeProtected = Windows oznacza tę aplikację jako część systemu i nie pozwala jej usunąć.
applications-batchReasons-storeUnknown = Windows nie określił, czy tę aplikację można usunąć, więc jest ona pomijana w tej partii.
applications-batchReasons-noCommand = Dla tego programu nie zarejestrowano żadnego polecenia odinstalowania.
applications-batchReasons-chocolatey = Pakiety Chocolatey usuwa się pojedynczo, przez Chocolatey.
applications-batchReasons-unregistered = Niezarejestrowane programy usuwa się pojedynczo, za pomocą funkcji Wymuszone odinstalowanie.
applications-batchReasons-windows = Funkcje i aktualizacje systemu Windows zmienia się pojedynczo, każdą po utworzeniu punktu przywracania.
applications-batchReasons-otherUser = Programy z innego konta usuwa się pojedynczo, za pomocą wymuszonej dezinstalacji.
applications-storeRemoveDialog-heading = Usunąć { $name }?
applications-storeRemoveDialog-body = To usuwa aplikację z Twojego konta wraz z jej ustawieniami i zapisanymi danymi. W przeciwieństwie do wszystkiego innego, co usuwa Prune, ta nie trafia do Kwarantanny i nie można jej stąd przywrócić — aby ją odzyskać, trzeba zainstalować ją ponownie ze sklepu Microsoft Store.
applications-storeRemoveDialog-cancel = Anuluj
applications-storeRemoveDialog-close = Zamknij
applications-storeRemoveDialog-removeApp = Usuń aplikację
applications-storeRemoveDialog-removing = Usuwanie…
quarantine-title = Kwarantanna
quarantine-loading = Wczytywanie kwarantanny…
quarantine-loadError = Nie udało się wczytać kwarantanny: { $error }
quarantine-summary-phrase =
    { $atLeast ->
        [true] { $count ->
            [one] { $count } partia · przechowywane: co najmniej { $total }
            [few] { $count } partie · przechowywane: co najmniej { $total }
           *[other] { $count } partii · przechowywane: co najmniej { $total }
        }
       *[false] { $count ->
            [one] { $count } partia · przechowywane: { $total }
            [few] { $count } partie · przechowywane: { $total }
           *[other] { $count } partii · przechowywane: { $total }
        }
    }
quarantine-summary-withLimit =
    { $atLeast ->
        [true] { $count ->
            [one] { $count } partia · przechowywane: co najmniej { $total } z { $max }
            [few] { $count } partie · przechowywane: co najmniej { $total } z { $max }
           *[other] { $count } partii · przechowywane: co najmniej { $total } z { $max }
        }
       *[false] { $count ->
            [one] { $count } partia · przechowywane: { $total } z { $max }
            [few] { $count } partie · przechowywane: { $total } z { $max }
           *[other] { $count } partii · przechowywane: { $total } z { $max }
        }
    }
quarantine-summary-unmeasuredSuffix = {" "}· niezmierzone: { $count }
quarantine-overCapWarning = Przekroczono limit { $max }. Najnowsza kopia zapasowa nigdy nie jest usuwana w celu zwolnienia miejsca, więc pozostaje, dopóki jej nie przywrócisz lub nie usuniesz.
quarantine-emptyButton = Opróżnij kwarantannę
quarantine-confirmEmptyPrompt = Trwale usunąć każdą partię?
quarantine-cancel = Anuluj
quarantine-confirm = Potwierdź
quarantine-emptying = Opróżnianie…
quarantine-empty-heading = W kwarantannie nic nie ma.
quarantine-empty-bodyBoth = Wszystko, co zostaje usunięte podczas odinstalowania lub Głębokiego czyszczenia, trafia najpierw tutaj. Pozostaje tu, dopóki nie opróżnisz kwarantanny, więc plik zabrany przez pomyłkę zawsze można odzyskać.
quarantine-empty-bodyDeepCleanOnly = Wszystko, co usuwa Głębokie czyszczenie, trafia najpierw tutaj — zostaje, dopóki nie opróżnisz. Pozostałości po odinstalowaniu trafiają prosto do Kosza lub są usuwane na stałe; zmień to w Ustawieniach → Odinstalowywanie.
quarantine-empty-bodyUninstallOnly = Wszystko, co usuwają pozostałości po odinstalowaniu, trafia najpierw tutaj — zostaje, dopóki nie opróżnisz. Głębokie czyszczenie usuwa pliki od razu lub wysyła je do Kosza; zmień to w Ustawieniach → Czyszczenie.
quarantine-empty-bodyNeither = W tej chwili nic tu nie trafia. Głębokie czyszczenie usuwa od razu, a pozostałości po odinstalowaniu trafiają prosto do Kosza lub są usuwane na stałe — jeśli chcesz usuwania, które można cofnąć, przywróć jedno z nich do kwarantanny w Ustawieniach.
quarantine-deleteConfirmPrompt = Usunąć na zawsze?
quarantine-restore = Przywróć
quarantine-restoring = Przywracanie…
quarantine-deletePermanently = Usuń trwale
quarantine-deleteBatch = Usuń partię
quarantine-deleteAll = Usuń wszystkie ({ $n })
quarantine-restored = Przywrócono: { $name }.
quarantine-showAllFiles = Pokaż wszystkie pliki ({ $n })
quarantine-showFewerFiles = Pokaż mniej plików
quarantine-deleting = Usuwanie…
startup-title = Autostart
startup-subtitle = Co uruchamia się przy logowaniu: klucze Run i foldery Autostart, które odczytuje Windows, pogrupowane według lokalizacji — to od niej zależy, kogo dotyczy wpis i co trzeba zrobić, aby go usunąć. Wpis, którego pliku już nie ma, został po programie usuniętym niedbale, a Windows przy każdym logowaniu próbuje go uruchomić.
startup-loading = Odczytywanie wpisów autostartu…
startup-loadError = Nie udało się odczytać wpisów autostartu: { $error }
startup-empty-heading = Nic nie uruchamia się przy logowaniu.
startup-empty-body = Prune sprawdził klucze Run i RunOnce w obu gałęziach rejestru i obu folderach Autostart. Program, który doda się później, pojawi się tutaj.
startup-counts-total =
    { $n ->
        [one] { $n } wpis
        [few] { $n } wpisy
       *[other] { $n } wpisów
    }
startup-counts-enabled = Włączone: { $n }
startup-counts-runningNow = Uruchomione teraz: { $n }
startup-counts-broken = Wskazują na brakujący plik: { $n }
startup-columns-name = Nazwa autostartu
startup-columns-command = Ścieżka uruchamiania
startup-columns-description = Opis
startup-columns-publisher = Wydawca
startup-columns-status = Stan
startup-switchAriaLabel = Uruchamiaj { $name } przy logowaniu
startup-copyPath = Kopiuj ścieżkę
startup-pathCopied = Ścieżka skopiowana.
startup-copyFailed = Nie udało się skopiować.
startup-status-invalid = Nieprawidłowy
startup-status-running = Uruchomione
startup-status-notChecked = Niesprawdzone
startup-status-off = Wyłączone
startup-status-notRunning = Nieuruchomione
startup-groups-Startup_20_folder_7c_machine = Folder Autostart wszystkich użytkowników
startup-groups-Startup_20_folder_7c_user = Folder Autostart bieżącego użytkownika
startup-groups-Run_7c_user = Rejestr: HKCU Run
startup-groups-Run_7c_machine = Rejestr: HKLM Run
startup-groups-Run_20__28_32_2d_bit_29__7c_machine = Rejestr: HKLM Run (32-bitowy)
startup-groups-RunOnce_7c_user = Rejestr: HKCU RunOnce
startup-groups-RunOnce_7c_machine = Rejestr: HKLM RunOnce
startup-groups-RunOnce_20__28_32_2d_bit_29__7c_machine = Rejestr: HKLM RunOnce (32-bitowy)
startup-groups-Run_20__28_policy_29__7c_user = Rejestr: HKCU Policies\Explorer\Run
startup-groups-Run_20__28_policy_29__7c_machine = Rejestr: HKLM Policies\Explorer\Run
startup-groupEnabledOf = { $enabledCount } z { $total } włączonych
startup-groupAdminNote = Zmiana tych wpisów wymaga uprawnień administratora
startup-footerNote = Wyłączenie wpisu zapisuje decyzję w StartupApproved, tym samym miejscu, które odczytują i zapisują własne ustawienia aplikacji autostartu Windows oraz Menedżer zadań. Nic nie zostaje usunięte: wartość Run lub skrót pozostaje dokładnie tam, gdzie jest, więc zmianę można cofnąć stąd lub z dowolnego z tych dwóch miejsc.
startup-remove-button = Usuń
startup-remove-removing = Usuwanie…
startup-remove-toast = Usunięto { $name }.
startup-footerNoteSystem = Zaplanowane zadanie jest wyłączane w samym zadaniu, a usługa jest ustawiana na uruchamianie ręczne, więc wszystko, co jej potrzebuje, nadal może ją uruchomić. Oba włącza się z powrotem w ten sam sposób.
startup-removeInvalid-button = Usuń nieprawidłowe ({ $n })
startup-removeInvalid-removing = Usuwanie…
startup-removeInvalid-toast = Usunięto nieprawidłowe wpisy: { $n }.
startup-removeInvalid-batchName = Nieprawidłowe wpisy autostartu
startup-search-placeholder = Filtruj według nazwy, ścieżki lub wydawcy
startup-search-noMatches = Żaden wpis nie pasuje do „{ $query }”.
startup-menu-more = Więcej akcji dla { $name }
startup-menu-run = Uruchom teraz
startup-menu-end = Zakończ proces
startup-menu-openLocation = Otwórz lokalizację
startup-menu-openFolder = Otwórz folder nadrzędny
startup-menu-copyPath = Kopiuj ścieżkę uruchamiania
startup-menu-remove = Usuń
startup-menu-started = Uruchomiono { $name }.
startup-menu-ended = Zakończono { $name }.
startup-menu-failed = Nie udało się: { $error }
startup-add-button = Dodaj wpis…
startup-add-title = Dodaj wpis autostartu
startup-add-name = Nazwa
startup-add-command = Program
startup-add-commandHint = Program do uruchomienia, a po nim ewentualne argumenty.
startup-add-browse = Przeglądaj…
startup-add-scope = Uruchamiaj dla
startup-add-user = Tego użytkownika
startup-add-machine = Wszystkich użytkowników
startup-add-machineNote = Dodanie dla wszystkich użytkowników wymaga uprawnień administratora.
startup-add-kind = Uruchamia się
startup-add-run = Przy każdym logowaniu
startup-add-runOnce = Tylko przy następnym logowaniu
startup-add-folder = Skrót w folderze Startup
startup-add-cancel = Anuluj
startup-add-confirm = Dodaj wpis
startup-add-adding = Dodawanie…
startup-add-added = Dodano { $name }.
startup-export-button = Eksportuj
startup-export-csv = Arkusz CSV
startup-export-html = Strona internetowa
startup-export-txt = Zwykły tekst
startup-export-title = Wpisy autostartu
startup-export-location = Lokalizacja
startup-removeDisabled-button = Usuń wyłączone ({ $n })
startup-removeDisabled-removing = Usuwanie…
startup-removeDisabled-toast = Usunięto wyłączone wpisy: { $n }.
startup-removeDisabled-batchName = Wyłączone wpisy autostartu
duplicates-title = Duplikaty plików
duplicates-subtitle = Pliki identyczne bajt po bajcie, a nie tylko tego samego rozmiaru. Wskaż folder, w którym rzeczywiście przechowujesz rzeczy — odczytanie całego dysku, aby porównać go z samym sobą, trwa znacznie dłużej, niż jest to warte, i znajduje głównie własne kopie plików samego komputera.
duplicates-folderPlaceholder = Ścieżka folderu, na przykład { $a }
duplicates-stoppedNote = Zatrzymano — nic nie porównano.
duplicates-recent-heading = Ostatnie foldery
duplicates-folderInputAriaLabel = Folder do przeszukania pod kątem duplikatów
duplicates-stop = Zatrzymaj
duplicates-findButton = Znajdź duplikaty
duplicates-compareNote = Porównuje najpierw rozmiary, potem próbkę, potem cały plik — więc większość plików nigdy nie jest odczytywana.
duplicates-reading = Odczytywanie { $folder }
duplicates-readingNote = Najpierw rozmiary, potem 64 KB próbka wszystkiego, co dzieli jeden rozmiar, a potem pełna zawartość tego, co nadal pasuje.
duplicates-empty-heading = Nie ma tu duplikatów plików.
duplicates-empty-scanned = Porównano plików: { $count }.
duplicates-empty-truncatedSuffix = {" "}Skanowanie zostało przerwane przedwcześnie, więc to nie jest cały folder.
duplicates-summarySets =
    { $count ->
        [one] { $count } zestaw
        [few] { $count } zestawy
       *[other] { $count } zestawów
    }
duplicates-recoverable = { $formatted } do odzyskania
duplicates-keepOldest = Zachowaj najstarszy
duplicates-keepNewest = Zachowaj najnowszy
duplicates-clear = Wyczyść
duplicates-truncatedWarning = Skanowanie zostało przerwane przedwcześnie, więc zestawów może być więcej niż te.
duplicates-tags-keep = Zachowaj
duplicates-tags-toQuarantine = Do kwarantanny
duplicates-group-identicalCopies = Identycznych kopii: { $count } · po { $size }
duplicates-group-allTickedWarning = Każda kopia w tym zestawie jest zaznaczona — odznacz jedną, aby ją zachować.
duplicates-footer-selected = Wybrano: { $count } · { $formatted }
duplicates-footer-moving = Przenoszenie…
duplicates-footer-wouldLose = Zestawy, które straciłyby wszystkie kopie: { $count }
duplicates-footer-moveButton = Przenieś zaznaczone do kwarantanny
duplicates-modal-label = Przenieś duplikaty do kwarantanny
duplicates-modal-heading = Przenieść kopie do kwarantanny ({ $count })?
duplicates-modal-body = Przeniesienie zwolni { $a } po opróżnieniu kwarantanny. W każdym zestawie zostaje co najmniej jedna kopia i nic nie jest usuwane — każdą kopię możesz przywrócić na ekranie Kwarantanna.
duplicates-modal-cancel = Anuluj
duplicates-modal-confirmButton = Przenieś do kwarantanny
duplicates-toasts-moved =
    { $count ->
        [one] Przeniesiono { $count } kopię do kwarantanny.
        [few] Przeniesiono { $count } kopie do kwarantanny.
       *[other] Przeniesiono { $count } kopii do kwarantanny.
    }
duplicates-toasts-restoreHint = Przywróć je z ekranu Kwarantanna.
duplicates-toasts-failed = Nie udało się przenieść: { $count }.
duplicates-toasts-failedDetail = Mogą być otwarte lub na innym dysku.
deepClean-title = Głębokie czyszczenie
deepClean-subtitle = Każda pamięć podręczna, dziennik, zrzut i pozostałość, które Prune potrafi znaleźć, zmierzone na tym komputerze zamiast szacowane. Nic nie jest usuwane od razu — wszystko, co usuwa Czyszczenie, trafia najpierw do kwarantanny, skąd można to przywrócić.
deepClean-subtitleDelete = Każda pamięć podręczna, dziennik, zrzut i pozostałość, które Prune potrafi znaleźć, zmierzone na tym komputerze zamiast szacowane. Czyszczenie od razu usuwa zaznaczone elementy i zwalnia miejsce. Nie można tego cofnąć.
deepClean-scanLog-header = Wynik skanowania
deepClean-scanLog-scanningAnnounce = Skanowanie lokalizacji: { $total }.
deepClean-scanLog-finishedAnnounce = Skanowanie zakończone. Zmierzono { $scanned } z { $total } lokalizacji.
deepClean-scanLog-searching = Przeszukiwanie profilu… sprawdzone elementy: { $items }
deepClean-scanLog-wiping = Zapisywanie zer… { $written } z { $total }
deepClean-scanLog-starting = Uruchamianie…
deepClean-scanLog-idle = Kliknij Podgląd, aby zmierzyć, co można wyczyścić.
deepClean-emptyState = Nic jeszcze nie przeskanowano.
deepClean-scanErrorPrefix = Nie udało się przeskanować: { $error }
deepClean-cleanErrorPrefix = Nie udało się wyczyścić: { $error }
deepClean-cleanupComplete = Czyszczenie zakończone.
deepClean-cleanupStopped = Czyszczenie zatrzymane.
deepClean-resultFreed = Zwolniono { $formatted }
deepClean-resultMoved = Przeniesiono do kwarantanny: { $formatted }. Miejsce zwolni się po jej opróżnieniu.
deepClean-resultRecycled = Przeniesiono do Kosza: { $formatted }. Miejsce zwolni się po jego opróżnieniu.
deepClean-openQuarantine = Otwórz kwarantannę
deepClean-resultWiped = Wolne miejsce nadpisano zerami ({ $size }), po czym plik wypełniający usunięto. Nie zwolniono miejsca.
deepClean-resultWipeStopped = Zatrzymano po zapisaniu zer ({ $size }) w wolnym miejscu. Plik wypełniający usunięto.
deepClean-resultLockedSuffix =
    { $count ->
        [one] {" "}— pominięto { $count } zablokowany plik
        [few] {" "}— pominięto { $count } zablokowane pliki
       *[other] {" "}— pominięto { $count } zablokowanych plików
    }
deepClean-needsAdminBanner =
    { $count ->
        [one] { $count } element wymaga uprawnień administratora do zmierzenia i wyczyszczenia.
        [few] { $count } elementy wymagają uprawnień administratora do zmierzenia i wyczyszczenia.
       *[other] { $count } elementów wymaga uprawnień administratora do zmierzenia i wyczyszczenia.
    }
deepClean-cleanAsAdmin = Wyczyść jako administrator
deepClean-before-body = Prune rzeczywiście mierzy każdą kategorię na dysku zamiast ją szacować, co zajmuje około pół minuty.
deepClean-before-scanning = Skanowanie…
deepClean-before-preview = Podgląd
deepClean-hiddenNote = Ukryte moduły czyszczenia: { $count } — oprogramowanie nie jest zainstalowane. Ustawienia › Czyszczenie, aby je pokazać.
deepClean-footer-totalLabel = Łączna ilość miejsca do zwolnienia:
deepClean-footer-notMeasuredYet = jeszcze nie zmierzono
deepClean-footer-previewFirst = Najpierw użyj Podglądu, aby zobaczyć, co zostanie zwolnione.
deepClean-footer-unmeasuredSuffix = {" "}· niezmierzone: { $count }
deepClean-footer-modeQuarantine = Przenosi do kwarantanny.
deepClean-footer-modeRecycle = Przenosi do Kosza.
deepClean-footer-modeDelete = Usuwa od razu.
deepClean-footer-selectEverything = Zaznacz wszystko
deepClean-footer-clear = Wyczyść
deepClean-footer-selectedCount = Wybrano: { $count }
deepClean-confirm-prompt =
    { $sizeKnown ->
        [true] { $count ->
            [one] Przenieść { $count } element ({ $formatted }) do kwarantanny?
            [few] Przenieść { $count } elementy ({ $formatted }) do kwarantanny?
           *[other] Przenieść { $count } elementów ({ $formatted }) do kwarantanny?
        }
       *[false] { $count ->
            [one] Przenieść { $count } element (rozmiar niezmierzony) do kwarantanny?
            [few] Przenieść { $count } elementy (rozmiar niezmierzony) do kwarantanny?
           *[other] Przenieść { $count } elementów (rozmiar niezmierzony) do kwarantanny?
        }
    }
deepClean-confirm-cancel = Anuluj
deepClean-confirm-confirmButton = Przenieś do kwarantanny
deepClean-confirm-promptDelete =
    { $sizeKnown ->
        [true] { $count ->
            [one] Usunąć { $count } element ({ $formatted })? Nie można tego cofnąć.
            [few] Usunąć { $count } elementy ({ $formatted })? Nie można tego cofnąć.
           *[other] Usunąć { $count } elementów ({ $formatted })? Nie można tego cofnąć.
        }
       *[false] { $count ->
            [one] Usunąć { $count } element (rozmiar niezmierzony)? Nie można tego cofnąć.
            [few] Usunąć { $count } elementy (rozmiar niezmierzony)? Nie można tego cofnąć.
           *[other] Usunąć { $count } elementów (rozmiar niezmierzony)? Nie można tego cofnąć.
        }
    }
deepClean-confirm-deleteButton = Usuń
deepClean-confirm-promptRecycle =
    { $sizeKnown ->
        [true] { $count ->
            [one] Przenieść { $count } element ({ $formatted }) do Kosza?
            [few] Przenieść { $count } elementy ({ $formatted }) do Kosza?
           *[other] Przenieść { $count } elementów ({ $formatted }) do Kosza?
        }
       *[false] { $count ->
            [one] Przenieść { $count } element (rozmiar niezmierzony) do Kosza?
            [few] Przenieść { $count } elementy (rozmiar niezmierzony) do Kosza?
           *[other] Przenieść { $count } elementów (rozmiar niezmierzony) do Kosza?
        }
    }
deepClean-confirm-recycleButton = Przenieś do Kosza
deepClean-confirm-wipeNote = Obejmuje nadpisanie wolnego miejsca na dysku, co może potrwać kilka godzin.
deepClean-confirm-cleaning = Czyszczenie…
deepClean-wipe-title = Nadpisz wolne miejsce na dysku
deepClean-wipe-body = Nadpisuje wolne miejsce na dysku zerami, a potem usuwa plik wypełniający, dzięki czemu wcześniej usuniętych plików nie da się odzyskać. Nie zwalnia miejsca.
deepClean-wipe-ssdWarning = Na dysku SSD z TRIM nie daje to nic pożytecznego, a zwiększa zużycie przez zapis. Użyj tego na dysku twardym lub gdy wiesz, że tego potrzebujesz.
deepClean-wipe-driveLine = Dysk: { $drive }
deepClean-wipe-writeLine = Zostanie zapisane około { $size }.
deepClean-wipe-timeLine = Około { $duration }, na podstawie jednosekundowego testu zapisu ({ $speed }). W miarę zapełniania dysk zwalnia, więc może to potrwać dłużej.
deepClean-wipe-duration =
    { $hours ->
        [0] { $minutes } min
       *[other] { $hours } godz. { $minutes } min
    }
deepClean-wipe-reserveLine = Zawsze pozostaje wolne { $size }, aby Windows nadal działał.
deepClean-wipe-stopNote = Zatrzymaj kończy to natychmiast i usuwa plik wypełniający.
deepClean-wipe-measuring = Mierzenie dysku…
deepClean-wipe-estimateFailed = Nie udało się zmierzyć dysku: { $error }
deepClean-wipe-cancel = Anuluj
deepClean-wipe-confirm = Dodaj do tego czyszczenia
deepClean-stop = Zatrzymaj
deepClean-rescan = Skanuj ponownie
deepClean-clean = Wyczyść
deepClean-tree-selectCategoryAriaLabel = Zaznacz wszystko w kategorii { $category }
deepClean-tree-atLeast = co najmniej { $size }
deepClean-tree-longRunning = Trwa długo
deepClean-tree-losesData = Utrata danych
deepClean-tree-needsAdmin = wymaga administratora
deepClean-tree-notInstalled = niezainstalowane
deepClean-tree-filterPlaceholder = Filtruj moduły czyszczenia…
deepClean-tree-filterNone = Żaden moduł czyszczenia nie pasuje do filtra.
deepClean-tree-selectedOfTotal = Wybrano { $n } z { $total }
deepClean-warning-title = Włącz { $label }
deepClean-warning-remember = Zapamiętaj mój wybór dla { $label }
deepClean-warning-fallbackBody = Ta opcja usuwa dane, które być może chcesz zachować.
deepClean-warning-cancel = Anuluj
deepClean-warning-enableAnyway = Włącz mimo to
deepClean-log-scan-partial = { $size }, częściowo
deepClean-log-scan-nothingToMeasure = nic do zmierzenia
deepClean-log-scan-needsAdmin = wymaga administratora
deepClean-log-scan-notInstalled = niezainstalowane
deepClean-log-scan-empty = puste
deepClean-log-execute-delete = Usuń { $name }
deepClean-log-execute-wipe = Nadpisz { $name }
deepClean-log-execute-wiped = zapisano { $size }
deepClean-log-execute-wipeStopped = zatrzymano po { $size }
deepClean-log-execute-quarantine = Wyślij { $name } do kwarantanny
deepClean-log-execute-recycle = Wyślij { $name } do kosza
deepClean-log-execute-clear = Wyczyść { $name }
deepClean-log-execute-compact = Skompaktuj { $name }
deepClean-log-execute-trim = Przytnij { $name }
deepClean-log-execute-registryEntries = Wpisy rejestru: { $n }
deepClean-log-execute-alreadyAbsent = już nieobecne
deepClean-log-execute-skipped = Pominięto: { $n }
deepClean-log-execute-alreadyEmpty = już puste
deepClean-log-execute-locked = Zablokowano: { $n }
deepClean-log-execute-lockedAfterSize = { $size }, zablokowano: { $n }
deepClean-locked-message =
    { $count ->
        [one] Pominięto { $count } zablokowany plik.
        [few] Pominięto { $count } zablokowane pliki.
       *[other] Pominięto { $count } zablokowanych plików.
    }
deepClean-locked-detail = Zamknij aplikacje, które ich używają, i wyczyść ponownie.
leftoverReview-groups-files = Pliki i foldery
leftoverReview-groups-registryKeys = Klucze rejestru
leftoverReview-groups-scheduledTasks = Zaplanowane zadania
leftoverReview-notRemoved = znaleziono, nie usunięto
leftoverReview-checkFailed = Nie udało się sprawdzić: { $label }.
leftoverReview-itemNote-valueOnly = Tylko wartość „{ $valueName }” — klucz, w którym się znajduje, jest współdzielony i pozostaje
leftoverReview-itemNote-uninstallEntry = Wpis „Dodaj lub usuń programy”
leftoverReview-destinations-quarantine-text = Wybrane elementy trafiają do kwarantanny, skąd możesz je przywrócić.
leftoverReview-destinations-quarantine-button = Usuń zaznaczone
leftoverReview-destinations-recycle-text = Wybrane pliki trafiają do kosza. Klucze rejestru są archiwizowane przed usunięciem.
leftoverReview-destinations-recycle-button = Usuń zaznaczone
leftoverReview-destinations-permanent-text = Wybrane pliki zostaną trwale usunięte i nie będzie można ich przywrócić. Klucze rejestru są archiwizowane przed usunięciem.
leftoverReview-destinations-permanent-button = Usuń trwale
leftoverReview-clean = Nie znaleziono pozostałości — czyste odinstalowanie.
leftoverReview-done = Gotowe
leftoverReview-foundWarning = Pozostałości pominięte przez dezinstalator: { $count }. Sprawdź je przed usunięciem.
leftoverReview-excludedNote = Pominięto foldery znajdujące się w Twoich wykluczeniach: { $count }.
leftoverReview-registryExcludedNote = Klucze rejestru pominięte, ponieważ są na liście wykluczeń: { $count }.
leftoverReview-itemsSelected = zaznaczonych elementów
leftoverReview-reclaimable = do odzyskania
leftoverReview-skip = Pomiń
leftoverReview-selectAll = Zaznacz wszystko
leftoverReview-clearAll = Wyczyść
leftoverReview-noneSelectedHint = Zaznacz co najmniej jeden element powyżej lub kliknij Pomiń.
uninstallModal-titleForce = Wymuś usunięcie { $name }
uninstallModal-titleNormal = Odinstaluj { $name }
uninstallModal-close = Zamknij
uninstallModal-stillWaiting = Nadal czekamy na dezinstalator. Możesz zamknąć to okno — dezinstalator dalej działa, a Prune nie będzie szukać pozostałości.
uninstallModal-runningWarning = Program { $name } jest obecnie uruchomiony. Zamknij go najpierw — dezinstalator zwykle kończy się niepowodzeniem przy otwartym programie i może pozostawić pliki, które następne uruchomienie odtworzy.
uninstallModal-orphanedWarning = { $reason } Windows będzie nadal go wyświetlać, dopóki wpis nie zostanie usunięty.
uninstallModal-stillInstalledWarning = Prune uruchomił dezinstalator programu { $name }, ale nadal jest on zainstalowany.
uninstallModal-doneStats-folders = foldery
uninstallModal-doneStats-files = pliki
uninstallModal-doneStats-registryKeys = klucze rejestru
uninstallModal-doneStats-registryValues = wartości rejestru
uninstallModal-brokenIntro = Prune wyszuka pliki i klucze rejestru pasujące do tej nazwy, w tym wpis „Dodaj lub usuń programy”, i pokaże Ci wszystko przed usunięciem czegokolwiek.
uninstallModal-searchForLabel = Szukaj
uninstallModal-searchHint = Wzięte z „{ $name }” bez wersji — instalatory nazywają foldery według produktu, a nie wydania. Edytuj, jeśli wyniki wyglądają błędnie.
uninstallModal-scanFailed = Skanowanie nie powiodło się: { $error }
uninstallModal-searchButton = Szukaj pozostałości
uninstallModal-normalIntro = To uruchamia własny dezinstalator { $name }, a następnie skanuje w poszukiwaniu wszystkiego, co po sobie pozostawia.
uninstallModal-uninstallFailed = Odinstalowanie nie powiodło się: { $error }
uninstallModal-startButton = Rozpocznij odinstalowywanie
uninstallModal-noWorkingUninstaller = Brak działającego dezinstalatora — zamiast tego wyszukiwanie po nazwie
uninstallModal-noUninstallCommand = Nie zarejestrowano polecenia odinstalowania
uninstallModal-progress-runningNative = Uruchamianie natywnego dezinstalatora
uninstallModal-progress-backingUpRegistry = Tworzenie kopii zapasowej rejestru
uninstallModal-progress-creatingRestorePoint = Tworzenie punktu przywracania
uninstallModal-progress-searchingLeftovers = Wyszukiwanie pozostałości
uninstallModal-progress-scanningLeftovers = Skanowanie pozostałości
uninstallModal-progress-checkingCommand = Sprawdzanie systemu plików, rejestru i zaplanowanych zadań…
uninstallModal-removing-quarantine-title = Przenoszenie do kwarantanny
uninstallModal-removing-quarantine-command = Nic nie jest usuwane — każdy element można przywrócić
uninstallModal-removing-recycle-title = Wysyłanie do kosza
uninstallModal-removing-recycle-command = W razie potrzeby przywróć je z kosza
uninstallModal-removing-permanent-title = Trwałe usuwanie
uninstallModal-removing-permanent-command = Tych nie można przywrócić
uninstallModal-noScan = Dezinstalator { $name } zakończył pracę. Skanowanie pozostałości jest wyłączone w Ustawieniach, więc nic więcej nie wyszukano.
uninstallModal-readyToScan-body = Jeśli dezinstalator programu { $name } jeszcze kończy pracę, poczekaj, aż się zamknie. Potem kliknij Skanuj pozostałości, aby znaleźć wszystko, co po nim zostało.
uninstallModal-readyToScan-scanButton = Skanuj pozostałości
uninstallModal-removalFailed = Usunięcie nie powiodło się: { $error }
uninstallModal-done = Gotowe
uninstallModal-summary-item =
    { $n ->
        [one] { $n } element
        [few] { $n } elementy
       *[other] { $n } elementów
    }
uninstallModal-failedFilesHeading =
    { $n ->
        [one] Nie udało się usunąć { $n } elementu:
       *[other] Nie udało się usunąć { $n } elementów:
    }
uninstallModal-failedRegistryKeysHeading =
    { $n ->
        [one] Nie udało się usunąć { $n } klucza rejestru
       *[other] Nie udało się usunąć { $n } kluczy rejestru
    }
uninstallModal-failedRegistryKeysNote = do tego zwykle wymagane jest uruchomienie Prune jako administrator:
uninstallModal-noRestorePoint = Nie utworzono punktu przywracania systemu ({ $reason }).
uninstallModal-quarantineStillWorks = Przywracanie z kwarantanny nadal działa.
uninstallModal-autoRemoveLeftovers = Automatycznie usuń wszystko, co znajdzie skanowanie, bez wcześniejszego przeglądania
batchUninstallModal-title =
    { $n ->
        [one] Odinstaluj { $n } program
        [few] Odinstaluj { $n } programy
       *[other] Odinstaluj { $n } programów
    }
batchUninstallModal-historyLabel = Odinstalowanie grupowe, programów: { $n }
batchUninstallModal-close = Zamknij
batchUninstallModal-cancel = Anuluj
batchUninstallModal-stillWaiting =
    { $more ->
        [true] Nadal czekamy na ten dezinstalator. Jego okno może znajdować się za oknem Prune. Wybierz „Zatrzymaj po tym”, aby po jego zakończeniu pominąć pozostałe programy.
       *[false] Nadal czekamy na ten dezinstalator. Jego okno może znajdować się za oknem Prune.
    }
batchUninstallModal-stopAfterThis = Zatrzymaj po tym
batchUninstallModal-stopping = Zatrzymywanie po tym…
batchUninstallModal-statusSkipped = pominięto
batchUninstallModal-stoppedNote = Zatrzymano przed ukończeniem. Nie uruchomiono: { $n }.
batchUninstallModal-registryOnlyIntro = Każda aplikacja jest usuwana przez Windows po kolei, a potem nie ma skanowania pozostałości: Windows usuwa własne dane aplikacji razem z nią.
batchUninstallModal-mixedIntro =
    { $hasStore ->
        [true] Własny dezinstalator każdego programu uruchamia się po kolei, a następnie Prune skanuje w poszukiwaniu tego, co po sobie zostawiają, i pokazuje Ci wszystko przed usunięciem czegokolwiek z tego. Aplikacje ze Sklepu są zamiast tego usuwane przez Windows, bez skanowania pozostałości potem.
       *[false] Własny dezinstalator każdego programu uruchamia się po kolei, a następnie Prune skanuje w poszukiwaniu tego, co po sobie zostawiają, i pokazuje Ci wszystko przed usunięciem czegokolwiek z tego.
    }
batchUninstallModal-oneAtATime = Po jednym na raz, ponieważ Windows zezwala tylko na jedną instalację lub odinstalowanie naraz. Niektóre dezinstalatory wyświetlą własne okna i zadadzą Ci pytania.
batchUninstallModal-storeWarning =
    { $count ->
        [one] Aplikacji ze Sklepu w tej partii nie można przywrócić z kwarantanny: po usunięciu aplikacja znika wraz z zapisanymi danymi, a odzyskanie jej oznacza ponowną instalację ze Sklepu.
       *[other] Aplikacji ze Sklepu w tej partii ({ $count }) nie można przywrócić z kwarantanny: po usunięciu aplikacja znika wraz z zapisanymi danymi, a odzyskanie jej oznacza ponowną instalację ze Sklepu.
    }
batchUninstallModal-runsBefore = uruchamia się przed { $name }
batchUninstallModal-reported = { $bytes } wg programu
batchUninstallModal-unknownSizeSuffix = , { $n } o nieznanym rozmiarze
batchUninstallModal-startButton = Rozpocznij odinstalowywanie
batchUninstallModal-status-waiting = oczekuje
batchUninstallModal-status-uninstalling = odinstalowywanie…
batchUninstallModal-status-removed = usunięto
batchUninstallModal-status-failed = niepowodzenie
batchUninstallModal-removingLine-quarantine = Przenoszenie pozostałości do kwarantanny…
batchUninstallModal-removingLine-recycle = Wysyłanie pozostałości do kosza…
batchUninstallModal-removingLine-permanent = Trwałe usuwanie pozostałości…
batchUninstallModal-scanningLine = Skanowanie pozostałości…
batchUninstallModal-readyToScan-body = Dezinstalatory, które zakończyły działanie: { $n }. Niektóre, zwłaszcza launchery gier, usuwają pliki w tle jeszcze po zamknięciu własnego okna. Jeśli nie masz pewności, poczekaj chwilę, a potem kliknij Skanuj pozostałości, aby sprawdzić, czy coś zostało.
batchUninstallModal-readyToScan-scanButton = Skanuj pozostałości
batchUninstallModal-uninstalledOf = Odinstalowano { $removed } z { $total }.
batchUninstallModal-failedHeading = Nie udało się odinstalować programów: { $n }. Pozostawiono je bez zmian:
batchUninstallModal-removeLeftoversFailed = Nie udało się usunąć pozostałości: { $error }
batchUninstallModal-noScanSettingsOff = Skanowanie pozostałości jest wyłączone w Ustawieniach, więc niczego nie wyszukano.
batchUninstallModal-noScanStore = Po aplikacji ze Sklepu nie ma skanowania pozostałości: Windows usuwa własne dane aplikacji razem z nią.
batchUninstallModal-done = Gotowe
batchUninstallModal-summary-recycle = Odinstalowano { $programs } i wysłano { $items } do kosza, zwalniając { $freed }.
batchUninstallModal-summary-permanent = Odinstalowano { $programs } i trwale usunięto { $items }, zwalniając { $freed }.
batchUninstallModal-summary-quarantine = Odinstalowano { $programs } i przeniesiono { $items } do kwarantanny, zwalniając { $freed }.
batchUninstallModal-summary-programs =
    { $n ->
        [one] { $n } program
        [few] { $n } programy
       *[other] { $n } programów
    }
batchUninstallModal-summary-items =
    { $n ->
        [one] { $n } pozostałość
       *[other] { $n } pozostałości
    }
batchUninstallModal-noRestorePoint = Nie utworzono punktu przywracania systemu ({ $reason }).
batchUninstallModal-restorePointFallback = niedostępne
batchUninstallModal-quarantineNote = Wszystko powyższe wciąż znajduje się w kwarantannie i można to przywrócić.
batchUninstallModal-failedRegistryKeys =
    { $n ->
        [one] Nie udało się usunąć { $n } klucza rejestru — do tego zwykle wymagane jest uruchomienie Prune jako administrator.
       *[other] Nie udało się usunąć { $n } kluczy rejestru — do tego zwykle wymagane jest uruchomienie Prune jako administrator.
    }
bugReport-title = Zgłoś błąd
bugReport-intro = Otwiera w serwisie GitHub gotowe, wypełnione zgłoszenie. Prune sam niczego nie wysyła, a wszystko zobaczysz, zanim gdziekolwiek trafi.
bugReport-summaryLabel = Podsumowanie (opcjonalnie)
bugReport-detailsLabel = Co poszło nie tak?
bugReport-detailsPlaceholder = Opisz, jakie kroki wykonano, czego oczekiwano i co stało się zamiast tego.
bugReport-includedHeading = Co zostanie dołączone
bugReport-includedText = Tekst, który tu wpiszesz
bugReport-includedVersion = Wersja Prune
bugReport-includedWindows = Wersja Windows
bugReport-includedArch = Architektura
bugReport-includedProgramsFound = Znalezione zainstalowane programy: { $count }
bugReport-includedNothingElse = Nic więcej nie jest zbierane: żadnych ścieżek plików ani nazwy użytkownika — tylko liczba zainstalowanych programów, gdy tylko stanie się znana.
bugReport-publicNote = Zgłoszenia w serwisie GitHub są publiczne, więc nie wklejaj niczego prywatnego. Aby opublikować zgłoszenie, potrzebujesz bezpłatnego konta GitHub.
bugReport-cancel = Anuluj
bugReport-open = Otwórz w serwisie GitHub
bugReport-opening = Otwieranie…
bugReport-opened = Zgłoszenie powinno teraz otworzyć się w przeglądarce w serwisie GitHub. Aby je wysłać, opublikuj je tam. Jeśli nic się nie otworzyło, skopiuj zgłoszenie i wklej je do nowego zgłoszenia na GitHubie.
bugReport-close = Zamknij
bugReport-failed = Nie udało się otworzyć zgłoszenia
bugReport-copy = Kopiuj zgłoszenie
bugReport-copied = Skopiowano
bugReport-discardPrompt = Porzucić to zgłoszenie?
bugReport-keepWriting = Wróć do pisania
bugReport-discard = Porzuć
shortcutsModal-title = Skróty klawiszowe
shortcutsModal-close = Zamknij
shortcutsModal-or = lub
shortcutsModal-footer = Skróty nie działają, gdy piszesz w polu tekstowym, więc Ctrl+F nadal działa w polu wyszukiwania, w którym już jesteś.
shortcutsModal-actions-focusSearch = Ustaw fokus na polu wyszukiwania
shortcutsModal-actions-openSettings = Otwórz ustawienia
shortcutsModal-actions-showThisList = Pokaż tę listę
shortcutsModal-actions-closeDialog = Zamknij okno dialogowe
shortcutsModal-actions-moveBetweenControls = Przechodzenie między elementami sterującymi; wewnątrz okna dialogowego fokus pozostaje w nim
shortcutsModal-actions-zoomInOut = Powiększ lub pomniejsz tekst
shortcutsModal-actions-zoomReset = Przywróć rozmiar tekstu
shortcutsModal-actions-goToScreen = Przejdź do ekranu (w kolejności paska bocznego)
themeToggle-optionSystem = System
themeToggle-optionLight = Jasny
themeToggle-optionDark = Ciemny
toastHost-dismiss = Odrzuć powiadomienie
updateButton-restartToUpdate = Uruchom ponownie, aby zaktualizować do Prune { $version }
updateButton-updateTo = Zaktualizuj do Prune { $version }
updateButton-downloadProgress = Postęp pobierania
updateButton-restarting = Ponowne uruchamianie…
updateButton-restartToUpdateShort = Uruchom ponownie, aby zaktualizować do { $version }
updateButton-updateToShort = Zaktualizuj do { $version }
updateButton-couldNotUpdate = Nie udało się zaktualizować do { $version }
updateButton-openDownloadPage = Otwórz stronę pobierania
updateButton-tryAgain = Spróbuj ponownie
app-installedApplications = Aplikacje
app-applicationsSummary = Zainstalowane aplikacje: { $count } · { $size }
app-applicationsSummaryFiltered = Pokazano { $shown } z { $total } · { $size }
app-removeStoreApp = Usuń { $name }
diskMapV3-large-tooLarge = Dysk zawiera więcej plików, niż Prune może obsłużyć w jednym skanowaniu. Użyj „{ $a }”, aby skanować go folder po folderze, lub wyklucz duże foldery w Ustawieniach.
diskMapV3-large-foldedNote = Każdy folder wyświetla swoje { $a } największych plików; pozostałe { $b } plików zsumowano w jednym wierszu na folder. Nadal są wliczane do wszystkich sum i zestawień według typu pliku.
diskMapV3-large-foldedFloorNote = Ten dysk zawiera tak wiele plików, że osobno wyświetlane są tylko pliki o rozmiarze { $b } lub większe; pozostałe { $a } plików zsumowano w jednym wierszu na folder. Nadal są wliczane do wszystkich sum i zestawień według typu pliku.
diskMapV3-drives-label = Dyski
diskMapV3-drives-system = Systemowy
diskMapV3-drives-removable = Wymienny
diskMapV3-drives-usage = Użyto { $a } z { $b }
diskMapV3-drives-scanned = Przeskanowano
diskMapV3-drives-alsoScan = Skanuj także te dyski
diskMapV3-drives-alsoScanNote = Dyski skanowane razem korzystają z jednego monitu administratora.
diskMapV3-drives-notNtfs = Szybko skanować można tylko dyski NTFS.
diskMapV3-drives-failed = Nie udało się przeskanować { $a }: { $b }
diskMapV3-elevation-runningAsAdmin = Prune działa jako administrator, więc to skanowanie startuje bez monitu.
diskMapV3-elevation-why = Windows pozwala bezpośrednio czytać indeks plików dysku tylko administratorom i to właśnie sprawia, że to skanowanie jest szybkie.
diskMapV3-elevation-restartHint = Uruchom Prune ponownie jako administrator raz, a kolejne szybkie skanowania nie będą wymagały monitu.
diskMapV3-elevation-restartButton = Uruchom Prune ponownie jako administrator
diskMapV3-elevation-restarting = Ponowne uruchamianie…
diskMapV3-elevation-restartDeclined = Nie zatwierdzono — Prune działa nadal jak wcześniej.
diskMapV3-elevation-restartFailed = Nie udało się uruchomić ponownie jako administrator: { $a }
diskMapV3-columns-allocated = Przydzielone
diskMapV3-columns-name = Nazwa
diskMapV3-totals-line = { $a } policzone · { $b } na dysku · { $c } zajęte na woluminie
diskMapV3-totals-lineNoVolume = { $a } policzone · { $b } na dysku
diskMapV3-totals-hardLinkNote = { $a } plików z wieloma nazwami jest liczonych tylko raz.
diskMapV3-filesView-sortBy = Sortuj według
diskMapV3-search-label = Szukaj nazw
diskMapV3-search-placeholder = Tekst, * ? lub /regex/
diskMapV3-search-clear = Wyczyść wyszukiwanie
diskMapV3-search-invalid = Ten wzorzec jest nieprawidłowy.
diskMapV3-search-noMatches = Nic tutaj nie pasuje do "{ $a }".
diskMapV3-export-csv = Eksportuj CSV
diskMapV3-export-png = Zapisz mapę jako PNG
diskMapV3-export-failed = Eksport się nie powiódł: { $a }
diskMapV3-export-done = Wyeksportowano: { $a }
diskMapV3-menu-properties = Właściwości
diskMapV3-menu-exclude = Wyklucz ten folder
diskMapV3-props-path = Ścieżka
diskMapV3-props-type = Typ
diskMapV3-props-close = Zamknij
diskMapV3-toasts-excluded = { $a } będzie pomijany w przyszłych skanowaniach.
diskMapV3-toasts-alreadyExcluded = { $a } jest już wykluczony.
diskMapV3-toasts-excludeFailed = Nie udało się zapisać wykluczenia.
diskMapV3-saved-title = Zapisane skany
diskMapV3-saved-nameField = Nazwa tego skanu
diskMapV3-saved-save = Zapisz bieżący skan
diskMapV3-saved-saving = Zapisywanie…
diskMapV3-saved-saved = Zapisano skan "{ $a }".
diskMapV3-saved-nothingToSave = Najpierw przeskanuj dysk, a potem zapiszesz go tutaj.
diskMapV3-saved-empty = Brak zapisanych skanów.
diskMapV3-saved-load = Otwórz
diskMapV3-saved-delete = Usuń
diskMapV3-saved-deleteConfirm = Usunąć "{ $a }" na stałe?
diskMapV3-saved-selectForCompare = Wybierz { $a } do porównania
diskMapV3-saved-compare = Porównaj zaznaczone
diskMapV3-saved-pickTwo = Wybierz dwa skany do porównania.
diskMapV3-saved-partial = Częściowy
diskMapV3-saved-viewing = Przeglądasz zapisany skan "{ $a }" z dnia { $b }. To nie jest obecny stan dysku.
diskMapV3-saved-closeView = Wróć do bieżącego skanu
diskMapV3-saved-failed = Zapisane skany: { $a }
diskMapV3-compare-title = Od "{ $a }" do "{ $b }"
diskMapV3-compare-total = Łączna zmiana: { $a }
diskMapV3-compare-grew = Najbardziej urosły
diskMapV3-compare-shrank = Najbardziej zmalały
diskMapV3-compare-added = Nowe foldery
diskMapV3-compare-removed = Usunięte foldery
diskMapV3-compare-none = Nic w tej grupie.
diskMapV3-compare-back = Wróć do listy
diskMapV3-compare-loading = Porównywanie…
diskMapV3-crawl-note = Czyta każdy folder po kolei. Cały dysk zajmuje chwilę: wyniki pojawiają się na bieżąco, a w dowolnym momencie możesz przerwać i zachować to, co odczytano.
diskMapV3-crawl-limit = Nie wymaga uprawnień. Cały dysk trwa znacznie dłużej niż szybkie skanowanie, ale wyniki widać na bieżąco i można przerwać w dowolnej chwili.
diskMapV3-crawl-partialNote = Pokazuje to, co dotąd odczytano. Rozmiary rosną do zakończenia skanowania.
deepCleanV3-cache-lastMeasured = Ostatni pomiar: { $a }
deepCleanV3-cache-usingLastScan = Wyświetlono ostatnie skanowanie. Skanuj ponownie, aby zmierzyć jeszcze raz.
deepCleanV3-cache-confirmNote = Rozmiary pochodzą z ostatniego skanowania. Każdy element jest sprawdzany ponownie podczas czyszczenia.
deepCleanV3-cache-filesNeedRescan = Lista największych plików wymaga nowego skanowania.
deepCleanV3-cache-cleanedRescan = Wyczyszczono — skanuj ponownie, aby zmierzyć
deepCleanV3-overwrite-title = Nadpisz pliki przed usunięciem
deepCleanV3-overwrite-description = Gdy Prune usuwa coś bezpowrotnie (Usuń od razu lub Usuń trwale po odinstalowaniu), najpierw nadpisuje zawartość pliku. Jest to wolniejsze i niewiarygodne na dyskach SSD, w systemach plików z kopiowaniem przy zapisie lub księgowaniem oraz w folderach synchronizowanych lub objętych kopią zapasową. Nie dotyczy kwarantanny ani kosza.
deepCleanV3-overwrite-passes = Liczba przebiegów nadpisywania
deepCleanV3-overwrite-pass1 = 1 przebieg (zera)
deepCleanV3-overwrite-pass3 = 3 przebiegi (dane losowe)
deepCleanV3-shred-open = Niszcz pliki…
deepCleanV3-shred-title = Niszczenie plików i folderów
deepCleanV3-shred-intro = Wybierz pliki lub foldery do nadpisania i usunięcia. Zniszczonych elementów nie można odzyskać, a omijają one kwarantannę i kosz.
deepCleanV3-shred-chooseFiles = Wybierz pliki…
deepCleanV3-shred-chooseFolders = Wybierz foldery…
deepCleanV3-shred-dropHint = Lub upuść tutaj pliki i foldery
deepCleanV3-shred-typeLabel = Ścieżki, po jednej w wierszu
deepCleanV3-shred-add = Dodaj do listy
deepCleanV3-shred-remove = Usuń { $a } z listy
deepCleanV3-shred-empty = Nic jeszcze nie wybrano.
deepCleanV3-shred-continue = Dalej
deepCleanV3-shred-ssdNote = Nadpisywanie jest zawodne na dyskach SSD, w systemach plików z kopiowaniem przy zapisie lub księgowaniem oraz w folderach synchronizowanych lub objętych kopią zapasową.
deepCleanV3-shred-confirmTitle = Zniszczyć je trwale?
deepCleanV3-shred-confirmBody = Pliki do zniszczenia: { $a } ({ $b }). Ich zawartości nie da się odzyskać i nic nie trafia do kwarantanny ani kosza.
deepCleanV3-shred-truncated = Plików jest tak dużo, że liczenie zatrzymało się wcześniej. Rzeczywista liczba jest większa.
deepCleanV3-shred-refusedHeading = Pominięto, bo są chronione: { $a }
deepCleanV3-shred-confirmButton = Zniszcz trwale
deepCleanV3-shred-running = Niszczenie…
deepCleanV3-shred-progress = Zniszczone pliki: { $a } ({ $b })
deepCleanV3-shred-resultDone = Gotowe. Zniszczone pliki: { $a } ({ $b }).
deepCleanV3-shred-resultStopped = Zatrzymano. Zniszczone pliki: { $a } ({ $b }).
deepCleanV3-shred-failedHeading = Nie udało się zniszczyć: { $a }
deepCleanV3-shred-done = Gotowe
deepCleanV3-shred-error = Niszczenie nie powiodło się: { $a }
deepCleanV3-wipe-body = Nadpisuje wolne miejsce na wybranym dysku, a potem usuwa plik wypełniający, dzięki czemu wcześniej usuniętych plików nie da się odzyskać. Nie zwalnia miejsca.
deepCleanV3-wipe-driveLabel = Dysk do nadpisania
deepCleanV3-wipe-driveOption = { $a } · { $b } wolne z { $c }
deepCleanV3-wipe-progressPass = Przebieg { $a } z { $b }: zapisywanie danych losowych… { $c } z { $d }
deepCleanV3-wipe-resultRandom = Wolne miejsce nadpisano danymi losowymi ({ $a }) w { $b } przebiegach, po czym plik wypełniający usunięto. Nie zwolniono miejsca.
deepCleanV3-wipe-resultRandomStopped = Zatrzymano po zapisaniu danych losowych ({ $a }) w wolnym miejscu. Plik wypełniający usunięto.
deepCleanV3-locked-scheduled = Zablokowane pliki, które zostaną usunięte przy następnym restarcie: { $a }.
deepCleanV3-locked-needsAdmin = Nie udało się zaplanować usunięcia niektórych zablokowanych plików przy restarcie, ponieważ wymaga to uprawnień administratora.
deepCleanV3-protected-banner =
    { $a ->
        [one] { $a } element jest chroniony przez system Windows. Nie można go zmierzyć ani wyczyścić, nawet jako administrator.
        [few] { $a } elementy są chronione przez system Windows. Nie można ich zmierzyć ani wyczyścić, nawet jako administrator.
       *[other] { $a } elementów jest chronionych przez system Windows. Nie można ich zmierzyć ani wyczyścić, nawet jako administrator.
    }
deepCleanV3-protected-item = chronione
deepCleanV3-files-show = Pokaż pliki w: { $a }
deepCleanV3-files-hide = Ukryj pliki w: { $a }
deepCleanV3-files-heading = Najpierw największe pliki: pokazano { $a } z { $b }
deepCleanV3-files-biggest = Największe: { $a }
deepCleanV3-custom-category = Własne
deepCleanV3-custom-ruleName = Własne lokalizacje
deepCleanV3-custom-ruleDescription = Pliki i foldery dodane przez Ciebie w Ustawieniach.
deepCleanV3-custom-description = Dodaj do Głębokiego czyszczenia pliki, foldery lub wzorce, takie jak D:\Games\Cache\*.tmp. Pojawią się jako osobna reguła, nigdy domyślnie zaznaczona, i nadal będą respektować Twoje wykluczenia, ochronę ostatnich plików oraz chronione miejsca.
deepCleanV3-custom-ariaLabel = Lokalizacja do dodania
deepCleanV3-custom-remove = Przestań czyścić { $a }
deepCleanV3-custom-empty = Brak własnych lokalizacji.
deepCleanV3-custom-error-empty = Najpierw wpisz ścieżkę.
deepCleanV3-custom-error-relative = Wpisz pełną ścieżkę, na przykład D:\Games\Cache, lub zacznij od zmiennej, takiej jak %LOCALAPPDATA%.
deepCleanV3-custom-error-climb = Ścieżka zawierająca .. jest niedozwolona.
deepCleanV3-custom-error-protected = To miejsce chronione (Windows, Program Files, cały dysk lub profil użytkownika).
deepCleanV3-custom-error-wildcard = Umieść * niżej, wewnątrz folderu (D:\Games\Cache\*), a nie na szczycie dysku.
deepCleanV3-custom-error-long = Ta ścieżka jest za długa.
deepCleanV3-custom-error-failed = Nie udało się zapisać: { $a }
deepCleanV3-imported-title = Zaimportowane cleanery
deepCleanV3-imported-description = Zaimportuj plik cleanera (.xml). Prune przenosi jego opcje usuwania i dokładnie informuje, co pominął. Zaimportowane reguły nigdy nie są domyślnie zaznaczone i omijają chronione miejsca.
deepCleanV3-imported-button = Importuj cleaner…
deepCleanV3-imported-empty = Brak zaimportowanych cleanerów.
deepCleanV3-imported-meta = Zaimportowane opcje: { $a }
deepCleanV3-imported-remove = Usuń { $a }
deepCleanV3-imported-badge = Zaimportowano
deepCleanV3-imported-reportDone = Zaimportowano { $a }. Opcje: { $b } zaimportowano, { $c } pominięto. Akcje: { $d } zaimportowano, { $e } pominięto.
deepCleanV3-imported-reportNothing = Z { $a } nic nie zaimportowano. Pominięte opcje: { $b }. Pominięte akcje: { $c }.
deepCleanV3-imported-skip-command = Nieobsługiwane polecenie { $a }: { $b }
deepCleanV3-imported-skip-search = Nieobsługiwany typ wyszukiwania { $a }: { $b }
deepCleanV3-imported-skip-filter = Akcje z filtrem wyrażenia regularnego: { $b }
deepCleanV3-imported-skip-os = Przeznaczone dla innego systemu ({ $a }): { $b }
deepCleanV3-imported-skip-variable = Nieznana zmienna { $a }: { $b }
deepCleanV3-imported-skip-path = Nieużyteczne lub niebezpieczne ścieżki: { $b }
deepCleanV3-imported-error-tooLarge = Ten plik jest zbyt duży jak na cleaner.
deepCleanV3-imported-error-notXml = To nie jest prawidłowy XML.
deepCleanV3-imported-error-notCleaner = To nie jest plik cleanera.
deepCleanV3-imported-error-noId = Ten cleaner nie ma identyfikatora.
deepCleanV3-imported-error-failed = Nie udało się zaimportować: { $a }
uninstallerV3-scanMode-label = Skanowanie pozostałości
uninstallerV3-scanMode-safe = Bezpieczny
uninstallerV3-scanMode-moderate = Umiarkowany
uninstallerV3-scanMode-advanced = Zaawansowany
uninstallerV3-scanMode-safeHint = Tylko własny folder instalacyjny programu i jego klucz rejestru.
uninstallerV3-scanMode-moderateHint = Zwykłe miejsca, dopasowanie po nazwie. Zalecane.
uninstallerV3-scanMode-advancedHint = Przeszukuje znacznie więcej miejsc, na kilka poziomów w głąb folderów. Znajduje więcej, ale więcej wymaga uważnego przejrzenia. Wolniej.
uninstallerV3-review-services = Usługi
uninstallerV3-review-tier-certain = Pewne
uninstallerV3-review-tier-likely = Prawdopodobne
uninstallerV3-review-tier-possible = Możliwe
uninstallerV3-review-tier-certainHint = Wewnątrz własnego folderu programu lub wskazane przez jego własne wpisy.
uninstallerV3-review-tier-likelyHint = Nazwane od programu.
uninstallerV3-review-tier-possibleHint = Dopasowane tylko do nazwy wydawcy lub jednego słowa z nazwy programu. Niezaznaczone; sprawdź każdy element.
uninstallerV3-review-protectedNote = Pominięto, ponieważ należą do systemu Windows lub innych zainstalowanych programów: { $n }.
uninstallerV3-review-truncatedNote = Wyszukiwanie zatrzymano wcześniej, aby było szybkie, więc może być tego więcej.
uninstallerV3-tasks-removed = Usunięte zaplanowane zadania: { $n }. Ich definicje zapisano w sekcji Kopie zapasowe na ekranie Kwarantanna, skąd można je przywrócić.
uninstallerV3-tasks-failedHeading = Zaplanowane zadania, których nie udało się usunąć: { $n }
uninstallerV3-forced-button = Wymuszone odinstalowanie…
uninstallerV3-forced-title = Wymuszone odinstalowanie
uninstallerV3-forced-modalTitle = Wymuszone odinstalowanie: { $n }
uninstallerV3-forced-intro = Dla oprogramowania, którego nie ma na liście lub którego dezinstalator zniknął. Podaj nazwę, wybierz folder instalacji albo jedno i drugie, a Prune dokładnie przeszuka to, co zostało. Wszystko przeglądasz, zanim cokolwiek zostanie usunięte.
uninstallerV3-forced-nameLabel = Nazwa programu
uninstallerV3-forced-namePlaceholder = Opcjonalne, jeśli wybierzesz folder
uninstallerV3-forced-folderLabel = Folder instalacji
uninstallerV3-forced-folderPlaceholder = Opcjonalne, jeśli podasz nazwę
uninstallerV3-forced-browse = Przeglądaj…
uninstallerV3-forced-continue = Dalej
uninstallerV3-forced-needOne = Aby kontynuować, wpisz nazwę lub wybierz folder.
uninstallerV3-forced-pickFailed = Nie można otworzyć okna wyboru folderu: { $m }
uninstallerV3-forced-scanIntro = Prune wyszuka pliki, wpisy rejestru i zaplanowane zadania pasujące do tej nazwy i folderu. Nic nie zostanie usunięte, dopóki tego nie przejrzysz.
uninstallerV3-forced-folderLine = Folder: { $f }
uninstallerV3-monitor-button = Zainstaluj z monitorowaniem…
uninstallerV3-monitor-title = Instalacja z monitorowaniem
uninstallerV3-monitor-intro = Wybierz instalator. Prune zapisuje, co jest na tym komputerze, uruchamia instalator i zapisuje ponownie. Późniejsze odinstalowanie programu usunie dokładnie to, co dodał instalator. Wszystko inne, co zmieni się w międzyczasie, może trafić do zapisu, więc nie używaj komputera do innych zadań.
uninstallerV3-monitor-installerLabel = Instalator
uninstallerV3-monitor-installerPlaceholder = Plik .exe lub .msi
uninstallerV3-monitor-start = Rozpocznij monitorowanie
uninstallerV3-monitor-starting = Tworzenie migawki „przed”. Może to potrwać minutę.
uninstallerV3-monitor-installing = Instalator działa. Zainstaluj program jak zwykle; Prune czeka.
uninstallerV3-monitor-exited = Instalator został zamknięty. Jeśli program nadal instaluje się w tle, poczekaj na zakończenie, a następnie naciśnij Instalacja zakończona.
uninstallerV3-monitor-analyzing = Porównywanie tego komputera z migawką „przed”…
uninstallerV3-monitor-doneInstalling = Instalacja zakończona
uninstallerV3-monitor-cancel = Anuluj monitorowanie
uninstallerV3-monitor-doneLinked = Zapisano instalację programu { $n }. W Aplikacjach ma teraz znacznik Monitorowany.
uninstallerV3-monitor-doneUnlinked = Instalator nie dodał wpisu w sekcji Dodaj lub usuń programy, więc ten zapis nie jest powiązany z żadnym programem. Możesz go usunąć poniżej.
uninstallerV3-monitor-doneCounts = Zapisano: { $f } plików i folderów, { $k } wpisów rejestru, { $t } zaplanowanych zadań, { $s } usług.
uninstallerV3-monitor-partialNote = Migawka zatrzymała się wcześniej, aby była szybka, więc zapis może być niekompletny.
uninstallerV3-monitor-failed = Monitorowanie zatrzymane: { $m }
uninstallerV3-monitor-tracesHeading = Zapisane instalacje
uninstallerV3-monitor-traceCounts = { $f } plików i folderów, { $k } wpisów rejestru
uninstallerV3-monitor-deleteTrace = Usuń
uninstallerV3-monitor-deleteTraceFor = Usuń zapis programu { $n }
uninstallerV3-monitor-unlinked = Niepowiązane z programem
uninstallerV3-monitor-badge = Monitorowany
uninstallerV3-monitor-menuDelete = Usuń ślad instalacji
uninstallerV3-monitor-traceDeleted = Ślad instalacji usunięty
uninstallerV3-monitor-traceDeleteFailed = Nie można usunąć śladu instalacji
uninstallerV3-monitor-pickFailed = Nie można otworzyć okna wyboru pliku: { $m }
uninstallerV3-monitor-startFailed = Nie można rozpocząć monitorowania: { $m }
uninstallerV3-monitor-traceFile-import = Importuj…
uninstallerV3-monitor-traceFile-exportAll = Eksportuj wszystko
uninstallerV3-monitor-traceFile-export = Eksportuj
uninstallerV3-monitor-traceFile-exportFor = Eksportuj zapis programu { $n }
uninstallerV3-monitor-traceFile-hint = Eksport zapisuje te zapisy w pliku .prunetraces. Import przywraca je na tym komputerze albo na innym z tymi samymi programami.
uninstallerV3-monitor-traceFile-empty = Nie zapisano jeszcze żadnych instalacji.
uninstallerV3-monitor-traceFile-notInstalled = Nie zainstalowano tutaj
uninstallerV3-monitor-traceFile-importedToast = Zaimportowane ślady instalacji: { $i }. Już tu były, pominięte: { $s }. Odrzucone: { $r }.
uninstallerV3-monitor-traceFile-importFailed = Nie można zaimportować pliku: { $m }
uninstallerV3-monitor-traceFile-exportFailed = Nie można wyeksportować: { $m }
uninstallerV3-monitor-traceFile-error-tooLarge = Ten plik jest za duży, by był plikiem śladów instalacji (limit to 16 MB).
uninstallerV3-monitor-traceFile-error-notJson = Ten plik nie jest plikiem śladów instalacji: nie jest czytelnym JSON-em.
uninstallerV3-monitor-traceFile-error-notTraceFile = Ten plik nie jest plikiem śladów instalacji wyeksportowanym przez Prune.
uninstallerV3-monitor-traceFile-error-newerVersion = Ten plik wyeksportowała nowsza wersja Prune. Zaktualizuj Prune, aby go zaimportować.
uninstallerV3-monitor-traceFile-error-tooMany = Ten plik zawiera ponad 1000 śladów instalacji, więcej, niż Prune importuje naraz.
uninstallerV3-hunter-button = Łowca
uninstallerV3-hunter-title = Łowca
uninstallerV3-hunter-intro = Prune minimalizuje się, a u góry ekranu pojawia się mały celownik. Przeciągnij go na dowolne okno i upuść, a Prune powie, do którego programu należy okno. W tym oknie nic nie jest klikane. Esc lub × na celowniku anuluje.
uninstallerV3-hunter-start = Rozpocznij polowanie
uninstallerV3-hunter-hunting = Przeciągnij celownik na dowolne okno i upuść. Esc anuluje.
uninstallerV3-hunter-cancel = Anuluj polowanie
uninstallerV3-hunter-cancelled = Polowanie anulowane.
uninstallerV3-hunter-noWindow = Nie udało się ustalić, które to okno.
uninstallerV3-hunter-nothing = Nie ma tu nic do rozpoznania. Upuść celownik na oknie programu, a nie na pulpicie czy pasku zadań.
uninstallerV3-hunter-unreadable = Prune nie mógł odczytać programu za tym oknem. Okno uruchomione jako administrator można odczytać tylko wtedy, gdy Prune też działa jako administrator.
uninstallerV3-hunter-needsApp = Polowanie działa w aplikacji desktopowej Prune, nie w przeglądarce internetowej.
uninstallerV3-hunter-widgetHint = Przeciągnij na okno
uninstallerV3-hunter-widgetCancel = Anuluj
uninstallerV3-hunter-failed = Nie udało się uruchomić polowania: { $m }
uninstallerV3-hunter-belongsTo = To okno należy do zainstalowanego programu { $n }.
uninstallerV3-hunter-notInstalled = Programu tego okna nie ma na liście zainstalowanych programów. Może być przenośny albo jego wpis zniknął.
uninstallerV3-hunter-isPrune = To sam Prune.
uninstallerV3-hunter-disableStartup = Nie uruchamiaj { $n } razem z Windows
uninstallerV3-hunter-startupDisabled = { $n } nie będzie już uruchamiany razem z Windows.
uninstallerV3-hunter-startupFailed = Nie można zmienić wpisu autostartu: { $m }
uninstallerV3-hunter-endProcess = Zakończ proces
uninstallerV3-hunter-endConfirm = Niezapisana praca w nim zostanie utracona.
uninstallerV3-hunter-endNow = Zakończ teraz
uninstallerV3-hunter-keep = Zostaw uruchomiony
uninstallerV3-hunter-ended = Zakończono { $n }.
uninstallerV3-hunter-endFailed = Nie można zakończyć procesu: { $m }
uninstallerV3-hunter-again = Poluj ponownie
uninstallerV3-backups-tab = Kopie zapasowe
uninstallerV3-backups-intro = Co Prune zapisał, zanim zmienił coś, co nie ma kosza: pełne eksporty rejestru przed odinstalowaniem oraz definicje usuniętych zaplanowanych zadań. Kwarantanna przechowuje pozostałe pliki i klucze.
uninstallerV3-backups-emptyHeading = Brak kopii zapasowych
uninstallerV3-backups-emptyBody = Włącz w Ustawieniach kopię rejestru przed odinstalowaniem albo usuń zaplanowane zadanie, a kopia pojawi się tutaj.
uninstallerV3-backups-kindRegistry = Eksport rejestru
uninstallerV3-backups-kindTask = Zaplanowane zadania
uninstallerV3-backups-items = Elementów: { $n }
uninstallerV3-backups-restoring = Przywracanie…
uninstallerV3-backups-confirmRestoreRegistry = To ponownie importuje zapisany eksport rejestru. Dane są scalane: to, co zawiera kopia, zostaje przywrócone, a nic z dodanych od tego czasu nie jest usuwane. Klucze dla całego komputera mogą wymagać zgody administratora. Duże eksporty mogą trwać minutę.
uninstallerV3-backups-confirmRestoreTask = To ponownie rejestruje zapisane zaplanowane zadania. Zadanie wymagające uprawnień administratora poprosi o zgodę.
uninstallerV3-backups-restoreNow = Przywróć teraz
uninstallerV3-backups-confirmDelete = Usunąć tę kopię zapasową na stałe? Później nie będzie można jej przywrócić.
uninstallerV3-backups-deleteNow = Usuń kopię
uninstallerV3-backups-restored = Elementy przywrócone z kopii { $n }: { $c }.
uninstallerV3-backups-failedHeading = Nie przywrócono: { $n }
uninstallerV3-backups-loadError = Nie można wczytać kopii zapasowych: { $m }
uninstallerV3-history-tab = Historia
uninstallerV3-history-count = Zapisane odinstalowania: { $n }
uninstallerV3-history-emptyHeading = Nie zapisano jeszcze żadnych odinstalowań
uninstallerV3-history-emptyBody = Każdy program odinstalowany w Prune jest tu wymieniony wraz z wynikiem skanowania pozostałości.
uninstallerV3-history-clear = Wyczyść historię
uninstallerV3-history-clearConfirm = Usunąć wszystkie wpisy? Nie można tego cofnąć.
uninstallerV3-history-clearNow = Usuń wszystko
uninstallerV3-history-selectPrompt = Wybierz wpis, aby zobaczyć szczegóły.
uninstallerV3-history-details = Szczegóły
uninstallerV3-history-loadError = Nie można wczytać historii: { $m }
uninstallerV3-history-viewAll = Pokaż całą historię
uninstallerV3-history-kind-uninstall = Odinstalowanie
uninstallerV3-history-kind-forced = Wymuszone odinstalowanie
uninstallerV3-history-kind-store = Aplikacja ze Sklepu
uninstallerV3-history-kind-batch = Zbiorcze odinstalowanie
uninstallerV3-history-kind-chocolatey = Pakiet Chocolatey
uninstallerV3-history-kind-feature = Funkcja systemu Windows
uninstallerV3-history-kind-update = Aktualizacja systemu Windows
uninstallerV3-history-outcome-uninstalled = Odinstalowano
uninstallerV3-history-outcome-removed = Pozostałości usunięte
uninstallerV3-history-outcome-partial = Usunięto częściowo
uninstallerV3-history-destination-quarantine = Kwarantanna
uninstallerV3-history-destination-recycle = Kosz
uninstallerV3-history-destination-permanent = Usunięto trwale
uninstallerV3-history-field-date = Data
uninstallerV3-history-field-kind = Typ
uninstallerV3-history-field-outcome = Wynik
uninstallerV3-history-field-found = Znalezione pozostałości
uninstallerV3-history-field-removed = Usunięte pozostałości
uninstallerV3-history-field-freed = Zwolnione miejsce
uninstallerV3-history-field-destination = Przeniesiono do
uninstallerV3-history-field-tasks = Usunięte zaplanowane zadania
uninstallerV3-history-field-restorePoint = Punkt przywracania
uninstallerV3-history-field-registryBackup = Kopia rejestru
uninstallerV3-history-field-quarantineBatch = Partia kwarantanny
uninstallerV3-history-restoreCreated = Utworzono
uninstallerV3-history-restoreNotCreated =
    { $r ->
        [none] Nie utworzono
       *[other] Nie utworzono ({ $r })
    }
uninstallerV3-extensions-manage = Kopiuj adres strony
uninstallerV3-extensions-manageAria = Kopiuj adres strony rozszerzenia { $n }
uninstallerV3-extensions-copied = Skopiowano adres strony rozszerzenia. Wklej go w pasku adresu przeglądarki { $b }. Prune nie może samodzielnie usunąć rozszerzenia; usuń je tam.
uninstallerV3-extensions-failed = Nie można skopiować adresu strony
runAsAdminV3-title = Zawsze uruchamiaj jako administrator
runAsAdminV3-description = Za każdym razem uruchamia Prune z uprawnieniami administratora, używając ustawienia Windows „Uruchom ten program jako administrator” dla tej kopii Prune. Szybkie skanowanie Mapy dysku, pozostałości w całym komputerze i zaplanowane zadania nie wymagają wtedy dodatkowych potwierdzeń. Możesz to tutaj wyłączyć w dowolnej chwili.
runAsAdminV3-costsHeading = Jaki jest koszt
runAsAdminV3-costUac = Windows prosi o Twoją zgodę przy każdym uruchomieniu Prune.
runAsAdminV3-costDragDrop = Program uruchomiony jako administrator nie może odbierać plików przeciąganych ze zwykłego okna Eksploratora, więc przeciąganie plików lub folderów do Prune przestaje działać. Zamiast tego użyj przycisków wyboru plików.
runAsAdminV3-costStartup = Nie może uruchomić się po cichu przy logowaniu, ponieważ Windows najpierw prosi o zgodę.
runAsAdminV3-costRights = Wszystko, co robi Prune, działa z pełnymi uprawnieniami, więc pomyłka może dotknąć chronionych plików.
runAsAdminV3-nextStart = Zacznie obowiązywać przy następnym uruchomieniu Prune.
runAsAdminV3-running = Prune działa teraz jako administrator.
runAsAdminV3-unsupported = Dostępne w zainstalowanej aplikacji Prune. Ta kopia nie może tego ustawić.
runAsAdminV3-startupConflict = Prune jest ustawiony tak, by uruchamiać się z Windows, a Windows nie uruchamia po cichu przy logowaniu programu działającego jako administrator: prosi o zgodę za każdym razem albo się nie uruchamia. Wyłącz to w sekcji „Autostart”, jeśli wolisz.
runAsAdminV3-saveFailed = Nie udało się zmienić tego ustawienia: { $m }
runAsAdminV3-loadFailed = Nie udało się odczytać tego ustawienia: { $m }
dashboardQolV3-clean-title = Wyczyść zalecane
dashboardQolV3-clean-intro = Czyści tylko to, co Prune oznacza jako zalecane, nigdy niczego, co powoduje utratę danych. Przed usunięciem czegokolwiek zobaczysz łączny rozmiar i miejsce docelowe.
dashboardQolV3-clean-measureFirst = Nic jeszcze nie zostało zmierzone. Prune najpierw mierzy, a przed czyszczeniem pyta.
dashboardQolV3-clean-measure = Zmierz i sprawdź
dashboardQolV3-clean-found = Można wyczyścić: { $a }
dashboardQolV3-clean-nothing = Obecnie nic zalecanego nie wymaga czyszczenia.
dashboardQolV3-clean-review = Sprawdź i wyczyść
dashboardQolV3-clean-confirmQuarantine = Przenieść { $a } do kwarantanny?
dashboardQolV3-clean-confirmRecycle = Przenieść { $a } do Kosza?
dashboardQolV3-clean-confirmDelete = Usunąć { $a } teraz? Nie można tego cofnąć.
dashboardQolV3-clean-progress = Czyszczenie… { $a } z { $b }
dashboardQolV3-clean-done = Gotowe
dashboardQolV3-stats-freed = Prune zwolnił { $a } od { $b }.
dashboardQolV3-stats-freedNoDate = Prune zwolnił { $a }.
dashboardQolV3-stats-note = Pliki przeniesione do kwarantanny są wliczane dopiero po jej opróżnieniu.
dashboardQolV3-lowDisk-banner = Na dysku { $a } kończy się miejsce: wolne { $b } ({ $c }%).
dashboardQolV3-lowDisk-openDiskMap = Otwórz Mapę dysku
dashboardQolV3-lowDisk-setting-title = Ostrzeżenie o małej ilości miejsca na dysku
dashboardQolV3-lowDisk-setting-description = Ostrzega w Panelu, gdy lokalny dysk ma mniej wolnego miejsca niż ta część jego rozmiaru, oraz jednym powiadomieniem dziennie, gdy Prune działa w zasobniku. Dyski z ponad 100 GB wolnego miejsca nigdy nie są oznaczane.
dashboardQolV3-undo-action = Cofnij
dashboardQolV3-undo-done = Przywrócono z kwarantanny.
dashboardQolV3-undo-partial = Przywrócono { $a } z { $b }. Reszty nie ma już w kwarantannie.
dashboardQolV3-undo-gone = Tego nie ma już w kwarantannie, więc nie można tego przywrócić.
dashboardQolV3-undo-failed = Nie udało się przywrócić: { $a }
dashboardQolV3-undo-movedLeftovers = Pozostałości programu { $a } przeniesiono do kwarantanny.
diskMapQolV3-lastScan-title = Ostatni skan dysku { $a }
diskMapQolV3-lastScan-scanned = Zeskanowano { $a }
diskMapQolV3-lastScan-note = Tak dysk wyglądał wtedy, a nie teraz. Przenoszenie plików do kwarantanny jest wyłączone, dopóki nie wykonasz nowego skanu.
diskMapQolV3-growth-title = Co urosło od ostatniego skanu
diskMapQolV3-growth-comparedWith = W porównaniu ze skanem z { $a }
diskMapQolV3-growth-newFolder = Nowy
diskMapQolV3-growth-nothing = Żaden folder nie urósł o 1 MB lub więcej.
diskMapQolV3-growth-partial = Jeden z dwóch skanów był częściowy, więc te zmiany mogą być niepełne.
diskMapQolV3-growth-differentSize = Rozmiar dysku zmienił się między skanami, więc porównuj ostrożnie.
diskMapQolV3-growth-differentMethod = Jeden skan był szybki, a drugi przeglądał foldery, więc drobne różnice mogą wynikać z metody.
diskMapQolV3-growth-foldedNote = Porównuje sumy folderów. Małe pliki zgrupowane jako mniejsze elementy wchodzą do sumy swojego folderu, ale nie są porównywane pojedynczo.
diskMapQolV3-setting-title = Zapamiętuj ostatni skan Mapy dysku każdego dysku
diskMapQolV3-setting-description = Zapisuje dwa ostatnie skany Mapy dysku każdego dysku na tym komputerze, dzięki czemu Mapa dysku od razu otwiera się na ostatnim i może pokazać, co urosło. Każdy to skompresowane drzewo folderów z największymi plikami i zajmuje kilka MB, do około 25 MB na dysku z milionem folderów. Zostaje na tym komputerze. Wyłącz, aby przestać zapisywać.
diskMapQolV3-setting-usage = Zapisane skany automatyczne: { $a } ({ $b })
diskMapQolV3-setting-deleteQuestion = Usunąć skany automatyczne, które są już zapisane?
diskMapQolV3-setting-deleteNow = Usuń je
diskMapQolV3-setting-keep = Zachowaj je
diskMapQolV3-setting-deleted = Skany automatyczne zostały usunięte.
diskMapQolV3-setting-deleteFailed = Nie udało się ich usunąć: { $a }
diskMapQolV3-auto-label = Automatyczny skan dysku { $a }
diskMapQolV3-auto-badge = Automatyczny
backgroundV3-task-title = Uruchamiaj także, gdy Prune jest zamknięty
backgroundV3-task-description = Dodaje zadanie do Harmonogramu zadań systemu Windows, tylko dla Twojego konta, aby ten harmonogram działał nawet wtedy, gdy Prune nie jest otwarty. Nie wymaga uprawnień administratora i nie zapisuje hasła.
backgroundV3-task-detail = Zadanie uruchamia wiersz poleceń Prune (prune-cli clean --preset recommended): tylko reguły, które Prune domyślnie zaznacza, nigdy te powodujące utratę danych, i zawsze z Twoimi wyjątkami, chronionymi ścieżkami oraz ustawieniem kwarantanny. Wyłączenie tej opcji lub odinstalowanie Prune usuwa zadanie.
backgroundV3-task-nextRun = Następne automatyczne uruchomienie: { $a }
backgroundV3-task-needsClean = Najpierw ustaw harmonogram na czyszczenie. Zadanie tylko czyści.
backgroundV3-task-unsupported = Dostępne w zainstalowanej aplikacji Prune w systemie Windows. Ta kopia nie może tego ustawić.
backgroundV3-task-cliMissing = Brakuje prune-cli.cmd w folderze Prune, więc nie można utworzyć zadania. Zainstaluj Prune ponownie, aby go przywrócić.
backgroundV3-task-outOfSync = Zadanie w systemie Windows nie zgadza się jeszcze z harmonogramem powyżej. Wyłącz i ponownie włącz tę opcję, aby je zaktualizować.
backgroundV3-task-taskFailed = System Windows zgłosił błąd { $a } przy ostatnim uruchomieniu zadania.
backgroundV3-task-saveFailed = Nie udało się zmienić tego ustawienia: { $a }
backgroundV3-task-loadFailed = Nie udało się odczytać stanu zadania: { $a }
backgroundV3-last-clean = Ostatnie automatyczne czyszczenie: { $a } — przeniesiono { $b }, zwolniono { $c }
backgroundV3-last-errors = Ostatnie automatyczne czyszczenie: { $a } — niektóre reguły nie powiodły się; przeniesiono { $b }, zwolniono { $c }
backgroundV3-startup-title = Uruchamiaj Prune po zalogowaniu do systemu Windows
backgroundV3-startup-description = Dodaje Prune do programów uruchamianych przez system Windows po zalogowaniu, tylko dla Twojego konta i bez uprawnień administratora. Możesz to w każdej chwili wyłączyć tutaj.
backgroundV3-startup-minimizedTitle = Uruchamiaj zminimalizowany do zasobnika systemowego
backgroundV3-startup-minimizedNote = Trafia do zasobnika systemowego, gdy włączona jest opcja Minimalizuj do zasobnika systemowego, a na pasek zadań, gdy jest wyłączona.
backgroundV3-startup-unsupported = Dostępne w zainstalowanej aplikacji Prune. Ta kopia nie może tego ustawić.
backgroundV3-startup-disabledByWindows = System Windows wyłączył wpis autostartu Prune (w Menedżerze zadań na karcie Aplikacje startowe). Włącz tę opcję, aby włączyć go ponownie.
backgroundV3-startup-foreign = Na liście uruchamianej po zalogowaniu jest już inny wpis o nazwie Prune. Włączenie tej opcji go zastąpi.
backgroundV3-startup-adminConflict = Prune jest też ustawiony tak, aby zawsze działał jako administrator, a Windows nie uruchamia takiego programu po cichu przy zalogowaniu: za każdym razem prosi o zgodę lub go nie uruchamia. Wyłącz jedną z tych opcji, jeśli wolisz.
backgroundV3-startup-saveFailed = Nie udało się zmienić tego ustawienia: { $a }
backgroundV3-startup-loadFailed = Nie udało się odczytać tego ustawienia: { $a }
explorerV3-menu-title = Dodaj Prune do menu kontekstowego
explorerV3-menu-description = Dodaje „{ $a }” dla plików i folderów oraz „{ $b }” dla programów i skrótów w menu kontekstowym Eksploratora plików. Dotyczy tylko Twojego konta i nie wymaga uprawnień administratora. Wyłączenie usuwa wszystkie wpisy.
explorerV3-menu-showMore = W systemie Windows 11 wpisy są pod opcją „Pokaż więcej opcji”.
explorerV3-menu-unsupported = Dostępne w zainstalowanej aplikacji Prune. Ta kopia nie może tego ustawić.
explorerV3-menu-unsafePath = Nazwa folderu Prune zawiera znak, którego nie można użyć we wpisie menu, więc ta opcja jest niedostępna.
explorerV3-menu-incomplete = Brakuje niektórych wpisów menu Prune. Wyłącz i włącz ponownie, aby je przywrócić.
explorerV3-menu-foreign = Wpis menu, który nie należy do Prune, używa już jednej z tych nazw. Włączenie go zastąpi.
explorerV3-menu-saveFailed = Nie udało się zmienić tego ustawienia: { $a }
explorerV3-menu-loadFailed = Nie udało się odczytać tego ustawienia: { $a }
explorerV3-find-title = Znajdź w Prune
explorerV3-find-looking = Szukanie programu…
explorerV3-find-unmatched = Programu { $a } nie ma na liście zainstalowanych programów.
explorerV3-find-unmatchedHint = Może być przenośny albo jego dezinstalator już zniknął. Wymuszone odinstalowanie może poszukać tego, co po nim zostało.
explorerV3-find-windows = Ten plik jest częścią systemu Windows, więc Prune nie zaproponuje jego odinstalowania.
explorerV3-find-missing = Tego pliku już nie ma.
explorerV3-find-noTarget = Prune nie ustalił, który program otwiera ten skrót.
explorerV3-find-failed = Prune nie mógł tego wyszukać: { $a }
explorerV3-drop-overlay = Upuść program lub skrót, aby go znaleźć
explorerV3-drop-overlayHint = Prune szuka zainstalowanego programu, do którego należy.
explorerV3-drop-notProgram = Można tu upuścić tylko program (.exe) lub skrót (.lnk).
explorerV3-drop-unreadable = Prune nie mógł odczytać, gdzie jest ten plik.
explorerV3-shred-fromExplorer = Dodano z Eksploratora plików. Nic nie zostanie zniszczone, dopóki nie potwierdzisz w następnym kroku.
whatsNewV3-ui-title = Nowości w Prune { $a }
whatsNewV3-ui-intro = Kilka rzeczy wartych poznania i miejsca, gdzie je znaleźć.
whatsNewV3-ui-gotIt = Rozumiem
whatsNewV3-ui-showMe = Pokaż
whatsNewV3-ui-backgroundNote = Opcje działające w tle w Ustawieniach są wszystkie wyłączone, dopóki ich nie włączysz.
whatsNewV3-ui-about-title = Nowości
whatsNewV3-ui-about-description = Zobacz, co zmieniło się w tej wersji i gdzie to znaleźć.
whatsNewV3-ui-about-button = Nowości w tej wersji
whatsNewV3-cards-rail-title = Pasek boczny, który otwiera się po najechaniu
whatsNewV3-cards-rail-description = Najedź na ikony po lewej, aby zobaczyć ich nazwy. Po odsunięciu kursora pasek znów się zwija.
whatsNewV3-cards-diskMap-title = Mapa dysku
whatsNewV3-cards-diskMap-description = Skanuj dowolny dysk, kontynuuj od miejsca, w którym skończono poprzednio, i przeszukuj lub eksportuj wyniki.
whatsNewV3-cards-deepClean-title = Głębokie czyszczenie
whatsNewV3-cards-deepClean-description = Skanuje raz i zapamiętuje wynik, niszczy pliki, ma wiersz poleceń i przyjmuje własne lokalizacje.
whatsNewV3-cards-uninstaller-title = Odinstalowywanie
whatsNewV3-cards-uninstaller-description = Wskaż program za pomocą Łowcy, użyj Wymuszonego odinstalowania dla opornych, śledź instalacje, a Kopie zapasowe i Historię znajdziesz w Kwarantannie.
whatsNewV3-cards-dashboard-title = Panel
whatsNewV3-cards-dashboard-description = Wyczyść zalecane jednym kliknięciem, zobacz, ile zwolniono, otrzymaj ostrzeżenie o małej ilości miejsca i cofnij czyszczenie.
whatsNewV3-cards-settings-title = Więcej w Ustawieniach
whatsNewV3-cards-settings-description = Zaplanowane czyszczenie przy zamkniętym Prune, uruchamianie z Windows, menu prawego przycisku i zawsze uruchamianie jako administrator.
diskMapCountingV1-counting = Liczenie folderów…
diskMapCountingV1-countingTypes = Liczenie typów plików…
diskMapCountingV1-failed = Nie udało się policzyć tego folderu: { $a }
diskMapCountingV1-retry = Spróbuj ponownie
deepCleanRunRemovalV1-label = Tylko dla tego czyszczenia
deepCleanRunRemovalV1-quarantine = Kwarantanna
deepCleanRunRemovalV1-recycle = Kosz
deepCleanRunRemovalV1-deleteNow = Usuń teraz
deepCleanRunRemovalV1-hint = Tylko tym razem — domyślne ustawienie w Ustawieniach się nie zmienia.
sourcesV4-badges-chocolatey = Chocolatey
sourcesV4-badges-unregistered = Niezarejestrowany
sourcesV4-badges-feature = Funkcja
sourcesV4-badges-update = Aktualizacja
sourcesV4-actions-remove = Usuń…
sourcesV4-actions-turnOff = Wyłącz
sourcesV4-actions-required = Wymagana
sourcesV4-actions-requiredAria = { $name }: System Windows potrzebuje tej funkcji, więc Prune jej nie wyłącza.
sourcesV4-actions-chocoUninstall = Odinstaluj przez Chocolatey
sourcesV4-summaryNoSize = Pokazano { $shown } z { $total }
sourcesV4-unregisteredDefinition = Foldery programów, do których nie rości sobie prawa żaden zainstalowany program, usługa, sterownik ani zadanie. Niektóre to przenośne narzędzia umieszczone tam celowo; inne to pozostałości po deinstalatorze. Usuń otwiera Wymuszone odinstalowanie, który przed usunięciem czegokolwiek pokazuje wszystko, co znajdzie.
sourcesV4-windowsDefinition = Włączone funkcje systemu Windows i zainstalowane aktualizacje. Wyłączenie lub usunięcie jednej z nich zmienia sam system Windows, więc Prune najpierw tworzy punkt przywracania.
sourcesV4-dialog-chocoHeading = Odinstalować { $name } przez Chocolatey?
sourcesV4-dialog-chocoBody = Chocolatey uruchamia własną deinstalację pakietu i aktualizuje swoje zapisy, więc przestaje liczyć pakiet jako zainstalowany.
sourcesV4-dialog-featureHeading = Wyłączyć { $name }?
sourcesV4-dialog-featureBody = To zmienia sam system Windows. Prune najpierw tworzy punkt przywracania, a potem wyłącza funkcję. Możesz ją później włączyć ponownie w funkcjach systemu Windows w Panelu sterowania.
sourcesV4-dialog-updateHeading = Odinstalować { $name }?
sourcesV4-dialog-updateBody = To zmienia sam system Windows. Prune najpierw tworzy punkt przywracania, a potem instalator aktualizacji systemu Windows usuwa aktualizację i prosi o potwierdzenie. Windows Update może zaproponować ją ponownie później.
sourcesV4-dialog-adminNote = System Windows poprosi o uprawnienia administratora.
sourcesV4-dialog-noRestorePoint = Prune nie mógł utworzyć punktu przywracania: { $reason }
sourcesV4-dialog-noRestorePointAsk = Kontynuować bez niego? Jeśli coś pójdzie nie tak, nie będzie punktu przywracania, do którego można wrócić.
sourcesV4-dialog-continueWithout = Kontynuuj bez punktu przywracania
sourcesV4-dialog-cancelledByUser = Nic się nie zmieniło: nie udzielono uprawnień administratora.
sourcesV4-dialog-done = Gotowe.
sourcesV4-dialog-doneRestart = Gotowe. Uruchom ponownie system Windows, aby zakończyć.
sourcesV4-dialog-working = Trwa praca…
sourcesV4-dialog-cancel = Anuluj
sourcesV4-dialog-close = Zamknij
sourcesV4-dialog-confirmChoco = Odinstaluj
sourcesV4-dialog-confirmFeature = Wyłącz
sourcesV4-dialog-confirmUpdate = Odinstaluj aktualizację
wizardV5-setting-heading = Podczas odinstalowywania
wizardV5-setting-title = Odpowiadaj za mnie w kreatorach odinstalowywania
wizardV5-setting-description = Gdy dezinstalator nie ma trybu cichego, Prune klika za Ciebie Dalej, Odinstaluj i Zakończ w jego kreatorze, wybiera „uruchom ponownie później” i odznacza propozycje otwarcia strony internetowej. Oddaje Ci kreator przy wszystkim, na co to Ty masz odpowiedzieć: Twoje ustawienia lub dane, coś do wpisania albo przycisk, którego nie zna. Dezinstalatorom działającym jako administrator może odpowiadać tylko wtedy, gdy Prune również działa jako administrator.
wizardV5-answered-pressed = Odpowiadam dezinstalatorowi: kliknięto „{ $label }”
wizardV5-answered-unticked = Odpowiadam dezinstalatorowi: odznaczono „{ $label }”
wizardV5-answered-chose = Odpowiadam dezinstalatorowi: wybrano „{ $label }”
wizardV5-handover-personal = Dezinstalator pyta o Twoje własne ustawienia lub dane, więc odpowiedź należy do Ciebie. Jego okno jest teraz na wierzchu.
wizardV5-handover-typing = Dezinstalator chce, żeby coś wpisać. Jego okno jest teraz na wierzchu.
wizardV5-handover-unknownButton = Dezinstalator pokazuje przycisk, którego Prune nie zna, więc przestał odpowiadać. Jego okno jest teraz na wierzchu.
wizardV5-handover-unknownChoice = Dezinstalator pyta o coś, czego Prune nie będzie zgadywać. Jego okno jest teraz na wierzchu.
wizardV5-handover-loop = To samo pytanie wciąż wracało, więc Prune przestał odpowiadać. Okno dezinstalatora jest teraz na wierzchu.
wizardV5-handover-elevated = Ten dezinstalator działa jako administrator, więc Prune może mu odpowiadać tylko wtedy, gdy również działa jako administrator. Jego okno jest teraz na wierzchu.
wizardV5-handover-tooMany = Dezinstalator wciąż pytał, więc Prune przestał odpowiadać. Jego okno jest teraz na wierzchu.
sigV6-badges-unsigned = Niepodpisany
sigV6-badges-broken = Uszkodzony podpis
sigV6-definition = Programy, których własne pliki nie mają ważnego podpisu cyfrowego. Brak podpisu jest częsty w darmowych i otwartoźródłowych narzędziach i nie dowodzi szkodliwości. Uszkodzony podpis to co innego: plik zmienił się po tym, jak wydawca go podpisał.
sigV6-dialog-signedBy = Podpisany cyfrowo przez: { $name }.
sigV6-dialog-unsigned = Jego pliki nie są podpisane cyfrowo.
sigV6-dialog-broken = Jego podpis cyfrowy nie pasuje do pliku: plik zmienił się po podpisaniu.
sigV6-groups-sources = Skąd pochodzą programy
sigV6-groups-checks = Co warto sprawdzić
otherV7-button = Inne konta…
otherV7-title = Inne konta
otherV7-intro = Programy zainstalowane przez kogoś tylko dla jego konta są przechowywane w jego części rejestru, więc nie widać ich na tej liście. Prune może je odczytać, co wymaga uprawnień administratora. Nic nie jest zmieniane.
otherV7-accounts = Konta na tym komputerze: { $names }
otherV7-scan = Odczytaj ich programy
otherV7-scanning = Odczytywanie…
otherV7-cancelled = Nic nie odczytano: nie udzielono uprawnień administratora.
otherV7-found = Programy: { $n }
otherV7-unreadable = Nie udało się odczytać
otherV7-whereToFind = Są teraz na liście w sekcji Inne konta.
otherV7-nothingFound = Żadne z tych kont nie ma własnych programów.
otherV7-definition = Programy zainstalowane tylko dla innego konta na tym komputerze. Prune nie może uruchomić za nie dezinstalatora innego konta: działałby na Twoim koncie, nie na ich. Usuń otwiera wymuszoną dezinstalację, która znajduje to, co program pozostawił, i najpierw pozwala Ci to przejrzeć.
otherV7-cancel = Anuluj
otherV7-close = Zamknij
otherV7-readAgain = Odczytaj ponownie
whatsNewV31-ui-title = Nowości w Prune { $a }
whatsNewV31-ui-intro = Kilka rzeczy wartych poznania i miejsca, gdzie je znaleźć.
whatsNewV31-ui-gotIt = Rozumiem
whatsNewV31-ui-showMe = Pokaż
whatsNewV31-ui-backgroundNote = Odpowiadanie w kreatorach odinstalowywania jest wyłączone, dopóki go nie włączysz.
whatsNewV31-cards-sources-title = Więcej programów w Aplikacjach
whatsNewV31-cards-sources-description = Pakiety Chocolatey, foldery, do których nie rości sobie prawa żaden zainstalowany program, oraz funkcje i aktualizacje samego systemu Windows, każde na osobnej liście.
whatsNewV31-cards-otherAccounts-title = Programy innych kont
whatsNewV31-cards-otherAccounts-description = Zobacz, co inne osoby na tym komputerze zainstalowały tylko dla siebie, za jednym monitem administratora.
whatsNewV31-cards-signatures-title = Podpisy cyfrowe
whatsNewV31-cards-signatures-description = System Windows sprawdza pliki każdego programu. Filtr Niepodpisany pokazuje to, co nie jest podpisane albo zmieniło się po podpisaniu.
whatsNewV31-cards-wizards-title = Odpowiadaj za mnie w kreatorach odinstalowywania
whatsNewV31-cards-wizards-description = Prune może za Ciebie kliknąć Dalej, Odinstaluj i Zakończ, a kreator oddaje Ci, gdy pytanie należy do Ciebie.
whatsNewV31-cards-startup-title = Autostart, w pełni zarządzany
whatsNewV31-cards-startup-description = Włączaj i wyłączaj zadania i usługi, uruchamiaj lub kończ wpis, dodawaj nowy i usuwaj wszystkie nieprawidłowe wpisy naraz.
whatsNewV31-cards-leftovers-title = Skanowanie pozostałości znajduje więcej
whatsNewV31-cards-leftovers-description = Pamięci podręczne Windows dla usuniętego programu, raporty o awariach, ślady Prefetch i ustawienia pozostawione w Dokumentach.
hiddenProgramsV1-hide = Ukryj na liście
hiddenProgramsV1-unhide = Pokaż ponownie
hiddenProgramsV1-badge = Ukryty
hiddenProgramsV1-showHidden = Pokaż ukryte ({ $n })
hiddenProgramsV1-hiddenToast = { $name } jest ukryty na liście.
hiddenProgramsV1-unhiddenToast = { $name } jest z powrotem na liście.
hiddenProgramsV1-saveFailed = Nie udało się zapisać, które programy są ukryte.
hiddenProgramsV1-allHidden = Wszystko tutaj jest ukryte na liście.
propertiesV1-button = Właściwości
propertiesV1-opening = Otwieranie…
propertiesV1-failed = Nie udało się otworzyć Właściwości: { $reason }
sizeUnitsV1-setting-title = Jednostki rozmiaru
sizeUnitsV1-setting-description = Jak Prune zapisuje rozmiary na wszystkich ekranach, w zasobniku i w powiadomieniach. Eksplorator plików liczy 1024 bajty na kilobajt; producenci dysków liczą 1000, dlatego dysk 1 TB jest widoczny w systemie Windows jako 931 GB.
sizeUnitsV1-options-windows = Jak Eksplorator plików (KB, MB · 1024)
sizeUnitsV1-options-binary = Binarne (KiB, MiB · 1024)
sizeUnitsV1-options-decimal = Dziesiętne (KB, MB · 1000)
sizeUnitsV1-gibUnit = GiB
windowsToolsV1-button = Narzędzia systemu Windows
windowsToolsV1-title = Narzędzia systemu Windows
windowsToolsV1-intro = Własne narzędzia systemu Windows, jedno kliknięcie dalej. Każde otwiera się tak jak z menu Start; Prune tylko je uruchamia.
windowsToolsV1-loading = Wyszukiwanie narzędzi na tym komputerze…
windowsToolsV1-loadError = Nie można wyświetlić narzędzi: { $reason }
windowsToolsV1-groups-repair = Naprawa
windowsToolsV1-groups-diagnose = Diagnostyka
windowsToolsV1-groups-manage = Zarządzanie
windowsToolsV1-groups-programs = Programy
windowsToolsV1-groups-network = Sieć
windowsToolsV1-groups-access = Zabezpieczenia i ułatwienia dostępu
windowsToolsV1-admin = Prosi o uprawnienia administratora
windowsToolsV1-console = Działa w wierszu polecenia, który pozostaje otwarty
windowsToolsV1-open = Otwórz
windowsToolsV1-run = Uruchom
windowsToolsV1-opening = Otwieranie…
windowsToolsV1-cancelled = System Windows nie otrzymał zgody, więc nic nie zostało uruchomione.
windowsToolsV1-failed = Nie można uruchomić: { $reason }
windowsToolsV1-flushed = Pamięć podręczna DNS została wyczyszczona.
windowsToolsV1-close = Zamknij
windowsToolsV1-tools-systemRestore-name = Przywracanie systemu
windowsToolsV1-tools-systemRestore-description = Przywraca system Windows do wcześniejszego punktu przywracania.
windowsToolsV1-tools-sfc-name = Kontroler plików systemowych
windowsToolsV1-tools-sfc-description = Znajduje i naprawia uszkodzone pliki systemu Windows.
windowsToolsV1-tools-dism-name = Naprawa obrazu systemu Windows
windowsToolsV1-tools-dism-description = Naprawia obraz systemu Windows, z którego przywraca Kontroler plików systemowych.
windowsToolsV1-tools-chkdsk-name = Sprawdzanie dysku
windowsToolsV1-tools-chkdsk-description = Szuka błędów systemu plików na dysku systemu Windows, niczego nie zmieniając.
windowsToolsV1-tools-diskCleanup-name = Oczyszczanie dysku
windowsToolsV1-tools-diskCleanup-description = Własne narzędzie systemu Windows do czyszczenia plików tymczasowych i systemowych.
windowsToolsV1-tools-systemInformation-name = Informacje o systemie
windowsToolsV1-tools-systemInformation-description = Sprzęt, sterowniki i szczegóły systemu Windows w jednym raporcie.
windowsToolsV1-tools-eventViewer-name = Podgląd zdarzeń
windowsToolsV1-tools-eventViewer-description = Dzienniki systemu Windows z błędami, ostrzeżeniami i zdarzeniami.
windowsToolsV1-tools-resourceMonitor-name = Monitor zasobów
windowsToolsV1-tools-resourceMonitor-description = Bieżące użycie procesora, pamięci, dysku i sieci według programu.
windowsToolsV1-tools-directxDiagnostics-name = Diagnostyka DirectX
windowsToolsV1-tools-directxDiagnostics-description = Szczegóły grafiki i dźwięku z raportem do zapisania.
windowsToolsV1-tools-systemProperties-name = Właściwości systemu
windowsToolsV1-tools-systemProperties-description = Wydajność, pamięć wirtualna, zmienne środowiskowe i odzyskiwanie.
windowsToolsV1-tools-services-name = Usługi
windowsToolsV1-tools-services-description = Uruchamiaj i zatrzymuj usługi systemu Windows oraz wybieraj sposób ich uruchamiania.
windowsToolsV1-tools-taskScheduler-name = Harmonogram zadań
windowsToolsV1-tools-taskScheduler-description = Wszystko, co ma działać według harmonogramu lub po zdarzeniu.
windowsToolsV1-tools-deviceManager-name = Menedżer urządzeń
windowsToolsV1-tools-deviceManager-description = Sprzęt i sterowniki: aktualizacja, wycofanie lub wyłączenie.
windowsToolsV1-tools-diskManagement-name = Zarządzanie dyskami
windowsToolsV1-tools-diskManagement-description = Partycje, woluminy i litery dysków.
windowsToolsV1-tools-sharedFolders-name = Foldery udostępnione
windowsToolsV1-tools-sharedFolders-description = Co ten komputer udostępnia w sieci i kto to ma otwarte.
windowsToolsV1-tools-groupPolicy-name = Zasady grupy
windowsToolsV1-tools-groupPolicy-description = Ustawienia zasad lokalnych, w wersjach Pro i Enterprise.
windowsToolsV1-tools-programsAndFeatures-name = Programy i funkcje
windowsToolsV1-tools-programsAndFeatures-description = Lista zainstalowanych programów w Panelu sterowania.
windowsToolsV1-tools-optionalFeatures-name = Funkcje systemu Windows
windowsToolsV1-tools-optionalFeatures-description = Włączanie lub wyłączanie opcjonalnych części systemu Windows.
windowsToolsV1-tools-networkConnections-name = Połączenia sieciowe
windowsToolsV1-tools-networkConnections-description = Karty sieciowe i ich ustawienia.
windowsToolsV1-tools-flushDns-name = Opróżnij DNS
windowsToolsV1-tools-flushDns-description = Czyści zapamiętane adresy witryn, co może naprawić witrynę, która się nie ładuje.
windowsToolsV1-tools-windowsSecurity-name = Zabezpieczenia Windows
windowsToolsV1-tools-windowsSecurity-description = Ochrona przed wirusami, zapora i zabezpieczenia urządzenia.
windowsToolsV1-tools-onScreenKeyboard-name = Klawiatura ekranowa
windowsToolsV1-tools-onScreenKeyboard-description = Klawiatura na ekranie, obsługiwana myszą lub dotykiem.
junkFiles-open = Zbędne pliki
junkFiles-title = Zbędne pliki
junkFiles-intro = Znajduje po nazwie pozostawione pliki tymczasowe, pamięci podręczne i kopie zapasowe na wybranych dyskach i w folderach, według wzorców z Ustawienia › Czyszczenie. Nic nie zostanie usunięte, dopóki tego nie zaznaczysz i nie potwierdzisz.
junkFiles-where = Gdzie szukać
junkFiles-folderPlaceholder = Dodaj folder, np. D:\Downloads
junkFiles-folderAria = Folder do przeszukania
junkFiles-addFolder = Dodaj
junkFiles-foldersLabel = Foldery do przeszukania
junkFiles-removeFolder = Usuń { $path } z listy
junkFiles-lookingFor = Szukane
junkFiles-editPatterns = Edytuj wzorce
junkFiles-scan = Skanuj
junkFiles-scanAgain = Skanuj ponownie
junkFiles-noPlaces = Wybierz dysk lub dodaj folder.
junkFiles-progress = Sprawdzono elementów: { $entries } · znaleziono: { $found }
junkFiles-idle = Skanowanie niczego nie usuwa. Pliki pojawiają się tutaj na bieżąco.
junkFiles-empty = Nie znaleziono tam zbędnych plików.
junkFiles-stoppedEmpty = Zatrzymano, zanim cokolwiek znaleziono.
junkFiles-found = Plików: { $count } · { $size }
junkFiles-stopped = Zatrzymano: te znaleziono wcześniej.
junkFiles-skipped-lead = Kolejne pasujące pliki ({ $n }) pozostawiono bez zmian:
junkFiles-skipped-recent = { $n } zmienione w ciągu ostatnich { $hours } godz.
junkFiles-skipped-protected = { $n } w chronionych miejscach
junkFiles-skipped-excluded = { $n } wykluczone w Ustawieniach
junkFiles-skipped-executable = { $n } programy lub pliki systemowe
junkFiles-skipped-folders = Nie przeszukano chronionych lub wykluczonych folderów: { $n } – Windows, Program Files, foldery zainstalowanych programów i Twoje wykluczenia.
junkFiles-truncated = Skanowanie osiągnęło limit przed zakończeniem. To, co znalazło, jest prawdziwe; może być tego więcej.
junkFiles-truncatedMatches = Wyświetlono tylko pierwsze 20 000 dopasowań. Aby zobaczyć resztę, przeskanuj mniejszy folder.
junkFiles-unreadable = Windows nie pozwolił Prune zajrzeć do { $path }.
junkFiles-refusedRoot-missing = { $p } nie jest istniejącym folderem, więc go pominięto.
junkFiles-refusedRoot-relative = { $p } nie jest pełną ścieżką, więc ją pominięto.
junkFiles-refusedRoot-climb = { $p } zawiera „..”, więc pominięto.
junkFiles-refusedRoot-protected = { $p } to chronione miejsce, które nigdy nie jest przeszukiwane.
junkFiles-group-tickAll = Zaznacz wszystkie pliki { $pattern }
junkFiles-group-showAll = Pokaż wszystkie ({ $n })
junkFiles-group-showFewer = Pokaż mniej
junkFiles-describe-tmp = Pliki tymczasowe
junkFiles-describe-temp = Pliki tymczasowe
junkFiles-describe-tilde = Pliki właściciela Office i inne pliki ~
junkFiles-describe-tildeExt = Kopie zapasowe edytorów
junkFiles-describe-chk = Fragmenty chkdsk w folderach FOUND
junkFiles-describe-old = Odłożone stare wersje
junkFiles-describe-gid = Indeksy pomocy systemu Windows
junkFiles-describe-dmp = Zrzuty awarii
junkFiles-describe-thumbs = Stare pamięci podręczne miniatur
junkFiles-describe-bak = Kopie zapasowe, często trzymane celowo
junkFiles-describe-log = Pliki dziennika
junkFiles-openFolder = Otwórz folder z plikiem { $name }
junkFiles-selected = Zaznaczono: { $n } · { $size }
junkFiles-removeButton-quarantine = Przenieś do kwarantanny
junkFiles-removeButton-recycle = Przenieś do Kosza
junkFiles-removeButton-delete = Usuń
junkFiles-confirm-quarantine = Przenieść pliki ({ $n }, { $size }) do kwarantanny? Możesz je przywrócić z kwarantanny.
junkFiles-confirm-recycle = Przenieść pliki ({ $n }, { $size }) do Kosza? Możesz je stamtąd przywrócić.
junkFiles-confirm-delete = Trwale usunąć pliki ({ $n }, { $size })? Tego nie da się cofnąć.
junkFiles-removing = Usuwanie…
junkFiles-close = Zamknij
junkFiles-toast-removed = Usunięto zbędne pliki: { $n }.
junkFiles-toast-kept = Pliki pozostawione na miejscu: { $n }.
junkFiles-toast-keptDetail = Były w użyciu, zmieniły się od skanowania lub według Twoich ustawień nie są już zbędne.
junkFiles-errors-noRoots = Wybierz dysk lub dodaj folder.
junkFiles-errors-noPatterns = Żaden wzorzec nie jest włączony. Włącz kilka w Ustawienia › Czyszczenie.
junkFiles-errors-noUsableRoots = Żadnego z tych miejsc nie można przeszukać.
junkFiles-errors-failed = Skanowanie nie powiodło się: { $m }
junkFiles-errors-removeFailed = Niczego nie usunięto: { $m }
junkFiles-settings-title = Wzorce zbędnych plików
junkFiles-settings-description = Czego szuka skanowanie zbędnych plików w Głębokim czyszczeniu. Wyniki wzorców oznaczonych Zaznaczone domyślnie są od razu zaznaczone, bo te pliki są tylko robocze albo same się odtwarzają; resztę zaznaczasz sam. Programy, biblioteki i desktop.ini nigdy nie są proponowane, bez względu na wzorzec.
junkFiles-settings-ariaLabel = Nowy wzorzec zbędnych plików
junkFiles-settings-formatHint = Nazwa pliku z * dla dowolnych znaków i ? dla jednego, np. *.tmp. Wielkość liter nie ma znaczenia.
junkFiles-settings-empty = Brak wzorców. Dodaj jakiś lub przywróć domyślne.
junkFiles-settings-lookFor = Szukaj { $p }
junkFiles-settings-preselected = Zaznaczone domyślnie
junkFiles-settings-remove = Usuń { $p }
junkFiles-settings-reset = Przywróć domyślne
junkFiles-settings-resetConfirm = Zastąpić listę domyślnymi? Dodane przez Ciebie wzorce zostaną usunięte.
junkFiles-settings-error-empty = Najpierw wpisz wzorzec.
junkFiles-settings-error-long = Ten wzorzec jest za długi.
junkFiles-settings-error-separator = Wzorzec to nazwa pliku, a nie folder ani ścieżka.
junkFiles-settings-error-invalid = Zawiera znak, którego nie może mieć żadna nazwa pliku.
junkFiles-settings-error-everything = Pasowałby do każdego pliku.
junkFiles-settings-error-executable = Programy, biblioteki, sterowniki i instalatory nigdy nie są zbędne.
junkFiles-settings-error-desktopIni = Pasowałby do desktop.ini, który nadaje folderowi ikonę i nazwę.
junkFiles-settings-error-duplicate = Ten wzorzec jest już na liście.
junkFiles-settings-error-tooMany = Lista jest pełna.
junkFiles-settings-error-failed = Zmiana nie została zapisana: { $m }
whatsNewV32-ui-title = Nowości w Prune { $a }
whatsNewV32-ui-intro = Kilka rzeczy wartych poznania i miejsca, gdzie je znaleźć.
whatsNewV32-ui-gotIt = Rozumiem
whatsNewV32-ui-showMe = Pokaż
whatsNewV32-ui-backgroundNote = Zbędne pliki nie ruszają kopii zapasowych ani dzienników, dopóki nie włączysz tych wzorców.
whatsNewV32-cards-junkFiles-title = Zbędne pliki
whatsNewV32-cards-junkFiles-description = Znajdź pliki tymczasowe, pamięci podręczne i zrzuty awaryjne po nazwie na wybranych dyskach i w folderach, z listą wzorców, którą możesz edytować.
whatsNewV32-cards-windowsTools-title = Narzędzia systemu Windows w jednym miejscu
whatsNewV32-cards-windowsTools-description = Przywracanie systemu, Kontroler plików systemowych, Podgląd zdarzeń, Menedżer urządzeń i inne narzędzia samego systemu Windows, każde z linijką o tym, do czego służy.
whatsNewV32-cards-hidePrograms-title = Ukrywanie programów na liście
whatsNewV32-cards-hidePrograms-description = Ukryj na liście usuwa program z wierszy i sum, nie zmieniając go. Pokaż ukryte przywraca go.
whatsNewV32-cards-properties-title = Właściwości prosto z listy programów
whatsNewV32-cards-properties-description = Menu wiersza otwiera okno Właściwości systemu Windows dla pliku wykonywalnego programu: wersja, firma, podpisy i zgodność.
whatsNewV32-cards-installTraces-title = Zabierz ślady instalacji ze sobą
whatsNewV32-cards-installTraces-description = W oknie Zainstaluj z monitorowaniem wyeksportuj jedną zapisaną instalację lub wszystkie do pliku, a potem zaimportuj go tutaj lub na innym komputerze.
whatsNewV32-cards-sizeUnits-title = Wybierz zapis rozmiarów
whatsNewV32-cards-sizeUnits-description = Według 1024 jak Eksplorator plików, te same liczby z KiB i MiB albo według 1000 jak producenci dysków, aby dysk 1 TB pokazywał 1 TB.
whatsNewV32-cards-startupDisabled-title = Usuń wszystkie wyłączone wpisy
whatsNewV32-cards-startupDisabled-description = Jedno kliknięcie usuwa każdy wyłączony wpis Run i skrót w folderze Autostart jako jedną partię z jednym Cofnij.
uninstallModal-result-headline-quarantine = Przeniesiono do kwarantanny: { $items }
uninstallModal-result-headline-recycle = Wysłano do kosza: { $items }
uninstallModal-result-headline-permanent = Trwale usunięto: { $items }
uninstallModal-result-freed = zwolniono
uninstallModal-result-files = Pliki
uninstallModal-result-registryKeys = Klucze rejestru
uninstallModal-result-tasks = Zaplanowane zadania
uninstallModal-result-values =
    { $n ->
        [one] i { $n } wartość
       *[other] i { $n } wartości
    }
uninstallModal-result-where-quarantine = Przywróć je w dowolnym momencie z ekranu kwarantanny.
uninstallModal-result-where-recycle = Pliki są w koszu. Klucze rejestru zostały najpierw zarchiwizowane w kwarantannie.
uninstallModal-result-where-permanent = Plików nie można przywrócić. Klucze rejestru zostały najpierw zarchiwizowane w kwarantannie.
whatsNewV40-cards-native-title = Natywna aplikacja Windows
whatsNewV40-cards-native-description = Prune napisano od nowa. Otwiera się szybciej i zużywa znacznie mniej pamięci.
whatsNewV40-cards-programs-title = Twoje programy, wcześniej
whatsNewV40-cards-programs-description = Aplikacje znacznie wcześniej pokazują, co jest zainstalowane, a rozmiary pojawiają się w miarę mierzenia.
whatsNewV40-cards-idle-title = Cisza w tle
whatsNewV40-cards-idle-description = Gdy nic się nie dzieje, Prune zostawia procesor w spokoju.
whatsNewV40-cards-kept-title = Wszystko jest tam, gdzie było
whatsNewV40-cards-kept-description = Twoje ustawienia, Kwarantanna, kopie zapasowe i historia zostały przeniesione z poprzedniej wersji.
freeUp-reviewEverything = Przejrzyj wszystko
freeUp-recentlyRemoved = Ostatnio usunięte
freeUp-recommendedOnly = Pokaż tylko zalecane
freeUp-biggestFolders = Największe foldery
startup-recommended-button = Zalecane
startup-recommended-title = Wyłącz to, co może poczekać
startup-recommended-intro = Uruchamiają się razem z komputerem, ale działają równie dobrze, gdy otworzysz je samodzielnie. Każdy można włączyć ponownie.
startup-recommended-chat = Komunikator. Wiadomości przyjdą po jego otwarciu.
startup-recommended-games = Launcher gier. Uruchamia się, gdy grasz.
startup-recommended-music = Aplikacja muzyczna. Otwiera się, gdy chcesz słuchać muzyki.
startup-recommended-turnOff = Wyłącz
startup-recommended-card = Programy startowe, które mogą poczekać: { $n }
startup-recommended-review = Przejrzyj
settings-tabs-modules = Moduły
modules-duplicates = Znajdź pliki, które są dokładnymi kopiami.
modules-quarantine = Zobacz, co Prune odłożył, i przywróć to. Ten przełącznik nie zmienia sposobu usuwania plików.
uninstallModal-restorePointFirst = Najpierw utwórz punkt przywracania
uninstallModal-restorePointToday = Windows pozwala na jeden punkt przywracania dziennie, a z ostatnich 24 godzin jeden już istnieje.
uninstallModal-protectionOff = Nie utworzono punktu przywracania: ochrona systemu dla dysku z Windows wygląda na wyłączoną. Po włączeniu Windows przeznaczy część miejsca na dysku na punkty przywracania.
uninstallModal-protectionTurnOn = Włącz ochronę systemu
uninstallModal-protectionOn = Ochrona systemu jest włączona. Przy następnym odinstalowaniu można utworzyć punkt przywracania.
uninstallModal-protectionFailed = Windows nie mógł jej włączyć: { $reason }
