### Prune UI text. Generated from Prune 3.x by native/tools/convert-catalog.mjs,
### then kept by hand: 3.x's catalog is frozen and this file is the source now.

nav-reportBug = Nahlásit chybu
nav-dashboard = Přehled
nav-diskMap = Mapa disku
nav-applications = Aplikace
nav-quarantine = Karanténa
nav-settings = Nastavení
nav-startup = Po spuštění
nav-duplicates = Duplicity
nav-deepClean = Důkladné čištění
nav-freeUpSpace = Uvolnit místo
modeChoice-title = Jak má Prune vypadat?
modeChoice-intro = Kdykoli to můžete změnit v Nastavení.
modeChoice-simple = Jednoduchý
modeChoice-simpleAbout = Všechny obrazovky, vysvětlené jednoduše, s připravenými bezpečnými volbami.
modeChoice-full = Úplný
modeChoice-fullAbout = Všechny obrazovky a podrobnosti, nápověda na vyžádání.
modeChoice-continue = Pokračovat
nav-landmark = Hlavní
settings-language-title = Jazyk
settings-language-description = Jazyk, ve kterém se zobrazují obrazovky Prune.
settings-tabs-general = Obecné
settings-tabs-uninstall = Odinstalace
settings-tabs-cleanup = Čištění
settings-tabs-about = O aplikaci
settings-title = Nastavení
settings-loading = Načítání nastavení…
settings-loadError = Nastavení se nepodařilo načíst: { $error }
settings-saveError = Nepodařilo se uložit: { $error }
settings-appearance-title = Vzhled
settings-appearance-description = Zvolte Světlý nebo Tmavý, případně Systém, aby se motiv řídil nastavením Windows.
settings-interfaceMode-title = Režim
settings-interfaceMode-description = Jednoduchý ukazuje obrazovky pro běžné použití. Úplný ukazuje všechny obrazovky a nástroje.
settings-minimizeToTray-title = Minimalizovat do systémové lišty
settings-minimizeToTray-description = Zavření okna pošle Prune do systémové lišty místo ukončení.
settings-lowPowerMode-title = Režim nízké spotřeby
settings-lowPowerMode-description = Pozastaví animaci na pozadí, zploští skleněné panely na plné barvy a zkrátí přechody téměř na okamžité. Při instalaci se automaticky zapne, pokud se zdá, že by tomuto počítači prospěl; kdykoli to tu můžete změnit.
settings-updateCheck-title = Vyhledávat aktualizace
settings-updateCheck-description = Jednou denně se Prune zeptá api.github.com, zda existuje novější verze. Je to jediný požadavek, který Prune posílá kamkoli mimo tento počítač, a GitHub vidí vaši IP adresu stejně jako jakýkoli web. Když nějaká existuje, dole na postranním panelu se zobrazí tlačítko aktualizace a nic se nestáhne ani nenainstaluje, dokud na něj neklepnete.
settings-autoInstallUpdates-title = Instalovat aktualizace automaticky
settings-autoInstallUpdates-description = Stáhne novou verzi na pozadí a nainstaluje ji při příštím zavření aplikace Prune, místo aby čekal, až klepnete na tlačítko aktualizace. Vyžaduje výše uvedenou kontrolu aktualizací.
settings-updateStatus-checking = Kontrola…
settings-updateStatus-loadError = Aktualizace se nepodařilo zkontrolovat: { $error }
settings-updateStatus-newerAvailable = Je k dispozici Prune { $version }.
settings-updateStatus-openDownloadPage = Otevřít stránku ke stažení
settings-updateStatus-upToDate = Máte nejnovější verzi ({ $version }).
settings-updateStatus-openPageError = Stránku se nepodařilo otevřít: { $error }
settings-showFreeSpace-title = Zobrazit volné místo v Mapě disku
settings-showFreeSpace-description = Vykreslí volné místo na disku jako další blok při skenování celého disku, takže se každá složka čte jako podíl na disku, nikoli na využitém místě.
settings-deepCleanRemoval-title = Co Důkladné čištění dělá se soubory
settings-deepCleanRemoval-quarantine-label = Přesunout do karantény (lze vrátit zpět)
settings-deepCleanRemoval-quarantine-description = Nic se nesmaže. Soubory jdou do karantény aplikace Prune a místo na disku se uvolní, až karanténu vyprázdníte.
settings-deepCleanRemoval-delete-label = Smazat hned (uvolní místo, nelze vrátit zpět)
settings-deepCleanRemoval-delete-description = Soubory se smažou hned po potvrzení, takže se místo uvolní okamžitě. Čističe, které způsobují ztrátu dat, se stále nejdřív zeptají.
settings-deepCleanRemoval-deleteWarning = Při volbě „Smazat hned“ nelze čištění vrátit zpět. Naplánovaná čištění stále přesouvají soubory do karantény.
settings-deepCleanRemoval-autoQuarantineNote = Nepoužije se, dokud Důkladné čištění maže soubory hned.
settings-autoQuarantine-title = Automatická karanténa
settings-autoQuarantine-description = Důkladné čištění přesune, co odebere, do karantény aplikace Prune, odkud to můžete vrátit zpět. Vypněte to a místo toho to půjde do koše Windows — stále obnovitelné, jen na místě, které už umíte vyprázdnit.
settings-skipRecent-title = Nechat nedávné soubory na pokoji
settings-skipRecent-description = Přeskočí vše upravené v posledních několika hodinách. Ve složce temp vypadá soubor, který se právě zapisuje, přesně jako soubor opuštěný před dvěma lety — to brání tomu, aby byla smetena napůl dokončená instalace. 0 to vypne.
settings-skipRecent-hoursUnit = hodin
settings-skipRecent-ariaLabel = Počet hodin, po které nechat nedávné soubory na pokoji
settings-restorePointCleanup-title = Bod obnovení před odstraněním zbytků
settings-restorePointCleanup-description = Vytvoří se před tím, než Prune odstraní vámi vybrané zbylé soubory a klíče registru, i po vynuceném odstranění. Ve výchozím stavu zapnuto; pokud je vypnutá Ochrana systému, nedělá nic.
settings-hideUnavailable-title = Skrýt nepoužitelné čističe
settings-hideUnavailable-description = Většina seznamu je pro software, který tento počítač nemá. Jejich skrytím zůstane jen to, co je zde skutečně přítomno.
settings-quarantineRetention-title = Jak dlouho uchovávat položky v karanténě
settings-quarantineRetention-description = Vše, co Prune odebere, jde nejprve do karantény a zůstává tam, dokud ji nevyprázdníte. Nastavte počet dní, po kterých se starší zálohy zahodí. Ponechte prázdné, chcete-li je uchovat navždy.
settings-quarantineRetention-neverPlaceholder = Nikdy
settings-quarantineRetention-daysUnit = dní
settings-quarantineRetention-ariaLabel = Počet dní, po které uchovávat zálohy karantény
settings-quarantineMaxSize-title = Limit velikosti karantény
settings-quarantineMaxSize-description = Limit pro celou složku karantény. Po jeho překročení se nejdřív odstraňují nejstarší zálohy — nejnovější se nikdy nezahazuje, takže něco velkého, co jste právě odebrali, zůstává obnovitelné, i když je to větší než samotný limit. Ponechte prázdné pro žádný limit.
settings-quarantineMaxSize-noLimitPlaceholder = Bez limitu
settings-quarantineMaxSize-gbUnit = GB
settings-quarantineMaxSize-ariaLabel = Maximální velikost karantény v gigabajtech
settings-exclusions-title = Vyloučení
settings-exclusions-description = Složky a typy souborů, které Prune nechá na pokoji — přeskočené Důkladným čištěním a vynechané z Mapy disku — navíc k těm, které již chrání: System Volume Information, karantény antivirů, úložiště komponent a další. Složky a klíče registru uvedené zde se také nikdy nenabízejí jako zbytky po odinstalaci.
settings-exclusions-ariaLabel = Cesta ke složce, typ souboru nebo klíč registru k vyloučení
settings-exclusions-add = Přidat
settings-exclusions-invalidFormat = Napište úplnou cestu ke složce (D:\Hry), typ souboru (*.iso) nebo klíč registru (HKCU\Software\Vendor).
settings-exclusions-formatHint = Úplná cesta ke složce, typ souboru zapsaný jako *.iso nebo klíč registru, například HKCU\Software\Vendor
settings-exclusions-none = Nic není vyloučeno.
settings-exclusions-typeBadge = Typ
settings-exclusions-folderBadge = Složka
settings-exclusions-registryBadge = Registr
settings-exclusions-removeAriaLabel = Přestat vylučovat { $value }
settings-cookiesToPreserve-title = Soubory cookie k zachování
settings-cookiesToPreserve-description = Všechno ostatní v souboru cookie prohlížeče zmizí ve chvíli, kdy ho vyčistíte. Naskenujte a zjistěte, co tam skutečně je, a zaškrtněte vše, co stojí za to zachovat.
settings-cookiesToPreserve-scanButton = Skenovat cookies
settings-cookiesToPreserve-scanning = Skenování…
settings-cookiesToPreserve-filterPlaceholder = Filtrovat domény…
settings-cookiesToPreserve-countSuffix = { $count } cookie
settings-cookiesToPreserve-none = Nebyly nalezeny žádné cookies.
settings-cookiesToPreserve-staleBadge = Nebylo vidět při tomto skenování
settings-cookiesToPreserve-scanErrorPrefix = Nepodařilo se naskenovat cookies: { $message }
settings-cookiesToPreserve-fileErrorsNote =
    { $count ->
        [one] { $count } soubor se nepodařilo přečíst a byl přeskočen.
        [few] { $count } soubory se nepodařilo přečíst a byly přeskočeny.
       *[other] { $count } souborů se nepodařilo přečíst a bylo přeskočeno.
    }
settings-cookiesToPreserve-checkboxAriaLabel = Zachovat cookies z { $domain }
settings-sandboxTest-title = Test v izolovaném prostředí
settings-sandboxTest-description = Spustí skutečný čisticí engine pouze proti jednorázovému dočasnému adresáři — nikdy proti vašemu skutečnému Temp, Windows Temp nebo mezipaměti miniatur — aby se prokázalo, že skenování a mazání skutečně fungují, než jim začnete důvěřovat na skutečných souborech.
settings-sandboxTest-run = Spustit test v izolovaném prostředí
settings-sandboxTest-running = Probíhá…
settings-sandboxTest-allPassed = Všechny kontroly prošly
settings-sandboxTest-failed = Test v izolovaném prostředí selhal
settings-warningConfirmations-title = Potvrzení varování
settings-warningConfirmations-allAsk = Každý čistič, který ztrácí data, se zeptá, než se spustí.
settings-warningConfirmations-someSet = Varování čištění s vypnutým opakovaným dotazem: { $count }.
settings-warningConfirmations-reset = Obnovit potvrzení varování
settings-uninstallTab-beforeHeading = Před odinstalací
settings-uninstallTab-restorePointUninstall-title = Bod obnovení před spuštěním odinstalátoru
settings-uninstallTab-restorePointUninstall-description = Vytvoří se před spuštěním vlastního odinstalátoru programu. Vyžaduje, aby Prune běžel jako správce, a Windows povoluje jeden za den, takže když ho nelze vytvořit, odinstalace pokračuje a dialog to oznámí.
settings-uninstallTab-registryBackup-title = Zálohovat registr před odinstalací
settings-uninstallTab-registryBackup-description = Exportuje HKLM\SOFTWARE a HKCU\Software, obvykle několik set MB, a uchovává 3 nejnovější. Pokud zálohu nelze vytvořit, odinstalace se nespustí.
settings-uninstallTab-deleteLockedFiles-title = Odstranit uzamčené soubory při příštím restartu
settings-uninstallTab-deleteLockedFiles-description = Soubory, které stále má otevřené jiný program, budou odstraněny při příštím restartu počítače, místo aby byly jen nahlášeny jako přeskočené. Vyžaduje administrátora, jinak budou i nadále jen nahlášeny jako přeskočené.
settings-uninstallTab-afterHeading = Po odinstalaci
settings-uninstallTab-scanLeftovers-title = Skenovat zbytky po odinstalaci
settings-uninstallTab-scanLeftovers-description = Hledá soubory, klíče registru a naplánované úlohy, které po sobě odinstalátor zanechal. Vypnuto, Prune jen spustí vlastní odinstalátor programu a tam skončí.
settings-uninstallTab-preselect-title = Ve výchozím nastavení zaškrtnout každý zbytek
settings-uninstallTab-preselect-description = Kontrola se otevře se vším nalezeným zaškrtnutým. Vypnuto, otevře se s ničím zaškrtnutým a vyberete si sami.
settings-uninstallTab-keepHistory-title = Uchovávat historii odinstalací
settings-uninstallTab-keepHistory-description = Seznam nedávných odinstalací a jimi uvolněného místa v Přehledu. Vypnuto, nic nového se nezaznamenává.
settings-uninstallTab-destinationHeading = Zbytky jdou do
settings-uninstallTab-leftoverOptions-quarantine-label = Karanténa
settings-uninstallTab-leftoverOptions-quarantine-description = Přesunuto do vlastní zálohy aplikace Prune a obnovitelné z obrazovky Karanténa. Výchozí.
settings-uninstallTab-leftoverOptions-recycle-label = Koš
settings-uninstallTab-leftoverOptions-recycle-description = Obnovitelné z vlastního koše Windows a uvolněné při jeho vyprázdnění.
settings-uninstallTab-leftoverOptions-permanent-label = Trvale odstranit
settings-uninstallTab-leftoverOptions-permanent-description = Rovnou smazáno. Nic k obnovení.
settings-uninstallTab-permanentWarning = Zbytky budou rovnou smazány a nelze je obnovit, ani z karantény, ani odjinud. Před potvrzením zkontrolujte seznam.
settings-uninstallTab-registryNote = Klíče registru se exportují do karantény před odebráním, ať už zvolíte cokoli.
settings-about-reportTitle = Nahlásit chybu
settings-about-reportDescription = Otevře na GitHubu předvyplněné hlášení. Prune sám nic neodesílá a všechno uvidíte dřív, než to kam odejde.
settings-about-reportButton = Nahlásit chybu
settings-about-description = Místní offline nástroj pro odinstalaci a čištění pro Windows — vynucené odstranění se skenováním zbytků, bezpečná karanténa před smazáním, mapa disku a čištění, které před odstraněním čehokoli ukáže náhled.
settings-automation-title = Automatizace
settings-automation-description = Běží, dokud je Prune otevřený. Nemůže probudit spící počítač — okno, které uplyne, když je počítač vypnutý, se hlásí jako zmeškané místo tichého přeskočení, a dohání se při příštím otevření aplikace.
settings-automation-scheduled = Naplánováno
settings-automation-off = Vypnuto
settings-automation-howOften = Jak často
settings-automation-day = Den
settings-automation-at = V
settings-automation-whatItDoes = Co to dělá
settings-automation-everyDay = Každý den
settings-automation-everyWeek = Každý týden
settings-automation-measureOnly = Pouze měřit
settings-automation-clean = Vyčistit
settings-automation-cleanWarning = Toto odstraňuje soubory, aniž by na to někdo dohlížel. Čistí pravidla, která Důkladné čištění doporučuje a která skutečně něco obsahují, a vše stále jde do karantény — takže před ponecháním tohoto zapnutého zkontrolujte výše uvedené nastavení uchovávání.
settings-automation-nextRun = Příští spuštění:
settings-automation-lastRun = Poslední spuštění:
settings-automation-weekdays-sunday = Neděle
settings-automation-weekdays-monday = Pondělí
settings-automation-weekdays-tuesday = Úterý
settings-automation-weekdays-wednesday = Středa
settings-automation-weekdays-thursday = Čtvrtek
settings-automation-weekdays-friday = Pátek
settings-automation-weekdays-saturday = Sobota
dashboard-scheduleBadge-missed =
    { $count ->
        [one] { $count } naplánované spuštění bylo zmeškáno, protože počítač byl vypnutý
        [few] { $count } naplánovaná spuštění byla zmeškána, protože počítač byl vypnutý
       *[other] { $count } naplánovaných spuštění bylo zmeškáno, protože počítač byl vypnutý
    }
