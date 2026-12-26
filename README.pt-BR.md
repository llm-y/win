<p align="center"><img src="assets/winy.svg" alt="Winy" width="96"></p>

<h1 align="center">Winy</h1>

<p align="center"><b>Um Windows mais leve e mais privado.</b></p>

<p align="center"><a href="https://github.com/n0z0/winy/releases/latest"><b>Baixar</b></a> · <a href="https://n0z0.if.co.id/winy/">Site</a></p>

<p align="center"><a href="README.md">English</a> · <a href="README.ru.md">Русский</a> · <a href="README.uk.md">Українська</a> · <a href="README.ja.md">日本語</a> · <b>Português (Brasil)</b> · <a href="README.zh.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文（台灣）</a> · <a href="README.ko.md">한국어</a> · <a href="README.fr.md">Français</a> · <a href="README.tr.md">Türkçe</a></p>

O Winy troca a barra de tarefas, a busca de arquivos, o Explorador e o Gerenciador de Tarefas por programas pequenos e rápidos, e desativa os dados que o Windows envia à Microsoft. Grátis, para Windows 10 e 11 (x64).

<p align="center"><img src="docs/screenshots/taskbar.webp" alt="Winy" width="100%"></p>

## Leia antes

- O Winy muda partes importantes do Windows. Crie antes um ponto de restauração ou teste em outro PC.
- O programa ainda não tem assinatura digital, então o SmartScreen ou o antivírus pode avisar. Baixe somente por esta página.
- **Remover apps** apaga para sempre os apps que vêm com o Windows. Não dá para desfazer.

## Instalar

Abra o PowerShell, cole esta linha e pressione Enter. Escolha **Sim** quando o Windows pedir permissão.

```powershell
irm https://n0z0.if.co.id/winy/install.ps1 | iex
```

O comando confere o download, desativa a telemetria e abre o Winy. Sem PowerShell: baixe o `Winy.exe` da [versão mais recente](https://github.com/n0z0/winy/releases/latest) e execute como administrador.

Em dúvida? Escolha o teste de 15 minutos sem instalar.

## O que escolher

Não marque tudo de uma vez. Dá para adicionar mais depois, abrindo o Winy de novo.

| Escolha | Componentes |
|---|---|
| **Comece por aqui** | Análise de disco, visualizador de fotos e Configurações. Não substituem nada no Windows; só o Win+I passa a abrir as Configurações do Winy. |
| **Opcional** | Barra de tarefas, Gerenciador de Tarefas, busca de arquivos e gerenciador de arquivos. Ao removê-los, os do Windows voltam. O Winy Drop troca arquivos com o celular, que precisa do app gratuito LocalSend. |
| **Usuários experientes** | Substituir o Explorador como área de trabalho. |
| **Evite** | Remover apps, a menos que tenha certeza. |

## Atualizar

O Winy procura atualizações a cada hora e as instala sozinho. Uma janelinha mostra quando está atualizando e quando terminou. Para ver a versão, clique com o botão direito em uma parte vazia da barra do Winy.

## Remover

- Abra o Winy e escolha **Remover a Winy**, ou vá em **Configurações → Aplicativos → Aplicativos instalados → Winy → Desinstalar**. As configurações antigas do Windows voltam; os apps apagados, não.
- Sem barra de tarefas ou área de trabalho? Pressione Ctrl+Alt+Del → **Gerenciador de Tarefas** → **Executar nova tarefa**, digite `explorer.exe` e depois remova o Winy.

## Privacidade

O Winy não tem telemetria. Quando ele usa a rede está nas [notas de privacidade](CODE_SIGNING.md#privacy). Windows Update, Defender e SmartScreen continuam ligados, pois protegem o PC.

## Ajuda

Algo deu errado? [Abra uma issue](https://github.com/n0z0/winy/issues/new) e diga a versão do Windows e o que você instalou.

Desenvolvedores: veja [DEV.md](DEV.md).

## Licença

[MIT](LICENSE-MIT) ou [Apache-2.0](LICENSE-APACHE). Baseado no trabalho de [Lemxy e colaboradores](CONTRIBUTORS.md).

O uso deste projeto pela Anthropic para treinar IA é recusado: [declaração](ANTHROPIC-AI-TRAINING-REFUSAL.md).
