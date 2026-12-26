### Prune UI text. Generated from Prune 3.x by native/tools/convert-catalog.mjs,
### then kept by hand: 3.x's catalog is frozen and this file is the source now.

nav-reportBug = Rapportér en fejl
nav-dashboard = Oversigt
nav-diskMap = Diskkort
nav-applications = Programmer
nav-quarantine = Karantæne
nav-settings = Indstillinger
nav-startup = Opstart
nav-duplicates = Dubletter
nav-deepClean = Dybderensning
nav-freeUpSpace = Frigør plads
modeChoice-title = Hvordan skal Prune se ud?
modeChoice-intro = Du kan altid ændre det under Indstillinger.
modeChoice-simple = Enkel
modeChoice-simpleAbout = Alle skærme, forklaret i almindelige ord, med sikre valg klar.
modeChoice-full = Fuld
modeChoice-fullAbout = Alle skærme og alle detaljer, med hjælp når du beder om den.
modeChoice-continue = Fortsæt
nav-landmark = Hovedindhold
settings-language-title = Sprog
settings-language-description = Det sprog, Prunes egne skærme vises på.
settings-tabs-general = Generelt
settings-tabs-uninstall = Afinstaller
settings-tabs-cleanup = Oprydning
settings-tabs-about = Om
settings-title = Indstillinger
settings-loading = Indlæser indstillinger…
settings-loadError = Kunne ikke indlæse indstillinger: { $error }
settings-saveError = Kunne ikke gemme: { $error }
settings-appearance-title = Udseende
settings-appearance-description = Vælg Lyst eller Mørkt, eller lad System følge Windows.
settings-interfaceMode-title = Tilstand
settings-interfaceMode-description = Enkel viser hverdagsskærmene. Fuld viser alle skærme og værktøjer.
settings-minimizeToTray-title = Minimer til statusfeltet
settings-minimizeToTray-description = At lukke vinduet sender Prune til statusfeltet i stedet for at afslutte.
settings-lowPowerMode-title = Strømsparetilstand
settings-lowPowerMode-description = Sætter baggrundsanimationen på pause, gør de gennemsigtige glaspaneler til ensfarvede paneler og forkorter overgange til næsten øjeblikkelige. Slås automatisk til ved installation, hvis denne pc ser ud til at have gavn af det; du kan ændre det her når som helst.
settings-updateCheck-title = Søg efter opdateringer
settings-updateCheck-description = En gang om dagen spørger Prune api.github.com, om der findes en nyere udgivelse. Det er den eneste anmodning, Prune sender andre steder end denne maskine, og GitHub ser din IP-adresse, som enhver hjemmeside ville. Når der er en, vises en opdateringsknap nederst i sidepanelet, og intet downloades eller installeres, før du klikker på den.
settings-autoInstallUpdates-title = Installer opdateringer automatisk
settings-autoInstallUpdates-description = Downloader en ny version i baggrunden og installerer den næste gang Prune lukkes, i stedet for at vente på, at du klikker på opdateringsknappen. Kræver ovenstående opdateringstjek.
settings-updateStatus-checking = Tjekker…
settings-updateStatus-loadError = Kunne ikke tjekke for opdateringer: { $error }
settings-updateStatus-newerAvailable = Prune { $version } er tilgængelig.
settings-updateStatus-openDownloadPage = Åbn downloadsiden
settings-updateStatus-upToDate = Du har den nyeste version ({ $version }).
settings-updateStatus-openPageError = Kunne ikke åbne siden: { $error }
settings-showFreeSpace-title = Vis ledig plads på Diskkortet
settings-showFreeSpace-description = Tegner drevets ledige plads som endnu en blok, når du scanner et helt drev, så hver mappe læses som en andel af drevet i stedet for af den plads, der er i brug.
settings-deepCleanRemoval-title = Når Dybderensning fjerner filer
settings-deepCleanRemoval-quarantine-label = Flyt til karantæne (du kan sætte det tilbage)
settings-deepCleanRemoval-quarantine-description = Intet slettes. Filerne går i Prunes karantæne, og drevet får pladsen tilbage, når du tømmer den.
settings-deepCleanRemoval-delete-label = Slet nu (frigør pladsen, kan ikke fortrydes)
settings-deepCleanRemoval-delete-description = Filer fjernes, så snart du bekræfter, så pladsen er ledig med det samme. Regler, der mister data, spørger stadig først.
settings-deepCleanRemoval-deleteWarning = Med Slet nu kan Rens ikke fortrydes. Planlagte rensninger flytter stadig filer til karantæne.
settings-deepCleanRemoval-autoQuarantineNote = Bruges ikke, mens Dybderensning sletter filer med det samme.
settings-autoQuarantine-title = Auto-karantæne
settings-autoQuarantine-description = Dybderensning flytter det, den fjerner, til Prunes egen karantæne, hvor du kan sætte det tilbage. Slå dette fra, og det går i stedet til Windows Papirkurv — kan stadig gendannes, bare et sted du allerede ved, hvordan du tømmer.
settings-skipRecent-title = Lad nylige filer være
settings-skipRecent-description = Springer alt over, der er ændret inden for de sidste par timer. I en midlertidig mappe ser en fil, der lige nu skrives til, nøjagtig ud som en, der blev opgivet for to år siden — det er det, der forhindrer en halvfærdig installation i at blive fejet op. 0 slår det fra.
settings-skipRecent-hoursUnit = timer
settings-skipRecent-ariaLabel = Antal timer, nylige filer lades i fred
settings-restorePointCleanup-title = Gendannelsespunkt før fjernelse af rester
settings-restorePointCleanup-description = Oprettes, før Prune fjerner de restfiler og registreringsnøgler, du har valgt, også efter Gennemtving fjernelse. Slået til som standard; gør slet intet, hvis Systembeskyttelse er slået fra.
settings-hideUnavailable-title = Skjul rensere, der ikke gælder
settings-hideUnavailable-description = Det meste af listen er til software, denne maskine ikke har. At skjule dem efterlader kun det, der faktisk er her.
settings-quarantineRetention-title = Opbevaringstid for karantæne
settings-quarantineRetention-description = Alt, hvad Prune fjerner, går først til karantæne og bliver, indtil du tømmer den. Angiv et antal dage for at droppe sikkerhedskopier ældre end det. Lad det stå tomt for at beholde dem for altid.
settings-quarantineRetention-neverPlaceholder = Aldrig
settings-quarantineRetention-daysUnit = dage
settings-quarantineRetention-ariaLabel = Antal dage, karantænesikkerhedskopier beholdes
settings-quarantineMaxSize-title = Størrelsesgrænse for karantæne
settings-quarantineMaxSize-description = Et loft over hele karantænemappen. Over det går de ældste sikkerhedskopier først — den seneste droppes aldrig, så noget stort, du lige har fjernet, kan stadig gendannes, selv hvis det er større end loftet alene. Lad det stå tomt for ingen grænse.
settings-quarantineMaxSize-noLimitPlaceholder = Ingen grænse
settings-quarantineMaxSize-gbUnit = GB
settings-quarantineMaxSize-ariaLabel = Maksimal karantænestørrelse i gigabyte
settings-exclusions-title = Undtagelser
settings-exclusions-description = Mapper og filtyper, som Prune lader være i fred — Dybderensning springer dem over, og Diskkortet udelader dem — ud over dem, den allerede beskytter: System Volume Information, antivirus-karantæner, komponentlageret og et dusin andre. Mapper og registreringsdatabasenøgler, der står her, tilbydes heller aldrig som rester efter en afinstallation.
settings-exclusions-ariaLabel = Mappesti, filtype eller registreringsdatabasenøgle at ekskludere
settings-exclusions-add = Tilføj
settings-exclusions-invalidFormat = Skriv en fuld mappesti (D:\Games), en filtype (*.iso) eller en registreringsdatabasenøgle (HKCU\Software\Vendor).
settings-exclusions-formatHint = En fuld mappesti, en filtype skrevet som *.iso eller en registreringsdatabasenøgle som HKCU\Software\Vendor
settings-exclusions-none = Intet ekskluderet.
settings-exclusions-typeBadge = Type
settings-exclusions-folderBadge = Mappe
settings-exclusions-registryBadge = Registreringsdatabase
settings-exclusions-removeAriaLabel = Stop med at ekskludere { $value }
settings-cookiesToPreserve-title = Cookies der skal bevares
settings-cookiesToPreserve-description = Alt andet i en browsers cookiefil forsvinder, i det øjeblik du rengør den. Scan for at se, hvad der faktisk er der, og markér alt, der er værd at beholde.
settings-cookiesToPreserve-scanButton = Scan efter cookies
settings-cookiesToPreserve-scanning = Scanner…
settings-cookiesToPreserve-filterPlaceholder = Filtrer domæner…
settings-cookiesToPreserve-countSuffix =
    { $count ->
        [one] { $count } cookie
       *[other] { $count } cookies
    }
settings-cookiesToPreserve-none = Ingen cookies fundet.
settings-cookiesToPreserve-staleBadge = Ikke set i denne scanning
settings-cookiesToPreserve-scanErrorPrefix = Kunne ikke scanne efter cookies: { $message }
settings-cookiesToPreserve-fileErrorsNote =
    { $count ->
        [one] { $count } fil kunne ikke læses og blev sprunget over.
       *[other] { $count } filer kunne ikke læses og blev sprunget over.
    }
settings-cookiesToPreserve-checkboxAriaLabel = Behold cookies fra { $domain }
settings-sandboxTest-title = Sandkassetest
settings-sandboxTest-description = Kører den rigtige oprydningsmotor mod kun en engangs-midlertidig mappe — aldrig din faktiske Temp, Windows Temp eller miniaturecache — for at bevise, at scanning og sletning rent faktisk virker, før du stoler på dem med rigtige filer.
settings-sandboxTest-run = Kør sandkassetest
settings-sandboxTest-running = Kører…
settings-sandboxTest-allPassed = Alle kontroller bestået
settings-sandboxTest-failed = Sandkassetest mislykkedes
settings-warningConfirmations-title = Advarselsbekræftelser
settings-warningConfirmations-allAsk = Hver renser, der mister data, spørger, før den kører.
settings-warningConfirmations-someSet =
    { $count ->
        [one] { $count } renseradvarsel er sat til ikke at spørge igen.
       *[other] { $count } renseradvarsler er sat til ikke at spørge igen.
    }
settings-warningConfirmations-reset = Nulstil advarselsbekræftelser
settings-uninstallTab-beforeHeading = Før afinstallation
settings-uninstallTab-restorePointUninstall-title = Gendannelsespunkt før kørsel af et afinstallationsprogram
settings-uninstallTab-restorePointUninstall-description = Oprettes, før programmets eget afinstallationsprogram kører. Det kræver, at Prune kører som administrator, og Windows tillader ét om dagen, så hvis det ikke kan oprettes, fortsætter afinstallationen, og dialogen fortæller det.
settings-uninstallTab-registryBackup-title = Sikkerhedskopier registreringsdatabasen før afinstallation
settings-uninstallTab-registryBackup-description = Eksporterer HKLM\SOFTWARE og HKCU\Software, typisk flere hundrede MB, og beholder de nyeste 3. Kan sikkerhedskopien ikke oprettes, kører afinstallationen ikke.
settings-uninstallTab-deleteLockedFiles-title = Slet låste filer ved næste genstart
settings-uninstallTab-deleteLockedFiles-description = Filer, som et andet program stadig har åbne, fjernes næste gang du genstarter computeren, i stedet for kun at blive rapporteret som sprunget over. Kræver administrator, ellers bliver de fortsat kun rapporteret som sprunget over.
settings-uninstallTab-afterHeading = Efter afinstallation
settings-uninstallTab-scanLeftovers-title = Scan for rester efter afinstallation
settings-uninstallTab-scanLeftovers-description = Leder efter filer, registreringsnøgler og planlagte opgaver, afinstallationsprogrammet har efterladt. Fra, kører Prune bare programmets eget afinstallationsprogram og stopper der.
settings-uninstallTab-preselect-title = Afkryds hver rest som standard
settings-uninstallTab-preselect-description = Gennemgangen åbner med alt, den fandt, afkrydset. Fra, åbner den med intet afkrydset, og du vælger.
settings-uninstallTab-keepHistory-title = Behold en afinstallationshistorik
settings-uninstallTab-keepHistory-description = Oversigtens liste over nylige fjernelser og den plads, de frigjorde. Fra, registreres intet nyt.
settings-uninstallTab-destinationHeading = Restfiler går til
settings-uninstallTab-leftoverOptions-quarantine-label = Karantæne
settings-uninstallTab-leftoverOptions-quarantine-description = Flyttet til Prunes egen sikkerhedskopi og kan gendannes fra Karantæne-skærmen. Standard.
settings-uninstallTab-leftoverOptions-recycle-label = Papirkurven
settings-uninstallTab-leftoverOptions-recycle-description = Kan gendannes fra Windows egen papirkurv og frigøres, når du tømmer den.
settings-uninstallTab-leftoverOptions-permanent-label = Slet permanent
settings-uninstallTab-leftoverOptions-permanent-description = Slettet direkte. Intet at gendanne.
settings-uninstallTab-permanentWarning = Restfiler slettes direkte og kan ikke gendannes, hverken fra karantæne eller andre steder. Tjek listen, før du bekræfter den.
settings-uninstallTab-registryNote = Registreringsnøgler eksporteres til karantæne, før de fjernes, uanset hvad du vælger.
settings-about-reportTitle = Rapportér en fejl
settings-about-reportDescription = Åbner et forudfyldt issue på GitHub. Prune sender ikke selv noget, og du ser alt, før noget bliver sendt.
settings-about-reportButton = Rapportér en fejl
settings-about-description = Et lokalt, offline afinstallations- og oprydningsværktøj til Windows — tvungen fjernelse med scanning efter restfiler, sikker karantæne før sletning, diskkortlægning og en renser, der viser en forhåndsvisning, før den fjerner noget.
settings-automation-title = Automatisering
settings-automation-description = Kører, mens Prune er åben. Den kan ikke vække en sovende maskine — et vindue, der passerer, mens computeren er slukket, rapporteres som forpasset i stedet for stille sprunget over, og indhentes næste gang du åbner appen.
settings-automation-scheduled = Planlagt
settings-automation-off = Fra
settings-automation-howOften = Hvor ofte
settings-automation-day = Dag
settings-automation-at = Kl.
settings-automation-whatItDoes = Hvad den gør
settings-automation-everyDay = Hver dag
settings-automation-everyWeek = Hver uge
settings-automation-measureOnly = Kun måling
settings-automation-clean = Rens
settings-automation-cleanWarning = Dette fjerner filer uden at nogen holder øje. Den renser de regler, Dybderensning anbefaler, og som faktisk har noget i sig, og alt går stadig til karantæne — så tjek opbevaringsindstillingen ovenfor, før du lader dette være tændt.
settings-automation-nextRun = Næste kørsel:
settings-automation-lastRun = Sidste kørsel:
settings-automation-weekdays-sunday = Søndag
settings-automation-weekdays-monday = Mandag
settings-automation-weekdays-tuesday = Tirsdag
settings-automation-weekdays-wednesday = Onsdag
settings-automation-weekdays-thursday = Torsdag
settings-automation-weekdays-friday = Fredag
settings-automation-weekdays-saturday = Lørdag
dashboard-scheduleBadge-missed =
    { $count ->
        [one] { $count } planlagt kørsel blev forpasset, mens pc'en var slukket
       *[other] { $count } planlagte kørsler blev forpasset, mens pc'en var slukket
    }
dashboard-scheduleBadge-due = En planlagt kørsel skal køre nu
dashboard-systemHealth-driveDetailHeading = Diskdetaljer
dashboard-driveHealth-title = Diskens tilstand
dashboard-driveHealth-error = Kunne ikke læse diskens tilstand: { $message }
dashboard-driveHealth-loading = Læser diskens tilstand…
dashboard-driveHealth-unknownStatus = Ukendt
dashboard-driveHealth-lifeRemaining = { $percent }% levetid tilbage
dashboard-driveHealth-poweredOn = { $hours } t tændt
dashboard-driveHealth-reportsStatus = Windows rapporterer denne disk som { $status }.
dashboard-driveHealth-statusUnknown = status ukendt
dashboard-driveHealth-needsAdmin = Slitage, temperatur og tændt-tid kræver administratoradgang — Prune viser ikke et opdigtet tal i stedet.
dashboard-driveHealth-readWear = Læs diskslitage (admin)
dashboard-driveHealth-waitingApproval = Venter på godkendelse…
dashboard-driveHealth-notApproved = Ikke godkendt — viser stadig det, Windows rapporterer.
dashboard-driveHealth-noWearData = Denne disk rapporterer ingen slitagedata, selv som administrator.
dashboard-driveHealth-uncorrectedErrors =
    { $read ->
        [one] { $write ->
            [one] 1 ukorrigeret læsefejl · 1 ukorrigeret skrivefejl
           *[other] { $read } ukorrigeret læsefejl · { $write } ukorrigerete skrivefejl
        }
       *[other] { $write ->
            [one] { $read } ukorrigerete læsefejl · { $write } ukorrigeret skrivefejl
           *[other] { $read } ukorrigerete læsefejl · { $write } ukorrigerete skrivefejl
        }
    }
dashboard-smart-header = Rapporteret af disken
dashboard-smart-powerOnHours = Timer tændt
dashboard-smart-powerCycles = Tænd/sluk-cyklusser
dashboard-smart-dataWritten = Data skrevet
dashboard-smart-dataRead = Data læst
dashboard-smart-spareBlocks = Reserveblokke
dashboard-smart-unsafeShutdowns = Usikre nedlukninger
dashboard-smart-mediaErrors = Mediefejl
dashboard-smart-errorLogEntries = Fejlloggens poster
dashboard-measuring = måler…
dashboard-space-drive = Disk { $letter }:
dashboard-space-heading = Hvor bliver pladsen af?
dashboard-space-summary = { $used } brugt af { $total } · { $free } ledig
dashboard-space-loading = Læser diskplads…
dashboard-space-barLabel = Diskplads: installerede programmer { $programs }, alt andet { $other }, ledig { $free }.
dashboard-space-barLabelMeasuring = Diskplads: { $used } brugt, { $free } ledig. Installerede programmer måles stadig.
dashboard-space-legendPrograms = Installerede programmer
dashboard-space-legendOther = Alt andet
dashboard-space-legendUsed = Brugt
dashboard-space-legendFree = Ledig
dashboard-space-unsized =
    { $count ->
        [one] { $count } program uden størrelse
       *[other] { $count } programmer uden størrelse
    }
dashboard-space-exceedsUsed = Programmernes samlede størrelse er større end det, der er brugt på denne disk.
dashboard-largest-heading = Største programmer
dashboard-largest-openApplications = Åbn Programmer
dashboard-largest-installedCount = Installeret: { $count }
dashboard-largest-measuring = Måler programstørrelser…
dashboard-largest-none = Ingen programmer har en målt størrelse endnu.
dashboard-largest-notInList = De øvrige { $size } står ikke på programlisten.
dashboard-largest-seeDiskMap = Se det i Diskkort.
dashboard-quiet-scoreOf = { $score } af 100
dashboard-quiet-driveDetails = Diskoplysninger
dashboard-quiet-junkTitle = Uønskede filer
dashboard-quiet-junkNotMeasured = Ikke målt
dashboard-quiet-junkMeasure = Mål
dashboard-quiet-junkProgress = Måler… { $scanned } af { $total }
dashboard-quiet-junkMeasuring = Måler…
dashboard-quiet-junkBasis =
    { $count ->
        [one] På tværs af { $count } anbefalede renser
       *[other] På tværs af { $count } anbefalede rensere
    }
dashboard-quiet-junkError = Kunne ikke måle uønskede filer: { $message }
dashboard-quiet-openDeepClean = Åbn Dybderensning
dashboard-quiet-leftTitle = Rester
dashboard-quiet-leftCount =
    { $count ->
        [one] { $count } program
       *[other] { $count } programmer
    }
dashboard-quiet-leftNone = Ingen rester.
dashboard-quiet-leftReview = Gennemgå
dashboard-recentActivity-title = Seneste aktivitet
dashboard-recentActivity-empty = Ingen afinstallationer endnu.
dashboard-recentActivity-freed = frigjort
diskMap-title = Diskkort
diskMap-unscannedLabel = Ikke scannet
diskMap-aggregateCell =
    { $count ->
        [one] { $count } mindre element
       *[other] { $count } mindre elementer
    }
