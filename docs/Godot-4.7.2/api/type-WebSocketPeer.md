# WebSocketPeer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PacketPeer](type-PacketPeer.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/websocket/doc_classes/WebSocketPeer.xml)

Соединение WebSocket.

Этот класс представляет собой соединение WebSocket и может использоваться как клиент WebSocket (соответствующий RFC 6455) или как удалённый участник сервера WebSocket.
Вы можете отправлять бинарные кадры WebSocket с помощью `PacketPeer.put_packet`, а текстовые кадры WebSocket — с помощью `send` (предпочтительнее использовать текстовые кадры при взаимодействии с текстовыми API). Вы можете проверить тип кадра последнего пакета с помощью `was_string_packet`.
Чтобы запустить клиент WebSocket, сначала вызовите `connect_to_url`, а затем регулярно вызывайте `poll` (например, во время работы [Node](type-Node.md)). Вы можете запросить состояние сокета с помощью `get_ready_state`, получить количество ожидающих пакетов, используя `PacketPeer.get_available_packet_count`, и получить их обратно с помощью `PacketPeer.get_packet`.



```gdscript
extends Node

var socket = WebSocketPeer.new()

func _ready():
	socket.connect_to_url("wss://example.com")

func _process(delta):
	socket.poll()
	var state = socket.get_ready_state()
	if state == WebSocketPeer.STATE_OPEN:
		while socket.get_available_packet_count():
			print("Пакет: ", socket.get_packet())
	elif state == WebSocketPeer.STATE_CLOSING:
		# Продолжайте опрос, чтобы добиться надлежащего закрытия.
		pass
	elif state == WebSocketPeer.STATE_CLOSED:
		var code = socket.get_close_code()
		var reason = socket.get_close_reason()
		print("WebSocket закрыт с помощью кода: %d, причина %s. Clean: %s" % [code, reason, code != -1])
		set_process(false) # Остановить обработку.
```



Для использования узла в качестве части WebSocket-сервера обратитесь к `accept_stream` и онлайн-руководству.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-02d809b7f01b1c"></a>

### `accept_stream(stream: StreamPeer) → int`

Перечисление результата `Error`

Принимает одноранговое соединение, выполняющее HTTP-рукопожатие как сервер WebSocket. `stream` должен быть допустимым потоком TCP, полученным через `TCPServer.take_connection`, или потоком TLS, принятым через `StreamPeerTLS.accept_stream`.
**Примечание:** Не поддерживается в веб-экспорте из-за ограничений браузеров.

<a id="entry-97a302b3832346"></a>

### `close(code: int = 1000, reason: String = "") → void`

