### Prune UI text. Generated from Prune 3.x by native/tools/convert-catalog.mjs,
### then kept by hand: 3.x's catalog is frozen and this file is the source now.

nav-reportBug = Fehler melden
nav-dashboard = Übersicht
nav-diskMap = Festplattenkarte
nav-applications = Anwendungen
nav-quarantine = Quarantäne
nav-settings = Einstellungen
nav-startup = Autostart
nav-duplicates = Duplikate
nav-deepClean = Gründliche Bereinigung
nav-freeUpSpace = Speicherplatz freigeben
modeChoice-title = Wie soll Prune aussehen?
modeChoice-intro = Du kannst das jederzeit in den Einstellungen ändern.
modeChoice-simple = Einfach
modeChoice-simpleAbout = Alle Ansichten, verständlich erklärt, mit sicheren Vorschlägen.
modeChoice-full = Vollständig
modeChoice-fullAbout = Alle Ansichten und alle Details, Hilfe auf Wunsch.
modeChoice-continue = Weiter
nav-landmark = Hauptnavigation
settings-language-title = Sprache
settings-language-description = Die Sprache, in der Prunes eigene Bildschirme angezeigt werden.
settings-tabs-general = Allgemein
settings-tabs-uninstall = Deinstallation
settings-tabs-cleanup = Bereinigung
settings-tabs-about = Info
settings-title = Einstellungen
settings-loading = Einstellungen werden geladen…
settings-loadError = Einstellungen konnten nicht geladen werden: { $error }
settings-saveError = Speichern fehlgeschlagen: { $error }
settings-appearance-title = Erscheinungsbild
settings-appearance-description = Wähle Hell oder Dunkel, oder lass System Windows folgen.
settings-interfaceMode-title = Modus
settings-interfaceMode-description = Einfach zeigt die alltäglichen Ansichten. Vollständig zeigt alle Ansichten und Werkzeuge.
settings-minimizeToTray-title = In den Infobereich minimieren
settings-minimizeToTray-description = Das Schließen des Fensters schickt Prune in den Infobereich, statt es zu beenden.
settings-lowPowerMode-title = Stromsparmodus
settings-lowPowerMode-description = Pausiert die Hintergrundanimation, macht die durchscheinenden Glaspanels blickdicht und verkürzt Übergänge auf fast augenblicklich. Wird bei der Installation automatisch aktiviert, wenn dieser PC vermutlich davon profitiert; du kannst es hier jederzeit ändern.
settings-updateCheck-title = Nach Updates suchen
settings-updateCheck-description = Einmal am Tag fragt Prune api.github.com, ob eine neuere Version existiert. Es ist die einzige Anfrage, die Prune an einen anderen Ort als diesen Rechner sendet, und GitHub sieht deine IP-Adresse wie jede andere Website. Wenn es eine gibt, erscheint unten in der Seitenleiste ein Update-Button, und nichts wird heruntergeladen oder installiert, bis du darauf klickst.
settings-autoInstallUpdates-title = Updates automatisch installieren
settings-autoInstallUpdates-description = Lädt eine neue Version im Hintergrund herunter und installiert sie beim nächsten Schließen von Prune, statt darauf zu warten, dass du den Update-Button klickst. Erfordert die obige Update-Prüfung.
settings-updateStatus-checking = Wird geprüft…
settings-updateStatus-loadError = Updates konnten nicht geprüft werden: { $error }
settings-updateStatus-newerAvailable = Prune { $version } ist verfügbar.
settings-updateStatus-openDownloadPage = Download-Seite öffnen
settings-updateStatus-upToDate = Du hast die neueste Version ({ $version }).
settings-updateStatus-openPageError = Seite konnte nicht geöffnet werden: { $error }
settings-showFreeSpace-title = Freien Speicherplatz auf der Festplattenkarte anzeigen
settings-showFreeSpace-description = Zeichnet den freien Speicherplatz des Laufwerks als weiteren Block, wenn du ein ganzes Laufwerk scannst, sodass jeder Ordner als Anteil des Laufwerks statt des belegten Speicherplatzes gelesen wird.
settings-deepCleanRemoval-title = Wenn die Gründliche Bereinigung Dateien entfernt
settings-deepCleanRemoval-quarantine-label = In Quarantäne verschieben (du kannst es zurückholen)
settings-deepCleanRemoval-quarantine-description = Nichts wird gelöscht. Die Dateien wandern in Prunes Quarantäne, und das Laufwerk bekommt den Speicherplatz zurück, wenn du sie leerst.
settings-deepCleanRemoval-delete-label = Sofort löschen (gibt den Speicherplatz frei, nicht rückgängig zu machen)
settings-deepCleanRemoval-delete-description = Die Dateien werden entfernt, sobald du bestätigst, der Speicherplatz ist also sofort frei. Regeln, bei denen Daten verloren gehen, fragen weiterhin vorher nach.
settings-deepCleanRemoval-deleteWarning = Bei „Sofort löschen“ lässt sich das Bereinigen nicht rückgängig machen. Geplante Bereinigungen verschieben Dateien weiterhin in die Quarantäne.
settings-deepCleanRemoval-autoQuarantineNote = Wird nicht verwendet, solange die Gründliche Bereinigung Dateien sofort löscht.
settings-autoQuarantine-title = Auto-Quarantäne
settings-autoQuarantine-description = Die Gründliche Bereinigung verschiebt, was sie entfernt, in Prunes eigene Quarantäne, wo du es zurückholen kannst. Schalte dies aus, und es wandert stattdessen in den Windows-Papierkorb — immer noch wiederherstellbar, nur an einem Ort, den du bereits zu leeren gewohnt bist.
settings-skipRecent-title = Kürzlich geänderte Dateien in Ruhe lassen
settings-skipRecent-description = Überspringt alles, was in den letzten Stunden geändert wurde. In einem Temp-Ordner sieht eine Datei, die gerade geschrieben wird, genau wie eine vor zwei Jahren verlassene aus — das verhindert, dass eine halb fertige Installation mitbereinigt wird. 0 schaltet es aus.
settings-skipRecent-hoursUnit = Stunden
settings-skipRecent-ariaLabel = Stunden, in denen kürzlich geänderte Dateien in Ruhe gelassen werden
settings-restorePointCleanup-title = Wiederherstellungspunkt vor dem Entfernen von Rückständen
settings-restorePointCleanup-description = Wird erstellt, bevor Prune die ausgewählten Rückstandsdateien und Registrierungsschlüssel entfernt, auch nach „Entfernung erzwingen“. Standardmäßig aktiviert; tut gar nichts, wenn der Computerschutz ausgeschaltet ist.
settings-hideUnavailable-title = Nicht zutreffende Reiniger ausblenden
settings-hideUnavailable-description = Der größte Teil der Liste ist für Software, die auf diesem Rechner nicht installiert ist. Das Ausblenden lässt nur das übrig, was tatsächlich hier ist.
settings-quarantineRetention-title = Aufbewahrungsdauer in der Quarantäne
settings-quarantineRetention-description = Alles, was Prune entfernt, wandert zuerst in die Quarantäne und bleibt dort, bis du sie leerst. Lege eine Anzahl von Tagen fest, um ältere Sicherungen zu verwerfen. Lass das Feld leer, um sie für immer zu behalten.
settings-quarantineRetention-neverPlaceholder = Nie
settings-quarantineRetention-daysUnit = Tage
settings-quarantineRetention-ariaLabel = Tage, für die Quarantäne-Sicherungen aufbewahrt werden
settings-quarantineMaxSize-title = Größenlimit der Quarantäne
settings-quarantineMaxSize-description = Eine Obergrenze für den gesamten Quarantäne-Ordner. Darüber werden zuerst die ältesten Sicherungen gelöscht — die neueste wird nie verworfen, sodass etwas Großes, das du gerade entfernt hast, wiederherstellbar bleibt, selbst wenn es allein schon größer als die Grenze ist. Lass das Feld leer, um keine Grenze festzulegen.
settings-quarantineMaxSize-noLimitPlaceholder = Keine Grenze
settings-quarantineMaxSize-gbUnit = GB
settings-quarantineMaxSize-ariaLabel = Maximale Quarantänegröße in Gigabyte
settings-exclusions-title = Ausschlüsse
settings-exclusions-description = Ordner und Dateitypen, die Prune in Ruhe lässt — von der Gründlichen Bereinigung übersprungen und von der Festplattenkarte ausgeschlossen — zusätzlich zu denen, die es bereits schützt: Systemvolumeninformationen, Antivirus-Quarantänen, der Komponentenspeicher und ein Dutzend andere. Ordner und Registrierungsschlüssel, die hier stehen, werden auch nach einer Deinstallation nie als Überreste angeboten.
settings-exclusions-ariaLabel = Auszuschließender Ordnerpfad, Dateityp oder Registrierungsschlüssel
settings-exclusions-add = Hinzufügen
settings-exclusions-invalidFormat = Gib einen vollständigen Ordnerpfad (D:\Games), einen Dateityp (*.iso) oder einen Registrierungsschlüssel (HKCU\Software\Vendor) ein.
settings-exclusions-formatHint = Ein vollständiger Ordnerpfad, ein Dateityp geschrieben als *.iso oder ein Registrierungsschlüssel wie HKCU\Software\Vendor
settings-exclusions-none = Nichts ausgeschlossen.
settings-exclusions-typeBadge = Typ
settings-exclusions-folderBadge = Ordner
settings-exclusions-registryBadge = Registrierung
settings-exclusions-removeAriaLabel = { $value } nicht mehr ausschließen
settings-cookiesToPreserve-title = Zu erhaltende Cookies
settings-cookiesToPreserve-description = Alles andere in der Cookie-Datei eines Browsers ist weg, sobald du sie bereinigst. Scanne, um zu sehen, was tatsächlich vorhanden ist, und kreuze an, was es wert ist, behalten zu werden.
settings-cookiesToPreserve-scanButton = Cookies scannen
settings-cookiesToPreserve-scanning = Wird gescannt…
settings-cookiesToPreserve-filterPlaceholder = Domains filtern…
settings-cookiesToPreserve-countSuffix =
    { $count ->
        [one] { $count } Cookie
       *[other] { $count } Cookies
    }
settings-cookiesToPreserve-none = Keine Cookies gefunden.
settings-cookiesToPreserve-staleBadge = Bei diesem Scan nicht gesehen
settings-cookiesToPreserve-scanErrorPrefix = Cookies konnten nicht gescannt werden: { $message }
settings-cookiesToPreserve-fileErrorsNote =
    { $count ->
        [one] { $count } Datei konnte nicht gelesen werden und wurde übersprungen.
       *[other] { $count } Dateien konnten nicht gelesen werden und wurden übersprungen.
    }
settings-cookiesToPreserve-checkboxAriaLabel = Cookies von { $domain } behalten
settings-sandboxTest-title = Sandbox-Test
settings-sandboxTest-description = Führt die echte Bereinigungs-Engine nur gegen ein Wegwerf-Temp-Verzeichnis aus — niemals gegen dein tatsächliches Temp, Windows Temp oder den Thumbnail-Cache — um zu beweisen, dass Scannen und Löschen tatsächlich funktionieren, bevor du ihnen mit echten Dateien vertraust.
settings-sandboxTest-run = Sandbox-Test ausführen
settings-sandboxTest-running = Wird ausgeführt…
settings-sandboxTest-allPassed = Alle Prüfungen bestanden
settings-sandboxTest-failed = Sandbox-Test fehlgeschlagen
settings-warningConfirmations-title = Warnbestätigungen
settings-warningConfirmations-allAsk = Jeder Reiniger, der Daten verliert, fragt vor der Ausführung nach.
settings-warningConfirmations-someSet =
    { $count ->
        [one] { $count } Reinigungswarnung ist so eingestellt, dass nicht erneut gefragt wird.
       *[other] { $count } Reinigungswarnungen sind so eingestellt, dass nicht erneut gefragt wird.
    }
settings-warningConfirmations-reset = Warnbestätigungen zurücksetzen
settings-uninstallTab-beforeHeading = Vor der Deinstallation
settings-uninstallTab-restorePointUninstall-title = Wiederherstellungspunkt vor dem Ausführen eines Deinstallationsprogramms
settings-uninstallTab-restorePointUninstall-description = Wird erstellt, bevor das eigene Deinstallationsprogramm des Programms läuft. Prune muss dafür als Administrator laufen, und Windows erlaubt nur einen pro Tag; kann er nicht erstellt werden, wird trotzdem deinstalliert, und der Dialog weist darauf hin.
settings-uninstallTab-registryBackup-title = Registrierung vor der Deinstallation sichern
settings-uninstallTab-registryBackup-description = Exportiert HKLM\SOFTWARE und HKCU\Software, meist mehrere hundert MB, und behält die neuesten 3. Kann die Sicherung nicht erstellt werden, wird die Deinstallation nicht ausgeführt.
settings-uninstallTab-deleteLockedFiles-title = Gesperrte Dateien beim nächsten Neustart löschen
settings-uninstallTab-deleteLockedFiles-description = Dateien, die noch von einem anderen Programm geöffnet sind, werden beim nächsten Neustart des Computers entfernt, statt nur als übersprungen gemeldet zu werden. Erfordert Administratorrechte, sonst werden sie weiterhin nur als übersprungen gemeldet.
settings-uninstallTab-afterHeading = Nach der Deinstallation
settings-uninstallTab-scanLeftovers-title = Nach der Deinstallation nach Rückständen scannen
settings-uninstallTab-scanLeftovers-description = Sucht nach Dateien, Registrierungsschlüsseln und geplanten Aufgaben, die der Deinstaller zurückgelassen hat. Ist die Option aus, führt Prune nur den eigenen Deinstaller des Programms aus und hört dort auf.
settings-uninstallTab-preselect-title = Standardmäßig jeden Rückstand ankreuzen
settings-uninstallTab-preselect-description = Die Überprüfung öffnet sich mit allem Gefundenen angekreuzt. Ist die Option aus, öffnet sie sich mit nichts angekreuzt, und du wählst selbst.
settings-uninstallTab-keepHistory-title = Einen Deinstallationsverlauf führen
settings-uninstallTab-keepHistory-description = Die Liste der letzten Entfernungen und des freigegebenen Speicherplatzes im Dashboard. Ist die Option aus, wird nichts Neues aufgezeichnet.
settings-uninstallTab-destinationHeading = Rückstände gehen an
settings-uninstallTab-leftoverOptions-quarantine-label = Quarantäne
settings-uninstallTab-leftoverOptions-quarantine-description = In Prunes eigene Sicherung verschoben und über den Bildschirm Quarantäne wiederherstellbar. Der Standard.
settings-uninstallTab-leftoverOptions-recycle-label = Papierkorb
settings-uninstallTab-leftoverOptions-recycle-description = Über den Windows-Papierkorb selbst wiederherstellbar und freigegeben, wenn du ihn leerst.
settings-uninstallTab-leftoverOptions-permanent-label = Dauerhaft löschen
settings-uninstallTab-leftoverOptions-permanent-description = Sofort gelöscht. Nichts wiederherzustellen.
settings-uninstallTab-permanentWarning = Rückstände werden sofort gelöscht und können nicht wiederhergestellt werden, weder aus der Quarantäne noch von anderswo. Überprüfe die Liste, bevor du sie bestätigst.
settings-uninstallTab-registryNote = Registrierungsschlüssel werden vor der Entfernung in die Quarantäne exportiert, unabhängig davon, was du wählst.
settings-about-reportTitle = Fehler melden
settings-about-reportDescription = Öffnet ein vorausgefülltes Issue auf GitHub. Prune selbst sendet nichts, und du siehst alles, bevor irgendetwas abgeschickt wird.
settings-about-reportButton = Fehler melden
settings-about-description = Ein lokales Offline-Werkzeug zum Deinstallieren und Bereinigen für Windows — erzwungenes Entfernen mit Scan nach Rückstandsdateien, sichere Quarantäne vor dem Löschen, Festplattenkartierung und ein Reiniger, der eine Vorschau zeigt, bevor er etwas entfernt.
settings-automation-title = Automatisierung
settings-automation-description = Läuft, während Prune geöffnet ist. Es kann einen schlafenden Rechner nicht aufwecken — ein Zeitfenster, das verstreicht, während der Rechner ausgeschaltet ist, wird als verpasst statt still übersprungen gemeldet und beim nächsten Öffnen der App nachgeholt.
settings-automation-scheduled = Geplant
settings-automation-off = Aus
settings-automation-howOften = Wie oft
settings-automation-day = Tag
settings-automation-at = Um
settings-automation-whatItDoes = Was es tut
settings-automation-everyDay = Jeden Tag
settings-automation-everyWeek = Jede Woche
settings-automation-measureOnly = Nur messen
settings-automation-clean = Bereinigen
settings-automation-cleanWarning = Dies entfernt Dateien, ohne dass jemand zusieht. Es führt die Reiniger aus, die die Gründliche Bereinigung empfiehlt und die tatsächlich etwas enthalten, und alles landet weiterhin in der Quarantäne — überprüfe also die obige Aufbewahrungseinstellung, bevor du dies eingeschaltet lässt.
settings-automation-nextRun = Nächster Lauf:
settings-automation-lastRun = Letzter Lauf:
settings-automation-weekdays-sunday = Sonntag
settings-automation-weekdays-monday = Montag
settings-automation-weekdays-tuesday = Dienstag
settings-automation-weekdays-wednesday = Mittwoch
settings-automation-weekdays-thursday = Donnerstag
settings-automation-weekdays-friday = Freitag
settings-automation-weekdays-saturday = Samstag
dashboard-scheduleBadge-missed =
    { $count ->
        [one] { $count } geplanter Lauf wurde verpasst, während dieser PC aus war
       *[other] { $count } geplante Läufe wurden verpasst, während dieser PC aus war
    }
dashboard-scheduleBadge-due = Ein geplanter Lauf steht an
dashboard-systemHealth-driveDetailHeading = Laufwerksdetails
dashboard-driveHealth-title = Laufwerkszustand
dashboard-driveHealth-error = Laufwerkszustand konnte nicht gelesen werden: { $message }
dashboard-driveHealth-loading = Laufwerkszustand wird gelesen…
dashboard-driveHealth-unknownStatus = Unbekannt
dashboard-driveHealth-lifeRemaining = { $percent }% Restlebensdauer
dashboard-driveHealth-poweredOn = { $hours } Std. eingeschaltet
dashboard-driveHealth-reportsStatus = Windows meldet für dieses Laufwerk: { $status }.
dashboard-driveHealth-statusUnknown = Status unbekannt
dashboard-driveHealth-needsAdmin = Verschleiß, Temperatur und Betriebsstunden erfordern Administratorrechte — Prune zeigt stattdessen keinen erfundenen Wert an.
dashboard-driveHealth-readWear = Laufwerksverschleiß lesen (Admin)
dashboard-driveHealth-waitingApproval = Warte auf Freigabe…
dashboard-driveHealth-notApproved = Nicht genehmigt — zeigt weiterhin an, was Windows meldet.
dashboard-driveHealth-noWearData = Dieses Laufwerk meldet keine Verschleißdaten, selbst als Administrator nicht.
dashboard-driveHealth-uncorrectedErrors = { $read } unkorrigierte Lese- · { $write } unkorrigierte Schreibfehler
dashboard-smart-header = Vom Laufwerk gemeldet
dashboard-smart-powerOnHours = Betriebsstunden
dashboard-smart-powerCycles = Einschaltzyklen
dashboard-smart-dataWritten = Geschriebene Daten
dashboard-smart-dataRead = Gelesene Daten
dashboard-smart-spareBlocks = Reserveblöcke
dashboard-smart-unsafeShutdowns = Unsichere Abschaltungen
dashboard-smart-mediaErrors = Medienfehler
dashboard-smart-errorLogEntries = Fehlerprotokolleinträge
dashboard-measuring = wird gemessen…
dashboard-space-drive = Laufwerk { $letter }:
dashboard-space-heading = Wohin verschwindet mein Speicherplatz?
dashboard-space-summary = { $used } belegt von { $total } · { $free } frei
dashboard-space-loading = Laufwerksspeicher wird gelesen…
dashboard-space-barLabel = Laufwerksspeicher: installierte Programme { $programs }, alles andere { $other }, frei { $free }.
dashboard-space-barLabelMeasuring = Laufwerksspeicher: { $used } belegt, { $free } frei. Die installierten Programme werden noch gemessen.
dashboard-space-legendPrograms = Installierte Programme
dashboard-space-legendOther = Alles andere
dashboard-space-legendUsed = Belegt
dashboard-space-legendFree = Frei
dashboard-space-unsized =
    { $count ->
        [one] { $count } Programm ohne Größe
       *[other] { $count } Programme ohne Größe
    }
dashboard-space-exceedsUsed = Die Programmgrößen ergeben zusammen mehr, als auf diesem Laufwerk belegt ist.
dashboard-largest-heading = Größte Programme
dashboard-largest-openApplications = Anwendungen öffnen
dashboard-largest-installedCount = { $count } installiert
dashboard-largest-measuring = Programmgrößen werden gemessen…
dashboard-largest-none = Noch kein Programm hat eine gemessene Größe.
dashboard-largest-notInList = Die übrigen { $size } stehen nicht in der Programmliste.
dashboard-largest-seeDiskMap = Sieh es dir in der Festplattenkarte an.
dashboard-quiet-scoreOf = { $score } von 100
dashboard-quiet-driveDetails = Laufwerksdetails
dashboard-quiet-junkTitle = Unnötige Dateien
dashboard-quiet-junkNotMeasured = Nicht gemessen
dashboard-quiet-junkMeasure = Messen
dashboard-quiet-junkProgress = Wird gemessen… { $scanned } von { $total }
dashboard-quiet-junkMeasuring = Wird gemessen…
dashboard-quiet-junkBasis =
    { $count ->
        [one] Über { $count } empfohlenen Reiniger
       *[other] Über { $count } empfohlene Reiniger
    }
dashboard-quiet-junkError = Unnötige Dateien konnten nicht gemessen werden: { $message }
dashboard-quiet-openDeepClean = Gründliche Bereinigung öffnen
dashboard-quiet-leftTitle = Rückstände
dashboard-quiet-leftCount =
    { $count ->
        [one] { $count } Programm
       *[other] { $count } Programme
    }
