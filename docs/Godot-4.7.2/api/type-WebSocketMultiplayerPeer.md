# WebSocketMultiplayerPeer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [MultiplayerPeer](type-MultiplayerPeer.md) → [PacketPeer](type-PacketPeer.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/websocket/doc_classes/WebSocketMultiplayerPeer.xml)

Базовый класс для сервера и клиента WebSocket.

Базовый класс для сервера и клиента WebSocket, позволяющий использовать их в качестве многопользовательского однорангового узла для [MultiplayerAPI](type-MultiplayerAPI.md).
**Примечание:** При экспорте в Android обязательно включите разрешение `INTERNET` в предустановке экспорта Android перед экспортом проекта или использованием развертывания в один клик. В противном случае сетевое взаимодействие любого рода будет заблокировано Android.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-62f707d2dbf08f"></a>

### `create_client(url: String, tls_client_options: TLSOptions = null) → int`

[websocket_multiplayer_peer.cpp, строка 198](../source/modules/d9e1c6ac798edd.html#f13)

Перечисление результата `Error`

Запускает новый многопользовательский клиент, подключающийся к указанному `url`. Сертификаты TLS будут проверены по имени хоста при подключении с использованием протокола `wss://`. Вы можете передать необязательный параметр `tls_client_options`, чтобы настроить доверенные центры сертификации, или отключить проверку общего имени. См. `TLSOptions.client` и `TLSOptions.client_unsafe`.
**Примечание:** Рекомендуется указывать часть схемы URL, т. е. `url` должен начинаться либо с `ws://`, либо с `wss://`.

<a id="entry-23d61f5ebfec9c"></a>

### `create_server(port: int, bind_address: String = "*", tls_server_options: TLSOptions = null) → int`

[websocket_multiplayer_peer.cpp, строка 182](../source/modules/d9e1c6ac798edd.html#f12)

Перечисление результата `Error`

Запускает новый многопользовательский сервер, прослушивающий указанный `port`. Вы можете дополнительно указать `bind_address` и предоставить допустимые `tls_server_options` для использования TLS. См. `TLSOptions.server`.

<a id="entry-18e02363453064"></a>

### `get_peer(peer_id: int) → WebSocketPeer`

[websocket_multiplayer_peer.cpp, строка 419](../source/modules/d9e1c6ac798edd.html#f19)

Модификаторы `const`

Возвращает [WebSocketPeer](type-WebSocketPeer.md), связанный с указанным `peer_id`.

<a id="entry-6b65cd89bdf289"></a>

### `get_peer_address(id: int) → String`

[websocket_multiplayer_peer.cpp, строка 473](../source/modules/d9e1c6ac798edd.html#f32)

Модификаторы `const`

Возвращает IP-адрес указанного однорангового узла.

<a id="entry-71a1e63dc3f7f0"></a>

### `get_peer_port(id: int) → int`

[websocket_multiplayer_peer.cpp, строка 478](../source/modules/d9e1c6ac798edd.html#f33)

Модификаторы `const`

Возвращает удаленный порт указанного однорангового узла.

## Свойства

<a id="entry-844ec2acf34a89"></a>

### `handshake_headers`

Тип `PackedStringArray` · Запись `set_handshake_headers` · Чтение `get_handshake_headers` · По умолчанию `PackedStringArray()`

Дополнительные заголовки для использования во время рукопожатия. См. `WebSocketPeer.handshake_headers` для получения более подробной информации.

<a id="entry-30e535c41d0412"></a>

### `handshake_timeout`

Тип `float` · Запись `set_handshake_timeout` · Чтение `get_handshake_timeout` · По умолчанию `3.0`

Максимальное время, в течение которого каждый узел может оставаться в состоянии подключения, прежде чем соединение будет отключено.

<a id="entry-adcb1dca32209b"></a>

### `inbound_buffer_size`

Тип `int` · Запись `set_inbound_buffer_size` · Чтение `get_inbound_buffer_size` · По умолчанию `65535`

Размер входящего буфера для подключенных пиров. См. `WebSocketPeer.inbound_buffer_size` для получения более подробной информации.

<a id="entry-b6bbafb072f9c7"></a>

### `max_queued_packets`

Тип `int` · Запись `set_max_queued_packets` · Чтение `get_max_queued_packets` · По умолчанию `4096`

Максимальное количество пакетов в очереди для подключенных пиров. См. `WebSocketPeer.max_queued_packets` для получения более подробной информации.

<a id="entry-8593cd46a90e7b"></a>

### `outbound_buffer_size`

Тип `int` · Запись `set_outbound_buffer_size` · Чтение `get_outbound_buffer_size` · По умолчанию `65535`

Размер исходящего буфера для подключенных пиров. См. `WebSocketPeer.outbound_buffer_size` для получения более подробной информации.

<a id="entry-f3eee71396913f"></a>

### `supported_protocols`

Тип `PackedStringArray` · Запись `set_supported_protocols` · Чтение `get_supported_protocols` · По умолчанию `PackedStringArray()`

Поддерживаемые подпротоколы WebSocket. Подробнее см. `WebSocketPeer.supported_protocols`.

## Дополнительные методы в дампе Windows

<a id="entry-447e8d7e9264b4"></a>

### `get_supported_protocols() → PackedStringArray`

[websocket_multiplayer_peer.cpp, строка 428](../source/modules/d9e1c6ac798edd.html#f21)

Возвращает значение свойства `supported_protocols`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-76dcbda1a1d557"></a>

### `set_supported_protocols(protocols: PackedStringArray) → void`

[websocket_multiplayer_peer.cpp, строка 424](../source/modules/d9e1c6ac798edd.html#f20)

Записывает значение свойства `supported_protocols`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-146346214b1da2"></a>

### `get_handshake_headers() → PackedStringArray`

[websocket_multiplayer_peer.cpp, строка 436](../source/modules/d9e1c6ac798edd.html#f23)

Возвращает значение свойства `handshake_headers`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b368221dcdaf10"></a>

### `set_handshake_headers(protocols: PackedStringArray) → void`

[websocket_multiplayer_peer.cpp, строка 432](../source/modules/d9e1c6ac798edd.html#f22)

Записывает значение свойства `handshake_headers`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3c163e50465823"></a>

### `get_inbound_buffer_size() → int`

[websocket_multiplayer_peer.cpp, строка 452](../source/modules/d9e1c6ac798edd.html#f27)

Возвращает значение свойства `inbound_buffer_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a19c03a86df99d"></a>

### `set_inbound_buffer_size(buffer_size: int) → void`

[websocket_multiplayer_peer.cpp, строка 448](../source/modules/d9e1c6ac798edd.html#f26)

Записывает значение свойства `inbound_buffer_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-22d5855769e0e8"></a>

### `get_outbound_buffer_size() → int`

[websocket_multiplayer_peer.cpp, строка 444](../source/modules/d9e1c6ac798edd.html#f25)

Возвращает значение свойства `outbound_buffer_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-787291f30e561c"></a>

### `set_outbound_buffer_size(buffer_size: int) → void`

[websocket_multiplayer_peer.cpp, строка 440](../source/modules/d9e1c6ac798edd.html#f24)

Записывает значение свойства `outbound_buffer_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ec566964cd5c2c"></a>

### `get_handshake_timeout() → float`

[websocket_multiplayer_peer.cpp, строка 464](../source/modules/d9e1c6ac798edd.html#f30)

Возвращает значение свойства `handshake_timeout`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a9bfc6151c814a"></a>

### `set_handshake_timeout(timeout: float) → void`

[websocket_multiplayer_peer.cpp, строка 468](../source/modules/d9e1c6ac798edd.html#f31)

Записывает значение свойства `handshake_timeout`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ec3f91e40bbae7"></a>

### `set_max_queued_packets(max_queued_packets: int) → void`

[websocket_multiplayer_peer.cpp, строка 456](../source/modules/d9e1c6ac798edd.html#f28)

Записывает значение свойства `max_queued_packets`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d94c95444a8347"></a>

### `get_max_queued_packets() → int`

[websocket_multiplayer_peer.cpp, строка 460](../source/modules/d9e1c6ac798edd.html#f29)

Возвращает значение свойства `max_queued_packets`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/websocket/websocket_multiplayer_peer.cpp](../source/modules/d9e1c6ac798edd.html)
- [modules/websocket/websocket_multiplayer_peer.h](../source/modules/05b42743e17e90.html)
