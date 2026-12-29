# TFM2EsportsDraft

Mod que modifica a tela de pick e ban do Teamfight Manager 2 para a forma dos broadcasts de LoL.

- Cartões, bans e placar embaixo, como nas transmissões, com animação a cada escolha.
- 9 visuais: padrão, LCK, LPL, LEC, LCS, LCP, CBLOL, MSI e Worlds. Escolha no `TFM2DraftPicker.exe`, na pasta do mod.
- Em CBLOL, LCS, LEC e LCP, o visual usa a cor de cada time, tirada do logo, como nas transmissões. Dá para trocar a cor de um time no mesmo programa.
- Fundo do placar como em cada transmissão: a luz do time da vez (CBLOL, LCS, LEC), poeira (LCP) ou rachaduras (MSI).
- **Fonte 8-bit** opcional, em qualquer visual.
- A cada escolha, o cartão abre como na transmissão da liga e mostra as taxas de escolha e de vitória do campeão na competição que você está jogando; em Fearless, a presença ("Fearless PB%").
- **Series Ban**: em séries Fearless, uma faixa mostra os campeões dos mapas anteriores, por rota.
- **Placar da série** como na transmissão: retângulos que enchem a cada vitória (na LCK, um número), em branco, na cor do time ou em azul e vermelho.
- **Times**: cores à sua escolha, sempre azul e vermelho, ou as cores da liga. As logos podem ficar brancas com qualquer uma delas.
- **Prévia ao vivo** no seletor.
- **Esconder maestria** opcional: tira o ícone e a porcentagem de cima da arte depois da escolha.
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