dashboard-quiet-leftNone = Keine Rückstände.
dashboard-quiet-leftReview = Prüfen
dashboard-recentActivity-title = Letzte Aktivität
dashboard-recentActivity-empty = Noch keine Deinstallationen.
dashboard-recentActivity-freed = freigegeben
diskMap-title = Festplattenkarte
diskMap-unscannedLabel = Nicht gescannt
diskMap-aggregateCell = { $count } kleinere Elemente
diskMap-subtitle = Speicherplatznutzung: Was auf diesem Laufwerk Platz belegt und wo.
diskMap-fastIndexSummary = { $count } Dateien und Ordner aus dem eigenen Index des Laufwerks gelesen.
diskMap-browsingInstant = Das Durchsuchen ist von hier aus sofort möglich.
diskMap-indexIncomplete = Ein Teil des Index konnte nicht gelesen werden, daher sind die Summen eine Untergrenze.
diskMap-scanningDrive = Laufwerk wird gescannt…
diskMap-readingDrive = Laufwerk wird gelesen…
diskMap-rescanButton = Laufwerk erneut scannen (Admin)
diskMap-fastScanButton = Schnellscan (Admin)
diskMap-loading-heading = Jeder Ordner wird gelesen unter
diskMap-loading-note = Ein Verzeichnis nach dem anderen — das ist die einzige Möglichkeit, dies ohne Administratorrechte zu tun. Ein ganzes Laufwerk kann eine Minute dauern und wird möglicherweise nicht fertig.
diskMap-loading-indexButton = Stattdessen den Laufwerksindex lesen (Admin)
diskMap-driveRootPrompt-heading = Das ganze Laufwerk lesen
diskMap-driveRootPrompt-fastTitle = Schnellscan
diskMap-driveRootPrompt-recommended = Empfohlen
diskMap-driveRootPrompt-fastExplain = Liest den Dateiindex des Laufwerks selbst: alle Dateien auf { $path } in wenigen Sekunden.
diskMap-driveRootPrompt-fastNeeds = Braucht Administratorrechte, daher zeigt Windows eine UAC-Abfrage.
diskMap-driveRootPrompt-crawlTitle = Ordner durchlaufen
diskMap-driveRootPrompt-crawlExplain = Öffnet Ordner nacheinander. Keine Berechtigung nötig.
diskMap-driveRootPrompt-crawlLimit = Am besten für einen einzelnen Ordner. Ein ganzes Laufwerk lässt sich so nicht abschließen; der Großteil erscheint als nicht gescannt.
diskMap-driveRootPrompt-crawlButton = Stattdessen Ordner durchlaufen
diskMap-scanProgress-scanning = { $path } wird gescannt
diskMap-scanProgress-filesProcessed = { $files } Dateien gescannt · { $size } verarbeitet
diskMap-scanProgress-noTotalNote = Für diesen Scan ist keine Gesamtgröße bekannt, daher gibt es keine Prozentangabe – die Zähler zeigen, was bisher gelesen wurde.
diskMap-scanProgress-indexNote = Windows meldet keinen Fortschritt, während der Laufwerksindex gelesen wird, daher gibt es keine Prozentangabe – nur die bisher vergangene Zeit.
diskMap-scanProgress-elapsed = Dauer: { $time }
diskMap-scanProgress-complete = Scan abgeschlossen
diskMap-scanProgress-completeCounts = Scan abgeschlossen – { $files } Dateien, { $size }
diskMap-scanProgress-stoppedEarly = Scan vorzeitig beendet
diskMap-scanProgress-stoppedEarlyCounts = Scan vorzeitig beendet – bisher { $files } Dateien, { $size }
diskMap-scanProgress-upToLeft = Noch bis zu { $time }
diskMap-scanProgress-aboutLeft = Noch etwa { $time }, basierend auf deinem letzten Scan
diskMap-scanProgress-takingLonger = Dauert länger als dein letzter Scan
diskMap-scanProgress-indexNoteEstimate = Windows meldet keinen Fortschritt, während der Laufwerksindex gelesen wird, daher gibt es keine Prozentangabe – diese Schätzung ist die Dauer deines letzten Scans.
diskMap-scanProgress-durationSeconds = { $n } s
diskMap-scanProgress-durationMinutes = { $m } Min. { $s } s
diskMap-scanProgress-stopping = Wird beendet …
diskMap-scanProgress-scanAgain = Erneut scannen
diskMap-scanProgress-retry = Wiederholen
diskMap-scanProgress-barLabel = Scanfortschritt
diskMap-scanFailure = „{ $path }“ konnte nicht gescannt werden: { $error }
diskMap-fastScanDeclined = Nicht genehmigt — verwendet weiterhin den Ordner-für-Ordner-Scan.
diskMap-truncated-withCoverage = Diesem Scan ist die Zeit ausgegangen: Er hat { $measured } der { $used } genutzten gemessen ({ $percent } %). Was er gemessen hat, ist real; der Rest wird als nicht gescannt angezeigt, nicht als leer.
diskMap-truncated-withoutCoverage = Diesem Scan ist die Zeit ausgegangen, bevor er das Laufwerk fertig durchsucht hat. Alles, was er tatsächlich gemessen hat, ist real, aber Ordner, die er nie erreicht hat, werden als nicht gescannt angezeigt statt als leer — lies dies nicht als vollständiges Bild dessen, was deinen Speicherplatz belegt.
diskMap-truncated-stoppedWithCoverage = Du hast diesen Scan gestoppt: Er hat { $a } von { $b } belegtem Speicherplatz erfasst ({ $c } %). Das Erfasste ist real; der Rest wird als nicht gescannt angezeigt, nicht als leer.
diskMap-truncated-stoppedWithoutCoverage = Du hast diesen Scan vorzeitig gestoppt. Das Gemessene ist real; Ordner, die er nicht erreicht hat, erscheinen als nicht gescannt, nicht als leer. Das Ergebnis zeigt daher nicht vollständig, was Speicherplatz belegt.
diskMap-truncated-rescanLink = Stattdessen einen Schnellscan ausführen
diskMap-view-tree = Baum
diskMap-view-files = Dateien
diskMap-folderTable-empty = In diesem Ordner gibt es nichts aufzulisten.
diskMap-folderTable-rowLabel = { $a } öffnen, { $b }
diskMap-folderTable-notScanned = Nicht gescannt
diskMap-folderTable-columns-folder = Ordner
diskMap-folderTable-columns-size = Größe
diskMap-folderTable-columns-items = Elemente
diskMap-folderTable-columns-files = Dateien
diskMap-folderTable-columns-folders = Ordner
diskMap-folderTable-columns-modified = Geändert
diskMap-extensionPanel-header = Nach Dateityp
diskMap-extensionPanel-typeCount = { $n } Typen
diskMap-extensionPanel-noType = kein Typ
diskMap-extensionPanel-footer = { $bytes } auf { $count } Dateien verteilt
diskMap-extensionPanel-unopenedFolders = {" "}· { $bytes } in Ordnern, die der Scan nicht geöffnet hat
diskMap-largestFiles-empty = Der Scan hat keine Dateien zum Auflisten gefunden.
diskMap-tooltip-notMeasured = { $bytes } nicht gemessen
diskMap-tooltip-aggregated = Die kleinsten Einträge in diesem Ordner, zusammengefasst.
diskMap-tooltip-unscanned = Der Scan wurde gestoppt, bevor er dies erreicht hat. Die tatsächliche Größe ist unbekannt.
diskMap-rowActionsLabel = Aktionen für { $a }
diskMap-cellOpenLabel = { $name } öffnen
diskMap-contextMenu-openInExplorer = Im Explorer öffnen
diskMap-contextMenu-copyPath = Pfad kopieren
diskMap-contextMenu-moveToQuarantineMenu = In Quarantäne verschieben…
diskMap-toasts-moved = In Quarantäne verschoben: { $name }
diskMap-toasts-restoreHint = Über den Bildschirm Quarantäne wiederherstellen.
diskMap-toasts-pathCopied = Pfad kopiert.
diskMap-toasts-copyFailed = Dieser Pfad konnte nicht kopiert werden.
diskMap-toasts-moveFailed = Dies konnte nicht verschoben werden.
diskMap-removeModal-label = In Quarantäne verschieben
diskMap-removeModal-heading = Dies in Quarantäne verschieben?
diskMap-removeModal-note = Es wird verschoben, nicht gelöscht — jederzeit über den Bildschirm Quarantäne wiederherstellbar.
diskMap-removeModal-folder = Ordner
diskMap-removeModal-file = Datei
diskMap-removeModal-cancel = Abbrechen
applications-loading = Installierte Programme werden gelesen…
applications-loadError = Programme konnten nicht geladen werden: { $error }
applications-search-placeholder = Anwendungen durchsuchen…
applications-search-label = Anwendungen durchsuchen
applications-filters-all = Alle
applications-filters-unused = Ungenutzt
applications-filters-store = Store
applications-filters-extensions = Erweiterungen
applications-filters-broken = Rückstände
applications-filters-storeCount = Store ({ $n })
applications-filters-extensionsCount = Erweiterungen ({ $n })
applications-filters-brokenCount = Rückstände ({ $n })
applications-filters-chocolatey = Chocolatey
applications-filters-unregistered = Nicht registriert
applications-filters-windows = Windows
applications-filters-chocolateyCount = Chocolatey ({ $n })
applications-filters-unregisteredCount = Nicht registriert ({ $n })
applications-filters-windowsCount = Windows ({ $n })
applications-filters-unsigned = Unsigniert
applications-filters-unsignedCount = Unsigniert ({ $n })
applications-filters-otherUsers = Andere Konten
applications-filters-otherUsersCount = Andere Konten ({ $n })
applications-columns-application = Anwendung
applications-columns-size = Größe
applications-columns-version = Version
applications-columns-type = Typ
applications-columns-installed = Installiert
applications-columns-new = Neu
applications-columns-company = Unternehmen
applications-columns-website = Website
applications-badges-broken = Rückstände
applications-badges-running = Läuft
applications-badges-store = Store
applications-badges-disabled = Deaktiviert
applications-badges-unused = Ungenutzt
applications-selectRow = { $name } auswählen
applications-selectAll = Alle angezeigten auswählen
applications-clearSelection = Auswahl aufheben
applications-retry = Wiederholen
applications-reveal-button = Ordner
applications-reveal-notFound = Nicht gefunden
applications-reveal-ariaLabel = Ordner für { $name } öffnen
applications-viaBrowser = über den Browser
applications-inWindows-button = In Windows
applications-inWindows-ariaLabel = Windows-Einstellungen öffnen — Windows erlaubt es nicht, { $name } von hier zu entfernen
applications-uninstall = Deinstallieren
applications-forceRemove = Entfernung erzwingen
applications-openFolder = Ordner öffnen
applications-copyUninstallCommand = Deinstallationsbefehl kopieren
applications-commandCopied = Deinstallationsbefehl kopiert.
applications-unusedDefinition = Als zuletzt nicht verwendet markiert. Prune führt keinen eigenen Startverlauf, prüfe also, bevor du etwas aus dieser Liste entfernst.
applications-copyFailed = Kopieren fehlgeschlagen.
applications-empty-plain = Nichts entspricht der Suche.
applications-empty-noPrograms = Es konnten keine installierten Programme gefunden werden. Das ist bei einer echten Windows-Installation ungewöhnlich — versuche es erneut.
applications-empty-withQuery = Keine Treffer für „{ $query }“.
applications-empty-withFilter = Keine Treffer in { $filterLabel }.
applications-empty-withQueryAndFilter = Keine Treffer für „{ $query }“ in { $filterLabel }.
applications-empty-hiddenCount = { $count } Einträge sind durch den aktuellen Filter ausgeblendet.
applications-empty-clear = Suche und Filter zurücksetzen
applications-footer-selected = { $count } ausgewählt
applications-footer-unknownSizes = + { $count } unbekannter Größe
applications-footer-clear = Abwählen
applications-footer-uninstallCount =
    { $count ->
        [one] { $count } Programm deinstallieren
       *[other] { $count } Programme deinstallieren
    }
applications-footer-installations = Installationen: { $count }
applications-footer-showingOf = { $shown } von { $total } angezeigt
applications-footer-newInDays = { $count } neu in { $days } Tagen
applications-footer-total = gesamt
applications-batchReasons-orphaned = Der Deinstaller ist defekt — verwende stattdessen Entfernung erzwingen.
applications-batchReasons-extension = Browsererweiterungen werden aus dem Browser selbst entfernt.
applications-batchReasons-storeNoPackage = Diese Store-App hat keinen Paketnamen zum Entfernen.
applications-batchReasons-storeProtected = Windows kennzeichnet diese App als Teil des Systems und erlaubt keine Entfernung.
applications-batchReasons-storeUnknown = Windows hat nicht angegeben, ob diese App entfernt werden kann, daher wird sie aus dem Stapel ausgeschlossen.
applications-batchReasons-noCommand = Für dieses Programm ist kein Deinstallationsbefehl registriert.
applications-batchReasons-chocolatey = Chocolatey-Pakete werden einzeln über Chocolatey entfernt.
applications-batchReasons-unregistered = Nicht registrierte Programme werden einzeln mit Erzwungene Deinstallation entfernt.
applications-batchReasons-windows = Windows-Features und -Updates werden einzeln geändert, jeweils nach einem Wiederherstellungspunkt.
applications-batchReasons-otherUser = Programme eines anderen Kontos werden einzeln mit der erzwungenen Deinstallation entfernt.
applications-storeRemoveDialog-heading = { $name } entfernen?
applications-storeRemoveDialog-body = Dadurch wird die App für dein Konto entfernt, zusammen mit ihren Einstellungen und gespeicherten Daten. Anders als alles andere, was Prune entfernt, wandert sie nicht in die Quarantäne und kann von hier aus nicht wiederhergestellt werden — um sie zurückzubekommen, muss sie erneut aus dem Microsoft Store installiert werden.
applications-storeRemoveDialog-cancel = Abbrechen
applications-storeRemoveDialog-close = Schließen
applications-storeRemoveDialog-removeApp = App entfernen
applications-storeRemoveDialog-removing = Wird entfernt…
quarantine-title = Quarantäne
quarantine-loading = Quarantäne wird geladen…
quarantine-loadError = Quarantäne konnte nicht geladen werden: { $error }
quarantine-summary-phrase =
    { $atLeast ->
        [true] { $count } Stapel · mindestens { $total } in Quarantäne
       *[false] { $count } Stapel · { $total } in Quarantäne
    }
quarantine-summary-withLimit =
    { $atLeast ->
        [true] { $count } Stapel · mindestens { $total } von { $max } in Quarantäne
       *[false] { $count } Stapel · { $total } von { $max } in Quarantäne
    }
quarantine-summary-unmeasuredSuffix = {" "}· { $count } ungemessen
quarantine-overCapWarning = Über dem Limit von { $max }. Die neueste Sicherung wird nie entfernt, um Platz zu schaffen, daher bleibt diese, bis du sie wiederherstellst oder löschst.
quarantine-emptyButton = Quarantäne leeren
quarantine-confirmEmptyPrompt = Jeden Stapel dauerhaft löschen?
quarantine-cancel = Abbrechen
quarantine-confirm = Bestätigen
quarantine-emptying = Wird geleert…
quarantine-empty-heading = Nichts in der Quarantäne.
quarantine-empty-bodyBoth = Alles, was eine Deinstallation oder eine Gründliche Bereinigung entfernt, landet zuerst hier. Es bleibt, bis du es leerst, sodass eine versehentlich entfernte Datei immer wiederherstellbar ist.
quarantine-empty-bodyDeepCleanOnly = Alles, was eine Gründliche Bereinigung entfernt, landet zuerst hier — es bleibt, bis du es leerst. Überreste einer Deinstallation wandern direkt in den Papierkorb oder werden endgültig gelöscht; ändere das unter Einstellungen → Deinstallation.
quarantine-empty-bodyUninstallOnly = Alles, was Überreste einer Deinstallation entfernen, landet zuerst hier — es bleibt, bis du es leerst. Die Gründliche Bereinigung löscht Dateien sofort oder schickt sie in den Papierkorb; ändere das unter Einstellungen → Bereinigung.
quarantine-empty-bodyNeither = Gerade landet hier nichts. Die Gründliche Bereinigung löscht sofort, und Überreste einer Deinstallation wandern direkt in den Papierkorb oder werden endgültig gelöscht — stelle eins von beidem in den Einstellungen wieder auf Quarantäne, wenn du eine rückgängig machbare Entfernung willst.
quarantine-deleteConfirmPrompt = Für immer löschen?
quarantine-restore = Wiederherstellen
quarantine-restoring = Wird wiederhergestellt…
quarantine-deletePermanently = Dauerhaft löschen
quarantine-deleteBatch = Stapel löschen
quarantine-deleteAll = Alle { $n } löschen
quarantine-restored = { $name } wiederhergestellt.
quarantine-showAllFiles = Alle { $n } Dateien anzeigen
quarantine-showFewerFiles = Weniger Dateien anzeigen
quarantine-deleting = Wird gelöscht…
startup-title = Autostart
startup-subtitle = Die Run-Schlüssel und Autostart-Ordner, die Windows bei der Anmeldung liest, gruppiert danach, wo sie sich befinden — das entscheidet, wen ein Eintrag betrifft und was zum Entfernen nötig ist. Ein Eintrag, dessen Datei fehlt, wurde von einem unsauber deinstallierten Programm zurückgelassen, und Windows versucht ihn weiterhin bei jeder Anmeldung zu starten.
startup-loading = Autostart-Einträge werden gelesen…
startup-loadError = Die Autostart-Einträge konnten nicht gelesen werden: { $error }
startup-empty-heading = Nichts läuft bei der Anmeldung.
startup-empty-body = Prune hat die Run- und RunOnce-Schlüssel in beiden Registrierungs-Hives und beiden Autostart-Ordnern geprüft. Ein Programm, das sich später selbst hinzufügt, erscheint hier.
startup-counts-total =
    { $n ->
        [one] { $n } Eintrag
       *[other] { $n } Einträge
    }
startup-counts-enabled = { $n } aktiviert
startup-counts-runningNow =
    { $n ->
        [one] { $n } läuft gerade
       *[other] { $n } laufen gerade
    }
startup-counts-broken =
    { $n ->
        [one] { $n } zeigt auf eine fehlende Datei
       *[other] { $n } zeigen auf eine fehlende Datei
    }
startup-columns-name = Autostart-Name
startup-columns-command = Startpfad
startup-columns-description = Beschreibung
startup-columns-publisher = Herausgeber
startup-columns-status = Status
startup-switchAriaLabel = { $name } bei der Anmeldung ausführen
startup-copyPath = Pfad kopieren
startup-pathCopied = Pfad kopiert.
startup-copyFailed = Das konnte nicht kopiert werden.
startup-status-invalid = Ungültig
startup-status-running = Läuft
startup-status-notChecked = Nicht geprüft
startup-status-off = Aus
startup-status-notRunning = Läuft nicht
startup-groups-Startup_20_folder_7c_machine = Autostart-Ordner für alle Benutzer
startup-groups-Startup_20_folder_7c_user = Autostart-Ordner des aktuellen Benutzers
startup-groups-Run_7c_user = Registrierung: HKCU Run
startup-groups-Run_7c_machine = Registrierung: HKLM Run
startup-groups-Run_20__28_32_2d_bit_29__7c_machine = Registrierung: HKLM Run (32-Bit)
startup-groups-RunOnce_7c_user = Registrierung: HKCU RunOnce
startup-groups-RunOnce_7c_machine = Registrierung: HKLM RunOnce
startup-groups-RunOnce_20__28_32_2d_bit_29__7c_machine = Registrierung: HKLM RunOnce (32-Bit)
startup-groups-Run_20__28_policy_29__7c_user = Registrierung: HKCU Policies\Explorer\Run
startup-groups-Run_20__28_policy_29__7c_machine = Registrierung: HKLM Policies\Explorer\Run
startup-groupEnabledOf = { $enabledCount } von { $total } aktiviert
startup-groupAdminNote = Das Ändern erfordert Administratorrechte
startup-footerNote = Das Deaktivieren eines Eintrags speichert die Entscheidung in StartupApproved, demselben Ort, den Windows' eigene Autostart-Einstellungen und der Task-Manager lesen und schreiben. Nichts wird gelöscht: Der Run-Wert oder die Verknüpfung bleibt genau dort, wo er ist, sodass die Änderung von hier oder von einer der beiden anderen Stellen rückgängig gemacht werden kann.
startup-remove-button = Entfernen
startup-remove-removing = Wird entfernt…
startup-remove-toast = { $name } entfernt.
startup-footerNoteSystem = Eine geplante Aufgabe wird an der Aufgabe selbst ausgeschaltet, und ein Dienst wird auf manuellen Start gestellt, sodass alles, was ihn braucht, ihn weiterhin starten kann. Beide werden auf dieselbe Weise wieder eingeschaltet.
startup-removeInvalid-button = { $n } ungültige entfernen
startup-removeInvalid-removing = Wird entfernt…
startup-removeInvalid-toast =
    { $n ->
        [one] { $n } ungültiger Eintrag entfernt.
       *[other] { $n } ungültige Einträge entfernt.
    }
startup-removeInvalid-batchName = Ungültige Autostart-Einträge
startup-search-placeholder = Nach Name, Pfad oder Herausgeber filtern
startup-search-noMatches = Keine Einträge passen zu „{ $query }“.
startup-menu-more = Weitere Aktionen für { $name }
startup-menu-run = Jetzt ausführen
startup-menu-end = Prozess beenden
startup-menu-openLocation = Speicherort öffnen
startup-menu-openFolder = Übergeordneten Ordner öffnen
startup-menu-copyPath = Startpfad kopieren
startup-menu-remove = Entfernen
startup-menu-started = { $name } gestartet.
startup-menu-ended = { $name } beendet.
startup-menu-failed = Das hat nicht funktioniert: { $error }
startup-add-button = Eintrag hinzufügen…
startup-add-title = Autostart-Eintrag hinzufügen
startup-add-name = Name
startup-add-command = Programm
startup-add-commandHint = Das zu startende Programm, gefolgt von eventuellen Argumenten.
startup-add-browse = Durchsuchen…
startup-add-scope = Starten für
startup-add-user = Diesen Benutzer
startup-add-machine = Alle Benutzer
startup-add-machineNote = Hinzufügen für alle Benutzer fragt nach Administratorrechten.
startup-add-kind = Startet
startup-add-run = Bei jeder Anmeldung
startup-add-runOnce = Nur bei der nächsten Anmeldung
startup-add-folder = Verknüpfung im Startup-Ordner
startup-add-cancel = Abbrechen
startup-add-confirm = Eintrag hinzufügen
startup-add-adding = Wird hinzugefügt…
startup-add-added = { $name } hinzugefügt.
startup-export-button = Exportieren
startup-export-csv = CSV-Tabelle
startup-export-html = Webseite
startup-export-txt = Nur-Text
startup-export-title = Autostart-Einträge
startup-export-location = Speicherort
startup-removeDisabled-button = { $n } deaktivierte entfernen
startup-removeDisabled-removing = Wird entfernt…
startup-removeDisabled-toast =
    { $n ->
        [one] { $n } deaktivierter Eintrag entfernt.
       *[other] { $n } deaktivierte Einträge entfernt.
    }
