---
title: Instalar o RoamKey no macOS, no Windows e no Linux, e atualizá-lo
description: Instale o RoamKey com o instalador do macOS ou do Windows ou no Linux, configure permissões e firewall, inicie-o no login e atualize a partir de versões mais antigas.
author: team
published: 2026-12-24
updated: 2026-12-25
coverAlt: O título desta página sobre instalar e atualizar, ao lado do logotipo do RoamKey sobre um fundo escuro
product: 0.19.5
order: 11
guide: [installation, launch-at-login, upgrading-from-the-previous-version, upgrading-from-mousehop]
related: [docs/getting-started, docs/os-support, docs/building-from-source]
---

Baixe o instalador para macOS ou Windows na [página de download](/download/) e execute-o. No Linux ainda não há pacote, então você compila o RoamKey a partir do código-fonte. O RoamKey não se atualiza sozinho: para atualizar, encerre-o e instale a nova versão sobre a antiga, em todos os computadores. As configurações, as conexões e as autorizações são mantidas.

## macOS

1. Baixe o `.dmg`. Ele exige Apple silicon e macOS 15 ou posterior. Em um Mac Intel, [compile a partir do código-fonte](/docs/building-from-source/).
2. Abra o `.dmg` e arraste `RoamKey.app` para `Applications`.
3. Abra o app. As versões de lançamento são assinadas com um Developer ID e notarizadas pela Apple, então o macOS abre o app sem o aviso que mostra para apps de desenvolvedores não identificados.
4. Conceda as permissões do sistema de que o RoamKey precisa. Quando a Acessibilidade ainda não está permitida, abre-se uma janela **Configurar RoamKey**. Ela lista Acessibilidade e Monitoração de Entrada com o estado atual e um botão **Abrir Ajustes** para cada uma, que leva ao painel correspondente dos Ajustes do Sistema. A janela se atualiza sozinha e, quando tudo estiver permitido, o RoamKey reinicia por conta própria.

![A janela de configuração em um Mac com as duas permissões que o RoamKey pede, “Acessibilidade” e “Monitoração de Entrada”, ambas ainda não permitidas](/media/window-permissions.en.webp)

Sobre as permissões:

- Se a Acessibilidade está ativada, mas a Monitoração de Entrada ainda aparece como “não permitida” depois de cerca de dez segundos, a janela oferece um botão **Reiniciar RoamKey**. A Acessibilidade sozinha basta para o RoamKey funcionar.
- Fechar a janela antes da hora não tem problema. A próxima abertura verifica de novo e mostra a janela outra vez enquanto a Acessibilidade ainda estiver faltando.
- Na primeira vez que você cola no Finder arquivos copiados em outro computador, o macOS também pergunta se o RoamKey pode controlar o Finder; veja [Copiar e arrastar arquivos](/docs/copying-files/#copy-and-paste).
- Uma versão de desenvolvimento, que não roda a partir de um pacote `.app`, pede que você a encerre e abra de novo em vez de reiniciar sozinha.

O app instalado roda como um app da barra de menus e não mantém um ícone visível no Dock. Use o item da barra de menus para abrir a janela do RoamKey ou para encerrá-lo.

### Proteção de tela e um Mac bloqueado

Enquanto este Mac controla outro computador, o RoamKey impede que o macOS inicie a proteção de tela por inatividade ou apague a tela. Isso termina assim que o cursor volta a este Mac.

Se mesmo assim o Mac bloquear depois que um computador controlado entrar em repouso ou se desconectar, o RoamKey libera a captura e mostra no outro computador o estado de recuperação confirmado. Use o teclado ligado fisicamente ao Mac: Shift é uma tecla inofensiva para despertar. Depois aguarde o estado e digite a senha do Mac somente enquanto o outro computador ainda indicar **bloqueado**. A caixa de diálogo não tem campo de senha, e o RoamKey nunca lê nem transporta a senha. Se o estado passar a **indisponível**, mude o monitor para o Mac ou use o Touch ID, o Apple Watch ou a sua chave seletora de entrada de hardware.

## Windows

1. Baixe o `-setup.exe` e execute-o. Ele exige Windows 10 ou posterior de 64 bits, instala para o usuário atual em `%LOCALAPPDATA%\Programs\RoamKey` e não precisa de direitos de administrador.
2. Inicie o RoamKey pela última página do instalador ou pelo menu Iniciar.

Executar um instalador mais novo substitui a versão instalada e fecha o RoamKey antes. Desinstalar mantém as suas configurações.

**Área de notificação.** Fechar a janela do RoamKey não encerra o RoamKey. Ela é ocultada na área de notificação (a “bandeja do sistema”) e continua compartilhando a entrada.

- Clique com o botão esquerdo no ícone da bandeja para mostrar ou ocultar a janela do RoamKey.
- Clique com o botão direito para ver **Abrir RoamKey** e **Encerrar RoamKey**. Encerrar por esse menu é a única coisa que interrompe o compartilhamento da entrada.
- O Windows 11 coloca os ícones novos da bandeja no menu de estouro (a seta `^`) por padrão. Arraste o ícone do RoamKey para fora do menu, para a barra de tarefas, para mantê-lo visível, ou encontre-o em Configurações → Personalização → Barra de Tarefas → Outros ícones da bandeja do sistema.

**Firewall do Windows.** Quando o RoamKey inicia e o firewall ainda não tem uma regra para este programa, ele pede uma vez a confirmação de administrador e adiciona uma regra de entrada que permite `roamkey.exe` para TCP e UDP. Se você recusar, o RoamKey não pergunta de novo. Execute `roamkey firewall` em um prompt elevado para adicionar a regra depois; `roamkey firewall --remove` a exclui, e `--dry-run` imprime os comandos.

**Iniciar com o Windows.** O RoamKey se registra para iniciar quando você faz login; não há nada a configurar à mão. Veja [Abrir ao fazer login](#launch-at-login).

## Linux

O RoamKey ainda não está empacotado nos repositórios das distribuições (Arch, Fedora, nixpkgs). Compile-o a partir do código-fonte ou use o flake do Nix, descrito no [README do flake](https://github.com/xanto-ai/roamkey/blob/v0.19.5/nix/README.md). Os passos estão em [Compilar o RoamKey a partir do código-fonte](/docs/building-from-source/).

Depois de compilar, os comandos opcionais abaixo instalam o programa, o ícone do app, a entrada de desktop e uma regra para o firewalld. A regra cobre apenas UDP; para textos longos, libere você mesmo também o mesmo número de porta em TCP.

```sh
# install roamkey (replace path/to/ with the correct path)
sudo cp path/to/roamkey /usr/local/bin/

# install app icon
sudo mkdir -p /usr/local/share/icons/hicolor/scalable/apps
sudo cp roamkey-gtk/resources/com.roamkey.RoamKey.svg /usr/local/share/icons/hicolor/scalable/apps

# update icon cache
gtk-update-icon-cache /usr/local/share/icons/hicolor/

# install desktop entry
sudo mkdir -p /usr/local/share/applications
sudo cp roamkey/com.roamkey.RoamKey.desktop /usr/local/share/applications

# when using firewalld: install firewall rule
sudo cp firewall/roamkey.xml /etc/firewalld/services
# -> enable the service in firewalld settings
```

## Abrir ao fazer login

O RoamKey inicia em segundo plano quando você faz login, então uma máquina que só é controlada fica pronta depois de uma reinicialização sem que ninguém abra o app. Ele inicia com `--hidden`: sem janela principal, apenas o ícone da barra de menus ou da bandeja. No macOS a janela **Configurar RoamKey** ainda aparece se faltar uma permissão do sistema.

Isso vem ativado por padrão. Desative com **Abrir ao fazer login** na seção Geral da janela de configurações, ou com `launch_at_login = false` no `config.toml`. A cada início, o serviço em segundo plano compara o item de login com a configuração e com o caminho atual do programa, e corrige o item se o app foi movido.

![O grupo “Geral” da janela “Configurações”: idioma, nome do host e porta, impressão digital do certificado e “Abrir ao fazer login”](/media/window-general.en.webp)

| Sistema | Onde fica o item de login |
| --- | --- |
| macOS | LaunchAgent `~/Library/LaunchAgents/com.roamkey.RoamKey.plist`, que abre o pacote `.app` com `/usr/bin/open -g -a <bundle> --args --hidden` |
| Windows | Valor `RoamKey` em `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, que executa `"<path>\roamkey.exe" --hidden` |
| Linux | `$XDG_CONFIG_HOME/autostart/com.roamkey.RoamKey.desktop` (padrão `~/.config/autostart/`), que executa `roamkey --hidden` |

Limites:

- A versão Flatpak não se registra para iniciar no login, porque a sandbox esconde do desktop o diretório de configuração e o caminho do programa. Use as configurações de inicialização automática do seu ambiente de desktop se quiser isso.
- Se você definir `launch_at_login` como `false` no `config.toml` à mão, o item de login só é removido na próxima vez que o RoamKey iniciar. A chave na janela de configurações tem efeito imediato.
- No Windows, quando o caminho do programa contém caracteres não ASCII (por exemplo um nome de usuário em chinês), o RoamKey não consegue ler com confiabilidade a saída de `reg` e `netsh`. Ele então reescreve o item de login a cada início, e o aviso único do firewall pode aparecer de novo mesmo que a regra exista. Tudo continua funcionando.
- Uma compilação executada a partir de uma cópia do código-fonte (um caminho do programa abaixo de um diretório `target`, ou, no macOS, em qualquer lugar fora de um pacote `.app`) nunca é registrada.

`--hidden` funciona em qualquer inicialização (`roamkey --hidden`), e a variável de ambiente `ROAMKEY_HIDDEN` tem o mesmo efeito. No Windows, se o ícone da bandeja não puder ser criado, a janela principal é mostrada de qualquer modo, para que o app continue acessível. O serviço em segundo plano ignora o sinalizador.

## Atualizar para uma nova versão

O RoamKey não se atualiza sozinho. Encerre-o, instale a nova versão sobre a antiga e faça o mesmo nos outros computadores. Use a mesma versão em todos os computadores.

### De uma versão com conexões configuradas à mão

As conexões e autorizações que você já tem continuam funcionando, e nada precisa ser configurado de novo. O RoamKey escolhe a tela a partir do que a configuração contém:

- Um computador com conexões de saída abre como **computador principal**, mesmo que também tenha computadores de entrada autorizados.
- Um computador com apenas autorizações de entrada abre como **controlado**.
- Um computador com nenhuma das duas coisas abre na tela inicial.

Um computador autorizado conta como um computador principal ao qual este computador já pertence: ele se reconecta sem perguntar, e qualquer outro computador principal precisa perguntar a você antes. Quando um computador principal assim aparece, se conecta e se anuncia como computador principal, o RoamKey o registra como o computador principal deste computador.

Um computador principal agora mantém ativamente uma conexão com cada conexão ativada, inclusive as que você adicionou à mão. Antes, a conexão era feita quando o cursor ia pela primeira vez para aquele lado. Por isso cada bloco mostra um estado de conectado ou off-line preciso. Um computador que não é o principal se comporta como antes.

É possível voltar a uma versão mais antiga. A versão mais antiga ignora as novas chaves de configuração e lê o arquivo como de costume, mas, assim que salva a configuração, ela as descarta. Se você atualizar de novo depois, o papel é calculado outra vez a partir do conteúdo, e as impressões digitais registradas nas conexões são aprendidas de novo. As chaves estão descritas em [DOC.md](https://github.com/xanto-ai/roamkey/blob/v0.19.5/DOC.md).

### De uma versão sem a área de disposição

Nada precisa ser configurado de novo. Na primeira vez que um computador principal inicia, o RoamKey monta a disposição a partir do que existe: o computador principal fica no meio, e cada conexão vai para a célula do lado que tinha (`position`). Se duas conexões tinham o mesmo lado, a segunda é colocada automaticamente. A disposição é salva na hora.

As conexões que já existem contam como adicionadas, então se conectam sem serem arrastadas. Os computadores que você tinha dispensado, mas não adicionado, são perguntados de novo uma vez, porque essa escolha antes só era mantida enquanto o RoamKey estava em execução.

O RoamKey continua gravando `position` como o lado ao lado do computador principal e o deixa inalterado para um computador que não está ao lado do computador principal. Uma versão sem a área de disposição, portanto, ainda encontra os computadores que encostam no computador principal nos lados em que estavam. Voltar a uma versão assim tem estas consequências:

- Os computadores que não encostam no computador principal não podem ser colocados ali. Cada um aparece no lado em que encostou pela última vez no computador principal, possivelmente por cima de outro computador, e só um de dois computadores do mesmo lado fica ativado.
- A tabela `[arrangement]` e as outras chaves novas são ignoradas e se perdem assim que a versão mais antiga salva a configuração. Quando você atualiza de novo, a disposição é montada outra vez a partir de `position`, como acima, então os computadores que estavam mais afastados precisam ser movidos de novo.
- Se você voltar a uma versão que perguntava sobre computadores novos com **Permitir** e **Ignorar**, mas não tinha a área de disposição, os computadores que você dispensou são perguntados de novo depois de uma reinicialização. Os computadores que vieram junto em uma troca de computador principal e ainda não tinham se conectado mostram ali “Aguardando sua permissão”.

## Atualizar a partir do Mousehop

O RoamKey e o Mousehop usam identificadores de protocolo diferentes e não conseguem se conectar entre si. Substitua o Mousehop pelo RoamKey em todos os seus computadores ao mesmo tempo.

O RoamKey guarda as configurações em `$XDG_CONFIG_HOME/roamkey/` (`%LOCALAPPDATA%\RoamKey\` no Windows). O Mousehop, a versão anterior, usava o diretório `mousehop`. Ao iniciar, o RoamKey importa as configurações do Mousehop se duas condições forem atendidas:

- O RoamKey ainda não tem configuração própria: não há `roamkey.pem`, e `config.toml` não existe ou está vazio.
- O diretório do Mousehop existe.

O RoamKey então copia o `config.toml` do Mousehop e o certificado dele, renomeado para `roamkey.pem`. O diretório do Mousehop permanece intocado. Se a cópia falhar, os arquivos parciais são removidos e a importação é tentada de novo no próximo início. Nada é importado quando você passa `--config`, ou quando o RoamKey já tem um certificado ou um `config.toml` não vazio.

Como o certificado é transferido, a impressão digital continua a mesma, e as conexões e autorizações mantêm as configurações que tinham. Veja [Padrões de compartilhamento](/docs/configuration/#sharing-defaults).