diskMap-subtitle = Diskforbrug: hvad der bruger pladsen på denne disk, og hvor.
diskMap-fastIndexSummary = { $count } filer og mapper læst fra diskens eget indeks.
diskMap-browsingInstant = Gennemsyn er øjeblikkeligt herfra.
diskMap-indexIncomplete = En del af indekset kunne ikke læses, så totalerne er et minimum.
diskMap-scanningDrive = Scanner disk…
diskMap-readingDrive = Læser disken…
diskMap-rescanButton = Genscan disk (admin)
diskMap-fastScanButton = Hurtig scanning (admin)
diskMap-loading-heading = Læser hver mappe under
diskMap-loading-note = Én mappe ad gangen, hvilket er den eneste måde at gøre det på uden administratoradgang. En hel disk kan tage et minut og bliver måske ikke færdig.
diskMap-loading-indexButton = Læs i stedet diskindekset (admin)
diskMap-driveRootPrompt-heading = Læs hele disken
diskMap-driveRootPrompt-fastTitle = Hurtig scanning
diskMap-driveRootPrompt-recommended = Anbefalet
diskMap-driveRootPrompt-fastExplain = Læser diskens eget filindeks: hver fil på { $path } på få sekunder.
diskMap-driveRootPrompt-fastNeeds = Kræver administratorgodkendelse, så Windows viser en UAC-anmodning.
diskMap-driveRootPrompt-crawlTitle = Gennemgå mapper
diskMap-driveRootPrompt-crawlExplain = Åbner mapper én ad gangen. Ingen tilladelse nødvendig.
diskMap-driveRootPrompt-crawlLimit = Passer til én enkelt mappe. Et helt drev kan den ikke nå igennem, så det meste vises som ikke scannet.
diskMap-driveRootPrompt-crawlButton = Gennemgå mapper i stedet
diskMap-scanProgress-scanning = Scanner { $path }
diskMap-scanProgress-filesProcessed = { $files } filer scannet · { $size } behandlet
diskMap-scanProgress-noTotalNote = Der kendes ingen samlet størrelse for denne scanning, så der vises ingen procent — tællerne viser, hvad der er læst indtil nu.
diskMap-scanProgress-indexNote = Windows rapporterer ikke fremdrift, mens drevets indeks læses, så der vises ingen procent — kun tiden indtil nu.
diskMap-scanProgress-elapsed = Forløbet tid { $time }
diskMap-scanProgress-complete = Scanning fuldført
diskMap-scanProgress-completeCounts = Scanning fuldført — { $files } filer, { $size }
diskMap-scanProgress-stoppedEarly = Scanningen stoppede før tid
diskMap-scanProgress-stoppedEarlyCounts = Scanningen stoppede før tid — indtil nu { $files } filer, { $size }
diskMap-scanProgress-upToLeft = Op til { $time } tilbage
diskMap-scanProgress-aboutLeft = Omkring { $time } tilbage, baseret på din sidste scanning
diskMap-scanProgress-takingLonger = Det tager længere end din sidste scanning
diskMap-scanProgress-indexNoteEstimate = Windows rapporterer ikke fremdrift, mens drevets indeks læses, så der vises ingen procent — dette skøn er, hvor lang tid din sidste scanning tog.
diskMap-scanProgress-durationSeconds = { $n } s
diskMap-scanProgress-durationMinutes = { $m } min. { $s } s
diskMap-scanProgress-stopping = Stopper…
diskMap-scanProgress-scanAgain = Scan igen
diskMap-scanProgress-retry = Prøv igen
diskMap-scanProgress-barLabel = Scanningsforløb
diskMap-scanFailure = Kunne ikke scanne "{ $path }": { $error }
diskMap-fastScanDeclined = Ikke godkendt — bruger stadig mappe-for-mappe-scanningen.
diskMap-truncated-withCoverage = Denne scanning løb tør for tid: den målte { $measured } af de { $used } i brug ({ $percent }%). Det, den målte, er reelt; resten vises som uscannet, ikke som tomt.
diskMap-truncated-withoutCoverage = Denne scanning løb tør for tid, før den blev færdig med disken. Alt, den faktisk målte, er reelt, men mapper, den aldrig nåede, vises som uscannet frem for tomt — læs ikke dette som et fuldstændigt billede af, hvad der bruger din plads.
diskMap-truncated-stoppedWithCoverage = Du stoppede scanningen: den målte { $a } af de { $b } i brug ({ $c }%). Det målte er reelt; resten vises som ikke scannet, ikke som tomt.
diskMap-truncated-stoppedWithoutCoverage = Du stoppede scanningen før tid. Det målte er reelt; mapper, den ikke nåede, vises som ikke scannede, ikke som tomme — det er ikke et fuldt billede af, hvad der bruger din plads.
diskMap-truncated-rescanLink = Kør i stedet en hurtig scanning
diskMap-view-tree = Træ
diskMap-view-files = Filer
diskMap-folderTable-empty = Intet at vise i denne mappe.
diskMap-folderTable-rowLabel = Åbn { $a }, { $b }
diskMap-folderTable-notScanned = Ikke scannet
diskMap-folderTable-columns-folder = Mappe
diskMap-folderTable-columns-size = Størrelse
diskMap-folderTable-columns-items = Elementer
diskMap-folderTable-columns-files = Filer
diskMap-folderTable-columns-folders = Mapper
diskMap-folderTable-columns-modified = Ændret
diskMap-extensionPanel-header = Efter filtype
diskMap-extensionPanel-typeCount =
    { $n ->
        [one] { $n } type
       *[other] { $n } typer
    }
diskMap-extensionPanel-noType = ingen type
diskMap-extensionPanel-footer = { $bytes } fordelt på { $count } filer
diskMap-extensionPanel-unopenedFolders = {" "}· { $bytes } i mapper, scanningen ikke åbnede
diskMap-largestFiles-empty = Scanningen fandt ingen filer at vise.
diskMap-tooltip-notMeasured = { $bytes } ikke målt
diskMap-tooltip-aggregated = De mindste elementer i denne mappe, grupperet sammen.
diskMap-tooltip-unscanned = Scanningen stoppede, før den nåede hertil. Den reelle størrelse er ukendt.
diskMap-rowActionsLabel = Handlinger for { $a }
diskMap-cellOpenLabel = Åbn { $name }
diskMap-contextMenu-openInExplorer = Åbn i Stifinder
diskMap-contextMenu-copyPath = Kopiér sti
diskMap-contextMenu-moveToQuarantineMenu = Flyt til karantæne…
diskMap-toasts-moved = Flyttet til karantæne: { $name }
diskMap-toasts-restoreHint = Gendan det fra skærmen Karantæne.
diskMap-toasts-pathCopied = Sti kopieret.
diskMap-toasts-copyFailed = Kunne ikke kopiere den sti.
diskMap-toasts-moveFailed = Dette kunne ikke flyttes.
diskMap-removeModal-label = Flyt til karantæne
diskMap-removeModal-heading = Flyt dette til karantæne?
diskMap-removeModal-note = Det bliver flyttet, ikke slettet — gendan det når som helst fra skærmen Karantæne.
diskMap-removeModal-folder = Mappe
diskMap-removeModal-file = Fil
diskMap-removeModal-cancel = Annuller
applications-loading = Læser installerede programmer…
applications-loadError = Kunne ikke indlæse programmer: { $error }
applications-search-placeholder = Søg i programmer…
applications-search-label = Søg i programmer
applications-filters-all = Alle
applications-filters-unused = Ubrugt
applications-filters-store = Store
applications-filters-extensions = Udvidelser
applications-filters-broken = Rester
applications-filters-storeCount = Store ({ $n })
applications-filters-extensionsCount = Udvidelser ({ $n })
applications-filters-brokenCount = Rester ({ $n })
applications-filters-chocolatey = Chocolatey
applications-filters-unregistered = Ikke registreret
applications-filters-windows = Windows
applications-filters-chocolateyCount = Chocolatey ({ $n })
applications-filters-unregisteredCount = Ikke registreret ({ $n })
applications-filters-windowsCount = Windows ({ $n })
applications-filters-unsigned = Usigneret
applications-filters-unsignedCount = Usigneret ({ $n })
applications-filters-otherUsers = Andre konti
applications-filters-otherUsersCount = Andre konti ({ $n })
applications-columns-application = Program
applications-columns-size = Størrelse
applications-columns-version = Version
applications-columns-type = Type
applications-columns-installed = Installeret
applications-columns-new = Ny
applications-columns-company = Firma
applications-columns-website = Websted
applications-badges-broken = Rester
applications-badges-running = Kører
applications-badges-store = Store
applications-badges-disabled = Deaktiveret
applications-badges-unused = Ubrugt
applications-selectRow = Vælg { $name }
applications-selectAll = Vælg alle viste
applications-clearSelection = Ryd markering
applications-retry = Prøv igen
applications-reveal-button = Mappe
applications-reveal-notFound = Ikke fundet
applications-reveal-ariaLabel = Åbn mappen for { $name }
applications-viaBrowser = via browseren
applications-inWindows-button = I Windows
applications-inWindows-ariaLabel = Åbn Windows-indstillinger — Windows tillader ikke, at { $name } fjernes herfra
applications-uninstall = Afinstaller
applications-forceRemove = Gennemtving fjernelse
applications-openFolder = Åbn mappe
applications-copyUninstallCommand = Kopiér afinstallationskommando
applications-commandCopied = Afinstallationskommandoen er kopieret.
applications-unusedDefinition = Markeret som ikke brugt for nylig. Prune fører ikke sin egen startshistorik, så tjek, før du fjerner noget på denne liste.
applications-copyFailed = Kunne ikke kopiere det.
applications-empty-plain = Intet matcher.
applications-empty-noPrograms = Kunne ikke finde nogen installerede programmer. Det er usædvanligt på en rigtig Windows-installation — prøv igen.
applications-empty-withQuery = Intet matcher "{ $query }".
applications-empty-withFilter = Intet matcher i { $filterLabel }.
applications-empty-withQueryAndFilter = Intet matcher "{ $query }" i { $filterLabel }.
applications-empty-hiddenCount =
    { $count ->
        [one] { $count } post er skjult af det aktuelle filter.
       *[other] { $count } poster er skjult af det aktuelle filter.
    }
applications-empty-clear = Ryd søgning og filtre
applications-footer-selected = { $count } valgt
applications-footer-unknownSizes = + { $count } af ukendt størrelse
applications-footer-clear = Ryd
applications-footer-uninstallCount =
    { $count ->
        [one] Afinstaller { $count } program
       *[other] Afinstaller { $count } programmer
    }
applications-footer-installations = Installationer: { $count }
applications-footer-showingOf = Viser { $shown } af { $total }
applications-footer-newInDays =
    { $count ->
        [one] { $count } ny inden for { $days } dage
       *[other] { $count } nye inden for { $days } dage
    }
applications-footer-total = i alt
applications-batchReasons-orphaned = Dets afinstallationsprogram er defekt — brug Gennemtving fjernelse i stedet.
applications-batchReasons-extension = Browserudvidelser fjernes fra selve browseren.
applications-batchReasons-storeNoPackage = Denne Store-app har intet pakkenavn at fjerne.
applications-batchReasons-storeProtected = Windows markerer denne app som en del af systemet og tillader ikke, at den fjernes.
applications-batchReasons-storeUnknown = Windows har ikke oplyst, om denne app kan fjernes, så den er udeladt fra batchen.
applications-batchReasons-noCommand = Der er ikke registreret nogen afinstallationskommando for dette program.
applications-batchReasons-chocolatey = Chocolatey-pakker fjernes én ad gangen, gennem Chocolatey.
applications-batchReasons-unregistered = Programmer, der ikke er registreret, fjernes ét ad gangen med Gennemtvungen afinstallation.
applications-batchReasons-windows = Windows-funktioner og -opdateringer ændres én ad gangen, hver efter et gendannelsespunkt.
applications-batchReasons-otherUser = Programmer fra en anden konto fjernes ét ad gangen med Tvungen afinstallation.
applications-storeRemoveDialog-heading = Fjern { $name }?
applications-storeRemoveDialog-body = Dette fjerner appen for din konto sammen med dens indstillinger og gemte data. I modsætning til alt andet, Prune fjerner, går den ikke i Karantæne og kan ikke gendannes herfra — for at få den tilbage skal du installere den igen fra Microsoft Store.
applications-storeRemoveDialog-cancel = Annuller
applications-storeRemoveDialog-close = Luk
applications-storeRemoveDialog-removeApp = Fjern app
applications-storeRemoveDialog-removing = Fjerner…
quarantine-title = Karantæne
quarantine-loading = Indlæser karantæne…
quarantine-loadError = Kunne ikke indlæse karantæne: { $error }
quarantine-summary-phrase =
    { $atLeast ->
        [true] { $count ->
            [one] { $count } batch · mindst { $total } tilbageholdt
           *[other] { $count } batches · mindst { $total } tilbageholdt
        }
       *[false] { $count ->
            [one] { $count } batch · { $total } tilbageholdt
           *[other] { $count } batches · { $total } tilbageholdt
        }
    }
quarantine-summary-withLimit =
    { $atLeast ->
        [true] { $count ->
            [one] { $count } batch · mindst { $total } tilbageholdt af { $max }
           *[other] { $count } batches · mindst { $total } tilbageholdt af { $max }
        }
       *[false] { $count ->
            [one] { $count } batch · { $total } tilbageholdt af { $max }
           *[other] { $count } batches · { $total } tilbageholdt af { $max }
        }
    }
quarantine-summary-unmeasuredSuffix = {" "}· { $count } umålt
quarantine-overCapWarning = Over grænsen på { $max }. Den seneste sikkerhedskopi fjernes aldrig for at gøre plads, så denne bliver, indtil du gendanner eller sletter den.
quarantine-emptyButton = Tøm Karantæne
quarantine-confirmEmptyPrompt = Slet hver batch permanent?
quarantine-cancel = Annuller
quarantine-confirm = Bekræft
quarantine-emptying = Tømmer…
quarantine-empty-heading = Intet i karantæne.
quarantine-empty-bodyBoth = Alt, hvad en afinstallation eller en Dybderensning fjerner, havner her først. Det bliver, indtil du tømmer det, så en fil taget ved en fejl altid kan gendannes.
quarantine-empty-bodyDeepCleanOnly = Alt, hvad en Dybderensning fjerner, havner her først — det bliver, indtil du tømmer det. Rester fra en afinstallation går direkte til Papirkurven eller slettes permanent; skift det i Indstillinger → Afinstallation.
quarantine-empty-bodyUninstallOnly = Alt, hvad en afinstallations rester fjerner, havner her først — det bliver, indtil du tømmer det. Dybderensning sletter filer med det samme eller sender dem til Papirkurven; skift det i Indstillinger → Oprydning.
quarantine-empty-bodyNeither = Lige nu havner intet her. Dybderensning sletter med det samme, og en afinstallations rester går direkte til Papirkurven eller slettes permanent — sæt en af dem tilbage til Karantæne i Indstillinger, hvis du vil have en fjernelse, du kan fortryde.
quarantine-deleteConfirmPrompt = Slet for altid?
quarantine-restore = Gendan
quarantine-restoring = Gendanner…
quarantine-deletePermanently = Slet permanent
quarantine-deleteBatch = Slet batch
quarantine-deleteAll = Slet alle ({ $n })
quarantine-restored = { $name } er gendannet.
quarantine-showAllFiles = Vis alle { $n } filer
quarantine-showFewerFiles = Vis færre filer
quarantine-deleting = Sletter…
startup-title = Opstart
startup-subtitle = Det, der kører, når du logger ind: de Run-nøgler og opstartsmapper, Windows læser, grupperet efter hvor de ligger — det afgør, hvem en post gælder for, og hvad der skal til for at fjerne den. En post, hvis fil er væk, er blevet efterladt af et program, der blev fjernet skødesløst, og Windows forsøger at starte den hver gang.
startup-loading = Læser opstartsposter…
startup-loadError = Kunne ikke læse opstartsposterne: { $error }
startup-empty-heading = Intet kører ved login.
startup-empty-body = Prune tjekkede Run- og RunOnce-nøglerne i begge registreringsdatabase-hives og begge opstartsmapper. Et program, der tilføjer sig selv senere, vil dukke op her.
startup-counts-total =
    { $n ->
        [one] { $n } post
       *[other] { $n } poster
    }
startup-counts-enabled = { $n } aktiveret
startup-counts-runningNow = { $n } kører nu
startup-counts-broken = { $n } peger på en fil, der er væk
startup-columns-name = Opstartsnavn
startup-columns-command = Startsti
startup-columns-description = Beskrivelse
startup-columns-publisher = Udgiver
startup-columns-status = Status
startup-switchAriaLabel = Start { $name } ved login
startup-copyPath = Kopiér sti
startup-pathCopied = Sti kopieret.
startup-copyFailed = Kunne ikke kopiere det.
startup-status-invalid = Ugyldig
startup-status-running = Kører
startup-status-notChecked = Ikke tjekket
startup-status-off = Fra
startup-status-notRunning = Kører ikke
startup-groups-Startup_20_folder_7c_machine = Opstartsmappe for alle brugere
startup-groups-Startup_20_folder_7c_user = Opstartsmappe for aktuel bruger
startup-groups-Run_7c_user = Register: HKCU Run
startup-groups-Run_7c_machine = Register: HKLM Run
startup-groups-Run_20__28_32_2d_bit_29__7c_machine = Register: HKLM Run (32-bit)
startup-groups-RunOnce_7c_user = Register: HKCU RunOnce
startup-groups-RunOnce_7c_machine = Register: HKLM RunOnce
startup-groups-RunOnce_20__28_32_2d_bit_29__7c_machine = Register: HKLM RunOnce (32-bit)
startup-groups-Run_20__28_policy_29__7c_user = Register: HKCU Policies\Explorer\Run
startup-groups-Run_20__28_policy_29__7c_machine = Register: HKLM Policies\Explorer\Run
startup-groupEnabledOf = { $enabledCount } af { $total } aktiveret
startup-groupAdminNote = Ændring af disse kræver administratorrettigheder
startup-footerNote = At slå en post fra registrerer beslutningen i StartupApproved, det samme sted Windows egne Startprogrammer-indstillinger og Jobliste læser og skriver til. Intet slettes: Run-værdien eller genvejen forbliver, hvor den er, så ændringen kan fortrydes herfra eller fra et af de to andre steder.
startup-remove-button = Fjern
startup-remove-removing = Fjerner…
startup-remove-toast = Fjernede { $name }.
startup-footerNoteSystem = En planlagt opgave slås fra på selve opgaven, og en tjeneste sættes til manuel start, så alt, der har brug for den, stadig kan starte den. Begge slås til igen på samme måde.
startup-removeInvalid-button = Fjern { $n } ugyldige
startup-removeInvalid-removing = Fjerner…
startup-removeInvalid-toast =
    { $n ->
        [one] Fjernede { $n } ugyldig post.
       *[other] Fjernede { $n } ugyldige poster.
    }
startup-removeInvalid-batchName = Ugyldige startposter
startup-search-placeholder = Filtrer efter navn, sti eller udgiver
startup-search-noMatches = Ingen poster matcher “{ $query }”.
startup-menu-more = Flere handlinger for { $name }
startup-menu-run = Kør nu
startup-menu-end = Afslut proces
startup-menu-openLocation = Åbn placering
startup-menu-openFolder = Åbn overordnet mappe
startup-menu-copyPath = Kopiér startsti
startup-menu-remove = Fjern
startup-menu-started = Startede { $name }.
startup-menu-ended = Afsluttede { $name }.
startup-menu-failed = Det lykkedes ikke: { $error }
startup-add-button = Tilføj post…
startup-add-title = Tilføj en startpost
startup-add-name = Navn
startup-add-command = Program
startup-add-commandHint = Programmet, der skal startes, med eventuelle argumenter efter.
startup-add-browse = Gennemse…
startup-add-scope = Start for
startup-add-user = Denne bruger
startup-add-machine = Alle brugere
startup-add-machineNote = Tilføjelse for alle brugere beder om administrator.
startup-add-kind = Starter
startup-add-run = Ved hver logon
startup-add-runOnce = Kun ved næste logon
startup-add-folder = Genvej i mappen Startup
startup-add-cancel = Annuller
startup-add-confirm = Tilføj post
startup-add-adding = Tilføjer…
startup-add-added = Tilføjede { $name }.
startup-export-button = Eksportér
startup-export-csv = CSV-regneark
startup-export-html = Webside
startup-export-txt = Almindelig tekst
startup-export-title = Startposter
startup-export-location = Placering
startup-removeDisabled-button = Fjern { $n } deaktiverede
startup-removeDisabled-removing = Fjerner…
startup-removeDisabled-toast =
    { $n ->
        [one] Fjernede { $n } deaktiveret post.
       *[other] Fjernede { $n } deaktiverede poster.
    }