startup-removeDisabled-batchName = Deaktivierte Autostart-Einträge
duplicates-title = Doppelte Dateien
duplicates-subtitle = Dateien, die Byte für Byte identisch sind, nicht nur gleich groß. Richte es auf einen Ordner, in dem du tatsächlich Dinge aufbewahrst — ein ganzes Laufwerk zu lesen, um es mit sich selbst zu vergleichen, dauert weit länger, als es wert ist, und findet meist nur Kopien, die der Rechner selbst von seinen eigenen Dateien anlegt.
duplicates-folderPlaceholder = Ordnerpfad, zum Beispiel { $a }
duplicates-stoppedNote = Gestoppt – es wurde nichts verglichen.
duplicates-recent-heading = Zuletzt verwendete Ordner
duplicates-folderInputAriaLabel = Ordner, in dem nach Duplikaten gesucht werden soll
duplicates-stop = Stopp
duplicates-findButton = Duplikate finden
duplicates-compareNote = Vergleicht zuerst Größen, dann eine Stichprobe, dann die ganze Datei — die meisten Dateien werden also nie gelesen.
duplicates-reading = { $folder } wird gelesen
duplicates-readingNote = Zuerst Größen, dann eine 64-KB-Stichprobe von allem mit gleicher Größe, dann der vollständige Inhalt von allem, was noch übereinstimmt.
duplicates-empty-heading = Keine doppelten Dateien hier.
duplicates-empty-scanned = { $count } Dateien verglichen.
duplicates-empty-truncatedSuffix = {" "}Der Scan wurde vorzeitig abgebrochen, das ist also nicht der ganze Ordner.
duplicates-summarySets =
    { $count ->
        [one] { $count } Gruppe
       *[other] { $count } Gruppen
    }
duplicates-recoverable = { $formatted } einsparbar
duplicates-keepOldest = Älteste behalten
duplicates-keepNewest = Neueste behalten
duplicates-clear = Abwählen
duplicates-truncatedWarning = Der Scan wurde vorzeitig abgebrochen, es könnte also mehr Gruppen geben als diese.
duplicates-tags-keep = Behalten
duplicates-tags-toQuarantine = In Quarantäne
duplicates-group-identicalCopies = { $count } identische Kopien · je { $size }
duplicates-group-allTickedWarning = Jede Kopie in dieser Gruppe ist markiert — wähle eine ab, um sie zu behalten.
duplicates-footer-selected = { $count } ausgewählt · { $formatted }
duplicates-footer-moving = Wird verschoben…
duplicates-footer-wouldLose =
    { $count ->
        [one] { $count } Gruppe würde jede Kopie verlieren
       *[other] { $count } Gruppen würden jede Kopie verlieren
    }
duplicates-footer-moveButton = Auswahl in Quarantäne verschieben
duplicates-modal-label = Duplikate in Quarantäne verschieben
duplicates-modal-heading =
    { $count ->
        [one] { $count } Kopie in Quarantäne verschieben?
       *[other] { $count } Kopien in Quarantäne verschieben?
    }
duplicates-modal-body = Sobald du die Quarantäne leerst, werden { $a } frei. Jede Gruppe behält mindestens eine Kopie, und nichts wird gelöscht – in der Quarantäne kannst du alles wiederherstellen.
duplicates-modal-cancel = Abbrechen
duplicates-modal-confirmButton = In Quarantäne verschieben
duplicates-toasts-moved =
    { $count ->
        [one] { $count } Kopie in Quarantäne verschoben.
       *[other] { $count } Kopien in Quarantäne verschoben.
    }
duplicates-toasts-restoreHint = Stelle sie über den Bildschirm Quarantäne wieder her.
duplicates-toasts-failed =
    { $count ->
        [one] { $count } konnte nicht verschoben werden.
       *[other] { $count } konnten nicht verschoben werden.
    }
duplicates-toasts-failedDetail = Sie sind möglicherweise geöffnet oder auf einem anderen Laufwerk.
deepClean-title = Gründliche Bereinigung
deepClean-subtitle = Jeder Cache, jedes Protokoll, jeder Dump und jeder Rückstand, den Prune finden kann, auf diesem Rechner gemessen statt geschätzt. Nichts wird sofort gelöscht — alles, was die Reinigung mitnimmt, wandert zuerst in die Quarantäne, wo du es zurückholen kannst.
deepClean-subtitleDelete = Jeder Cache, jedes Protokoll, jeder Dump und jeder Rückstand, den Prune finden kann, auf diesem Rechner gemessen statt geschätzt. Bereinigen löscht, was du ankreuzt, sofort und gibt den Speicherplatz frei. Das lässt sich nicht rückgängig machen.
deepClean-scanLog-header = Scan-Ausgabe
deepClean-scanLog-scanningAnnounce = { $total } Orte werden gescannt.
deepClean-scanLog-finishedAnnounce = Scan abgeschlossen. { $scanned } von { $total } Orten gemessen.
deepClean-scanLog-searching = Dein Profil wird durchsucht… { $items } Elemente geprüft
deepClean-scanLog-wiping = Nullen werden geschrieben… { $written } von { $total }
deepClean-scanLog-starting = Wird gestartet…
deepClean-scanLog-idle = Klicke auf Vorschau, um zu messen, was sich bereinigen lässt.
deepClean-emptyState = Noch nichts gescannt.
deepClean-scanErrorPrefix = Scan fehlgeschlagen: { $error }
deepClean-cleanErrorPrefix = Reinigung fehlgeschlagen: { $error }
deepClean-cleanupComplete = Bereinigung abgeschlossen.
deepClean-cleanupStopped = Bereinigung gestoppt.
deepClean-resultFreed = { $formatted } freigegeben
deepClean-resultMoved = { $formatted } in die Quarantäne verschoben. Der Speicherplatz wird frei, wenn du sie leerst.
deepClean-resultRecycled = { $formatted } in den Papierkorb verschoben. Der Speicherplatz wird frei, wenn du ihn leerst.
deepClean-openQuarantine = Quarantäne öffnen
deepClean-resultWiped = { $size } an Nullen über den freien Speicherplatz geschrieben und anschließend gelöscht. Es wurde kein Speicherplatz freigegeben.
deepClean-resultWipeStopped = Abgebrochen, nachdem { $size } an Nullen in den freien Speicherplatz geschrieben wurden. Die Fülldatei wurde gelöscht.
deepClean-resultLockedSuffix =
    { $count ->
        [one] {" "}— { $count } gesperrte Datei übersprungen
       *[other] {" "}— { $count } gesperrte Dateien übersprungen
    }
deepClean-needsAdminBanner =
    { $count ->
        [one] { $count } Element benötigt Administratorrechte zum Messen und Bereinigen.
       *[other] { $count } Elemente benötigen Administratorrechte zum Messen und Bereinigen.
    }
deepClean-cleanAsAdmin = Als Administrator bereinigen
deepClean-before-body = Prune misst jede Kategorie tatsächlich auf der Festplatte, statt zu schätzen. Das dauert etwa eine halbe Minute.
deepClean-before-scanning = Wird gescannt…
deepClean-before-preview = Vorschau
deepClean-hiddenNote =
    { $count ->
        [one] { $count } Reiniger ausgeblendet, weil die Software nicht installiert ist. Einstellungen › Bereinigung, um ihn anzuzeigen.
       *[other] { $count } Reiniger ausgeblendet, weil die Software nicht installiert ist. Einstellungen › Bereinigung, um sie anzuzeigen.
    }
deepClean-footer-totalLabel = Gesamt freizugebender Speicherplatz:
deepClean-footer-notMeasuredYet = noch nicht gemessen
deepClean-footer-previewFirst = Sieh dir zuerst die Vorschau an, was freigegeben wird.
deepClean-footer-unmeasuredSuffix = {" "}· { $count } nicht gemessen
deepClean-footer-modeQuarantine = Verschiebt in die Quarantäne.
deepClean-footer-modeRecycle = Verschiebt in den Papierkorb.
deepClean-footer-modeDelete = Löscht sofort.
deepClean-footer-selectEverything = Alles auswählen
deepClean-footer-clear = Abwählen
deepClean-footer-selectedCount = { $count } ausgewählt
deepClean-confirm-prompt =
    { $sizeKnown ->
        [true] { $count ->
            [one] { $count } Element ({ $formatted }) in Quarantäne verschieben?
           *[other] { $count } Elemente ({ $formatted }) in Quarantäne verschieben?
        }
       *[false] { $count ->
            [one] { $count } Element (Größe nicht gemessen) in Quarantäne verschieben?
           *[other] { $count } Elemente (Größe nicht gemessen) in Quarantäne verschieben?
        }
    }
deepClean-confirm-cancel = Abbrechen
deepClean-confirm-confirmButton = In Quarantäne verschieben
deepClean-confirm-promptDelete =
    { $sizeKnown ->
        [true] { $count ->
            [one] { $count } Element ({ $formatted }) sofort löschen? Das lässt sich nicht rückgängig machen.
           *[other] { $count } Elemente ({ $formatted }) sofort löschen? Das lässt sich nicht rückgängig machen.
        }
       *[false] { $count ->
            [one] { $count } Element (Größe nicht gemessen) sofort löschen? Das lässt sich nicht rückgängig machen.
           *[other] { $count } Elemente (Größe nicht gemessen) sofort löschen? Das lässt sich nicht rückgängig machen.
        }
    }
deepClean-confirm-deleteButton = Sofort löschen
deepClean-confirm-promptRecycle =
    { $sizeKnown ->
        [true] { $count ->
            [one] { $count } Element ({ $formatted }) in den Papierkorb verschieben?
           *[other] { $count } Elemente ({ $formatted }) in den Papierkorb verschieben?
        }
       *[false] { $count ->
            [one] { $count } Element (Größe nicht gemessen) in den Papierkorb verschieben?
           *[other] { $count } Elemente (Größe nicht gemessen) in den Papierkorb verschieben?
        }
    }
deepClean-confirm-recycleButton = In den Papierkorb verschieben
deepClean-confirm-wipeNote = Enthält das Überschreiben des freien Speicherplatzes, was Stunden dauern kann.
deepClean-confirm-cleaning = Wird bereinigt…
deepClean-wipe-title = Freien Speicherplatz überschreiben
deepClean-wipe-body = Dabei wird der freie Speicherplatz auf dem Laufwerk mit Nullen überschrieben und die Fülldatei anschließend gelöscht, sodass früher gelöschte Dateien nicht mehr wiederhergestellt werden können. Es wird kein Speicherplatz freigegeben.
deepClean-wipe-ssdWarning = Auf einer SSD mit TRIM bringt das nichts und erhöht den Schreibverschleiß. Nutze es auf einer Festplatte oder wenn du weißt, dass du es brauchst.
deepClean-wipe-driveLine = Laufwerk: { $drive }
deepClean-wipe-writeLine = Es werden etwa { $size } geschrieben.
deepClean-wipe-timeLine = Etwa { $duration }, hochgerechnet aus einem Schreibtest von einer Sekunde mit { $speed }. Das Laufwerk wird langsamer, je voller es wird, daher kann es länger dauern.
deepClean-wipe-duration =
    { $hours ->
        [0] { $minutes } min
       *[other] { $hours } h { $minutes } min
    }
deepClean-wipe-reserveLine = { $size } bleiben immer frei, damit Windows weiter funktioniert.
deepClean-wipe-stopNote = Stopp beendet den Vorgang sofort und löscht die Fülldatei.
deepClean-wipe-measuring = Laufwerk wird gemessen…
deepClean-wipe-estimateFailed = Das Laufwerk konnte nicht gemessen werden: { $error }
deepClean-wipe-cancel = Abbrechen
deepClean-wipe-confirm = Zu dieser Bereinigung hinzufügen
deepClean-stop = Stopp
deepClean-rescan = Erneut scannen
deepClean-clean = Bereinigen
deepClean-tree-selectCategoryAriaLabel = Alles unter { $category } auswählen
deepClean-tree-atLeast = mindestens { $size }
deepClean-tree-longRunning = Dauert lange
deepClean-tree-losesData = Datenverlust
deepClean-tree-needsAdmin = benötigt Administrator
deepClean-tree-notInstalled = nicht installiert
deepClean-tree-filterPlaceholder = Reiniger filtern…
deepClean-tree-filterNone = Kein Reiniger passt zu diesem Filter.
deepClean-tree-selectedOfTotal = { $n } von { $total } ausgewählt
deepClean-warning-title = { $label } aktivieren
deepClean-warning-remember = Meine Wahl für { $label } merken
deepClean-warning-fallbackBody = Diese Option entfernt Daten, die du vielleicht behalten möchtest.
deepClean-warning-cancel = Abbrechen
deepClean-warning-enableAnyway = Trotzdem aktivieren
deepClean-log-scan-partial = { $size }, teilweise
deepClean-log-scan-nothingToMeasure = nichts zu messen
deepClean-log-scan-needsAdmin = benötigt Administrator
deepClean-log-scan-notInstalled = nicht installiert
deepClean-log-scan-empty = leer
deepClean-log-execute-delete = { $name } löschen
deepClean-log-execute-wipe = Überschreiben: { $name }
deepClean-log-execute-wiped = { $size } geschrieben
deepClean-log-execute-wipeStopped = nach { $size } abgebrochen
deepClean-log-execute-quarantine = { $name } in die Quarantäne
deepClean-log-execute-recycle = { $name } in den Papierkorb
deepClean-log-execute-clear = { $name } leeren
deepClean-log-execute-compact = { $name } verdichten
deepClean-log-execute-trim = { $name } kürzen
deepClean-log-execute-registryEntries = Registrierungseinträge: { $n }
deepClean-log-execute-alreadyAbsent = bereits nicht vorhanden
deepClean-log-execute-skipped = { $n } übersprungen
deepClean-log-execute-alreadyEmpty = bereits leer
deepClean-log-execute-locked = { $n } gesperrt
deepClean-log-execute-lockedAfterSize = { $size }, { $n } gesperrt
deepClean-locked-message =
    { $count ->
        [one] { $count } gesperrte Datei übersprungen.
       *[other] { $count } gesperrte Dateien übersprungen.
    }
deepClean-locked-detail = Schließe die Apps, die sie verwenden, und bereinige erneut.
leftoverReview-groups-files = Dateien und Ordner
leftoverReview-groups-registryKeys = Registrierungsschlüssel
leftoverReview-groups-scheduledTasks = Geplante Aufgaben
leftoverReview-notRemoved = gefunden, nicht entfernt
leftoverReview-checkFailed = { $label } konnte nicht überprüft werden.
leftoverReview-itemNote-valueOnly = Nur der Wert „{ $valueName }“ — der Schlüssel, in dem er sich befindet, wird geteilt und bleibt bestehen
leftoverReview-itemNote-uninstallEntry = Eintrag unter „Programme und Features“
leftoverReview-destinations-quarantine-text = Ausgewählte Elemente werden in die Quarantäne verschoben, von wo aus du sie wiederherstellen kannst.
leftoverReview-destinations-quarantine-button = Auswahl entfernen
leftoverReview-destinations-recycle-text = Ausgewählte Dateien werden in den Papierkorb verschoben. Registrierungsschlüssel werden vor dem Entfernen gesichert.
leftoverReview-destinations-recycle-button = Auswahl entfernen
leftoverReview-destinations-permanent-text = Ausgewählte Dateien werden endgültig gelöscht und können nicht wiederhergestellt werden. Registrierungsschlüssel werden vor dem Entfernen gesichert.
leftoverReview-destinations-permanent-button = Endgültig löschen
leftoverReview-clean = Keine Rückstände gefunden — saubere Deinstallation.
leftoverReview-done = Fertig
leftoverReview-foundWarning =
    { $count ->
        [one] { $count } Rückstand gefunden, den der Deinstaller übersehen hat. Vor dem Entfernen prüfen.
       *[other] { $count } Rückstände gefunden, die der Deinstaller übersehen hat. Vor dem Entfernen prüfen.
    }
leftoverReview-excludedNote =
    { $count ->
        [one] { $count } Ordner ausgelassen, da er sich in deinen Ausnahmen befindet.
       *[other] { $count } Ordner ausgelassen, da sie sich in deinen Ausnahmen befinden.
    }
leftoverReview-registryExcludedNote = Registrierungsschlüssel ausgelassen, weil sie in deinen Ausschlüssen stehen: { $count }.
leftoverReview-itemsSelected = Elemente ausgewählt
leftoverReview-reclaimable = einsparbar
leftoverReview-skip = Überspringen
leftoverReview-selectAll = Alle auswählen
leftoverReview-clearAll = Leeren
leftoverReview-noneSelectedHint = Hake mindestens ein Element oben an, oder klicke auf Überspringen.
uninstallModal-titleForce = Entfernung von { $name } erzwingen
uninstallModal-titleNormal = { $name } deinstallieren
uninstallModal-close = Schließen
uninstallModal-stillWaiting = Warte noch auf den Deinstaller. Du kannst dieses Fenster schließen; der Deinstaller läuft weiter, und Prune scannt nicht nach Rückständen.
uninstallModal-runningWarning = { $name } läuft gerade. Schließe es zuerst — ein Deinstaller schlägt bei einem geöffneten Programm meist fehl und kann Dateien hinterlassen, die der nächste Start neu erstellt.
uninstallModal-orphanedWarning = { $reason } Windows wird es weiterhin auflisten, bis der Eintrag entfernt wird.
uninstallModal-stillInstalledWarning = Prune hat das Deinstallationsprogramm von { $name } ausgeführt, aber es ist noch installiert.
uninstallModal-doneStats-folders = Ordner
uninstallModal-doneStats-files = Dateien
uninstallModal-doneStats-registryKeys = Registrierungsschlüssel
uninstallModal-doneStats-registryValues = Registrierungswerte
uninstallModal-brokenIntro = Prune sucht nach Dateien und Registrierungsschlüsseln, die diesem Namen entsprechen, einschließlich seines Eintrags unter „Programme und Features“, und zeigt dir alles, bevor etwas entfernt wird.
uninstallModal-searchForLabel = Suchen nach
uninstallModal-searchHint = Übernommen aus „{ $name }“ ohne Versionsnummer — Installationsprogramme benennen Ordner nach dem Produkt, nicht nach der Version. Bearbeite es, wenn die Ergebnisse falsch aussehen.
uninstallModal-scanFailed = Scan fehlgeschlagen: { $error }
uninstallModal-searchButton = Nach Rückständen suchen
uninstallModal-normalIntro = Dies führt den mitgelieferten Deinstaller von { $name } aus und scannt anschließend nach allem, was zurückbleibt.
uninstallModal-uninstallFailed = Deinstallation fehlgeschlagen: { $error }
uninstallModal-startButton = Deinstallation starten
uninstallModal-noWorkingUninstaller = Kein funktionierender Deinstaller — es wird stattdessen nach Namen gesucht
uninstallModal-noUninstallCommand = Kein Deinstallationsbefehl registriert
uninstallModal-progress-runningNative = Nativer Deinstaller wird ausgeführt
uninstallModal-progress-backingUpRegistry = Registrierung wird gesichert
uninstallModal-progress-creatingRestorePoint = Wiederherstellungspunkt wird erstellt
uninstallModal-progress-searchingLeftovers = Suche nach Rückständen
uninstallModal-progress-scanningLeftovers = Rückstände werden gescannt
uninstallModal-progress-checkingCommand = Dateisystem, Registrierung & geplante Aufgaben werden überprüft…
uninstallModal-removing-quarantine-title = Wird in die Quarantäne verschoben
uninstallModal-removing-quarantine-command = Nichts wird gelöscht — jedes Element kann wiederhergestellt werden
uninstallModal-removing-recycle-title = Wird in den Papierkorb verschoben
uninstallModal-removing-recycle-command = Bei Bedarf aus dem Papierkorb wiederherstellen
uninstallModal-removing-permanent-title = Wird endgültig gelöscht
uninstallModal-removing-permanent-command = Diese können nicht wiederhergestellt werden
uninstallModal-noScan = Der Deinstaller von { $name } ist fertig. Der Rückstands-Scan ist in den Einstellungen deaktiviert, daher wurde nach nichts Weiterem gesucht.
uninstallModal-readyToScan-body = Falls der Deinstaller von { $name } noch nicht fertig ist, lass ihn zuerst schließen. Klicke danach auf „Nach Rückständen scannen“, um nach übrig gebliebenen Dateien zu suchen.
uninstallModal-readyToScan-scanButton = Nach Rückständen scannen
uninstallModal-removalFailed = Entfernen fehlgeschlagen: { $error }
uninstallModal-done = Fertig
uninstallModal-summary-item =
    { $n ->
        [one] { $n } Element
       *[other] { $n } Elemente
    }
uninstallModal-failedFilesHeading =
    { $n ->
        [one] { $n } Element konnte nicht entfernt werden:
       *[other] { $n } Elemente konnten nicht entfernt werden:
    }
uninstallModal-failedRegistryKeysHeading =
    { $n ->
        [one] { $n } Registrierungsschlüssel konnte nicht entfernt werden
       *[other] { $n } Registrierungsschlüssel konnten nicht entfernt werden
    }
uninstallModal-failedRegistryKeysNote = dafür muss Prune normalerweise als Administrator laufen:
uninstallModal-noRestorePoint = Es wurde kein Systemwiederherstellungspunkt erstellt ({ $reason }).
uninstallModal-quarantineStillWorks = Die Wiederherstellung aus der Quarantäne funktioniert weiterhin.
uninstallModal-autoRemoveLeftovers = Alles automatisch entfernen, was der Scan findet, ohne es vorher zu überprüfen
batchUninstallModal-title =
    { $n ->
        [one] { $n } Programm deinstallieren
       *[other] { $n } Programme deinstallieren
    }