dashboard-scheduleBadge-due = Nastal čas naplánovaného spuštění
dashboard-systemHealth-driveDetailHeading = Podrobnosti o disku
dashboard-driveHealth-title = Stav disku
dashboard-driveHealth-error = Stav disku se nepodařilo načíst: { $message }
dashboard-driveHealth-loading = Načítání stavu disku…
dashboard-driveHealth-unknownStatus = Neznámý
dashboard-driveHealth-lifeRemaining = { $percent }% zbývající životnosti
dashboard-driveHealth-poweredOn = Doba provozu: { $hours } h
dashboard-driveHealth-reportsStatus = Windows uvádí stav tohoto disku jako { $status }.
dashboard-driveHealth-statusUnknown = stav neznámý
dashboard-driveHealth-needsAdmin = Opotřebení, teplota a doba zapnutí vyžadují oprávnění správce — Prune nezobrazí vymyšlené číslo.
dashboard-driveHealth-readWear = Načíst opotřebení disku (admin)
dashboard-driveHealth-waitingApproval = Čeká se na schválení…
dashboard-driveHealth-notApproved = Neschváleno — stále se zobrazuje to, co uvádí Windows.
dashboard-driveHealth-noWearData = Tento disk neposkytuje údaje o opotřebení, ani jako správce.
dashboard-driveHealth-uncorrectedErrors = Neopravených chyb čtení: { $read } · zápisu: { $write }
dashboard-smart-header = Podle disku
dashboard-smart-powerOnHours = Doba provozu (hod.)
dashboard-smart-powerCycles = Cykly zapnutí
dashboard-smart-dataWritten = Zapsaná data
dashboard-smart-dataRead = Přečtená data
dashboard-smart-spareBlocks = Náhradní bloky
dashboard-smart-unsafeShutdowns = Nebezpečná vypnutí
dashboard-smart-mediaErrors = Chyby média
dashboard-smart-errorLogEntries = Záznamy chybového protokolu
dashboard-measuring = měří se…
dashboard-space-drive = Disk { $letter }:
dashboard-space-heading = Kam mizí moje místo?
dashboard-space-summary = Využito { $used } z { $total } · volno { $free }
dashboard-space-loading = Čtení místa na disku…
dashboard-space-barLabel = Místo na disku: nainstalované programy { $programs }, vše ostatní { $other }, volné { $free }.
dashboard-space-barLabelMeasuring = Místo na disku: využito { $used }, volné { $free }. Nainstalované programy se stále měří.
dashboard-space-legendPrograms = Nainstalované programy
dashboard-space-legendOther = Vše ostatní
dashboard-space-legendUsed = Využito
dashboard-space-legendFree = Volné
dashboard-space-unsized = Programy bez velikosti: { $count }
dashboard-space-exceedsUsed = Velikosti programů dohromady převyšují využité místo na tomto disku.
dashboard-largest-heading = Největší programy
dashboard-largest-openApplications = Otevřít Aplikace
dashboard-largest-installedCount = Nainstalováno: { $count }
dashboard-largest-measuring = Měří se velikosti programů…
dashboard-largest-none = Zatím nemá žádný program změřenou velikost.
dashboard-largest-notInList = Zbylých { $size } není v seznamu programů.
dashboard-largest-seeDiskMap = Zobrazit v Mapě disku.
dashboard-quiet-scoreOf = { $score } ze 100
dashboard-quiet-driveDetails = Podrobnosti o disku
dashboard-quiet-junkTitle = Nepotřebné soubory
dashboard-quiet-junkNotMeasured = Neměřeno
dashboard-quiet-junkMeasure = Změřit
dashboard-quiet-junkProgress = Měření… { $scanned } z { $total }
dashboard-quiet-junkMeasuring = Měření…
dashboard-quiet-junkBasis = Z doporučených čističů: { $count }
dashboard-quiet-junkError = Nepodařilo se změřit nepotřebné soubory: { $message }
dashboard-quiet-openDeepClean = Otevřít Důkladné čištění
dashboard-quiet-leftTitle = Zbytky
dashboard-quiet-leftCount = Programy: { $count }
dashboard-quiet-leftNone = Žádné zbytky.
dashboard-quiet-leftReview = Zkontrolovat
dashboard-recentActivity-title = Nedávná aktivita
dashboard-recentActivity-empty = Zatím žádné odinstalace.
dashboard-recentActivity-freed = uvolněno
diskMap-title = Mapa disku
diskMap-unscannedLabel = Nenaskenováno
diskMap-aggregateCell = Menších položek: { $count }
diskMap-subtitle = Využití disku: co na tomto disku zabírá místo a kde.
diskMap-fastIndexSummary = Načteno souborů a složek z vlastního indexu disku: { $count }.
diskMap-browsingInstant = Procházení je odtud okamžité.
diskMap-indexIncomplete = Část indexu se nepodařilo načíst, takže součty jsou dolní odhad.
diskMap-scanningDrive = Skenování disku…
diskMap-readingDrive = Čtení disku…
diskMap-rescanButton = Znovu skenovat disk (admin)
diskMap-fastScanButton = Rychlé skenování (admin)
diskMap-loading-heading = Čtení každé složky pod
diskMap-loading-note = Jedna složka po druhé, což je jediný způsob, jak to udělat bez oprávnění správce. Celý disk může trvat minutu a nemusí skončit.
diskMap-loading-indexButton = Místo toho načíst index disku (admin)
diskMap-driveRootPrompt-heading = Načíst celý disk
diskMap-driveRootPrompt-fastTitle = Rychlé skenování
diskMap-driveRootPrompt-recommended = Doporučeno
diskMap-driveRootPrompt-fastExplain = Načte vlastní index souborů disku: všechny soubory na { $path } za pár sekund.
diskMap-driveRootPrompt-fastNeeds = Vyžaduje oprávnění správce, proto Windows zobrazí výzvu UAC.
diskMap-driveRootPrompt-crawlTitle = Procházet složky
diskMap-driveRootPrompt-crawlExplain = Otevírá složky jednu po druhé. Není potřeba žádné oprávnění.
diskMap-driveRootPrompt-crawlLimit = Vhodné pro jednu složku. Celý disk takto projít nelze, proto se většina zobrazí jako nenaskenovaná.
diskMap-driveRootPrompt-crawlButton = Místo toho procházet složky
diskMap-scanProgress-scanning = Skenování { $path }
diskMap-scanProgress-filesProcessed = Naskenováno souborů: { $files } · zpracováno { $size }
diskMap-scanProgress-noTotalNote = Celková velikost tohoto skenování není známa, proto se nezobrazuje procento — čítače ukazují, co bylo dosud přečteno.
diskMap-scanProgress-indexNote = Windows během čtení indexu disku nehlásí průběh, proto se nezobrazuje procento — jen uplynulý čas.
diskMap-scanProgress-elapsed = Uplynulo { $time }
diskMap-scanProgress-complete = Skenování dokončeno
diskMap-scanProgress-completeCounts = Skenování dokončeno — souborů: { $files }, { $size }
diskMap-scanProgress-stoppedEarly = Skenování bylo předčasně zastaveno
diskMap-scanProgress-stoppedEarlyCounts = Skenování bylo předčasně zastaveno — zatím souborů: { $files }, { $size }
diskMap-scanProgress-upToLeft = Zbývá nejvýše { $time }
diskMap-scanProgress-aboutLeft = Zbývá asi { $time } — podle posledního skenování
diskMap-scanProgress-takingLonger = Trvá to déle než minule
diskMap-scanProgress-indexNoteEstimate = Windows během čtení indexu disku nehlásí průběh, proto chybí procenta — odhad odpovídá délce posledního skenování.
diskMap-scanProgress-durationSeconds = { $n } s
diskMap-scanProgress-durationMinutes = { $m } min { $s } s
diskMap-scanProgress-stopping = Zastavuje se…
diskMap-scanProgress-scanAgain = Skenovat znovu
diskMap-scanProgress-retry = Zkusit znovu
diskMap-scanProgress-barLabel = Průběh skenování
diskMap-scanFailure = Nepodařilo se naskenovat „{ $path }“: { $error }
diskMap-fastScanDeclined = Neschváleno — stále se používá skenování složka po složce.
diskMap-truncated-withCoverage = Tomuto skenování došel čas: změřilo { $measured } z { $used } využitého místa ({ $percent } %). Co změřilo, je skutečné; zbytek se zobrazuje jako nenaskenovaný, nikoli jako prázdný.
diskMap-truncated-withoutCoverage = Tomuto skenování došel čas dřív, než stihlo projít celý disk. Vše, co skutečně změřilo, je skutečné, ale složky, ke kterým se nedostalo, se zobrazují jako nenaskenované, nikoli jako prázdné — neberte to jako úplný obraz toho, co využívá vaše místo.
diskMap-truncated-stoppedWithCoverage = Toto skenování jste zastavili: změřilo { $a } z { $b } využitého místa ({ $c } %). Co změřilo, je skutečné; zbytek se zobrazuje jako nenaskenovaný, nikoli jako prázdný.
diskMap-truncated-stoppedWithoutCoverage = Toto skenování jste předčasně zastavili. Co změřilo, je skutečné; složky, ke kterým se nedostalo, se zobrazují jako nenaskenované, nikoli jako prázdné — nepovažujte to za úplný obraz toho, co zabírá místo.
diskMap-truncated-rescanLink = Místo toho spustit rychlé skenování
diskMap-view-tree = Strom
diskMap-view-files = Soubory
diskMap-folderTable-empty = V této složce není nic k zobrazení.
diskMap-folderTable-rowLabel = Otevřít { $a }, { $b }
diskMap-folderTable-notScanned = Nenaskenováno
diskMap-folderTable-columns-folder = Složka
diskMap-folderTable-columns-size = Velikost
diskMap-folderTable-columns-items = Položky
diskMap-folderTable-columns-files = Soubory
diskMap-folderTable-columns-folders = Složky
diskMap-folderTable-columns-modified = Změněno
diskMap-extensionPanel-header = Podle typu souboru
diskMap-extensionPanel-typeCount = Typů: { $n }
diskMap-extensionPanel-noType = bez typu
diskMap-extensionPanel-footer = { $bytes }, souborů: { $count }
diskMap-extensionPanel-unopenedFolders = {" "}· { $bytes } ve složkách, které skenování neotevřelo
diskMap-largestFiles-empty = Skenování nenašlo žádné soubory k zobrazení.
diskMap-tooltip-notMeasured = { $bytes } nezměřeno
diskMap-tooltip-aggregated = Nejmenší položky v této složce, seskupené dohromady.
diskMap-tooltip-unscanned = Skenování se zastavilo, než se sem dostalo. Skutečná velikost není známa.
diskMap-rowActionsLabel = Akce pro { $a }
diskMap-cellOpenLabel = Otevřít { $name }
diskMap-contextMenu-openInExplorer = Otevřít v Průzkumníkovi
diskMap-contextMenu-copyPath = Kopírovat cestu
diskMap-contextMenu-moveToQuarantineMenu = Přesunout do karantény…
diskMap-toasts-moved = Přesunuto do karantény: { $name }
diskMap-toasts-restoreHint = Obnovte to z obrazovky Karanténa.
diskMap-toasts-pathCopied = Cesta zkopírována.
diskMap-toasts-copyFailed = Tuto cestu se nepodařilo zkopírovat.
diskMap-toasts-moveFailed = Toto se nepodařilo přesunout.
diskMap-removeModal-label = Přesunout do karantény
diskMap-removeModal-heading = Přesunout toto do karantény?
diskMap-removeModal-note = Přesune se, nesmaže se — kdykoli to obnovte z obrazovky Karanténa.
diskMap-removeModal-folder = Složka
diskMap-removeModal-file = Soubor
diskMap-removeModal-cancel = Zrušit
applications-loading = Načítání nainstalovaných programů…
applications-loadError = Programy se nepodařilo načíst: { $error }
applications-search-placeholder = Hledat aplikace…
applications-search-label = Hledat aplikace
applications-filters-all = Vše
applications-filters-unused = Nepoužívané
applications-filters-store = Obchod
applications-filters-extensions = Rozšíření
applications-filters-broken = Zbytky
applications-filters-storeCount = Obchod ({ $n })
applications-filters-extensionsCount = Rozšíření ({ $n })
applications-filters-brokenCount = Zbytky ({ $n })
applications-filters-chocolatey = Chocolatey
applications-filters-unregistered = Neregistrováno
applications-filters-windows = Windows
applications-filters-chocolateyCount = Chocolatey ({ $n })
applications-filters-unregisteredCount = Neregistrováno ({ $n })
applications-filters-windowsCount = Windows ({ $n })
applications-filters-unsigned = Nepodepsáno
applications-filters-unsignedCount = Nepodepsáno ({ $n })
applications-filters-otherUsers = Jiné účty
applications-filters-otherUsersCount = Jiné účty ({ $n })
applications-columns-application = Aplikace
applications-columns-size = Velikost
applications-columns-version = Verze
applications-columns-type = Typ
applications-columns-installed = Nainstalováno
applications-columns-new = Nové
applications-columns-company = Společnost
applications-columns-website = Web
applications-badges-broken = Zbytky
applications-badges-running = Spuštěno
applications-badges-store = Obchod
applications-badges-disabled = Vypnuto
applications-badges-unused = Nepoužívané
applications-selectRow = Vybrat { $name }
applications-selectAll = Vybrat vše zobrazené
applications-clearSelection = Zrušit výběr
applications-retry = Zkusit znovu
applications-reveal-button = Složka
applications-reveal-notFound = Nenalezeno
applications-reveal-ariaLabel = Otevřít složku pro { $name }
applications-viaBrowser = přes prohlížeč
applications-inWindows-button = Ve Windows
applications-inWindows-ariaLabel = Otevřít nastavení Windows — Windows neumožňuje odebrat { $name } odtud
applications-uninstall = Odinstalovat
applications-forceRemove = Vynutit odstranění
applications-openFolder = Otevřít složku
applications-copyUninstallCommand = Kopírovat příkaz odinstalace
applications-commandCopied = Příkaz odinstalace zkopírován.
applications-unusedDefinition = Označeno jako v poslední době nepoužívané. Prune si nevede vlastní historii spouštění, takže před odstraněním čehokoli z tohoto seznamu si to ověřte.
applications-copyFailed = Kopírování se nezdařilo.
applications-empty-plain = Nic neodpovídá.
applications-empty-noPrograms = Nepodařilo se najít žádné nainstalované programy. To je na skutečné instalaci Windows neobvyklé — zkuste to znovu.
applications-empty-withQuery = Hledání „{ $query }“ nic nenašlo.
applications-empty-withFilter = Nic neodpovídá ve filtru { $filterLabel }.
applications-empty-withQueryAndFilter = Hledání „{ $query }“ ve filtru { $filterLabel } nic nenašlo.
applications-empty-hiddenCount = Aktuálním filtrem skryto položek: { $count }.
applications-empty-clear = Vymazat hledání a filtry
applications-footer-selected = Vybráno: { $count }
applications-footer-unknownSizes = + { $count } neznámé velikosti
applications-footer-clear = Vymazat
applications-footer-uninstallCount =
    { $count ->
        [0] Odinstalovat { $count } programy
        [one] Odinstalovat { $count } program
        [few] Odinstalovat { $count } programy
       *[other] Odinstalovat { $count } programů
    }
applications-footer-installations = Instalace: { $count }
applications-footer-showingOf = Zobrazeno { $shown } z { $total }
applications-footer-newInDays = Nových za { $days } dní: { $count }
applications-footer-total = celkem
applications-batchReasons-orphaned = Jeho odinstalátor je poškozen — použijte místo toho Vynutit odstranění.
applications-batchReasons-extension = Rozšíření prohlížeče se odebírají přímo z prohlížeče.
applications-batchReasons-storeNoPackage = Tato aplikace z obchodu nemá název balíčku k odebrání.
applications-batchReasons-storeProtected = Windows označuje tuto aplikaci jako součást systému a neumožňuje její odebrání.
applications-batchReasons-storeUnknown = Windows neuvedl, zda lze tuto aplikaci odebrat, proto je vynechána z dávky.
applications-batchReasons-noCommand = Pro tento program není zaregistrován žádný příkaz odinstalace.
applications-batchReasons-chocolatey = Balíčky Chocolatey se odebírají po jednom, přes Chocolatey.
applications-batchReasons-unregistered = Neregistrované programy se odebírají po jednom, pomocí funkce Vynucené odinstalování.
applications-batchReasons-windows = Funkce a aktualizace Windows se mění po jedné, každá po vytvoření bodu obnovení.
applications-batchReasons-otherUser = Programy jiného účtu se odebírají po jednom, pomocí vynucené odinstalace.
applications-storeRemoveDialog-heading = Odebrat { $name }?
applications-storeRemoveDialog-body = Tímto se aplikace odebere z vašeho účtu, včetně jejího nastavení a uložených dat. Na rozdíl od všeho ostatního, co Prune odebírá, nejde do Karantény a nelze ji odtud obnovit — její obnovení znamená opětovnou instalaci z Microsoft Storu.
applications-storeRemoveDialog-cancel = Zrušit
applications-storeRemoveDialog-close = Zavřít
applications-storeRemoveDialog-removeApp = Odebrat aplikaci
applications-storeRemoveDialog-removing = Odebírání…
quarantine-title = Karanténa
quarantine-loading = Načítání karantény…
quarantine-loadError = Karanténu se nepodařilo načíst: { $error }
quarantine-summary-phrase =
    { $atLeast ->
        [true] { $count ->
            [one] { $count } dávka · uchováváno nejméně { $total }
            [few] { $count } dávky · uchováváno nejméně { $total }
           *[other] { $count } dávek · uchováváno nejméně { $total }
        }
       *[false] { $count ->
            [one] { $count } dávka · uchováváno { $total }
            [few] { $count } dávky · uchováváno { $total }
           *[other] { $count } dávek · uchováváno { $total }
        }
    }
quarantine-summary-withLimit =
    { $atLeast ->
        [true] { $count ->
            [one] { $count } dávka · uchováváno nejméně { $total } z { $max }
            [few] { $count } dávky · uchováváno nejméně { $total } z { $max }
           *[other] { $count } dávek · uchováváno nejméně { $total } z { $max }
        }
       *[false] { $count ->
            [one] { $count } dávka · uchováváno { $total } z { $max }
            [few] { $count } dávky · uchováváno { $total } z { $max }
           *[other] { $count } dávek · uchováváno { $total } z { $max }
        }
    }
quarantine-summary-unmeasuredSuffix = {" "}· nezměřeno: { $count }
quarantine-overCapWarning = Limit { $max } je překročen. Nejnovější záloha se nikdy neodstraňuje kvůli uvolnění místa, takže zůstává, dokud ji neobnovíte nebo neodstraníte.
quarantine-emptyButton = Vyprázdnit karanténu
quarantine-confirmEmptyPrompt = Trvale odstranit každou dávku?
quarantine-cancel = Zrušit
quarantine-confirm = Potvrdit
quarantine-emptying = Vyprazdňování…
quarantine-empty-heading = V karanténě nic není.
quarantine-empty-bodyBoth = Vše, co odinstalace nebo Důkladné čištění odstraní, skončí nejdřív tady. Zůstává to tu, dokud karanténu nevyprázdníte, takže omylem odebraný soubor lze vždy obnovit.
quarantine-empty-bodyDeepCleanOnly = Vše, co odstraní Důkladné čištění, sem nejprve doputuje — zůstává to tu, dokud to nevyprázdníte. Zbytky po odinstalaci jdou rovnou do Koše nebo se trvale smažou; změňte to v Nastavení → Odinstalace.
quarantine-empty-bodyUninstallOnly = Vše, co odstraní zbytky po odinstalaci, sem nejprve doputuje — zůstává to tu, dokud to nevyprázdníte. Důkladné čištění maže soubory ihned nebo je posílá do Koše; změňte to v Nastavení → Čištění.
quarantine-empty-bodyNeither = Právě teď sem nic nedoputuje. Důkladné čištění maže ihned a zbytky po odinstalaci jdou rovnou do Koše nebo se trvale smažou — pokud chcete odstranění, které lze vrátit zpět, nastavte některé z toho zpět na karanténu v Nastavení.
quarantine-deleteConfirmPrompt = Odstranit navždy?
quarantine-restore = Obnovit
quarantine-restoring = Obnovování…
quarantine-deletePermanently = Trvale odstranit
quarantine-deleteBatch = Odstranit dávku
quarantine-deleteAll = Odstranit vše ({ $n })
quarantine-restored = Obnoveno: { $name }.
quarantine-showAllFiles = Zobrazit všechny soubory ({ $n })
quarantine-showFewerFiles = Zobrazit méně souborů
quarantine-deleting = Odstraňování…
startup-title = Po spuštění
startup-subtitle = Co se spouští při přihlášení: klíče Run a složky Po spuštění, které Windows čte, seskupené podle umístění — to určuje, koho se položka týká a co je potřeba k jejímu odstranění. Položku, jejíž soubor chybí, po sobě nechal neopatrně odinstalovaný program a Windows se ji pokaždé znovu pokouší spustit.
startup-loading = Čtení položek Po spuštění…
startup-loadError = Položky Po spuštění se nepodařilo přečíst: { $error }
startup-empty-heading = Při přihlášení se nic nespouští.
startup-empty-body = Prune zkontroloval klíče Run a RunOnce v obou větvích registru a v obou složkách Po spuštění. Program, který se přidá později, se zde zobrazí.
startup-counts-total =
    { $n ->
        [0] { $n } položky
        [one] { $n } položka
        [few] { $n } položky
       *[other] { $n } položek
    }