startup-removeDisabled-batchName = Deaktiverede startposter
duplicates-title = Dubletfiler
duplicates-subtitle = Filer der er byte-for-byte identiske, ikke bare samme størrelse. Peg det mod en mappe, du faktisk opbevarer ting i — at læse et helt drev for at sammenligne det med sig selv tager langt længere tid, end det er værd, og finder for det meste maskinens egne kopier af sine egne filer.
duplicates-folderPlaceholder = Mappesti, for eksempel { $a }
duplicates-stoppedNote = Stoppet — intet blev sammenlignet.
duplicates-recent-heading = Seneste mapper
duplicates-folderInputAriaLabel = Mappe til søgning efter dubletter
duplicates-stop = Stop
duplicates-findButton = Find dubletter
duplicates-compareNote = Sammenligner størrelser først, derefter en stikprøve, derefter hele filen — så de fleste filer læses aldrig.
duplicates-reading = Læser { $folder }
duplicates-readingNote = Størrelser først, derefter en 64 KB-stikprøve af alt, der deler en, derefter hele indholdet af det, der stadig matcher.
duplicates-empty-heading = Ingen dubletfiler her.
duplicates-empty-scanned = { $count } filer sammenlignet.
duplicates-empty-truncatedSuffix = {" "}Scanningen blev afbrudt, så dette er ikke hele mappen.
duplicates-summarySets = { $count } sæt
duplicates-recoverable = { $formatted } kan frigøres
duplicates-keepOldest = Behold ældste
duplicates-keepNewest = Behold nyeste
duplicates-clear = Ryd
duplicates-truncatedWarning = Scanningen blev afbrudt, så der kan være flere sæt end disse.
duplicates-tags-keep = Behold
duplicates-tags-toQuarantine = Til karantæne
duplicates-group-identicalCopies = { $count } identiske kopier · { $size } hver
duplicates-group-allTickedWarning = Hver kopi i dette sæt er markeret — fjern markeringen af en for at beholde den.
duplicates-footer-selected = { $count } valgt · { $formatted }
duplicates-footer-moving = Flytter…
duplicates-footer-wouldLose = { $count } sæt ville miste alle kopier
duplicates-footer-moveButton = Flyt valgte til karantæne
duplicates-modal-label = Flyt dubletter til karantæne
duplicates-modal-heading =
    { $count ->
        [one] Flyt { $count } kopi til karantæne?
       *[other] Flyt { $count } kopier til karantæne?
    }
duplicates-modal-body = Det frigør { $a }, når du tømmer karantænen. Hvert sæt beholder mindst én kopi, og intet slettes — du kan gendanne det hele fra Karantæne.
duplicates-modal-cancel = Annuller
duplicates-modal-confirmButton = Flyt til karantæne
duplicates-toasts-moved =
    { $count ->
        [one] Flyttede { $count } kopi til karantæne.
       *[other] Flyttede { $count } kopier til karantæne.
    }
duplicates-toasts-restoreHint = Gendan dem fra Karantæne-skærmen.
duplicates-toasts-failed = { $count } kunne ikke flyttes.
duplicates-toasts-failedDetail = De er muligvis åbne eller på et andet drev.
deepClean-title = Dybderensning
deepClean-subtitle = Alle caches, logfiler, dumps og rester, som Prune kan finde, målt på denne maskine i stedet for anslået. Intet slettes direkte — alt, hvad Rens tager, går først til Karantæne, hvor du kan sætte det tilbage.
deepClean-subtitleDelete = Alle caches, logfiler, dumps og rester, som Prune kan finde, målt på denne maskine i stedet for anslået. Rens sletter det, du har markeret, med det samme og frigør pladsen. Det kan ikke fortrydes.
deepClean-scanLog-header = Scanningsoutput
deepClean-scanLog-scanningAnnounce = Scanner { $total } placeringer.
deepClean-scanLog-finishedAnnounce = Scanning færdig. { $scanned } af { $total } placeringer målt.
deepClean-scanLog-searching = Søger i din profil… { $items } emner tjekket
deepClean-scanLog-wiping = Skriver nuller… { $written } af { $total }
deepClean-scanLog-starting = Starter…
deepClean-scanLog-idle = Tryk på Forhåndsvisning for at måle, hvad der kan renses.
deepClean-emptyState = Intet scannet endnu.
deepClean-scanErrorPrefix = Kunne ikke scanne: { $error }
deepClean-cleanErrorPrefix = Kunne ikke rense: { $error }
deepClean-cleanupComplete = Oprydning fuldført.
deepClean-cleanupStopped = Oprydning stoppet.
deepClean-resultFreed = Frigjorde { $formatted }
deepClean-resultMoved = Flyttede { $formatted } til karantæne. Pladsen kommer tilbage, når du tømmer den.
deepClean-resultRecycled = Flyttede { $formatted } til Papirkurven. Pladsen kommer tilbage, når du tømmer den.
deepClean-openQuarantine = Åbn karantæne
deepClean-resultWiped = Skrev { $size } nuller over den ledige plads og slettede dem derefter. Der blev ikke frigjort plads.
deepClean-resultWipeStopped = Stoppet efter at have skrevet { $size } nuller over den ledige plads. Fyldfilen blev slettet.
deepClean-resultLockedSuffix =
    { $count ->
        [one] {" "}— sprang { $count } låst fil over
       *[other] {" "}— sprang { $count } låste filer over
    }
deepClean-needsAdminBanner =
    { $count ->
        [one] { $count } element kræver administratoradgang for at blive målt og ryddet op.
       *[other] { $count } elementer kræver administratoradgang for at blive målt og ryddet op.
    }
deepClean-cleanAsAdmin = Ryd op som administrator
deepClean-before-body = Prune måler hver kategori på disken i stedet for at anslå. Det tager cirka et halvt minut.
deepClean-before-scanning = Scanner…
deepClean-before-preview = Forhåndsvisning
deepClean-hiddenNote =
    { $count ->
        [one] { $count } renser skjult, fordi softwaren ikke er installeret. Indstillinger › Oprydning for at vise dem.
       *[other] { $count } rensere skjult, fordi softwaren ikke er installeret. Indstillinger › Oprydning for at vise dem.
    }
deepClean-footer-totalLabel = Samlet plads at frigøre:
deepClean-footer-notMeasuredYet = ikke målt endnu
deepClean-footer-previewFirst = Se først en forhåndsvisning for at se, hvad der frigøres.
deepClean-footer-unmeasuredSuffix = {" "}· { $count } ikke målt
deepClean-footer-modeQuarantine = Flytter til karantæne.
deepClean-footer-modeRecycle = Flytter til Papirkurven.
deepClean-footer-modeDelete = Sletter med det samme.
deepClean-footer-selectEverything = Vælg alt
deepClean-footer-clear = Ryd
deepClean-footer-selectedCount = { $count } valgt
deepClean-confirm-prompt =
    { $sizeKnown ->
        [true] { $count ->
            [one] Flyt { $count } emne ({ $formatted }) til karantæne?
           *[other] Flyt { $count } emner ({ $formatted }) til karantæne?
        }
       *[false] { $count ->
            [one] Flyt { $count } emne (størrelse ikke målt) til karantæne?
           *[other] Flyt { $count } emner (størrelse ikke målt) til karantæne?
        }
    }
deepClean-confirm-cancel = Annuller
deepClean-confirm-confirmButton = Flyt til karantæne
deepClean-confirm-promptDelete =
    { $sizeKnown ->
        [true] { $count ->
            [one] Slet { $count } emne ({ $formatted })? Det kan ikke fortrydes.
           *[other] Slet { $count } emner ({ $formatted })? Det kan ikke fortrydes.
        }
       *[false] { $count ->
            [one] Slet { $count } emne (størrelse ikke målt)? Det kan ikke fortrydes.
           *[other] Slet { $count } emner (størrelse ikke målt)? Det kan ikke fortrydes.
        }
    }
deepClean-confirm-deleteButton = Slet
deepClean-confirm-promptRecycle =
    { $sizeKnown ->
        [true] { $count ->
            [one] Flyt { $count } emne ({ $formatted }) til Papirkurven?
           *[other] Flyt { $count } emner ({ $formatted }) til Papirkurven?
        }
       *[false] { $count ->
            [one] Flyt { $count } emne (størrelse ikke målt) til Papirkurven?
           *[other] Flyt { $count } emner (størrelse ikke målt) til Papirkurven?
        }
    }
deepClean-confirm-recycleButton = Flyt til Papirkurven
deepClean-confirm-wipeNote = Omfatter overskrivning af ledig diskplads, hvilket kan tage timer.
deepClean-confirm-cleaning = Renser…
deepClean-wipe-title = Overskriv ledig diskplads
deepClean-wipe-body = Dette overskriver den ledige plads på drevet med nuller og sletter derefter fyldfilen, så filer, du tidligere har slettet, ikke kan gendannes. Det frigør ingen plads.
deepClean-wipe-ssdWarning = På en SSD med TRIM gør det ingen nytte og øger slitagen ved skrivning. Brug det på en harddisk, eller når du ved, at du har brug for det.
deepClean-wipe-driveLine = Drev: { $drive }
deepClean-wipe-writeLine = Der skrives omkring { $size }.
deepClean-wipe-timeLine = Cirka { $duration }, ud fra en skrivetest på ét sekund ved { $speed }. Drevet bliver langsommere, efterhånden som det fyldes, så det kan tage længere tid.
deepClean-wipe-duration =
    { $hours ->
        [0] { $minutes } min
       *[other] { $hours } t { $minutes } min
    }
deepClean-wipe-reserveLine = { $size } forbliver altid ledig, så Windows kan fortsætte med at virke.
deepClean-wipe-stopNote = Stop afbryder det med det samme og sletter fyldfilen.
deepClean-wipe-measuring = Måler drevet…
deepClean-wipe-estimateFailed = Kunne ikke måle drevet: { $error }
deepClean-wipe-cancel = Annuller
deepClean-wipe-confirm = Føj til denne rensning
deepClean-stop = Stop
deepClean-rescan = Scan igen
deepClean-clean = Rens
deepClean-tree-selectCategoryAriaLabel = Vælg alt under { $category }
deepClean-tree-atLeast = mindst { $size }
deepClean-tree-longRunning = Tager lang tid
deepClean-tree-losesData = Mister data
deepClean-tree-needsAdmin = kræver administrator
deepClean-tree-notInstalled = ikke installeret
deepClean-tree-filterPlaceholder = Filtrer rensere…
deepClean-tree-filterNone = Ingen rensere matcher det filter.
deepClean-tree-selectedOfTotal = { $n } af { $total } valgt
deepClean-warning-title = Aktivér { $label }
deepClean-warning-remember = Husk mit valg for { $label }
deepClean-warning-fallbackBody = Denne indstilling fjerner data, du måske vil beholde.
deepClean-warning-cancel = Annuller
deepClean-warning-enableAnyway = Aktivér alligevel
deepClean-log-scan-partial = { $size }, delvis
deepClean-log-scan-nothingToMeasure = intet at måle
deepClean-log-scan-needsAdmin = kræver administrator
deepClean-log-scan-notInstalled = ikke installeret
deepClean-log-scan-empty = tom
deepClean-log-execute-delete = Slet { $name }
deepClean-log-execute-wipe = Overskriv { $name }
deepClean-log-execute-wiped = { $size } skrevet
deepClean-log-execute-wipeStopped = stoppet efter { $size }
deepClean-log-execute-quarantine = Flyt til karantæne: { $name }
deepClean-log-execute-recycle = Send { $name } til papirkurven
deepClean-log-execute-clear = Ryd { $name }
deepClean-log-execute-compact = Komprimer { $name }
deepClean-log-execute-trim = Beskær { $name }
deepClean-log-execute-registryEntries = Registreringsposter: { $n }
deepClean-log-execute-alreadyAbsent = allerede væk
deepClean-log-execute-skipped = Sprunget over: { $n }
deepClean-log-execute-alreadyEmpty = allerede tom
deepClean-log-execute-locked = Låst: { $n }
deepClean-log-execute-lockedAfterSize = { $size }, låst: { $n }
deepClean-locked-message =
    { $count ->
        [one] Sprang { $count } låst fil over.
       *[other] Sprang { $count } låste filer over.
    }
deepClean-locked-detail = Luk de apps, der bruger dem, og rens igen.
leftoverReview-groups-files = Filer og mapper
leftoverReview-groups-registryKeys = Registreringsnøgler
leftoverReview-groups-scheduledTasks = Planlagte opgaver
leftoverReview-notRemoved = fundet, ikke fjernet
leftoverReview-checkFailed = Kunne ikke kontrollere { $label }.
leftoverReview-itemNote-valueOnly = Kun værdien "{ $valueName }" — nøglen, den sidder i, er delt og forbliver
leftoverReview-itemNote-uninstallEntry = Post i Fjern eller rediger programmer
leftoverReview-destinations-quarantine-text = Valgte elementer går til karantæne, hvor du kan gendanne dem.
leftoverReview-destinations-quarantine-button = Fjern valgte
leftoverReview-destinations-recycle-text = Valgte filer går til papirkurven. Registreringsnøgler sikkerhedskopieres, før de fjernes.
leftoverReview-destinations-recycle-button = Fjern valgte
leftoverReview-destinations-permanent-text = Valgte filer slettes permanent og kan ikke gendannes. Registreringsnøgler sikkerhedskopieres, før de fjernes.
leftoverReview-destinations-permanent-button = Slet permanent
leftoverReview-clean = Ingen rester fundet — ren afinstallation.
leftoverReview-done = Færdig
leftoverReview-foundWarning =
    { $count ->
        [one] Fandt { $count } rest, som det oprindelige afinstallationsprogram ikke fjernede. Gennemgå dem, før du fjerner dem.
       *[other] Fandt { $count } rester, som det oprindelige afinstallationsprogram ikke fjernede. Gennemgå dem, før du fjerner dem.
    }
leftoverReview-excludedNote =
    { $count ->
        [one] { $count } mappe udeladt, fordi den er i dine undtagelser.
       *[other] { $count } mapper udeladt, fordi de er i dine undtagelser.
    }
leftoverReview-registryExcludedNote = Registreringsdatabasenøgler udeladt, fordi de er i dine undtagelser: { $count }.
leftoverReview-itemsSelected = elementer valgt
leftoverReview-reclaimable = kan frigøres
leftoverReview-skip = Spring over
leftoverReview-selectAll = Vælg alle
leftoverReview-clearAll = Ryd
leftoverReview-noneSelectedHint = Markér mindst ét element ovenfor, eller klik Spring over.
uninstallModal-titleForce = Gennemtving fjernelse af { $name }
uninstallModal-titleNormal = Afinstaller { $name }
uninstallModal-close = Luk
uninstallModal-stillWaiting = Venter stadig på afinstallationsprogrammet. Du kan lukke dette vindue; programmet kører videre, og Prune scanner ikke for rester.
uninstallModal-runningWarning = { $name } kører lige nu. Luk det først — et afinstallationsprogram fejler som regel på et åbent program og kan efterlade filer, som næste opstart genskaber.
uninstallModal-orphanedWarning = { $reason } Windows bliver ved med at vise det, indtil posten er fjernet.
uninstallModal-stillInstalledWarning = Prune kørte { $name }s afinstallationsprogram, men det er stadig installeret.
uninstallModal-doneStats-folders = mapper
uninstallModal-doneStats-files = filer
uninstallModal-doneStats-registryKeys = registreringsnøgler
uninstallModal-doneStats-registryValues = registreringsværdier
uninstallModal-brokenIntro = Prune søger efter filer og registreringsnøgler, der matcher dette navn, inklusive dets post i Fjern eller rediger programmer, og viser dig alt, før noget fjernes.
uninstallModal-searchForLabel = Søg efter
uninstallModal-searchHint = Taget fra "{ $name }" uden dets version — installationsprogrammer navngiver mapper efter produktet, ikke udgivelsen. Rediger det, hvis resultaterne ser forkerte ud.
uninstallModal-scanFailed = Scanning mislykkedes: { $error }
uninstallModal-searchButton = Søg efter rester
uninstallModal-normalIntro = Dette kører { $name }s eget afinstallationsprogram og scanner derefter for alt, det efterlader.
uninstallModal-uninstallFailed = Afinstallation mislykkedes: { $error }
uninstallModal-startButton = Start afinstallation
uninstallModal-noWorkingUninstaller = Intet fungerende afinstallationsprogram — søger efter navn i stedet
uninstallModal-noUninstallCommand = Ingen afinstallationskommando registreret
uninstallModal-progress-runningNative = Kører oprindeligt afinstallationsprogram
uninstallModal-progress-backingUpRegistry = Sikkerhedskopierer registreringsdatabasen
uninstallModal-progress-creatingRestorePoint = Opretter et gendannelsespunkt
uninstallModal-progress-searchingLeftovers = Søger efter rester
uninstallModal-progress-scanningLeftovers = Scanner for rester
uninstallModal-progress-checkingCommand = Kontrollerer filsystem, registreringsdatabase & planlagte opgaver…
uninstallModal-removing-quarantine-title = Flytter til karantæne
uninstallModal-removing-quarantine-command = Intet slettes — hvert element kan gendannes
uninstallModal-removing-recycle-title = Sender til papirkurven
uninstallModal-removing-recycle-command = Gendan dem fra papirkurven, hvis det er nødvendigt
uninstallModal-removing-permanent-title = Sletter permanent
uninstallModal-removing-permanent-command = Disse kan ikke gendannes
uninstallModal-noScan = { $name }s afinstallationsprogram er færdigt. Rest-scanningen er slået fra i Indstillinger, så der blev ikke søgt efter andet.
uninstallModal-readyToScan-body = Hvis { $name }s eget afinstallationsprogram stadig er ved at afslutte, så lad det lukke først. Når det er færdigt, skal du klikke på Scan for rester for at søge efter alt, det har efterladt.
uninstallModal-readyToScan-scanButton = Scan for rester
uninstallModal-removalFailed = Fjernelse mislykkedes: { $error }
uninstallModal-done = Færdig
uninstallModal-summary-item =
    { $n ->
        [one] { $n } element
       *[other] { $n } elementer
    }
uninstallModal-failedFilesHeading =
    { $n ->
        [one] { $n } element kunne ikke fjernes:
       *[other] { $n } elementer kunne ikke fjernes:
    }
uninstallModal-failedRegistryKeysHeading =
    { $n ->
        [one] { $n } registreringsnøgle kunne ikke fjernes
       *[other] { $n } registreringsnøgler kunne ikke fjernes
    }
uninstallModal-failedRegistryKeysNote = disse kræver som regel, at Prune kører som administrator:
uninstallModal-noRestorePoint = Der blev ikke oprettet noget systemgendannelsespunkt ({ $reason }).
uninstallModal-quarantineStillWorks = Gendannelse fra karantæne virker stadig.
uninstallModal-autoRemoveLeftovers = Fjern automatisk alt, hvad scanningen finder, uden at gennemgå det først
batchUninstallModal-title =
    { $n ->
        [one] Afinstaller { $n } program
       *[other] Afinstaller { $n } programmer
    }
batchUninstallModal-historyLabel = Batch-afinstallation: { $n } programmer
batchUninstallModal-close = Luk
batchUninstallModal-cancel = Annuller
batchUninstallModal-stillWaiting =
    { $more ->
        [true] Venter stadig på dette afinstallationsprogram. Dets eget vindue kan ligge bag Prune. Vælg «Stop efter denne» for at springe resten over, når det er færdigt.
       *[false] Venter stadig på dette afinstallationsprogram. Dets eget vindue kan ligge bag Prune.
    }
batchUninstallModal-stopAfterThis = Stop efter denne
batchUninstallModal-stopping = Stopper efter denne…
batchUninstallModal-statusSkipped = sprunget over
batchUninstallModal-stoppedNote = Stoppet tidligt. Ikke startet: { $n }.
batchUninstallModal-registryOnlyIntro = Hver app fjernes gennem Windows efter tur, og der er ingen rest-scanning bagefter: Windows fjerner appens egne data sammen med den.
batchUninstallModal-mixedIntro =
    { $hasStore ->
        [true] Hvert programs eget afinstallationsprogram kører efter tur, hvorefter Prune scanner for, hvad de efterlader, og viser dig alt, før noget af det fjernes. Store-apps fjernes i stedet gennem Windows, uden rest-scanning bagefter.
       *[false] Hvert programs eget afinstallationsprogram kører efter tur, hvorefter Prune scanner for, hvad de efterlader, og viser dig alt, før noget af det fjernes.
    }
batchUninstallModal-oneAtATime = Én ad gangen, fordi Windows kun tillader én installation eller afinstallation ad gangen. Nogle afinstallationsprogrammer viser deres egne vinduer og stiller dig spørgsmål.
batchUninstallModal-storeWarning =
    { $count ->
        [one] Store-appen i denne batch kan ikke gendannes fra karantæne: at fjerne den tager appen og dens gemte data, og at få den tilbage betyder at geninstallere den fra Store.
       *[other] De { $count } Store-apps i denne batch kan ikke gendannes fra karantæne: at fjerne en tager appen og dens gemte data, og at få den tilbage betyder at geninstallere den fra Store.
    }
batchUninstallModal-runsBefore = kører før { $name }
batchUninstallModal-reported = { $bytes } rapporteret
batchUninstallModal-unknownSizeSuffix = , { $n } af ukendt størrelse
batchUninstallModal-startButton = Start afinstallation
batchUninstallModal-status-waiting = venter
batchUninstallModal-status-uninstalling = afinstallerer…
batchUninstallModal-status-removed = afinstalleret
batchUninstallModal-status-failed = mislykkedes
batchUninstallModal-removingLine-quarantine = Flytter rester til karantæne…
batchUninstallModal-removingLine-recycle = Sender rester til papirkurven…
batchUninstallModal-removingLine-permanent = Sletter rester permanent…
batchUninstallModal-scanningLine = Scanner for rester…
batchUninstallModal-readyToScan-body =
    { $n ->
        [one] { $n } afinstallationsprogram er færdigt med at køre. Nogle — især spillaunchere — bliver ved med at fjerne filer i baggrunden, efter deres eget vindue er lukket. Vent et øjeblik, hvis du er i tvivl, og klik derefter på Scan for rester for at tjekke, om der er noget tilbage.
       *[other] { $n } afinstallationsprogrammer er færdige med at køre. Nogle — især spillaunchere — bliver ved med at fjerne filer i baggrunden, efter deres eget vindue er lukket. Vent et øjeblik, hvis du er i tvivl, og klik derefter på Scan for rester for at tjekke, om der er noget tilbage.
    }