batchUninstallModal-historyLabel = Stapel-Deinstallation: { $n } Programme
batchUninstallModal-close = Schließen
batchUninstallModal-cancel = Abbrechen
batchUninstallModal-stillWaiting =
    { $more ->
        [true] Warte noch auf diesen Deinstaller. Sein eigenes Fenster liegt möglicherweise hinter Prune. Wähle „Nach diesem stoppen“, um die übrigen Programme zu überspringen, sobald er fertig ist.
       *[false] Warte noch auf diesen Deinstaller. Sein eigenes Fenster liegt möglicherweise hinter Prune.
    }
batchUninstallModal-stopAfterThis = Nach diesem stoppen
batchUninstallModal-stopping = Wird nach diesem gestoppt…
batchUninstallModal-statusSkipped = übersprungen
batchUninstallModal-stoppedNote = Vorzeitig gestoppt. Nicht gestartet: { $n }.
batchUninstallModal-registryOnlyIntro = Jede App wird nacheinander über Windows entfernt, und danach findet kein Rückstands-Scan statt: Windows entfernt die eigenen Daten der App zusammen mit ihr.
batchUninstallModal-mixedIntro =
    { $hasStore ->
        [true] Der eigene Deinstaller jedes Programms läuft nacheinander, dann scannt Prune nach dem, was sie hinterlassen, und zeigt dir alles, bevor etwas davon entfernt wird. Store-Apps werden stattdessen über Windows entfernt, danach ohne Rückstands-Scan.
       *[false] Der eigene Deinstaller jedes Programms läuft nacheinander, dann scannt Prune nach dem, was sie hinterlassen, und zeigt dir alles, bevor etwas davon entfernt wird.
    }
batchUninstallModal-oneAtATime = Eins nach dem anderen, weil Windows immer nur eine Installation oder Deinstallation gleichzeitig zulässt. Manche Deinstaller zeigen eigene Fenster an und stellen dir Fragen.
batchUninstallModal-storeWarning =
    { $count ->
        [one] Die Store-App in diesem Stapel kann nicht aus der Quarantäne wiederhergestellt werden: Ihr Entfernen nimmt die App und ihre gespeicherten Daten mit, und sie zurückzubekommen bedeutet, sie erneut aus dem Store zu installieren.
       *[other] Die { $count } Store-Apps in diesem Stapel können nicht aus der Quarantäne wiederhergestellt werden: Das Entfernen einer davon nimmt die App und ihre gespeicherten Daten mit, und sie zurückzubekommen bedeutet, sie erneut aus dem Store zu installieren.
    }
batchUninstallModal-runsBefore = läuft vor { $name }
batchUninstallModal-reported = { $bytes } gemeldet
batchUninstallModal-unknownSizeSuffix = , { $n } mit unbekannter Größe
batchUninstallModal-startButton = Deinstallation starten
batchUninstallModal-status-waiting = wartet
batchUninstallModal-status-uninstalling = wird deinstalliert…
batchUninstallModal-status-removed = deinstalliert
batchUninstallModal-status-failed = fehlgeschlagen
batchUninstallModal-removingLine-quarantine = Rückstände werden in die Quarantäne verschoben…
batchUninstallModal-removingLine-recycle = Rückstände werden in den Papierkorb verschoben…
batchUninstallModal-removingLine-permanent = Rückstände werden endgültig gelöscht…
batchUninstallModal-scanningLine = Rückstände werden gescannt…
batchUninstallModal-readyToScan-body =
    { $n ->
        [one] { $n } Deinstaller wurde beendet. Manche — vor allem Spiele-Launcher — entfernen im Hintergrund weiter Dateien, auch nachdem ihr Fenster geschlossen wurde. Warte im Zweifel einen Moment und klicke dann auf „Nach Rückständen scannen“, um zu prüfen, ob etwas übrig geblieben ist.
       *[other] { $n } Deinstaller wurden beendet. Manche — vor allem Spiele-Launcher — entfernen im Hintergrund weiter Dateien, auch nachdem ihr Fenster geschlossen wurde. Warte im Zweifel einen Moment und klicke dann auf „Nach Rückständen scannen“, um zu prüfen, ob etwas übrig geblieben ist.
    }
batchUninstallModal-readyToScan-scanButton = Nach Rückständen scannen
batchUninstallModal-uninstalledOf = { $removed } von { $total } deinstalliert.
batchUninstallModal-failedHeading =
    { $n ->
        [one] { $n } konnte nicht deinstalliert werden und wurde unangetastet gelassen:
       *[other] { $n } konnten nicht deinstalliert werden und wurden unangetastet gelassen:
    }
batchUninstallModal-removeLeftoversFailed = Rückstände konnten nicht entfernt werden: { $error }
batchUninstallModal-noScanSettingsOff = Der Rückstands-Scan ist in den Einstellungen deaktiviert, daher wurde nach nichts gesucht.
batchUninstallModal-noScanStore = Nach einer Store-App findet kein Rückstands-Scan statt: Windows entfernt die eigenen Daten der App zusammen mit ihr.
batchUninstallModal-done = Fertig
batchUninstallModal-summary-recycle = { $programs } deinstalliert und { $items } in den Papierkorb verschoben, dabei { $freed } freigegeben.
batchUninstallModal-summary-permanent = { $programs } deinstalliert und { $items } endgültig gelöscht, dabei { $freed } freigegeben.
batchUninstallModal-summary-quarantine = { $programs } deinstalliert und { $items } in die Quarantäne verschoben, dabei { $freed } freigegeben.
batchUninstallModal-summary-programs =
    { $n ->
        [one] { $n } Programm
       *[other] { $n } Programme
    }
batchUninstallModal-summary-items =
    { $n ->
        [one] { $n } Rückstand
       *[other] { $n } Rückstände
    }
batchUninstallModal-noRestorePoint = Es wurde kein Systemwiederherstellungspunkt erstellt ({ $reason }).
batchUninstallModal-restorePointFallback = nicht verfügbar
batchUninstallModal-quarantineNote = Alles oben ist weiterhin in der Quarantäne und kann wiederhergestellt werden.
batchUninstallModal-failedRegistryKeys =
    { $n ->
        [one] { $n } Registrierungsschlüssel konnte nicht entfernt werden — dafür muss Prune normalerweise als Administrator laufen.
       *[other] { $n } Registrierungsschlüssel konnten nicht entfernt werden — dafür muss Prune normalerweise als Administrator laufen.
    }
bugReport-title = Fehler melden
bugReport-intro = Öffnet ein vorausgefülltes Issue auf GitHub. Prune selbst sendet nichts, und du siehst alles, bevor irgendetwas abgeschickt wird.
bugReport-summaryLabel = Zusammenfassung (optional)
bugReport-detailsLabel = Was ist schiefgelaufen?
bugReport-detailsPlaceholder = Was du getan hast, was du erwartet hast und was stattdessen passiert ist.
bugReport-includedHeading = Was enthalten sein wird
bugReport-includedText = Der Text, den du hier schreibst
bugReport-includedVersion = Prune-Version
bugReport-includedWindows = Windows-Version
bugReport-includedArch = Architektur
bugReport-includedProgramsFound = Installierte Programme gefunden: { $count }
bugReport-includedNothingElse = Sonst wird nichts erfasst: keine Dateipfade, kein Benutzername — nur eine Anzahl installierter Programme, sobald sie bekannt ist.
bugReport-publicNote = Meldungen auf GitHub sind öffentlich – füge daher nichts Privates ein. Zum Absenden brauchst du ein kostenloses GitHub-Konto.
bugReport-cancel = Abbrechen
bugReport-open = Auf GitHub öffnen
bugReport-opening = Wird geöffnet…
bugReport-opened = Dein Browser sollte den Bericht jetzt auf GitHub anzeigen. Veröffentliche dort das Issue, um es zu senden. Falls sich nichts geöffnet hat, kopiere den Bericht und füge ihn stattdessen in ein neues Issue ein.
bugReport-close = Schließen
bugReport-failed = Der Bericht konnte nicht geöffnet werden
bugReport-copy = Bericht kopieren
bugReport-copied = Kopiert
bugReport-discardPrompt = Diesen Bericht verwerfen?
bugReport-keepWriting = Weiterschreiben
bugReport-discard = Verwerfen
shortcutsModal-title = Tastenkombinationen
shortcutsModal-close = Schließen
shortcutsModal-or = oder
shortcutsModal-footer = Eine Kombination wird ignoriert, während du in ein Feld tippst, sodass Strg+F weiterhin das Suchfeld erreicht, in dem du dich bereits befindest.
shortcutsModal-actions-focusSearch = Suchfeld fokussieren
shortcutsModal-actions-openSettings = Einstellungen öffnen
shortcutsModal-actions-showThisList = Diese Liste anzeigen
shortcutsModal-actions-closeDialog = Dialog schließen
shortcutsModal-actions-moveBetweenControls = Zwischen Bedienelementen wechseln; innerhalb eines Dialogs bleibt der Fokus darin
shortcutsModal-actions-zoomInOut = Text vergrößern oder verkleinern
shortcutsModal-actions-zoomReset = Textgröße zurücksetzen
shortcutsModal-actions-goToScreen = Zu einem Bereich wechseln, in der Reihenfolge der Seitenleiste
themeToggle-optionSystem = System
themeToggle-optionLight = Hell
themeToggle-optionDark = Dunkel
toastHost-dismiss = Benachrichtigung schließen
updateButton-restartToUpdate = Neu starten, um auf Prune { $version } zu aktualisieren
updateButton-updateTo = Auf Prune { $version } aktualisieren
updateButton-downloadProgress = Download-Fortschritt
updateButton-restarting = Wird neu gestartet…
updateButton-restartToUpdateShort = Neu starten, um auf { $version } zu aktualisieren
updateButton-updateToShort = Auf { $version } aktualisieren
updateButton-couldNotUpdate = Aktualisierung auf { $version } fehlgeschlagen
updateButton-openDownloadPage = Download-Seite öffnen
updateButton-tryAgain = Erneut versuchen
updateScreen-youHave = Installiert ist { $version }
updateScreen-now = Jetzt aktualisieren
updateScreen-later = Später
updateScreen-closes = Prune wird geschlossen und öffnet sich von selbst wieder.
updateScreen-downloading = Prune { $version } wird heruntergeladen
updateScreen-keepUsing = Du kannst Prune während des Downloads weiter benutzen.
app-installedApplications = Anwendungen
app-applicationsSummary =
    { $count ->
        [one] { $count } installierte Anwendung · { $size }
       *[other] { $count } installierte Anwendungen · { $size }
    }
app-applicationsSummaryFiltered = { $shown } von { $total } angezeigt · { $size }
app-removeStoreApp = { $name } entfernen
diskMapV3-large-tooLarge = Das Laufwerk enthält mehr Dateien, als Prune in einem Scan verarbeiten kann. Mit „{ $a }“ lässt es sich Ordner für Ordner scannen, oder Sie schließen große Ordner in den Einstellungen aus.
diskMapV3-large-foldedNote = Jeder Ordner listet seine { $a } größten Dateien auf; die übrigen { $b } Dateien sind pro Ordner in einer Zeile zusammengefasst. Sie zählen weiterhin in allen Summen und in den Dateityp-Zahlen mit.
diskMapV3-large-foldedFloorNote = Dieses Laufwerk hat so viele Dateien, dass nur Dateien ab { $b } einzeln aufgeführt werden; die übrigen { $a } Dateien sind pro Ordner in einer Zeile zusammengefasst. Sie zählen weiterhin in allen Summen und in den Dateityp-Zahlen mit.
diskMapV3-drives-label = Laufwerke
diskMapV3-drives-system = System
diskMapV3-drives-removable = Wechseldatenträger
diskMapV3-drives-usage = { $a } von { $b } belegt
diskMapV3-drives-scanned = Gescannt
diskMapV3-drives-alsoScan = Diese Laufwerke ebenfalls scannen
diskMapV3-drives-alsoScanNote = Gemeinsam gescannte Laufwerke teilen sich eine Administrator-Abfrage.
diskMapV3-drives-notNtfs = Nur NTFS-Laufwerke lassen sich per Schnellscan prüfen.
diskMapV3-drives-failed = { $a } konnte nicht gescannt werden: { $b }
diskMapV3-elevation-runningAsAdmin = Prune läuft als Administrator, daher startet dieser Scan ohne Abfrage.
diskMapV3-elevation-why = Windows erlaubt nur Administratoren, den Dateiindex eines Laufwerks direkt zu lesen – genau das macht diesen Scan schnell.
diskMapV3-elevation-restartHint = Starten Sie Prune einmal als Administrator neu, dann brauchen spätere Schnellscans keine Abfrage mehr.
diskMapV3-elevation-restartButton = Prune als Administrator neu starten
diskMapV3-elevation-restarting = Wird neu gestartet …
diskMapV3-elevation-restartDeclined = Nicht genehmigt — Prune läuft weiter wie bisher.
diskMapV3-elevation-restartFailed = Neustart als Administrator nicht möglich: { $a }
diskMapV3-columns-allocated = Belegt
diskMapV3-columns-name = Name
diskMapV3-totals-line = { $a } gezählt · { $b } auf dem Datenträger · { $c } belegt auf dem Volume
diskMapV3-totals-lineNoVolume = { $a } gezählt · { $b } auf dem Datenträger
diskMapV3-totals-hardLinkNote = { $a } Dateien mit mehreren Namen werden nur einmal gezählt.
diskMapV3-filesView-sortBy = Sortieren nach
diskMapV3-search-label = Namen durchsuchen
diskMapV3-search-placeholder = Text, * ? oder /regex/
diskMapV3-search-clear = Suche löschen
diskMapV3-search-invalid = Dieses Muster ist ungültig.
diskMapV3-search-noMatches = Hier passt nichts zu "{ $a }".
diskMapV3-export-csv = CSV exportieren
diskMapV3-export-png = Karte als PNG speichern
diskMapV3-export-failed = Export nicht möglich: { $a }
diskMapV3-export-done = Exportiert: { $a }
diskMapV3-menu-properties = Eigenschaften
diskMapV3-menu-exclude = Diesen Ordner ausschließen
diskMapV3-props-path = Pfad
diskMapV3-props-type = Typ
diskMapV3-props-close = Schließen
diskMapV3-toasts-excluded = { $a } wird bei künftigen Scans übersprungen.
diskMapV3-toasts-alreadyExcluded = { $a } ist bereits ausgeschlossen.
diskMapV3-toasts-excludeFailed = Der Ausschluss konnte nicht gespeichert werden.
diskMapV3-saved-title = Gespeicherte Scans
diskMapV3-saved-nameField = Name für diesen Scan
diskMapV3-saved-save = Aktuellen Scan speichern
diskMapV3-saved-saving = Wird gespeichert …
diskMapV3-saved-saved = Scan "{ $a }" gespeichert.
diskMapV3-saved-nothingToSave = Scannen Sie zuerst ein Laufwerk, dann können Sie es hier speichern.
diskMapV3-saved-empty = Noch keine gespeicherten Scans.
diskMapV3-saved-load = Öffnen
diskMapV3-saved-delete = Löschen
diskMapV3-saved-deleteConfirm = "{ $a }" endgültig löschen?
diskMapV3-saved-selectForCompare = { $a } zum Vergleichen auswählen
diskMapV3-saved-compare = Auswahl vergleichen
diskMapV3-saved-pickTwo = Wählen Sie zwei Scans zum Vergleichen aus.
diskMapV3-saved-partial = Unvollständig
diskMapV3-saved-viewing = Sie sehen den gespeicherten Scan "{ $a }" vom { $b }. Das ist nicht der aktuelle Stand des Laufwerks.
diskMapV3-saved-closeView = Zurück zum aktuellen Scan
diskMapV3-saved-failed = Gespeicherte Scans: { $a }
diskMapV3-compare-title = Von "{ $a }" zu "{ $b }"
diskMapV3-compare-total = Gesamtänderung: { $a }
diskMapV3-compare-grew = Am stärksten gewachsen
diskMapV3-compare-shrank = Am stärksten geschrumpft
diskMapV3-compare-added = Neue Ordner
diskMapV3-compare-removed = Entfernte Ordner
diskMapV3-compare-none = Nichts in dieser Gruppe.
diskMapV3-compare-back = Zurück zur Liste
diskMapV3-compare-loading = Wird verglichen …
diskMapV3-crawl-note = Liest jeden Ordner einzeln. Ein ganzes Laufwerk dauert eine Weile: Ergebnisse erscheinen, sobald sie gefunden werden, und Sie können jederzeit stoppen und das Gelesene behalten.
diskMapV3-crawl-limit = Braucht keine Berechtigung. Ein ganzes Laufwerk dauert viel länger als der Schnellscan, aber Sie sehen die Ergebnisse laufend und können jederzeit stoppen.
diskMapV3-crawl-partialNote = Zeigt, was bisher gelesen wurde. Die Größen wachsen weiter, bis der Scan fertig ist.
deepCleanV3-cache-lastMeasured = Zuletzt gemessen: { $a }
deepCleanV3-cache-usingLastScan = Der letzte Scan wird angezeigt. Erneut scannen, um neu zu messen.
deepCleanV3-cache-confirmNote = Die Größen stammen vom letzten Scan. Jedes Element wird beim Bereinigen erneut geprüft.
deepCleanV3-cache-filesNeedRescan = Die Liste der größten Dateien benötigt einen neuen Scan.
deepCleanV3-cache-cleanedRescan = Bereinigt — erneut scannen, um zu messen
deepCleanV3-overwrite-title = Dateien vor dem Löschen überschreiben
deepCleanV3-overwrite-description = Wenn Prune etwas endgültig löscht (Sofort löschen oder Dauerhaft löschen nach einer Deinstallation), überschreibt es zuvor den Inhalt der Datei. Das ist langsamer und auf SSDs, Dateisystemen mit Copy-on-Write oder Journaling sowie in synchronisierten oder gesicherten Ordnern nicht zuverlässig. Für die Quarantäne und den Papierkorb gilt es nicht.
deepCleanV3-overwrite-passes = Überschreibdurchgänge
deepCleanV3-overwrite-pass1 = 1 Durchgang (Nullen)
deepCleanV3-overwrite-pass3 = 3 Durchgänge (Zufallsdaten)
deepCleanV3-shred-open = Dateien schreddern…
deepCleanV3-shred-title = Dateien und Ordner schreddern
deepCleanV3-shred-intro = Wähle Dateien oder Ordner, die überschrieben und gelöscht werden sollen. Geschredderte Elemente lassen sich nicht wiederherstellen und umgehen Quarantäne und Papierkorb.
deepCleanV3-shred-chooseFiles = Dateien wählen…
deepCleanV3-shred-chooseFolders = Ordner wählen…
deepCleanV3-shred-dropHint = Oder Dateien und Ordner hierher ziehen
deepCleanV3-shred-typeLabel = Pfade, einer pro Zeile
deepCleanV3-shred-add = Zur Liste hinzufügen
deepCleanV3-shred-remove = { $a } aus der Liste entfernen
deepCleanV3-shred-empty = Noch nichts ausgewählt.
deepCleanV3-shred-continue = Weiter
deepCleanV3-shred-ssdNote = Überschreiben ist auf SSDs, Dateisystemen mit Copy-on-Write oder Journaling sowie in synchronisierten oder gesicherten Ordnern nicht zuverlässig.
deepCleanV3-shred-confirmTitle = Diese endgültig schreddern?
deepCleanV3-shred-confirmBody = Zu schreddernde Dateien: { $a } ({ $b }). Der Inhalt lässt sich nicht wiederherstellen, und nichts landet in Quarantäne oder Papierkorb.
deepCleanV3-shred-truncated = Es sind so viele Dateien, dass die Zählung vorzeitig abgebrochen wurde. Die tatsächliche Zahl ist größer.
deepCleanV3-shred-refusedHeading = Unberührt gelassen, weil geschützt: { $a }
deepCleanV3-shred-confirmButton = Endgültig schreddern
deepCleanV3-shred-running = Wird geschreddert…
deepCleanV3-shred-progress = Geschredderte Dateien: { $a } ({ $b })
deepCleanV3-shred-resultDone = Fertig. Geschredderte Dateien: { $a } ({ $b }).
deepCleanV3-shred-resultStopped = Gestoppt. Geschredderte Dateien: { $a } ({ $b }).
deepCleanV3-shred-failedHeading = Konnten nicht geschreddert werden: { $a }
deepCleanV3-shred-done = Fertig
deepCleanV3-shred-error = Schreddern fehlgeschlagen: { $a }
deepCleanV3-wipe-body = Dabei wird der freie Speicherplatz auf dem gewählten Laufwerk überschrieben und die Fülldatei anschließend gelöscht, sodass früher gelöschte Dateien nicht mehr wiederhergestellt werden können. Es wird kein Speicherplatz freigegeben.
deepCleanV3-wipe-driveLabel = Zu überschreibendes Laufwerk
deepCleanV3-wipe-driveOption = { $a } · { $b } frei von { $c }
deepCleanV3-wipe-progressPass = Durchgang { $a } von { $b }: Zufallsdaten werden geschrieben… { $c } von { $d }
deepCleanV3-wipe-resultRandom = { $a } an Zufallsdaten in { $b } Durchgängen über den freien Speicherplatz geschrieben und anschließend gelöscht. Es wurde kein Speicherplatz freigegeben.
deepCleanV3-wipe-resultRandomStopped = Abgebrochen, nachdem { $a } an Zufallsdaten in den freien Speicherplatz geschrieben wurden. Die Fülldatei wurde gelöscht.
deepCleanV3-locked-scheduled = Gesperrte Dateien, die beim nächsten Neustart gelöscht werden: { $a }.
deepCleanV3-locked-needsAdmin = Einige gesperrte Dateien ließen sich nicht für das Löschen beim Neustart vormerken, da dafür Administratorrechte nötig sind.
deepCleanV3-protected-banner =
    { $a ->
        [one] { $a } Element ist durch Windows geschützt und kann auch als Administrator nicht gemessen oder bereinigt werden.
       *[other] { $a } Elemente sind durch Windows geschützt und können auch als Administrator nicht gemessen oder bereinigt werden.
    }