startup-counts-enabled = Povoleno: { $n }
startup-counts-runningNow = Nyní spuštěno: { $n }
startup-counts-broken = Ukazuje na chybějící soubor: { $n }
startup-columns-name = Název položky Po spuštění
startup-columns-command = Cesta ke spuštění
startup-columns-description = Popis
startup-columns-publisher = Vydavatel
startup-columns-status = Stav
startup-switchAriaLabel = Spouštět { $name } při přihlášení
startup-copyPath = Kopírovat cestu
startup-pathCopied = Cesta zkopírována.
startup-copyFailed = Kopírování se nezdařilo.
startup-status-invalid = Neplatné
startup-status-running = Spuštěno
startup-status-notChecked = Nezkontrolováno
startup-status-off = Vypnuto
startup-status-notRunning = Nespuštěno
startup-groups-Startup_20_folder_7c_machine = Složka Po spuštění pro všechny uživatele
startup-groups-Startup_20_folder_7c_user = Složka Po spuštění pro aktuálního uživatele
startup-groups-Run_7c_user = Registr: HKCU Run
startup-groups-Run_7c_machine = Registr: HKLM Run
startup-groups-Run_20__28_32_2d_bit_29__7c_machine = Registr: HKLM Run (32bitový)
startup-groups-RunOnce_7c_user = Registr: HKCU RunOnce
startup-groups-RunOnce_7c_machine = Registr: HKLM RunOnce
startup-groups-RunOnce_20__28_32_2d_bit_29__7c_machine = Registr: HKLM RunOnce (32bitový)
startup-groups-Run_20__28_policy_29__7c_user = Registr: HKCU Policies\Explorer\Run
startup-groups-Run_20__28_policy_29__7c_machine = Registr: HKLM Policies\Explorer\Run
startup-groupEnabledOf = { $enabledCount } z { $total } povoleno
startup-groupAdminNote = Změna vyžaduje oprávnění správce
startup-footerNote = Vypnutí položky zaznamená rozhodnutí do StartupApproved, stejného místa, které čte a zapisuje vlastní nastavení Po spuštění systému Windows a Správce úloh. Nic se neodstraní: hodnota Run nebo zástupce zůstává přesně tam, kde je, takže změnu lze vrátit odsud nebo z kteréhokoli z nich.
startup-remove-button = Odstranit
startup-remove-removing = Odstraňuje se…
startup-remove-toast = Odstraněno: { $name }.
startup-footerNoteSystem = Naplánovaná úloha se vypíná přímo na úloze a služba se přepne na ruční spuštění, takže cokoli, co ji potřebuje, ji stále může spustit. Obojí se zapíná zpět stejným způsobem.
startup-removeInvalid-button = Odebrat neplatné ({ $n })
startup-removeInvalid-removing = Odebírání…
startup-removeInvalid-toast = Odebráno neplatných položek: { $n }.
startup-removeInvalid-batchName = Neplatné položky po spuštění
startup-search-placeholder = Filtrovat podle názvu, cesty nebo vydavatele
startup-search-noMatches = Výrazu „{ $query }“ neodpovídá žádná položka.
startup-menu-more = Další akce pro { $name }
startup-menu-run = Spustit nyní
startup-menu-end = Ukončit proces
startup-menu-openLocation = Otevřít umístění
startup-menu-openFolder = Otevřít nadřazenou složku
startup-menu-copyPath = Kopírovat cestu spuštění
startup-menu-remove = Odebrat
startup-menu-started = { $name } spuštěno.
startup-menu-ended = { $name } ukončeno.
startup-menu-failed = Nepodařilo se: { $error }
startup-add-button = Přidat položku…
startup-add-title = Přidat položku po spuštění
startup-add-name = Název
startup-add-command = Program
startup-add-commandHint = Program ke spuštění, za ním případné argumenty.
startup-add-browse = Procházet…
startup-add-scope = Spouštět pro
startup-add-user = Tento uživatel
startup-add-machine = Všichni uživatelé
startup-add-machineNote = Přidání pro všechny uživatele vyžaduje správce.
startup-add-kind = Spouští se
startup-add-run = Při každém přihlášení
startup-add-runOnce = Jen při příštím přihlášení
startup-add-folder = Zástupce ve složce Startup
startup-add-cancel = Zrušit
startup-add-confirm = Přidat položku
startup-add-adding = Přidávání…
startup-add-added = { $name } přidáno.
startup-export-button = Exportovat
startup-export-csv = Tabulka CSV
startup-export-html = Webová stránka
startup-export-txt = Prostý text
startup-export-title = Položky po spuštění
startup-export-location = Umístění
startup-removeDisabled-button = Odebrat vypnuté ({ $n })
startup-removeDisabled-removing = Odebírání…
startup-removeDisabled-toast = Odebráno vypnutých položek: { $n }.
startup-removeDisabled-batchName = Vypnuté položky po spuštění
duplicates-title = Duplicitní soubory
duplicates-subtitle = Soubory, které jsou bajt po bajtu identické, nejen stejně velké. Zvolte složku, do které skutečně ukládáte soubory — čtení celého disku kvůli porovnání se sebou samým trvá mnohem déle, než stojí za to, a najde většinou vlastní kopie souborů počítače.
duplicates-folderPlaceholder = Cesta ke složce, například { $a }
duplicates-stoppedNote = Zastaveno — nic nebylo porovnáno.
duplicates-recent-heading = Nedávné složky
duplicates-folderInputAriaLabel = Složka pro hledání duplicit
duplicates-stop = Zastavit
duplicates-findButton = Najít duplicity
duplicates-compareNote = Porovnává nejprve velikosti, pak vzorek, pak celý soubor — takže většina souborů se nikdy nečte.
duplicates-reading = Čtení { $folder }
duplicates-readingNote = Nejprve velikosti, pak 64KB vzorek všeho, co má stejnou velikost, pak celý obsah toho, co stále odpovídá.
duplicates-empty-heading = Zde nejsou žádné duplicitní soubory.
duplicates-empty-scanned = Porovnáno souborů: { $count }.
duplicates-empty-truncatedSuffix = {" "}Skenování bylo předčasně ukončeno, takže to není celá složka.
duplicates-summarySets =
    { $count ->
        [0] { $count } sady
        [one] { $count } sada
        [few] { $count } sady
       *[other] { $count } sad
    }
duplicates-recoverable = { $formatted } lze uvolnit
duplicates-keepOldest = Ponechat nejstarší
duplicates-keepNewest = Ponechat nejnovější
duplicates-clear = Vymazat
duplicates-truncatedWarning = Skenování bylo předčasně ukončeno, takže sad může být více než těchto.
duplicates-tags-keep = Ponechat
duplicates-tags-toQuarantine = Do karantény
duplicates-group-identicalCopies = Identických kopií: { $count } · po { $size }
duplicates-group-allTickedWarning = Každá kopie v této sadě je zaškrtnutá — odškrtněte jednu, abyste ji ponechali.
duplicates-footer-selected = Vybráno: { $count } · { $formatted }
duplicates-footer-moving = Přesouvání…
duplicates-footer-wouldLose = Sad, které by přišly o všechny kopie: { $count }
duplicates-footer-moveButton = Přesunout vybrané do karantény
duplicates-modal-label = Přesunout duplicity do karantény
duplicates-modal-heading = Přesunout kopie do karantény ({ $count })?
duplicates-modal-body = Přesunutím uvolníte { $a }, jakmile karanténu vyprázdníte. Každá sada si ponechá alespoň jednu kopii a nic se nemaže — cokoli můžete obnovit na obrazovce Karanténa.
duplicates-modal-cancel = Zrušit
duplicates-modal-confirmButton = Přesunout do karantény
duplicates-toasts-moved =
    { $count ->
        [one] Přesunuto { $count } kopie do karantény.
        [few] Přesunuto { $count } kopie do karantény.
       *[other] Přesunuto { $count } kopií do karantény.
    }
duplicates-toasts-restoreHint = Obnovte je z obrazovky Karanténa.
duplicates-toasts-failed = { $count } se nepodařilo přesunout.
duplicates-toasts-failedDetail = Mohou být otevřené nebo na jiném disku.
deepClean-title = Důkladné čištění
deepClean-subtitle = Každá mezipaměť, protokol, výpis a zbytek, které Prune umí najít, změřené na tomto počítači místo odhadu. Nic se rovnou nesmaže — vše, co Čištění odebere, jde nejprve do Karantény, odkud to lze vrátit zpět.
deepClean-subtitleDelete = Každá mezipaměť, protokol, výpis a zbytek, které Prune umí najít, změřené na tomto počítači místo odhadu. Čištění hned smaže to, co zaškrtnete, a uvolní místo. Nelze to vrátit zpět.
deepClean-scanLog-header = Výstup skenování
deepClean-scanLog-scanningAnnounce = Skenování { $total } umístění.
deepClean-scanLog-finishedAnnounce = Skenování dokončeno. Změřeno { $scanned } z { $total } umístění.
deepClean-scanLog-searching = Prohledávání profilu… zkontrolováno položek: { $items }
deepClean-scanLog-wiping = Zapisování nul… { $written } z { $total }
deepClean-scanLog-starting = Spouštění…
deepClean-scanLog-idle = Klikněte na Náhled a zjistěte, co lze vyčistit.
deepClean-emptyState = Zatím nic nenaskenováno.
deepClean-scanErrorPrefix = Skenování se nezdařilo: { $error }
deepClean-cleanErrorPrefix = Čištění se nezdařilo: { $error }
deepClean-cleanupComplete = Čištění dokončeno.
deepClean-cleanupStopped = Čištění zastaveno.
deepClean-resultFreed = Uvolněno { $formatted }
deepClean-resultMoved = Přesunuto do karantény: { $formatted }. Místo se uvolní, až karanténu vyprázdníte.
deepClean-resultRecycled = Přesunuto do koše: { $formatted }. Místo se uvolní, až koš vyprázdníte.
deepClean-openQuarantine = Otevřít karanténu
deepClean-resultWiped = Volné místo bylo přepsáno nulami ({ $size }) a vyplňovací soubor byl smazán. Žádné místo se neuvolnilo.
deepClean-resultWipeStopped = Zastaveno po zapsání nul ({ $size }) do volného místa. Vyplňovací soubor byl smazán.
deepClean-resultLockedSuffix =
    { $count ->
        [one] {" "}— přeskočeno { $count } uzamčený soubor
        [few] {" "}— přeskočeno { $count } uzamčené soubory
       *[other] {" "}— přeskočeno { $count } uzamčených souborů
    }
deepClean-needsAdminBanner =
    { $count ->
        [one] { $count } položka vyžaduje oprávnění správce k změření a vyčištění.
        [few] { $count } položky vyžadují oprávnění správce k změření a vyčištění.
       *[other] { $count } položek vyžaduje oprávnění správce k změření a vyčištění.
    }
deepClean-cleanAsAdmin = Vyčistit jako správce
deepClean-before-body = Prune měří každou kategorii na disku skutečně, místo aby ji odhadoval, což trvá zhruba půl minuty.
deepClean-before-scanning = Skenování…
deepClean-before-preview = Náhled
deepClean-hiddenNote = Skryto čističů: { $count }, protože software není nainstalován. Zobrazíte je v Nastavení › Čištění.
deepClean-footer-totalLabel = Celkový prostor k uvolnění:
deepClean-footer-notMeasuredYet = zatím nezměřeno
deepClean-footer-previewFirst = Nejdřív klikněte na Náhled, abyste viděli, co se uvolní.
deepClean-footer-unmeasuredSuffix = {" "}· nezměřeno: { $count }
deepClean-footer-modeQuarantine = Přesune do karantény.
deepClean-footer-modeRecycle = Přesune do koše.
deepClean-footer-modeDelete = Maže hned.
deepClean-footer-selectEverything = Vybrat vše
deepClean-footer-clear = Vymazat
deepClean-footer-selectedCount = Vybráno: { $count }
deepClean-confirm-prompt =
    { $sizeKnown ->
        [true] { $count ->
            [one] Přesunout { $count } položku ({ $formatted }) do karantény?
            [few] Přesunout { $count } položky ({ $formatted }) do karantény?
           *[other] Přesunout { $count } položek ({ $formatted }) do karantény?
        }
       *[false] { $count ->
            [one] Přesunout { $count } položku (velikost nezměřena) do karantény?
            [few] Přesunout { $count } položky (velikost nezměřena) do karantény?
           *[other] Přesunout { $count } položek (velikost nezměřena) do karantény?
        }
    }
deepClean-confirm-cancel = Zrušit
deepClean-confirm-confirmButton = Přesunout do karantény
deepClean-confirm-promptDelete =
    { $sizeKnown ->
        [true] { $count ->
            [one] Smazat { $count } položku ({ $formatted })? Nelze to vrátit zpět.
            [few] Smazat { $count } položky ({ $formatted })? Nelze to vrátit zpět.
           *[other] Smazat { $count } položek ({ $formatted })? Nelze to vrátit zpět.
        }
       *[false] { $count ->
            [one] Smazat { $count } položku (velikost nezměřena)? Nelze to vrátit zpět.
            [few] Smazat { $count } položky (velikost nezměřena)? Nelze to vrátit zpět.
           *[other] Smazat { $count } položek (velikost nezměřena)? Nelze to vrátit zpět.
        }
    }
deepClean-confirm-deleteButton = Smazat
deepClean-confirm-promptRecycle =
    { $sizeKnown ->
        [true] { $count ->
            [one] Přesunout { $count } položku ({ $formatted }) do koše?
            [few] Přesunout { $count } položky ({ $formatted }) do koše?
           *[other] Přesunout { $count } položek ({ $formatted }) do koše?
        }
       *[false] { $count ->
            [one] Přesunout { $count } položku (velikost nezměřena) do koše?
            [few] Přesunout { $count } položky (velikost nezměřena) do koše?
           *[other] Přesunout { $count } položek (velikost nezměřena) do koše?
        }
    }
deepClean-confirm-recycleButton = Přesunout do koše
deepClean-confirm-wipeNote = Zahrnuje přepsání volného místa na disku, které může trvat hodiny.
deepClean-confirm-cleaning = Čištění…
deepClean-wipe-title = Přepsat volné místo na disku
deepClean-wipe-body = Přepíše volné místo na disku nulami a poté smaže vyplňovací soubor, takže dříve smazané soubory nelze obnovit. Neuvolní žádné místo.
deepClean-wipe-ssdWarning = Na SSD s TRIM to nemá žádný užitek a zvyšuje opotřebení zápisem. Použijte to na pevném disku nebo když víte, že to potřebujete.
deepClean-wipe-driveLine = Jednotka: { $drive }
deepClean-wipe-writeLine = Zapíše se přibližně { $size }.
deepClean-wipe-timeLine = Zhruba { $duration } podle jednosekundového testu zápisu ({ $speed }). S plněním se disk zpomaluje, takže to může trvat déle.
deepClean-wipe-duration =
    { $hours ->
        [0] { $minutes } min
       *[other] { $hours } h { $minutes } min
    }
deepClean-wipe-reserveLine = Vždy zůstane volných { $size }, aby Windows fungoval dál.
deepClean-wipe-stopNote = Zastavit to ukončí okamžitě a smaže vyplňovací soubor.
deepClean-wipe-measuring = Měření jednotky…
deepClean-wipe-estimateFailed = Jednotku se nepodařilo změřit: { $error }
deepClean-wipe-cancel = Zrušit
deepClean-wipe-confirm = Přidat k tomuto čištění
deepClean-stop = Zastavit
deepClean-rescan = Znovu skenovat
deepClean-clean = Vyčistit
deepClean-tree-selectCategoryAriaLabel = Vybrat vše v kategorii { $category }
deepClean-tree-atLeast = nejméně { $size }
deepClean-tree-longRunning = Trvá dlouho
deepClean-tree-losesData = Ztráta dat
deepClean-tree-needsAdmin = vyžaduje správce
deepClean-tree-notInstalled = není nainstalováno
deepClean-tree-filterPlaceholder = Filtrovat čističe…
deepClean-tree-filterNone = Tomuto filtru neodpovídá žádný čistič.
deepClean-tree-selectedOfTotal = Vybráno { $n } z { $total }
deepClean-warning-title = Povolit { $label }
deepClean-warning-remember = Zapamatovat mou volbu pro { $label }
deepClean-warning-fallbackBody = Tato možnost odstraní data, která si možná chcete ponechat.
deepClean-warning-cancel = Zrušit
deepClean-warning-enableAnyway = Přesto povolit
deepClean-log-scan-partial = { $size }, částečně
deepClean-log-scan-nothingToMeasure = není co měřit
deepClean-log-scan-needsAdmin = vyžaduje správce
deepClean-log-scan-notInstalled = není nainstalováno
deepClean-log-scan-empty = prázdné
deepClean-log-execute-delete = Odstranit { $name }
deepClean-log-execute-wipe = Přepsat { $name }
deepClean-log-execute-wiped = zapsáno { $size }
deepClean-log-execute-wipeStopped = zastaveno po { $size }
deepClean-log-execute-quarantine = Odeslat { $name } do karantény
deepClean-log-execute-recycle = Odeslat { $name } do koše
deepClean-log-execute-clear = Vymazat { $name }
deepClean-log-execute-compact = Zhutnit { $name }
deepClean-log-execute-trim = Oříznout { $name }
deepClean-log-execute-registryEntries = Položky registru: { $n }
deepClean-log-execute-alreadyAbsent = již neexistuje
deepClean-log-execute-skipped = Přeskočeno: { $n }
deepClean-log-execute-alreadyEmpty = již prázdné
deepClean-log-execute-locked = Uzamčeno: { $n }
deepClean-log-execute-lockedAfterSize = { $size }, uzamčeno: { $n }
deepClean-locked-message =
    { $count ->
        [one] Přeskočeno: { $count } uzamčený soubor.
        [few] Přeskočeno: { $count } uzamčené soubory.
       *[other] Přeskočeno: { $count } uzamčených souborů.
    }
