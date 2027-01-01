@echo off
rem Brings the game up to date, builds it and starts it. What follows the name goes to the game: run.bat --time night
rem Lines end in CR LF (.gitattributes) and the text is UTF-8: cmd needs the first, chcp the second.
setlocal EnableExtensions DisableDelayedExpansion
title Volta Enhanced
for /f "tokens=2 delims=:." %%C in ('chcp') do set "OLDCP=%%C"
chcp 65001 >nul
cd /d "%~dp0"
if not exist "volta-rs\Cargo.toml" goto badfolder
rem Rust and Node may have been installed after this window was opened
if exist "%USERPROFILE%\.cargo\bin\cargo.exe" set "PATH=%PATH%;%USERPROFILE%\.cargo\bin"
if exist "%ProgramFiles%\nodejs\node.exe" set "PATH=%PATH%;%ProgramFiles%\nodejs"
if exist "%ProgramFiles%\Git\cmd\git.exe" set "PATH=%PATH%;%ProgramFiles%\Git\cmd"
if defined VOLTA_PULLED goto pulled

echo.
echo === 1/5  Última versió
set "VOLTA_PULLED=1"
where git >nul 2>nul
if errorlevel 1 goto nogit
if not exist ".git" goto nozip
rem The pull may replace this very file, so the new one takes over from inside the same block.
(
  git pull --ff-only
  if errorlevel 1 echo [AVÍS] No s'ha pogut actualitzar: mira el missatge de git. Continuo amb la versió que ja tens.
  "%~f0" %*
)
:nogit
echo [AVÍS] No hi ha Git: no puc baixar la última versió. Continuo amb la que ja tens.
echo        Per tenir-lo:  winget install Git.Git
goto pulled
:nozip
echo [AVÍS] Aquesta carpeta no és un clon de Git i no es pot actualitzar. Continuo amb la versió que ja tens.

:pulled
set "VOLTA_PULLED="
set "HASGIT="
where git >nul 2>nul
if not errorlevel 1 if exist ".git" set "HASGIT=1"

echo.
echo === 2/5  Programes que calen
set "MISSING="
where node >nul 2>nul
if errorlevel 1 goto nonode
node -e "const [a,b]=process.versions.node.split('.').map(Number);process.exit(a>22||a===22&&b>=12?0:1)"
if not errorlevel 1 goto nodeok
echo [FALTA] El Node és massa vell: cal la 22.12 o una de posterior.
echo         winget install OpenJS.NodeJS.LTS      o bé  https://nodejs.org
set "MISSING=1"
goto rust
:nonode
echo [FALTA] Node 22.12 o posterior, que prepara els models.
echo         winget install OpenJS.NodeJS.LTS      o bé  https://nodejs.org
set "MISSING=1"
goto rust
:nodeok
where npm >nul 2>nul
if not errorlevel 1 goto rust
echo [FALTA] npm, que ve amb el Node. Torna a instal·lar-lo des de https://nodejs.org
set "MISSING=1"
:rust
where cargo >nul 2>nul
if errorlevel 1 goto norust
where rustc >nul 2>nul
if not errorlevel 1 goto cpp
:norust
echo [FALTA] Rust, que compila el joc.
echo         winget install Rustlang.Rustup        o bé  https://rustup.rs
set "MISSING=1"
goto vs
:cpp
rem only the MSVC kind of Rust needs the linker of Visual Studio
rustc -vV >nul 2>nul
if errorlevel 1 goto badrust
rustc -vV | findstr /c:"-msvc" >nul
if errorlevel 1 goto checked
:vs
where cl.exe >nul 2>nul
if not errorlevel 1 goto checked
set "PATH=%PATH%;%ProgramFiles(x86)%\Microsoft Visual Studio\Installer"
where vswhere >nul 2>nul
if errorlevel 1 goto novs
rem on Windows for ARM the tools have another name
set "VSPATH="
for %%A in (x86.x64 ARM64) do for /f "delims=" %%V in ('vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.%%A -property installationPath') do set "VSPATH=%%V"
if defined VSPATH goto checked
:novs
echo [FALTA] Les eines de C++ de Visual Studio, que Rust fa servir per enllaçar.
echo         winget install Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
echo         o bé  https://visualstudio.microsoft.com/visual-cpp-build-tools  ("Desenvolupament per a l'escriptori amb C++")
set "MISSING=1"
goto checked
:badrust
echo [FALTA] Rust hi és, però no té cap versió activa. Executa:  rustup default stable
set "MISSING=1"
:checked
if defined MISSING goto missing
echo Hi és tot.

