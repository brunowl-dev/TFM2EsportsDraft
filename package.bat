@echo off
rem Monta em dist\tfm2_esports_draft\ a pasta para publicar no Workshop. Rodar depois do install.bat.
rem Nao publicar a pasta instalada no jogo: ela tem os visuais pessoais (logo_user_*).
setlocal
cd /d "%~dp0"
set SRC=mod\tfm2_esports_draft
set DEST=dist\tfm2_esports_draft
rem O uploader grava o id do item aqui; sem ele, a proxima publicacao criaria outro item.
if exist "%DEST%\mod.workshop_id" copy /y "%DEST%\mod.workshop_id" "%SRC%\" >nul
if exist "%DEST%" rmdir /s /q "%DEST%"
mkdir "%DEST%" || exit /b 1
copy /y "%SRC%\target\release\tfm2_esports_draft.dll" "%DEST%\" >nul || exit /b 1
for %%f in (mod.mod_info mod.override_info TFM2DraftPicker.exe preview.png) do copy /y "%SRC%\%%f" "%DEST%\" >nul || exit /b 1
if exist "%SRC%\mod.workshop_id" copy /y "%SRC%\mod.workshop_id" "%DEST%\" >nul
for %%d in (champions font ui) do xcopy /e /i /q /y "%SRC%\%%d" "%DEST%\%%d" >nul || exit /b 1
if exist "%DEST%\ui\logo_user_*" (
  echo Ha visuais pessoais em "%SRC%\ui": tire os logo_user_* de la.
  exit /b 1
)
echo Pronto: "%~dp0%DEST%"