deepClean-locked-detail = Zavřete aplikace, které je používají, a vyčistěte znovu.
leftoverReview-groups-files = Soubory a složky
leftoverReview-groups-registryKeys = Klíče registru
leftoverReview-groups-scheduledTasks = Naplánované úlohy
leftoverReview-notRemoved = nalezeno, neodstraněno
leftoverReview-checkFailed = Nepodařilo se zkontrolovat { $label }.
leftoverReview-itemNote-valueOnly = Pouze hodnota „{ $valueName }“ — klíč, ve kterém se nachází, je sdílený a zůstává
leftoverReview-itemNote-uninstallEntry = Položka „Přidat nebo odebrat programy“
leftoverReview-destinations-quarantine-text = Vybrané položky přejdou do karantény, kde je můžete obnovit.
leftoverReview-destinations-quarantine-button = Odstranit vybrané
leftoverReview-destinations-recycle-text = Vybrané soubory přejdou do koše. Klíče registru se před odstraněním zálohují.
leftoverReview-destinations-recycle-button = Odstranit vybrané
leftoverReview-destinations-permanent-text = Vybrané soubory budou trvale smazány a nelze je obnovit. Klíče registru se před odstraněním zálohují.
leftoverReview-destinations-permanent-button = Smazat trvale
leftoverReview-clean = Nebyly nalezeny žádné zbytky — čistá odinstalace.
leftoverReview-done = Hotovo
leftoverReview-foundWarning = Zbytky, které nativní odinstalátor přehlédl: { $count }. Před odstraněním je zkontrolujte.
leftoverReview-excludedNote = Vynecháno složek nacházejících se ve vašich výjimkách: { $count }.
leftoverReview-registryExcludedNote = Klíče registru vynechané, protože jsou ve vašich vyloučeních: { $count }.
leftoverReview-itemsSelected = vybraných položek
leftoverReview-reclaimable = lze uvolnit
leftoverReview-skip = Přeskočit
leftoverReview-selectAll = Vybrat vše
leftoverReview-clearAll = Zrušit výběr
leftoverReview-noneSelectedHint = Zaškrtněte alespoň jednu položku výše, nebo klikněte na Přeskočit.
uninstallModal-titleForce = Vynutit odstranění { $name }
uninstallModal-titleNormal = Odinstalovat { $name }
uninstallModal-close = Zavřít
uninstallModal-stillWaiting = Stále čekáme na odinstalátor. Toto okno můžete zavřít; odinstalátor běží dál a Prune nebude hledat zbytky.
uninstallModal-runningWarning = Program { $name } je právě spuštěný. Nejprve jej zavřete — odinstalátor obvykle selže u spuštěného programu a může zanechat soubory, které příští spuštění znovu vytvoří.
uninstallModal-orphanedWarning = { $reason } Windows ho bude nadále zobrazovat, dokud nebude položka odstraněna.
uninstallModal-stillInstalledWarning = Prune spustil odinstalační program { $name }, ale program je stále nainstalovaný.
uninstallModal-doneStats-folders = složky
uninstallModal-doneStats-files = soubory
uninstallModal-doneStats-registryKeys = klíče registru
uninstallModal-doneStats-registryValues = hodnoty registru
uninstallModal-brokenIntro = Prune vyhledá soubory a klíče registru odpovídající tomuto názvu, včetně jeho položky „Přidat nebo odebrat programy“, a před odstraněním čehokoli vám vše ukáže.
uninstallModal-searchForLabel = Hledat
uninstallModal-searchHint = Převzato z „{ $name }“ bez verze — instalátory pojmenovávají složky podle produktu, ne podle vydání. Upravte to, pokud výsledky vypadají špatně.
uninstallModal-scanFailed = Skenování selhalo: { $error }
uninstallModal-searchButton = Hledat zbytky
uninstallModal-normalIntro = Toto spustí vlastní odinstalátor { $name } a poté naskenuje, co po sobě zanechal.
uninstallModal-uninstallFailed = Odinstalace selhala: { $error }
uninstallModal-startButton = Spustit odinstalaci
uninstallModal-noWorkingUninstaller = Žádný funkční odinstalátor — místo toho se hledá podle názvu
uninstallModal-noUninstallCommand = Není zaregistrován žádný příkaz odinstalace
uninstallModal-progress-runningNative = Spouští se nativní odinstalátor
uninstallModal-progress-backingUpRegistry = Zálohuje se registr
uninstallModal-progress-creatingRestorePoint = Vytváří se bod obnovení
uninstallModal-progress-searchingLeftovers = Hledají se zbytky
uninstallModal-progress-scanningLeftovers = Skenují se zbytky
uninstallModal-progress-checkingCommand = Kontrola souborového systému, registru a naplánovaných úloh…
uninstallModal-removing-quarantine-title = Přesouvá se do karantény
uninstallModal-removing-quarantine-command = Nic se nemaže — každou položku lze obnovit
uninstallModal-removing-recycle-title = Odesílá se do koše
uninstallModal-removing-recycle-command = V případě potřeby je obnovte z koše
uninstallModal-removing-permanent-title = Trvale se maže
uninstallModal-removing-permanent-command = Toto nelze obnovit
uninstallModal-noScan = Odinstalátor { $name } dokončil svou práci. Skenování zbytků je v Nastavení vypnuté, takže se nic dalšího nehledalo.
uninstallModal-readyToScan-body = Pokud odinstalátor programu { $name } ještě dokončuje práci, nechte ho nejdřív skončit. Pak kliknutím na Skenovat zbytky vyhledejte, co po sobě zanechal.
uninstallModal-readyToScan-scanButton = Skenovat zbytky
uninstallModal-removalFailed = Odstranění selhalo: { $error }
uninstallModal-done = Hotovo
uninstallModal-summary-item =
    { $n ->
        [one] { $n } položka
        [few] { $n } položky
       *[other] { $n } položek
    }
uninstallModal-failedFilesHeading =
    { $n ->
        [one] Nepodařilo se odstranit { $n } položku:
        [few] Nepodařilo se odstranit { $n } položky:
       *[other] Nepodařilo se odstranit { $n } položek:
    }
uninstallModal-failedRegistryKeysHeading =
    { $n ->
        [0] Nepodařilo se odstranit { $n } klíče registru
        [one] Nepodařilo se odstranit { $n } klíč registru
        [few] Nepodařilo se odstranit { $n } klíče registru
       *[other] Nepodařilo se odstranit { $n } klíčů registru
    }
uninstallModal-failedRegistryKeysNote = ty obvykle vyžadují, aby Prune běžel jako správce:
uninstallModal-noRestorePoint = Nebyl vytvořen žádný bod obnovení systému ({ $reason }).
uninstallModal-quarantineStillWorks = Obnovení z karantény stále funguje.
uninstallModal-autoRemoveLeftovers = Automaticky odstranit vše, co skenování najde, bez předchozí kontroly
batchUninstallModal-title =
    { $n ->
        [0] Odinstalovat { $n } programy
        [one] Odinstalovat { $n } program
        [few] Odinstalovat { $n } programy
       *[other] Odinstalovat { $n } programů
    }
batchUninstallModal-historyLabel = Dávková odinstalace, programů: { $n }
batchUninstallModal-close = Zavřít
batchUninstallModal-cancel = Zrušit
batchUninstallModal-stillWaiting =
    { $more ->
        [true] Stále čekáme na tento odinstalátor. Jeho vlastní okno může být za Prune. Zvolte „Zastavit po tomto“ a zbylé programy se po jeho dokončení přeskočí.
       *[false] Stále čekáme na tento odinstalátor. Jeho vlastní okno může být za Prune.
    }
batchUninstallModal-stopAfterThis = Zastavit po tomto
batchUninstallModal-stopping = Zastaví se po tomto…
batchUninstallModal-statusSkipped = přeskočeno
batchUninstallModal-stoppedNote = Zastaveno předčasně. Nespuštěno: { $n }.
batchUninstallModal-registryOnlyIntro = Každá aplikace se postupně odstraní přes Windows a poté neprobíhá žádné skenování zbytků: Windows odstraní vlastní data aplikace spolu s ní.
batchUninstallModal-mixedIntro =
    { $hasStore ->
        [true] Vlastní odinstalátor každého programu se spustí postupně, poté Prune naskenuje, co po sobě zanechaly, a před odstraněním čehokoli vám vše ukáže. Aplikace ze Store se místo toho odstraňují přes Windows, bez následného skenování zbytků.
       *[false] Vlastní odinstalátor každého programu se spustí postupně, poté Prune naskenuje, co po sobě zanechaly, a před odstraněním čehokoli vám vše ukáže.
    }
batchUninstallModal-oneAtATime = Postupně po jedné, protože Windows umožňuje jen jednu instalaci nebo odinstalaci najednou. Některé odinstalátory zobrazí vlastní okna a budou vám klást otázky.
batchUninstallModal-storeWarning =
    { $count ->
        [one] Aplikaci ze Store v této dávce nelze obnovit z karantény: po odstranění zmizí aplikace i její uložená data a získat ji zpět znamená přeinstalovat ji ze Store.
       *[other] Aplikace ze Store v této dávce ({ $count }) nelze obnovit z karantény: po odstranění zmizí aplikace i její uložená data a získat je zpět znamená přeinstalovat je ze Store.
    }
batchUninstallModal-runsBefore = spustí se před { $name }
batchUninstallModal-reported = { $bytes } podle programu
batchUninstallModal-unknownSizeSuffix = , { $n } neznámé velikosti
batchUninstallModal-startButton = Spustit odinstalaci
batchUninstallModal-status-waiting = čeká
batchUninstallModal-status-uninstalling = odinstalovává se…
batchUninstallModal-status-removed = odinstalováno
batchUninstallModal-status-failed = selhalo
batchUninstallModal-removingLine-quarantine = Zbytky se přesouvají do karantény…
batchUninstallModal-removingLine-recycle = Zbytky se odesílají do koše…
batchUninstallModal-removingLine-permanent = Zbytky se trvale mažou…
batchUninstallModal-scanningLine = Skenují se zbytky…
batchUninstallModal-readyToScan-body = Odinstalátory, které dokončily práci: { $n }. Některé, zejména herní launchery, mažou soubory na pozadí i po zavření vlastního okna. Pokud si nejste jistí, chvíli počkejte a pak kliknutím na Skenovat zbytky zkontrolujte, jestli něco nezůstalo.
batchUninstallModal-readyToScan-scanButton = Skenovat zbytky
batchUninstallModal-uninstalledOf = Odinstalováno { $removed } z { $total }.
batchUninstallModal-failedHeading = Nepodařilo se odinstalovat programů: { $n }. Zůstaly nedotčené:
batchUninstallModal-removeLeftoversFailed = Nepodařilo se odstranit zbytky: { $error }
batchUninstallModal-noScanSettingsOff = Skenování zbytků je v Nastavení vypnuté, takže se nic nehledalo.
batchUninstallModal-noScanStore = Po aplikaci ze Store neprobíhá žádné skenování zbytků: Windows odstraní vlastní data aplikace spolu s ní.
batchUninstallModal-done = Hotovo
batchUninstallModal-summary-recycle = Odinstalováno { $programs } a odesláno { $items } do koše, uvolněno { $freed }.
batchUninstallModal-summary-permanent = Odinstalováno { $programs } a trvale smazáno { $items }, uvolněno { $freed }.
batchUninstallModal-summary-quarantine = Odinstalováno { $programs } a přesunuto { $items } do karantény, uvolněno { $freed }.
batchUninstallModal-summary-programs =
    { $n ->
        [0] { $n } programy
        [one] { $n } program
        [few] { $n } programy
       *[other] { $n } programů
    }
batchUninstallModal-summary-items =
    { $n ->
        [0] { $n } zbytky
        [one] { $n } zbytek
        [few] { $n } zbytky
       *[other] { $n } zbytků
    }
batchUninstallModal-noRestorePoint = Nebyl vytvořen žádný bod obnovení systému ({ $reason }).
batchUninstallModal-restorePointFallback = není k dispozici
batchUninstallModal-quarantineNote = Vše výše je stále v karanténě a lze to vrátit zpět.
batchUninstallModal-failedRegistryKeys =
    { $n ->
        [0] Nepodařilo se odstranit { $n } klíče registru — ty obvykle vyžadují, aby Prune běžel jako správce.
        [one] Nepodařilo se odstranit { $n } klíč registru — ty obvykle vyžadují, aby Prune běžel jako správce.
        [few] Nepodařilo se odstranit { $n } klíče registru — ty obvykle vyžadují, aby Prune běžel jako správce.
       *[other] Nepodařilo se odstranit { $n } klíčů registru — ty obvykle vyžadují, aby Prune běžel jako správce.
    }
