# X509Certificate

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/X509Certificate.xml)

Сертификат X509 (например, для TLS).

Класс X509Certificate представляет сертификат X509. Сертификаты можно загружать и сохранять, как и любой другой [Resource](type-Resource.md).
Их можно использовать в качестве сертификата сервера в `StreamPeerTLS.accept_stream` (вместе с соответствующим [CryptoKey](type-CryptoKey.md)) и для указания единственного сертификата, который следует принимать при подключении к серверу TLS через `StreamPeerTLS.connect_to_stream`.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [SSL certificates](../manual/tutorials/networking/ssl_certificates.html)

## Методы

<a id="entry-66c9e7d70dcb2c"></a>

### `load(path: String) → int`

Перечисление результата `Error`

Загружает сертификат из `path` (файл «*.crt»).

<a id="entry-e03d87baed2791"></a>

### `load_from_string(string: String) → int`

Перечисление результата `Error`

Загружает сертификат из указанной `string`.

<a id="entry-a8312d2c8599ba"></a>

### `save(path: String) → int`

Перечисление результата `Error`

Сохраняет сертификат по указанному `path` (должен быть файл "*.crt").

<a id="entry-5cafee48157499"></a>

### `save_to_string() → String`

Возвращает строковое представление сертификата или пустую строку, если сертификат недействителен.

## Реализация в исходниках

- [core/crypto/crypto.cpp](../source/core/47fa4652b6a567.html)
