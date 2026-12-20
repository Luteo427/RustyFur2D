# WebRTCDataChannelExtension

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [WebRTCDataChannel](type-WebRTCDataChannel.md) → [PacketPeer](type-PacketPeer.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/webrtc/doc_classes/WebRTCDataChannelExtension.xml)

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-41a22ca847635e"></a>

### `_close() → void`

Модификаторы `virtual required`

Обработчик операции `WebRTCDataChannel.close`. Контракт базового метода приведён ниже.

Закрывает этот канал данных, уведомляя другого однорангового узла.

<a id="entry-7357e7302062a9"></a>

### `_get_available_packet_count() → int`

Модификаторы `virtual required const`

Точка входа реализации WebRTCDataChannelExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-767d04291d9b03"></a>

### `_get_buffered_amount() → int`

Модификаторы `virtual required const`

Обработчик операции `WebRTCDataChannel.get_buffered_amount`. Контракт базового метода приведён ниже.

Возвращает количество байтов, находящихся в очереди на отправку по этому каналу.

<a id="entry-047e477d768a56"></a>

### `_get_id() → int`

Модификаторы `virtual required const`

Обработчик операции `WebRTCDataChannel.get_id`. Контракт базового метода приведён ниже.

Возвращает ID, назначенный этому каналу во время создания (или автоматически назначенный во время согласования).
Если канал не согласован вне диапазона, ID будет доступен только после установления соединения (до этого момента будет возвращать `65535`).

<a id="entry-ad815163bbd3c3"></a>

### `_get_label() → String`

Модификаторы `virtual required const`

Обработчик операции `WebRTCDataChannel.get_label`. Контракт базового метода приведён ниже.

Возвращает метку (label), назначенную данному каналу при создании.

<a id="entry-bdcd064e57e71c"></a>

### `_get_max_packet_life_time() → int`

Модификаторы `virtual required const`

Обработчик операции `WebRTCDataChannel.get_max_packet_life_time`. Контракт базового метода приведён ниже.

Возвращает значение `maxPacketLifeTime`, назначенное этому каналу при создании.
Будет `65535`, если не указано.

<a id="entry-603e9666fcd26c"></a>

### `_get_max_packet_size() → int`

Модификаторы `virtual required const`

Точка входа реализации WebRTCDataChannelExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-bed8fc0b940dd5"></a>

### `_get_max_retransmits() → int`

Модификаторы `virtual required const`

Обработчик операции `WebRTCDataChannel.get_max_retransmits`. Контракт базового метода приведён ниже.

Возвращает значение `maxRetransmits`, назначенное этому каналу при создании.
Будет `65535`, если не указано.

<a id="entry-682b1b8d675198"></a>

### `_get_packet(r_buffer: const uint8_t **, r_buffer_size: int32_t*) → int`

Модификаторы `virtual`

Перечисление результата `Error`

Точка входа реализации WebRTCDataChannelExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-134d15d0291c42"></a>

### `_get_protocol() → String`

Модификаторы `virtual required const`

Обработчик операции `WebRTCDataChannel.get_protocol`. Контракт базового метода приведён ниже.

Возвращает подпротокол, назначенный этому каналу во время создания. Пустая строка, если не указано.

<a id="entry-316a4ac50ea63d"></a>

### `_get_ready_state() → int`

Модификаторы `virtual required const`

Перечисление результата `WebRTCDataChannel.ChannelState`

Обработчик операции `WebRTCDataChannel.get_ready_state`. Контракт базового метода приведён ниже.

Возвращает текущее состояние этого канала.

<a id="entry-bf2c9a79ed8543"></a>

### `_get_write_mode() → int`

Модификаторы `virtual required const`

Перечисление результата `WebRTCDataChannel.WriteMode`

Точка входа реализации WebRTCDataChannelExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-cfc1d729ced48f"></a>

### `_is_negotiated() → bool`

Модификаторы `virtual required const`

Обработчик операции `WebRTCDataChannel.is_negotiated`. Контракт базового метода приведён ниже.

Возвращает `true`, если этот канал был создан с использованием внеполосной конфигурации.

<a id="entry-819d516d6c5416"></a>

### `_is_ordered() → bool`

Модификаторы `virtual required const`

Обработчик операции `WebRTCDataChannel.is_ordered`. Контракт базового метода приведён ниже.

Возвращает `true`, если этот канал был создан с включенным упорядочиванием (по умолчанию).

<a id="entry-b90093b14143fd"></a>

### `_poll() → int`

Модификаторы `virtual required`

Перечисление результата `Error`

Обработчик операции `WebRTCDataChannel.poll`. Контракт базового метода приведён ниже.

Зарезервировано, в данный момент не используется.

<a id="entry-1d5e80415a386e"></a>

### `_put_packet(buffer: const uint8_t*, buffer_size: int) → int`

Модификаторы `virtual`

Перечисление результата `Error`

Точка входа реализации WebRTCDataChannelExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-6027320fec795a"></a>

### `_set_write_mode(write_mode: int) → void`

Модификаторы `virtual required`

Аргумент `write_mode` · Перечисление `WebRTCDataChannel.WriteMode`

Точка входа реализации WebRTCDataChannelExtension. Сигнатура задаёт типы данных на границе между движком и расширением.

<a id="entry-f65452d1aad156"></a>

### `_was_string_packet() → bool`

Модификаторы `virtual required const`

Обработчик операции `WebRTCDataChannel.was_string_packet`. Контракт базового метода приведён ниже.

Возвращает `true`, если последний полученный пакет был передан как текст. См. `write_mode`.

## Реализация в исходниках

- [modules/webrtc/webrtc_data_channel_extension.cpp](../source/modules/bf812891f01b5f.html)
- [modules/webrtc/webrtc_data_channel_extension.h](../source/modules/cf7a4147dc51d4.html)