Закрывает это WebSocket-соединение.
`code` — это код состояния закрытия (см. [раздел 7.4 RFC 6455](https://datatracker.ietf.org/doc/html/rfc6455#section-7.4.1) для списка допустимых кодов состояния). Если `code` отрицательное значение, соединение будет закрыто немедленно без уведомления удаленного узла.
`reason` — это удобочитаемая причина закрытия соединения. Это может быть любая строка UTF-8 размером менее 123 байт.
**Примечание:** Для корректного закрытия необходимо продолжать опрос до достижения значения `STATE_CLOSED`.
**Примечание:** Веб-экспорт может не поддерживать все коды состояния. Для получения более подробной информации обратитесь к документации для конкретного браузера.

<a id="entry-a4f7e7cf4349c1"></a>

### `connect_to_url(url: String, tls_client_options: TLSOptions = null) → int`

Перечисление результата `Error`

Подключается к указанному URL. Сертификаты TLS будут проверены по имени хоста при подключении с использованием протокола `wss://`. Вы можете передать необязательный параметр `tls_client_options`, чтобы настроить доверенные центры сертификации, или отключить проверку общего имени. См. `TLSOptions.client` и `TLSOptions.client_unsafe`.
**Примечание:** Этот метод не блокируется и вернет `OK` до установки соединения, если предоставленные параметры действительны, а одноранговый узел не находится в недопустимом состоянии (например, уже подключен). Регулярно вызывайте `poll` (например, во время процесса [Node](type-Node.md)) и проверяйте результат `get_ready_state`, чтобы узнать, успешно ли установлено соединение или нет.
**Примечание:** Чтобы избежать предупреждений о смешанном контенте или ошибок в Интернете, вам, возможно, придется использовать `url`, который начинается с `wss://` (безопасный) вместо `ws://`. При этом обязательно используйте полное доменное имя, которое соответствует указанному в сертификате TLS сервера. Не подключайтесь напрямую через IP-адрес для соединений `wss://`, так как он не будет соответствовать сертификату TLS.

<a id="entry-47503348aea9da"></a>

### `get_close_code() → int`

Модификаторы `const`

Возвращает полученный код статуса закрытия кадра WebSocket или `-1`, если соединение не было закрыто чисто. Вызывайте этот метод только тогда, когда `get_ready_state` возвращает `STATE_CLOSED`.

<a id="entry-707b3bddd59a48"></a>

### `get_close_reason() → String`

Модификаторы `const`

Возвращает полученную строку причины статуса закрытия фрейма WebSocket. Вызывайте этот метод только тогда, когда `get_ready_state` возвращает `STATE_CLOSED`.

<a id="entry-e4c29d9da04ceb"></a>

### `get_connected_host() → String`

Модификаторы `const`

Возвращает IP-адрес подключенного однорангового узла.
**Примечание:** Недоступно в веб-экспорте.

<a id="entry-43277e63093ec7"></a>

### `get_connected_port() → int`

Модификаторы `const`

Возвращает удаленный порт подключенного однорангового узла.
**Примечание:** Недоступно в веб-экспорте.

<a id="entry-2fc08cfb5a9258"></a>

### `get_current_outbound_buffered_amount() → int`

Модификаторы `const`

Возвращает текущий объем данных в исходящем буфере веб-сокета. **Примечание:** Веб-экспорт использует WebSocket.bufferedAmount, тогда как другие платформы используют внутренний буфер.

<a id="entry-46f2b343b71eae"></a>

### `get_ready_state() → int`

Модификаторы `const`

Перечисление результата `WebSocketPeer.State`

Возвращает состояние готовности соединения.

<a id="entry-4c3288dd6b02d6"></a>

### `get_requested_url() → String`

Модификаторы `const`

Возвращает URL, запрошенный этим пиром. URL выводится из `url`, переданного в `connect_to_url`, или из заголовков HTTP при работе в качестве сервера (т. е. при использовании `accept_stream`).

<a id="entry-ee319c33a4395d"></a>

### `get_selected_protocol() → String`

Модификаторы `const`

Возвращает выбранный подпротокол WebSocket для данного соединения или пустую строку, если подпротокол еще не выбран.

<a id="entry-b465785d4ec118"></a>

### `poll() → void`

Обновляет состояние соединения и получает входящие пакеты. Регулярно вызывайте эту функцию, чтобы поддерживать ее в чистом состоянии.

<a id="entry-be82fbe0e8f51a"></a>

### `send(message: PackedByteArray, write_mode: int = 1) → int`

Перечисление результата `Error`

Аргумент `write_mode` · Перечисление `WebSocketPeer.WriteMode`

Отправляет указанный `message`, используя желаемый `write_mode`. При отправке [String](type-String.md) предпочтительнее использовать `send_text`.

<a id="entry-42108570f0c22d"></a>

### `send_text(message: String) → int`

[websocket_peer.cpp, строка 101](../source/modules/a1aac7ee57f9e4.html#f4)

Перечисление результата `Error`

Отправляет указанный `message` с использованием текстового режима WebSocket. Предпочитайте этот метод `PacketPeer.put_packet` при взаимодействии со сторонним текстовым API (например, при использовании сообщений в формате [JSON](type-JSON.md)).

<a id="entry-0fb64e417e194e"></a>

### `set_no_delay(enabled: bool) → void`

Отключить алгоритм Нейгла на базовом сокете TCP (по умолчанию). Для получения дополнительной информации см. `StreamPeerTCP.set_no_delay`.
**Примечание:** Недоступно в веб-экспорте.

<a id="entry-cb494bd7f6a410"></a>

### `was_string_packet() → bool`

Модификаторы `const`

Возвращает `true`, если последний полученный пакет был отправлен как текстовая полезная нагрузка. См. `WriteMode`.

## Свойства

<a id="entry-844ec2acf34a89"></a>

### `handshake_headers`

Тип `PackedStringArray` · Запись `set_handshake_headers` · Чтение `get_handshake_headers` · По умолчанию `PackedStringArray()`

Дополнительные заголовки HTTP, которые будут отправлены во время рукопожатия WebSocket.
**Примечание:** Не поддерживается в веб-экспорте из-за ограничений браузеров.

<a id="entry-dce582befcaff1"></a>

### `heartbeat_interval`

Тип `float` · Запись `set_heartbeat_interval` · Чтение `get_heartbeat_interval` · По умолчанию `0.0`

Интервал (в секундах), с которым одноранговый узел будет автоматически отправлять кадры управления WebSocket "ping". Если установлено значение `0`, кадры управления "ping" отправляться не будут.
**Примечание:** Не влияет на экспорт веб-контента из-за ограничений браузера.

<a id="entry-adcb1dca32209b"></a>

### `inbound_buffer_size`

Тип `int` · Запись `set_inbound_buffer_size` · Чтение `get_inbound_buffer_size` · По умолчанию `65535`

Размер входного буфера в байтах (примерно максимальный объем памяти, который будет выделен для входящих пакетов).

<a id="entry-b6bbafb072f9c7"></a>

### `max_queued_packets`

Тип `int` · Запись `set_max_queued_packets` · Чтение `get_max_queued_packets` · По умолчанию `4096`

Максимальное количество пакетов, которые будут разрешены в очередях (как входящих, так и исходящих).

<a id="entry-8593cd46a90e7b"></a>

### `outbound_buffer_size`

Тип `int` · Запись `set_outbound_buffer_size` · Чтение `get_outbound_buffer_size` · По умолчанию `65535`

Размер входного буфера в байтах (примерно максимальный объем памяти, который будет выделен для исходящих пакетов).

<a id="entry-f3eee71396913f"></a>

### `supported_protocols`

Тип `PackedStringArray` · Запись `set_supported_protocols` · Чтение `get_supported_protocols` · По умолчанию `PackedStringArray()`

Подпротоколы WebSocket, разрешенные во время установления связи WebSocket.

## Константы и перечисления

<a id="entry-bba423c884eb53"></a>

### `WRITE_MODE_TEXT`

Значение `0` · Перечисление `WriteMode`

Указывает, что сообщения WebSockets должны передаваться в виде текстовой полезной нагрузки (разрешена только допустимая кодировка UTF-8).

<a id="entry-18fbfae34695e8"></a>

### `WRITE_MODE_BINARY`

Значение `1` · Перечисление `WriteMode`

Указывает, что сообщения WebSockets должны передаваться как двоичные данные (допускается любая комбинация байтов).

<a id="entry-685adae7bb1582"></a>

### `STATE_CONNECTING`

Значение `0` · Перечисление `State`

Сокет создан. Соединение еще не открыто.

<a id="entry-032c247be3d241"></a>

### `STATE_OPEN`

Значение `1` · Перечисление `State`

Соединение открыто и готово к коммуникации.

<a id="entry-2bf8dca3554e90"></a>

### `STATE_CLOSING`

Значение `2` · Перечисление `State`

Соединение находится в процессе закрытия. Это означает, что удаленному пиру был отправлен запрос на закрытие, но подтверждение не получено.

<a id="entry-395c57b41f7150"></a>

### `STATE_CLOSED`

Значение `3` · Перечисление `State`

Соединение закрыто или не может быть открыто.

## Дополнительные методы в дампе Windows

<a id="entry-447e8d7e9264b4"></a>

### `get_supported_protocols() → PackedStringArray`

[websocket_peer.cpp, строка 114](../source/modules/a1aac7ee57f9e4.html#f6)

Возвращает значение свойства `supported_protocols`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-76dcbda1a1d557"></a>

### `set_supported_protocols(protocols: PackedStringArray) → void`

[websocket_peer.cpp, строка 106](../source/modules/a1aac7ee57f9e4.html#f5)

Записывает значение свойства `supported_protocols`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-146346214b1da2"></a>

### `get_handshake_headers() → PackedStringArray`

[websocket_peer.cpp, строка 128](../source/modules/a1aac7ee57f9e4.html#f9)

Возвращает значение свойства `handshake_headers`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b368221dcdaf10"></a>

### `set_handshake_headers(protocols: PackedStringArray) → void`

[websocket_peer.cpp, строка 124](../source/modules/a1aac7ee57f9e4.html#f8)

Записывает значение свойства `handshake_headers`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3c163e50465823"></a>

### `get_inbound_buffer_size() → int`

[websocket_peer.cpp, строка 150](../source/modules/a1aac7ee57f9e4.html#f14)

Возвращает значение свойства `inbound_buffer_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a19c03a86df99d"></a>

### `set_inbound_buffer_size(buffer_size: int) → void`

[websocket_peer.cpp, строка 146](../source/modules/a1aac7ee57f9e4.html#f13)

Записывает значение свойства `inbound_buffer_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-22d5855769e0e8"></a>

### `get_outbound_buffer_size() → int`

[websocket_peer.cpp, строка 142](../source/modules/a1aac7ee57f9e4.html#f12)

Возвращает значение свойства `outbound_buffer_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-787291f30e561c"></a>

### `set_outbound_buffer_size(buffer_size: int) → void`

[websocket_peer.cpp, строка 138](../source/modules/a1aac7ee57f9e4.html#f11)

Записывает значение свойства `outbound_buffer_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e6a59860b52255"></a>

### `set_max_queued_packets(buffer_size: int) → void`

[websocket_peer.cpp, строка 154](../source/modules/a1aac7ee57f9e4.html#f15)

Записывает значение свойства `max_queued_packets`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d94c95444a8347"></a>

### `get_max_queued_packets() → int`

[websocket_peer.cpp, строка 158](../source/modules/a1aac7ee57f9e4.html#f16)

Возвращает значение свойства `max_queued_packets`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-05f529a1e62850"></a>

### `set_heartbeat_interval(interval: float) → void`

[websocket_peer.cpp, строка 166](../source/modules/a1aac7ee57f9e4.html#f18)

Записывает значение свойства `heartbeat_interval`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-659b294a567efb"></a>

### `get_heartbeat_interval() → float`

[websocket_peer.cpp, строка 162](../source/modules/a1aac7ee57f9e4.html#f17)

Возвращает значение свойства `heartbeat_interval`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [modules/websocket/websocket_peer.cpp](../source/modules/a1aac7ee57f9e4.html)
- [modules/websocket/websocket_peer.h](../source/modules/465f6735ebe3de.html)