bugReport-title = Nahlásit chybu
bugReport-intro = Otevře na GitHubu předvyplněné hlášení. Prune sám nic neodesílá a všechno uvidíte dřív, než to kam odejde.
bugReport-summaryLabel = Shrnutí (volitelné)
bugReport-detailsLabel = Co se pokazilo?
bugReport-detailsPlaceholder = Co jste dělali, co jste očekávali a co se stalo místo toho.
bugReport-includedHeading = Co bude zahrnuto
bugReport-includedText = Text, který sem napíšete
bugReport-includedVersion = Verze Prune
bugReport-includedWindows = Verze Windows
bugReport-includedArch = Architektura
bugReport-includedProgramsFound = Nalezené nainstalované programy: { $count }
bugReport-includedNothingElse = Nic dalšího se neshromažďuje: žádné cesty k souborům, žádné uživatelské jméno — jen počet nainstalovaných programů, jakmile je známý.
bugReport-publicNote = Hlášení na GitHubu jsou veřejná, takže nevkládejte nic soukromého. K odeslání potřebujete bezplatný účet GitHub.
bugReport-cancel = Zrušit
bugReport-open = Otevřít na GitHubu
bugReport-opening = Otevírání…
bugReport-opened = Hlášení by se teď mělo otevřít v prohlížeči na GitHubu. Pro odeslání ho tam zveřejněte. Pokud se nic neotevřelo, hlášení zkopírujte a vložte do nového hlášení na GitHubu.
bugReport-close = Zavřít
bugReport-failed = Hlášení se nepodařilo otevřít
bugReport-copy = Kopírovat hlášení
bugReport-copied = Zkopírováno
bugReport-discardPrompt = Zahodit toto hlášení?
bugReport-keepWriting = Psát dál
bugReport-discard = Zahodit
shortcutsModal-title = Klávesové zkratky
shortcutsModal-close = Zavřít
shortcutsModal-or = nebo
shortcutsModal-footer = Zkratka se ignoruje, když píšete do pole, takže Ctrl+F dál funguje v poli vyhledávání, ve kterém už jste.
shortcutsModal-actions-focusSearch = Zaměřit vyhledávací pole
shortcutsModal-actions-openSettings = Otevřít Nastavení
shortcutsModal-actions-showThisList = Zobrazit tento seznam
shortcutsModal-actions-closeDialog = Zavřít dialogové okno
shortcutsModal-actions-moveBetweenControls = Pohybovat se mezi ovládacími prvky; uvnitř dialogového okna zůstává zaměření v něm
shortcutsModal-actions-zoomInOut = Zvětšit nebo zmenšit text
shortcutsModal-actions-zoomReset = Obnovit velikost textu
shortcutsModal-actions-goToScreen = Přejít na obrazovku (v pořadí postranního panelu)
themeToggle-optionSystem = Systém
themeToggle-optionLight = Světlý
themeToggle-optionDark = Tmavý
toastHost-dismiss = Zavřít oznámení
updateButton-restartToUpdate = Restartovat a aktualizovat na Prune { $version }
updateButton-updateTo = Aktualizovat na Prune { $version }
updateButton-downloadProgress = Průběh stahování
updateButton-restarting = Restartuje se…
updateButton-restartToUpdateShort = Restartovat a aktualizovat na { $version }
updateButton-updateToShort = Aktualizovat na { $version }
updateButton-couldNotUpdate = Nepodařilo se aktualizovat na { $version }
updateButton-openDownloadPage = Otevřít stránku ke stažení
updateButton-tryAgain = Zkusit znovu
updateScreen-youHave = Máte verzi { $version }
updateScreen-now = Aktualizovat nyní
updateScreen-later = Později
updateScreen-closes = Prune se sám zavře a znovu otevře.
updateScreen-downloading = Stahuje se Prune { $version }
updateScreen-keepUsing = Během stahování můžete Prune dál používat.
app-installedApplications = Aplikace
app-applicationsSummary = Nainstalované aplikace: { $count } · { $size }
app-applicationsSummaryFiltered = Zobrazeno { $shown } z { $total } · { $size }
app-removeStoreApp = Odebrat { $name }
diskMapV3-large-tooLarge = Jednotka obsahuje více souborů, než kolik Prune dokáže zpracovat v jednom skenování. Použijte „{ $a }“ a skenujte ji složku po složce, nebo v Nastavení vyloučte velké složky.
diskMapV3-large-foldedNote = Každá složka uvádí svých { $a } největších souborů; ostatních { $b } souborů je sečteno do jednoho řádku na složku. Do všech součtů a přehledů podle typu souboru se stále počítají.
diskMapV3-large-foldedFloorNote = Tato jednotka má tolik souborů, že se jednotlivě uvádějí jen soubory o velikosti { $b } a větší; ostatních { $a } souborů je sečteno do jednoho řádku na složku. Do všech součtů a přehledů podle typu souboru se stále počítají.
diskMapV3-drives-label = Disky
diskMapV3-drives-system = Systémový
diskMapV3-drives-removable = Vyměnitelný
diskMapV3-drives-usage = Využito { $a } z { $b }
diskMapV3-drives-scanned = Naskenováno
diskMapV3-drives-alsoScan = Skenovat také tyto disky
diskMapV3-drives-alsoScanNote = Disky skenované společně sdílejí jedno potvrzení správce.
diskMapV3-drives-notNtfs = Rychle skenovat lze pouze disky NTFS.
diskMapV3-drives-failed = Disk { $a } se nepodařilo naskenovat: { $b }
diskMapV3-elevation-runningAsAdmin = Prune běží jako správce, takže toto skenování začne bez potvrzení.
diskMapV3-elevation-why = Windows dovoluje přímo číst index souborů disku jen správcům, a právě to dělá toto skenování rychlým.
diskMapV3-elevation-restartHint = Jednou restartujte Prune jako správce a další rychlá skenování už potvrzení nebudou potřebovat.
diskMapV3-elevation-restartButton = Restartovat Prune jako správce
diskMapV3-elevation-restarting = Restartuje se…
diskMapV3-elevation-restartDeclined = Nepotvrzeno — Prune běží dál jako dřív.
diskMapV3-elevation-restartFailed = Restart jako správce se nezdařil: { $a }
diskMapV3-columns-allocated = Přidělené
diskMapV3-columns-name = Název
diskMapV3-totals-line = { $a } započítáno · { $b } na disku · { $c } využito na svazku
diskMapV3-totals-lineNoVolume = { $a } započítáno · { $b } na disku
diskMapV3-totals-hardLinkNote = { $a } souborů s více názvy se počítá jen jednou.
diskMapV3-filesView-sortBy = Seřadit podle
diskMapV3-search-label = Hledat názvy
diskMapV3-search-placeholder = Text, * ? nebo /regex/
diskMapV3-search-clear = Vymazat hledání
diskMapV3-search-invalid = Tento vzor není platný.
diskMapV3-search-noMatches = Nic zde neodpovídá výrazu "{ $a }".
diskMapV3-export-csv = Exportovat CSV
diskMapV3-export-png = Uložit mapu jako PNG
diskMapV3-export-failed = Export se nezdařil: { $a }
diskMapV3-export-done = Exportováno: { $a }
diskMapV3-menu-properties = Vlastnosti
diskMapV3-menu-exclude = Vyloučit tuto složku
diskMapV3-props-path = Cesta
diskMapV3-props-type = Typ
diskMapV3-props-close = Zavřít
diskMapV3-toasts-excluded = { $a } budou budoucí skeny přeskakovat.
diskMapV3-toasts-alreadyExcluded = { $a } už je vyloučeno.
diskMapV3-toasts-excludeFailed = Toto vyloučení se nepodařilo uložit.
diskMapV3-saved-title = Uložená skenování
diskMapV3-saved-nameField = Název tohoto skenování
diskMapV3-saved-save = Uložit aktuální skenování
diskMapV3-saved-saving = Ukládá se…
diskMapV3-saved-saved = Skenování "{ $a }" bylo uloženo.
diskMapV3-saved-nothingToSave = Nejprve naskenujte disk, pak ho zde můžete uložit.
diskMapV3-saved-empty = Zatím žádná uložená skenování.
diskMapV3-saved-load = Otevřít
diskMapV3-saved-delete = Odstranit
diskMapV3-saved-deleteConfirm = Odstranit "{ $a }" natrvalo?
diskMapV3-saved-selectForCompare = Vybrat { $a } k porovnání
diskMapV3-saved-compare = Porovnat vybrané
diskMapV3-saved-pickTwo = Vyberte dvě skenování k porovnání.
diskMapV3-saved-partial = Částečné
diskMapV3-saved-viewing = Prohlížíte uložené skenování "{ $a }" z { $b }. Nejde o aktuální stav disku.
diskMapV3-saved-closeView = Zpět k aktuálnímu skenování
diskMapV3-saved-failed = Uložená skenování: { $a }
diskMapV3-compare-title = Od "{ $a }" k "{ $b }"
diskMapV3-compare-total = Celková změna: { $a }
diskMapV3-compare-grew = Nejvíce vzrostlo
diskMapV3-compare-shrank = Nejvíce kleslo
diskMapV3-compare-added = Nové složky
diskMapV3-compare-removed = Odstraněné složky
diskMapV3-compare-none = V této skupině nic není.
diskMapV3-compare-back = Zpět na seznam
diskMapV3-compare-loading = Porovnává se…
diskMapV3-crawl-note = Čte každou složku postupně. Celý disk chvíli trvá: výsledky se objevují průběžně a kdykoli můžete skenování zastavit a ponechat si, co se přečetlo.
diskMapV3-crawl-limit = Nevyžaduje oprávnění. Celý disk trvá mnohem déle než rychlé skenování, ale výsledky vidíte průběžně a můžete kdykoli zastavit.
diskMapV3-crawl-partialNote = Zobrazuje se, co se zatím přečetlo. Velikosti rostou, dokud skenování neskončí.
deepCleanV3-cache-lastMeasured = Naposledy změřeno: { $a }
deepCleanV3-cache-usingLastScan = Zobrazeno poslední skenování. Skenujte znovu, abyste změřili aktuální stav.
deepCleanV3-cache-confirmNote = Velikosti pocházejí z posledního skenování. Každá položka se při čištění znovu zkontroluje.
deepCleanV3-cache-filesNeedRescan = Seznam největších souborů vyžaduje nové skenování.
deepCleanV3-cache-cleanedRescan = Vyčištěno — skenujte znovu pro změření
deepCleanV3-overwrite-title = Přepsat soubory před smazáním
deepCleanV3-overwrite-description = Když Prune něco smaže natrvalo (Smazat hned, nebo Trvale odstranit po odinstalaci), nejprve přepíše obsah souboru. Je to pomalejší a nelze se na to spolehnout u SSD, souborových systémů s kopírováním při zápisu nebo žurnálováním ani ve složkách, které se synchronizují nebo zálohují. Netýká se karantény ani koše.
deepCleanV3-overwrite-passes = Počet přepisů
deepCleanV3-overwrite-pass1 = 1 přepis (nuly)
deepCleanV3-overwrite-pass3 = 3 přepisy (náhodná data)
deepCleanV3-shred-open = Skartovat soubory…
deepCleanV3-shred-title = Skartovat soubory a složky
deepCleanV3-shred-intro = Vyberte soubory nebo složky, které se mají přepsat a smazat. Skartované položky nelze obnovit a obcházejí karanténu i koš.
deepCleanV3-shred-chooseFiles = Vybrat soubory…
deepCleanV3-shred-chooseFolders = Vybrat složky…
deepCleanV3-shred-dropHint = Nebo sem přetáhněte soubory a složky
deepCleanV3-shred-typeLabel = Cesty, jedna na řádek
deepCleanV3-shred-add = Přidat do seznamu
deepCleanV3-shred-remove = Odebrat { $a } ze seznamu
deepCleanV3-shred-empty = Zatím nic nevybráno.
deepCleanV3-shred-continue = Pokračovat
deepCleanV3-shred-ssdNote = Přepisování není spolehlivé u SSD, souborových systémů s kopírováním při zápisu nebo žurnálováním ani ve složkách, které se synchronizují nebo zálohují.
deepCleanV3-shred-confirmTitle = Trvale to skartovat?
deepCleanV3-shred-confirmBody = Soubory ke skartování: { $a } ({ $b }). Jejich obsah nelze obnovit a nic se nepřesune do karantény ani do koše.
deepCleanV3-shred-truncated = Souborů je tolik, že se počítání předčasně zastavilo. Skutečný počet je vyšší.
deepCleanV3-shred-refusedHeading = Ponecháno, protože jsou chráněné: { $a }
deepCleanV3-shred-confirmButton = Trvale skartovat
deepCleanV3-shred-running = Skartuje se…
deepCleanV3-shred-progress = Skartované soubory: { $a } ({ $b })
deepCleanV3-shred-resultDone = Hotovo. Skartované soubory: { $a } ({ $b }).
deepCleanV3-shred-resultStopped = Zastaveno. Skartované soubory: { $a } ({ $b }).
deepCleanV3-shred-failedHeading = Nelze skartovat: { $a }
deepCleanV3-shred-done = Hotovo
deepCleanV3-shred-error = Skartování se nezdařilo: { $a }
deepCleanV3-wipe-body = Přepíše volné místo na zvolené jednotce a poté smaže vyplňovací soubor, takže dříve smazané soubory nelze obnovit. Neuvolní žádné místo.
deepCleanV3-wipe-driveLabel = Jednotka k vymazání
deepCleanV3-wipe-driveOption = { $a } · { $b } volných z { $c }
deepCleanV3-wipe-progressPass = Přepis { $a } z { $b }: zapisování náhodných dat… { $c } z { $d }
deepCleanV3-wipe-resultRandom = Volné místo bylo přepsáno náhodnými daty ({ $a }) ve { $b } přepisech a vyplňovací soubor byl smazán. Žádné místo se neuvolnilo.
deepCleanV3-wipe-resultRandomStopped = Zastaveno po zapsání náhodných dat ({ $a }) do volného místa. Vyplňovací soubor byl smazán.
deepCleanV3-locked-scheduled = Uzamčené soubory, které se odstraní při příštím restartu: { $a }.
deepCleanV3-locked-needsAdmin = Některé uzamčené soubory se nepodařilo naplánovat k odstranění při restartu, protože to vyžaduje práva správce.
deepCleanV3-protected-banner =
    { $a ->
        [one] { $a } položka je chráněna systémem Windows a nelze změřit ani vyčistit, a to ani se správcovskými oprávněními.
        [few] { $a } položky jsou chráněny systémem Windows a nelze změřit ani vyčistit, a to ani se správcovskými oprávněními.
       *[other] { $a } položek je chráněno systémem Windows a nelze změřit ani vyčistit, a to ani se správcovskými oprávněními.
    }
deepCleanV3-protected-item = chráněno
deepCleanV3-files-show = Zobrazit soubory v { $a }
deepCleanV3-files-hide = Skrýt soubory v { $a }
deepCleanV3-files-heading = Od největších souborů: zobrazeno { $a } z { $b }
deepCleanV3-files-biggest = Největší: { $a }
deepCleanV3-custom-category = Vlastní
deepCleanV3-custom-ruleName = Vlastní umístění
deepCleanV3-custom-ruleDescription = Soubory a složky, které jste sami přidali v Nastavení.
deepCleanV3-custom-description = Přidejte do Důkladného čištění soubory, složky nebo vzory, například D:\Games\Cache\*.tmp. Zobrazí se jako samostatné pravidlo, které není ve výchozím stavu zaškrtnuté a stále respektuje vaše výjimky, ochranu nedávných souborů a chráněná místa.
deepCleanV3-custom-ariaLabel = Umístění k přidání
deepCleanV3-custom-remove = Přestat čistit { $a }
deepCleanV3-custom-empty = Zatím žádná vlastní umístění.
deepCleanV3-custom-error-empty = Nejprve zadejte cestu.
deepCleanV3-custom-error-relative = Zadejte úplnou cestu, například D:\Games\Cache, nebo začněte proměnnou jako %LOCALAPPDATA%.
deepCleanV3-custom-error-climb = Cesta obsahující .. není povolena.
deepCleanV3-custom-error-protected = Toto je chráněné místo (Windows, Program Files, celý disk nebo uživatelský profil).
deepCleanV3-custom-error-wildcard = Dejte * níže, do složky (D:\Games\Cache\*), ne na začátek disku.
deepCleanV3-custom-error-long = Tato cesta je příliš dlouhá.
deepCleanV3-custom-error-failed = Nelze uložit: { $a }
deepCleanV3-imported-title = Importované čističe
deepCleanV3-imported-description = Importujte soubor čističe (.xml). Prune převezme jeho možnosti mazání a přesně vám řekne, co přeskočil. Importovaná pravidla nejsou ve výchozím stavu zaškrtnutá a nesahají na chráněná místa.
deepCleanV3-imported-button = Importovat čistič…
deepCleanV3-imported-empty = Žádné importované čističe.
deepCleanV3-imported-meta = Importované možnosti: { $a }
deepCleanV3-imported-remove = Odebrat { $a }
deepCleanV3-imported-badge = Importováno
deepCleanV3-imported-reportDone = Importováno: { $a }. Možnosti: { $b } importováno, { $c } přeskočeno. Akce: { $d } importováno, { $e } přeskočeno.
deepCleanV3-imported-reportNothing = Z { $a } nebylo nic importováno. Přeskočené možnosti: { $b }. Přeskočené akce: { $c }.
deepCleanV3-imported-skip-command = Nepodporovaný příkaz { $a }: { $b }
deepCleanV3-imported-skip-search = Nepodporovaný typ hledání { $a }: { $b }
deepCleanV3-imported-skip-filter = Akce s filtrem regulárním výrazem: { $b }
deepCleanV3-imported-skip-os = Určeno pro jiný systém ({ $a }): { $b }
deepCleanV3-imported-skip-variable = Neznámá proměnná { $a }: { $b }
deepCleanV3-imported-skip-path = Nepoužitelné nebo nebezpečné cesty: { $b }
deepCleanV3-imported-error-tooLarge = Tento soubor je příliš velký na to, aby to byl čistič.
deepCleanV3-imported-error-notXml = Toto není platný XML.
deepCleanV3-imported-error-notCleaner = Toto není soubor čističe.
deepCleanV3-imported-error-noId = Tento čistič nemá žádné id.
deepCleanV3-imported-error-failed = Nelze importovat: { $a }
uninstallerV3-scanMode-label = Hledání zbytků
uninstallerV3-scanMode-safe = Bezpečný
uninstallerV3-scanMode-moderate = Střední
uninstallerV3-scanMode-advanced = Pokročilý
uninstallerV3-scanMode-safeHint = Jen vlastní instalační složka programu a jeho klíč v registru.
uninstallerV3-scanMode-moderateHint = Obvyklá místa, hledání podle názvu. Doporučeno.
uninstallerV3-scanMode-advancedHint = Prohledá mnohem více míst do několika úrovní složek. Najde víc, ale víc z toho je třeba pečlivě zkontrolovat. Pomalejší.
uninstallerV3-review-services = Služby
uninstallerV3-review-tier-certain = Jisté
uninstallerV3-review-tier-likely = Pravděpodobné
uninstallerV3-review-tier-possible = Možné
uninstallerV3-review-tier-certainHint = Uvnitř vlastní složky programu nebo uvedeno v jeho vlastních záznamech.
uninstallerV3-review-tier-likelyHint = Pojmenováno podle programu.
uninstallerV3-review-tier-possibleHint = Shoda jen podle jména vydavatele nebo jednoho slova z názvu programu. Není zaškrtnuto; zkontrolujte každé zvlášť.
uninstallerV3-review-protectedNote = Vynecháno, protože patří Windows nebo jiným nainstalovaným programům: { $n }.
uninstallerV3-review-truncatedNote = Hledání se předčasně zastavilo, aby zůstalo rychlé, takže může být více výsledků.
uninstallerV3-tasks-removed = Odebrané naplánované úlohy: { $n }. Jejich definice jsou uloženy v části Zálohy na obrazovce Karanténa, odkud je lze obnovit.
uninstallerV3-tasks-failedHeading = Naplánované úlohy, které se nepodařilo odebrat: { $n }
uninstallerV3-forced-button = Vynucené odinstalování…
uninstallerV3-forced-title = Vynucené odinstalování
uninstallerV3-forced-modalTitle = Vynucené odinstalování: { $n }
uninstallerV3-forced-intro = Pro software, který není v seznamu nebo jehož odinstalátor zmizel. Zadejte název, vyberte složku, do které byl nainstalován, nebo obojí, a Prune důkladně vyhledá, co po něm zůstalo. Před odebráním vše zkontrolujete.
uninstallerV3-forced-nameLabel = Název programu
uninstallerV3-forced-namePlaceholder = Volitelné, pokud vyberete složku
uninstallerV3-forced-folderLabel = Instalační složka
uninstallerV3-forced-folderPlaceholder = Volitelné, pokud zadáte název
uninstallerV3-forced-browse = Procházet…
uninstallerV3-forced-continue = Pokračovat
uninstallerV3-forced-needOne = Pro pokračování zadejte název nebo vyberte složku.
uninstallerV3-forced-pickFailed = Dialog složky se nepodařilo otevřít: { $m }
uninstallerV3-forced-scanIntro = Prune vyhledá soubory, položky registru a naplánované úlohy odpovídající tomuto názvu a složce. Nic se neodebere, dokud to nezkontrolujete.
uninstallerV3-forced-folderLine = Složka: { $f }
uninstallerV3-monitor-button = Instalovat se sledováním…
uninstallerV3-monitor-title = Instalace se sledováním
uninstallerV3-monitor-intro = Vyberte instalátor. Prune zaznamená, co je v tomto počítači, spustí instalátor a zaznamená to znovu. Pozdější odinstalování programu pak odebere přesně to, co instalátor přidal. Cokoli jiného, co se mezitím v počítači změní, se může dostat do záznamu, proto počítač nezatěžujte.
uninstallerV3-monitor-installerLabel = Instalátor
uninstallerV3-monitor-installerPlaceholder = Soubor .exe nebo .msi
uninstallerV3-monitor-start = Zahájit sledování
uninstallerV3-monitor-starting = Pořizuje se snímek „před“. Může to trvat minutu.
uninstallerV3-monitor-installing = Instalátor běží. Nainstalujte program jako obvykle; Prune na něj čeká.
uninstallerV3-monitor-exited = Instalátor se zavřel. Pokud se program na pozadí stále instaluje, počkejte na dokončení a pak stiskněte Instalace dokončena.
uninstallerV3-monitor-analyzing = Porovnávání tohoto počítače se snímkem „před“…
uninstallerV3-monitor-doneInstalling = Instalace dokončena
uninstallerV3-monitor-cancel = Zrušit sledování
uninstallerV3-monitor-doneLinked = Instalace programu { $n } byla zaznamenána. V Aplikacích má nyní štítek Sledováno.
uninstallerV3-monitor-doneUnlinked = Instalátor nepřidal žádnou položku do Přidat nebo odebrat programy, takže tento záznam není propojen s žádným programem. Můžete jej smazat níže.
uninstallerV3-monitor-doneCounts = Zaznamenáno: { $f } souborů a složek, { $k } položek registru, { $t } naplánovaných úloh, { $s } služeb.
uninstallerV3-monitor-partialNote = Snímek se předčasně zastavil, aby zůstal rychlý, takže záznam může být neúplný.
uninstallerV3-monitor-failed = Sledování se zastavilo: { $m }
uninstallerV3-monitor-tracesHeading = Zaznamenané instalace
uninstallerV3-monitor-traceCounts = { $f } souborů a složek, { $k } položek registru
uninstallerV3-monitor-deleteTrace = Smazat
uninstallerV3-monitor-deleteTraceFor = Smazat záznam o { $n }
uninstallerV3-monitor-unlinked = Není propojeno s programem
uninstallerV3-monitor-badge = Sledováno
uninstallerV3-monitor-menuDelete = Smazat záznam instalace
uninstallerV3-monitor-traceDeleted = Záznam instalace smazán
uninstallerV3-monitor-traceDeleteFailed = Záznam instalace se nepodařilo smazat
uninstallerV3-monitor-pickFailed = Dialog souboru se nepodařilo otevřít: { $m }
uninstallerV3-monitor-startFailed = Sledování se nepodařilo zahájit: { $m }
uninstallerV3-monitor-traceFile-import = Importovat…
uninstallerV3-monitor-traceFile-exportAll = Exportovat vše
uninstallerV3-monitor-traceFile-export = Exportovat
uninstallerV3-monitor-traceFile-exportFor = Exportovat záznam o { $n }
uninstallerV3-monitor-traceFile-hint = Export uloží tyto záznamy do souboru .prunetraces. Import je vrátí zpět, na tomto počítači nebo na jiném se stejnými programy.
uninstallerV3-monitor-traceFile-empty = Zatím nejsou zaznamenány žádné instalace.
uninstallerV3-monitor-traceFile-notInstalled = Zde nenainstalováno
uninstallerV3-monitor-traceFile-importedToast = Importované záznamy instalací: { $i }. Už zde, přeskočeno: { $s }. Odmítnuto: { $r }.
uninstallerV3-monitor-traceFile-importFailed = Soubor se nepodařilo importovat: { $m }
uninstallerV3-monitor-traceFile-exportFailed = Export se nezdařil: { $m }
uninstallerV3-monitor-traceFile-error-tooLarge = Tento soubor je příliš velký na to, aby byl souborem záznamů instalací (limit je 16 MB).
uninstallerV3-monitor-traceFile-error-notJson = Tento soubor není souborem záznamů instalací: nejde o čitelný JSON.
uninstallerV3-monitor-traceFile-error-notTraceFile = Tento soubor není souborem záznamů instalací exportovaným z Prune.
uninstallerV3-monitor-traceFile-error-newerVersion = Tento soubor byl exportován novější verzí Prune. Pro import Prune aktualizujte.
uninstallerV3-monitor-traceFile-error-tooMany = Tento soubor obsahuje více než 1000 záznamů instalací, víc, než Prune naimportuje najednou.
uninstallerV3-hunter-button = Lovec
uninstallerV3-hunter-title = Lovec
uninstallerV3-hunter-intro = Prune se minimalizuje a nahoře na obrazovce se objeví malý zaměřovač. Přetáhněte ho na libovolné okno a pusťte a Prune vám řekne, ke kterému programu okno patří. V tom okně se na nic neklikne. Esc nebo × na zaměřovači akci zruší.
uninstallerV3-hunter-start = Zahájit lov
uninstallerV3-hunter-hunting = Přetáhněte zaměřovač na libovolné okno a pusťte. Esc zruší.
uninstallerV3-hunter-cancel = Zrušit lov
uninstallerV3-hunter-cancelled = Lov zrušen.
uninstallerV3-hunter-noWindow = Nepodařilo se zjistit, které okno to bylo.
uninstallerV3-hunter-nothing = Tady není co určit. Pusťte zaměřovač na okno programu, ne na plochu nebo hlavní panel.
uninstallerV3-hunter-unreadable = Prune nemohl přečíst program za tím oknem. Okno spuštěné jako správce lze přečíst, jen když i Prune běží jako správce.
uninstallerV3-hunter-needsApp = Lov funguje v desktopové aplikaci Prune, ne ve webovém prohlížeči.
uninstallerV3-hunter-widgetHint = Přetáhněte na okno
uninstallerV3-hunter-widgetCancel = Zrušit
uninstallerV3-hunter-failed = Lov se nepodařilo spustit: { $m }
uninstallerV3-hunter-belongsTo = Toto okno patří nainstalovanému programu { $n }.
uninstallerV3-hunter-notInstalled = Program tohoto okna není v seznamu nainstalovaných programů. Může být přenosný nebo jeho záznam zmizel.
uninstallerV3-hunter-isPrune = To je samotný Prune.
uninstallerV3-hunter-disableStartup = Zabránit spouštění { $n } s Windows
uninstallerV3-hunter-startupDisabled = { $n } se už nebude spouštět s Windows.
uninstallerV3-hunter-startupFailed = Položku po spuštění se nepodařilo změnit: { $m }
uninstallerV3-hunter-endProcess = Ukončit proces
uninstallerV3-hunter-endConfirm = Neuložená práce v něm bude ztracena.
uninstallerV3-hunter-endNow = Ukončit hned
uninstallerV3-hunter-keep = Nechat běžet
uninstallerV3-hunter-ended = Proces { $n } byl ukončen.
uninstallerV3-hunter-endFailed = Proces se nepodařilo ukončit: { $m }
uninstallerV3-hunter-again = Lovit znovu
uninstallerV3-backups-tab = Zálohy
uninstallerV3-backups-intro = Co Prune uložil, než změnil něco, co nemá koš: úplné exporty registru před odinstalací a definice naplánovaných úloh, které odebral. Karanténa uchovává zbylé soubory a klíče.
uninstallerV3-backups-emptyHeading = Zatím žádné zálohy
uninstallerV3-backups-emptyBody = Zapněte v Nastavení zálohu registru před odinstalací nebo odeberte naplánovanou úlohu a záloha se objeví tady.
uninstallerV3-backups-kindRegistry = Export registru
uninstallerV3-backups-kindTask = Naplánované úlohy
uninstallerV3-backups-items = Položek: { $n }
uninstallerV3-backups-restoring = Obnovování…
uninstallerV3-backups-confirmRestoreRegistry = Tím se uložený export registru naimportuje zpět. Slučuje se: obnoví se, co záloha obsahuje, a nic, co přibylo od té doby, se neodebere. Klíče pro celý počítač mohou vyžadovat souhlas správce. Velké exporty mohou trvat minutu.
uninstallerV3-backups-confirmRestoreTask = Tím se uložené naplánované úlohy znovu zaregistrují. Úloha, která vyžaduje práva správce, požádá o souhlas.
uninstallerV3-backups-restoreNow = Obnovit nyní
uninstallerV3-backups-confirmDelete = Smazat tuto zálohu natrvalo? Poté ji nepůjde obnovit.
uninstallerV3-backups-deleteNow = Smazat zálohu
uninstallerV3-backups-restored = Položek obnoveno ze zálohy { $n }: { $c }.
uninstallerV3-backups-failedHeading = Neobnoveno: { $n }
uninstallerV3-backups-loadError = Zálohy se nepodařilo načíst: { $m }
uninstallerV3-history-tab = Historie
uninstallerV3-history-count = Zaznamenaná odinstalování: { $n }
uninstallerV3-history-emptyHeading = Zatím nejsou zaznamenána žádná odinstalování
uninstallerV3-history-emptyBody = Každý program odinstalovaný pomocí Prune je zde uveden spolu s výsledkem hledání zbytků.
uninstallerV3-history-clear = Vymazat historii
uninstallerV3-history-clearConfirm = Smazat všechny záznamy? Nelze vrátit zpět.
uninstallerV3-history-clearNow = Smazat vše
uninstallerV3-history-selectPrompt = Vyberte záznam a zobrazí se jeho podrobnosti.
uninstallerV3-history-details = Podrobnosti
uninstallerV3-history-loadError = Historii se nepodařilo načíst: { $m }
uninstallerV3-history-viewAll = Zobrazit celou historii
uninstallerV3-history-kind-uninstall = Odinstalování
uninstallerV3-history-kind-forced = Vynucené odinstalování
uninstallerV3-history-kind-store = Aplikace z Obchodu
uninstallerV3-history-kind-batch = Hromadné odinstalování
uninstallerV3-history-kind-chocolatey = Balíček Chocolatey
uninstallerV3-history-kind-feature = Funkce Windows
uninstallerV3-history-kind-update = Aktualizace Windows
uninstallerV3-history-outcome-uninstalled = Odinstalováno
uninstallerV3-history-outcome-removed = Zbytky odebrány
uninstallerV3-history-outcome-partial = Částečně odebráno
uninstallerV3-history-destination-quarantine = Karanténa
uninstallerV3-history-destination-recycle = Koš
uninstallerV3-history-destination-permanent = Trvale smazáno
uninstallerV3-history-field-date = Datum
uninstallerV3-history-field-kind = Typ
uninstallerV3-history-field-outcome = Výsledek
uninstallerV3-history-field-found = Nalezené zbytky
uninstallerV3-history-field-removed = Odebrané zbytky
uninstallerV3-history-field-freed = Uvolněné místo
uninstallerV3-history-field-destination = Přesunuto do
uninstallerV3-history-field-tasks = Odebrané naplánované úlohy
uninstallerV3-history-field-restorePoint = Bod obnovení
uninstallerV3-history-field-registryBackup = Záloha registru
uninstallerV3-history-field-quarantineBatch = Dávka v karanténě
uninstallerV3-history-restoreCreated = Vytvořen
uninstallerV3-history-restoreNotCreated =
    { $r ->
        [none] Nevytvořen
       *[other] Nevytvořen ({ $r })
    }
