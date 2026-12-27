; 3.x's installer script, minus its "check for updates?" page: Prune 4 asks
; about updates in the window it shows at its first start, so the installer
; does not ask the same thing first.
!define PRUNE_APP_ASKS_ABOUT_UPDATES
!include "${__FILEDIR__}\..\..\electron\build\installer.nsh"