batchUninstallModal-readyToScan-scanButton = Scan for rester
batchUninstallModal-uninstalledOf = Afinstallerede { $removed } af { $total }.
batchUninstallModal-failedHeading = { $n } kunne ikke afinstalleres og blev ladet urørt:
batchUninstallModal-removeLeftoversFailed = Kunne ikke fjerne rester: { $error }
batchUninstallModal-noScanSettingsOff = Rest-scanningen er slået fra i Indstillinger, så der blev ikke søgt efter noget.
batchUninstallModal-noScanStore = Der er ingen rest-scanning efter en Store-app: Windows fjerner appens egne data sammen med den.
batchUninstallModal-done = Færdig
batchUninstallModal-summary-recycle = Afinstallerede { $programs } og sendte { $items } til papirkurven, hvilket frigjorde { $freed }.
batchUninstallModal-summary-permanent = Afinstallerede { $programs } og slettede { $items } permanent, hvilket frigjorde { $freed }.
batchUninstallModal-summary-quarantine = Afinstallerede { $programs } og flyttede { $items } til karantæne, hvilket frigjorde { $freed }.
batchUninstallModal-summary-programs =
    { $n ->
        [one] { $n } program
       *[other] { $n } programmer
    }
batchUninstallModal-summary-items =
    { $n ->
        [one] { $n } resterende element
       *[other] { $n } resterende elementer
    }
batchUninstallModal-noRestorePoint = Der blev ikke oprettet noget systemgendannelsespunkt ({ $reason }).
batchUninstallModal-restorePointFallback = ikke tilgængelig
batchUninstallModal-quarantineNote = Alt ovenfor er stadig i karantæne og kan sættes tilbage.
batchUninstallModal-failedRegistryKeys =
    { $n ->
        [one] { $n } registreringsnøgle kunne ikke fjernes — disse kræver som regel, at Prune kører som administrator.
       *[other] { $n } registreringsnøgler kunne ikke fjernes — disse kræver som regel, at Prune kører som administrator.
    }
bugReport-title = Rapportér en fejl
bugReport-intro = Åbner et forudfyldt issue på GitHub. Prune sender ikke selv noget, og du ser alt, før noget bliver sendt.
bugReport-summaryLabel = Resumé (valgfrit)
bugReport-detailsLabel = Hvad gik galt?
bugReport-detailsPlaceholder = Hvad du gjorde, hvad du forventede, og hvad der skete i stedet.
bugReport-includedHeading = Hvad der medtages
bugReport-includedText = Den tekst, du skriver her
bugReport-includedVersion = Prune-version
bugReport-includedWindows = Windows-version
bugReport-includedArch = Arkitektur
bugReport-includedProgramsFound = Installerede programmer fundet: { $count }
bugReport-includedNothingElse = Der indsamles ikke andet: ingen filstier, intet brugernavn — kun et antal installerede programmer, så snart det er kendt.
bugReport-publicNote = Rapporter på GitHub er offentlige, så indsæt ikke noget privat. Du skal bruge en gratis GitHub-konto for at oprette en.
bugReport-cancel = Annuller
bugReport-open = Åbn på GitHub
bugReport-opening = Åbner…
bugReport-opened = Din browser burde nu vise rapporten på GitHub. Send den derfra ved at oprette issuet. Hvis intet åbnede, kan du kopiere rapporten og indsætte den i et nyt issue.
bugReport-close = Luk
bugReport-failed = Kunne ikke åbne rapporten
bugReport-copy = Kopiér rapport
bugReport-copied = Kopieret
bugReport-discardPrompt = Kassér denne rapport?
bugReport-keepWriting = Fortsæt med at skrive
bugReport-discard = Kassér
shortcutsModal-title = Tastaturgenveje
shortcutsModal-close = Luk
shortcutsModal-or = eller
shortcutsModal-footer = Genveje ignoreres, mens du skriver i et felt, så Ctrl+F stadig virker i det søgefelt, du allerede står i.
shortcutsModal-actions-focusSearch = Fokusér søgefeltet
shortcutsModal-actions-openSettings = Åbn Indstillinger
shortcutsModal-actions-showThisList = Vis denne liste
shortcutsModal-actions-closeDialog = Luk en dialog
shortcutsModal-actions-moveBetweenControls = Flyt mellem kontroller; inde i en dialog forbliver fokus i den
shortcutsModal-actions-zoomInOut = Gør teksten større eller mindre
shortcutsModal-actions-zoomReset = Nulstil tekststørrelse
shortcutsModal-actions-goToScreen = Gå til en skærm i sidebjælkens rækkefølge
themeToggle-optionSystem = System
themeToggle-optionLight = Lyst
themeToggle-optionDark = Mørkt
toastHost-dismiss = Luk notifikation
updateButton-restartToUpdate = Genstart for at opdatere til Prune { $version }
updateButton-updateTo = Opdater til Prune { $version }
updateButton-downloadProgress = Downloadfremgang
updateButton-restarting = Genstarter…
updateButton-restartToUpdateShort = Genstart for at opdatere til { $version }
updateButton-updateToShort = Opdater til { $version }
updateButton-couldNotUpdate = Kunne ikke opdatere til { $version }
updateButton-openDownloadPage = Åbn downloadsiden
updateButton-tryAgain = Prøv igen
updateScreen-youHave = Du har { $version }
updateScreen-now = Opdater nu
updateScreen-later = Senere
updateScreen-closes = Prune lukker og åbner igen af sig selv.
updateScreen-downloading = Henter Prune { $version }
updateScreen-keepUsing = Du kan blive ved med at bruge Prune, mens det hentes.
app-installedApplications = Programmer
app-applicationsSummary =
    { $count ->
        [one] { $count } installeret program · { $size }
       *[other] { $count } installerede programmer · { $size }
    }
app-applicationsSummaryFiltered = { $shown } af { $total } vist · { $size }
app-removeStoreApp = Fjern { $name }
diskMapV3-large-tooLarge = Drevet har flere filer, end Prune kan rumme i én scanning. Brug “{ $a }” for at scanne det mappe for mappe, eller udeluk store mapper i Indstillinger.
diskMapV3-large-foldedNote = Hver mappe viser sine { $a } største filer; de øvrige { $b } filer er lagt sammen i én række pr. mappe. De tæller stadig med i alle totaler og i filtypetallene.
diskMapV3-large-foldedFloorNote = Dette drev har så mange filer, at kun filer på { $b } eller derover vises enkeltvis; de øvrige { $a } filer er lagt sammen i én række pr. mappe. De tæller stadig med i alle totaler og i filtypetallene.
diskMapV3-drives-label = Drev
diskMapV3-drives-system = System
diskMapV3-drives-removable = Flytbart
diskMapV3-drives-usage = { $a } af { $b } brugt
diskMapV3-drives-scanned = Scannet
diskMapV3-drives-alsoScan = Scan også disse drev
diskMapV3-drives-alsoScanNote = Drev, der scannes sammen, deler én administratorprompt.
diskMapV3-drives-notNtfs = Kun NTFS-drev kan hurtigscannes.
diskMapV3-drives-failed = Kunne ikke scanne { $a }: { $b }
diskMapV3-elevation-runningAsAdmin = Prune kører som administrator, så denne scanning starter uden en prompt.
diskMapV3-elevation-why = Windows lader kun administratorer læse et drevs filindeks direkte, og det er det, der gør denne scanning hurtig.
diskMapV3-elevation-restartHint = Genstart Prune som administrator én gang, så kræver senere hurtigscanninger ingen prompt.
diskMapV3-elevation-restartButton = Genstart Prune som administrator
diskMapV3-elevation-restarting = Genstarter…
diskMapV3-elevation-restartDeclined = Ikke godkendt — Prune kører stadig som før.
diskMapV3-elevation-restartFailed = Kunne ikke genstarte som administrator: { $a }
diskMapV3-columns-allocated = Allokeret
diskMapV3-columns-name = Navn
diskMapV3-totals-line = { $a } talt med · { $b } på disken · { $c } i brug på volumen
diskMapV3-totals-lineNoVolume = { $a } talt med · { $b } på disken
diskMapV3-totals-hardLinkNote = { $a } filer med flere navne tælles kun én gang.
diskMapV3-filesView-sortBy = Sortér efter
diskMapV3-search-label = Søg i navne
diskMapV3-search-placeholder = Tekst, * ? eller /regex/
diskMapV3-search-clear = Ryd søgning
diskMapV3-search-invalid = Det mønster er ikke gyldigt.
diskMapV3-search-noMatches = Intet her matcher "{ $a }".
diskMapV3-export-csv = Eksportér CSV
diskMapV3-export-png = Gem kort som PNG
diskMapV3-export-failed = Kunne ikke eksportere: { $a }
diskMapV3-export-done = Eksporteret: { $a }
diskMapV3-menu-properties = Egenskaber
diskMapV3-menu-exclude = Udeluk denne mappe
diskMapV3-props-path = Sti
diskMapV3-props-type = Type
diskMapV3-props-close = Luk
diskMapV3-toasts-excluded = { $a } springes over ved fremtidige scanninger.
diskMapV3-toasts-alreadyExcluded = { $a } er allerede udeladt.
diskMapV3-toasts-excludeFailed = Kunne ikke gemme den udeladelse.
diskMapV3-saved-title = Gemte scanninger
diskMapV3-saved-nameField = Navn til denne scanning
diskMapV3-saved-save = Gem nuværende scanning
diskMapV3-saved-saving = Gemmer…
diskMapV3-saved-saved = Scanningen "{ $a }" er gemt.
diskMapV3-saved-nothingToSave = Scan først et drev, så kan du gemme det her.
diskMapV3-saved-empty = Ingen gemte scanninger endnu.
diskMapV3-saved-load = Åbn
diskMapV3-saved-delete = Slet
diskMapV3-saved-deleteConfirm = Slet "{ $a }" for altid?
diskMapV3-saved-selectForCompare = Vælg { $a } til sammenligning
diskMapV3-saved-compare = Sammenlign valgte
diskMapV3-saved-pickTwo = Vælg to scanninger at sammenligne.
diskMapV3-saved-partial = Delvis
diskMapV3-saved-viewing = Du ser den gemte scanning "{ $a }" fra { $b }. Det er ikke dit drev, som det er nu.
diskMapV3-saved-closeView = Tilbage til den aktuelle scanning
diskMapV3-saved-failed = Gemte scanninger: { $a }
diskMapV3-compare-title = Fra "{ $a }" til "{ $b }"
diskMapV3-compare-total = Samlet ændring: { $a }
diskMapV3-compare-grew = Voksede mest
diskMapV3-compare-shrank = Faldt mest
diskMapV3-compare-added = Nye mapper
diskMapV3-compare-removed = Fjernede mapper
diskMapV3-compare-none = Intet i denne gruppe.
diskMapV3-compare-back = Tilbage til listen
diskMapV3-compare-loading = Sammenligner…
diskMapV3-crawl-note = Læser hver mappe, én ad gangen. Et helt drev tager et stykke tid: resultaterne vises, efterhånden som de findes, og du kan stoppe når som helst og beholde det, der er læst.
diskMapV3-crawl-limit = Kræver ingen tilladelse. Et helt drev tager meget længere end hurtigscanning, men du ser resultaterne, mens de kommer, og kan stoppe, når du vil.
diskMapV3-crawl-partialNote = Viser det, der er læst indtil nu. Størrelserne vokser, indtil scanningen er færdig.
deepCleanV3-cache-lastMeasured = Sidst målt: { $a }
deepCleanV3-cache-usingLastScan = Viser den seneste scanning. Scan igen for at måle på ny.
deepCleanV3-cache-confirmNote = Størrelserne stammer fra den seneste scanning. Hvert element kontrolleres igen, mens det renses.
deepCleanV3-cache-filesNeedRescan = Listen over de største filer kræver en ny scanning.
deepCleanV3-cache-cleanedRescan = Renset — scan igen for at måle
deepCleanV3-overwrite-title = Overskriv filer før sletning
deepCleanV3-overwrite-description = Når Prune sletter noget for altid (Slet nu, eller Slet permanent efter en afinstallation), skriver det først over filens indhold. Det er langsommere, og det er ikke pålideligt på SSD'er, copy-on-write- eller journalførende filsystemer eller i synkroniserede eller sikkerhedskopierede mapper. Det gælder ikke Karantæne eller Papirkurven.
deepCleanV3-overwrite-passes = Overskrivningspas
deepCleanV3-overwrite-pass1 = 1 pas (nuller)
deepCleanV3-overwrite-pass3 = 3 pas (tilfældige data)
deepCleanV3-shred-open = Makulér filer…
deepCleanV3-shred-title = Makulér filer og mapper
deepCleanV3-shred-intro = Vælg filer eller mapper, der skal overskrives og slettes. Makulerede elementer kan ikke gendannes, og de springer Karantæne og Papirkurven over.
deepCleanV3-shred-chooseFiles = Vælg filer…
deepCleanV3-shred-chooseFolders = Vælg mapper…
deepCleanV3-shred-dropHint = Eller slip filer og mapper her
deepCleanV3-shred-typeLabel = Stier, én pr. linje
deepCleanV3-shred-add = Føj til listen
deepCleanV3-shred-remove = Fjern { $a } fra listen
deepCleanV3-shred-empty = Intet valgt endnu.
deepCleanV3-shred-continue = Fortsæt
deepCleanV3-shred-ssdNote = Overskrivning er ikke pålidelig på SSD'er, copy-on-write- eller journalførende filsystemer eller i synkroniserede eller sikkerhedskopierede mapper.
deepCleanV3-shred-confirmTitle = Makulér disse permanent?
deepCleanV3-shred-confirmBody = Filer, der skal makuleres: { $a } ({ $b }). Deres indhold kan ikke gendannes, og intet havner i Karantæne eller Papirkurven.
deepCleanV3-shred-truncated = Der er så mange filer, at optællingen stoppede tidligt. Det reelle antal er større.
deepCleanV3-shred-refusedHeading = Efterladt, fordi de er beskyttet: { $a }
deepCleanV3-shred-confirmButton = Makulér permanent
deepCleanV3-shred-running = Makulerer…
deepCleanV3-shred-progress = Makulerede filer: { $a } ({ $b })
deepCleanV3-shred-resultDone = Færdig. Makulerede filer: { $a } ({ $b }).
deepCleanV3-shred-resultStopped = Stoppet. Makulerede filer: { $a } ({ $b }).
deepCleanV3-shred-failedHeading = Kunne ikke makuleres: { $a }
deepCleanV3-shred-done = Færdig
deepCleanV3-shred-error = Makuleringen mislykkedes: { $a }
deepCleanV3-wipe-body = Dette overskriver den ledige plads på det drev, du vælger, og sletter derefter fyldfilen, så filer, du tidligere har slettet, ikke kan gendannes. Det frigør ingen plads.
deepCleanV3-wipe-driveLabel = Drev, der skal overskrives
deepCleanV3-wipe-driveOption = { $a } · { $b } ledig af { $c }
deepCleanV3-wipe-progressPass = Pas { $a } af { $b }: skriver tilfældige data… { $c } af { $d }
deepCleanV3-wipe-resultRandom = Skrev { $a } tilfældige data over den ledige plads i { $b } pas og slettede dem derefter. Der blev ikke frigjort plads.
deepCleanV3-wipe-resultRandomStopped = Stoppet efter at have skrevet { $a } tilfældige data over den ledige plads. Fyldfilen blev slettet.
deepCleanV3-locked-scheduled = Låste filer, der slettes ved næste genstart: { $a }.
deepCleanV3-locked-needsAdmin = Nogle låste filer kunne ikke planlægges slettet ved genstart, fordi det kræver administratorrettigheder.
deepCleanV3-protected-banner =
    { $a ->
        [one] { $a } element er beskyttet af Windows og kan ikke måles eller ryddes op, heller ikke som administrator.
       *[other] { $a } elementer er beskyttet af Windows og kan ikke måles eller ryddes op, heller ikke som administrator.
    }