uninstallerV3-extensions-manage = Kopírovat adresu stránky
uninstallerV3-extensions-manageAria = Kopírovat adresu stránky pro { $n }
uninstallerV3-extensions-copied = Adresa stránky rozšíření byla zkopírována. Vložte ji do adresního řádku prohlížeče { $b }. Prune rozšíření sám odebrat nemůže; odeberte je tam.
uninstallerV3-extensions-failed = Adresu stránky se nepodařilo zkopírovat
runAsAdminV3-title = Vždy spouštět jako správce
runAsAdminV3-description = Spustí Prune pokaždé s právy správce pomocí vlastního nastavení Windows „Spustit tento program jako správce“ pro tuto kopii Prune. Rychlé prohledání Mapy disku, zbytky v celém počítači a plánované úlohy pak nevyžadují další výzvy. Můžete to tady kdykoli vypnout.
runAsAdminV3-costsHeading = Co to stojí
runAsAdminV3-costUac = Windows se pokaždé při spuštění Prune zeptá na váš souhlas.
runAsAdminV3-costDragDrop = Program spuštěný jako správce nemůže přijímat soubory přetažené z běžného okna Průzkumníka, takže přetahování souborů nebo složek do Prune přestane fungovat. Použijte místo toho tlačítka pro výběr souborů.
runAsAdminV3-costStartup = Nemůže se při přihlášení spustit potichu, protože Windows nejdřív žádá o souhlas.
runAsAdminV3-costRights = Vše, co Prune dělá, běží s plnými právy, takže chyba může zasáhnout chráněné soubory.
runAsAdminV3-nextStart = Projeví se při dalším spuštění Prune.
runAsAdminV3-running = Prune nyní běží jako správce.
runAsAdminV3-unsupported = K dispozici v nainstalované aplikaci Prune. Tato kopie to nastavit nemůže.
runAsAdminV3-startupConflict = Prune je nastaven ke spuštění s Windows a Windows program spuštěný jako správce při přihlášení potichu nespustí: pokaždé požádá o souhlas, nebo se nespustí. Pokud to nechcete, vypněte to v části „Po spuštění“.
runAsAdminV3-saveFailed = Toto nastavení se nepodařilo změnit: { $m }
runAsAdminV3-loadFailed = Toto nastavení se nepodařilo přečíst: { $m }
dashboardQolV3-clean-title = Vyčistit doporučené
dashboardQolV3-clean-intro = Čistí jen to, co Prune označuje jako doporučené, nikdy nic, při čem by se ztratila data. Celkovou velikost i cíl uvidíte dřív, než se cokoli odstraní.
dashboardQolV3-clean-measureFirst = Zatím nic nebylo změřeno. Prune nejdřív změří a před čištěním se zeptá.
dashboardQolV3-clean-measure = Změřit a zkontrolovat
dashboardQolV3-clean-found = Lze vyčistit: { $a }
dashboardQolV3-clean-nothing = Nic z doporučeného teď není potřeba čistit.
dashboardQolV3-clean-review = Zkontrolovat a vyčistit
dashboardQolV3-clean-confirmQuarantine = Přesunout { $a } do karantény?
dashboardQolV3-clean-confirmRecycle = Přesunout { $a } do koše?
dashboardQolV3-clean-confirmDelete = Smazat { $a } hned? Nelze to vrátit zpět.
dashboardQolV3-clean-progress = Čištění… { $a } z { $b }
dashboardQolV3-clean-done = Hotovo
dashboardQolV3-stats-freed = Prune od { $b } uvolnil { $a }.
dashboardQolV3-stats-freedNoDate = Prune uvolnil { $a }.
dashboardQolV3-stats-note = Soubory přesunuté do karantény se započítají, až karanténu vyprázdníte.
dashboardQolV3-lowDisk-banner = Na disku { $a } dochází místo: volno { $b } ({ $c } %).
dashboardQolV3-lowDisk-openDiskMap = Otevřít Mapu disku
dashboardQolV3-lowDisk-setting-title = Upozornění na nedostatek místa na disku
dashboardQolV3-lowDisk-setting-description = Upozorní na Přehledu, když má místní disk méně volného místa, než je tento podíl jeho velikosti, a jedním oznámením denně, dokud je Prune v oznamovací oblasti. Disky s více než 100 GB volného místa se nikdy neoznačí.
dashboardQolV3-undo-action = Vrátit zpět
dashboardQolV3-undo-done = Obnoveno z karantény.
dashboardQolV3-undo-partial = Vráceno { $a } z { $b }. Zbytek už v karanténě není.
dashboardQolV3-undo-gone = Už to v karanténě není, takže to nelze obnovit.
dashboardQolV3-undo-failed = Nepodařilo se obnovit: { $a }
dashboardQolV3-undo-movedLeftovers = Zbytky po programu { $a } byly přesunuty do karantény.
diskMapQolV3-lastScan-title = Poslední skenování disku { $a }
diskMapQolV3-lastScan-scanned = Naskenováno { $a }
diskMapQolV3-lastScan-note = Tak disk vypadal tehdy, ne teď. Přesun souborů do karantény je vypnutý, dokud neprovedete nové skenování.
diskMapQolV3-growth-title = Co od posledního skenování přibylo
diskMapQolV3-growth-comparedWith = Porovnáno se skenováním z { $a }
diskMapQolV3-growth-newFolder = Nová
diskMapQolV3-growth-nothing = Žádná složka nenarostla o 1 MB nebo více.
diskMapQolV3-growth-partial = Jedno ze dvou skenování bylo částečné, takže tyto změny mohou být neúplné.
diskMapQolV3-growth-differentSize = Velikost disku se mezi skenováními změnila, porovnávejte proto opatrně.
diskMapQolV3-growth-differentMethod = Jedno skenování bylo rychlé a druhé procházelo složky, takže drobné rozdíly mohou plynout z metody.
diskMapQolV3-growth-foldedNote = Porovnává součty složek. Malé soubory seskupené jako menší položky se počítají do součtu své složky, ale neporovnávají se jednotlivě.
diskMapQolV3-setting-title = Pamatovat si poslední skenování Mapy disku u každého disku
diskMapQolV3-setting-description = Ukládá poslední dvě skenování Mapy disku každého disku v tomto počítači, takže se Mapa disku okamžitě otevře na tom posledním a umí ukázat, co přibylo. Každé je komprimovaný strom složek s největšími soubory a zabere několik MB, na disku s milionem složek asi 25 MB. Zůstává v tomto počítači. Vypnutím ukládání zastavíte.
diskMapQolV3-setting-usage = Uložená automatická skenování: { $a } ({ $b })
diskMapQolV3-setting-deleteQuestion = Odstranit automatická skenování, která už jsou uložená?
diskMapQolV3-setting-deleteNow = Odstranit je
diskMapQolV3-setting-keep = Ponechat je
diskMapQolV3-setting-deleted = Automatická skenování byla odstraněna.
diskMapQolV3-setting-deleteFailed = Nepodařilo se je odstranit: { $a }
diskMapQolV3-auto-label = Automatické skenování disku { $a }
diskMapQolV3-auto-badge = Automatické
backgroundV3-task-title = Spouštět také při zavřeném Prune
backgroundV3-task-description = Přidá úlohu do Plánovače úloh Windows, jen pro váš účet, aby se tento plán spouštěl i když Prune není otevřený. Nepotřebuje práva správce a neukládá žádné heslo.
backgroundV3-task-detail = Úloha spouští příkazový řádek Prune (prune-cli clean --preset recommended): jen pravidla, která Prune ve výchozím stavu zaškrtává, nikdy ta, která ztrácejí data, a vždy s vašimi výjimkami, chráněnými cestami a nastavením karantény. Vypnutím této volby nebo odinstalováním Prune se úloha odstraní.
backgroundV3-task-nextRun = Příští automatické spuštění: { $a }
backgroundV3-task-needsClean = Nejdřív nastavte, aby plán čistil. Úloha jen čistí.
backgroundV3-task-unsupported = K dispozici v nainstalované aplikaci Prune ve Windows. Tato kopie to nastavit nemůže.
backgroundV3-task-cliMissing = Ve složce Prune chybí prune-cli.cmd, takže úlohu nelze vytvořit. Obnovíte ji přeinstalováním Prune.
backgroundV3-task-outOfSync = Úloha ve Windows zatím neodpovídá plánu výše. Vypněte a znovu zapněte tuto volbu, aby se aktualizovala.
backgroundV3-task-taskFailed = Windows při posledním spuštění úlohy nahlásil chybu { $a }.
backgroundV3-task-saveFailed = Toto nastavení se nepodařilo změnit: { $a }
backgroundV3-task-loadFailed = Stav úlohy se nepodařilo přečíst: { $a }
backgroundV3-last-clean = Poslední automatické čištění: { $a } — přesunuto { $b }, uvolněno { $c }
backgroundV3-last-errors = Poslední automatické čištění: { $a } — některá pravidla selhala; přesunuto { $b }, uvolněno { $c }
backgroundV3-startup-title = Spustit Prune po přihlášení do Windows
backgroundV3-startup-description = Přidá Prune mezi programy, které Windows spouští po přihlášení, jen pro váš účet a bez práv správce. Můžete to tady kdykoli vypnout.
backgroundV3-startup-minimizedTitle = Spustit minimalizovaně do systémové lišty
backgroundV3-startup-minimizedNote = Jde do systémové lišty, když je zapnuto Minimalizovat do systémové lišty, a na hlavní panel, když je vypnuto.
backgroundV3-startup-unsupported = K dispozici v nainstalované aplikaci Prune. Tato kopie to nastavit nemůže.
backgroundV3-startup-disabledByWindows = Windows má položku spuštění Prune vypnutou (na kartě Po spuštění ve Správci úloh). Zapnutím tady ji znovu zapnete.
backgroundV3-startup-foreign = V seznamu spouštěných po přihlášení už je jiná položka s názvem Prune. Zapnutím se nahradí.
backgroundV3-startup-adminConflict = Prune je také nastaven, aby vždy běžel jako správce, a Windows takový program po přihlášení tiše nespustí: pokaždé se zeptá na souhlas, nebo ho nespustí. Chcete-li, jednu z těchto možností vypněte.
backgroundV3-startup-saveFailed = Toto nastavení se nepodařilo změnit: { $a }
backgroundV3-startup-loadFailed = Toto nastavení se nepodařilo přečíst: { $a }
explorerV3-menu-title = Přidat Prune do místní nabídky
explorerV3-menu-description = Přidá „{ $a }“ k souborům a složkám a „{ $b }“ k programům a zástupcům do místní nabídky Průzkumníka souborů. Platí jen pro váš účet a nevyžaduje práva správce. Po vypnutí se všechny položky odeberou.
explorerV3-menu-showMore = Ve Windows 11 jsou položky pod „Zobrazit další možnosti“.
explorerV3-menu-unsupported = K dispozici v nainstalované aplikaci Prune. Tato kopie to nastavit nemůže.
explorerV3-menu-unsafePath = Název složky Prune obsahuje znak, který nelze použít v položce nabídky, takže je tato volba nedostupná.
explorerV3-menu-incomplete = Některé položky nabídky Prune chybí. Vypněte a znovu zapněte, abyste je obnovili.
explorerV3-menu-foreign = Položka nabídky, která nepatří Prune, už používá jeden z těchto názvů. Zapnutím se nahradí.
explorerV3-menu-saveFailed = Toto nastavení se nepodařilo změnit: { $a }
explorerV3-menu-loadFailed = Toto nastavení se nepodařilo přečíst: { $a }
explorerV3-find-title = Najít v Prune
explorerV3-find-looking = Hledání programu…
explorerV3-find-unmatched = { $a } není v seznamu nainstalovaných programů.
explorerV3-find-unmatchedHint = Může být přenosný, nebo jeho odinstalační program už zmizel. Vynucené odinstalování může najít, co po něm zbylo.
explorerV3-find-windows = Tento soubor je součástí Windows, proto Prune nenabídne jeho odinstalaci.
explorerV3-find-missing = Tento soubor už neexistuje.
explorerV3-find-noTarget = Prune nezjistil, který program tento zástupce spouští.
explorerV3-find-failed = Prune to nedokázal vyhledat: { $a }
explorerV3-drop-overlay = Pusťte sem program nebo zástupce a najdete jej
explorerV3-drop-overlayHint = Prune vyhledá nainstalovaný program, ke kterému patří.
explorerV3-drop-notProgram = Sem lze pustit jen program (.exe) nebo zástupce (.lnk).
explorerV3-drop-unreadable = Prune nedokázal přečíst, kde je tento soubor.
explorerV3-shred-fromExplorer = Přidáno z Průzkumníka souborů. Nic se neskartuje, dokud to v dalším kroku nepotvrdíte.
whatsNewV3-ui-title = Co je nového v Prune { $a }
whatsNewV3-ui-intro = Pár věcí, které stojí za zmínku, a kde je najdete.
whatsNewV3-ui-gotIt = Rozumím
whatsNewV3-ui-showMe = Ukázat
whatsNewV3-ui-backgroundNote = Možnosti na pozadí v Nastavení jsou všechny vypnuté, dokud je nezapnete.
whatsNewV3-ui-about-title = Co je nového
whatsNewV3-ui-about-description = Podívejte se, co se v této verzi změnilo a kde to najdete.
whatsNewV3-ui-about-button = Co je nového v této verzi
whatsNewV3-cards-rail-title = Postranní panel, který se otevře při najetí
whatsNewV3-cards-rail-description = Najeďte na ikony vlevo a uvidíte jejich názvy. Po odjetí se panel znovu složí.
whatsNewV3-cards-diskMap-title = Mapa disku
whatsNewV3-cards-diskMap-description = Prohledejte libovolný disk, navažte tam, kde jste skončili, a výsledky vyhledávejte nebo exportujte.
whatsNewV3-cards-deepClean-title = Důkladné čištění
whatsNewV3-cards-deepClean-description = Skenuje jednou a pamatuje si výsledek, skartuje soubory, má příkazový řádek a přijímá vaše vlastní umístění.
whatsNewV3-cards-uninstaller-title = Odinstalace
whatsNewV3-cards-uninstaller-description = Zaměřte Lovce na program, nepoddajné odstraňte Vynuceným odinstalováním, sledujte instalace a Zálohy a Historii najdete v Karanténě.
whatsNewV3-cards-dashboard-title = Přehled
whatsNewV3-cards-dashboard-description = Vyčistěte doporučené jedním kliknutím, uvidíte, kolik jste uvolnili, dostanete varování při nedostatku místa a čištění můžete vrátit zpět.
whatsNewV3-cards-settings-title = Více v Nastavení
whatsNewV3-cards-settings-description = Plánované čištění při zavřeném Prune, spuštění s Windows, nabídka po kliknutí pravým tlačítkem a vždy spouštět jako správce.
diskMapCountingV1-counting = Počítám složky…
diskMapCountingV1-countingTypes = Počítám typy souborů…
diskMapCountingV1-failed = Tuto složku se nepodařilo spočítat: { $a }
diskMapCountingV1-retry = Zkusit znovu
deepCleanRunRemovalV1-label = Pro toto čištění
deepCleanRunRemovalV1-quarantine = Karanténa
deepCleanRunRemovalV1-recycle = Koš
deepCleanRunRemovalV1-deleteNow = Smazat nyní
deepCleanRunRemovalV1-hint = Jen tentokrát — výchozí volba v Nastavení zůstává beze změny.
sourcesV4-badges-chocolatey = Chocolatey
sourcesV4-badges-unregistered = Neregistrováno
sourcesV4-badges-feature = Funkce
sourcesV4-badges-update = Aktualizace
sourcesV4-actions-remove = Odebrat…
sourcesV4-actions-turnOff = Vypnout
sourcesV4-actions-required = Nezbytná
sourcesV4-actions-requiredAria = { $name }: Windows tuto funkci potřebuje, proto ji Prune nevypíná.
sourcesV4-actions-chocoUninstall = Odinstalovat přes Chocolatey
sourcesV4-summaryNoSize = Zobrazeno { $shown } z { $total }
sourcesV4-unregisteredDefinition = Složky programů, které si nenárokuje žádný nainstalovaný program, služba, ovladač ani úloha. Některé jsou přenosné nástroje, které jste tam dali záměrně; jiné po sobě zanechal odinstalátor. Odebrat otevře Vynucené odinstalování, který před smazáním čehokoli ukáže vše, co najde.
sourcesV4-windowsDefinition = Zapnuté funkce Windows a nainstalované aktualizace. Vypnutí nebo odebrání některé z nich mění samotný Windows, proto Prune nejprve vytvoří bod obnovení.
sourcesV4-dialog-chocoHeading = Odinstalovat { $name } přes Chocolatey?
sourcesV4-dialog-chocoBody = Chocolatey spustí vlastní odinstalaci balíčku a aktualizuje své záznamy, takže balíček už nepočítá jako nainstalovaný.
sourcesV4-dialog-featureHeading = Vypnout { $name }?
sourcesV4-dialog-featureBody = Tím se mění samotný Windows. Prune nejprve vytvoří bod obnovení a pak funkci vypne. Později ji můžete znovu zapnout ve funkcích Windows v Ovládacích panelech.
sourcesV4-dialog-updateHeading = Odinstalovat { $name }?
sourcesV4-dialog-updateBody = Tím se mění samotný Windows. Prune nejprve vytvoří bod obnovení, pak vlastní instalátor aktualizací Windows aktualizaci odebere a požádá vás o potvrzení. Windows Update ji může později nabídnout znovu.
sourcesV4-dialog-adminNote = Windows požádá o oprávnění správce.
sourcesV4-dialog-noRestorePoint = Prune nemohl vytvořit bod obnovení: { $reason }
sourcesV4-dialog-noRestorePointAsk = Pokračovat bez něj? Pokud se něco pokazí, nebude žádný bod obnovení, ke kterému se vrátit.
sourcesV4-dialog-continueWithout = Pokračovat bez bodu obnovení
sourcesV4-dialog-cancelledByUser = Nic se nezměnilo: oprávnění správce nebylo uděleno.
sourcesV4-dialog-done = Hotovo.
sourcesV4-dialog-doneRestart = Hotovo. Dokončete restartováním Windows.
sourcesV4-dialog-working = Pracuji…
sourcesV4-dialog-cancel = Zrušit
sourcesV4-dialog-close = Zavřít
sourcesV4-dialog-confirmChoco = Odinstalovat
sourcesV4-dialog-confirmFeature = Vypnout
sourcesV4-dialog-confirmUpdate = Odinstalovat aktualizaci
wizardV5-setting-heading = Během odinstalace
wizardV5-setting-title = Odpovídat za mě v průvodcích odinstalací
wizardV5-setting-description = Když odinstalátor nemá tichý režim, Prune za vás v jeho průvodci stiskne Další, Odinstalovat a Dokončit, zvolí „restartovat později“ a zruší zaškrtnutí nabídek otevřít web. Průvodce vám vrátí u všeho, na co máte odpovědět vy: vaše nastavení nebo data, něco k vyplnění nebo tlačítko, které nezná. Odinstalátorům spuštěným jako správce může odpovídat jen tehdy, když Prune také běží jako správce.
wizardV5-answered-pressed = Odpovídám odinstalátoru: stisknuto „{ $label }“
wizardV5-answered-unticked = Odpovídám odinstalátoru: zrušeno zaškrtnutí „{ $label }“
wizardV5-answered-chose = Odpovídám odinstalátoru: zvoleno „{ $label }“
wizardV5-handover-personal = Odinstalátor se ptá na vaše vlastní nastavení nebo data, takže odpověď je na vás. Jeho okno je teď vpředu.
wizardV5-handover-typing = Odinstalátor chce, aby se něco vyplnilo. Jeho okno je teď vpředu.
wizardV5-handover-unknownButton = Odinstalátor ukazuje tlačítko, které Prune nezná, proto přestal odpovídat. Jeho okno je teď vpředu.
wizardV5-handover-unknownChoice = Odinstalátor se ptá na něco, co Prune hádat nebude. Jeho okno je teď vpředu.
wizardV5-handover-loop = Stejná otázka se pořád vracela, proto Prune přestal odpovídat. Okno odinstalátoru je teď vpředu.
wizardV5-handover-elevated = Tento odinstalátor běží jako správce, takže mu Prune může odpovídat jen tehdy, když také běží jako správce. Jeho okno je teď vpředu.
wizardV5-handover-tooMany = Odinstalátor se pořád ptal, proto Prune přestal odpovídat. Jeho okno je teď vpředu.
sigV6-badges-unsigned = Nepodepsáno
sigV6-badges-broken = Poškozený podpis
sigV6-definition = Programy, jejichž vlastní soubory nemají platný digitální podpis. Chybějící podpis je u bezplatných a open-source nástrojů běžný a není důkazem škodlivosti. Poškozený podpis je něco jiného: soubor se změnil poté, co ho vydavatel podepsal.
sigV6-dialog-signedBy = Digitálně podepsáno: { $name }.
sigV6-dialog-unsigned = Jeho soubory nejsou digitálně podepsané.
sigV6-dialog-broken = Jeho digitální podpis neodpovídá souboru: soubor se po podepsání změnil.
sigV6-groups-sources = Odkud programy pocházejí
sigV6-groups-checks = Co si zaslouží pohled
otherV7-button = Jiné účty…
otherV7-title = Jiné účty
otherV7-intro = Programy, které si někdo nainstaloval jen pro svůj účet, jsou uložené v jeho části registru, takže se v tomto seznamu nezobrazují. Prune je umí přečíst, k čemuž potřebuje oprávnění správce. Nic se nezmění.
otherV7-accounts = Účty v tomto počítači: { $names }
otherV7-scan = Přečíst jejich programy
otherV7-scanning = Čtu…
otherV7-cancelled = Nic se nepřečetlo: oprávnění správce nebylo uděleno.
otherV7-found = Programy: { $n }
otherV7-unreadable = Nelze přečíst
otherV7-whereToFind = Najdete je teď v seznamu pod Jiné účty.
otherV7-nothingFound = Žádný z těchto účtů nemá vlastní programy.
otherV7-definition = Programy nainstalované jen pro jiný účet v tomto počítači. Prune za ně nemůže spustit odinstalátor jiného účtu: působil by na váš účet, ne na jejich. Odebrat otevře vynucenou odinstalaci, která najde, co program zanechal, a nechá vás to nejprve zkontrolovat.
otherV7-cancel = Zrušit
otherV7-close = Zavřít
otherV7-readAgain = Přečíst znovu
whatsNewV31-ui-title = Co je nového v Prune { $a }
whatsNewV31-ui-intro = Pár věcí, které stojí za zmínku, a kde je najdete.
whatsNewV31-ui-gotIt = Rozumím
whatsNewV31-ui-showMe = Ukázat
whatsNewV31-ui-backgroundNote = Odpovídání v průvodcích odinstalací je vypnuté, dokud ho nezapnete.
whatsNewV31-cards-sources-title = Více programů v Aplikacích
whatsNewV31-cards-sources-description = Balíčky Chocolatey, složky, které si nenárokuje žádný nainstalovaný program, a vlastní funkce a aktualizace Windows, každé ve vlastním seznamu.
whatsNewV31-cards-otherAccounts-title = Programy jiných účtů
whatsNewV31-cards-otherAccounts-description = Podívejte se, co si ostatní lidé na tomto počítači nainstalovali jen pro sebe, s jedinou žádostí o oprávnění správce.
whatsNewV31-cards-signatures-title = Digitální podpisy
whatsNewV31-cards-signatures-description = Windows kontroluje soubory každého programu. Filtrem Nepodepsáno zobrazíte, co podepsané není nebo se po podepsání změnilo.
whatsNewV31-cards-wizards-title = Odpovídat za mě v průvodcích odinstalací
whatsNewV31-cards-wizards-description = Prune za vás může stisknout Další, Odinstalovat a Dokončit a vrátí vám průvodce, když je otázka na vás.
whatsNewV31-cards-startup-title = Po spuštění, plně pod kontrolou
whatsNewV31-cards-startup-description = Zapínejte a vypínejte úlohy a služby, spusťte nebo ukončete položku, přidejte novou a odeberte všechny neplatné položky najednou.
whatsNewV31-cards-leftovers-title = Hledání zbytků najde víc
whatsNewV31-cards-leftovers-description = Mezipaměti Windows pro odebraný program, hlášení o chybách, stopy Prefetch a nastavení ponechaná v Dokumentech.
hiddenProgramsV1-hide = Skrýt ze seznamu
hiddenProgramsV1-unhide = Znovu zobrazit
hiddenProgramsV1-badge = Skryto
hiddenProgramsV1-showHidden = Zobrazit skryté ({ $n })
hiddenProgramsV1-hiddenToast = { $name } je skrytý ze seznamu.
hiddenProgramsV1-unhiddenToast = { $name } je zpět v seznamu.
hiddenProgramsV1-saveFailed = Nepodařilo se uložit, které programy jsou skryté.
hiddenProgramsV1-allHidden = Vše zde je ze seznamu skryté.
propertiesV1-button = Vlastnosti
propertiesV1-opening = Otevírání…
propertiesV1-failed = Vlastnosti se nepodařilo otevřít: { $reason }
sizeUnitsV1-setting-title = Jednotky velikosti
sizeUnitsV1-setting-description = Jak Prune zapisuje velikosti na všech obrazovkách, v oznamovací oblasti a v oznámeních. Průzkumník souborů počítá 1024 bajtů na kilobajt; výrobci disků počítají 1000, a proto se disk o velikosti 1 TB ve Windows zobrazuje jako 931 GB.
sizeUnitsV1-options-windows = Jako Průzkumník souborů (KB, MB · 1024)
sizeUnitsV1-options-binary = Binární (KiB, MiB · 1024)
sizeUnitsV1-options-decimal = Desítkové (KB, MB · 1000)
sizeUnitsV1-gibUnit = GiB
windowsToolsV1-button = Nástroje Windows
windowsToolsV1-title = Nástroje Windows
windowsToolsV1-intro = Vlastní nástroje Windows na jedno kliknutí. Každý se otevře stejně jako z nabídky Start; Prune ho jen spustí.
windowsToolsV1-loading = Hledání nástrojů v tomto počítači…
windowsToolsV1-loadError = Nástroje se nepodařilo vypsat: { $reason }
windowsToolsV1-groups-repair = Oprava
windowsToolsV1-groups-diagnose = Diagnostika
windowsToolsV1-groups-manage = Správa
windowsToolsV1-groups-programs = Programy
windowsToolsV1-groups-network = Síť
windowsToolsV1-groups-access = Zabezpečení a usnadnění
windowsToolsV1-admin = Vyžaduje správce
windowsToolsV1-console = Běží v příkazovém řádku, který zůstane otevřený
windowsToolsV1-open = Otevřít
windowsToolsV1-run = Spustit
windowsToolsV1-opening = Otevírání…
windowsToolsV1-cancelled = Windows nedostal oprávnění, takže se nic nespustilo.
windowsToolsV1-failed = Nepodařilo se spustit: { $reason }
windowsToolsV1-flushed = Mezipaměť DNS byla vyprázdněna.
windowsToolsV1-close = Zavřít
windowsToolsV1-tools-systemRestore-name = Obnovení systému
windowsToolsV1-tools-systemRestore-description = Vrátí Windows k dřívějšímu bodu obnovení.
windowsToolsV1-tools-sfc-name = Kontrola systémových souborů
windowsToolsV1-tools-sfc-description = Najde a opraví poškozené soubory Windows.
windowsToolsV1-tools-dism-name = Oprava bitové kopie Windows
windowsToolsV1-tools-dism-description = Opraví bitovou kopii Windows, ze které kontrola systémových souborů obnovuje.
windowsToolsV1-tools-chkdsk-name = Kontrola disku
windowsToolsV1-tools-chkdsk-description = Hledá chyby systému souborů na disku Windows, nic nemění.
windowsToolsV1-tools-diskCleanup-name = Vyčištění disku
windowsToolsV1-tools-diskCleanup-description = Vlastní čistič Windows pro dočasné a systémové soubory.
windowsToolsV1-tools-systemInformation-name = Informace o systému
windowsToolsV1-tools-systemInformation-description = Hardware, ovladače a údaje o Windows v jedné zprávě.
windowsToolsV1-tools-eventViewer-name = Prohlížeč událostí
windowsToolsV1-tools-eventViewer-description = Protokoly Windows s chybami, upozorněními a událostmi.
windowsToolsV1-tools-resourceMonitor-name = Sledování prostředků
windowsToolsV1-tools-resourceMonitor-description = Živé využití procesoru, paměti, disku a sítě podle programu.
windowsToolsV1-tools-directxDiagnostics-name = Diagnostika DirectX
windowsToolsV1-tools-directxDiagnostics-description = Podrobnosti o grafice a zvuku se zprávou, kterou lze uložit.
windowsToolsV1-tools-systemProperties-name = Vlastnosti systému
windowsToolsV1-tools-systemProperties-description = Výkon, virtuální paměť, proměnné prostředí a obnovení.
windowsToolsV1-tools-services-name = Služby
windowsToolsV1-tools-services-description = Spouštění, zastavení a způsob spouštění služeb Windows.
windowsToolsV1-tools-taskScheduler-name = Plánovač úloh
windowsToolsV1-tools-taskScheduler-description = Vše, co se spouští podle plánu nebo při události.
windowsToolsV1-tools-deviceManager-name = Správce zařízení
windowsToolsV1-tools-deviceManager-description = Hardware a ovladače: aktualizace, vrácení nebo zakázání.
windowsToolsV1-tools-diskManagement-name = Správa disků
windowsToolsV1-tools-diskManagement-description = Oddíly, svazky a písmena jednotek.
windowsToolsV1-tools-sharedFolders-name = Sdílené složky
windowsToolsV1-tools-sharedFolders-description = Co tento počítač sdílí v síti a kdo to má otevřené.
windowsToolsV1-tools-groupPolicy-name = Zásady skupiny
windowsToolsV1-tools-groupPolicy-description = Nastavení místních zásad, v edicích Pro a Enterprise.
windowsToolsV1-tools-programsAndFeatures-name = Programy a funkce
windowsToolsV1-tools-programsAndFeatures-description = Seznam nainstalovaných programů v Ovládacích panelech.
windowsToolsV1-tools-optionalFeatures-name = Funkce systému Windows
windowsToolsV1-tools-optionalFeatures-description = Zapnutí nebo vypnutí volitelných částí Windows.
windowsToolsV1-tools-networkConnections-name = Síťová připojení
windowsToolsV1-tools-networkConnections-description = Síťové adaptéry a jejich nastavení.
windowsToolsV1-tools-flushDns-name = Vyprázdnit DNS
windowsToolsV1-tools-flushDns-description = Vymaže zapamatované adresy webů, což může opravit web, který se nenačítá.
windowsToolsV1-tools-windowsSecurity-name = Zabezpečení Windows
windowsToolsV1-tools-windowsSecurity-description = Ochrana před viry, brána firewall a zabezpečení zařízení.
windowsToolsV1-tools-onScreenKeyboard-name = Klávesnice na obrazovce
windowsToolsV1-tools-onScreenKeyboard-description = Klávesnice na obrazovce, ovládaná myší nebo dotykem.
junkFiles-open = Nepotřebné soubory
junkFiles-title = Nepotřebné soubory
junkFiles-intro = Najde zbylé dočasné soubory, mezipaměti a zálohy podle názvu na jednotkách a ve složkách, které vyberete, podle vzorů v Nastavení › Čištění. Nic se neodstraní, dokud to nezaškrtnete a nepotvrdíte.
junkFiles-where = Kde hledat
junkFiles-folderPlaceholder = Přidejte složku, např. D:\Downloads
junkFiles-folderAria = Složka k prohledání
junkFiles-addFolder = Přidat
junkFiles-foldersLabel = Složky k prohledání
junkFiles-removeFolder = Odebrat { $path }
junkFiles-lookingFor = Hledá se
junkFiles-editPatterns = Upravit vzory
junkFiles-scan = Prohledat
junkFiles-scanAgain = Prohledat znovu
junkFiles-noPlaces = Vyberte jednotku nebo přidejte složku.
junkFiles-progress = Prohledáno položek: { $entries } · nalezeno: { $found }
junkFiles-idle = Prohledání nic neodstraní. Soubory se tu objevují, jak jsou nalézány.
junkFiles-empty = Žádné nepotřebné soubory tam nebyly nalezeny.
junkFiles-stoppedEmpty = Zastaveno dřív, než se něco našlo.
junkFiles-found = Souborů: { $count } · { $size }
junkFiles-stopped = Zastaveno: tyto se našly předtím.
junkFiles-skipped-lead = Dalších { $n } odpovídajících souborů zůstalo nedotčeno:
junkFiles-skipped-recent = { $n } změněno za posledních { $hours } h
junkFiles-skipped-protected = { $n } na chráněných místech
junkFiles-skipped-excluded = { $n } vyloučeno v Nastavení
junkFiles-skipped-executable = { $n } programů nebo systémových souborů
junkFiles-skipped-folders = Neprohledáno chráněných nebo vyloučených složek: { $n } – Windows, Program Files, vlastní složky nainstalovaných programů a vaše výjimky.
junkFiles-truncated = Prohledávání dosáhlo limitu dřív, než skončilo. Co našlo, je skutečné; může toho být víc.
junkFiles-truncatedMatches = Zobrazuje se jen prvních 20 000 shod. Zbytek uvidíte, když prohledáte menší složku.
junkFiles-unreadable = Windows nedovolil Prune nahlédnout do { $path }.
junkFiles-refusedRoot-missing = { $p } není existující složka, proto byla přeskočena.
junkFiles-refusedRoot-relative = { $p } není úplná cesta, proto byla přeskočena.
junkFiles-refusedRoot-climb = { $p } obsahuje „..“, proto byla přeskočena.
junkFiles-refusedRoot-protected = { $p } je chráněné místo a nikdy se neprohledává.
junkFiles-group-tickAll = Zaškrtnout všechny soubory { $pattern }
junkFiles-group-showAll = Zobrazit všech { $n }
junkFiles-group-showFewer = Zobrazit méně
junkFiles-describe-tmp = Dočasné soubory
junkFiles-describe-temp = Dočasné soubory
junkFiles-describe-tilde = Soubory vlastníka Office a jiné soubory ~
junkFiles-describe-tildeExt = Záložní kopie editorů
junkFiles-describe-chk = Fragmenty chkdsk ve složkách FOUND
junkFiles-describe-old = Odložené staré verze
junkFiles-describe-gid = Mezipaměti rejstříku nápovědy Windows
junkFiles-describe-dmp = Výpisy pádů
junkFiles-describe-thumbs = Staré mezipaměti miniatur
junkFiles-describe-bak = Zálohy, často schválně uchovávané
junkFiles-describe-log = Soubory protokolů
junkFiles-openFolder = Otevřít složku se souborem { $name }
junkFiles-selected = Vybráno: { $n } · { $size }
junkFiles-removeButton-quarantine = Přesunout do karantény
junkFiles-removeButton-recycle = Přesunout do koše
junkFiles-removeButton-delete = Smazat
junkFiles-confirm-quarantine = Přesunout { $n } souborů ({ $size }) do karantény? Z karantény je můžete vrátit.
junkFiles-confirm-recycle = Přesunout { $n } souborů ({ $size }) do koše? Odtud je můžete vrátit.
junkFiles-confirm-delete = Smazat { $n } souborů ({ $size }) natrvalo? Tuto akci nelze vrátit.
junkFiles-removing = Odstraňování…
junkFiles-close = Zavřít
junkFiles-toast-removed = Odstraněno nepotřebných souborů: { $n }.
junkFiles-toast-kept = Souborů ponechaných na místě: { $n }.
junkFiles-toast-keptDetail = Byly používány, od prohledání se změnily nebo už podle vašeho nastavení nejsou nepotřebné.
junkFiles-errors-noRoots = Vyberte jednotku nebo přidejte složku.
junkFiles-errors-noPatterns = Žádný vzor není zapnutý. Zapněte některé v Nastavení › Čištění.
junkFiles-errors-noUsableRoots = Žádné z těch míst nelze prohledat.
junkFiles-errors-failed = Prohledání selhalo: { $m }
junkFiles-errors-removeFailed = Nic nebylo odstraněno: { $m }
junkFiles-settings-title = Vzory nepotřebných souborů
junkFiles-settings-description = Co hledá funkce Nepotřebné soubory v Důkladném čištění. Výsledky vzorů označených Ve výchozím stavu zaškrtnuto začínají zaškrtnuté, protože tyto soubory jsou jen pracovní nebo se samy obnoví; vše ostatní zaškrtnete sami. Programy, knihovny a desktop.ini se nikdy nenabízejí, ať je vzor jakýkoli.
junkFiles-settings-ariaLabel = Nový vzor nepotřebných souborů
junkFiles-settings-formatHint = Název souboru s * pro libovolné znaky a ? pro jeden znak, např. *.tmp. Na velikosti písmen nezáleží.
junkFiles-settings-empty = Žádné vzory. Přidejte nějaký nebo obnovte výchozí.
junkFiles-settings-lookFor = Hledat { $p }
junkFiles-settings-preselected = Ve výchozím stavu zaškrtnuto
junkFiles-settings-remove = Odebrat { $p }
junkFiles-settings-reset = Obnovit výchozí
junkFiles-settings-resetConfirm = Nahradit seznam výchozími vzory? Vzory, které jste přidali, budou odebrány.
junkFiles-settings-error-empty = Nejdřív napište vzor.
junkFiles-settings-error-long = Ten vzor je příliš dlouhý.
junkFiles-settings-error-separator = Vzor je název souboru, ne složka ani cesta.
junkFiles-settings-error-invalid = Obsahuje znak, který žádný název souboru mít nemůže.
junkFiles-settings-error-everything = Odpovídal by každému souboru.
junkFiles-settings-error-executable = Programy, knihovny, ovladače a instalátory nikdy nejsou nepotřebné soubory.
junkFiles-settings-error-desktopIni = Odpovídal by souboru desktop.ini, který dává složce ikonu a název.
junkFiles-settings-error-duplicate = Ten vzor už v seznamu je.
junkFiles-settings-error-tooMany = Seznam je plný.
junkFiles-settings-error-failed = Změna nebyla uložena: { $m }
whatsNewV32-ui-title = Co je nového v Prune { $a }
whatsNewV32-ui-intro = Pár věcí, které stojí za zmínku, a kde je najdete.
whatsNewV32-ui-gotIt = Rozumím
whatsNewV32-ui-showMe = Ukázat
whatsNewV32-ui-backgroundNote = Nepotřebné soubory nechávají zálohy a protokoly být, dokud tyto vzory nezapnete.
whatsNewV32-cards-junkFiles-title = Nepotřebné soubory
whatsNewV32-cards-junkFiles-description = Najděte dočasné soubory, mezipaměti a výpisy chyb podle názvu na jednotkách a ve složkách, které vyberete, se seznamem vzorů, který můžete upravit.
whatsNewV32-cards-windowsTools-title = Nástroje Windows na jednom místě
whatsNewV32-cards-windowsTools-description = Obnovení systému, Kontrola systémových souborů, Prohlížeč událostí, Správce zařízení a další vlastní nástroje Windows, každý s řádkem o tom, k čemu slouží.
whatsNewV32-cards-hidePrograms-title = Skrytí programů ze seznamu
whatsNewV32-cards-hidePrograms-description = Skrýt ze seznamu odebere program z řádků i součtů, aniž by ho změnilo. Zobrazit skryté ho vrátí zpět.
whatsNewV32-cards-properties-title = Vlastnosti přímo ze seznamu programů
whatsNewV32-cards-properties-description = Nabídka řádku otevře okno Vlastnosti systému Windows pro spustitelný soubor programu: verze, společnost, podpisy a kompatibilita.
whatsNewV32-cards-installTraces-title = Stopy instalací s sebou
whatsNewV32-cards-installTraces-description = V okně Instalovat se sledováním exportujte jednu zaznamenanou instalaci nebo všechny do souboru a importujte ho tady nebo na jiném počítači.
whatsNewV32-cards-sizeUnits-title = Zvolte, jak se píšou velikosti
whatsNewV32-cards-sizeUnits-description = Po 1024 jako Průzkumník souborů, stejná čísla s KiB a MiB, nebo po 1000 jako výrobci disků, takže disk 1 TB ukazuje 1 TB.
whatsNewV32-cards-startupDisabled-title = Odebrání všech vypnutých položek
whatsNewV32-cards-startupDisabled-description = Jedním kliknutím odeberete všechny položky Run a zástupce ve složce Po spuštění, které jste vypnuli, jako jednu dávku s jedním Zpět.
uninstallModal-result-headline-quarantine = Přesunuto do karantény: { $items }
uninstallModal-result-headline-recycle = Odesláno do koše: { $items }
uninstallModal-result-headline-permanent = Trvale smazáno: { $items }
uninstallModal-result-freed = uvolněno
uninstallModal-result-files = Soubory
uninstallModal-result-registryKeys = Klíče registru
uninstallModal-result-tasks = Naplánované úlohy
uninstallModal-result-values =
    { $n ->
        [one] a { $n } hodnota
        [few] a { $n } hodnoty
       *[other] a { $n } hodnot
    }
