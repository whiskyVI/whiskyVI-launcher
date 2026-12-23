# whiskyVI 0.3.2-rc.2 · Guia de teste

## Instalar

Extrai o pacote Linux x64 ou Windows x64 para uma pasta nova. Se o descarregaste do GitHub Actions, extrai primeiro o ZIP exterior. O ZIP GitHub contém o código do launcher. Os ZIP com o sufixo sources contêm as bibliotecas usadas na compilação. Para executar o programa, abre o ficheiro whiskyVI no Linux ou whiskyVI.exe no Windows.

A interface deteta o idioma do sistema em cada arranque. Aceita português, inglês, francês, alemão, espanhol e italiano, incluindo variantes regionais. Se nenhum dos idiomas preferidos estiver disponível, abre em inglês. A escolha não altera as definições do computador.

## Linux e Nobara

1. Em **Procurar**, escolhe um executável Linux ELF x64 de confiança. A aplicação não abre ficheiros de consola, scripts ou executáveis Windows neste modo.
2. Para um arranque direto, deixa **Usar Gamescope** desligado. O programa selecionado mantém as suas definições gráficas.
3. Se já tens o Gamescope instalado em /usr/bin ou /usr/local/bin, podes selecionar um perfil. Isso ativa o Gamescope. Escolhe uma resolução de saída maior do que a do jogo para usar FSR 1 ou NIS.
4. Carrega em **Guardar** e **Verificar**. A verificação inspeciona o ficheiro. Só **Iniciar** abre o programa.

As definições do motor Linux das versões anteriores são ignoradas. Escolhe o executável novamente. O launcher não instala jogos nem motores.

## Windows

1. Escolhe o vodka.exe de uma instalação de confiança. Em **Procurar**, seleciona a pasta local autorizada que contém game_scarlett_master.exe e shaders.rpf.
2. Carrega em **Verificar**. A aplicação verifica a presença dos ficheiros, incluindo D3D12 e as bibliotecas da opção de escala escolhida. Usa os componentes disponibilizados pela tua instalação.
3. Mantém a escala predefinida no primeiro teste. DLSS, FSR ou XeSS dependem de suporte externo. Guarda as definições e usa **Iniciar** quando estiveres pronto.

## Perfis e medições

| Perfil | Resolução do jogo | Limite pedido |
| --- | --- | --- |
| Económico | 1280 × 720 | 30 FPS |
| Portátil | 1280 × 720 | 60 FPS |
| Equilibrado | 1664 × 936 | 60 FPS |

Com 8 GB de VRAM, experimenta primeiro o perfil Portátil. Não há garantia de 60 FPS nem de um limite rígido de VRAM. **Registar VRAM** usa nvidia-smi a cada dois segundos, aproximadamente, e mede a placa inteira. Se houver várias placas NVIDIA, acompanha a que declara mais memória. A medição termina quando o processo lançado sai.

**Definições → Abrir registos** mostra as sessões locais. Usa dois registos da versão atual na mesma placa, sistema, controlador e cena. O comparador precisa de pelo menos três amostras de cada sessão no intervalo escolhido.

~~~sh
python3 tools/comparar.py "[PASTA_A]" "[PASTA_B]" --inicio 10 --fim 70
~~~

O resultado mostra mediana e pico observado em MiB. A diferença é a sessão B menos a sessão A. Outros programas e picos entre amostras podem afetar a comparação.

## Privacidade

A configuração fica em $XDG_CONFIG_HOME/whiskyVI ou ~/.config/whiskyVI no Linux e em %APPDATA%\whiskyVI no Windows. Os ficheiros launcher.toml, verificacao.json e motor.log podem revelar caminhos pessoais. Para partilhar as opções gráficas, usa **Exportar perfil**. O botão Ko-fi só abre o navegador a pedido. Limpa o campo nas definições e guarda para o desativar.

## Compilar e testar

O procedimento usa Rust estável, Cargo, ferramentas C/C++ e Python 3.11 ou mais recente. No Linux consulta as dependências no workflow. No Windows usa MSVC x64 e Windows SDK.

~~~sh
python3 -m unittest discover -s tests -v
cargo test --locked --release
cargo build --locked --release
./target/release/whiskyvi-launcher --preview preview-pt pt-PT
python3 tools/preview.py preview-pt
~~~

No Windows, usa o PowerShell.

~~~powershell
py -3 -m unittest discover -s tests -v
cargo test --locked --release
cargo build --locked --release
Start-Process -FilePath .\target\release\whiskyvi-launcher.exe -ArgumentList '--preview','preview-en','en-GB' -Wait
py -3 tools/preview.py preview-en
~~~

Usa sempre uma pasta nova. Para testar o idioma automático, omite o último argumento depois do nome da pasta. O modo de pré-visualização funciona sem placa NVIDIA ou jogo.

**Actions → Build whiskyVI → Run workflow** gera os dois pacotes x64. O workflow é manual. Para distribuição, junta os executáveis, o ZIP GitHub, os dois ZIP de fontes das dependências e as somas SHA-256. Consulta NOTICE.md para a origem dos avisos.
