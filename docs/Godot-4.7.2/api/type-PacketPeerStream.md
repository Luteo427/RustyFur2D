# PacketPeerStream

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [PacketPeer](type-PacketPeer.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/PacketPeerStream.xml)

Оболочка для использования PacketPeer поверх StreamPeer.

PacketStreamPeer предоставляет оболочку для работы с использованием пакетов через поток. Это позволяет использовать пакетный код с StreamPeers. PacketPeerStream реализует пользовательский протокол через StreamPeer, поэтому пользователь не должен напрямую читать или писать в обернутый StreamPeer.
**Примечание:** При экспорте в Android обязательно включите разрешение `INTERNET` в предустановке экспорта Android перед экспортом проекта или использованием развертывания в один клик. В противном случае сетевое взаимодействие любого рода будет заблокировано Android.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-90bd34aa631197"></a>

### `input_buffer_max_size`

Тип `int` · Запись `set_input_buffer_max_size` · Чтение `get_input_buffer_max_size` · По умолчанию `65532`

Максимальный размер входного буфера PacketPeerStream в байтах.

<a id="entry-0845cd5944a08c"></a>

### `output_buffer_max_size`

Тип `int` · Запись `set_output_buffer_max_size` · Чтение `get_output_buffer_max_size` · По умолчанию `65532`

Максимальный размер выходного буфера PacketPeerStream в байтах.

<a id="entry-b323fbe29d1922"></a>

### `stream_peer`

Тип `StreamPeer` · Запись `set_stream_peer` · Чтение `get_stream_peer`

Обернутый объект [StreamPeer](type-StreamPeer.md).

## Дополнительные методы в дампе Windows

<a id="entry-d522103afb62c9"></a>

### `set_stream_peer(peer: StreamPeer) → void`

[packet_peer.cpp, строка 289](../source/core/5071c6e2ef2442.html#f20)

Записывает значение свойства `stream_peer`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-44cc77c3fd2d1c"></a>

### `get_stream_peer() → StreamPeer`

[packet_peer.cpp, строка 297](../source/core/5071c6e2ef2442.html#f21)

Возвращает значение свойства `stream_peer`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0e4cc43966c804"></a>

### `set_input_buffer_max_size(max_size_bytes: int) → void`

[packet_peer.cpp, строка 301](../source/core/5071c6e2ef2442.html#f22)

Записывает значение свойства `input_buffer_max_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-0d97a33d75fa10"></a>

### `set_output_buffer_max_size(max_size_bytes: int) → void`

[packet_peer.cpp, строка 313](../source/core/5071c6e2ef2442.html#f24)

Записывает значение свойства `output_buffer_max_size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d8800cc6f86dc8"></a>

### `get_input_buffer_max_size() → int`

[packet_peer.cpp, строка 309](../source/core/5071c6e2ef2442.html#f23)

Возвращает значение свойства `input_buffer_max_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-648c37f306a161"></a>

### `get_output_buffer_max_size() → int`

[packet_peer.cpp, строка 317](../source/core/5071c6e2ef2442.html#f25)

Возвращает значение свойства `output_buffer_max_size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/io/packet_peer.cpp](../source/core/5071c6e2ef2442.html)
