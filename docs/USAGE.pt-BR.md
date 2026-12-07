<p align="center">🇺🇸 <a href="USAGE.md">English</a></p>

# Usando o Kitsune

Um tour rápido por cada tela do app e o que dá pra fazer em cada uma.

## A barra lateral

A barra lateral fica sempre visível e tem três partes:

- **Cabeçalho** — o logo e o nome do Kitsune, e um botão de sol/lua no
  canto superior direito para alternar entre os temas claro e escuro.
- **Card de conexão** — o nome do seu dispositivo, o e-mail da conta ativa,
  e um switch grande para conectar ou desconectar da sua tailnet.
- **Navegação** — uma entrada para cada tela, explicadas abaixo.

Lá embaixo, no rodapé da janela, tem também uma barrinha de **Terminal**.
Clique nela para expandir um painel mostrando cada comando `tailscale` que o
Kitsune já rodou e a saída dele — útil se você quiser ver exatamente o que
está acontecendo por baixo dos panos, ou pegar um comando pra rodar você
mesmo.

## Status

<img src="../assets/screenshots/status.png" alt="Tela de Status" width="700">

Seu dispositivo em um relance: estado da conexão, tailnet atual, seus IPs do
Tailscale (clique no ícone de cópia ao lado de um deles pra copiar), e o
exit node que você está usando, se houver.

- Se esse dispositivo ainda precisa fazer login, aparece um link pra
  concluir a autenticação, com um atalho "Open in browser".
- **Log out** desconecta esse dispositivo do Tailscale por completo.
- **Admin console** abre o console de administração da sua tailnet no
  navegador.
- Avisos de saúde que o Tailscale reportar aparecem num card logo abaixo.

## Peers

<img src="../assets/screenshots/peers.png" alt="Tela de Peers" width="700">

Todas as outras máquinas da sua tailnet, com status online/offline, IP e
sistema operacional. Clique em **Ping** num peer pra ir direto pra tela de
Tools e pingar ele na hora. Peers que podem atuar como exit node aparecem
marcados com a etiqueta "exit node".

## Exit node

<img src="../assets/screenshots/exit-node.png" alt="Tela de Exit node" width="700">

Envia todo o tráfego de internet desse dispositivo — não só o tráfego da
tailnet — através de outra máquina da sua tailnet, como uma VPN pessoal.
Escolha **None** pra conexão direta, ou qualquer peer que se anuncie como
exit node. **Allow LAN access** mantém o acesso direto à sua rede local
mesmo com um exit node ativo. Se nenhum peer estiver oferecendo ser exit
node no momento, o Kitsune te mostra como configurar um (toque no "?" pra
ver o comando exato).

## Preferences

<img src="../assets/screenshots/preferences.png" alt="Tela de Preferences" width="700">

Configurações que controlam como esse dispositivo se comporta na rede:
aceitar configuração de DNS e rotas de sub-rede vindas do admin console,
Shields Up (bloqueia conexões recebidas), o servidor SSH e o web client.
Configurações com um "?" ao lado têm uma explicação curta a um toque de
distância. Se esse dispositivo tiver um operator user configurado, ele
aparece no rodapé.

## Accounts

<img src="../assets/screenshots/accounts.png" alt="Tela de Accounts" width="700">

Todas as contas/tailnets em que você já fez login nesse dispositivo. A conta
ativa aparece marcada como **Active**; escolha **Switch** (ou **Log in**, se
nenhuma estiver ativa no momento) em qualquer outra pra reconectar usando
ela — o Kitsune pede confirmação antes. **Remove** esquece uma conta nesse
dispositivo por completo (você sempre pode adicioná-la de volta fazendo
login de novo); isso também pede confirmação, já que não dá pra desfazer
pelo próprio app.

## Tools

<img src="../assets/screenshots/tools.png" alt="Tela de Tools" width="700">

Dois diagnósticos rápidos: **Ping** num hostname ou IP da sua tailnet, ou
**Run netcheck** pra checar sua conectividade com a própria rede do
Tailscale. A saída aparece logo abaixo de cada um.

## Settings

<img src="../assets/screenshots/settings.png" alt="Tela de Settings" width="700">

Como o próprio Kitsune se comporta, diferente das configurações do
Tailscale:

- **Start at login** inicia o Kitsune automaticamente, minimizado na
  bandeja.
- **Close button minimizes to tray** mantém o app rodando em segundo plano
  em vez de fechar quando você fecha a janela (só disponível onde existe
  uma bandeja do sistema).
- O card **About** mostra as versões instaladas do Kitsune e do Tailscale,
  e um botão **Sponsor this project** caso você queira apoiar o
  desenvolvimento.