deepCleanV3-protected-item = beskyttet
deepCleanV3-files-show = Vis filer i { $a }
deepCleanV3-files-hide = Skjul filer i { $a }
deepCleanV3-files-heading = Største filer først: viser { $a } af { $b }
deepCleanV3-files-biggest = Største: { $a }
deepCleanV3-custom-category = Brugerdefineret
deepCleanV3-custom-ruleName = Brugerdefinerede placeringer
deepCleanV3-custom-ruleDescription = Filer og mapper, du selv har tilføjet i Indstillinger.
deepCleanV3-custom-description = Føj filer, mapper eller mønstre, f.eks. D:\Games\Cache\*.tmp, til Dybderensning. De vises som en regel for sig, er aldrig afkrydset som standard og respekterer stadig dine undtagelser, beskyttelsen af nylige filer og de beskyttede steder.
deepCleanV3-custom-ariaLabel = Placering, der skal tilføjes
deepCleanV3-custom-remove = Stop med at rense { $a }
deepCleanV3-custom-empty = Ingen brugerdefinerede placeringer endnu.
deepCleanV3-custom-error-empty = Skriv først en sti.
deepCleanV3-custom-error-relative = Skriv en fuld sti, f.eks. D:\Games\Cache, eller begynd med en variabel som %LOCALAPPDATA%.
deepCleanV3-custom-error-climb = En sti med .. er ikke tilladt.
deepCleanV3-custom-error-protected = Dette er et beskyttet sted (Windows, Program Files, et helt drev eller en brugerprofil).
deepCleanV3-custom-error-wildcard = Sæt * længere nede, inde i en mappe (D:\Games\Cache\*), ikke øverst på et drev.
deepCleanV3-custom-error-long = Den sti er for lang.
deepCleanV3-custom-error-failed = Kunne ikke gemme: { $a }
deepCleanV3-imported-title = Importerede renseværktøjer
deepCleanV3-imported-description = Importér en renseværktøjsfil (.xml). Prune henter dens sletteindstillinger og fortæller dig præcis, hvad den sprang over. Importerede regler er aldrig afkrydset som standard og holder sig fra beskyttede steder.
deepCleanV3-imported-button = Importér renseværktøj…
deepCleanV3-imported-empty = Ingen importerede renseværktøjer.
deepCleanV3-imported-meta = Importerede indstillinger: { $a }
deepCleanV3-imported-remove = Fjern { $a }
deepCleanV3-imported-badge = Importeret
deepCleanV3-imported-reportDone = { $a } importeret. Indstillinger: { $b } importeret, { $c } sprunget over. Handlinger: { $d } importeret, { $e } sprunget over.
deepCleanV3-imported-reportNothing = Intet blev importeret fra { $a }. Indstillinger sprunget over: { $b }. Handlinger sprunget over: { $c }.
deepCleanV3-imported-skip-command = Ikke-understøttet kommando { $a }: { $b }
deepCleanV3-imported-skip-search = Ikke-understøttet søgetype { $a }: { $b }
deepCleanV3-imported-skip-filter = Handlinger med et regulært udtryk som filter: { $b }
deepCleanV3-imported-skip-os = Beregnet til et andet system ({ $a }): { $b }
deepCleanV3-imported-skip-variable = Ukendt variabel { $a }: { $b }
deepCleanV3-imported-skip-path = Ubrugelige eller usikre stier: { $b }
deepCleanV3-imported-error-tooLarge = Den fil er for stor til at være et renseværktøj.
deepCleanV3-imported-error-notXml = Det er ikke gyldig XML.
deepCleanV3-imported-error-notCleaner = Det er ikke en renseværktøjsfil.
deepCleanV3-imported-error-noId = Det renseværktøj har intet id.
deepCleanV3-imported-error-failed = Kunne ikke importere: { $a }
uninstallerV3-scanMode-label = Scanning efter rester
uninstallerV3-scanMode-safe = Sikker
uninstallerV3-scanMode-moderate = Moderat
uninstallerV3-scanMode-advanced = Avanceret
uninstallerV3-scanMode-safeHint = Kun programmets egen installationsmappe og registreringsdatabasenøgle.
uninstallerV3-scanMode-moderateHint = De sædvanlige steder, fundet via navn. Anbefalet.
uninstallerV3-scanMode-advancedHint = Søger mange flere steder, flere mapper dybt. Finder mere, men mere af det kræver et nøje kig. Langsommere.
uninstallerV3-review-services = Tjenester
uninstallerV3-review-tier-certain = Vist
uninstallerV3-review-tier-likely = Sandsynlige
uninstallerV3-review-tier-possible = Muligt
uninstallerV3-review-tier-certainHint = Inde i programmets egen mappe eller nævnt af dets egne poster.
uninstallerV3-review-tier-likelyHint = Opkaldt efter programmet.
uninstallerV3-review-tier-possibleHint = Matchet kun på udgiverens navn eller ét ord af programmets. Ikke afkrydset; tjek hver enkelt.
uninstallerV3-review-protectedNote = Udeladt, fordi de tilhører Windows eller andre installerede programmer: { $n }.
uninstallerV3-review-truncatedNote = Søgningen stoppede tidligt for at holde tempoet, så der kan være mere.
uninstallerV3-tasks-removed = Fjernede planlagte opgaver: { $n }. Deres definitioner er gemt under Sikkerhedskopier på skærmen Karantæne, hvor de kan gendannes.
uninstallerV3-tasks-failedHeading = Planlagte opgaver, der ikke kunne fjernes: { $n }
uninstallerV3-forced-button = Gennemtvungen afinstallation…
uninstallerV3-forced-title = Gennemtvungen afinstallation
uninstallerV3-forced-modalTitle = Gennemtvungen afinstallation af { $n }
uninstallerV3-forced-intro = Til software, der ikke er på listen, eller hvis afinstallationsprogram er væk. Angiv navnet, vælg den mappe, det blev installeret i, eller begge dele, så søger Prune grundigt efter det, der er efterladt. Du gennemgår alt, før noget fjernes.
uninstallerV3-forced-nameLabel = Programnavn
uninstallerV3-forced-namePlaceholder = Valgfrit, hvis du vælger en mappe
uninstallerV3-forced-folderLabel = Installationsmappe
uninstallerV3-forced-folderPlaceholder = Valgfrit, hvis du angiver et navn
uninstallerV3-forced-browse = Gennemse…
uninstallerV3-forced-continue = Fortsæt
uninstallerV3-forced-needOne = Angiv et navn, eller vælg en mappe for at fortsætte.
uninstallerV3-forced-pickFailed = Mappedialogen kunne ikke åbnes: { $m }
uninstallerV3-forced-scanIntro = Prune søger efter filer, registreringsposter og planlagte opgaver, der matcher dette navn og denne mappe. Intet fjernes, før du har gennemgået det.
uninstallerV3-forced-folderLine = Mappe: { $f }
uninstallerV3-monitor-button = Installer med overvågning…
uninstallerV3-monitor-title = Installer med overvågning
uninstallerV3-monitor-intro = Vælg et installationsprogram. Prune registrerer, hvad der er på denne pc, kører installationsprogrammet og registrerer igen. Når du senere afinstallerer programmet, fjernes præcis det, installationsprogrammet tilføjede. Alt andet, der ændrer sig på pc'en imens, kan havne i registreringen, så hold den rolig.
uninstallerV3-monitor-installerLabel = Installationsprogram
uninstallerV3-monitor-installerPlaceholder = En .exe- eller .msi-fil
uninstallerV3-monitor-start = Start overvågning
uninstallerV3-monitor-starting = Tager "før"-øjebliksbilledet. Det kan tage et minut.
uninstallerV3-monitor-installing = Installationsprogrammet kører. Installer programmet som du plejer; Prune venter på det.
uninstallerV3-monitor-exited = Installationsprogrammet er lukket. Hvis programmet stadig installeres i baggrunden, så vent til det er færdigt, og tryk derefter Installation færdig.
uninstallerV3-monitor-analyzing = Sammenligner denne pc med "før"-øjebliksbilledet…
uninstallerV3-monitor-doneInstalling = Installation færdig
uninstallerV3-monitor-cancel = Annuller overvågning
uninstallerV3-monitor-doneLinked = Installationen af { $n } er registreret. Den har nu et Overvåget-mærke under Programmer.
uninstallerV3-monitor-doneUnlinked = Installationsprogrammet tilføjede ingen post under Tilføj/fjern programmer, så denne registrering er ikke knyttet til et program. Du kan slette den nedenfor.
uninstallerV3-monitor-doneCounts = Registreret: { $f } filer og mapper, { $k } registreringsposter, { $t } planlagte opgaver, { $s } tjenester.
uninstallerV3-monitor-partialNote = Øjebliksbilledet stoppede tidligt for at holde tempoet, så registreringen kan være ufuldstændig.
uninstallerV3-monitor-failed = Overvågningen stoppede: { $m }
uninstallerV3-monitor-tracesHeading = Registrerede installationer
uninstallerV3-monitor-traceCounts = { $f } filer og mapper, { $k } registreringsposter
uninstallerV3-monitor-deleteTrace = Slet
uninstallerV3-monitor-deleteTraceFor = Slet registreringen af { $n }
uninstallerV3-monitor-unlinked = Ikke knyttet til et program
uninstallerV3-monitor-badge = Overvåget
uninstallerV3-monitor-menuDelete = Slet installationssporing
uninstallerV3-monitor-traceDeleted = Installationssporing slettet
uninstallerV3-monitor-traceDeleteFailed = Installationssporingen kunne ikke slettes
uninstallerV3-monitor-pickFailed = Fildialogen kunne ikke åbnes: { $m }
uninstallerV3-monitor-startFailed = Overvågningen kunne ikke startes: { $m }
uninstallerV3-monitor-traceFile-import = Importér…
uninstallerV3-monitor-traceFile-exportAll = Eksportér alle
uninstallerV3-monitor-traceFile-export = Eksportér
uninstallerV3-monitor-traceFile-exportFor = Eksportér registreringen af { $n }
uninstallerV3-monitor-traceFile-hint = Eksportér gemmer disse registreringer i en .prunetraces-fil. Importér henter dem tilbage, på denne pc eller på en anden med de samme programmer.
uninstallerV3-monitor-traceFile-empty = Ingen installationer registreret endnu.
uninstallerV3-monitor-traceFile-notInstalled = Ikke installeret her
uninstallerV3-monitor-traceFile-importedToast = Installationssporinger importeret: { $i }. Allerede her, sprunget over: { $s }. Afvist: { $r }.
uninstallerV3-monitor-traceFile-importFailed = Filen kunne ikke importeres: { $m }
uninstallerV3-monitor-traceFile-exportFailed = Kunne ikke eksportere: { $m }
uninstallerV3-monitor-traceFile-error-tooLarge = Den fil er for stor til at være en installationssporingsfil (grænsen er 16 MB).
uninstallerV3-monitor-traceFile-error-notJson = Den fil er ikke en installationssporingsfil: den er ikke læsbar JSON.
uninstallerV3-monitor-traceFile-error-notTraceFile = Den fil er ikke en installationssporingsfil eksporteret af Prune.
uninstallerV3-monitor-traceFile-error-newerVersion = Den fil blev eksporteret af en nyere version af Prune. Opdatér Prune for at importere den.
uninstallerV3-monitor-traceFile-error-tooMany = Den fil indeholder mere end 1000 installationssporinger, flere end Prune importerer på én gang.
uninstallerV3-hunter-button = Jæger
uninstallerV3-hunter-title = Jæger
uninstallerV3-hunter-intro = Prune minimerer sig, og et lille trådkors vises øverst på skærmen. Træk det hen på et vilkårligt vindue og slip, så fortæller Prune, hvilket program vinduet hører til. Der klikkes ikke på noget i vinduet. Esc eller × på trådkorset annullerer.
uninstallerV3-hunter-start = Start jagt
uninstallerV3-hunter-hunting = Træk trådkorset hen på et vilkårligt vindue, og slip. Esc annullerer.
uninstallerV3-hunter-cancel = Annuller jagt
uninstallerV3-hunter-cancelled = Jagten blev annulleret.
uninstallerV3-hunter-noWindow = Kunne ikke afgøre, hvilket vindue det var.
uninstallerV3-hunter-nothing = Der er intet at genkende her. Slip trådkorset på et programs vindue, ikke på skrivebordet eller proceslinjen.
uninstallerV3-hunter-unreadable = Prune kunne ikke læse programmet bag det vindue. Et vindue, der kører som administrator, kan kun læses, når Prune også kører som administrator.
uninstallerV3-hunter-needsApp = Hunter fungerer i Prune-skrivebordsprogrammet, ikke i en webbrowser.
uninstallerV3-hunter-widgetHint = Træk hen på et vindue
uninstallerV3-hunter-widgetCancel = Annuller
uninstallerV3-hunter-failed = Jagten kunne ikke køre: { $m }
uninstallerV3-hunter-belongsTo = Dette vindue hører til det installerede program { $n }.
uninstallerV3-hunter-notInstalled = Dette vindues program findes ikke på listen over installerede programmer. Det kan være bærbart, eller dets post kan være væk.
uninstallerV3-hunter-isPrune = Det er Prune selv.
uninstallerV3-hunter-disableStartup = Stop { $n } i at starte med Windows
uninstallerV3-hunter-startupDisabled = { $n } starter ikke længere med Windows.
uninstallerV3-hunter-startupFailed = Startposten kunne ikke ændres: { $m }
uninstallerV3-hunter-endProcess = Afslut proces
uninstallerV3-hunter-endConfirm = Ugemt arbejde i det går tabt.
uninstallerV3-hunter-endNow = Afslut nu
uninstallerV3-hunter-keep = Lad det køre
uninstallerV3-hunter-ended = { $n } blev afsluttet.
uninstallerV3-hunter-endFailed = Processen kunne ikke afsluttes: { $m }
uninstallerV3-hunter-again = Jag igen
uninstallerV3-backups-tab = Sikkerhedskopier
uninstallerV3-backups-intro = Det Prune gemte, før det ændrede noget uden papirkurv: fuldstændige registreringseksporter før en afinstallation og definitionerne af planlagte opgaver, det fjernede. Karantæne rummer de efterladte filer og nøgler.
uninstallerV3-backups-emptyHeading = Ingen sikkerhedskopier endnu
uninstallerV3-backups-emptyBody = Slå sikkerhedskopiering af registreringsdatabasen før afinstallation til i Indstillinger, eller fjern en planlagt opgave, så vises sikkerhedskopien her.
uninstallerV3-backups-kindRegistry = Registreringseksport
uninstallerV3-backups-kindTask = Planlagte opgaver
uninstallerV3-backups-items = Elementer: { $n }
uninstallerV3-backups-restoring = Gendanner…
uninstallerV3-backups-confirmRestoreRegistry = Dette importerer den gemte registreringseksport igen. Den flettes sammen: det sikkerhedskopien rummer genoprettes, og intet tilføjet siden fjernes. Nøgler for hele maskinen kan bede om administratorgodkendelse. Store eksporter kan tage et minut.
uninstallerV3-backups-confirmRestoreTask = Dette registrerer de gemte planlagte opgaver igen. En opgave, der kræver administratorrettigheder, beder om godkendelse.
uninstallerV3-backups-restoreNow = Gendan nu
uninstallerV3-backups-confirmDelete = Slet denne sikkerhedskopi for altid? Intet kan gendanne den bagefter.
uninstallerV3-backups-deleteNow = Slet sikkerhedskopi
uninstallerV3-backups-restored = Elementer gendannet fra sikkerhedskopien af { $n }: { $c }.
uninstallerV3-backups-failedHeading = Ikke gendannet: { $n }
uninstallerV3-backups-loadError = Sikkerhedskopierne kunne ikke indlæses: { $m }
uninstallerV3-history-tab = Historik
uninstallerV3-history-count = Registrerede afinstallationer: { $n }
uninstallerV3-history-emptyHeading = Ingen afinstallationer registreret endnu
uninstallerV3-history-emptyBody = Hvert program, du afinstallerer med Prune, vises her sammen med resultatet af scanningen efter rester.
uninstallerV3-history-clear = Ryd historik
uninstallerV3-history-clearConfirm = Slet alle poster? Det kan ikke fortrydes.
uninstallerV3-history-clearNow = Slet alle
uninstallerV3-history-selectPrompt = Vælg en post for at se detaljerne.
uninstallerV3-history-details = Detaljer
uninstallerV3-history-loadError = Historikken kunne ikke indlæses: { $m }
uninstallerV3-history-viewAll = Se al historik
uninstallerV3-history-kind-uninstall = Afinstallation
uninstallerV3-history-kind-forced = Gennemtvungen afinstallation
uninstallerV3-history-kind-store = Store-app
uninstallerV3-history-kind-batch = Batch-afinstallation
uninstallerV3-history-kind-chocolatey = Chocolatey-pakke
uninstallerV3-history-kind-feature = Windows-funktion
uninstallerV3-history-kind-update = Windows-opdatering
uninstallerV3-history-outcome-uninstalled = Afinstalleret
uninstallerV3-history-outcome-removed = Rester fjernet
uninstallerV3-history-outcome-partial = Delvist fjernet
uninstallerV3-history-destination-quarantine = Karantæne
uninstallerV3-history-destination-recycle = Papirkurv
uninstallerV3-history-destination-permanent = Slettet permanent
uninstallerV3-history-field-date = Dato
uninstallerV3-history-field-kind = Type
uninstallerV3-history-field-outcome = Resultat
uninstallerV3-history-field-found = Rester fundet
uninstallerV3-history-field-removed = Rester fjernet
uninstallerV3-history-field-freed = Plads frigjort
uninstallerV3-history-field-destination = Sendt til
uninstallerV3-history-field-tasks = Planlagte opgaver fjernet
uninstallerV3-history-field-restorePoint = Gendannelsespunkt
uninstallerV3-history-field-registryBackup = Registreringssikkerhedskopi
uninstallerV3-history-field-quarantineBatch = Karantænebatch
uninstallerV3-history-restoreCreated = Oprettet
uninstallerV3-history-restoreNotCreated =
    { $r ->
        [none] Ikke oprettet
       *[other] Ikke oprettet ({ $r })
    }
