# CryptoKey

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CryptoKey.xml)

Криптографический ключ (RSA или эллиптическая кривая).

Класс CryptoKey представляет собой криптографический ключ. Ключи можно загружать и сохранять, как и любой другой [Resource](type-Resource.md).
Их можно использовать для генерации самоподписанного [X509Certificate](type-X509Certificate.md) через `Crypto.generate_self_signed_certificate` и как закрытый ключ в `StreamPeerTLS.accept_stream` вместе с соответствующим сертификатом.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [SSL certificates](../manual/tutorials/networking/ssl_certificates.html)

## Методы

<a id="entry-a7acb67dce2b94"></a>

### `is_public_only() → bool`

Модификаторы `const`

Возвращает `true`, если этот CryptoKey имеет только открытую часть, но не закрытую.

<a id="entry-cb4c668da7dca3"></a>

### `load(path: String, public_only: bool = false) → int`

Перечисление результата `Error`

Загружает ключ из `path`. Если `public_only` равен `true`, будет загружен только открытый ключ.
**Примечание:** `path` должен быть файлом "*.pub", если `public_only` равен `true`, в противном случае файлом "*.key".

<a id="entry-e9a040842317af"></a>

### `load_from_string(string_key: String, public_only: bool = false) → int`

Перечисление результата `Error`

Загружает ключ из указанного `string_key`. Если `public_only` равен `true`, будет загружен только открытый ключ.

<a id="entry-45b198739d94b8"></a>

### `save(path: String, public_only: bool = false) → int`

Перечисление результата `Error`

Сохраняет ключ в указанном `path`. Если `public_only` равен `true`, будет сохранен только открытый ключ.
**Примечание:** `path` должен быть файлом "*.pub", если `public_only` равен `true`, в противном случае файлом "*.key".

<a id="entry-0fea4b66aac232"></a>

### `save_to_string(public_only: bool = false) → String`

Возвращает строку, содержащую ключ в формате PEM. Если `public_only` равен `true`, будет включен только открытый ключ.

## Реализация в исходниках

- [core/crypto/crypto.cpp](../source/core/47fa4652b6a567.html)