deepCleanV3-protected-item = geschützt
deepCleanV3-files-show = Dateien in { $a } anzeigen
deepCleanV3-files-hide = Dateien in { $a } ausblenden
deepCleanV3-files-heading = Größte Dateien zuerst: { $a } von { $b } angezeigt
deepCleanV3-files-biggest = Größte: { $a }
deepCleanV3-custom-category = Benutzerdefiniert
deepCleanV3-custom-ruleName = Eigene Speicherorte
deepCleanV3-custom-ruleDescription = Dateien und Ordner, die du selbst in den Einstellungen hinzugefügt hast.
deepCleanV3-custom-description = Füge der Gründlichen Bereinigung Dateien, Ordner oder Muster wie D:\Games\Cache\*.tmp hinzu. Sie erscheinen als eigene Regel, sind nie standardmäßig angehakt und beachten weiterhin deine Ausnahmen, den Schutz kürzlich geänderter Dateien und die geschützten Orte.
deepCleanV3-custom-ariaLabel = Hinzuzufügender Speicherort
deepCleanV3-custom-remove = { $a } nicht mehr bereinigen
deepCleanV3-custom-empty = Noch keine eigenen Speicherorte.
deepCleanV3-custom-error-empty = Gib zuerst einen Pfad ein.
deepCleanV3-custom-error-relative = Schreibe einen vollständigen Pfad wie D:\Games\Cache oder beginne mit einer Variablen wie %LOCALAPPDATA%.
deepCleanV3-custom-error-climb = Ein Pfad mit .. ist nicht erlaubt.
deepCleanV3-custom-error-protected = Das ist ein geschützter Ort (Windows, Programme, ein ganzes Laufwerk oder ein Benutzerprofil).
deepCleanV3-custom-error-wildcard = Setze das * tiefer, in einen Ordner (D:\Games\Cache\*), nicht an die Spitze eines Laufwerks.
deepCleanV3-custom-error-long = Dieser Pfad ist zu lang.
deepCleanV3-custom-error-failed = Speichern nicht möglich: { $a }
deepCleanV3-imported-title = Importierte Cleaner
deepCleanV3-imported-description = Importiere eine Cleaner-Datei (.xml). Prune übernimmt ihre Löschoptionen und sagt dir genau, was übersprungen wurde. Importierte Regeln sind nie standardmäßig angehakt und bleiben von geschützten Orten fern.
deepCleanV3-imported-button = Cleaner importieren…
deepCleanV3-imported-empty = Keine importierten Cleaner.
deepCleanV3-imported-meta = Importierte Optionen: { $a }
deepCleanV3-imported-remove = { $a } entfernen
deepCleanV3-imported-badge = Importiert
deepCleanV3-imported-reportDone = { $a } importiert. Optionen: { $b } importiert, { $c } übersprungen. Aktionen: { $d } importiert, { $e } übersprungen.
deepCleanV3-imported-reportNothing = Aus { $a } wurde nichts importiert. Übersprungene Optionen: { $b }. Übersprungene Aktionen: { $c }.
deepCleanV3-imported-skip-command = Nicht unterstützter Befehl { $a }: { $b }
deepCleanV3-imported-skip-search = Nicht unterstützte Suchart { $a }: { $b }
deepCleanV3-imported-skip-filter = Aktionen mit einem Filter aus regulärem Ausdruck: { $b }
deepCleanV3-imported-skip-os = Für ein anderes System gedacht ({ $a }): { $b }
deepCleanV3-imported-skip-variable = Unbekannte Variable { $a }: { $b }
deepCleanV3-imported-skip-path = Unbrauchbare oder unsichere Pfade: { $b }
deepCleanV3-imported-error-tooLarge = Diese Datei ist zu groß für einen Cleaner.
deepCleanV3-imported-error-notXml = Das ist kein gültiges XML.
deepCleanV3-imported-error-notCleaner = Das ist keine Cleaner-Datei.
deepCleanV3-imported-error-noId = Dieser Cleaner hat keine ID.
deepCleanV3-imported-error-failed = Import nicht möglich: { $a }
uninstallerV3-scanMode-label = Rückstandssuche
uninstallerV3-scanMode-safe = Sicher
uninstallerV3-scanMode-moderate = Moderat
uninstallerV3-scanMode-advanced = Erweitert
uninstallerV3-scanMode-safeHint = Nur der eigene Installationsordner des Programms und sein Registrierungsschlüssel.
uninstallerV3-scanMode-moderateHint = Die üblichen Orte, per Namensabgleich. Empfohlen.
uninstallerV3-scanMode-advancedHint = Durchsucht deutlich mehr Orte, mehrere Ordnerebenen tief. Findet mehr, doch mehr davon muss genau geprüft werden. Langsamer.
uninstallerV3-review-services = Dienste
uninstallerV3-review-tier-certain = Eindeutig
uninstallerV3-review-tier-likely = Wahrscheinlich
uninstallerV3-review-tier-possible = Möglich
uninstallerV3-review-tier-certainHint = Im eigenen Ordner des Programms oder von dessen eigenen Einträgen genannt.
uninstallerV3-review-tier-likelyHint = Nach dem Programm benannt.
uninstallerV3-review-tier-possibleHint = Nur über den Namen des Herausgebers oder ein Wort des Programmnamens gefunden. Nicht angehakt; prüfen Sie jeden Eintrag.
uninstallerV3-review-protectedNote = Ausgelassen, weil sie zu Windows oder anderen installierten Programmen gehören: { $n }.
uninstallerV3-review-truncatedNote = Die Suche wurde vorzeitig beendet, um schnell zu bleiben – es kann also mehr geben.
uninstallerV3-tasks-removed = Entfernte geplante Aufgaben: { $n }. Ihre Definitionen sind unter „Sicherungen“ auf der Seite „Quarantäne“ gespeichert und können dort wiederhergestellt werden.
uninstallerV3-tasks-failedHeading = Geplante Aufgaben, die nicht entfernt werden konnten: { $n }
uninstallerV3-forced-button = Erzwungene Deinstallation…
uninstallerV3-forced-title = Erzwungene Deinstallation
uninstallerV3-forced-modalTitle = Erzwungene Deinstallation von { $n }
uninstallerV3-forced-intro = Für Software, die nicht aufgelistet ist oder deren Deinstallationsprogramm fehlt. Geben Sie den Namen an, wählen Sie den Installationsordner oder beides – Prune sucht dann gründlich nach dem, was zurückgeblieben ist. Sie prüfen alles, bevor etwas entfernt wird.
uninstallerV3-forced-nameLabel = Programmname
uninstallerV3-forced-namePlaceholder = Optional, wenn Sie einen Ordner wählen
uninstallerV3-forced-folderLabel = Installationsordner
uninstallerV3-forced-folderPlaceholder = Optional, wenn Sie einen Namen eingeben
uninstallerV3-forced-browse = Durchsuchen…
uninstallerV3-forced-continue = Weiter
uninstallerV3-forced-needOne = Geben Sie einen Namen ein oder wählen Sie einen Ordner, um fortzufahren.
uninstallerV3-forced-pickFailed = Der Ordnerdialog konnte nicht geöffnet werden: { $m }
uninstallerV3-forced-scanIntro = Prune sucht nach Dateien, Registrierungseinträgen und geplanten Aufgaben, die zu diesem Namen und Ordner passen. Nichts wird entfernt, bevor Sie es geprüft haben.
uninstallerV3-forced-folderLine = Ordner: { $f }
uninstallerV3-monitor-button = Mit Überwachung installieren…
uninstallerV3-monitor-title = Mit Überwachung installieren
uninstallerV3-monitor-intro = Wählen Sie ein Installationsprogramm. Prune erfasst, was auf diesem PC ist, führt das Installationsprogramm aus und erfasst erneut. Die spätere Deinstallation entfernt genau das, was es hinzugefügt hat. Alles andere, was sich währenddessen auf dem PC ändert, kann in die Aufzeichnung geraten – lassen Sie den PC also in Ruhe.
uninstallerV3-monitor-installerLabel = Installationsprogramm
uninstallerV3-monitor-installerPlaceholder = Eine .exe- oder .msi-Datei
uninstallerV3-monitor-start = Überwachung starten
uninstallerV3-monitor-starting = Der „Vorher“-Schnappschuss wird erstellt. Das kann eine Minute dauern.
uninstallerV3-monitor-installing = Das Installationsprogramm läuft. Installieren Sie das Programm wie gewohnt; Prune wartet darauf.
uninstallerV3-monitor-exited = Das Installationsprogramm wurde geschlossen. Wenn das Programm noch im Hintergrund installiert wird, warten Sie, bis es fertig ist, und klicken Sie dann auf „Installation abgeschlossen“.
uninstallerV3-monitor-analyzing = Dieser PC wird mit dem „Vorher“-Schnappschuss verglichen…
uninstallerV3-monitor-doneInstalling = Installation abgeschlossen
uninstallerV3-monitor-cancel = Überwachung abbrechen
uninstallerV3-monitor-doneLinked = Die Installation von { $n } wurde aufgezeichnet. Das Programm trägt unter „Anwendungen“ jetzt das Kennzeichen „Überwacht“.
uninstallerV3-monitor-doneUnlinked = Das Installationsprogramm hat keinen Eintrag unter „Programme hinzufügen/entfernen“ angelegt; diese Aufzeichnung ist daher keinem Programm zugeordnet. Sie können sie unten löschen.
uninstallerV3-monitor-doneCounts = Aufgezeichnet: { $f } Dateien und Ordner, { $k } Registrierungseinträge, { $t } geplante Aufgaben, { $s } Dienste.
uninstallerV3-monitor-partialNote = Der Schnappschuss wurde vorzeitig beendet, um schnell zu bleiben – die Aufzeichnung kann daher unvollständig sein.
uninstallerV3-monitor-failed = Die Überwachung wurde beendet: { $m }
uninstallerV3-monitor-tracesHeading = Aufgezeichnete Installationen
uninstallerV3-monitor-traceCounts = { $f } Dateien und Ordner, { $k } Registrierungseinträge
uninstallerV3-monitor-deleteTrace = Löschen
uninstallerV3-monitor-deleteTraceFor = Aufzeichnung von { $n } löschen
uninstallerV3-monitor-unlinked = Keinem Programm zugeordnet
uninstallerV3-monitor-badge = Überwacht
uninstallerV3-monitor-menuDelete = Installationsaufzeichnung löschen
uninstallerV3-monitor-traceDeleted = Installationsaufzeichnung gelöscht
uninstallerV3-monitor-traceDeleteFailed = Die Installationsaufzeichnung konnte nicht gelöscht werden
uninstallerV3-monitor-pickFailed = Der Dateidialog konnte nicht geöffnet werden: { $m }
uninstallerV3-monitor-startFailed = Die Überwachung konnte nicht gestartet werden: { $m }
uninstallerV3-monitor-traceFile-import = Importieren…
uninstallerV3-monitor-traceFile-exportAll = Alle exportieren
uninstallerV3-monitor-traceFile-export = Exportieren
uninstallerV3-monitor-traceFile-exportFor = Aufzeichnung von { $n } exportieren
uninstallerV3-monitor-traceFile-hint = Exportieren speichert diese Aufzeichnungen in einer .prunetraces-Datei. Importieren holt sie zurück, auf diesem PC oder auf einem anderen mit denselben Programmen.
uninstallerV3-monitor-traceFile-empty = Noch keine Installationen aufgezeichnet.
uninstallerV3-monitor-traceFile-notInstalled = Hier nicht installiert
uninstallerV3-monitor-traceFile-importedToast = Installationsaufzeichnungen importiert: { $i }. Schon vorhanden, übersprungen: { $s }. Abgelehnt: { $r }.
uninstallerV3-monitor-traceFile-importFailed = Die Datei konnte nicht importiert werden: { $m }
uninstallerV3-monitor-traceFile-exportFailed = Export fehlgeschlagen: { $m }
uninstallerV3-monitor-traceFile-error-tooLarge = Diese Datei ist zu groß für eine Datei mit Installationsaufzeichnungen (die Grenze liegt bei 16 MB).
uninstallerV3-monitor-traceFile-error-notJson = Diese Datei enthält keine Installationsaufzeichnungen: Sie ist kein lesbares JSON.
uninstallerV3-monitor-traceFile-error-notTraceFile = Diese Datei ist keine von Prune exportierte Datei mit Installationsaufzeichnungen.
uninstallerV3-monitor-traceFile-error-newerVersion = Diese Datei wurde von einer neueren Version von Prune exportiert. Aktualisieren Sie Prune, um sie zu importieren.
uninstallerV3-monitor-traceFile-error-tooMany = Diese Datei enthält mehr als 1000 Installationsaufzeichnungen, mehr als Prune auf einmal importiert.
uninstallerV3-hunter-button = Jäger
uninstallerV3-hunter-title = Jäger
uninstallerV3-hunter-intro = Prune minimiert sich, und oben auf dem Bildschirm erscheint ein kleines Fadenkreuz. Ziehen Sie es auf ein beliebiges Fenster und lassen Sie los, dann zeigt Prune Ihnen, zu welchem Programm das Fenster gehört. In diesem Fenster wird nichts angeklickt. Esc oder das × am Fadenkreuz bricht ab.
uninstallerV3-hunter-start = Jagd starten
uninstallerV3-hunter-hunting = Ziehen Sie das Fadenkreuz auf ein beliebiges Fenster und lassen Sie los. Esc bricht ab.
uninstallerV3-hunter-cancel = Jagd abbrechen
uninstallerV3-hunter-cancelled = Jagd abgebrochen.
uninstallerV3-hunter-noWindow = Das Fenster konnte nicht erkannt werden.
uninstallerV3-hunter-nothing = Hier gibt es nichts zu erkennen. Lassen Sie das Fadenkreuz auf dem Fenster eines Programms los, nicht auf dem Desktop oder der Taskleiste.
uninstallerV3-hunter-unreadable = Prune konnte das Programm hinter diesem Fenster nicht lesen. Ein Fenster, das als Administrator läuft, lässt sich nur lesen, wenn auch Prune als Administrator läuft.
uninstallerV3-hunter-needsApp = Die Jagd funktioniert in der Prune-Desktop-App, nicht in einem Webbrowser.
uninstallerV3-hunter-widgetHint = Auf ein Fenster ziehen
uninstallerV3-hunter-widgetCancel = Abbrechen
uninstallerV3-hunter-failed = Die Jagd konnte nicht ausgeführt werden: { $m }
uninstallerV3-hunter-belongsTo = Dieses Fenster gehört zum installierten Programm { $n }.
uninstallerV3-hunter-notInstalled = Das Programm dieses Fensters steht nicht in der Liste der installierten Programme. Es könnte portabel sein, oder sein Eintrag fehlt.
uninstallerV3-hunter-isPrune = Das ist Prune selbst.
uninstallerV3-hunter-disableStartup = Autostart von { $n } deaktivieren
uninstallerV3-hunter-startupDisabled = { $n } startet nicht mehr mit Windows.
uninstallerV3-hunter-startupFailed = Der Autostart-Eintrag konnte nicht geändert werden: { $m }
uninstallerV3-hunter-endProcess = Prozess beenden
uninstallerV3-hunter-endConfirm = Nicht gespeicherte Arbeit darin geht verloren.
uninstallerV3-hunter-endNow = Jetzt beenden
uninstallerV3-hunter-keep = Weiterlaufen lassen
uninstallerV3-hunter-ended = { $n } wurde beendet.
uninstallerV3-hunter-endFailed = Der Prozess konnte nicht beendet werden: { $m }
uninstallerV3-hunter-again = Erneut jagen
uninstallerV3-backups-tab = Sicherungen
uninstallerV3-backups-intro = Was Prune gesichert hat, bevor es etwas geändert hat, das keinen Papierkorb hat: vollständige Registrierungsexporte vor einer Deinstallation und die Definitionen entfernter geplanter Aufgaben. Die Quarantäne enthält die übrigen Dateien und Schlüssel.
uninstallerV3-backups-emptyHeading = Noch keine Sicherungen
uninstallerV3-backups-emptyBody = Aktivieren Sie in den Einstellungen die Registrierungssicherung vor der Deinstallation oder entfernen Sie eine geplante Aufgabe – die Sicherung erscheint dann hier.
uninstallerV3-backups-kindRegistry = Registrierungsexport
uninstallerV3-backups-kindTask = Geplante Aufgaben
uninstallerV3-backups-items = Elemente: { $n }
uninstallerV3-backups-restoring = Wird wiederhergestellt…
uninstallerV3-backups-confirmRestoreRegistry = Dies importiert den gespeicherten Registrierungsexport zurück. Es wird zusammengeführt: Was die Sicherung enthält, wird wiederhergestellt, und nichts, was seitdem hinzukam, wird entfernt. Computerweite Schlüssel können die Zustimmung eines Administrators erfordern. Große Exporte können eine Minute dauern.
uninstallerV3-backups-confirmRestoreTask = Dies registriert die gespeicherten geplanten Aufgaben erneut. Eine Aufgabe, die Administratorrechte braucht, fragt nach Zustimmung.
uninstallerV3-backups-restoreNow = Jetzt wiederherstellen
uninstallerV3-backups-confirmDelete = Diese Sicherung endgültig löschen? Danach lässt sie sich nicht mehr wiederherstellen.
uninstallerV3-backups-deleteNow = Sicherung löschen
uninstallerV3-backups-restored = Aus der Sicherung von { $n } wiederhergestellte Elemente: { $c }.
uninstallerV3-backups-failedHeading = Nicht wiederhergestellt: { $n }
uninstallerV3-backups-loadError = Die Sicherungen konnten nicht geladen werden: { $m }
uninstallerV3-history-tab = Verlauf
uninstallerV3-history-count = Aufgezeichnete Deinstallationen: { $n }
uninstallerV3-history-emptyHeading = Noch keine Deinstallationen aufgezeichnet
uninstallerV3-history-emptyBody = Jedes Programm, das Sie mit Prune deinstallieren, wird hier aufgeführt – samt Ergebnis der Rückstandssuche.
uninstallerV3-history-clear = Verlauf löschen
uninstallerV3-history-clearConfirm = Alle Einträge löschen? Das lässt sich nicht rückgängig machen.
uninstallerV3-history-clearNow = Alle löschen
uninstallerV3-history-selectPrompt = Wählen Sie einen Eintrag, um die Details zu sehen.
uninstallerV3-history-details = Details
uninstallerV3-history-loadError = Der Verlauf konnte nicht geladen werden: { $m }
uninstallerV3-history-viewAll = Gesamten Verlauf anzeigen
uninstallerV3-history-kind-uninstall = Deinstallation
uninstallerV3-history-kind-forced = Erzwungene Deinstallation
uninstallerV3-history-kind-store = Store-App
uninstallerV3-history-kind-batch = Mehrfachdeinstallation
uninstallerV3-history-kind-chocolatey = Chocolatey-Paket
uninstallerV3-history-kind-feature = Windows-Feature
uninstallerV3-history-kind-update = Windows-Update
uninstallerV3-history-outcome-uninstalled = Deinstalliert
uninstallerV3-history-outcome-removed = Rückstände entfernt
uninstallerV3-history-outcome-partial = Teilweise entfernt
uninstallerV3-history-destination-quarantine = Quarantäne
uninstallerV3-history-destination-recycle = Papierkorb
uninstallerV3-history-destination-permanent = Endgültig gelöscht
uninstallerV3-history-field-date = Datum
uninstallerV3-history-field-kind = Art
uninstallerV3-history-field-outcome = Ergebnis
uninstallerV3-history-field-found = Gefundene Rückstände
uninstallerV3-history-field-removed = Entfernte Rückstände
uninstallerV3-history-field-freed = Freigegebener Speicher
uninstallerV3-history-field-destination = Verschoben nach
uninstallerV3-history-field-tasks = Entfernte geplante Aufgaben
uninstallerV3-history-field-restorePoint = Wiederherstellungspunkt
uninstallerV3-history-field-registryBackup = Registrierungssicherung
uninstallerV3-history-field-quarantineBatch = Quarantäne-Charge
uninstallerV3-history-restoreCreated = Erstellt
uninstallerV3-history-restoreNotCreated =
    { $r ->
        [none] Nicht erstellt
       *[other] Nicht erstellt ({ $r })
    }
