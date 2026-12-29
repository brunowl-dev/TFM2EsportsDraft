# TFM2 Esports Draft — contexto para o Claude Code

Ideia do autor (2026-12-26): a tela de escolha e banimento (ban/pick) do **Teamfight Manager 2** no estilo das transmissões
de LoL, com o visual de cada liga, como o `../EsportsScoreboards` faz com a partida. Nome da pasta provisório.

**v0.16.0 (2026-12-28):** animações copiadas dos vídeos em `referencias/<liga>/*.mp4`, pedidas pelo autor (seção "Escolha no cartão" abaixo): cartão que alarga com os números,
luz da vez, "Series Ban" do Fearless e `teams=league` (cores da transmissão: LEC em azul-claro e laranja). Visto no jogo pelo Claude, em uma exibição com números de mentira: LEC inteira, 0,40 ms por quadro.
**Falta ver:** faixa "Series Ban" (mapa 2 de uma série Fearless), LCK, LPL, Worlds e os números de verdade em um save (log: `numeros`, `series ban`, `serie: escalacao guardada`).

**2026-12-29:** o autor testou a v0.16.0 em um save de repórter: a competição foi achada certa (`LCK edicao 1`), mas com 5 partidas, e o mínimo era 10. Agora qualquer partida serve. Achou a animação pouco
fluida: saíram os arredondamentos (a API aceita px fracionado), e os números deslizam. **A conferir no log:** `quadros do jogo acima de 25 ms ... em animacao`; se forem muitos, a causa é a leitura
da arte (PNG de 1140x696) na hora da escolha, e o caminho é carregá-la antes.

**v0.15.0 (2026-12-28):** caixa "Esconder maestria" no seletor (`mastery=0`, desligada por padrão; pedido de um jogador no Workshop): depois da escolha, `hold_slots`
tira do cartão os campeões preferidos e a porcentagem, também na troca. Pedidos do autor: `teams=choice|sides|league` e `white=1` (desde 2026-12-29 separado, para combinar com qualquer cor; `teams=white` da v0.15.0 ainda vale) (cores à escolha, sempre
azul e vermelho, logos sempre brancas) e prévia grande ao vivo no seletor (`editor/Sample.cs`: times do save, artes instaladas; o que ela imita do
mod tem que mudar junto). Logo branca: a API só escurece imagens, então `logos::whiten` recorta pelo contraste e `set_white_logo` a desenha em
retângulos (mediana 343, até ~1.370 por logo); o telão do palco, que é claro, fica com a colorida. Falta ver tudo no jogo, em um save
(log: `logo branca`, `desempenho`).

**v0.14.1 (2026-12-27):** os nomes dos campeões são sempre os do jogo, também com o idioma da liga ligado (pedido do autor). O autor testou no jogo (CBLOL) e aprovou; falta ver LCK e LPL, onde a fonte dos nomes também mudou.

**v0.14.0 (2026-12-26):** acha o rosto em qualquer pacote de arte (`focus.rs`, abaixo). Falta ver no jogo com um pacote que não seja o do autor
(log: `rostos: N de N artes em X ms`; com o dele não aparece, porque os rostos estão na tabela).

**v0.13.0 (2026-12-26):** menos travadas, idioma da liga e acabamento (seções abaixo). O autor viu no jogo a LCK em coreano e aprovou: média de
0,35 ms por quadro, pior 1,3 ms, montagem 7 ms. Falta ver: palco, LEC, e a busca no save (`serie: save` não apareceu nesse teste).

