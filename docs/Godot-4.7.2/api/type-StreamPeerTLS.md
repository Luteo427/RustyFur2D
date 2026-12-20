# StreamPeerTLS

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [StreamPeer](type-StreamPeer.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/StreamPeerTLS.xml)

Потоковый узел, обрабатывающий TLS-соединения.

Потоковый одноранговый узел, который обрабатывает соединения TLS. Этот объект может использоваться для подключения к серверу TLS или принятия одного клиентского соединения TLS.
**Примечание:** При экспорте в Android обязательно включите разрешение `INTERNET` в предустановке экспорта Android перед экспортом проекта или использованием развертывания в один клик. В противном случае сетевое взаимодействие любого рода будет заблокировано Android.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [TLS certificates](../manual/tutorials/networking/ssl_certificates.html)

## Методы

<a id="entry-084dee54f73d45"></a>

### `accept_stream(stream: StreamPeer, server_options: TLSOptions) → int`

Перечисление результата `Error`

Принимает одноранговое соединение как сервер, используя заданный `server_options`. См. `TLSOptions.server`.

<a id="entry-606f4f79ed9e74"></a>

### `connect_to_stream(stream: StreamPeer, common_name: String, client_options: TLSOptions = null) → int`

Перечисление результата `Error`

Подключается к одноранговому узлу с использованием базового [StreamPeer](type-StreamPeer.md) `stream` и проверки того, что удаленный сертификат правильно подписан для заданного `common_name`. Вы можете передать необязательный параметр `client_options`, чтобы настроить доверенные центры сертификации или отключить проверку общего имени. См. `TLSOptions.client` и `TLSOptions.client_unsafe`.

<a id="entry-fa7d5cdf4e17e7"></a>

### `disconnect_from_stream() → void`

Отключение от хоста.

<a id="entry-65ca05cb5945dd"></a>

### `get_status() → int`

Модификаторы `const`

Перечисление результата `StreamPeerTLS.Status`

Возвращает статус соединения.

<a id="entry-604b3fd267ba6a"></a>

### `get_stream() → StreamPeer`

Модификаторы `const`

Возвращает базовое соединение [StreamPeer](type-StreamPeer.md), используемое в `accept_stream` или `connect_to_stream`.

<a id="entry-b465785d4ec118"></a>

### `poll() → void`

Опросите соединение, чтобы проверить входящие байты. Вызовите это прямо перед `StreamPeer.get_available_bytes`, чтобы все работало правильно.

## Константы и перечисления

<a id="entry-52de1bc61c1a45"></a>

### `STATUS_DISCONNECTED`

Значение `0` · Перечисление `Status`

Статус, представляющий [StreamPeerTLS](type-StreamPeerTLS.md), который отключен.

<a id="entry-815e26271b30b8"></a>

### `STATUS_HANDSHAKING`

Значение `1` · Перечисление `Status`

Статус, представляющий [StreamPeerTLS](type-StreamPeerTLS.md) во время установления связи.

<a id="entry-448539fa337276"></a>

### `STATUS_CONNECTED`

Значение `2` · Перечисление `Status`

Статус, представляющий [StreamPeerTLS](type-StreamPeerTLS.md), подключенный к хосту.

<a id="entry-8fb645626f135d"></a>

### `STATUS_ERROR`

Значение `3` · Перечисление `Status`

Статус, представляющий [StreamPeerTLS](type-StreamPeerTLS.md) в состоянии ошибки.

<a id="entry-c60d0c9357c4db"></a>

### `STATUS_ERROR_HOSTNAME_MISMATCH`

Значение `4` · Перечисление `Status`

Статус ошибки, указывающий на несоответствие домена сертификата TLS, представленного хостом, и домена, запрошенного для проверки.

## Реализация в исходниках

- [core/io/stream_peer_tls.cpp](../source/core/7e945685b6ba86.html)