uninstallerV3-extensions-manage = Seitenadresse kopieren
uninstallerV3-extensions-manageAria = Seitenadresse von { $n } kopieren
uninstallerV3-extensions-copied = Die Adresse der Erweiterungsseite wurde kopiert. Fügen Sie sie in die Adressleiste von { $b } ein. Prune kann eine Erweiterung nicht selbst entfernen; entfernen Sie sie dort.
uninstallerV3-extensions-failed = Die Seitenadresse konnte nicht kopiert werden
runAsAdminV3-title = Immer als Administrator ausführen
runAsAdminV3-description = Startet Prune jedes Mal mit Administratorrechten, über die Windows-Einstellung „Programm als Administrator ausführen“ für diese Kopie von Prune. Der schnelle Datenträgerkarte-Scan, systemweite Überreste und geplante Aufgaben brauchen dann keine zusätzlichen Rückfragen. Sie können das hier jederzeit ausschalten.
runAsAdminV3-costsHeading = Was es kostet
runAsAdminV3-costUac = Windows fragt bei jedem Start von Prune nach Ihrer Zustimmung.
runAsAdminV3-costDragDrop = Ein Programm, das als Administrator läuft, kann keine Dateien aus einem normalen Explorer-Fenster per Ziehen und Ablegen empfangen. Dateien oder Ordner in Prune zu ziehen funktioniert dann nicht mehr. Nutzen Sie stattdessen die Schaltflächen zur Dateiauswahl.
runAsAdminV3-costStartup = Es kann bei der Anmeldung nicht unbemerkt starten, weil Windows zuerst um Zustimmung bittet.
runAsAdminV3-costRights = Alles, was Prune tut, läuft mit vollen Rechten, ein Fehler kann daher geschützte Dateien erreichen.
runAsAdminV3-nextStart = Wird beim nächsten Start von Prune wirksam.
runAsAdminV3-running = Prune läuft gerade als Administrator.
runAsAdminV3-unsupported = In der installierten Prune-App verfügbar. Diese Kopie kann es nicht einstellen.
runAsAdminV3-startupConflict = Prune startet mit Windows, aber Windows startet ein Programm, das als Administrator läuft, bei der Anmeldung nicht unbemerkt: Es fragt jedes Mal nach Zustimmung oder startet nicht. Schalten Sie das unter „Autostart“ aus, wenn Sie das nicht möchten.
runAsAdminV3-saveFailed = Die Einstellung konnte nicht geändert werden: { $m }
runAsAdminV3-loadFailed = Die Einstellung konnte nicht gelesen werden: { $m }
dashboardQolV3-clean-title = Empfohlenes bereinigen
dashboardQolV3-clean-intro = Bereinigt nur, was Prune als empfohlen markiert, nie etwas, bei dem Daten verloren gehen. Sie sehen die Gesamtgröße und das Ziel, bevor etwas entfernt wird.
dashboardQolV3-clean-measureFirst = Noch nichts wurde gemessen. Prune misst zuerst und fragt dann nach, bevor es bereinigt.
dashboardQolV3-clean-measure = Messen und prüfen
dashboardQolV3-clean-found = Kann bereinigt werden: { $a }
dashboardQolV3-clean-nothing = Derzeit muss nichts Empfohlenes bereinigt werden.
dashboardQolV3-clean-review = Prüfen und bereinigen
dashboardQolV3-clean-confirmQuarantine = { $a } in die Quarantäne verschieben?
dashboardQolV3-clean-confirmRecycle = { $a } in den Papierkorb verschieben?
dashboardQolV3-clean-confirmDelete = { $a } sofort löschen? Das lässt sich nicht rückgängig machen.
dashboardQolV3-clean-progress = Bereinigung läuft… { $a } von { $b }
dashboardQolV3-clean-done = Fertig
dashboardQolV3-stats-freed = Prune hat seit { $b } { $a } freigegeben.
dashboardQolV3-stats-freedNoDate = Prune hat { $a } freigegeben.
dashboardQolV3-stats-note = In die Quarantäne verschobene Dateien zählen erst, wenn du sie leerst.
dashboardQolV3-lowDisk-banner = Laufwerk { $a } hat nur noch wenig freien Speicherplatz: { $b } frei ({ $c } %).
dashboardQolV3-lowDisk-openDiskMap = Festplattenkarte öffnen
dashboardQolV3-lowDisk-setting-title = Warnung bei wenig Speicherplatz
dashboardQolV3-lowDisk-setting-description = Warnt auf der Übersicht, wenn ein lokales Laufwerk weniger freien Speicherplatz hat als diesen Anteil seiner Größe, und mit einer Benachrichtigung pro Tag, solange Prune im Infobereich läuft. Laufwerke mit mehr als 100 GB frei werden nie markiert.
dashboardQolV3-undo-action = Rückgängig
dashboardQolV3-undo-done = Aus der Quarantäne wiederhergestellt.
dashboardQolV3-undo-partial = { $a } von { $b } zurückgelegt. Der Rest ist nicht mehr in der Quarantäne.
dashboardQolV3-undo-gone = Das ist nicht mehr in der Quarantäne und kann deshalb nicht wiederhergestellt werden.
dashboardQolV3-undo-failed = Wiederherstellen fehlgeschlagen: { $a }
dashboardQolV3-undo-movedLeftovers = Rückstände von { $a } in die Quarantäne verschoben.
diskMapQolV3-lastScan-title = Letzter Scan von { $a }
diskMapQolV3-lastScan-scanned = Gescannt { $a }
diskMapQolV3-lastScan-note = So sah das Laufwerk damals aus, nicht jetzt. Das Verschieben von Dateien in die Quarantäne ist aus, bis Sie erneut scannen.
diskMapQolV3-growth-title = Was seit dem letzten Scan gewachsen ist
diskMapQolV3-growth-comparedWith = Verglichen mit dem Scan von { $a }
diskMapQolV3-growth-newFolder = Neu
diskMapQolV3-growth-nothing = Kein Ordner ist um 1 MB oder mehr gewachsen.
diskMapQolV3-growth-partial = Einer der beiden Scans war unvollständig, daher können diese Änderungen unvollständig sein.
diskMapQolV3-growth-differentSize = Die Größe des Laufwerks hat sich zwischen den beiden Scans geändert, vergleichen Sie also mit Vorsicht.
diskMapQolV3-growth-differentMethod = Ein Scan war ein Schnellscan, der andere hat die Ordner durchlaufen, daher können kleine Unterschiede von der Methode stammen.
diskMapQolV3-growth-foldedNote = Verglichen werden die Ordnersummen. Kleine Dateien, die als kleinere Elemente zusammengefasst sind, zählen zur Summe ihres Ordners, werden aber nicht einzeln verglichen.
diskMapQolV3-setting-title = Den letzten Festplattenkarte-Scan jedes Laufwerks merken
diskMapQolV3-setting-description = Speichert die letzten beiden Festplattenkarte-Scans jedes Laufwerks dieses PCs, damit sich die Festplattenkarte sofort mit dem letzten öffnet und zeigen kann, was gewachsen ist. Jeder ist ein komprimierter Ordnerbaum mit den größten Dateien und belegt einige MB, bis zu etwa 25 MB bei einem Laufwerk mit einer Million Ordnern. Er bleibt auf diesem PC. Zum Beenden des Speicherns ausschalten.
diskMapQolV3-setting-usage = Gespeicherte automatische Scans: { $a } ({ $b })
diskMapQolV3-setting-deleteQuestion = Die bereits gespeicherten automatischen Scans löschen?
diskMapQolV3-setting-deleteNow = Löschen
diskMapQolV3-setting-keep = Behalten
diskMapQolV3-setting-deleted = Die automatischen Scans wurden gelöscht.
diskMapQolV3-setting-deleteFailed = Konnte nicht gelöscht werden: { $a }
diskMapQolV3-auto-label = Automatischer Scan von { $a }
diskMapQolV3-auto-badge = Automatisch
backgroundV3-task-title = Auch ausführen, wenn Prune geschlossen ist
backgroundV3-task-description = Fügt der Windows-Aufgabenplanung eine Aufgabe hinzu, nur für dein Konto, damit dieser Zeitplan auch läuft, wenn Prune nicht geöffnet ist. Sie braucht keine Administratorrechte und speichert kein Kennwort.
backgroundV3-task-detail = Die Aufgabe führt die Befehlszeile von Prune aus (prune-cli clean --preset recommended): nur die Regeln, die Prune standardmäßig ankreuzt, nie die, die Daten verlieren, und immer mit deinen Ausnahmen, geschützten Pfaden und der Quarantäne-Einstellung. Schaltest du das aus oder deinstallierst Prune, wird die Aufgabe gelöscht.
backgroundV3-task-nextRun = Nächster automatischer Lauf: { $a }
backgroundV3-task-needsClean = Stelle zuerst ein, dass der Zeitplan bereinigt. Die Aufgabe bereinigt nur.
backgroundV3-task-unsupported = Verfügbar in der installierten Prune-App unter Windows. Diese Kopie kann es nicht einrichten.
backgroundV3-task-cliMissing = prune-cli.cmd fehlt im Prune-Ordner, daher lässt sich die Aufgabe nicht einrichten. Installiere Prune neu, um sie wiederherzustellen.
backgroundV3-task-outOfSync = Die Aufgabe in Windows entspricht noch nicht dem Zeitplan oben. Schalte dies aus und wieder ein, um sie zu aktualisieren.
backgroundV3-task-taskFailed = Windows meldete beim letzten Start der Aufgabe den Fehler { $a }.
backgroundV3-task-saveFailed = Diese Einstellung konnte nicht geändert werden: { $a }
backgroundV3-task-loadFailed = Der Zustand der Aufgabe konnte nicht gelesen werden: { $a }
backgroundV3-last-clean = Letzte automatische Bereinigung: { $a } — { $b } verschoben, { $c } freigegeben
backgroundV3-last-errors = Letzte automatische Bereinigung: { $a } — einige Regeln sind fehlgeschlagen; { $b } verschoben, { $c } freigegeben
backgroundV3-startup-title = Prune beim Anmelden bei Windows starten
backgroundV3-startup-description = Nimmt Prune in die Programme auf, die Windows beim Anmelden startet, nur für dein Konto und ohne Administratorrechte. Du kannst es hier jederzeit ausschalten.
backgroundV3-startup-minimizedTitle = Minimiert im Infobereich starten
backgroundV3-startup-minimizedNote = Geht in den Infobereich, wenn „In den Infobereich minimieren“ eingeschaltet ist, sonst in die Taskleiste.
backgroundV3-startup-unsupported = Verfügbar in der installierten Prune-App. Diese Kopie kann es nicht einrichten.
backgroundV3-startup-disabledByWindows = Windows hat den Autostart-Eintrag von Prune ausgeschaltet (im Task-Manager unter Autostart). Schalte dies ein, um ihn wieder einzuschalten.
backgroundV3-startup-foreign = In deiner Anmeldeliste gibt es bereits einen anderen Eintrag namens Prune. Wenn du dies einschaltest, wird er ersetzt.
backgroundV3-startup-adminConflict = Prune ist außerdem so eingestellt, dass es immer als Administrator läuft, und Windows startet ein solches Programm beim Anmelden nicht still: Es fragt jedes Mal nach Zustimmung oder startet es nicht. Schalte eines der beiden aus, wenn du das nicht möchtest.
backgroundV3-startup-saveFailed = Diese Einstellung konnte nicht geändert werden: { $a }
backgroundV3-startup-loadFailed = Diese Einstellung konnte nicht gelesen werden: { $a }
explorerV3-menu-title = Prune zum Kontextmenü hinzufügen
explorerV3-menu-description = Fügt „{ $a }“ für Dateien und Ordner und „{ $b }“ für Programme und Verknüpfungen zum Kontextmenü des Datei-Explorers hinzu. Gilt nur für dein Konto und braucht keine Administratorrechte. Beim Ausschalten werden alle Einträge entfernt.
explorerV3-menu-showMore = Unter Windows 11 stehen die Einträge unter „Weitere Optionen anzeigen“.
explorerV3-menu-unsupported = Verfügbar in der installierten Prune-App. Diese Kopie kann es nicht einrichten.
explorerV3-menu-unsafePath = Der Ordnername von Prune enthält ein Zeichen, das in einem Menüeintrag nicht verwendet werden kann, deshalb ist das nicht verfügbar.
explorerV3-menu-incomplete = Einige Menüeinträge von Prune fehlen. Schalte das aus und wieder ein, um sie wiederherzustellen.
explorerV3-menu-foreign = Ein Menüeintrag, der nicht von Prune stammt, verwendet schon einen dieser Namen. Beim Einschalten wird er ersetzt.
explorerV3-menu-saveFailed = Diese Einstellung konnte nicht geändert werden: { $a }
explorerV3-menu-loadFailed = Diese Einstellung konnte nicht gelesen werden: { $a }
explorerV3-find-title = In Prune suchen
explorerV3-find-looking = Programm wird gesucht …
explorerV3-find-unmatched = { $a } steht nicht in deiner Liste der installierten Programme.
explorerV3-find-unmatchedHint = Es könnte portabel sein, oder sein Deinstallationsprogramm ist schon weg. Die erzwungene Deinstallation kann nach dem suchen, was es hinterlassen hat.
explorerV3-find-windows = Diese Datei gehört zu Windows, deshalb bietet Prune keine Deinstallation an.
explorerV3-find-missing = Diese Datei ist nicht mehr da.
explorerV3-find-noTarget = Prune konnte nicht erkennen, welches Programm diese Verknüpfung öffnet.
explorerV3-find-failed = Prune konnte das nicht nachschlagen: { $a }
explorerV3-drop-overlay = Programm oder Verknüpfung hier ablegen, um es zu finden
explorerV3-drop-overlayHint = Prune sucht das installierte Programm, zu dem es gehört.
explorerV3-drop-notProgram = Hier kann nur ein Programm (.exe) oder eine Verknüpfung (.lnk) abgelegt werden.
explorerV3-drop-unreadable = Prune konnte nicht lesen, wo diese Datei liegt.
explorerV3-shred-fromExplorer = Aus dem Datei-Explorer hinzugefügt. Nichts wird geschreddert, bevor du im nächsten Schritt bestätigst.
whatsNewV3-ui-title = Neu in Prune { $a }
whatsNewV3-ui-intro = Einiges, was Sie wissen sollten, und wo Sie es finden.
whatsNewV3-ui-gotIt = Verstanden
whatsNewV3-ui-showMe = Zeig es mir
whatsNewV3-ui-backgroundNote = Die Hintergrundoptionen in den Einstellungen sind alle aus, bis Sie sie einschalten.
whatsNewV3-ui-about-title = Neuheiten
whatsNewV3-ui-about-description = Sehen Sie, was sich in dieser Version geändert hat und wo Sie es finden.
whatsNewV3-ui-about-button = Neu in dieser Version
whatsNewV3-cards-rail-title = Eine Seitenleiste, die sich beim Darüberfahren öffnet
whatsNewV3-cards-rail-description = Zeigen Sie auf die Symbole links, um ihre Namen zu sehen. Sie klappt wieder zu, wenn Sie weggehen.
whatsNewV3-cards-diskMap-title = Festplattenkarte
whatsNewV3-cards-diskMap-description = Scannen Sie ein beliebiges Laufwerk, machen Sie dort weiter, wo Sie aufgehört haben, und durchsuchen oder exportieren Sie das Ergebnis.
whatsNewV3-cards-deepClean-title = Gründliche Bereinigung
whatsNewV3-cards-deepClean-description = Sie scannt einmal und merkt sich das Ergebnis, schreddert Dateien, hat eine Befehlszeile und nimmt eigene Orte auf.
whatsNewV3-cards-uninstaller-title = Deinstallation
whatsNewV3-cards-uninstaller-description = Richten Sie den Jäger auf ein Programm, nutzen Sie die Erzwungene Deinstallation für Hartnäckige, beobachten Sie Installationen und finden Sie Sicherungen und Verlauf in der Quarantäne.
whatsNewV3-cards-dashboard-title = Übersicht
whatsNewV3-cards-dashboard-description = Empfohlenes mit einem Klick bereinigen, sehen, was Sie freigegeben haben, bei wenig Speicherplatz gewarnt werden und eine Bereinigung rückgängig machen.
whatsNewV3-cards-settings-title = Mehr in den Einstellungen
whatsNewV3-cards-settings-description = Geplante Bereinigung bei geschlossenem Prune, Start mit Windows, ein Kontextmenü und immer als Administrator ausführen.
diskMapCountingV1-counting = Ordner werden gezählt…
diskMapCountingV1-countingTypes = Dateitypen werden gezählt…
diskMapCountingV1-failed = Dieser Ordner konnte nicht gezählt werden: { $a }
diskMapCountingV1-retry = Erneut versuchen
deepCleanRunRemovalV1-label = Für diese Bereinigung
deepCleanRunRemovalV1-quarantine = Quarantäne
deepCleanRunRemovalV1-recycle = Papierkorb
deepCleanRunRemovalV1-deleteNow = Jetzt löschen
deepCleanRunRemovalV1-hint = Nur für diesen Durchgang — Ihre Standardeinstellung bleibt unverändert.
sourcesV4-badges-chocolatey = Chocolatey
sourcesV4-badges-unregistered = Nicht registriert
sourcesV4-badges-feature = Feature
sourcesV4-badges-update = Update
sourcesV4-actions-remove = Entfernen…
sourcesV4-actions-turnOff = Deaktivieren
sourcesV4-actions-required = Erforderlich
sourcesV4-actions-requiredAria = { $name }: Windows benötigt dieses Feature, daher deaktiviert Prune es nicht.
sourcesV4-actions-chocoUninstall = Mit Chocolatey deinstallieren
sourcesV4-summaryNoSize = { $shown } von { $total } angezeigt
sourcesV4-unregisteredDefinition = Programmordner, die kein installiertes Programm, kein Dienst, Treiber oder Task beansprucht. Manche sind portable Tools, die Sie absichtlich dort abgelegt haben; andere hat ein Deinstallationsprogramm zurückgelassen. Entfernen öffnet Erzwungene Deinstallation, das alles zeigt, was es findet, bevor etwas gelöscht wird.
sourcesV4-windowsDefinition = Aktivierte Windows-Features und die installierten Updates. Eines zu deaktivieren oder zu entfernen ändert Windows selbst, daher erstellt Prune zuerst einen Wiederherstellungspunkt.
sourcesV4-dialog-chocoHeading = { $name } mit Chocolatey deinstallieren?
sourcesV4-dialog-chocoBody = Chocolatey führt die eigene Deinstallation des Pakets aus und aktualisiert seine Einträge, sodass es das Paket nicht mehr als installiert zählt.
sourcesV4-dialog-featureHeading = { $name } deaktivieren?
sourcesV4-dialog-featureBody = Das ändert Windows selbst. Prune erstellt zuerst einen Wiederherstellungspunkt und deaktiviert dann das Feature. Sie können es später unter „Windows-Features“ in der Systemsteuerung wieder aktivieren.
sourcesV4-dialog-updateHeading = { $name } deinstallieren?
sourcesV4-dialog-updateBody = Das ändert Windows selbst. Prune erstellt zuerst einen Wiederherstellungspunkt, dann entfernt das Update-Installationsprogramm von Windows das Update und bittet Sie um Bestätigung. Windows Update bietet es später möglicherweise erneut an.
sourcesV4-dialog-adminNote = Windows fragt nach Administratorrechten.
sourcesV4-dialog-noRestorePoint = Prune konnte keinen Wiederherstellungspunkt erstellen: { $reason }
sourcesV4-dialog-noRestorePointAsk = Ohne fortfahren? Falls etwas schiefgeht, gibt es keinen Wiederherstellungspunkt, zu dem Sie zurückkehren können.
sourcesV4-dialog-continueWithout = Ohne Wiederherstellungspunkt fortfahren
sourcesV4-dialog-cancelledByUser = Nichts wurde geändert: Administratorrechte wurden nicht erteilt.
sourcesV4-dialog-done = Fertig.
sourcesV4-dialog-doneRestart = Fertig. Starten Sie Windows neu, um abzuschließen.
sourcesV4-dialog-working = Wird ausgeführt…
sourcesV4-dialog-cancel = Abbrechen
sourcesV4-dialog-close = Schließen
sourcesV4-dialog-confirmChoco = Deinstallieren
sourcesV4-dialog-confirmFeature = Deaktivieren
sourcesV4-dialog-confirmUpdate = Update deinstallieren
wizardV5-setting-heading = Während der Deinstallation
wizardV5-setting-title = Deinstallationsassistenten für mich beantworten
wizardV5-setting-description = Wenn ein Deinstallationsprogramm keinen stillen Modus hat, klickt Prune in seinem Assistenten für Sie auf Weiter, Deinstallieren und Fertigstellen, wählt „später neu starten“ und entfernt Haken bei Angeboten, eine Website zu öffnen. Bei allem, was Sie selbst beantworten sollten, gibt Prune den Assistenten an Sie zurück: Ihre Einstellungen oder Daten, etwas zum Eintippen oder eine Schaltfläche, die es nicht kennt. Deinstallationsprogramme, die als Administrator laufen, kann Prune nur beantworten, wenn Prune ebenfalls als Administrator läuft.
wizardV5-answered-pressed = Beantworte das Deinstallationsprogramm: „{ $label }“ geklickt
wizardV5-answered-unticked = Beantworte das Deinstallationsprogramm: Haken bei „{ $label }“ entfernt
wizardV5-answered-chose = Beantworte das Deinstallationsprogramm: „{ $label }“ gewählt
wizardV5-handover-personal = Das Deinstallationsprogramm fragt nach Ihren eigenen Einstellungen oder Daten, das beantworten Sie also selbst. Sein Fenster ist jetzt im Vordergrund.
wizardV5-handover-typing = Das Deinstallationsprogramm möchte, dass etwas eingegeben wird. Sein Fenster ist jetzt im Vordergrund.
wizardV5-handover-unknownButton = Das Deinstallationsprogramm zeigt eine Schaltfläche, die Prune nicht kennt, deshalb hat es aufgehört zu antworten. Sein Fenster ist jetzt im Vordergrund.
wizardV5-handover-unknownChoice = Das Deinstallationsprogramm fragt etwas, das Prune nicht erraten wird. Sein Fenster ist jetzt im Vordergrund.
wizardV5-handover-loop = Dieselbe Frage kam immer wieder, deshalb hat Prune aufgehört zu antworten. Das Fenster des Deinstallationsprogramms ist jetzt im Vordergrund.
wizardV5-handover-elevated = Dieses Deinstallationsprogramm läuft als Administrator, daher kann Prune es nur beantworten, wenn Prune ebenfalls als Administrator läuft. Sein Fenster ist jetzt im Vordergrund.
wizardV5-handover-tooMany = Das Deinstallationsprogramm hat immer weiter gefragt, deshalb hat Prune aufgehört zu antworten. Sein Fenster ist jetzt im Vordergrund.
sigV6-badges-unsigned = Unsigniert
sigV6-badges-broken = Signatur beschädigt
sigV6-definition = Programme, deren eigene Dateien keine gültige digitale Signatur tragen. Fehlende Signaturen sind bei kostenlosen und Open-Source-Tools üblich und kein Beweis für Schaden. Eine beschädigte Signatur ist etwas anderes: Die Datei wurde geändert, nachdem der Herausgeber sie signiert hat.
sigV6-dialog-signedBy = Digital signiert von { $name }.
sigV6-dialog-unsigned = Seine Dateien sind nicht digital signiert.
sigV6-dialog-broken = Seine digitale Signatur passt nicht zur Datei: Die Datei wurde nach dem Signieren geändert.
sigV6-groups-sources = Woher Programme stammen
sigV6-groups-checks = Was einen Blick wert ist
otherV7-button = Andere Konten…
otherV7-title = Andere Konten
otherV7-intro = Programme, die jemand nur für sein eigenes Konto installiert hat, liegen in seinem Teil der Registrierung und erscheinen deshalb nicht in dieser Liste. Prune kann sie lesen, dafür sind Administratorrechte nötig. Es wird nichts geändert.
otherV7-accounts = Konten auf diesem PC: { $names }
otherV7-scan = Ihre Programme lesen
otherV7-scanning = Wird gelesen…
otherV7-cancelled = Nichts wurde gelesen: Administratorrechte wurden nicht erteilt.
otherV7-found = Programme: { $n }
otherV7-unreadable = Konnte nicht gelesen werden
otherV7-whereToFind = Sie stehen jetzt unter „Andere Konten“ in der Liste.
otherV7-nothingFound = Keines dieser Konten hat eigene Programme.
otherV7-definition = Programme, die nur für ein anderes Konto auf diesem PC installiert sind. Prune kann das Deinstallationsprogramm eines anderen Kontos nicht für dieses ausführen: Es würde auf Ihrem Konto wirken, nicht auf dem anderen. Entfernen öffnet die erzwungene Deinstallation, die findet, was das Programm hinterlassen hat, und es Sie zuerst prüfen lässt.
otherV7-cancel = Abbrechen
otherV7-close = Schließen
otherV7-readAgain = Erneut lesen
whatsNewV31-ui-title = Neu in Prune { $a }
whatsNewV31-ui-intro = Einiges, was Sie wissen sollten, und wo Sie es finden.
whatsNewV31-ui-gotIt = Verstanden
whatsNewV31-ui-showMe = Zeig es mir
whatsNewV31-ui-backgroundNote = Das Beantworten von Deinstallationsassistenten ist aus, bis Sie es einschalten.
whatsNewV31-cards-sources-title = Mehr Programme unter Anwendungen
whatsNewV31-cards-sources-description = Chocolatey-Pakete, Ordner, die kein installiertes Programm beansprucht, und die Features und Updates von Windows selbst, jeweils in einer eigenen Liste.
whatsNewV31-cards-otherAccounts-title = Programme anderer Konten
whatsNewV31-cards-otherAccounts-description = Sehen Sie, was die anderen Personen auf diesem PC nur für sich selbst installiert haben, mit einer einzigen Administratorabfrage.
whatsNewV31-cards-signatures-title = Digitale Signaturen
whatsNewV31-cards-signatures-description = Windows prüft die Dateien jedes Programms. Mit dem Filter „Unsigniert“ sehen Sie, was nicht signiert ist oder nach dem Signieren geändert wurde.
whatsNewV31-cards-wizards-title = Deinstallationsassistenten für mich beantworten
whatsNewV31-cards-wizards-description = Prune kann für Sie auf Weiter, Deinstallieren und Fertigstellen klicken und gibt den Assistenten zurück, wenn eine Frage Ihre ist.
whatsNewV31-cards-startup-title = Autostart, vollständig verwaltet
whatsNewV31-cards-startup-description = Tasks und Dienste ein- und ausschalten, einen Eintrag starten oder beenden, einen hinzufügen und alle ungültigen Einträge auf einmal entfernen.
whatsNewV31-cards-leftovers-title = Reste-Scans finden mehr
whatsNewV31-cards-leftovers-description = Windows-Caches eines entfernten Programms, Fehlerberichte, Prefetch-Spuren und in Dokumenten zurückgelassene Einstellungen.
hiddenProgramsV1-hide = Aus der Liste ausblenden
hiddenProgramsV1-unhide = Wieder einblenden
hiddenProgramsV1-badge = Ausgeblendet
hiddenProgramsV1-showHidden = Ausgeblendete zeigen ({ $n })
hiddenProgramsV1-hiddenToast = { $name } ist in der Liste ausgeblendet.
hiddenProgramsV1-unhiddenToast = { $name } ist wieder in der Liste.
hiddenProgramsV1-saveFailed = Die ausgeblendeten Programme konnten nicht gespeichert werden.
hiddenProgramsV1-allHidden = Alles hier ist in der Liste ausgeblendet.
propertiesV1-button = Eigenschaften
propertiesV1-opening = Wird geöffnet…
propertiesV1-failed = Eigenschaften konnten nicht geöffnet werden: { $reason }
sizeUnitsV1-setting-title = Größeneinheiten
sizeUnitsV1-setting-description = Wie Prune Größen schreibt – auf allen Seiten, im Infobereich und in Benachrichtigungen. Der Explorer rechnet 1024 Byte pro Kilobyte, Laufwerkshersteller rechnen mit 1000. Deshalb zeigt Windows ein 1-TB-Laufwerk als 931 GB an.
sizeUnitsV1-options-windows = Wie im Explorer (KB, MB · 1024)
sizeUnitsV1-options-binary = Binär (KiB, MiB · 1024)
sizeUnitsV1-options-decimal = Dezimal (KB, MB · 1000)
sizeUnitsV1-gibUnit = GiB
windowsToolsV1-button = Windows-Tools
windowsToolsV1-title = Windows-Tools
windowsToolsV1-intro = Die Windows-eigenen Tools, einen Klick entfernt. Jedes öffnet sich genau wie aus dem Startmenü; Prune startet es nur.
windowsToolsV1-loading = Tools auf diesem PC werden gesucht…
windowsToolsV1-loadError = Die Tools konnten nicht aufgelistet werden: { $reason }
windowsToolsV1-groups-repair = Reparieren
windowsToolsV1-groups-diagnose = Diagnose
windowsToolsV1-groups-manage = Verwalten
windowsToolsV1-groups-programs = Programme
windowsToolsV1-groups-network = Netzwerk
windowsToolsV1-groups-access = Sicherheit und Barrierefreiheit
windowsToolsV1-admin = Fragt nach Administratorrechten
windowsToolsV1-console = Läuft in einer Eingabeaufforderung, die offen bleibt
windowsToolsV1-open = Öffnen
windowsToolsV1-run = Ausführen
windowsToolsV1-opening = Wird geöffnet…
windowsToolsV1-cancelled = Windows hat keine Berechtigung erhalten, daher wurde nichts gestartet.
windowsToolsV1-failed = Konnte nicht gestartet werden: { $reason }
windowsToolsV1-flushed = DNS-Cache geleert.
windowsToolsV1-close = Schließen
windowsToolsV1-tools-systemRestore-name = Systemwiederherstellung
windowsToolsV1-tools-systemRestore-description = Setzt Windows auf einen früheren Wiederherstellungspunkt zurück.
windowsToolsV1-tools-sfc-name = Systemdateiprüfung
windowsToolsV1-tools-sfc-description = Findet und repariert beschädigte Windows-Dateien.
windowsToolsV1-tools-dism-name = Windows-Abbild reparieren
windowsToolsV1-tools-dism-description = Repariert das Windows-Abbild, aus dem die Systemdateiprüfung wiederherstellt.
windowsToolsV1-tools-chkdsk-name = Datenträger prüfen
windowsToolsV1-tools-chkdsk-description = Sucht auf dem Windows-Laufwerk nach Dateisystemfehlern, ohne etwas zu ändern.
windowsToolsV1-tools-diskCleanup-name = Datenträgerbereinigung
windowsToolsV1-tools-diskCleanup-description = Die Windows-eigene Bereinigung für temporäre und Systemdateien.
windowsToolsV1-tools-systemInformation-name = Systeminformationen
windowsToolsV1-tools-systemInformation-description = Hardware, Treiber und Windows-Details in einem Bericht.
windowsToolsV1-tools-eventViewer-name = Ereignisanzeige
windowsToolsV1-tools-eventViewer-description = Die Protokolle von Windows zu Fehlern, Warnungen und Ereignissen.
windowsToolsV1-tools-resourceMonitor-name = Ressourcenmonitor
windowsToolsV1-tools-resourceMonitor-description = Live-Auslastung von Prozessor, Arbeitsspeicher, Datenträger und Netzwerk je Programm.
windowsToolsV1-tools-directxDiagnostics-name = DirectX-Diagnose
windowsToolsV1-tools-directxDiagnostics-description = Grafik- und Sounddetails, mit einem Bericht zum Speichern.
windowsToolsV1-tools-systemProperties-name = Systemeigenschaften
windowsToolsV1-tools-systemProperties-description = Leistung, virtueller Arbeitsspeicher, Umgebungsvariablen und Wiederherstellung.
windowsToolsV1-tools-services-name = Dienste
windowsToolsV1-tools-services-description = Windows-Dienste starten, beenden und ihren Starttyp wählen.
windowsToolsV1-tools-taskScheduler-name = Aufgabenplanung
windowsToolsV1-tools-taskScheduler-description = Alles, was nach Zeitplan oder bei einem Ereignis ausgeführt wird.
windowsToolsV1-tools-deviceManager-name = Geräte-Manager
windowsToolsV1-tools-deviceManager-description = Hardware und Treiber: aktualisieren, zurücksetzen oder deaktivieren.
windowsToolsV1-tools-diskManagement-name = Datenträgerverwaltung
windowsToolsV1-tools-diskManagement-description = Partitionen, Volumes und Laufwerksbuchstaben.
windowsToolsV1-tools-sharedFolders-name = Freigegebene Ordner
windowsToolsV1-tools-sharedFolders-description = Was dieser PC im Netzwerk freigibt und wer es geöffnet hat.
windowsToolsV1-tools-groupPolicy-name = Gruppenrichtlinie
windowsToolsV1-tools-groupPolicy-description = Lokale Richtlinieneinstellungen, in den Editionen Pro und Enterprise.
windowsToolsV1-tools-programsAndFeatures-name = Programme und Features
windowsToolsV1-tools-programsAndFeatures-description = Die Liste installierter Programme in der Systemsteuerung.
windowsToolsV1-tools-optionalFeatures-name = Windows-Features
windowsToolsV1-tools-optionalFeatures-description = Optionale Teile von Windows ein- oder ausschalten.
windowsToolsV1-tools-networkConnections-name = Netzwerkverbindungen
windowsToolsV1-tools-networkConnections-description = Netzwerkadapter und ihre Einstellungen.
windowsToolsV1-tools-flushDns-name = DNS-Cache leeren
windowsToolsV1-tools-flushDns-description = Löscht gemerkte Websiteadressen, was eine Website, die nicht lädt, oft wieder erreichbar macht.
windowsToolsV1-tools-windowsSecurity-name = Windows-Sicherheit
windowsToolsV1-tools-windowsSecurity-description = Virenschutz, Firewall und Gerätesicherheit.
windowsToolsV1-tools-onScreenKeyboard-name = Bildschirmtastatur
windowsToolsV1-tools-onScreenKeyboard-description = Eine Tastatur auf dem Bildschirm, bedienbar mit Maus oder Touch.
junkFiles-open = Datenmüll
junkFiles-title = Datenmüll
junkFiles-intro = Findet übrig gebliebene temporäre Dateien, Caches und Sicherungen anhand des Namens auf den Laufwerken und in den Ordnern, die du auswählst – mit den Mustern aus Einstellungen › Bereinigung. Entfernt wird erst, was du anhakst und bestätigst.
junkFiles-where = Wo gesucht wird
junkFiles-folderPlaceholder = Ordner hinzufügen, z. B. D:\Downloads
junkFiles-folderAria = Zu durchsuchender Ordner
junkFiles-addFolder = Hinzufügen
junkFiles-foldersLabel = Zu durchsuchende Ordner
junkFiles-removeFolder = { $path } entfernen
junkFiles-lookingFor = Gesucht wird
junkFiles-editPatterns = Muster bearbeiten
junkFiles-scan = Suchen
junkFiles-scanAgain = Erneut suchen
junkFiles-noPlaces = Wähle ein Laufwerk oder füge einen Ordner hinzu.
junkFiles-progress = { $entries } Einträge durchsucht · { $found } gefunden
junkFiles-idle = Die Suche entfernt nichts. Dateien erscheinen hier, sobald sie gefunden werden.
junkFiles-empty = Dort wurde kein Datenmüll gefunden.
junkFiles-stoppedEmpty = Angehalten, bevor etwas gefunden wurde.
junkFiles-found = { $count } Dateien · { $size }
junkFiles-stopped = Angehalten: Diese wurden vorher gefunden.
junkFiles-skipped-lead = { $n } weitere passende Dateien wurden nicht angetastet:
junkFiles-skipped-recent = { $n } in den letzten { $hours } Stunden geändert
junkFiles-skipped-protected = { $n } an geschützten Orten
junkFiles-skipped-excluded = { $n } in den Einstellungen ausgeschlossen
junkFiles-skipped-executable = { $n } Programme oder Systemdateien
junkFiles-skipped-folders = { $n } geschützte oder ausgeschlossene Ordner wurden nicht durchsucht: Windows, Program Files, die eigenen Ordner installierter Programme und deine Ausschlüsse.
junkFiles-truncated = Die Suche hat ihre Grenze erreicht, bevor sie fertig war. Was sie gefunden hat, stimmt; es kann mehr geben.
junkFiles-truncatedMatches = Nur die ersten 20.000 Treffer werden aufgeführt. Durchsuche einen kleineren Ordner, um den Rest zu sehen.
junkFiles-unreadable = Windows hat Prune nicht in { $path } hineinsehen lassen.
junkFiles-refusedRoot-missing = { $p } ist kein vorhandener Ordner und wurde übersprungen.
junkFiles-refusedRoot-relative = { $p } ist kein vollständiger Pfad und wurde übersprungen.
junkFiles-refusedRoot-climb = { $p } enthält „..“ und wurde übersprungen.
junkFiles-refusedRoot-protected = { $p } ist ein geschützter Ort und wird nie durchsucht.
junkFiles-group-tickAll = Alle { $pattern }-Dateien anhaken
junkFiles-group-showAll = Alle { $n } anzeigen
junkFiles-group-showFewer = Weniger anzeigen
junkFiles-describe-tmp = Temporäre Dateien
junkFiles-describe-temp = Temporäre Dateien
junkFiles-describe-tilde = Office-Besitzerdateien und andere ~-Dateien
junkFiles-describe-tildeExt = Sicherungskopien von Editoren
junkFiles-describe-chk = chkdsk-Fragmente in FOUND-Ordnern
junkFiles-describe-old = Beiseitegelegte alte Versionen
junkFiles-describe-gid = Indexcaches der Windows-Hilfe
junkFiles-describe-dmp = Absturzabbilder
junkFiles-describe-thumbs = Alte Miniaturansicht-Caches
junkFiles-describe-bak = Sicherungen, oft absichtlich behalten
junkFiles-describe-log = Protokolldateien
junkFiles-openFolder = Ordner mit { $name } öffnen
junkFiles-selected = { $n } ausgewählt · { $size }
junkFiles-removeButton-quarantine = In die Quarantäne
junkFiles-removeButton-recycle = In den Papierkorb
junkFiles-removeButton-delete = Löschen
junkFiles-confirm-quarantine = { $n } Dateien ({ $size }) in die Quarantäne verschieben? Du kannst sie aus der Quarantäne zurückholen.
junkFiles-confirm-recycle = { $n } Dateien ({ $size }) in den Papierkorb verschieben? Du kannst sie von dort zurückholen.
junkFiles-confirm-delete = { $n } Dateien ({ $size }) endgültig löschen? Das lässt sich nicht rückgängig machen.
junkFiles-removing = Wird entfernt…
junkFiles-close = Schließen
junkFiles-toast-removed = { $n } Dateien Datenmüll entfernt.
junkFiles-toast-kept = { $n } Dateien wurden an ihrem Platz gelassen.
junkFiles-toast-keptDetail = Sie waren in Gebrauch, haben sich seit der Suche geändert oder gelten nach deinen Einstellungen nicht mehr als Datenmüll.
junkFiles-errors-noRoots = Wähle ein Laufwerk oder füge einen Ordner hinzu.
junkFiles-errors-noPatterns = Kein Muster ist eingeschaltet. Schalte welche in Einstellungen › Bereinigung ein.
junkFiles-errors-noUsableRoots = Keiner dieser Orte lässt sich durchsuchen.
junkFiles-errors-failed = Die Suche ist fehlgeschlagen: { $m }
junkFiles-errors-removeFailed = Nichts wurde entfernt: { $m }
junkFiles-settings-title = Muster für Datenmüll
junkFiles-settings-description = Wonach die Datenmüll-Suche der Gründlichen Bereinigung sucht. Treffer von Mustern mit der Markierung Standardmäßig angehakt beginnen angehakt, weil diese Dateien nur Zwischenstände sind oder sich selbst neu aufbauen; alles andere hakst du selbst an. Programme, Bibliotheken und desktop.ini werden nie angeboten, egal welches Muster.
junkFiles-settings-ariaLabel = Neues Muster für Datenmüll
junkFiles-settings-formatHint = Ein Dateiname mit * für beliebige Zeichen und ? für eines, etwa *.tmp. Groß- und Kleinschreibung spielt keine Rolle.
junkFiles-settings-empty = Keine Muster. Füge eines hinzu oder setze auf die Standardwerte zurück.
junkFiles-settings-lookFor = Nach { $p } suchen
junkFiles-settings-preselected = Standardmäßig angehakt
junkFiles-settings-remove = { $p } entfernen
junkFiles-settings-reset = Auf Standard zurücksetzen
junkFiles-settings-resetConfirm = Deine Liste durch die Standardwerte ersetzen? Selbst hinzugefügte Muster werden entfernt.
junkFiles-settings-error-empty = Gib zuerst ein Muster ein.
junkFiles-settings-error-long = Dieses Muster ist zu lang.
junkFiles-settings-error-separator = Ein Muster ist ein Dateiname, kein Ordner und kein Pfad.
junkFiles-settings-error-invalid = Es enthält ein Zeichen, das kein Dateiname haben kann.
junkFiles-settings-error-everything = Das würde auf jede Datei passen.
junkFiles-settings-error-executable = Programme, Bibliotheken, Treiber und Installationsprogramme sind nie Datenmüll.
junkFiles-settings-error-desktopIni = Das würde auf desktop.ini passen, die einem Ordner sein Symbol und seinen Namen gibt.
junkFiles-settings-error-duplicate = Dieses Muster steht schon in der Liste.
junkFiles-settings-error-tooMany = Die Liste ist voll.
junkFiles-settings-error-failed = Die Änderung wurde nicht gespeichert: { $m }
whatsNewV32-ui-title = Neu in Prune { $a }
whatsNewV32-ui-intro = Einiges, was Sie wissen sollten, und wo Sie es finden.
whatsNewV32-ui-gotIt = Verstanden
whatsNewV32-ui-showMe = Zeig es mir
whatsNewV32-ui-backgroundNote = Datenmüll lässt Sicherungen und Protokolle in Ruhe, bis Sie diese Muster einschalten.
whatsNewV32-cards-junkFiles-title = Datenmüll
whatsNewV32-cards-junkFiles-description = Finden Sie temporäre Dateien, Caches und Absturzabbilder anhand des Namens auf den Laufwerken und in den Ordnern Ihrer Wahl, mit einer Musterliste, die Sie bearbeiten können.
whatsNewV32-cards-windowsTools-title = Windows-Tools an einem Ort
whatsNewV32-cards-windowsTools-description = Systemwiederherstellung, Systemdateiprüfung, Ereignisanzeige, Geräte-Manager und weitere Tools von Windows selbst, jedes mit einer Zeile dazu, wofür es da ist.
whatsNewV32-cards-hidePrograms-title = Programme aus der Liste ausblenden
whatsNewV32-cards-hidePrograms-description = „Aus der Liste ausblenden“ nimmt ein Programm aus den Zeilen und Summen, ohne es zu verändern. „Ausgeblendete zeigen“ holt es zurück.
whatsNewV32-cards-properties-title = Eigenschaften direkt aus der Programmliste
whatsNewV32-cards-properties-description = Das Menü einer Zeile öffnet das Eigenschaften-Fenster von Windows für die ausführbare Datei des Programms: Version, Firma, Signaturen und Kompatibilität.
whatsNewV32-cards-installTraces-title = Installationsspuren mitnehmen
whatsNewV32-cards-installTraces-description = Unter „Mit Überwachung installieren“ exportieren Sie eine aufgezeichnete Installation oder alle in eine Datei und importieren sie hier oder auf einem anderen PC.
whatsNewV32-cards-sizeUnits-title = Wählen, wie Größen geschrieben werden
whatsNewV32-cards-sizeUnits-description = Auf Basis 1024 wie der Explorer, dieselben Zahlen mit KiB und MiB, oder auf Basis 1000 wie Laufwerkshersteller, sodass ein 1-TB-Laufwerk 1 TB anzeigt.
whatsNewV32-cards-startupDisabled-title = Alle deaktivierten Einträge entfernen
whatsNewV32-cards-startupDisabled-description = Ein Klick entfernt alle Run-Einträge und Verknüpfungen im Autostart-Ordner, die Sie ausgeschaltet haben, als einen Stapel mit einem Rückgängig.
uninstallModal-result-headline-quarantine = { $items } in die Quarantäne verschoben
uninstallModal-result-headline-recycle = { $items } in den Papierkorb verschoben
uninstallModal-result-headline-permanent = { $items } endgültig gelöscht
uninstallModal-result-freed = freigegeben
uninstallModal-result-files = Dateien
uninstallModal-result-registryKeys = Registrierungsschlüssel
uninstallModal-result-tasks = Geplante Aufgaben
uninstallModal-result-values =
    { $n ->
        [one] und { $n } Wert
       *[other] und { $n } Werte
    }
