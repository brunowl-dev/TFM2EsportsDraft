@echo off
rem Compila o mod e instala em <jogo>\mods\tfm2_esports_draft\.
rem Uso: install.bat ["C:\caminho\do\Teamfight Manager2"]
setlocal
set GAME=%~1
if "%GAME%"=="" set GAME=C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2
if not exist "%GAME%\TeamfightManager2.exe" (
  echo Nao achei o jogo em "%GAME%". Passe a pasta do jogo como argumento.
  exit /b 1
)
set PATH=%USERPROFILE%\.cargo\bin;%PATH%
cd /d "%~dp0"

rem Abertos, eles travam os arquivos e a instalacao pararia no meio.
tasklist | findstr /i "TeamfightManager2.exe TFM2DraftPicker.exe" >nul && (
  echo Feche o jogo e o seletor de visual e rode de novo.
  exit /b 1
)

if not exist "mod\mod-api-stable" (
  echo Copiando o SDK do jogo para mod\mod-api-stable...
  xcopy /e /i /q /y "%GAME%\mod-sdk-stable\mod-api-stable" "mod\mod-api-stable" >nul || exit /b 1
)

rem As medidas saem dos arquivos do jogo instalado: refazer sempre, porque uma atualizacao pode muda-las.
python tools\unique_sizes.py "%GAME%\bundle.game_data" || exit /b 1

rem Sem isto, a DLL publicada levaria o caminho da pasta do usuario do Windows.
set CARGO_ENCODED_RUSTFLAGS=--remap-path-prefix=%USERPROFILE%=~
pushd mod\tfm2_esports_draft
cargo test --quiet || (popd & exit /b 1)
cargo build --release || (popd & exit /b 1)
popd

call editor\build.bat || exit /b 1

set DEST=%GAME%\mods\tfm2_esports_draft
if not exist "%DEST%" mkdir "%DEST%"
copy /y "mod\tfm2_esports_draft\target\release\tfm2_esports_draft.dll" "%DEST%\" >nul || exit /b 1
copy /y "mod\tfm2_esports_draft\mod.mod_info" "%DEST%\" >nul || exit /b 1
copy /y "mod\tfm2_esports_draft\mod.override_info" "%DEST%\" >nul || exit /b 1
xcopy /i /q /y "mod\tfm2_esports_draft\champions" "%DEST%\champions" >nul || exit /b 1
copy /y "mod\tfm2_esports_draft\TFM2DraftPicker.exe" "%DEST%\" >nul || exit /b 1
xcopy /e /i /q /y "mod\tfm2_esports_draft\font" "%DEST%\font" >nul || exit /b 1
xcopy /i /q /y "mod\tfm2_esports_draft\ui" "%DEST%\ui" >nul || exit /b 1
echo Instalado em "%DEST%".
