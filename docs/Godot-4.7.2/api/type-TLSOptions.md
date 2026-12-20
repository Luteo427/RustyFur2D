# TLSOptions

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/TLSOptions.xml)

Конфигурация TLS для клиентов и серверов.

TLSOptions абстрагирует параметры конфигурации для классов [StreamPeerTLS](type-StreamPeerTLS.md) и [PacketPeerDTLS](type-PacketPeerDTLS.md). 
Объекты этого класса не могут быть созданы напрямую, и вместо этого следует использовать один из статических методов `client`, `client_unsafe` или `server`.



```gdscript
# Создаёт конфигурацию клиента TLS, которая использует нашу настраиваемую цепочку доверенных центров сертификации.
var client_trusted_cas = load("res://my_trusted_cas.crt")
var client_tls_options = TLSOptions.client(client_trusted_cas)

# Создаёт конфигурацию сервера TLS.
var server_certs = load("res://my_server_cas.crt")
var server_key = load("res://my_server_key.key")
var server_tls_options = TLSOptions.server(server_key, server_certs)
```

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Методы

<a id="entry-3eecd442102f77"></a>

### `client(trusted_chain: X509Certificate = null, common_name_override: String = "") → TLSOptions`

[crypto.cpp, строка 70](../source/core/47fa4652b6a567.html#f4)

Модификаторы `static`

Создает конфигурацию клиента TLS, которая проверяет сертификаты и их общие имена (полные доменные имена).
Вы можете указать пользовательский `trusted_chain` центров сертификации (список CA по умолчанию будет использоваться, если `null`), и дополнительно указать `common_name_override`, если вы ожидаете, что сертификат будет иметь общее имя, отличное от FQDN сервера.
**Примечание:** На веб-платформе проверка TLS всегда принудительно выполняется по списку CA веб-браузера. Это считается функцией безопасности.

<a id="entry-a3c46dd9769e8f"></a>

### `client_unsafe(trusted_chain: X509Certificate = null) → TLSOptions`

[crypto.cpp, строка 79](../source/core/47fa4652b6a567.html#f5)

Модификаторы `static`

Создает **небезопасную** конфигурацию клиента TLS, в которой проверка сертификата необязательна. Вы можете дополнительно указать допустимый `trusted_chain`, но общее имя сертификатов никогда не будет проверяться. Использование этой конфигурации для целей, отличных от тестирования **не рекомендуется**.
**Примечание:** На веб-платформе проверка TLS всегда принудительно выполняется по списку CA веб-браузера. Это считается функцией безопасности.

<a id="entry-d5c6bd4fb08623"></a>

### `get_common_name_override() → String`

[crypto.h, строка 93](../source/core/b6d849cefad836.html#f0)

Модификаторы `const`

Возвращает переопределение общего имени (доменного имени), указанное при создании с помощью `TLSOptions.client`.

<a id="entry-f94cf2766f44bf"></a>

### `get_own_certificate() → X509Certificate`

[crypto.h, строка 95](../source/core/b6d849cefad836.html#f2)

Модификаторы `const`

Возвращает [X509Certificate](type-X509Certificate.md), указанный при создании с помощью `TLSOptions.server`.

<a id="entry-5cbb45e3d96948"></a>

### `get_private_key() → CryptoKey`

[crypto.h, строка 96](../source/core/b6d849cefad836.html#f3)

Модификаторы `const`

Возвращает [CryptoKey](type-CryptoKey.md), указанный при создании с помощью `TLSOptions.server`.

<a id="entry-69daf7091fbacb"></a>

### `get_trusted_ca_chain() → X509Certificate`

[crypto.h, строка 94](../source/core/b6d849cefad836.html#f1)

Модификаторы `const`

Возвращает цепочку CA [X509Certificate](type-X509Certificate.md), указанную при создании с помощью `TLSOptions.client` или `TLSOptions.client_unsafe`.

<a id="entry-ff9ad590e3f9e5"></a>

### `is_server() → bool`

[crypto.h, строка 97](../source/core/b6d849cefad836.html#f4)

Модификаторы `const`

Возвращает `true`, если создано с помощью `TLSOptions.server`, в противном случае `false`.

<a id="entry-efc2d7455b4321"></a>

### `is_unsafe_client() → bool`

[crypto.h, строка 98](../source/core/b6d849cefad836.html#f5)

Модификаторы `const`

Возвращает `true`, если создано с помощью `TLSOptions.client_unsafe`, в противном случае `false`.

<a id="entry-c41aed4c26d6c4"></a>

### `server(key: CryptoKey, certificate: X509Certificate) → TLSOptions`

[crypto.cpp, строка 87](../source/core/47fa4652b6a567.html#f6)

Модификаторы `static`

Создает конфигурацию сервера TLS с использованием предоставленных `key` и `certificate`.
**Примечание:** `certificate` должен включать полную цепочку сертификатов вплоть до подписывающего CA (файл сертификатов можно объединить с помощью текстового редактора общего назначения).

## Реализация в исходниках

- [core/crypto/crypto.cpp](../source/core/47fa4652b6a567.html)
- [core/crypto/crypto.h](../source/core/b6d849cefad836.html)