uninstallModal-result-where-quarantine = Kdykoliv je obnovte z obrazovky karantény.
uninstallModal-result-where-recycle = Soubory jsou v koši. Klíče registru byly nejprve zálohovány v karanténě.
uninstallModal-result-where-permanent = Soubory nelze obnovit. Klíče registru byly nejprve zálohovány v karanténě.
whatsNewV40-cards-native-title = Nativní aplikace pro Windows
whatsNewV40-cards-native-description = Prune byl přepsán od základů. Otevírá se rychleji a používá mnohem méně paměti.
whatsNewV40-cards-programs-title = Vaše programy dříve
whatsNewV40-cards-programs-description = Aplikace ukážou mnohem dříve, co je nainstalováno, a velikosti se doplňují, jak se měří.
whatsNewV40-cards-idle-title = Na pozadí v klidu
whatsNewV40-cards-idle-description = Když se nic neděje, nechává Prune procesor na pokoji.
whatsNewV40-cards-kept-title = Všechno je tam, kde jste to nechali
whatsNewV40-cards-kept-description = Nastavení, Karanténa, zálohy a historie se přenesly z předchozí verze.
freeUp-reviewEverything = Zkontrolovat vše
freeUp-recentlyRemoved = Nedávno odstraněné
freeUp-recommendedOnly = Zobrazit jen doporučené
startup-recommended-button = Doporučené
startup-recommended-title = Vypněte, co může počkat
startup-recommended-intro = Tyto programy se spouštějí s počítačem, ale stejně dobře fungují, když je otevřete sami. Každý můžete znovu zapnout.
startup-recommended-chat = Chatovací aplikace. Zprávy přijdou, jakmile ji otevřete.
startup-recommended-games = Spouštěč her. Spustí se, když hrajete.
startup-recommended-music = Hudební aplikace. Otevře se, když chcete hudbu.
startup-recommended-turnOff = Vypnout
startup-recommended-card = Programy po spuštění, které mohou počkat: { $n }
startup-recommended-review = Zkontrolovat
settings-tabs-modules = Moduly
modules-duplicates = Najde soubory, které jsou přesnými kopiemi.
modules-quarantine = Prohlédněte si, co Prune odložil, a vraťte to. Tento přepínač nemění způsob odstraňování souborů.
uninstallModal-restorePointFirst = Nejdříve vytvořit bod obnovení
uninstallModal-restorePointToday = Windows povoluje jeden bod obnovení denně a z posledních 24 hodin už jeden existuje.
uninstallModal-protectionOff = Bod obnovení nevznikl: ochrana systému je pro disk s Windows zřejmě vypnutá. Po zapnutí bude Windows pro body obnovení využívat část místa na disku.
uninstallModal-protectionTurnOn = Zapnout ochranu systému
uninstallModal-protectionOn = Ochrana systému je zapnutá. Při další odinstalaci lze vytvořit bod obnovení.
uninstallModal-protectionFailed = Windows ji nedokázal zapnout: { $reason }
nav-brokenShortcuts = Nefunkční zástupci
nav-installer = Instalátor
modules-brokenShortcuts = Najděte zástupce, jejichž program zmizel, a opravte je nebo odeberte.
modules-installer = Najděte aplikace ve winget nebo vraťte ty uložené a zaškrtněte, co nainstalovat.
brokenShortcuts-subtitle = Zástupci na ploše, v nabídce Start a na hlavním panelu, kteří ukazují na soubor, který už neexistuje.
brokenShortcuts-sample = Ukázková data. Váš disk nebyl přečten.
brokenShortcuts-switchOn = Zapnout
brokenShortcuts-loading = Procházení zástupců…
brokenShortcuts-none = Žádní nefunkční zástupci.
brokenShortcuts-found = Nefunkční zástupci: { $count }
brokenShortcuts-refresh = Zkontrolovat znovu
brokenShortcuts-removeAll = Odebrat vše
brokenShortcuts-change = Změnit cíl
brokenShortcuts-ignore = Ignorovat
brokenShortcuts-showIgnored = Ignorované: { $count }
brokenShortcuts-stopIgnoring = Přestat ignorovat
brokenShortcuts-desktop = Plocha
brokenShortcuts-startMenu = Nabídka Start
brokenShortcuts-taskbar = Hlavní panel
brokenShortcuts-removed = Odebráno: { $count }
brokenShortcuts-changed = { $name } nyní otevírá soubor, který jste vybrali.
brokenShortcuts-error = Zástupce se nepodařilo přečíst: { $error }
brokenShortcuts-failed = Nepodařilo se: { $error }
installer-subtitle = Hledejte ve winget nebo otevřete uložený seznam, zaškrtněte aplikace a winget je nainstaluje. Prune sám žádný instalátor nestahuje.
installer-sample = Toto jsou smyšlené aplikace. Z tohoto náhledu nelze nic nainstalovat.
installer-search = Hledat ve winget
installer-find = Hledat
installer-open = Otevřít uložený seznam
installer-save = Uložit moje aplikace
installer-searching = Hledání…
installer-none = Nic nebylo nalezeno.
installer-found = Aplikace: {$count}
installer-noWinget = winget v tomto počítači není. Je součástí App Installer z Microsoft Store.
installer-checking = Zjišťuje se vydavatel…
installer-noPublisher = Neznámý vydavatel
installer-tickAll = Zaškrtnout vše
installer-install = Nainstalovat ({$count})
installer-ask = Nainstalovat zaškrtnuté aplikace ({$count})? Tím přijmete jejich licenční podmínky.
installer-cancel = Zrušit
installer-stop = Zastavit po této
installer-waiting = Čeká
installer-installing = Instaluje se…
installer-installed = Nainstalováno
installer-already = Už je nainstalováno
installer-failed = Selhalo: {$error}
installer-saved = Aplikace uložené do {$name}: {$count}. Programy, které winget nezná, v něm nejsou.
installer-done = Nainstalováno: {$installed}. Selhalo: {$failed}.
installer-error = Nepodařilo se: {$error}
guide-explain = Vysvětlit
guide-more = Více možností
guide-less = Méně možností
guide-about-dashboard = Váš počítač na první pohled: jak je disk zaplněný, v jakém je stavu a co zabírá nejvíc místa. Odsud se nic nemění.
guide-about-diskmap = Tady vidíte, které složky zabírají disk. Prohlížení nic nemění a před odstraněním se vždy zeptáme.
guide-about-applications = Toto jsou programy v tomto počítači. Odinstalace spustí vlastní odinstalátor programu a pak vyhledá, co po něm zůstalo, abyste to zkontrolovali.
guide-about-startup = Tyto se po přihlášení otevírají samy. Vypnutím se neodstraní a můžete je zase zapnout.
guide-about-deepclean = Najde soubory, které počítač už nepotřebuje. Nic se neodstraní, dokud nestisknete Vyčistit a nepotvrdíte to.
guide-about-duplicates = Najde soubory, které jsou přesnými kopiemi. Jeden z každé sady vždy zůstane.
guide-about-quarantine = Tady čeká, co Prune odstranil. Obnovením se to vrátí; smazání odsud je natrvalo.
guide-about-brokenshortcuts = Tyto zástupce vedou na něco, co už neexistuje. Odstraněním zástupce se neodstraní žádný program.
guide-about-installer = Najde aplikace a nainstaluje je správcem balíčků Windows. Každou vybíráte vy.
guide-about-settings = Jak Prune vypadá a jak se chová. Nic z toho se nedotýká vašich souborů.