**Estado (2026-12-26, v0.12.4):** visto no jogo em vídeo até a v0.10.0 (visual Worlds, com e sem a fonte 8-bit): fontes, degradê, logo, nome em pé, artes nos bans, ban da vez
mais claro, linha do turno, destaques, troca e etiqueta do Toolbox no topo do cartão. No save do autor (v0.11.1, visual CBLOL): cronômetro e cartões com maestria certos. Falta ver, da v0.11.2: nome do campeão à esquerda nos vermelhos em pé e a arte seguindo a etiqueta do Toolbox na troca. Da v0.12.0: cores dos times (log: `logos` e `visual`) e vitórias da série na cor do time (log: `serie`), quadrados embaixo da sigla e rótulos de patch do Toolbox dentro do painel da habilidade. Faltam os outros visuais. O que acontece vai para
`%APPDATA%\TFM2EsportsDraft\mod.log` (`recusado` = propriedade que o jogo não aceitou; `posicoes` = onde cada nó ficou; `troca ... None` =
campeão não identificado; `desenho` = tamanho e posição do desenho).
View Plus e `bp_board` devem ficar desligados. Repositório (público): https://github.com/brunowl-dev/TFM2EsportsDraft
Ler o CLAUDE.md do `../EsportsScoreboards` para as regras da API, da letra nítida e do pixel art.

**Modo: vibecoding** (decidido pelo autor em 2026-12-26): o Claude implementa tudo; perguntar só o que for decisão do autor. Ele
liberou rodar o `install.bat` quando for preciso.

## Pastas

- `mod/tfm2_esports_draft/`: o mod (Rust). `install.bat` compila e instala no jogo (com o jogo fechado).
- `mod/mod-api-stable/`: SDK copiado da pasta do jogo (fora do git).
- `src/players.txt` (dentro do mod, fora do git: arte do jogo): peças dos bonecos. Gerar com `python tools/extract_players.py`; sem ele não compila.
- `original/`: layouts do jogo (fora do git). Gerar com `python tools/extract_layout.py`.
- `referencias/` (fora do git): `<liga>/` para as transmissões; `palco/cutscene.png` = cena de entrada; `draft/troca.png` = fase de troca.

## Divisão da tela

- As 8 referências têm a mesma estrutura: 5 cartões de 160x250 por lado a partir de y=830, bloco central de 320 px (logos, siglas,
  quadrados da série), bans em cima dos cartões, nas pontas. Mudam cores, fonte e o símbolo. O nome fica em pé, menos na LCK.
- `troca.png` é um mod, não uma transmissão: lá a parte de baixo é bem mais alta (40%). Seguimos as transmissões.
- **Em cima, trocável** por botão: lista de campeões ou palco. Na troca, a tabela do jogo, encolhida para 760 px.
- O palco termina em y=810: cabe inteiro, em tamanho real, só sem a plateia.
- Lista: grade em x=10 com o tamanho original, atributos embaixo e habilidades empilhadas à direita.

## Visuais e seletor (v0.7.0)