uninstallModal-result-where-quarantine = Jederzeit über den Bildschirm Quarantäne wiederherstellbar.
uninstallModal-result-where-recycle = Die Dateien liegen im Papierkorb. Die Registrierungsschlüssel wurden vorher in der Quarantäne gesichert.
uninstallModal-result-where-permanent = Die Dateien lassen sich nicht wiederherstellen. Die Registrierungsschlüssel wurden vorher in der Quarantäne gesichert.
whatsNewV40-cards-native-title = Eine native Windows-App
whatsNewV40-cards-native-description = Prune wurde von Grund auf neu geschrieben. Es öffnet sich schneller und braucht viel weniger Arbeitsspeicher.
whatsNewV40-cards-programs-title = Deine Programme, schneller da
whatsNewV40-cards-programs-description = Anwendungen zeigt viel früher, was installiert ist, und die Größen folgen, sobald sie gemessen sind.
whatsNewV40-cards-idle-title = Ruhig im Hintergrund
whatsNewV40-cards-idle-description = Wenn nichts zu tun ist, lässt Prune den Prozessor in Ruhe.
whatsNewV40-cards-kept-title = Alles ist, wo du es gelassen hast
whatsNewV40-cards-kept-description = Deine Einstellungen, Quarantäne, Sicherungen und dein Verlauf wurden aus der vorherigen Version übernommen.
freeUp-recentlyRemoved = Kürzlich entfernt
startup-recommended-button = Empfohlen
startup-recommended-title = Ausschalten, was warten kann
startup-recommended-intro = Diese starten mit dem PC, funktionieren aber genauso gut, wenn Sie sie selbst öffnen. Jedes lässt sich wieder einschalten.
startup-recommended-chat = Eine Chat-App. Nachrichten kommen, sobald Sie sie öffnen.
startup-recommended-games = Ein Spiele-Launcher. Er startet, wenn Sie spielen.
startup-recommended-music = Eine Musik-App. Sie öffnet sich, wenn Sie Musik wollen.
startup-recommended-turnOff = Ausschalten
startup-recommended-card = Autostart-Programme, die warten können: { $n }
startup-recommended-review = Ansehen
modules-duplicates = Dateien finden, die exakte Kopien voneinander sind.
modules-quarantine = Sehen, was Prune beiseitegelegt hat, und es zurücklegen. Den Tab zu entfernen ändert nicht, wie Dateien entfernt werden.
uninstallModal-restorePointFirst = Zuerst einen Wiederherstellungspunkt erstellen
uninstallModal-restorePointToday = Windows erlaubt einen Wiederherstellungspunkt pro Tag, und aus den letzten 24 Stunden gibt es bereits einen.
uninstallModal-protectionOff = Kein Wiederherstellungspunkt erstellt: Der Computerschutz scheint für das Windows-Laufwerk ausgeschaltet zu sein. Ist er an, nutzt Windows etwas Speicherplatz für Wiederherstellungspunkte.
uninstallModal-protectionTurnOn = Computerschutz einschalten
uninstallModal-protectionOn = Der Computerschutz ist eingeschaltet. Bei der nächsten Deinstallation kann ein Wiederherstellungspunkt erstellt werden.
uninstallModal-protectionFailed = Windows konnte ihn nicht einschalten: { $reason }
nav-brokenShortcuts = Defekte Verknüpfungen
nav-installer = Installation
modules-brokenShortcuts = Verknüpfungen finden, deren Programm fehlt, und sie reparieren oder entfernen.
modules-installer = Apps in winget finden oder die gespeicherten zurückholen und ankreuzen, was installiert werden soll.
brokenShortcuts-subtitle = Verknüpfungen auf dem Desktop, im Startmenü und in der Taskleiste, die auf eine Datei zeigen, die es nicht mehr gibt.
brokenShortcuts-loading = Verknüpfungen werden durchsucht…
brokenShortcuts-none = Keine defekten Verknüpfungen.
brokenShortcuts-found = Defekte Verknüpfungen: { $count }
brokenShortcuts-refresh = Erneut prüfen
brokenShortcuts-removeAll = Alle entfernen
brokenShortcuts-change = Ziel ändern
brokenShortcuts-ignore = Ignorieren
brokenShortcuts-showIgnored = Ignoriert: { $count }
brokenShortcuts-stopIgnoring = Nicht mehr ignorieren
brokenShortcuts-desktop = Desktop
brokenShortcuts-startMenu = Startmenü
brokenShortcuts-taskbar = Taskleiste
brokenShortcuts-removed = Entfernt: { $count }
brokenShortcuts-changed = { $name } öffnet jetzt die gewählte Datei.
brokenShortcuts-error = Die Verknüpfungen konnten nicht gelesen werden: { $error }
brokenShortcuts-failed = Das hat nicht funktioniert: { $error }
installer-subtitle = In winget suchen oder eine gespeicherte Liste öffnen, die gewünschten Apps ankreuzen, und winget installiert sie. Prune lädt selbst nie ein Installationsprogramm herunter.
installer-search = In winget suchen
installer-find = Suchen
installer-open = Gespeicherte Liste öffnen
installer-save = Meine Apps speichern
installer-searching = Suche läuft…
installer-none = Nichts gefunden.
installer-found = Apps: {$count}
installer-noWinget = winget ist auf diesem PC nicht vorhanden. Es gehört zum App-Installer aus dem Microsoft Store.
installer-checking = Herausgeber wird geprüft…
installer-noPublisher = Herausgeber unbekannt
installer-tickAll = Alle ankreuzen
installer-install = Installieren ({$count})
installer-ask = Die angekreuzten Apps ({$count}) installieren? Damit werden ihre Lizenzbedingungen akzeptiert.
installer-cancel = Abbrechen
installer-stop = Nach dieser anhalten
installer-waiting = Wartet
installer-installing = Wird installiert…
installer-installed = Installiert
installer-already = Bereits installiert
installer-failed = Fehlgeschlagen: {$error}
installer-saved = In {$name} gespeicherte Apps: {$count}. Programme, die winget nicht kennt, fehlen darin.
installer-done = Installiert: {$installed}. Fehlgeschlagen: {$failed}.
installer-error = Das hat nicht geklappt: {$error}
guide-explain = Erklären
guide-more = Mehr Optionen
guide-less = Weniger Optionen
guide-about-dashboard = Dein PC auf einen Blick: wie voll das Laufwerk ist, wie es ihm geht und was den meisten Platz belegt. Von hier aus wird nichts verändert.
guide-about-diskmap = Hier siehst du, welche Ordner dein Laufwerk füllen. Ansehen ändert nichts, und vor dem Entfernen wird immer gefragt.
guide-about-applications = Das sind die Programme auf diesem PC. Beim Deinstallieren läuft das eigene Deinstallationsprogramm, danach werden Reste gesucht, die du prüfen kannst.
guide-about-startup = Diese öffnen sich beim Anmelden von selbst. Ausschalten entfernt sie nicht, und du kannst sie wieder einschalten.
guide-about-deepclean = Hier werden Dateien gefunden, die dein PC nicht mehr braucht. Entfernt wird erst, wenn du auf Bereinigen drückst und bestätigst.
guide-about-duplicates = Hier werden Dateien gefunden, die exakte Kopien voneinander sind. Eine davon bleibt immer erhalten.
guide-about-quarantine = Was Prune entfernt hat, wartet hier. Wiederherstellen legt es zurück; hier gelöscht ist es endgültig weg.
guide-about-brokenshortcuts = Diese Verknüpfungen zeigen auf etwas, das nicht mehr da ist. Sie zu entfernen entfernt kein Programm.
guide-about-installer = Hier findest du Apps und installierst sie mit der Paketverwaltung von Windows. Du wählst jede selbst aus.
guide-about-settings = Wie Prune aussieht und sich verhält. Nichts hier berührt deine Dateien.
guide-recommended = Empfohlen
advice-nothing = Hier ist nichts zu tun.
advice-open = { $screen } öffnen
advice-driveFull = Dein Laufwerk ist fast voll: { $free } von { $total } frei.
advice-cleanable = { $size } lassen sich bereinigen, ohne etwas zu verlieren.
advice-measure = Messen, was bereinigt werden kann. Messen entfernt nichts.
advice-startupWaiting = Programme, die bei der Anmeldung starten und warten können: { $n }
advice-orphans = Einträge von Programmen, die nicht mehr da sind: { $n }
advice-scanDrive = Scanne ein Laufwerk, um die größten Ordner zu sehen.
advice-folderWindows = Windows selbst. Lass es in Ruhe.
advice-folderPrograms = Installierte Programme. Entferne sie unter Anwendungen.
advice-folderYours = Deine eigenen Dateien. Sieh hinein, bevor du etwas entfernst.
advice-goneUninstaller = Das Deinstallationsprogramm fehlt.
advice-goneFolder = Der Ordner fehlt.
advice-unopened = Seit { $date } nicht über Start oder den Desktop geöffnet.
advice-scanFirst = Erst scannen. Dann die Regeln ankreuzen, die nichts verlieren.
advice-safeRules = Nur die Regeln, die nichts verlieren.
advice-searchFirst = Durchsuche einen Ordner. Überzählige Kopien in Downloads werden angekreuzt.
advice-downloadsNone = Keine überzähligen Kopien in Downloads. Wähle selbst, was verschoben wird.
advice-downloadsTicked = Angekreuzte Kopien in Downloads: { $n } ({ $size }). Eine von jeder bleibt.
advice-noOld = Hier ist nichts älter als 30 Tage.
advice-oldBatches = Älter als 30 Tage: { $n } ({ $size }). Löschen gibt den Platz frei.
advice-broken = Verknüpfungen ins Leere: { $n }. Entfernte kommen in die Quarantäne.
advice-app-zip = Öffnet zip-, 7z- und rar-Dateien.
advice-app-video = Spielt fast jede Video- oder Tondatei ab.
advice-app-editor = Ein besserer Editor für Textdateien.
advice-app-pdf = Ein kleiner, schneller PDF-Betrachter.
advice-oneByOne = Einzeln anzeigen
startup-foldedNote = Dienste und geplante Aufgaben unter Mehr Optionen: { $n }
nav-features = Weitere Funktionen
features-lead = Optionale Tabs. Hinzufügen geht sofort, und beim Entfernen wird nichts gelöscht.
features-coming = Weitere Funktionen folgen.
features-add = Hinzufügen
features-remove = Entfernen
features-back = Zurück
features-sample = Beispieldaten. Nichts hier berührt deinen PC.
guide-about-features = Zusätzliche Tabs, die du bei Bedarf hinzufügen kannst. Die Vorschau zeigt vorher, wie sie aussehen.
nav-updates = App-Updates
modules-updates = Sieh, welche deiner Apps es in neuerer Version gibt, und aktualisiere die angekreuzten.
guide-about-updates = Dies fragt die Windows-eigene Paketverwaltung, welche Apps es in neuerer Version gibt. Nichts wird aktualisiert, bevor du es ankreuzt.
updates-subtitle = Apps auf diesem PC, von denen winget eine neuere Version hat. Kreuze an, was aktualisiert werden soll; winget erledigt den Rest.
updates-check = Erneut prüfen
updates-checking = Suche nach Updates…
updates-none = Alles, was winget kennt, ist aktuell.
updates-found = Updates: {$count}
updates-update = Aktualisieren ({$count})
updates-ask = Die angekreuzten Apps ({$count}) aktualisieren? Damit werden ihre Lizenzbedingungen akzeptiert. Schließe sie vorher.
updates-updating = Wird aktualisiert…
updates-updated = Aktualisiert
updates-current = Bereits aktuell
updates-done = Aktualisiert: {$updated}. Fehlgeschlagen: {$failed}.
advice-updates = Kleine Updates: {$n}
advice-updatesWhy = Sie behalten dieselbe Hauptversionsnummer, es ändert sich also wenig. Größere Sprünge wählst du selbst.
advice-updatesBig = Jedes Update hier wechselt zu einer neuen Hauptversion. Wähle aus, welche du möchtest.
nav-games = Spiele
modules-games = Alle Spiele deiner Launcher: Größe, Spielzeit und Deinstallieren.
guide-about-games = Die Spiele auf diesem PC, die größten zuerst. Deinstallieren öffnet dieselbe Prüfung wie bei Anwendungen.
games-subtitle = Alle Spiele auf diesem PC aus Steam und den anderen Launchern. Nur Steam speichert die gesamte Spielzeit.
games-loading = Launcher werden gelesen…
games-none = Keine Spiele von Steam, Epic Games, GOG, Ubisoft, Riot, Battle.net oder EA gefunden.
games-count = Spiele: { $count }
games-error = Die Spiele konnten nicht gelesen werden: { $error }
games-sortSize = Größe
games-sortLeft = Am längsten nicht gespielt
games-sortPlayed = Am meisten gespielt
games-hours = { $hours } Std. gespielt
games-lastPlayed = zuletzt gespielt { $date }
games-removeIn = Über { $launcher } entfernen
advice-games = Seit sechs Monaten nicht gespielt: { $n } ({ $size })
advice-gamesWhy = Deinstallieren gibt den Platz frei; der Launcher kann sie erneut installieren.
nav-restorePoints = Wiederherstellungspunkte
modules-restorePoints = Den Platz der Wiederherstellungspunkte sehen und ausgewählte löschen.
guide-about-restorepoints = Mit Wiederherstellungspunkten kann Windows nach einer schlechten Installation zurück. Hier stehen sie samt Platzbedarf.
restore-subtitle = Windows behält sie, um nach einer schlechten Installation oder einem Update zurückzugehen. Löschen lässt sich nicht rückgängig machen.
restore-show = Wiederherstellungspunkte anzeigen
restore-needsAdmin = Windows zeigt und löscht sie nur für Administratoren und wird deshalb nachfragen.
restore-reading = Warten auf Windows…
restore-declined = Du hast die Windows-Abfrage abgelehnt. Nichts wurde geändert.
restore-failed = Windows hat es nicht ausgeführt: { $error }
restore-none = Keine Wiederherstellungspunkte. Der Computerschutz ist vielleicht ausgeschaltet.
restore-count = Wiederherstellungspunkte: { $count }
restore-space = { $drive } { $used } von { $max } dafür reservierten belegt
restore-spaceNoLimit = { $drive } { $used } belegt
restore-delete = Löschen ({ $count })
restore-ask = Die angehakten Wiederherstellungspunkte ({ $count }) löschen? Das lässt sich nicht rückgängig machen: Zu diesen Daten kann Windows danach nicht zurück.
restore-deleted = Gelöscht: { $count }
restore-kept = Windows hat nicht gelöscht: { $count }
advice-restore = Mindestens den neuesten Wiederherstellungspunkt behalten.
advice-restoreWhy = Damit geht Windows nach einer schlechten Installation zurück. Ältere nur löschen, wenn du den Platz brauchst.
nav-organizer = Ordnen
modules-organizer = Einen unordentlichen Ordner in Ordner sortieren und alles mit einem Klick zurücklegen.
guide-about-organizer = Sortiert die Dateien eines Ordners in Unterordner. Du siehst jede Verschiebung vorher und kannst alles rückgängig machen.
organizer-subtitle = Sortiert die Dateien eines Ordners in Unterordner. Du siehst jede Verschiebung vorher. Nichts wird gelöscht oder ersetzt.
organizer-choose = Ordner wählen…
organizer-byType = Nach Typ
organizer-byMonth = Nach Monat
organizer-working = Wird ausgeführt…
organizer-notAFolder = Wähle einen Ordner, den es gibt.
organizer-system = Prune sortiert keine Windows-, Programm- oder App-Datenordner und keine Ordner, die sie enthalten.
organizer-cloud = Prune sortiert keine mit der Cloud synchronisierten Ordner: Dort wirkt ein Verschieben überall.
organizer-project = Das sieht nach einem Programmierprojekt aus. Verschieben könnte es beschädigen.
organizer-failed = Windows hat es nicht ausgeführt: { $error }
organizer-nothing = Hier sind keine Dateien, die sortiert werden können.
organizer-count = Zu sortierende Dateien: { $count }
organizer-first = Die ersten { $count } werden gezeigt. Für den Rest erneut ausführen.
organizer-moved = Verschoben: { $count }
organizer-restored = Zurückgelegt: { $count }
organizer-stayed = Am alten Platz geblieben: { $count }
organizer-tryCopy = Zum ersten Mal? Kopiere 20 bis 50 Dateien in einen neuen Ordner und wähle ihn, um zu sehen, was passiert.
organizer-move = Verschieben ({ $count })
organizer-ask = Die angehakten Dateien ({ $count }) in ihre Ordner verschieben? Nichts wird gelöscht oder ersetzt, und Rückgängig legt sie zurück.
organizer-undo = Letzten Lauf rückgängig
organizer-change = Ordner ändern
organizer-learned = Früher gewählte Ordner
organizer-forget = Vergessen
organizer-folder-pictures = Bilder
organizer-folder-screenshots = Bildschirmfotos
organizer-folder-videos = Videos
organizer-folder-music = Musik
organizer-folder-documents = Dokumente
organizer-folder-invoices = Rechnungen
organizer-folder-archives = Archive
organizer-folder-installers = Installationsdateien
advice-organizer = Alle Dateien anhaken: Jede hat einen bekannten Typ und damit einen Platz.
advice-organizerWhy = Nichts wird gelöscht oder ersetzt, und ein Klick legt alles zurück.
nav-scheduledClean = Geplante Bereinigung
modules-scheduledClean = Temporäre Dateien einmal pro Woche löschen, ohne daran denken zu müssen.
guide-about-scheduledClean = Löscht einmal pro Woche temporäre Dateien und sagt, was gelöscht wurde.
scheduledClean-subtitle = Löscht einmal pro Woche temporäre Dateien und sagt, wie viel. Läuft, solange Prune geöffnet oder im Infobereich ist; eine verpasste Woche wird beim nächsten Start nachgeholt.
scheduledClean-what = Nur die Temp-Ordner von Windows, Defender und WinRAR und dort liegen gebliebene Installer. Alles kommt zuerst in die Quarantäne.
scheduledClean-turnOn = Einschalten
scheduledClean-turnOff = Ausschalten
scheduledClean-other = In den Einstellungen gibt es bereits einen Zeitplan. Dies ersetzt ihn.
scheduledClean-toastTitle = Temporäre Dateien gelöscht
scheduledClean-toastBody = Prune hat { $size } bereinigt. Falls du etwas brauchst, liegt es in der Quarantäne.
settings-automation-safe = Nur temporäre Dateien
advice-scheduledClean = Einschalten, wenn du selten von Hand aufräumst.
advice-scheduledCleanWhy = Löscht nur temporäre Dateien, und sie lassen sich aus der Quarantäne zurückholen.
nav-storageWatch = Speicherwache
modules-storageWatch = Sehen, welche Ordner wachsen und wann ein Laufwerk voll ist.
guide-about-storageWatch = Notiert täglich, wie groß Laufwerke und Ordner sind, und sagt, was gewachsen ist.
storageWatch-subtitle = Notiert die Größe deiner Laufwerke und gewählten Ordner und zeigt, was gewachsen ist. Liest nur. Der Verlauf bleibt auf diesem PC und enthält Ordnernamen.
storageWatch-daily = Einmal täglich prüfen
storageWatch-dailyHint = Nur während Prune geöffnet oder im Infobereich ist und der PC untätig und am Strom ist.
storageWatch-alerts = Melden, wenn ein Ordner wächst
storageWatch-checkNow = Jetzt prüfen
storageWatch-checking = Wird gemessen…
storageWatch-never = Noch nichts notiert. Drücke „Jetzt prüfen“.
storageWatch-checked = Zuletzt geprüft: { $date }
storageWatch-failed = Speichern fehlgeschlagen: { $error }
storageWatch-drives = Laufwerke
storageWatch-free = { $drive } — { $size } frei
storageWatch-fullIn = Schätzung: voll in etwa { $days } Tagen.
storageWatch-notFull = Schätzung: innerhalb eines Jahres nicht voll.
storageWatch-ahead = Geschätzter freier Speicher in { $days } Tagen: { $size }
storageWatch-needDays = Eine Schätzung erscheint nach Prüfungen an vier verschiedenen Tagen.
storageWatch-folders = Überwachte Ordner
storageWatch-none = Noch keine Ordner. Füge einen hinzu, etwa Downloads.
storageWatch-add = Ordner hinzufügen…
storageWatch-grew = Seit { $date } um { $size } gewachsen
storageWatch-limit = Melden ab
storageWatch-remove = Nicht mehr überwachen
storageWatch-compare = Zwei Tage vergleichen
storageWatch-from = Von
storageWatch-to = Bis
storageWatch-clear = Verlauf löschen
storageWatch-clearAsk = Alle notierten Tage löschen? Das lässt sich nicht rückgängig machen.
storageWatch-toastTitle = Ein Ordner ist gewachsen
storageWatch-toast = { $folder } ist seit { $date } um { $size } gewachsen.
advice-storageWatch = Füge den Downloads-Ordner hinzu und prüfe einmal täglich.
advice-storageWatchWhy = Liest nur Größen, und nur wenn der PC untätig ist.
nav-storageReport = Speicherbericht
modules-storageReport = Eine Seite zum Laufwerk: Platz, große Ordner, Zuwachs.
guide-about-storageReport = Fasst das Laufwerk auf einer Seite zusammen, die du speichern oder senden kannst.
storageReport-subtitle = Eine Seite zu deinem Laufwerk: freier Platz, größte Ordner, was gewachsen ist und was sich bereinigen ließe. Liest nur.
storageReport-look = Ansehen
storageReport-choose = Ordner wählen…
storageReport-make = Bericht erstellen
storageReport-reading = Wird gelesen… das kann einige Minuten dauern.
storageReport-failed = Konnte nicht abgeschlossen werden: { $error }
storageReport-hide = Meinen Benutzernamen verbergen
storageReport-hideHint = Ordnernamen stehen weiterhin darin. Lies ihn, bevor du ihn teilst.
storageReport-save = Als Seite speichern…
storageReport-copy = Als Text kopieren
storageReport-copied = Kopiert.
storageReport-saved = Gespeichert unter { $path }
storageReport-show = Datei anzeigen
storageReport-openDeepClean = Tiefenreinigung öffnen
storageReport-title = Speicherbericht — { $date }
storageReport-drives = Laufwerke
storageReport-drive = { $drive } — { $free } frei von { $total }
storageReport-biggest = Größte Ordner in { $folder }
storageReport-nothing = Nichts gefunden.
storageReport-grew = Gewachsen seit { $date }
storageReport-grewTitle = Was gewachsen ist
storageReport-nothingGrew = Nichts ist gewachsen.
storageReport-noHistory = Schalte die Speicherwache ein, um den Zuwachs zu sehen.
storageReport-clear = Gefahrlos bereinigbar
storageReport-clearable = { $size } an { $count } Stellen, gefunden von der Tiefenreinigung.
storageReport-nothingToClear = Nichts zu bereinigen.
advice-storageReport = Erstelle einen Bericht zum Systemlaufwerk.
advice-storageReportWhy = Er liest nur und ändert nichts.
nav-similarPhotos = Ähnliche Fotos
modules-similarPhotos = Bilder, die sich ähneln, nebeneinander.
guide-about-similarPhotos = Findet ähnlich aussehende Bilder zum Vergleichen.
similarPhotos-subtitle = Findet ähnliche Bilder, auch wenn sie verkleinert oder neu gespeichert wurden. Du vergleichst und wählst. Gelesen wird nur, bis du etwas verschiebst.
similarPhotos-noFolder = Kein Ordner gewählt.
similarPhotos-find = Ähnliche Fotos suchen
similarPhotos-reading = { $done } von { $total } werden gelesen…
similarPhotos-looked = { $count } Bilder angesehen.
similarPhotos-none = Keine ähnlichen Bilder gefunden.
similarPhotos-skipped = { $count } waren zu groß oder nicht lesbar.
similarPhotos-capped = Einige wurden ausgelassen. Mit einem kleineren Ordner siehst du alles.
similarPhotos-hint = Der Wert ist ein Hinweis. Die größere Datei kann die schlechtere Bearbeitung sein, also sieh dir beide an.
similarPhotos-alike = { $percent } % ähnlich
similarPhotos-pick = Dieses verschieben
similarPhotos-move = In Quarantäne verschieben ({ $count })
similarPhotos-ask = { $count } in die Quarantäne verschieben? Du kannst sie zurücklegen.
similarPhotos-moveNow = Verschieben
similarPhotos-previous = Zurück
similarPhotos-next = Weiter
similarPhotos-page = Seite { $n } von { $total }
advice-similarPhotos = Wähle deinen Bilder-Ordner und sieh nach.
advice-similarPhotosWhy = Nichts wird für dich angehakt.
