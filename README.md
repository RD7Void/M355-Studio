<div align="center">

<img src="assets/m355-side.png" alt="Marvo M355 Gaming Mouse" width="360" />

# M355 Studio

**Interface moderna, leve e portátil em Rust para o mouse gamer Marvo M355**

Criado por **[RD7 Void](https://github.com/RD7Void)**

![Platform](https://img.shields.io/badge/Windows-x64-DC2235?style=flat-square)
![Language](https://img.shields.io/badge/Rust-eframe%20%2F%20egui-18191E?style=flat-square)
![Languages](https://img.shields.io/badge/Idiomas-PT--BR%20%7C%20EN%20%7C%20%E4%B8%AD%E6%96%87-7E1622?style=flat-square)
![Portable](https://img.shields.io/badge/Formato-Execut%C3%A1vel%20Port%C3%A1til-24262E?style=flat-square)

</div>

---

## Sobre o Projeto

Sou fã da **Marvo** e criei o **M355 Studio** porque queria atualizar e modernizar a interface do software original do **Marvo M355**, trazendo um visual contemporâneo, fluido e responsivo sem perder o controle direto do hardware — tudo empacotado em um único executável portátil para Windows x64.

> Projeto independente feito de fã da Marvo para a comunidade. Todos os créditos da criação desta versão são de **RD7 Void**.

---

## Preview da Interface

<div align="center">
  <img src="assets/studio-preview.png" alt="M355 Studio — Interface Real" width="860" />
</div>

<br />

<div align="center">
  <img src="assets/m355-top.png" alt="Marvo M355 Vista Superior" width="260" />
</div>

---

## Especificações & Configurações do Periférico (Marvo M355)

| Recurso | Detalhes |
| --- | --- |
| **Identificador USB (HID)** | `VID 30FA` / `PID 1340` |
| **Taxa de Polling (USB)** | `125 Hz`, `250 Hz`, `500 Hz` e `1000 Hz` (gravado no hardware) |
| **Estágios de DPI** | 4 estágios configuráveis (`200` a `7200 DPI`, 17 níveis) com ativação/desativação individual |
| **Botões Programáveis** | 9 botões físicos com remapeamento direto e menu lateral categorizado |
| **Intervalo de Disparo (Fire)** | Ajustável de `8 ms` a `296 ms` em passos de `8 ms` |
| **Ponteiro (Windows)** | Velocidade `1–20` e modo de precisão (*Precisão padrão* / *Aprimorar precisão*) |
| **Roda de Rolagem (Windows)** | Linhas por rolagem (`1–100`) ou modo *Rolagem por página* |

---

## O que tem no Software

- **Design Moderno & Efeitos Interativos:**
  - Cards translúcidos em **Liquid Glass** com brilho degradê reativo ao cursor em todo o contorno.
  - Fundo animado **Silk Waves** em vermelho carmesim interativo com o movimento do mouse.
  - Efeito **Vapor Type** nos títulos com fonte estilo cyberpunk (*Chakra Petch Bold*) e **Arc Cursor** vermelho com faíscas elétricas.
  - **Barra lateral retrátil** no hover, cantos arredondados nativos no Windows e navegação sem scroll desnecessário.
- **Sistema Multi-idioma + Tela de Boas-vindas:**
  - Suporte completo para **Português (BR)**, **English** e **中文 (Chinês Simplificado)** com troca instantânea na barra superior.
  - Tela de boas-vindas na primeira inicialização destacando a autoria de **RD7 Void**.
- **Aba Botões Completa:**
  - Layout em 3 colunas com o diagrama numerado do M355 ao centro.
  - Menu lateral completo sem scroll com as categorias legadas: **Estendido**, **Mídia**, **Macro**, **Atalhos**, **Modo**, **PUBG** (11 perfis de armas/miras) e **Converter K1 em macro**.
- **Aba Macros com Pastas e Presets do PUBG:**
  - Árvore de pastas e subpastas (`+ Pasta` e `+ Criar`), gravação de teclas/intervalos, inserção de pausa (`50 ms`), edição e remoção.
  - Já vem pré-carregado com os **7 presets originais de PUBG** (`Mirror`, `Run`, `Map`, `Snipe hotkey`, `Rescue`, `Knife` e `Grenade`).
- **Aba Perfis com Importar e Exportar:**
  - Crie, renomeie, duplique e remova quantos perfis quiser.
  - **Exportar** e **Importar** perfis em `.json` com diálogo nativo do Windows.
- **Modos Extras via Linha de Comando:**
  - `M355 Studio.exe` — Interface moderna padrão (**RD7 Void Edition**).
  - `M355 Studio.exe --original` — Interface com as skins originais do utilitário legado.
  - `M355 Studio.exe --studio` — Painel técnico com diagnóstico HID USB e leitura de perfis legados.

---

## Download

Baixe o executável portátil `M355 Studio.exe` diretamente na aba **[Releases](https://github.com/RD7Void/M355-Studio/releases)** — não precisa instalar, basta executar.

As preferências, perfis e macros são salvos automaticamente em `%LOCALAPPDATA%\M355Studio\`.

---

## Como Compilar

Requisitos: **Rust** (alvo `x86_64-pc-windows-msvc`) e **Windows SDK** (`rc.exe` para o ícone embutido).

```powershell
cargo build --release
```

O executável será gerado em `target\release\m355-studio.exe`.

---

## Engenharia Reversa, Decompilação & Extração de Recursos

Todo o protocolo e os recursos do **M355 Studio** foram reconstruídos a partir da análise do utilitário original instalado localmente (`Gaming Mouse 2.0.exe`):

### 1. Análise Estática do Binário (REA + Ghidra 12.2)
- **Artefato analisado:** `Gaming Mouse 2.0.exe` (PE32 x86, `2.212.864` bytes).
- **SHA-256:** `9390666451526cf7f6c06f7ce57ba9d3a29c4b40b8faec39befbf4deeaef82ed`.
- **Importações-chave:** `HidD_GetFeature`, `HidD_SetFeature` (IAT em `0x005861E4`), `HidP_GetCaps`, enumeração via `SetupAPI` e ajustes do Windows via `SystemParametersInfoW` (`SPI_GETWHEELSCROLLLINES` em `0x00415A82` e `SPI_SETWHEELSCROLLLINES` em `0x00415A99`).

| VA (base `0x00400000`) | Função identificada na decompilação |
| --- | --- |
| `0x00412F20` | Rotina principal de **Apply**: monta os blocos HID, envia para o mouse e aplica ponteiro/rolagem no Windows. |
| `0x0040CE50` | Envio de relatórios HID de 8 bytes (Report ID `0x07`): subcomando `0x03` (carrega bytes), `0x09` (grava bloco) e `0x00` (finaliza/reseta). |
| `0x0040CD50` | Leitura de blocos da memória do mouse via subcomando `0x05` + `HidD_GetFeature`. |
| `0x0041AF60` | Inicialização de transferência usada no caminho de leitura. |
| `0x004159AE` / `0x004159E2` | Mensagens de confirmação e finalização após o processamento dos blocos. |

### 2. Captura Dinâmica (Frida) & Mapeamento do Protocolo HID
- **Dispositivo:** `VID 30FA / PID 1340`, coleção de configuração `mi_01&col04` (relatório `0x07`, 8 bytes; amostra inicial: `07 00 6A 07 0F 00 03 1F`).
- **Taxa de Polling (Bloco `0x18`, byte 6):** `0` = `1000 Hz`, `1` = `500 Hz`, `3` = `250 Hz`, `7` = `125 Hz`.
- **Estágios de DPI (Blocos `0x10` e `0x18`):** 4 estágios (17 passos de `200` a `7200 DPI`) empacotados nos nibbles dos bytes `5` e `6` do bloco `0x10` (com bits altos no byte `3`), mais índice ativo e máscara de estágios habilitados no bloco `0x18`.
- **Remapeamento de Botões (Blocos `0x08` e `0x10`):** 9 posições mapeadas na ordem `[0, 2, 1, 4, 3, 5, 6, 7, 8]`.
- **Intervalo de Disparo (Bloco `0x18`, bytes `2..3`):** `u16` little-endian multiplicado por `8 ms` (`8–296 ms`).
- Todas as gravações no **M355 Studio** preservam os demais bytes, fazem **releitura de confirmação** e executam **rollback automático** caso o bloco lido divirja do enviado.

### 3. Extração de Recursos & Decodificação das Macros de PUBG
- **Ícone e Skins:** Emblema oficial Marvo Scorpion extraído do grupo de recurso Win32 `159` (`m355.ico`); coordenadas dos controles e categorias dos menus obtidas de `skin_main_en.ini` e `config.ini`.
- **Presets de PUBG (`PUBG.dat`):** O arquivo `skins\INI_EN\macro\PUBG.dat` armazena cada macro como sequência decimal de 3 dígitos por byte (`1861` bytes por macro): cabeçalho de 64 bytes com o nome em **UTF-16LE** seguido por registros de evento de 8 bytes a partir do offset `80` (estado Down/Up, código VK Win32 e delay em ms), de onde foram extraídos fielmente os 7 presets (`Mirror`, `Run`, `Map`, `Snipe hotkey`, `Rescue`, `Knife` e `Grenade`).

---

## Usar como Skill

Este repositório também inclui um arquivo [`SKILL.md`](SKILL.md) completo (`m355-studio-builder`), permitindo que agentes de IA recriem, estendam ou adaptem o **M355 Studio** e o protocolo HID do Marvo M355 automaticamente.

## Créditos

Desenvolvido e redesenhado por **RD7 Void** — fã da **Marvo**, criado para dar uma nova vida e uma interface moderna ao **Marvo M355 Gaming Mouse**.