- `src/themes.tsv`: uma linha por visual, usada pela DLL (`theme.rs`) e pelo exe. O primeiro (`broadcast`) é o padrão, desenho nosso.
- `editor/TFM2DraftPicker.cs` (C# 5, WinForms, `build.bat`): grava `theme=<id>` em `%APPDATA%\TFM2EsportsDraft\config.ini`. O mod lê a cada
  draft novo; trocar com a tela aberta exigiria remover nós com imagem de mod.
- Fontes em `font/` (licença OFL, sem alterações): Barlow, Barlow Condensed, Bebas Neue, Encode Sans Expanded (LCK). **O autor não quer
  fonte serifada** ("muito Times New Roman"), nem na LPL.
- **Fonte 8-bit** (pedido do autor, porque o jogo é pixelado): caixa no seletor, `pixel=1` no `config.ini`, por cima de qualquer visual
  (`Theme::pixelated`). Press Start 2P, só em múltiplos de 8 (16, 24, 32); nas letras miúdas, Fusion Pixel 12, porque ela é larga demais.
- `ui/slash.png` e `ui/stripes.png`: nossos, de `tools/make_images.py`.
- Símbolo da liga entre as logos dos times (pedido do autor; o "Bo1" desce para o meio das siglas): `ui/logo_<id>.png`, de `tools/make_logos.ps1`, a partir dos símbolos oficiais
  (static.lolesports.com) em `referencias/simbolos`. O visual padrão não tem.
- Degradê do jogo: `gradient_top` e `gradient_bottom` em nó `color`.
- **Nome em pé** em LEC, LCS, LCP, CBLOL, MSI e Worlds; deitado em LCK, LPL e no padrão (decidido pelo autor, como nas transmissões). O jogo
  não gira texto: `tools/make_vertical_fonts.py` gera fontes com as letras giradas, uma label por letra (`vertical_name`), com as larguras em
  `src/vertical.tsv`. Só alfabeto latino, até 16 letras; senão fica deitado. O nome do campeão continua deitado.
- **Cores dos times** (pedido do autor, v0.12.0): `logos.rs` e `editor/TeamColors.cs`, copiados do Scoreboards, com arquivos próprios em `%APPDATA%\TFM2EsportsDraft\`
  (`teams.tsv`, `teams/`, `team_colors.tsv`). **Um mod não pode depender do outro** (decisão do autor). Valem nas vitórias com `score=team`, e no visual inteiro
  em `TEAM_COLORS` (CBLOL, LCS, LEC, LCP; dito pelo autor): nas referências, as cores são dos times (FURIA branca, LØS laranja, LYON dourada). Na LEC, o cartão inteiro. Nos outros, a cor é fixa por lado.
- **Placar da série** (pedido do autor, 2026-12-29: "copia certinho a estrutura"): retângulos de 26x16 só com contorno, acima das logos, que enchem da esquerda para a direita (medido nos vídeos; o do Worlds
  mostra um 2 a 1); só na LCK, um número (`Theme::digits`). São nós nossos (`sets_source`, `hold_sets`); os do jogo só aparecem se os times não forem identificados. O nome da partida desceu para baixo das
  siglas. Cor à escolha: `score=white|team|sides`, branco por padrão, como nas transmissões. Log: `placar: [a, b] de n`. Falta ver no jogo.
- **Fundo do placar** (pedido do autor, v0.12.0): `BACKDROPS` e `panel_source`. Fica em `main.background.dr_panel`, com o `main.bottom` transparente:
  dentro do `main.bottom`, taparia as logos do jogo. Imagens nossas, de `tools/make_images.py`, refeitas em 2026-12-29 por cima das referências (MSI: vidro estilhaçado; LCP: poeira; LCK: nuvens roxas). O autor sugeriu o Gemini; feito por código, para não
  depender de login nem de licença. A prévia do seletor repete a lista (`Backdrop`).
- Testar o seletor fora do jogo: mudar `APPDATA` **não** isola (o .NET usa a pasta real); trocar o campo `Config.Dir` por reflexão antes de tudo.
- **Criador de visuais** (pedido do autor): `editor/CustomTheme.cs`, como no Scoreboards. Grava em `%APPDATA%\TFM2EsportsDraft\` o
  `custom.tsv` (pasta das logos na 1ª linha; depois, linhas no formato do `themes.tsv`, id `user_<n>`) e `user_<n>.png`; a logo que o jogo
  lê é `ui/logo_user_<n>.png`, refeita ao abrir o seletor. O jogador escolhe 5 cores; `Derive` calcula o resto e escurece fundo claro.
  Cores valem no draft seguinte; logo nova, só reiniciando o jogo (`USER_LOGOS`). Os `user_*` da pasta instalada são do autor: não publicar.
- Bans: a arte instalada cobre o quadrado do jogo (`set_ban_art`), com a altura inteira dela (`face_rect`, `part` = 1): só o rosto cortava a imagem, e dois jogadores reclamaram no Workshop. Vários de uma vez ("Finish Ban/Pick Now") = desenho do jogo.
- Nome de campeão lido do jogo é uma chave de tradução ("#asset/base/text/..."): só a label converte.
- `dr_board` cobre o que o jogo tem em `main.bottom`: fundo atrás dos bans vai em `main.background` (`dr_strip_<lado>`).
- A tag no nome ("T1 Faker") vem do mod EsportsNames, do autor. `team_tag` só a separa se os cinco nomes começam igual; sem ela, o placar
  mostra o nome do time.
- O jogo corta nomes compridos ("BrokenBl..."), e o EsportsNames não põe a tag neles: `team_tag` os ignora e `stage::full_names` busca o inteiro no save.
- Linha do turno (`animate_line`): sobre o lado da vez, desliza na troca. Com cronômetro, fecha no centro (largura de
  `main.timer_area.timer_bar_bg.timer_bar` sobre 220); em exibição ele fica desligado.
- Cronômetro (pedido do autor): número entre as siglas (`clock`, `set_clock`), lido do `timer_text` do jogo; o "Bo1" desce enquanto ele
  aparece. No log: `cronometro`.

- **Idioma da liga** (pedido do autor, v0.13.0): caixa no seletor, `local=1`, desligada por padrão. LCK em coreano, LPL em chinês, CBLOL em
  português (`lang.rs`): fases, "BANNED" e "SWAP". **Os nomes dos campeões não mudam**: são sempre os do jogo (decidido pelo autor em
  2026-12-27). Internacionais e as outras ligas ficam em inglês. Nas referências, LCK e LPL usam **inglês** no placar, e só
  o CBLOL mistura ("LADO AZUL"). Os textos do próprio jogo ("Bo1", nome da partida) seguem o idioma dele.
- **Acabamento** (v0.13.0): sombra do lado do nome em pé (`shade_<lado>.png`), divisórias inteiras nesses visuais, linha embaixo no CBLOL, e na
  LEC o degradê contínuo entre os cartões (`fade_<lado>.png`) e água ou fogo (`fog_<lado>.png` = luz, `smoke_<lado>.png` = sombra, nas cores de `theme::flow`): imagens de 800 px, e cada cartão mostra um quinto.

## Escolha no cartão, números e Series Ban (v0.16.0)

- Tempos medidos nos vídeos (constantes no topo do `board.rs`). Nome em pé: a escolha vai de 160 para 320 px e as outras quatro do lado encolhem para 120 (`widths`, soma sempre 800);
  os números entram depois, do lado oposto ao nome. LCK: a arte aparece aos poucos e vira um cartão branco com "WIN%". LPL: o cartão **da vez** alarga, e a arte sobre o lado inteiro dura mais.
  No padrão e nos visuais deitados, os números entram no destaque de 800 px. Quem fica em qual grupo: `Theme::in_card` e `Theme::grow`.
- `place_cards` só escreve quando a largura muda; `hold_slots` repete a largura nos cartões do jogo a cada quadro. O que é do lado direito do cartão fica ancorado, para acompanhar.
- `stats.rs`: números só da **competição em jogo** (pedido do autor), na edição de agora (split); com menos de 10 partidas nela, completa com a edição anterior; sem edição anterior, mostra com as que houver. Até 300 partidas, 1 ms por quadro. A ordem vem do id do registro.
  A competição é a da próxima partida não decidida entre os dois times (`Find`): `League`/`Tournament` listam as edições, e elas, as partidas. No mata-mata o time pode vir como `WinnerOf`, `LoserOf` ou posição na tabela
  (`LeagueRank`...: não resolvida; vale a edição em que os dois já jogaram). Sem achar (treino, exibição), sem números. Log: `numeros: competicao ...`.
  **Os números seguem o modo do draft em andamento** (pedido do autor): no normal, "Pick rate" e "Win rate"; em Fearless, "Fearless PB%", só com as partidas Fearless e descontando as em que o
  campeão já tinha saído (`FearlessHard`). No mapa 1 a API não diz o modo: vale o da partida mais nova do save (é uma opção do save inteiro). Com menos de 10 partidas Fearless, ficam as taxas normais. **Exibição não tem histórico: sem números.**
- Series Ban: `series::remember` guarda a escalação final de cada mapa; com o jogo reaberto no meio da série, vem do save. A API não diz o modo: a faixa só aparece se a grade
  marca um campeão dos mapas anteriores (`fearless_x`/`fearless_icon`). Os botões vão para a direita, abaixo das habilidades; na troca ela some, porque cobriria "Confirm Swap".
- **Prévia em HTML** (pedido do autor, 2026-12-29: "sempre me envie" ao mexer em animação): `python tools/preview_animation.py` grava `referencias/previas/animacao.html`, com "antes" e "agora".
  Os tempos vêm do `board.rs`; as contas são cópias em JavaScript. Só visuais de nome em pé, sem o destaque dos bans. Travada só se vê no jogo.
- Testar pelo computador (computer use): o jogo só aceita clique de verdade, em tela cheia, e o primeiro clique só dá foco. O autor prefere rodar o jogo ele mesmo (2026-12-28).

## Publicar no Workshop

- **Publicado em 2026-12-26 (v0.14.0):** https://steamcommunity.com/sharedfiles/filedetails/?id=3864019822
- Texto da página: `WORKSHOP.md`. `install.bat`, depois `package.bat`: monta `dist/tfm2_esports_draft/`, sem os `logo_user_*`. É essa pasta que vai no
  `TFM2ModUploader.exe` (pasta do jogo). Quem envia é o autor.
- O uploader grava `mod.workshop_id` na pasta enviada. Rodar `package.bat` de novo o traz para `mod/`: commitar. Sem ele, a próxima
  publicação cria outro item.
- Depois de publicar e assinar, tirar a cópia local de `mods\` e abrir o seletor da pasta do Workshop, que refaz os `logo_user_*`.
- `previews/*.jpg` e a capa (`preview.png`): `python tools/make_previews.py`. São montagens, e a imagem diz isso; limite de 1 MB cada. As ilustrações
  são do pacote de Oppi/Meoewi e Leef: sempre com crédito. `previews/seletor.png` é a janela do seletor.

## Desempenho

- Medido no log da v0.12.4: a busca das vitórias no save levava ~550 ms de uma vez, até três vezes por draft (aos 0, 4 e 10 s). Agora
  é aos poucos, 1 ms por quadro (`series::Search`): a API só atende dentro do quadro, então não dá para usar outra thread.
- Os bonecos (~1.000 retângulos) só são montados quando o palco aparece. O log fica aberto e vira `mod.old.log` acima de 1 MB.
- Elencos (`stage::Rosters`): ler todos os atletas de uma vez, ao abrir o palco, travava 0,4 s em um save adiantado (log de 2026-12-29). Agora é aos poucos, desde a abertura do draft, e os bonecos entram um por quadro.
  **Falta ver no jogo** (log: `elencos`, e o `pior` do `desempenho` com o palco aberto).
- `desempenho: montar ..., media ..., pior ...` sai no log ao fim de cada draft: é a medida do custo por quadro.
- Não espaçar `hold_slots`, `hold_list` e `hold_buttons`, nem condicioná-los à posição lida: o jogo reescreve os nós a cada quadro, e a posição é
  a do quadro anterior.

## Código (`mod/tfm2_esports_draft/src/`)

- **O jogo reescreve** a largura e o fundo dos cartões e a posição dos filtros: corrigir a cada quadro (`hold_slots`, `hold_list`).
  Nos saves há a **maestria**, que as exibições não têm: com ela, o jogo também devolve nome, rota, campeões preferidos e "Mastery Bonus" ao
  lugar do cartão de 300 px. Testar sempre num save, não só em exibição.
- `board.rs`: cartões nossos atrás dos do jogo (transparentes), bans, placar, lista e animações (entrada, destaque da escolha, vez).
  Para esconder um nó do jogo, empurra 5000 px para fora.
- `stage.rs`: palco como filho de `main.background`, para nunca cobrir botões e avisos.
- `series.rs`: vitórias na série em andamento (a API não lê a cor dos quadrados): da tela de resultado do mapa anterior (`main.contents.header`), como no Scoreboards;
  sem ela, do save. Enchem da esquerda para a direita nos dois times (o autor recusou espelhado). **As exibições não têm registro no save.** Sem achar, ficam as cores do jogo.
- `hold_patch`: o Toolbox escreve as mudanças do patch para o painel largo do jogo; o caminho dos nós foi deduzido da DLL dele.
- `players.rs`: bonecos sentados, montados com as peças do jogo e a aparência de cada jogador no save, em retângulos de cor.
- `art.rs`: arte dos campeões. **Requisito do autor (2026-12-26)**: o cartão usa a arte que o jogador instalou ou a nativa, nunca uma
  nossa. Procura a pasta `BanPickIllust` em qualquer mod ligado (`config/game/mods.json`): é a convenção do View Plus.
  O recorte é centrado no rosto: na tabela `FACES` (medida para o pacote do autor e o original; mudou uma arte, remedir) ou, em
  outro pacote, pelo `focus.rs`. A imagem pode ter qualquer proporção.
- `focus.rs` (pedido do autor: "sempre centralizar"): procura o rosto ao abrir o jogo, em segundo plano. Os 52 pesos de `focus.txt` são uma
  regressão ajustada nos rostos do pacote do autor; o `bp_board` serviu só de prova. Resultado: 95% dos rostos dentro do cartão nele (no meio,
  11%). Erros conhecidos: robôs, armaduras e monstros. Conferir uma pasta a olho: teste `crops_of_a_folder`, em `board.rs`.
  `ModData\illust` (imagens soltas do View Plus) não serve: não é pasta de mod.
- Quem escolheu o quê: o número que o jogo mostra na grade é a ordem da escolha, e os cartões se enchem nessa ordem.
- **Nunca remover um nó com imagem de mod** (`ui_remove_node`): as outras imagens de mod na tela somem (visto no vídeo da v0.4.2;
  sem remover, na v0.4.5, nenhuma sumiu). Só esconder: uma imagem por campeão em cada cartão. Criar imagens não causa isso.
- **Recorte da arte:** `rect` da própria imagem, em frações (0 a 1).
- **Cartinha do centro** (escolhas e bans): **fica** (decidido pelo autor em 2026-12-26: a opção do jogo que a desliga, "Entrance and
  Ban/Pick Showcase", leva junto a cena de entrada). O nosso destaque abre com ela e fica acima do escurecimento (`SPLASH_Z`). Não é nó
  de tela, e sim uma superfície de desenho (`banpick_showcase_card`); mover a câmera dela não faz nada (v0.4.9).
- **Bans:** o jogo liga `<campeão>.ban` na grade; o lado é o de quem estava na vez (`in_turn`). Vários de uma vez = sem animação.
- Na troca, o jogo esconde a ordem do adversário ("?") nas exibições, mas não nos saves; nos dois casos, a arte segue a etiqueta do Toolbox (`guess_shown`). Os cartões ficam na ordem das escolhas, corrigida pelos palpites do Drafter's
  Toolbox (`drafters_toolkit_read`: nome ou tamanho do desenho) quando existem (`arrange`). Ele os tira das falas do analista, só em
  inglês, e no vídeo da v0.4.5 eles sumiram no meio da troca.
- Na troca, o palco sai e só fica a tela de troca (pedido do autor).
- Na troca, os campeões mudam de cartão. A API não diz quais; reconhecemos pelo tamanho do desenho do jogo, que varia por campeão. Dois
  do mesmo tamanho no time (Nightmare e Ice Mage) são seguidos por eliminação (`champ_at`); depois que o adversário esconde a ordem, fica
  o desenho do jogo, porque chutar mostraria a arte errada. Única fonte do nome: o painel do jogo que abre com o mouse no cartão
  (`main.champion_info_tooltip.header.name`, `read_hover`). Já descartados: textos do cartão, registros da partida (sem as escolhas),
  tamanho da folha (`auto` não mede), lista de desenho (a API só escreve).
- **Tamanhos únicos** (ideia do autor): 40 campeões repetiam o tamanho. `tools/unique_sizes.py` (roda no `install.bat`) aumenta a medida
  do primeiro quadro parado em centésimos de pixel, e o mod a substitui por `mod.override_info` (`champions/*#anim`, fora do git). A
  imagem não muda. Ficam de fora `clockmaker`, `octopus_general`, `ogre` e `shield_bearer`, maiores que o cartão: esses, pelo nome ou por
  eliminação. As medidas são de uma versão do jogo: por isso o mod só aceita a 0.8.0; ao atualizar, rodar o `install.bat` e subir o limite
  no `mod.mod_info`. Outro mod que troque a arte desses campeões entra em conflito.
- **A última escolha pode chegar junto com a troca**, antes de `update_cards` a registrar (na v0.8.0 a Witch virou outra Archer). Em
  `follow_swap`, `fill_order` a lê dos números da grade, e o tamanho vem de `src/sizes.tsv` (gerado por `unique_sizes.py`, fora do git; sem
  ele não compila).
- Cor sem os dois dígitos de transparência faz o jogo recusar o nó inteiro (`destaque ...: false` no log): há teste.
- O Toolbox tapa o desenho do jogo com uma caixa (`cover`): `hold_guess` a tira de cima da nossa arte.
- **Seleção na troca:** lida em `main.swap.<lado>_table.swap_slot_N.selected` (visível = selecionado).
- `layout_c` (interface grande) tem outra grade: o mod não faz nada nela, só avisa no log.

## O que o autor quer

- A grade de campeões continua, em um espaço um pouco menor. Escolhas, banimentos e a tela de troca ficam como na transmissão.
- Escolher o visual (LCK, LPL...). Ele vai trazer prints de cada transmissão.
- Não trocar a arte dos campeões que o jogador já usa.
- Mais fluido e mais bem montado que o mod de referência.

## Mod de referência: BP Broadcast Board (Workshop 3862117443, v0.18.1, `bp_board`)

Visto pelos arquivos e pelos textos dentro da DLL; não há código-fonte nem licença. Só referência: não copiar arte, música nem código.

- DLL nativa em Rust, com os mesmos recursos da API oficial que usamos. Não substitui o layout: move os nós do jogo e cria os dele.
- 504 artes próprias (84 campeões x 2 lados x 3 formatos), sem opção de usar outras. É por isso que ele troca a arte do jogador.
  537 MB no disco e uns 1,36 GB se todas ficarem descomprimidas na memória. Os banners têm 1672x941.
- 17 músicas comerciais. Não usar nada parecido.

## Tela do jogo (`banpick/layout`, 1920x1080, nós a partir de `main`)

- `blue_picks` e `red_picks`: colunas de 300x910 nas laterais, com `pick_slot_N` (estados `wait`, `in_turn`, `done`).
- `champions`: grade de 1300x570 em x=310, y=110, rolável. `champion_info` embaixo dela.
- `bottom`: faixa de 100 px com times, banimentos (`<lado>_side.bans.ban_slot_N`) e série.
- `swap`: tela de troca, 1300x910. `timer_area`, `header`, `phase_indicator`.
- Três versões com os mesmos nós principais: `layout`, `layout_c`, `layout_d`. Extrair com o método do `extract_layout.py`.

## Duas telas: lista de campeões e palco (pedido do autor, 2026-12-26)

Um botão no draft alterna a parte de cima entre **View Champion List** (a grade normal, para escolher e banir) e **View Stage**: os
jogadores sentados no palco, como na transmissão, com escolhas e bans embaixo nas duas. Vem da cena de entrada, antes do draft.

Conferido nos arquivos do jogo; **nada testado no jogo**:

- A cena de entrada é uma fase da partida (`StadiumEntrance`). A API só informa a fase, e a lista dela (`ClientSceneKindV1`) não tem
  uma para o draft, que é reconhecido pelo nó `main.bottom.blue_side.bans`: não dá para voltar a ela
  no draft. O caminho é **remontar** o palco com as imagens do jogo, sem copiar os arquivos.
- As camadas estão em `asset/base/sprite/stadium/`, todas de 480x270 (4x = 1920x1080): `sketch` (fundo), `chairs`, `desk` e as luzes
  (`spotlight`, `light_bars`, `mood_light`...). São 5 cadeiras por lado e um telão no meio. `people_test` é uma plateia de rascunho.
- Plateia animada: `UI_aseprite/audience_ani` (`idle`, `cheer`...) e `audience_hair`.
- Bonecos: `UI_aseprite/players`, com `idle`, `gaming`, `mental_sit`, `clap`... Corpo, cabelo e óculos são peças separadas. O jogo pinta
  as cores com shader, e a API não tem função para isso: cor de cabelo e uniforme é a maior dúvida. No print da
  cutscene, os monitores cobrem quase todo o corpo: o cabelo importa mais que o uniforme.
- Ideia: usar o telão para o confronto, o logo da liga ou a arte do último campeão escolhido.
- Na vez do jogador, a tela volta sozinha para a lista (decidido pelo autor em 2026-12-26), pelo sinal `main.player_turn_highlight`.

## Ideias já levantadas (não testadas)

- **Bans**: o `bp_board` deduz o lado pela ordem dos turnos e erra no draft rápido (print do autor: 4 de um lado e 2 do outro). Usar os
  `ban_slot_N` do próprio jogo.
- **Arte**: 1140x696, na horizontal; recortar o meio para o cartão em pé. Carregar só as dos 10 escolhidos.

## Conflitos

- **Ban/Pick View Plus** (3846486638), que o autor usa: substitui `layout`, `blue_pick_slot` e `red_pick_slot`, e mostra as artes.
  Ele estava ligado junto com o `bp_board` em 2026-12-26: os dois mexem na mesma tela.
- As artes do autor vêm do Pixel Base Game Illustration (3833392540): `BanPickIllust/<campeão>.png`, 1140x696.
- Botões de outros mods em `main.bottom`: "Advanced Stats" (Drafter's Toolbox, `drafters_toolkit_adv_button`) e "Matchups / Synergy"
  (Lane Rules, `tfm2_matchup_btn`). Os cartões os cobririam: `hold_buttons` os move.
- Draft Brain, Lane Lock e Drafter's Toolbox também atuam nessa fase: testar junto.

## Dúvidas para o primeiro protótipo

1. A API carrega uma imagem que está na pasta de outro mod (`asset/Pixel_Base_Game_Illustration/BanPickIllust/<campeão>`)?
2. Causa do travamento do `bp_board`: não medida. Suspeitas: tamanho das artes, trabalho refeito a cada quadro, conflito com o View Plus.
3. O `scroll_view` corta a arte no cartão, e o cartão continua clicável?
4. O jogo aceita trocar o `child_type` da coluna para fileira?
5. Os cliques acompanham os nós movidos (grade e troca)? O `bp_board` tem uma mensagem de erro sobre isso.

## Decisões do autor (2026-12-26)

- Palco sem fotos dos jogadores: só o pixel art que o jogo usa na cena de entrada.
- Os botões de rota e o "All tiers" que sobram no palco são do Lane Rules (`tfm2_lane_rules`): deixar como estão.
- Visual e animações iguais ou melhores que os do `bp_board`.
- Testar com o pacote que ele está fazendo: `../PixelIllustrations` (`pixel_illustrations_complete`, 104 artes).

- Mod separado do Scoreboards, só com o necessário e com a arte que o jogador já usa.
- Ele desligou o Ban/Pick View Plus e o `bp_board` deixou de aparecer quebrado. Falta decidir se o nosso substitui o View Plus.