uninstallerV3-extensions-manage = Kopiér sideadresse
uninstallerV3-extensions-manageAria = Kopiér sideadressen for { $n }
uninstallerV3-extensions-copied = Udvidelsens sideadresse er kopieret. Sæt den ind i adresselinjen i { $b }. Prune kan ikke selv fjerne en udvidelse; fjern den dér.
uninstallerV3-extensions-failed = Sideadressen kunne ikke kopieres
runAsAdminV3-title = Kør altid som administrator
runAsAdminV3-description = Starter Prune med administratorrettigheder hver gang ved hjælp af Windows' egen indstilling “Kør dette program som administrator” for denne kopi af Prune. Den hurtige Diskkort-scanning, rester på hele computeren og planlagte opgaver kræver så ingen ekstra bekræftelser. Du kan slå det fra her når som helst.
runAsAdminV3-costsHeading = Hvad det koster
runAsAdminV3-costUac = Windows beder om din godkendelse, hver gang Prune starter.
runAsAdminV3-costDragDrop = Et program, der kører som administrator, kan ikke modtage filer, der trækkes fra et almindeligt Stifinder-vindue, så det holder op med at virke at trække filer eller mapper ind i Prune. Brug knapperne til valg af filer i stedet.
runAsAdminV3-costStartup = Det kan ikke starte lydløst, når du logger på, fordi Windows først beder om godkendelse.
runAsAdminV3-costRights = Alt, hvad Prune gør, kører med fulde rettigheder, så en fejl kan nå beskyttede filer.
runAsAdminV3-nextStart = Træder i kraft, næste gang Prune starter.
runAsAdminV3-running = Prune kører som administrator nu.
runAsAdminV3-unsupported = Findes i det installerede Prune-program. Denne kopi kan ikke indstille det.
runAsAdminV3-startupConflict = Prune er sat til at starte sammen med Windows, og Windows starter ikke et program, der kører som administrator, lydløst ved login: det beder om godkendelse hver gang eller starter ikke. Slå det fra under “Opstart”, hvis du hellere vil det.
runAsAdminV3-saveFailed = Indstillingen kunne ikke ændres: { $m }
runAsAdminV3-loadFailed = Indstillingen kunne ikke læses: { $m }
dashboardQolV3-clean-title = Rens det anbefalede
dashboardQolV3-clean-intro = Renser kun det, Prune markerer som anbefalet, og aldrig noget, der mister data. Du ser samlet størrelse og destination, før noget fjernes.
dashboardQolV3-clean-measureFirst = Intet er målt endnu. Prune måler først og spørger, før det renser.
dashboardQolV3-clean-measure = Mål og gennemgå
dashboardQolV3-clean-found = Kan renses: { $a }
dashboardQolV3-clean-nothing = Intet anbefalet skal renses lige nu.
dashboardQolV3-clean-review = Gennemgå og rens
dashboardQolV3-clean-confirmQuarantine = Flyt { $a } til karantæne?
dashboardQolV3-clean-confirmRecycle = Flyt { $a } til Papirkurven?
dashboardQolV3-clean-confirmDelete = Slet { $a } nu? Det kan ikke fortrydes.
dashboardQolV3-clean-progress = Renser… { $a } af { $b }
dashboardQolV3-clean-done = Færdig
dashboardQolV3-stats-freed = Prune har frigjort { $a } siden { $b }.
dashboardQolV3-stats-freedNoDate = Prune har frigjort { $a }.
dashboardQolV3-stats-note = Filer, der er flyttet til karantæne, tæller først, når du tømmer den.
dashboardQolV3-lowDisk-banner = Drev { $a } er ved at løbe tør for plads: { $b } ledig ({ $c } %).
dashboardQolV3-lowDisk-openDiskMap = Åbn Diskkort
dashboardQolV3-lowDisk-setting-title = Advarsel om lav diskplads
dashboardQolV3-lowDisk-setting-description = Advarer på Oversigten, når et lokalt drev har mindre ledig plads end denne andel af dets størrelse, og med én notifikation om dagen, mens Prune ligger i systembakken. Drev med mere end 100 GB ledig plads markeres aldrig.
dashboardQolV3-undo-action = Fortryd
dashboardQolV3-undo-done = Gendannet fra karantæne.
dashboardQolV3-undo-partial = { $a } af { $b } lagt tilbage. Resten er ikke længere i karantæne.
dashboardQolV3-undo-gone = Det er ikke længere i karantæne og kan derfor ikke gendannes.
dashboardQolV3-undo-failed = Kunne ikke gendanne: { $a }
dashboardQolV3-undo-movedLeftovers = Rester af { $a } flyttet til karantæne.
diskMapQolV3-lastScan-title = Seneste scanning af { $a }
diskMapQolV3-lastScan-scanned = Scannet { $a }
diskMapQolV3-lastScan-note = Sådan så drevet ud dengang, ikke nu. Flytning af filer til Karantæne er slået fra, indtil du scanner igen.
diskMapQolV3-growth-title = Hvad er vokset siden sidste scanning
diskMapQolV3-growth-comparedWith = Sammenlignet med scanningen fra { $a }
diskMapQolV3-growth-newFolder = Ny
diskMapQolV3-growth-nothing = Ingen mappe er vokset med 1 MB eller mere.
diskMapQolV3-growth-partial = Én af de to scanninger var delvis, så disse ændringer kan være ufuldstændige.
diskMapQolV3-growth-differentSize = Drevets størrelse ændrede sig mellem de to scanninger, så sammenlign med forsigtighed.
diskMapQolV3-growth-differentMethod = Den ene scanning var en hurtig scanning, og den anden gennemgik mapperne, så små forskelle kan skyldes metoden.
diskMapQolV3-growth-foldedNote = Sammenligner mappetotaler. Små filer, der er grupperet som mindre elementer, tæller med i mappens total, men sammenlignes ikke enkeltvis.
diskMapQolV3-setting-title = Husk den seneste Diskkort-scanning af hvert drev
diskMapQolV3-setting-description = Gemmer de to seneste Diskkort-scanninger af hvert drev på denne pc, så Diskkort åbner på den seneste med det samme og kan vise, hvad der er vokset. Hver er et komprimeret mappetræ med de største filer og fylder nogle få MB, op til cirka 25 MB på et drev med en million mapper. Det bliver på denne pc. Slå fra for at holde op med at gemme.
diskMapQolV3-setting-usage = Automatiske scanninger gemt: { $a } ({ $b })
diskMapQolV3-setting-deleteQuestion = Slet de automatiske scanninger, der allerede er gemt?
diskMapQolV3-setting-deleteNow = Slet dem
diskMapQolV3-setting-keep = Behold dem
diskMapQolV3-setting-deleted = De automatiske scanninger er slettet.
diskMapQolV3-setting-deleteFailed = Kunne ikke slette dem: { $a }
diskMapQolV3-auto-label = Automatisk scanning af { $a }
diskMapQolV3-auto-badge = Automatisk
backgroundV3-task-title = Kør også når Prune er lukket
backgroundV3-task-description = Tilføjer en opgave i Windows Opgavestyring, kun for din konto, så denne tidsplan kører, selv når Prune ikke er åben. Den kræver ingen administratorrettigheder og gemmer ingen adgangskode.
backgroundV3-task-detail = Opgaven kører Prunes kommandolinje (prune-cli clean --preset recommended): kun de regler, Prune markerer som standard, aldrig dem, der mister data, og altid med dine undtagelser, beskyttede stier og din karantæneindstilling. Slår du dette fra, eller afinstallerer Prune, slettes opgaven.
backgroundV3-task-nextRun = Næste automatiske kørsel: { $a }
backgroundV3-task-needsClean = Indstil først tidsplanen til at rense. Opgaven renser kun.
backgroundV3-task-unsupported = Tilgængelig i den installerede Prune-app på Windows. Denne kopi kan ikke indstille det.
backgroundV3-task-cliMissing = prune-cli.cmd mangler i Prunes mappe, så opgaven kan ikke oprettes. Geninstaller Prune for at gendanne den.
backgroundV3-task-outOfSync = Opgaven i Windows svarer endnu ikke til tidsplanen ovenfor. Slå dette fra og til igen for at opdatere den.
backgroundV3-task-taskFailed = Windows rapporterede fejl { $a }, da opgaven sidst startede.
backgroundV3-task-saveFailed = Kunne ikke ændre denne indstilling: { $a }
backgroundV3-task-loadFailed = Kunne ikke læse opgavens tilstand: { $a }
backgroundV3-last-clean = Seneste automatiske rensning: { $a } — flyttede { $b }, frigjorde { $c }
backgroundV3-last-errors = Seneste automatiske rensning: { $a } — nogle regler mislykkedes; flyttede { $b }, frigjorde { $c }
backgroundV3-startup-title = Start Prune, når jeg logger på Windows
backgroundV3-startup-description = Føjer Prune til de programmer, Windows starter, når du logger på, kun for din konto og uden administratorrettigheder. Du kan slå det fra her når som helst.
backgroundV3-startup-minimizedTitle = Start minimeret til statusfeltet
backgroundV3-startup-minimizedNote = Går til statusfeltet, når Minimer til statusfeltet er slået til, og til proceslinjen, når det er slået fra.
backgroundV3-startup-unsupported = Tilgængelig i den installerede Prune-app. Denne kopi kan ikke indstille det.
backgroundV3-startup-disabledByWindows = Windows har slået Prunes startpost fra (i Jobliste under Startapps). Slå dette til for at slå den til igen.
backgroundV3-startup-foreign = Der er allerede en anden post med navnet Prune på din liste over opstartsprogrammer. Hvis du slår dette til, erstattes den.
backgroundV3-startup-adminConflict = Prune er også indstillet til altid at køre som administrator, og Windows starter ikke sådan et program lydløst, når du logger på: det beder om godkendelse hver gang, eller starter det ikke. Slå en af de to fra, hvis du foretrækker det.
backgroundV3-startup-saveFailed = Kunne ikke ændre denne indstilling: { $a }
backgroundV3-startup-loadFailed = Kunne ikke læse denne indstilling: { $a }
explorerV3-menu-title = Føj Prune til højrekliksmenuen
explorerV3-menu-description = Tilføjer "{ $a }" til filer og mapper og "{ $b }" til programmer og genveje i Stifinders højrekliksmenu. Det gælder kun din konto og kræver ikke administratorrettigheder. Hvis du slår det fra, fjernes alle punkter.
explorerV3-menu-showMore = I Windows 11 ligger punkterne under "Vis flere indstillinger".
explorerV3-menu-unsupported = Tilgængelig i den installerede Prune-app. Denne kopi kan ikke indstille det.
explorerV3-menu-unsafePath = Prunes mappenavn indeholder et tegn, der ikke kan bruges i et menupunkt, så det er ikke tilgængeligt.
explorerV3-menu-incomplete = Nogle af Prunes menupunkter mangler. Slå det fra og til igen for at gendanne dem.
explorerV3-menu-foreign = Et menupunkt, der ikke er Prunes, bruger allerede et af disse navne. Hvis du slår det til, erstattes det.
explorerV3-menu-saveFailed = Kunne ikke ændre denne indstilling: { $a }
explorerV3-menu-loadFailed = Kunne ikke læse denne indstilling: { $a }
explorerV3-find-title = Find i Prune
explorerV3-find-looking = Leder efter programmet…
explorerV3-find-unmatched = { $a } findes ikke på listen over installerede programmer.
explorerV3-find-unmatchedHint = Det kan være bærbart, eller dets afinstallationsprogram kan allerede være væk. Gennemtvungen afinstallation kan lede efter det, det har efterladt.
explorerV3-find-windows = Den fil er en del af Windows, så Prune tilbyder ikke at afinstallere den.
explorerV3-find-missing = Den fil findes ikke længere.
explorerV3-find-noTarget = Prune kunne ikke se, hvilket program denne genvej åbner.
explorerV3-find-failed = Prune kunne ikke slå det op: { $a }
explorerV3-drop-overlay = Slip et program eller en genvej for at finde det
explorerV3-drop-overlayHint = Prune leder efter det installerede program, det hører til.
explorerV3-drop-notProgram = Kun et program (.exe) eller en genvej (.lnk) kan slippes her.
explorerV3-drop-unreadable = Prune kunne ikke læse, hvor filen er.
explorerV3-shred-fromExplorer = Tilføjet fra Stifinder. Intet makuleres, før du bekræfter i næste trin.
whatsNewV3-ui-title = Nyt i Prune { $a }
whatsNewV3-ui-intro = Nogle ting, der er værd at kende, og hvor du finder dem.
whatsNewV3-ui-gotIt = Forstået
whatsNewV3-ui-showMe = Vis mig
whatsNewV3-ui-backgroundNote = Baggrundsindstillingerne i Indstillinger er alle slået fra, til du slår dem til.
whatsNewV3-ui-about-title = Nyt
whatsNewV3-ui-about-description = Se, hvad der er ændret i denne version, og hvor du finder det.
whatsNewV3-ui-about-button = Nyt i denne version
whatsNewV3-cards-rail-title = En sidebjælke, der åbner, når du peger på den
whatsNewV3-cards-rail-description = Peg på ikonerne til venstre for at se deres navne. Den folder sig sammen igen, når du flytter musen væk.
whatsNewV3-cards-diskMap-title = Diskkort
whatsNewV3-cards-diskMap-description = Scan et vilkårligt drev, fortsæt, hvor du slap, og søg i eller eksportér det, du finder.
whatsNewV3-cards-deepClean-title = Dybderensning
whatsNewV3-cards-deepClean-description = Den scanner én gang og husker det, makulerer filer, har en kommandolinje og tager imod dine egne placeringer.
whatsNewV3-cards-uninstaller-title = Afinstaller
whatsNewV3-cards-uninstaller-description = Ret Jæger mod et program, brug Gennemtvungen afinstallation til de genstridige, hold øje med installationer, og find Sikkerhedskopier og Historik i Karantæne.
whatsNewV3-cards-dashboard-title = Oversigt
whatsNewV3-cards-dashboard-description = Rens det anbefalede med ét klik, se hvad du har frigjort, få en advarsel ved lav diskplads, og fortryd en rensning.
whatsNewV3-cards-settings-title = Mere i Indstillinger
whatsNewV3-cards-settings-description = Planlagt rensning, mens Prune er lukket, start med Windows, en højrekliksmenu og kør altid som administrator.
diskMapCountingV1-counting = Tæller mapper…
diskMapCountingV1-countingTypes = Tæller filtyper…
diskMapCountingV1-failed = Kunne ikke tælle denne mappe: { $a }
diskMapCountingV1-retry = Prøv igen
deepCleanRunRemovalV1-label = For denne oprydning
deepCleanRunRemovalV1-quarantine = Karantæne
deepCleanRunRemovalV1-recycle = Papirkurv
deepCleanRunRemovalV1-deleteNow = Slet nu
deepCleanRunRemovalV1-hint = Kun denne gang — din standard i Indstillinger er uændret.
sourcesV4-badges-chocolatey = Chocolatey
sourcesV4-badges-unregistered = Ikke registreret
sourcesV4-badges-feature = Funktion
sourcesV4-badges-update = Opdatering
sourcesV4-actions-remove = Fjern…
sourcesV4-actions-turnOff = Slå fra
sourcesV4-actions-required = Påkrævet
sourcesV4-actions-requiredAria = { $name }: Windows har brug for denne funktion, så Prune slår den ikke fra.
sourcesV4-actions-chocoUninstall = Afinstaller med Chocolatey
sourcesV4-summaryNoSize = { $shown } af { $total } vist
sourcesV4-unregisteredDefinition = Programmapper, som intet installeret program, ingen tjeneste, driver eller opgave gør krav på. Nogle er bærbare værktøjer, du har lagt der med vilje; andre er det, et afinstallationsprogram har efterladt. Fjern åbner Gennemtvungen afinstallation, som viser alt, hvad det finder, før noget slettes.
sourcesV4-windowsDefinition = Windows-funktioner, der er slået til, og de installerede opdateringer. At slå en fra eller fjerne den ændrer selve Windows, så Prune opretter først et gendannelsespunkt.
sourcesV4-dialog-chocoHeading = Afinstaller { $name } med Chocolatey?
sourcesV4-dialog-chocoBody = Chocolatey kører pakkens egen afinstallation og opdaterer sine registreringer, så pakken ikke længere tælles som installeret.
sourcesV4-dialog-featureHeading = Slå { $name } fra?
sourcesV4-dialog-featureBody = Dette ændrer selve Windows. Prune opretter først et gendannelsespunkt og slår derefter funktionen fra. Du kan slå den til igen senere under Windows-funktioner i Kontrolpanel.
sourcesV4-dialog-updateHeading = Afinstaller { $name }?
sourcesV4-dialog-updateBody = Dette ændrer selve Windows. Prune opretter først et gendannelsespunkt, hvorefter Windows' eget opdateringsinstallationsprogram fjerner opdateringen og beder dig bekræfte. Windows Update tilbyder den måske igen senere.
sourcesV4-dialog-adminNote = Windows beder om administratortilladelse.
sourcesV4-dialog-noRestorePoint = Prune kunne ikke oprette et gendannelsespunkt: { $reason }
sourcesV4-dialog-noRestorePointAsk = Fortsæt uden? Hvis noget går galt, er der intet gendannelsespunkt at vende tilbage til.
sourcesV4-dialog-continueWithout = Fortsæt uden gendannelsespunkt
sourcesV4-dialog-cancelledByUser = Intet blev ændret: der blev ikke givet administratortilladelse.
sourcesV4-dialog-done = Færdig.
sourcesV4-dialog-doneRestart = Færdig. Genstart Windows for at afslutte.
sourcesV4-dialog-working = Arbejder…
sourcesV4-dialog-cancel = Annuller
sourcesV4-dialog-close = Luk
sourcesV4-dialog-confirmChoco = Afinstaller
sourcesV4-dialog-confirmFeature = Slå fra
sourcesV4-dialog-confirmUpdate = Afinstaller opdatering
wizardV5-setting-heading = Under afinstallering
wizardV5-setting-title = Besvar afinstallationsguider for mig
wizardV5-setting-description = Når et afinstallationsprogram ikke har en lydløs tilstand, trykker Prune på Næste, Afinstaller og Udfør i guiden for dig, vælger "genstart senere" og fjerner markeringen af tilbud om at åbne et websted. Guiden gives tilbage til dig ved alt, du selv skal svare på: dine indstillinger eller data, noget der skal skrives, eller en knap det ikke kender. Afinstallationsprogrammer, der kører som administrator, kan kun besvares, mens Prune også kører som administrator.
wizardV5-answered-pressed = Besvarer afinstallationsprogrammet: trykkede på “{ $label }”
wizardV5-answered-unticked = Besvarer afinstallationsprogrammet: fjernede markeringen af “{ $label }”
wizardV5-answered-chose = Besvarer afinstallationsprogrammet: valgte “{ $label }”
wizardV5-handover-personal = Afinstallationsprogrammet spørger om dine egne indstillinger eller data, så det er dit at svare på. Dets vindue er forrest nu.
wizardV5-handover-typing = Afinstallationsprogrammet vil have noget skrevet ind. Dets vindue er forrest nu.
wizardV5-handover-unknownButton = Afinstallationsprogrammet viser en knap, Prune ikke kender, så det holdt op med at svare. Dets vindue er forrest nu.
wizardV5-handover-unknownChoice = Afinstallationsprogrammet spørger om noget, Prune ikke vil gætte på. Dets vindue er forrest nu.
wizardV5-handover-loop = Det samme spørgsmål blev ved med at komme igen, så Prune holdt op med at svare. Afinstallationsprogrammets vindue er forrest nu.
wizardV5-handover-elevated = Dette afinstallationsprogram kører som administrator, så Prune kan kun besvare det, mens Prune også kører som administrator. Dets vindue er forrest nu.
wizardV5-handover-tooMany = Afinstallationsprogrammet blev ved med at spørge, så Prune holdt op med at svare. Dets vindue er forrest nu.
sigV6-badges-unsigned = Usigneret
sigV6-badges-broken = Signatur brudt
sigV6-definition = Programmer, hvis egne filer ikke har en gyldig digital signatur. Manglende signatur er almindeligt for gratis og open source-værktøjer og er ikke bevis på skade. En brudt signatur er noget andet: filen er ændret, efter udgiveren signerede den.
sigV6-dialog-signedBy = Digitalt signeret af { $name }.
sigV6-dialog-unsigned = Dets filer er ikke digitalt signerede.
sigV6-dialog-broken = Dets digitale signatur passer ikke til filen: filen er ændret, efter den blev signeret.
sigV6-groups-sources = Hvor programmerne kommer fra
sigV6-groups-checks = Hvad der bør ses på
otherV7-button = Andre konti…
otherV7-title = Andre konti
otherV7-intro = Programmer, som nogen har installeret kun til sin egen konto, gemmes i deres del af registreringsdatabasen, så de vises ikke på denne liste. Prune kan læse dem, hvilket kræver administratortilladelse. Intet ændres.
otherV7-accounts = Konti på denne pc: { $names }
otherV7-scan = Læs deres programmer
otherV7-scanning = Læser…
otherV7-cancelled = Intet blev læst: der blev ikke givet administratortilladelse.
otherV7-found = Programmer: { $n }
otherV7-unreadable = Kunne ikke læses
otherV7-whereToFind = De ligger under Andre konti på listen nu.
otherV7-nothingFound = Ingen af disse konti har egne programmer.
otherV7-definition = Programmer installeret kun til en anden konto på denne pc. Prune kan ikke køre en anden kontos afinstallationsprogram for dem: det ville virke på din konto, ikke deres. Fjern åbner Tvungen afinstallation, som finder det, programmet efterlod, og lader dig gennemgå det først.
otherV7-cancel = Annuller
otherV7-close = Luk
otherV7-readAgain = Læs igen
whatsNewV31-ui-title = Nyt i Prune { $a }
whatsNewV31-ui-intro = Nogle ting, der er værd at kende, og hvor du finder dem.
whatsNewV31-ui-gotIt = Forstået
whatsNewV31-ui-showMe = Vis mig
whatsNewV31-ui-backgroundNote = Besvarelse af afinstallationsguider er slået fra, indtil du slår det til.
whatsNewV31-cards-sources-title = Flere programmer i Programmer
whatsNewV31-cards-sources-description = Chocolatey-pakker, mapper som intet installeret program gør krav på, og Windows' egne funktioner og opdateringer, hver i sin egen liste.
whatsNewV31-cards-otherAccounts-title = Andre kontis programmer
whatsNewV31-cards-otherAccounts-description = Se, hvad de andre på denne pc har installeret kun til sig selv, med én administratoranmodning.
whatsNewV31-cards-signatures-title = Digitale signaturer
whatsNewV31-cards-signatures-description = Windows tjekker hvert programs filer. Brug filteret Usigneret til at se, hvad der ikke er signeret eller er ændret efter signering.
whatsNewV31-cards-wizards-title = Besvar afinstallationsguider for mig
whatsNewV31-cards-wizards-description = Prune kan trykke på Næste, Afinstaller og Udfør for dig og giver guiden tilbage, når et spørgsmål er dit.
whatsNewV31-cards-startup-title = Opstart, fuldt styret
whatsNewV31-cards-startup-description = Slå opgaver og tjenester til og fra, kør eller afslut en post, tilføj en, og fjern alle ugyldige poster på én gang.
whatsNewV31-cards-leftovers-title = Scanning efter rester finder mere
whatsNewV31-cards-leftovers-description = Windows' cacher for et fjernet program, nedbrudsrapporter, Prefetch-spor og indstillinger efterladt i Dokumenter.
hiddenProgramsV1-hide = Skjul fra listen
hiddenProgramsV1-unhide = Vis igen
hiddenProgramsV1-badge = Skjult
hiddenProgramsV1-showHidden = Vis skjulte ({ $n })
hiddenProgramsV1-hiddenToast = { $name } er skjult fra listen.
hiddenProgramsV1-unhiddenToast = { $name } er tilbage på listen.
hiddenProgramsV1-saveFailed = Kunne ikke gemme, hvilke programmer der er skjult.
hiddenProgramsV1-allHidden = Alt her er skjult fra listen.
propertiesV1-button = Egenskaber
propertiesV1-opening = Åbner…
propertiesV1-failed = Kunne ikke åbne Egenskaber: { $reason }
sizeUnitsV1-setting-title = Størrelsesenheder
sizeUnitsV1-setting-description = Hvordan Prune skriver størrelser på alle skærme, i systembakken og i notifikationer. Stifinder regner 1024 byte pr. kilobyte; drevproducenter regner 1000, og derfor vises et drev på 1 TB som 931 GB i Windows.
sizeUnitsV1-options-windows = Som Stifinder (KB, MB · 1024)
sizeUnitsV1-options-binary = Binær (KiB, MiB · 1024)
sizeUnitsV1-options-decimal = Decimal (KB, MB · 1000)
sizeUnitsV1-gibUnit = GiB
windowsToolsV1-button = Windows-værktøjer
windowsToolsV1-title = Windows-værktøjer
windowsToolsV1-intro = Windows' egne værktøjer, et klik væk. Hvert åbner præcis som fra menuen Start; Prune starter det bare.
windowsToolsV1-loading = Finder værktøjerne på denne pc…
windowsToolsV1-loadError = Kunne ikke vise værktøjerne: { $reason }
windowsToolsV1-groups-repair = Reparation
windowsToolsV1-groups-diagnose = Diagnose
windowsToolsV1-groups-manage = Administration
windowsToolsV1-groups-programs = Programmer
windowsToolsV1-groups-network = Netværk
windowsToolsV1-groups-access = Sikkerhed og tilgængelighed
windowsToolsV1-admin = Beder om administrator
windowsToolsV1-console = Kører i en kommandoprompt, der forbliver åben
windowsToolsV1-open = Åbn
windowsToolsV1-run = Kør
windowsToolsV1-opening = Åbner…
windowsToolsV1-cancelled = Windows fik ikke tilladelse, så intet blev startet.
windowsToolsV1-failed = Kunne ikke starte det: { $reason }
windowsToolsV1-flushed = DNS-cachen er tømt.
windowsToolsV1-close = Luk
windowsToolsV1-tools-systemRestore-name = Systemgendannelse
windowsToolsV1-tools-systemRestore-description = Sæt Windows tilbage til et tidligere gendannelsespunkt.
windowsToolsV1-tools-sfc-name = Kontrol af systemfiler
windowsToolsV1-tools-sfc-description = Finder og reparerer beskadigede Windows-filer.
windowsToolsV1-tools-dism-name = Reparer Windows-afbildningen
windowsToolsV1-tools-dism-description = Reparerer den Windows-afbildning, som kontrol af systemfiler gendanner fra.
windowsToolsV1-tools-chkdsk-name = Kontroller disk
windowsToolsV1-tools-chkdsk-description = Leder efter filsystemfejl på Windows-drevet uden at ændre noget.
windowsToolsV1-tools-diskCleanup-name = Diskoprydning
windowsToolsV1-tools-diskCleanup-description = Windows' egen oprydning af midlertidige filer og systemfiler.
windowsToolsV1-tools-systemInformation-name = Systemoplysninger
windowsToolsV1-tools-systemInformation-description = Hardware, drivere og Windows-oplysninger i én rapport.
windowsToolsV1-tools-eventViewer-name = Logbog
windowsToolsV1-tools-eventViewer-description = Windows' logfiler over fejl, advarsler og hændelser.
windowsToolsV1-tools-resourceMonitor-name = Ressourceovervågning
windowsToolsV1-tools-resourceMonitor-description = Aktuelt forbrug af processor, hukommelse, disk og netværk pr. program.
windowsToolsV1-tools-directxDiagnostics-name = DirectX-diagnosticering
windowsToolsV1-tools-directxDiagnostics-description = Grafik- og lydoplysninger med en rapport, du kan gemme.
windowsToolsV1-tools-systemProperties-name = Systemegenskaber
windowsToolsV1-tools-systemProperties-description = Ydeevne, virtuel hukommelse, miljøvariabler og gendannelse.
windowsToolsV1-tools-services-name = Tjenester
windowsToolsV1-tools-services-description = Start, stop og vælg, hvordan Windows-tjenester starter.
windowsToolsV1-tools-taskScheduler-name = Opgavestyring
windowsToolsV1-tools-taskScheduler-description = Alt, der er sat til at køre efter en tidsplan eller ved en hændelse.
windowsToolsV1-tools-deviceManager-name = Enhedshåndtering
windowsToolsV1-tools-deviceManager-description = Hardware og drivere: opdater, rul tilbage eller deaktiver.
windowsToolsV1-tools-diskManagement-name = Diskhåndtering
windowsToolsV1-tools-diskManagement-description = Partitioner, diskenheder og drevbogstaver.
windowsToolsV1-tools-sharedFolders-name = Delte mapper
windowsToolsV1-tools-sharedFolders-description = Hvad denne pc deler på netværket, og hvem der har det åbent.
windowsToolsV1-tools-groupPolicy-name = Gruppepolitik
windowsToolsV1-tools-groupPolicy-description = Lokale politikindstillinger, i Pro- og Enterprise-udgaverne.
windowsToolsV1-tools-programsAndFeatures-name = Programmer og funktioner
windowsToolsV1-tools-programsAndFeatures-description = Kontrolpanelets liste over installerede programmer.
windowsToolsV1-tools-optionalFeatures-name = Windows-funktioner
windowsToolsV1-tools-optionalFeatures-description = Slå valgfrie dele af Windows til eller fra.
windowsToolsV1-tools-networkConnections-name = Netværksforbindelser
windowsToolsV1-tools-networkConnections-description = Netværkskort og deres indstillinger.
windowsToolsV1-tools-flushDns-name = Tøm DNS
windowsToolsV1-tools-flushDns-description = Rydder huskede webstedsadresser, hvilket kan løse et websted, der ikke vil indlæses.
windowsToolsV1-tools-windowsSecurity-name = Windows-sikkerhed
windowsToolsV1-tools-windowsSecurity-description = Virusbeskyttelse, firewall og enhedssikkerhed.
windowsToolsV1-tools-onScreenKeyboard-name = Skærmtastatur
windowsToolsV1-tools-onScreenKeyboard-description = Et tastatur på skærmen, til brug med mus eller berøring.
junkFiles-open = Overflødige filer
junkFiles-title = Overflødige filer
junkFiles-intro = Finder efterladte midlertidige filer, cacher og sikkerhedskopier efter navn på de drev og mapper, du vælger, ud fra mønstrene i Indstillinger › Oprydning. Intet fjernes, før du markerer det og bekræfter.
junkFiles-where = Hvor der skal søges
junkFiles-folderPlaceholder = Tilføj en mappe, f.eks. D:\Downloads
junkFiles-folderAria = Mappe at søge i
junkFiles-addFolder = Tilføj
junkFiles-foldersLabel = Mapper at søge i
junkFiles-removeFolder = Fjern { $path }
junkFiles-lookingFor = Søger efter
junkFiles-editPatterns = Rediger mønstre
junkFiles-scan = Søg
junkFiles-scanAgain = Søg igen
junkFiles-noPlaces = Vælg et drev, eller tilføj en mappe.
junkFiles-progress = { $entries } elementer gennemsøgt · { $found } fundet
junkFiles-idle = Søgningen fjerner intet. Filerne vises her, efterhånden som de findes.
junkFiles-empty = Ingen overflødige filer fundet der.
junkFiles-stoppedEmpty = Stoppet, før noget blev fundet.
junkFiles-found = { $count } filer · { $size }
junkFiles-stopped = Stoppet: disse blev fundet inden da.
junkFiles-skipped-lead = { $n } filer mere, der passer, blev ladt være:
junkFiles-skipped-recent = { $n } ændret inden for de sidste { $hours } timer
junkFiles-skipped-protected = { $n } på beskyttede steder
junkFiles-skipped-excluded = { $n } udeladt i Indstillinger
junkFiles-skipped-executable = { $n } programmer eller systemfiler
junkFiles-skipped-folders = { $n } beskyttede eller udeladte mapper blev ikke gennemsøgt: Windows, Program Files, installerede programmers egne mapper og dine undtagelser.
junkFiles-truncated = Søgningen nåede sin grænse, før den blev færdig. Det, den fandt, er ægte; der kan være flere.
junkFiles-truncatedMatches = Kun de første 20.000 fund vises. Søg i en mindre mappe for at se resten.
junkFiles-unreadable = Windows ville ikke lade Prune se ind i { $path }.
junkFiles-refusedRoot-missing = { $p } er ikke en mappe, der findes, så den blev sprunget over.
junkFiles-refusedRoot-relative = { $p } er ikke en fuld sti, så den blev sprunget over.
junkFiles-refusedRoot-climb = { $p } bruger "..", så den blev sprunget over.
junkFiles-refusedRoot-protected = { $p } er et beskyttet sted og gennemsøges aldrig.
junkFiles-group-tickAll = Marker alle { $pattern }-filer
junkFiles-group-showAll = Vis alle { $n }
junkFiles-group-showFewer = Vis færre
junkFiles-describe-tmp = Midlertidige filer
junkFiles-describe-temp = Midlertidige filer
junkFiles-describe-tilde = Office-ejerfiler og andre ~-filer
junkFiles-describe-tildeExt = Sikkerhedskopier fra editorer
junkFiles-describe-chk = chkdsk-fragmenter i FOUND-mapper
junkFiles-describe-old = Gamle versioner lagt til side
junkFiles-describe-gid = Indekscacher til Windows-hjælp
junkFiles-describe-dmp = Nedbrudsdumps
junkFiles-describe-thumbs = Gamle miniaturecacher
junkFiles-describe-bak = Sikkerhedskopier, ofte gemt med vilje
junkFiles-describe-log = Logfiler
junkFiles-openFolder = Åbn mappen med { $name }
junkFiles-selected = { $n } valgt · { $size }
junkFiles-removeButton-quarantine = Flyt til Karantæne
junkFiles-removeButton-recycle = Flyt til Papirkurven
junkFiles-removeButton-delete = Slet
junkFiles-confirm-quarantine = Flyt { $n } filer ({ $size }) til Karantæne? Du kan lægge dem tilbage fra Karantæne.
junkFiles-confirm-recycle = Flyt { $n } filer ({ $size }) til Papirkurven? Du kan lægge dem tilbage derfra.
junkFiles-confirm-delete = Slet { $n } filer ({ $size }) for altid? Det kan ikke fortrydes.
junkFiles-removing = Fjerner…
junkFiles-close = Luk
junkFiles-toast-removed = { $n } overflødige filer fjernet.
junkFiles-toast-kept = { $n } filer blev ladt ligge, hvor de er.
junkFiles-toast-keptDetail = De var i brug, er ændret siden søgningen eller tæller ikke længere som overflødige efter dine indstillinger.
junkFiles-errors-noRoots = Vælg et drev, eller tilføj en mappe.
junkFiles-errors-noPatterns = Ingen mønstre er slået til. Slå nogle til i Indstillinger › Oprydning.
junkFiles-errors-noUsableRoots = Ingen af de steder kan gennemsøges.
junkFiles-errors-failed = Søgningen mislykkedes: { $m }
junkFiles-errors-removeFailed = Intet blev fjernet: { $m }
junkFiles-settings-title = Mønstre for overflødige filer
junkFiles-settings-description = Det, Dybderensnings søgning efter overflødige filer leder efter. Fund fra mønstre mærket Markeret som standard starter markeret, fordi de filer kun er kladder eller genopbygger sig selv; alt andet markerer du selv. Programmer, biblioteker og desktop.ini tilbydes aldrig, uanset mønsteret.
junkFiles-settings-ariaLabel = Nyt mønster for overflødige filer
junkFiles-settings-formatHint = Et filnavn med * for vilkårlige tegn og ? for ét, f.eks. *.tmp. Store og små bogstaver er ligegyldige.
junkFiles-settings-empty = Ingen mønstre. Tilføj et, eller nulstil til standard.
junkFiles-settings-lookFor = Søg efter { $p }
junkFiles-settings-preselected = Markeret som standard
junkFiles-settings-remove = Fjern { $p }
junkFiles-settings-reset = Nulstil til standard
junkFiles-settings-resetConfirm = Erstat din liste med standard? Mønstre, du har tilføjet, fjernes.
junkFiles-settings-error-empty = Skriv først et mønster.
junkFiles-settings-error-long = Det mønster er for langt.
junkFiles-settings-error-separator = Et mønster er et filnavn, ikke en mappe eller en sti.
junkFiles-settings-error-invalid = Det indeholder et tegn, som intet filnavn kan have.
junkFiles-settings-error-everything = Det ville passe på alle filer.
junkFiles-settings-error-executable = Programmer, biblioteker, drivere og installationsprogrammer er aldrig overflødige.
junkFiles-settings-error-desktopIni = Det ville passe på desktop.ini, som giver en mappe dens ikon og navn.
junkFiles-settings-error-duplicate = Det mønster er allerede på listen.
junkFiles-settings-error-tooMany = Listen er fuld.
junkFiles-settings-error-failed = Ændringen blev ikke gemt: { $m }
whatsNewV32-ui-title = Nyt i Prune { $a }
whatsNewV32-ui-intro = Nogle ting, der er værd at kende, og hvor du finder dem.
whatsNewV32-ui-gotIt = Forstået
whatsNewV32-ui-showMe = Vis mig
whatsNewV32-ui-backgroundNote = Overflødige filer lader sikkerhedskopier og logfiler være, indtil du slår de mønstre til.
whatsNewV32-cards-junkFiles-title = Overflødige filer
whatsNewV32-cards-junkFiles-description = Find midlertidige filer, cacher og nedbrudsdumps ud fra navnet på de drev og mapper, du vælger, med en mønsterliste, du kan redigere.
whatsNewV32-cards-windowsTools-title = Windows-værktøjer samlet ét sted
whatsNewV32-cards-windowsTools-description = Systemgendannelse, Kontrol af systemfiler, Logbog, Enhedshåndtering og flere af Windows' egne værktøjer, hver med en linje om, hvad det er til.
whatsNewV32-cards-hidePrograms-title = Skjul programmer fra listen
whatsNewV32-cards-hidePrograms-description = Skjul fra listen tager et program ud af rækkerne og totalerne uden at ændre det. Vis skjulte henter det tilbage.
whatsNewV32-cards-properties-title = Egenskaber direkte fra programlisten
whatsNewV32-cards-properties-description = En rækkes menu åbner Windows' eget Egenskaber-ark for programmets eksekverbare fil: version, firma, signaturer og kompatibilitet.
whatsNewV32-cards-installTraces-title = Tag installationsspor med dig
whatsNewV32-cards-installTraces-description = I Installer med overvågning kan du eksportere én registreret installation eller dem alle til en fil og importere den her eller på en anden pc.
whatsNewV32-cards-sizeUnits-title = Vælg, hvordan størrelser skrives
whatsNewV32-cards-sizeUnits-description = 1024-baseret som Stifinder, de samme tal med KiB og MiB, eller 1000-baseret som en drevproducent, så et drev på 1 TB viser 1 TB.
whatsNewV32-cards-startupDisabled-title = Fjern alle deaktiverede poster
whatsNewV32-cards-startupDisabled-description = Ét klik fjerner alle Run-poster og genveje i Start-mappen, du har slået fra, som én samlet handling med én Fortryd.
uninstallModal-result-headline-quarantine = Flyttede { $items } til karantæne
uninstallModal-result-headline-recycle = Sendte { $items } til papirkurven
uninstallModal-result-headline-permanent = Slettede { $items } permanent
uninstallModal-result-freed = frigjort
uninstallModal-result-files = Filer
uninstallModal-result-registryKeys = Registreringsnøgler
uninstallModal-result-tasks = Planlagte opgaver
uninstallModal-result-values =
    { $n ->
        [one] og { $n } værdi
       *[other] og { $n } værdier
    }
