@echo off
rem Prune's command line: prune-cli list | preview | clean | programs   (prune-cli help)
rem
rem prune-cli.exe is the program. This file has the name it had before 4.0, for the
rem scheduled tasks and scripts that were made then.
"%~dp0prune-cli.exe" %*
exit /b %errorlevel%
