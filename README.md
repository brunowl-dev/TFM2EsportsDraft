# TFM2EsportsDraft

Mod que modifica a tela de pick e ban do Teamfight Manager 2 para a forma dos broadcasts de LoL.

- Cartões, bans e placar embaixo, como nas transmissões, com animação a cada escolha.
- 9 visuais: padrão, LCK, LPL, LEC, LCS, LCP, CBLOL, MSI e Worlds. Escolha no `TFM2DraftPicker.exe`, na pasta do mod.
- As vitórias na série usam a cor de cada time, tirada do logo; em CBLOL, LCS, LEC e LCP, o visual inteiro também, como nas transmissões. Dá para trocar a cor de um time no mesmo programa.
- Fundo do placar como em cada transmissão: a luz do time da vez (CBLOL, LCS, LEC), poeira (LCP) ou rachaduras (MSI).
- **Fonte 8-bit** opcional, em qualquer visual.
- **Idioma da liga** opcional: a LCK em coreano, a LPL em chinês e o CBLOL em português. Os nomes dos campeões continuam os do jogo. Os torneios internacionais ficam em inglês.
- **Crie o seu visual** no mesmo programa: cores, fonte e logo.
- Um botão alterna entre a lista de campeões e o palco, com os jogadores sentados.
- Os cartões usam a arte que você já tem instalada (qualquer mod com a pasta `BanPickIllust`) ou o desenho do próprio jogo.

## Compilar e instalar

Precisa do jogo (0.8.0), de Rust e de Python, no Windows.

1. `python tools/extract_players.py`: extrai do seu jogo as peças dos bonecos, que não são distribuídas aqui.
2. `install.bat`, com o jogo fechado: testa, compila e instala.
3. Ligue o mod na lista do jogo. Deixe desligados outros mods que trocam a tela de draft.

Fontes: Barlow, Bebas Neue, Encode Sans, Press Start 2P e Fusion Pixel, sob a licença OFL (textos em `mod/tfm2_esports_draft/font`).

Mod de fã, sem vínculo com a Riot Games, a Team Samoyed ou as ligas. Os nomes e logos dos campeonatos pertencem aos seus donos.