uninstallModal-result-where-quarantine = Gendan dem når som helst fra karantæneskærmen.
uninstallModal-result-where-recycle = Filerne er i papirkurven. Registreringsnøgler blev sikkerhedskopieret i karantæne først.
uninstallModal-result-where-permanent = Filerne kan ikke gendannes. Registreringsnøgler blev sikkerhedskopieret i karantæne først.
whatsNewV40-cards-native-title = En ægte Windows-app
whatsNewV40-cards-native-description = Prune er skrevet om helt fra bunden. Den åbner hurtigere og bruger langt mindre hukommelse.
whatsNewV40-cards-programs-title = Dine programmer, hurtigere
whatsNewV40-cards-programs-description = Programmer viser meget hurtigere, hvad der er installeret, og størrelserne kommer til, efterhånden som de måles.
whatsNewV40-cards-idle-title = Stille i baggrunden
whatsNewV40-cards-idle-description = Når der ikke sker noget, lader Prune processoren være i fred.
whatsNewV40-cards-kept-title = Alt er, hvor du efterlod det
whatsNewV40-cards-kept-description = Dine indstillinger, Karantæne, sikkerhedskopier og historik er fulgt med fra den forrige version.
freeUp-recentlyRemoved = Fjernet for nylig
startup-recommended-button = Anbefalet
startup-recommended-title = Slå det fra, der kan vente
startup-recommended-intro = Disse starter sammen med pc’en, men virker lige så godt, når du selv åbner dem. Du kan slå hver enkelt til igen.
startup-recommended-chat = En chatapp. Beskeder kommer, når du åbner den.
startup-recommended-games = En spilstarter. Den starter, når du spiller.
startup-recommended-music = En musikapp. Den åbner, når du vil høre musik.
startup-recommended-turnOff = Slå fra
startup-recommended-card = Startprogrammer, der kan vente: { $n }
startup-recommended-review = Gennemgå
modules-duplicates = Find filer, der er nøjagtige kopier af hinanden.
modules-quarantine = Se hvad Prune har lagt til side, og læg det tilbage. At fjerne fanen ændrer ikke, hvordan filer fjernes.
uninstallModal-restorePointFirst = Opret først et gendannelsespunkt
uninstallModal-restorePointToday = Windows tillader ét gendannelsespunkt om dagen, og der er allerede et fra de seneste 24 timer.
uninstallModal-protectionOff = Der blev ikke oprettet et gendannelsespunkt: Systembeskyttelse ser ud til at være slået fra for Windows-drevet. Slås den til, bruger Windows noget diskplads til gendannelsespunkter.
uninstallModal-protectionTurnOn = Slå systembeskyttelse til
uninstallModal-protectionOn = Systembeskyttelse er slået til. Næste afinstallation kan få et gendannelsespunkt.
uninstallModal-protectionFailed = Windows kunne ikke slå den til: { $reason }
nav-brokenShortcuts = Ødelagte genveje
nav-installer = Installationsprogram
modules-brokenShortcuts = Find genveje, hvis program er væk, og reparer eller fjern dem.
modules-installer = Find apps i winget, eller sæt dem, du har gemt, tilbage, og sæt flueben ved dem, der skal installeres.
brokenShortcuts-subtitle = Genveje på skrivebordet, i Start-menuen og på proceslinjen, der peger på en fil, som ikke længere findes.
brokenShortcuts-loading = Gennemgår dine genveje…
brokenShortcuts-none = Ingen ødelagte genveje.
brokenShortcuts-found = Ødelagte genveje: { $count }
brokenShortcuts-refresh = Kontrollér igen
brokenShortcuts-removeAll = Fjern alle
brokenShortcuts-change = Skift mål
brokenShortcuts-ignore = Ignorer
brokenShortcuts-showIgnored = Ignorerede: { $count }
brokenShortcuts-stopIgnoring = Stop med at ignorere
brokenShortcuts-desktop = Skrivebord
brokenShortcuts-startMenu = Start-menu
brokenShortcuts-taskbar = Proceslinje
brokenShortcuts-removed = Fjernet: { $count }
brokenShortcuts-changed = { $name } åbner nu den fil, du valgte.
brokenShortcuts-error = Dine genveje kunne ikke læses: { $error }
brokenShortcuts-failed = Det virkede ikke: { $error }
installer-subtitle = Søg i winget eller åbn en gemt liste, sæt flueben ved de apps, du vil have, og winget installerer dem. Prune henter aldrig selv et installationsprogram.
installer-search = Søg i winget
installer-find = Søg
installer-open = Åbn en gemt liste
installer-save = Gem mine apps
installer-searching = Søger…
installer-none = Intet fundet.
installer-found = Apps: {$count}
installer-noWinget = winget findes ikke på denne pc. Det følger med App Installer fra Microsoft Store.
installer-checking = Kontrollerer udgiveren…
installer-noPublisher = Ukendt udgiver
installer-tickAll = Vælg alle
installer-install = Installer ({$count})
installer-ask = Installer de valgte apps ({$count})? Dermed accepteres deres licensvilkår.
installer-cancel = Annuller
installer-stop = Stop efter denne
installer-waiting = Venter
installer-installing = Installerer…
installer-installed = Installeret
installer-already = Allerede installeret
installer-failed = Mislykkedes: {$error}
installer-saved = Apps gemt i {$name}: {$count}. Programmer, winget ikke kender, er ikke med.
installer-done = Installeret: {$installed}. Mislykkedes: {$failed}.
installer-error = Det lykkedes ikke: {$error}
guide-explain = Forklar
guide-more = Flere valg
guide-less = Færre valg
guide-about-dashboard = Din pc på et øjeblik: hvor fuldt drevet er, hvor sundt det er, og hvad der fylder mest. Intet ændres herfra.
guide-about-diskmap = Her ser du, hvilke mapper der fylder på drevet. At kigge ændrer intet, og du bliver spurgt, før noget fjernes.
guide-about-applications = Det er programmerne på denne pc. Afinstallation kører programmets eget afinstallationsprogram og leder bagefter efter rester, som du kan gennemgå.
guide-about-startup = Disse åbner af sig selv, når du logger på. At slå en fra fjerner den ikke, og du kan slå den til igen.
guide-about-deepclean = Finder filer, din pc ikke længere har brug for. Intet fjernes, før du trykker Ryd op og bekræfter.
guide-about-duplicates = Finder filer, der er nøjagtige kopier af hinanden. Én af hver beholdes altid.
guide-about-quarantine = Det, Prune har fjernet, venter her. Gendan lægger det tilbage; sletning herfra er for altid.
guide-about-brokenshortcuts = Disse genveje peger på noget, der er væk. At fjerne en genvej fjerner ikke noget program.
guide-about-installer = Finder apps og installerer dem med Windows' egen pakkehåndtering. Du vælger hver enkelt.
guide-about-settings = Hvordan Prune ser ud og opfører sig. Intet her rører dine filer.
guide-recommended = Anbefalet
advice-nothing = Der er ikke noget at gøre her.
advice-open = Åbn { $screen }
advice-driveFull = Dit drev er næsten fuldt: { $free } ledig ud af { $total }.
advice-cleanable = Der kan ryddes { $size } op, uden at noget går tabt.
advice-measure = Mål, hvad der kan ryddes op. Måling fjerner intet.
advice-startupWaiting = Programmer, der åbner ved logon og kan vente: { $n }
advice-orphans = Poster efter programmer, der er væk: { $n }
advice-scanDrive = Scan et drev for at se de største mapper.
advice-folderWindows = Selve Windows. Lad det være.
advice-folderPrograms = Installerede programmer. Fjern dem under Programmer.
advice-folderYours = Dine egne filer. Se efter, før du fjerner noget.
advice-goneUninstaller = Afinstallationsprogrammet mangler.
advice-goneFolder = Mappen mangler.
advice-unopened = Ikke åbnet fra Start eller skrivebordet siden { $date }.
advice-scanFirst = Scan først. Sæt hak ved de regler, der intet mister.
advice-safeRules = Kun de regler, der intet mister.
advice-searchFirst = Søg i en mappe. Ekstra kopier i Overførsler markeres for dig.
advice-downloadsNone = Ingen ekstra kopier i Overførsler. Vælg selv, hvad der skal flyttes.
advice-downloadsTicked = Ekstra kopier markeret i Overførsler: { $n } ({ $size }). Én af hver bliver.
advice-noOld = Intet her er ældre end 30 dage.
advice-oldBatches = Ældre end 30 dage: { $n } ({ $size }). Slet dem for at frigøre pladsen.
advice-broken = Genveje, der ikke fører nogen steder: { $n }. Fjernes de, lægges de i karantæne.
advice-app-zip = Åbner zip-, 7z- og rar-filer.
advice-app-video = Afspiller næsten al video og lyd.
advice-app-editor = Et bedre redigeringsprogram til tekstfiler.
advice-app-pdf = En lille, hurtig læser til PDF-filer.
advice-oneByOne = Vis én ad gangen
startup-foldedNote = Tjenester og planlagte opgaver under Flere valg: { $n }
nav-features = Flere funktioner
features-lead = Valgfrie faner. Det tager et øjeblik at tilføje en, og intet slettes, når du fjerner den.
features-coming = Flere funktioner er på vej.
features-add = Tilføj
features-remove = Fjern
features-back = Tilbage
features-sample = Eksempeldata. Intet her rører din pc.
guide-about-features = Ekstra faner, du kan tilføje, hvis du vil. Forhåndsvisningen viser først, hvordan de ser ud.
nav-updates = Appopdateringer
modules-updates = Se, hvilke af dine apps der findes i en nyere version, og opdater dem, du markerer.
guide-about-updates = Dette spørger Windows' egen pakkestyring, hvilke apps der findes i en nyere version. Intet opdateres, før du markerer det.
updates-subtitle = Apps på denne pc, som winget har en nyere version af. Markér dem, der skal opdateres; winget klarer resten.
updates-check = Søg igen
updates-checking = Søger efter opdateringer…
updates-none = Alt, hvad winget kender, er opdateret.
updates-found = Opdateringer: {$count}
updates-update = Opdater ({$count})
updates-ask = Opdater de markerede apps ({$count})? Dermed accepteres deres licensvilkår. Luk dem først.
updates-updating = Opdaterer…
updates-updated = Opdateret
updates-current = Allerede opdateret
updates-done = Opdateret: {$updated}. Mislykkedes: {$failed}.
advice-updates = Små opdateringer: {$n}
advice-updatesWhy = De beholder samme hovedversionsnummer, så der ændres kun lidt. Større spring vælger du selv.
advice-updatesBig = Alle opdateringer her går til en ny hovedversion. Vælg dem, du vil have.
nav-games = Spil
modules-games = Alle spil, dine launchere har installeret: størrelse, spilletid og Afinstaller.
guide-about-games = Spillene på denne pc, største først. Afinstaller åbner samme gennemgang som i Programmer.
games-subtitle = Alle spil på denne pc fra Steam og de andre launchere. Kun Steam gemmer den samlede spilletid.
games-loading = Læser dine launchere…
games-none = Ingen spil fundet fra Steam, Epic Games, GOG, Ubisoft, Riot, Battle.net eller EA.
games-count = Spil: { $count }
games-error = Kunne ikke læse dine spil: { $error }
games-sortSize = Størrelse
games-sortLeft = Længst ikke spillet
games-sortPlayed = Mest spillet
games-hours = { $hours } t spillet
games-lastPlayed = sidst spillet { $date }
games-removeIn = Fjern det i { $launcher }
advice-games = Ikke spillet i seks måneder: { $n } ({ $size })
advice-gamesWhy = Afinstallation frigør pladsen, og launcheren kan installere dem igen.
nav-restorePoints = Gendannelsespunkter
modules-restorePoints = Se hvor meget plads gendannelsespunkter fylder, og slet dem, du vælger.
guide-about-restorepoints = Gendannelsespunkter lader Windows gå tilbage efter en dårlig installation. Her ses de og pladsen, de fylder.
restore-subtitle = Windows gemmer dem for at gå tilbage efter en dårlig installation eller opdatering. Sletning kan ikke fortrydes.
restore-show = Vis gendannelsespunkter
restore-needsAdmin = Windows viser og sletter dem kun for en administrator, så du bliver spurgt.
restore-reading = Venter på Windows…
restore-declined = Du sagde nej til Windows. Intet blev ændret.
restore-failed = Windows ville ikke: { $error }
restore-none = Ingen gendannelsespunkter. Systembeskyttelse er måske slået fra.
restore-count = Gendannelsespunkter: { $count }
restore-space = { $drive } { $used } brugt af { $max } afsat til dem
restore-spaceNoLimit = { $drive } { $used } brugt
restore-delete = Slet ({ $count })
restore-ask = Slet de markerede gendannelsespunkter ({ $count })? Det kan ikke fortrydes: Windows kan ikke gå tilbage til de datoer bagefter.
restore-deleted = Slettet: { $count }
restore-kept = Windows ville ikke slette: { $count }
advice-restore = Behold mindst det nyeste gendannelsespunkt.
advice-restoreWhy = Sådan går Windows tilbage efter en dårlig installation. Slet kun ældre, når du mangler plads.
nav-organizer = Organisering
modules-organizer = Sortér en rodet mappe i mapper, og læg det hele tilbage med ét tryk.
guide-about-organizer = Sorterer filerne i en mappe i mapper inde i den. Du ser hver flytning først og kan fortryde det hele.
organizer-subtitle = Sorterer filerne i én mappe i mapper inde i den. Du ser hver flytning først. Intet slettes eller erstattes.
organizer-choose = Vælg mappe…
organizer-byType = Efter type
organizer-byMonth = Efter måned
organizer-working = Arbejder…
organizer-notAFolder = Vælg en mappe, der findes.
organizer-system = Prune sorterer ikke Windows-, program- eller appdatamapper eller mapper, der indeholder dem.
organizer-cloud = Prune sorterer ikke mapper, der synkroniseres med skyen: en flytning sker overalt.
organizer-project = Det ligner et programmeringsprojekt. At flytte filerne kan ødelægge det.
organizer-failed = Windows ville ikke: { $error }
organizer-nothing = Ingen filer her, den kan sortere.
organizer-count = Filer at sortere: { $count }
organizer-first = De første { $count } vises. Kør igen for resten.
organizer-moved = Flyttet: { $count }
organizer-restored = Lagt tilbage: { $count }
organizer-stayed = Blev, hvor de var: { $count }
organizer-tryCopy = Første gang? Kopiér 20 til 50 filer til en ny mappe og vælg den for at se, hvad det gør.
organizer-move = Flyt ({ $count })
organizer-ask = Flyt de markerede filer ({ $count }) til deres mapper? Intet slettes eller erstattes, og Fortryd lægger dem tilbage.
organizer-undo = Fortryd sidste kørsel
organizer-change = Skift mappe
organizer-learned = Mapper, du har valgt før
organizer-forget = Glem
organizer-folder-pictures = Billeder
organizer-folder-screenshots = Skærmbilleder
organizer-folder-videos = Videoer
organizer-folder-music = Musik
organizer-folder-documents = Dokumenter
organizer-folder-invoices = Fakturaer
organizer-folder-archives = Arkiver
organizer-folder-installers = Installationsfiler
advice-organizer = Markér alle filer: hver har en kendt type, så hver har en plads.
advice-organizerWhy = Intet slettes eller erstattes, og ét tryk lægger det hele tilbage.
nav-scheduledClean = Planlagt oprydning
modules-scheduledClean = Ryd midlertidige filer en gang om ugen uden at skulle huske det.
guide-about-scheduledClean = Rydder midlertidige filer en gang om ugen og siger, hvad der blev ryddet.
scheduledClean-subtitle = Rydder en gang om ugen midlertidige filer og siger hvor meget. Den kører, mens Prune er åben eller i systembakken; en misset uge tages ved næste start.
scheduledClean-what = Kun de midlertidige mapper for Windows, Defender og WinRAR og efterladte installationsfiler der. Alt går først i karantæne.
scheduledClean-turnOn = Slå til
scheduledClean-turnOff = Slå fra
scheduledClean-other = Indstillinger har allerede en plan. Slår du dette til, erstattes den.
scheduledClean-toastTitle = Midlertidige filer ryddet
scheduledClean-toastBody = Prune ryddede { $size }. Det ligger i karantæne, hvis du får brug for noget.
settings-automation-safe = Kun midlertidige filer
advice-scheduledClean = Slå det til, hvis du sjældent rydder op selv.
advice-scheduledCleanWhy = Den rydder kun midlertidige filer, og de kan hentes tilbage fra karantænen.
nav-storageWatch = Pladsovervågning
modules-storageWatch = Se, hvilke mapper der vokser, og hvornår et drev bliver fuldt.
guide-about-storageWatch = Noterer hver dag, hvor store dine drev og mapper er, og siger, hvad der er vokset.
storageWatch-subtitle = Noterer størrelsen på dine drev og valgte mapper og viser, hvad der er vokset. Den læser kun. Historikken bliver på denne pc og indeholder mappenavne.
storageWatch-daily = Tjek en gang om dagen
storageWatch-dailyHint = Kun mens Prune er åben eller i systembakken, og pc’en er inaktiv og sat til strøm.
storageWatch-alerts = Giv besked, når en mappe vokser
storageWatch-checkNow = Tjek nu
storageWatch-checking = Måler…
storageWatch-never = Intet noteret endnu. Tryk på Tjek nu.
storageWatch-checked = Sidst tjekket: { $date }
storageWatch-failed = Kunne ikke gemme: { $error }
storageWatch-drives = Drev
storageWatch-free = { $drive } — { $size } ledigt
storageWatch-fullIn = Skøn: fuldt om cirka { $days } dage.
storageWatch-notFull = Skøn: ikke fuldt inden for et år.
storageWatch-ahead = Skønnet ledig plads om { $days } dage: { $size }
storageWatch-needDays = Et skøn vises efter tjek på fire forskellige dage.
storageWatch-folders = Overvågede mapper
storageWatch-none = Ingen mapper endnu. Tilføj en, for eksempel Overførsler.
storageWatch-add = Tilføj mappe…
storageWatch-grew = Vokset { $size } siden { $date }
storageWatch-limit = Giv besked ved
storageWatch-remove = Stop overvågning
storageWatch-compare = Sammenlign to dage
storageWatch-from = Fra
storageWatch-to = Til
storageWatch-clear = Ryd historik
storageWatch-clearAsk = Slet alle noterede dage? Det kan ikke fortrydes.
storageWatch-toastTitle = En mappe er vokset
storageWatch-toast = { $folder } er vokset { $size } siden { $date }.
advice-storageWatch = Tilføj mappen Overførsler, og tjek en gang om dagen.
advice-storageWatchWhy = Den læser kun størrelser, og kun når pc’en er inaktiv.
nav-storageReport = Lagerrapport
modules-storageReport = En side om din disk: plads, store mapper, hvad der er vokset.
guide-about-storageReport = Opsummerer disken på en side, du kan gemme eller sende.
storageReport-subtitle = En side om din disk: hvad der er ledigt, de største mapper, hvad der er vokset, og hvad der kan ryddes. Den læser kun.
storageReport-look = Se på
storageReport-choose = Vælg mappe…
storageReport-make = Lav rapport
storageReport-reading = Læser… det kan tage nogle minutter.
storageReport-failed = Kunne ikke afslutte: { $error }
storageReport-hide = Skjul mit brugernavn
storageReport-hideHint = Mappenavne står der stadig. Læs den, før du deler den.
storageReport-save = Gem som side…
storageReport-copy = Kopiér som tekst
storageReport-copied = Kopieret.
storageReport-saved = Gemt i { $path }
storageReport-show = Vis fil
storageReport-openDeepClean = Åbn Dyb rensning
storageReport-title = Lagerrapport — { $date }
storageReport-drives = Drev
storageReport-drive = { $drive } — { $free } ledigt af { $total }
storageReport-biggest = Største mapper i { $folder }
storageReport-nothing = Intet fundet.
storageReport-grew = Vokset siden { $date }
storageReport-grewTitle = Hvad der er vokset
storageReport-nothingGrew = Intet er vokset.
storageReport-noHistory = Slå Pladsovervågning til for at se, hvad der vokser.
storageReport-clear = Kan trygt ryddes
storageReport-clearable = { $size } på { $count } steder, fundet af Dyb rensning.
storageReport-nothingToClear = Intet at rydde.
advice-storageReport = Lav en rapport over dit systemdrev.
advice-storageReportWhy = Den læser kun og ændrer intet.
nav-similarPhotos = Lignende billeder
modules-similarPhotos = Billeder, der ligner hinanden, side om side.
guide-about-similarPhotos = Finder billeder, der ligner hinanden, så du kan sammenligne dem.
similarPhotos-subtitle = Finder billeder, der ligner hinanden, også efter ændret størrelse eller ny lagring. Du sammenligner og vælger. Den læser kun, indtil du flytter noget.
similarPhotos-noFolder = Ingen mappe valgt.
similarPhotos-find = Find lignende billeder
similarPhotos-reading = Læser { $done } af { $total }…
similarPhotos-looked = Så på { $count } billeder.
similarPhotos-none = Ingen lignende billeder fundet.
similarPhotos-skipped = { $count } var for store eller kunne ikke læses.
similarPhotos-capped = Nogle blev udeladt. Prøv en mindre mappe for at se det hele.
similarPhotos-hint = Scoren er et fingerpeg. Den største fil kan være den dårligste udgave, så se på begge.
similarPhotos-alike = { $percent } % ens
similarPhotos-pick = Flyt denne
similarPhotos-move = Flyt til karantæne ({ $count })
similarPhotos-ask = Flyt { $count } til karantæne? Du kan lægge dem tilbage.
similarPhotos-moveNow = Flyt
similarPhotos-previous = Forrige
similarPhotos-next = Næste
similarPhotos-page = Side { $n } af { $total }
advice-similarPhotos = Vælg din Billeder-mappe, og se efter.
advice-similarPhotosWhy = Intet er markeret for dig.
nav-gameAnalyzer = Spilanalyse
modules-gameAnalyzer = Et minuts billeder fra et spil, og hvad der begrænser det.
guide-about-gameAnalyzer = Optager hvor jævnt et spil kører, siger hvad der begrænser det og lader dig prøve justeringer, du kan fortryde.
gameAnalyzer-subtitle = Optager et minuts billeder, mens du spiller, og siger hvad der begrænsede spillet. Den læser det, Windows melder, og rører aldrig spillet.
gameAnalyzer-needsAdmin = Optagelse af billedtider kræver administratorrettigheder.
gameAnalyzer-record = Optag det næste minut
gameAnalyzer-waiting = Skift til dit spil nu. Optagelsen starter om { $count } s.
gameAnalyzer-recording = Optager: { $count } s tilbage.
gameAnalyzer-noFrames = Ingen billeder set. Hold spillet forrest under optagelsen. Kun DirectX-spil kan læses.
gameAnalyzer-average = Gennemsnit: { $count } fps
gameAnalyzer-low = Langsomste 1 %: { $count } fps
gameAnalyzer-worst = Længste billede: { $count } ms
gameAnalyzer-stutters = Hak: { $count }
gameAnalyzer-gpu = Grafikkort: { $count } % optaget
gameAnalyzer-core = Travleste processorkerne: { $count } %
gameAnalyzer-memory = Ledig hukommelse: { $count } %
gameAnalyzer-limitGpu = Grafikkortet er grænsen. Sænk spillets grafik eller opløsning for flere billeder.
gameAnalyzer-limitCpu = Processoren er grænsen. Lavere grafik hjælper ikke meget. Luk programmer bag spillet.
gameAnalyzer-limitMemory = Hukommelsen er næsten fuld. Luk programmer, før du spiller.
gameAnalyzer-limitCapped = Holdt på { $count } fps af en billedgrænse eller lodret synkronisering.
gameAnalyzer-limitUnclear = Intet skiller sig ud som grænsen.
gameAnalyzer-tweaks = Ting du kan prøve
gameAnalyzer-recordingName = Slå baggrundsoptagelse fra
gameAnalyzer-recordingWhat = Windows holder ikke længere en optagelse af dit spil klar. Du mister “optag de sidste øjeblikke”.
gameAnalyzer-gameModeName = Slå Spiltilstand til
gameAnalyzer-gameModeWhat = Windows holder sit eget baggrundsarbejde tilbage, mens du spiller.
gameAnalyzer-gpuName = Brug det hurtige grafikkort
gameAnalyzer-gpuWhat = Beder Windows køre spillet på det kraftige kort.
gameAnalyzer-fullscreenName = Slå fuldskærmsoptimering fra
gameAnalyzer-fullscreenWhat = Kører spillet i klassisk fuldskærm. Nogle ældre spil kører jævnere, andre ikke.
gameAnalyzer-apply = Anvend
gameAnalyzer-undo = Fortryd
gameAnalyzer-on = Til
gameAnalyzer-again = Genstart spillet, og optag igen for at måle det.
gameAnalyzer-same = { $before } fps før, { $after } fps efter: ingen målbar forskel.
gameAnalyzer-better = { $before } fps før, { $after } fps efter: { $percent } % højere.
gameAnalyzer-worse = { $before } fps før, { $after } fps efter: { $percent } % lavere. Det er værd at fortryde.
advice-gameAnalyzer = Optag et spil: tryk optag, og skift til det.
advice-gameAnalyzerWhy = Prune måler kun. Det gætter aldrig en billedhastighed.
offer-analyzerTitle = Tilføj også Spilanalyse?
offer-analyzerAbout = Den optager, hvor jævnt et spil kører, og siger, hvad der begrænser det.
offer-gamesTitle = Tilføj også Spilhylden?
offer-gamesAbout = Den viser spillene på denne pc, de største først.
offer-add = Tilføj
offer-no = Nej tak
nav-freshSetup = Opsætning af ny pc
modules-freshSetup = Windows-indstillinger og forudinstallerede apps, hakket af i hånden.
guide-about-freshSetup = Ændrer det, du hakker af på en ny pc, viser det først og kan rulle indstillingerne tilbage.
freshSetup-subtitle = Sæt hak ved det, du vil ændre. Intet er hakket af for dig.
freshSetup-later = En Windows-opdatering kan slå noget af det til igen. Noget ses først, når du logger ind igen.
freshSetup-windows = Windows-indstillinger
freshSetup-apps = Forudinstallerede apps
freshSetup-looking = Leder efter forudinstallerede apps…
freshSetup-noApps = Ingen af de sædvanlige forudinstallerede apps er her.
freshSetup-installer = Tilføj Installationsprogrammet for at lægge dine egne apps på denne pc.
freshSetup-review = Gennemse valgte: { $count }
freshSetup-check = Det her sker
freshSetup-remove = Fjern { $name }
freshSetup-appsNote = Fjernede apps kan hentes igen fra Microsoft Store. Et gendannelsespunkt bringer dem ikke tilbage.
freshSetup-pointFirst = Der laves først et gendannelsespunkt.
freshSetup-needsAdmin = Et gendannelsespunkt kræver administratorrettigheder. Uden kan indstillinger stadig fortrydes her.
freshSetup-noPoint = Der kunne ikke laves et gendannelsespunkt.
freshSetup-working = Arbejder…
freshSetup-apply = Anvend
freshSetup-applyAnyway = Anvend uden gendannelsespunkt
freshSetup-back = Tilbage
freshSetup-applied = Anvendt af Prune
freshSetup-already = Allerede sådan
freshSetup-undo = Fortryd
freshSetup-tweak-extensions = Vis filtypenavne
freshSetup-about-extensions = Filer hedder foto.jpg i stedet for foto.
freshSetup-tweak-hidden = Vis skjulte filer
freshSetup-about-hidden = Stifinder viser også skjulte filer og mapper.
freshSetup-tweak-thisPc = Åbn Stifinder på Denne pc
freshSetup-about-thisPc = I stedet for Hjem eller Hurtig adgang.
freshSetup-tweak-taskView = Skjul knappen Opgavevisning
freshSetup-about-taskView = Win+Tab virker stadig.
freshSetup-tweak-suggestions = Slå forslag i Windows fra
freshSetup-about-suggestions = Ingen tip eller foreslåede apps i Start og Indstillinger.
freshSetup-tweak-silentApps = Stop Windows i at tilføje foreslåede apps
freshSetup-about-silentApps = Windows holder op med selv at installere reklamerede apps.
freshSetup-tweak-advertising = Slå reklame-id fra
freshSetup-about-advertising = Apps kan ikke længere bruge det til at målrette reklamer.
freshSetup-tweak-lockTips = Enkel låseskærm
freshSetup-about-lockTips = Ingen tip eller reklamer oven på billedet.
advice-freshSetup = Sæt kun hak ved det, du ved du vil have.
advice-freshSetupWhy = Her er der intet valg, der er sikkert for alle.
organizer-modelTitle = Spørg en lokal model
organizer-modelAbout = Til filer, reglerne ikke kan placere. Den læser navne og datoer, aldrig indholdet, og foreslår kun.
organizer-modelChecking = Undersøger denne pc…
organizer-modelNoMemory = Denne pc har ikke hukommelse nok til modellen. Der kræves 6 GB eller mere.
organizer-modelNoDisk = Der er ikke ledig plads nok på denne pc til modellen.
organizer-modelSmall = Hent den lille model ({ $size })
organizer-modelLarge = Hent den større model ({ $size })
organizer-modelFrom = Den kører på processoren. Den eneste download er fra huggingface.co, og intet om dine filer sendes.
organizer-modelDownloading = Henter… { $percent } %
organizer-modelFolders = Mapper, den må foreslå
organizer-modelSuggest = Foreslå mapper
organizer-modelThinking = Ser på fil { $done } af { $total }…
organizer-modelFound = Forslag: { $count }. Intet flyttes, før du sætter hak og trykker Flyt.
organizer-modelRemove = Fjern modellen ({ $size })
organizer-modelMonth = Forslag virker, når der sorteres efter type.
organizer-modelSuggested = Foreslået af modellen
organizer-modelFailed = Modellen kunne ikke: { $error }
games-totalTime = Samlet spilletid
games-duration = { $hours } t { $minutes } min
games-otherGames = Andre spil
games-statLeft = Ikke spillet i 6 måneder
installer-browsers = Browsere
installer-chat = Chat
installer-media = Medier
installer-games = Spil
installer-tools = Værktøjer
installer-documents = Dokumenter
installer-development = Udvikling
deepClean-progress-done = { $percent } % færdig
deepClean-progress-left = { $percent } % færdig · cirka { $time } tilbage
games-details = Detaljer
games-share = Af al din spilletid
games-recent = De sidste to uger
games-lastLabel = Sidst spillet
games-folder = Mappe
games-noTime = { $launcher } gemmer ingen spilletid på denne pc.
games-hoursBefore = Timer fra før Prune
games-hoursExplain = Riot gemmer ingen samlet tid på denne pc. Skriv én gang de timer, et statistikwebsted viser, så lægger Prune de spil til, du spiller derefter.
games-hoursField = Hele timer
games-hoursSave = Gem
games-hoursTyped = Du skrev { $hours } timer den { $date }.
games-hoursCounted = Spil talt af Prune: { $count }, { $time }.