echo.
echo === 3/5  Paquets de Node
rem a copy of the list, kept beside what was installed from it, tells whether it has changed
fc /b package-lock.json node_modules\.volta-lock >nul 2>nul
if not errorlevel 1 goto npmok
call npm ci
if errorlevel 1 set "STEP=npm ci"& goto failed
copy /y package-lock.json node_modules\.volta-lock >nul
goto original
:npmok
echo Al dia.

:original
rem Some rooms and houses are made from the code of the original game, which is only read. VOLTA_JS names another copy.
set "ORIGINAL=66a9fe824dafe3325cd4a6dfb3d0fbe340c4aa12"
if defined VOLTA_JS goto models
if exist "..\volta-original\node_modules\.volta-ready" goto haveoriginal
rem somebody made this copy by hand: use it as it is
if exist "..\volta-original\node_modules\three" goto haveoriginal
where git >nul 2>nul
if errorlevel 1 goto nooriginal
if not exist "..\volta-original" goto fetch
if not exist "..\volta-original\.git" goto nooriginal
:fetch
echo Baixo el joc original a ..\volta-original (només la primera vegada)...
if not exist "..\volta-original\.git" git init -q "..\volta-original"
if exist "..\volta-original\package.json" goto packages
git -C "..\volta-original" fetch --depth 1 https://github.com/jcllobet/volta %ORIGINAL%
if errorlevel 1 goto nooriginal
git -C "..\volta-original" checkout -q FETCH_HEAD
if errorlevel 1 goto nooriginal
:packages
pushd "..\volta-original"
call npm ci
if errorlevel 1 popd & goto nooriginal
echo ok>node_modules\.volta-ready
popd
:haveoriginal
for %%D in ("..\volta-original") do set "VOLTA_JS=%%~fD"
goto models
:nooriginal
echo [AVÍS] No tinc el joc original: faltaran alguns interiors i edificis, però s'hi pot jugar.

:models
echo.
echo === 4/5  Models i dades
rem The models are made again when what they are made from changes, or the last time was cut short.
set "WANT=sense original"
if defined VOLTA_JS set "WANT=amb original"
if defined HASGIT for %%P in (src public volta-rs/bake package-lock.json) do for /f %%H in ('git rev-parse HEAD:%%P') do call set "WANT=%%WANT%% %%H"
set "HAVE="
if exist "volta-rs\assets\.volta-made" set /p HAVE=<"volta-rs\assets\.volta-made"
if "%HAVE%"=="%WANT% ok" echo Al dia.& goto build
echo Preparo els models: ocupen 1 GB i triguen uns minuts. Només cal quan canvien.
if exist "volta-rs\assets\.volta-made" del "volta-rs\assets\.volta-made"
node volta-rs\bake\bake.mjs
if errorlevel 1 set "STEP=node volta-rs\bake\bake.mjs"& goto failed
>"volta-rs\assets\.volta-made" echo %WANT% ok

:build
rem the library for sound from all sides: asked for again if the last download failed
if not exist "volta-rs\assets\steam\phonon.dll" node volta-rs\bake\bake.mjs steam
echo.
echo === 5/5  Compilo el joc (la primera vegada triga uns minuts)
cargo build --release --manifest-path volta-rs\Cargo.toml
if errorlevel 1 set "STEP=cargo build"& goto failed

rem CARGO_TARGET_DIR may put the program somewhere else, so cargo starts it
echo.
echo A jugar!
cargo run -q --release --manifest-path volta-rs\Cargo.toml -- %*
if errorlevel 1 goto crashed
set "CODE=0"
goto end

:badfolder
echo [ERROR] No trobo el joc al costat de run.bat. Executa'l des de la carpeta volta-enhanced.
goto stop
:missing
echo.
echo [ERROR] Falten programes. Instal·la els que diuen [FALTA], tanca aquesta finestra i torna a obrir run.bat.
goto stop
:failed
echo.
echo [ERROR] Ha fallat aquest pas:  %STEP%
echo         El motiu és a les línies de sobre. Si no ho veus clar, mira que:
echo         - hi hagi connexió a internet i uns quants GB lliures al disc,
echo         - el joc no estigui obert: Windows no deixa canviar un programa que s'executa.
goto stop
:crashed
echo.
echo [ERROR] El joc s'ha tancat amb un error. El motiu és a les línies de sobre.
echo         Si parla de la targeta gràfica, actualitza'n els controladors: cal DirectX 12 o Vulkan.
:stop
set "CODE=1"
echo.
pause
:end
if defined OLDCP chcp %OLDCP% >nul
exit /b %CODE%
