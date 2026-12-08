# OxidStore plugin: Resend

Plugin `email` para o [OxidStore](https://github.com/oxid-store/oxid-store) que envia os e-mails da
loja (pedidos, conta e recuperação de senha) pelo [Resend](https://resend.com). Escrito em Rust com o
Extism PDK. Enquanto estiver ativo, ele substitui o SMTP.

## Build

Precisa só do Docker:

```bash
./build.sh
```

## Instalação

1. No Resend, verifique o domínio do remetente e crie uma chave de API com permissão de envio.
2. No Admin, em `/admin/plugins`, envie `dist/resend.oxid`.
3. Cole a chave de API (ela fica criptografada) e ative o plugin.
4. Defina o e-mail e o nome do remetente em Configurações, na parte de e-mail, e use o envio de teste.

## O que ele não faz

Só o host `api.resend.com` é permitido. O plugin não registra o conteúdo das mensagens, porque elas
podem trazer códigos de acesso e links de recuperação. Se o envio falhar, o Admin mostra o motivo
(chave recusada, mensagem rejeitada, limite de envios ou instabilidade do Resend).
