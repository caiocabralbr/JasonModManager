# Jason Mod Manager

Gerenciador de mods para Windows x64 em Rust. Organize instalações por runner, consulte o catálogo e revise os arquivos antes de ativar um mod.

[Baixar a versão estável](https://github.com/caiocabralbr/JasonModManager/releases/latest/download/JasonModManager.exe) · [Histórico de versões](https://github.com/caiocabralbr/JasonModManager/releases)

## Primeiros passos

Salve JasonModManager.exe em uma pasta com permissão de escrita. Se já usa o gerenciador, mantenha a pasta Mods ao lado do executável. Abra o programa com Edge ou Chrome instalado. Selecione um runner e revise a pasta de destino. Feche o jogo antes de modificar arquivos.

O catálogo contém referências externas. Os mods, o jogo e os runners são distribuídos separadamente pelos respectivos autores. Confira a compatibilidade e a origem dos arquivos. Compilar um projeto de terceiros pode executar scripts desse projeto.

## Atualizações

O botão **Versão e novidades** consulta a release estável e exibe o changelog. Após confirmação, o aplicativo baixa JasonModManager.exe do repositório oficial e compara o SHA-256 com o publicado pelo GitHub. Reabra o programa para usar a nova versão. Para desfazer, feche o app, renomeie o executável atual e restaure o arquivo .bak indicado após a instalação.

## Desenvolvimento

Use Rust estável para Windows com ferramentas de compilação MSVC. Execute cargo build --release --locked e cargo test --locked -- --skip local::packages. O teste local::packages exige a biblioteca de testes de mods, não distribuída. Para publicar, altere a versão no Cargo.toml, atualize Cargo.lock e CHANGELOG.md e envie a tag correspondente no formato vX.Y.Z ou execute o workflow de release na main.
